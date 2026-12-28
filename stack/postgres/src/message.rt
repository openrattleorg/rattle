//! Messages from the server, and the decoder that reads them out of bytes.
//!
//! The wire format is "Message Formats" in the PostgreSQL docs (chapter
//! "Frontend/Backend Protocol", version 3.0): one type byte, a big-endian
//! `Int32` length that counts itself but not the type byte, then the body.
//!
//! What the decoder keeps:
//! - Bytes may arrive in any split: `feed` takes whatever came and `next`
//!   gives a message only when all of it is there.
//! - The length is checked against `max_message` as soon as the five header
//!   bytes are in, before anything is buffered for the body, so a server
//!   cannot make us allocate by lying about a length.
//! - Every count and length inside a body is checked against the bytes that
//!   are left before anything is allocated for it, and a body must be used
//!   up exactly.
//! - It never panics, whatever the bytes are. After a bad message it keeps
//!   returning that same error: the stream cannot be read on.

use crate::error::{Error, ServerError};

/// What `ReadyForQuery` says about the session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TxStatus {
    /// `I`: not in a transaction.
    Idle,
    /// `T`: inside a transaction block.
    InTransaction,
    /// `E`: inside a transaction block that failed; only `ROLLBACK` is accepted.
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    pub name: String,
    /// The OID of the column's type (23 is `int4`, 25 `text`, ...).
    pub type_oid: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Backend {
    AuthOk,
    AuthCleartext,
    AuthMd5,
    /// The mechanism names, in the server's order of preference.
    AuthSasl(Vec<String>),
    AuthSaslContinue(Vec<u8>),
    AuthSaslFinal(Vec<u8>),
    /// Kerberos, GSS, SSPI, or a code this client does not know.
    AuthOther(i32),
    ParameterStatus { name: String, value: String },
    BackendKeyData { pid: i32, key: Vec<u8> },
    ReadyForQuery(TxStatus),
    Error(ServerError),
    Notice(ServerError),
    Notification { pid: i32, channel: String, payload: String },
    ParseComplete,
    BindComplete,
    CloseComplete,
    NoData,
    ParameterDescription(Vec<u32>),
    RowDescription(Vec<Column>),
    DataRow(Vec<Option<Vec<u8>>>),
    CommandComplete(String),
    EmptyQuery,
    PortalSuspended,
    /// `v`: the server speaks an older minor version than asked. We ask for 3.0 and no options, so it is harmless.
    NegotiateProtocolVersion,
    /// `d`: copy data, sent by the server in a `COPY TO STDOUT`.
    CopyData(Vec<u8>),
    /// `c`: the server is done sending copy data.
    CopyDone,
    /// `G`: the server is ready to receive `COPY FROM STDIN` data. The body
    /// holds the format codes.
    CopyIn(Vec<u8>),
    /// `H`: the server is ready to send `COPY TO STDOUT` data. The body
    /// holds the format codes.
    CopyOut(Vec<u8>),
    /// `W`: both directions at once (streaming replication).
    CopyBoth(Vec<u8>),
}

/// Reads fields out of one message body, never past its end.
struct Reader<'a> {
    data: &'a [u8],
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        if n > self.data.len() {
            return Err(Error::Protocol("a message is shorter than its fields"));
        }
        let (head, rest) = self.data.split_at(n);
        self.data = rest;
        Ok(head)
    }
    fn u8(&mut self) -> Result<u8, Error> {
        Ok(self.take(1)?[0])
    }
    fn i16(&mut self) -> Result<i16, Error> {
        let b = self.take(2)?;
        Ok(i16::from_be_bytes([b[0], b[1]]))
    }
    fn i32(&mut self) -> Result<i32, Error> {
        let b = self.take(4)?;
        Ok(i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn u32(&mut self) -> Result<u32, Error> {
        Ok(self.i32()? as u32)
    }
    /// The bytes up to a NUL; the NUL is read too.
    fn cstr_bytes(&mut self) -> Result<&'a [u8], Error> {
        let Some(end) = self.data.iter().position(|&b| b == 0) else {
            return Err(Error::Protocol("a string has no end"));
        };
        let s = self.take(end)?;
        self.take(1)?;
        Ok(s)
    }
    fn cstr(&mut self) -> Result<String, Error> {
        String::from_utf8(self.cstr_bytes()?.to_vec()).map_err(|_| Error::Protocol("a string is not UTF-8"))
    }
    fn rest(&mut self) -> &'a [u8] {
        std::mem::take(&mut self.data)
    }
    fn finish(&self) -> Result<(), Error> {
        if self.data.is_empty() { Ok(()) } else { Err(Error::Protocol("a message has bytes left over")) }
    }
}

