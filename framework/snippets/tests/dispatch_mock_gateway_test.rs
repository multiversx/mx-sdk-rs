//! Dispatch behaviour that depends on the gateway responses, against a mock gateway.

use std::cell::{Cell, RefCell};

use multiversx_sc_snippets::{
    ChainSimulatorOutcome, DispatchError, InteractorBase, InteractorError, InteractorResult,
    SigningError, StepBuffer, TxDispatchSettings, TxSendSettings,
    imports::{ScCallStep, TxExpect},
    sdk::{
        data::transaction::Transaction,
        gateway::{GatewayAsyncService, GatewayError, GatewayRequest},
        wallet::Wallet,
    },
    test_wallets,
};

const TX_HASH: &str = "4c554d060e1b489d403759e445c4a4d80b0daa5a8eceafc7b9093eb8a7dd4b7a";
const ACCOUNT_NONCE: u64 = 5;
const UNREACHABLE: &str = "unreachable";

/// How the mock answers the transaction status polling.
#[derive(Clone, Copy)]
enum Polling {
    /// Every poll fails, as in a gateway outage.
    Outage,
    /// The transaction is executed successfully; its info does not contain the hash.
    SuccessWithoutHash,
    /// The transaction is executed successfully, but one of its log topics is not valid base64.
    SuccessWithInvalidLog,
    /// The transaction is executed, and fails.
    Fail,
}

struct MockGateway {
    /// Created from the [`UNREACHABLE`] URI: every request fails.
    unreachable: bool,
    account_nonce: Cell<u64>,
    polling: Cell<Polling>,
    fail_broadcast: Cell<bool>,
    /// Broadcasts fail once this many transactions were sent.
    fail_broadcast_after: Cell<Option<usize>>,
    fail_account: Cell<bool>,
    owner_address: RefCell<String>,
    sent_nonces: RefCell<Vec<u64>>,
    balance: RefCell<String>,
    /// Account storage, as hex key-value pairs.
    storage: RefCell<serde_json::Value>,
    fail_simulator: Cell<bool>,
    /// Payloads of the set-state requests received.
    set_states: RefCell<Vec<serde_json::Value>>,
}

impl GatewayAsyncService for MockGateway {
    type Instant = ();

    fn from_uri(uri: &str) -> Self {
        MockGateway {
            unreachable: uri == UNREACHABLE,
            account_nonce: Cell::new(ACCOUNT_NONCE),
            polling: Cell::new(Polling::Outage),
            fail_broadcast: Cell::new(false),
            fail_broadcast_after: Cell::new(None),
            fail_account: Cell::new(false),
            owner_address: RefCell::new(String::new()),
            sent_nonces: RefCell::new(Vec::new()),
            balance: RefCell::new("0".to_owned()),
            storage: RefCell::new(serde_json::json!({})),
            fail_simulator: Cell::new(false),
            set_states: RefCell::new(Vec::new()),
        }
    }

