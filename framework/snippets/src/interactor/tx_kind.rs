use std::fmt;

/// What kind of transaction is being dispatched. Only used to label the printed and logged messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxKind {
    /// Smart contract call (also used for upgrades).
    ScCall,
    ScDeploy,
    Transfer,
    /// Any transaction, when the kind is not known, e.g. one loaded from a file.
    Other,
}

impl fmt::Display for TxKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TxKind::ScCall => write!(f, "SC call"),
            TxKind::ScDeploy => write!(f, "SC deploy"),
            TxKind::Transfer => write!(f, "transfer"),
            TxKind::Other => write!(f, "transaction"),
        }
    }
}
