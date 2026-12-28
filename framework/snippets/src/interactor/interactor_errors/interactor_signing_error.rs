use std::fmt;

use multiversx_sc_scenario::imports::Bech32Address;

/// Errors when signing a transaction with the wallets registered in the interactor.
///
/// Addresses are boxed, to keep the error small (`Bech32Address` caches its encoding).
pub enum SigningError {
    /// The transaction sender has no wallet registered in the interactor.
    NotRegistered(Box<Bech32Address>),

    /// The wallet could not sign, e.g. the Ledger device was unavailable or rejected the transaction.
    Failed {
        address: Box<Bech32Address>,
        source: anyhow::Error,
    },
}

impl fmt::Display for SigningError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SigningError::NotRegistered(address) => {
                write!(f, "no wallet registered for sender {address}")
            }
            SigningError::Failed { address, source } => {
                write!(f, "wallet {address} failed to sign: {source:#}")
            }
        }
    }
}

/// Same as `Display`, so that `unwrap()` and a `main` returning the error print the message.
impl fmt::Debug for SigningError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl std::error::Error for SigningError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SigningError::NotRegistered(_) => None,
            SigningError::Failed { source, .. } => Some(source.as_ref()),
        }
    }
}