    async fn request<G>(&self, request: G) -> Result<G::Result, GatewayError>
    where
        G: GatewayRequest,
    {
        let endpoint = request.get_endpoint();
        if self.unreachable {
            return Err(GatewayError::transport("connection refused"));
        }
        let json = match endpoint.as_str() {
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
            "transaction/send" => {
                let limit_reached = self
                    .fail_broadcast_after
                    .get()
                    .is_some_and(|limit| self.sent_nonces.borrow().len() >= limit);
                if self.fail_broadcast.get() || limit_reached {
                    return Err(GatewayError::rejected("bad_request", "broadcast refused"));
                }
                let tx = serde_json::to_value(request.get_payload()).unwrap();
                self.sent_nonces
                    .borrow_mut()
                    .push(tx["nonce"].as_u64().unwrap());
                serde_json::json!({ "error": "", "code": "successful", "data": { "txHash": TX_HASH } })
            }
            endpoint if endpoint.starts_with("address/") && self.fail_account.get() => {
                return Err(GatewayError::rejected(
                    "internal_issue",
                    "account unavailable",
                ));
            }
            endpoint if endpoint.starts_with("address/") && endpoint.ends_with("/keys") => {
                serde_json::json!({
                    "error": "", "code": "successful",
                    "data": { "pairs": *self.storage.borrow() }
                })
            }
            endpoint if endpoint.starts_with("simulator/") => {
                if self.fail_simulator.get() {
                    return Err(GatewayError::rejected("internal_issue", "simulator down"));
                }
                if endpoint == "simulator/set-state" {
                    let payload = serde_json::to_value(request.get_payload()).unwrap();
                    self.set_states.borrow_mut().push(payload);
                }
                serde_json::json!({ "error": "", "code": "successful", "data": {} })
            }
            endpoint if endpoint.starts_with("address/") => serde_json::json!({
                "error": "", "code": "successful",
                "data": { "account": {
                    "address": endpoint.trim_start_matches("address/"), "nonce": self.account_nonce.get(),
                    "balance": *self.balance.borrow(), "username": "", "code": "",
                    "ownerAddress": *self.owner_address.borrow()
                }}
            }),
            endpoint if endpoint.ends_with("/process-status") => match self.polling.get() {
                Polling::Outage => {
                    return Err(GatewayError::transport(format!(
                        "gateway unavailable: {endpoint}"
                    )));
                }
                Polling::SuccessWithoutHash | Polling::SuccessWithInvalidLog => serde_json::json!({
                    "error": "", "code": "successful",
                    "data": { "status": "success", "reason": "" }
                }),
                Polling::Fail => serde_json::json!({
                    "error": "", "code": "successful",
                    "data": { "status": "fail", "reason": "insufficient funds" }
                }),
            },
            endpoint if endpoint.starts_with("transaction/") => {
                let logs = match self.polling.get() {
                    Polling::SuccessWithInvalidLog => serde_json::json!({
                        "address": test_wallets::alice().to_address().to_bech32_default().to_string(),
                        "events": [{
                            "address": test_wallets::alice().to_address().to_bech32_default().to_string(),
                            "identifier": "someEvent",
                            "topics": ["not base64!"]
                        }]
                    }),
                    Polling::Fail => serde_json::json!({
                        "address": test_wallets::alice().to_address().to_bech32_default().to_string(),
                        "events": [{
                            "address": test_wallets::alice().to_address().to_bech32_default().to_string(),
                            "identifier": "signalError",
                            "topics": ["", "aW5zdWZmaWNpZW50IGZ1bmRz"] // base64("insufficient funds")
                        }]
                    }),
                    _ => serde_json::Value::Null,
                };
                serde_json::json!({
                    "error": "", "code": "successful",
                    "data": { "transaction": {
                        "logs": logs,
                        "type": "normal", "nonce": ACCOUNT_NONCE, "round": 1, "epoch": 1, "value": "0",
                        "receiver": test_wallets::alice().to_address().to_bech32_default().to_string(),
                        "sender": test_wallets::alice().to_address().to_bech32_default().to_string(),
                        "gasPrice": 1000000000, "gasLimit": 50000, "sourceShard": 0,
                        "destinationShard": 0, "processingTypeOnDestination": "MoveBalance",
                        "status": if matches!(self.polling.get(), Polling::Fail) { "fail" } else { "success" }
                    }}
                })
            }
            endpoint => panic!("unexpected request: {endpoint}"),
        };
        let decoded = serde_json::from_value(json)
            .map_err(|err| GatewayError::invalid_json(None, err, "mock response"))?;
        request.process_json(decoded)
    }

    async fn sleep(&self, _millis: u64) {}

    fn now(&self) -> Self::Instant {}

    fn elapsed_seconds(&self, _instant: &Self::Instant) -> f32 {
        0.0
    }
}

async fn mock_interactor() -> InteractorBase<MockGateway> {
    InteractorBase::<MockGateway>::empty()
        .with_connection("mock")
        .await
        .unwrap()
}

fn alice_wallet() -> Wallet {
    test_wallets::alice()
}

fn transfer_from_alice() -> Transaction {
    let alice = alice_wallet().to_address().to_bech32_default();
    serde_json::from_value(serde_json::json!({
        "nonce": 0, "value": "0", "receiver": alice, "sender": alice,
        "gasPrice": 1000000000, "gasLimit": 50000, "chainID": "local-testnet", "version": 1
    }))
    .unwrap()
}

/// Sets the nonce, signs and dispatches a transfer from alice; returns the nonce it got.
async fn dispatch_transfer(interactor: &mut InteractorBase<MockGateway>) -> InteractorResult<u64> {
    let mut tx = transfer_from_alice();
    interactor.set_tx_nonce(&mut tx).await?;
    let nonce = tx.nonce;
    interactor.sign_and_dispatch(tx).await?;
    Ok(nonce)
}

