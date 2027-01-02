// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What counts as a lemma, and when it comes into use. chosen.rs chooses its keys, matching.rs fits them to terms, levels.rs makes
//! the instances, and instances.rs says where and how often.

use super::facts::{Fact, From};
use super::proof::{P, Pf};
use super::says::{Says, St};
use super::terms::{Head, N};
use super::told::Count;
use super::trail::kept;
use super::trail::{Flag, Number, Once, Row, Stack, Table, undone};
use super::{Search, Try};
use crate::matcher::{Key as Named, Var};
use crate::roles::TurnRole;
use antt_values::{BitSet, Level, Levels, Map, Val, View};
use std::rc::Rc;

/// A function of more arguments is no lemma.
const ARGUMENTS: usize = 256;
/// For each so many functions at hand that have come into use, one more implication shares a turn.
const ONE_BY_ONE: u64 = 8;

undone! {
    pub struct InUse {
        /// in the order in which they came into use
        pub all: Stack<Rc<Lemma>>,
        listed: Flag,
        /// How many functions at hand have been met. Those that wait for their turn form a stack: `top` and, for each, the one `below`,
        /// as places plus one.
        met: Number,
        top: Number,
        /// how many have come into use
        turns: Number,
        below: Row<u32>,
        /// the types of the functions in use, each with its lemma's number
        stated: Table<(N, usize), u32>,
        /// the implications that came in for a stuck type
        came_in: Once<P>,
        pub(super) asked: super::asked::Asked,
        pub(super) anew: super::anew::InUse,
    }
}

/// A function, read at pattern levels, with a hole for each argument.
pub struct Lemma {
    /// its place among those that the search has read
    pub number: u32,
    /// that of the lemma of which it is another reading, or its own
    pub origin: u32,
    pub of: Source,
    pub ty: Val,
    /// the level parameters that an instance has to choose
    pub levels: Vec<u32>,
    /// the levels that this reading has chosen
    pub(super) fixed: Vec<(u32, Level)>,
    pub args: Vec<Arg>,
    /// the level of the first argument's hole; the others follow in a row
    pub first: u32,
    pub end: St,
    /// whether this lemma turns denials forward or equations backward (shared vocabulary with `omega`)
    pub(super) role: TurnRole<St, (N, N)>,
    pub keys: Vec<Key>,
    /// it is named in the list, bare
    pub listed: bool,
    /// it is a law of a large record
    pub large: bool,
    /// its keys stand in the fields of the dependent record in which it ends, or in what a truncation holds
    pub(super) inside: bool,
    /// the arguments that are no premises, for the matcher of types
    pub(super) vars: Vec<Var>,
    /// the powers and shifts whose exponents name a variable
    pub(super) powers: Vec<N>,
    /// the arguments in `⦃ ⦄` of which it takes fields, with the types and arguments in `⦃ ⦄` that their types name (anew.rs)
    pub(super) bundles: BitSet,
}

#[derive(Clone, Copy)]
pub enum Source {
    /// by its place in `Call::list`
    List(u32),
    AtHand(P),
}

pub struct Arg {
    pub hole: N,
    pub ty: Val,
    /// set if nothing later depends on it
    pub premise: Option<St>,
    pub in_brackets: bool,
    pub(super) put: Put,
    /// the variables that its type names
    pub(super) names: BitSet,
    /// it is a type, or a family of types
    pub(super) a_type: bool,
}

/// What stands for an argument in another reading of a lemma.
#[derive(Clone, Copy, PartialEq)]
pub enum Put {
    Hole,
    Given(Val),
    /// the successor of the hole
    Successor,
}

/// Another reading of this lemma: at these levels, with this in place of its arguments.
pub type Anew<'l> = (&'l Lemma, Vec<(u32, Level)>, Vec<Put>);

