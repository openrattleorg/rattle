//! Percent-encoding for object keys and query parameters, as AWS Signature
//! Version 4 requires.
//!
//! Owns: `encode_path` (each `/`-separated segment encoded on its own) and
//! `encode_query` (keys and values encoded, then sorted by encoded key and
//! value). The unreserved set is exactly RFC 3986: `A-Z a-z 0-9 - _ . ~`.
//! Every other byte becomes `%XX` with uppercase hex digits.
//!
//! SigV4 encodes each path segment separately and leaves the `/` separators
//! as they are, so a key `a/b c` becomes `a/b%20c`. A query string is sorted
//! by the encoded key and then the encoded value, because the signature must
//! not depend on the order the caller wrote the parameters in.

/// The unreserved characters of RFC 3986: letters, digits, `-`, `_`, `.`, `~`.
fn is_unreserved(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"-_.~".contains(&b)
}

/// Encodes `bytes` as `%XX` for every byte that is not unreserved.
fn encode_bytes(bytes: &[u8], out: &mut String) {
    for &b in bytes {
        if is_unreserved(b) {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(char::from_digit((b >> 4) as u32, 16).unwrap().to_ascii_uppercase());
            out.push(char::from_digit((b & 0x0f) as u32, 16).unwrap().to_ascii_uppercase());
        }
    }
}

/// Encodes one path segment (no `/` inside it).
pub fn encode_segment(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    encode_bytes(segment.as_bytes(), &mut out);
    out
}

/// Encodes a full object key as a path: each `/`-separated segment is
/// encoded on its own and the `/` separators are kept. An empty key is `/`.
pub fn encode_path(key: &str) -> String {
    if key.is_empty() {
        return "/".to_string();
    }
    let mut out = String::with_capacity(key.len() + 1);
    out.push('/');
    for (i, segment) in key.split('/').enumerate() {
        if i > 0 {
            out.push('/');
        }
        encode_bytes(segment.as_bytes(), &mut out);
    }
    out
}

/// A query parameter: the raw key and value, before encoding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    pub key: String,
    pub value: String,
}

/// Encodes and sorts query parameters as SigV4 requires: each key and value
/// is percent-encoded, then the pairs are sorted by encoded key and then by
/// encoded value. The result is `key=value` pairs joined by `&`.
pub fn encode_query(params: &[Param]) -> String {
    let mut encoded: Vec<(String, String)> = params
        .iter()
        .map(|p| (encode_segment(&p.key), encode_segment(&p.value)))
        .collect();
    encoded.sort();
    encoded
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&")
}
