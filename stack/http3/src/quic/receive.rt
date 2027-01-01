//! The receiving part of one stream (RFC 9000 sections 2.2, 3.2 and 4.5): bytes
//! that come in any order, twice or with gaps, put back in order, with their
//! final size and the stream's own limit.
//!
//! Never absorbs the limits of the connection: `streams` gives how much it may
//! still take, and counts what this part reports.

use super::error::ErrorCode;
use super::marks::{Marks, trim};
use std::collections::VecDeque;

/// Bytes put back in order. It holds those from the first unread one to the
/// highest that came, so the caller limits its memory by limiting the offsets.
#[derive(Clone, Debug, Default)]
pub struct Reassembly {
    /// The offset of the next byte to read.
    read: u64,
    /// The bytes from `read` on, with zeros in the gaps.
    bytes: VecDeque<u8>,
    arrived: Marks,
    /// All bytes before it have arrived.
    ready: u64,
}

/// Other bytes came at an offset than before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conflict;

impl std::fmt::Display for Conflict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the data at an offset changed")
    }
}

impl std::error::Error for Conflict {}

impl Reassembly {
    /// How many bytes were read.
    pub fn read_to(&self) -> u64 {
        self.read
    }

    /// All bytes before this offset have arrived.
    pub fn ready_to(&self) -> u64 {
        self.ready
    }

    /// Takes the bytes that came at `offset`. On a conflict nothing changes. Bytes
    /// that were read already are gone, and can't be compared.
    pub fn insert(&mut self, offset: u64, data: &[u8]) -> Result<(), Conflict> {
        let end = offset + data.len() as u64;
        if end <= self.read || data.is_empty() {
            return Ok(());
        }
        let start = offset.max(self.read);
        let data = &data[(start - offset) as usize..];
        let mut at = start;
        while let Some(from) = self.arrived.next(at).filter(|it| *it < end) {
            at = self.arrived.run(from).min(end);
            let held = self.bytes.range((from - self.read) as usize..(at - self.read) as usize);
            if !held.eq(&data[(from - start) as usize..(at - start) as usize]) {
                return Err(Conflict);
            }
        }
        let place = (start - self.read) as usize..(end - self.read) as usize;
        if self.bytes.len() < place.end {
            self.bytes.resize(place.end, 0);
        }
        for (slot, byte) in self.bytes.range_mut(place).zip(data) {
            *slot = *byte;
        }
        self.arrived.set(start..end);
        self.ready = self.arrived.run(self.ready);
        Ok(())
    }

    /// The next bytes in order, at most `limit`. None if the next one is missing.
    pub fn read(&mut self, limit: usize) -> Vec<u8> {
        let count = ((self.ready - self.read) as usize).min(limit);
        let bytes = self.bytes.drain(..count).collect();
        self.read += count as u64;
        self.arrived.forget_to(self.read);
        trim(&mut self.bytes);
        bytes
    }

    /// How many bytes it has room for now.
    #[cfg(test)]
    pub(crate) fn capacity(&self) -> usize {
        self.bytes.capacity()
    }
}

/// What the program gets when it reads a stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Read {
    /// The next bytes, at least one.
    Data(Vec<u8>),
    /// Nothing yet.
    Waiting,
    /// All of the stream was read. Told once.
    End,
    /// The peer gave the stream up, with this code of the application. Bytes that
    /// weren't read are gone. Told once.
    Reset(u64),
}

/// What a frame adds to the connection's counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counted {
    /// Bytes that use up the connection's limit.
    pub received: u64,
    /// Bytes that nobody will read any more, so the limit may grow by them.
    pub dropped: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Open,
    /// The program doesn't want the rest, but how long the stream is isn't known.
    Stopped,
    Reset(u64),
    /// The program knows how the stream ended.
    Done,
}

/// The receiving part of one stream.
#[derive(Clone, Debug)]
pub struct Receiver {
    data: Reassembly,
    /// The end of the byte with the highest offset that came.
    highest: u64,
    final_size: Option<u64>,
    /// How many unread bytes the stream may have.
    window: u64,
    /// The limit that the peer was told.
    limit: u64,
    state: State,
    /// A STOP_SENDING frame has to be sent, with this code.
    pub(super) stop: Option<u64>,
    /// A MAX_STREAM_DATA frame has to be sent.
    pub(super) wants_limit: bool,
}

impl Receiver {
    pub fn new(window: u64) -> Receiver {
        Receiver {
            data: Reassembly::default(),
            highest: 0,
            final_size: None,
            window,
            limit: window,
            state: State::Open,
            stop: None,
            wants_limit: false,
        }
    }

    /// Whether the program was told how the stream ended, or doesn't want to know
    /// and the final size has come.
    pub fn is_done(&self) -> bool {
        self.state == State::Done
    }

    fn has_all(&self) -> bool {
        self.final_size == Some(self.data.ready_to())
    }

    /// Whether `read` would tell more than `Waiting`.
    pub fn is_readable(&self) -> bool {
        match self.state {
            State::Open => self.data.ready_to() > self.data.read_to() || self.has_all(),
            State::Reset(_) => true,
            State::Stopped | State::Done => false,
        }
    }

