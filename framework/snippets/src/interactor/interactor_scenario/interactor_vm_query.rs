#![allow(deprecated)]

use crate::{InteractorBase, InteractorError};
use multiversx_sc_scenario::{
    imports::ReturnCode,
    mandos_system::ScenarioRunner,
    scenario_model::{ScQueryStep, TxResponse, TxResponseStatus},
};
use multiversx_sdk::data::vm::VMQueryInput;
use multiversx_sdk::gateway::{GatewayAsyncService, VMQueryRequest};

impl<GatewayProxy> InteractorBase<GatewayProxy>
where
    GatewayProxy: GatewayAsyncService,
{
    /// Runs the VM query on the gateway and saves the response in the step.
    ///
    /// A query that runs and fails is saved as a response with an error status,
    /// for the result handlers to process. The error is for when the gateway could not run it.
    pub async fn perform_sc_query(
        &mut self,
        step: &mut ScQueryStep,
    ) -> Result<(), InteractorError> {
        let hrp = self.network_config().address_hrp;

        let sc_address = step.tx.to.to_address().to_bech32(hrp);
        let req = VMQueryInput {
            sc_address,
            func_name: step.tx.function.clone(),
            args: step
                .tx
                .arguments
                .iter()
                .map(|arg| hex::encode(&arg.value))
                .collect(),
        };
        let result = self
            .proxy()
            .request(VMQueryRequest(&req))
            .await
            .map_err(|err| {
                InteractorError::gateway(
                    format!("run the VM query {} on {}", req.func_name, req.sc_address),
                    err,
                )
            })?;

        if result.data.is_ok() {
            let raw_results = result
                .data
                .return_data_base64_decode()
                .map_err(InteractorError::Query)?;
            step.save_response(TxResponse::from_raw_results(raw_results));
        } else {
            log::error!(
                "VM query error, code: {}, message: {}",
                result.data.return_code,
                result.data.return_message
            );
            step.save_response(TxResponse {
                tx_error: TxResponseStatus {
                    status: ReturnCode::VMQueryError,
                    message: result.data.return_message.clone(),
                },
                ..Default::default()
            })
        }

        self.pre_runners.run_sc_query_step(step);
        self.post_runners.run_sc_query_step(step);
        Ok(())
    }
}