fn not_waiting() -> TxDispatchSettings {
    TxDispatchSettings {
        send: Some(TxSendSettings { wait_result: false }),
        ..Default::default()
    }
}

#[tokio::test]
async fn result_timeout_is_not_a_failed_tx() {
    let mut interactor = mock_interactor().await;
    interactor.register_wallet(alice_wallet()).await;

    match dispatch_transfer(&mut interactor).await {
        Err(InteractorError::Dispatch(DispatchError::ResultTimeout { tx_hash })) => {
            assert_eq!(tx_hash, TX_HASH)
        }
        other => panic!("expected ResultTimeout, got {other:?}"),
    }
}

#[tokio::test]
async fn response_hash_from_broadcast() {
    let mut interactor = mock_interactor().await;
    interactor.register_wallet(alice_wallet()).await;
    interactor.proxy().polling.set(Polling::SuccessWithoutHash);

    let mut tx = transfer_from_alice();
    interactor.set_tx_nonce(&mut tx).await.unwrap();
    let tx_response = interactor.sign_and_dispatch(tx).await.unwrap();

    let tx_hash = tx_response
        .tx_hash
        .expect("the broadcast hash should be filled in");
    assert_eq!(hex::encode(tx_hash.as_bytes()), TX_HASH);
}

/// Transactions not awaited are still pending: the next ones get the next nonces, not the network one.
#[tokio::test]
async fn pending_txs_reserve_nonces() {
    let mut interactor = mock_interactor()
        .await
        .with_dispatch_settings(not_waiting());
    interactor.register_wallet(alice_wallet()).await;

    for _ in 0..3 {
        let err = dispatch_transfer(&mut interactor).await.unwrap_err();
        assert!(err.is_interrupted());
    }

    assert_eq!(
        *interactor.proxy().sent_nonces.borrow(),
        vec![ACCOUNT_NONCE, ACCOUNT_NONCE + 1, ACCOUNT_NONCE + 2]
    );
    assert_eq!(last_sent_nonce(&interactor), Some(ACCOUNT_NONCE + 2));
}

/// Registering the same wallet again does not forget the transactions already sent from it.
#[tokio::test]
async fn re_registering_keeps_last_sent_nonce() {
    let mut interactor = mock_interactor()
        .await
        .with_dispatch_settings(not_waiting());
    interactor.register_wallet(alice_wallet()).await;

    dispatch_transfer(&mut interactor).await.unwrap_err();
    interactor.register_wallet(alice_wallet()).await;
    dispatch_transfer(&mut interactor).await.unwrap_err();

    assert_eq!(
        *interactor.proxy().sent_nonces.borrow(),
        vec![ACCOUNT_NONCE, ACCOUNT_NONCE + 1]
    );
    assert_eq!(last_sent_nonce(&interactor), Some(ACCOUNT_NONCE + 1));
}

/// Once the network nonce is ahead of the last sent one (e.g. other transactions from the same wallet), it is used.
#[tokio::test]
async fn network_nonce_ahead_of_last_sent() {
    let mut interactor = mock_interactor()
        .await
        .with_dispatch_settings(not_waiting());
    interactor.register_wallet(alice_wallet()).await;

    dispatch_transfer(&mut interactor).await.unwrap_err();
    interactor.proxy().account_nonce.set(ACCOUNT_NONCE + 10);
    dispatch_transfer(&mut interactor).await.unwrap_err();

    assert_eq!(
        *interactor.proxy().sent_nonces.borrow(),
        vec![ACCOUNT_NONCE, ACCOUNT_NONCE + 10]
    );
    assert_eq!(last_sent_nonce(&interactor), Some(ACCOUNT_NONCE + 10));
}

#[tokio::test]
async fn unregistered_sender_is_a_signing_error() {
    let mut interactor = mock_interactor().await;

    match dispatch_transfer(&mut interactor).await {
        Err(InteractorError::Signing(SigningError::NotRegistered(address))) => {
            assert_eq!(*address, alice_wallet().to_address().to_bech32_default())
        }
        other => panic!("expected SigningError::NotRegistered, got {other:?}"),
    }
    assert!(interactor.proxy().sent_nonces.borrow().is_empty());
}

