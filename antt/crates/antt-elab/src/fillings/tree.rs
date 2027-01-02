// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Whether two kernel items are the same tree, however each shares its subterms.
//!
//! The items' content hashes say it of whole items (`antt_text::digest::hash_term`), by a walk of their
//! own for each root. Here each node has a digest, worked out once for all the terms that hold it.
//! Printed text can say too, but is exponentially long where a term shares much.
//!
//! A [`TreeDigest`] is SHA-256 of a node's record in that module's encoding (a tag for its form, its
//! indices, field names, levels and literals, the NAMES of the items it refers to, no binder's name)
//! with each child's digest where that module writes the child's stream. Short of a collision, two
//! terms have one digest exactly if they are the same tree up to binders' names, in whichever
//! sessions they stand. A name says nothing of what the item named is: compare that item too.
//!
//! A record that left something out would make two different items read the same. So each record and
//! each item's message has one writer here, and `tree/tests.rs` reads what the same writers write as
//! that module's streams, back-references and all, and holds that to its digests.
//!
//! No recursion and no budget, but in [`Walk::definition_as_meant`]: time and memory are linear in nodes that the session already holds.

use crate::elab::termmap::{self, Steps as _};
use crate::hash::{Map, Set};
use antt_terms::data::{DataDecl, Face};
use antt_terms::globals::{Def, DefBody};
use antt_terms::level::Level;
use antt_terms::record::RecordDecl;
use antt_terms::syntax::{Args, DefId, Fields, LevelArgs, Terms, Tm, TmId};
use antt_terms::{Globals, StackBudget};
use antt_text::digest::RefNames;
use antt_text::hash::{Digest, Sha256};
use std::borrow::Cow;

#[cfg(test)]
#[allow(
    clippy::disallowed_methods,
    clippy::disallowed_fields,
    reason = "a test reads what it likes"
)]
mod tests;

/// The digest of a term, or of an item, as a tree (see the module). Not one of the hashes of `antt_text::digest`,
/// which are of other bytes: the type keeps the two apart.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct TreeDigest(Digest);

/// The name under which a reference to a DEFINITION is read, given its kernel name. (Sorts,
/// constructors, records and fields are read under their own.) For the auxiliaries that the
/// elaborator numbers by metavariable (`f.@12`), whose numbers any edit moves.
///
/// It must send no two definitions of a session to one name, or references to the two read alike.
pub type Renaming<'a> = dyn for<'n> Fn(&'n str) -> Cow<'n, str> + 'a;

/// The [`Renaming`] that leaves every name as it is.
pub fn unrenamed(name: &str) -> Cow<'_, str> {
    Cow::Borrowed(name)
}

/// The tree digests of one session's terms under one renaming, each node's worked out once.
pub struct Walk<'a> {
    source: Source<'a>,
    /// the digest of every node met so far
    known: Map<TmId, TreeDigest>,
}

impl<'a> Walk<'a> {
    pub fn new(g: &'a Globals, rename: &'a Renaming<'a>) -> Walk<'a> {
        Walk::over(g.terms(), g, rename)
    }

    /// [`Walk::new`] for any arena and any way of naming what its terms refer to.
    pub fn over(ts: &'a Terms, names: &'a dyn RefNames, rename: &'a Renaming<'a>) -> Walk<'a> {
        Walk {
            source: Source { ts, names, rename },
            known: Map::new(),
        }
    }

    /// A record type's fields: how many, and each one's name and type.
    pub fn fields(&mut self, fs: Fields) -> TreeDigest {
        let mut m = Parts::default();
        m.fields(self.source.ts, fs);
        self.message(&m)
    }

    /// The digest of the term at `root`.
    pub fn term(&mut self, root: TmId) -> TreeDigest {
        let mut record = Parts::default();
        // No recursion: a term is as deep as its source nests. The last entry is hashed once all its
        // children are; until then they are put after it.
        let mut todo = vec![root];
        while let Some(&t) = todo.last() {
            if self.known.contains_key(&t) {
                todo.pop();
                continue;
            }
            record.clear();
            self.source.node(t, &mut record);
            let before = todo.len();
            todo.extend(record.terms().filter(|k| !self.known.contains_key(k)));
            if todo.len() == before {
                self.known.insert(t, record.digest(&self.known));
                todo.pop();
            }
        }
        self.known[&root]
    }

