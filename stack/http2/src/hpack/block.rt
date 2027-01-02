//! HPACK header blocks (RFC 7541 sections 4.2, 5.2 and 6): an `Encoder` that
//! turns a header list into one block and a `Decoder` that turns a block back
//! into the list, each keeping its own dynamic table in step with the peer's.
//!
//! The decoder refuses an index past the tables, a table size update above the
//! limit the settings allow or after the first header field of a block, a
//! string longer than the block, and a header list over its size limit
//! (counted as `name + value + 32` per field, as SETTINGS_MAX_HEADER_LIST_SIZE
//! counts it). A field sent as never indexed comes back marked `sensitive`, and
//! the encoder sends a sensitive field the same way, so it never enters a
//! dynamic table on any hop.

use super::table::{DynamicTable, Lookup, ENTRY_OVERHEAD};
use super::{huffman, integer, Error};

/// One header field of a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub name: Vec<u8>,
    pub value: Vec<u8>,
    /// Sent as "never indexed" (RFC 7541 section 6.2.3): no table ever holds it.
    pub sensitive: bool,
}

impl Header {
    /// A field that may be indexed.
    pub fn new(name: &[u8], value: &[u8]) -> Self {
        Header { name: name.to_vec(), value: value.to_vec(), sensitive: false }
    }

    /// A field that must never be indexed, such as a cookie or a password.
    pub fn sensitive(name: &[u8], value: &[u8]) -> Self {
        Header { name: name.to_vec(), value: value.to_vec(), sensitive: true }
    }

    /// Size as SETTINGS_MAX_HEADER_LIST_SIZE counts it: `name + value + 32`.
    pub fn size(&self) -> usize {
        self.name.len() + self.value.len() + ENTRY_OVERHEAD
    }
}

/// The initial SETTINGS_HEADER_TABLE_SIZE (RFC 7540 section 6.5.2).
pub const DEFAULT_TABLE_SIZE: usize = 4096;

/// Decodes header blocks, keeping the receiving dynamic table.
#[derive(Clone, Debug)]
pub struct Decoder {
    table: DynamicTable,
    /// The most a size update may ask for: our SETTINGS_HEADER_TABLE_SIZE.
    max_allowed: usize,
    /// The most a decoded list may weigh: our SETTINGS_MAX_HEADER_LIST_SIZE.
    max_list_size: usize,
}

impl Decoder {
    /// A decoder whose table may grow to `max_allowed` octets and whose lists
    /// may weigh `max_list_size` octets.
    pub fn new(max_allowed: usize, max_list_size: usize) -> Self {
        Decoder { table: DynamicTable::new(max_allowed), max_allowed, max_list_size }
    }

    /// The dynamic table, newest entry first.
    pub fn table(&self) -> &DynamicTable {
        &self.table
    }

    /// Decodes one complete header block. On an error the connection must be
    /// closed with COMPRESSION_ERROR: the table may be partly updated.
    pub fn decode(&mut self, block: &[u8]) -> Result<Vec<Header>, Error> {
        let mut out = Vec::new();
        let mut list_size: usize = 0;
        let mut pos = 0;
        let mut fields_seen = false;
        while pos < block.len() {
            let first = block[pos];
            let rest = &block[pos..];
            if first & 0x80 != 0 {
                // Indexed field (6.1).
                let (index, used) = integer::decode(7, rest)?;
                pos += used;
                let (name, value) = self.lookup(index)?;
                let header = Header { name: name.to_vec(), value: value.to_vec(), sensitive: false };
                list_size = self.add(&mut out, header, list_size)?;
                fields_seen = true;
            } else if first & 0xc0 == 0x40 {
                // Literal with incremental indexing (6.2.1).
                let (name, value, used) = self.literal(6, rest)?;
                pos += used;
                self.table.insert(name.clone(), value.clone());
                list_size = self.add(&mut out, Header { name, value, sensitive: false }, list_size)?;
                fields_seen = true;
            } else if first & 0xe0 == 0x20 {
                // Dynamic table size update (6.3): only before the first field.
                if fields_seen {
                    return Err(Error::MisplacedSizeUpdate);
                }
                let (size, used) = integer::decode(5, rest)?;
                pos += used;
                if size > self.max_allowed as u64 {
                    return Err(Error::TableSizeTooLarge);
                }
                self.table.set_max_size(size as usize);
            } else {
                // Literal without indexing (0000) or never indexed (0001) (6.2.2, 6.2.3).
                let sensitive = first & 0x10 != 0;
                let (name, value, used) = self.literal(4, rest)?;
                pos += used;
                list_size = self.add(&mut out, Header { name, value, sensitive }, list_size)?;
                fields_seen = true;
            }
        }
        Ok(out)
    }

    fn lookup(&self, index: u64) -> Result<(&[u8], &[u8]), Error> {
        let index = usize::try_from(index).map_err(|_| Error::InvalidIndex)?;
        self.table.get(index).ok_or(Error::InvalidIndex)
    }

