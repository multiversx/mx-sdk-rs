//! When the gateway polling gives up, the outcome of a sent transaction is unknown.
//! The dispatch must report that, and not a made-up failed transaction.

use multiversx_sc_snippets::{
    DispatchError, InteractorBase, TxKind,
    sdk::{
        data::transaction::Transaction,
        gateway::{GatewayAsyncService, GatewayRequest},
    },
};

const TX_HASH: &str = "a1b2c3";

/// Answers the network config and the broadcast; every status poll fails, as in a gateway outage.
struct OutageGateway;

impl GatewayAsyncService for OutageGateway {
    type Instant = ();

    fn from_uri(_uri: &str) -> Self {
        OutageGateway
    }

    async fn request<G>(&self, request: G) -> anyhow::Result<G::Result>
    where
        G: GatewayRequest,
    {
        let json = match request.get_endpoint().as_str() {
            "network/config" => serde_json::json!({
                "error": "", "code": "successful",
                "data": { "config": {
                    "erd_chain_id": "local-testnet", "erd_denomination": 18,
                    "erd_gas_per_data_byte": 1500, "erd_latest_tag_software_version": "",
                    "erd_meta_consensus_group_size": 1, "erd_min_gas_limit": 50000,
                    "erd_min_gas_price": 1000000000, "erd_min_transaction_version": 1,
                    "erd_num_metachain_nodes": 1, "erd_num_nodes_in_shard": 1,
                    "erd_num_shards_without_meta": 1, "erd_round_duration": 6000,
                    "erd_shard_consensus_group_size": 1, "erd_start_time": 0
                }}
            }),
            "transaction/send" => serde_json::json!({
                "error": "", "code": "successful", "data": { "txHash": TX_HASH }
            }),
            endpoint => anyhow::bail!("gateway unavailable: {endpoint}"),
        };
        request.process_json(serde_json::from_value(json)?)
    }

    async fn sleep(&self, _millis: u64) {}

    fn now(&self) -> Self::Instant {}

    fn elapsed_seconds(&self, _instant: &Self::Instant) -> f32 {
        0.0
    }
}

fn signed_transaction() -> Transaction {
    let alice = "erd1qyu5wthldzr8wx5c9ucg8kjagg0jfs53s8nr3zpz3hypefsdd8ssycr6th";
    serde_json::from_value(serde_json::json!({
        "nonce": 0, "value": "0", "receiver": alice, "sender": alice,
        "gasPrice": 1000000000, "gasLimit": 50000,
        "signature": "00".repeat(64), "chainID": "local-testnet", "version": 1
    }))
    .unwrap()
}

#[tokio::test]
async fn result_timeout_is_not_a_failed_tx() {
    let interactor = InteractorBase::<OutageGateway>::empty()
        .with_connection("mock")
        .await;

    let result = interactor
        .dispatch_and_check(&signed_transaction(), TxKind::Other, None)
        .await;

    match result {
        Err(DispatchError::ResultTimeout { tx_hash }) => assert_eq!(tx_hash, TX_HASH),
        other => panic!("expected ResultTimeout, got {other:?}"),
    }
}
