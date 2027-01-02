//! QPACK (RFC 9204): the header fields of HTTP/3, compressed.
//!
//! It is HPACK for streams that arrive in any order. The dynamic table changes
//! only by instructions on a stream of its own, and each field section says how
//! many entries it needs, so it can wait for them. A second stream tells the
//! encoder what arrived. A [`Decoder`] and an [`Encoder`] each keep one table,
//! and the caller carries the bytes of both streams.
//!
//! The integers, the Huffman code and [`Header`] are those of `http2::hpack`,
//! which both RFCs share.

pub mod decoder;
pub mod encoder;
pub mod static_table;
pub mod table;

pub use decoder::{Decoder, Section};
pub use encoder::Encoder;
pub use http2::hpack::Header;

use http2::hpack::{Error, huffman, integer};

/// Appends `value` after the bits of `first` above its lowest `prefix_bits`.
fn write_integer(prefix_bits: u8, first: u8, value: u64, out: &mut Vec<u8>) {
    // It fails only for a prefix that isn't of 1 to 8 bits.
    integer::encode(prefix_bits, first, value, out).expect("the prefix has 1 to 8 bits");
}

/// Appends a string whose Huffman flag is the bit above the `prefix_bits` of its
/// length (RFC 9204 section 4.1.2), coded if that is shorter and `huffman` is set.
fn write_string(prefix_bits: u8, first: u8, text: &[u8], huffman: bool, out: &mut Vec<u8>) {
    let coded_len = huffman::encoded_len(text);
    if huffman && coded_len < text.len() {
        write_integer(prefix_bits, first | 1 << prefix_bits, coded_len as u64, out);
        huffman::encode(text, out);
    } else {
        write_integer(prefix_bits, first, text.len() as u64, out);
        out.extend_from_slice(text);
    }
}

/// Reads instructions and field lines from the front.
struct Reader<'a> {
    bytes: &'a [u8],
}

impl Reader<'_> {
    /// The next byte, which stays.
    fn peek(&self) -> Result<u8, Error> {
        self.bytes.first().copied().ok_or(Error::Truncated)
    }

    fn integer(&mut self, prefix_bits: u8) -> Result<u64, Error> {
        let (value, len) = integer::decode(prefix_bits, self.bytes)?;
        self.bytes = &self.bytes[len..];
        Ok(value)
    }

    /// A string of at most `limit` bytes. It is refused by its length alone, so
    /// nobody has to keep a longer one while it arrives.
    fn string(&mut self, prefix_bits: u8, limit: usize) -> Result<Vec<u8>, Error> {
        let (is_coded, text) = self.string_bytes(prefix_bits, limit)?;
        let text = if is_coded { huffman::decode(text)? } else { text.to_vec() };
        if text.len() > limit {
            return Err(Error::HeaderListTooLarge);
        }
        Ok(text)
    }
}

impl<'a> Reader<'a> {
    /// The bytes of a string as they were sent, and whether they are Huffman coded.
    fn string_bytes(&mut self, prefix_bits: u8, limit: usize) -> Result<(bool, &'a [u8]), Error> {
        let is_coded = self.peek()? >> prefix_bits & 1 == 1;
        let len = self.integer(prefix_bits)?;
        // The longest Huffman code has 30 bits, so 4 bytes hold at least 1.
        let longest = if is_coded { limit.saturating_mul(4) } else { limit };
        if len > longest as u64 {
            return Err(Error::HeaderListTooLarge);
        }
        let (text, rest) = self.bytes.split_at_checked(len as usize).ok_or(Error::Truncated)?;
        self.bytes = rest;
        Ok((is_coded, text))
    }
}
