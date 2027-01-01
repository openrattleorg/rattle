// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The layout of a checked file's items.
//!
//! LAYOUT (all integers unsigned LEB128; a string is its byte length then UTF-8):
//!
//! ```text
//! magic "ATB2"
//! strings:  n, then n strings            -- every name, once: binders, fields, level parameters, the
//!                                        --   items' own names and the names external references use
//! levels:   n, then n levels             -- constant, k, (parameter, offset)×k  (Level::summands)
//! refs:     n, then n references         -- tag, then: external def/sort/record: name (string index);
//!                                        --   external constructor: sort name, constructor name;
//!                                        --   local def/record: item index; local sort/constructor:
//!                                        --   item index, sort/constructor index
//! items:    n, then n items              -- tag (0 def, 1 data, 2 record), then per kind (below)
//! ```
//!
//! A definition: name, k level names, T, N node records, root `ty`, root `body`. The first T records are
//! those that `ty` reaches, so the type can be read alone (a statement). A data declaration:
//! N node records, then its `DataSig` field by field (terms as node indices). A record: N node
//! records, then its `RecordSig`. A node record is one tag byte naming the `Tm` variant ([`tag`],
//! an explicit table — not Rust's discriminant; with [`tag::OWN`] set or not) and its operands in declaration order: a child
//! term as the back-distance `Δ = this − child ≥ 1`; a de Bruijn index, sort/constructor index or
//! count as itself; a name as a string index; a `Type`'s level as a level index; a definition, sort,
//! constructor or record as a reference index; a run (`Args`, `Fields`, `LevelArgs`) as its length
//! then its entries; a native literal as its extension's name (a string index), then its payload's
//! length and bytes. Metavariables are never written (the encoder refuses an item holding one,
//! as the text writer does) and their tag does not exist.

use crate::bytes::put_uint;
use std::sync::Arc;

/// The body's first four bytes.
pub const MAGIC: &[u8; 4] = b"ATB2";

/// The tag of each term form. Explicit, so that reordering `Tm`'s variants changes nothing on disk;
/// a new variant does not compile until the encoder handles it, and does not round-trip until
/// the decoder does (the tests hold every fixture's items to encode∘decode = identity).
#[allow(missing_docs)]
pub mod tag {
    pub const VAR: u8 = 0;
    pub const DEF: u8 = 1;
    pub const LET: u8 = 2;
    pub const THE: u8 = 3;
    pub const TYPE: u8 = 4;
    pub const PI: u8 = 5;
    pub const LAM: u8 = 6;
    pub const APP: u8 = 7;
    pub const RECTY: u8 = 8;
    pub const REC: u8 = 9;
    pub const PROJ: u8 = 10;
    pub const DATATY: u8 = 11;
    pub const CON: u8 = 12;
    pub const ELIM: u8 = 13;
    pub const PATHCON: u8 = 14;
    pub const RECORDTY: u8 = 15;
    pub const ITYPE: u8 = 16;
    pub const I0: u8 = 17;
    pub const I1: u8 = 18;
    pub const COFTYPE: u8 = 19;
    pub const COFEQ: u8 = 20;
    pub const COFAND: u8 = 21;
    pub const COFOR: u8 = 22;
    pub const COFTOP: u8 = 23;
    pub const COFBOT: u8 = 24;
    pub const PRFTYPE: u8 = 25;
    pub const PRF: u8 = 26;
    pub const BIND: u8 = 27;
    pub const ILAM: u8 = 28;
    pub const CLAM: u8 = 29;
    pub const LAMP: u8 = 30;
    pub const EXT: u8 = 31;
    pub const EXTBODY: u8 = 32;
    pub const EXTLAM: u8 = 33;
    pub const EXTAPP: u8 = 34;
    pub const SUBTY: u8 = 35;
    pub const INS: u8 = 36;
    pub const OUTS: u8 = 37;
    pub const SYS: u8 = 38;
    pub const COE: u8 = 39;
    pub const FCOE: u8 = 40;
    pub const TCOE: u8 = 41;
    pub const HCOM: u8 = 42;
    pub const V: u8 = 43;
    pub const VIN: u8 = 44;
    pub const VPROJ: u8 = 45;
    pub const BOX: u8 = 46;
    pub const CAP: u8 = 47;
    pub const LIT: u8 = 48;
    pub const COFSYM: u8 = 49;
    pub const SPEC: u8 = 50;
    /// Set in the tag of a record whose node no other item may share: every node of a data or record declaration; of a definition, a root, what stands directly
    /// under a binder, and a field's type in a record type, since prints and tactics tell closures apart by the node that they hold. It is also set above such a node,
    /// which spares the reader a look that would find nothing.
    pub const OWN: u8 = 0x80;
}

