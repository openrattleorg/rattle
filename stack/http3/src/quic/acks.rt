//! Which packets have arrived, and when to say so (RFC 9000 section 13.2 and
//! 13.4.1): no packet is taken twice, and each that has to be acknowledged is, in
//! time and with as few ACK frames as the RFC lets a receiver send.
//!
//! It reads no clock: each call takes `now` in microseconds, as `recovery` does.
//!
//! Its memory is a fixed number of ranges, however many gaps a peer leaves.
//!
//! Never absorbs what the peer acknowledges, which is `recovery`, nor what a
//! packet holds.

use super::frame::{EcnCounts, Frame};
use super::params::Params;
use super::recovery::Space;
use super::varint;

/// How many ranges of packets a space remembers. The oldest are forgotten first,
/// and then packets that old are no longer taken (section 13.2.3).
pub const MAX_RANGES: usize = 32;

/// An ACK frame is sent at once after this many packets that ask for one (section
/// 13.2.2).
const PACKETS_FOR_AN_ACK: u32 = 2;

/// The mark on a datagram's IP header (RFC 3168), if it isn't "not ECN-capable".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ecn {
    Ect0,
    Ect1,
    /// A router on the way was congested.
    Ce,
}

/// An ACK frame to send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ack {
    pub frame: Frame,
    /// Give it to `on_ack_arrived` once the packet with this frame is acknowledged.
    /// `None` if the frame had no room for all ranges, so that the peer still
    /// doesn't know of some packets.
    pub told: Option<u64>,
}

/// The packets of one space that arrived.
#[derive(Clone, Debug, Default)]
struct Received {
    /// The first and the last number of each range, from the lowest up, with a gap
    /// between any two.
    ranges: Vec<(u64, u64)>,
    /// Packets before it are neither taken nor acknowledged any more.
    first: u64,
    largest: Option<u64>,
    /// When the packet with the largest number came.
    largest_time: u64,
    /// The largest number of a packet that asks for an acknowledgment.
    largest_asking: Option<u64>,
    /// How many of those came since the last ACK frame.
    asking: u32,
    /// The lowest packet that no ACK frame has named yet.
    news: Option<u64>,
    /// When an ACK frame has to go at the latest.
    due: Option<u64>,
    ecn: Option<EcnCounts>,
}

impl Received {
    fn is_new(&self, number: u64) -> bool {
        let at = self.ranges.partition_point(|it| it.1 < number);
        // With all ranges in use, one more at the low end couldn't be kept.
        let has_room = self.ranges.len() < MAX_RANGES || at > 0 || number + 1 == self.ranges[0].0;
        number >= self.first && has_room && self.ranges.get(at).is_none_or(|it| number < it.0)
    }

    /// Adds a new number, and tells the first of the range that it is in.
    fn insert(&mut self, number: u64) -> u64 {
        let at = self.ranges.partition_point(|it| it.1 < number);
        let joins_next = self.ranges.get(at).is_some_and(|it| it.0 == number + 1);
        let joins_last = at > 0 && self.ranges[at - 1].1 + 1 == number;
        match (joins_last, joins_next) {
            (true, true) => {
                self.ranges[at - 1].1 = self.ranges[at].1;
                self.ranges.remove(at);
            }
            (true, false) => self.ranges[at - 1].1 = number,
            (false, true) => self.ranges[at].0 = number,
            (false, false) => self.ranges.insert(at, (number, number)),
        }
        self.ranges[if joins_last { at - 1 } else { at }].0
    }

    /// Section 13.2.1: whether a packet that asks for an acknowledgment came after
    /// a later one, or left a gap. `start` is the first of the range that it is in.
    fn is_out_of_order(&self, number: u64, start: u64) -> bool {
        self.largest_asking.is_some_and(|it| number < it || start > self.first.max(it + 1))
    }

    fn count(&mut self, mark: Ecn) {
        let ecn = self.ecn.get_or_insert(EcnCounts { ect0: 0, ect1: 0, ce: 0 });
        *match mark {
            Ecn::Ect0 => &mut ecn.ect0,
            Ecn::Ect1 => &mut ecn.ect1,
            Ecn::Ce => &mut ecn.ce,
        } += 1;
    }

    /// Forgets the packets before `first`, and takes none of them any more.
    fn forget_to(&mut self, first: u64) {
        self.first = self.first.max(first);
        self.ranges.retain(|it| it.1 >= self.first);
        if let Some(it) = self.ranges.first_mut() {
            it.0 = it.0.max(self.first);
        }
    }
}

/// The packets that arrived on a connection, in all three spaces.
#[derive(Clone, Debug)]
pub struct Acks {
    spaces: [Received; 3],
    /// This side's `max_ack_delay`, in microseconds.
    max_delay: u64,
    /// This side's `ack_delay_exponent`.
    exponent: u64,
}

impl Acks {
    /// `ours` are the transport parameters that this side sends.
    pub fn new(ours: &Params) -> Acks {
        Acks { spaces: Default::default(), max_delay: ours.max_ack_delay * 1_000, exponent: ours.ack_delay_exponent }
    }

