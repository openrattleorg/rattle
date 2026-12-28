//! A strict reader for DER (ITU-T X.690 section 10, the distinguished encoding
//! rules), and checks for the value types that certificates use.
//!
//! # What is refused
//!
//! DER is BER with one encoding for each value. A certificate that is signed
//! is signed as bytes, so a reader that accepts a second way to write the
//! same value lets two programs read one certificate differently. This reader
//! therefore refuses, instead of repairing:
//!
//! - a tag with a number of 31 or more (the multi-byte tag form): no certificate
//!   structure needs it ([`Error::HighTagNumber`]);
//! - the indefinite length `0x80` ([`Error::IndefiniteLength`]);
//! - a length that is longer than it needs to be (`0x81 0x05`, or `0x82 0x00 0x80`),
//!   and a length of more than four bytes ([`Error::BadLength`]);
//! - a length that runs past the end of the input ([`Error::Truncated`]);
//! - bytes left over after the structure ([`Error::TrailingData`]).
//!
//! # Bounds
//!
//! Nothing here copies: a [`Tlv`] points into the input. Reading a header
//! compares the length with what is left before any index is made, so no
//! length can make a read leave the input or allocate. The reader has no
//! recursion; the parsers above it descend one fixed level per structure, so
//! the depth of a certificate is bounded by the grammar and not by the input.
//!
//! # Value checks
//!
//! The free functions check the content of one primitive value: an INTEGER
//! is not empty and has no needless leading `0x00` or `0xFF` (X.690 8.3.2), a
//! BOOLEAN is `0x00` or `0xFF` (11.1), an OBJECT IDENTIFIER has no arc that
//! starts with `0x80` and does not end with a byte that has the top bit set
//! (8.19.2), and a BIT STRING has 0 to 7 unused bits, none at all if it is
//! empty, and those bits are zero (11.2.1).

use crate::error::{Error, Result};

/// Tag bytes of the types that certificates use. A context tag is made with
/// [`context`] or [`context_primitive`].
pub mod tag {
    pub const BOOLEAN: u8 = 0x01;
    pub const INTEGER: u8 = 0x02;
    pub const BIT_STRING: u8 = 0x03;
    pub const OCTET_STRING: u8 = 0x04;
    pub const NULL: u8 = 0x05;
    pub const OID: u8 = 0x06;
    pub const UTF8_STRING: u8 = 0x0C;
    pub const NUMERIC_STRING: u8 = 0x12;
    pub const PRINTABLE_STRING: u8 = 0x13;
    pub const TELETEX_STRING: u8 = 0x14;
    pub const IA5_STRING: u8 = 0x16;
    pub const UTC_TIME: u8 = 0x17;
    pub const GENERALIZED_TIME: u8 = 0x18;
    pub const VISIBLE_STRING: u8 = 0x1A;
    pub const UNIVERSAL_STRING: u8 = 0x1C;
    pub const BMP_STRING: u8 = 0x1E;
    pub const SEQUENCE: u8 = 0x30;
    pub const SET: u8 = 0x31;
}

/// The tag of the constructed context-specific type `[number]`, number below 31.
pub const fn context(number: u8) -> u8 {
    0xA0 | number
}

/// The tag of the primitive context-specific type `[number]`, number below 31.
pub const fn context_primitive(number: u8) -> u8 {
    0x80 | number
}

/// One element: its tag, its content, and all of its bytes with the header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tlv<'a> {
    pub tag: u8,
    pub content: &'a [u8],
    /// Header and content. This is what a signature covers for the `tbsCertificate`.
    pub raw: &'a [u8],
}

/// A cursor over a sequence of elements.
#[derive(Clone, Copy, Debug)]
pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Reader<'a> {
        Reader { data, pos: 0 }
    }

    pub fn is_empty(&self) -> bool {
        self.pos == self.data.len()
    }

    /// The tag of the next element, if there is one.
    pub fn peek_tag(&self) -> Option<u8> {
        self.data.get(self.pos).copied()
    }

    /// Reads the next element, whatever its tag.
    pub fn read(&mut self) -> Result<Tlv<'a>> {
        let start = self.pos;
        let rest = &self.data[start..];
        let (&tag, rest) = rest.split_first().ok_or(Error::Truncated)?;
        if tag & 0x1F == 0x1F {
            return Err(Error::HighTagNumber);
        }
        let (&first, rest) = rest.split_first().ok_or(Error::Truncated)?;
        let (len, header, rest) = if first < 0x80 {
            (usize::from(first), 2, rest)
        } else if first == 0x80 {
            return Err(Error::IndefiniteLength);
        } else {
            let n = usize::from(first & 0x7F);
            if n > 4 {
                return Err(Error::BadLength);
            }
            if n > rest.len() {
                return Err(Error::Truncated);
            }
            let (digits, rest) = rest.split_at(n);
            // The shortest form: no leading zero byte, and a value of 128 or more
            // (below that, the one-byte form is the only one).
            if digits[0] == 0 {
                return Err(Error::BadLength);
            }
            let mut value: u64 = 0;
            for &d in digits {
                value = (value << 8) | u64::from(d);
            }
            if value < 0x80 {
                return Err(Error::BadLength);
            }
            // At most four bytes, so this fits any usize of 32 bits or more.
            (usize::try_from(value).map_err(|_| Error::TooLarge)?, 2 + n, rest)
        };
        if len > rest.len() {
            return Err(Error::Truncated);
        }
        let end = start + header + len;
        self.pos = end;
        Ok(Tlv { tag, content: &rest[..len], raw: &self.data[start..end] })
    }

    /// Reads the next element and requires this tag.
    pub fn expect(&mut self, tag: u8) -> Result<Tlv<'a>> {
        let before = self.pos;
        let tlv = self.read()?;
        if tlv.tag != tag {
            self.pos = before;
            return Err(Error::UnexpectedTag);
        }
        Ok(tlv)
    }

    /// Reads the next element if it has this tag, and nothing otherwise (also
    /// at the end of the input).
    pub fn optional(&mut self, tag: u8) -> Result<Option<Tlv<'a>>> {
        if self.peek_tag() == Some(tag) {
            self.read().map(Some)
        } else {
            Ok(None)
        }
    }

    /// The next element with any tag, or `None` at the end of the input.
    pub fn optional_any(&mut self) -> Result<Option<Tlv<'a>>> {
        if self.is_empty() {
            Ok(None)
        } else {
            self.read().map(Some)
        }
    }

    /// Where the structure ends: [`Error::TrailingData`] if bytes are left.
    pub fn finish(&self) -> Result<()> {
        if self.is_empty() {
            Ok(())
        } else {
            Err(Error::TrailingData)
        }
    }
}