    /// A definition: its level arity, its type, and its body or that it has none. Not its name.
    pub fn definition(&mut self, d: &Def) -> TreeDigest {
        let mut m = Parts::default();
        def_interface(d, &mut m);
        def_body(d, &mut m);
        self.message(&m)
    }

    /// [`Self::definition`], but for what turns on whether antt found a term or read it: a `let`'s value counts as its variable, there with its own `let`s put in, an ascription as its term, a system
    /// whose rows, but for `[ ]`, are one term as that term (not a boundary), a system in a row as its own row at that face, `r = r` as `⊤`, `0 = 1` as `⊥`, `r = s` as `s = r`, `(let x = a in f) b` as `let x = a in f b`, an ascribed λ at arguments that it names as its body with these put in, and a definition among `values` as its value.
    /// It recurses, and a part under several `let`s is gone into under each; where that takes too long, all counts as it stands.
    pub fn definition_as_meant(
        &mut self,
        d: &Def,
        values: &Map<DefId, TmId>,
        stack: StackBudget,
    ) -> TreeDigest {
        let (ts, mut m) = (self.source.ts, Parts::default());
        def_interface(d, &mut m);
        def_body(d, &mut m);
        let roots = Vec::from_iter(m.terms());
        let (mut any, mut nodes) = (false, 1024);
        ts.for_each_reachable(&roots, |_, node| {
            any |= matches!(
                node,
                Tm::Let(..) | Tm::The(..) | Tm::Sys(_) | Tm::CofTop | Tm::CofBot | Tm::CofEq(..)
            ) || matches!(node, Tm::Def(d, _) if values.contains_key(&d));
            nodes += 1;
        });
        let all = |steps: &mut _| {
            let mut through = ThroughLets {
                source: self.source,
                values,
                steps,
                rows: vec![(0, Stands::Bound(0))],
                numbers: Map::new(),
                loose: Map::new(),
                put_in: false,
                named: Set::new(),
                known: Map::new(),
            };
            Vec::from_iter(roots.iter().map(|&t| through.term(t, (0, 0))))
        };
        let all = |_: &mut _| termmap::visiting_at_most(stack, 64 * nodes, all);
        match any.then(|| termmap::outside_a_task(stack, all)) {
            Some(Ok(Some(all))) => m.digest_of(&all),
            _ => self.message(&m),
        }
    }

    /// A data declaration: all that its content hash (`antt_text::digest`) covers.
    pub fn data(&mut self, d: &DataDecl) -> TreeDigest {
        let mut m = Parts::default();
        data(d, &mut m);
        self.message(&m)
    }

    /// A record declaration: all that its content hash covers.
    pub fn record(&mut self, r: &RecordDecl) -> TreeDigest {
        let mut m = Parts::default();
        record(self.source.ts, r, &mut m);
        self.message(&m)
    }

    /// The digest of an item's message, its roots' digests at their places.
    fn message(&mut self, m: &Parts) -> TreeDigest {
        for root in m.terms() {
            self.term(root);
        }
        m.digest(&self.known)
    }
}

/// What the variables around a term stand for: the number of the innermost one's row.
type Around = u32;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Stands {
    /// how many variables are bound outside it, those of `let`s apart
    Bound(u32),
    Value(TmId, Around),
    /// with the body of its λ
    Argument(TmId, Around, TmId),
}

/// Digests of terms in which the variable of a `let` is its value.
struct ThroughLets<'a, 's> {
    source: Source<'a>,
    values: &'s Map<DefId, TmId>,
    steps: &'s mut termmap::Bounded,
    /// each with the one further out; the first stands for none
    rows: Vec<(Around, Stands)>,
    numbers: Map<(Around, Stands), Around>,
    /// one more than the greatest free index
    loose: Map<TmId, u32>,
    /// the walk is in a value that stands for its variable
    put_in: bool,
    /// the rows that a variable has named
    named: Set<Around>,
    known: Map<(TmId, Around, u32, bool), TreeDigest>,
}

impl ThroughLets<'_, '_> {
    /// How many variables the node binds over its part of that number.
    fn over(&self, t: TmId, k: usize) -> u32 {
        match self.source.ts.get(t) {
            Tm::Let(..) => u32::from(k == 2),
            Tm::Pi(..) | Tm::LamP(..) => u32::from(k == 1),
            Tm::RecTy(_) => k as u32,
            Tm::Lam(..) | Tm::Bind(..) | Tm::ILam(..) | Tm::CLam(..) => 1,
            Tm::Ext(..) | Tm::ExtLam(..) => 1,
            _ => 0,
        }
    }

