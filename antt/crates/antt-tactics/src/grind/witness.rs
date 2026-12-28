// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Values for the fields of a goal that later fields name: those that the later fields tell, then guesses from a short list.

use super::facts::From;
use super::matching::Top;
use super::proof::{Of, P, Pf};
use super::says::{Says, St};
use super::search::Goal;
use super::terms::{Head, N};
use super::told::{Count, Outside};
use super::trail::kept;
use super::trail::{Flag, Number, Once, Table, undone};
use super::{Search, Stop, Try, plain};
use crate::int::Int;
use crate::omega::kit::K;
use antt_values::cube::FIELDS;
use antt_values::{Map, Set, Val, View};
use std::rc::Rc;

/// The steps for values before lemmas are taken, before the first split, and for the rest after a constant such as `0` or `[]`.
const SHARES: [u64; 3] = [40_000, 300_000, 3_000];
/// How many candidates are taken from what is in sight, and how many constructors a type may have whose constants are tried.
const CANDIDATES: usize = 6;
/// No greater numeral is tried; under a bound up to `FEW` each number is.
const SMALL: i128 = 16;
const FEW: i128 = 8;
/// How deep later fields are looked into.
const DEEP: u32 = 8;

/// The least share for values in the try of a premise, so that the shares of records inside records do not dwindle.
const LEAST: u64 = 8_000;

/// Where a constructed record value is delivered once all of its fields are filled.
enum RecordInto<'a> {
    Outer {
        it: St,
        done: &'a Filled,
    },
    Parent {
        parent: &'a RecordInto<'a>,
        field: St,
        holes: &'a [Val],
        done: &'a Filled,
        head: Val,
        labels: antt_values::Labels,
    },
}

impl RecordInto<'_> {
    fn outer_st(&self) -> St {
        let mut into: &RecordInto<'_> = self;
        loop {
            match into {
                RecordInto::Outer { it, .. } => return *it,
                RecordInto::Parent { parent, .. } => into = parent,
            }
        }
    }
}

undone! {
    pub struct Witnesses {
        /// for each record that is a goal, the first fields, which need no guess
        begun: Table<St, Filled>,
        /// the records that are sought whole before they are built
        whole: Once<St>,
        /// the tries made, each with how much was known if it is made again when more is
        tried: Once<(St, Moment, u64, u64)>,
        /// the equations that are being proved by their fields
        pub by_fields: Once<(N, N)>,
        /// the records at hand stay shut
        pub unopened: Flag,
        /// but for those that the goal binds
        pub but_the_goals: Flag,
        /// what follows a constant has to be immediate, so only constants are tried, and nothing is sought whole but by its name
        pub brief: Flag,
        /// the records that have such a constant
        after_a_constant: Once<St>,
        /// a declared record is sought as it stands
        pub by_name: Flag,
        /// what the types of records that are goals hold
        held: Once<Val>,
        /// a premise is being proved, or what a truncation holds, so any value serves; the try to come is for a side of the goal
        pub free: Flag,
        pub for_the_goal: Flag,
        /// a stuck goal that has computed is not taken apart
        pub stays: Flag,
        /// how far the functions at hand have been gone through, where all implications come in together
        pub implications: Number,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Hash)]
pub enum Moment {
    BeforeLemmas,
    BeforeSplits,
    AtADeadEnd,
    /// numbers at the bounds that later fields set
    AtBounds,
    /// numbers that solve an equation, and successors
    Solved,
}

/// The first fields of a record.
#[derive(Clone, Default)]
struct Filled {
    values: Vec<Val>,
    proofs: Vec<P>,
}

/// What lasts for the search.
#[derive(Default)]
pub struct Kept {
    /// for a record type, a hole for each field that a later field names, else `NONE`
    holes: Map<St, Rc<[Val]>>,
    pub inside: Map<St, Inside>,
    /// the steps that `still_whole` has taken in vain
    pub stayed: u64,
    /// for a function, the head of the stuck type in which it ends
    pub ends: Map<St, Option<Top>>,
    /// orders and equations that were proved as goals
    pub proved: Map<St, P>,
    /// values at which the rest was not proved, and fields that stayed open, with the context and how much was known
    failed: Set<(St, Vec<Val>, Val, u64)>,
    /// for a record and its first values, the candidate whose try was broken off, which goes first until it has been tried to the end
    owed: Map<(St, Vec<Val>), N>,
    /// for a record, how often a lemma's try at it was broken off
    pub pairs_owed: Map<St, u64>,
    /// the same as `owed` where a later one may be taken, of which a note then tells
    passed: Map<(St, Vec<Val>), N>,
}

/// What a part of the goal holds, through records and the ends of functions.
#[derive(Clone, Copy, Default)]
pub struct Inside {
    pub a_value: bool,
    /// a function that binds a variable, or a named predicate
    pub a_law: bool,
    /// one or the other, also in a premise or in a side of a sum
    pub further_in: bool,
}

/// A statement in a later field, and whether it has to hold: it stands under records alone.
type Later = (St, bool);

enum Field {
    Proved,
    /// an element of a stuck type or a family, on which later fields depend
    Element,
    Value,
}

