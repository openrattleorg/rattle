//! base64url without padding (RFC 4648 section 5), read strictly.
//!
//! Owns: `encode` and `decode`.
//! The one thing that matters here: a signature is made over bytes, so if
//! two texts decode to the same bytes, an attacker has a second spelling of
//! a value that was signed once. `decode` accepts only what `encode` can
//! write: no `=`, no `+` or `/`, no white space, and the unused bits of the
//! last character are zero (RFC 4648 section 3.5).

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// The text is not what `encode` writes for any bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotCanonical;

/// How many characters `encode` writes for `n` bytes.
pub fn encoded_len(n: usize) -> usize {
    n / 3 * 4 + match n % 3 {
        0 => 0,
        1 => 2,
        _ => 3,
    }
}

pub fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(encoded_len(bytes.len()));
    for group in bytes.chunks(3) {
        let n = group.iter().fold(0u32, |n, b| n << 8 | *b as u32) << (8 * (3 - group.len()));
        for i in 0..=group.len() {
            out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char); // no-panic-ok: the index is masked to 0..=63 and ALPHABET has 64 entries
        }
    }
    out
}

fn sextet(c: u8) -> Option<u32> {
    ALPHABET.iter().position(|a| *a == c).map(|i| i as u32)
}

pub fn decode(text: &str) -> Result<Vec<u8>, NotCanonical> {
    let text = text.as_bytes();
    // One leftover character carries 6 bits, which is not a whole byte.
    if text.len() % 4 == 1 {
        return Err(NotCanonical);
    }
    let mut out = Vec::with_capacity(text.len() / 4 * 3 + 2);
    for group in text.chunks(4) {
        let mut n = 0u32;
        for c in group {
            n = n << 6 | sextet(*c).ok_or(NotCanonical)?;
        }
        n <<= 6 * (4 - group.len());
        let bytes = group.len() * 6 / 8;
        // The bits past the last whole byte have to be zero.
        if n & (0x00ff_ffff >> (8 * bytes)) != 0 {
            return Err(NotCanonical);
        }
        out.extend_from_slice(n.to_be_bytes().get(1..1 + bytes).ok_or(NotCanonical)?);
    }
    Ok(out)
}
