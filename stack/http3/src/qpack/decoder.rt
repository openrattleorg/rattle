//! The receiving side of QPACK: the peer's encoder stream in, field sections
//! in, header fields out, and our decoder stream out.

use super::static_table::STATIC_TABLE;
use super::table::{ENTRY_OVERHEAD, Table};
use super::{Header, Reader, write_integer};
use crate::error::ErrorCode;
use http2::hpack::Error;
use std::collections::BTreeMap;

/// What became of a field section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Section {
    Fields(Vec<Header>),
    /// It needs entries that haven't arrived. Decode it again once
    /// [`Decoder::inserted`] is at least this, or cancel its stream.
    Blocked(u64),
    /// Its fields are larger than we take, in the count of
    /// SETTINGS_MAX_FIELD_SECTION_SIZE. The connection can go on: a server may
    /// answer 431.
    TooLarge,
}

/// Decodes the field sections of one connection.
pub struct Decoder {
    table: Table,
    max_capacity: u64,
    max_blocked: u64,
    max_section_size: u64,
    /// The start of an instruction whose end hasn't arrived.
    partial: Vec<u8>,
    /// By stream, the count that its section waits for. It may have arrived since.
    blocked: BTreeMap<u64, u64>,
    /// How many entries the peer knows that we have.
    known: u64,
    output: Vec<u8>,
}

impl Decoder {
    /// The first two are what our SETTINGS frame allows the peer:
    /// SETTINGS_QPACK_MAX_TABLE_CAPACITY and SETTINGS_QPACK_BLOCKED_STREAMS.
    pub fn new(max_capacity: u64, max_blocked: u64, max_section_size: u64) -> Decoder {
        Decoder {
            table: Table::default(),
            max_capacity,
            max_blocked,
            max_section_size,
            partial: Vec::new(),
            blocked: BTreeMap::new(),
            known: 0,
            output: Vec::new(),
        }
    }

    pub fn table(&self) -> &Table {
        &self.table
    }

    /// How many entries have arrived.
    pub fn inserted(&self) -> u64 {
        self.table.inserted()
    }

    /// Reads the next bytes of the peer's encoder stream, cut anywhere. Each
    /// error closes the connection.
    pub fn read_encoder_stream(&mut self, bytes: &[u8]) -> Result<(), ErrorCode> {
        let mut pending = std::mem::take(&mut self.partial);
        pending.extend_from_slice(bytes);
        let mut reader = Reader { bytes: &pending };
        while !reader.bytes.is_empty() {
            let start = reader.bytes;
            // An instruction is read only once all of it is here: reading the start of one again for each
            // piece that arrives would decode its name each time.
            match self.whole(Reader { bytes: start }).and_then(|()| self.instruction(&mut reader)) {
                Ok(true) => {}
                Err(Error::Truncated) => {
                    // No string is longer than the table, so this stays small.
                    let used = pending.len() - start.len();
                    // Without what was read, and without its room: a large piece would else stay allocated
                    // until the peer ends the last instruction of it.
                    self.partial = if used > 0 { pending[used..].to_vec() } else { pending };
                    return Ok(());
                }
                Ok(false) | Err(_) => return Err(ErrorCode::QPACK_ENCODER_STREAM_ERROR),
            }
        }
        Ok(())
    }

    /// Whether the instruction at the front has arrived whole, by the lengths it gives, with nothing decoded.
    fn whole(&self, mut reader: Reader<'_>) -> Result<(), Error> {
        let first = reader.peek()?;
        let limit = usize::try_from(self.table.capacity()).unwrap_or(usize::MAX);
        if first & 0x80 != 0 {
            reader.integer(6)?;
            reader.string_bytes(7, limit)?;
        } else if first & 0x40 != 0 {
            reader.string_bytes(5, limit)?;
            reader.string_bytes(7, limit)?;
        } else {
            // A new capacity, or a copy of an entry: one integer of 5 bits.
            reader.integer(5)?;
        }
        Ok(())
    }

