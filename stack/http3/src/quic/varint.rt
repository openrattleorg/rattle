//! Integers of 1, 2, 4 or 8 bytes (RFC 9000 section 16). The two highest bits
//! of the first byte say how many.

/// The largest value: 2^62 - 1.
pub const MAX: u64 = (1 << 62) - 1;

/// A value over [`MAX`] has no encoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooLarge;

impl std::fmt::Display for TooLarge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the value is over 2^62 - 1")
    }
}

impl std::error::Error for TooLarge {}

/// The bytes that the shortest encoding of `value` takes.
pub fn len(value: u64) -> Result<usize, TooLarge> {
    match value {
        0..=0x3f => Ok(1),
        0x40..=0x3fff => Ok(2),
        0x4000..=0x3fff_ffff => Ok(4),
        0x4000_0000..=MAX => Ok(8),
        _ => Err(TooLarge),
    }
}

/// Appends the shortest encoding of `value`. On an error `out` is not changed.
pub fn write(value: u64, out: &mut Vec<u8>) -> Result<(), TooLarge> {
    let len = len(value)?;
    let prefix: u64 = match len {
        1 => 0,
        2 => 1,
        4 => 2,
        _ => 3,
    };
    let bytes = (value | prefix << (8 * len - 2)).to_be_bytes();
    out.extend_from_slice(&bytes[8 - len..]);
    Ok(())
}

/// Reads the bytes of a packet from the front. Each method returns `None`, and
/// moves nothing, if fewer bytes are left than it needs.
#[derive(Clone, Debug)]
pub struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Reader<'a> {
        Reader { bytes, at: 0 }
    }

    /// How many bytes were read.
    pub fn position(&self) -> usize {
        self.at
    }

    /// How many bytes are left.
    pub fn left(&self) -> usize {
        self.bytes.len() - self.at
    }

    pub fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        if count > self.left() {
            return None;
        }
        let taken = &self.bytes[self.at..self.at + count];
        self.at += count;
        Some(taken)
    }

    pub fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        let mut array = [0; N];
        array.copy_from_slice(self.take(N)?);
        Some(array)
    }

    pub fn u8(&mut self) -> Option<u8> {
        Some(self.array::<1>()?[0])
    }

    pub fn u32(&mut self) -> Option<u32> {
        Some(u32::from_be_bytes(self.array()?))
    }

    /// An integer in any of its encodings, not only the shortest.
    pub fn varint(&mut self) -> Option<u64> {
        let first = *self.bytes.get(self.at)?;
        let mut value = (first & 0x3f) as u64;
        for byte in &self.take(1 << (first >> 6))?[1..] {
            value = value << 8 | *byte as u64;
        }
        Some(value)
    }

    /// Bytes after their length as an integer.
    pub fn counted(&mut self) -> Option<&'a [u8]> {
        let mut ahead = self.clone();
        let count = usize::try_from(ahead.varint()?).ok()?;
        let taken = ahead.take(count)?;
        *self = ahead;
        Some(taken)
    }

    pub fn rest(&mut self) -> &'a [u8] {
        let rest = &self.bytes[self.at..];
        self.at = self.bytes.len();
        rest
    }
}
