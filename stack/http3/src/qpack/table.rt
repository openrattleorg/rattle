//! The dynamic table (RFC 9204 section 3.2). Each entry keeps its absolute
//! index: how many were inserted before it, since the start.

use std::collections::VecDeque;

/// What an entry counts for beside its name and value.
pub const ENTRY_OVERHEAD: u64 = 32;

struct Entry {
    name: Vec<u8>,
    value: Vec<u8>,
    /// The size of all entries before it, dropped ones included.
    start: u64,
}

/// First in, first out, within a capacity in bytes.
#[derive(Default)]
pub struct Table {
    entries: VecDeque<Entry>,
    dropped: u64,
    capacity: u64,
    /// The size of all entries ever inserted.
    end: u64,
}

pub fn entry_size(name: &[u8], value: &[u8]) -> u64 {
    name.len() as u64 + value.len() as u64 + ENTRY_OVERHEAD
}

impl Table {
    /// How many entries were ever inserted: the Insert Count.
    pub fn inserted(&self) -> u64 {
        self.dropped + self.entries.len() as u64
    }

    /// The absolute index of the oldest entry that is still here.
    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    pub fn capacity(&self) -> u64 {
        self.capacity
    }

    pub fn size(&self) -> u64 {
        self.end - self.entries.front().map_or(self.end, |it| it.start)
    }

    /// The size of the entry at `index` and of all that came after it.
    pub fn age(&self, index: u64) -> u64 {
        self.entry(index).map_or(u64::MAX, |it| self.end - it.start)
    }

    fn entry(&self, index: u64) -> Option<&Entry> {
        self.entries.get(usize::try_from(index.checked_sub(self.dropped)?).ok()?)
    }

    pub fn get(&self, index: u64) -> Option<(&[u8], &[u8])> {
        self.entry(index).map(|it| (&it.name[..], &it.value[..]))
    }

    /// The oldest index that stays if entries are dropped down to `size`.
    pub fn dropped_for(&self, size: u64) -> u64 {
        let gone = self.entries.iter().take_while(|it| self.end - it.start > size).count();
        self.dropped + gone as u64
    }

    fn drop_to(&mut self, size: u64) {
        let gone = self.dropped_for(size) - self.dropped;
        self.entries.drain(..gone as usize);
        self.dropped += gone;
    }

    /// Drops the oldest entries that no longer fit.
    pub fn set_capacity(&mut self, capacity: u64) {
        self.drop_to(capacity);
        self.capacity = capacity;
    }

    /// Drops the oldest entries that have to go, and adds one. False, with
    /// nothing changed, if it is larger than the whole table.
    pub fn insert(&mut self, name: Vec<u8>, value: Vec<u8>) -> bool {
        let size = entry_size(&name, &value);
        let Some(room) = self.capacity.checked_sub(size) else {
            return false;
        };
        self.drop_to(room);
        self.entries.push_back(Entry { name, value, start: self.end });
        self.end += size;
        true
    }

    /// The newest entry below `limit` with this name, and the newest with this
    /// value too.
    pub fn find(&self, name: &[u8], value: &[u8], limit: u64) -> (Option<u64>, Option<u64>) {
        let mut same_name = None;
        for (at, entry) in self.entries.iter().enumerate().rev() {
            let index = self.dropped + at as u64;
            if index < limit && entry.name == name {
                if entry.value == value {
                    return (same_name.or(Some(index)), Some(index));
                }
                same_name = same_name.or(Some(index));
            }
        }
        (same_name, None)
    }
}