/// The lemma is taken where each call has a term in sight that fits it.
#[derive(Clone, Default)]
pub struct Key {
    /// 1 is in use from the start; 2 to 6 come in with the late means, in order (`keys_up_to`, `has_its_turn`)
    pub stage: u8,
    pub with: With,
    pub calls: Vec<N>,
    /// variables that a premise tells, by their places, each with its value over the others
    pub settled: Vec<(u32, N)>,
    /// a variable that a premise bounds is put at the greatest value of its bound
    pub at_the_greatest: bool,
    /// two numbers that are equal at the values fit a repeated variable, or a number with no variable
    pub by_values: bool,
    /// terms of the lemma, each with the constructor's value that it must be known to be
    pub is: Vec<(N, N)>,
    /// premises that apply a variable which the calls show, and are fitted after them
    pub then: Vec<N>,
    /// it is taken only where the first call's term is known equal to this variable's term
    pub known_equal: Option<N>,
}

/// The means with which a key comes into use.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum With {
    #[default]
    Any,
    WiderFits,
    Proofs,
}

/// How a key has met terms.
pub struct Fit {
    /// for each argument of the lemma, the term that stands for its hole, if the key shows it
    pub terms: Vec<Option<N>>,
    /// for each call of the key, the term that it fits
    pub at: Vec<N>,
}

impl Fit {
    pub fn new(terms: Vec<Option<N>>, at: &[N]) -> Fit {
        let at = at.to_vec();
        Fit { terms, at }
    }
}

/// A function at terms for its variables.
pub struct Instance {
    /// [`Lemma::origin`]
    pub lemma: u32,
    pub head: P,
    pub ty: Val,
    /// none for a premise
    pub terms: Vec<Option<Val>>,
    /// the same as terms of the graph, where they are read
    pub values: Vec<Option<N>>,
    /// a second instance at a fit, which only chooses other levels
    pub for_levels: bool,
}

/// What lasts for the search.
#[derive(Default)]
pub struct Kept {
    /// all that were read, by number
    pub read: Vec<Rc<Lemma>>,
    /// by place in the list, and by proof
    listed: Map<u32, Option<Rc<Lemma>>>,
    at_hand: Map<P, Option<Rc<Lemma>>>,
    /// for a function that states what another does: that one
    repeats: Map<u32, u32>,
    /// other readings, by the lemma and the types or the place of the successor
    pub(super) anew: Map<(u32, Vec<N>), Option<Rc<Lemma>>>,
    /// whether the first types have instances
    pub(super) found: Map<(u32, Vec<N>), bool>,
    /// applications by the top of their argument's type, and all that have been looked at for it
    pub(super) by_argument: Map<Option<super::matching::Top>, Vec<N>>,
    pub(super) filed: antt_values::Set<N>,
    /// the end of a law at a new variable
    pub(super) ends: Map<St, St>,
    pub(super) spent_anew: u64,
    pub(super) at_levels: Map<(u32, Levels), Option<(P, Val)>>,
}

impl Arg {
    pub fn is_a_variable(&self) -> bool {
        self.premise.is_none() && !matches!(self.put, Put::Given(_))
    }
}

impl Lemma {
    pub fn variables(&self) -> impl Iterator<Item = usize> {
        (0..self.args.len()).filter(|&k| self.args[k].is_a_variable())
    }

    pub fn premises(&self) -> impl Iterator<Item = St> {
        self.args.iter().filter_map(|it| it.premise)
    }
}

