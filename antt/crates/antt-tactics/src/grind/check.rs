// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Values at which the hypotheses hold and the goal fails, checked by the typing rules.
//!
//! A *trial* gives each variable a closed term of its type, guided by what the open case tells, and builds a refutation of the goal
//! at these terms. If the plain trials fail, small values are assumed for what stuck calls and products wait on, so that they compute.

use super::closed::{End, is_closed};
use super::courses::How;
use super::proof::V;
use super::read::quoted;
use super::says::Says;
use super::search::Goal;
use super::splits::Split;
use super::terms::{Head, N};
use super::trail::and_defaults;
use super::{Call, Search};
use crate::int::Int;
use crate::omega::kit::{K, Numerals};
use antt_values::moved::{Puts, Reach};
use antt_values::{Binder, ConId, Cx, DataId, Entry, Level, Map, Node, Set, Tag, Tm, Val, View};

/// The steps of the plain check: so many times those of the search, between the first two bounds; at the third it is cut off.
const TIMES: u64 = 4;
const SHARE: [u64; 3] = [30_000, 300_000, 500_000];
/// The steps for trials at other values, where they are cut off, and how many steps the call must have left for them.
const OTHERS: [u64; 3] = [120_000, 420_000, 840_000];
/// The steps of all checks ahead of the late means, beside an eighth of those that the search has taken.
const EARLY: u64 = 2_000;
/// The steps of a search for a closed proof; once failed ones have taken `IN_VAIN`, a trial makes no more.
const A_PROOF: u64 = 10_000;
const IN_VAIN: u64 = 1_000;
/// The steps that the trials at one state of the case have for seeking lists.
const LISTS: u64 = 8_000;
/// The greatest number at which a recursion is run, the longest list, and how deep constructors are guessed.
const RECURS: i128 = 12;
const LONGEST: usize = 64;
const GUESSED: u32 = 24;
/// How many trials one state of the case gets.
const TRIALS: usize = 10;

pub struct Checked {
    /// a closed value for each variable of the context in hand, by level; `NONE` for what a case has bound and has none
    pub values: Vec<Val>,
    /// the levels of variables that the text cannot name and that the failure involves
    pub unnamed: Vec<u32>,
}

pub enum Unchecked {
    NotFound,
    RanOn,
}

/// What guides the choice of a value.
#[derive(Clone, Copy)]
pub enum Hint {
    /// it stands for this term of the case
    Term(N),
    /// small, and as a rule another one for each number
    Nth(u32),
}

// A trial's *style*, a set of these, says how it chooses what the case does not tell.
/// Numbers and data are the least that serve, not all different.
const LEAST: u32 = 1;
/// Data starts from its second value, and so do records.
const FULL: u32 = 2;
/// A function gives at all other arguments what it gives at its first call.
const AS_THE_FIRST: u32 = 4;
/// What the case tells is passed over.
const BLIND: u32 = 8;
/// A type with elements has just one.
const ONE_ELEMENT: u32 = 16;
/// The arguments of `-`, `min` and `max` are those of the case's values, however large.
const MADE_UP: u32 = 32;
/// This bit and those above it, one for each type variable in the order of choice: the type has elements.
const INHABITED: u32 = 64;

#[derive(Clone, Copy)]
enum Given {
    Not,
    InHand,
    Is(Tm, Val),
}

pub struct Trial<'t, 'c, 'a, 'h> {
    pub s: &'t mut Search<'c, 'a, 'h>,
    pub empty: Cx,
    style: u32,
    /// the styles that would have changed a choice
    chosen: u32,
    until: u64,
    /// the steps that are left for seeking lists
    for_lists: u64,
    /// by level: the closed term and its type
    levels: Vec<Given>,
    classes: Map<N, Given>,
    puts: Puts,
    reach: Reach,
    /// values all of whose variables have been given
    walked: Set<Val>,
    /// a power or a shift is in sight
    powers: bool,
    /// for each proof that was split on: which case this is, and what it binds
    taken: Map<N, (usize, Vec<N>)>,
    /// pairs that have to differ
    apart: Vec<(N, N)>,
    /// the next value for a number of which the case tells nothing, for one on which a recursion waits, for records and for data
    next_number: Int,
    small: i128,
    records: u32,
    next_of: Map<DataId, u32>,
    guessed: u32,
    /// a stuck type has got no term, which other values will not mend
    stuck: bool,
    /// a record of which the case tells nothing has got no term
    unopened: bool,
    /// the steps of searches that failed
    in_vain: u64,
}