impl Search<'_, '_, '_> {
    /// A record in which a field names another, or that cannot be built.
    pub fn with_values_for_fields(&mut self, goal: Goal) -> Try<P> {
        let it = goal.is;
        if self.is_shut(it) {
            return self.sought_whole(goal);
        }
        let proved = self.begins_with_a_proof(it)?;
        let first = proved && (self.names_a_call(it) || self.may_come_whole(it, true));
        let since = self.breaks();
        if first && let Ok(p) = self.whole_or_built(goal) {
            return Ok(p);
        } else if first && self.held_inside(it).a_value {
            self.chooses_on(since)?;
        }
        match self.fill(it, Filled::default(), None) {
            Ok(Ok(p)) => Ok(p),
            Ok(Err(begun)) => {
                self.witnesses.begun.insert(it, begun);
                self.wants_an_element(it);
                self.note_what_the_type_holds(it);
                self.see_fields_that_force(it);
                self.see_statement(it);
                self.close(goal)
            }
            Err(no) if proved && !first && !no.is_final() && self.may_come_whole(it, false) => {
                if self.held_inside(it).a_value {
                    self.chooses_on(since)?;
                }
                self.whole_or_built(goal).or(Err(no))
            }
            Err(no) => Err(no),
        }
    }

    /// The values of the variables that the record type names are known to congruence, and may tell a value as the other side of an
    /// equation; the text under its binders may not.
    fn note_what_the_type_holds(&mut self, it: St) {
        let head = self.former(it);
        for v in self.tc.m.parts(head).from(1).to_vec() {
            let it = self.force(v);
            self.witnesses.held.insert(it);
            if !self.ground && it.neutral() {
                let n = self.read(v, Val::NONE);
                self.add(n);
            }
        }
    }

    /// A field that a later equation holds against a constructor's value is in sight, so that its form is found out.
    fn see_fields_that_force(&mut self, it: St) {
        let done = self.witnesses.begun.get(&it).cloned().unwrap_or_default();
        let next = self.holes(it)[done.values.len()];
        for (it, firm) in self.later(it, &done.values, next) {
            if let (Says::Eq(a, b), true) = (self.says(it), firm) {
                let (p, t) = if self.node(a).holes { (a, b) } else { (b, a) };
                if let (Head::Con(_), Head::Proj(_), false) =
                    (self.head(p), self.head(t), self.node(t).holes)
                {
                    self.see(t);
                }
            }
        }
    }

    /// Seeks the record whole, then builds it, on half of the steps that are left.
    fn whole_or_built(&mut self, goal: Goal) -> Try<P> {
        let half = self.until.saturating_sub(self.steps()) / 2;
        self.a_try(half, |s| {
            s.witnesses.begun.insert(goal.is, Filled::default());
            s.witnesses.whole.insert(goal.is);
            s.sought_whole(goal)
        })
    }

    fn sought_whole(&mut self, goal: Goal) -> Try<P> {
        let n = self.type_term(goal.is);
        self.see(n);
        self.close(goal)
    }

    /// The first field that a later one names is a statement.
    fn begins_with_a_proof(&mut self, it: St) -> Try<bool> {
        let (holes, fields) = (self.holes(it), self.at_holes(it));
        let first = holes.iter().position(|&x| x != Val::NONE);
        first.map_or(Ok(false), |k| self.is_a_statement(fields[k]))
    }

    /// A declared record with a field of a call among its arguments.
    fn names_a_call(&mut self, it: St) -> bool {
        let head = self.former(it);
        matches!(self.view(head), View::Record(..)) && {
            let n = self.type_term(it);
            let of_a_call = |&x: &N| {
                matches!(self.head(x), Head::Proj(_)) && self.head(self.kid(x, 0)) == Head::App
            };
            self.kids(n).iter().any(of_a_call)
        }
    }

    /// What the form of the goal allows at this moment: values for a record's fields, the parts of an equation, a split for a sum,
    /// what a stuck type has computed to.
    pub fn try_values(&mut self, goal: Goal, at: Moment) -> Try<Option<P>> {
        let it = goal.is;
        if self.says(it) != Says::Record {
            return match at {
                Moment::BeforeLemmas => self.by_the_other_constant(goal),
                Moment::BeforeSplits => self.by_two_orders(goal),
                Moment::AtADeadEnd if self.says(it) == Says::Sum => {
                    let open = self.a_side_turns_on(goal)?;
                    open.map(|it| self.split(it, goal)).transpose()
                }
                Moment::AtADeadEnd if self.witnesses.stays.0 => Ok(None),
                Moment::AtADeadEnd if self.says(it) == Says::Opaque => self.as_computed(it),
                Moment::AtADeadEnd if *self.way.kept_whole.get() == Some(it) => Ok(None),
                Moment::AtADeadEnd => self.by_the_parts_of_an_equation(goal),
                _ => Ok(None),
            };
        }
        let whole = self.witnesses.whole.contains(&it);
        let known = self.how_much_is_known();
        let (share, depth) = match at {
            _ if self.ground && at != Moment::AtADeadEnd && !whole => return Ok(None),
            Moment::BeforeLemmas if whole => return self.a_pair_from_a_lemma(it, true),
            Moment::BeforeLemmas => (SHARES[0], self.facts.large_opened.0),
            Moment::BeforeSplits => (SHARES[1], 0),
            Moment::AtADeadEnd => (u64::MAX, known),
            _ => (SHARES[1], known),
        };
        // (the try of a premise keeps steps for its later moments)
        let left = self.until.saturating_sub(self.steps());
        let share = match self.premises.trying.is_empty() {
            true => share,
            false => share.min((left / 4).max(LEAST)),
        };
        if !self.witnesses.tried.insert((it, at, depth, self.epoch())) {
            return Ok(None);
        }
        let since = self.breaks();
        if let found @ Some(_) = self.a_pair_from_a_lemma(it, at > Moment::BeforeLemmas)? {
            return Ok(found);
        } else if !self.may_choose_on(since) {
            return Ok(None);
        }
        let Some(begun) = self.witnesses.begun.get(&it).cloned() else {
            return Ok(None);
        };
        if at > Moment::AtADeadEnd && self.see_what_is_fixed(it, &begun) {
            return self.close(goal).map(Some);
        }
        match self.a_try(share, |s| s.fill(it, begun, Some(at))) {
            Ok(done) => Ok(done.ok()),
            Err(Stop::Count(count)) if share == u64::MAX => Err(Stop::Count(count)),
            Err(_) => Ok(None),
        }
    }

    /// Brings into sight the calls in later fields that name no field to come; at a choice, those alone of an equation that
    /// forces the value. Whether one is new.
    fn see_what_is_fixed(&mut self, it: St, done: &Filled) -> bool {
        let (next, before) = (self.holes(it)[done.values.len()], self.equal.seen.len());
        let mut todo = Vec::new();
        let chooses = self.chooses();
        for (it, firm) in self.later(it, &done.values, next) {
            match self.says(it) {
                Says::Eq(a, b) if chooses => {
                    let (p, t) = if self.node(a).holes { (a, b) } else { (b, a) };
                    let solves = |s: &mut Self| {
                        let x = s.read(next, Val::NONE);
                        s.linear_in(x, p).is_some_and(|it| it.0.is_pos())
                    };
                    let forces = matches!(self.head(p), Head::Con(_)) || solves(self);
                    todo.extend(
                        [p, t]
                            .into_iter()
                            .filter(|_| firm && forces && !self.node(t).holes),
                    );
                }
                _ if chooses => {}
                Says::Le(a, b) | Says::Eq(a, b) => todo.extend([a, b]),
                Says::Opaque => todo.push(self.type_term(it)),
                _ => {}
            }
        }
        let mut met = Set::default();
        while let Some(n) = todo.pop() {
            self.toil(1);
            match (self.node(n).holes, self.head(n)) {
                _ if !met.insert(n) => {}
                (true, Head::App) => todo.extend(self.spine(n).1),
                (true, Head::Op(_) | Head::Suc | Head::Con(_)) => todo.extend(self.fields(n)),
                (false, Head::App | Head::Elim(_)) => self.see(n),
                _ => {}
            }
        }
        self.equal.seen.len() > before
    }

    /// A number that grows with the facts, the equations and the means.
    fn how_much_is_known(&self) -> u64 {
        ((self.facts.all.len() + self.equal.joined.len()) as u64) << 8 | self.epoch()
    }

    /// The goal is a record for whose fields no value was found.
    pub fn lacks_a_value(&self, goal: Goal) -> bool {
        self.witnesses.begun.get(&goal.is).is_some()
    }

    /// Fills the fields after those that are done. With no moment nothing is guessed, and `Err` has the fields before the first that
    /// needs a guess.
    fn fill(&mut self, it: St, mut done: Filled, at: Option<Moment>) -> Try<Result<P, Filled>> {
        self.descend();
        let (head, holes) = (self.former(it), self.holes(it));
        while let Some(&hole) = holes.get(done.values.len()) {
            self.has_steps()?;
            let k = done.values.len();
            let ty = (self.tc.m).entry_type(head, FIELDS, k, |_, j| done.values[j]);
            let field = self.stated(ty);
            let later = self.later(it, &done.values, hole);
            let hole = hole.some().map(|x| self.read(x, Val::NONE));
            let kind = self.kind_of_field(field, hole, &later)?;
            let told = match kind {
                Field::Proved => hole.and_then(|_| self.carried_by_a_pair(field)),
                _ => hole.and_then(|x| self.told(x, &later)),
            };
            let value = match (kind, told, at) {
                (Field::Proved, None, _) => {
                    if hole.is_none() && self.turns_on_an_order((it, &done), field, at)? {
                        return Err(Stop::Open(None));
                    }
                    let try_rec =
                        !self.witnesses.brief.0 && hole.is_some() && self.is_open_record(field);
                    if !try_rec {
                        let p = self.prove_unless_it_failed(field)?;
                        done.proofs.push(p);
                        (done.values).push(hole.map_or(Val::STAR, |_| self.as_value(p, ty)));
                        continue;
                    }
                    let proved = self.a_try(u64::MAX, |s| {
                        let p = s.prove_unless_it_failed(field)?;
                        let mut next = done.clone();
                        next.proofs.push(p);
                        next.values.push(s.as_value(p, ty));
                        s.fill(it, next, at)
                    });
                    match proved {
                        Ok(done) => return Ok(done),
                        Err(Stop::Count(count)) if count != Count::Instances => {
                            return Err(Stop::Count(count));
                        }
                        Err(_) => match at {
                            None => return Ok(Err(done)),
                            Some(at) => {
                                let r_head = self.former(field);
                                let r_holes = self.record_holes(r_head);
                                return self
                                    .fill_record(
                                        (it, &done),
                                        field,
                                        &r_holes,
                                        Filled::default(),
                                        at,
                                    )
                                    .map(Ok);
                            }
                        },
                    }
                }
                (_, Some(t), _) if self.is_of_type(t, ty) => self.shown(t),
                (_, _, None) => return Ok(Err(done)),
                (kind, _, Some(at)) => {
                    let element = matches!(kind, Field::Element);
                    return (self.guess((it, done), (field, hole, element), &later, at)).map(Ok);
                }
            };
            done.proofs.push(self.val(value, ty));
            done.values.push(value);
        }
        let (ty, labels) = (self.ty(it), self.tc.m.labels(head));
        Ok(Ok(
            self.pf(Pf::Rec(labels, done.proofs.into()), Of::Type(ty))
        ))
    }

    /// For `grind_qf`, at an order that the arithmetic alone does not give, the later fields are tried first. If they stay open, the
    /// candidate fails. If they are proved and the order holds at the values, it is noted, to be made a case. Whether to give the candidate up.
    fn turns_on_an_order(
        &mut self,
        (it, done): (St, &Filled),
        field: St,
        at: Option<Moment>,
    ) -> Try<bool> {
        let Says::Le(a, b) = self.says(field) else {
            return Ok(false);
        };
        if !self.ground || at.is_none() || self.follows_le(a, b)?.is_some() {
            return Ok(false);
        }
        let mut more = done.clone();
        more.values.push(Val::STAR);
        more.proofs.push(self.refl(a));
        let rest = self.a_try(SHARES[2], |s| s.fill(it, more, at));
        let lacks = matches!(rest, Ok(Ok(_))) && self.value(a) <= self.value(b);
        if lacks && !self.of_premises.lacked.contains(&(a, b)) {
            self.of_premises.lacked.push((a, b));
        }
        // (the value would not compute under that case, so an order with a short proof, or beside a value that others read, is proved here)
        let short = |s: &mut Self| s.under(|s, _| s.prove(field));
        let waits = lacks && !self.how.means.holds_back && self.a_try(SHARES[2], short).is_err();
        Ok(waits || !matches!(rest, Ok(Ok(_)) | Err(Stop::Count(_))))
    }

    /// A field that stayed open beside one candidate, and does not name it, stays open beside the next.
    fn prove_unless_it_failed(&mut self, field: St) -> Try<P> {
        let known = self.how_much_is_known() << 8 | self.way.stage.0;
        let key = (
            self.first_to_say(field),
            Vec::new(),
            self.cx.env.list,
            known,
        );
        if self.tries > 0 && self.of_witnesses.failed.contains(&key) {
            return Err(Stop::Open(None));
        }
        let since = self.breaks();
        let done = self.under(|s, _| s.prove(field));
        let cut = self.breaks() > since && self.a_cut_bars();
        if matches!(done, Err(Stop::Open(None))) && !(self.witnesses.brief.0 || cut) {
            self.of_witnesses.failed.insert(key);
        }
        done
    }

    fn holes(&mut self, it: St) -> Rc<[Val]> {
        kept!(self.of_witnesses.holes, it, {
            let head = self.former(it);
            let named = self.tc.m.named_later(self.tc.m.tele(head, FIELDS));
            let mut all = Vec::new();
            for (k, named) in named.into_iter().enumerate() {
                all.push(match named {
                    true => {
                        let ty = self.tc.m.entry_type(head, FIELDS, k, |_, j| all[j]);
                        self.tc.rigid(ty).1
                    }
                    false => Val::NONE,
                });
            }
            Rc::<[Val]>::from(all)
        })
    }

    /// What the fields that name the next one state, through records and sums, with `next` in its place.
    fn later(&mut self, it: St, values: &[Val], next: Val) -> Vec<Later> {
        let (head, holes, k) = (self.former(it), self.holes(it), values.len());
        let (tele, mut todo) = (self.tc.m.tele(head, FIELDS), Vec::new());
        for j in (k + 1..tele.len()).rev().filter(|_| holes[k] != Val::NONE) {
            self.toil(1);
            let x = (j - 1 - k) as u32;
            if self.tc.m.terms.mentions(tele[j], x, x + 1) {
                let to_come = |i| if i == k { next } else { holes[i] };
                let earlier = |_: &mut _, i| values.get(i).map_or_else(|| to_come(i), |&v| v);
                let ty = self.tc.m.entry_type(head, FIELDS, j, earlier);
                todo.push((self.stated(ty), true, 0));
            }
        }
        self.expand_later(todo)
    }

    fn expand_later(&mut self, mut todo: Vec<(St, bool, u32)>) -> Vec<Later> {
        let (mut found, far) = (Vec::new(), self.reads_at_length());
        while let Some((it, outer, deep)) = todo.pop() {
            self.toil(1);
            let (mut inner, firm) = match self.says(it) {
                Says::Each => (self.parts(it).to_vec(), outer),
                Says::Record => (self.at_holes(it), outer),
                Says::Sum => (self.inner(it), false),
                _ => (Vec::new(), outer),
            };
            found.push((it, outer));
            inner.dedup();
            let goes_on = deep < DEEP || far && deep < 8 * DEEP && found.len() < 2_000;
            let inner = inner.into_iter().rev().filter(|_| goes_on);
            todo.extend(inner.map(|it| (it, firm, deep + 1)));
        }
        found
    }

    /// The types of the fields, at holes for those that they name.
    pub fn at_holes(&mut self, it: St) -> Vec<St> {
        let (head, holes) = (self.former(it), self.holes(it));
        let each = |k| {
            let ty = self.tc.m.entry_type(head, FIELDS, k, |_, j| holes[j]);
            self.stated(ty)
        };
        (0..holes.len()).map(each).collect()
    }

    fn kind_of_field(&mut self, field: St, hole: Option<N>, later: &[Later]) -> Try<Field> {
        let ty = self.ty(field);
        if !(self.is_a_statement(field)? || self.holds_nothing(ty, 1)) {
            return Ok(Field::Value);
        }
        let chosen = self.says(field) == Says::Opaque
            && hole.is_some_and(|x| {
                later.iter().any(|&(it, _)| {
                    let by_parts = matches!(self.says(it), Says::Each | Says::Record | Says::Sum);
                    (!by_parts || self.predicate(it).is_some()) && {
                        let n = self.type_term(it);
                        self.names(n, x)
                    }
                })
            });
        Ok(if chosen {
            Field::Element
        } else {
            Field::Proved
        })
    }

    /// Whether the hole stands in the term, or may.
    fn names(&mut self, n: N, hole: N) -> bool {
        let (mut todo, mut seen) = (vec![n], Set::default());
        while let Some(n) = todo.pop() {
            self.toil(1);
            if n == hole
                || matches!(self.head(n), Head::Unknown(_) | Head::Unread(_)) && self.node(n).holes
            {
                return true;
            }
            todo.extend(
                (self.kids(n).iter()).filter(|&&it| self.node(it).holes && seen.insert(it)),
            );
        }
        false
    }

    /// The other side of the first equation that has the hole for a side, if it names no field to come.
    fn told(&mut self, hole: N, later: &[Later]) -> Option<N> {
        (later.iter().filter(|it| it.1)).find_map(|&(it, _)| match self.says(it) {
            Says::Eq(x, t) | Says::Eq(t, x) if x == hole && !self.node(t).holes => Some(t),
            _ => None,
        })
    }

    /// For a field that holds data on which no later statement depends: an element that a dependent record at hand holds.
    fn carried_by_a_pair(&mut self, field: St) -> Option<N> {
        let ty = self.ty(field);
        let data =
            self.says(field) == Says::Opaque && !plain::no_value(self.tc, &self.kit, self.cx, ty);
        data.then(|| self.in_pairs(ty, true).first().copied())?
    }

    pub fn is_of_type(&mut self, n: N, ty: Val) -> bool {
        let its = self.type_of(n);
        self.one_type(its, ty)
    }

    /// Tries each candidate in turn, until the later fields are proved.
    fn guess(
        &mut self,
        (it, done): (St, Filled),
        (field, hole, element): (St, Option<N>, bool),
        later: &[Later],
        at: Moment,
    ) -> Try<P> {
        let ty = self.ty(field);
        let mut all = self.candidates((it, field), hole, later, at)?;
        let a_number = self.of_numbers_type(field);
        if let (Some(x), Moment::Solved) = (hole.filter(|_| a_number), at) {
            let above = self.suc(x);
            let later = self.later(it, &done.values, self.node(above).val);
            let below = self.where_calls_fit((x, ty), &later)?;
            all.extend(below.into_iter().map(|n| (self.suc(n), false)));
        }
        let (place, mut past) = ((it, done.values.clone()), false);
        let owed = self.of_witnesses.owed.get(&place).copied();
        all.sort_by_key(|it| Some(it.0) != owed);
        let with = |mut done: Filled, value, proof| {
            done.values.push(value);
            done.proofs.push(proof);
            done
        };
        // (all are tried with the first means; with those of a later stage only once that has nothing else to add)
        let (now, known) = (self.way.stage.0, self.how_much_is_known());
        let last = (self.holes(it)[done.values.len() + 1..].iter()).all(|&x| x == Val::NONE);
        let late = now > 0 && at > Moment::AtADeadEnd;
        let stages = [0, now].into_iter().take(1 + usize::from(late));
        for (stage, (n, brief)) in stages.flat_map(|s| all.iter().map(move |&it| (s, it))) {
            let value = self.shown(n);
            let more = with(done.clone(), value, self.val(value, ty));
            let key = (
                it,
                more.values.clone(),
                self.cx.env.list,
                known << 8 | stage << 1 | u64::from(brief),
            );
            if self.of_witnesses.failed.contains(&key) {
                continue;
            }
            let share = match brief {
                true if owed == Some(n) => SHARES[1],
                true => SHARES[2],
                false => u64::MAX,
            };
            let rest = |s: &mut Self| {
                s.way.stage.0 = stage;
                s.witnesses.brief.0 |= brief;
                if brief {
                    s.witnesses.after_a_constant.insert(it);
                }
                s.fill(it, more, Some(at))
            };
            let since = self.breaks();
            let passes = |s: &mut Self| {
                s.met.passed_a_cut = false;
                let later = s.later(it, &done.values, value);
                s.may_pass_over(&Vec::from_iter(later.iter().map(|it| it.0)), since)
            };
            match self.a_try(share, rest) {
                Ok(Ok(p)) => {
                    past |= (self.of_witnesses.passed.get(&place)).is_some_and(|&it| it != n);
                    self.call.chose_past_a_cut.update(|it| it || past);
                    return Ok(p);
                }
                done if !passes(self) => {
                    self.of_witnesses.owed.insert(place, n);
                    return match done {
                        Err(Stop::Count(count)) if !brief => Err(Stop::Count(count)),
                        _ => Err(Stop::Open(None)),
                    };
                }
                Err(Stop::Count(count)) if !brief && count != Count::Instances => {
                    return Err(Stop::Count(count));
                }
                _ if last => _ = self.of_witnesses.failed.insert(key),
                _ => {}
            }
            if std::mem::take(&mut self.met.passed_a_cut) {
                past = true;
                self.of_witnesses.passed.entry(place.clone()).or_insert(n);
            }
            if self.of_witnesses.owed.remove(&place).is_some() {
                self.met.choice_cut = None;
            }
        }
        if element {
            let p = self.under(|s, _| s.prove(field))?;
            // (it is no candidate, so the later fields know nothing of it)
            let it_is = match self.chooses() {
                true => self.as_unknown(p, ty),
                false => self.as_value(p, ty),
            };
            let more = with(done.clone(), it_is, p);
            if let Ok(p) = self.fill(it, more, Some(at))? {
                return Ok(p);
            }
        }
        if !self.witnesses.brief.0 && hole.is_some() && self.is_open_record(field) {
            let r_head = self.former(field);
            let r_holes = self.record_holes(r_head);
            match self.fill_record((it, &done), field, &r_holes, Filled::default(), at) {
                Ok(p) => return Ok(p),
                Err(Stop::Count(count)) if count != Count::Instances => {
                    return Err(Stop::Count(count));
                }
                _ => {}
            }
        }
        Err(Stop::Outside(Outside::ValueToBeFound))
    }

    /// Whether this field's type is a record without private fields that we can build field by field.
    fn is_open_record(&mut self, field: St) -> bool {
        let head = self.former(field);
        matches!(self.view(head), View::Record(..) | View::RecTy(..))
            && !self.has_a_private_field(head)
    }

    fn record_holes(&mut self, r_head: Val) -> Vec<Val> {
        let n = self.tc.m.tele(r_head, FIELDS).len();
        let mut all = Vec::with_capacity(n);
        for k in 0..n {
            let ty = self.tc.m.entry_type(r_head, FIELDS, k, |_, j| all[j]);
            all.push(self.tc.rigid(ty).1);
        }
        all
    }

    fn later_for_into(&mut self, into: &RecordInto<'_>, rec_val: Val) -> Vec<Later> {
        // a loop, since records can lie in records as deep as the text says
        let (mut into, mut rec_val, mut found) = (into, rec_val, Vec::new());
        while let RecordInto::Parent {
            parent,
            holes,
            done,
            head,
            labels,
            ..
        } = into
        {
            let j = done.values.len();
            let vals: Vec<Val> = (0..holes.len())
                .map(|i| {
                    if i < j {
                        done.values[i]
                    } else if i == j {
                        rec_val
                    } else {
                        holes[i]
                    }
                })
                .collect();
            let parent_val = self.tc.m.record_value(*labels, &vals);
            let mut todo = Vec::new();
            let tele = self.tc.m.tele(*head, FIELDS);
            for m in (j + 1..tele.len()).rev() {
                self.toil(1);
                let x = (m - 1 - j) as u32;
                if self.tc.m.terms.mentions(tele[m], x, x + 1) {
                    let earlier = |_: &mut _, i| vals[i];
                    let ty = self.tc.m.entry_type(*head, FIELDS, m, earlier);
                    todo.push((self.stated(ty), true, 0));
                }
            }
            found.extend(self.expand_later(todo));
            into = parent;
            rec_val = parent_val;
        }
        if let RecordInto::Outer { it, done } = into {
            found.extend(self.later(*it, &done.values, rec_val));
        }
        found
    }

    fn later_in_record(
        &mut self,
        into: &RecordInto<'_>,
        r_head: Val,
        r_holes: &[Val],
        r_labels: antt_values::Labels,
        r_done: &Filled,
    ) -> Vec<Later> {
        let j = r_done.values.len();
        let vals: Vec<Val> = (0..r_holes.len())
            .map(|i| r_done.values.get(i).copied().unwrap_or(r_holes[i]))
            .collect();
        let rec_val = self.tc.m.record_value(r_labels, &vals);
        let mut todo = Vec::new();
        let r_tele = self.tc.m.tele(r_head, FIELDS);
        for m in (j + 1..r_tele.len()).rev() {
            self.toil(1);
            let x = (m - 1 - j) as u32;
            if self.tc.m.terms.mentions(r_tele[m], x, x + 1) {
                let earlier = |_: &mut _, i| vals[i];
                let ty = self.tc.m.entry_type(r_head, FIELDS, m, earlier);
                todo.push((self.stated(ty), true, 0));
            }
        }
        let mut found = self.expand_later(todo);
        found.extend(self.later_for_into(into, rec_val));
        found
    }

    fn finish_record(
        &mut self,
        into: &RecordInto<'_>,
        rec_val: Val,
        rec_pf: P,
        at: Moment,
    ) -> Try<P> {
        match into {
            RecordInto::Outer { it, done } => {
                let mut next = (*done).clone();
                next.values.push(rec_val);
                next.proofs.push(rec_pf);
                match self.fill(*it, next, Some(at))? {
                    Ok(p) => Ok(p),
                    Err(_) => Err(Stop::Outside(Outside::ValueToBeFound)),
                }
            }
            RecordInto::Parent {
                parent,
                field,
                holes,
                done,
                ..
            } => {
                let mut next = (*done).clone();
                next.values.push(rec_val);
                next.proofs.push(rec_pf);
                self.fill_record_into(parent, *field, holes, next, at)
            }
        }
    }

    /// Builds a value of a record type field by field, substituting the partial record into the outer goal's later fields.
    fn fill_record(
        &mut self,
        outer: (St, &Filled),
        field: St,
        r_holes: &[Val],
        r_done: Filled,
        at: Moment,
    ) -> Try<P> {
        let into = RecordInto::Outer {
            it: outer.0,
            done: outer.1,
        };
        self.fill_record_into(&into, field, r_holes, r_done, at)
    }

    fn fill_record_into(
        &mut self,
        into: &RecordInto<'_>,
        field: St,
        r_holes: &[Val],
        mut r_done: Filled,
        at: Moment,
    ) -> Try<P> {
        self.descend();
        let (r_head, r_ty) = (self.former(field), self.ty(field));
        let (r_tele, r_labels) = (self.tc.m.tele(r_head, FIELDS), self.tc.m.labels(r_head));
        let n = r_tele.len();
        while r_done.values.len() < n {
            self.has_steps()?;
            let j = r_done.values.len();
            let f_ty = self
                .tc
                .m
                .entry_type(r_head, FIELDS, j, |_, i| r_done.values[i]);
            let f_field = self.stated(f_ty);
            let f_hole = r_holes[j].some().map(|x| self.read(x, Val::NONE));
            let f_later = self.later_in_record(into, r_head, r_holes, r_labels, &r_done);
            let kind = self.kind_of_field(f_field, f_hole, &f_later)?;
            let told = match kind {
                Field::Proved => f_hole.and_then(|_| self.carried_by_a_pair(f_field)),
                _ => f_hole.and_then(|x| self.told(x, &f_later)),
            };
            let value = match (kind, told) {
                (Field::Proved, None) => {
                    let try_rec =
                        !self.witnesses.brief.0 && f_hole.is_some() && self.is_open_record(f_field);
                    if !try_rec {
                        let p = self.prove_unless_it_failed(f_field)?;
                        r_done.proofs.push(p);
                        r_done
                            .values
                            .push(f_hole.map_or(Val::STAR, |_| self.as_value(p, f_ty)));
                        continue;
                    }
                    let proved = self.a_try(u64::MAX, |s| {
                        let p = s.prove_unless_it_failed(f_field)?;
                        let mut next = r_done.clone();
                        next.proofs.push(p);
                        next.values.push(s.as_value(p, f_ty));
                        s.fill_record_into(into, field, r_holes, next, at)
                    });
                    match proved {
                        Ok(p) => return Ok(p),
                        Err(Stop::Count(count)) if count != Count::Instances => {
                            return Err(Stop::Count(count));
                        }
                        Err(_) => {
                            let sub_head = self.former(f_field);
                            let sub_holes = self.record_holes(sub_head);
                            let parent = RecordInto::Parent {
                                parent: into,
                                field,
                                holes: r_holes,
                                done: &r_done,
                                head: r_head,
                                labels: r_labels,
                            };
                            return self.fill_record_into(
                                &parent,
                                f_field,
                                &sub_holes,
                                Filled::default(),
                                at,
                            );
                        }
                    }
                }
                (_, Some(t)) if self.is_of_type(t, f_ty) => self.shown(t),
                _ => {
                    return self.guess_record_field(
                        into,
                        field,
                        r_holes,
                        r_done,
                        (f_field, f_hole),
                        &f_later,
                        at,
                    );
                }
            };
            r_done.proofs.push(self.val(value, f_ty));
            r_done.values.push(value);
        }
        let rec_val = self.tc.m.record_value(r_labels, &r_done.values);
        let rec_pf = self.pf(Pf::Rec(r_labels, r_done.proofs.into()), Of::Type(r_ty));
        self.finish_record(into, rec_val, rec_pf, at)
    }

    #[allow(clippy::too_many_arguments)]
    fn guess_record_field(
        &mut self,
        into: &RecordInto<'_>,
        field: St,
        r_holes: &[Val],
        r_done: Filled,
        (f_field, f_hole): (St, Option<N>),
        f_later: &[Later],
        at: Moment,
    ) -> Try<P> {
        let outer_st = into.outer_st();
        let f_ty = self.ty(f_field);
        let all = self.candidates((outer_st, f_field), f_hole, f_later, at)?;
        for (n, brief) in all {
            let value = self.shown(n);
            let mut more = r_done.clone();
            more.values.push(value);
            more.proofs.push(self.val(value, f_ty));
            let share = if brief { SHARES[2] } else { u64::MAX };
            let rest = |s: &mut Self| {
                s.witnesses.brief.0 |= brief;
                if brief {
                    s.witnesses.after_a_constant.insert(outer_st);
                }
                s.fill_record_into(into, field, r_holes, more, at)
            };
            match self.a_try(share, rest) {
                Ok(p) => return Ok(p),
                Err(Stop::Count(count)) if !brief && count != Count::Instances => {
                    return Err(Stop::Count(count));
                }
                _ => {}
            }
        }
        if !self.witnesses.brief.0 && f_hole.is_some() && self.is_open_record(f_field) {
            let r_head = self.former(field);
            let r_labels = self.tc.m.labels(r_head);
            let sub_head = self.former(f_field);
            let sub_holes = self.record_holes(sub_head);
            let parent = RecordInto::Parent {
                parent: into,
                field,
                holes: r_holes,
                done: &r_done,
                head: r_head,
                labels: r_labels,
            };
            match self.fill_record_into(&parent, f_field, &sub_holes, Filled::default(), at) {
                Ok(p) => return Ok(p),
                Err(Stop::Count(count)) if count != Count::Instances => {
                    return Err(Stop::Count(count));
                }
                _ => {}
            }
        }
        Err(Stop::Outside(Outside::ValueToBeFound))
    }

    /// Each with whether it is taken only if the rest follows at once.
    fn candidates(
        &mut self,
        (it, field): (St, St),
        hole: Option<N>,
        later: &[Later],
        at: Moment,
    ) -> Try<Vec<(N, bool)>> {
        // (at a choice a record inside is a goal of its own)
        if self.witnesses.brief.0
            && (self.witnesses.after_a_constant.contains(&it) || !self.chooses())
        {
            // (a datum of which nothing is said is not made up; at a choice an equation of such data has to speak of it)
            let equated = |s: &mut Self, x| {
                (later.iter()).any(|&(it, firm)| match s.says(it) {
                    Says::Eq(a, b) => firm && !s.is_a_number(a) && (s.names(a, x) || s.names(b, x)),
                    _ => false,
                })
            };
            let may = hole.is_some_and(|x| !self.chooses() || equated(self, x));
            return Ok(if may {
                self.constants(field)
            } else {
                Vec::new()
            });
        }
        let ty = self.ty(field);
        let mut all = Vec::new();
        if let Some(x) = hole {
            let (firm, mark) = (later.iter().filter(|it| it.1), self.mark());
            all.extend(
                firm.filter_map(|it| self.through_constructors(x, it.0))
                    .take(1),
            );
            self.back(&mark);
            if all.is_empty() && !self.ground {
                all = self.where_calls_fit((x, ty), later)?;
            }
        }
        let free = !(self.ground || self.chooses());
        if let (Some(x), false) = (hole, self.ground || self.how.means.holds_back) {
            all.extend(later.iter().find_map(|it| self.an_exponent(x, it.0)));
        }
        if all.len() < CANDIDATES {
            all.extend(self.in_pairs(ty, false));
            all.truncate(self.most_in_pairs());
        }
        all.extend(self.in_pairs_brought(ty));
        if let Some(x) = hole.filter(|_| free && at >= Moment::AtADeadEnd) {
            all.extend(self.at_the_same_place(x, later));
        }
        all.retain(|&n| self.is_of_type(n, ty));
        let a_number = self.of_numbers_type(field);
        if let Some(x) = hole.filter(|_| a_number && at > Moment::AtADeadEnd) {
            all.extend(self.at_bounds(x, later)?);
            if at == Moment::Solved {
                all.extend(self.solutions(x, later));
            }
        }
        let mut all = Vec::from_iter(all.into_iter().map(|n| (n, false)));
        all.extend(self.constants(field));
        let mut seen = Set::default();
        all.retain(|it| seen.insert(it.0));
        Ok(all)
    }

    /// The goal ends in data, or others read the term: then a value in the proof of a premise may show too.
    pub fn shows_all(&mut self) -> bool {
        let end = (self.tc)
            .under_its_arguments(self.call.cx, self.call.goal, &[])
            .1;
        self.tc.read_by_others() || self.force(end).tag() == antt_values::Tag::Data
    }

    /// The value is one of the call's own goal, with which other text may compute: it comes from the short list alone.
    pub fn chooses(&mut self) -> bool {
        !(self.witnesses.free.0 || self.call.takes_any_term(self.tc))
    }

    /// The term, or the record of which it is a field, is in sight or held by the type; or no choice hangs on that.
    fn tells(&mut self, mut t: N) -> bool {
        while !self.is_seen(t) && matches!(self.head(t), Head::Proj(_)) {
            t = self.kid(t, 0);
        }
        self.is_seen(t) || self.witnesses.held.contains(&self.node(t).val) || !self.chooses()
    }

    /// For `t ≡ c ^ x`, where `t` is known to be a power of the numeral `c`: its exponent.
    fn an_exponent(&mut self, hole: N, it: St) -> Option<N> {
        let Says::Eq(a, b) = self.says(it) else {
            return None;
        };
        let (power, t) = if self.node(a).holes { (a, b) } else { (b, a) };
        (self.operation(power) == Some(K::Pow) && self.kid(power, 1) == hole).then_some(())?;
        let (base, whole) = (
            self.numeral(self.kid(power, 0))?,
            self.numeral(self.form(t)?)?,
        );
        let k = super::matching::exponent(base, whole)?;
        Some(self.numeral_term(&k))
    }

    /// For an equation with a side that names no field to come: what stands in place of the hole, where that side is known to be
    /// built by the constructors of the other.
    fn through_constructors(&mut self, hole: N, it: St) -> Option<N> {
        let Says::Eq(a, b) = self.says(it) else {
            return None;
        };
        let (p, t) = if self.node(a).holes { (a, b) } else { (b, a) };
        (!self.node(t).holes).then_some(())?;
        let (top, tells, mut todo) = (p, self.tells(t), vec![(p, t)]);
        // (the caller takes it out of sight again)
        self.see(t);
        self.follow().ok()?;
        while let Some((p, t)) = todo.pop() {
            self.toil(1);
            if p == hole {
                return Some(t);
            } else if p != top && self.as_a_call(p).0 && tells {
                let mut class = if self.chooses() {
                    vec![t]
                } else {
                    self.class(t)
                };
                class.retain(|&n| self.top(n) == self.top(p));
                let found = self.terms_among(class, p, hole, 1).ok()?;
                match found.first() {
                    Some(&it) => return Some(it),
                    None => continue,
                }
            }
            let Some(form) = self.form(t) else { continue };
            match (self.head(p), self.numeral(form).cloned()) {
                (Head::Suc, Some(n)) if n.is_pos() => {
                    todo.push((self.kid(p, 0), self.numeral_term(&(&n - &Int::ONE))));
                }
                (head @ (Head::Con(_) | Head::Rec(_) | Head::Suc), _)
                    if head == self.head(form) =>
                {
                    let pairs = (self.fields(p).iter().copied()).zip(self.fields(form).to_vec());
                    todo.extend(pairs.rev().filter(|it| self.node(it.0).holes));
                }
                _ => {}
            }
        }
        None
    }

    /// The terms of the hole's type at which the calls in the later fields are in sight. A constructor's value goes before a term known
    /// equal to it.
    fn where_calls_fit(&mut self, (hole, its): (N, Val), later: &[Later]) -> Try<Vec<N>> {
        let (mut all, given, mut later, mut k) = (Vec::new(), later.len(), later.to_vec(), 0);
        while let Some(&(it, _)) = later.get(k) {
            k += 1;
            let tops = match self.says(it) {
                Says::Eq(a, b) | Says::Le(a, b) => vec![a, b],
                Says::Opaque => vec![self.type_term(it)],
                Says::Each | Says::Record | Says::Sum => {
                    let had = self.types_at_hand(it);
                    if !had.is_empty() {
                        let ty = self.type_term(it);
                        all.extend(self.terms_among(had, ty, hole, CANDIDATES)?);
                    }
                    if k > given && later.len() < 64 {
                        later.extend(self.inner(it).into_iter().map(|it| (it, false)));
                    }
                    continue;
                }
                // (what stands in an implication comes after all else)
                _ if later.len() < 64 => {
                    let had = self.types_at_hand(it);
                    if !(had.is_empty() || self.chooses()) {
                        let ty = self.type_term(it);
                        all.extend(self.terms_among(had, ty, hole, CANDIDATES)?);
                    }
                    later.extend(self.inner(it).into_iter().map(|it| (it, false)));
                    continue;
                }
                _ => continue,
            };
            let mut found = self.equal_to_the_other_side(hole, it)?;
            for call in self.calls_naming(hole, tops) {
                if let Head::Record(r, _) = self.head(call) {
                    self.note_a_key(r);
                }
                // (a field among its arguments may be known as another term)
                for x in self.spine(call).1 {
                    if matches!(self.head(x), Head::Proj(_)) && !self.node(x).holes {
                        self.see(x);
                        self.follow()?;
                    }
                }
                let mut fits = self.terms_for(call, hole, CANDIDATES)?;
                // (a record that the call has opened is met again by its fields)
                if fits.is_empty() && self.has_to_follow() {
                    self.follow()?;
                    fits = self.terms_for(call, hole, CANDIDATES)?;
                }
                found.extend(fits);
            }
            for n in found {
                let known = |&form: &N| matches!(self.head(form), Head::Con(_));
                all.extend(self.form(n).filter(known).into_iter().chain([n]));
            }
        }
        let mut seen = Set::default();
        all.retain(|&n| seen.insert(n) && self.is_of_type(n, its));
        all.truncate(CANDIDATES);
        Ok(all)
    }

    /// The terms at which one side of an equation fits a term that is the same as the other side, the newest such term first.
    fn equal_to_the_other_side(&mut self, hole: N, it: St) -> Try<Vec<N>> {
        let Says::Eq(a, b) = self.says(it) else {
            return Ok(Vec::new());
        };
        let (p, t) = if self.node(a).holes { (a, b) } else { (b, a) };
        let a_sum = self.operation(p) == Some(K::Add) && !self.chooses();
        let bare = matches!(self.head(p), Head::Hole(_) | Head::Suc);
        if self.node(t).holes || a_sum || bare || !self.tells(t) {
            return Ok(Vec::new());
        }
        let mut class = self.class(t);
        if self.chooses() {
            class.retain(|&n| self.numeral(n).is_none());
        }
        class.sort_unstable_by(|a, b| b.cmp(a));
        let written = self.terms_among(class, p, hole, CANDIDATES)?;
        Ok([written, self.cofactors(hole, p, t)].concat())
    }

    /// What stands in the hole's place in calls of the same functions, whatever their other arguments are.
    fn at_the_same_place(&mut self, hole: N, later: &[Later]) -> Vec<N> {
        let (mut all, mut met) = (Vec::new(), Set::default());
        for &(it, _) in later {
            let (Says::Eq(a, b) | Says::Le(a, b)) = self.says(it) else {
                continue;
            };
            for call in self.calls_naming(hole, vec![a, b]) {
                let top = self.top(call);
                let mut todo =
                    Vec::from_iter(self.in_sight_at(top).iter().rev().map(|&n| (call, n)));
                while let Some((p, t)) = todo.pop().filter(|_| all.len() < CANDIDATES / 2) {
                    if p == hole {
                        all.extend((!all.contains(&t)).then_some(t));
                    } else if met.insert((p, t))
                        && self.head(p) == self.head(t)
                        && self.names(p, hole)
                    {
                        todo.extend(self.side_by_side(p, t));
                    }
                }
            }
        }
        all
    }

    /// The outermost first.
    fn calls_naming(&mut self, hole: N, mut todo: Vec<N>) -> Vec<N> {
        let (mut all, mut seen) = (Vec::new(), Set::default());
        todo.reverse();
        while let Some(n) = todo.pop() {
            if n == hole || !seen.insert(n) || !self.names(n, hole) {
                continue;
            }
            let (head, args) = self.spine(n);
            let is_a_call = match self.head(head) {
                Head::Op(_) => self.operation(n) != Some(K::Add),
                Head::Hole(_) | Head::Suc | Head::Con(_) | Head::Rec(_) | Head::Code(..) => false,
                _ => true,
            };
            all.extend(is_a_call.then_some(n));
            let inner = match args.is_empty() {
                true => self.kids(n).to_vec(),
                false => args,
            };
            todo.extend(inner.into_iter().rev());
        }
        all
    }

    /// The values of this type in the dependent records at hand, or just those that a later field has `named`. Those with which a
    /// pair begins come first where any value serves; for `grind_qf` those of a case or of the goal come first.
    fn in_pairs(&mut self, ty: Val, named: bool) -> Vec<N> {
        let asked = self.stated(ty);
        let (mut all, shape) = (Vec::new(), self.former_of(asked));
        let (of_cases, others): (Vec<_>, Vec<_>) = (self.records_at_hand().into_iter())
            .partition(|it| self.ground && matches!(it.from, From::Case | From::Goal));
        let records = Vec::from_iter(of_cases.into_iter().chain(others));
        let as_met = named || self.chooses();
        let turns = [true, false].into_iter().skip(as_met.into());
        for (first, &it) in turns.flat_map(|first| records.iter().map(move |it| (first, it))) {
            if self.says(it.says) != Says::Record {
                continue;
            }
            let (head, holes) = (self.former(it.says), self.holes(it.says));
            let due = |&k: &usize| match named {
                true => holes[k] != Val::NONE,
                false => as_met || first == (k == 0 && holes[k] != Val::NONE),
            };
            for k in (0..holes.len()).filter(due) {
                let field = self.is_public(head, k).then(|| self.field(it, k));
                let fits = |it: &super::facts::Fact| {
                    let its = self.ty(it.says);
                    self.former_of(it.says) == shape && self.one_type(its, ty)
                };
                if let Some(field) = field.filter(fits) {
                    let whole = self.as_value(it.by, self.ty(it.says));
                    let label = self.labels(it.says)[k];
                    let value = self.tc.m.proj(whole, label);
                    let new = self.read(value, self.ty(field.says));
                    let had =
                        |&it: &N| self.is_added(it) && self.is_added(new) && self.same(it, new);
                    if !all.iter().any(had) {
                        all.push(new);
                    }
                }
            }
            if all.len() >= self.most_in_pairs() {
                break;
            }
        }
        all
    }

    /// The first fields, of this type, of the last pairs that instances have given, which wide records must not crowd out.
    fn in_pairs_brought(&mut self, ty: Val) -> Vec<N> {
        let mut all = self.records_at_hand();
        all.retain(|it| it.from == From::Instance && self.says(it.says) == Says::Record);
        let first = |it: super::facts::Fact| {
            let head = self.former(it.says);
            let field = self.is_public(head, 0).then(|| self.field(it, 0))?;
            let its = self.ty(field.says);
            self.one_type(its, ty).then(|| {
                let whole = self.as_value(it.by, self.ty(it.says));
                let label = self.labels(it.says)[0];
                let value = self.tc.m.proj(whole, label);
                self.read(value, its)
            })
        };
        all.into_iter()
            .rev()
            .take(CANDIDATES / 2)
            .filter_map(first)
            .collect()
    }

    /// `grind_qf` has few other candidates, so it tries more of these.
    fn most_in_pairs(&self) -> usize {
        if self.ground {
            4 * CANDIDATES
        } else {
            CANDIDATES
        }
    }

    /// The constructors with no field, of data of one sort with no index, no path and few constructors; each with whether the type recurs.
    fn constants(&mut self, field: St) -> Vec<(N, bool)> {
        let (ty, head) = (self.ty(field), self.former(field));
        let Some((data, _)) = self.data_of(head) else {
            return Vec::new();
        };
        if self.ground || !data.info().plain || data.sorts.len() > 1 || data.cons.len() > CANDIDATES
        {
            return Vec::new();
        }
        let recurs = (data.info().cons.iter()).any(|c| c.recs.iter().any(Option::is_some));
        let bare = self.constants_of(head).into_iter();
        bare.map(|it| (self.read(it, ty), recurs)).collect()
    }

    /// The term as a multiple of the hole plus summands that name no hole.
    fn linear_in(&mut self, hole: N, n: N) -> Option<(Int, Vec<N>)> {
        let (mut todo, mut times, mut rest) = (vec![(n, Int::ONE)], Int::ZERO, Vec::new());
        while let Some((n, k)) = todo.pop() {
            self.toil(1);
            let factor = |s: &mut Self, j| {
                let by = s.numeral(s.kid(n, j))?.clone();
                Some((s.kid(n, 1 - j), s.times(&k, &by)))
            };
            if n == hole {
                times = &times + &k;
            } else if !self.node(n).holes {
                let k = (!k.is_one()).then(|| self.numeral_term(&k));
                rest.push(k.map_or(n, |k| self.operate(K::Mul, &[k, n])));
            } else if self.head(n) == Head::Suc {
                rest.push(self.numeral_term(&k));
                todo.push((self.kid(n, 0), k));
            } else if self.operation(n) == Some(K::Add) {
                todo.extend([(self.kid(n, 1), k.clone()), (self.kid(n, 0), k)]);
            } else if self.operation(n) == Some(K::Mul) {
                todo.push(factor(self, 0).or_else(|| factor(self, 1))?);
            } else {
                return None;
            }
        }
        Some((times, rest))
    }

    fn of_numbers_type(&mut self, it: St) -> bool {
        let head = self.former(it);
        matches!(self.view(head), View::Data(d, ..) if d == self.kit.nat.0)
    }

    /// `t` less these summands; one that `t` has as it is written cancels.
    fn less(&mut self, t: N, rest: &[N]) -> N {
        if let (Some(K::Add), &[it]) = (self.operation(t), rest)
            && let Some(k) = self.kids(t).iter().position(|&n| n == it)
        {
            return self.kid(t, 1 - k);
        }
        let sum = (rest.iter().copied()).reduce(|a, b| self.operate(K::Add, &[a, b]));
        sum.map_or(t, |sum| self.operate(K::Sub, &[t, sum]))
    }

    fn may_be_tried(&self, n: N) -> bool {
        (self.numeral(n)).is_none_or(|k| k.to_i128().is_some_and(|k| k <= SMALL))
    }

    /// The lower bounds, the upper ones, 0 if there is no lower one, 1, and each number under a small upper bound.
    /// None if no later field holds an order or an equation about it.
    fn at_bounds(&mut self, hole: N, later: &[Later]) -> Try<Vec<N>> {
        let (mut all, mut most, chooses) = (Vec::new(), 1, self.chooses());
        let (mut inside, mut k) = (Vec::from_iter(later.iter().map(|it| it.0)), 0);
        while let Some(&it) = inside.get(k).filter(|_| k < 64) {
            let under = |s: &mut Self, n, k| match s.head(n) {
                Head::Elim(_) | Head::App => k == 0,
                head => matches!(head, Head::Op(_) | Head::Suc),
            };
            let plain = |s: &mut Self, n| s.walk(&[n], under).contains(&hole);
            match self.says(it) {
                Says::Le(a, b) | Says::Eq(a, b) if !chooses || plain(self, a) || plain(self, b) => {
                    break;
                }
                Says::Implies(..) | Says::Each | Says::Sum => inside.extend(self.inner(it)),
                _ => {}
            }
            k += 1;
        }
        if k == inside.len() {
            return Ok(Vec::new());
        }
        for &(it, firm) in later {
            let (Says::Le(a, b), true) = (self.says(it), firm || !chooses) else {
                continue;
            };
            let (above, p, t) = match self.node(a).holes {
                true => (true, a, b),
                false => (false, b, a),
            };
            let shape = (!self.node(t).holes).then(|| self.linear_in(hole, p));
            let bounds =
                |it: &(Int, Vec<N>)| it.0.is_one() && (above || it.1.is_empty() || !chooses);
            if let Some((_, rest)) = shape.flatten().filter(bounds) {
                let edge = self.less(t, &rest);
                all.push((above, edge));
                if above && self.tells(t) {
                    self.add(edge);
                    let its = self.greatest(edge)?.and_then(|it| it.to_i128());
                    most = most.max(its.filter(|&it| it <= FEW).unwrap_or(0));
                }
            }
        }
        let first = i128::from(all.iter().any(|it| !it.0));
        let small = (first..=most).filter(|&k| k != 1 || most > 1);
        all.extend(small.map(|k| (true, self.numeral_term(&Int::from(k)))));
        // (at a choice they go in the order in which they were met, but for upper bounds that are no numerals)
        all.sort_by_key(|&(above, n)| match chooses {
            true => (above && self.numeral(n).is_none(), n),
            false => (above, N(0)),
        });
        let mut low = Vec::from_iter(all.into_iter().map(|it| it.1));
        low.push(self.numeral_term(&Int::ONE));
        low.retain(|&n| self.may_be_tried(n));
        Ok(low)
    }

    /// For `g * x ≡ t`: the other factors of each monomial that is the same as `t` and has the factor `g`.
    fn cofactors(&mut self, hole: N, p: N, t: N) -> Vec<N> {
        let by = |k: usize| (self.kid(p, k) == hole).then(|| self.kid(p, 1 - k));
        let by = (self.operation(p) == Some(K::Mul)).then(|| by(0).or(by(1)));
        let (Some(g), mut all) = (by.flatten(), Vec::new()) else {
            return Vec::new();
        };
        for (m, factors) in self.monomials() {
            let at = factors.iter().position(|&x| self.same(x, g));
            // (at a choice a product of two is turned round only if it is the other side as written)
            let own = self.operation(t) == Some(K::Mul) && self.kid(p, 1) == hole;
            let written = factors.len() == 2 && !own && self.chooses();
            if let Some(k) = at.filter(|_| self.same(m, t) && !written) {
                all.push(self.product(&[&factors[..k], &factors[k + 1..]].concat()));
            }
        }
        all
    }

    /// The solutions of the equations in which the hole stands linearly.
    fn solutions(&mut self, hole: N, later: &[Later]) -> Vec<N> {
        let mut all = Vec::new();
        for &(it, _) in later {
            let Says::Eq(a, b) = self.says(it) else {
                continue;
            };
            let (p, t) = if self.node(a).holes { (a, b) } else { (b, a) };
            let shape =
                (!self.node(t).holes && self.is_a_number(t)).then(|| self.linear_in(hole, p));
            let Some((k, rest)) = shape.flatten().filter(|it| it.0.is_pos()) else {
                continue;
            };
            // (a small numeral beside a multiple is what the division leaves)
            let left = |s: &Self, n: &N| s.numeral(*n).is_some_and(|c| c < &k);
            let whole = match rest.iter().all(|n| left(self, n)) {
                true => t,
                false => self.less(t, &rest),
            };
            let by = (!k.is_one()).then(|| self.numeral_term(&k));
            all.push(by.map_or_else(|| whole, |by| self.operate(K::Div, &[whole, by])));
        }
        all.retain(|&n| self.may_be_tried(n));
        if self.chooses() {
            all.reverse();
        }
        all
    }
}
