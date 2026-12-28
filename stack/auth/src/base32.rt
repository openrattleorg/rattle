//! Base32 without padding (RFC 4648 section 6), read strictly.
//!
//! Owns: `encode` and `decode`, for the shared secret of one-time codes. Authenticator
//! apps show and read a secret as base32: the letters `A` to `Z` and the digits `2` to
//! `7`, five bits to a character.
//!
//! `encode` writes capital letters and no `=` padding, as the apps do. `decode` reads
//! capital and small letters alike (a person types the secret), and nothing else: no
//! `=`, no white space, no `0`, `1`, `8` or `9`. A text whose length cannot be a whole
//! number of bytes, or whose unused bits in the last character are not zero (RFC 4648
//! section 3.5), is refused, so that two texts never read as the same bytes unless
//! they differ only in case. A caller who wants to accept a secret typed in groups of
//! four with spaces or dashes takes those out before it calls `decode`.

const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// The text is not base32 that `encode` could have written, except for its case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotCanonical;

/// How many characters `encode` writes for `n` bytes.
pub fn encoded_len(n: usize) -> usize {
    n / 5 * 8
        + match n % 5 {
            0 => 0,
            1 => 2,
            2 => 4,
            3 => 5,
            _ => 7,
        }
}

/// The bytes as capital base32 with no padding.
pub fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(encoded_len(bytes.len()));
    let (mut acc, mut bits) = (0u32, 0u32);
    for &byte in bytes {
        acc = acc << 8 | byte as u32;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[(acc >> bits & 31) as usize] as char); // no-panic-ok: the index is masked with 31 and ALPHABET has 32 letters
        }
        acc &= (1 << bits) - 1;
    }
    if bits > 0 {
        out.push(ALPHABET[(acc << (5 - bits) & 31) as usize] as char); // no-panic-ok: the index is masked with 31 and ALPHABET has 32 letters
    }
    out
}

fn value(c: u8) -> Option<u32> {
    match c.to_ascii_uppercase() {
        c @ b'A'..=b'Z' => Some((c - b'A') as u32),
        c @ b'2'..=b'7' => Some((c - b'2') as u32 + 26),
        _ => None,
    }
}

/// The bytes that `text` spells, in capital or small letters.
pub fn decode(text: &str) -> Result<Vec<u8>, NotCanonical> {
    let mut out = Vec::with_capacity(text.len() * 5 / 8);
    let (mut acc, mut bits) = (0u32, 0u32);
    for &c in text.as_bytes() {
        acc = acc << 5 | value(c).ok_or(NotCanonical)?;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    // What is left is the padding of the last character. It must be fewer than five bits (more
    // would be a character that carries no byte: a length of 1, 3 or 6 mod 8), and all zero.
    if bits >= 5 || acc != 0 {
        return Err(NotCanonical);
    }
    Ok(out)
}
