//! Asking for TLS: `SSLRequest` and what the one byte of the answer means. No I/O here.
//!
//! The rules (PostgreSQL docs, "SSL Session Encryption"; libpq's `sslmode=verify-full`):
//!
//! - The answer is `S` (go on with a TLS handshake) or `N` (no TLS). **Only `S` goes on.** `N`, an `ErrorResponse`
//!   (`E`, what a server before 7.x or a proxy says), another byte and the end of the connection are all errors: the
//!   client never goes on in plain text, so no password and no query is sent. The text of an `E` is not read: it
//!   comes from a server that has not proved who it is.
//! - **Nothing may follow the `S` before the handshake.** A server sends its first TLS bytes in answer to our
//!   `ClientHello`. Bytes that are already there when the `S` has been read were put there by someone on the
//!   path (CVE-2021-23214: they would be read as if they had come through the encrypted channel), so the
//!   connection is refused. The caller reads exactly one byte and then looks at the socket (`quiet`).

use crate::error::Error;

/// The request code of `SSLRequest`: 1234 in the high 16 bits, 5679 in the low.
pub const SSL_REQUEST_CODE: i32 = 80877103;

/// What the server answers to `SSLRequest` when it takes it.
pub const ACCEPT: u8 = b'S';

/// Whether the one byte that answered `SSLRequest` lets the handshake begin.
pub fn answer(byte: u8) -> Result<(), Error> {
    match byte {
        ACCEPT => Ok(()),
        b'N' => Err(Error::NoTls),
        b'E' => Err(Error::NoTls),
        _ => Err(Error::Protocol("the answer to SSLRequest is neither S nor N")),
    }
}

/// Whether what is waiting on the socket right after the `S` is nothing. `waiting` is the number of bytes seen
/// there, `None` when the peer has closed.
pub fn quiet(waiting: Option<usize>) -> Result<(), Error> {
    match waiting {
        Some(0) => Ok(()),
        Some(_) => Err(Error::Protocol("the server sent bytes after S before the TLS handshake")),
        None => Err(Error::Io(std::io::ErrorKind::UnexpectedEof)),
    }
}
