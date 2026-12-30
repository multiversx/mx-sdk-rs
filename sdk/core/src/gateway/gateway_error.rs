use std::{error::Error, fmt};

/// Why a request to the gateway, or to the MultiversX API, failed.
#[derive(Debug)]
pub enum GatewayError {
    /// The request could not be sent, or its response could not be read:
    /// connection refused, timeout, TLS, and the like.
    Transport(Box<dyn Error + Send + Sync>),

    /// A response arrived, but it is not the expected JSON.
    InvalidJson {
        /// The HTTP status, if known.
        status: Option<u16>,
        source: serde_json::Error,
        /// The beginning of the response body.
        body: String,
    },

    /// The gateway answered with an error, in its `{data, error, code}` wrapper.
    Rejected { code: String, error: String },
}

/// How much of an unexpected response body to keep.
const BODY_SNIPPET_CHARS: usize = 200;

impl GatewayError {
    pub fn transport(source: impl Into<Box<dyn Error + Send + Sync>>) -> Self {
        GatewayError::Transport(source.into())
    }

    pub fn invalid_json(status: Option<u16>, source: serde_json::Error, body: &str) -> Self {
        GatewayError::InvalidJson {
            status,
            source,
            body: body.chars().take(BODY_SNIPPET_CHARS).collect(),
        }
    }

    pub fn rejected(code: impl Into<String>, error: impl Into<String>) -> Self {
        GatewayError::Rejected {
            code: code.into(),
            error: error.into(),
        }
    }
}

impl fmt::Display for GatewayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GatewayError::Transport(source) => write!(f, "could not reach the gateway: {source}"),
            GatewayError::InvalidJson {
                status,
                source,
                body,
            } => {
                write!(f, "unexpected gateway response")?;
                if let Some(status) = status {
                    write!(f, " (HTTP {status})")?;
                }
                write!(f, ": {source}, response: {body:?}")
            }
            GatewayError::Rejected { code, error } => match (code.is_empty(), error.is_empty()) {
                (_, true) => write!(f, "the gateway returned an error, code {code:?}"),
                (true, false) => write!(f, "the gateway returned an error: {error}"),
                (false, false) => write!(f, "the gateway returned an error ({code}): {error}"),
            },
        }
    }
}

impl Error for GatewayError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            GatewayError::Transport(source) => Some(source.as_ref()),
            GatewayError::InvalidJson { source, .. } => Some(source),
            GatewayError::Rejected { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_test() {
        assert_eq!(
            GatewayError::rejected("bad_request", "invalid address").to_string(),
            "the gateway returned an error (bad_request): invalid address"
        );
        assert_eq!(
            GatewayError::rejected("", "invalid address").to_string(),
            "the gateway returned an error: invalid address"
        );
        assert_eq!(
            GatewayError::rejected("internal_issue", "").to_string(),
            "the gateway returned an error, code \"internal_issue\""
        );
        assert_eq!(
            GatewayError::transport("connection refused").to_string(),
            "could not reach the gateway: connection refused"
        );

        let source = serde_json::from_str::<u64>("<html>").unwrap_err();
        let err = GatewayError::invalid_json(Some(502), source, &"<html>".repeat(100));
        let GatewayError::InvalidJson { body, .. } = &err else {
            unreachable!()
        };
        assert_eq!(body.chars().count(), BODY_SNIPPET_CHARS);
        assert!(
            err.to_string()
                .starts_with("unexpected gateway response (HTTP 502): expected value"),
            "{err}"
        );
    }
}
