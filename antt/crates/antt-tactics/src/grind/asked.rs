// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Instances that no key brings: those for which the form of the goal or a pair of terms asks, and those at chosen numbers.

use super::chosen::key;
use super::facts::From;
use super::keys::{Fit, Instance, Key, Lemma};
use super::matching::{Lets, Top};
use super::proof::{Of, P};
use super::says::{Predicate, Says, St};
use super::search::Goal;
use super::splits::Split;
use super::terms::{Head, N};
use super::told::OrBroken;
use super::trail::{Flag, Number, Once, kept, undone};
use super::{Search, Try};
use crate::int::Int;
use crate::matcher::{Binds, Key as Named, Vars};
use crate::omega::kit::K;
use antt_values::data::any_node;
use antt_values::{Node, Set, View};
use std::rc::Rc;

/// The steps of a try to close an equation as a whole.
const WHOLE: u64 = 20_000;
/// How many statements and terms are looked through for the name of a record.
const LOOKED_AT: usize = 4_000;
/// How many records deep the ends of laws are looked into for a record.
const INSIDE_LAWS: u32 = 3;

/// How many fits are taken where the goal's form asks.
const WAYS: usize = 2;
/// The steps in which to match a lemma's end with a goal as both compute.
const A_LOOK: u64 = 5_000;
/// At chosen numbers: the most variables and tuples, the greatest numeral, and the bound under which each number is tried.
const VARIABLES: usize = 3;
const TUPLES: usize = 12;
const NUMERAL: i128 = 16;
const EACH: i128 = 8;

undone! {
    pub struct Asked {
        by_a_goal: Once<(u32, St, u64)>,
        /// with the depth of the case
        for_a_pair: Once<(u32, St, u64)>,
        equal: Once<(u32, N, N, u64)>,
        at_numbers: Once<u32>,
        read_at: Once<(u32, N)>,
        /// how many terms in sight have been filed by their arguments
        filed: Number,
        /// a premise of a lemma on equal terms is being proved: only what is wanted equal or denied is asked for
        inside: Flag,
    }
}

