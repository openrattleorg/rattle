//! A mark for each offset of a stream, as one bit: which bytes have arrived,
//! which are acknowledged, which have to be sent again.
//!
//! A peer that cuts a stream into single bytes with gaps between them makes this
//! no larger: it takes an eighth of the bytes that it is about, however they come.

use std::collections::VecDeque;
use std::ops::Range;

const BITS: u64 = u64::BITS as u64;

/// Marks on the offsets from `start` on. Those before it are forgotten.
#[derive(Clone, Debug, Default)]
pub struct Marks {
    start: u64,
    /// The first word holds the bit of `start`. Offset n is bit n % 64 of its word.
    words: VecDeque<u64>,
}

impl Marks {
    /// Marks the offsets of `range` that aren't forgotten.
    pub fn set(&mut self, range: Range<u64>) {
        let range = range.start.max(self.start)..range.end;
        if range.is_empty() {
            return;
        }
        let words = ((range.end - 1) / BITS - self.start / BITS + 1) as usize;
        if self.words.len() < words {
            self.words.resize(words, 0);
        }
        self.change(range, |word, mask| *word |= mask);
    }

    /// Takes the marks of `range` away.
    pub fn clear(&mut self, range: Range<u64>) {
        let end = (self.start / BITS + self.words.len() as u64) * BITS;
        self.change(range.start.max(self.start)..range.end.min(end), |word, mask| *word &= !mask);
    }

    /// Calls `change` with each word that has offsets of `range`, and their bits.
    fn change(&mut self, range: Range<u64>, change: impl Fn(&mut u64, u64)) {
        let first = self.start / BITS;
        let mut at = range.start;
        while at < range.end {
            let end = ((at / BITS + 1) * BITS).min(range.end);
            let mask = u64::MAX >> (BITS - (end - at)) << (at % BITS);
            change(&mut self.words[(at / BITS - first) as usize], mask);
            at = end;
        }
    }

    /// The word with the offset `at`, which isn't forgotten.
    fn word(&self, at: u64) -> Option<u64> {
        self.words.get((at / BITS - self.start / BITS) as usize).copied()
    }

    /// The end of the marks that follow each other from `at` on: `at` itself if it
    /// has none.
    pub fn run(&self, at: u64) -> u64 {
        let mut at = at.max(self.start);
        while let Some(word) = self.word(at) {
            let count = (word >> (at % BITS)).trailing_ones() as u64;
            at += count;
            if count == 0 || at % BITS != 0 {
                break;
            }
        }
        at
    }

    /// The first offset from `at` on with a mark.
    pub fn next(&self, at: u64) -> Option<u64> {
        let mut at = at.max(self.start);
        loop {
            let word = self.word(at)? >> (at % BITS);
            if word != 0 {
                return Some(at + word.trailing_zeros() as u64);
            }
            at = (at / BITS + 1) * BITS;
        }
    }

    /// Forgets the offsets before `start`, and frees their room.
    pub fn forget_to(&mut self, start: u64) {
        if start <= self.start {
            return;
        }
        let words = start / BITS - self.start / BITS;
        self.words.drain(..self.words.len().min(words as usize));
        self.start = start;
        trim(&mut self.words);
    }
}

/// Gives room back that a queue no longer needs, so that many streams that were
/// full once don't keep it. A queue that is in steady use keeps its room.
pub(super) fn trim<T>(queue: &mut VecDeque<T>) {
    if queue.len() < queue.capacity() / 4 {
        queue.shrink_to(2 * queue.len());
    }
}