impl Search<'_, '_, '_> {
    /// Each variable of the context is a term in which nothing is open or still to come, and the part of the goal names no sealed
    /// constant or axiom.
    fn may_be_checked(&mut self, goal: Goal) -> bool {
        let tops = self.terms_of(goal.part);
        let all = self.all_within(&tops);
        if all.iter().any(|&n| matches!(self.head(n), Head::Const(..))) || self.types_are_equated()
        {
            return false;
        }
        let tc = &mut *self.tc;
        let all = tc.m.all_entries(self.cx);
        let odd = |it: &(Entry, Val, Val)| !matches!(it.0, Entry::Var | Entry::Let | Entry::Dead);
        let unknown = |l| tc.has_a_value_to_come(l);
        let odd = all.iter().any(odd) || (0..self.call.cx.depth).any(unknown);
        let blanks = tc.m.open_blanks() != [0; 2];
        let open = |it: &(Entry, Val, Val)| [it.1, it.2].map(|v| tc.m.first_open(v)) != [None; 2];
        !(odd || blanks && all.iter().any(open))
    }

    /// A fact is a path between types or families. Terms are then met at other types than their own.
    fn types_are_equated(&mut self) -> bool {
        Vec::from(&*self.facts.all).into_iter().any(|it| {
            let Says::Eq(a, _) = self.says(it.says) else {
                return false;
            };
            let mut end = self.type_head(a);
            while let Some((dom, pi)) = self.tc.term_pi(end) {
                end = self.end_at_a_variable(pi, dom);
            }
            self.force(end).as_universe().is_some()
        })
    }

    fn searched(&self) -> u64 {
        (self.steps() + self.how.steps).saturating_sub(self.until)
    }

    /// A short check, once on the way to a case. All such checks together take a small part of the search's steps.
    pub fn check_early(&mut self, goal: Goal) -> Option<Checked> {
        let (began, steps) = (self.steps(), EARLY + self.searched() / 8);
        let steps = steps.checked_sub(self.checked_early)?;
        let first = !std::mem::replace(&mut self.way.checked.0, true);
        (first && self.may_be_checked(goal)).then_some(())?;
        let found = self.cut_off(2 * steps, |s| s.trials(goal, began + steps, 2));
        self.checked_early += self.steps() - began;
        if let Some(Err(false)) = found {
            self.checked_early = u64::MAX;
        }
        found?.ok().map(|it| self.for_here(it))
    }

    /// The check of the case that is left open.
    pub fn check_values(&mut self, goal: Goal) -> Result<Checked, Unchecked> {
        if !self.may_be_checked(goal) {
            return Err(Unchecked::NotFound);
        }
        let began = self.steps();
        let steps = (TIMES * self.searched()).clamp(SHARE[0], SHARE[1]);
        let plain = self.cut_off(SHARE[2], |s| s.trials(goal, began + steps, TRIALS));
        let cheap = self.steps() - began < SHARE[0] && self.tc.room() >= OTHERS[2];
        match plain {
            None => Err(Unchecked::RanOn),
            Some(Ok(it)) => Ok(self.for_here(it)),
            Some(Err(true)) if cheap && !self.call.for_search => {
                let until = self.steps() + OTHERS[0];
                let found = self.cut_off(OTHERS[1], |s| s.at_other_values(goal, until));
                (found.flatten().map(|it| self.for_here(it))).ok_or(Unchecked::NotFound)
            }
            Some(Err(_)) => Err(Unchecked::NotFound),
        }
    }

    /// What `work` gives, unless it runs on or nests too deep. The case is put back.
    fn cut_off<T>(&mut self, steps: u64, work: impl FnOnce(&mut Self) -> T) -> Option<T> {
        let (mark, until, tries, used) = (self.mark(), self.until, self.tries, self.used);
        let steps = self.tc.for_a_step(steps);
        (self.until, self.tries) = (self.steps() + steps, tries + 1);
        let within = |s: &mut Self| crate::tc::within(s, |s| s.tc, steps, work);
        let done = crate::tc::not_too_deep(self, |s| s.tc, within);
        (self.until, self.tries, self.used) = (until, tries, used);
        self.back(&mark);
        done?
    }

    /// Keeps the values of the context in hand, which a trial may have extended.
    fn for_here(&self, mut it: Checked) -> Checked {
        it.values.truncate(self.cx.depth as usize);
        it
    }

    /// Runs trials one after the other, each new style differing where a trial has had to choose. `Err`: whether other values may serve.
    fn trials(&mut self, goal: Goal, until: u64, most: usize) -> Result<Checked, bool> {
        self.is_cheap_to_run().then_some(()).ok_or(true)?;
        let (mut styles, mut k) = (vec![0], 0);
        let mut for_lists = LISTS.min(until.saturating_sub(self.steps()) / 4);
        while let Some(&style) = styles.get(k).filter(|_| k < most) {
            let mut trial = Trial::new(self, goal, style, [until, for_lists]);
            if let Some(found) = trial.run(goal) {
                return Ok(found);
            }
            let chosen = trial.chosen;
            for_lists = trial.for_lists;
            let (stuck, unopened) = (trial.stuck, trial.unopened && style & BLIND == 0);
            if stuck || styles[0] != 0 || unopened && most < TRIALS {
                self.how.checks &= !stuck;
                return Err(false);
            } else if unopened {
                styles = vec![BLIND | LEAST; k + 2];
            }
            let (chosen, types) = (chosen | BLIND, chosen & !(INHABITED - 1));
            let first = [
                LEAST,
                FULL,
                AS_THE_FIRST,
                BLIND | LEAST,
                MADE_UP,
                types,
                ONE_ELEMENT,
            ];
            for it in first.into_iter().chain((0..8).map(|k| INHABITED << k)) {
                let idle = it & chosen == 0 || style & LEAST != 0 && it & (FULL | MADE_UP) != 0;
                if !(idle || styles.contains(&(style | it))) {
                    styles.push(style | it);
                }
            }
            k += 1;
        }
        Err(true)
    }

    /// No recursion waits on a large number, and no power is too long to write.
    fn is_cheap_to_run(&mut self) -> bool {
        (0..self.equal.seen.len()).all(|k| {
            let n = self.equal.seen[k];
            self.toil(1);
            let told = |s: &mut Self, n| s.told_value(n);
            if let Some(on) = self.recurs_on_a_number(n) {
                return told(self, on).is_none_or(|it| it <= Int::from(RECURS));
            }
            !self.may_be_long(n) || {
                let [base, by] = [0, 1].map(|k| told(self, self.kid(n, k)).unwrap_or(Int::ONE));
                !self.costs_too_much(self.operation(n) == Some(K::Pow), &base, &by)
            }
        })
    }

    fn recurs_on_a_number(&mut self, n: N) -> Option<N> {
        let stuck = matches!(self.head(n), Head::Elim(_)) && self.form(self.kid(n, 0)).is_none();
        let on = stuck.then(|| self.kid(n, 0))?;
        (self.is_a_number(on) && self.recurs(n)).then_some(on)
    }

    /// A power or a left shift.
    pub fn may_be_long(&self, n: N) -> bool {
        let Head::Op(d) = self.head(n) else {
            return false;
        };
        self.operation(n) == Some(K::Pow) || self.tc.name_of(d.0).ends_with("shift_left")
    }

    /// Trials with small values assumed for the lists on which calls wait, and for the numbers under products and recursions.
    fn at_other_values(&mut self, goal: Goal, until: u64) -> Option<Checked> {
        let (mut lists, mut factors, mut subjects, mut long) =
            (Vec::new(), Vec::new(), Vec::new(), false);
        for n in self.equal.seen.so_far() {
            long |= self.may_be_long(n);
            let unknown = |s: &Self, it: &N| s.form(*it).is_none();
            if let Some(on) = self.recurs_on_a_number(n) {
                subjects.push(self.root(on));
            } else if matches!(self.head(n), Head::Elim(_)) && unknown(self, &self.kid(n, 0)) {
                lists.push(self.root(self.kid(n, 0)));
            } else if self.operation(n) == Some(K::Mul)
                && self.kids(n).iter().all(|&it| self.numeral(it).is_none())
            {
                factors.extend(
                    (self.kids(n).iter().filter(|it| unknown(self, it))).map(|&it| self.root(it)),
                );
            }
        }
        if long || !subjects.is_empty() {
            factors.clear();
        }
        let (at_bounds, numbers) = (!factors.is_empty(), [factors, subjects].concat());
        let sizes = [Some(2), Some(1), Some(0), Some(3), None];
        sizes
            .into_iter()
            .filter(|it| !(lists.is_empty() && numbers.is_empty()) && (at_bounds || it.is_some()))
            .find_map(|size| {
                let mark = self.mark();
                let found = self
                    .assume_values(&lists, (&numbers, at_bounds), size)
                    .and_then(|()| self.trials(goal, until, TRIALS / 2).ok());
                self.back(&mark);
                found
            })
    }

    /// `size`: the length of the lists, and what the numbers exceed; with none, the numbers are at their greatest. The proofs of what
    /// is assumed are made up, and no term is written from them. Only factors may be large.
    fn assume_values(
        &mut self,
        lists: &[N],
        (numbers, factors): (&[N], bool),
        size: Option<u32>,
    ) -> Option<()> {
        for &n in numbers {
            let least = match size {
                Some(it) => Some(Int::from(i128::from(it) + 1)),
                None => self.greatest(n).ok()?,
            };
            let Some(least) = least.filter(|_| self.form(n).is_none()) else {
                continue;
            };
            let (mark, least) = (self.mark(), self.numeral_term(&least));
            let assumed = self.term(least);
            self.see(least);
            self.know_an_order(least, n, assumed);
            if self.settle().is_err() || self.clash().is_some() {
                self.back(&mark);
            }
        }
        for &n in numbers {
            if let (None, Some(value)) = (self.form(n), self.told_value(n)) {
                (factors || value <= Int::from(RECURS)).then_some(())?;
                let value = self.numeral_term(&value);
                self.assume_equal(n, value)?;
            }
        }
        for &n in lists {
            let ty = self.type_head(n);
            if let (None, Some(size), true) = (self.form(n), size, self.is_a_leaf(n))
                && let Some(it) = self.a_list_of_numbers(ty, size)
            {
                let (mark, it) = (self.mark(), self.read(it, ty));
                if self.assume_equal(n, it).is_none() {
                    self.back(&mark);
                }
            }
        }
        Some(())
    }

    fn assume_equal(&mut self, n: N, value: N) -> Option<()> {
        let assumed = self.converts(n, value);
        self.see(value);
        self.join(assumed);
        (self.settle().is_ok() && self.clash().is_none()).then_some(())
    }

    /// For a type of lists: the constructor with no field, the other one, and the place of the rest among its fields.
    fn as_lists(&mut self, ty: Val) -> Option<(ConId, ConId, usize)> {
        let (data, _) = self.data_of(ty)?;
        let ([a, b], true) = (
            &data.info().cons[..],
            data.info().plain && data.sorts.len() == 1,
        ) else {
            return None;
        };
        let (swapped, first) = (!a.fields.is_empty(), data.first_con.0);
        let (end, more) = if swapped { (b, a) } else { (a, b) };
        let mut recs =
            (more.recs.iter().enumerate()).filter_map(|(k, it)| Some((k, it.as_ref()?.doms)));
        let ((rest, 0), None, true) = (recs.next()?, recs.next(), end.fields.is_empty()) else {
            return None;
        };
        let [end, more] = [swapped, !swapped].map(|second| ConId(first + u32::from(second)));
        (more != self.kit.suc).then_some((end, more, rest))
    }

    /// `size - 1 ∷ … ∷ 0 ∷ []`, if the elements are numbers.
    fn a_list_of_numbers(&mut self, ty: Val, size: u32) -> Option<Val> {
        let (end, more, rest) = self.as_lists(ty)?;
        let (m, nat) = (&mut *self.tc.m, self.kit.nat.0);
        let (at, fields) = (m.con_ref(more).at, m.con_ref(more).fields as usize);
        let plain = !m.con_of(more).3.dependent.contains(&true);
        let a_number = |k| {
            let its = m.entry_type(ty, at, k, |_, _| Val::STAR);
            let its = m.force(its);
            matches!(m.view(its), View::Data(d, ..) if d == nat)
        };
        (plain && (0..fields).filter(|&k| k != rest).all(a_number)).then_some(())?;
        let first = m.con_value(end, &[]);
        Some((0..size).fold(first, |list, n| {
            let each = |k| if k == rest { list } else { Val::nat(n.into()) };
            m.con_value(more, &Vec::from_iter((0..fields).map(each)))
        }))
    }

    /// A variable, under applications and projections alone.
    fn is_a_leaf(&self, mut n: N) -> bool {
        while matches!(self.head(n), Head::App | Head::Proj(_)) {
            n = self.kid(n, 0);
        }
        matches!(self.head(n), Head::Var(..))
    }
}

