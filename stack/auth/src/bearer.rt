//! The `Authorization: Bearer` field (RFC 6750, section 2.1) and the `401`
//! answer (section 3).
//!
//! ```text
//! credentials = "Bearer" 1*SP b64token
//! b64token    = 1*( ALPHA / DIGIT / "-" / "." / "_" / "~" / "+" / "/" ) *"="
//! ```
//!
//! The scheme is matched without regard to case (RFC 9110, section 11.1).

use http::request::Request;
use http::response::Response;

/// The longest token read, in bytes. A JWT from `token::issue` is far
/// shorter; the head limit of `http` would stop a much longer one anyway.
pub const MAX_TOKEN: usize = 8192;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// No `Authorization` field: answer `unauthorized(realm, None)`.
    Missing,
    /// A field that is not one bearer token: answer
    /// `unauthorized(realm, Some(Error::InvalidRequest))`.
    Malformed,
}

/// The error codes of RFC 6750, section 3.1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The request is malformed: answer 400.
    InvalidRequest,
    /// The token is expired, revoked or not good: answer 401.
    InvalidToken,
    /// The token is good but does not reach this: answer 403.
    InsufficientScope,
}

impl Error {
    fn code(self) -> &'static str {
        match self {
            Error::InvalidRequest => "invalid_request",
            Error::InvalidToken => "invalid_token",
            Error::InsufficientScope => "insufficient_scope",
        }
    }

    fn status(self) -> u16 {
        match self {
            Error::InvalidRequest => 400,
            Error::InvalidToken => 401,
            Error::InsufficientScope => 403,
        }
    }
}

/// The token of the request's one `Authorization: Bearer` field.
pub fn token(request: &Request) -> Result<&str, Refused> {
    let mut fields = request.headers.iter().filter(|(name, _)| name.eq_ignore_ascii_case("authorization"));
    let value = match (fields.next(), fields.next()) {
        (None, _) => return Err(Refused::Missing),
        (Some((_, value)), None) => value.as_str(),
        (Some(_), Some(_)) => return Err(Refused::Malformed),
    };
    let (scheme, rest) = value.split_once(' ').ok_or(Refused::Malformed)?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return Err(Refused::Malformed);
    }
    let token = rest.trim_start_matches(' ');
    if is_b64token(token) {
        Ok(token)
    } else {
        Err(Refused::Malformed)
    }
}

fn is_b64token(token: &str) -> bool {
    let body = token.trim_end_matches('=');
    !body.is_empty()
        && token.len() <= MAX_TOKEN
        && body.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~' | b'+' | b'/'))
}

/// The answer that asks for a bearer token: `401` with
/// `WWW-Authenticate: Bearer realm="REALM"`, and with `error="..."` when
/// there is one (then the status is the one section 3.1 names). `None`
/// when the realm holds a byte that would end or escape the quoted
/// string: `"`, `\`, or anything outside visible ASCII and space.
pub fn unauthorized(realm: &str, error: Option<Error>) -> Option<Response> {
    if !realm.bytes().all(|b| (b' '..=b'~').contains(&b) && b != b'"' && b != b'\\') {
        return None;
    }
    let mut challenge = format!("Bearer realm=\"{realm}\"");
    let status = match error {
        Some(error) => {
            challenge.push_str(&format!(", error=\"{}\"", error.code()));
            error.status()
        }
        None => 401,
    };
    Response::text(status, "authorization required\n").header("WWW-Authenticate", &challenge).ok()
}
