use crate::{InteractorBase, InteractorError, TxKind};
use multiversx_sc_scenario::{
    scenario::ScenarioRunner,
    scenario_model::{TransferStep, TxExpect},
};
use multiversx_sdk::{
    chain_core::types::GasResult, data::transaction::Transaction, gateway::GatewayAsyncService,
};

impl<GatewayProxy> InteractorBase<GatewayProxy>
where
    GatewayProxy: GatewayAsyncService,
{
    /// Dispatches the transfer according to `self.dispatch_settings`, panics on any error.
    ///
    /// Returns the transaction hash.
    pub async fn transfer(&mut self, transfer_step: TransferStep) -> String {
        self.transfer_dispatch(&transfer_step)
            .await
            .unwrap_or_else(|err| panic!("transfer: {err}"))
    }

    /// Signs the transfer, then writes and/or sends it, according to `self.dispatch_settings`.
    ///
    /// If the result is awaited, the transfer is expected to succeed. Returns the transaction hash.
    pub async fn transfer_dispatch(
        &mut self,
        transfer_step: &TransferStep,
    ) -> Result<String, InteractorError> {
        let transaction = self.transfer_to_blockchain_signed_tx(transfer_step).await?;

        if self.is_sending() {
            self.pre_runners.run_transfer_step(transfer_step);
        }

        let tx_response = self
            .dispatch_and_check(&transaction, TxKind::Transfer, Some(&TxExpect::ok()))
            .await?;

        self.post_runners.run_transfer_step(transfer_step);

        Ok(tx_response.tx_hash.map(hex::encode).unwrap_or_default())
    }

    /// Simulates the transfer on the gateway.
    ///
    /// A failed simulation is still `Ok`; the error means the gateway could not run it.
    pub async fn simulate_gas_transfer(
        &mut self,
        transfer_step: TransferStep,
    ) -> Result<GasResult, InteractorError> {
        let transaction = self
            .transfer_to_blockchain_signed_tx(&transfer_step)
            .await?;
        let gas_result = self.simulate_tx_gas(&transaction, TxKind::Transfer).await?;
        Ok(gas_result)
    }

    async fn transfer_to_blockchain_signed_tx(
        &mut self,
        transfer_step: &TransferStep,
    ) -> Result<Transaction, InteractorError> {
        let mut transaction = self.tx_call_to_blockchain_tx(&transfer_step.tx.to_tx_call());
        self.set_tx_nonce(&mut transaction).await?;
        self.sign_tx(&mut transaction)?;

        Ok(transaction)
    }
}