impl<'t, 'c, 'a, 'h> Trial<'t, 'c, 'a, 'h> {
    fn new(
        s: &'t mut Search<'c, 'a, 'h>,
        goal: Goal,
        style: u32,
        [until, for_lists]: [u64; 2],
    ) -> Self {
        let mut apart = Vec::from_iter(s.denied().iter().map(|it| (it.0, it.1)));
        if let Says::Eq(a, b) = s.says(goal.part) {
            apart.push((a, b));
        }
        let mut taken = Map::default();
        for step in s.way.path.so_far() {
            if let Split::Sum(says, by) | Split::Family(says, by) = step.of
                && let Some(whole) = s.value_at_hand(by)
            {
                let (whole, vars) = (s.read(whole, s.ty(says)), step.vars.iter());
                let vars = vars.map(|&x| (s.proofs.var(x).val, s.proofs.var(x).ty));
                let vars = Vec::from_iter(vars)
                    .into_iter()
                    .map(|(x, ty)| s.read(x, ty));
                taken.insert(whole, (step.k, vars.collect()));
            }
        }
        let (mut next_number, mut powers) = (Int::ZERO, false);
        for n in s.equal.seen.so_far() {
            powers |= s.may_be_long(n);
            if let Some(it) = s.told_value(n).filter(|it| it.bits() <= 16) {
                next_number = next_number.max(&it + &Int::ONE);
            }
        }
        let (empty, records) = (Cx::empty(s.call.cx.env.lv), (style & FULL != 0).into());
        let levels = vec![Given::Not; s.cx.depth as usize];
        and_defaults! {
            Trial { empty, levels, s, style, until, for_lists, taken, powers, apart, next_number, records, }
            chosen classes puts reach walked small next_of guessed stuck unopened in_vain
        }
    }

