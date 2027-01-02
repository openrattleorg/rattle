// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Reads: the facts about items on which a task rests, for the cache. Outside `globals` an item is seen through the getters
//! below, through the rows of shape.rs and through need.rs, and each of them notes what it shows. Left unnoted are:
//! - `def_id`, `outer_id`, `con_place`, `greatest`: ids, and where they lie; no fact about an item.
//! - that a definition has a body or is to get one (`is_an_axiom`, which notes the interface): a call stays folded whether a
//!   body is there or not. To be told that there is none is a read of the body.
//! - `reference`: the node is built, not looked into; whoever is given the term reads what it names.
//! - `DefRow::op`, `literal_sort`, `first_con`: bindings are fixed before what uses them is read, and what is kept goes when they move.
//!   (A literal in a text that is read, and an operation that answers, are noted.)
//! - `includes`, `symbol_holds`: a set that holds was made by `held_of`, which read the bounds below it.
//! - loading, and what is derived from a declaration: functions of the item's own text.
//!
//! What shape.rs and kept.rs keep from task to task is noted again by each task that uses it.
//!
//! ```
//! fn noted(m: &mut antt_values::Machine<'_>, d: antt_values::DefId) -> u32 {
//!     m.levels_of(d)
//! }
//! ```
//! ```compile_fail,E0624
//! fn raw(m: &mut antt_values::Machine<'_>, d: antt_values::DefId) {
//!     let _ = m.def(d);
//! }
//! ```
//! ```compile_fail,E0624
//! fn row(m: &mut antt_values::Machine<'_>, d: antt_values::DefId) {
//!     let _ = m.def_row(d);
//! }
//! ```
//! ```compile_fail,E0616
//! fn all(m: &antt_values::Machine<'_>) {
//!     let _ = m.g;
//! }
//! ```

use super::{Body, ConId, ConRef, Data, DataId, Decl, DefId, Extension, Globals, ItemId, RecId};
use super::{Record, SymId};
use crate::held::Held;
use crate::machine::Machine;
use crate::term::{Levels, Node, Tm};
use std::cell::RefCell;

/// The first four have the numbers of the wire.
#[derive(Clone, Copy)]
pub enum Read {
    Interface,
    /// unfolded, or found wanting; of a sealed constant: opened
    Body,
    Native,
    Rank,
    /// a definition's type was looked at
    Type,
    /// a symbol was assumed; on the wire, its body was read
    Bound,
    /// the text of a body was taken
    Text,
}

/// On a mention of a data declaration: by a literal, a constructor or an eliminator, whose type has constructors.
pub const LITERAL: u32 = 1 << 31;
/// By an eliminator, whose node has taken its counts of arguments from the declaration.
pub const ELIMINATED: u32 = LITERAL | 1 << 30;

const fn bit(kind: Read) -> u32 {
    1 << kind as u32
}

struct Marks {
    /// an item's id plus one, and what was read of it; a power of two, at most half of them taken
    rows: Vec<[u32; 2]>,
    taken: usize,
    /// what has been noted and not handed on
    fresh: Vec<(u32, u32)>,
}

impl Default for Marks {
    fn default() -> Marks {
        let (rows, taken, fresh) = (vec![[0; 2]; 256], 0, Vec::new());
        Marks { rows, taken, fresh }
    }
}

impl Marks {
    fn reset(&mut self) {
        self.fresh.clear();
        self.fresh.shrink_to(1 << 12);
        if self.taken > 0 {
            self.rows.clear();
            self.rows.shrink_to(1 << 12);
            self.rows.resize(256, [0; 2]);
            self.taken = 0;
        }
    }

    /// The item's row, or the free row where it belongs.
    #[inline]
    fn row(&self, id: u32) -> usize {
        let last = self.rows.len() - 1;
        let mut at = (id.wrapping_mul(0x9E37_79B9) >> (last as u32).leading_zeros()) as usize;
        while self.rows[at][0] != id + 1 && self.rows[at][0] != 0 {
            at = (at + 1) & last;
        }
        at
    }

    /// Gives the bits that are new.
    #[inline]
    fn mark(&mut self, id: u32, bits: u32) -> u32 {
        let at = self.row(id);
        let [was, read] = self.rows[at];
        self.rows[at] = [id + 1, read | bits];
        if was == 0 {
            self.taken += 1;
            if 2 * self.taken > self.rows.len() {
                self.grow();
            }
        }
        bits & !read
    }

