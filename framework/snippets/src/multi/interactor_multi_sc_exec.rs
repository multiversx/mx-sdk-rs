use anyhow::anyhow;

use super::InteractorStepRef;
use super::interactor_multi_sc_process::{NextNonces, SenderSet, TxResult, assign_batch_nonce};
use crate::interactor::check_tx_expect;
use crate::sdk::data::transaction::Transaction;
use crate::sdk::gateway::GatewayAsyncService;
use crate::{
    DispatchError, InteractorBase, InteractorError, InteractorResult, StepBuffer, TxBatchResults,
    TxDispatchSettings, TxOutputTarget, TxSendSettings, network_response,
};

impl<GatewayProxy> InteractorBase<GatewayProxy>
where
    GatewayProxy: GatewayAsyncService,
{
    /// Broadcasts all transactions in the buffer and waits for their results.
    ///
    /// Fails as a whole, with nothing sent, if the dispatch settings are not the batch ones
    /// (batches are always sent and awaited, and never written out), if a sender nonce cannot
    /// be retrieved, or if a transaction cannot be signed. Also fails as a whole if a broadcast
    /// fails: the later transactions are not sent, and the error lists the ones already sent.
    ///
    /// After broadcasting, each transaction has its own result, in the order of the buffer:
    /// its response could not be retrieved or decoded, or it did not meet its step's expectation
    /// (by default: success), like a single transaction ([`DispatchError::TxFailed`]).
    /// The response is saved in the step only if it meets the expectation.
    /// [`TxBatchResults::combine`] turns the per-transaction results into one error.
    pub async fn try_multi_sc_exec(
        &mut self,
        mut buffer: StepBuffer<'_>,
    ) -> InteractorResult<TxBatchResults<()>> {
        check_batch_dispatch_settings(&self.dispatch_settings)?;

        for step in buffer.refs.iter_mut() {
            step.run_step(&mut self.pre_runners);
        }

        let senders = retrieve_senders(buffer.refs.as_slice());
        let mut next_nonces = self.resolve_senders_nonces(senders).await?;

        let txs = self.retrieve_txs(&mut buffer, &mut next_nonces)?;
        let results = self.process_txs(&txs).await?;

        let outcomes = buffer
            .refs
            .iter_mut()
            .zip(results)
            .map(|(step, result)| self.apply_tx_result(step, result))
            .collect();
        Ok(TxBatchResults::new(outcomes))
    }

    /// Broadcasts all transactions in the buffer and waits for their results.
    ///
    /// # Panics
    ///
    /// Panics if the batch, or any of its transactions, fails; the message lists all the failed
    /// transactions. See [`Self::try_multi_sc_exec`].
    pub async fn multi_sc_exec(&mut self, buffer: StepBuffer<'_>) {
        self.try_multi_sc_exec(buffer)
            .await
            .and_then(|results| Ok(results.combine()?))
            .unwrap_or_else(|err| panic!("{err}"));
    }

    /// Checks the response against the step expectation, then saves it in the step and runs the
    /// post-runners. Like a single transaction, a response that fails the check is not saved.
    fn apply_tx_result(
        &mut self,
        step: &mut InteractorStepRef<'_>,
        result: TxResult,
    ) -> Result<(), DispatchError> {
        let (tx_on_network, return_code) = result?;
        // always set, by `retrieve_tx_result`
        let tx_hash = tx_on_network.hash.clone().unwrap_or_default();
        let tx_response = network_response::parse_tx_response(tx_on_network, return_code)
            .map_err(|error| DispatchError::InvalidResponse { tx_hash, error })?;
        check_tx_expect(step.expect(), &tx_response)?;
        step.set_response(tx_response);
        step.run_step(&mut self.post_runners);
        Ok(())
    }

    fn retrieve_txs(
        &mut self,
        buffer: &mut StepBuffer<'_>,
        next_nonces: &mut NextNonces,
    ) -> InteractorResult<Vec<Transaction>> {
        let mut txs = Vec::new();
        for sc_call_step in &mut buffer.refs {
            let mut transaction = sc_call_step.to_transaction(self);
            assign_batch_nonce(&mut transaction, next_nonces);
            self.sign_tx(&mut transaction)?;
            txs.push(transaction);
        }
        Ok(txs)
    }
}

/// Rejects the settings that batches cannot honor: no sending, not waiting, or writing the output.
///
/// The report setting is ignored: batches print nothing about the results.
fn check_batch_dispatch_settings(settings: &TxDispatchSettings) -> InteractorResult<()> {
    let sends_and_waits = settings.send == Some(TxSendSettings { wait_result: true });
    let not_written = settings.output == TxOutputTarget::NotWritten;
    if sends_and_waits && not_written {
        return Ok(());
    }
    Err(InteractorError::Setup(anyhow!(
        "transaction batches are always sent and awaited, and never written out; \
         the interactor's dispatch settings ask for something else: {settings:?}"
    )))
}

fn retrieve_senders(sc_call_steps: &[InteractorStepRef]) -> SenderSet {
    let mut senders = SenderSet::new();

    for sc_call_step in sc_call_steps {
        let sender_address = &sc_call_step.sender_address().value;
        senders.insert(sender_address.clone());
    }
    senders
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TxReport;

    #[test]
    fn batch_accepts_default_settings() {
        check_batch_dispatch_settings(&TxDispatchSettings::default()).unwrap();
    }

    #[test]
    fn batch_ignores_report() {
        check_batch_dispatch_settings(&TxDispatchSettings {
            report: TxReport::Results,
            ..Default::default()
        })
        .unwrap();
    }

    fn assert_rejected(settings: TxDispatchSettings) {
        let err = check_batch_dispatch_settings(&settings).unwrap_err();
        assert!(
            err.to_string()
                .starts_with("transaction batches are always sent and awaited"),
            "{err}"
        );
    }

    #[test]
    fn batch_rejects_not_sending() {
        assert_rejected(TxDispatchSettings {
            send: None,
            ..Default::default()
        });
    }

    #[test]
    fn batch_rejects_not_waiting() {
        assert_rejected(TxDispatchSettings {
            send: Some(TxSendSettings { wait_result: false }),
            ..Default::default()
        });
    }

    #[test]
    fn batch_rejects_output() {
        assert_rejected(TxDispatchSettings {
            output: TxOutputTarget::Stdout,
            ..Default::default()
        });
    }
}
