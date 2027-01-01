// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The goal taken apart by its form: functions, records, orders, and equations by their parts.

use super::facts::From;
use super::matching::Top;
use super::proof::{Of, P, Pf};
use super::read::quoted;
use super::says::{Says, St};
use super::search::{Goal, Run, Stand};
use super::splits::Split;
use super::terms::{Code, Head, N};
use super::told::{Count, Outside};
use super::trail::kept;
use super::witness::Inside;
use super::{Search, Stop, Try};
use crate::int::Int;
use crate::omega::kit::K;
use antt_values::cube::FIELDS;
use antt_values::{Binder, Map, Name, Node, Set, Tm, Val, View};
use std::rc::Rc;

/// The steps in which a part is sought whole among the facts; and among the fields of shut records, or from lemmas by its name.
const WHOLE: u64 = 30_000;
const BY_NAME: u64 = 200_000;
/// The steps that a search may lose on stuck goals that have computed and are still sought whole.
const STAYS: u64 = 120_000;
/// How many orders and equations of a sum are looked at.
const PARTS: u32 = 64;
/// How many parts of a goal are looked through for a law or a value, and in how many steps.
const INSIDE: u32 = 2_000;
const A_LOOK: u64 = 10_000;
/// After each of so many first binders of a run, what is left is sought among the facts.
const RESTS: usize = 8;

/// How many parts may be proved one inside the other, so that the stack holds them.
const NESTED_PARTS: u64 = 120_000;