    fn is(&self, style: u32) -> bool {
        self.style & style != 0
    }

    pub fn has_steps(&self) -> Option<()> {
        (self.s.steps() <= self.until).then_some(())
    }

    pub fn eval(&mut self, t: Tm) -> Val {
        self.s.tc.m.later_in(self.empty.env, t)
    }

    fn run(&mut self, goal: Goal) -> Option<Checked> {
        // (a large record is the likeliest to get no value)
        let (call, binders, cx) = (self.s.call, self.s.way.bound.so_far(), self.s.cx);
        for l in 0..call.cx.depth {
            let ty = self.s.tc.m.type_at(cx, l);
            let (head, value) = (self.force(ty), self.s.tc.m.value_at(cx, l));
            if self.s.is_a_record(head) && !self.s.in_type_0(head) && self.closed(value).is_none() {
                self.unopened = true;
                return None;
            }
        }
        let given = |it: &Self, l: &u32| matches!(it.levels[*l as usize], Given::Is(..));
        let before = Vec::from_iter((0..call.cx.depth).filter(|l| given(self, l)));
        // (the part that is open tells soonest whether the values serve)
        let part = self.s.ty(goal.part);
        if !self.is(BLIND) {
            self.refuted(part, &[])?;
        }
        let known = [&self.s.tc.written, &self.s.tc.reach, &before];
        let unnamed = |l: &u32| given(self, l) && !known.iter().any(|it| it.contains(l));
        let unnamed = (0..call.cx.depth).filter(unnamed).collect();
        let no = self.refuted(call.goal, &binders)?;
        let mut values = Vec::new();
        for l in 0..cx.depth {
            let needed = l < call.cx.depth;
            let value = self.s.tc.m.value_at(cx, l);
            values.push(match self.s.tc.m.entry_at(cx, l) {
                Entry::Dead => Val::NONE,
                // (what is out of sight assumes nothing)
                _ if !self.s.tc.in_sight(l) => Val::NONE,
                _ => self.closed(value).or((!needed).then_some(Val::NONE))?,
            });
        }
        ((self.s.tc.check_what_is_made(no.0, no.1, self.s.kit.absurd)).ok())
            .map(|()| Checked { values, unnamed })
    }

    /// A proof of ⊥, under a variable of the type at the values.
    fn refuted(&mut self, ty: Val, binders: &[V]) -> Option<(Cx, Tm)> {
        let ty = self.closed(ty)?;
        let cx = self.s.tc.m.assume_so(self.empty, ty, false).0;
        let it = self.mk(Node::Var(0));
        Some((cx, self.against(cx, it, ty, binders)?))
    }

    /// The value with closed values for its variables, which are chosen as they are met.
    fn closed(&mut self, v: Val) -> Option<Val> {
        Some(self.at_the_values(v, true)?).filter(|&it| is_closed(it))
    }

    /// The same; if not `whole`, a variable that has no value stays.
    fn at_the_values(&mut self, v: Val, whole: bool) -> Option<Val> {
        let (mut work, mut met, mut all) = (vec![v], Set::default(), Vec::new());
        while let Some(v) = work.pop() {
            if is_closed(v) || self.walked.contains(&v) || !met.insert(v) {
                continue;
            }
            all.extend(whole.then_some(v));
            self.s.toil(1);
            match v.tag() {
                Tag::Var => (self.level(self.s.tc.m.aux(v)).is_some() || !whole).then_some(())?,
                _ => work.extend(self.s.tc.m.parts(v).iter().rev()),
            }
        }
        all.into_iter().for_each(|it| _ = self.walked.insert(it));
        Some(self.s.tc.m.put(v, &mut self.puts, &mut self.reach))
    }

    /// The term for the variable of this level, which has been checked, and its type.
    fn level(&mut self, l: u32) -> Option<(Tm, Val)> {
        self.s.descend();
        match *self.levels.get(l as usize)? {
            Given::Is(t, ty) => return Some((t, ty)),
            Given::InHand => return None,
            Given::Not => self.levels[l as usize] = Given::InHand,
        }
        let x = self.s.tc.m.value_at(self.s.cx, l);
        let ty = self.s.tc.m.type_at(self.s.cx, l);
        let before = (
            std::mem::take(&mut self.stuck),
            std::mem::take(&mut self.unopened),
        );
        let given = (x.tag() == Tag::Var).then_some(()).and_then(|()| {
            let (closed, hint) = (self.closed(ty)?, self.s.read(x, ty));
            let t = self.value(closed, Hint::Term(hint))?;
            self.s.tc.check_what_is_made(self.empty, t, closed).ok()?;
            let value = self.eval(t);
            self.puts.add(self.s.tc.m, x, value);
            Some((t, closed))
        });
        self.stuck = before.0 || self.stuck && given.is_none();
        self.unopened = before.1 || self.unopened && given.is_none();
        self.levels[l as usize] = given.map_or(Given::Not, |it| Given::Is(it.0, it.1));
        given
    }

    /// The term for a binder of the goal, if it has this type.
    pub fn of_a_binder(&mut self, x: V, ty: Val) -> Option<Tm> {
        let (t, its) = self.level(self.s.proofs.var(x).level)?;
        self.s.tc.m.conv_ty(0, its, ty).then_some(t)
    }

    /// A closed term of a closed type.
    pub fn value(&mut self, ty: Val, hint: Hint) -> Option<Tm> {
        self.s.descend();
        self.has_steps()?;
        let ty = self.force(ty);
        is_closed(ty).then_some(())?;
        let n = match hint {
            Hint::Term(_) if self.is(BLIND) => return self.made(ty, None),
            Hint::Term(n) if self.is_of_another_type(n, ty) => return self.made(ty, None),
            Hint::Term(n) if self.s.is_added(n) => n,
            _ => return self.made(ty, Some(hint)),
        };
        let root = self.s.root(n);
        match self.classes.get(&root).copied() {
            Some(Given::Is(t, its)) if its == ty || self.s.tc.m.conv_ty(0, its, ty) => {
                return Some(t);
            }
            Some(Given::InHand) if self.is_a_number(ty) => return self.made(ty, Some(hint)),
            Some(Given::InHand) => return None,
            Some(Given::Is(..)) => return self.made(ty, None),
            _ => self.classes.insert(root, Given::InHand),
        };
        let it = self.computed(ty, n).or_else(|| self.made(ty, Some(hint)));
        (self.classes).insert(root, it.map_or(Given::Not, |t| Given::Is(t, ty)));
        it
    }

