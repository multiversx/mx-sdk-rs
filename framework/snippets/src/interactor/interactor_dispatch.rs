use crate::{InteractorBase, SimulateGas, network_response, sdk::data::transaction::Transaction};
use anyhow::Context;
use multiversx_sdk::{
    chain_core::types::{GasResult, ReturnCode},
    data::transaction::ApiTransactionResult,
    gateway::{GatewayAsyncService, SimulateTxRequest},
    retrieve_tx_on_network,
};
use serde::Serialize;

use multiversx_sc_scenario::scenario_model::{Checkable, TxExpect, TxResponse, U64Value};

use super::{
    DispatchError, ExplorerUrl, ResultHandlerError, TxInterrupted, TxOutputFile, TxOutputTarget,
};

impl<GatewayProxy> InteractorBase<GatewayProxy>
where
    GatewayProxy: GatewayAsyncService,
{
    /// Serialize a value to JSON with 4-space indentation (matching mxpy output).
    pub fn to_json_pretty<T: Serialize>(value: &T) -> anyhow::Result<String> {
        to_json_pretty(value)
    }

    fn print_tx_url(tx_hash: &str, chain_id: &str, info: &str) {
        if let Some(explorer_url) = ExplorerUrl::from_chain_id(chain_id) {
            println!("{info}: {}", explorer_url.tx_url(tx_hash));
        } else {
            println!("{info} tx hash: {tx_hash}");
        }
    }

    /// Broadcast `transaction` through the configured gateway.
    ///
    /// Returns the transaction hash reported by the gateway. On success, logs the hash and
    /// prints its explorer URL when `transaction.chain_id` is supported; otherwise prints the
    /// hash. On failure, logs and prints the gateway error before returning it with `info` as
    /// context.
    pub async fn broadcast_transaction(
        &self,
        transaction: &Transaction,
        info: &str,
    ) -> anyhow::Result<String> {
        let result = self
            .proxy()
            .request(multiversx_sdk::gateway::SendTxRequest(transaction))
            .await;
        match result {
            Ok(tx_hash) => {
                log::info!("{info} tx hash: {tx_hash}");
                Self::print_tx_url(&tx_hash, &transaction.chain_id, info);
                Ok(tx_hash)
            }
            Err(err) => {
                let error = anyhow::anyhow!("{info} error: {err}");
                eprintln!("{error}");
                log::error!("{error}");
                Err(error)
            }
        }
    }

    /// Signs `transaction`, then writes and/or sends it, according to `self.dispatch_settings`,
    /// and reports the outcome (see [`Self::dispatch_output_and_report`]).
    pub async fn sign_and_dispatch(&self, mut transaction: Transaction) -> anyhow::Result<()> {
        self.sign_tx(&mut transaction);
        let output = TxOutputFile::from_transaction(transaction)?;
        self.dispatch_output_and_report(output, "transaction").await
    }

    /// Dispatches a signed transaction according to `self.dispatch_settings`,
    /// then prints the result, if it was awaited.
    ///
    /// Neither a failed transaction nor an interrupt (tx only written, or not awaited) is an error:
    /// the transaction was dispatched as requested.
    pub async fn dispatch_output_and_report(
        &self,
        output: TxOutputFile,
        info: &str,
    ) -> anyhow::Result<()> {
        match self.dispatch_output(output, info).await {
            Ok(tx_response) => {
                print_tx_results(&tx_response);
                Ok(())
            }
            Err(DispatchError::Interrupted(_)) => Ok(()),
            Err(err) => Err(err.into()),
        }
    }

    pub(crate) async fn request_simulate_gas(
        &self,
        transaction: &Transaction,
    ) -> anyhow::Result<GasResult> {
        self.proxy().request(SimulateTxRequest(transaction)).await
    }

    /// If `gas_limit` is the simulate-gas marker, replaces it with the simulated gas
    /// (in both the step and the transaction), then signs the transaction again.
    pub(crate) async fn apply_simulated_gas(
        &self,
        transaction: &mut Transaction,
        gas_limit: &mut U64Value,
        info: &str,
    ) -> Result<(), DispatchError> {
        if !SimulateGas::is_mandos_simulate_gas_marker(gas_limit) {
            return Ok(());
        }

        let sim_result = self
            .request_simulate_gas(transaction)
            .await
            .map_err(DispatchError::Gateway)?;
        println!("Gas simulation for the {info}: {sim_result}.");
        let Some(sim_gas) = sim_result.gas_used() else {
            return Err(DispatchError::Simulate(sim_result));
        };
        let gas = SimulateGas::adjust_simulated_gas(sim_gas);
        *gas_limit = gas.into();
        transaction.gas_limit = gas;

        // sign again, because gas changed
        self.sign_tx(transaction);
        Ok(())
    }

    /// Writes and/or sends a signed transaction, according to `self.dispatch_settings`.
    ///
    /// Returns the response once the transaction is executed,
    /// or [`DispatchError::Interrupted`] if it was not sent, or its result was not awaited.
    ///
    /// When the transaction is sent, the output is saved twice:
    /// 1. before sending (only to a file, so that the signed tx survives a broadcast failure);
    /// 2. at the end, with the hash and, if awaited, the result. This also happens when waiting
    ///    for the result fails, so that the hash is not lost.
    ///
    /// The response is not checked: that is up to the caller, who knows the expectation.
    pub(crate) async fn dispatch_signed_tx(
        &self,
        transaction: &Transaction,
        info: &str,
    ) -> Result<TxResponse, DispatchError> {
        let output =
            TxOutputFile::from_transaction(transaction.clone()).map_err(std::io::Error::other)?;
        self.dispatch_output(output, info).await
    }

    /// Same as [`Self::dispatch_signed_tx`], for a transaction already wrapped in an output file.
    pub(crate) async fn dispatch_output(
        &self,
        mut output: TxOutputFile,
        info: &str,
    ) -> Result<TxResponse, DispatchError> {
        let settings = &self.dispatch_settings;

        let Some(send) = &settings.send else {
            output.save_output(&settings.output)?;
            return Err(TxInterrupted {
                output: settings.output.clone(),
                tx_hash: None,
            }
            .into());
        };

        if output.emitted_transaction.signature.is_none() {
            return Err(DispatchError::InvalidTx(
                "transaction is not signed; sign it before broadcasting".to_owned(),
            ));
        }
        if output.emitted_transaction.relayer.is_some()
            && output.emitted_transaction.relayer_signature.is_none()
        {
            return Err(DispatchError::InvalidTx(
                "relayed transaction is missing relayer signature; use `tx relay` to add it"
                    .to_owned(),
            ));
        }

        // save 1: the signed tx is kept, even if broadcasting fails
        if matches!(settings.output, TxOutputTarget::File(_)) {
            output.write_output(&settings.output)?;
        }

        let tx_hash = self
            .broadcast_transaction(&output.emitted_transaction, info)
            .await
            .map_err(DispatchError::Gateway)?;
        output.emitted_transaction_hash = tx_hash.clone();

        if !send.wait_result {
            output.save_output(&settings.output)?;
            return Err(TxInterrupted {
                output: settings.output.clone(),
                tx_hash: Some(tx_hash),
            }
            .into());
        }

        let wait_result = self.wait_for_tx_result(tx_hash).await;
        if let Ok((tx_on_network, _)) = &wait_result {
            output.transaction_on_network = Some(tx_on_network.clone());
        }

        // save 2: with the hash and the result, if any
        output.save_output(&settings.output)?;

        let (tx_on_network, return_code) = wait_result.map_err(DispatchError::Gateway)?;
        Ok(network_response::parse_tx_response(
            tx_on_network,
            return_code,
        ))
    }

    async fn wait_for_tx_result(
        &self,
        tx_hash: String,
    ) -> anyhow::Result<(ApiTransactionResult, ReturnCode)> {
        self.generate_blocks_until_tx_processed(&tx_hash).await?;
        retrieve_tx_on_network(self.proxy(), tx_hash).await
    }
}

