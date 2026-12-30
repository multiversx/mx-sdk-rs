use std::fmt;

use super::DispatchError;

/// Some transactions of a batch failed, after the batch was sent.
///
/// Built by [`TxBatchResults::combine`](crate::TxBatchResults::combine).
pub struct BatchError {
    /// The number of transactions in the batch.
    pub total: usize,

    /// The failed transactions: their position in the batch (from 0) and their error.
    pub failures: Vec<(usize, DispatchError)>,
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} of {} transactions in the batch failed",
            self.failures.len(),
            self.total
        )?;
        for (index, err) in &self.failures {
            write!(f, "\n  transaction {}: {err}", index + 1)?;
        }
        Ok(())
    }
}

/// Same as `Display`, so that `unwrap()` and a `main` returning the error print the message.
impl fmt::Debug for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl std::error::Error for BatchError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.failures
            .first()
            .map(|(_, err)| err as &(dyn std::error::Error + 'static))
    }
}