    fn loose(&mut self, t: TmId) -> u32 {
        if let Tm::Var(i) = self.source.ts.get(t) {
            return i.0 + 1;
        }
        if let Some(&known) = self.loose.get(&t) {
            return known;
        }
        self.steps.probe();
        let mut record = Parts::default();
        self.source.node(t, &mut record);
        let each = |(k, part)| self.loose(part).saturating_sub(self.over(t, k));
        let most = record.terms().enumerate().map(each).max().unwrap_or(0);
        self.loose.insert(t, most);
        most
    }

    fn under(&mut self, around: Around, it: Stands) -> Around {
        let rows = &mut self.rows;
        *self.numbers.entry((around, it)).or_insert_with(|| {
            rows.push((around, it));
            rows.len() as u32 - 1
        })
    }

    /// Of the application `t`, with `f` for its function and the argument `x` put under the `let`s of `f`.
    fn applied(&mut self, (t, f): (TmId, TmId), at: (Around, u32), x: TreeDigest) -> TreeDigest {
        self.steps.step();
        let mut record = Parts::default();
        let Tm::Let(_, ty, value, body) = self.source.ts.get(f) else {
            self.source.node(t, &mut record);
            return record.digest_of(&[self.term(f, at), x]);
        };
        let inner = (self.under(at.0, Stands::Value(value, at.0)), at.1);
        if self.put_in {
            return self.applied((t, body), inner, x);
        }
        self.source.node(f, &mut record);
        let [ty, value] = [ty, value].map(|it| self.term(it, at));
        record.digest_of(&[ty, value, self.applied((t, body), inner, x)])
    }

    /// What the definition `t` counts as, at its levels.
    fn value_of(&mut self, t: TmId) -> Option<TmId> {
        let ts = self.source.ts;
        let Tm::Def(d, levels) = ts.get(t) else {
            return None;
        };
        let value = *self.values.get(&d)?;
        let levels = Vec::from_iter((0..levels.len()).map(|k| ts.level_arg(levels, k)));
        Some(termmap::at_levels(ts, self.steps, value, &levels))
    }

    /// Of a λ at no more arguments than it binds: an ascribed one that names them all, or a definition's value.
    fn reduced(&mut self, mut t: TmId, (around, depth): (Around, u32)) -> Option<TreeDigest> {
        let (ts, mut arguments) = (self.source.ts, Vec::new());
        while let Tm::App(f, x) = ts.get(t) {
            arguments.push(x);
            t = f;
        }
        let (mut body, ascribed) = match ts.get(t) {
            Tm::The(_, body) => (body, true),
            _ => (self.value_of(t)?, false),
        };
        let (mut inner, mut rows) = (around, Vec::new());
        for x in arguments.into_iter().rev() {
            let Tm::Lam(_, rest) = ts.get(body) else {
                return None;
            };
            (body, inner) = (rest, self.under(inner, Stands::Argument(x, around, rest)));
            rows.push(inner);
        }
        rows.retain(|_| ascribed);
        (0..rows.len() as u32)
            .all(|k| self.writes(body, k))
            .then_some(())?;
        let digest = self.term(body, (inner, depth));
        rows.iter()
            .all(|it| self.named.contains(it))
            .then_some(digest)
    }

    /// Whether the variable of that index stands in `t`.
    fn writes(&mut self, t: TmId, index: u32) -> bool {
        let (mut todo, mut seen) = (vec![(t, index)], Set::new());
        while let Some((t, index)) = todo.pop() {
            if self.loose(t) > index && seen.insert((t, index)) {
                self.steps.step();
                if matches!(self.source.ts.get(t), Tm::Var(i) if i.0 == index) {
                    return true;
                }
                self.source.ts.push_children_under(t, index, &mut todo);
            }
        }
        false
    }

    fn stands(&mut self, i: u32, around: Around) -> Stands {
        let row = (0..i).fold(around, |at, _| self.rows[at as usize].0);
        self.named.insert(row);
        self.rows[row as usize].1
    }

