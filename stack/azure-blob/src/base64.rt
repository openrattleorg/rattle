//! Base64 with padding (RFC 4648 section 4), which account keys and
//! signatures are written in. `decode` takes only the one way to write some
//! bytes: whole groups of four, padding at the end alone, unused bits zero.

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// What each byte stands for in `ALPHABET`, and 64 for a byte that is not in it:
/// one read for a character, where a search would go through the alphabet.
const VALUES: [u8; 256] = {
    let mut table = [64u8; 256];
    let mut i = 0;
    while i < 64 {
        table[ALPHABET[i] as usize] = i as u8; // no-panic-ok: runs when compiling, i < 64 and a u8 is below 256
        i += 1;
    }
    table
};

fn value(c: u8) -> Option<u32> {
    VALUES.get(usize::from(c)).filter(|&&v| v < 64).map(|&v| u32::from(v))
}

pub fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let mut block = [0u8; 3];
        block[..group.len()].copy_from_slice(group);
        let bits = u32::from_be_bytes([0, block[0], block[1], block[2]]);
        for i in 0..4 {
            if i <= group.len() {
                out.push(ALPHABET[(bits >> (18 - 6 * i)) as usize & 63] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The bytes that `text` writes, or `None` when it isn't base64.
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let padding = text.iter().rev().take_while(|&&c| c == b'=').count();
    if padding > 2 {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut bits, mut held) = (0u32, 0u32);
    for &c in &text[..text.len() - padding] {
        let value = value(c)?;
        bits = (bits << 6 | value) & 0xffff;
        held += 6;
        if held >= 8 {
            held -= 8;
            out.push((bits >> held) as u8);
        }
    }
    // The bits that are left over belong to no byte.
    if bits & ((1 << held) - 1) != 0 {
        return None;
    }
    Some(out)
}

#[cfg(test)]
mod values {
    #[test]
    fn every_byte_is_read_as_its_place_in_the_alphabet() {
        for c in 0..=u8::MAX {
            let place = super::ALPHABET.iter().position(|&a| a == c).map(|i| i as u32);
            assert_eq!(super::value(c), place, "byte {c}");
        }
    }
}
