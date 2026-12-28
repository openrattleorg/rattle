//! The sending side of QPACK: header fields in, field sections out, our encoder
//! stream out, and the peer's decoder stream in.
//!
//! It never drops an entry that the peer may still need, and never lets more
//! streams wait for entries than the peer allows (RFC 9204 sections 2.1.1 and
//! 2.1.2). Until [`Encoder::start`] it uses only the static table.

use super::static_table::STATIC_TABLE;
use super::table::{ENTRY_OVERHEAD, Table, entry_size};
use super::{Header, Reader, write_integer, write_string};
use crate::error::ErrorCode;
use http2::hpack::Error;
use std::collections::{BTreeMap, VecDeque};

/// A field section that the peer hasn't acknowledged.
#[derive(Clone, Copy)]
struct Sent {
    /// One more than the newest entry that it refers to.
    required: u64,
    /// The oldest entry that it refers to.
    oldest: u64,
}

/// Encodes the field sections of one connection.
pub struct Encoder {
    table: Table,
    huffman: bool,
    max_entries: u64,
    max_blocked: u64,
    /// By stream, the oldest section first. No list is empty.
    sent: BTreeMap<u64, VecDeque<Sent>>,
    /// How many entries the peer has said that it has.
    known: u64,
    /// The start of an instruction whose end hasn't arrived.
    partial: Vec<u8>,
    output: Vec<u8>,
}

/// How one field is written, chosen before any byte of it.
enum Line {
    Indexed(u64),
    Named(u64),
    Literal,
}

impl Encoder {
    /// With `huffman`, each string is Huffman coded if that makes it shorter.
    pub fn new(huffman: bool) -> Encoder {
        Encoder {
            table: Table::default(),
            huffman,
            max_entries: 0,
            max_blocked: 0,
            sent: BTreeMap::new(),
            known: 0,
            partial: Vec::new(),
            output: Vec::new(),
        }
    }

    pub fn table(&self) -> &Table {
        &self.table
    }

    /// Starts to use the dynamic table, with what the peer's SETTINGS frame
    /// allows and at most `capacity` bytes of ours. Only the first call that
    /// gets a table does anything.
    pub fn start(&mut self, max_capacity: u64, max_blocked: u64, capacity: u64) {
        let capacity = capacity.min(max_capacity);
        if self.table.capacity() > 0 || capacity == 0 {
            return;
        }
        // The peer counts with its own limit, not with the capacity that we use.
        self.max_entries = max_capacity / ENTRY_OVERHEAD;
        self.max_blocked = max_blocked;
        self.table.set_capacity(capacity);
        write_integer(5, 0x20, capacity, &mut self.output);
    }

    /// The oldest index that has to stay: of an entry that a section may still
    /// need, or that the peer hasn't said it has.
    fn oldest_needed(&self) -> u64 {
        let sent = self.sent.values().flatten().map(|it| it.oldest);
        sent.min().map_or(self.known, |it| it.min(self.known))
    }

    /// Inserts a field and gives its index, if that drops no entry from
    /// `needed` on.
    fn insert_above(&mut self, name: &[u8], value: &[u8], needed: u64) -> Option<u64> {
        let room = self.table.capacity().checked_sub(entry_size(name, value))?;
        if self.table.dropped_for(room) > needed {
            return None;
        }
        let index = self.table.inserted();
        let (same_name, same) = self.table.find(name, value, u64::MAX);
        if let Some(same) = same {
            write_integer(5, 0, index - 1 - same, &mut self.output);
        } else {
            if let (Some(at), _) = find_static(name, value) {
                write_integer(6, 0xc0, at, &mut self.output);
            } else if let Some(at) = same_name {
                write_integer(6, 0x80, index - 1 - at, &mut self.output);
            } else {
                write_string(5, 0x40, name, self.huffman, &mut self.output);
            }
            write_string(7, 0, value, self.huffman, &mut self.output);
        }
        self.table.insert(name.to_vec(), value.to_vec()).then_some(index)
    }

    /// Puts a field in the table before any section uses it, so that it arrives
    /// in time. False if there is no room for it now.
    pub fn insert(&mut self, name: &[u8], value: &[u8]) -> bool {
        self.insert_above(name, value, self.oldest_needed()).is_some()
    }

    /// Whether a new section on `stream` may refer to entries that the peer may
    /// not have.
    fn may_block(&self, stream: u64) -> bool {
        let blocks = |sent: &VecDeque<Sent>| sent.iter().any(|it| it.required > self.known);
        let others = self.sent.iter().filter(|(other, sent)| **other != stream && blocks(sent)).count();
        (others as u64) < self.max_blocked
    }

    /// Appends the field section for one frame on `stream`. Send
    /// [`Encoder::take_output`] at the latest with it.
    pub fn encode(&mut self, stream: u64, fields: &[Header], out: &mut Vec<u8>) {
        let base = self.table.inserted();
        let may_block = self.may_block(stream);
        let mut needed = self.oldest_needed();
        let mut refers: Option<Sent> = None;
        let mut lines = Vec::new();
        for field in fields {
            let line = self.line(field, &mut needed, may_block, base, &mut lines);
            if let Some(index) = line {
                let sent = refers.get_or_insert(Sent { required: 0, oldest: index });
                sent.required = sent.required.max(index + 1);
                sent.oldest = sent.oldest.min(index);
            }
        }
        match refers {
            None => out.extend_from_slice(&[0, 0]),
            Some(sent) => {
                write_integer(8, 0, sent.required % (2 * self.max_entries) + 1, out);
                match base.checked_sub(sent.required) {
                    Some(delta) => write_integer(7, 0, delta, out),
                    None => write_integer(7, 0x80, sent.required - base - 1, out),
                }
                self.sent.entry(stream).or_default().push_back(sent);
            }
        }
        out.extend_from_slice(&lines);
    }