    /// Where types are equal by other means than a fact, a term of data may still be met at another type than its own.
    fn is_of_another_type(&mut self, n: N, ty: Val) -> bool {
        let its = self.s.type_head(n);
        let [View::Data(d, ..), View::Data(e, ..)] = [its, ty].map(|it| self.s.view(it)) else {
            return (its.tag() == Tag::Data) != (ty.tag() == Tag::Data) && !its.neutral();
        };
        d != e || its != ty && (self.closed(its)).is_none_or(|its| !self.s.tc.m.conv_ty(0, its, ty))
    }

    fn is_a_number(&self, ty: Val) -> bool {
        matches!(self.s.view(ty), View::Data(d, ..) if d == self.s.kit.nat.0)
    }

    /// What a term of the class computes to at the values, if one is more than an unknown.
    fn computed(&mut self, ty: Val, n: N) -> Option<Tm> {
        let form = self.s.form(n);
        let by_parts = |it| matches!(it, Head::Con(_) | Head::Rec(_) | Head::Num(_));
        if form.is_some_and(|it| by_parts(self.s.head(it))) {
            return None;
        }
        form.into_iter().chain(self.s.class(n)).find_map(|it| {
            (!self.s.is_a_leaf(it)).then_some(())?;
            let v = match self.s.head(it) {
                Head::Op(_) | Head::Suc => self.of_its_parts(it)?,
                _ => self.closed(self.s.shown(it))?,
            };
            let head = self.force(v);
            let v = if head.neutral() { v } else { head };
            (self.s.tc.is_of(self.empty, v, ty)).then(|| quoted(self.s.tc.m, self.empty, v, ty))?
        })
    }

    fn of_its_parts(&mut self, n: N) -> Option<Val> {
        let mut parts = Vec::new();
        for part in self.s.kids(n).to_vec() {
            let ty = self.s.type_of(part);
            let ty = self.closed(ty)?;
            let it = self.value(ty, Hint::Term(part))?;
            parts.push(self.eval(it));
        }
        Some(self.s.rebuilt(n, &parts))
    }

    /// A term by the form of the type. With no hint nothing is known of it.
    fn made(&mut self, ty: Val, hint: Option<Hint>) -> Option<Tm> {
        let term = match hint {
            Some(Hint::Term(n)) => Some(n),
            _ => None,
        };
        let at_once = match self.s.view(ty) {
            View::Data(d, ..) if d == self.s.kit.nat.0 => return Some(self.number(hint)),
            View::Data(d, _, _, args) if d == self.s.kit.le.0 => {
                match (self.numeral(args.get(0)), self.numeral(args.get(1))) {
                    (Some(a), Some(b)) => return (a <= b).then(|| self.order(&a, &b))?,
                    _ => None,
                }
            }
            View::Data(d, ..) => return self.data(ty, d, hint),
            View::Type(l) => return self.a_type(l, hint),
            View::Record(..) | View::RecTy(..) => {
                let own = self.s.tc.m.labels(ty);
                let labels = self.s.tc.m.terms.labels(own);
                // (beside a path between types the term may be of another type)
                let term = term.filter(|&n| {
                    let its = self.s.type_head(n);
                    self.s.is_a_record(its) && self.s.tc.m.labels(its) == own
                });
                let users = term.map_or(Vec::new(), |n| self.s.users(n));
                let form = term.and_then(|n| self.s.form(n));
                let form = form.filter(|&it| {
                    matches!(self.s.head(it), Head::Rec(_))
                        && self.s.fields(it).len() == labels.len()
                });
                let hint = match hint {
                    Some(Hint::Nth(k)) => Hint::Nth(k),
                    _ if self.is(LEAST) || form.is_some() || !users.is_empty() => Hint::Nth(0),
                    _ => {
                        self.chosen |= LEAST | FULL;
                        self.records += 1;
                        Hint::Nth(self.records - 1)
                    }
                };
                let made = self.fields(ty, &mut |it, k| {
                    let named = (users.iter()).find(|&&u| it.s.head(u) == Head::Proj(labels[k]));
                    let its = form.map(|form| it.s.fields(form)[k]).or(named.copied());
                    let its = its.or_else(|| {
                        let whole = it.s.shown(term.filter(|_| !it.taken.is_empty())?);
                        let field = it.s.tc.m.proj(whole, labels[k]);
                        Some(it.s.read(field, Val::NONE))
                    });
                    its.map_or(hint, Hint::Term)
                });
                if made.is_some() || form.is_some() || !users.is_empty() {
                    return made;
                }
                let found = self.proved_within(IN_VAIN, ty);
                self.unopened |= found.is_none();
                return found;
            }
            View::Pi(..) => match self.function(ty, term) {
                Ok(it) => return it,
                Err(()) => None,
            },
            View::Ext(..) if let Some([of, a, b]) = self.s.path_of(ty) => {
                if self.s.tc.m.conv(0, of, a, b) {
                    let it = quoted(self.s.tc.m, self.empty, a, of)?;
                    return Some(self.mk(Node::ExtLam(it)));
                }
                // (closed data that does not convert is not equal)
                let (of, ends) = (self.force(of), [a, b].map(|it| self.force(it)));
                let plain = matches!(self.s.view(of), View::Data(d, ..) if self.s.tc.m.data(d).info().closed);
                if !ends.iter().any(|it| it.neutral()) {
                    return (!plain).then(|| self.proved(ty))?;
                }
                None
            }
            _ => None,
        };
        let found = at_once.or_else(|| self.proved(ty));
        self.stuck |= found.is_none()
            && !matches!(ty.tag(), Tag::Pi | Tag::Obj if self.s.path_of(ty).is_none());
        found
    }