    /// One instruction (RFC 9204 section 4.3). False if it asks for what the
    /// table can't do.
    fn instruction(&mut self, reader: &mut Reader<'_>) -> Result<bool, Error> {
        let first = reader.peek()?;
        // A string that doesn't fit the table is refused before it arrives.
        let limit = usize::try_from(self.table.capacity()).unwrap_or(usize::MAX);
        let (name, value) = if first & 0x80 != 0 {
            let index = reader.integer(6)?;
            let entry = if first & 0x40 != 0 { static_entry(index) } else { self.newest(index) };
            let Some((name, _)) = entry else {
                return Ok(false);
            };
            (name.to_vec(), reader.string(7, limit)?)
        } else if first & 0x40 != 0 {
            (reader.string(5, limit)?, reader.string(7, limit)?)
        } else if first & 0x20 != 0 {
            let capacity = reader.integer(5)?;
            let is_allowed = capacity <= self.max_capacity;
            if is_allowed {
                self.table.set_capacity(capacity);
            }
            return Ok(is_allowed);
        } else {
            let index = reader.integer(5)?;
            let Some((name, value)) = self.newest(index) else {
                return Ok(false);
            };
            (name.to_vec(), value.to_vec())
        };
        Ok(self.table.insert(name, value))
    }

    /// The entry with this many newer ones.
    fn newest(&self, relative: u64) -> Option<(&[u8], &[u8])> {
        self.table.get(self.table.inserted().checked_sub(1)?.checked_sub(relative)?)
    }

    /// Decodes the field section of one frame on `stream`. Each error closes
    /// the connection.
    pub fn decode(&mut self, stream: u64, section: &[u8]) -> Result<Section, ErrorCode> {
        let failed = |_| ErrorCode::QPACK_DECOMPRESSION_FAILED;
        let mut reader = Reader { bytes: section };
        let coded = reader.integer(8).map_err(failed)?;
        let required = self.required(coded).ok_or(ErrorCode::QPACK_DECOMPRESSION_FAILED)?;
        if required > self.table.inserted() {
            self.blocked.insert(stream, required);
            let inserted = self.table.inserted();
            self.blocked.retain(|_, it| *it > inserted);
            if self.blocked.len() as u64 > self.max_blocked {
                return Err(ErrorCode::QPACK_DECOMPRESSION_FAILED);
            }
            return Ok(Section::Blocked(required));
        }
        self.blocked.remove(&stream);
        let section = match self.fields(required, &mut reader) {
            Ok(Some(fields)) => Section::Fields(fields),
            Err(Error::HeaderListTooLarge) => Section::TooLarge,
            Ok(None) | Err(_) => return Err(ErrorCode::QPACK_DECOMPRESSION_FAILED),
        };
        if required > 0 {
            write_integer(7, 0x80, stream, &mut self.output);
            self.known = self.known.max(required);
        }
        Ok(section)
    }

    /// The Required Insert Count that `coded` stands for (RFC 9204 section
    /// 4.5.1.1), which is told modulo twice the most entries of a table.
    pub(crate) fn required(&self, coded: u64) -> Option<u64> {
        if coded == 0 {
            return Some(0);
        }
        let max_entries = self.max_capacity / ENTRY_OVERHEAD;
        let range = 2 * max_entries;
        if coded > range {
            return None;
        }
        let max = self.table.inserted() + max_entries;
        let required = max / range * range + coded - 1;
        if required <= max {
            return (required > 0).then_some(required);
        }
        // It wrapped one time fewer.
        required.checked_sub(range).filter(|it| *it > 0)
    }

