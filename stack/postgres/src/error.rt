//! The errors of the client, and what each one means for the connection.

use std::fmt;
use std::io;

/// What a server said when it refused something (an `ErrorResponse`, see
/// "Error and Notice Message Fields" in the PostgreSQL protocol docs).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ServerError {
    /// `ERROR`, `FATAL` or `PANIC` (the non-localized field `V` if sent, else `S`).
    pub severity: String,
    /// The five-character SQLSTATE, such as `23505` (unique violation) or
    /// `28P01` (wrong password). Appendix A of the PostgreSQL docs lists them.
    pub sqlstate: String,
    pub message: String,
    pub detail: Option<String>,
    pub hint: Option<String>,
    /// 1-based character position in the SQL text, when the server gave one.
    pub position: Option<u32>,
}

impl ServerError {
    /// FATAL and PANIC end the session: the server closes the connection.
    pub fn is_fatal(&self) -> bool {
        self.severity == "FATAL" || self.severity == "PANIC"
    }
}

impl fmt::Display for ServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}: {}", self.severity, self.sqlstate, self.message)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The host did not resolve or nothing accepted the connection.
    Connect(io::ErrorKind),
    /// The deadline passed. The connection is unusable afterwards.
    Timeout,
    /// The connection failed after it was made (including: the server closed it).
    Io(io::ErrorKind),
    /// The server sent something that is not the protocol, or the wrong
    /// message for the moment. The connection is unusable afterwards.
    Protocol(&'static str),
    /// A message or a result is over its limit. The connection is unusable afterwards.
    TooLarge(&'static str),
    /// TLS was asked for and the server does not do it (it answered `N` to `SSLRequest`, or an error). Nothing
    /// was sent but the request, and the client did not fall back to plain text.
    NoTls,
    /// The secure channel failed: the certificate was refused (the name, the chain, the time, the signature),
    /// the server sent an alert, or the connection was cut without `close_notify`.
    Tls(tls::stream::Error),
    /// The server wants something this client does not do (a clear-text or
    /// MD5 password, a binary COPY, COPY BOTH, ...). The text says what and why.
    Unsupported(&'static str),
    /// Signing in failed on our side: no password, no usable method, a bad
    /// nonce, too many iterations, or a server that cannot prove it knows
    /// the password.
    Auth(&'static str),
    /// The server refused. The connection is fine again (unless the error
    /// is fatal, see `ServerError::is_fatal`).
    Server(ServerError),
    /// Our own check refused the call before anything was sent: NUL in SQL,
    /// too many parameters, a transaction inside a transaction.
    BadRequest(&'static str),
    /// A row has no such column.
    NoColumn(usize),
    /// A value cannot be read as the type asked for.
    BadValue(&'static str),
    /// `COMMIT` of a transaction that had already failed: the server rolled it back.
    RolledBack,
    /// An earlier error left the connection in a state nobody can know.
    Unusable,
}

impl Error {
    /// Whether the connection can carry on after this error. The server
    /// errors that are not fatal leave it at `ReadyForQuery`; our own
    /// refusals send nothing. Everything else leaves it unusable.
    pub fn leaves_connection_usable(&self) -> bool {
        match self {
            Error::Server(e) => !e.is_fatal(),
            Error::BadRequest(_) | Error::NoColumn(_) | Error::BadValue(_) | Error::RolledBack => true,
            _ => false,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Connect(k) => write!(f, "cannot connect: {k}"),
            Error::Timeout => f.write_str("timed out"),
            Error::Io(k) => write!(f, "connection failed: {k}"),
            Error::Protocol(w) => write!(f, "protocol error: {w}"),
            Error::TooLarge(w) => write!(f, "too large: {w}"),
            Error::NoTls => f.write_str("the server does not do TLS, and the client does not go on without it"),
            Error::Tls(e) => e.fmt(f),
            Error::Unsupported(w) => write!(f, "not supported: {w}"),
            Error::Auth(w) => write!(f, "sign-in failed: {w}"),
            Error::Server(e) => e.fmt(f),
            Error::BadRequest(w) => write!(f, "bad request: {w}"),
            Error::NoColumn(i) => write!(f, "no column {i}"),
            Error::BadValue(w) => write!(f, "bad value: {w}"),
            Error::RolledBack => f.write_str("the transaction had failed, so COMMIT rolled it back"),
            Error::Unusable => f.write_str("the connection is unusable after an earlier error"),
        }
    }
}

impl std::error::Error for Error {}
