//! The crate's error type.

/// Errors returned by the network methods.
///
/// Request URLs are stripped from transport errors.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The API key is empty, malformed, or rejected by the server.
    #[error("invalid API key")]
    InvalidApiKey,
    /// The server answered `429`.
    #[error("rate limited by sportdb.dev")]
    RateLimited,
    /// The server answered with a non-success status.
    #[error("sportdb.dev returned HTTP {status}: {message}")]
    Api {
        /// HTTP status code.
        status: u16,
        /// Start of the response body.
        message: String,
    },
    /// The request could not be sent or the response could not be read.
    #[error("request to sportdb.dev failed: {0}")]
    Transport(#[source] reqwest::Error),
    /// The response body did not match the expected JSON shape.
    #[error("failed to decode sportdb.dev response: {0}")]
    Decode(#[from] serde_json::Error),
    /// The base URL or a path segment is not valid.
    #[error("invalid URL: {0}")]
    Url(String),
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Transport(error.without_url())
    }
}