impl Search<'_, '_, '_> {
    /// A proof of the statement, with all means.
    pub fn prove(&mut self, it: St) -> Try<P> {
        self.descend();
        self.has_steps()?;
        self.way.inside.0 += 1;
        if self.way.inside.0 > NESTED_PARTS {
            return Err(Stop::Count(Count::Nesting));
        }
        (self.witnesses.by_name.0, self.witnesses.stays.0) = (false, false);
        if matches!(
            self.says(it),
            Says::Each | Says::Record | Says::Implies(..) | Says::ForAll
        ) {
            self.settle()?;
            let since = self.breaks();
            if let Some(no) = self.clash() {
                return Ok(self.absurd(no, self.ty(it)));
            } else if let Some(p) = self.as_a_whole(it)? {
                return Ok(p);
            } else if self.held_inside(it).a_value {
                self.chooses_on(since)?;
            }
        }
        let first = self.first_to_say(it);
        let had = self.of_witnesses.proved.get(&first).copied();
        if let Some(p) = had.filter(|&p| self.serves_here(p)) {
            return Ok(p);
        }
        let p = self.prove_by_form(it)?;
        if matches!(self.says(it), Says::Le(..) | Says::Eq(..)) {
            self.of_witnesses.proved.insert(first, p);
        }
        Ok(p)
    }

    fn prove_by_form(&mut self, it: St) -> Try<P> {
        let whole = Goal { is: it, part: it };
        match self.says(it) {
            Says::Implies(..) | Says::ForAll => self.entered(it),
            Says::Cube => (self.at_hand(it)).ok_or(Stop::Outside(Outside::GoalOverTheInterval)),
            Says::Each => self.by_fields(it),
            Says::Record => self.with_values_for_fields(whole),
            Says::Le(a, b) => self.by_the_contrary(whole, a, b),
            Says::Data if let Some(p) = self.some_datum(it) => Ok(p),
            _ => {
                self.see_statement(it);
                self.close(whole)
            }
        }
    }

    /// For a part that holds a law or a value: a proof from a hypothesis, a field of one, or a lemma that gives it whole.
    fn as_a_whole(&mut self, it: St) -> Try<Option<P>> {
        let (inside, whole) = (self.held_inside(it), Goal { is: it, part: it });
        if !(inside.a_value || inside.a_law || inside.further_in) {
            return Ok(None);
        }
        if let found @ Some(_) = self.at_hand_so(it, true) {
            return Ok(found);
        } else if self.witnesses.unopened.0 {
            return Ok(None);
        } else if self.witnesses.brief.0 {
            return Ok(self.by_its_name(whole));
        }
        if inside.a_value && !self.ground && self.has_shut_hypotheses() {
            let unopened = |s: &mut Self| {
                (s.witnesses.unopened.0, s.witnesses.but_the_goals.0) = (true, true);
                s.prove_by_form(it)
            };
            if let Ok(p) = self.a_try(WHOLE, unopened) {
                return Ok(Some(p));
            }
        }
        if self.has_shut_records()
            && let found @ Some(_) = self.a_field_that_converts(it, BY_NAME)?
        {
            return Ok(found);
        }
        // (the arguments of a named record compute by the equations)
        if self.predicate(it).is_some() {
            let n = self.type_term(it);
            self.see(n);
            if let found @ Some(_) = self.at_hand_so(it, true) {
                return Ok(found);
            }
        }
        let until = self.steps() + WHOLE;
        // (`grind_qf` has no lemma to give it by its name, but an implication may end in it)
        let more = |s: &mut Self| {
            Ok(s.open_a_layer()?
                || s.ground
                    && (s.all_implications()?
                        || s.conclude_so(false)?
                        || s.at_the_goals_variables(true)?))
        };
        while self.steps() < until && self.clash().is_none() && more(self)? {
            // (equations and computing alone: the numbers wait)
            self.follow()?;
            while self.clash().is_none() && self.take_in_what_is_new()? {
                self.follow()?;
            }
            if let found @ Some(_) = self.at_hand_so(it, true) {
                return Ok(found);
            }
        }
        if let found @ Some(_) = self.at_equal_records(it)? {
            return Ok(found);
        }
        Ok(self.by_its_name(whole))
    }

    /// A named predicate from a lemma or an implication that gives it whole.
    fn by_its_name(&mut self, whole: Goal) -> Option<P> {
        let it = whole.is;
        if self.ground || self.predicate(it).is_none() {
            return None;
        }
        let steps = match self.may_come_whole(it, true) {
            true => BY_NAME,
            false if self.may_come_in_a_case(it) => WHOLE,
            false => return None,
        };
        let by_name = |s: &mut Self| {
            s.witnesses.by_name.0 = true;
            s.see_statement(it);
            s.close(whole)
        };
        let wanted = std::mem::take(&mut self.met.wants.wide);
        let found = self.a_try(steps, by_name).ok();
        self.met.a_name_waits |= found.is_none() && self.met.wants.wide;
        self.met.wants.wide |= wanted;
        found
    }

    pub fn held_inside(&mut self, whole: St) -> Inside {
        kept!(self.of_witnesses.inside, whole, {
            let cut = self.tc.met_a_bound;
            let found = crate::tc::within(self, |s| s.tc, A_LOOK, |s| s.look_inside(whole));
            self.tc.met_a_bound = cut;
            found.unwrap_or(Inside {
                a_law: true,
                ..Inside::default()
            })
        })
    }

    fn look_inside(&mut self, whole: St) -> Inside {
        let (mut todo, mut left, mut found) = (vec![(whole, true)], INSIDE, Inside::default());
        let mut met = Vec::new();
        while let Some((it, owed)) = todo
            .pop()
            .filter(|_| left > 0 && !(found.a_law && found.a_value))
        {
            left -= 1;
            self.toil(1);
            met.push(it);
            let head = self.force(self.ty(it));
            match self.view(head) {
                View::Pi(..) | View::Record(..) | View::RecTy(..) => {}
                View::Data(d, ..) if d != self.kit.le.0 => {}
                _ => continue,
            }
            let says = self.says(it);
            let law = self.predicate(it).is_some() || says == Says::ForAll;
            found.further_in |= law || says == Says::Record;
            found.a_law |= owed && law;
            match says {
                _ if !owed && found.further_in => {}
                Says::Implies(premise, end) => todo.extend([(premise, false), (end, owed)]),
                Says::Sum => todo.extend(self.inner(it).into_iter().map(|it| (it, false))),
                Says::ForAll => {
                    let pi = self.former(it);
                    let dom = self.tc.m.pi_dom(pi);
                    let end = self.end_at_a_variable(pi, dom);
                    todo.push((self.stated(end), owed));
                }
                Says::Each => todo.extend(self.parts(it).iter().map(|&it| (it, owed))),
                Says::Record => found.a_value |= owed,
                _ => {}
            }
        }
        // (what holds nothing need not be gone through again for each of its parts)
        if !(found.a_law || found.a_value || found.further_in) {
            met.truncate(if left > 0 { met.len() } else { met.len() / 2 });
            (self.of_witnesses.inside).extend(met.into_iter().map(|it| (it, found)));
        }
        found
    }

    /// Enters a run of binders at one place, and takes the arguments as facts. What is left after a binder may be at hand.
    fn entered(&mut self, it: St) -> Try<P> {
        let whole = self.ty(it);
        self.under(|s, place| {
            let (mut vars, mut end, mut rests) = (Vec::new(), it, Map::default());
            while matches!(s.says(end), Says::Implies(..) | Says::ForAll) {
                s.way.depth.0 += 1;
                let pi = s.former(end);
                (rests.entry(s.tc.m.text_in(pi))).or_insert((vars.len(), end));
                let (dom, name) = (s.tc.m.pi_dom(pi), s.tc.m.terms.binder(s.tc.m.text_in(pi)));
                let (x, value) = s.assume(place, name, dom, From::Goal)?;
                vars.push(x);
                s.way.bound.push(x);
                end = match s.says(end) {
                    Says::Implies(_, end) => end,
                    _ => {
                        let cod = s.tc.m.pi_cod(pi, value);
                        s.stated(cod)
                    }
                };
                if vars.len() <= RESTS && s.says(end) == Says::ForAll {
                    s.settle()?;
                    if let Some(rest) = s.at_hand(end) {
                        return Ok(s.lam(place, &vars, rest, Of::Type(whole)));
                    }
                }
            }
            let (all, had) = (vars.clone(), s.facts.functions.len());
            let run = Run {
                rests,
                vars: all,
                end,
                had,
            };
            s.way.run.set(Some(Rc::new(run)));
            let body = s.prove(end)?;
            Ok(s.lam(place, &vars, body, Of::Type(whole)))
        })
    }

    /// The end of a run of binders, from a function that has come since and states what was left before one of them.
    fn by_the_run(&mut self, goal: Goal) -> Option<P> {
        let run = self.way.run.get().clone().filter(|it| it.end == goal.is)?;
        let new = self.facts.functions.get(run.had..)?.to_vec();
        self.toil(new.len() as u64);
        for law in new {
            let pi = self.former(law.says);
            let Some(&(k, rest)) = run.rests.get(&self.tc.m.text_in(pi)) else {
                continue;
            };
            let (from, to) = (self.type_term(law.says), self.type_term(rest));
            [from, to].into_iter().for_each(|n| self.add(n));
            self.follow().ok()?;
            if self.head(from) == self.head(to) {
                // (a part that waits on a term whose value is known computes once it is in sight)
                let parts = self.kids(from).iter().zip(self.kids(to));
                let apart =
                    Vec::from_iter(parts.filter(|it| !self.same(*it.0, *it.1)).map(|it| *it.1));
                apart.into_iter().for_each(|n| self.see(n));
                self.follow().ok()?;
            }
            if self.same(from, to) {
                let path = self.explain(from, to);
                let f = self.moved(path, law.by, self.ty(rest));
                let args = Vec::from_iter(run.vars[k..].iter().map(|&x| self.variable(x)));
                return Some(self.app(f, &args, Of::Type(self.ty(goal.is))));
            }
        }
        None
    }

    /// Proves each field from the same facts.
    fn by_fields(&mut self, it: St) -> Try<P> {
        // (a field may name only some of a predicate's arguments, and need a lemma that another one shows)
        if !self.ground && self.predicate(it).is_some() {
            let name = self.type_term(it);
            (self.kids(name).to_vec().into_iter()).for_each(|n| self.see(n));
        }
        let parts = self.parts(it);
        let (ty, head) = (self.ty(it), self.former(it));
        let labels = self.tc.m.labels(head);
        let whole = |s: &mut Self, all: Vec<P>| s.pf(Pf::Rec(labels, all.into()), Of::Type(ty));
        self.part_by_part(
            it,
            parts.len(),
            Vec::new(),
            (&|s, k| s.prove(parts[k]), &whole),
        )
    }

    /// `a ≤ b`, by refuting `b < a`.
    fn by_the_contrary(&mut self, goal: Goal, a: N, b: N) -> Try<P> {
        if let Some(p) = self.at_hand(goal.is) {
            return Ok(p);
        }
        // (0 counts as met from here on, among the numbers that are tried as values)
        self.numeral_term(&Int::ZERO);
        self.under(|s, place| {
            let contrary = s.below(b, a);
            let (x, _) = s.assume(place, Name(0), s.ty(contrary), From::Goal)?;
            let is = s.stated(s.kit.absurd);
            let body = s.close(Goal { is, ..goal })?;
            Ok(s.by_contra([a, b], (place, x), body))
        })
    }

    /// `grind_qf` takes an element at hand before a constant, and a field of one after it.
    pub fn some_datum(&mut self, it: St) -> Option<P> {
        let head = self.former(it);
        let plain =
            self.ground && self.tc.m.kind_of(head).is_some() && self.tc.m.parts(head).len() == 2;
        let first = (0..self.facts.all.len())
            .filter(|_| plain)
            .find(|&k| self.former(self.facts.all[k].says) == head);
        let first = first.map(|k| self.facts.all[k].by);
        let had = if self.ground {
            first.or_else(|| self.at_hand(it))
        } else {
            None
        };
        let whole = had.filter(|&p| !matches!(self.proofs.row(p).is, Pf::Proj(..)));
        whole.or_else(|| self.a_bare_constructor(it)).or(had)
    }

    /// The first constructor with no field, of data with no index and no path.
    pub fn a_bare_constructor(&mut self, it: St) -> Option<P> {
        let (ty, head) = (self.ty(it), self.former(it));
        let value = *self.constants_of(head).first()?;
        Some(self.val(value, ty))
    }

    /// Whether what is left of the goal holds by now.
    pub fn test(&mut self, goal: Goal) -> Try<Stand> {
        let it = goal.is;
        match self.says(it) {
            Says::Empty => return Ok(Stand::Open),
            Says::Eq(a, b) if self.same(a, b) => return Ok(Stand::Proved(self.explain(a, b))),
            Says::Eq(a, b) if self.is_a_number(a) => {
                let may = self.value(a) == self.value(b);
                let found = if may { self.follows_eq(a, b)? } else { None };
                return Ok(found.map_or(Stand::Open, Stand::Proved));
            }
            Says::Eq(a, b) if let Some(p) = self.an_equation_at_hand(it, a, b) => {
                return Ok(Stand::Proved(p));
            }
            Says::Opaque if let Some(stand) = self.as_it_stands(it)? => return Ok(stand),
            Says::Opaque if let Some(p) = self.by_the_run(goal) => return Ok(Stand::Proved(p)),
            Says::Opaque if let Some(p) = self.still_whole(goal) => return Ok(Stand::Proved(p)),
            Says::Opaque if (self.ground || self.witnesses.stays.0) && self.a_law_may_give(it) => {
                return Ok(match self.outright_or_tried(it, false, 0)? {
                    Ok(p) => Stand::Proved(p),
                    Err(split) => split.map_or(Stand::Open, Stand::Asks),
                });
            }
            Says::Opaque if let Some(p) = self.as_computed(it)? => return Ok(Stand::Proved(p)),
            Says::Opaque if self.holds_inside(it).is_none() => {}
            Says::Sum | Says::Eq(..) => {}
            _ => return Ok(self.at_hand(it).map_or(Stand::Open, Stand::Proved)),
        }
        self.witnesses.for_the_goal.0 = true;
        let found = self.with_tries(it);
        self.witnesses.for_the_goal.0 = false;
        Ok(match found? {
            Ok(p) => Stand::Proved(p),
            Err(split) => {
                (split.or_else(|| self.a_side_waits(it))).map_or(Stand::Open, Stand::Asks)
            }
        })
    }

    /// Where the term may be read, a proof that is moved along an equation to a numeral in the text of a λ yields to an implication that ends in just this type,
    /// and waits for a reading in which that may serve.
    fn as_it_stands(&mut self, it: St) -> Try<Option<Stand>> {
        let moved = |s: &Self, p| {
            let Pf::Moved(path, _) = s.proofs.row(p).is else {
                return false;
            };
            let (mut todo, mut met) = (vec![s.ends_of(path)], Set::default());
            while let Some((a, b)) = todo.pop() {
                if a != b && s.head(a) == s.head(b) && met.insert((a, b)) {
                    let written = |&n: &N| s.numeral(n).is_some();
                    let differ = |(x, y)| written(x) != written(y);
                    if matches!(s.head(a), Head::Code(Code::Lam, _))
                        && s.kids(a).iter().zip(s.kids(b)).any(differ)
                    {
                        return true;
                    }
                    todo.extend(s.kids(a).iter().copied().zip(s.kids(b).iter().copied()));
                }
            }
            false
        };
        if self.tc.stands.unread || !self.at_hand(it).is_some_and(|p| moved(self, p)) {
            return Ok(None);
        }
        let own = self.type_term(it);
        for law in self.facts.functions.so_far() {
            self.toil(1);
            if let Says::Implies(premise, end) = self.says(law.says)
                && self.says(end) == Says::Opaque
                && self.type_term(end) == own
                && let Ok(p) = self.outright_or_tried(premise, false, 0)?
            {
                let p = self.app(law.by, &[p], Of::Type(self.ty(it)));
                return Ok(Some(Stand::Proved(p)));
            }
        }
        Ok(self.is_read_again().then_some(Stand::Open))
    }

    /// For a sum with a side whose fields name each other: its type and those of its kind at hand come into sight, so that their
    /// numbers are compared.
    pub fn see_the_types_of_sums(&mut self, goal: Goal) -> bool {
        if self.says(goal.is) != Says::Sum || self.sides(goal.is).iter().all(Option::is_some) {
            return false;
        }
        let (own, seen) = (self.type_term(goal.is), self.equal.seen.len());
        for (says, _) in self.facts.sums.so_far() {
            let its = self.type_term(says);
            if self.head(its) == self.head(own) {
                self.see(its);
                self.see(own);
            }
        }
        self.equal.seen.len() > seen
    }

    /// A split on flat data on which a term in a side of the sum waits.
    fn a_side_waits(&mut self, it: St) -> Option<Split> {
        (self.says(it) == Says::Sum).then_some(())?;
        let mut all = self.sides_named(it).into_iter();
        all.find_map(|n| self.waits_for(n).filter(|&on| self.is_flat(on)))
            .map(Split::Term)
    }

    /// For a stuck type that has computed: a proof at hand, else one of what it has come to.
    pub fn as_computed(&mut self, it: St) -> Try<Option<P>> {
        let n = self.type_term(it);
        let Some(form) = self.form(n).filter(|&form| form != n) else {
            return Ok(None);
        };
        if let found @ Some(_) = self.at_hand(it) {
            return Ok(found);
        }
        // (an implication at hand may give it whole)
        if self.implications_into(n)? && self.conclude()? {
            self.settle()?;
            if let found @ Some(_) = self.at_hand(it) {
                return Ok(found);
            }
        }
        let now = self.stated(self.shown(form));
        // (a term of one field may bring what proves another)
        self.see_statement(now);
        let Some(p) = self.unless_met(form, |s| s.prove(now)).transpose()? else {
            return Ok(None);
        };
        let path = self.explain(form, n);
        Ok(Some(self.moved(path, p, self.ty(it))))
    }

    /// For a sum with a side that binds a variable or is a truncation, so that the values do not tell how it stands: a split on an order
    /// or equation in it that is still open.
    pub fn a_side_turns_on(&mut self, goal: Goal) -> Try<Option<Split>> {
        let (mut todo, mut atoms, mut binds) = (vec![goal.is], Vec::new(), false);
        let mut met = Set::default();
        while let Some(it) = todo.pop().filter(|_| atoms.len() < PARTS as usize) {
            self.toil(1);
            match self.says(it) {
                _ if !met.insert(it) => {}
                Says::Sum | Says::Each | Says::Implies(..) => {
                    todo.extend(self.inner(it).into_iter().rev())
                }
                Says::Record | Says::ForAll => binds = true,
                Says::Opaque if let Some((inside, _)) = self.holds_inside(it) => {
                    binds = true;
                    todo.push(self.stated(inside));
                }
                says => atoms.push(says),
            }
        }
        for says in &atoms {
            if !binds {
                if let Says::Eq(a, b) = *says
                    && !self.is_a_number(a)
                {
                    let split = self.turned_equation_split(a, b)?;
                    if let open @ Some(_) = self.unless_made(split, goal) {
                        return Ok(open);
                    }
                }
                continue;
            }
            let open = match *says {
                Says::Le(a, b) => {
                    let above = self.suc(b);
                    let told =
                        self.follows_le(a, b)?.is_some() || self.follows_le(above, a)?.is_some();
                    (!told).then_some(Split::Order(a, b))
                }
                Says::Eq(a, b) if self.same(a, b) || self.is_denied(a, b) => None,
                Says::Eq(a, b) if self.is_a_number(a) => Some(Split::Equal(a, b)),
                Says::Eq(a, b) => {
                    let mut sides = [a, b].into_iter();
                    match sides.find(|&n| self.form(n).is_none() && self.may_be_split(n)) {
                        Some(n) => Some(Split::Term(n)),
                        None => self.turned_equation_split(a, b)?,
                    }
                }
                _ => None,
            };
            if let open @ Some(_) = self.unless_made(open, goal) {
                return Ok(open);
            }
        }
        Ok(None)
    }

    /// An equation of functions, records or values of one constructor, from the equations of the parts.
    pub fn by_the_parts_of_an_equation(&mut self, goal: Goal) -> Try<Option<P>> {
        let Says::Eq(a, b) = self.says(goal.is) else {
            return Ok(None);
        };
        let (ty, place, outer) = (self.type_head(a), self.a_place(), self.whole.take());
        let around = *self.way.whole.get();
        self.way.whole.set(Some((a, b, place)));
        let done = match self.view(ty) {
            View::Pi(..) => self.at_a_new_variable(a, b, ty),
            View::RecTy(..) | View::Record(..) => self.field_by_field(a, b, ty),
            View::Data(..) => self.under_one_constructor(a, b),
            _ => Ok(None),
        };
        self.way.whole.set(around);
        // (work that was broken off may have left the proof of another equation)
        let found = std::mem::replace(&mut self.whole, outer).filter(|it| it.0 == place);
        found.map_or(done, |it| Ok(Some(it.1)))
    }

    /// If the two sides are joined while a part is being proved, by nothing that was bound since, that is the proof of the whole: it
    /// may need none of the cases that showed the parts.
    pub fn note_the_whole(&mut self) {
        if let Some((a, b, place)) = *self.way.whole.get()
            && self.whole.is_none_or(|it| it.0 != place)
            && self.same(a, b)
        {
            let p = self.explain(a, b);
            let innermost = self.proofs.places(self.proofs.row(p).needs).next();
            self.whole = innermost.is_none_or(|it| it < place).then_some((place, p));
        }
    }

    /// `t ≡ c`, where the type has just two constants: by a split on `t`.
    pub fn by_the_other_constant(&mut self, goal: Goal) -> Try<Option<P>> {
        let Says::Eq(a, b) = self.says(goal.is) else {
            return Ok(None);
        };
        let t = match (self.form(a), self.form(b)) {
            (None, Some(_)) => a,
            (Some(_), None) => b,
            _ => return Ok(None),
        };
        let may = self.has_two_constants(t) && self.may_be_split(t);
        (may.then(|| self.split_so(Split::Term(t), goal, false))).transpose()
    }

    /// Its type has two constructors, both with no field.
    pub fn has_two_constants(&mut self, n: N) -> bool {
        let ty = self.type_head(n);
        let of_one_sort = self.data_of(ty).filter(|it| it.0.sorts.len() == 1);
        let cons = of_one_sort.map_or(&[][..], |it| &it.0.cons);
        cons.len() == 2 && cons.iter().all(|c| c.fields.is_empty()) && self.has_plain_cases(n)
    }

    /// An equation of numbers, from the two orders.
    pub fn by_two_orders(&mut self, goal: Goal) -> Try<Option<P>> {
        let (a, b) = match self.says(goal.is) {
            Says::Eq(a, b) if self.is_a_number(a) => (a, b),
            _ => return Ok(None),
        };
        let [up, down] = [self.order(a, b), self.order(b, a)].map(|is| Goal { is, ..goal });
        let up = self.by_the_contrary(up, a, b)?;
        let down = self.by_the_contrary(down, b, a)?;
        let [x, y] = [a, b].map(|n| self.term(n));
        Ok(Some(self.by(
            K::BothWays,
            &[x, y, up, down],
            Of::Path(a, b),
        )))
    }

    /// The equation between these values of type `ty`, proved as a goal of its own.
    fn an_equation(&mut self, [a, b]: [Val; 2], ty: Val) -> Try<P> {
        let [a, b] = [a, b].map(|v| self.read(v, ty));
        let it = self.equation(a, b);
        let p = self.under(|s, _| s.prove(it))?;
        Ok(self.as_path(p, a, b))
    }

    /// The path whose body stands under a variable for each of these proofs and the dimension, and names nothing else.
    fn closed_line(&mut self, body: Tm, from: Vec<P>, a: N, b: N) -> P {
        let line = Pf::Line(body, self.call.cx.depth, [].into(), from.into());
        self.pf(line, Of::Path(a, b))
    }

    /// `f ≡ g`, from the equation of their results at a new variable.
    pub fn at_a_new_variable(&mut self, f: N, g: N, pi: Val) -> Try<Option<P>> {
        let Some((dom, _)) = self.tc.term_pi(pi) else {
            return Ok(None);
        };
        let name = self.tc.m.terms.binder(self.tc.m.text_in(pi));
        let each = self.under(|s, place| {
            s.way.depth.0 += 1;
            let outer = s.cx;
            let (x, value) = s.assume(place, name, dom, From::Goal)?;
            s.way.bound.push(x);
            let sides = [f, g].map(|n| s.tc.m.app(s.shown(n), value));
            let cod = s.tc.m.pi_cod(pi, value);
            let body = s.an_equation(sides, cod)?;
            let (a, b) = s.ends_of(body);
            let end = s.equation(a, b);
            let [dom, end] = [(outer, dom), (s.cx, s.ty(end))];
            let inner = s.tc.m.outer(end.0, outer.depth + 1);
            let both =
                [(outer, dom.1), (inner, end.1)].map(|(cx, ty)| quoted(s.tc.m, cx, ty, Val::NONE));
            let [Some(dom), Some(end)] = both else {
                return Err(Stop::Outside(Outside::TypeNotTold));
            };
            let ty = s.tc.m.out().pi(name, dom, end);
            let ty = s.tc.m.eval_in(outer.env, ty);
            Ok(s.lam(place, &[x], body, Of::Type(ty)))
        })?;
        let [x, i, h] = [0, 1, 2].map(|k| self.tc.m.out().var(k));
        let at = self.tc.app(h, &[x]);
        let at = self.tc.mk(Node::ExtApp(at, &[i]));
        let body = self.tc.m.out().lam(name, Binder::Term, at);
        Ok(Some(self.closed_line(body, vec![each], f, g)))
    }

    fn field_by_field(&mut self, a: N, b: N, ty: Val) -> Try<Option<P>> {
        let it = self.stated(ty);
        let (tele, labels) = (self.tc.m.tele(ty, FIELDS), self.tc.m.labels(ty));
        let names_another = |(k, &t): (usize, &Tm)| self.tc.m.terms.mentions(t, 0, k as u32);
        if tele.iter().enumerate().any(names_another) || self.is_shut(it) {
            return Ok(None);
        }
        let (n, [x, y]) = (tele.len() as u32, [a, b].map(|n| self.shown(n)));
        let (names, whole) = (self.tc.m.terms.labels(labels), self.equation(a, b));
        let field = |s: &mut Self, k: usize| {
            let sides = [x, y].map(|v| s.tc.m.proj(v, names[k]));
            let field = s.tc.m.field_type(ty, x, k);
            s.an_equation(sides, field)
        };
        let at = |k| {
            let [i, p] = [0, n - k].map(|ix| self.tc.m.out().var(ix));
            self.tc.mk(Node::ExtApp(p, &[i]))
        };
        let fields = Vec::from_iter((0..n).map(at));
        let body = self.tc.mk(Node::Rec(labels, &fields));
        let line = |s: &mut Self, paths| s.closed_line(body, paths, a, b);
        let p = self.part_by_part(whole, n as usize, Vec::new(), (&field, &line))?;
        Ok(Some(self.as_path(p, a, b)))
    }

    /// The record type has a field that the call's author could not write.
    pub fn is_shut(&mut self, it: St) -> bool {
        let head = self.former(it);
        self.has_a_private_field(head)
    }

    /// Both sides are values of one constructor, and no type depends on the fields that differ.
    fn under_one_constructor(&mut self, a: N, b: N) -> Try<Option<P>> {
        let (Some(x), Some(y)) = (self.form(a), self.form(b)) else {
            return Ok(None);
        };
        let like = matches!(self.head(x), Head::Con(_)) && self.head(x) == self.head(y);
        if !like || !self.witnesses.by_fields.insert((x, y)) {
            return Ok(None);
        }
        let pairs = self.side_by_side(x, y);
        let fields = self.fields(x).len();
        let differ = Vec::from_iter((0..pairs.len()).filter(|&k| pairs[k].0 != pairs[k].1));
        if (differ.iter()).any(|&k| k >= fields || self.is_leaned_on(x, k)) {
            return Ok(None);
        }
        let field = |s: &mut Self, j: usize| {
            let (u, v) = pairs[differ[j]];
            let it = s.equation(u, v);
            s.prove(it).map(|p| s.as_path(p, u, v))
        };
        let across = |s: &mut Self, paths: Vec<P>| {
            let paths = differ.iter().map(|&k| k as u32).zip(paths);
            s.pf(Pf::Along(x, paths.collect(), y), Of::Path(x, y))
        };
        let whole = self.equation(x, y);
        let work =
            |s: &mut Self| s.part_by_part(whole, differ.len(), Vec::new(), (&field, &across));
        // (a path constructor may join the two though their fields differ)
        let across = match self.head(x) {
            Head::Con(c) if !self.has_no_paths(c) => match self.a_try(WHOLE, work) {
                Ok(p) => p,
                Err(_) => return Ok(None),
            },
            _ => work(self)?,
        };
        let all = [
            self.explain(a, x),
            self.as_path(across, x, y),
            self.explain(y, b),
        ];
        Ok(Some(self.trans(&all)))
    }

    /// The stuck type has computed, and a function at hand that binds a variable ends in a type with its head: for `grind_qf` it
    /// stays the goal until no split is left.
    fn a_law_may_give(&mut self, it: St) -> bool {
        let n = self.type_term(it);
        if self.form(n).is_none_or(|form| form == n) {
            return false;
        }
        let top = self.top(n);
        self.toil(self.facts.functions.len() as u64);
        (0..self.facts.functions.len()).any(|k| {
            let law = self.facts.functions[k].says;
            kept!(self.of_witnesses.ends, law, self.stuck_end(law)) == Some(top)
        })
    }

    /// `grind` seeks such a goal whole on a share.
    fn still_whole(&mut self, goal: Goal) -> Option<P> {
        let left = STAYS.saturating_sub(self.of_witnesses.stayed).min(WHOLE);
        if self.ground || self.witnesses.stays.0 || left == 0 || !self.a_law_may_give(goal.is) {
            return None;
        }
        let began = self.steps();
        let found = self.a_try(left, |s| {
            s.witnesses.stays.0 = true;
            s.close(goal)
        });
        self.of_witnesses.stayed += u64::from(found.is_err()) * (self.steps() - began);
        found.ok()
    }

    fn stuck_end(&mut self, law: St) -> Option<Top> {
        (self.says(law) == Says::ForAll).then_some(())?;
        let look = |s: &mut Self| {
            let mut it = law;
            while let Some((dom, pi)) = s.tc.term_pi(s.ty(it)) {
                let end = s.end_at_a_variable(pi, dom);
                it = s.stated(end);
            }
            (s.says(it) == Says::Opaque).then(|| {
                let n = s.type_term(it);
                s.top(n)
            })
        };
        self.at_a_look(A_LOOK, look)?
    }
}