    /// Whether to look at an opened packet at all: `false` if it came before, or is
    /// so old that nobody knows (section 12.3).
    pub fn is_new(&self, space: Space, number: u64) -> bool {
        self.spaces[space as usize].is_new(number)
    }

    /// The largest number that was opened in this space, which `number::restore`
    /// takes.
    pub fn largest(&self, space: Space) -> Option<u64> {
        self.spaces[space as usize].largest
    }

    /// A new packet was opened, and all its frames were taken. `is_asking` says
    /// whether one of them has to be acknowledged (`Frame::is_ack_eliciting`). A
    /// packet that isn't new changes nothing.
    pub fn on_packet(&mut self, space: Space, number: u64, is_asking: bool, mark: Option<Ecn>, now: u64) {
        let it = &mut self.spaces[space as usize];
        if !it.is_new(number) {
            return;
        }
        let start = it.insert(number);
        if it.largest.is_none_or(|largest| number > largest) {
            it.largest = Some(number);
            it.largest_time = now;
        }
        if let Some(mark) = mark {
            it.count(mark);
        }
        it.news = Some(it.news.map_or(number, |old| old.min(number)));
        // Only a packet that asks for one starts an ACK frame of its own. Otherwise
        // two sides would acknowledge each other's acknowledgments for ever.
        if is_asking {
            it.asking = it.asking.saturating_add(1);
            let is_urgent = space != Space::Application
                || it.asking >= PACKETS_FOR_AN_ACK
                || mark == Some(Ecn::Ce)
                || it.is_out_of_order(number, start);
            let due = if is_urgent { now } else { now.saturating_add(self.max_delay) };
            it.due = Some(it.due.map_or(due, |old| old.min(due)));
            it.largest_asking = it.largest_asking.max(Some(number));
        }
        if it.ranges.len() > MAX_RANGES {
            it.forget_to(it.ranges[1].0);
        }
    }

    /// When an ACK frame has to be sent at the latest, in any space. It may be in
    /// the past.
    pub fn timer(&self) -> Option<u64> {
        self.spaces.iter().filter_map(|it| it.due).min()
    }

    /// Whether to send a packet of this space now, even one with only an ACK frame.
    pub fn is_due(&self, space: Space, now: u64) -> bool {
        self.spaces[space as usize].due.is_some_and(|it| it <= now)
    }

    /// The ACK frame for a packet of this space that is sent now, in at most `room`
    /// bytes. Ask for it when `is_due`, and for each packet that is sent for another
    /// reason. `None` if it would say nothing new, or if it doesn't fit.
    ///
    /// The frame counts as sent. If its packet is lost, nothing has to be sent
    /// again: the next frame says the same and more.
    pub fn next_frame(&mut self, space: Space, room: usize, now: u64) -> Option<Ack> {
        let it = &mut self.spaces[space as usize];
        let news = it.news?;
        // Section 13.2.5. In the other spaces nothing is held back, and the peer may
        // not know the exponent yet.
        let held = if space == Space::Application { now.saturating_sub(it.largest_time) } else { 0 };
        let delay = (held >> self.exponent).min(varint::MAX);
        let ranges = fitting(&it.ranges, delay, it.ecn, room)?;
        let told = (ranges.len() == it.ranges.len()).then_some(ranges[0].1);
        it.news = ranges.last().filter(|lowest| news < lowest.0).map(|_| news);
        (it.asking, it.due) = (0, None);
        Some(Ack { frame: Frame::Ack { ranges, delay, ecn: it.ecn }, told })
    }

    /// The peer has an ACK frame of this space, with this `told`: what it says needs
    /// no repeating (section 13.2.4). A packet before that arrives only now is no
    /// longer taken: its content comes again. One that came since is kept until a
    /// frame has named it, since each has to be acknowledged once.
    pub fn on_ack_arrived(&mut self, space: Space, told: u64) {
        let it = &mut self.spaces[space as usize];
        it.forget_to(it.news.map_or(told + 1, |news| news.min(told + 1)));
    }

    /// The keys of this space are gone.
    pub fn discard(&mut self, space: Space) {
        self.spaces[space as usize] = Received::default();
    }
}

/// As many ranges as an ACK frame of at most `room` bytes can hold, from the
/// highest down. `None` if there is none or not even one fits.
fn fitting(ranges: &[(u64, u64)], delay: u64, ecn: Option<EcnCounts>, room: usize) -> Option<Vec<(u64, u64)>> {
    let len = |value| varint::len(value).ok();
    let (low, high) = *ranges.last()?;
    let counts = ecn.map_or([0; 3], |it| [it.ect0, it.ect1, it.ce]);
    let marks = if ecn.is_some() { counts.into_iter().map(len).sum::<Option<usize>>()? } else { 0 };
    // A byte for the type, and one for the number of ranges, which is under 64.
    let mut left = room.checked_sub(2 + len(high)? + len(delay)? + len(high - low)? + marks)?;
    let mut taken = vec![(low, high)];
    let mut after = low;
    for (low, high) in ranges.iter().rev().skip(1).copied() {
        let Some(rest) = left.checked_sub(len(after - high - 2)? + len(high - low)?) else {
            break;
        };
        left = rest;
        after = low;
        taken.push((low, high));
    }
    Some(taken)
}