    /// Of a system whose rows are one term, but for those that are `[ ]`.
    fn the_one_row(&mut self, t: TmId, at: (Around, u32)) -> Option<TreeDigest> {
        let ts = self.source.ts;
        let Tm::Sys(rows) = ts.get(t) else {
            return None;
        };
        let holds = |k: &usize| !matches!(ts.get(ts.arg(rows, *k)), Tm::Sys(it) if it.is_empty());
        let mut each = ((1..rows.len()).step_by(2).filter(holds))
            .map(|k| self.row(ts.arg(rows, k - 1), ts.arg(rows, k), at));
        let first = each.next()?;
        each.all(|it| it == first).then_some(first)
    }

    /// Of the row `t` at `face`.
    fn row(&mut self, face: TmId, t: TmId, at: (Around, u32)) -> TreeDigest {
        self.steps.step();
        let ts = self.source.ts;
        if let Tm::Sys(_) = ts.get(t) {
            let again = |it: &(TmId, TmId)| self.term(it.0, at) == self.term(face, at);
            if let Some((_, row)) = ts.sys_parts(t).into_iter().find(again) {
                return self.row(face, row, at);
            }
        }
        (self.the_one_row(t, at)).unwrap_or_else(|| self.term(t, at))
    }

    fn term(&mut self, t: TmId, (around, depth): (Around, u32)) -> TreeDigest {
        let (around, depth) = if self.loose(t) == 0 {
            (0, 0)
        } else {
            (around, depth)
        };
        if let Some(&known) = self.known.get(&(t, around, depth, self.put_in)) {
            return known;
        }
        self.steps.step();
        let ts = self.source.ts;
        let (node, mut record, mut parts) = (ts.get(t), Parts::default(), Vec::new());
        match node {
            Tm::Var(i) => match self.stands(i.0, around) {
                Stands::Argument(x, there, _) => return self.term(x, (there, depth)),
                Stands::Value(value, there) => {
                    let before = std::mem::replace(&mut self.put_in, true);
                    let digest = self.term(value, (there, depth));
                    self.put_in = before;
                    return digest;
                }
                Stands::Bound(outside) => {
                    record.u8(1);
                    record.u32(depth - 1 - outside);
                }
            },
            Tm::The(_, it) => return self.term(it, (around, depth)),
            Tm::Let(_, _, value, body) if self.put_in => {
                let inner = self.under(around, Stands::Value(value, around));
                return self.term(body, (inner, depth));
            }
            Tm::App(..) | Tm::Def(..) if let Some(digest) = self.reduced(t, (around, depth)) => {
                return digest;
            }
            Tm::App(f, x) if matches!(ts.get(f), Tm::Let(..)) => {
                let x = self.term(x, (around, depth));
                return self.applied((t, f), (around, depth), x);
            }
            Tm::CofEq(r, s) if self.term(r, (around, depth)) == self.term(s, (around, depth)) => {
                return self.term(ts.add(Tm::CofTop), (around, depth));
            }
            Tm::CofEq(r, s)
                if [r, s]
                    .iter()
                    .all(|it| matches!(ts.get(*it), Tm::I0 | Tm::I1)) =>
            {
                return self.term(ts.add(Tm::CofBot), (around, depth));
            }
            _ => self.source.node(t, &mut record),
        }
        let mut inner = (around, depth);
        for (k, part) in record.terms().enumerate() {
            inner = match (node, self.over(t, k)) {
                (Tm::Let(_, _, value, _), 1) => {
                    (self.under(around, Stands::Value(value, around)), depth)
                }
                (_, 0) => inner,
                _ => (self.under(inner.0, Stands::Bound(inner.1)), inner.1 + 1),
            };
            let boundary = matches!((node, k), (Tm::ExtBody(..), 1) | (Tm::SubTy(..), 2));
            let one = match node {
                Tm::Sys(rows) if k % 2 == 1 => Some(self.row(ts.arg(rows, k - 1), part, inner)),
                _ => (!boundary).then(|| self.the_one_row(part, inner)).flatten(),
            };
            parts.push(one.unwrap_or_else(|| self.term(part, inner)));
        }
        if let Tm::CofEq(..) = node {
            parts.sort();
        }
        let digest = record.digest_of(&parts);
        self.known.insert((t, around, depth, self.put_in), digest);
        digest
    }
}

