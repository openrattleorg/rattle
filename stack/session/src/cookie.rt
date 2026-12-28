//! Cookies: reading the `Cookie` field and writing `Set-Cookie`.
//!
//! Owns: `Cookies` (what a request sends) and `SetCookie` (what we send).
//! Sources: RFC 6265, and the server profile of its successor,
//! `draft-ietf-httpbis-rfc6265bis` (RFC 10025 once published), sections
//! 4.1 and 4.2. The grammar of a name is a token (RFC 9110 section 5.6.2),
//! of a value the cookie octets (bis section 4.1.1).
//!
//! Reading is forgiving, because browsers and proxies are not tidy: a pair
//! that is not well formed is ignored and the rest is read. Writing is
//! strict, because a mistake there is ours: `SetCookie::build` refuses
//! anything outside the grammar instead of cleaning it up.

use http::request::Request;
use http::response::Response;

/// The most a name and a value may take together (bis section 5.6).
pub const MAX_PAIR: usize = 4096;
/// The longest an attribute value may be (bis section 5.6).
pub const MAX_ATTRIBUTE: usize = 1024;
/// The longest lifetime a browser keeps: 400 days (bis section 5.5).
pub const MAX_LIFETIME: u64 = 34_560_000;

fn is_token(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}

fn is_cookie_octet(b: &u8) -> bool {
    matches!(b, 0x21 | 0x23..=0x2b | 0x2d..=0x3a | 0x3c..=0x5b | 0x5d..=0x7e)
}

/// `cookie-value`: cookie octets, or cookie octets between two quotes. The
/// quotes are part of the value.
fn is_value(value: &str) -> bool {
    let bytes = value.as_bytes();
    let inner = match bytes {
        [b'"', inner @ .., b'"'] => inner,
        _ => bytes,
    };
    inner.iter().all(is_cookie_octet)
}

fn trim(s: &str) -> &str {
    s.trim_matches(|c| c == ' ' || c == '\t')
}

/// The cookies a request sent, in the order sent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cookies {
    pairs: Vec<(String, String)>,
}

impl Cookies {
    /// Reads one `Cookie` field value. Pairs are split at `;`, and name and
    /// value at the first `=`, with spaces and tabs around each dropped.
    /// A pair that is not `token = value` as bis section 4.1.1 says, or
    /// whose name and value are over `MAX_PAIR` bytes, is ignored.
    pub fn parse(field: &str) -> Cookies {
        Cookies::parse_fields([field])
    }

    /// Reads several `Cookie` fields as one list (RFC 9110 section 5.3 says
    /// they may be joined, and HTTP/2 clients split them).
    pub fn parse_fields<'a>(fields: impl IntoIterator<Item = &'a str>) -> Cookies {
        let mut pairs = Vec::new();
        for field in fields {
            for part in field.split(';') {
                let Some((name, value)) = trim(part).split_once('=') else { continue };
                let (name, value) = (trim(name), trim(value));
                if is_token(name) && is_value(value) && name.len() + value.len() <= MAX_PAIR {
                    pairs.push((name.to_string(), value.to_string()));
                }
            }
        }
        Cookies { pairs }
    }

    /// Every `Cookie` field of the request.
    pub fn from_request(request: &Request) -> Cookies {
        Cookies::parse_fields(
            request.headers.iter().filter(|(name, _)| name.eq_ignore_ascii_case("cookie")).map(|(_, value)| value.as_str()),
        )
    }

    /// The first cookie called `name` (names are case sensitive). A browser
    /// sends the one with the longest path first (RFC 6265 section 5.4), but
    /// a site on a sibling domain can add another: when it matters, ask
    /// `all` and refuse a name that comes twice.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.pairs.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }

    /// Every cookie called `name`, in the order sent.
    pub fn all(&self, name: &str) -> Vec<&str> {
        self.pairs.iter().filter(|(n, _)| n == name).map(|(_, v)| v.as_str()).collect()
    }

    /// All pairs, in the order sent.
    pub fn pairs(&self) -> &[(String, String)] {
        &self.pairs
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SameSite {
    Strict,
    Lax,
    None,
}

/// What `SetCookie::build` found wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Invalid {
    /// The name is not a token.
    Name,
    /// The value has a byte outside the cookie octets.
    Value,
    /// Name and value together are over `MAX_PAIR`.
    TooLong,
    /// More than `MAX_LIFETIME` seconds.
    MaxAge,
    /// The path is empty, does not start with `/`, is over `MAX_ATTRIBUTE`,
    /// or has a control byte, a `;` or a space at its end.
    Path,
    /// Not a plain host name.
    Domain,
    /// A `__Secure-` or `__Host-` name without what the prefix promises.
    Prefix,
    /// `SameSite=None` without `Secure`, which browsers refuse.
    SameSiteNone,
    /// The response refused the field.
    Response,
}