/// Reference tags.
pub mod rtag {
    pub const EXT_DEF: u8 = 0;
    pub const EXT_SORT: u8 = 1;
    pub const EXT_CON: u8 = 2;
    pub const EXT_RECORD: u8 = 3;
    pub const LOCAL_DEF: u8 = 4;
    pub const LOCAL_SORT: u8 = 5;
    pub const LOCAL_CON: u8 = 6;
    pub const LOCAL_RECORD: u8 = 7;
}

/// Item tags.
pub mod itag {
    pub const DEF: u8 = 0;
    pub const DATA: u8 = 1;
    pub const RECORD: u8 = 2;
    /// a definition with no body
    pub const ASSUMED: u8 = 3;
    /// a sealed constant
    pub const SEALED: u8 = 4;
    /// a proposition symbol
    pub const SYMBOL: u8 = 5;
    /// a definition whose body was left out
    pub const STATED: u8 = 6;
    pub const FIELD_EXT: u8 = 0;
    pub const FIELD_REC: u8 = 1;
}

/// A decoding error: what is wrong and at which byte of the body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodeError {
    pub offset: usize,
    pub message: String,
    /// nothing was found wrong with the bytes: the listing met a limit of its own, the stack or the size of a listing
    pub at_a_limit: bool,
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (at byte {} of the body)", self.message, self.offset)
    }
}

pub struct Reader<'a> {
    pub bytes: &'a [u8],
    pub pos: usize,
}

impl<'a> Reader<'a> {
    /// Bytes not yet read: an upper bound for any count of things still to come, each of which
    /// takes at least a byte — checked before a count is trusted to size an allocation.
    #[inline]
    pub fn left(&self) -> usize {
        self.bytes.len() - self.pos
    }
    pub fn err(&self, message: impl Into<String>) -> DecodeError {
        DecodeError {
            offset: self.pos,
            message: message.into(),
            at_a_limit: false,
        }
    }
    #[inline]
    pub fn u8(&mut self) -> Result<u8, DecodeError> {
        let b = *self
            .bytes
            .get(self.pos)
            .ok_or_else(|| self.err("the body ends early"))?;
        self.pos += 1;
        Ok(b)
    }
    #[inline]
    pub fn uint(&mut self) -> Result<u64, DecodeError> {
        let mut v: u64 = 0;
        let mut shift = 0;
        loop {
            let b = self.u8()?;
            if shift >= 64 || (shift == 63 && b > 1) {
                return Err(self.err("an integer longer than 64 bits"));
            }
            v |= u64::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                return Ok(v);
            }
            shift += 7;
        }
    }
    #[inline]
    pub fn u32(&mut self) -> Result<u32, DecodeError> {
        let v = self.uint()?;
        u32::try_from(v).map_err(|_| self.err(format!("{v} does not fit 32 bits")))
    }
    /// A count or index below `bound` (`what` names it in the error).
    #[inline]
    pub fn index(&mut self, bound: usize, what: &str) -> Result<usize, DecodeError> {
        let v = self.uint()? as usize;
        if v < bound {
            Ok(v)
        } else {
            Err(self.err(format!("{what} {v} out of range (there are {bound})")))
        }
    }
    #[inline]
    pub fn str(&mut self) -> Result<&'a str, DecodeError> {
        let n = self.uint()? as usize;
        let end = self
            .pos
            .checked_add(n)
            .filter(|&e| e <= self.bytes.len())
            .ok_or_else(|| self.err("a string runs past the end of the body"))?;
        let s = std::str::from_utf8(&self.bytes[self.pos..end])
            .map_err(|_| self.err("a string that is not UTF-8"))?;
        self.pos = end;
        Ok(s)
    }
    #[inline]
    pub fn take(&mut self, n: usize) -> Result<&'a [u8], DecodeError> {
        let end = (self.pos.checked_add(n))
            .filter(|&e| e <= self.bytes.len())
            .ok_or_else(|| self.err("a literal's payload runs past the end of the body"))?;
        let b = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(b)
    }
}

