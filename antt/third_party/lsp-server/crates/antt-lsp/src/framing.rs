// Modified by Anthropic, 2026-12-15
// Modified by Open Rattle contributors, 2026-12-29

//! The base protocol's framing: `Content-Length: N\r\n\r\n` then N bytes of UTF-8 JSON.

use std::io::{self, BufRead, Read, Write};

pub(crate) const MAX_MESSAGE: usize = 256 << 20;
const MAX_HEADER_LINE: u64 = 8 << 10;
const MAX_HEADER: u64 = 16 << 10;

/// Only EOF between frames is clean. On a framing error the next boundary is unknown:
/// callers must stop, never look for a header inside the untrusted body.
pub fn read_message(input: &mut impl BufRead) -> io::Result<Option<Vec<u8>>> {
    let mut headers = input.by_ref().take(MAX_HEADER);
    let mut length = None;
    let mut line = Vec::new();
    loop {
        line.clear();
        let n = headers
            .by_ref()
            .take(MAX_HEADER_LINE + 1)
            .read_until(b'\n', &mut line)?;
        if n as u64 > MAX_HEADER_LINE {
            return Err(invalid("LSP header line exceeds 8 KiB".into()));
        }
        if n == 0 && headers.limit() == MAX_HEADER {
            return Ok(None);
        }
        if !line.ends_with(b"\n") {
            if headers.limit() == 0 {
                return Err(invalid("LSP headers exceed 16 KiB".into()));
            }
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "truncated LSP header",
            ));
        }
        let field = line
            .strip_suffix(b"\r\n")
            .ok_or_else(|| invalid("expected CRLF".into()))?;
        if field.is_empty() {
            break;
        }
        if !field
            .iter()
            .all(|b| b.is_ascii_graphic() || matches!(b, b' ' | b'\t'))
        {
            return Err(invalid("invalid byte in LSP header".into()));
        }
        let (name, value) = std::str::from_utf8(field)
            .expect("ASCII")
            .split_once(':')
            .ok_or_else(|| invalid("missing colon in LSP header".into()))?;
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
        {
            return Err(invalid("invalid LSP header name".into()));
        }
        if name.eq_ignore_ascii_case("Content-Length") {
            if length.is_some() {
                return Err(invalid("duplicate Content-Length".into()));
            }
            let value = value.trim_matches([' ', '\t']);
            if !value.bytes().all(|b| b.is_ascii_digit()) {
                return Err(invalid("expected decimal Content-Length".into()));
            }
            let n: usize = value
                .parse()
                .map_err(|_| invalid("invalid Content-Length".into()))?;
            if n > MAX_MESSAGE {
                return Err(invalid(format!("Content-Length {n} exceeds {MAX_MESSAGE}")));
            }
            length = Some(n);
        } else if name.eq_ignore_ascii_case("Content-Type") {
            // UTF-8 is the default. Earlier clients spell it "utf8".
            for param in value.split(';').skip(1) {
                let (key, encoding) = param.split_once('=').unwrap_or((param, ""));
                if key.trim().eq_ignore_ascii_case("charset") {
                    let value = encoding.trim();
                    let charset = value
                        .strip_prefix('"')
                        .and_then(|s| s.strip_suffix('"'))
                        .unwrap_or(value);
                    if !charset.eq_ignore_ascii_case("utf-8")
                        && !charset.eq_ignore_ascii_case("utf8")
                    {
                        return Err(invalid("expected a UTF-8 LSP body".into()));
                    }
                }
            }
        }
    }
    let n = length.ok_or_else(|| invalid("message without Content-Length".into()))?;
    // Grow with the bytes received, so even an allowed length cannot reserve a huge
    // buffer for an empty or truncated body.
    let mut body = Vec::new();
    input.take(n as u64).read_to_end(&mut body)?;
    if body.len() != n {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "truncated LSP body",
        ));
    }
    Ok(Some(body))
}

pub fn write_message(output: &mut impl Write, body: &serde_json::Value) -> io::Result<()> {
    let bytes = serde_json::to_vec(body).map_err(io::Error::other)?;
    write!(output, "Content-Length: {}\r\n\r\n", bytes.len())?;
    output.write_all(&bytes)?;
    output.flush()
}

fn invalid(msg: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}
