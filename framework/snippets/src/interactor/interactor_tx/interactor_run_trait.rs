use multiversx_sc_scenario::{ScenarioTxEnvData, imports::InterpreterContext};
use multiversx_sdk::{
    chain_core::types::GasResult, data::transaction::Transaction, gateway::GatewayAsyncService,
};

use std::future::Future;

use crate::{InteractorBase, InteractorError, InteractorResult};

impl<GatewayProxy> InteractorBase<GatewayProxy>
where
    GatewayProxy: GatewayAsyncService,
{
    /// Creates a new [`ScenarioTxEnvData`] initialized with the interactor's current working
    /// directory as the interpreter context. Both `tx_id` and `tx_hash` are left unset and
    /// are expected to be populated later during transaction execution.
    pub(crate) fn new_env_data(&self) -> ScenarioTxEnvData {
        ScenarioTxEnvData {
            interpreter_context: InterpreterContext::new().with_dir(self.current_dir.clone()),
            tx_id: None,
            tx_hash: None,
            relayer: None,
        }
    }
}

/// Trait for interactor steps that can be prepared for asynchronous execution.
///
/// This trait exists for backwards compatibility only. Since version 0.54.0, calling
/// `.prepare_async()` is no longer required — `.run()` can be invoked directly on the
/// transaction step.
pub trait InteractorPrepareAsync {
    /// The prepared executor type returned by [`prepare_async`](Self::prepare_async).
    type Exec;

    #[deprecated(
        since = "0.54.0",
        note = "Calling `.prepare_async()` no longer necessary, `.run()` can be called directly."
    )]
    /// Prepares the transaction step for asynchronous execution.
    ///
    /// Deprecated since 0.54.0. Use `.run()` directly instead.
    fn prepare_async(self) -> Self::Exec;
}

/// Trait for interactor transactions and queries that can be run against a live gateway.
///
/// Implementors provide [`try_run`](Self::try_run); [`run`](Self::run) is the same, but panics on error.
pub trait InteractorRunAsync: Sized {
    /// The value produced by the result handlers.
    type Result;

    /// Runs the transaction or query, returning the handled result, or an error.
    ///
    /// A transaction is signed, then written and/or sent, according to the interactor's
    /// [`dispatch_settings`](InteractorBase::dispatch_settings). If, according to these settings,
    /// it was only written, or sent without waiting for its result, the error is
    /// [`DispatchError::Interrupted`](crate::DispatchError::Interrupted), wrapped in [`InteractorError::Dispatch`].
    fn try_run(self) -> impl Future<Output = InteractorResult<Self::Result>>;

    /// Same as [`try_run`](Self::try_run), but panics on error.
    fn run(self) -> impl Future<Output = Self::Result> {
        async { self.try_run().await.unwrap_or_else(|err| panic!("{err}")) }
    }
}

/// Trait for interactor steps that can be converted into a plain SDK [`Transaction`].
///
/// Not implemented for VM queries, which do not produce blockchain transactions.
pub trait InteractorIntoSdkTransaction {
    /// Converts the transaction step into a plain SDK [`Transaction`] without broadcasting it.
    ///
    /// Useful for inspecting or signing the transaction externally before submission.
    fn into_sdk_transaction(self) -> Transaction;
}

/// Trait for interactor transactions that support gas estimation via the gateway simulation endpoint.
///
/// Implementors provide [`try_simulate_gas`](Self::try_simulate_gas); [`simulate_gas`](Self::simulate_gas)
/// is the same, but panics on error.
pub trait InteractorSimulateGasAsync: Sized {
    /// Simulates the transaction on the gateway and returns the estimated gas units required.
    ///
    /// Resolves to [`GasResult::GasUsed`] with the gas estimate,
    /// [`GasResult::OutOfGas`] if the simulated transaction runs out of gas,
    /// or [`GasResult::Failed`] with the error message if it fails for any other reason.
    /// No actual state changes are committed to the network.
    ///
    /// The error is for when the gateway could not run the simulation.
    fn try_simulate_gas(self) -> impl Future<Output = InteractorResult<GasResult>>;

    /// Same as [`try_simulate_gas`](Self::try_simulate_gas), but panics on error.
    fn simulate_gas(self) -> impl Future<Output = GasResult> {
        async {
            self.try_simulate_gas()
                .await
                .unwrap_or_else(|err| panic!("{err}"))
        }
    }
}
