//! Messages to the server. Each function returns the bytes of whole
//! messages; nothing here touches a socket.
//!
//! SQL text and parameter values travel in different places of the
//! protocol: `Parse` carries the SQL, `Bind` carries the values, each with
//! its own length. A value can never become part of the SQL, and there is
//! deliberately no function that builds SQL from values.

use crate::error::Error;

/// Protocol version 3.0: major 3 in the high 16 bits, minor 0 in the low.
pub const PROTOCOL_3_0: i32 = 196608;

/// The most parameters one statement takes (the count is a 16-bit field).
pub const MAX_PARAMS: usize = 32767;

fn check_text(text: &str, what: &'static str) -> Result<(), Error> {
    if text.as_bytes().contains(&0) { Err(Error::BadRequest(what)) } else { Ok(()) }
}

fn cstr(out: &mut Vec<u8>, text: &str) {
    out.extend_from_slice(text.as_bytes());
    out.push(0);
}

/// Appends one message: the type byte (none for the startup message), the
/// length and the body, which `fill` writes.
fn message(out: &mut Vec<u8>, ty: Option<u8>, fill: impl FnOnce(&mut Vec<u8>)) -> Result<(), Error> {
    let mut body = Vec::new();
    fill(&mut body);
    let length = i32::try_from(body.len() + 4).map_err(|_| Error::TooLarge("a message to the server"))?;
    if let Some(ty) = ty {
        out.push(ty);
    }
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(&body);
    Ok(())
}

/// `StartupMessage`: the version and `name`/`value` pairs such as `user`.
pub fn startup(params: &[(&str, &str)]) -> Result<Vec<u8>, Error> {
    for (name, value) in params {
        check_text(name, "a start-up name has a NUL byte")?;
        check_text(value, "a start-up value has a NUL byte")?;
    }
    let mut out = Vec::new();
    message(&mut out, None, |b| {
        b.extend_from_slice(&PROTOCOL_3_0.to_be_bytes());
        for (name, value) in params {
            cstr(b, name);
            cstr(b, value);
        }
        b.push(0);
    })?;
    Ok(out)
}

/// `SSLRequest`: eight bytes, a length of 8 and the code 80877103. It has no type byte and no version; the server
/// answers with one byte.
pub fn ssl_request() -> [u8; 8] {
    let mut out = [0u8; 8];
    out[..4].copy_from_slice(&8i32.to_be_bytes());
    out[4..].copy_from_slice(&crate::upgrade::SSL_REQUEST_CODE.to_be_bytes());
    out
}

/// `SASLInitialResponse`: the mechanism and the first message.
pub fn sasl_initial(mechanism: &str, data: &[u8]) -> Result<Vec<u8>, Error> {
    check_text(mechanism, "the SASL mechanism has a NUL byte")?;
    let mut out = Vec::new();
    message(&mut out, Some(b'p'), |b| {
        cstr(b, mechanism);
        b.extend_from_slice(&(data.len() as i32).to_be_bytes());
        b.extend_from_slice(data);
    })?;
    Ok(out)
}

/// `SASLResponse`: a later message of the exchange.
pub fn sasl_response(data: &[u8]) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    message(&mut out, Some(b'p'), |b| b.extend_from_slice(data))?;
    Ok(out)
}

/// One whole extended-protocol round trip in one write: `Parse` the SQL as
/// the unnamed statement, `Bind` the values to the unnamed portal (every
/// value and every result column in text format), `Describe` the portal so
/// the column names come back, `Execute` with no row limit, `Sync`.
///
/// `None` is SQL NULL. After an error the server skips the rest up to
/// `Sync` and then answers `ReadyForQuery`, so the connection is in a
/// known state either way.
pub fn query(sql: &str, params: &[Option<String>]) -> Result<Vec<u8>, Error> {
    check_text(sql, "the SQL has a NUL byte")?;
    if params.len() > MAX_PARAMS {
        return Err(Error::BadRequest("too many parameters"));
    }
    let mut out = Vec::new();
    message(&mut out, Some(b'P'), |b| {
        cstr(b, ""); // the unnamed statement
        cstr(b, sql);
        b.extend_from_slice(&0i16.to_be_bytes()); // no types given: the server infers them
    })?;
    message(&mut out, Some(b'B'), |b| {
        cstr(b, ""); // the unnamed portal
        cstr(b, ""); // from the unnamed statement
        b.extend_from_slice(&0i16.to_be_bytes()); // no format codes: all values are text
        b.extend_from_slice(&(params.len() as i16).to_be_bytes());
        for value in params {
            match value {
                None => b.extend_from_slice(&(-1i32).to_be_bytes()),
                Some(text) => {
                    // The length is an Int32; a bigger value fails at `message` below.
                    b.extend_from_slice(&(text.len() as i32).to_be_bytes());
                    b.extend_from_slice(text.as_bytes());
                }
            }
        }
        b.extend_from_slice(&0i16.to_be_bytes()); // no result format codes: all text
    })?;
    message(&mut out, Some(b'D'), |b| {
        b.push(b'P');
        cstr(b, "");
    })?;
    message(&mut out, Some(b'E'), |b| {
        cstr(b, "");
        b.extend_from_slice(&0i32.to_be_bytes());
    })?;
    message(&mut out, Some(b'S'), |_| {})?;
    Ok(out)
}

/// `Terminate`: the orderly end of a session.
pub fn terminate() -> Vec<u8> {
    vec![b'X', 0, 0, 0, 4]
}
