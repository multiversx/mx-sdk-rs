//! The errors of the interactor framework.
//!
//! [`InteractorError`] is the general one; the others are its more specific parts.
//! The main ones print their `Display` message as `Debug` too, so that `unwrap()`,
//! `expect()` and a `main` returning [`InteractorResult`] show a readable message.

mod interactor_batch_error;
mod interactor_dispatch_error;
mod interactor_error;
mod interactor_file_error;
mod interactor_invalid_response;
mod interactor_signing_error;
mod interactor_wallet_error;

pub use interactor_batch_error::BatchError;
pub use interactor_dispatch_error::{DispatchError, InvalidTx, ResultHandlerError, TxInterrupted};
pub use interactor_error::{InteractorError, InteractorResult};
pub use interactor_file_error::FileError;
pub use interactor_invalid_response::InvalidResponse;
pub use interactor_signing_error::SigningError;
pub use interactor_wallet_error::WalletError;