/// What an item's terms refer to outside themselves: an item of an EARLIER module by its stable
/// name (resolved by the reader in its session's tables), or an earlier item of THIS file by
/// position (resolved to the id the reader minted when it prepared that item; a data
/// declaration's boundary terms may also name the declaration's own earlier constructors and
/// sorts — its own position).
///
/// The references to one string of the table share its text.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Ref {
    Def(Arc<str>),
    Sort(Arc<str>),
    /// (sort name, constructor name): a constructor's stable name (`RefNames::con_key`)
    Con(Arc<str>, Arc<str>),
    Record(Arc<str>),
    LocalDef(u32),
    LocalSort(u32, u32),
    LocalCon(u32, u32),
    LocalRecord(u32),
}

pub fn put_ref(out: &mut Vec<u8>, r: &Ref, string: impl Fn(&str) -> u32) {
    let s = |n: &str| u64::from(string(n));
    match r {
        Ref::Def(n) => {
            out.push(rtag::EXT_DEF);
            put_uint(out, s(n));
        }
        Ref::Sort(n) => {
            out.push(rtag::EXT_SORT);
            put_uint(out, s(n));
        }
        Ref::Con(sort, n) => {
            out.push(rtag::EXT_CON);
            put_uint(out, s(sort));
            put_uint(out, s(n));
        }
        Ref::Record(n) => {
            out.push(rtag::EXT_RECORD);
            put_uint(out, s(n));
        }
        Ref::LocalDef(k) => {
            out.push(rtag::LOCAL_DEF);
            put_uint(out, u64::from(*k));
        }
        Ref::LocalSort(k, s2) => {
            out.push(rtag::LOCAL_SORT);
            put_uint(out, u64::from(*k));
            put_uint(out, u64::from(*s2));
        }
        Ref::LocalCon(k, c) => {
            out.push(rtag::LOCAL_CON);
            put_uint(out, u64::from(*k));
            put_uint(out, u64::from(*c));
        }
        Ref::LocalRecord(k) => {
            out.push(rtag::LOCAL_RECORD);
            put_uint(out, u64::from(*k));
        }
    }
}

/// The most bytes of names that a body of `len` bytes may have its readers copy, or look up again. A name stands in the table once and takes a few bytes at each place that uses it.
pub fn name_allowance(len: usize) -> u64 {
    (64 << 20) + 16 * len as u64
}

/// Takes `name` from what is left of the allowance of the body that `r` reads; `used` is what has been taken.
pub fn charge_name(r: &Reader<'_>, used: &mut u64, name: &str) -> Result<(), DecodeError> {
    *used = used.saturating_add(name.len() as u64);
    if *used <= name_allowance(r.bytes.len()) {
        return Ok(());
    }
    Err(DecodeError {
        at_a_limit: true,
        ..r.err(format!(
            "the names that this body uses, counted at each use, come to more than {} bytes",
            name_allowance(r.bytes.len())
        ))
    })
}

