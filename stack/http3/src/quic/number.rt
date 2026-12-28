//! Packet numbers (RFC 9000 section 17.1 and Appendix A). A packet has only
//! the last 1 to 4 bytes of its number, and the receiver finds the rest from
//! the largest number that it has opened.

use super::varint::MAX;

/// How many bytes of `number` to send, if the peer has acknowledged at most
/// `acked` in this space. `None` if 4 are too few, so that a packet has to be
/// acknowledged first, or if `number` isn't above `acked` or is over 2^62 - 1.
pub fn len(number: u64, acked: Option<u64>) -> Option<usize> {
    if number > MAX {
        return None;
    }
    let unacked = match acked {
        Some(acked) => number.checked_sub(acked).filter(|it| *it > 0)?,
        None => number + 1,
    };
    // The range that the bytes can tell apart has to be twice as large.
    (1..=4).find(|len| 2 * unacked <= 1 << (8 * len))
}

/// The number whose last `len` bytes (1 to 4) are `cut`, nearest to the one
/// after `largest`, which is the largest that was opened in this space.
pub fn restore(cut: u32, len: usize, largest: Option<u64>) -> u64 {
    let expected = largest.map_or(0, |it| it + 1);
    let window = 1u64 << (8 * len);
    let half = window / 2;
    let candidate = expected & !(window - 1) | cut as u64;
    if candidate + half <= expected && candidate + window <= MAX {
        candidate + window
    } else if candidate > expected + half && candidate >= window {
        candidate - window
    } else {
        candidate
    }
}