/// What is written for one node (its record) or for one item (its message): bytes, and among them the
/// places of terms, a node's children or an item's roots. What stands at such a place is the reader's
/// business: the term's digest here, its stream in the kernel.
#[derive(Default)]
struct Parts {
    bytes: Vec<u8>,
    /// each term, in order, with how many of `bytes` come before it
    places: Vec<(usize, TmId)>,
}

/// A stretch of the bytes, or the term that stands between two.
enum Part<'r> {
    Bytes(&'r [u8]),
    Term(TmId),
}

/// The primitives are antt-text's (`antt_text::hash::Sha256`; `docs/export-format.md`, section 1):
/// fixed width, little-endian; what varies in length has its length before it.
impl Parts {
    fn clear(&mut self) {
        self.bytes.clear();
        self.places.clear();
    }

    fn u8(&mut self, x: u8) {
        self.bytes.push(x);
    }

    fn u32(&mut self, x: u32) {
        self.bytes.extend_from_slice(&x.to_le_bytes());
    }

    /// How many of something follow.
    fn count(&mut self, n: usize) {
        self.u32(u32::try_from(n).expect("fewer than 2³²: the kernel's runs are 32 bits wide"));
    }

    /// A byte string, its length first.
    fn string(&mut self, b: &[u8]) {
        self.bytes
            .extend_from_slice(&(b.len() as u64).to_le_bytes());
        self.bytes.extend_from_slice(b);
    }

    fn str(&mut self, s: &str) {
        self.string(s.as_bytes());
    }

    fn level(&mut self, l: &Level) {
        antt_text::digest::encode_level(l, &mut |b| self.bytes.extend_from_slice(b));
    }

    fn levels(&mut self, ts: &Terms, ls: LevelArgs) {
        self.count(ls.len());
        for k in 0..ls.len() {
            ts.with_level(ts.level_arg_id(ls, k), |l| self.level(l));
        }
    }

    fn term(&mut self, t: TmId) {
        self.places.push((self.bytes.len(), t));
    }

    fn each(&mut self, terms: impl IntoIterator<Item = TmId>) {
        terms.into_iter().for_each(|t| self.term(t));
    }

    /// How many terms the run holds, then the terms.
    fn run(&mut self, ts: &Terms, run: Args) {
        self.count(run.len());
        self.each((0..run.len()).map(|k| ts.arg(run, k)));
    }

    /// How many fields there are, then each one's name and its type or value.
    fn fields(&mut self, ts: &Terms, fs: Fields) {
        self.count(fs.len());
        for k in 0..fs.len() {
            let (f, a) = ts.field(fs, k);
            self.str(&ts.name_str(f));
            self.term(a);
        }
    }

    /// The terms alone, in order.
    fn terms(&self) -> impl Iterator<Item = TmId> + '_ {
        self.places.iter().map(|&(_, t)| t)
    }

    /// All that was written, in order.
    fn in_order(&self, mut take: impl FnMut(Part<'_>)) {
        let mut from = 0;
        for &(to, t) in &self.places {
            take(Part::Bytes(&self.bytes[from..to]));
            take(Part::Term(t));
            from = to;
        }
        take(Part::Bytes(&self.bytes[from..]));
    }

    /// The same with these digests, in order.
    fn digest_of(&self, terms: &[TreeDigest]) -> TreeDigest {
        let (mut h, mut terms) = (Sha256::new(), terms.iter());
        self.in_order(|part| match part {
            Part::Bytes(b) => h.update(b),
            Part::Term(_) => h.digest_in(&terms.next().expect("one for each").0),
        });
        TreeDigest(h.finish())
    }

    /// SHA-256 of the bytes, with each term's digest, which `known` holds, at its place.
    fn digest(&self, known: &Map<TmId, TreeDigest>) -> TreeDigest {
        let mut h = Sha256::new();
        self.in_order(|part| match part {
            Part::Bytes(b) => h.update(b),
            Part::Term(t) => h.digest_in(&known[&t].0),
        });
        TreeDigest(h.finish())
    }
}

/// Where terms are read from.
#[derive(Clone, Copy)]
struct Source<'a> {
    ts: &'a Terms,
    names: &'a dyn RefNames,
    rename: &'a Renaming<'a>,
}

