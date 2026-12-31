//! The Shared Key signature of a request, as Microsoft's "Authorize with
//! Shared Key" page says for the Blob service since version 2015-02-21.
//!
//! The signature is the HMAC-SHA256, under the account's key, of a string
//! made of the method, eleven headers, the `x-ms-` headers and the resource.

use crate::base64;
use crypto::hmac::hmac_sha256;

/// An account's key, decoded. It is never printed.
#[derive(Clone)]
pub struct Key(Vec<u8>);

impl Key {
    /// The key as the portal shows it, in base64. `None` when it isn't base64
    /// or is empty.
    pub fn from_base64(text: &str) -> Option<Key> {
        base64::decode(text).filter(|bytes| !bytes.is_empty()).map(Key)
    }

    /// The signature of `text` under this key, in base64.
    pub fn sign(&self, text: &str) -> String {
        base64::encode(&hmac_sha256(&self.0, text.as_bytes()))
    }
}

impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Key([redacted])")
    }
}

/// What of a request is signed.
pub struct Request<'a> {
    pub method: &'a str,
    /// The path as it is sent, percent-encoded.
    pub path: &'a str,
    /// The query's parameters, decoded.
    pub query: &'a [(&'a str, &'a str)],
    /// The length of the body.
    pub length: usize,
    pub content_type: &'a str,
    /// The headers whose names start with `x-ms-`, names in lowercase.
    pub ms_headers: &'a [(&'a str, &'a str)],
}

/// The string that is signed.
pub fn string_to_sign(account: &str, request: &Request) -> String {
    // A length of zero is written as nothing.
    let length = if request.length == 0 { String::new() } else { request.length.to_string() };
    // Content-Encoding, Content-Language, Content-Length, Content-MD5,
    // Content-Type, Date, four conditions and Range. `x-ms-date` is sent in
    // place of `Date`.
    let headers = ["", "", &length, "", request.content_type, "", "", "", "", "", ""];
    let mut out = format!("{}\n{}\n", request.method, headers.join("\n"));

    let mut ms_headers = request.ms_headers.to_vec();
    ms_headers.sort_unstable();
    for (name, value) in ms_headers {
        out.push_str(&format!("{name}:{value}\n"));
    }

    out.push_str(&format!("/{account}{}", request.path));
    let mut query: Vec<(String, &str)> = request.query.iter().map(|(n, v)| (n.to_lowercase(), *v)).collect();
    query.sort_unstable();
    let mut last = None;
    for (name, value) in &query {
        // A name given twice has its values joined by commas.
        if last == Some(name) {
            out.push_str(&format!(",{value}"));
        } else {
            out.push_str(&format!("\n{name}:{value}"));
        }
        last = Some(name);
    }
    out
}
