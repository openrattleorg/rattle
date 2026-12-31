//! The errors of the cloud monitoring client.
//!
//! Owns: `Error` and `ServerError`, reporting validation, transport and
//! remote API errors without ever printing a secret or token.

use std::fmt;

/// The largest error body read from a server response, in bytes.
pub const MAX_ERROR_BODY: usize = 64 * 1024;

/// What a cloud monitoring endpoint said when it refused a request. Its `Debug`
/// leaves out the message, in which a service may repeat what was sent.
#[derive(Clone, PartialEq, Eq)]
pub struct ServerError {
    /// The HTTP status code (e.g. 400, 401, 403, 429, 500).
    pub status: u16,
    /// Machine-readable error code when present in the response body.
    pub code: String,
    /// Human-readable message when present in the response body. Don't log it:
    /// after a wrong signature AWS may quote the request here, with the session
    /// token.
    pub message: String,
}

impl fmt::Debug for ServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = if self.message.is_empty() { "" } else { "[not shown]" };
        f.debug_struct("ServerError")
            .field("status", &self.status)
            .field("code", &self.code)
            .field("message", &message)
            .finish()
    }
}

impl fmt::Display for ServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.code.is_empty() {
            write!(f, "server returned status {}", self.status)
        } else {
            write!(f, "server returned {} ({})", self.status, self.code)
        }
    }
}

/// What went wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A metric name, namespace, project, endpoint or log identifier is invalid.
    BadInput(&'static str),
    /// A header name or value is invalid.
    BadHeader(&'static str),
    /// The signing date given by the caller does not exist.
    BadDate(&'static str),
    /// A name, message, batch or request body is over its size limit.
    TooLarge(&'static str),
    /// The cloud endpoint refused the request.
    Server(ServerError),
    /// CloudWatch Logs took the batch, but not all of its events: it did not
    /// store the first `too_old` and the last `too_new`. It stored the others,
    /// so sending the whole batch again would write them twice.
    Rejected { too_old: usize, too_new: usize },
    /// The HTTP client failed to complete the exchange.
    Client(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::BadInput(w) => write!(f, "bad input: {w}"),
            Error::BadHeader(w) => write!(f, "bad header: {w}"),
            Error::BadDate(w) => write!(f, "bad date: {w}"),
            Error::TooLarge(w) => write!(f, "too large: {w}"),
            Error::Server(e) => e.fmt(f),
            Error::Rejected { too_old, too_new } => {
                write!(f, "log events not stored: the first {too_old} (too old) and the last {too_new} (too new)")
            }
            Error::Client(w) => write!(f, "client error: {w}"),
        }
    }
}

impl std::error::Error for Error {}

/// Maps a `client::Error` to a crate `Error` with a static description.
pub(crate) fn map_client_error(e: client::Error) -> Error {
    Error::Client(match e {
        client::Error::BadUrl(_) => "the URL is not valid",
        client::Error::BadRequest(_) => "the request is not valid",
        client::Error::Connect(_) => "could not connect",
        client::Error::Timeout => "timed out",
        client::Error::Io(_) => "the connection failed",
        client::Error::Malformed(_) => "the answer is malformed",
        client::Error::TooLarge(_) => "the answer is too large",
        #[allow(unreachable_patterns)]
        _ => "the connection could not be secured",
    })
}

/// Parses a JSON or plain error response into `Error::Server`.
pub(crate) fn parse_server_error(response: &client::Response) -> Error {
    let slice = &response.body[..response.body.len().min(MAX_ERROR_BODY)];
    let text = String::from_utf8_lossy(slice);
    let mut code = String::new();
    let mut message = String::new();
    if let Ok(value) = json::decode(&text) {
        let obj = value.get("error").unwrap_or(&value);
        if let Some(c) = obj.get("code").or_else(|| obj.get("status")).or_else(|| obj.get("__type")) {
            if let Some(s) = c.as_str() {
                code = s.to_string();
            } else if let Some(n) = c.as_f64() {
                code = format!("{n}");
            }
        }
        if let Some(m) = obj.get("message").or_else(|| obj.get("Message")).and_then(|v| v.as_str()) {
            message = m.to_string();
        }
    }
    Error::Server(ServerError { status: response.status, code, message })
}
