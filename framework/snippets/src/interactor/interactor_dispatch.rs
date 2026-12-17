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

    /// Master method of the dispatch algorithm: what happens to a signed transaction,
    /// according to `self.dispatch_settings`.
    ///
    /// 1. Not sending: write the transaction, return [`DispatchError::Interrupted`].
    /// 2. Check that the transaction is ready to be broadcast.
    /// 3. Save the output (before sending), so that the signed tx survives a broadcast failure.
    /// 4. Broadcast.
    /// 5. Not waiting for the result: save the output with the hash, return `Interrupted`.
    /// 6. Wait for the result.
    /// 7. Save the output (after sending), with the hash and the result.
    ///    This also happens if waiting failed, so that the hash is not lost.
    /// 8. Return the response, which is not checked: that is up to the caller.
    ///
    /// The callers (`sc_call_dispatch`, `sc_deploy_dispatch`, `transfer_dispatch`) run the steps around it:
    /// build, nonce, sign, gas simulation, mock state update before, expectation check and
    /// result handling after.
    pub(crate) async fn dispatch_output(
        &self,
        mut output: TxOutputFile,
        info: &str,
    ) -> Result<TxResponse, DispatchError> {
        let settings = &self.dispatch_settings;

        // 1
        let Some(send) = &settings.send else {
            output.save_output(&settings.output)?;
            return Err(self.interrupted(None));
        };

        // 2
        check_ready_to_send(&output.emitted_transaction)?;

        // 3
        if matches!(settings.output, TxOutputTarget::File(_)) {
            output.write_output(&settings.output)?;
        }

        // 4
        let tx_hash = self
            .broadcast_transaction(&output.emitted_transaction, info)
            .await
            .map_err(DispatchError::Gateway)?;
        output.emitted_transaction_hash = tx_hash.clone();

        // 5
        if !send.wait_result {
            output.save_output(&settings.output)?;
            return Err(self.interrupted(Some(tx_hash)));
        }

        // 6
        let wait_result = self.wait_for_tx_result(tx_hash).await;
        if let Ok((tx_on_network, _)) = &wait_result {
            output.transaction_on_network = Some(tx_on_network.clone());
        }

        // 7
        output.save_output(&settings.output)?;

        // 8
        let (tx_on_network, return_code) = wait_result.map_err(DispatchError::Gateway)?;
        Ok(network_response::parse_tx_response(
            tx_on_network,
            return_code,
        ))
    }

    /// Dispatches a signed transaction, then checks the response against `expect`.
    ///
    /// The part of the algorithm that is the same for SC calls, deploys and transfers.
    /// See [`Self::dispatch_output`] for the steps.
    pub(crate) async fn dispatch_and_check(
        &self,
        transaction: &Transaction,
        info: &str,
        expect: Option<&TxExpect>,
    ) -> Result<TxResponse, DispatchError> {
        let output =
            TxOutputFile::from_transaction(transaction.clone()).map_err(std::io::Error::other)?;
        let tx_response = self.dispatch_output(output, info).await?;
        check_tx_expect(expect, &tx_response)?;
        Ok(tx_response)
    }

    /// True if transactions are broadcast (not only written).
    pub(crate) fn is_sending(&self) -> bool {
        self.dispatch_settings.send.is_some()
    }

    fn interrupted(&self, tx_hash: Option<String>) -> DispatchError {
        TxInterrupted {
            output: self.dispatch_settings.output.clone(),
            tx_hash,
        }
        .into()
    }

    async fn wait_for_tx_result(
        &self,
        tx_hash: String,
    ) -> anyhow::Result<(ApiTransactionResult, ReturnCode)> {
        self.generate_blocks_until_tx_processed(&tx_hash).await?;
        retrieve_tx_on_network(self.proxy(), tx_hash).await
    }
}

fn check_ready_to_send(transaction: &Transaction) -> Result<(), DispatchError> {
    if transaction.signature.is_none() {
        return Err(DispatchError::InvalidTx(
            "transaction is not signed; sign it before broadcasting".to_owned(),
        ));
    }
    if transaction.relayer.is_some() && transaction.relayer_signature.is_none() {
        return Err(DispatchError::InvalidTx(
            "relayed transaction is missing relayer signature; use `tx relay` to add it".to_owned(),
        ));
    }
    Ok(())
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
fn check_tx_expect(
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
