//! MultiversX wallets: keys, PEM files, keystores, mnemonics, Ledger devices,
//! transaction signing, and validator (BLS) keys from validator PEM files.
//!
//! Kept apart from `multiversx-sdk`, which only handles communication with the
//! blockchain.

// TODO: remove once minimum version is 1.87+
#![allow(unknown_lints)]
#![allow(clippy::collapsible_if)]
#![allow(clippy::manual_is_multiple_of)]

mod keystore;
mod keystore_error;
mod keystore_json;
mod mnemonic;
mod private_key;
mod public_key;
mod signer;
mod validator;
mod wallet;
mod wallet_pem;
mod wallet_signature;
mod wallet_source;

#[cfg(feature = "ledger")]
pub mod ledger;

pub mod test_wallets;

pub use keystore::Keystore;
pub use keystore::KeystoreRandomness;
pub use keystore_error::KeystoreError;
pub use keystore_json::*;
pub use mnemonic::Mnemonic;
pub use private_key::{PRIVATE_KEY_LENGTH, PrivateKey, SEED_LENGTH};
pub use public_key::{PUBLIC_KEY_LENGTH, PublicKey};
pub use signer::Signer;
pub use validator::Validator;
pub use wallet::Wallet;
pub use wallet_pem::WalletPem;
pub use wallet_signature::WalletSignature;
pub use wallet_source::WalletSource;