    /// Writes one field line, and gives the entry that it refers to, which then
    /// is `needed` too.
    fn line(
        &mut self,
        field: &Header,
        needed: &mut u64,
        may_block: bool,
        base: u64,
        lines: &mut Vec<u8>,
    ) -> Option<u64> {
        let (name, value) = (&field.name[..], &field.value[..]);
        let (static_name, static_same) = find_static(name, value);
        if let Some(at) = static_same.filter(|_| !field.sensitive) {
            write_integer(6, 0xc0, at, lines);
            return None;
        }

        // An entry that will soon be dropped isn't referred to, or it could
        // never be: a new copy takes its place (RFC 9204 section 2.1.1.1).
        let draining = self.table.capacity() - self.table.capacity() / 4;
        let is_fresh = |table: &Table, index: &u64| table.age(*index) <= draining;
        if !field.sensitive {
            let same = self.table.find(name, value, u64::MAX).1;
            // One that is too large to stay fresh would be of no use.
            let is_useful = entry_size(name, value) <= draining;
            if is_useful && same.filter(|it| is_fresh(&self.table, it)).is_none() {
                self.insert_above(name, value, *needed);
            }
        }
        let limit = if may_block { u64::MAX } else { self.known };
        let (same_name, same) = self.table.find(name, value, limit);
        let same = same.filter(|it| !field.sensitive && is_fresh(&self.table, it));
        let line = match (same, static_name, same_name.filter(|it| is_fresh(&self.table, it))) {
            (Some(index), _, _) => Line::Indexed(index),
            (None, None, Some(index)) => Line::Named(index),
            _ => Line::Literal,
        };

        let sensitive = field.sensitive;
        let index = match line {
            Line::Indexed(index) => {
                match index.checked_sub(base) {
                    Some(after) => write_integer(4, 0x10, after, lines),
                    None => write_integer(6, 0x80, base - 1 - index, lines),
                }
                *needed = index.min(*needed);
                return Some(index);
            }
            Line::Named(index) => {
                match index.checked_sub(base) {
                    Some(after) => write_integer(3, if sensitive { 0x08 } else { 0 }, after, lines),
                    None => write_integer(4, if sensitive { 0x60 } else { 0x40 }, base - 1 - index, lines),
                }
                *needed = index.min(*needed);
                Some(index)
            }
            Line::Literal => {
                match static_name {
                    Some(at) => write_integer(4, if sensitive { 0x70 } else { 0x50 }, at, lines),
                    None => write_string(3, if sensitive { 0x30 } else { 0x20 }, name, self.huffman, lines),
                }
                None
            }
        };
        write_string(7, 0, value, self.huffman, lines);
        index
    }

    /// What to send next on our encoder stream.
    pub fn take_output(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.output)
    }

    /// Reads the next bytes of the peer's decoder stream, cut anywhere. Each
    /// error closes the connection.
    pub fn read_decoder_stream(&mut self, bytes: &[u8]) -> Result<(), ErrorCode> {
        let mut pending = std::mem::take(&mut self.partial);
        pending.extend_from_slice(bytes);
        let mut reader = Reader { bytes: &pending };
        while !reader.bytes.is_empty() {
            let start = reader.bytes;
            match self.instruction(&mut reader) {
                Ok(true) => {}
                Err(Error::Truncated) => {
                    // An integer is refused after 11 bytes, so this stays small.
                    self.partial = start.to_vec();
                    return Ok(());
                }
                Ok(false) | Err(_) => return Err(ErrorCode::QPACK_DECODER_STREAM_ERROR),
            }
        }
        Ok(())
    }

    /// One instruction (RFC 9204 section 4.4). False if it is about nothing
    /// that we sent.
    fn instruction(&mut self, reader: &mut Reader<'_>) -> Result<bool, Error> {
        let first = reader.peek()?;
        if first & 0x80 != 0 {
            let stream = reader.integer(7)?;
            let Some(sections) = self.sent.get_mut(&stream) else {
                return Ok(false);
            };
            let sent = sections.pop_front();
            if sections.is_empty() {
                self.sent.remove(&stream);
            }
            self.known = self.known.max(sent.map_or(0, |it| it.required));
        } else if first & 0x40 != 0 {
            let stream = reader.integer(6)?;
            self.sent.remove(&stream);
        } else {
            let news = reader.integer(6)?;
            if news == 0 || news > self.table.inserted() - self.known {
                return Ok(false);
            }
            self.known += news;
        }
        Ok(true)
    }
}

/// The first static entry with this name, and the one with this value too.
fn find_static(name: &[u8], value: &[u8]) -> (Option<u64>, Option<u64>) {
    let at = |it: usize| it as u64;
    let same_name = STATIC_TABLE.iter().position(|it| it.0 == name).map(at);
    let same = STATIC_TABLE.iter().position(|it| *it == (name, value)).map(at);
    (same_name, same)
}