/// Reads `ErrorResponse` and `NoticeResponse` fields. A text field that is
/// not UTF-8 is read lossily: an error that cannot be shown helps nobody.
fn fields(r: &mut Reader) -> Result<ServerError, Error> {
    let mut error = ServerError::default();
    let mut severity = String::new();
    let mut non_localized = String::new();
    loop {
        let code = r.u8()?;
        if code == 0 {
            break;
        }
        let value = String::from_utf8_lossy(r.cstr_bytes()?).into_owned();
        match code {
            b'S' => severity = value,
            b'V' => non_localized = value,
            b'C' => error.sqlstate = value,
            b'M' => error.message = value,
            b'D' => error.detail = Some(value),
            b'H' => error.hint = Some(value),
            b'P' => error.position = value.parse().ok(),
            _ => {} // unknown fields are ignored, as the docs ask
        }
    }
    error.severity = if non_localized.is_empty() { severity } else { non_localized };
    r.finish()?;
    Ok(error)
}

fn authentication(r: &mut Reader) -> Result<Backend, Error> {
    let code = r.i32()?;
    let message = match code {
        0 => Backend::AuthOk,
        3 => Backend::AuthCleartext,
        5 => {
            r.take(4)?; // the salt
            Backend::AuthMd5
        }
        10 => {
            let mut names = Vec::new();
            loop {
                let name = r.cstr()?;
                if name.is_empty() {
                    break;
                }
                names.push(name);
            }
            Backend::AuthSasl(names)
        }
        11 => Backend::AuthSaslContinue(r.rest().to_vec()),
        12 => Backend::AuthSaslFinal(r.rest().to_vec()),
        other => {
            r.rest();
            Backend::AuthOther(other)
        }
    };
    r.finish()?;
    Ok(message)
}

fn row_description(r: &mut Reader) -> Result<Backend, Error> {
    let n = r.i16()?;
    if n < 0 {
        return Err(Error::Protocol("a negative column count"));
    }
    // A field is at least 19 bytes: a NUL and 18 bytes of numbers.
    let mut columns = Vec::with_capacity((n as usize).min(r.data.len() / 19));
    for _ in 0..n {
        let name = r.cstr()?;
        r.i32()?; // table OID
        r.i16()?; // attribute number
        let type_oid = r.u32()?;
        r.i16()?; // type size
        r.i32()?; // type modifier
        r.i16()?; // format code
        columns.push(Column { name, type_oid });
    }
    r.finish()?;
    Ok(Backend::RowDescription(columns))
}

fn data_row(r: &mut Reader) -> Result<Backend, Error> {
    let n = r.i16()?;
    if n < 0 {
        return Err(Error::Protocol("a negative column count"));
    }
    if n as usize * 4 > r.data.len() {
        return Err(Error::Protocol("a row has more columns than bytes"));
    }
    let mut values = Vec::with_capacity(n as usize);
    for _ in 0..n {
        let len = r.i32()?;
        if len == -1 {
            values.push(None);
        } else if len < 0 {
            return Err(Error::Protocol("a negative value length"));
        } else {
            // `take` checks the length against what is left before we copy.
            values.push(Some(r.take(len as usize)?.to_vec()));
        }
    }
    r.finish()?;
    Ok(Backend::DataRow(values))
}

