//! What can go wrong, without ever printing a key.

use std::fmt;

/// What the service said when it refused a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerError {
    pub status: u16,
    /// Such as `BlobNotFound` or `AuthenticationFailed`, from the
    /// `x-ms-error-code` header, or else from the body. Empty when neither
    /// has one.
    pub code: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The endpoint, account or key in the configuration can't be used.
    BadConfig(&'static str),
    /// A container or blob name that is refused before anything is sent.
    BadName(&'static str),
    /// A content type with a byte that would break the request.
    BadContentType,
    /// A time before 1970 or after 9999, or a link that would not last.
    BadTime(&'static str),
    /// A body or a name over its limit.
    TooLarge(&'static str),
    /// The service refused the request.
    Server(ServerError),
    /// The request could not be sent, or the answer not read.
    Client(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::BadConfig(why) => write!(f, "bad configuration: {why}"),
            Error::BadName(why) => write!(f, "bad name: {why}"),
            Error::BadContentType => f.write_str("bad content type"),
            Error::BadTime(why) => write!(f, "bad time: {why}"),
            Error::TooLarge(what) => write!(f, "too large: {what}"),
            Error::Server(e) if e.code.is_empty() => write!(f, "server returned status {}", e.status),
            Error::Server(e) => write!(f, "server returned {} ({})", e.status, e.code),
            Error::Client(why) => write!(f, "client error: {why}"),
        }
    }
}

impl std::error::Error for Error {}
