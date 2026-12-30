use std::fmt;

use multiversx_sdk::gateway::GatewayError;

use super::{BatchError, DispatchError, FileError, InvalidResponse, SigningError, WalletError};

/// Result of an interactor operation that can fail.
pub type InteractorResult<T> = Result<T, InteractorError>;

/// Everything that can go wrong when using the interactor framework.
///
/// Meant for callers that return errors instead of panicking, such as `sc-meta tx`.
/// Dispatching a transaction has its own, more detailed error: [`DispatchError`].
pub enum InteractorError {
    /// Building, writing, sending or awaiting a transaction.
    Dispatch(DispatchError),

    /// Some transactions of a batch failed, after it was sent.
    Batch(BatchError),

    /// Signing a transaction: the sender's wallet is not registered, or a wallet could not sign.
    Signing(SigningError),

    /// The expected chain ID (given by the user, or signed in a loaded transaction)
    /// is not the one reported by the gateway.
    ChainIdMismatch { given: String, gateway: String },

    /// A VM query ran and returned an error, or its result could not be decoded.
    ///
    /// A gateway failure while running it is [`InteractorError::Gateway`].
    Query(anyhow::Error),

    /// A gateway request outside of dispatching a transaction failed:
    /// running a VM query, fetching account data, funding a wallet on the chain simulator.
    Gateway {
        /// What was being done, e.g. "retrieve the account of erd1..."; displayed after "failed to".
        action: String,
        error: GatewayError,
    },

    /// The gateway answered, but with a value that could not be decoded,
    /// outside of a transaction result (see [`DispatchError::InvalidResponse`] for those).
    InvalidResponse(InvalidResponse),

    /// Reading or writing a file: the config file, `state.toml`, the set-state file.
    File(FileError),

    /// Loading a wallet: from the config, or from CLI arguments.
    Wallet(WalletError),

    /// Anything else that happens before a transaction or query can run,
    /// such as parsing arguments.
    Setup(anyhow::Error),
}

impl InteractorError {
    pub fn gateway(action: impl Into<String>, error: GatewayError) -> Self {
        InteractorError::Gateway {
            action: action.into(),
            error,
        }
    }

    /// A [`InteractorError::Setup`] error with just a message, e.g. for a missing configuration entry.
    pub fn setup<M>(message: M) -> Self
    where
        M: fmt::Display + fmt::Debug + Send + Sync + 'static,
    {
        InteractorError::Setup(anyhow::Error::msg(message))
    }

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
            InteractorError::Batch(err) => err.fmt(f),
            InteractorError::Signing(err) => err.fmt(f),
            InteractorError::ChainIdMismatch { given, gateway } => write!(
                f,
                "chain ID mismatch: expected {given}, but the gateway reports {gateway}"
            ),
            InteractorError::Query(err) => write!(f, "query failed: {err:#}"),
            InteractorError::Gateway { action, error } => write!(f, "failed to {action}: {error}"),
            InteractorError::InvalidResponse(err) => {
                write!(f, "unexpected gateway response: {err}")
            }
            InteractorError::File(err) => err.fmt(f),
            InteractorError::Wallet(err) => err.fmt(f),
            InteractorError::Setup(err) => write!(f, "{err:#}"),
        }
    }
}

/// Same as `Display`, so that `unwrap()` and a `main` returning the error print the message.
impl fmt::Debug for InteractorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl std::error::Error for InteractorError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            InteractorError::Dispatch(err) => Some(err),
            InteractorError::Batch(err) => Some(err),
            InteractorError::Signing(err) => Some(err),
            InteractorError::ChainIdMismatch { .. } => None,
            InteractorError::Gateway { error, .. } => Some(error),
            InteractorError::InvalidResponse(err) => Some(err),
            InteractorError::File(err) => Some(err),
            InteractorError::Wallet(err) => Some(err),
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

impl From<FileError> for InteractorError {
    fn from(err: FileError) -> Self {
        InteractorError::File(err)
    }
}

impl From<WalletError> for InteractorError {
    fn from(err: WalletError) -> Self {
        InteractorError::Wallet(err)
    }
}

impl From<InvalidResponse> for InteractorError {
    fn from(err: InvalidResponse) -> Self {
        InteractorError::InvalidResponse(err)
    }
}

impl From<BatchError> for InteractorError {
    fn from(err: BatchError) -> Self {
        InteractorError::Batch(err)
    }
}