fn read_ref(
    r: &mut Reader<'_>,
    strings: &[&str],
    shared: &mut [Option<Arc<str>>],
    used: &mut u64,
) -> Result<Ref, DecodeError> {
    let mut s = |r: &mut Reader<'_>| -> Result<Arc<str>, DecodeError> {
        let i = r.index(strings.len(), "string")?;
        charge_name(r, used, strings[i])?;
        Ok(Arc::clone(
            shared[i].get_or_insert_with(|| Arc::from(strings[i])),
        ))
    };
    Ok(match r.u8()? {
        rtag::EXT_DEF => Ref::Def(s(r)?),
        rtag::EXT_SORT => Ref::Sort(s(r)?),
        rtag::EXT_CON => {
            let sort = s(r)?;
            Ref::Con(sort, s(r)?)
        }
        rtag::EXT_RECORD => Ref::Record(s(r)?),
        rtag::LOCAL_DEF => Ref::LocalDef(r.u32()?),
        rtag::LOCAL_SORT => Ref::LocalSort(r.u32()?, r.u32()?),
        rtag::LOCAL_CON => Ref::LocalCon(r.u32()?, r.u32()?),
        rtag::LOCAL_RECORD => Ref::LocalRecord(r.u32()?),
        other => return Err(r.err(format!("unknown reference tag {other}"))),
    })
}

/// A level from its number and its summands, each a parameter and what is added to it. `None`: the reader has no such level.
pub type MakesALevel<'a, L> = &'a dyn Fn(u64, &[(u32, u64)]) -> Option<L>;

fn read_level<L>(r: &mut Reader<'_>, level: MakesALevel<'_, L>) -> Result<L, DecodeError> {
    let n = r.uint()?;
    let k = r.uint()? as usize;
    if k > r.left() {
        return Err(r.err("a level with more summands than bytes"));
    }
    let mut params = Vec::with_capacity(k);
    for _ in 0..k {
        params.push((r.u32()?, r.uint()?));
    }
    level(n, &params).ok_or_else(|| r.err("a level past the kernel's limit"))
}

/// The tables at the head of a body: strings, levels, references (unresolved).
pub struct Tables<'a, L> {
    pub strings: Vec<&'a str>,
    pub levels: Vec<L>,
    pub refs: Vec<Ref>,
}

pub fn read_tables<'a, L>(
    r: &mut Reader<'a>,
    level: MakesALevel<'_, L>,
) -> Result<Tables<'a, L>, DecodeError> {
    if r.bytes.len() < 4 || &r.bytes[..4] != MAGIC {
        return Err(r.err("not an artifact body (bad magic)"));
    }
    r.pos = 4;
    let ns = r.uint()? as usize;
    if ns > r.left() {
        return Err(r.err("more strings than bytes"));
    }
    let mut strings = Vec::with_capacity(ns);
    for _ in 0..ns {
        strings.push(r.str()?);
    }
    let nl = r.uint()? as usize;
    if nl > r.left() {
        return Err(r.err("more levels than bytes"));
    }
    let mut levels = Vec::with_capacity(nl);
    for _ in 0..nl {
        levels.push(read_level(r, level)?);
    }
    let nr = r.uint()? as usize;
    if nr > r.left() {
        return Err(r.err("more references than bytes"));
    }
    let mut refs = Vec::with_capacity(nr);
    let (mut shared, mut used) = (vec![None; ns], 0);
    for _ in 0..nr {
        refs.push(read_ref(r, &strings, &mut shared, &mut used)?);
    }
    Ok(Tables {
        strings,
        levels,
        refs,
    })
}

/// One decoded node, standalone (no arena): its tag and operands as read — children as FILE
/// indices, names/levels/references as table indices, integers as themselves.
pub struct PNode {
    pub tag: u8,
    pub ops: Vec<u64>,
}

