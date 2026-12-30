use std::ops::Deref;

use crate::{BatchError, DispatchError};

/// The results of the transactions of a batch, one per transaction, in the order they were added.
///
/// Use [`TxBatchResults::combine`] to get all the values, or one error for all the failures:
///
/// ```ignore
/// let values = buffer.try_run().await?.combine()?;
/// ```
///
/// Or iterate, to handle each transaction on its own.
pub struct TxBatchResults<T>(Vec<Result<T, DispatchError>>);

impl<T> TxBatchResults<T> {
    pub fn new(results: Vec<Result<T, DispatchError>>) -> Self {
        TxBatchResults(results)
    }

    /// All the values, if every transaction succeeded; otherwise one [`BatchError`] with all the failures.
    pub fn combine(self) -> Result<Vec<T>, BatchError> {
        let total = self.0.len();
        let mut values = Vec::with_capacity(total);
        let mut failures = Vec::new();
        for (index, result) in self.0.into_iter().enumerate() {
            match result {
                Ok(value) => values.push(value),
                Err(err) => failures.push((index, err)),
            }
        }

        if failures.is_empty() {
            Ok(values)
        } else {
            Err(BatchError { total, failures })
        }
    }

    pub fn into_vec(self) -> Vec<Result<T, DispatchError>> {
        self.0
    }
}

impl<T> Deref for TxBatchResults<T> {
    type Target = [Result<T, DispatchError>];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> IntoIterator for TxBatchResults<T> {
    type Item = Result<T, DispatchError>;
    type IntoIter = std::vec::IntoIter<Result<T, DispatchError>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for TxBatchResults<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.0.iter()).finish()
    }
}
