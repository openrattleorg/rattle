//! HPACK prefix integer encoding and decoding (RFC 7541 section 5.1).

use super::Error;

/// Maximum continuation octets accepted for a `u64` integer (ceil(64 / 7) = 10).
const MAX_CONTINUATION_BYTES: usize = 10;

/// Encodes `value` using an `N`-bit prefix (`1 <= prefix_bits <= 8`), keeping
/// the high `8 - prefix_bits` bits of `first_byte_mask` intact.
pub fn encode(prefix_bits: u8, first_byte_mask: u8, value: u64, out: &mut Vec<u8>) -> Result<(), Error> {
    let max_prefix = prefix_max(prefix_bits)?;
    let high_bits = first_byte_mask & !(max_prefix as u8);
    if value < max_prefix {
        out.push(high_bits | (value as u8));
        return Ok(());
    }
    out.push(high_bits | (max_prefix as u8));
    let mut rem = value - max_prefix;
    while rem >= 128 {
        out.push(((rem as u8) & 0x7f) | 0x80);
        rem >>= 7;
    }
    out.push(rem as u8);
    Ok(())
}

/// Decodes an `N`-bit prefix integer from `input`, returning `(value, bytes_read)`.
pub fn decode(prefix_bits: u8, input: &[u8]) -> Result<(u64, usize), Error> {
    let max_prefix = prefix_max(prefix_bits)?;
    let &first = input.first().ok_or(Error::Truncated)?;
    let prefix_val = (first as u64) & max_prefix;
    if prefix_val < max_prefix {
        return Ok((prefix_val, 1));
    }

    let mut value = max_prefix;
    let mut shift: u32 = 0;
    let mut idx = 1;
    loop {
        let &byte = input.get(idx).ok_or(Error::Truncated)?;
        idx += 1;
        if idx > 1 + MAX_CONTINUATION_BYTES {
            return Err(Error::IntegerOverflow);
        }
        let low = (byte & 0x7f) as u64;
        if shift >= 64 || (low != 0 && low.leading_zeros() < shift) {
            return Err(Error::IntegerOverflow);
        }
        value = value.checked_add(low << shift).ok_or(Error::IntegerOverflow)?;
        if (byte & 0x80) == 0 {
            return Ok((value, idx));
        }
        if shift >= 63 {
            return Err(Error::IntegerOverflow);
        }
        shift += 7;
    }
}

fn prefix_max(prefix_bits: u8) -> Result<u64, Error> {
    if !(1..=8).contains(&prefix_bits) {
        return Err(Error::InvalidPrefix);
    }
    Ok((1u64 << prefix_bits) - 1)
}