impl Search<'_, '_, '_> {
    pub(super) fn may_be_asked_for(&mut self, it: &Lemma) -> bool {
        it.role.is_turning()
            || self.bounds_a_call(it).is_some()
            || self.says(it.end) == Says::Record
    }

    /// For an end `f x ≤ y` or `y ≤ f x`: on which side `y` stands, its place, and the other side.
    fn bounds_a_call(&mut self, it: &Lemma) -> Option<(usize, usize, N)> {
        let Says::Le(a, b) = self.says(it.end) else {
            return None;
        };
        let (side, y, call) = match (self.place(it, a), self.place(it, b)) {
            (None, Some(y)) => (1, y, a),
            (Some(y), None) => (0, y, b),
            _ => return None,
        };
        let names_it = self.holes_in(call).iter().any(|h| h.1 == it.args[y].hole);
        (self.node(call).holes && !names_it).then_some((side, y, call))
    }

    /// Takes lemmas that bound a call by a variable, at a goal that bounds such a call.
    pub fn asked_by_an_order(&mut self, goal: Goal) -> Try<bool> {
        let orders = match self.says(goal.part) {
            Says::Le(a, b) => vec![[a, b]],
            Says::Eq(a, b) if self.is_a_number(a) => vec![[a, b], [b, a]],
            _ => return Ok(false),
        };
        let mut some = false;
        for it in self.lemmas.all.so_far() {
            let asks = self.bounds_a_call(&it);
            let Some((side, y, call)) = asks.filter(|_| {
                self.lemmas
                    .asked
                    .by_a_goal
                    .insert((it.number, goal.part, 0))
            }) else {
                continue;
            };
            let mut sides = orders.clone();
            while let Some(both) = sides.pop() {
                let mut from = vec![None; it.args.len()];
                from[y] = Some(both[side]);
                let at = both[1 - side];
                for terms in self.fits(&it, (call, at), from, (Lets::default(), WAYS))? {
                    let (key, fit) = (key(0, &[call]), Fit::new(terms, &[at]));
                    some |= self.take(&it, &key, &fit, false)? == Some(true);
                }
                sides.extend(self.less_the_same(both));
            }
        }
        Ok(some)
    }

    /// From `a + 1` and `b + 1`: `a` and `b`. From `a + 1` and what is known to be 9: `a` and 8.
    fn less_the_same(&mut self, both: [N; 2]) -> Option<[N; 2]> {
        let added = both.map(|n| match self.head(n) {
            Head::Suc => Some(Int::ONE),
            _ if self.operation(n) == Some(K::Add) => self.numeral(self.kid(n, 1)).cloned(),
            _ => None,
        });
        let by = added[0].clone().or(added[1].clone())?;
        let less = |s: &mut Self, k: usize| match &added[k] {
            Some(its) => (*its == by).then(|| s.kid(both[k], 0)),
            None => {
                let whole = s.numeral(s.form(both[k])?).filter(|it| **it >= by)?;
                Some(s.numeral_term(&(whole - &by)))
            }
        };
        Some([less(self, 0)?, less(self, 1)?])
    }

    /// Takes lemmas whose premise is a denial `¬ P` (such as `parts_of_ne`, `parts_of_not-≤`) directly at actual denials in context.
    pub fn asked_by_denials(&mut self) -> Try<bool> {
        let mut some = false;
        let denied_eqs = Vec::from_iter(self.denied().iter().map(|it| (it.0, it.1)));
        let fn_facts = self.facts.functions.so_far();
        for it in self.lemmas.all.so_far() {
            let Some(&negated) = it.role.forward_denied() else {
                continue;
            };
            match self.says(negated) {
                Says::Eq(x, y) => {
                    let wanted = self.top_of_type(x);
                    // (a premise is discharged by a denial written either way)
                    for (a, b) in (denied_eqs.iter()).flat_map(|&(a, b)| [(a, b), (b, a)]) {
                        if wanted.is_some() && self.top_of_type(a) != wanted {
                            continue;
                        }
                        if !self.lemmas.asked.equal.insert((it.number, a, b, u64::MAX)) {
                            continue;
                        }
                        let mut terms = vec![None; it.args.len()];
                        for (p, n) in [(x, a), (y, b)] {
                            if let Some(k) = self.place(&it, p) {
                                terms[k] = Some(n);
                            }
                        }
                        for one in self.instances_at(&it, &Key::default(), &Fit::new(terms, &[]))? {
                            self.waits(
                                (one.head, one.ty),
                                &one.terms,
                                From::Instance,
                                Some(it.origin),
                            )?;
                            some = true;
                        }
                    }
                }
                Says::Opaque | Says::Record => {
                    let pat = self.type_term(negated);
                    for &fact in &fn_facts {
                        let Says::Implies(q, empty) = self.says(fact.says) else {
                            continue;
                        };
                        if self.says(empty) != Says::Empty
                            || !self
                                .lemmas
                                .asked
                                .by_a_goal
                                .insert((it.number, fact.says, 0))
                        {
                            continue;
                        }
                        let at = self.type_term(q);
                        let from = vec![None; it.args.len()];
                        for terms in self.fits(&it, (pat, at), from, (Lets::default(), WAYS))? {
                            let (k, fit) = (key(0, &[pat]), Fit::new(terms, &[at]));
                            some |= self.take(&it, &k, &fit, false)? == Some(true);
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(some)
    }

    /// Takes lemmas that end in an equation of variables, at pairs that are wanted equal, that a premise equates or a fact denies, or
    /// that are the last arguments of one function.
    pub fn asked_by_equal_terms(&mut self, goal: Goal) -> Try<bool> {
        let (mut pairs, means) = (
            antt_values::Map::default(),
            (self.epoch() << 24) | ((self.way.depth.0 & 0xffff) << 8) | (self.way.stage.0 & 0xff),
        );
        for it in self.lemmas.all.so_far() {
            let Some(&(x, y)) = it.role.backward() else {
                continue;
            };
            let wanted = self.top_of_type(x);
            if wanted.is_some_and(|it| self.join_what_precedes(it)) {
                return Ok(true);
            }
            let pairs = pairs.entry(wanted);
            for (a, b) in pairs
                .or_insert_with(|| self.may_be_equated(wanted, goal))
                .clone()
            {
                self.has_steps()?;
                if wanted.is_some() && self.top_of_type(a) != wanted {
                    continue;
                }
                let fits = |s: &Self, p, n| s.place(&it, p).is_some() || s.same(p, n);
                let mut terms = vec![None; it.args.len()];
                for (p, n) in [(x, a), (y, b)] {
                    if let Some(k) = self.place(&it, p) {
                        terms[k] = Some(n);
                    }
                }
                if !(fits(self, x, a)
                    && fits(self, y, b)
                    && self.may_be_proved(&it, &terms)
                    && self.lemmas.asked.equal.insert((it.number, a, b, means)))
                {
                    continue;
                }
                for one in self.instances_at(&it, &Key::default(), &Fit::new(terms, &[]))? {
                    let outer = std::mem::replace(&mut self.lemmas.asked.inside.0, true);
                    let found = self.with_premises_as_goals(&one);
                    self.lemmas.asked.inside.0 = outer;
                    if let Some((says, by)) = found? {
                        self.know(says, by, From::Instance)?;
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    /// A premise that is a match on a variable needs a fact that fits it; values with fields are asked for by their fields.
    fn may_be_proved(&mut self, it: &Lemma, terms: &[Option<N>]) -> bool {
        it.premises().all(|p| {
            let ty = (self.says(p) == Says::Opaque).then(|| self.type_term(p));
            let waits = |s: &Self, f| {
                matches!(s.head(f), Head::Elim(_)) && s.place(it, s.kid(f, 0)).is_some()
            };
            ty.filter(|&ty| waits(self, self.spine(ty).0))
                .is_none_or(|ty| {
                    let top = self.top(ty);
                    let all = self.in_sight_at(top).to_vec();
                    let how = (Lets::default(), 1);
                    let fits = |s: &mut Self, n| s.fits(it, (ty, n), terms.to_vec(), how);
                    (all.into_iter())
                        .any(|n| self.is_held(n) && fits(self, n).is_ok_and(|it| !it.is_empty()))
                })
        })
    }

    /// The top of its type, unless that is a hole, a match or a projection.
    fn top_of_type(&mut self, n: N) -> Option<Top> {
        let ty = self.type_of(n).some()?;
        let ty = self.read(ty, antt_values::Val::NONE);
        let head = self.head(self.spine(ty).0);
        (!matches!(head, Head::Hole(_) | Head::Elim(_) | Head::Proj(_))).then(|| self.top(ty))
    }

    /// Among calls whose last arguments have such a type and that differ before them in code alone, joins what converts.
    fn join_what_precedes(&mut self, wanted: Top) -> bool {
        let (mut under, mut some) = (antt_values::Map::<Top, Vec<N>>::default(), false);
        for n in self.calls_that_end_in(Some(wanted)) {
            if self.top_of_type(self.kid(n, 1)) != Some(wanted) {
                continue;
            }
            let f = self.kid(n, 0);
            let others = under.entry(self.top(f)).or_default();
            for &g in others.iter() {
                let mut both = self.spine(f).1.into_iter().zip(self.spine(g).1);
                let near = both.all(|(a, b)| self.same(a, b) || self.is_code(a) && self.is_code(b));
                if near && !self.same(f, g) && self.lemmas.asked.equal.insert((u32::MAX, f, g, 0)) {
                    some |= self.join_if_they_convert(f, g);
                }
            }
            self.toil(others.len() as u64);
            others.push(f);
        }
        some
    }

    /// The applications in sight; given the top of a type, those whose argument is no number and may have such a type.
    fn calls_that_end_in(&mut self, wanted: Option<Top>) -> Vec<N> {
        let new = self.lemmas.asked.filed.at()..self.equal.seen.len();
        self.lemmas.asked.filed.0 = new.end as u64;
        self.toil(new.len() as u64 / 8);
        for k in new {
            let n = self.equal.seen[k];
            if self.head(n) == Head::App && self.of_lemmas.filed.insert(n) {
                let x = self.kid(n, 1);
                let built = matches!(self.head(x), Head::Con(_) | Head::Rec(_));
                let top = if built { None } else { self.top_of_type(x) };
                if !self.is_a_number(x) {
                    self.of_lemmas.by_argument.entry(top).or_default().push(n);
                }
            }
        }
        let under = |top| self.of_lemmas.by_argument.get(&top).into_iter().flatten();
        let mut all = match wanted {
            Some(_) => Vec::from_iter(under(wanted).chain(under(None)).copied()),
            None => self.equal.seen.so_far(),
        };
        self.toil(all.len() as u64);
        all.retain(|&n| self.is_seen(n) && self.head(n) == Head::App);
        all
    }

    fn may_be_equated(&mut self, wanted: Option<Top>, goal: Goal) -> Vec<(N, N)> {
        let mut all = self.sought.wanted.all().to_vec();
        let inside = self.lemmas.asked.inside.0;
        if !inside {
            // Equations inside disjunctions/conjunctions of the goal (whose outright tries rolled back `sought.wanted`).
            let (mut todo, mut seen) = (vec![goal.is], Set::default());
            while let Some(st) = todo.pop().filter(|_| seen.len() < 32) {
                if !seen.insert(st) {
                    continue;
                }
                match self.says(st) {
                    Says::Eq(a, b) if !self.is_a_number(a) => all.push((a, b)),
                    Says::Sum | Says::Each => todo.extend(self.inner(st).into_iter().rev()),
                    _ => {}
                }
            }
        }
        all.extend(if inside {
            Vec::new()
        } else {
            self.equations_asked()
        });
        all.extend(self.denied().iter().map(|it| (it.0, it.1)));
        let mut under = antt_values::Map::<N, Vec<N>>::default();
        for n in if inside {
            Vec::new()
        } else {
            self.calls_that_end_in(wanted)
        } {
            if !self.is_a_number(self.kid(n, 1)) {
                let others = under.entry(self.root(self.kid(n, 0))).or_default();
                let b = self.kid(n, 1);
                all.extend(others.iter().map(|&a| (a, b)));
                others.push(b);
                let pairs = others.len() as u64;
                self.toil(pairs / 4);
            }
        }
        // (and the fields in which two such values differ)
        let (mut k, mut met) = (0, antt_values::Set::default());
        all.retain(|&(a, b)| !self.same(a, b) && met.insert((a, b)));
        while let Some(&(a, b)) = all.get(k) {
            let fields = self.like_fields(a, b).into_iter().flatten();
            all.extend(fields.filter(|&(a, b)| !self.same(a, b) && met.insert((a, b))));
            k += 1;
        }
        self.toil(all.len() as u64);
        all.retain(|&(a, _)| !self.is_a_number(a));
        all
    }

    /// For a non-number equation `a ≡ b` inside a sum goal, if a listed extensionality rule (`of_parts`) turns it into a single
    /// numeric equation or order premise, returns a split on that premise (and puts its terms in sight).
    pub fn turned_equation_split(&mut self, a: N, b: N) -> Try<Option<Split>> {
        if self.same(a, b) || self.is_denied(a, b) || self.is_a_number(a) {
            return Ok(None);
        }
        for it in self.lemmas.all.so_far() {
            let Some(&(x, y)) = it.role.backward() else {
                continue;
            };
            let wanted = self.top_of_type(x);
            if wanted.is_some() && self.top_of_type(a) != wanted {
                continue;
            }
            let fits = |s: &Self, p, n| s.place(&it, p).is_some() || s.same(p, n);
            if !(fits(self, x, a) && fits(self, y, b)) {
                continue;
            }
            let mut terms = vec![None; it.args.len()];
            for (p, n) in [(x, a), (y, b)] {
                if let Some(k) = self.place(&it, p) {
                    terms[k] = Some(n);
                }
            }
            if !self.may_be_proved(&it, &terms) {
                continue;
            }
            for one in self.instances_at(&it, &Key::default(), &Fit::new(terms, &[]))? {
                let mut ty = one.ty;
                let mut prem = None;
                let mut ok = true;
                for term in &one.terms {
                    let Some((dom, pi)) = self.tc.term_pi(ty) else {
                        ok = false;
                        break;
                    };
                    match *term {
                        Some(v) => ty = self.tc.m.pi_cod(pi, v),
                        None => {
                            if prem.is_some() {
                                ok = false;
                                break;
                            }
                            prem = Some(self.stated(dom));
                            ty = self.tc.m.pi_cod(pi, antt_values::Val::STAR);
                        }
                    }
                }
                let Some(p) = prem.filter(|_| ok) else {
                    continue;
                };
                self.see_statement(p);
                let split = match self.says(p) {
                    Says::Eq(u, v)
                        if self.is_a_number(u) && !self.same(u, v) && !self.is_denied(u, v) =>
                    {
                        Some(Split::Equal(u, v))
                    }
                    Says::Le(u, v) => {
                        let above = self.suc(v);
                        let told = self.follows_le(u, v)?.is_some()
                            || self.follows_le(above, u)?.is_some();
                        (!told).then_some(Split::Order(u, v))
                    }
                    _ => None,
                };
                if split.is_some() {
                    return Ok(split);
                }
            }
        }
        Ok(None)
    }

    /// What the instance ends in, if each premise is proved as a goal of its own.
    fn with_premises_as_goals(&mut self, it: &Instance) -> Try<Option<(St, P)>> {
        let (mut ty, mut args) = (it.ty, Vec::new());
        for term in &it.terms {
            let (dom, pi) = self.tc.term_pi(ty).expect("an argument");
            let p = match *term {
                Some(v) => self.val(v, dom),
                None => {
                    let premise = self.stated(dom);
                    let outer = std::mem::replace(&mut self.premises.of_an_ask.0, true);
                    let found = (self.with_tries(premise)).and_then(|it| {
                        it.map_or_else(|_| self.as_a_goal(premise), |p| Ok(Some(p)))
                    });
                    self.premises.of_an_ask.0 = outer;
                    let Some(p) = found? else {
                        return Ok(None);
                    };
                    p
                }
            };
            let named = term.is_some() || self.tc.mentions_its_variable(pi);
            let v = match named {
                true => self.as_value(p, dom),
                false => antt_values::Val::STAR,
            };
            args.push(if named { self.val(v, dom) } else { p });
            ty = self.tc.m.pi_cod(pi, v);
        }
        self.note_applied(it.lemma);
        Ok(Some((
            self.stated(ty),
            self.app(it.head, &args, Of::Type(ty)),
        )))
    }

    /// The lemmas in use, and the functions at hand that have yet to come into use.
    fn in_use_or_at_hand(&mut self) -> Try<Vec<Rc<Lemma>>> {
        let mut all = self.lemmas.all.so_far();
        for it in self.facts.functions.so_far().into_iter().rev() {
            let read = match self.ground {
                true => None,
                false => self.as_a_lemma(it)?,
            };
            all.extend(read.filter(|it| all.iter().all(|had| had.number != it.number)));
            self.toil(all.len() as u64 / 32);
        }
        Ok(all)
    }

    /// A proof from a lemma that ends in a dependent record of this type: one in use, or also a function `at_hand`.
    pub fn a_pair_from_a_lemma(&mut self, goal: St, at_hand: bool) -> Try<Option<P>> {
        let since = self.breaks();
        // (what was broken off is tried again)
        let turn = self
            .of_witnesses
            .pairs_owed
            .get(&goal)
            .copied()
            .unwrap_or(0);
        let all = match at_hand {
            true => self.in_use_or_at_hand()?,
            false => self.lemmas.all.so_far(),
        };
        for it in all {
            if self.says(it.end) != Says::Record
                || !(self.lemmas.asked.for_a_pair).insert((
                    it.number,
                    goal,
                    self.way.depth.0 | turn << 32,
                ))
            {
                continue;
            }
            let (end, at) = (self.type_term(it.end), self.type_term(goal));
            self.add(at);
            let mut ways = self.fits(
                &it,
                (end, at),
                vec![None; it.args.len()],
                (Lets::default(), WAYS),
            )?;
            if ways.is_empty() {
                ways.extend(self.as_both_compute(&it, goal));
            }
            let key = key(0, &[end]);
            for terms in ways {
                for one in self.instances_at(&it, &key, &Fit::new(terms, &[at]))? {
                    let Some((says, by)) = self.with_premises_as_goals(&one)? else {
                        if self.may_choose_on(since) {
                            continue;
                        }
                        self.of_witnesses.pairs_owed.insert(goal, turn + 1);
                        return Ok(None);
                    };
                    if self.one_type(self.ty(says), self.ty(goal)) {
                        return Ok(Some(by));
                    }
                    self.know(says, by, From::Instance)?;
                    self.follow()?;
                    if let found @ Some(_) = self.at_hand(goal) {
                        return Ok(found);
                    }
                }
            }
        }
        Ok(None)
    }

    /// The terms at which the lemma's end is the goal, once both are computed.
    fn as_both_compute(&mut self, it: &Lemma, goal: St) -> Option<Vec<Option<N>>> {
        let (cx, both, mut notes) = (self.cx, (self.ty(it.end), self.ty(goal)), Binds::default());
        let vars = Vars::new(&it.vars, &it.levels, true);
        let fits = |tc: &mut crate::Tc| {
            tc.instance(cx, vars, both, &mut notes)
                && tc.read_on(cx, vars, both, &mut notes).is_some()
        };
        (self.tc.a_look(A_LOOK, fits).or_broken(&self.broken)?
            && notes
                .terms
                .iter()
                .all(|it| self.type_in(cx, it.1).is_some()))
        .then_some(())?;
        let term = |k| {
            (notes.of(Named::Rigid(it.first + k))).map(|v| self.read(v, antt_values::Val::NONE))
        };
        Some((0..it.args.len() as u32).map(term).collect())
    }

    /// A fact or a lemma's end could give this record whole.
    pub fn may_come_whole(&mut self, goal: St, as_written: bool) -> bool {
        let _ = self.read_the_list();
        let shape = self.former_of(goal);
        let mut todo = Vec::from_iter(
            self.in_use_or_at_hand()
                .into_iter()
                .flatten()
                .map(|it| it.end),
        );
        todo.extend(self.facts.all.iter().map(|it| it.says));
        // (with each: 0 outside laws, else 1 more than the records that were opened inside them)
        let mut todo = Vec::from_iter(todo.into_iter().map(|it| (it, 0)));
        let mut seen = antt_values::Set::default();
        while let Some((it, deep)) = todo.pop() {
            self.toil(1);
            match self.says(it) {
                _ if !seen.insert(it) => {}
                Says::Implies(_, end) => todo.push((end, deep)),
                Says::ForAll => {
                    let end = kept!(self.of_lemmas.ends, it, {
                        let pi = self.former(it);
                        let dom = self.tc.m.pi_dom(pi);
                        let end = self.end_at_a_variable(pi, dom);
                        self.stated(end)
                    });
                    todo.push((end, deep.max(1)));
                }
                Says::Each | Says::Record => {
                    let tops = |s: &mut Self| {
                        [it, goal].map(|it| {
                            let ty = s.type_term(it);
                            s.top(ty)
                        })
                    };
                    let alike = |s: &mut Self| !as_written || matches!(tops(s), [a, b] if a == b);
                    if self.former_of(it) == shape && alike(self) {
                        return true;
                    } else if self.says(it) == Says::Each
                        && self.predicate(it) != Some(Predicate::OfFunctions)
                        && deep <= INSIDE_LAWS
                    {
                        let deep = deep + u32::from(deep > 0);
                        todo.extend(self.parts(it).iter().map(|&it| (it, deep)));
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// Whether a side of a sum at hand, or a type that waits for a case, names the declared record that the goal is.
    pub fn may_come_in_a_case(&mut self, goal: St) -> bool {
        let shape = self.former_of(goal);
        let mut todo = Vec::from_iter(self.facts.all.iter().map(|it| it.says));
        let (mut seen, mut met, mut texts) = <(Set<_>, Set<_>, Set<_>)>::default();
        let names = |it: Node| matches!(it, Node::Record(r, _) if (1, r.0) == shape);
        while let Some(it) = todo.pop().filter(|_| seen.len() + met.len() < LOOKED_AT) {
            match self.says(it) {
                _ if !seen.insert(it) => {}
                Says::Each | Says::Record if self.former_of(it) == shape => return true,
                Says::Record => todo.extend(self.at_holes(it)),
                Says::Opaque => {
                    let mut parts = vec![self.type_term(it)];
                    while let Some(n) = parts.pop().filter(|_| met.len() < LOOKED_AT) {
                        match self.head(n) {
                            _ if !met.insert(n) => continue,
                            Head::Record(r, _) if (1, r.0) == shape => return true,
                            Head::Code(_, t) | Head::Unknown(t)
                                if any_node(self.tc.m.terms, t, &mut texts, names) =>
                            {
                                return true;
                            }
                            _ => {}
                        }
                        parts.extend(self.kids(n));
                    }
                }
                _ => todo.extend(self.inner(it)),
            }
        }
        self.toil((seen.len() + met.len() + texts.len()) as u64);
        false
    }

    /// Takes the next function at hand at the bounds that its premises set, those with no key first.
    pub fn at_chosen_numbers(&mut self, goal: Goal) -> Try<bool> {
        let mut all = self.lemmas.all.so_far();
        all.retain(|it| !(it.listed || it.large) && it.vars.len() <= VARIABLES);
        all.sort_by_key(|it| !it.keys.is_empty());
        for it in all {
            if !self.lemmas.asked.at_numbers.insert(it.number) {
                continue;
            }
            let (mut tuples, mut some) = (vec![vec![None; it.args.len()]], false);
            let orders = self.orders_asked(&it);
            for k in it.variables().filter(|_| !orders.is_empty()) {
                let each = self.chosen_for(&it, k, &orders, goal)?;
                let with = |t: &Vec<Option<N>>| {
                    Vec::from_iter(
                        (each.iter()).map(|&n| [&t[..k], &[Some(n)], &t[k + 1..]].concat()),
                    )
                };
                tuples = tuples.iter().flat_map(with).take(TUPLES).collect();
            }
            for terms in tuples.into_iter().filter(|_| !orders.is_empty()) {
                some |= self.take(&it, &Key::default(), &Fit::new(terms, &[]), true)? == Some(true);
            }
            if some {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// A function at hand whose key reads a term of the text at a number, as `get_or l i d` does, is taken at each number at which
    /// another function reads that term, with some term for each variable after the number.
    pub fn where_it_is_read(&mut self, goal: Goal) -> Try<bool> {
        let (mut reads, mut some) = (Vec::new(), false);
        for n in self.equal.seen.so_far() {
            if self.head(n) == Head::App
                && let [f, at] = *self.kids(n)
                && let Head::Elim(_) = self.head(f)
                && self.is_a_number(at)
            {
                reads.push((self.kid(f, 0), at));
            }
        }
        self.toil(self.equal.seen.len() as u64 / 4);
        for it in self.lemmas.all.so_far().into_iter().filter(|it| !it.listed) {
            for key in it
                .keys
                .iter()
                .filter(|it| it.stage == 1 && it.calls.len() == 1)
            {
                let (f, mut args) = self.spine(key.calls[0]);
                // (a key at `from + i` is taken at 0, where the term is read at `from`)
                let sum =
                    |&x: &N| self.operation(x) == Some(K::Add) && !self.node(self.kid(x, 0)).holes;
                let from = args.first().filter(|x| sum(x)).map(|&x| self.kid(x, 0));
                if from.is_some() {
                    args[0] = self.kid(args[0], 1);
                }
                let places = Vec::from_iter(args.iter().filter_map(|&x| self.place(&it, x)));
                let fits = matches!(self.head(f), Head::Elim(_))
                    && !self.node(f).holes
                    && (2..=VARIABLES).contains(&args.len())
                    && places.len() == it.vars.len()
                    && self.place(&it, args[0]).is_some()
                    && (args.iter()).all(|&x| !self.node(x).holes || self.place(&it, x).is_some())
                    && self.is_a_number(args[0]);
                self.toil(1 + reads.len() as u64 * u64::from(fits) / 4);
                for &(on, at) in reads.iter().filter(|_| fits) {
                    if !(self.alike(on, self.kid(f, 0))
                        && from.is_none_or(|it| self.alike(it, at))
                        && self.lemmas.asked.read_at.insert((it.number, self.root(at))))
                    {
                        continue;
                    }
                    let mut terms = vec![None; it.args.len()];
                    terms[places[0]] = Some(from.map_or(at, |_| self.numeral_term(&Int::ZERO)));
                    for &k in &places[1..] {
                        let closed = it.args[k].names.is_empty();
                        terms[k] = closed
                            .then(|| self.some_term_of(it.args[k].ty, goal))
                            .flatten();
                    }
                    if places.iter().all(|&k| terms[k].is_some()) {
                        some |= self.take(&it, &Key::default(), &Fit::new(terms, &[]), true)?
                            == Some(true);
                    }
                }
            }
        }
        Ok(some)
    }

    /// A field is no key. But a function at hand that ends in a statement on a field of its one variable is taken at each term of
    /// which the goal names that field.
    pub fn at_the_goals_fields(&mut self, goal: Goal) -> Try<bool> {
        let (mut own, mut some) = (self.terms_of_the_part(goal.part).to_vec(), false);
        own.retain(|&n| matches!(self.head(n), Head::Proj(_)));
        let all = self.lemmas.all.so_far().into_iter();
        for it in all.filter(|it| !(it.listed || own.is_empty()) && it.vars.len() == 1) {
            let (k, sides) = (
                it.variables().next().expect("one"),
                self.sides_named(it.end),
            );
            let (x, mut fields) = (&it.args[k], self.over_holes(&sides));
            fields.retain(|&n| self.kids(n) == [x.hole]);
            for &n in &own {
                let of = self.kid(n, 0);
                if x.names.is_empty()
                    && fields.iter().any(|&it| self.head(it) == self.head(n))
                    && self.lemmas.asked.read_at.insert((it.number, self.root(of)))
                    && self.is_of_type(of, x.ty)
                {
                    let mut terms = vec![None; it.args.len()];
                    terms[k] = Some(of);
                    some |=
                        self.take(&it, &Key::default(), &Fit::new(terms, &[]), true)? == Some(true);
                }
            }
        }
        Ok(some)
    }

    /// Takes at some term each function at hand that tells a call whatever its last argument, such as a default, may be. That brings
    /// the call into sight. Not where the goal asks for a value.
    pub fn at_some_default(&mut self, goal: Goal) -> Try<bool> {
        if !self.call.takes_any_term(self.tc) {
            return Ok(false);
        }
        let mut some = false;
        for it in self.lemmas.all.so_far() {
            if let ([arg], false) = (&it.args[..], it.listed || it.large)
                && arg.names.is_empty()
                && self.tells_a_call(&it)
                && self.lemmas.asked.at_numbers.insert(it.number)
                && let Some(n) = self.some_term_of(arg.ty, goal)
            {
                some |= self.take(&it, &Key::default(), &Fit::new(vec![Some(n)], &[]), true)?
                    == Some(true);
            }
        }
        Ok(some)
    }

    /// It equates a term with a call whose last argument alone is a variable.
    fn tells_a_call(&mut self, it: &Lemma) -> bool {
        let Says::Eq(a, b) = self.says(it.end) else {
            return false;
        };
        let call = if self.node(a).holes { a } else { b };
        let [f, x] = [0, 1].map(|k| self.kids(call).get(k).copied().unwrap_or(call));
        self.node(a).holes != self.node(b).holes
            && (self.head(call), self.head(f)) == (Head::App, Head::App)
            && !self.node(f).holes
            && matches!(self.head(x), Head::Hole(_))
            && !self.is_a_number(x)
    }

    /// The orders among the premises and their fields of which one side names no variable.
    fn orders_asked(&mut self, it: &Lemma) -> Vec<(N, N)> {
        let (mut todo, mut all) = (Vec::from_iter(it.premises()), Vec::new());
        todo.reverse();
        let mut met = antt_values::Set::default();
        while let Some(p) = todo.pop() {
            self.toil(1);
            match self.says(p) {
                _ if !met.insert(p) => {}
                Says::Le(a, b) if self.node(a).holes != self.node(b).holes => all.push((a, b)),
                Says::Each => todo.extend(self.parts(p).iter().rev()),
                _ => {}
            }
        }
        all
    }

    fn chosen_for(&mut self, it: &Lemma, k: usize, orders: &[(N, N)], goal: Goal) -> Try<Vec<N>> {
        let (x, arg) = (it.args[k].hole, &it.args[k]);
        if !self.is_a_number(x) {
            return Ok(Vec::from_iter(
                (arg.names
                    .is_empty()
                    .then(|| self.some_term_of(arg.ty, goal)))
                .flatten(),
            ));
        }
        let mut all = Vec::from_iter(orders.iter().filter(|it| it.1 == x).map(|it| it.0));
        if all.is_empty() {
            all.push(self.numeral_term(&Int::ZERO));
        }
        for &(a, n) in orders {
            let Some(c) = self.above(a, x) else { continue };
            self.see(n);
            let most = (self.greatest(n)?.and_then(|it| it.to_i128())).filter(|&it| it <= EACH);
            for j in 0..=most.map_or(-1, |it| it - c) {
                all.push(self.numeral_term(&Int::from(j)));
            }
            all.extend(self.at_the_edge(a, x, n));
        }
        let small = |s: &Self, n| {
            (s.numeral(n)).is_none_or(|it| it.to_i128().is_some_and(|it| it <= NUMERAL))
        };
        let mut seen = antt_values::Set::default();
        all.retain(|&n| small(self, n) && seen.insert(n));
        Ok(all)
    }

    /// The greatest `x` at which `a ≤ n`, where `a` is `x` plus a numeral.
    pub(super) fn at_the_edge(&mut self, a: N, x: N, n: N) -> Option<N> {
        let by = self.above(a, x)?;
        let less = self.numeral_term(&Int::from(by));
        Some(if by == 0 {
            n
        } else {
            self.operate(K::Sub, &[n, less])
        })
    }

    /// By how much the term, written as successors and sums with numerals, exceeds `x`.
    fn above(&self, mut n: N, x: N) -> Option<i128> {
        let mut by = 0i128;
        while n != x {
            by = by.checked_add(match self.head(n) {
                Head::Suc => 1,
                _ if self.operation(n) == Some(K::Add) => {
                    self.numeral(self.kid(n, 1))?.to_i128()?
                }
                _ => return None,
            })?;
            n = self.kid(n, 0);
        }
        Some(by)
    }

    /// A constructor with no field, else the first term that has the type: the goal's first, then the text's, and parts before the whole.
    fn some_term_of(&mut self, ty: antt_values::Val, goal: Goal) -> Option<N> {
        // (no type is guessed)
        (!self.is_a_family(ty)).then_some(())?;
        let head = self.force(ty);
        if let Some(&it) = self.constants_of(head).first() {
            return Some(self.read(it, ty));
        }
        let own = Set::from_iter(self.terms_of_the_part(goal.part).iter().copied());
        let mut all = self.equal.seen.so_far();
        all.sort_unstable_by_key(|&n| (!own.contains(&n), !self.node(n).of_the_text, n));
        all.into_iter().find(|&n| self.is_of_type(n, ty))
    }

    /// Brings the types of the functions at hand into sight, if a key is code such as a function type.
    pub fn see_the_types_of_functions(&mut self) {
        let keys = self.lemmas.all.iter().flat_map(|it| &it.keys);
        if (keys.flat_map(|it| &it.calls)).any(|&n| matches!(self.head(n), Head::Code(..))) {
            for it in self.facts.functions.so_far() {
                let ty = self.type_term(it.says);
                self.see(ty);
            }
        }
    }

    /// Brings into sight the calls with no variable in the keys of functions at hand.
    pub fn see_the_fixed_calls(&mut self) {
        let at_hand = self.lemmas.all.iter().filter(|it| !it.listed);
        let mut todo = Vec::from_iter(
            at_hand
                .flat_map(|it| &it.keys)
                .flat_map(|it| it.calls.iter().copied().chain(it.known_equal)),
        );
        let mut met = antt_values::Set::default();
        while let Some(n) = todo.pop() {
            self.toil(1);
            let (call, parts) = self.as_a_call(n);
            match self.node(n).holes {
                _ if !met.insert(n) => {}
                true if self.head(n) == Head::App => todo.extend(self.kids(n)),
                true => todo.extend(parts),
                false if call => self.see(n),
                false => {}
            }
        }
    }

    /// With a key `f (suc k)` or `f (x ∷ l)`, and `f m` in the text: the split on `m`.
    pub fn a_key_asks(&mut self) -> Option<Split> {
        for it in self.lemmas.all.so_far() {
            for call in it.keys.iter().flat_map(|key| &key.calls) {
                let (top, args) = (self.top(*call), self.spine(*call).1);
                for n in self.in_sight_at(top).to_vec() {
                    let its = self.spine(n).1;
                    let built =
                        |&(&p, _): &(&N, N)| matches!(self.head(p), Head::Suc | Head::Con(_));
                    let open = Vec::from_iter(args.iter().zip(its).filter(built).map(|it| it.1));
                    let text = self.node(n).of_the_text;
                    if let Some(m) = open
                        .into_iter()
                        .find(|&m| text && self.form(m).is_none() && self.is_plain_data(m))
                    {
                        return Some(Split::Term(m));
                    }
                }
            }
        }
        None
    }

    /// Before an equation of values is taken by its fields: a short try in the cases of an argument of flat data for which a key asks.
    pub fn whole_by_a_key(&mut self, goal: Goal) -> Option<P> {
        let values = matches!(self.says(goal.is), Says::Eq(a, _) if !self.is_a_number(a));
        (values && self.tries == 0 && !(self.ground || self.met.not_whole)).then_some(())?;
        let it = self.a_key_asks()?;
        let flat = matches!(it, Split::Term(m) if !self.is_recursive(m) && self.may_be_split(m));
        let found = flat.then(|| self.a_try(WHOLE, |s| s.split(it, goal)).ok())?;
        self.met.not_whole = found.is_none();
        found
    }

    fn is_plain_data(&mut self, n: N) -> bool {
        let ty = self.type_head(n);
        matches!(self.view(ty), View::Data(d, ..) if self.tc.m.data(d).info().plain)
    }
}