    fn number(&mut self, hint: Option<Hint>) -> Tm {
        let n = match hint {
            Some(Hint::Nth(k)) => Int::from(i128::from(k)),
            Some(Hint::Term(n)) if let Some(it) = self.s.told_value(n) => it,
            _ if self.is(LEAST) => Int::ZERO,
            Some(Hint::Term(n)) if let Some(it) = self.a_free_place(n) => {
                self.chosen |= LEAST;
                it
            }
            Some(Hint::Term(n)) if self.powers || self.is_recurred_on(n) => {
                (self.chosen, self.small) = (self.chosen | LEAST, self.small + 1);
                Int::from(self.small - 1)
            }
            Some(Hint::Term(n)) if self.is(MADE_UP) && self.is_compared(n) => self.s.value(n),
            _ => {
                let compared = matches!(hint, Some(Hint::Term(n)) if self.is_compared(n));
                self.chosen |= LEAST | (MADE_UP * u32::from(compared));
                let next = &self.next_number + &Int::ONE;
                std::mem::replace(&mut self.next_number, next)
            }
        };
        self.s.tc.numeral(&n)
    }

    fn is_recurred_on(&mut self, n: N) -> bool {
        let (all, s) = (self.s.users(n), &mut *self.s);
        (all.into_iter()).any(|it| s.recurs_on_a_number(it).is_some_and(|on| s.same(on, n)))
    }

    /// Where the case tells what a list has at this unknown place: the first place of which no other such call on the list tells.
    fn a_free_place(&mut self, n: N) -> Option<Int> {
        let s = &mut *self.s;
        let (call, k) = s.users(n).into_iter().find_map(|it| {
            let (head, args) = s.spine(it);
            let k = args.iter().position(|&arg| s.same(arg, n))?;
            (matches!(s.head(head), Head::Elim(_)) && s.form(it).is_some()).then_some((head, k))
        })?;
        let ty = s.type_head(s.kid(call, 0));
        s.as_lists(ty)?;
        let mut taken = Vec::new();
        for it in s.equal.seen.so_far() {
            let (head, args) = s.spine(it);
            if s.same(head, call) && k < args.len() {
                taken.extend(s.told_value(args[k]));
            }
        }
        (0..=LONGEST as i128)
            .map(Int::from)
            .find(|it| !taken.contains(it))
    }

    fn is_compared(&self, n: N) -> bool {
        let compares = |&it: &N| matches!(self.s.operation(it), Some(K::Sub | K::Min | K::Max));
        self.s.users(n).iter().any(compares)
    }

    /// A type with elements if the case has one at hand; else as the style says.
    fn a_type(&mut self, level: Level, hint: Option<Hint>) -> Option<Tm> {
        let at_hand = match hint {
            Some(Hint::Term(n)) => {
                let it = self.s.stated(self.s.shown(n));
                self.s.at_hand(it).is_some()
            }
            _ => false,
        };
        let inhabited = at_hand || {
            let bit = INHABITED.unbounded_shl((self.chosen / INHABITED).count_ones());
            self.chosen |= bit;
            self.is(bit)
        };
        let (level, kit) = (self.s.tc.m.solved_level(level), &self.s.kit);
        let (low, unit) = (
            if inhabited { kit.nat.1 } else { kit.bottom.1 },
            self.unit(level)?,
        );
        self.chosen |= ONE_ELEMENT * u32::from(inhabited);
        Some(if inhabited && self.is(ONE_ELEMENT) {
            unit
        } else if level == self.s.tc.m.level_nat(0) {
            low
        } else {
            let labels = self.s.tc.m.out().positions(2);
            self.mk(Node::RecTy(labels, &[unit, low]))
        })
    }

    fn data(&mut self, ty: Val, d: DataId, hint: Option<Hint>) -> Option<Tm> {
        let (k, term) = match hint {
            Some(Hint::Nth(k)) => (k, None),
            Some(Hint::Term(n)) => (0, Some(n)),
            None => (0, None),
        };
        if let Some(form) = term.and_then(|n| self.s.form(n))
            && let Head::Con(c) = self.s.head(form)
        {
            let fields = self.s.fields(form).to_vec();
            self.s.tc.builds(c, ty).then_some(())?;
            return self.constructed(ty, c, &|k| Hint::Term(fields[k]));
        }
        if let Some((k, fields)) = term.and_then(|n| self.taken.get(&n).cloned()) {
            let (View::Data(_, sort, ..), data) = (self.s.view(ty), self.s.tc.m.data(d)) else {
                return None;
            };
            let mut own = (data.cons.iter().zip(data.first_con.0..)).filter(|it| it.0.sort == sort);
            return self.constructed(ty, ConId(own.nth(k)?.1), &|k| Hint::Term(fields[k]));
        }
        if let found @ Some(_) = term.and_then(|n| self.a_list(ty, n)) {
            return found;
        }
        if matches!(hint, Some(Hint::Nth(_))) {
            return self.nth(ty, d, k);
        }
        let first = match self.is(LEAST) {
            true => 0,
            false => (self.next_of.get(&d).copied()).unwrap_or(self.is(FULL).into()),
        };
        self.chosen |= FULL | (LEAST * u32::from(first > 0));
        let others = Vec::from_iter(term.into_iter().flat_map(|n| self.apart_from(ty, n)));
        let found = (first..first + 1 + others.len() as u32).find_map(|k| {
            let it = self.nth(ty, d, k)?;
            let value = self.eval(it);
            (!others
                .iter()
                .any(|&other| self.s.tc.m.conv(0, ty, value, other)))
            .then_some((k, it))
        });
        let (k, it) = found.or_else(|| Some((first, self.nth(ty, d, 0)?)))?;
        self.next_of.insert(d, k + 1);
        Some(it)
    }

    /// The values so far of the terms from which this one has to differ.
    fn apart_from(&mut self, ty: Val, n: N) -> Vec<Val> {
        let mut others = Vec::new();
        for (a, b) in self.apart.clone() {
            let other = [(a, b), (b, a)].into_iter().find(|it| self.s.same(it.0, n));
            let given = |it: &N| match self.classes.get(&self.s.root(*it)) {
                Some(Given::Is(..)) => true,
                Some(Given::InHand) => false,
                _ => self.s.form(*it).is_some(),
            };
            let other = other.map(|it| it.1).filter(given);
            if let Some(it) = other.and_then(|it| self.value(ty, Hint::Term(it))) {
                others.push(self.eval(it));
            }
        }
        others
    }