#[tokio::test]
async fn nonce_retrieval_failure_is_a_gateway_error() {
    let mut interactor = mock_interactor().await;
    interactor.register_wallet(alice_wallet()).await;
    interactor.proxy().fail_account.set(true);

    let err = dispatch_transfer(&mut interactor).await.unwrap_err();
    match &err {
        InteractorError::Dispatch(DispatchError::Gateway { action, error }) => {
            assert!(action.starts_with("retrieve the nonce of erd1"), "{action}");
            assert!(
                matches!(error, GatewayError::Rejected { code, .. } if code == "internal_issue"),
                "{error}"
            );
        }
        other => panic!("expected a gateway error, got {other:?}"),
    }
}

#[tokio::test]
async fn connection_failure_is_a_gateway_error() {
    let err = InteractorBase::<MockGateway>::empty()
        .with_connection(UNREACHABLE)
        .await
        .err()
        .unwrap();
    match &err {
        InteractorError::Gateway { action, error } => {
            assert_eq!(action, "retrieve the network config from unreachable");
            assert!(matches!(error, GatewayError::Transport(_)), "{error}");
        }
        other => panic!("expected a gateway error, got {other:?}"),
    }
    assert_eq!(
        err.to_string(),
        "failed to retrieve the network config from unreachable: could not reach the gateway: connection refused"
    );
}

#[tokio::test]
async fn account_retrieval_failure_is_a_gateway_error() {
    let interactor = mock_interactor().await;
    interactor.proxy().fail_account.set(true);
    let alice = alice_wallet().to_address();

    let err = interactor.try_get_account(&alice).await.unwrap_err();
    assert!(
        matches!(
            err,
            InteractorError::Gateway {
                error: GatewayError::Rejected { .. },
                ..
            }
        ),
        "{err}"
    );
    assert_eq!(
        err.to_string(),
        format!(
            "failed to retrieve the account of {}: the gateway returned an error (internal_issue): account unavailable",
            alice.to_bech32_default()
        )
    );
}

#[tokio::test]
#[should_panic(expected = "failed to retrieve the account of")]
async fn get_account_panics_on_failure() {
    let interactor = mock_interactor().await;
    interactor.proxy().fail_account.set(true);
    interactor.get_account(&alice_wallet().to_address()).await;
}

#[tokio::test]
async fn registered_owner() {
    let mut interactor = mock_interactor().await;
    let contract = test_wallets::bob().to_address();
    let alice = alice_wallet().to_address().to_bech32_default();

    // no owner
    assert_eq!(
        interactor
            .try_get_registered_owner(&contract)
            .await
            .unwrap(),
        None
    );

    // owner not registered
    *interactor.proxy().owner_address.borrow_mut() = alice.to_string();
    assert_eq!(
        interactor
            .try_get_registered_owner(&contract)
            .await
            .unwrap(),
        None
    );

    // owner registered
    interactor.register_wallet(alice_wallet()).await;
    assert_eq!(
        interactor
            .try_get_registered_owner(&contract)
            .await
            .unwrap(),
        Some(alice)
    );

    // the gateway returns an invalid owner: it cannot be a registered wallet
    *interactor.proxy().owner_address.borrow_mut() = "not-an-address".to_owned();
    assert_eq!(
        interactor
            .try_get_registered_owner(&contract)
            .await
            .unwrap(),
        None
    );
}

/// The transaction was executed, but its result cannot be decoded: the error carries the hash.
#[tokio::test]
async fn undecodable_result_is_an_invalid_response() {
    let mut interactor = mock_interactor().await;
    interactor.register_wallet(alice_wallet()).await;
    interactor
        .proxy()
        .polling
        .set(Polling::SuccessWithInvalidLog);

    match dispatch_transfer(&mut interactor).await {
        Err(InteractorError::Dispatch(DispatchError::InvalidResponse { tx_hash, error })) => {
            assert_eq!(tx_hash, TX_HASH);
            assert_eq!(error.item, "log topic");
            assert_eq!(error.value, "not base64!");
        }
        other => panic!("expected InvalidResponse, got {other:?}"),
    }
}

fn last_sent_nonce(interactor: &InteractorBase<MockGateway>) -> Option<u64> {
    interactor.sender_map[&alice_wallet().to_address()].last_sent_nonce
}

