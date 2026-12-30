use alloc::vec::Vec;

use super::TxFunctionName;
use crate::types::Address;

/// A log (event) produced by a transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Log {
    pub address: Address,
    pub endpoint: TxFunctionName,
    pub topics: Vec<Vec<u8>>,
    pub data: Vec<Vec<u8>>,
}

/// Alias, the name used in the VM.
pub type TxLog = Log;