    #[cold]
    fn grow(&mut self) {
        let wider = vec![[0; 2]; 4 * self.rows.len()];
        for row in std::mem::replace(&mut self.rows, wider) {
            if row[0] != 0 {
                let at = self.row(row[0] - 1);
                self.rows[at] = row;
            }
        }
    }

    #[inline]
    fn note(&mut self, item: u32, bits: u32) {
        match self.mark(item, bits) {
            0 => {}
            new => self.fresh.push((item, new)),
        }
    }

    /// What a text mentions, with what the read of the text hands on.
    #[inline]
    fn bring(&mut self, bound: [Option<u32>; 3], word: u32, more: u32) {
        use Read::*;
        let id = word & !ELIMINATED;
        let met = (word != id || more & bit(Native) != 0) && bound.contains(&Some(id));
        let counted = u32::from(word >= ELIMINATED) * bit(Interface);
        let bits = counted | (u32::from(met) * bit(Native));
        if bits != 0 {
            self.note(id, bits);
        }
    }
}

/// The reads of a task. They can be noted also where the machine is only borrowed.
#[derive(Default)]
pub struct Reads(RefCell<Marks>);

impl Reads {
    pub fn reset(&mut self) {
        self.0.get_mut().reset();
    }

    #[inline]
    pub(super) fn note(&self, kind: Read, item: u32) {
        self.0.borrow_mut().note(item, bit(kind));
    }

    /// The items whose bodies the task has read.
    pub(crate) fn bodies(&mut self) -> impl Iterator<Item = u32> {
        let rows = self.0.get_mut().rows.iter();
        (rows.filter(|row| row[1] & bit(Read::Body) != 0)).map(|row| row[0] - 1)
    }

    /// What has been noted, for `note_all`.
    pub(crate) fn noted(&mut self) -> &[(u32, u32)] {
        &self.0.get_mut().fresh
    }

    pub(crate) fn note_all(&mut self, all: &[(u32, u32)]) {
        let marks = self.0.get_mut();
        all.iter().for_each(|&(item, bits)| marks.note(item, bits));
    }

    /// All on which the task rests since the last call, as on the wire: what was noted, the sorts of the literals in the
    /// texts that were read, and the data types that these eliminate.
    pub(super) fn since(&mut self, g: &Globals, mut each: impl FnMut(u8, u32)) {
        use Read::*;
        let marks = self.0.get_mut();
        let bound = g.bound.each_ref().map(|d| d.get().map(|d| d.0));
        while let Some((id, new)) = marks.fresh.pop() {
            // (a limit may have been met while it was loaded)
            if g.loaded(id).is_none() {
                each(0, g.outer(ItemId(id)).1);
                continue;
            }
            // (a built-in definition may not have been named)
            let (it, outer) = g.brief(id);
            let (table, first, second) = match it.kind {
                0 => (0, bit(Type) | bit(Body) | bit(Native), bit(Text)),
                3 => (0, 0, 0),
                table => (table, bit(Interface) | bit(Native), 0),
            };
            let body = table == 0 && new & bit(Native) != 0;
            let new = new | marks.mark(id, bit(Interface) | (u32::from(body) * bit(Body)));
            let told = new | (u32::from(new & bit(Bound) != 0) * bit(Body));
            for k in 0..4 {
                if told >> k & 1 == 1 && outer != u32::MAX {
                    each(table << 2 | k, outer);
                }
            }
            if new & first != 0 {
                for &word in g.terms.list(it.mentions[0]) {
                    marks.bring(bound, word, new);
                }
            }
            if new & second != 0 {
                let given = it.owed.then(|| g.def(DefId(id)).given()).flatten();
                let given = given.map_or(&[][..], |it| g.terms.list(it.1));
                for &word in g.terms.list(it.mentions[1]).iter().chain(given) {
                    marks.bring(bound, word, 0);
                }
            }
        }
    }
}