/// Transactions that were not broadcast do not reserve nonces.
#[tokio::test]
async fn unsent_txs_reserve_no_nonce() {
    let mut interactor = mock_interactor()
        .await
        .with_dispatch_settings(TxDispatchSettings {
            send: None,
            ..Default::default()
        });
    interactor.register_wallet(alice_wallet()).await;

    // write only
    assert_eq!(dispatch_transfer(&mut interactor).await.ok(), None);
    assert_eq!(dispatch_transfer(&mut interactor).await.ok(), None);

    // failed broadcast
    interactor.dispatch_settings = not_waiting();
    interactor.proxy().fail_broadcast.set(true);
    let err = dispatch_transfer(&mut interactor).await.unwrap_err();
    assert_eq!(
        err.to_string(),
        "failed to broadcast the transaction: the gateway returned an error (bad_request): broadcast refused"
    );

    interactor.proxy().fail_broadcast.set(false);
    dispatch_transfer(&mut interactor).await.unwrap_err();

    assert_eq!(
        *interactor.proxy().sent_nonces.borrow(),
        vec![ACCOUNT_NONCE]
    );
    assert_eq!(last_sent_nonce(&interactor), Some(ACCOUNT_NONCE));
}

/// Batches start after the last sent nonce, and record their own.
#[tokio::test]
async fn batch_continues_after_last_sent() {
    use multiversx_sc_snippets::imports::Bech32Address;

    let mut interactor = mock_interactor()
        .await
        .with_dispatch_settings(not_waiting());
    let alice: Bech32Address = interactor.register_wallet(alice_wallet()).await.into();

    dispatch_transfer(&mut interactor).await.unwrap_err();

    interactor.dispatch_settings = TxDispatchSettings::default();
    interactor.proxy().polling.set(Polling::SuccessWithoutHash);
    let mut buffer = interactor.homogenous_call_buffer();
    for _ in 0..2 {
        buffer.push_tx(|tx| {
            tx.from(&alice)
                .to(&alice)
                .raw_call("ping")
                .gas(5_000_000u64)
        });
    }
    let _: Vec<()> = buffer.run().await;

    assert_eq!(
        *interactor.proxy().sent_nonces.borrow(),
        vec![ACCOUNT_NONCE, ACCOUNT_NONCE + 1, ACCOUNT_NONCE + 2]
    );
    assert_eq!(last_sent_nonce(&interactor), Some(ACCOUNT_NONCE + 2));
}

async fn mock_simulator() -> InteractorBase<MockGateway> {
    mock_interactor().await.use_chain_simulator(true)
}

fn alice_bech32() -> multiversx_sc_snippets::imports::Bech32Address {
    test_wallets::alice().to_address().to_bech32_default()
}

#[tokio::test]
async fn simulator_failure_is_a_gateway_error() {
    let interactor = mock_simulator().await;
    assert_eq!(
        interactor.generate_blocks(3).await.unwrap(),
        ChainSimulatorOutcome::Done
    );

    interactor.proxy().fail_simulator.set(true);

    let err = interactor.generate_blocks(3).await.unwrap_err();
    assert_eq!(
        err.to_string(),
        "failed to generate 3 blocks: the gateway returned an error (internal_issue): simulator down"
    );

    let err = interactor.set_state(Vec::new()).await.unwrap_err();
    assert!(
        matches!(&err, InteractorError::Gateway { action, .. } if action == "set the state of 0 account(s)"),
        "{err}"
    );
}

#[tokio::test]
async fn simulator_helpers_skip_without_simulator() {
    let interactor = mock_interactor().await;
    interactor.proxy().fail_simulator.set(true);
    assert_eq!(
        interactor.generate_blocks(3).await.unwrap(),
        ChainSimulatorOutcome::NoSimulator
    );
}

const REWARD_KEY_HEX: &str = "454c524f4e44726577617264"; // hex("ELRONDreward")