/// The content of an INTEGER, checked (X.690 8.3.2): not empty, and the first
/// nine bits are not all the same (that is a needless `0x00` or `0xFF`).
pub fn integer(content: &[u8]) -> Result<&[u8]> {
    match content {
        [] => Err(Error::BadInteger),
        [0x00, b, ..] if b & 0x80 == 0 => Err(Error::BadInteger),
        [0xFF, b, ..] if b & 0x80 != 0 => Err(Error::BadInteger),
        _ => Ok(content),
    }
}

/// The content of a non-negative INTEGER with its sign byte taken off:
/// big-endian digits with no leading zero. Zero is the one digit `0x00`.
/// A negative number is [`Error::BadInteger`].
pub fn non_negative_integer(content: &[u8]) -> Result<&[u8]> {
    let content = integer(content)?;
    if content[0] & 0x80 != 0 {
        return Err(Error::BadInteger);
    }
    Ok(if content.len() > 1 && content[0] == 0 { &content[1..] } else { content })
}

/// Like [`non_negative_integer`], and zero is refused too.
pub fn positive_integer(content: &[u8]) -> Result<&[u8]> {
    let digits = non_negative_integer(content)?;
    if digits == [0] {
        return Err(Error::BadInteger);
    }
    Ok(digits)
}

/// A non-negative INTEGER that fits in a `u32` (a path length, a version).
pub fn small_integer(content: &[u8]) -> Result<u32> {
    let content = integer(content)?;
    if content[0] & 0x80 != 0 {
        return Err(Error::BadInteger);
    }
    let digits = if content[0] == 0 { &content[1..] } else { content };
    if digits.len() > 4 {
        return Err(Error::BadInteger);
    }
    let mut value: u32 = 0;
    for &d in digits {
        value = (value << 8) | u32::from(d);
    }
    Ok(value)
}

/// The content of a BOOLEAN: `0xFF` is true, `0x00` is false, nothing else (X.690 11.1).
pub fn boolean(content: &[u8]) -> Result<bool> {
    match content {
        [0x00] => Ok(false),
        [0xFF] => Ok(true),
        _ => Err(Error::BadBoolean),
    }
}

/// A NULL has no content.
pub fn null(content: &[u8]) -> Result<()> {
    if content.is_empty() {
        Ok(())
    } else {
        Err(Error::BadNull)
    }
}

/// The content of an OBJECT IDENTIFIER, which is also what the crate uses to
/// compare identifiers: the bytes, not the numbers. It is checked for the form
/// (X.690 8.19.2): not empty, no arc that starts with `0x80`, and the last byte
/// ends an arc.
pub fn oid(content: &[u8]) -> Result<&[u8]> {
    if content.is_empty() || content.len() > 32 {
        return Err(Error::BadOid);
    }
    let mut at_start = true;
    for &b in content {
        if at_start && b == 0x80 {
            return Err(Error::BadOid);
        }
        at_start = b & 0x80 == 0;
    }
    if !at_start {
        return Err(Error::BadOid);
    }
    Ok(content)
}

/// The content of a BIT STRING as the count of unused bits and the bytes.
/// Unused bits are at most 7, none in an empty string, and they are zero (X.690 11.2.1).
pub fn bit_string(content: &[u8]) -> Result<(u8, &[u8])> {
    let (&unused, bytes) = content.split_first().ok_or(Error::BadBitString)?;
    if unused > 7 || (bytes.is_empty() && unused != 0) {
        return Err(Error::BadBitString);
    }
    if let Some(&last) = bytes.last() {
        if last & ((1u8 << unused) - 1) != 0 {
            return Err(Error::BadBitString);
        }
    }
    Ok((unused, bytes))
}

/// A BIT STRING that holds whole bytes (a key, a signature): no unused bits.
pub fn bit_string_bytes(content: &[u8]) -> Result<&[u8]> {
    match bit_string(content)? {
        (0, bytes) => Ok(bytes),
        _ => Err(Error::BadBitString),
    }
}
