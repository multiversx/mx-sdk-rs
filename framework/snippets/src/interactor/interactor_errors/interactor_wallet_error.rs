use std::{error::Error, fmt, path::PathBuf};

use multiversx_sdk::chain_core::std::Bech32AddressError;
use multiversx_sdk_wallet::KeystoreError;

/// A wallet could not be loaded, from a [`WalletConfig`](crate::WalletConfig) or from CLI arguments.
pub enum WalletError {
    /// No wallet source was given.
    NoSource,

    /// The name is not one of the built-in test wallets.
    UnknownTestWallet { name: String },

    /// The PEM file could not be read or parsed.
    Pem {
        path: PathBuf,
        source: anyhow::Error,
    },

    /// The keystore file could not be read or parsed.
    Keystore {
        path: PathBuf,
        source: anyhow::Error,
    },

    /// A keystore was given without a password.
    MissingPassword { path: PathBuf },

    /// The keystore could not be decrypted, usually because the password is wrong.
    Decrypt {
        path: PathBuf,
        source: KeystoreError,
    },

    /// The Ledger device could not be reached, or did not return an address.
    Ledger(Box<dyn Error + Send + Sync>),

    /// A Ledger wallet was requested, but the `ledger` feature is not enabled.
    LedgerUnsupported,

    /// The address of a wallet without signing capability (`no_sig`) is not valid bech32.
    InvalidAddress {
        address: String,
        source: Bech32AddressError,
    },
}

impl fmt::Display for WalletError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WalletError::NoSource => write!(
                f,
                "no wallet given: set one of `test_wallet`, `pem`, `keyfile`, `ledger` or `no_sig`"
            ),
            WalletError::UnknownTestWallet { name } => write!(
                f,
                "unknown test wallet {name:?}, expected one of: {}",
                multiversx_sdk_wallet::test_wallets::valid_names().join(", ")
            ),
            WalletError::Pem { path, source } => {
                write!(f, "cannot load PEM wallet {}: {source}", path.display())
            }
            WalletError::Keystore { path, source } => {
                write!(f, "cannot load keystore {}: {source}", path.display())
            }
            WalletError::MissingPassword { path } => {
                write!(f, "keystore {} needs a password", path.display())
            }
            WalletError::Decrypt { path, source } => {
                write!(f, "cannot decrypt keystore {}: {source}", path.display())
            }
            WalletError::Ledger(source) => write!(f, "cannot use the Ledger: {source}"),
            WalletError::LedgerUnsupported => write!(
                f,
                "Ledger support is not compiled in; rebuild with the `ledger` feature enabled"
            ),
            WalletError::InvalidAddress { address, source } => {
                write!(f, "invalid wallet address {address:?}: {source}")
            }
        }
    }
}

/// Same as `Display`, so that `unwrap()` and a `main` returning the error print the message.
impl fmt::Debug for WalletError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Error for WalletError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            WalletError::Pem { source, .. } | WalletError::Keystore { source, .. } => {
                Some(source.as_ref())
            }
            WalletError::Decrypt { source, .. } => Some(source),
            WalletError::Ledger(source) => Some(source.as_ref()),
            WalletError::InvalidAddress { source, .. } => Some(source),
            WalletError::NoSource
            | WalletError::UnknownTestWallet { .. }
            | WalletError::MissingPassword { .. }
            | WalletError::LedgerUnsupported => None,
        }
    }
}
