// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Values as terms: a graph with one node for each head over given parts. How a value is read does not depend on the case, so the
//! table lasts for the search. A lemma's keys are terms too, with *holes* for its variables.

use super::Search;
use super::code::Codes;
use super::proof::{Needs, V};
use super::sets::Sets;
use super::trail::kept;
use crate::int::Int;
use crate::omega::kit::{K, Numerals};
use crate::tc::RIGID;
use antt_values::globals::Data;
use antt_values::{
    ConId, Cx, DataId, DefId, FIELDS, FIRST_BLANK, Kind, Labels, Lenv, Level, Levels, Map, Name,
    Node as Tn, RecId, Scope, Set, Tag, Tm, Val, View,
};
use std::hash::{Hash, Hasher};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct N(pub u32);

/// What a term is at its top, with its parts.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Head {
    /// by level and binder
    Var(u32, u32),
    /// a lemma's variable, by its level from `RIGID` on
    Hole(u32),
    /// a definition that does not unfold, or an axiom, with no argument
    Const(DefId, Levels),
    /// [function, argument]
    App,
    /// a native operation at all its arguments, stuck: [arguments…]
    Op(DefId),
    /// by its place among the numerals
    Num(u32),
    /// [number]
    Suc,
    /// a character or a text
    Lit(Tm),
    /// [fields…], and last the type if the constructor does not tell it ([`Search::typed`])
    Con(ConId),
    /// [fields…, type]
    Rec(Labels),
    /// [record]
    Proj(Name),
    /// [parameters…, indices…]
    Data(DataId, u32, Levels),
    /// [parameters…]
    Record(RecId, Levels),
    /// over a constant line: [type, start, end]
    Path,
    Type(Level),
    /// a stuck match of this sort: [subject, cases, indices…]
    Elim(u32),
    /// A text with a free variable for each part that names none of its binders (code.rs): [parts…], and last the type of a λ.
    Code(Code, Tm),
    /// Any other value, as a text over its variables, so that it meets only what is written alike: [variables…], and last its type
    /// unless it tells that. A type former that lacks arguments is a text over those that it has.
    Unknown(Tm),
    /// a value that has not been read, since it stands far down or is slow: [type]
    Unread(Val),
    /// in place of a type that nothing tells
    Untold,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Code {
    Lam,
    /// its first part is the domain
    Pi,
    RecTy,
    /// the parameters, motives and methods of an eliminator
    Cases,
}

pub struct Node {
    pub head: Head,
    kids: (u32, u32),
    /// The value in head form. It and `shown` name no variable that the parts do not name.
    pub val: Val,
    /// the value as it was first met, with calls folded
    pub shown: Val,
    /// `NONE` until it is asked for; `DEAD` if it cannot be told
    ty: Val,
    pub height: u32,
    /// the same, where a field of a variable counts as a variable
    pub built: u32,
    /// how many instances of lemmas and cases led to it
    pub chain: u8,
    /// the goal, an entry or a hypothesis names it
    pub of_the_text: bool,
    /// a lemma's variable or level stands in it
    pub holes: bool,
    pub needs: Needs,
    names: Names,
    /// the node made before it with the same hash, plus one; 0 if there is none
    next: u32,
    /// for a function: whether its result type names its argument, once that is asked
    depends: Option<bool>,
}

/// What new terms are marked with.
#[derive(Clone, Copy, Default)]
pub struct Brought {
    pub chain: u8,
    pub by_the_text: bool,
    /// a term that is no taller adds no link to the chain
    pub tall: u32,
}

/// The variables beyond the call's context that something names: the number of a set (sets.rs). 0 is the empty one.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(super) struct Names(u32);

/// In a set of names, a variable of the search is its number, a hole is its level, and any other is this plus its binder.
const STRAY: u32 = 1 << 29;

