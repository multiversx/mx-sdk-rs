use std::fmt;

use multiversx_sc_scenario::scenario_model::{TxExpectMismatch, TxResponseStatus};
use multiversx_sdk::{chain_core::types::GasResult, gateway::GatewayError};

use crate::{TxOutputTarget, network_response::InvalidResponse};

/// Everything that can prevent `dispatch()` from producing the handled result of a transaction.
///
/// On-chain failures only end up here when no result handler took responsibility for them
/// (e.g. `ReturnsHandledOrError` or `ExpectError`).
pub enum DispatchError {
    /// The transaction was written and/or sent, but not executed, or its result was not awaited.
    ///
    /// Not a failure: the requested work was done, but no result can be produced.
    Interrupted(TxInterrupted),

    /// The transaction executed and failed, while the default expectation (success) was in place.
    TxFailed(TxResponseStatus),

    /// A result handler rejected the response.
    ResultHandler(ResultHandlerError),

    /// The transaction cannot be broadcast as it is.
    InvalidTx(InvalidTx),

    /// The transaction was sent, but its result could not be retrieved before the gateway polling gave up.
    ///
    /// Its outcome is unknown: it may still execute, successfully or not.
    ResultTimeout { tx_hash: String },

    /// The transaction was executed, but its result, as returned by the gateway, could not be decoded.
    ///
    /// Its outcome is known to the network, but not to the interactor: check it by its hash.
    InvalidResponse {
        tx_hash: String,
        error: InvalidResponse,
    },

    /// Gas simulation could not produce an estimate (failed or out of gas).
    Simulate(GasResult),

    /// A gateway request failed: retrieving the nonce, simulating, broadcasting,
    /// generating blocks, or fetching the result.
    Gateway {
        /// What was being done, e.g. "broadcast the transaction"; displayed after "failed to".
        action: String,
        error: GatewayError,
    },

    /// Writing the transaction output.
    Io(std::io::Error),
}

impl DispatchError {
    pub fn gateway(action: impl Into<String>, error: GatewayError) -> Self {
        DispatchError::Gateway {
            action: action.into(),
            error,
        }
    }

    /// True if the transaction was written and/or sent as requested, but not executed.
    pub fn is_interrupted(&self) -> bool {
        matches!(self, DispatchError::Interrupted(_))
    }
}

impl fmt::Display for DispatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DispatchError::Interrupted(interrupted) => interrupted.fmt(f),
            DispatchError::TxFailed(status) => status.fmt(f),
            DispatchError::ResultHandler(err) => err.fmt(f),
            DispatchError::InvalidTx(invalid) => write!(f, "invalid transaction: {invalid}"),
            DispatchError::ResultTimeout { tx_hash } => write!(
                f,
                "transaction {tx_hash} was sent, but its result could not be retrieved; its outcome is unknown"
            ),
            DispatchError::InvalidResponse { tx_hash, error } => write!(
                f,
                "transaction {tx_hash} was executed, but its result could not be decoded: {error}"
            ),
            DispatchError::Simulate(gas_result) => match gas_result {
                GasResult::GasUsed(gas) => write!(f, "unexpected gas simulation result: {gas}"),
                GasResult::OutOfGas => write!(f, "gas simulation failed: out of gas"),
                GasResult::Failed(message) => write!(f, "gas simulation failed: {message}"),
            },
            DispatchError::Gateway { action, error } => write!(f, "failed to {action}: {error}"),
            DispatchError::Io(err) => write!(f, "failed to write transaction output: {err}"),
        }
    }
}

/// Same as `Display`, so that `unwrap()` and a `main` returning the error print the message.
impl fmt::Debug for DispatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl std::error::Error for DispatchError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DispatchError::Gateway { error, .. } => Some(error),
            DispatchError::Io(err) => Some(err),
            DispatchError::InvalidResponse { error, .. } => Some(error),
            _ => None,
        }
    }
}

impl From<TxInterrupted> for DispatchError {
    fn from(interrupted: TxInterrupted) -> Self {
        DispatchError::Interrupted(interrupted)
    }
}

impl From<ResultHandlerError> for DispatchError {
    fn from(err: ResultHandlerError) -> Self {
        DispatchError::ResultHandler(err)
    }
}

impl From<std::io::Error> for DispatchError {
    fn from(err: std::io::Error) -> Self {
        DispatchError::Io(err)
    }
}

/// What happened to a transaction that was not executed, or whose result was not awaited.
///
/// Writing and sending are orthogonal: a transaction can be written, sent, or both.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxInterrupted {
    /// Where the signed transaction was written (a copy of the setting).
    pub output: TxOutputTarget,

    /// The hash, if the transaction was broadcast (its result was not awaited).
    pub tx_hash: Option<String>,
}

impl fmt::Display for TxInterrupted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "transaction not executed")?;
        match &self.output {
            TxOutputTarget::NotWritten => {}
            TxOutputTarget::Stdout => write!(f, ", written to stdout")?,
            TxOutputTarget::File(path) => write!(f, ", written to {}", path.display())?,
        }
        match &self.tx_hash {
            Some(tx_hash) => write!(f, ", sent with hash {tx_hash}, result not awaited"),
            None => write!(f, ", not sent"),
        }
    }
}

/// A result handler rejected the transaction response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultHandlerError {
    /// An explicit expectation (`ExpectError`, `ExpectStatus`, `ExpectMessage`, `ExpectValue`, ...)
    /// was not met.
    ExpectationMismatch(TxExpectMismatch),
}

impl fmt::Display for ResultHandlerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResultHandlerError::ExpectationMismatch(mismatch) => mismatch.fmt(f),
        }
    }
}

impl std::error::Error for ResultHandlerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ResultHandlerError::ExpectationMismatch(mismatch) => Some(mismatch),
        }
    }
}

/// Why a transaction cannot be broadcast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidTx {
    /// The sender signature is missing.
    MissingSignature,

    /// The transaction has a relayer, but the relayer signature is missing.
    MissingRelayerSignature,
}

impl fmt::Display for InvalidTx {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InvalidTx::MissingSignature => write!(f, "the transaction is not signed"),
            InvalidTx::MissingRelayerSignature => {
                write!(
                    f,
                    "the relayed transaction is missing the relayer signature"
                )
            }
        }
    }
}
