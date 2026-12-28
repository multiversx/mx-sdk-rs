use std::fmt;

/// A value in a gateway transaction response that could not be decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidResponse {
    /// What was being decoded, e.g. `"tx hash"` or `"log topic"`.
    pub item: &'static str,

    /// The value, as received from the gateway.
    pub value: String,

    /// Why it could not be decoded.
    pub reason: String,
}

impl InvalidResponse {
    pub fn new(item: &'static str, value: &str, reason: impl fmt::Display) -> Self {
        InvalidResponse {
            item,
            value: value.to_owned(),
            reason: reason.to_string(),
        }
    }
}

impl fmt::Display for InvalidResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid {} {:?}: {}", self.item, self.value, self.reason)
    }
}

impl std::error::Error for InvalidResponse {}