#[derive(Default)]
pub struct Terms {
    nodes: Vec<Node>,
    kids: Vec<N>,
    by_hash: Map<u64, N>,
    numerals: Vec<Int>,
    numeral_at: Map<Int, u32>,
    /// the terms of values that tell their type, and of unread values
    pub(super) read: Map<Val, N>,
    pub(super) unread: Map<Val, N>,
    /// whether a λ was read as the function that it applies, and whether a lemma holds a λ
    pub(super) functions: [bool; 2],
    /// the unread terms in the order in which they were met; the terms of values with the type at which they were read
    pub(super) left: Vec<N>,
    pub(super) read_typed: Map<(Val, Val), N>,
    /// the type at which a value that does not tell its type was first read
    pub(super) type_met: Map<Val, Val>,
    /// terms that take long to compute
    pub slow: Set<N>,
    /// for a λ with calls among its parts: the call that computed to it, while it is read; then its closures, with those calls
    pub(super) left_by: Map<Val, Val>,
    pub(super) closures: Map<N, Vec<(Val, Val)>>,
    pub(super) cases: Map<(Val, u32), N>,
    /// for a stuck value that is applied, projected or matched: how it stood before it was computed
    pub(super) folded: Map<Val, Val>,
    /// the calls of definitions that have computed to a term
    pub(super) calls: Map<N, Vec<Val>>,
    /// for a type all of whose elements convert, the term that stands for them; for that term, itself
    pub(super) proofs: Map<N, N>,
    /// an unread value and what it was read as, both ways
    pub(super) twins: Map<N, N>,
    pub(super) codes: Codes,
    pub sets: Sets,
    /// the places that each of these sets needs
    needed: Vec<Needs>,
    names_in: Map<Val, Names>,
    compare: Option<DefId>,
    leaned_on: Map<(Head, usize), Rc<[bool]>>,
    /// whether a lemma's level stands in the text
    patterned: Map<Tm, bool>,
    /// the terms that count toward the limit
    pub counted: u64,
    pub brought: Brought,
}

impl Terms {
    /// An estimate of what its tables hold.
    pub fn bytes(&self) -> usize {
        let by_value = self.read.len() + self.read_typed.len() + self.names_in.len();
        self.nodes.len() * 160 + self.kids.len() * 4 + by_value * 32 + self.sets.bytes()
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }
}

/// A term costs more steps once there are so many: in `grind`, and in `grind_qf`.
const MANY: [u64; 2] = [60_000, 30_000];

