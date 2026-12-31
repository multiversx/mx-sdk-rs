use multiversx_sc_scenario::{
    api::StaticApi,
    imports::{AnnotatedValue, ManagedBuffer, TxGasValue},
};
use multiversx_sdk::gateway::GatewayAsyncService;

use crate::InteractorEnvExec;

use super::simulate_gas_marker::SimulateGas as SimulateGasMarker;

/// A gas limit decided at runtime: either an explicit value, or a simulation before launching
/// the actual transaction (as with the [`SimulateGas`](SimulateGasMarker) marker).
///
/// Useful when the gas limit is optional, e.g. given on the command line:
/// `Option<u64>` converts into it, `None` meaning simulate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GasLimitOrSimulate<GasValue = u64> {
    /// The gas limit, as given.
    ExplicitGas(GasValue),

    /// The gas simulated on the gateway, plus 10%.
    SimulateGas,
}

impl<GasValue> From<Option<GasValue>> for GasLimitOrSimulate<GasValue> {
    fn from(gas_limit: Option<GasValue>) -> Self {
        match gas_limit {
            Some(gas_value) => GasLimitOrSimulate::ExplicitGas(gas_value),
            None => GasLimitOrSimulate::SimulateGas,
        }
    }
}

impl<'w, GatewayProxy, GasValue> AnnotatedValue<InteractorEnvExec<'w, GatewayProxy>, u64>
    for GasLimitOrSimulate<GasValue>
where
    GatewayProxy: GatewayAsyncService + 'w,
    GasValue: TxGasValue<InteractorEnvExec<'w, GatewayProxy>>,
{
    fn annotation(&self, env: &InteractorEnvExec<'w, GatewayProxy>) -> ManagedBuffer<StaticApi> {
        match self {
            GasLimitOrSimulate::ExplicitGas(gas_value) => gas_value.annotation(env),
            GasLimitOrSimulate::SimulateGas => SimulateGasMarker.annotation(env),
        }
    }

    fn to_value(&self, env: &InteractorEnvExec<'w, GatewayProxy>) -> u64 {
        match self {
            GasLimitOrSimulate::ExplicitGas(gas_value) => gas_value.to_value(env),
            GasLimitOrSimulate::SimulateGas => SimulateGasMarker.to_value(env),
        }
    }
}

impl<'w, GatewayProxy, GasValue> TxGasValue<InteractorEnvExec<'w, GatewayProxy>>
    for GasLimitOrSimulate<GasValue>
where
    GatewayProxy: GatewayAsyncService + 'w,
    GasValue: TxGasValue<InteractorEnvExec<'w, GatewayProxy>>,
{
}
