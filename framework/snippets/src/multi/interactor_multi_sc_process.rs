use crate::sdk::data::transaction::{ApiTransactionResult, Transaction};
use crate::{DispatchError, InteractorBase, InteractorResult, multiversx_sc::types::Address};
use futures::future::join_all;
use multiversx_sc_scenario::imports::ReturnCode;
use multiversx_sdk::gateway::{GatewayAsyncService, SendTxRequest};
use std::collections::{HashMap, HashSet};

pub(crate) type SenderSet = HashSet<Address>;

/// The next nonce to assign to each sender, while building a batch.
pub(crate) type NextNonces = HashMap<Address, u64>;

/// The result of one transaction of a batch, as retrieved from the network.
pub(crate) type TxResult = Result<(ApiTransactionResult, ReturnCode), DispatchError>;

impl<GatewayProxy> InteractorBase<GatewayProxy>
where
    GatewayProxy: GatewayAsyncService,
{
    /// The first nonce of each sender in the batch.
    pub(crate) async fn resolve_senders_nonces(
        &mut self,
        senders: SenderSet,
    ) -> Result<NextNonces, DispatchError> {
        let mut next_nonces = NextNonces::new();
        for sender_address in senders {
            let nonce = self.resolve_tx_nonce(&sender_address).await?;
            next_nonces.insert(sender_address, nonce);
        }
        Ok(next_nonces)
    }

    /// Broadcasts the transactions in order, then waits for all their results.
    ///
    /// A failed broadcast stops the batch: the later transactions are not sent, and the error
    /// lists the hashes of the ones already sent. After broadcasting, each transaction has its
    /// own result.
    pub(crate) async fn process_txs(
        &mut self,
        txs: &[Transaction],
    ) -> InteractorResult<Vec<TxResult>> {
        let mut tx_hashes = Vec::new();
        for (index, tx) in txs.iter().enumerate() {
            let tx_hash = self
                .proxy()
                .request(SendTxRequest(tx))
                .await
                .map_err(|err| {
                    DispatchError::gateway(broadcast_action(index, txs.len(), &tx_hashes), err)
                })?;
            self.record_sent_nonce(tx);

            eprintln!("process tx hash: {tx_hash} with nonce: {}", tx.nonce);
            tx_hashes.push(tx_hash);
        }

        self.generate_blocks(4).await?;

        let futures = tx_hashes
            .into_iter()
            .map(|tx_hash| self.retrieve_tx_result(tx_hash));
        Ok(join_all(futures).await)
    }
}

/// Describes the broadcast of the transaction at `index`, for the error message.
fn broadcast_action(index: usize, total: usize, already_sent: &[String]) -> String {
    let mut action = format!(
        "broadcast transaction {} of {total} in the batch",
        index + 1
    );
    if !already_sent.is_empty() {
        action.push_str(&format!(" (already sent: {})", already_sent.join(", ")));
    }
    action
}

/// Assigns the sender's next nonce in the batch.
pub(crate) fn assign_batch_nonce(transaction: &mut Transaction, next_nonces: &mut NextNonces) {
    // the nonces are resolved for all the senders of the batch before building the transactions
    let next_nonce = next_nonces
        .get_mut(transaction.sender.as_address())
        .expect("sender nonce not resolved");
    transaction.nonce = *next_nonce;
    *next_nonce += 1;
}
