use crate::{
    sdk::{chain_core::types::tx_model::TxSignature, data::transaction::Transaction},
    wallet::Wallet,
};

/// Signs a transaction with a wallet.
///
/// The wallet signs the transaction's signing bytes, hashed or not depending on
/// its sign-with-hash option. The result goes in `signature`, or in
/// `relayer_signature` when signing as the relayer.
pub fn sign_transaction(wallet: &Wallet, tx: &Transaction) -> anyhow::Result<TxSignature> {
    wallet.sign_tx_bytes(&tx.signing_bytes(), tx.should_sign_with_hash())
}
