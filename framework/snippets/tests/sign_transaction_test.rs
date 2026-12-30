//! Transaction signing: the transaction's signing bytes, signed by the wallet.

use multiversx_sc_snippets::{
    sdk::data::transaction::{Transaction, TransactionOptions, TransactionVersion},
    sign_transaction, test_wallets,
};

/// Signatures produced before the wallet moved out of `multiversx-sdk`, when
/// `Wallet::sign_tx` took the `Transaction` itself.
const SIG_PLAIN: &str = "85431ea0d929b98967797e1219b2fc1ed8fc6153fe6c4a475fe84f5adfa0263a4dd7f7e6ccc9502e81f9ffa58e79fa81ef2129c78703ed4bc93411d8b1692605";
const SIG_WITH_HASH: &str = "1ad62df3cca6451379d1e6060fb46967400ce5164b7b19e48e9868d2717d9c6f6b47f9f6bd35c8cab73dda3ceb964ce6ccfe53f84c897de75765e64916a5d90d";

fn tx(options: Option<TransactionOptions>) -> Transaction {
    Transaction {
        nonce: 7,
        value: "1000".to_owned(),
        receiver: test_wallets::bob().to_bech32(),
        sender: test_wallets::alice().to_bech32(),
        gas_price: 1_000_000_000,
        gas_limit: 50_000,
        data: Some("aGVsbG8=".to_owned()),
        signature: None,
        chain_id: "D".to_owned(),
        version: TransactionVersion::V2,
        options,
        relayer: None,
        relayer_signature: None,
    }
}

#[test]
fn sign_transaction_snapshot() {
    let alice = test_wallets::alice();

    let sig = sign_transaction(&alice, &tx(None)).unwrap();
    assert_eq!(sig.to_hex(), SIG_PLAIN);

    let sig = sign_transaction(&alice, &tx(Some(TransactionOptions::SIGN_WITH_HASH))).unwrap();
    assert_eq!(sig.to_hex(), SIG_WITH_HASH);
}

#[test]
fn existing_signatures_are_not_signed() {
    let alice = test_wallets::alice();
    let unsigned = tx(None);
    let mut signed = unsigned.clone();
    signed.signature = Some(sign_transaction(&alice, &unsigned).unwrap());
    signed.relayer_signature = signed.signature;

    assert_eq!(signed.signing_bytes(), unsigned.signing_bytes());
    assert_eq!(
        sign_transaction(&alice, &signed).unwrap().to_hex(),
        SIG_PLAIN
    );
}

#[test]
fn signature_verifies_with_public_key() {
    let alice = test_wallets::alice();
    let tx = tx(None);
    let sig = sign_transaction(&alice, &tx).unwrap();

    let public_key = alice.public_key().unwrap();
    assert!(public_key.verify(&tx.signing_bytes(), &sig.into()));
}