impl<'h> Machine<'h> {
    #[inline]
    pub fn data(&self, d: DataId) -> &'h Data {
        self.reads.note(Read::Interface, d.0);
        self.g.data(d)
    }

    #[inline]
    pub fn record(&self, r: RecId) -> &'h Record {
        self.reads.note(Read::Interface, r.0);
        self.g.record(r)
    }

    /// Where a constructor is declared.
    #[inline]
    pub fn con_ref(&self, c: ConId) -> ConRef {
        let it = self.g.con(c);
        self.reads.note(Read::Interface, it.data.0);
        it
    }

    /// The same for whoever only writes it: its declaration and its place there.
    pub fn con_place(&self, c: ConId) -> (DataId, u32) {
        (self.g.con(c).data, self.g.con(c).at)
    }

    /// The text of a definition's type, closed under its levels; of a sealed constant, without the seal.
    pub fn type_text(&mut self, d: DefId) -> Tm {
        self.reads.note(Read::Type, d.0);
        (self.g.type_of_def(d)).unwrap_or_else(|| self.def(d).reference_type(self.terms))
    }

    /// With the seal, which names the holder of the body.
    pub fn declared_type(&mut self, d: DefId) -> Tm {
        self.reads.note(Read::Type, d.0);
        self.def(d).ty
    }

    pub fn levels_of(&mut self, d: DefId) -> u32 {
        self.reads.note(Read::Interface, d.0);
        self.def(d).levels
    }

    pub fn is_sealed(&mut self, d: DefId) -> bool {
        self.reads.note(Read::Interface, d.0);
        self.def(d).body == Body::Sealed
    }

    /// Of a sealed constant: the symbols under which it opens.
    pub fn face_of(&mut self, d: DefId) -> Held {
        self.reads.note(Read::Interface, d.0);
        self.def(d).face
    }

    pub fn is_an_axiom(&mut self, d: DefId) -> bool {
        self.reads.note(Read::Interface, d.0);
        let is = self.def(d).body == Body::Axiom;
        if is {
            self.opened(d);
        }
        is
    }

    /// The higher unfolds first.
    pub fn rank_of(&mut self, d: DefId) -> u128 {
        self.reads.note(Read::Rank, d.0);
        self.def(d).rank
    }

    pub(super) fn opened(&self, d: DefId) {
        self.reads.note(Read::Body, d.0);
    }

    /// The flag that a value of this item takes.
    #[inline]
    pub(crate) fn sym(&self, item: u32) -> u8 {
        self.reads.note(Read::Interface, item);
        self.g.sym(item)
    }

    /// The data type that the literals of an extension inhabit.
    pub fn literal_sort(&self, x: Extension) -> Option<DataId> {
        self.g.sort_of(x)
    }

    /// Its first constructor.
    pub(crate) fn first_con(&self, x: Extension) -> Option<ConId> {
        Some(self.g.data(self.g.sort_of(x)?).first_con)
    }

    /// A value that it heads may be read back as a literal.
    pub fn may_be_a_literal(&self, c: ConId) -> bool {
        let all = [Extension::Nat, Extension::Char, Extension::String];
        (all.into_iter().filter_map(|x| self.g.sort_of(x))).any(|d| d == self.g.con(c).data)
    }

    pub fn greatest(&self, held: Held) -> impl Iterator<Item = SymId> + use<'h> {
        self.g.greatest(held)
    }

    pub(crate) fn symbol_entails(&self, p: SymId, q: SymId) -> bool {
        self.reads.note(Read::Bound, p.0);
        self.g.entails(p, q)
    }

    pub(crate) fn is_assumed(&self, p: SymId) {
        self.reads.note(Read::Bound, p.0);
    }

    /// Without those that another entails.
    pub fn greatest_of(&self, all: &[SymId]) -> Vec<SymId> {
        all.iter().for_each(|p| self.reads.note(Read::Bound, p.0));
        self.g.greatest_of(all)
    }

    /// A set is written in the order of its symbols' ranks.
    pub(super) fn ranks_are_read(&self, all: &[SymId]) {
        for p in all.iter().filter(|_| all.len() > 1) {
            self.reads.note(Read::Rank, p.0);
        }
    }

    /// The least set of symbols that holds these.
    pub fn held_of(&mut self, all: Vec<SymId>) -> Held {
        all.iter().for_each(|p| self.reads.note(Read::Bound, p.0));
        self.ranks_are_read(&all);
        let g = self.g;
        g.assume_all(&mut self.out(), all)
    }

    /// The node of a `Def`, `Data`, `Elim`, `Record` or `PathCon`.
    pub fn reference(&mut self, node: Node) -> Tm {
        self.g.reference(&mut self.terms.build(&mut self.pen), node)
    }

    /// The eliminator of a sort; its levels are the declaration's and the motive's.
    pub fn elim_node(&mut self, d: DataId, sort: u32, ls: Levels) -> Tm {
        self.data(d);
        (self.g).elim_node(&mut self.terms.build(&mut self.pen), d, sort, ls)
    }

    /// The faces of the sealed constants among what has been read.
    pub(crate) fn faces_among(&self, reads: &[(u32, u32)]) -> impl Iterator<Item = Held> {
        reads
            .iter()
            .filter_map(|&(id, _)| match &self.g.loaded(id)?.decl {
                Decl::Def(def) if def.body == Body::Sealed => Some(def.face),
                _ => None,
            })
    }
}
