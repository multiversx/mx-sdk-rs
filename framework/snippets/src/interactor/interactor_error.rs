use std::fmt;

use super::{DispatchError, SigningError};

/// Everything that can go wrong when using the interactor framework.
///
/// Meant for callers that return errors instead of panicking, such as `sc-meta tx`.
/// Dispatching a transaction has its own, more detailed error: [`DispatchError`].
#[derive(Debug)]
pub enum InteractorError {
    /// Building, writing, sending or awaiting a transaction.
    Dispatch(DispatchError),

    /// Signing a transaction: the sender's wallet is not registered, or a wallet could not sign.
    Signing(SigningError),

    /// The expected chain ID (given by the user, or signed in a loaded transaction)
    /// is not the one reported by the gateway.
    ChainIdMismatch { given: String, gateway: String },

    /// A VM query failed, or returned an error.
    Query(anyhow::Error),

    /// Anything that happens before a transaction or query can run:
    /// loading wallets and files, parsing arguments, connecting to the gateway.
    Setup(anyhow::Error),
}

impl InteractorError {
    /// True if the transaction was written and/or sent as requested, but not executed
    /// (see [`DispatchError::Interrupted`]).
    pub fn is_interrupted(&self) -> bool {
        matches!(self, InteractorError::Dispatch(err) if err.is_interrupted())
    }
}

impl fmt::Display for InteractorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InteractorError::Dispatch(err) => err.fmt(f),
            InteractorError::Signing(err) => err.fmt(f),
            InteractorError::ChainIdMismatch { given, gateway } => write!(
                f,
                "chain ID mismatch: expected {given}, but the gateway reports {gateway}"
            ),
            InteractorError::Query(err) => write!(f, "query failed: {err:#}"),
            InteractorError::Setup(err) => write!(f, "{err:#}"),
        }
    }
}

impl std::error::Error for InteractorError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            InteractorError::Dispatch(err) => Some(err),
            InteractorError::Signing(err) => Some(err),
            InteractorError::ChainIdMismatch { .. } => None,
            InteractorError::Query(err) | InteractorError::Setup(err) => Some(err.as_ref()),
        }
    }
}

impl From<DispatchError> for InteractorError {
    fn from(err: DispatchError) -> Self {
        InteractorError::Dispatch(err)
    }
}

impl From<SigningError> for InteractorError {
    fn from(err: SigningError) -> Self {
        InteractorError::Signing(err)
    }
}