/// Decodes one message body of type `ty`.
pub fn decode_body(ty: u8, body: &[u8]) -> Result<Backend, Error> {
    let mut r = Reader { data: body };
    let message = match ty {
        b'R' => return authentication(&mut r),
        b'S' => Backend::ParameterStatus { name: r.cstr()?, value: r.cstr()? },
        b'K' => {
            // Int32 pid || Int32 secret: the key is exactly four bytes, and
            // `finish` below refuses any byte that trails the eighth.
            let pid = r.i32()?;
            let key = r.take(4)?;
            Backend::BackendKeyData { pid, key: key.to_vec() }
        }
        b'Z' => Backend::ReadyForQuery(match r.u8()? {
            b'I' => TxStatus::Idle,
            b'T' => TxStatus::InTransaction,
            b'E' => TxStatus::Failed,
            _ => return Err(Error::Protocol("an unknown transaction status")),
        }),
        b'E' => Backend::Error(fields(&mut r)?),
        b'N' => Backend::Notice(fields(&mut r)?),
        b'A' => Backend::Notification { pid: r.i32()?, channel: r.cstr()?, payload: r.cstr()? },
        b'1' => Backend::ParseComplete,
        b'2' => Backend::BindComplete,
        b'3' => Backend::CloseComplete,
        b'n' => Backend::NoData,
        b't' => {
            let n = r.i16()?;
            if n < 0 || n as usize * 4 > r.data.len() {
                return Err(Error::Protocol("a bad parameter count"));
            }
            let mut oids = Vec::with_capacity(n as usize);
            for _ in 0..n {
                oids.push(r.u32()?);
            }
            Backend::ParameterDescription(oids)
        }
        b'T' => return row_description(&mut r),
        b'D' => return data_row(&mut r),
        b'C' => Backend::CommandComplete(r.cstr()?),
        b'I' => Backend::EmptyQuery,
        b's' => Backend::PortalSuspended,
        b'v' => {
            r.rest();
            Backend::NegotiateProtocolVersion
        }
        b'G' => Backend::CopyIn(r.rest().to_vec()),
        b'H' => Backend::CopyOut(r.rest().to_vec()),
        b'W' => Backend::CopyBoth(r.rest().to_vec()),
        b'd' => Backend::CopyData(r.rest().to_vec()),
        b'c' => Backend::CopyDone,
        _ => return Err(Error::Protocol("an unknown message type")),
    };
    r.finish()?;
    Ok(message)
}

/// Collects bytes and hands out whole messages.
#[derive(Debug)]
pub struct Decoder {
    buf: Vec<u8>,
    start: usize,
    max_message: usize,
    failed: Option<Error>,
}

impl Decoder {
    /// `max_message` is the most bytes one message body may have.
    pub fn new(max_message: usize) -> Decoder {
        Decoder { buf: Vec::new(), start: 0, max_message, failed: None }
    }

    pub fn feed(&mut self, bytes: &[u8]) {
        if self.failed.is_none() {
            self.buf.extend_from_slice(bytes);
        }
    }

    /// The next whole message, or `None` if more bytes are needed.
    pub fn next_message(&mut self) -> Result<Option<Backend>, Error> {
        if let Some(e) = &self.failed {
            return Err(e.clone());
        }
        let result = self.step();
        if let Err(e) = &result {
            self.failed = Some(e.clone());
            self.buf = Vec::new();
            self.start = 0;
        }
        result
    }

    fn step(&mut self) -> Result<Option<Backend>, Error> {
        let have = &self.buf[self.start..];
        if have.len() < 5 {
            return Ok(None);
        }
        let ty = have[0];
        let length = i32::from_be_bytes([have[1], have[2], have[3], have[4]]);
        if length < 4 {
            return Err(Error::Protocol("a message length under 4"));
        }
        let body_len = length as usize - 4;
        if body_len > self.max_message {
            return Err(Error::TooLarge("a message from the server"));
        }
        if have.len() < 5 + body_len {
            return Ok(None);
        }
        let message = decode_body(ty, &have[5..5 + body_len])?;
        self.start += 5 + body_len;
        if self.start == self.buf.len() {
            self.buf.clear();
            self.start = 0;
        } else if self.start >= 64 * 1024 {
            self.buf.drain(..self.start);
            self.start = 0;
        }
        Ok(Some(message))
    }

    /// Whether bytes are held that no message has used yet.
    pub fn has_pending(&self) -> bool {
        self.start < self.buf.len()
    }
}