    /// A small value, as a rule another one for each `k`: first the constructors with no field, then `k` goes into a field.
    fn nth(&mut self, ty: Val, d: DataId, k: u32) -> Option<Tm> {
        let (View::Data(_, sort, ..), data) = (self.s.view(ty), self.s.tc.m.data(d)) else {
            return None;
        };
        let own =
            (0..data.cons.len()).filter(|&c| data.cons[c].sort == sort && data.cons[c].dims == 0);
        let recurs = |c: &usize| data.info().cons[*c].recs.iter().any(Option::is_some);
        let mut all = Vec::from_iter(own);
        all.sort_by_key(|c| (!data.cons[*c].fields.is_empty(), recurs(c)));
        let bare = (all.iter().filter(|&&c| data.cons[c].fields.is_empty())).count();
        let turned = match all.len() > bare {
            true => (k as usize).min(bare),
            false => k as usize % bare.max(1),
        };
        all.rotate_left(turned);
        (self.guessed < GUESSED).then_some(())?;
        self.guessed += 1;
        let found = all.into_iter().find_map(|c| {
            let recs = &data.info().cons[c].recs;
            let takes = recs.iter().position(Option::is_none).unwrap_or(0);
            let left = (k + 1).saturating_sub(
                bare as u32 + u32::from(recs.get(takes).is_some_and(Option::is_some)),
            );
            let left = if bare == 0 { k } else { left };
            let hint = |at| Hint::Nth(if at == takes { left } else { 0 });
            self.constructed(ty, ConId(data.first_con.0 + c as u32), &hint)
        });
        self.guessed -= 1;
        found
    }

    /// The calls on the term whose values the case tells: each as a value over the term alone, with what it must be and its type.
    fn targets(&mut self, n: N) -> Vec<(Val, Val, Val)> {
        let mut work = self.s.users(n);
        work.retain(|&it| {
            matches!(self.s.head(it), Head::Elim(_)) && self.s.same(self.s.kid(it, 0), n)
        });
        let mut found = Vec::new();
        while let Some(call) = work.pop() {
            let applied = |it: &N| self.s.head(*it) == Head::App && self.s.kid(*it, 0) == call;
            work.extend(Vec::from_iter(self.s.users_of(call).filter(applied)));
            let told = self.s.form(call).is_some()
                || self.s.is_a_number(call) && self.s.told_value(call).is_some();
            let ty = self.s.type_of(call);
            let wanted = (told && self.s.is_seen(call))
                .then(|| self.closed(ty))
                .flatten();
            let wanted = wanted.and_then(|ty| match self.is_a_number(ty) {
                true => Some((self.number(Some(Hint::Term(call))), ty)),
                false => Some((self.value(ty, Hint::Term(call))?, ty)),
            });
            if let Some((wanted, ty)) = wanted {
                let call = self.at_the_values(self.s.node(call).val, false);
                found.extend(call.map(|it| (it, self.eval(wanted), ty)));
            }
        }
        found
    }

    /// The value, and the fields of its constructor, each with its type: a call that may find no element gives `some` of one.
    fn within(&mut self, v: Val, ty: Val) -> Vec<(Val, Val)> {
        let mut all = vec![(v, ty)];
        let (value, ty) = (self.force(v), self.force(ty));
        if let View::Con(c, fields) = self.s.view(value)
            && matches!(self.s.view(ty), View::Data(..))
            && !self.is_a_number(ty)
        {
            let (at, fields) = (self.s.tc.m.con_ref(c).at, Vec::from_iter(fields.iter()));
            for (k, &field) in fields.iter().enumerate() {
                let its = self.s.tc.m.entry_type(ty, at, k, |_, j| fields[j]);
                all.push((field, its));
            }
        }
        all
    }

    /// A list at which the calls on it have the values that the case tells, if it tells any.
    fn a_list(&mut self, ty: Val, n: N) -> Option<Tm> {
        let (end, more, rest) = self.s.as_lists(ty).filter(|_| !self.is(LEAST))?;
        let targets = self.targets(n);
        (!targets.is_empty()).then_some(())?;
        self.chosen |= LEAST;
        let mut unknowns = Vec::new();
        for it in self.s.class(n) {
            let it = self.s.node(it).val;
            unknowns.push(self.s.tc.m.put(it, &mut self.puts, &mut self.reach));
        }
        let missed = |it: &mut Self, list: Tm| {
            let list = it.eval(list);
            let by = Vec::from_iter(unknowns.iter().map(|&x| (x, list)));
            let misses = |&&(call, wanted, ty): &&(Val, Val, Val)| {
                let call = it.s.tc.m.replaced(call, &by);
                let call = it.force(call);
                is_closed(call) && !it.s.tc.m.conv(0, ty, call, wanted)
            };
            Vec::from_iter(targets.iter().filter(misses).copied())
        };
        for &(_, wanted, its) in &targets {
            if self.s.tc.m.conv_ty(0, its, ty) {
                let whole = quoted(self.s.tc.m, self.empty, wanted, ty)?;
                if missed(self, whole).is_empty() {
                    return Some(whole);
                }
            }
        }
        let empty = self.mk(Node::Con(end, &[]));
        let link = self.constructed(ty, more, &|_| Hint::Nth(0))?;
        let link = self.s.tc.m.terms.children(link).to_vec();
        let at = self.s.tc.m.con_ref(more).at;
        let of_links = |it: &mut Self, links: &[Vec<Tm>]| {
            links.iter().rev().fold(empty, |list, link| {
                let mut link = link.clone();
                link[rest] = list;
                it.mk(Node::Con(more, &link))
            })
        };
        let mut now = self.s.steps();
        for length in 0..=LONGEST {
            let since = self.s.steps() - std::mem::replace(&mut now, self.s.steps());
            self.for_lists = self.for_lists.saturating_sub(since);
            (self.for_lists > 0).then_some(())?;
            let mut links = vec![link.clone(); length];
            let mut list = of_links(self, &links);
            let mut left = missed(self, list);
            // (an element that a call reads is put at the first place where that mends the call)
            while let Some(&(_, wanted, its)) = left.first() {
                let mended =
                    self.within(wanted, its)
                        .into_iter()
                        .find_map(|(part, its)| {
                            let k = (0..link.len()).filter(|&k| k != rest).find(|&k| {
                                let field = self.s.tc.m.entry_type(ty, at, k, |m, j| {
                                    m.later_in(self.empty.env, link[j])
                                });
                                self.s.tc.m.conv_ty(0, field, its)
                            })?;
                            let element = quoted(self.s.tc.m, self.empty, part, its)?;
                            (0..length)
                                .filter(|&j| links[j][k] == link[k])
                                .find_map(|j| {
                                    let mut new = links.clone();
                                    new[j][k] = element;
                                    let it = of_links(self, &new);
                                    let now = missed(self, it);
                                    (now.len() < left.len()).then_some((new, it, now))
                                })
                        });
                let Some(it) = mended else { break };
                (links, list, left) = it;
            }
            if left.is_empty() {
                return Some(list);
            }
        }
        None
    }