impl Search<'_, '_, '_> {
    /// The listed lemmas come into use at the first call; later calls look for keys inside their ends. Whether that brings anything.
    pub fn read_the_list(&mut self) -> Try<bool> {
        if std::mem::replace(&mut self.lemmas.listed.0, true) {
            return self.for_their_insides();
        }
        let (call, mut some) = (self.call, false);
        for k in (0..call.list.len() as u32).filter(|&k| call.list[k as usize].bare && !call.ground)
        {
            self.has_steps()?;
            if let Some(it) = self.listed(k)? {
                some |= self.comes_into_use(it, From::List(k))?;
            }
        }
        Ok(some)
    }

    /// The entry as a lemma.
    pub fn listed(&mut self, k: u32) -> Try<Option<Rc<Lemma>>> {
        Ok(kept!(self.of_lemmas.listed, k, {
            let entry = &self.call.list[k as usize];
            let f = &entry.function;
            self.lemma(
                Source::List(k),
                f.ty,
                (&f.in_brackets, &f.levels),
                [entry.bare, false, false],
                None,
            )?
        }))
    }

    /// The function at hand as a lemma.
    pub fn as_a_lemma(&mut self, it: Fact) -> Try<Option<Rc<Lemma>>> {
        if let (From::List(k), &Pf::Tm(term)) = (it.from, &self.proofs.row(it.by).is)
            && self.call.list[k as usize]
                .filled
                .is_none_or(|it| it.0 != term)
        {
            return self.listed(k);
        }
        let ty = self.ty(it.says);
        let known = self.of_lemmas.at_hand.get(&it.by);
        if let Some(known) = known.filter(|it| it.as_ref().is_none_or(|it| it.ty == ty)) {
            return Ok(known.clone());
        }
        let large = matches!(it.from, From::Large(_));
        let read = self.lemma(
            Source::AtHand(it.by),
            ty,
            (&[], &[]),
            [false, large, false],
            None,
        )?;
        self.of_lemmas.at_hand.insert(it.by, read.clone());
        Ok(read)
    }

    /// Whether the search has the means with which the key comes into use. They are noted as wanted.
    pub fn is_in_use(&mut self, with: With) -> bool {
        let (on, wanted) = match with {
            With::Any => return true,
            With::WiderFits => (self.how.means.wide, &mut self.met.wants.wide),
            With::Proofs => (self.how.means.proofs, &mut self.met.wants.proofs),
        };
        *wanted = true;
        on
    }

    /// The number of the lemma that was read from it, or of the one that it repeats.
    pub fn lemma_of(&self, of: Source) -> Option<u32> {
        let read = match of {
            Source::List(k) => self.of_lemmas.listed.get(&k),
            Source::AtHand(p) => self.of_lemmas.at_hand.get(&p),
        };
        let number = read?.as_ref()?.number;
        Some(*self.of_lemmas.repeats.get(&number).unwrap_or(&number))
    }

    pub fn all_lemmas(&self) -> &[Rc<Lemma>] {
        &self.of_lemmas.read
    }

    /// Whether it brings anything before the keys of stage 3.
    pub(super) fn comes_into_use(&mut self, it: Rc<Lemma>, from: From) -> Try<bool> {
        let mut brings = it.keys.iter().any(|key| key.stage < 3) || self.may_be_asked_for(&it);
        if it.variables().next().is_none() && !it.args.is_empty() {
            let fit = Fit::new(vec![None; it.args.len()], &[]);
            for one in self.instances_at(&it, &Key::default(), &fit)? {
                self.waits((one.head, one.ty), &one.terms, from, Some(it.origin))?;
                brings = true;
            }
        }
        if !self.ground {
            for &call in it.keys.iter().flat_map(|key| &key.calls) {
                if let Head::Record(r, _) = self.head(call) {
                    self.note_a_key(r);
                }
            }
            self.lemmas.all.push(it);
        }
        Ok(brings)
    }

    /// Brings the next function at hand into use, the one met last first, or a few implications. Whether there was one.
    pub fn one_more_function(&mut self) -> Try<bool> {
        for k in self.lemmas.met.0..self.facts.functions.len() as u64 {
            self.lemmas.below.set(k as u32, self.lemmas.top.0 as u32);
            (self.lemmas.top.0, self.lemmas.met.0) = (k + 1, k + 1);
        }
        // (after many turns, implications share one, so that idle ones do not cost the square of their number)
        let (mut taken, most) = (0, 1 + self.lemmas.turns.0 / ONE_BY_ONE);
        while let Some(k) = self.lemmas.top.0.checked_sub(1) {
            self.has_steps()?;
            let it = self.facts.functions[k as usize];
            let plain = self.is_an_implication(it);
            if taken == most || taken > 0 && !plain {
                break;
            }
            self.lemmas.top.0 = self.lemmas.below.get(k as u32).into();
            let is_in = k < self.witnesses.implications.0 && plain;
            if !is_in && self.takes_its_turn(it)? {
                taken = if plain { taken + 1 } else { most };
                self.lemmas.turns.0 += 1;
            }
        }
        Ok(taken > 0)
    }

    pub fn functions_to_come(&self) -> u32 {
        let below = |&k: &u32| Some(self.lemmas.below.get(k.checked_sub(1)?));
        let all = std::iter::successors(Some(self.lemmas.top.0 as u32), below).count() - 1;
        self.owes(all as u64 / 8);
        all as u32 + (self.facts.functions.len() as u64 - self.lemmas.met.0) as u32
    }

    fn takes_its_turn(&mut self, it: Fact) -> Try<bool> {
        if self.ground || self.is_an_implication(it) {
            self.an_implication(it)?;
            return Ok(true);
        }
        let Some(lemma) = self.as_a_lemma(it)? else {
            return Ok(false);
        };
        if lemma.variables().next().is_some() {
            let stated = (self.type_term(it.says), lemma.variables().count());
            if let Some(&first) = self.lemmas.stated.get(&stated) {
                self.of_lemmas.repeats.insert(lemma.number, first);
                return Ok(false);
            }
            self.lemmas.stated.insert(stated, lemma.number);
        }
        self.comes_into_use(lemma, it.from)
    }

    fn is_an_implication(&mut self, it: Fact) -> bool {
        matches!(self.says(it.says), Says::Implies(..)) && self.binds_nothing(it.says)
    }

    /// The implications at hand that end in a stuck type like this one come in. Whether there is one.
    pub fn implications_into(&mut self, ty: N) -> Try<bool> {
        // (where others read the term, that could change a value)
        if !self.ground && (self.tc.read_by_others() || self.tc.stands.unfoldable) {
            return Ok(false);
        }
        let (top, mut some) = (self.top(ty), false);
        for it in self.facts.functions.so_far() {
            let mut end = it.says;
            while let Says::Implies(_, rest) = self.says(end) {
                end = rest;
            }
            self.toil(2);
            if end != it.says && self.says(end) == Says::Opaque {
                let its = self.type_term(end);
                if self.top(its) == top {
                    if self.lemmas.came_in.insert(it.by) {
                        self.an_implication(it)?;
                    }
                    some = true;
                }
            }
        }
        Ok(some)
    }

    /// Where a record is sought by its name, all implications come in together.
    pub fn all_implications(&mut self) -> Try<bool> {
        let mut some = false;
        while let Some(&it) = (self.facts.functions).get(self.witnesses.implications.at()) {
            self.witnesses.implications.0 += 1;
            if self.is_an_implication(it) {
                self.an_implication(it)?;
                some = true;
            }
        }
        Ok(some)
    }

    /// After its premises comes no binder.
    fn binds_nothing(&mut self, mut it: St) -> bool {
        while let Says::Implies(_, end) = self.says(it) {
            self.toil(1);
            it = end;
        }
        !matches!(self.says(it), Says::ForAll | Says::Cube)
    }

    /// Reads a function type as a lemma. None if it has no argument or level, too many arguments, or an end that is no statement.
    pub(super) fn lemma(
        &mut self,
        of: Source,
        ty: Val,
        (marks, levels): (&[bool], &[u32]),
        [listed, large, inside]: [bool; 3],
        anew: Option<Anew>,
    ) -> Try<Option<Rc<Lemma>>> {
        let (mut open, mut end, first) = (Vec::new(), ty, self.tc.next_rigid());
        while let Some((dom, pi)) = self.tc.term_pi(end) {
            if open.len() == ARGUMENTS {
                self.cut(Count::Arguments);
                return Ok(None);
            }
            let put = anew.as_ref().and_then(|it| it.2.get(open.len()));
            let (x, put) = (self.tc.rigid(dom).1, *put.unwrap_or(&Put::Hole));
            let at = match put {
                Put::Hole => x,
                Put::Given(v) => v,
                Put::Successor => self.tc.m.con_value(self.kit.suc, &[x]),
            };
            end = self.tc.m.pi_cod(pi, at);
            open.push((dom, pi, x, put));
        }
        if open.is_empty() && levels.is_empty() {
            return Ok(None);
        }
        let brought = std::mem::take(&mut self.terms.brought);
        let (mut args, before) = (Vec::new(), self.terms.len());
        for (k, &(dom, pi, x, put)) in open.iter().enumerate() {
            self.has_steps()?;
            let (named, mut premise) = (self.tc.mentions_its_variable(pi), None);
            let a_type = self.is_a_family(dom);
            if !(named && a_type) && put == Put::Hole {
                let says = self.stated(dom);
                let drops = match self.says(says) {
                    Says::Le(..) | Says::Eq(..) | Says::Opaque => true,
                    // (an argument that a listed term leaves blank, and that only a redex names)
                    Says::Data => {
                        !listed
                            && matches!(of, Source::List(_))
                            && named
                            && !super::list::is_named_after(self.tc, self.call.cx, ty, k)
                    }
                    _ => false,
                };
                premise =
                    (!named || drops && self.tc.nothing_depends_on_it(self.cx, pi)).then_some(says);
            }
            let (hole, in_brackets) = (self.read(x, dom), marks.get(k) == Some(&true));
            let names = self.holes_of(dom, first);
            args.push(Arg {
                hole,
                ty: dom,
                premise,
                in_brackets,
                put,
                names,
                a_type,
            });
        }
        let end = self.stated(end);
        if !self.is_a_statement(end)? {
            self.terms.brought = brought;
            return Ok(None);
        }
        let var = |(k, it): (u32, &Arg)| Var {
            key: Named::Rigid(first + k),
            own: 0,
            ty: it.ty,
        };
        let vars = (0..)
            .zip(&args)
            .filter(|it| it.1.is_a_variable())
            .map(var)
            .collect();
        let number = self.of_lemmas.read.len() as u32;
        let levels = levels.to_vec();
        let keys = Vec::new();
        let (origin, fixed) = anew.map_or((number, Vec::new()), |it| (it.0.origin, it.1));
        let mut it = Lemma {
            number,
            origin,
            fixed,
            bundles: BitSet::default(),
            of,
            ty,
            levels,
            args,
            first,
            end,
            role: TurnRole::AtAtoms,
            keys,
            listed,
            large,
            inside,
            vars,
            powers: Vec::new(),
        };
        if !self.ground {
            it.role = self.role_of(&it);
            it.keys = self.keys_of(&it);
            it.powers = self.powers_in(before);
            it.bundles = self.bundles_of(&it, before);
        }
        self.terms.brought = brought;
        let it = Rc::new(it);
        self.of_lemmas.read.push(it.clone());
        Ok(Some(it))
    }

    /// A universe, or a function type that ends in one, as it is written.
    pub(super) fn is_a_family(&mut self, ty: Val) -> bool {
        let head = self.force(ty);
        match self.view(head) {
            View::Type(_) => true,
            View::Pi(_, mut end) => {
                while let antt_values::Node::Pi(_, rest) = self.tc.m.node(end) {
                    end = rest;
                }
                matches!(self.tc.m.node(end), antt_values::Node::Type(_))
            }
            _ => false,
        }
    }
}