pub fn read_pnode(r: &mut Reader<'_>, i: usize) -> Result<PNode, DecodeError> {
    let t = r.u8()? & !tag::OWN;
    // operand SHAPES per tag: how many plain integers to read; runs read their own length
    let fixed = |r: &mut Reader<'_>, k: usize| -> Result<Vec<u64>, DecodeError> {
        (0..k).map(|_| r.uint()).collect()
    };
    let run = |r: &mut Reader<'_>, lead: usize| -> Result<Vec<u64>, DecodeError> {
        // `lead` operands, then a length-prefixed run
        let mut v: Vec<u64> = (0..lead).map(|_| r.uint()).collect::<Result<_, _>>()?;
        let len = r.uint()?;
        if len as usize > r.left() {
            return Err(r.err(format!("node {i}: a run of length {len}")));
        }
        v.push(len);
        for _ in 0..len {
            v.push(r.uint()?);
        }
        Ok(v)
    };
    let ops = match t {
        tag::VAR | tag::TYPE | tag::PRFTYPE | tag::INS | tag::OUTS | tag::COFSYM => fixed(r, 1)?,
        tag::ITYPE | tag::I0 | tag::I1 | tag::COFTYPE | tag::COFTOP | tag::COFBOT | tag::PRF => {
            Vec::new()
        }
        tag::THE
        | tag::APP
        | tag::COFEQ
        | tag::COFAND
        | tag::COFOR
        | tag::LAMP
        | tag::EXTBODY
        | tag::LAM
        | tag::PROJ
        | tag::BIND
        | tag::ILAM
        | tag::CLAM
        | tag::EXT
        | tag::EXTLAM => fixed(r, 2)?,
        tag::PI | tag::SUBTY => fixed(r, 3)?,
        tag::LET | tag::COE | tag::FCOE | tag::V => fixed(r, 4)?,
        // reference (+ index for sorts/constructors is inside the reference), then a level run
        tag::DEF | tag::DATATY | tag::ELIM | tag::PATHCON | tag::RECORDTY => run(r, 1)?,
        tag::CON => run(r, 1)?,
        // the extension's name, the payload's length, then its bytes one by one
        tag::LIT => {
            let (ext, len) = (r.uint()?, r.uint()?);
            let mut v = vec![ext, len];
            v.extend(r.take(len as usize)?.iter().map(|&b| u64::from(b)));
            v
        }
        tag::RECTY | tag::REC => {
            let len = r.uint()?;
            let mut v = vec![len];
            for _ in 0..(len as usize).min(r.bytes.len()) {
                v.push(r.uint()?);
                v.push(r.uint()?);
            }
            v
        }
        tag::EXTAPP
        | tag::SYS
        | tag::TCOE
        | tag::SPEC
        | tag::HCOM
        | tag::VIN
        | tag::VPROJ
        | tag::BOX
        | tag::CAP => run(r, 0)?,
        other => return Err(r.err(format!("node {i}: unknown term tag {other}"))),
    };
    Ok(PNode { tag: t, ops })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table of one string of `len` bytes and `n` references to it.
    fn many_references(len: usize, n: u64) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        put_uint(&mut out, 1);
        put_uint(&mut out, len as u64);
        out.extend(std::iter::repeat_n(b'a', len));
        put_uint(&mut out, 0);
        put_uint(&mut out, n);
        for _ in 0..n {
            out.push(rtag::EXT_DEF);
            put_uint(&mut out, 0);
        }
        out
    }

    fn read(bytes: &[u8]) -> Result<Vec<Ref>, DecodeError> {
        read_tables(&mut Reader { bytes, pos: 0 }, &|_, _| Some(())).map(|it| it.refs)
    }

    #[test]
    fn the_references_to_one_name_share_it() {
        let refs = read(&many_references(10, 3)).expect("reads");
        let [Ref::Def(a), .., Ref::Def(b)] = &refs[..] else {
            panic!("three definitions: {refs:?}")
        };
        assert!(Arc::ptr_eq(a, b));
    }

    #[test]
    fn a_long_name_used_at_many_places_is_refused() {
        let refused = read(&many_references(1 << 20, 100)).expect_err("past the allowance");
        assert!(refused.at_a_limit, "{refused}");
        assert!(read(&many_references(1 << 20, 60)).is_ok());
    }
}