    /// Reads a literal's name (by index, or as a string when the index is 0)
    /// and its value string.
    fn literal(&self, prefix: u8, input: &[u8]) -> Result<(Vec<u8>, Vec<u8>, usize), Error> {
        let (index, mut used) = integer::decode(prefix, input)?;
        let name = if index == 0 {
            let (name, n) = string(&input[used..])?;
            used += n;
            name
        } else {
            self.lookup(index)?.0.to_vec()
        };
        let (value, n) = string(&input[used..])?;
        Ok((name, value, used + n))
    }

    fn add(&self, out: &mut Vec<Header>, header: Header, list_size: usize) -> Result<usize, Error> {
        let total = list_size.saturating_add(header.size());
        if total > self.max_list_size {
            return Err(Error::HeaderListTooLarge);
        }
        out.push(header);
        Ok(total)
    }
}

/// Reads one string literal (5.2): an H bit, a 7-bit prefixed length, the octets.
fn string(input: &[u8]) -> Result<(Vec<u8>, usize), Error> {
    let &first = input.first().ok_or(Error::Truncated)?;
    let (len, used) = integer::decode(7, input)?;
    let end = usize::try_from(len).ok().and_then(|len| used.checked_add(len)).ok_or(Error::Truncated)?;
    let raw = input.get(used..end).ok_or(Error::Truncated)?;
    let bytes = if first & 0x80 != 0 { huffman::decode(raw)? } else { raw.to_vec() };
    Ok((bytes, end))
}

/// Encodes header blocks, keeping the sending dynamic table.
#[derive(Clone, Debug)]
pub struct Encoder {
    table: DynamicTable,
    /// Huffman-code a string when that makes it shorter.
    huffman: bool,
    /// Size updates owed at the start of the next block: the smallest size
    /// set since the last block, then the last one (RFC 7541 section 4.2).
    pending: Option<(usize, usize)>,
}

impl Encoder {
    /// An encoder with the default 4096-octet table.
    pub fn new(huffman: bool) -> Self {
        Encoder { table: DynamicTable::new(DEFAULT_TABLE_SIZE), huffman, pending: None }
    }

    /// The dynamic table, newest entry first.
    pub fn table(&self) -> &DynamicTable {
        &self.table
    }

    /// Uses `size` octets for the table from the next block on, as the peer's
    /// SETTINGS_HEADER_TABLE_SIZE allows. The next block starts with the
    /// update, preceded by the smallest size set in between when that was lower.
    pub fn set_max_table_size(&mut self, size: usize) {
        let low = match self.pending {
            Some((low, _)) => low.min(size),
            None => self.table.max_size().min(size),
        };
        self.pending = Some((low, size));
        self.table.set_max_size(size);
    }

    /// Appends one header block for `headers` to `out`.
    pub fn encode(&mut self, headers: &[Header], out: &mut Vec<u8>) {
        if let Some((low, last)) = self.pending.take() {
            if low < last {
                size_update(low, out);
            }
            size_update(last, out);
        }
        for header in headers {
            self.field(header, out);
        }
    }

    fn field(&mut self, header: &Header, out: &mut Vec<u8>) {
        let lookup = self.table.find(&header.name, &header.value);
        if header.sensitive {
            let name_index = match lookup {
                Lookup::Exact(i) | Lookup::NameOnly(i) => i,
                Lookup::None => 0,
            };
            self.literal(4, 0x10, name_index, header, out);
            return;
        }
        match lookup {
            Lookup::Exact(index) => push_int(7, 0x80, index, out),
            Lookup::NameOnly(index) => {
                self.literal(6, 0x40, index, header, out);
                self.table.insert(header.name.clone(), header.value.clone());
            }
            Lookup::None => {
                self.literal(6, 0x40, 0, header, out);
                self.table.insert(header.name.clone(), header.value.clone());
            }
        }
    }

    fn literal(&self, prefix: u8, pattern: u8, name_index: usize, header: &Header, out: &mut Vec<u8>) {
        push_int(prefix, pattern, name_index, out);
        if name_index == 0 {
            self.string(&header.name, out);
        }
        self.string(&header.value, out);
    }

    fn string(&self, bytes: &[u8], out: &mut Vec<u8>) {
        let coded = huffman::encoded_len(bytes);
        if self.huffman && coded < bytes.len() {
            push_int(7, 0x80, coded, out);
            huffman::encode(bytes, out);
        } else {
            push_int(7, 0x00, bytes.len(), out);
            out.extend_from_slice(bytes);
        }
    }
}

fn size_update(size: usize, out: &mut Vec<u8>) {
    push_int(5, 0x20, size, out);
}

/// Appends a prefixed integer; every prefix here is a constant in `1..=8`.
fn push_int(prefix: u8, pattern: u8, value: usize, out: &mut Vec<u8>) {
    // usize is at most 64 bits on every supported target.
    let _ = integer::encode(prefix, pattern, value as u64, out);
}