impl Source<'_> {
    /// The record of the node `t` as the kernel's encoder writes it, tags and all, but for the renaming
    /// (`antt_terms`'s `trace.rs`, `TermEncoder::visit`; `docs/export-format.md`, section 2). The match
    /// has no wildcard and no `..`, and its `_` are binders' names: a form, or a field of a form, that is
    /// added to the kernel does not compile until it is written here.
    fn node(&self, t: TmId, out: &mut Parts) {
        let (ts, names) = (self.ts, self.names);
        // a cubical form: its tag, the number of its children, the children
        let cubical = |out: &mut Parts, tag: u8, kids: &[TmId]| {
            out.u8(tag);
            out.count(kids.len());
            out.each(kids.iter().copied());
        };
        let cubical_run = |out: &mut Parts, tag: u8, kids: Args| {
            out.u8(tag);
            out.run(ts, kids);
        };
        match ts.get(t) {
            Tm::Var(i) => {
                out.u8(1);
                out.u32(i.0);
            }
            Tm::Def(d, ls) => {
                out.u8(2);
                out.str(&(self.rename)(&names.def_name(d)));
                out.levels(ts, ls);
            }
            Tm::Let(_, a, d, u) => {
                out.u8(3);
                out.each([a, d, u]);
            }
            Tm::The(a, u) => {
                out.u8(4);
                out.each([a, u]);
            }
            Tm::Type(l) => {
                out.u8(5);
                ts.with_level(l, |l| out.level(l));
            }
            Tm::Pi(_, a, b) => {
                out.u8(6);
                out.each([a, b]);
            }
            Tm::Lam(_, b) => {
                out.u8(7);
                out.term(b);
            }
            Tm::App(f, u) => {
                out.u8(8);
                out.each([f, u]);
            }
            Tm::RecTy(fs) => {
                out.u8(9);
                out.fields(ts, fs);
            }
            Tm::Rec(fs) => {
                out.u8(10);
                out.fields(ts, fs);
            }
            Tm::Proj(u, f) => {
                out.u8(11);
                out.term(u);
                out.str(&ts.name_str(f));
            }
            Tm::Meta(m) => {
                out.u8(12);
                out.u32(m.0);
            }
            Tm::DataTy(s, ls) => {
                out.u8(13);
                out.str(&names.sort_name(s));
                out.levels(ts, ls);
            }
            Tm::Elim(s, ls) => {
                out.u8(14);
                out.str(&names.sort_name(s));
                out.levels(ts, ls);
            }
            Tm::Con(c, args) => {
                out.u8(15);
                let (sort, con) = names.con_key(c);
                out.str(&sort);
                out.str(&con);
                out.run(ts, args);
            }
            Tm::RecordTy(r, ls) => {
                out.u8(16);
                out.str(&names.record_name(r));
                out.levels(ts, ls);
            }
            Tm::PathCon(c, ls) => {
                out.u8(17);
                let (sort, con) = names.con_key(c);
                out.str(&sort);
                out.str(&con);
                out.levels(ts, ls);
            }
            Tm::IType => cubical(out, 20, &[]),
            Tm::I0 => cubical(out, 21, &[]),
            Tm::I1 => cubical(out, 22, &[]),
            Tm::CofType => cubical(out, 23, &[]),
            Tm::CofEq(r, s) => cubical(out, 24, &[r, s]),
            Tm::CofAnd(p, q) => cubical(out, 25, &[p, q]),
            Tm::CofOr(p, q) => cubical(out, 26, &[p, q]),
            Tm::CofTop => cubical(out, 27, &[]),
            Tm::CofBot => cubical(out, 28, &[]),
            Tm::PrfType(p) => cubical(out, 29, &[p]),
            Tm::Prf => cubical(out, 30, &[]),
            Tm::Bind(_, b) => cubical(out, 31, &[b]),
            Tm::ILam(_, b) => cubical(out, 32, &[b]),
            Tm::CLam(_, b) => cubical(out, 33, &[b]),
            Tm::LamP(p, b) => cubical(out, 34, &[p, b]),
            Tm::Ext(_, b) => cubical(out, 35, &[b]),
            Tm::ExtLam(_, b) => cubical(out, 36, &[b]),
            Tm::ExtApp(kids) => cubical_run(out, 37, kids),
            Tm::SubTy(a, p, u) => cubical(out, 38, &[a, p, u]),
            Tm::InS(u) => cubical(out, 39, &[u]),
            Tm::OutS(u) => cubical(out, 40, &[u]),
            Tm::Sys(kids) => cubical_run(out, 41, kids),
            Tm::Coe(r, s, a, u) => cubical(out, 42, &[r, s, a, u]),
            Tm::HCom(kids) => cubical_run(out, 43, kids),
            Tm::V(r, a, b, e) => cubical(out, 44, &[r, a, b, e]),
            Tm::VIn(kids) => cubical_run(out, 45, kids),
            Tm::VProj(kids) => cubical_run(out, 46, kids),
            Tm::Box(kids) => cubical_run(out, 47, kids),
            Tm::Cap(kids) => cubical_run(out, 48, kids),
            Tm::FCoe(r, s, a, u) => cubical(out, 49, &[r, s, a, u]),
            Tm::TCoe(kids) => cubical_run(out, 50, kids),
            Tm::ExtBody(a, s) => cubical(out, 51, &[a, s]),
            Tm::Spec(kids) => cubical_run(out, 54, kids),
            Tm::Lit(l) => {
                out.u8(52);
                ts.with_lit(l, |lit| {
                    out.str(names.ext_name(lit.ext));
                    out.string(&lit.bytes);
                });
            }
            Tm::CofSym(d) => {
                out.u8(53);
                out.str(&(self.rename)(&names.def_name(d)));
            }
        }
    }
}