    /// A table of the calls in sight, or a function from an argument that is refuted. `Err`: the form does not tell.
    fn function(&mut self, ty: Val, term: Option<N>) -> Result<Option<Tm>, ()> {
        let (mut cx, mut end, mut subjects) = (self.empty, ty, Vec::new());
        if self.s.tc.term_pi(ty).is_none() {
            // (a function of a dimension: one that does not vary)
            let plain =
                self.s.tc.m.pi_dom(ty) == Val::INTERVAL && !self.s.tc.mentions_its_variable(ty);
            let end = plain.then(|| self.s.tc.m.pi_cod(ty, Val::ZERO));
            let body = end.and_then(|it| self.value(it, Hint::Nth(0)));
            return Ok(body.map(|it| self.mk(Node::Lam(Binder::Dim, it))));
        }
        while let Some((dom, pi)) = self.s.tc.term_pi(end) {
            let x;
            (cx, x) = self.s.tc.m.assume_so(cx, dom, false);
            subjects.push((x, dom));
            end = self.s.tc.m.pi_cod(pi, x);
        }
        end = self.force(end);
        let (arity, fixed) = (cx.depth, is_closed(end));
        let mut body = (fixed.then(|| self.tabled(ty, term, (cx, &subjects), end))).flatten();
        let mut told = fixed;
        for &(x, dom) in &subjects {
            if body.is_none() {
                let (it, dom) = (self.s.tc.m.quote(cx, x), self.force(dom));
                told &= is_closed(dom);
                let no = self.against(cx, it, dom, &[]);
                body = no.and_then(|no| self.absurd(cx, (no, self.s.kit.absurd), end));
            }
        }
        match body {
            None if !told => Err(()),
            _ => Ok(body.map(|it| self.s.tc.m.out().lams(arity, it))),
        }
    }

    fn tabled(
        &mut self,
        ty: Val,
        term: Option<N>,
        (cx, subjects): (Cx, &[(Val, Val)]),
        end: Val,
    ) -> Option<Tm> {
        let mut calls = Vec::from_iter(term);
        for _ in subjects {
            let s = &*self.s;
            let above = |&f: &N| {
                let users = s.users(f).into_iter();
                users.filter(move |&it| s.head(it) == Head::App && s.same(s.kid(it, 0), f))
            };
            let mut met = Set::default();
            calls = (calls
                .iter()
                .filter(|&&f| met.insert(s.root(f)))
                .flat_map(above))
            .collect();
        }
        let mut rows = Vec::new();
        for call in calls {
            let args = self.s.spine(call).1;
            let (mut values, mut rest) = (Vec::new(), ty);
            for &arg in &args[args.len().saturating_sub(subjects.len())..] {
                let Some((dom, pi)) = self.s.tc.term_pi(rest) else {
                    break;
                };
                let Some(it) = self.value(dom, Hint::Term(arg)) else {
                    break;
                };
                values.push(self.eval(it));
                rest = self.s.tc.m.pi_cod(pi, values[values.len() - 1]);
            }
            let seen = values.len() == subjects.len() && self.s.is_seen(call);
            rows.extend(
                (seen.then(|| self.value(end, Hint::Term(call))).flatten()).map(|it| (values, it)),
            );
        }
        self.chosen |= AS_THE_FIRST * u32::from(!rows.is_empty());
        let first = (rows.first().filter(|_| self.is(AS_THE_FIRST))).map(|it| it.1);
        let otherwise = first
            .or_else(|| self.value(end, Hint::Nth(0)))
            .or(rows.first().map(|it| it.1))?;
        let level = self.s.tc.m.sort_of(0, end).level().ok()?;
        let ty = quoted(self.s.tc.m, self.empty, end, Val::NONE)?;
        self.table(
            cx,
            subjects,
            rows,
            End {
                ty,
                level,
                otherwise,
                loose: false,
            },
        )
    }

    /// A proof by a search of its own, which has the closed lemmas of the list.
    pub fn proved(&mut self, ty: Val) -> Option<Tm> {
        self.proved_within(A_PROOF, ty)
    }

    fn proved_within(&mut self, steps: u64, ty: Val) -> Option<Tm> {
        let of = self.s.call;
        let steps = steps.min(self.until.saturating_sub(self.s.steps()));
        let began = (self.in_vain < IN_VAIN).then_some(self.s.steps())?;
        let closed = |it: &&super::list::Listed| {
            it.is_a_lemma && self.s.tc.m.terms.loose(it.function.term) == 0
        };
        let list = of.list.iter().filter(closed).cloned().collect();
        let call = Call {
            kit: of.kit.clone(),
            pieces: Vec::new(),
            any_term: Default::default(),
            plain: Default::default(),
            chose_past_a_cut: Default::default(),
            cx: of.cx,
            goal: ty,
            ground: false,
            for_search: true,
            steps,
            list,
        };
        let how = How {
            steps,
            checks: false,
            tells: false,
            goes_on: false,
            ..self.s.how
        };
        let mut search = Search::new(self.s.tc, &call, how);
        let found = search.a_try(steps, |s| {
            let goal = s.stated(ty);
            // (the late means, where a value is to be chosen or a proof in a family to be taken apart)
            let late = match s.says(goal) {
                Says::Implies(it, _) if s.former(it).tag() == Tag::Data => {
                    let it = s.former(it);
                    !s.tc.m.indices(it).is_empty()
                }
                Says::ForAll => s.held_inside(goal).a_value,
                _ => false,
            };
            if late {
                s.stages = s.tries;
            }
            let proof = s.prove(goal)?;
            s.cx = call.cx;
            s.written(proof)
        });
        let t = found.ok().filter(|&t| self.s.tc.m.terms.loose(t) == 0);
        let t = t.filter(|&t| self.s.tc.check(self.empty, t, ty).is_ok());
        self.in_vain += u64::from(t.is_none()) * (self.s.steps() - began);
        t
    }
}
