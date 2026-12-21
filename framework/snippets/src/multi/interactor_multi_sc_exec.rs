use super::InteractorStepRef;
use super::interactor_multi_sc_process::{NextNonces, SenderSet, Txs, set_nonce_and_sign_tx};
use crate::sdk::data::transaction::Transaction;
use crate::sdk::gateway::GatewayAsyncService;
use crate::{
    InteractorBase, StepBuffer, TxDispatchSettings, TxOutputTarget, TxSendSettings,
    network_response,
};

impl<GatewayProxy> InteractorBase<GatewayProxy>
where
    GatewayProxy: GatewayAsyncService,
{
    /// Broadcasts all transactions in the buffer and waits for their results.
    ///
    /// Batches do not follow the interactor's dispatch settings: they are always sent
    /// and awaited, and never written out. Panics, before anything is sent,
    /// if the settings ask for something else.
    pub async fn multi_sc_exec(&mut self, mut buffer: StepBuffer<'_>) {
        check_batch_dispatch_settings(&self.dispatch_settings);

        for step in buffer.refs.iter_mut() {
            step.run_step(&mut self.pre_runners);
        }

        let senders = retrieve_senders(buffer.refs.as_slice());
        let mut next_nonces = self.resolve_senders_nonces(senders).await;

        let txs = self.retrieve_txs(&mut buffer, &mut next_nonces);
        let results = self.process_txs(txs).await;

        for (i, sc_call_step) in buffer.refs.iter_mut().enumerate() {
            let (tx, return_code) = results.get(i).unwrap().clone();
            let tx_response = network_response::parse_tx_response(tx, return_code)
                .unwrap_or_else(|err| panic!("{err}"));
            sc_call_step.set_response(tx_response);
        }

        for step in buffer.refs.iter_mut() {
            step.run_step(&mut self.post_runners);
        }
    }

    fn retrieve_txs(
        &mut self,
        buffer: &mut StepBuffer<'_>,
        next_nonces: &mut NextNonces,
    ) -> Vec<Transaction> {
        let mut txs = Txs::new();

        for sc_call_step in &mut buffer.refs {
            let mut transaction = sc_call_step.to_transaction(self);
            let sender_address = &sc_call_step.sender_address().value;
            let sender = self
                .sender_map
                .get(sender_address)
                .expect("sender not registered");

            set_nonce_and_sign_tx(&mut transaction, sender, next_nonces);
            txs.push(transaction);
        }
        txs
    }
}

/// Rejects the settings that batches cannot honor: no sending, not waiting, or writing the output.
///
/// The report setting is ignored: batches print nothing about the results.
fn check_batch_dispatch_settings(settings: &TxDispatchSettings) {
    let sends_and_waits = settings.send == Some(TxSendSettings { wait_result: true });
    let not_written = settings.output == TxOutputTarget::NotWritten;
    assert!(
        sends_and_waits && not_written,
        "transaction batches are always sent and awaited, and never written out; \
         the interactor's dispatch settings ask for something else: {settings:?}"
    );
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
        check_batch_dispatch_settings(&TxDispatchSettings::default());
    }

    #[test]
    fn batch_ignores_report() {
        check_batch_dispatch_settings(&TxDispatchSettings {
            report: TxReport::Results,
            ..Default::default()
        });
    }

    #[test]
    #[should_panic(expected = "transaction batches are always sent and awaited")]
    fn batch_rejects_not_sending() {
        check_batch_dispatch_settings(&TxDispatchSettings {
            send: None,
            ..Default::default()
        });
    }

    #[test]
    #[should_panic(expected = "transaction batches are always sent and awaited")]
    fn batch_rejects_not_waiting() {
        check_batch_dispatch_settings(&TxDispatchSettings {
            send: Some(TxSendSettings { wait_result: false }),
            ..Default::default()
        });
    }

    #[test]
    #[should_panic(expected = "transaction batches are always sent and awaited")]
    fn batch_rejects_output() {
        check_batch_dispatch_settings(&TxDispatchSettings {
            output: TxOutputTarget::Stdout,
            ..Default::default()
        });
    }
}