/// The message under a definition's interface hash. (This and the three below: `docs/export-format.md`, section 3.)
fn def_interface(d: &Def, m: &mut Parts) {
    #[expect(
        clippy::disallowed_fields,
        reason = "it compares the kernel's items after the end of a check, never inside a group's elaboration"
    )]
    let body = d.body;
    m.str(match body {
        DefBody::Sealed => "antt sealed iface",
        DefBody::Symbol(_) => "antt symbol iface",
        DefBody::Checked(_) | DefBody::Assumed | DefBody::Withheld => "antt def iface",
    });
    m.u32(d.level_params);
    m.term(d.ty);
    if let DefBody::Symbol(bound) = body {
        m.term(bound);
    }
}

/// The message under a definition's body hash.
fn def_body(d: &Def, m: &mut Parts) {
    #[expect(
        clippy::disallowed_fields,
        reason = "it compares the kernel's items after the end of a check, never inside a group's elaboration"
    )]
    let body = d.body;
    match body {
        DefBody::Checked(body) => {
            m.str("antt def body");
            m.term(body);
        }
        DefBody::Assumed => m.str("antt def assumed"),
        DefBody::Sealed => m.str("antt def sealed"),
        DefBody::Symbol(_) => m.str("antt def symbol"),
        DefBody::Withheld => unreachable!("{:?}: it unwinds", body.term()),
    }
}

/// The message under a record declaration's content hash.
fn record(ts: &Terms, r: &RecordDecl, m: &mut Parts) {
    m.str("antt record decl");
    m.str(&r.name);
    m.u32(r.level_params);
    m.level(&r.level);
    m.term(r.formation_ty);
    m.fields(ts, r.params);
    m.fields(ts, r.fields);
}

/// The message under a data declaration's content hash. Nothing marks whether a constructor's faces follow: it has a
/// `path` exactly if its number of dimensions, which is written, is not 0.
fn data(d: &DataDecl, m: &mut Parts) {
    m.str("antt data decl");
    m.u32(d.level_params);
    m.level(&d.level);
    m.count(d.sorts.len());
    for s in &d.sorts {
        m.str(&s.name);
        m.u32(s.nindices);
        m.each([s.formation_ty, s.elim_ty]);
    }
    m.count(d.cons.len());
    for c in &d.cons {
        m.str(&c.name);
        m.u32(c.sort);
        m.u32(c.dims);
        m.each([c.ctor_ty, c.ctor_tm]);
        if let Some(p) = &c.path {
            m.count(p.boundary.len());
            for &(face, t) in &p.boundary {
                let [kind, a, b] = match face {
                    Face::End { dim, end } => [0, dim, u32::from(end)],
                    Face::Diag { lo, hi } => [1, lo, hi],
                };
                m.u32(kind);
                m.u32(a);
                m.u32(b);
                m.term(t);
            }
        }
        m.each([c.iota.lhs, c.iota.rhs]);
    }
}
