//! The CBOR (RFC 8949) that an authenticator sends: attestation objects,
//! COSE keys and extension results, in the CTAP2 canonical form that WebAuthn
//! Level 3, section 2.4, asks for.
//!
//! `rpc` has a CBOR reader too, for `json::Value`s: it has no byte strings and
//! no number keys, which are most of what is here.
//!
//! Refused, never guessed: an indefinite length, a length or number that is
//! not in its shortest form, a repeated key, a tag, more than `MAX_DEPTH`
//! levels. Not checked: the order of the keys in a map.

/// The deepest nesting read. The canonical form allows four.
const MAX_DEPTH: usize = 4;

/// The most items in one array or pairs in one map. Real answers have a dozen;
/// the check for a repeated key compares every pair of keys, so without a
/// bound a 64 KiB map costs a quarter of a second.
const MAX_ITEMS: u64 = 64;

/// One item. A float and `undefined` are read past and not kept: nothing here
/// needs them, but an extension may hold one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Item<'a> {
    /// 0 and up.
    Unsigned(u64),
    /// `Negative(n)` is -1 - n.
    Negative(u64),
    Bytes(&'a [u8]),
    Text(&'a str),
    Array(Vec<Item<'a>>),
    Map(Vec<(Item<'a>, Item<'a>)>),
    Bool(bool),
    Other,
}

impl<'a> Item<'a> {
    /// The value at `key`, when this is a map that has it.
    pub(crate) fn get(&self, key: &Item) -> Option<&Item<'a>> {
        match self {
            Item::Map(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub(crate) fn text_key(&self, key: &str) -> Option<&Item<'a>> {
        self.get(&Item::Text(key))
    }

    pub(crate) fn as_bytes(&self) -> Option<&'a [u8]> {
        match self {
            Item::Bytes(bytes) => Some(bytes),
            _ => None,
        }
    }
}

/// The first item of `bytes` and how many bytes it takes; `None` when there is
/// no such item.
pub(crate) fn first(bytes: &[u8]) -> Option<(Item<'_>, usize)> {
    let mut reader = Reader { rest: bytes };
    let item = reader.item(0)?;
    Some((item, bytes.len() - reader.rest.len()))
}

/// The one item that `bytes` is.
pub(crate) fn whole(bytes: &[u8]) -> Option<Item<'_>> {
    first(bytes).filter(|(_, used)| *used == bytes.len()).map(|(item, _)| item)
}

struct Reader<'a> {
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: u64) -> Option<&'a [u8]> {
        let (taken, rest) = self.rest.split_at_checked(usize::try_from(n).ok()?)?;
        self.rest = rest;
        Some(taken)
    }

    fn uint(&mut self, size: u64) -> Option<u64> {
        Some(self.take(size)?.iter().fold(0, |n, b| n << 8 | u64::from(*b)))
    }

    /// The number of a head whose low five bits are `info`, in its shortest form.
    fn argument(&mut self, info: u8) -> Option<u64> {
        let (size, least) = match info {
            0..=23 => return Some(u64::from(info)),
            24 => (1, 24),
            25 => (2, 1 << 8),
            26 => (4, 1 << 16),
            27 => (8, 1 << 32),
            _ => return None,
        };
        self.uint(size).filter(|n| *n >= least)
    }

    fn item(&mut self, depth: usize) -> Option<Item<'a>> {
        let head = self.uint(1)? as u8;
        let (major, info) = (head >> 5, head & 31);
        if major == 7 {
            return match info {
                20 | 21 => Some(Item::Bool(info == 21)),
                22 | 23 => Some(Item::Other),
                25..=27 => self.take(2 << (info - 25)).map(|_| Item::Other),
                _ => None,
            };
        }
        let n = self.argument(info)?;
        match major {
            0 => Some(Item::Unsigned(n)),
            1 => Some(Item::Negative(n)),
            2 => self.take(n).map(Item::Bytes),
            3 => std::str::from_utf8(self.take(n)?).ok().map(Item::Text),
            4 | 5 if depth == MAX_DEPTH || n > MAX_ITEMS => None,
            // Nothing is set aside for `n` items before they are read: `n` is
            // only what the sender says.
            4 => {
                let mut items = Vec::new();
                for _ in 0..n {
                    items.push(self.item(depth + 1)?);
                }
                Some(Item::Array(items))
            }
            5 => {
                let mut entries: Vec<(Item, Item)> = Vec::new();
                for _ in 0..n {
                    let key = self.item(depth + 1)?;
                    // Two maps in one are two readings of one message. A key
                    // that was not kept cannot be compared.
                    if key == Item::Other || entries.iter().any(|(k, _)| *k == key) {
                        return None;
                    }
                    entries.push((key, self.item(depth + 1)?));
                }
                Some(Item::Map(entries))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
