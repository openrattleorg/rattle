//! The errors of HTTP/3 (RFC 9114 section 8.1) and QPACK (RFC 9204 section 6),
//! which travel in QUIC frames as the application's codes.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ErrorCode(pub u64);

impl ErrorCode {
    pub const NO_ERROR: ErrorCode = ErrorCode(0x100);
    pub const GENERAL_PROTOCOL_ERROR: ErrorCode = ErrorCode(0x101);
    pub const INTERNAL_ERROR: ErrorCode = ErrorCode(0x102);
    pub const STREAM_CREATION_ERROR: ErrorCode = ErrorCode(0x103);
    pub const CLOSED_CRITICAL_STREAM: ErrorCode = ErrorCode(0x104);
    pub const FRAME_UNEXPECTED: ErrorCode = ErrorCode(0x105);
    pub const FRAME_ERROR: ErrorCode = ErrorCode(0x106);
    pub const EXCESSIVE_LOAD: ErrorCode = ErrorCode(0x107);
    pub const ID_ERROR: ErrorCode = ErrorCode(0x108);
    pub const SETTINGS_ERROR: ErrorCode = ErrorCode(0x109);
    pub const MISSING_SETTINGS: ErrorCode = ErrorCode(0x10a);
    pub const REQUEST_REJECTED: ErrorCode = ErrorCode(0x10b);
    pub const REQUEST_CANCELLED: ErrorCode = ErrorCode(0x10c);
    pub const REQUEST_INCOMPLETE: ErrorCode = ErrorCode(0x10d);
    pub const MESSAGE_ERROR: ErrorCode = ErrorCode(0x10e);
    pub const CONNECT_ERROR: ErrorCode = ErrorCode(0x10f);
    pub const VERSION_FALLBACK: ErrorCode = ErrorCode(0x110);
    pub const QPACK_DECOMPRESSION_FAILED: ErrorCode = ErrorCode(0x200);
    pub const QPACK_ENCODER_STREAM_ERROR: ErrorCode = ErrorCode(0x201);
    pub const QPACK_DECODER_STREAM_ERROR: ErrorCode = ErrorCode(0x202);
}

/// How far an error in a message reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Reset this stream. The others go on.
    Stream(ErrorCode),
    /// Close the connection.
    Connection(ErrorCode),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Stream(code) => write!(f, "HTTP/3 stream error {:#x}", code.0),
            Error::Connection(code) => write!(f, "HTTP/3 connection error {:#x}", code.0),
        }
    }
}

impl std::error::Error for Error {}