/// A `Set-Cookie` field, built from safe defaults. Nothing is checked until
/// `build`, so the setters can be chained; `build` checks everything.
///
/// The defaults: `Path=/`, `Secure`, `HttpOnly`, `SameSite=Lax`, and no
/// `Domain`, which keeps the cookie to this host alone (bis section 4.1.3.2).
/// Turning `Secure` off is for plain-HTTP development only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetCookie {
    name: String,
    value: String,
    max_age: Option<u64>,
    path: String,
    domain: Option<String>,
    secure: bool,
    http_only: bool,
    same_site: SameSite,
}

impl SetCookie {
    pub fn new(name: &str, value: &str) -> SetCookie {
        SetCookie {
            name: name.to_string(),
            value: value.to_string(),
            max_age: None,
            path: "/".to_string(),
            domain: None,
            secure: true,
            http_only: true,
            same_site: SameSite::Lax,
        }
    }

    /// Tells the browser to drop the cookie. Give the same `path` and
    /// `domain` as when it was set, or the browser keeps it.
    pub fn delete(name: &str) -> SetCookie {
        SetCookie::new(name, "").max_age(0)
    }

    /// The lifetime in seconds. Without it the cookie ends with the browser
    /// session. `0` deletes it.
    pub fn max_age(mut self, seconds: u64) -> SetCookie {
        self.max_age = Some(seconds);
        self
    }

    pub fn path(mut self, path: &str) -> SetCookie {
        self.path = path.to_string();
        self
    }

    /// Shares the cookie with the subdomains too. Leave it out when you can.
    pub fn domain(mut self, domain: &str) -> SetCookie {
        self.domain = Some(domain.to_string());
        self
    }

    pub fn secure(mut self, on: bool) -> SetCookie {
        self.secure = on;
        self
    }

    pub fn http_only(mut self, on: bool) -> SetCookie {
        self.http_only = on;
        self
    }

    pub fn same_site(mut self, same_site: SameSite) -> SetCookie {
        self.same_site = same_site;
        self
    }

    /// The field value, or what is wrong with it.
    pub fn build(&self) -> Result<String, Invalid> {
        if !is_token(&self.name) {
            return Err(Invalid::Name);
        }
        if !is_value(&self.value) {
            return Err(Invalid::Value);
        }
        if self.name.len() + self.value.len() > MAX_PAIR {
            return Err(Invalid::TooLong);
        }
        if self.max_age.is_some_and(|n| n > MAX_LIFETIME) {
            return Err(Invalid::MaxAge);
        }
        let path = self.path.as_bytes();
        let path_ok = path.first() == Some(&b'/')
            && path.len() <= MAX_ATTRIBUTE
            && path.iter().all(|b| (0x20..=0x7e).contains(b) && *b != b';')
            && path.last() != Some(&b' ');
        if !path_ok {
            return Err(Invalid::Path);
        }
        if self.domain.as_deref().is_some_and(|d| !is_host(d)) {
            return Err(Invalid::Domain);
        }
        // The prefixes are matched without regard to case, as browsers do
        // (bis section 4.1.3 and the examples after it).
        let lower = self.name.to_ascii_lowercase();
        if (lower.starts_with("__secure-") || lower.starts_with("__host-")) && !self.secure {
            return Err(Invalid::Prefix);
        }
        if lower.starts_with("__host-") && (self.domain.is_some() || self.path != "/") {
            return Err(Invalid::Prefix);
        }
        if self.same_site == SameSite::None && !self.secure {
            return Err(Invalid::SameSiteNone);
        }
        let mut out = format!("{}={}", self.name, self.value);
        if let Some(n) = self.max_age {
            out.push_str(&format!("; Max-Age={n}"));
        }
        out.push_str(&format!("; Path={}", self.path));
        if let Some(domain) = &self.domain {
            out.push_str(&format!("; Domain={domain}"));
        }
        if self.secure {
            out.push_str("; Secure");
        }
        if self.http_only {
            out.push_str("; HttpOnly");
        }
        out.push_str(match self.same_site {
            SameSite::Strict => "; SameSite=Strict",
            SameSite::Lax => "; SameSite=Lax",
            SameSite::None => "; SameSite=None",
        });
        Ok(out)
    }

    /// Adds the field to `response`. A response may carry many cookies, one
    /// field each; a name must not appear twice (bis section 4.1.1).
    pub fn add_to(&self, response: Response) -> Result<Response, Invalid> {
        response.header("Set-Cookie", &self.build()?).map_err(|_| Invalid::Response)
    }
}

/// A host name as `Domain` takes it (RFC 1123 section 2.1): dot separated
/// labels of letters, digits and hyphens, none empty, none starting or
/// ending with a hyphen, none over 63 bytes. No leading dot.
fn is_host(host: &str) -> bool {
    host.len() <= 253
        && host.split('.').all(|label| {
            (1..=63).contains(&label.len())
                && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                && !label.starts_with('-')
                && !label.ends_with('-')
        })
}
