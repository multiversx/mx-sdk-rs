use crate::{InteractorBase, SimulateGas, network_response, sdk::data::transaction::Transaction};
use multiversx_sdk::{
    chain_core::types::{GasResult, ReturnCode},
    data::transaction::ApiTransactionResult,
    gateway::{
        ChainSimulatorGenerateBlocksRequest, GatewayAsyncService, GatewayError, SendTxRequest,
        SimulateTxRequest,
    },
    retrieve_tx_on_network,
};
use serde::Serialize;

use multiversx_sc_scenario::scenario_model::{Checkable, TxExpect, TxResponse, U64Value};

use super::{
    DispatchError, ExplorerUrl, InteractorResult, InvalidTx, ResultHandlerError, TxInterrupted,
    TxKind, TxOutputFile, TxOutputTarget, TxReport,
};

impl<GatewayProxy> InteractorBase<GatewayProxy>
where
    GatewayProxy: GatewayAsyncService,
{
    /// Serialize a value to JSON with 4-space indentation (matching mxpy output).
    pub fn to_json_pretty<T: Serialize>(value: &T) -> anyhow::Result<String> {
        super::tx_output_file::to_json_pretty(value).map_err(anyhow::Error::from)
    }

    fn print_tx_url(tx_hash: &str, chain_id: &str, kind: TxKind) {
        if let Some(explorer_url) = ExplorerUrl::from_chain_id(chain_id) {
            eprintln!("{kind}: {}", explorer_url.tx_url(tx_hash));
        } else {
            eprintln!("{kind} tx hash: {tx_hash}");
        }
    }

    /// Broadcast `transaction` through the configured gateway.
    ///
    /// Returns the transaction hash reported by the gateway. On success, logs the hash and
    /// prints its explorer URL when `transaction.chain_id` is supported; otherwise prints the
    /// hash. On failure, logs and prints the gateway error before returning it, labelled with `kind`.
    pub async fn broadcast_transaction(
        &self,
        transaction: &Transaction,
        kind: TxKind,
    ) -> Result<String, GatewayError> {
        let result = self.proxy().request(SendTxRequest(transaction)).await;
        match result {
            Ok(tx_hash) => {
                log::info!("{kind} tx hash: {tx_hash}");
                Self::print_tx_url(&tx_hash, &transaction.chain_id, kind);
                Ok(tx_hash)
            }
            Err(err) => {
                eprintln!("{kind} error: {err}");
                log::error!("{kind} error: {err}");
                Err(err)
            }
        }
    }

    /// Signs `transaction`, then dispatches it, expecting success (see [`Self::dispatch_and_check`]).
    pub async fn sign_and_dispatch(
        &mut self,
        mut transaction: Transaction,
    ) -> InteractorResult<TxResponse> {
        self.sign_tx(&mut transaction)?;
        let tx_response = self
            .dispatch_and_check(&transaction, TxKind::Other, Some(&TxExpect::ok()))
            .await?;
        Ok(tx_response)
    }

    /// Simulates `transaction` on the gateway, then prints and logs the result.
    ///
    /// A simulation that fails or runs out of gas is still an `Ok` [`GasResult`];
    /// the error is for when the gateway could not run it.
    pub(crate) async fn simulate_tx_gas(
        &self,
        transaction: &Transaction,
        kind: TxKind,
    ) -> Result<GasResult, DispatchError> {
        let gas_result = self
            .proxy()
            .request(SimulateTxRequest(transaction))
            .await
            .map_err(|err| DispatchError::gateway(format!("simulate the {kind}"), err))?;
        eprintln!("Gas simulation for the {kind}: {gas_result}.");
        log::info!("Gas simulation for the {kind}: {gas_result}.");
        Ok(gas_result)
    }

    /// If `gas_limit` is the simulate-gas marker, replaces it with the simulated gas
    /// (in both the step and the transaction), then signs the transaction again.
    pub(crate) async fn apply_simulated_gas(
        &self,
        transaction: &mut Transaction,
        gas_limit: &mut U64Value,
        kind: TxKind,
    ) -> InteractorResult<()> {
        if !SimulateGas::is_mandos_simulate_gas_marker(gas_limit) {
            return Ok(());
        }

        let gas = self.set_simulated_gas(transaction, kind).await?;
        *gas_limit = gas.into();
        Ok(())
    }

    /// Signs `transaction`, simulates it, then sets its gas limit to the simulated gas plus 10%,
    /// and signs it again. Returns the new gas limit.
    ///
    /// For transactions built outside the scenario steps; [`Self::sign_and_dispatch`] signs again,
    /// which changes nothing.
    pub async fn sign_with_simulated_gas(
        &self,
        transaction: &mut Transaction,
        kind: TxKind,
    ) -> InteractorResult<u64> {
        self.sign_tx(transaction)?;
        self.set_simulated_gas(transaction, kind).await
    }

    /// Simulates the signed `transaction`, sets its gas limit to the simulated gas plus 10%,
    /// then signs it again, because the gas changed.
    async fn set_simulated_gas(
        &self,
        transaction: &mut Transaction,
        kind: TxKind,
    ) -> InteractorResult<u64> {
        let sim_result = self.simulate_tx_gas(transaction, kind).await?;
        let Some(sim_gas) = sim_result.gas_used() else {
            return Err(DispatchError::Simulate(sim_result).into());
        };
        let gas = SimulateGas::adjust_simulated_gas(sim_gas);
        transaction.gas_limit = gas;
        self.sign_tx(transaction)?;
        Ok(gas)
    }

    /// Master method of the dispatch algorithm: what happens to a signed transaction,
    /// according to `self.dispatch_settings`.
    ///
    /// 1. Not sending: write the transaction, return [`DispatchError::Interrupted`].
    /// 2. Check that the transaction is ready to be broadcast.
    /// 3. Save the output file (before sending), so that the signed tx survives a broadcast failure.
    /// 4. Broadcast, then record the sent nonce, so the next transaction does not reuse it while this one is pending.
    /// 5. Not waiting for the result: save the output file with the hash, return `Interrupted`.
    /// 6. Wait for the result. If the gateway polling gives up, the outcome is unknown: `ResultTimeout`.
    /// 7. Save the output file (after sending), with the hash and the result.
    ///    This also happens if waiting failed, so that the hash is not lost.
    /// 8. Parse the result ([`DispatchError::InvalidResponse`] if it cannot be decoded),
    ///    report it, if `settings.report` says so, and return the response,
    ///    which is not checked: that is up to the caller.
    ///
    /// The callers (`sc_call_dispatch`, `sc_deploy_dispatch`, `transfer_dispatch`, the CLI) run the steps
    /// around it: build, nonce, sign, gas simulation, mock state update before, expectation check
    /// ([`Self::dispatch_and_check`]) and result handling after.
    pub(crate) async fn dispatch_signed_tx(
        &mut self,
        transaction: &Transaction,
        kind: TxKind,
    ) -> Result<TxResponse, DispatchError> {
        let settings = self.dispatch_settings.clone();
        let mut output =
            TxOutputFile::from_transaction(transaction.clone()).map_err(std::io::Error::other)?;

        // 1
        let Some(send) = &settings.send else {
            output.save_output(&settings.output)?;
            return Err(self.interrupted(None));
        };

        // 2
        check_ready_to_send(transaction)?;

        // 3
        if matches!(settings.output, TxOutputTarget::File(_)) {
            output.write_output(&settings.output)?;
        }

        // 4
        let tx_hash = self
            .broadcast_transaction(transaction, kind)
            .await
            .map_err(|err| DispatchError::gateway(format!("broadcast the {kind}"), err))?;
        output.emitted_transaction_hash = tx_hash.clone();
        self.record_sent_nonce(transaction);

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
        let (tx_on_network, return_code) = wait_result?;
        let tx_hash = output.emitted_transaction_hash.clone();
        let tx_response = network_response::parse_tx_response(tx_on_network, return_code)
            .map_err(|error| DispatchError::InvalidResponse { tx_hash, error })?;
        if settings.report == TxReport::Results {
            print_tx_results(&tx_response);
        }
        Ok(tx_response)
    }

    /// Dispatches a signed transaction, then checks the response against `expect`.
    ///
    /// The part of the algorithm that is the same for SC calls, deploys, transfers and the CLI.
    /// A failed transaction is an error, unless `expect` says otherwise.
    /// See `dispatch_signed_tx` for the steps.
    pub async fn dispatch_and_check(
        &mut self,
        transaction: &Transaction,
        kind: TxKind,
        expect: Option<&TxExpect>,
    ) -> Result<TxResponse, DispatchError> {
        let tx_response = self.dispatch_signed_tx(transaction, kind).await?;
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

    /// The transaction result, as retrieved from the network.
    ///
    /// When polling gives up, `retrieve_tx_on_network` returns a made-up failed transaction
    /// with `ReturnCode::NetworkTimeout`. That is not an execution result, so it becomes `ResultTimeout`.
    async fn wait_for_tx_result(
        &self,
        tx_hash: String,
    ) -> Result<(ApiTransactionResult, ReturnCode), DispatchError> {
        if self.use_chain_simulator {
            self.proxy()
                .request(ChainSimulatorGenerateBlocksRequest::until_tx_processed(
                    &tx_hash,
                ))
                .await
                .map_err(|err| {
                    DispatchError::gateway(
                        format!("generate blocks until transaction {tx_hash} is processed"),
                        err,
                    )
                })?;
        }
        self.retrieve_tx_result(tx_hash).await
    }

    /// The transaction result, as retrieved from the network, without generating blocks first.
    ///
    /// A polling timeout is [`DispatchError::ResultTimeout`], see [`Self::wait_for_tx_result`].
    pub(crate) async fn retrieve_tx_result(
        &self,
        tx_hash: String,
    ) -> Result<(ApiTransactionResult, ReturnCode), DispatchError> {
        let (mut tx_on_network, return_code) =
            retrieve_tx_on_network(self.proxy(), tx_hash.clone())
                .await
                .map_err(|err| {
                    DispatchError::gateway(
                        format!("retrieve the result of transaction {tx_hash}"),
                        err,
                    )
                })?;
        if return_code == ReturnCode::NetworkTimeout {
            return Err(DispatchError::ResultTimeout { tx_hash });
        }
        // the gateway may omit it, but it is known from the broadcast
        tx_on_network.hash.get_or_insert(tx_hash);
        Ok((tx_on_network, return_code))
    }
}

fn check_ready_to_send(transaction: &Transaction) -> Result<(), DispatchError> {
    if transaction.signature.is_none() {
        return Err(DispatchError::InvalidTx(InvalidTx::MissingSignature));
    }
    if transaction.relayer.is_some() && transaction.relayer_signature.is_none() {
        return Err(DispatchError::InvalidTx(InvalidTx::MissingRelayerSignature));
    }
    Ok(())
}

pub(crate) fn print_tx_results(tx_response: &multiversx_sc_scenario::scenario_model::TxResponse) {
    if tx_response.tx_error.is_success() {
        eprintln!("Transaction successful.");
    } else {
        eprintln!("Transaction failed: {}", tx_response.tx_error);
    }
    for (index, result) in tx_response.out.iter().enumerate() {
        eprintln!("Result[{index}]: 0x{}", hex::encode(result));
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
