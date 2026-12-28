//! The gzip layer: compresses a whole response body when the client accepts
//! gzip and the body is worth it.
//!
//! Owns: the choice of which responses to compress and the headers that go
//! with it (`Content-Encoding`, `Vary`, a weakened `ETag`). Never absorbs:
//! DEFLATE itself (`stack/compress`) or streamed bodies, which pass as they
//! are, since a stream cannot be compressed without holding it whole.
//!
//! A response is compressed when all of these hold:
//! - it has a body (not 1xx, 204, 304), not streamed, of `min_size` bytes or more;
//! - its `Content-Type` is text, JSON, JavaScript, XML, SVG or WebAssembly;
//! - it has no `Content-Encoding` and no `Content-Range`, and is not 206;
//! - the request's `Accept-Encoding` gives `gzip` (or `x-gzip`, or `*` when
//!   gzip is not named) a weight above 0;
//! - the gzip body is shorter.
//!
//! The answer then depends on `Accept-Encoding`, so every response that the
//! first three allow gets `Vary: Accept-Encoding`, compressed or not, so a
//! cache never gives a gzip body to a client that did not ask for one. A
//! strong `ETag` becomes weak when the body is compressed: the bytes differ
//! from those of the plain answer, so a strong tag would claim they are the
//! same (RFC 9110 section 8.8.1).

use crate::Layer;
use crate::headers::{list, rebuild, vary, with_field};
use http::response::Response;
use server::{Call, Handler};

/// Compresses responses with gzip.
#[derive(Clone, Copy, Debug)]
pub struct Gzip {
    min_size: usize,
}

impl Default for Gzip {
    fn default() -> Gzip {
        Gzip::new()
    }
}

impl Gzip {
    /// Bodies of 256 bytes or more: below that, the 18 bytes of gzip's
    /// header and trailer eat most of the gain.
    pub fn new() -> Gzip {
        Gzip { min_size: 256 }
    }

    /// Compresses bodies of `bytes` or more only.
    pub fn min_size(self, bytes: usize) -> Gzip {
        Gzip { min_size: bytes }
    }
}

impl Layer for Gzip {
    fn wrap(&self, inner: Handler) -> Handler {
        let gzip = *self;
        Box::new(move |call: &Call| gzip.apply(call, inner(call)))
    }
}

/// Media types whose bodies compress: text, and formats written as text or
/// with much repetition.
fn compressible(content_type: &str) -> bool {
    let media = content_type.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    let Some((kind, sub)) = media.split_once('/') else { return false };
    kind == "text"
        || (kind == "application"
            && matches!(sub, "json" | "javascript" | "xml" | "wasm" | "manifest+json" | "x-javascript"))
        || sub.ends_with("+json")
        || sub.ends_with("+xml")
}

/// Whether `Accept-Encoding` gives gzip a weight above 0 (RFC 9110 section
/// 12.5.3). A weight that cannot be read counts as 0.
fn accepts_gzip(call: &Call) -> bool {
    let items = list(&call.request.headers, "accept-encoding");
    let weight = |want: &dyn Fn(&str) -> bool| -> Option<bool> {
        let mut found = None;
        for item in &items {
            let mut parts = item.split(';');
            let coding = parts.next().unwrap_or("").trim();
            if !want(coding) {
                continue;
            }
            let mut positive = true;
            for param in parts {
                let (name, value) = param.split_once('=').unwrap_or((param, ""));
                if name.trim().eq_ignore_ascii_case("q") {
                    positive = value.trim().parse::<f32>().is_ok_and(|q| q > 0.0 && q <= 1.0);
                }
            }
            // The most specific item wins; of several, any 0 refuses.
            found = Some(found.unwrap_or(true) && positive);
        }
        found
    };
    weight(&|c| c.eq_ignore_ascii_case("gzip") || c.eq_ignore_ascii_case("x-gzip"))
        .or_else(|| weight(&|c| c == "*"))
        .unwrap_or(false)
}

fn header<'a>(response: &'a Response, name: &str) -> Option<&'a str> {
    response.headers().iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
}

impl Gzip {
    fn apply(&self, call: &Call, response: Response) -> Response {
        let eligible = response.has_body()
            && !response.is_streamed()
            && response.status != 206
            && response.body.len() >= self.min_size
            && header(&response, "content-encoding").is_none()
            && header(&response, "content-range").is_none()
            && header(&response, "content-type").is_some_and(compressible);
        if !eligible {
            return response;
        }
        let response = vary(response, "Accept-Encoding");
        if !accepts_gzip(call) {
            return response;
        }
        let packed = compress::gzip(&response.body);
        if packed.len() >= response.body.len() {
            return response;
        }
        let mut out = rebuild(response, |headers| {
            headers
                .into_iter()
                .map(|(name, value)| {
                    if name.eq_ignore_ascii_case("etag") && value.starts_with('"') {
                        (name, format!("W/{value}"))
                    } else {
                        (name, value)
                    }
                })
                .collect()
        });
        out.body = packed;
        with_field(out, "Content-Encoding", "gzip")
    }
}

#[cfg(test)]
mod tests;