fn to_json_pretty<T: Serialize>(value: &T) -> anyhow::Result<String> {
    let mut buf = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b"    ");
    let mut serializer = serde_json::Serializer::with_formatter(&mut buf, formatter);
    value
        .serialize(&mut serializer)
        .context("failed to serialize transaction")?;
    String::from_utf8(buf).context("non-UTF8 in serialized JSON")
}

pub(crate) fn print_tx_results(tx_response: &multiversx_sc_scenario::scenario_model::TxResponse) {
    if tx_response.tx_error.is_success() {
        println!("Transaction successful.");
    } else {
        println!("Transaction failed: {}", tx_response.tx_error);
    }
    for (index, result) in tx_response.out.iter().enumerate() {
        println!("Result[{index}]: 0x{}", hex::encode(result));
    }
}

/// Checks the response of an executed transaction against the step expectation.
///
/// - Tx failed while success was expected (the default): [`DispatchError::TxFailed`].
/// - Any other mismatch, e.g. `ExpectError` but the tx succeeded:
///   [`ResultHandlerError::ExpectationMismatch`](crate::ResultHandlerError::ExpectationMismatch).
pub(crate) fn check_tx_expect(
    expect: Option<&TxExpect>,
    tx_response: &TxResponse,
) -> Result<(), DispatchError> {
    let Some(expect) = expect else {
        return Ok(());
    };

    let Err(mismatch) = expect.check_response(tx_response) else {
        return Ok(());
    };

    // status rejected, but success would have been accepted: success was expected
    if mismatch.field == "status" && expect.status.check(0u64) {
        return Err(DispatchError::TxFailed(tx_response.tx_error.clone()));
    }

    Err(ResultHandlerError::ExpectationMismatch(mismatch).into())
}