impl<'h> Search<'_, '_, 'h> {
    pub fn view(&self, v: Val) -> View<'h> {
        self.tc.m.view(v)
    }

    pub fn force(&mut self, v: Val) -> Val {
        self.tc.m.force(v)
    }

    /// The declaration and the sort of a data type in head form.
    pub fn data_of(&self, ty: Val) -> Option<(&'h Data, u32)> {
        match self.view(ty) {
            View::Data(d, sort, ..) => Some((self.tc.m.data(d), sort)),
            _ => None,
        }
    }

    /// The constructors with no field, if the type is data with no index and no path.
    pub fn constants_of(&mut self, ty: Val) -> Vec<Val> {
        let plain = self.data_of(ty).filter(|it| it.0.info().plain);
        let all = plain.iter().flat_map(|(data, sort)| {
            let own = (data.first_con.0..).zip(&data.cons);
            own.filter(move |it| it.1.sort == *sort && it.1.fields.is_empty())
        });
        (all.map(|it| self.tc.m.con_value(ConId(it.0), &[]))).collect()
    }

    /// `ty` is in head form.
    pub fn is_a_record(&self, ty: Val) -> bool {
        matches!(self.view(ty), View::Record(..) | View::RecTy(..))
    }

    pub fn shown(&self, n: N) -> Val {
        self.node(n).shown
    }

    /// The parts of two terms, place by place.
    pub fn side_by_side(&self, a: N, b: N) -> Vec<(N, N)> {
        Vec::from_iter((self.kids(a).iter().copied()).zip(self.kids(b).iter().copied()))
    }

    #[inline]
    pub fn node(&self, n: N) -> &Node {
        self.looks();
        &self.terms.nodes[n.0 as usize]
    }

    pub fn head(&self, n: N) -> Head {
        self.node(n).head
    }

    pub fn kids(&self, n: N) -> &[N] {
        let (from, len) = self.node(n).kids;
        &self.terms.kids[from as usize..][..len as usize]
    }

    pub fn kid(&self, n: N, k: usize) -> N {
        self.kids(n)[k]
    }

    pub fn needs(&self, n: N) -> Needs {
        self.node(n).needs
    }

    /// The node of this head over these parts. `val` is a head form of it, and `shown` that with calls folded.
    pub(super) fn node_of(&mut self, head: Head, kids: &[N], [val, shown]: [Val; 2], ty: Val) -> N {
        let mut h = antt_values::hash::Words::default();
        (head, kids).hash(&mut h);
        let (hash, text) = (h.finish(), self.terms.brought.by_the_text);
        let first = self.terms.by_hash.get(&hash).map_or(0, |n| n.0 + 1);
        let mut at = first;
        while let Some(n) = at.checked_sub(1).map(N) {
            // (which nodes share a hash depends on how a run numbers its items, so only the node that is found is paid for)
            let it = &self.terms.nodes[n.0 as usize];
            if it.head == head && self.kids(n) == kids {
                self.terms.nodes[n.0 as usize].of_the_text |= text;
                return n;
            }
            at = it.next;
        }
        let own = match head {
            Head::Var(..) | Head::Hole(_) | Head::Unread(_) => self.names_of(val),
            _ => Names(0),
        };
        let names = (kids.iter()).fold(own, |all, &k| self.union(all, self.node(k).names));
        let val = match self.names_no_more(val, names) {
            true => val,
            false => {
                let parts = Vec::from_iter(kids.iter().map(|&k| self.shown(k)));
                let it = self.over(head, val, kids, &parts);
                self.force(it)
            }
        };
        let shown = match shown == val || self.names_no_more(shown, names) {
            true => shown,
            false => val,
        };
        let ty = ty.some().filter(|&it| self.names_no_more(it, names));
        let (ty, below) = (
            ty.unwrap_or(Val::NONE),
            kids.iter().map(|&k| self.node(k).height + 1).max(),
        );
        let height = match head {
            Head::App => (self.node(kids[0]).height).max(self.node(kids[1]).height + 1),
            _ => below.unwrap_or(0),
        };
        let below = kids.iter().map(|&k| self.node(k).built + 1).max();
        let built = match head {
            Head::App => (self.node(kids[0]).built).max(self.node(kids[1]).built + 1),
            Head::Proj(_) if below == Some(1) => 0,
            _ => below.unwrap_or(0),
        };
        let holes = (self.terms.sets.cell(names.0)).is_some_and(|it| it.0 >= RIGID)
            || kids.iter().any(|&k| self.node(k).holes)
            || self.has_a_pattern_level(head);
        let Brought { chain, tall, .. } = self.terms.brought;
        self.pay_for(head, holes);
        let n = N(self.terms.nodes.len() as u32);
        let from = self.terms.kids.len() as u32;
        let needs = self.needed_for(names);
        self.terms.kids.extend(kids);
        self.terms.nodes.push(Node {
            head,
            kids: (from, kids.len() as u32),
            val,
            shown,
            ty,
            height,
            built,
            chain: chain.saturating_sub(u8::from(if tall > 0 {
                built <= tall
            } else {
                height == 0
            })),
            of_the_text: text,
            holes,
            needs,
            names,
            next: first,
            depends: None,
        });
        self.terms.by_hash.insert(hash, n);
        n
    }

    fn pay_for(&mut self, head: Head, holes: bool) {
        let counts = !(holes || matches!(head, Head::Code(Code::Cases, _)));
        self.terms.counted += u64::from(counts);
        let many = self.terms.counted > MANY[usize::from(self.ground)];
        self.toil(if many { 96 } else { 8 });
    }

    fn has_a_pattern_level(&mut self, head: Head) -> bool {
        let (terms, first) = (self.tc.m.terms, self.tc.first_pattern);
        let open =
            |l: &Level| (terms.level_pairs(*l)).any(|it| (first..FIRST_BLANK).contains(&it.0));
        match head {
            Head::Const(_, ls) | Head::Data(_, _, ls) | Head::Record(_, ls) => {
                terms.levels(ls).iter().any(open)
            }
            Head::Type(l) => open(&l),
            Head::Code(_, t) | Head::Unknown(t) if terms.flags(t) & antt_values::LEVEL != 0 => {
                let holds = |it: Tn| match it {
                    Tn::Type(l) => open(&l),
                    Tn::Def(_, ls) | Tn::Record(_, ls) | Tn::PathCon(_, ls) => {
                        terms.levels(ls).iter().any(open)
                    }
                    Tn::Data(_, _, ls) | Tn::Elim(_, _, ls, ..) => {
                        terms.levels(ls).iter().any(open)
                    }
                    _ => false,
                };
                kept!(self.terms.patterned, t, {
                    antt_values::data::any_node(terms, t, &mut Default::default(), holds)
                })
            }
            _ => false,
        }
    }

    /// Its type; `NONE` if that cannot be worked out.
    pub fn type_of(&mut self, n: N) -> Val {
        if self.node(n).ty == Val::NONE {
            let ty = self.type_anew(n);
            self.terms.nodes[n.0 as usize].ty = ty.some().unwrap_or(Val::DEAD);
        }
        (Some(self.node(n).ty).filter(|&it| it != Val::DEAD)).unwrap_or(Val::NONE)
    }

    fn type_anew(&mut self, n: N) -> Val {
        let val = self.node(n).val;
        match self.head(n) {
            Head::Num(_) | Head::Suc => self.kit.numbers,
            Head::Con(c) if !self.typed(c) => {
                let (d, sort) = (self.tc.m.con_ref(c).data, self.tc.m.con_of(c).2.sort);
                (self.tc.m).data_value(d, sort, Lenv::new(Levels::NONE, self.cx.held()), &[])
            }
            Head::Code(Code::Cases, _) => self.type_of_function(val),
            Head::Untold => Val::NONE,
            _ if self.fields(n).len() < self.kids(n).len() => {
                let ty = self.kids(n)[self.kids(n).len() - 1];
                self.shown(ty)
            }
            _ if val.neutral() => self.tc.m.type_of(val),
            _ if val.tag() == Tag::Lam => self.type_of_function(val),
            Head::Lit(t) => self.tc.infer(self.call.cx, t).unwrap_or(Val::NONE),
            Head::Var(..) => Val::NONE,
            _ => self.universe_of(val),
        }
    }

    pub(super) fn universe_of(&mut self, ty: Val) -> Val {
        match self.tc.m.sort_of(self.cx.depth, ty) {
            antt_values::Sort::Kan(l) => self.tc.m.universe_at(l),
            _ => Val::NONE,
        }
    }

    /// The head form of its type.
    pub fn type_head(&mut self, n: N) -> Val {
        let ty = self.type_of(n);
        let mut head = self.force(ty);
        // A declared field's type may name a definition that is sealed where it is declared and unfolds here.
        while let View::Rigid(d, lv, args) = self.view(head)
            && lv.held() != self.cx.held()
        {
            let here = Lenv::new(lv.levels(), self.cx.held());
            let again = self.tc.m.call_value(d, here, &args.to_vec());
            if std::mem::replace(&mut head, self.force(again)) == head {
                break;
            }
        }
        head
    }

    pub fn is_a_number(&mut self, n: N) -> bool {
        match self.head(n) {
            Head::Num(_) | Head::Suc => true,
            Head::Op(d) if self.kit.operation(d).is_some() => true,
            Head::Var(..) | Head::Hole(_) | Head::Const(..) | Head::App | Head::Op(_) => {
                self.has_numbers(n)
            }
            Head::Proj(_) | Head::Elim(_) | Head::Unknown(_) | Head::Unread(_) => {
                self.has_numbers(n)
            }
            _ => false,
        }
    }

    fn has_numbers(&mut self, n: N) -> bool {
        let ty = self.type_head(n);
        matches!(self.view(ty), View::Data(d, ..) if d == self.kit.nat.0)
    }

    pub fn numeral(&self, n: N) -> Option<&Int> {
        match self.head(n) {
            Head::Num(k) => Some(&self.terms.numerals[k as usize]),
            _ => None,
        }
    }

    pub fn numeral_term(&mut self, n: &Int) -> N {
        let v = self.tc.numeral_value(n);
        let next = self.terms.numerals.len() as u32;
        let k = *self.terms.numeral_at.entry(n.clone()).or_insert(next);
        if k == next {
            self.terms.numerals.push(n.clone());
        }
        self.node_of(Head::Num(k), &[], [v, v], self.kit.numbers)
    }

    /// The member of `arith` that a native operation is.
    pub fn operation(&self, n: N) -> Option<K> {
        match self.head(n) {
            Head::Op(d) => self.kit.operation(d),
            _ => None,
        }
    }

    fn called(&mut self, d: DefId, args: &[N]) -> N {
        let args = Vec::from_iter(args.iter().map(|&x| self.shown(x)));
        let lv = Lenv::new(Levels::NONE, self.cx.held());
        let v = self.tc.m.call_value(d, lv, &args);
        self.read(v, Val::NONE)
    }

    /// That operation at these numbers, computed as far as it goes.
    pub fn operate(&mut self, op: K, args: &[N]) -> N {
        self.called(self.kit.def(op), args)
    }

    pub fn suc(&mut self, n: N) -> N {
        let v = self.tc.m.con_value(self.kit.suc, &[self.shown(n)]);
        self.read(v, Val::NONE)
    }

    pub fn comparison(&mut self) -> DefId {
        *self.terms.compare.get_or_insert_with(|| {
            // The name is taken from the type of a member.
            self.kit.ordering(self.tc).0
        })
    }

    pub fn is_compare(&mut self, n: N) -> bool {
        matches!(self.head(n), Head::Op(d) if self.kit.operation(d).is_none() && d == self.comparison())
    }

    /// `compare a b`.
    pub fn compare(&mut self, a: N, b: N) -> N {
        let d = self.comparison();
        self.called(d, &[a, b])
    }

    /// The constructor does not tell its type, so the last part of its terms is their type.
    pub fn typed(&self, c: ConId) -> bool {
        let data = self.tc.m.data(self.tc.m.con_ref(c).data);
        !(data.info().closed && data.info().plain && data.levels == 0)
    }

    /// Its parts but for a type in last place.
    pub fn fields(&self, n: N) -> &[N] {
        let typed = match self.head(n) {
            Head::Con(c) => self.typed(c),
            Head::Rec(_) | Head::Code(Code::Lam, _) | Head::Unread(_) => true,
            Head::Unknown(t) => self.kids(n).len() > self.tc.m.terms.loose(t) as usize,
            _ => false,
        };
        &self.kids(n)[..self.kids(n).len() - usize::from(typed)]
    }

    /// All terms that these name, each once, in the order of the text; `enters` says into which parts the walk goes.
    pub fn walk(&mut self, tops: &[N], enters: impl Fn(&mut Self, N, usize) -> bool) -> Vec<N> {
        let (mut all, mut seen) = (Vec::new(), Set::default());
        let mut todo = Vec::from_iter(tops.iter().rev().copied());
        while let Some(n) = todo.pop() {
            if seen.insert(n) {
                all.push(n);
                for k in (0..self.kids(n).len()).rev() {
                    todo.extend(enters(self, n, k).then(|| self.kid(n, k)));
                }
            }
        }
        self.toil(all.len() as u64);
        all
    }

    pub fn all_within(&mut self, tops: &[N]) -> Vec<N> {
        self.walk(tops, |_, _, _| true)
    }

    /// The terms in which a hole stands, and their parts.
    pub fn over_holes(&mut self, tops: &[N]) -> Vec<N> {
        self.walk(tops, |s, n, _| s.node(n).holes)
    }

    /// The function under all applications, and the arguments.
    pub fn spine(&self, mut n: N) -> (N, Vec<N>) {
        let mut args = Vec::new();
        while self.head(n) == Head::App {
            args.push(self.kid(n, 1));
            n = self.kid(n, 0);
        }
        args.reverse();
        self.owes(1);
        (n, args)
    }

    /// Whether the type of another part, or of the whole, may depend on part `k`.
    pub fn is_leaned_on(&mut self, n: N, k: usize) -> bool {
        let (head, val) = (self.head(n), self.node(n).val);
        match head {
            _ if k >= self.fields(n).len() => true,
            Head::App => k == 1 && self.depends(self.kid(n, 0)),
            Head::Op(_) | Head::Suc => false,
            Head::Path => k == 0,
            Head::Con(c) => self.tc.m.con_of(c).3.named[k],
            Head::Rec(_) => {
                let ty = self.kids(n)[self.kids(n).len() - 1];
                let all = kept!(self.terms.leaned_on, (head, ty.0 as usize), {
                    let (ty, fields) = (self.type_head(n), self.fields(n).len());
                    let tele = self.tc.m.record_fields(ty).map(|it| it.1);
                    self.toil(fields as u64);
                    Rc::<[bool]>::from(
                        tele.map_or(vec![true; fields], |it| self.tc.m.named_later(it)),
                    )
                });
                all[k]
            }
            Head::Proj(label) => {
                let ty = self.type_head(self.kid(n, 0));
                (self.tc.m.record_fields(ty)).is_none_or(|(_, tele, labels)| {
                    let at = (self.tc.m.terms.labels(labels).iter()).position(|&it| it == label);
                    at.is_none_or(|at| self.tc.m.terms.mentions(tele[at], 0, at as u32))
                })
            }
            Head::Data(..) | Head::Record(..) => self.former_leans(head, val)[k],
            Head::Elim(sort) => k > 1 || k == 0 && self.motive_moves(self.kid(n, 1), sort),
            Head::Code(_, t) => {
                let first = self.terms.codes.first.get(&t);
                self.how.means.careful || first.is_none_or(|it| it.parts[k].leaned_on)
            }
            _ => true,
        }
    }

    /// Whether the function's result type names its argument.
    fn depends(&mut self, f: N) -> bool {
        if let Some(known) = self.node(f).depends {
            return known;
        }
        let ty = self.type_head(f);
        let it = ty.tag() != Tag::Pi
            || self.tc.mentions_its_variable(ty) && !self.tc.nothing_depends_on_it(self.cx, ty);
        self.terms.nodes[f.0 as usize].depends = Some(it);
        it
    }

    /// For each argument of a type former, whether the type of a later one names it.
    fn former_leans(&mut self, head: Head, ty: Val) -> Rc<[bool]> {
        kept!(self.terms.leaned_on, (head, 0), {
            let m = &mut *self.tc.m;
            let mut text = match head {
                Head::Data(d, sort, _) => m.data(d).info().sorts[sort as usize].former_ty,
                _ => {
                    m.record(RecId(m.aux(ty)))
                        .derived
                        .get()
                        .expect("installed")
                        .former_ty
                }
            };
            let mut all = Vec::new();
            while let Tn::Pi(_, rest) = m.node(text) {
                all.push(m.terms.mentions(rest, 0, 1));
                text = rest;
            }
            Rc::<[bool]>::from(all)
        })
    }

    /// Whether the motive of this sort names the subject or an index, as it is written.
    fn motive_moves(&self, cases: N, sort: u32) -> bool {
        let (Head::Code(Code::Cases, t), m) = (self.head(cases), &*self.tc.m) else {
            return true;
        };
        let Tn::App(e, args) = m.node(t) else {
            return true;
        };
        let Tn::Elim(d, ..) = m.node(e) else {
            return true;
        };
        let binds = 1 + m.data(d).sorts[sort as usize].indices.len() as u32;
        let mut motive = args[m.data(d).params.len() + sort as usize];
        for _ in 0..binds {
            let Tn::Lam(_, body) = m.node(motive) else {
                return true;
            };
            motive = body;
        }
        m.terms.mentions(motive, 0, binds)
    }

    /// The data type that a match, or its cases, takes apart.
    pub fn matched_type(&self, n: N) -> Option<DataId> {
        let cases = if let Head::Elim(_) = self.head(n) {
            self.kid(n, 1)
        } else {
            n
        };
        let Head::Code(Code::Cases, t) = self.head(cases) else {
            return None;
        };
        match self.tc.m.node(self.tc.m.terms.app(t)?.0) {
            Tn::Elim(d, ..) => Some(d),
            _ => None,
        }
    }

    /// No index, no path and no recursion.
    pub fn data_is_flat(&self, d: DataId) -> bool {
        let info = self.tc.m.data(d).info();
        info.plain && (info.cons.iter()).all(|c| c.recs.iter().all(Option::is_none))
    }

    /// Whether part `k` comes into sight with the term. Types in last place do not, nor the cases of a match on flat data, the parts of
    /// a function or record type, and calls that stand under a binder.
    pub fn counts(&mut self, n: N, k: usize) -> bool {
        match self.head(n) {
            _ if k >= self.fields(n).len() => false,
            Head::Elim(_) => k != 1 || !self.matched_type(n).is_some_and(|d| self.data_is_flat(d)),
            Head::Code(Code::Lam | Code::Cases, t) => {
                (self.terms.codes.first.get(&t)).is_none_or(|it| it.parts[k].plain)
            }
            Head::Unknown(_) => {
                let kind = self.tc.m.kind_of(self.node(n).val);
                matches!(kind, Some(Kind::RecordPart | Kind::DataPart))
            }
            Head::Code(..) => false,
            _ => true,
        }
    }

    /// The term's head over these values in place of its parts; not computed.
    pub fn rebuilt(&mut self, n: N, parts: &[Val]) -> Val {
        let (head, val, kids) = (self.head(n), self.node(n).val, self.kids(n).to_vec());
        self.over(head, val, &kids, parts)
    }

    fn over(&mut self, head: Head, val: Val, kids: &[N], parts: &[Val]) -> Val {
        let m = &mut *self.tc.m;
        let front = |m: &antt_values::Machine, n| m.parts(val).to(n).to_vec();
        match head {
            Head::App => m.app(parts[0], parts[1]),
            Head::Proj(label) => m.proj(parts[0], label),
            Head::Suc => m.con_value(self.kit.suc, parts),
            Head::Op(d) => m.call_value(d, Lenv::of(m.part(val, 0)), parts),
            Head::Con(c) => m.con_value(c, &parts[..m.con_ref(c).fields as usize]),
            Head::Rec(labels) => m.record_value(labels, &parts[..parts.len() - 1]),
            Head::Data(..) => m.like(val, [&front(m, 2), parts].concat()),
            Head::Record(..) => m.like(val, [&front(m, 1), parts].concat()),
            Head::Elim(_) if parts[1].tag() != Tag::Lam => {
                m.apps(parts[1], parts[2..].iter().chain(&parts[..1]).copied())
            }
            Head::Elim(sort) => {
                let indices = m.run_of(&parts[2..]);
                m.elim(sort, parts[1], indices, parts[0])
            }
            Head::Path => {
                let [a, b, family] = [1, 0, 3].map(|x| m.out().var(x));
                let path = self.tc.path_type(family, a, b);
                (self.tc.m).eval_with(Scope::empty(self.cx.env.lv), parts, path)
            }
            Head::Code(code, t) => {
                let same = self.with_its_own_text(code, val, kids, parts);
                same.unwrap_or_else(|| self.filled(t, parts))
            }
            Head::Unknown(t) => self.filled(t, parts),
            _ => val,
        }
    }

    /// A text whose free variables, in their order, have these values.
    pub(super) fn filled(&mut self, t: Tm, parts: &[Val]) -> Val {
        let mut env = vec![Val::STAR; self.tc.m.terms.loose(t) as usize];
        for (x, &v) in self.tc.m.free(t, false).zip(parts) {
            let at = env.len() - 1 - x as usize;
            env[at] = v;
        }
        (self.tc.m).eval_with(Scope::empty(self.cx.env.lv), &env, t)
    }

    /// The closure with other values for its variables, if only such parts change: then it can still be shown as a call.
    fn with_its_own_text(
        &mut self,
        code: Code,
        val: Val,
        kids: &[N],
        parts: &[Val],
    ) -> Option<Val> {
        self.tc.m.is_closure(val).then_some(())?;
        let (plan, text) = (self.code_plan(code, val), self.tc.m.text_in(val));
        let mut all = self.tc.m.parts(val).to_vec();
        let free = Vec::from_iter(self.tc.m.free(text, false));
        let (mut moved, mut met) = (Vec::new(), Set::default());
        for (k, part) in plan.parts.iter().enumerate() {
            match self.tc.m.terms.var(part.text) {
                Some(x) => {
                    let place = &mut all[1 + free.binary_search(&x).ok()?];
                    (met.insert(x) || *place == parts[k]).then_some(())?;
                    *place = parts[k];
                    moved.extend((parts[k] != self.shown(kids[k])).then_some(x));
                }
                None => (parts[k] == self.shown(kids[k])).then_some(())?,
            }
        }
        let terms = self.tc.m.terms;
        let stays = |it: &super::code::Part| {
            terms.var(it.text).is_some()
                || !moved.iter().any(|&x| terms.mentions(it.text, x, x + 1))
        };
        plan.parts.iter().all(stays).then_some(())?;
        let it = self.tc.m.with_parts(val, &all);
        let names = (parts.iter()).fold(Names(0), |all, &v| {
            let more = self.names_of(v);
            self.union(all, more)
        });
        self.names_no_more(it, names).then_some(it)
    }

    fn just(&mut self, x: u32) -> Names {
        Names(self.terms.sets.over(x, 0))
    }

    fn union(&mut self, a: Names, b: Names) -> Names {
        Names(self.terms.sets.both(a.0, b.0))
    }

    /// The places at which the search has bound these variables.
    fn needed_for(&mut self, it: Names) -> Needs {
        let terms = &mut self.terms;
        for set in terms.needed.len()..terms.sets.len() {
            let (x, rest) = terms.sets.cell(set as u32 + 1).expect("a cell");
            let below = rest.checked_sub(1).map(|k| terms.needed[k as usize]);
            let own = (x < STRAY).then(|| self.proofs.var(V(x)).needs);
            let [below, own] = [below, own].map(Option::unwrap_or_default);
            terms.needed.push(self.proofs.both(below, own));
        }
        let it = it.0.checked_sub(1).map(|k| terms.needed[k as usize]);
        it.unwrap_or_default()
    }

    fn names_no_more(&mut self, v: Val, than: Names) -> bool {
        let its = self.names_of(v);
        self.union(than, its) == than
    }

    /// The variables that the value names as it is spelled, with nothing computed.
    fn names_of(&mut self, root: Val) -> Names {
        let open = |v: Val| v.flags() & antt_values::value::OPEN != 0;
        let mut todo = vec![(root, false)];
        while let Some((v, ready)) = todo.pop() {
            if !open(v) || !ready && self.terms.names_in.contains_key(&v) {
                continue;
            }
            let it = if let View::Var(l) = self.view(v) {
                let binder = self.tc.m.binder_of(v);
                match self.proofs.var_at.get(&(l, binder)) {
                    _ if l < self.call.cx.depth => Names(0),
                    _ if l >= RIGID => self.just(l),
                    Some(&x) => self.just(x.0),
                    None => self.just(STRAY + binder % STRAY),
                }
            } else if ready {
                let parts = self.tc.m.parts(v).iter().filter(|&p| open(p));
                parts.fold(Names(0), |all, p| self.union(all, self.terms.names_in[&p]))
            } else {
                self.toil(3 + self.tc.m.parts(v).len() as u64 / 2);
                todo.push((v, true));
                todo.extend(self.tc.m.parts(v).iter().map(|p| (p, false)));
                continue;
            };
            self.terms.names_in.insert(v, it);
        }
        self.terms.names_in.get(&root).copied().unwrap_or_default()
    }

    /// The variables that the search has bound and the value names.
    pub fn bound_in(&mut self, v: Val) -> Vec<V> {
        let it = self.names_of(v);
        let ours = self.terms.sets.members(it.0).filter(|&x| x < STRAY);
        let mut all = Vec::from_iter(ours.map(V));
        self.toil(all.len() as u64);
        all.reverse();
        all
    }

    /// Whether all variables that it names are those of the context in hand.
    pub fn is_in_scope(&mut self, v: Val) -> bool {
        let it = self.names_of(v);
        let here = |x: u32| {
            self.owes(1);
            let var = (x < STRAY).then(|| self.proofs.var(V(x)));
            var.is_some_and(|it| {
                it.level < self.cx.depth && self.tc.m.at_level(self.cx.env, it.level) == it.val
            })
        };
        self.terms.sets.members(it.0).all(here)
    }

    /// It names no variable that the search has bound at another place. What a case leaves may name one that stood for a proof there.
    pub fn is_of_this_place(&mut self, v: Val) -> bool {
        (self.bound_in(v).into_iter()).all(|x| self.is_bound_here(x))
    }

    /// [`crate::Tc::held`], which may write the value in the context in hand; else by the type that the value carries.
    pub fn lies_in(&mut self, v: Val, ty: Val) -> bool {
        if self.is_in_scope(v) && self.is_of_this_place(ty) {
            return self.tc.held(self.cx, v, ty);
        }
        let v = self.tc.m.open(v);
        (self.tc.own_type(v)).is_some_and(|it| self.one_type(it, ty))
    }

    /// [`crate::Tc::type_in`] likewise, in `cx`, which extends the context in hand.
    pub fn type_in(&mut self, cx: Cx, v: Val) -> Option<Val> {
        if self.is_of_this_place(v) && !self.tc.names_a_rigid(v) {
            return self.tc.type_in(cx, v);
        }
        let v = self.tc.m.open(v);
        self.tc.own_type(v).or_else(|| {
            let head = self.force(v);
            let written = matches!(self.tc.m.kind_of(head), Some(Kind::RecTy | Kind::Ext));
            match written || matches!(head.tag(), Tag::Pi | Tag::Data) {
                true => self.universe_of(head).some(),
                false => self.tc.own_type(head),
            }
        })
    }

    /// The types of the variables that the search has bound here, below this level, have terms.
    pub fn binders_are_whole(&mut self, to: u32) -> bool {
        let (cx, from) = (self.cx, self.call.cx.depth);
        (from..to).all(|l| self.is_in_scope(self.tc.m.type_at(cx, l)))
    }

    /// The levels of the variables that the search has bound here, but for those whose types have no term here.
    pub fn bound_here(&mut self) -> Vec<u32> {
        let cx = self.cx;
        let mut all = self.tc.m.bound_from(cx, self.call.cx.depth);
        all.retain(|&l| self.is_in_scope(self.tc.m.type_at(cx, l)));
        all
    }

    /// The look-up in the context in hand, which writes the type, and the types of the variables that it names.
    pub fn look_up_here(&mut self, ty: Val) -> Option<Val> {
        self.binders_are_whole(self.cx.depth).then_some(())?;
        self.tc.look_up(self.cx, ty)
    }

    pub fn needs_of(&mut self, v: Val) -> Needs {
        let it = self.names_of(v);
        self.needed_for(it)
    }

    /// The type of field `k` of a value of the type `ty`, which is in head form; `NONE` if the value is none of that type.
    pub(super) fn type_of_field(&mut self, ty: Val, value: Val, k: usize) -> Val {
        let former = match self.view(value) {
            View::Con(c, _) => Ok(c),
            View::Rec(labels, _) => Err(labels),
            _ => return Val::NONE,
        };
        let fields = self.tc.m.parts(value);
        self.type_under(ty, former, k, |j| fields.get(j))
    }

    /// The same for a text, whose earlier fields have these values.
    pub(super) fn type_of_entry(&mut self, ty: Val, t: Tm, k: usize, earlier: &[Val]) -> Val {
        let former = match self.tc.m.node(t) {
            Tn::Con(c, _) => Ok(c),
            Tn::Rec(labels, _) => Err(labels),
            _ => return Val::NONE,
        };
        self.type_under(ty, former, k, |j| earlier[j])
    }

    fn type_under(
        &mut self,
        ty: Val,
        former: Result<ConId, Labels>,
        k: usize,
        field: impl Fn(usize) -> Val,
    ) -> Val {
        let m = &mut *self.tc.m;
        let which = match (m.view(ty), former) {
            (View::Data(d, ..), Ok(c)) if m.con_ref(c).data == d => m.con_ref(c).at,
            (View::Record(..) | View::RecTy(..), Err(labels)) if m.labels(ty) == labels => FIELDS,
            _ => return Val::NONE,
        };
        m.entry_type(ty, which, k, |_, j| field(j))
    }

    pub(super) fn names_no_more_than(&mut self, v: Val, other: Val) -> bool {
        let names = self.names_of(other);
        self.names_no_more(v, names)
    }

    /// It names no variable but those of these terms.
    pub(super) fn names_what_they_name(&mut self, v: Val, [a, b]: [N; 2]) -> bool {
        let names = self.union(self.node(a).names, self.node(b).names);
        self.names_no_more(v, names)
    }

    /// For an unread value, the term that it has been read as, and the other way round.
    pub fn twin(&self, n: N) -> Option<N> {
        self.terms.twins.get(&n).copied()
    }

    /// The type that a value carries with it (`Machine::typed`).
    pub(super) fn keeps_its_type(&self, v: Val) -> Option<Val> {
        let m = &*self.tc.m;
        (v.tag() == Tag::Cell && m.kind(v) == Kind::Put && m.aux(v) == u32::MAX)
            .then(|| m.part(v, 1))
    }
}