#[tokio::test]
async fn cumulated_validator_rewards() {
    let interactor = mock_simulator().await;
    let alice = alice_bech32();

    assert_eq!(
        interactor
            .get_cumulated_validator_rewards(&alice)
            .await
            .unwrap(),
        0u32.into()
    );

    *interactor.proxy().storage.borrow_mut() = serde_json::json!({ REWARD_KEY_HEX: "0100" });
    assert_eq!(
        interactor
            .get_cumulated_validator_rewards(&alice)
            .await
            .unwrap(),
        256u32.into()
    );

    *interactor.proxy().storage.borrow_mut() = serde_json::json!({ REWARD_KEY_HEX: "zz" });
    let err = interactor
        .get_cumulated_validator_rewards(&alice)
        .await
        .unwrap_err();
    assert!(matches!(err, InteractorError::InvalidResponse(_)), "{err}");
    assert!(
        err.to_string()
            .starts_with("unexpected gateway response: invalid validator reward value \"zz\""),
        "{err}"
    );

    interactor.proxy().fail_account.set(true);
    let err = interactor
        .get_cumulated_validator_rewards(&alice)
        .await
        .unwrap_err();
    assert!(matches!(err, InteractorError::Gateway { .. }), "{err}");
}

#[tokio::test]
async fn inject_validator_reward() {
    let mut interactor = mock_simulator().await;
    let alice = alice_bech32();
    *interactor.proxy().balance.borrow_mut() = "1000".to_owned();
    *interactor.proxy().storage.borrow_mut() = serde_json::json!({ REWARD_KEY_HEX: "0a" });

    interactor
        .inject_validator_reward(&alice, &5u32.into())
        .await
        .unwrap();
    let set_states = interactor.proxy().set_states.borrow();
    let account = &set_states[0][0];
    assert_eq!(account["balance"], "1005");
    assert_eq!(account["nonce"], ACCOUNT_NONCE);
    assert_eq!(account["pairs"][REWARD_KEY_HEX], "0f");
}

#[tokio::test]
async fn inject_validator_reward_rejects_an_invalid_balance() {
    let mut interactor = mock_simulator().await;
    *interactor.proxy().balance.borrow_mut() = "lots".to_owned();

    let err = interactor
        .inject_validator_reward(&alice_bech32(), &5u32.into())
        .await
        .unwrap_err();
    assert!(
        err.to_string()
            .starts_with("unexpected gateway response: invalid account balance \"lots\""),
        "{err}"
    );
    assert!(interactor.proxy().set_states.borrow().is_empty());
}

/// SC call steps from alice to herself, as a batch would send them.
fn alice_call_steps(count: usize) -> Vec<ScCallStep> {
    let alice = format!("bech32:{}", alice_bech32());
    (0..count)
        .map(|_| {
            ScCallStep::new()
                .from(alice.as_str())
                .to(alice.as_str())
                .function("doSomething")
                .gas_limit(5_000_000u64)
        })
        .collect()
}

#[tokio::test]
async fn batch_success() {
    let mut interactor = mock_interactor().await;
    interactor.register_wallet(alice_wallet()).await;
    interactor.proxy().polling.set(Polling::SuccessWithoutHash);

    let mut steps = alice_call_steps(2);
    let outcomes = interactor
        .try_multi_sc_exec(StepBuffer::from_sc_call_vec(&mut steps))
        .await
        .unwrap();

    assert!(outcomes.iter().all(Result::is_ok), "{outcomes:?}");
    assert!(steps.iter().all(|step| step.response.is_some()));
    assert_eq!(
        *interactor.proxy().sent_nonces.borrow(),
        vec![ACCOUNT_NONCE, ACCOUNT_NONCE + 1]
    );
}

#[tokio::test]
async fn batch_results_are_per_tx() {
    let mut interactor = mock_interactor().await;
    interactor.register_wallet(alice_wallet()).await;
    interactor
        .proxy()
        .polling
        .set(Polling::SuccessWithInvalidLog);

    let mut steps = alice_call_steps(2);
    let outcomes = interactor
        .try_multi_sc_exec(StepBuffer::from_sc_call_vec(&mut steps))
        .await
        .unwrap();

    assert_eq!(outcomes.len(), 2);
    for outcome in outcomes {
        assert!(
            matches!(outcome, Err(DispatchError::InvalidResponse { .. })),
            "{outcome:?}"
        );
    }
}

#[tokio::test]
async fn batch_result_timeout() {
    let mut interactor = mock_interactor().await;
    interactor.register_wallet(alice_wallet()).await;

    let mut steps = alice_call_steps(1);
    let outcomes = interactor
        .try_multi_sc_exec(StepBuffer::from_sc_call_vec(&mut steps))
        .await
        .unwrap();
    assert!(
        matches!(&outcomes[0], Err(DispatchError::ResultTimeout { tx_hash }) if tx_hash == TX_HASH),
        "{outcomes:?}"
    );
}