    /// `None` for a reference to no entry, or to one that `required` excludes.
    fn fields(&self, required: u64, reader: &mut Reader<'_>) -> Result<Option<Vec<Header>>, Error> {
        let is_below = reader.peek()? & 0x80 != 0;
        let delta = reader.integer(7)?;
        let base = if is_below {
            required.checked_sub(delta).and_then(|it| it.checked_sub(1))
        } else {
            required.checked_add(delta)
        };
        let Some(base) = base else {
            return Ok(None);
        };
        let dynamic = |index: Option<u64>| self.table.get(index.filter(|it| *it < required)?);
        let before = |relative: u64| dynamic(base.checked_sub(relative).and_then(|it| it.checked_sub(1)));
        let after = |relative: u64| dynamic(base.checked_add(relative));

        let mut fields = Vec::new();
        let mut left = self.max_section_size;
        while !reader.bytes.is_empty() {
            let first = reader.peek()?;
            // Only what is left of the limit may be read or copied.
            let room = usize::try_from(left).unwrap_or(usize::MAX);
            let (entry, sensitive) = if first & 0x80 != 0 {
                let index = reader.integer(6)?;
                (if first & 0x40 != 0 { static_entry(index) } else { before(index) }, None)
            } else if first & 0x40 != 0 {
                let index = reader.integer(4)?;
                let entry = if first & 0x10 != 0 { static_entry(index) } else { before(index) };
                (entry, Some(first & 0x20 != 0))
            } else if first & 0x20 != 0 {
                let name = reader.string(3, room)?;
                let value = reader.string(7, room)?;
                push(&mut fields, &mut left, &name, &value, first & 0x10 != 0)?;
                continue;
            } else if first & 0x10 != 0 {
                (after(reader.integer(4)?), None)
            } else {
                (after(reader.integer(3)?), Some(first & 0x08 != 0))
            };
            let Some((name, value)) = entry else {
                return Ok(None);
            };
            match sensitive {
                None => push(&mut fields, &mut left, name, value, false)?,
                Some(sensitive) => {
                    let value = reader.string(7, room)?;
                    push(&mut fields, &mut left, name, &value, sensitive)?;
                }
            }
        }
        Ok(Some(fields))
    }

    /// Tells the peer that `stream` was reset, or that we stopped reading it,
    /// so it can forget the sections there.
    pub fn cancel(&mut self, stream: u64) {
        self.blocked.remove(&stream);
        // With no table there is nothing to forget.
        if self.max_capacity > 0 {
            write_integer(6, 0x40, stream, &mut self.output);
        }
    }

    /// What to send next on our decoder stream. It also tells of the entries
    /// that no acknowledgment has covered, so call it after reading what arrived.
    pub fn take_output(&mut self) -> Vec<u8> {
        let news = self.table.inserted() - self.known;
        if news > 0 {
            write_integer(6, 0, news, &mut self.output);
            self.known += news;
        }
        std::mem::take(&mut self.output)
    }
}

fn static_entry(index: u64) -> Option<(&'static [u8], &'static [u8])> {
    STATIC_TABLE.get(usize::try_from(index).ok()?).copied()
}

/// Adds a field if `left` has room for it.
fn push(fields: &mut Vec<Header>, left: &mut u64, name: &[u8], value: &[u8], sensitive: bool) -> Result<(), Error> {
    let size = super::table::entry_size(name, value);
    *left = left.checked_sub(size).ok_or(Error::HeaderListTooLarge)?;
    fields.push(Header { name: name.to_vec(), value: value.to_vec(), sensitive });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Decoder;

    #[test]
    fn an_unfinished_instruction_keeps_no_room_of_the_piece_it_came_in() {
        let mut decoder = Decoder::new(4096, 0, 4096);
        // Set Dynamic Table Capacity 0, many times over, then the first byte of a longer one.
        let mut piece = vec![0x20; 100_000];
        piece.push(0x3f);
        decoder.read_encoder_stream(&piece).unwrap();
        assert_eq!(decoder.partial, [0x3f]);
        assert!(decoder.partial.capacity() < 1000, "{}", decoder.partial.capacity());
    }
}