    /// What `read` could tell of: it changes when there is something new to read.
    pub(super) fn progress(&self) -> (u64, bool, bool) {
        (self.data.ready_to(), self.has_all(), matches!(self.state, State::Reset(_)))
    }

    /// How many new bytes a stream that is known to reach `end` has. `credit` is
    /// how many the connection may still take.
    fn check(&self, end: u64, final_size: Option<u64>, credit: u64) -> Result<u64, ErrorCode> {
        // Section 4.5: a final size never changes, and nothing is beyond it.
        // Once it is known, `highest` is the final size too.
        if self.final_size.is_some_and(|it| end > it) || final_size.is_some_and(|it| it < self.highest) {
            return Err(ErrorCode::FINAL_SIZE_ERROR);
        }
        let new = end.saturating_sub(self.highest);
        if end > self.limit || new > credit {
            return Err(ErrorCode::FLOW_CONTROL_ERROR);
        }
        Ok(new)
    }

    /// A STREAM frame. An error closes the connection.
    pub fn on_data(&mut self, offset: u64, data: &[u8], fin: bool, credit: u64) -> Result<Counted, ErrorCode> {
        let end = offset + data.len() as u64;
        let received = self.check(end, fin.then_some(end), credit)?;
        if self.state == State::Open {
            self.data.insert(offset, data).map_err(|_| ErrorCode::PROTOCOL_VIOLATION)?;
        }
        self.highest += received;
        if fin {
            self.set_final_size(end);
        }
        Ok(Counted { received, dropped: if self.state == State::Open { 0 } else { received } })
    }

    /// A RESET_STREAM frame. The bytes up to its final size count as received.
    pub fn on_reset(&mut self, code: u64, final_size: u64, credit: u64) -> Result<Counted, ErrorCode> {
        let received = self.check(final_size, Some(final_size), credit)?;
        self.highest += received;
        // What arrived whole is still read (section 3.2).
        if self.state == State::Open && !self.has_all() {
            self.state = State::Reset(code);
            self.set_final_size(final_size);
            return Ok(Counted { received, dropped: self.drop_data() });
        }
        self.set_final_size(final_size);
        Ok(Counted { received, dropped: received })
    }

    fn set_final_size(&mut self, size: u64) {
        self.final_size = Some(size);
        // The peer can send nothing new, so it needs no higher limit.
        self.wants_limit = false;
        if self.state == State::Stopped {
            self.state = State::Done;
        }
    }

    /// Forgets what wasn't read, and tells how much that is.
    fn drop_data(&mut self) -> u64 {
        let unread = self.highest - self.data.read_to();
        self.data = Reassembly::default();
        unread
    }

    /// The next bytes, at most `limit`, or how the stream ended.
    pub fn read(&mut self, limit: usize) -> Read {
        match self.state {
            State::Stopped | State::Done => Read::Waiting,
            State::Reset(code) => {
                self.state = State::Done;
                Read::Reset(code)
            }
            State::Open if self.has_all() && self.data.read_to() == self.data.ready_to() => {
                self.state = State::Done;
                Read::End
            }
            State::Open => {
                let bytes = self.data.read(limit);
                if bytes.is_empty() {
                    return Read::Waiting;
                }
                self.wants_limit |= self.final_size.is_none() && is_worth_telling(self.limit, self.next_limit(), self.window);
                Read::Data(bytes)
            }
        }
    }

    /// The program doesn't want the rest. Returns how many bytes that came are
    /// dropped.
    pub fn stop(&mut self, code: u64) -> u64 {
        match self.state {
            State::Open => {
                let dropped = self.drop_data();
                self.wants_limit = false;
                if self.final_size.is_some() {
                    self.state = State::Done;
                } else {
                    self.state = State::Stopped;
                    self.stop = Some(code);
                }
                dropped
            }
            State::Reset(_) => {
                self.state = State::Done;
                0
            }
            State::Stopped | State::Done => 0,
        }
    }

    fn next_limit(&self) -> u64 {
        self.data.read_to().saturating_add(self.window).min(super::varint::MAX)
    }

    /// The limit to send in a MAX_STREAM_DATA frame now.
    pub(super) fn raise_limit(&mut self) -> u64 {
        self.wants_limit = false;
        self.limit = self.limit.max(self.next_limit());
        self.limit
    }

    /// A MAX_STREAM_DATA frame with this limit was lost.
    pub(super) fn on_limit_lost(&mut self, limit: u64) {
        self.wants_limit |= limit == self.limit && self.state == State::Open && self.final_size.is_none();
    }

    /// The STOP_SENDING frame was lost.
    pub(super) fn on_stop_lost(&mut self, code: u64) {
        if self.state == State::Stopped {
            self.stop = Some(code);
        }
    }
}

/// Whether to tell the peer a new limit: once half of the window was used, so
/// that small reads don't cost a frame each (section 4.2).
pub(super) fn is_worth_telling(told: u64, next: u64, window: u64) -> bool {
    next.saturating_sub(told) >= (window / 2).max(1)
}
