use std::path::PathBuf;

/// Settings for what happens to a transaction after it is built and signed:
/// where it is written, whether it is broadcast, and whether to wait for the result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxDispatchSettings {
    /// Where to write the signed transaction (and, if awaited, `transactionOnNetwork`).
    pub output: TxOutputTarget,

    /// `None`: the transaction is not broadcast.
    pub send: Option<TxSendSettings>,

    /// What is printed about the result, once the transaction is executed.
    pub report: TxReport,
}

/// Default: send and wait for the result, output not written, nothing reported.
impl Default for TxDispatchSettings {
    fn default() -> Self {
        TxDispatchSettings {
            output: TxOutputTarget::NotWritten,
            send: Some(TxSendSettings { wait_result: true }),
            report: TxReport::default(),
        }
    }
}

/// Settings that only make sense when the transaction is broadcast.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxSendSettings {
    /// Wait for the transaction to be processed and retrieve its result.
    pub wait_result: bool,
}

/// What is printed about the result of an executed transaction.
///
/// Independent of the other prints (tx hash, nonce, ...), which are always on.
/// All of them go to stderr: stdout only carries data, such as the transaction JSON.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TxReport {
    /// Nothing is printed. The results are only returned to the caller.
    #[default]
    Silent,

    /// Prints whether the transaction succeeded (or why it failed), and its raw results.
    Results,
}

/// Where the signed transaction (the [`TxOutputFile`](crate::TxOutputFile) JSON) is written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum TxOutputTarget {
    /// Not written anywhere.
    #[default]
    NotWritten,
    Stdout,
    File(PathBuf),
}

impl TxOutputTarget {
    /// The given file, or stdout if none is given.
    pub fn file_or_stdout(outfile: Option<PathBuf>) -> Self {
        match outfile {
            Some(path) => TxOutputTarget::File(path),
            None => TxOutputTarget::Stdout,
        }
    }
}
