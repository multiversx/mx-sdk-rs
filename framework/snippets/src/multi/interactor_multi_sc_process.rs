use crate::sdk::data::transaction::{ApiTransactionResult, Transaction};
use crate::{InteractorBase, Sender, multiversx_sc::types::Address};
use futures::future::join_all;
use multiversx_sc_scenario::imports::ReturnCode;
use multiversx_sdk::gateway::{GatewayAsyncService, SendTxRequest};
use multiversx_sdk::retrieve_tx_on_network;
use std::collections::{HashMap, HashSet};

pub(crate) type Txs = Vec<Transaction>;
pub(crate) type SenderSet = HashSet<Address>;

/// The next nonce to assign to each sender, while building a batch.
pub(crate) type NextNonces = HashMap<Address, u64>;

impl<GatewayProxy> InteractorBase<GatewayProxy>
where
    GatewayProxy: GatewayAsyncService,
{
    /// The first nonce of each sender in the batch.
    pub(crate) async fn resolve_senders_nonces(&mut self, senders: SenderSet) -> NextNonces {
        let mut next_nonces = NextNonces::new();
        for sender_address in senders {
            let nonce = self
                .resolve_tx_nonce(&sender_address)
                .await
                .unwrap_or_else(|err| panic!("{err}"));
            next_nonces.insert(sender_address, nonce);
        }
        next_nonces
    }

    pub(crate) async fn process_txs(
        &mut self,
        txs: Vec<Transaction>,
    ) -> Vec<(ApiTransactionResult, ReturnCode)> {
        let mut tx_hashes = Vec::new();
        for tx in &txs {
            let tx_hash = self
                .proxy()
                .request(SendTxRequest(tx))
                .await
                .expect("failed to send transaction");
            self.record_sent_nonce(tx);

            eprintln!("process tx hash: {tx_hash} with nonce: {}", tx.nonce);
            tx_hashes.push(tx_hash);
        }

        let futures = tx_hashes
            .into_iter()
            .map(|tx_hash| retrieve_tx_on_network(self.proxy(), tx_hash));

        self.generate_blocks(4).await.unwrap();
        join_all(futures)
            .await
            .into_iter()
            .map(|r| r.expect("failed to fetch transaction result"))
            .collect()
    }
}

/// Assigns the sender's next nonce in the batch, then signs.
pub(crate) fn set_nonce_and_sign_tx(
    transaction: &mut Transaction,
    sender: &Sender,
    next_nonces: &mut NextNonces,
) {
    let next_nonce = next_nonces
        .get_mut(&sender.address)
        .expect("sender nonce not resolved");
    transaction.nonce = *next_nonce;
    *next_nonce += 1;

    let signature = sender
        .wallet
        .sign_tx(&*transaction)
        .expect("failed to sign transaction");
    transaction.signature = Some(signature);
}
