// Copyright 2027 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Tags, varints and bounded views into the original input.

use crate::{Error, ErrorKind, Limits};

pub const MAX_FIELD: u32 = 0x1fff_ffff;

/// A tag's field number, wire type and byte offset.
#[derive(Clone, Copy)]
pub struct Tag {
    pub number: u32,
    pub wire: u8,
    pub offset: usize,
}

/// The limits shared by readers of one message.
pub struct Budget {
    depth: usize,
    remaining: usize,
}

impl Budget {
    /// Start with the full element budget.
    pub fn new(limits: &Limits) -> Self {
        Self { depth: limits.depth, remaining: limits.elements }
    }

    /// Spend one element before reading a value.
    pub fn item(&mut self, offset: usize) -> Result<(), Error> {
        if self.remaining == 0 {
            return Err(Error { offset, kind: ErrorKind::ElementLimit });
        }
        self.remaining -= 1;
        Ok(())
    }

    /// Check that there is room for another level of nesting.
    fn enter(&self, depth: usize, offset: usize) -> Result<(), Error> {
        if depth >= self.depth {
            return Err(Error { offset, kind: ErrorKind::DepthLimit });
        }
        Ok(())
    }
}

/// A bounded view into a message or field payload.
pub struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    base: usize,
    depth: usize,
}

impl<'a> Reader<'a> {
    /// Start reading the root message at offset zero.
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0, base: 0, depth: 0 }
    }

    /// Whether this view has reached its end.
    pub fn done(&self) -> bool {
        self.at == self.bytes.len()
    }

    /// The position of the next byte in the root input.
    pub fn offset(&self) -> usize {
        self.base + self.at
    }

    /// Take exactly this many bytes or report the first missing byte.
    pub fn take(&mut self, count: usize) -> Result<&'a [u8], Error> {
        if count > self.bytes.len() - self.at {
            return Err(Error { offset: self.base + self.bytes.len(), kind: ErrorKind::Truncated });
        }
        let start = self.at;
        self.at += count;
        Ok(&self.bytes[start..self.at])
    }

    /// Read an unsigned value in at most ten bytes.
    pub fn varint(&mut self) -> Result<u64, Error> {
        let mut value = 0u64;
        for i in 0..9 {
            let byte = self.take(1)?[0];
            value |= u64::from(byte & 0x7f) << (7 * i);
            if byte < 0x80 {
                return Ok(value);
            }
        }
        let last = self.take(1)?[0];
        if last > 1 {
            return Err(Error { offset: self.offset() - 1, kind: ErrorKind::VarintOverflow });
        }
        Ok(value | (u64::from(last) << 63))
    }

    /// Read a tag and check the number and wire type.
    pub fn tag(&mut self) -> Result<Tag, Error> {
        let offset = self.offset();
        let key = self.varint()?;
        let number = key >> 3;
        if number == 0 || number > u64::from(MAX_FIELD) {
            return Err(Error { offset, kind: ErrorKind::FieldNumber });
        }
        let wire = (key & 7) as u8;
        if wire > 5 {
            return Err(Error { offset, kind: ErrorKind::WireType });
        }
        Ok(Tag { number: number as u32, wire, offset })
    }

    /// Read the length and borrow the payload only after checking that it fits.
    pub fn delimited(&mut self) -> Result<&'a [u8], Error> {
        let offset = self.offset();
        let len = self.varint()?;
        if len > (self.bytes.len() - self.at) as u64 {
            return Err(Error { offset, kind: ErrorKind::LengthPastEnd });
        }
        self.take(len as usize)
    }

    /// Open a length-delimited view without increasing depth.
    pub fn packed(&mut self) -> Result<Self, Error> {
        let bytes = self.delimited()?;
        Ok(Self { bytes, at: 0, base: self.offset() - bytes.len(), depth: self.depth })
    }

    /// Open a nested message after checking its depth.
    pub fn child(&mut self, budget: &Budget, offset: usize) -> Result<Self, Error> {
        budget.enter(self.depth, offset)?;
        let mut child = self.packed()?;
        child.depth += 1;
        Ok(child)
    }

    /// Discard an unknown field, including a balanced group.
    pub fn skip(&mut self, tag: Tag, budget: &Budget) -> Result<(), Error> {
        match tag.wire {
            3 => self.skip_group(tag, budget),
            4 => Err(Error { offset: tag.offset, kind: ErrorKind::UnexpectedEndGroup }),
            _ => self.skip_value(tag.wire),
        }
    }

    /// Discard the payload of an unknown field other than a group.
    fn skip_value(&mut self, wire: u8) -> Result<(), Error> {
        match wire {
            0 => { self.varint()?; }
            1 => { self.take(8)?; }
            2 => { self.delimited()?; }
            5 => { self.take(4)?; }
            _ => unreachable!(),
        }
        Ok(())
    }

    /// Read through a group using the numbers of its open groups.
    fn skip_group(&mut self, first: Tag, budget: &Budget) -> Result<(), Error> {
        budget.enter(self.depth, first.offset)?;
        let mut open = vec![first.number];
        while !open.is_empty() {
            let tag = self.tag()?;
            match tag.wire {
                3 => {
                    budget.enter(self.depth + open.len(), tag.offset)?;
                    open.push(tag.number);
                }
                4 => {
                    if open.pop() != Some(tag.number) {
                        return Err(Error { offset: tag.offset, kind: ErrorKind::WrongEndGroup });
                    }
                }
                _ => self.skip_value(tag.wire)?,
            }
        }
        Ok(())
    }
}

/// Append an unsigned varint.
pub fn varint(mut value: u64, out: &mut Vec<u8>) {
    while value >= 0x80 {
        out.push((value as u8 & 0x7f) | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

/// Append a field number and wire type as a single varint.
pub fn tag(number: u32, wire: u8, out: &mut Vec<u8>) {
    varint((u64::from(number) << 3) | u64::from(wire), out);
}

/// Append a length and its payload.
pub fn delimited(bytes: &[u8], out: &mut Vec<u8>) {
    varint(bytes.len() as u64, out);
    out.extend_from_slice(bytes);
}
