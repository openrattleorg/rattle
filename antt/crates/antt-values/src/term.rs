// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Terms: one store for all threads. What is loaded is hash-consed in one table, and what a task makes in a table of its own.
//!
//! A node is three words (tag, flags and length; bound and weight; the lower half of the mask of its free variables), then
//! its operands, then the upper half if that is not zero by the bound. Before it lies a cell for the first node that has it
//! for its youngest child, which is found there and in no table.

use crate::globals::{ConId, DataId, DefId, RecId, SymId};
use crate::level::FIRST_BLANK;
use crate::limit::{Limit, limit};
use crate::raw::{Apart, Chunk, LONGEST, Table, Words, as_words, words_as, zeroed};
use std::borrow::Cow;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::*};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard};

macro_rules! ids {
    ($($(#[$doc:meta])* $name:ident),*) => { $(
        $(#[$doc])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Default)]
        #[repr(transparent)]
        pub struct $name(pub u32);
    )* };
}
pub(crate) use ids;
ids!(
    Tm,
    /// An interned string: a label, an item's name, or a text literal.
    Name,
    /// An interned level (level.rs).
    Level,
    /// An interned list of levels.
    Levels,
    /// An interned list of names.
    Labels,
    /// An interned list of words, for whoever wants one id for it in all threads.
    List,
    /// A blank of the task in hand.
    BlankId
);

impl Levels {
    pub const NONE: Levels = Levels(0);

    /// The list is known to be the first parameters in order: such lists fill the first chunk of the store.
    pub fn stand_for_themselves(self) -> bool {
        self.0 < 1 << 10
    }
}

/// Numerals below this are [`Node::Nat`], the others [`Node::Big`].
pub const SMALL: u64 = 1 << 59;
/// An application has at most this many arguments, or, of an eliminator, its parameters, motives and methods; only with
/// that many is it the head of another.
pub const MAX_ARGS: usize = 64;

/// The text holds a former of the cube (a dimension, a face, a Kan operation, an extension type, a subtype or a system).
pub const DIM: u8 = 1;
/// The text names a symbol or an item, but for the built-in definitions.
pub const SYM: u8 = 2;
/// The text names a level parameter.
pub const LEVEL: u8 = 4;
/// The mask may hold variables that do not occur, and those past it are not listed.
pub const FUZZY: u8 = 8;
/// Told to a builder: a level blank stands in the node.
const HOLE: u8 = 16;
/// In a node's second word: it holds a blank; it shares its environment with one.
const HAS_BLANK: u32 = 1 << 31;
const ROOTED: u32 = 1 << 30;

/// What a λ binds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Binder {
    Term,
    Dim,
    Cof,
    Proof(Tm),
}

/// A node as it is read and made. ↑: under one more variable. Variables of all classes share one numbering.
#[derive(Clone, Copy, Debug)]
pub enum Node<'a> {
    Var(u32),
    Def(DefId, Levels),
    /// type, value, body ↑
    Let(Tm, Tm, Tm),
    /// type, term
    The(Tm, Tm),
    Type(Level),
    /// domain, codomain ↑
    Pi(Tm, Tm),
    /// body ↑; [`Terms::lams`] sees through a run of them
    Lam(Binder, Tm),
    App(Tm, &'a [Tm]),
    /// field k is under the k earlier ones
    RecTy(Labels, &'a [Tm]),
    Rec(Labels, &'a [Tm]),
    Proj(Tm, Name),
    Data(DataId, u32, Levels),
    /// declaration, sort, levels, and how many parameters, motives and methods it takes, and how many indices
    Elim(DataId, u32, Levels, u32, u32),
    Con(ConId, &'a [Tm]),
    PathCon(ConId, Levels),
    Record(RecId, Levels),
    Nat(u64),
    /// the digits in base 2³², the least first, the last not zero
    Big(&'a [u32]),
    Char(char),
    Str(Name),
    Interval,
    Zero,
    One,
    CofSort,
    Eq(Tm, Tm),
    And(Tm, Tm),
    Or(Tm, Tm),
    Top,
    Bot,
    Sym(SymId),
    PrfSort(Tm),
    Star,
    /// the number of dimensions, and under them the family and the faces [φ, u]
    Ext(u32, Tm, &'a [[Tm; 2]]),
    /// body ↑
    ExtLam(Tm),
    ExtApp(Tm, &'a [Tm]),
    /// A, φ, u
    Sub(Tm, Tm, Tm),
    InS(Tm),
    OutS(Tm),
    Sys(&'a [[Tm; 2]]),
    /// r, s, line ↑, term
    Coe([Tm; 4]),
    FCoe([Tm; 4]),
    /// r, s, line ↑ (a sort at its parameters), term; indices
    TCoe([Tm; 4], &'a [Tm]),
    /// r, s, A, cap; tubes [φ, u ↑]
    HCom([Tm; 4], &'a [[Tm; 2]]),
    /// r, s, A, term; tubes [φ, B ↑]
    Cap([Tm; 4], &'a [[Tm; 2]]),
    /// r, s, A, cap; sides [φ, B ↑, u]
    Box([Tm; 4], &'a [[Tm; 3]]),
    /// r, A, B, e
    V([Tm; 4]),
    /// r, A, B, e, u, v
    VIn([Tm; 6]),
    /// r, A, B, e, t
    VProj([Tm; 5]),
    // The kernel gets none of these.
    /// the term in the environment made of these, outermost first
    Moved(Tm, &'a [Tm]),
    /// a partial element whose proof takes no index
    Delay(Tm),
    /// evaluated when its head form is needed
    Later(Tm),
    /// an operation of kan.rs on the values of these
    Prim(u32, &'a [Tm]),
    /// It is the first in all but that the second goes with it.
    Both(Tm, Tm),
    /// A blank at a place (place.rs), of which the children are what is written out.
    Blank(BlankId),
    /// A child of a blank's node: it gives nothing for so many levels. It has no value, and goes on the wire as stars.
    Nothing(u32),
}

/// The tags of nodes: those of the wire, then the store's own.
pub mod tag {
    macro_rules! tags { ($($name:ident),*) => { #[allow(clippy::upper_case_acronyms, clippy::enum_variant_names)] enum T { $($name),* } $(pub const $name: u8 = T::$name as u8;)* } }
    tags!(
        VAR, DEF, LET, THE, TYPE, PI, LAM, APP, RECTY, REC, PROJ, DATATY, CON, ELIM, PATHCON,
        RECORDTY, ITYPE, I0, I1, COFTYPE, COFEQ, COFAND, COFOR, COFTOP, COFBOT, PRFTYPE, PRF, BIND,
        ILAM, CLAM, LAMP, EXT, EXTBODY, EXTLAM, EXTAPP, SUBTY, INS, OUTS, SYS, COE, FCOE, TCOE,
        HCOM, VTY, VIN, VPROJ, BOX, CAP, LIT, COFSYM, SPEC, NAT, BIG, CHAR, STR, MOVED, DELAY,
        LATER, PRIM, LIST, BYTES, MAX, BLANK, BOTH
    );
}
use tag::*;

/// How many operands at the front are no children.
#[inline(always)]
fn plain(tag: u8, len: usize) -> usize {
    match tag {
        LAM | ILAM | CLAM | LAMP | BLANK => 3,
        EXT => 2,
        RECTY | REC | PROJ | CON | MOVED | PRIM | PI | LET => 1,
        EXTLAM | COE | FCOE | TCOE | HCOM | CAP | BOX => 1,
        LIST | VAR | DEF | TYPE | DATATY | ELIM | PATHCON | RECORDTY | NAT | BIG | CHAR | STR
        | COFSYM | BYTES | MAX | BIND => len,
        _ => 0,
    }
}

/// How many more variables are bound over child `k`.
#[inline(always)]
fn binds(tag: u8, first: u32, k: usize) -> u32 {
    match tag {
        LAM | ILAM | CLAM | EXTLAM => 1,
        PI | LAMP => u32::from(k == 1),
        LET | COE | FCOE | TCOE => u32::from(k == 2),
        RECTY => k as u32,
        EXT => first,
        HCOM | CAP => u32::from(k >= 4 && k % 2 == 1),
        BOX => u32::from(k >= 4 && k % 3 == 2),
        _ => 0,
    }
}

const HEAD: usize = 3;
/// Only a text or a numeral has so many operands.
const SHORT: usize = 1 << 22;
pub const DEEP: u64 = 1 << 63;
/// A node lists its variables from 63 on behind its operands, if they are no more than this.
const MAX_FAR: usize = 128;
const DOORS: usize = 32;
/// Places that a builder reserves in the table at a time.
const BATCH: usize = 1 << 10;

pub struct Terms {
    words: Words,
    /// rows of a node's hash above its id; one table behind several locks, so that threads do not meet at one
    table: [Apart<RwLock<Arc<Table<AtomicU64>>>>; DOORS],
    pens: AtomicUsize,
    /// the words that were given out for what lasts
    lasting: AtomicUsize,
    /// places of the table that are taken or reserved
    taken: Apart<AtomicUsize>,
    vars: [Tm; 512],
    /// the room for drafts of pens that are gone
    idle: Mutex<Vec<Chunk>>,
}

/// One step of a node's hash, from its tag over its operands.
#[inline(always)]
fn step(h: u32, x: u32) -> u32 {
    let z = h.wrapping_mul(0x9E37_79B1).wrapping_add(x);
    let z = (z ^ z >> 16).wrapping_mul(0x85EB_CA6B);
    z ^ z >> 13
}

/// Where the search for a node begins.
#[inline(always)]
fn row(hash: u32, table: &[AtomicU64]) -> usize {
    ((u64::from(hash) * table.len() as u64) >> 32) as usize
}

/// The operands of a name's node.
fn spelled(bytes: &[u8]) -> impl Iterator<Item = u32> {
    let (whole, rest) = bytes.as_chunks();
    let last = rest.iter().rev().fold(0, |w, &b| w << 8 | u32::from(b));
    let words = whole.iter().map(|&c| u32::from_le_bytes(c));
    [bytes.len() as u32].into_iter().chain(words).chain([last])
}

impl Terms {
    /// With room for so many words.
    pub(crate) fn new(words: usize) -> Terms {
        let table = Arc::new(zeroed(8 * BATCH).unwrap_or_else(|| limit(Limit::Memory)));
        let mut terms = Terms {
            pens: AtomicUsize::new(0),
            lasting: AtomicUsize::new(0),
            words: Words::new(words),
            table: std::array::from_fn(|_| Apart(RwLock::new(table.clone()))),
            taken: Apart(AtomicUsize::new(0)),
            vars: [Tm(0); 512],
            idle: Mutex::default(),
        };
        // a pen of their own, which no other list is written with
        let pen = &mut Pen::default();
        assert!((1..=24).all(|n| terms.build(pen).identity(n).stand_for_themselves()));
        terms.vars = std::array::from_fn(|ix| terms.build(pen).var(ix as u32));
        terms
    }

    pub fn lasting(&self) -> usize {
        self.lasting.load(Relaxed)
    }

    #[inline(always)]
    fn head(&self, t: u32) -> u32 {
        self.words.word(t as usize)
    }

    #[inline(always)]
    fn ops(&self, t: u32) -> &[u32] {
        self.words
            .get(t as usize + HEAD, (self.head(t) >> 10) as usize)
    }

    /// The operands of any node. The head has no room for the length of a long text or numeral: the rest is in its weight.
    fn all_ops(&self, t: u32) -> &[u32] {
        let (head, at) = (self.head(t), t as usize);
        let more = match head as u8 & 63 {
            BIG | BYTES => (self.words.word(at + 1) as usize & 255) - 1,
            _ => 0,
        };
        (self.words).get(at + HEAD, more * SHORT + (head >> 10) as usize)
    }

    /// It is the node of this tag and these operands.
    #[inline(always)]
    fn is(&self, t: u32, tag: u8, ops: &[u32]) -> bool {
        self.head(t) & !(15 << 6) == u32::from(tag) | (ops.len() as u32) << 10
            && (!matches!(tag, BIG | BYTES) || self.all_ops(t).len() == ops.len())
            && (self.words.get(t as usize + HEAD, ops.len()).iter().zip(ops)).all(|(a, b)| a == b)
    }

    /// What a reference at these levels is told.
    #[inline(always)]
    fn open(&self, ls: Levels) -> u8 {
        let named = |&l: &Level| self.level_scope(l) > 0;
        match ls {
            Levels::NONE => 0,
            _ if self.hole(Tm(ls.0)) => LEVEL | HOLE,
            _ => u8::from(self.levels(ls).iter().any(named)) * LEVEL,
        }
    }

    /// [`DIM`], [`SYM`], [`LEVEL`].
    #[inline(always)]
    pub fn flags(&self, t: Tm) -> u8 {
        (self.head(t.0) >> 6) as u8 & 15
    }

    /// Bit i: the variable i occurs, i < 63. Bit 63: a later one does. Of a [`FUZZY`] node it may have more bits.
    #[inline(always)]
    pub fn mask(&self, t: Tm) -> u64 {
        let [a, b, low] = self.words.three(t.0 as usize);
        u64::from(low) | u64::from(self.high(t.0, a, b)) << 32
    }

    /// The upper half of the mask, which lies behind the operands if a variable from 32 on is free.
    #[inline(always)]
    fn high(&self, t: u32, a: u32, b: u32) -> u32 {
        match b << 2 >> 10 {
            ..=32 => 0,
            _ => self.words.word(t as usize + HEAD + (a >> 10) as usize),
        }
    }

    /// What lies behind that.
    #[inline(always)]
    fn behind(&self, t: Tm) -> usize {
        t.0 as usize + HEAD + (self.head(t.0) >> 10) as usize + usize::from(self.loose(t) > 32)
    }

    /// The free variables from 63 on, in order, of a term that has some; None if it is [`FUZZY`].
    #[inline]
    pub fn far(&self, t: Tm) -> Option<&[u32]> {
        let end = self.behind(t);
        (self.flags(t) & FUZZY == 0).then(|| self.words.get(end + 1, self.words.word(end) as usize))
    }

    /// One more than the largest free variable; 0 if the term is closed.
    #[inline(always)]
    pub fn loose(&self, t: Tm) -> u32 {
        self.words.word(t.0 as usize + 1) << 2 >> 10
    }

    /// No free variable is less.
    pub fn least(&self, t: Tm) -> u32 {
        match self.mask(t).trailing_zeros() {
            64 => u32::MAX,
            63 => self.far(t).map_or(63, |it| it[0]),
            x => x,
        }
    }

    /// How many of the innermost `under` variables reach to the last that it may name.
    pub(crate) fn innermost_named(&self, t: Tm, under: u32) -> u32 {
        let (mask, near) = (self.mask(t), under.min(63));
        let far = match under > 63 && mask >= DEEP || self.rooted(t) {
            true => self
                .far(t)
                .map(|it| &it[..it.partition_point(|&x| x < under)]),
            false => Some(&[][..]),
        };
        let near = 64 - (mask & ((1 << near) - 1)).leading_zeros();
        far.map_or(under, |far| far.last().map_or(near, |x| x + 1))
    }

    /// A blank or a level blank stands in it.
    #[inline(always)]
    pub fn hole(&self, t: Tm) -> bool {
        self.words.word(t.0 as usize + 1) & HAS_BLANK != 0
    }

    /// A blank in it shares the variables around the term (then `loose` is the depth of its place), or those that it binds.
    #[inline(always)]
    pub fn rooted(&self, t: Tm) -> bool {
        self.words.word(t.0 as usize + 1) & ROOTED != 0
    }

    /// Of a blank's node, as `Builder::blank` was given them.
    #[inline]
    pub(crate) fn placing(&self, t: Tm) -> (u32, u32, &[Tm]) {
        let o = self.ops(t.0);
        (o[1], o[2], words_as(&o[3..]))
    }

    /// It may be a term of a context of this depth.
    #[inline]
    pub fn fits(&self, t: Tm, depth: u32) -> bool {
        self.loose(t) == depth || self.loose(t) < depth && !self.rooted(t)
    }

    /// Of a rooted term: the least index that a blank shares, and the variables that are written out, as `mask` and `far`.
    #[inline]
    pub(crate) fn written(&self, t: Tm) -> (u32, u64, Option<&[u32]>) {
        let end = self.behind(t);
        let w = |k| self.words.word(end + k);
        let far = (w(3) != u32::MAX).then(|| self.words.get(end + 4, w(3) as usize));
        (w(0), u64::from(w(1)) | u64::from(w(2)) << 32, far)
    }

    #[inline(always)]
    pub fn tag(&self, t: Tm) -> u8 {
        self.head(t.0) as u8 & 63
    }

    /// One former over as many children, whatever their variables are called.
    pub fn same_former(&self, t: Tm, u: Tm) -> bool {
        let (tag, [x, y]) = (self.tag(t), [t, u].map(|t| self.ops(t.0)));
        let named = matches!(tag, LAM | ILAM | CLAM | LAMP | PI | LET);
        let own = plain(tag, x.len());
        tag == self.tag(u) && own < x.len() && x.len() == y.len() && (named || x[..own] == y[..own])
    }

    /// The children alone.
    #[inline]
    pub fn children(&self, t: Tm) -> &[Tm] {
        let o = self.ops(t.0);
        words_as(&o[plain(self.tag(t), o.len())..])
    }

    pub fn alike_but_children(&self, a: Tm, b: Tm) -> bool {
        let own = |t: Tm| {
            let o = self.all_ops(t.0);
            (self.tag(t), &o[..plain(self.tag(t), o.len())])
        };
        own(a) == own(b)
    }

    /// How many nodes the term has, and how many written out as a tree; no more than `most` are counted.
    pub fn sizes(&self, t: Tm, most: u64) -> (u64, Option<u64>) {
        let (mut todo, mut known) = (vec![t], crate::Map::<Tm, u64>::default());
        let mut met = crate::Set::default();
        while let Some(&t) = todo.last() {
            let (before, all) = (todo.len(), self.children(t));
            todo.extend(all.iter().filter(|it| !known.contains_key(it)));
            if met.insert(t) && met.len() as u64 > most {
                return (most, None);
            }
            if todo.len() == before {
                let size = (all.iter()).fold(1, |n: u64, it| n.saturating_add(known[it]));
                known.insert(t, size);
                todo.pop();
            }
        }
        (known.len() as u64, Some(known[&t]))
    }

    /// The names that a form of the cube gives its dimensions, in the order of the children; none if it gives none.
    pub fn dimensions(&self, t: Tm) -> &[Name] {
        match self.tag(t) {
            EXT => self.labels(Labels(self.ops(t.0)[1])),
            EXTLAM | COE | FCOE | TCOE | HCOM | CAP | BOX => self.labels(Labels(self.ops(t.0)[0])),
            _ => &[],
        }
    }

    /// The name that a Π, λ or let gives its variable; `Name(0)` if there is none.
    pub fn binder(&self, t: Tm) -> Name {
        match self.tag(t) {
            PI | LET => Name(self.ops(t.0)[0]),
            LAM | ILAM | CLAM | LAMP => Name(self.ops(t.0)[2]),
            _ => Name(0),
        }
    }

    /// The size of the term as a tree, or 255 if that is less.
    #[inline(always)]
    pub fn weight(&self, t: Tm) -> u8 {
        self.words.word(t.0 as usize + 1) as u8
    }

    /// Of a λ: how many λs of any class it begins with, and the body under them.
    #[inline(always)]
    pub fn lams(&self, t: Tm) -> (u32, Tm) {
        match self.head(t.0) as u8 & 63 {
            LAM | ILAM | CLAM | LAMP => {
                let at = t.0 as usize + HEAD;
                (self.words.word(at), Tm(self.words.word(at + 1)))
            }
            _ => (0, t),
        }
    }

    /// The children, each with the number of variables bound over it. (Of `Moved`: the environment alone.)
    pub fn kids(&self, t: Tm) -> impl Iterator<Item = (Tm, u32)> {
        let (tag, o) = (self.head(t.0) as u8 & 63, self.ops(t.0));
        let first = o.first().copied().unwrap_or(0);
        let each = move |(k, &c)| (Tm(c), binds(tag, first, k));
        o[plain(tag, o.len())..].iter().enumerate().map(each)
    }

    /// Whether a variable in `lo..hi` occurs: exact, whatever the mask says.
    #[inline]
    pub fn mentions(&self, t: Tm, lo: u32, hi: u32) -> bool {
        match self.exact_mask(t) {
            Some(it) => it.unbounded_shr(lo) & !u64::MAX.unbounded_shl(hi.saturating_sub(lo)) != 0,
            None => self.is_written_with(t, lo, hi),
        }
    }

    /// The mask, if it has the variables that are written out or shared by a blank, and no others.
    #[inline(always)]
    pub fn exact_mask(&self, t: Tm) -> Option<u64> {
        let listed = || self.rooted(t) && self.written(t).2.is_some();
        Some(self.mask(t)).filter(|&it| it < DEEP && (self.flags(t) & FUZZY == 0 || listed()))
    }

    fn is_written_with(&self, t: Tm, lo: u32, hi: u32) -> bool {
        let mut seen = crate::hash::Set::default();
        let mut work = vec![(t, 0)];
        while let Some((t, d)) = work.pop() {
            let (lo, hi) = (lo + d, (hi + d).min(self.loose(t)));
            if lo >= hi {
                continue;
            }
            if hi == self.loose(t) {
                return true;
            }
            if self.tag(t) == BLANK && matches!(self.placing(t), (1.., skip, _) if skip < hi) {
                return true;
            }
            if hi <= 63 {
                let some = self.mask(t) >> lo & !(u64::MAX << (hi - lo)) != 0;
                if !some || self.flags(t) & FUZZY == 0 {
                    if some {
                        return true;
                    }
                    continue;
                }
            }
            if seen.insert((t, d)) {
                work.extend(self.kids(t).map(|(c, k)| (c, d + k)));
            }
        }
        false
    }

    /// The variables that occur, ascending: exact too.
    pub fn all_free(&self, t: Tm) -> Vec<u32> {
        let (mut seen, mut work) = (crate::hash::Set::default(), vec![(t, 0)]);
        let mut found = vec![false; self.loose(t) as usize];
        while let Some((t, d)) = work.pop() {
            let mut is = |x: u32| x.checked_sub(d).map(|x| found[x as usize] = true);
            if self.loose(t) <= d {
                continue;
            }
            if self.flags(t) & FUZZY == 0 {
                crate::close::Bits(self.mask(t) & !DEEP).for_each(|x| _ = is(x));
                let far = if self.mask(t) >= DEEP {
                    self.far(t)
                } else {
                    None
                };
                far.into_iter().flatten().for_each(|&x| _ = is(x));
            } else if seen.insert((t, d)) {
                if self.tag(t) == BLANK {
                    let (prefix, skip, _) = self.placing(t);
                    (skip..skip + prefix).for_each(|x| _ = is(x));
                }
                work.extend(self.kids(t).map(|(c, k)| (c, d + k)));
            }
        }
        Vec::from_iter((0..).zip(found).filter(|it| it.1).map(|it| it.0))
    }

    pub fn levels(&self, l: Levels) -> &[Level] {
        words_as(self.ops(l.0))
    }

    pub fn labels(&self, l: Labels) -> &[Name] {
        words_as(self.ops(l.0))
    }

    pub fn list(&self, l: List) -> &[u32] {
        self.ops(l.0)
    }

    /// The constant, then each parameter with its offset; a number is two words.
    pub(crate) fn level_words(&self, l: Level) -> &[u32] {
        self.ops(l.0)
    }

    pub fn bytes(&self, n: Name) -> Vec<u8> {
        self.spelling(n).collect()
    }

    pub fn spelling(&self, n: Name) -> impl ExactSizeIterator<Item = u8> {
        let o = self.all_ops(n.0);
        (0..o[0] as usize).map(|k| (o[1 + k / 4] >> (k % 4 * 8)) as u8)
    }

    /// The operands of a node of this tag. (These five read a form or two without the whole match.)
    #[inline(always)]
    fn tagged<const N: usize>(&self, t: Tm, tag: u8) -> Option<[u32; N]> {
        let word = |k| self.words.word(t.0 as usize + HEAD + k);
        (self.head(t.0) as u8 & 63 == tag).then(|| std::array::from_fn(word))
    }

    #[inline(always)]
    pub fn var(&self, t: Tm) -> Option<u32> {
        self.tagged(t, VAR).map(|[x]| x)
    }

    #[inline(always)]
    pub fn nat(&self, t: Tm) -> Option<u64> {
        self.tagged(t, NAT)
            .map(|[low, high]| u64::from(low) | u64::from(high) << 32)
    }

    #[inline(always)]
    pub fn def(&self, t: Tm) -> Option<(DefId, Levels)> {
        self.tagged(t, DEF).map(|[d, ls]| (DefId(d), Levels(ls)))
    }

    #[inline(always)]
    pub fn app(&self, t: Tm) -> Option<(Tm, &[Tm])> {
        self.tagged(t, APP)
            .map(|[f]| (Tm(f), &words_as(self.ops(t.0))[1..]))
    }

    /// The head and all its arguments, over however many nodes; an eliminator at its methods is a head. Of another term: itself, with no argument.
    #[inline]
    pub fn applied(&self, t: Tm) -> (Tm, Cow<'_, [Tm]>) {
        match self.app(t) {
            None => (t, Cow::default()),
            Some((f, args)) if self.app(f).is_none_or(|it| self.tag(it.0) == ELIM) => {
                (f, args.into())
            }
            Some(last) => self.applied_at_length(last),
        }
    }

    #[cold]
    fn applied_at_length<'a>(&'a self, (mut f, last): (Tm, &'a [Tm])) -> (Tm, Cow<'a, [Tm]>) {
        let mut runs = vec![last];
        while let Some((g, before)) = self.app(f).filter(|it| self.tag(it.0) != ELIM) {
            runs.push(before);
            f = g;
        }
        (f, runs.into_iter().rev().flatten().copied().collect())
    }

    /// Of an eliminator at arguments: its sort, how many indices it takes, and the arguments.
    #[inline(always)]
    pub fn cases(&self, t: Tm) -> Option<(u32, usize, &[Tm])> {
        let (e, args) = self.app(t)?;
        self.tagged(e, ELIM)
            .map(|[_, sort, _, _, indices]| (sort, indices as usize, args))
    }

    #[inline(always)]
    pub fn node(&self, t: Tm) -> Node<'_> {
        use Node::*;
        // (no arm can fail, so that a match on a few forms reads those alone)
        let (head, at) = (self.head(t.0), t.0 as usize + HEAD);
        let w = |k: usize| self.words.word(at + k);
        let o = |k: usize| Tm(w(k));
        let from = |k: usize| {
            words_as::<Tm>(
                self.words
                    .get(at + k, ((head >> 10) as usize).wrapping_sub(k)),
            )
        };
        let four = |k: usize| [o(k), o(k + 1), o(k + 2), o(k + 3)];
        match head as u8 & 63 {
            VAR => Var(w(0)),
            DEF => Def(DefId(w(0)), Levels(w(1))),
            LET => Let(o(1), o(2), o(3)),
            THE => The(o(0), o(1)),
            TYPE => Type(Level(w(0))),
            PI => Pi(o(1), o(2)),
            LAM => Lam(Binder::Term, o(3)),
            ILAM => Lam(Binder::Dim, o(3)),
            CLAM => Lam(Binder::Cof, o(3)),
            LAMP => Lam(Binder::Proof(o(3)), o(4)),
            APP => App(o(0), from(1)),
            RECTY => RecTy(Labels(w(0)), from(1)),
            REC => Rec(Labels(w(0)), from(1)),
            PROJ => Proj(o(1), Name(w(0))),
            DATATY => Data(DataId(w(0)), w(1), Levels(w(2))),
            ELIM => Elim(DataId(w(0)), w(1), Levels(w(2)), w(3), w(4)),
            CON => Con(ConId(w(0)), from(1)),
            PATHCON => PathCon(ConId(w(0)), Levels(w(1))),
            RECORDTY => Record(RecId(w(0)), Levels(w(1))),
            NAT => Nat(u64::from(w(0)) | u64::from(w(1)) << 32),
            BIG => Big(self.all_ops(t.0)),
            CHAR => Char(char::from_u32(w(0)).unwrap_or_default()),
            STR => Str(Name(w(0))),
            ITYPE => Interval,
            I0 => Zero,
            I1 => One,
            COFTYPE => CofSort,
            COFEQ => Eq(o(0), o(1)),
            COFAND => And(o(0), o(1)),
            COFOR => Or(o(0), o(1)),
            COFTOP => Top,
            COFBOT => Bot,
            COFSYM => Sym(SymId(w(0))),
            PRFTYPE => PrfSort(o(0)),
            PRF => Star,
            EXT => Ext(w(0), o(2), from(3).as_chunks().0),
            EXTLAM => ExtLam(o(1)),
            EXTAPP => ExtApp(o(0), from(1)),
            SUBTY => Sub(o(0), o(1), o(2)),
            INS => InS(o(0)),
            OUTS => OutS(o(0)),
            SYS => Sys(from(0).as_chunks().0),
            COE => Coe(four(1)),
            FCOE => FCoe(four(1)),
            TCOE => TCoe(four(1), from(5)),
            HCOM => HCom(four(1), from(5).as_chunks().0),
            CAP => Cap(four(1), from(5).as_chunks().0),
            BOX => Box(four(1), from(5).as_chunks().0),
            VTY => V(four(0)),
            VIN => VIn([0, 1, 2, 3, 4, 5].map(o)),
            VPROJ => VProj([0, 1, 2, 3, 4].map(o)),
            MOVED => Moved(o(0), from(1)),
            DELAY => Delay(o(0)),
            LATER => Later(o(0)),
            PRIM => Prim(w(0), from(1)),
            BOTH => Both(o(0), o(1)),
            BLANK => Blank(BlankId(w(0))),
            BIND => Nothing(w(0)),
            _ => unreachable!("no term"),
        }
    }

    fn idle(&self) -> MutexGuard<'_, Vec<Chunk>> {
        self.idle.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A builder. It holds up the table's growth while it lives: keep it for a short run of calls, and never make two.
    pub(crate) fn build<'a>(&'a self, pen: &'a mut Pen) -> Builder<'a> {
        Builder {
            terms: self,
            table: None,
            pen,
        }
    }

    /// Takes the node whose operands have been laid into the chunk.
    #[inline(always)]
    fn write(&self, chunk: &mut Chunk, tag: u8, flags: u8, ops: &[u32]) -> u32 {
        let (first, kids) = (ops.first().copied().unwrap_or(0), plain(tag, ops.len()));
        let (mut own, mut marks, mut mask, mut loose) = (0, 0, 0, 0);
        let mut weight = 1 + (ops.len() / SHORT) as u32;
        for (k, &c) in ops[kids..].iter().enumerate() {
            let ([a, b, low], under) = (self.words.three(c as usize), binds(tag, first, k));
            let high = self.high(c, a, b);
            (own, marks) = (own | a | high >> 31 << 9, marks | b);
            mask |= (u64::from(low) | u64::from(high) << 32).unbounded_shr(under);
            loose = (b << 2 >> 10).saturating_sub(under).max(loose);
            weight += b & 255;
        }
        let own = (own >> 6) as u8 & 15 | flags;
        if own & FUZZY != 0 || matches!(tag, VAR | BLANK | MOVED) {
            return self.write_wide(chunk, tag, flags, ops);
        }
        let dim = u8::from(matches!(tag, ITYPE..=CAP | COFSYM | PRIM)) * DIM;
        let marks = marks & HAS_BLANK | (u32::from(own & HOLE != 0) * HAS_BLANK);
        let head = [
            0,
            u32::from(tag) | u32::from(own & !HOLE | dim) << 6 | (ops.len() as u32) << 10,
            marks | loose << 8 | weight.min(255),
            mask as u32,
        ];
        let at = self.words.take(chunk, head, ops.len()) + 1;
        if loose > 32 {
            self.words.take(chunk, [(mask >> 32) as u32], 0);
        }
        at
    }

    /// The same of any node: also of one with variables from 63 on, or with blanks that share variables.
    fn write_wide(&self, chunk: &mut Chunk, tag: u8, flags: u8, ops: &[u32]) -> u32 {
        let (mut flags, mut mask, mut loose, mut weight) = (flags, 0, 0, 1u8);
        let first = ops.first().copied().unwrap_or(0);
        if tag == VAR && first >= (1 << 22) - 1 {
            limit(Limit::Rows)
        }
        let tidy = |far: &mut Vec<u32>| {
            far.sort_unstable();
            far.dedup();
            if far.len() <= MAX_FAR {
                return 0;
            }
            far.clear();
            FUZZY
        };
        let mut far = Vec::new();
        if tag == VAR {
            (mask, loose) = (1 << first.min(63), first + 1);
            far.extend((first >= 63).then_some(first));
        }
        if matches!(tag, ITYPE..=CAP | COFSYM | PRIM) && tag != BIND {
            flags |= DIM;
        }
        let mut hole = flags & HOLE != 0 || tag == BLANK || tag == MOVED && self.hole(Tm(first));
        flags &= !HOLE;
        // the least index that a blank shares, and the depth of this place
        let mut root = (tag == BLANK && ops[1] > 0).then(|| (ops[2], ops[1] + ops[2]));
        for (k, &c) in ops[plain(tag, ops.len())..].iter().enumerate() {
            let (c, under) = (Tm(c), binds(tag, first, k));
            let (mut m, mut known, mut own) = (self.mask(c), None, self.flags(c));
            let l = self.loose(c).saturating_sub(under);
            hole |= self.hole(c);
            if self.rooted(c) {
                let reach;
                (reach, m, known) = self.written(c);
                let (least, depth) = root.unwrap_or((u32::MAX, l));
                assert!(
                    depth == l && self.loose(c) >= under.max(1),
                    "a blank out of its depth"
                );
                root = Some((least.min(reach.saturating_sub(under)), l));
                own &= if known.is_some() { !FUZZY } else { !0 };
            } else if m >= DEEP {
                known = self.far(c);
            }
            flags |= own;
            (weight, loose) = (weight.saturating_add(self.weight(c)), loose.max(l));
            if m < DEEP {
                mask |= m.checked_shr(under).unwrap_or(0);
            } else if let Some(known) = known {
                mask |= (m - DEEP).checked_shr(under).unwrap_or(0);
                for x in known.iter().filter_map(|x| x.checked_sub(under)) {
                    mask |= 1 << x.min(63);
                    far.extend((x >= 63 && flags & FUZZY == 0).then_some(x));
                }
                // (variables in a row are told apart at sight)
                if far.len() > MAX_FAR && flags & FUZZY == 0 {
                    let apart = far.is_sorted_by(|a, b| a > b) || far.is_sorted_by(|a, b| a < b);
                    flags |= if apart { FUZZY } else { tidy(&mut far) };
                }
            } else if l > 0 {
                // of the variables from 63 on it is known only that they lie below the bound
                let unknown = 63u32.saturating_sub(under)..l.min(63);
                let ones = |n: u32| (1u64 << n) - 1;
                mask |= (m - DEEP).checked_shr(under).unwrap_or(0) | if l > 63 { DEEP } else { 0 };
                mask |= ones(unknown.end.max(unknown.start)) - ones(unknown.start);
            }
        }
        if mask == 0 {
            flags &= !FUZZY;
        } else if mask >= DEEP && flags & FUZZY == 0 {
            flags |= tidy(&mut far);
        }
        // what lies behind the operands
        let (mut behind, mut words) = ([far.len() as u32, 0, 0, 0], 0);
        if flags & FUZZY != 0 {
            far.clear();
        } else if mask >= DEEP {
            words = 1;
        }
        if let Some((reach, depth)) = root {
            assert!(loose <= depth, "a blank out of its depth");
            let count = if flags & FUZZY == 0 {
                behind[0]
            } else {
                u32::MAX
            };
            let reach = reach.min(depth);
            (behind, words) = ([reach, mask as u32, (mask >> 32) as u32, count], 4);
            let ones = |n: u32| (1u64 << n.min(63)) - 1;
            mask |= (ones(depth) - ones(reach)) | if depth > 63 { DEEP } else { 0 };
            (loose, flags) = (depth, flags | FUZZY);
        }
        let head = u32::from(tag) | u32::from(flags) << 6 | (ops.len() as u32) << 10;
        let marks = (u32::from(hole) * HAS_BLANK) | (u32::from(root.is_some()) * ROOTED);
        let head = [0, head, marks | loose << 8 | u32::from(weight), mask as u32];
        assert!(loose > 32 || mask >> 32 == 0);
        let at = self.words.take(chunk, head, ops.len()) + 1;
        if loose > 32 {
            self.words.take(chunk, [(mask >> 32) as u32], 0);
        }
        let behind = self.words.lay(chunk, 0, &behind[..words], &far).len();
        self.words.take(chunk, [], behind);
        at
    }

    /// Reserves a batch of places in the table, which grows first if it must.
    fn reserve(&self, door: usize) {
        let taken = self.taken.0.fetch_add(BATCH, Relaxed) + BATCH;
        if taken * 4 <= self.table[door].0.read().expect("the table").len() * 3 {
            return;
        }
        let mut doors = self
            .table
            .each_ref()
            .map(|door| door.0.write().expect("the table"));
        if taken * 4 > doors[0].len() * 3 {
            let Some(wider) = zeroed::<AtomicU64>(taken * 2).map(Arc::new) else {
                drop(doors);
                limit(Limit::Memory)
            };
            for t in doors[0].iter().map(|t| t.load(Relaxed)).filter(|&t| t != 0) {
                let mut at = row((t >> 32) as u32, &wider);
                while wider[at].load(Relaxed) != 0 {
                    at = (at + 1) % wider.len();
                }
                wider[at].store(t, Relaxed);
            }
            doors.iter_mut().for_each(|door| **door = wider.clone());
        }
    }
}

/// What a thread keeps between its builders.
#[derive(Default)]
pub struct Pen {
    /// for what lasts, for what is low, and for the nodes of a draft
    chunks: [Chunk; 3],
    draft: Draft,
    reserved: usize,
    door: Option<usize>,
    ops: Vec<u32>,
    seen: Vec<([u32; 3], u32)>,
    /// lasting nodes of three operands at most that it has met: those, tag, flags and length, and the id
    near: Vec<[u32; 5]>,
    /// of the others, rows of the table of all, by their hashes
    met: Vec<u64>,
    /// how many nodes of its own it has been asked for
    asked: u64,
    /// and in the whole task
    asked_in_all: u64,
    /// the words of wide nodes, and of those that were counted before
    held: usize,
    /// its first room is so many times half the usual
    pub(crate) smaller: u32,
}

const NEAR: usize = 1 << 12;
/// So many operands are priced as one more node.
const WIDE: usize = 32;
/// Words of a draft's first chunk, and of those that stay in memory.
const FIRST: [usize; 2] = [1 << 20, 1 << 18];

/// A task's own nodes, which no other pen finds, and whose room the next task uses: what has children, literals, blanks.
#[derive(Default)]
struct Draft {
    open: bool,
    /// as the table of all, in the rows up to `last`, which is one less than a power of two; the others are zero
    table: Vec<u64>,
    last: usize,
    rows: Vec<u64>,
    /// where its first chunk begins, and how long it is
    first: (u32, u32),
    /// the chunks that it has written in and left
    filled: Vec<Chunk>,
    spare: Vec<Chunk>,
}

impl Draft {
    const LEAST: usize = 1 << 9;

    fn put(&mut self, it: u64) {
        self.rows.push(it);
        let mut from = self.rows.len() - 1;
        if 2 * from > self.last {
            crate::machine::lengthen(&mut self.table, 4 * self.last + 4, 0);
            self.table[..=self.last].fill(0);
            (from, self.last) = (0, 4 * self.last + 3);
        }
        for &it in &self.rows[from..] {
            let mut at = (it >> 32) as usize;
            while self.table[at & self.last] != 0 {
                at = at.wrapping_add(1);
            }
            self.table[at & self.last] = it;
        }
    }
}

impl Pen {
    #[inline(always)]
    fn asks(&mut self, operands: usize) {
        self.asked += 1;
        if operands >= WIDE {
            self.asked += (operands / WIDE) as u64;
            self.held += operands / 2;
        }
    }

    /// Of the task's own nodes since it was last asked.
    #[inline(always)]
    pub(crate) fn price(&mut self) -> u64 {
        self.asked_in_all += self.asked;
        // (past a million they lie out of the caches, and are memory too)
        let each = if self.asked_in_all < 1 << 20 { 3 } else { 16 };
        each * std::mem::take(&mut self.asked)
    }

    pub(crate) fn asked_so_far(&self) -> (u64, u64, usize) {
        (self.asked, self.asked_in_all, self.held)
    }

    pub(crate) fn asked_no_more(&mut self, than: (u64, u64, usize)) {
        (self.asked, self.asked_in_all, self.held) = than;
    }

    /// What follows is priced as a task of its own.
    pub(crate) fn count_anew(&mut self) {
        (self.held, self.asked_in_all) = (self.held + 5 * self.asked_in_all as usize, 0);
    }

    /// For a task: its nodes go when the next begins, and their ids will name others; its levels and lists last.
    pub(crate) fn begin_own(&mut self, terms: &Terms) {
        (self.asked, self.asked_in_all, self.held) = (0, 0, 0);
        let (draft, words, own) = (&mut self.draft, &terms.words, &mut self.chunks[2]);
        if !std::mem::replace(&mut draft.open, true) {
            let need = (FIRST[0] >> self.smaller).min(words.most() >> 11);
            let mut idle = terms.idle();
            let fits = idle.iter().position(|it| it.room() == need);
            let first = fits.map(|k| idle.swap_remove(k));
            *own = first
                .or_else(|| words.chunk(false, need))
                .unwrap_or_default();
            draft.first = (own.places().start as u32, own.places().len() as u32);
        }
        if let Some(first) = draft.filled.first_mut() {
            std::mem::swap(first, own);
        }
        words.take_back(own, FIRST[1] >> self.smaller);
        for mut chunk in draft.filled.drain(..) {
            words.take_back(&mut chunk, 0);
            draft.spare.push(chunk);
        }
        match draft.last {
            1.. if draft.rows.is_empty() => {}
            1..0x1_0000 => draft.table[..=draft.last].fill(0),
            _ => draft.table = vec![0; Draft::LEAST],
        }
        draft.last = Draft::LEAST - 1;
        draft.rows.clear();
        draft.rows.shrink_to(1 << 14);
        self.ops.shrink_to(1 << 10);
    }

    /// When it is not used again.
    pub(crate) fn give_back(&mut self, terms: &Terms) {
        let own = std::mem::take(&mut self.chunks[2]);
        let all = (self.draft.filled.drain(..)).chain(self.draft.spare.drain(..));
        let mut idle = terms.idle();
        for mut chunk in all.chain([own]) {
            terms.words.take_back(&mut chunk, 0);
            idle.extend((chunk.room() > 0).then_some(chunk));
        }
    }

    /// About the words of eight bytes that its own nodes may take. It goes by what was asked for, not by what was there already.
    pub(crate) fn words(&self) -> usize {
        self.held + 5 * self.asked_in_all as usize
    }

    pub(crate) fn holds_much(&self) -> bool {
        self.draft.last >= 0x1_0000
            || self.chunks[2].taken() > FIRST[1]
            || !self.draft.filled.is_empty()
    }

    /// Chunk `k`, with room for so many words.
    #[cold]
    fn new_chunk(&mut self, terms: &Terms, k: usize, need: usize) {
        if need >= LONGEST {
            limit(Limit::Rows)
        }
        let spare = (self.draft.spare).pop_if(|it| k == 2 && it.room() >= need);
        let idle = || (terms.idle()).pop_if(|it| k == 2 && it.room() >= need);
        let new = (spare.or_else(idle)).or_else(|| terms.words.chunk(k == 1, need));
        let new = new.unwrap_or_else(|| limit(Limit::Memory));
        if k != 2 {
            terms.lasting.fetch_add(new.room(), Relaxed);
        }
        let full = std::mem::replace(&mut self.chunks[k], new);
        self.draft.filled.extend((k == 2).then_some(full));
    }
}

pub struct Builder<'a> {
    pub terms: &'a Terms,
    table: Option<RwLockReadGuard<'a, Arc<Table<AtomicU64>>>>,
    pen: &'a mut Pen,
}

impl Builder<'_> {
    /// The id of the node with this tag and these operands; `flags` are its own, beside its children's.
    fn intern(&mut self, tag: u8, flags: u8, front: &[u32], rest: &[u32]) -> u32 {
        let (terms, len) = (self.terms, front.len() + rest.len());
        if len >= SHORT && !matches!(tag, BIG | BYTES) {
            limit(Limit::Rows)
        }
        if plain(tag, len) < len {
            return self.above(tag, flags, front, rest);
        }
        let list = matches!(tag, LIST | MAX);
        let drafted = self.pen.draft.open
            && !list
            && (matches!(tag, NAT..=MOVED | BLANK) || flags & HOLE != 0);
        let k = if drafted { 2 } else { usize::from(list) };
        if drafted {
            self.pen.asks(len);
        }
        if len <= 3 && !drafted {
            let word = |k: usize| {
                *front
                    .get(k)
                    .or(rest.get(k.wrapping_sub(front.len())))
                    .unwrap_or(&0)
            };
            return self.leaf(k, tag, flags, [word(0), word(1), word(2)], len);
        }
        if self.pen.chunks[k].room() < 6 + HEAD + len {
            if matches!(tag, BYTES | BIG)
                && !drafted
                && rest.is_empty()
                && let Some(t) = self.known(tag, front)
            {
                return t;
            }
            self.pen.new_chunk(terms, k, 6 + HEAD + len);
        }
        let ops = terms.words.lay(&self.pen.chunks[k], 1 + HEAD, front, rest);
        self.hashed(k, tag, flags, ops, 0)
    }

    /// The node, if it lasts already: a long literal that comes again takes no new room.
    #[cold]
    fn known(&mut self, tag: u8, ops: &[u32]) -> Option<u32> {
        self.hold();
        let (terms, table) = (self.terms, self.table.as_ref().expect("held"));
        let hash = ops.iter().fold(tag.into(), |h, &w| step(h, w));
        let rows = (row(hash, table)..table.len()).chain(0..);
        let rows = rows
            .map(|at| table[at].load(Acquire))
            .take_while(|&it| it != 0);
        (rows
            .filter(|it| (it >> 32) as u32 == hash)
            .map(|it| it as u32))
        .find(|&t| ops.len() < LONGEST && terms.is(t, tag, ops))
    }

    /// The same of a node with children.
    #[inline(always)]
    fn above(&mut self, tag: u8, flags: u8, front: &[u32], rest: &[u32]) -> u32 {
        let (terms, len, drafted) = (self.terms, front.len() + rest.len(), self.pen.draft.open);
        self.pen.asks(len);
        let (kids, k, need) = (
            plain(tag, len),
            2 * usize::from(drafted),
            6 + HEAD + len + MAX_FAR,
        );
        if self.pen.chunks[k].room() < need {
            self.pen.new_chunk(terms, k, need);
        }
        let ops = terms.words.lay(&self.pen.chunks[k], 1 + HEAD, front, rest);
        let (first, room) = self.pen.draft.first;
        let young = |&c: &u32| {
            if !drafted || c.wrapping_sub(first) < room {
                c
            } else {
                0
            }
        };
        let t = match ops[kids..].iter().map(young).max().unwrap_or(0) {
            0 => self.hashed(k, tag, flags, ops, 0),
            youngest => {
                let cell = terms.words.cell(youngest as usize - 1);
                let (mut first, mut made) = (cell.load(Acquire), 0);
                if first == 0 {
                    made = terms.write(&mut self.pen.chunks[k], tag, flags, ops);
                    first = match drafted {
                        true => made,
                        false => (cell.compare_exchange(0, made, AcqRel, Acquire))
                            .map_or_else(|other| other, |_| made),
                    };
                    if drafted {
                        cell.store(made, Relaxed);
                    }
                }
                match first == made || terms.is(first, tag, ops) {
                    true => first,
                    false => self.hashed(k, tag, flags, ops, made),
                }
            }
        };
        // (a closed term whose blanks share its own variables begins an environment of its own)
        if terms.rooted(Tm(t)) && terms.loose(Tm(t)) == 0 {
            return self.mk(Node::Moved(Tm(t), &[])).0;
        }
        t
    }

    /// A small node with no child, which lasts.
    #[inline(always)]
    fn leaf(&mut self, k: usize, tag: u8, flags: u8, [a, b, c]: [u32; 3], len: usize) -> u32 {
        let head = u32::from(tag) | u32::from(flags) << 8 | (len as u32) << 16;
        let (key, at) = (
            [a, b, c, head],
            step(step(a ^ head << 12, b), c) as usize % NEAR,
        );
        match self.pen.near.get(at) {
            Some(row) if row[..4] == key => row[4],
            _ => {
                self.pen.near.resize(NEAR, [0; 5]);
                self.pen.met.resize(NEAR, 0);
                let t = self.lasting(k, tag, flags, &key[..len]);
                self.pen.near[at] = [a, b, c, head, t];
                t
            }
        }
    }

    #[inline(never)]
    fn lasting(&mut self, k: usize, tag: u8, flags: u8, ops: &[u32]) -> u32 {
        if self.pen.chunks[k].room() < 16 {
            self.pen.new_chunk(self.terms, k, 16);
        }
        let ops = (self.terms.words).lay(&self.pen.chunks[k], 1 + HEAD, ops, &[]);
        self.hashed(k, tag, flags, ops, 0)
    }

    /// Takes hold of the table, with room for a new node.
    fn hold(&mut self) {
        let terms = self.terms;
        let door = *(self.pen.door).get_or_insert_with(|| terms.pens.fetch_add(1, Relaxed) % DOORS);
        self.table = None;
        if self.pen.reserved == 0 {
            terms.reserve(door);
            self.pen.reserved = BATCH;
        }
        self.table = Some(terms.table[door].0.read().expect("the table"));
    }

    /// What `make` gives, which is a function of the key.
    #[inline]
    pub(crate) fn again(&mut self, key: [u32; 3], make: impl FnOnce(&mut Self) -> u32) -> u32 {
        self.pen.seen.resize(1024, ([0; 3], 0));
        let row = step(step(key[0], key[1]), key[2]) as usize % 1024;
        if self.pen.seen[row].0 != key {
            self.pen.seen[row] = (key, make(self));
        }
        self.pen.seen[row].1
    }

    /// By the tables. `made`: the node, if it has been written.
    #[inline(never)]
    fn hashed(&mut self, k: usize, tag: u8, flags: u8, ops: &[u32], made: u32) -> u32 {
        let terms = self.terms;
        let hash = ops.iter().fold(tag.into(), |h, &w| step(h, w));
        // (levels with blanks are no other list)
        let apart = tag == LIST && flags & HOLE != 0;
        let hash = if apart { !hash } else { hash };
        let is = |it: u64| (it >> 32) as u32 == hash && terms.is(it as u32, tag, ops);
        if k == 2 {
            let draft = &self.pen.draft;
            let mut at = hash as usize;
            while let it @ 1.. = draft.table[at & draft.last] {
                if is(it) {
                    return it as u32;
                }
                at = at.wrapping_add(1);
            }
            let t = terms.write(&mut self.pen.chunks[k], tag, flags, ops);
            self.pen.draft.put(u64::from(hash) << 32 | u64::from(t));
            return t;
        }
        let near = if ops.len() > 3 {
            hash as usize % NEAR
        } else {
            NEAR
        };
        if let Some(&it) = self.pen.met.get(near).filter(|&&it| it != 0 && is(it)) {
            return it as u32;
        }
        let t = self.publish(hash, is, |pen| match made {
            0 => terms.write(&mut pen.chunks[k], tag, flags, ops),
            made => made,
        });
        if let Some(row) = self.pen.met.get_mut(near) {
            *row = u64::from(hash) << 32 | u64::from(t);
        }
        t
    }

    /// The node that `is` accepts; if the table has none, the one that `make` gives is put into it.
    #[inline]
    fn publish(
        &mut self,
        hash: u32,
        is: impl Fn(u64) -> bool,
        make: impl FnOnce(&mut Pen) -> u32,
    ) -> u32 {
        if self.pen.reserved == 0 || self.table.is_none() {
            self.hold();
        }
        let table = self.table.as_ref().expect("held");
        let (mut at, mut make, mut made) = (row(hash, table), Some(make), 0);
        loop {
            let mut it = table[at].load(Acquire);
            if it == 0 {
                if let Some(make) = make.take() {
                    made = u64::from(hash) << 32 | u64::from(make(self.pen));
                }
                match table[at].compare_exchange(0, made, AcqRel, Acquire) {
                    Ok(_) => {
                        self.pen.reserved -= 1;
                        return made as u32;
                    }
                    Err(other) => it = other,
                }
            }
            if is(it) {
                return it as u32;
            }
            at = if at + 1 < table.len() { at + 1 } else { 0 };
        }
    }

    pub fn name(&mut self, bytes: &[u8]) -> Name {
        let word = |bytes: &[u8]| bytes.iter().rev().fold(0, |w, &b| w << 8 | u32::from(b));
        match (bytes.len() as u32, bytes.split_at(bytes.len().min(4))) {
            (n @ ..4, (a, _)) => return Name(self.leaf(0, BYTES, 0, [n, word(a), 0], 2)),
            (n @ ..8, (a, b)) => return Name(self.leaf(0, BYTES, 0, [n, word(a), word(b)], 3)),
            _ => {}
        }
        let mut ops = std::mem::take(&mut self.pen.ops);
        ops.clear();
        ops.extend(spelled(bytes));
        let name = self.intern(BYTES, 0, &ops, &[]);
        self.pen.ops = ops;
        Name(name)
    }

    pub fn list(&mut self, words: &[u32]) -> List {
        List(if words.is_empty() {
            0
        } else {
            self.intern(LIST, 0, words, &[])
        })
    }

    pub fn labels(&mut self, names: &[Name]) -> Labels {
        Labels(self.list(as_words(names)).0)
    }

    /// `0`, `1`, …
    pub fn positions(&mut self, n: usize) -> Labels {
        Labels(self.again([9, n as u32, 0], |b| {
            let names = Vec::from_iter((0..n).map(|k| b.position(k)));
            b.labels(&names).0
        }))
    }

    pub fn position(&mut self, k: usize) -> Name {
        match k {
            ..10 => self.name(&[b'0' + k as u8]),
            _ => self.name(k.to_string().as_bytes()),
        }
    }

    pub fn levels(&mut self, levels: &[Level]) -> Levels {
        match self.open(levels) & HOLE {
            0 => Levels(self.list(as_words(levels)).0),
            _ => Levels(self.intern(LIST, HOLE, as_words(levels), &[])),
        }
    }

    pub(crate) fn level_node(&mut self, n: [u32; 2], rows: &[u32]) -> Level {
        Level(self.intern(MAX, 0, &n, rows))
    }

    fn open(&self, levels: &[Level]) -> u8 {
        match levels.iter().map(|&l| self.terms.level_scope(l)).max() {
            None | Some(0) => 0,
            Some(..=FIRST_BLANK) => LEVEL,
            _ => LEVEL | HOLE,
        }
    }

    /// At the first `prefix` variables of the context, which has `skip` more here, and then at these terms.
    pub(crate) fn blank(&mut self, id: BlankId, prefix: u32, skip: u32, at: &[Tm]) -> Tm {
        let skip = if prefix == 0 { 0 } else { skip };
        Tm(self.intern(BLANK, LEVEL | SYM, &[id.0, prefix, skip], as_words(at)))
    }

    pub fn pi(&mut self, x: Name, a: Tm, b: Tm) -> Tm {
        Tm(self.above(PI, 0, &[x.0, a.0, b.0], &[]))
    }

    pub fn let_in(&mut self, x: Name, a: Tm, t: Tm, u: Tm) -> Tm {
        Tm(self.intern(LET, 0, &[x.0, a.0, t.0, u.0], &[]))
    }

    pub fn lam(&mut self, x: Name, binder: Binder, body: Tm) -> Tm {
        let (n, inner) = self.terms.lams(body);
        let (tag, kids): (_, &[Tm]) = match binder {
            Binder::Term => return Tm(self.above(LAM, 0, &[n + 1, inner.0, x.0, body.0], &[])),
            Binder::Dim => (ILAM, &[body]),
            Binder::Cof => (CLAM, &[body]),
            Binder::Proof(c) => (LAMP, &[c, body]),
        };
        Tm(self.intern(tag, 0, &[n + 1, inner.0, x.0], as_words(kids)))
    }

    #[inline]
    pub fn var(&mut self, ix: u32) -> Tm {
        match self.terms.vars.get(ix as usize) {
            Some(&known) if known != Tm(0) => known,
            _ => Tm(self.intern(VAR, 0, &[ix], &[])),
        }
    }

    /// `f` applied to `args`; `f` itself if there is none.
    pub fn app(&mut self, mut f: Tm, args: &[Tm]) -> Tm {
        let terms = self.terms;
        let room = |f| match terms.node(f) {
            Node::Elim(.., shared, _) => shared as usize,
            _ => MAX_ARGS,
        };
        if !matches!(terms.tag(f), APP | ELIM) && (1..=MAX_ARGS).contains(&args.len()) {
            return Tm(self.above(APP, 0, &[f.0], as_words(args)));
        }
        let (all, mut args) = (&mut Vec::new(), args);
        if let Node::App(g, before) = terms.node(f)
            && before.len() < room(g)
            && !args.is_empty()
        {
            *all = [before, args].concat();
            (f, args) = (g, all);
        }
        while !args.is_empty() {
            let (now, later) = args.split_at(args.len().min(room(f)));
            (f, args) = (Tm(self.intern(APP, 0, &[f.0], as_words(now))), later);
        }
        f
    }

    /// Π over `doms`, the outermost first.
    pub fn pis(&mut self, doms: &[Tm], cod: Tm) -> Tm {
        doms.iter().rev().fold(cod, |b, &a| self.mk(Node::Pi(a, b)))
    }

    pub fn lams(&mut self, n: u32, body: Tm) -> Tm {
        (0..n).fold(body, |b, _| self.mk(Node::Lam(Binder::Term, b)))
    }

    /// The former of `t`, a text of a frame that has children, over other children.
    pub fn remake(&mut self, t: Tm, kids: &[Tm]) -> Tm {
        let (tag, ops) = (self.terms.head(t.0) as u8 & 63, self.terms.ops(t.0));
        match self.terms.node(t) {
            Node::App(..) => self.app(kids[0], &kids[1..]),
            Node::Pi(..) => self.pi(Name(ops[0]), kids[0], kids[1]),
            _ if plain(tag, ops.len()) == ops.len() => t,
            Node::Lam(Binder::Proof(_), _) => {
                self.lam(Name(ops[2]), Binder::Proof(kids[0]), kids[1])
            }
            Node::Lam(binder, _) => self.lam(Name(ops[2]), binder, kids[0]),
            Node::Moved(inner, _) => self.mk(Node::Moved(inner, kids)),
            Node::Blank(id) => self.blank(id, ops[1], ops[2], kids),
            _ => Tm(self.intern(tag, 0, &ops[..plain(tag, ops.len())], as_words(kids))),
        }
    }

    /// A node whose operands are children, but for the names of its dimensions.
    pub(crate) fn former(&mut self, tag: u8, names: &[Name], kids: &[Tm]) -> Tm {
        let names = [self.dimensions(names).0];
        Tm(self.intern(tag, 0, &names[..plain(tag, 1)], as_words(kids)))
    }

    fn dimensions(&mut self, names: &[Name]) -> Labels {
        match names.iter().all(|&x| x == Name(0)) {
            true => Labels(0),
            false => self.labels(names),
        }
    }

    /// A form of the cube with names for its dimensions: see [`Terms::dimensions`].
    pub fn named(&mut self, node: Node<'_>, names: &[Name]) -> Tm {
        let t = self.mk(node);
        let t = match self.terms.node(t) {
            Node::Moved(inner, []) => inner,
            _ => t,
        };
        match node {
            Node::Ext(n, ..) => {
                let front = [n, self.dimensions(names).0];
                Tm(self.intern(EXT, 0, &front, as_words(self.terms.children(t))))
            }
            _ => self.former(self.terms.tag(t), names, self.terms.children(t)),
        }
    }

    pub fn mk(&mut self, n: Node<'_>) -> Tm {
        self.mk_flagged(n, 0)
    }

    /// A reference takes the [`SYM`] flag whatever it names, since nobody may have read that; `flags`: of a definition's.
    pub fn mk_flagged(&mut self, n: Node<'_>, flags: u8) -> Tm {
        use Node::*;
        let w = as_words::<Tm>;
        let unnamed = |[a, b, c, d]: [Tm; 4]| [0, a.0, b.0, c.0, d.0];
        let mut go = |tag, front: &[u32], rest: &[u32]| Tm(self.intern(tag, 0, front, rest));
        match n {
            Var(ix) => self.var(ix),
            Let(a, t, u) => go(LET, &[0, a.0, t.0, u.0], &[]),
            The(a, t) => go(THE, w(&[a, t]), &[]),
            Both(a, b) => go(BOTH, w(&[a, b]), &[]),
            Pi(a, b) => self.pi(Name(0), a, b),
            RecTy(l, ts) => go(RECTY, &[l.0], w(ts)),
            Rec(l, ts) => go(REC, &[l.0], w(ts)),
            Proj(t, l) => go(PROJ, &[l.0, t.0], &[]),
            Con(c, ts) => go(CON, &[c.0], w(ts)),
            Nat(n) => go(NAT, &[n as u32, (n >> 32) as u32], &[]),
            Big(digits) => go(BIG, digits, &[]),
            Char(c) => go(CHAR, &[c.into()], &[]),
            Str(s) => go(STR, &[s.0], &[]),
            Interval => go(ITYPE, &[], &[]),
            Zero => go(I0, &[], &[]),
            One => go(I1, &[], &[]),
            CofSort => go(COFTYPE, &[], &[]),
            Eq(a, b) => go(COFEQ, w(&[a, b]), &[]),
            And(a, b) => go(COFAND, w(&[a, b]), &[]),
            Or(a, b) => go(COFOR, w(&[a, b]), &[]),
            Top => go(COFTOP, &[], &[]),
            Bot => go(COFBOT, &[], &[]),
            Sym(p) => Tm(self.intern(COFSYM, SYM, &[p.0], &[])),
            PrfSort(a) => go(PRFTYPE, &[a.0], &[]),
            Star => go(PRF, &[], &[]),
            Ext(n, a, faces) => go(EXT, &[n, 0, a.0], w(faces.as_flattened())),
            ExtLam(t) => go(EXTLAM, &[0, t.0], &[]),
            ExtApp(t, rs) => go(EXTAPP, &[t.0], w(rs)),
            Sub(a, c, u) => go(SUBTY, w(&[a, c, u]), &[]),
            InS(t) => go(INS, &[t.0], &[]),
            OutS(t) => go(OUTS, &[t.0], &[]),
            Sys(faces) => go(SYS, w(faces.as_flattened()), &[]),
            Coe(o) => go(COE, &[0], w(&o)),
            FCoe(o) => go(FCOE, &[0], w(&o)),
            TCoe(o, ix) => go(TCOE, &unnamed(o), w(ix)),
            HCom(o, ts) => go(HCOM, &unnamed(o), w(ts.as_flattened())),
            Cap(o, ts) => go(CAP, &unnamed(o), w(ts.as_flattened())),
            Box(o, ts) => go(BOX, &unnamed(o), w(ts.as_flattened())),
            V(o) => go(VTY, w(&o), &[]),
            VIn(o) => go(VIN, w(&o), &[]),
            VProj(o) => go(VPROJ, w(&o), &[]),
            Delay(t) => go(DELAY, &[t.0], &[]),
            Later(t) => go(LATER, &[t.0], &[]),
            Prim(op, ts) => go(PRIM, &[op], w(ts)),
            App(f, args) => self.app(f, args),
            Moved(t, at) => Tm(self.intern(MOVED, self.terms.flags(t) & !FUZZY, &[t.0], w(at))),
            Lam(binder, body) => self.lam(Name(0), binder, body),
            Nothing(levels) => go(BIND, &[levels], &[]),
            Blank(_) => unreachable!("a blank's node is made at its place"),
            Type(l) => Tm(self.intern(TYPE, self.open(&[l]), &[l.0], &[])),
            Def(_, l) | Record(_, l) | PathCon(_, l) | Data(_, _, l) | Elim(_, _, l, ..) => {
                let of_a_declaration = if let Def(..) = n { 0 } else { SYM };
                let flags = flags | of_a_declaration | self.terms.open(l);
                Tm(match n {
                    Def(d, _) if flags & HOLE == 0 => self.leaf(0, DEF, flags, [d.0, l.0, 0], 2),
                    Def(d, _) => self.intern(DEF, flags, &[d.0, l.0], &[]),
                    Record(r, _) => self.intern(RECORDTY, flags, &[r.0, l.0], &[]),
                    PathCon(c, _) => self.intern(PATHCON, flags, &[c.0, l.0], &[]),
                    Data(d, s, _) => self.intern(DATATY, flags, &[d.0, s, l.0], &[]),
                    Elim(d, s, _, n, k) => self.intern(ELIM, flags, &[d.0, s, l.0, n, k], &[]),
                    _ => unreachable!(),
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_text_that_comes_again_takes_no_room() {
        let (terms, text) = (Terms::new(1 << 22), vec![b'a'; 1 << 20]);
        let name = || terms.build(&mut Pen::default()).name(&text);
        let first = name();
        assert!((0..64).all(|_| name() == first));
    }
}
