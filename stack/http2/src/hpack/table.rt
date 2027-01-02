//! HPACK static table (Appendix A) and dynamic table (section 2.3.2 & 4).

use std::collections::VecDeque;

/// Per-entry overhead defined by RFC 7541 section 4.1.
pub const ENTRY_OVERHEAD: usize = 32;

/// Number of entries in the static table (indices `1..=61`).
pub const STATIC_LEN: usize = 61;

/// Static header table from RFC 7541 Appendix A (1-based index `i` is `STATIC_TABLE[i - 1]`).
pub const STATIC_TABLE: [(&[u8], &[u8]); STATIC_LEN] = [
    (b":authority", b""),
    (b":method", b"GET"),
    (b":method", b"POST"),
    (b":path", b"/"),
    (b":path", b"/index.html"),
    (b":scheme", b"http"),
    (b":scheme", b"https"),
    (b":status", b"200"),
    (b":status", b"204"),
    (b":status", b"206"),
    (b":status", b"304"),
    (b":status", b"400"),
    (b":status", b"404"),
    (b":status", b"500"),
    (b"accept-charset", b""),
    (b"accept-encoding", b"gzip, deflate"),
    (b"accept-language", b""),
    (b"accept-ranges", b""),
    (b"accept", b""),
    (b"access-control-allow-origin", b""),
    (b"age", b""),
    (b"allow", b""),
    (b"authorization", b""),
    (b"cache-control", b""),
    (b"content-disposition", b""),
    (b"content-encoding", b""),
    (b"content-language", b""),
    (b"content-length", b""),
    (b"content-location", b""),
    (b"content-range", b""),
    (b"content-type", b""),
    (b"cookie", b""),
    (b"date", b""),
    (b"etag", b""),
    (b"expect", b""),
    (b"expires", b""),
    (b"from", b""),
    (b"host", b""),
    (b"if-match", b""),
    (b"if-modified-since", b""),
    (b"if-none-match", b""),
    (b"if-range", b""),
    (b"if-unmodified-since", b""),
    (b"last-modified", b""),
    (b"link", b""),
    (b"location", b""),
    (b"max-forwards", b""),
    (b"proxy-authenticate", b""),
    (b"proxy-authorization", b""),
    (b"range", b""),
    (b"referer", b""),
    (b"refresh", b""),
    (b"retry-after", b""),
    (b"server", b""),
    (b"set-cookie", b""),
    (b"strict-transport-security", b""),
    (b"transfer-encoding", b""),
    (b"user-agent", b""),
    (b"vary", b""),
    (b"via", b""),
    (b"www-authenticate", b""),
];

/// A stored dynamic-table header entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: Vec<u8>,
    pub value: Vec<u8>,
}

impl Entry {
    /// Entry size in octets: `name.len() + value.len() + 32` (RFC 7541 §4.1).
    pub fn size(&self) -> usize {
        self.name.len() + self.value.len() + ENTRY_OVERHEAD
    }
}

/// Result of searching static + dynamic tables for `(name, value)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lookup {
    /// Both name and value matched at this 1-based HPACK index.
    Exact(usize),
    /// Only the name matched at this 1-based HPACK index.
    NameOnly(usize),
    /// Neither name nor value matched.
    None,
}

/// FIFO dynamic table indexed from `62` upward (RFC 7541 §2.3.2 & §4).
#[derive(Clone, Debug)]
pub struct DynamicTable {
    entries: VecDeque<Entry>,
    size: usize,
    max_size: usize,
}

impl DynamicTable {
    pub fn new(max_size: usize) -> Self {
        Self { entries: VecDeque::new(), size: 0, max_size }
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn max_size(&self) -> usize {
        self.max_size
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Updates the dynamic table maximum size and evicts oldest entries to fit.
    pub fn set_max_size(&mut self, max_size: usize) {
        self.max_size = max_size;
        self.evict_to_fit(0);
    }

    /// Inserts `(name, value)` at the front (index `62`), evicting oldest entries
    /// as needed. Per RFC 7541 §4.4, inserting an entry larger than `max_size`
    /// empties the table without error.
    pub fn insert(&mut self, name: Vec<u8>, value: Vec<u8>) {
        let entry_size = name.len().saturating_add(value.len()).saturating_add(ENTRY_OVERHEAD);
        if entry_size > self.max_size {
            self.entries.clear();
            self.size = 0;
            return;
        }
        self.evict_to_fit(entry_size);
        self.size += entry_size;
        self.entries.push_front(Entry { name, value });
    }

    /// Looks up a 1-based HPACK index across static (`1..=61`) and dynamic (`62..`).
    pub fn get(&self, index: usize) -> Option<(&[u8], &[u8])> {
        if index == 0 {
            return None;
        }
        if index <= STATIC_LEN {
            return Some(STATIC_TABLE[index - 1]);
        }
        self.entries
            .get(index - STATIC_LEN - 1)
            .map(|entry| (entry.name.as_slice(), entry.value.as_slice()))
    }

    /// Iterates over dynamic entries from newest (index `62`) to oldest.
    pub fn iter(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter()
    }

    /// Finds the best index across static and dynamic tables for `(name, value)`.
    pub fn find(&self, name: &[u8], value: &[u8]) -> Lookup {
        let mut name_match: Option<usize> = None;
        for (i, &(s_name, s_val)) in STATIC_TABLE.iter().enumerate() {
            if s_name == name {
                let idx = i + 1;
                if s_val == value {
                    return Lookup::Exact(idx);
                }
                if name_match.is_none() {
                    name_match = Some(idx);
                }
            }
        }
        for (i, entry) in self.entries.iter().enumerate() {
            if entry.name.as_slice() == name {
                let idx = STATIC_LEN + 1 + i;
                if entry.value.as_slice() == value {
                    return Lookup::Exact(idx);
                }
                if name_match.is_none() {
                    name_match = Some(idx);
                }
            }
        }
        match name_match {
            Some(idx) => Lookup::NameOnly(idx),
            None => Lookup::None,
        }
    }

    fn evict_to_fit(&mut self, incoming_size: usize) {
        while self.size + incoming_size > self.max_size {
            let Some(evicted) = self.entries.pop_back() else {
                self.size = 0;
                break;
            };
            self.size -= evicted.size();
        }
    }
}
