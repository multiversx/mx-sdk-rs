//! Transaction data shared by the Rust VM, the scenario model and the interactors.

mod log;
mod tx_function_name;

pub use log::{Log, TxLog};
pub use tx_function_name::TxFunctionName;