#[tokio::test]
async fn batch_broadcast_failure_stops_the_batch() {
    let mut interactor = mock_interactor().await;
    interactor.register_wallet(alice_wallet()).await;
    interactor.proxy().fail_broadcast_after.set(Some(1));

    let mut steps = alice_call_steps(3);
    let err = interactor
        .try_multi_sc_exec(StepBuffer::from_sc_call_vec(&mut steps))
        .await
        .unwrap_err();
    assert_eq!(
        err.to_string(),
        format!(
            "failed to broadcast transaction 2 of 3 in the batch (already sent: {TX_HASH}): \
             the gateway returned an error (bad_request): broadcast refused"
        )
    );
    assert_eq!(
        *interactor.proxy().sent_nonces.borrow(),
        vec![ACCOUNT_NONCE]
    );
}

#[tokio::test]
async fn batch_sends_nothing_on_setup_failure() {
    // not registered
    let mut interactor = mock_interactor().await;
    let mut steps = alice_call_steps(2);
    let err = interactor
        .try_multi_sc_exec(StepBuffer::from_sc_call_vec(&mut steps))
        .await
        .unwrap_err();
    assert!(matches!(err, InteractorError::Signing(_)), "{err}");

    // settings a batch cannot honor
    let mut interactor = mock_interactor()
        .await
        .with_dispatch_settings(not_waiting());
    interactor.register_wallet(alice_wallet()).await;
    let err = interactor
        .try_multi_sc_exec(StepBuffer::from_sc_call_vec(&mut steps))
        .await
        .unwrap_err();
    assert!(matches!(err, InteractorError::Setup(_)), "{err}");

    assert!(interactor.proxy().sent_nonces.borrow().is_empty());
}

#[tokio::test]
#[should_panic(expected = "was sent, but its result could not be retrieved")]
async fn multi_sc_exec_panics_on_a_failed_tx() {
    let mut interactor = mock_interactor().await;
    interactor.register_wallet(alice_wallet()).await;

    let mut steps = alice_call_steps(1);
    interactor
        .multi_sc_exec(StepBuffer::from_sc_call_vec(&mut steps))
        .await;
}

#[tokio::test]
async fn batch_failed_tx_is_checked_against_the_expectation() {
    let mut interactor = mock_interactor().await;
    interactor.register_wallet(alice_wallet()).await;
    interactor.proxy().polling.set(Polling::Fail);

    let mut steps = alice_call_steps(2);
    steps[1].expect = Some(TxExpect::err(4, "str:insufficient funds"));
    let outcomes = interactor
        .try_multi_sc_exec(StepBuffer::from_sc_call_vec(&mut steps))
        .await
        .unwrap();

    // no expectation: success expected
    assert!(
        matches!(&outcomes[0], Err(DispatchError::TxFailed(_))),
        "{outcomes:?}"
    );
    assert!(steps[0].response.is_none());
    assert!(outcomes[1].is_ok(), "{outcomes:?}");
    assert!(steps[1].response.is_some());
}

#[tokio::test]
async fn batch_failures_combined_into_one_error() {
    let mut interactor = mock_interactor().await;
    interactor.register_wallet(alice_wallet()).await;
    interactor.proxy().polling.set(Polling::Fail);

    let mut steps = alice_call_steps(3);
    steps[1].expect = Some(TxExpect::err(4, "str:insufficient funds"));
    let err = interactor
        .try_multi_sc_exec(StepBuffer::from_sc_call_vec(&mut steps))
        .await
        .unwrap()
        .combine()
        .unwrap_err();

    assert_eq!(err.total, 3);
    let failed: Vec<usize> = err.failures.iter().map(|(index, _)| *index).collect();
    assert_eq!(failed, vec![0, 2]);
    let message = err.to_string();
    assert!(
        message.starts_with("2 of 3 transactions in the batch failed\n  transaction 1: "),
        "{message}"
    );
    assert!(message.contains("\n  transaction 3: "), "{message}");

    let err: InteractorError = err.into();
    assert!(matches!(err, InteractorError::Batch(_)), "{err}");
}
