// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! One search: what its work costs, its tries, and the order of its means within a case. The *late* means come in stages, and
//! only where no split is left.

use super::cases::{Step, WHOLE};
use super::learn::Taught;
use super::proof::{P, Under, V};
use super::says::{Says, St};
use super::splits::{Next, Split};
use super::terms::N;
use super::told::Count;
use super::trail::{Flag, Marks, Now, Number, Stack, Undo, undone};
use super::witness::Moment;
use super::{Search, Stop, Try, terms};
use antt_values::limit::{Limit, limit, stack_address};
use antt_values::{Cx, Map, Tm};
use std::rc::Rc;

/// So many items of bookkeeping cost a step.
const ITEMS: u64 = 16;
/// The bytes of stack that a search may fill.
const STACK: usize = 256 << 20;
/// How many goals may be closed one inside the other.
const NESTED: u64 = 4_000;
/// So many looks at a term cost a step.
const LOOKS: u64 = 128;

/// The stages of the late means, after stage 0.
pub const LAST: u64 = 1;
pub const FINAL: u64 = 2;
pub const UNROLLS: u64 = 3;
const KEYS: u64 = 4;
/// The steps of the first order of splits.
const A_ROUND: u64 = 30_000;
/// The steps that each stage from `LAST` on may take in vain in one search. `grind_qf` is held only to those of `UNROLLS`.
/// The last is for the other calls of a lemma's end.
const SHARES: [u64; 5] = [1_000_000, 200_000, 40_000, 15_000, 100_000];

/// What a case has to prove.
#[derive(Clone, Copy)]
pub struct Goal {
    pub is: St,
    /// the part of the call's goal that a refusal shows; it differs from `is` once the contrary of an order is assumed
    pub part: St,
}

/// A run of the goal's binders, with their variables and its end.
pub struct Run {
    /// by its text: what was left before a binder, with the place of the first such binder
    pub rests: Map<Tm, (usize, St)>,
    pub vars: Vec<V>,
    pub end: St,
    /// how many functions were at hand by then
    pub had: usize,
}

/// How a statement stands in the case at hand.
pub enum Stand {
    Proved(P),
    /// it holds at the values, or may hold; this split would tell
    Asks(Split),
    Open,
}

/// The steps of one turn of [`Search::while_it_is_whole`], and of all that fail.
const A_WHOLE: u64 = 30_000;
const ALL_WHOLE: u64 = 90_000;

/// The steps of [`Search::by_the_last_keys`].
const LAST_KEYS: u64 = 10_000;
/// A split with more cases gives the late keys such a turn first.
const FEW_CASES: usize = 4;
/// The steps of [`Search::by_large_records`].
const LARGE: u64 = 40_000;

undone! {
    pub struct Way {
        /// the sides of the equation whose parts are being proved, and the place at which that began
        pub whole: Now<Option<(N, N, Under)>>,
        /// how many cases and binders are around
        pub depth: Number,
        /// of these, the last sides of sums whose other sides closed with no split
        pub alone: Number,
        /// how many goals are being closed, one inside the other
        nested: Number,
        /// how many parts are being proved, one inside the other
        pub inside: Number,
        /// in a try with few splits: the count of splits at which it ends; else 0
        pub last_split: Number,
        /// how many terms of recursive types were split
        pub unrolled: Number,
        /// the variables for the goal's own binders, in order
        pub bound: Stack<V>,
        /// the run of the goal's binders that was entered last
        pub run: Now<Option<Rc<Run>>>,
        /// the places and the cases around, the outermost first
        pub places: Stack<Under>,
        pub path: Stack<Step>,
        /// values have been checked before the late means
        pub checked: Flag,
        /// how many splits on terms that instances brought went ahead of an older one, and how many proofs in families were split
        pub passed: Number,
        pub inverted: Number,
        /// how often the late means have gone ahead of a split that stands too deep
        pub put_off: Number,
        /// a split around this case runs on a share of the steps (`begun_anew`)
        pub on_a_share: Flag,
        /// as parts of `WHOLE`: the cases of the round that have been closed, and this case
        pub done: Now<[u64; 2]>,
        /// the first split of the round has many cases
        pub wide: Flag,
        /// the stage of the late means
        pub stage: Number,
        /// a late stage met a count, so the means of the stage `FINAL` are off
        final_was_cut: Flag,
        /// large records stay shut
        large_wait: Flag,
        /// no term with many cases is split
        few_cases: Flag,
        /// the equation that is not taken by its parts for now
        pub kept_whole: Now<Option<St>>,
    }
}

/// What a search has used up. A failed try gives it back.
#[derive(Clone, Copy, Default)]
pub struct Used {
    pub splits: u64,
    pub cases: u64,
    pub matches: u64,
}

pub struct Mark {
    cx: Cx,
    brought: terms::Brought,
    all: Marks,
}

macro_rules! each_part {
    ($s:ident, $do:ident, $with:expr) => {
        each_part!($s, $do, $with, way cuts equal computed lines sought facts premises
            propositions witnesses numbers products lemmas instances splits)
    };
    ($s:ident, $do:ident, $with:expr, $($part:ident)*) => { $($s.$part.$do($with);)* };
}

impl<'a, 'h> Search<'_, 'a, 'h> {
    pub fn mark(&self) -> Mark {
        self.owes(6);
        let mut all = Marks::with_capacity(96);
        each_part!(self, mark, &mut all);
        Mark {
            cx: self.cx,
            brought: self.terms.brought,
            all,
        }
    }

    pub fn back(&mut self, to: &Mark) {
        let mut from = &to.all[..];
        each_part!(self, back, &mut from);
        (self.cx, self.terms.brought) = (to.cx, to.brought);
        self.changes += 1;
    }

    /// Pays for so many items of bookkeeping.
    #[inline]
    pub fn toil(&mut self, items: u64) {
        self.owes(items);
        if self.toiled.get() >= LOOKS {
            let (of_proofs, of_terms) = (&mut self.proofs.sets.owed, &mut self.terms.sets.owed);
            let owed = std::mem::take(of_proofs) + std::mem::take(of_terms);
            let all = self.toiled.get() + owed * (LOOKS / ITEMS);
            self.toiled.set(all % LOOKS);
            self.tc.spend(all / LOOKS);
            let bytes = [
                self.terms.bytes(),
                self.proofs.bytes(),
                self.statements.bytes(),
            ];
            let more = (bytes.iter().sum::<usize>() + self.equal.bytes()).saturating_sub(self.held);
            if more >= 1 << 16 {
                self.held += more;
                self.tc.m.holds_beside(more);
            }
        }
    }

    /// Notes items for which the next `toil` pays.
    pub fn owes(&self, items: u64) {
        self.toiled.update(|it| it + items * (LOOKS / ITEMS));
    }

    /// Each look at a term or at its class is counted, so that no walk over the graph is free.
    #[inline(always)]
    pub fn looks(&self) {
        self.toiled.update(|it| it + 1);
    }

    pub fn steps(&self) -> u64 {
        self.tc.steps()
    }

    /// Asked by whatever recurses: a search that fills more than `STACK` ends as nested too deep.
    #[inline]
    pub fn probe(&self) {
        self.tc.m.meter.probe();
        if self.began_at.saturating_sub(stack_address()) > STACK {
            limit(Limit::Nesting)
        }
    }

    /// The same, at the price of a step.
    pub fn descend(&mut self) {
        self.probe();
        self.tc.m.deeper();
    }

    /// The search pays for these steps on long numbers, and not the tries that are under way.
    pub fn spares_the_tries(&mut self, steps: u64) {
        let more = self.tc.allows_more(self.tc.as_measured(steps));
        (self.until, self.allowed) = (self.until + more, self.allowed + more);
    }

    /// Asked between pieces of work.
    pub fn has_steps(&self) -> Try {
        let owed = self.tc.as_measured(self.toiled.get() / LOOKS);
        match self.steps() + owed <= self.until && !self.ran_on {
            true => Ok(()),
            false => {
                self.broken.at(Count::Steps);
                Err(Stop::Count(Count::Steps))
            }
        }
    }

    /// Work at a new place, whose facts are gone afterward.
    pub fn under<T>(&mut self, work: impl FnOnce(&mut Self, Under) -> T) -> T {
        let (mark, place) = (self.mark(), self.a_place());
        self.way.places.push(place);
        let done = work(self, place);
        self.back(&mark);
        done
    }

    /// Work whose failure does not end the search, on so many steps. All that it adds to the case is gone afterward.
    pub fn a_try<T>(&mut self, steps: u64, work: impl FnOnce(&mut Self) -> Try<T>) -> Try<T> {
        let (mark, used, until) = (self.mark(), self.used, self.until);
        let (allowed, stages) = (self.allowed, self.stages);
        if self.tries == 0 {
            self.ends = until;
        }
        let steps = steps.min(until.saturating_sub(self.steps()));
        (self.until, self.tries) = (self.steps() + steps, self.tries + 1);
        let tries = self.tries;
        let work =
            |it: &mut Self| crate::tc::within(it, |it| it.tc, steps + steps / 4 + 1_000, work);
        let done = self.unless_deep(work);
        // (broken off far short of its steps, it has paid for depth; where others read the term, the search does not go round that)
        let deep = matches!(done, Some(None)) && self.steps() + steps / 2 < self.until;
        if deep && !self.how.means.shallow && !self.call.is_as_any_other(self.tc) {
            limit(Limit::Nesting)
        }
        let later = (until + self.allowed - allowed).min(until.max(self.ends));
        (self.until, self.tries, self.stages) = (later, tries - 1, stages);
        self.back(&mark);
        if done.is_none() {
            self.cut(Count::Nesting);
        }
        // (where others may tell one term from another, a computation that runs on is not passed by)
        if matches!(done, Some(None)) && !(self.may_be_put_off() || self.how.means.shallow) {
            (self.ran_on, self.met.a_break, self.met.wants.shallow) = (true, true, true);
        }
        let done = done.flatten().unwrap_or(Err(Stop::Count(Count::Steps)));
        if let Err(Stop::Count(count)) = done {
            self.broken.at(count);
        }
        if done.is_err() {
            self.used = used;
        }
        done
    }

    /// Runs equations, computation and arithmetic until none of them has anything to add.
    pub fn settle(&mut self) -> Try {
        loop {
            self.follow()?;
            if self.clash().is_some()
                || !(self.take_in_what_is_new()?
                    || self.take_in_products()
                    || self.check_the_numbers()?)
            {
                return Ok(());
            }
        }
    }

    /// Proves a goal that is taken apart no further: by what the case yields, or in the cases of a split.
    pub fn close(&mut self, goal: Goal) -> Try<P> {
        self.descend();
        self.way.nested.0 += 1;
        if self.way.nested.0 > NESTED {
            return Err(Stop::Count(Count::Nesting));
        }
        if let Says::Eq(a, b) = self.says(goal.is) {
            self.follow_until(Some((a, b)))?;
            if self.same(a, b) {
                return Ok(self.explain(a, b));
            }
        }
        self.follow()?;
        if self.clash().is_none()
            && let Taught::Proof(p) = self.taught(goal)
        {
            return Ok(p);
        }
        self.go_on(goal, None)
    }

    /// Runs the means that come before the choice of a split. A proof; else the split for which the goal asks, if any.
    pub fn short_of_a_split(&mut self, goal: Goal) -> Try<Result<P, Option<Split>>> {
        loop {
            self.has_steps()?;
            self.settle()?;
            self.note_the_whole();
            if let Some(no) = self.clash() {
                return Ok(Ok(self.absurd(no, self.ty(goal.is))));
            }
            let asked = match self.test(goal)? {
                Stand::Proved(p) => return Ok(Ok(p)),
                Stand::Asks(it) => Some(it),
                Stand::Open => None,
            };
            if self.has_paused() || self.compare_codes()? {
                continue;
            } else if let Some(p) = self.on_part_of_a_chain(goal) {
                return Ok(Ok(p));
            } else if !self.witnesses.unopened.0 && self.open_a_layer()?
                || self.witnesses.but_the_goals.0 && self.open_the_goals()?
            {
                continue;
            }
            if let Some(p) = self.open_a_truncation(goal)? {
                return Ok(Ok(p));
            }
            if self.read_the_list()? || self.conclude()? || self.invert_matches()? {
                continue;
            }
            if self.know_what_is_slow()? || self.compute_further(false)? {
                continue;
            }
            if let Some(p) = self.try_values(goal, Moment::BeforeLemmas)? {
                return Ok(Ok(p));
            }
            if self.take_lemmas(goal)? || self.equate_outright(goal)? {
                continue;
            }
            if let Some(p) = self.try_values(goal, Moment::BeforeSplits)? {
                return Ok(Ok(p));
            }
            if let Some(p) = self.by_what_it_holds(goal, false)? {
                return Ok(Ok(p));
            }
            match self.a_small_exponent()? {
                Some(Ok(())) => continue,
                Some(Err(it)) => return self.split(it, goal).map(Ok),
                None => {}
            }
            if (self.how.means.more || self.how.means.exponents) && self.write_out_factors()
                || self.read_what_is_equated()
                || self.order_factors()?
                || self.ground && self.sums_as_successors()?
            {
                continue;
            }
            return Ok(Err(asked));
        }
    }

    /// Where closed cases teach, the outermost split has a share of steps. If the splits outrun it (`gets_on`), or meet their count in
    /// one of the first two rounds, they are begun anew in another order and on three times the share. The lessons stay.
    fn begun_anew(&mut self, goal: Goal, asked: Option<Split>) -> Try<P> {
        let (mark, used) = (self.mark(), self.used);
        for round in 0.. {
            self.way.on_a_share.0 = true;
            self.of_splits.round = round;
            self.round = (self.steps(), self.steps() + A_ROUND * 3u64.pow(round), 0);
            self.way.done.set([0, WHOLE]);
            let done = self.go_on(goal, Some(asked));
            let over = self.steps() > std::mem::replace(&mut self.round.1, u64::MAX);
            let cut = matches!(done, Err(Stop::Count(Count::Splits { .. }))) && (over || round < 2);
            if !cut {
                return done;
            }
            self.back(&mark);
            self.used = used;
        }
        unreachable!()
    }

    /// `dry`: the means short of a split have nothing to add, and the goal asks for this split.
    fn go_on(&mut self, goal: Goal, mut dry: Option<Option<Split>>) -> Try<P> {
        self.tc.m.meter.probe();
        loop {
            let asked = match dry
                .take()
                .map_or_else(|| self.short_of_a_split(goal), |it| Ok(Err(it)))?
            {
                Ok(p) => return Ok(p),
                Err(asked) => asked,
            };
            // (a hypothesis at the goal's variables often ends in just what is asked, and spares the splits on its parts)
            if !self.how.means.holds_back && self.at_the_goals_variables(true)? {
                continue;
            }
            if self.the_goal_goes_on(goal)? {
                continue;
            }
            if self.tries == 0 && !self.way.on_a_share.0 && self.learns(goal) {
                return self.begun_anew(goal, asked);
            }
            match self.choose_a_split(goal, asked)? {
                Next::More => continue,
                Next::Proved(p) => return Ok(p),
                Next::Split(_, true)
                    if self.is_too_deep()
                        && self.way.put_off.0 < 8
                        && self.no_reader_can_tell(goal) =>
                {
                    self.way.put_off.0 += 1
                }
                Next::Split(Split::Term(n), true)
                    if self.way.few_cases.0 && self.has_many_cases(n) => {}
                Next::Split(it, true) => {
                    let whole = (asked == Some(it)).then(|| self.short_of_its_cases(it, goal));
                    return whole
                        .flatten()
                        .map_or_else(|| self.split_or_order(it, goal), Ok);
                }
                Next::Split(it, false) => return self.split_so(it, goal, false),
                Next::Nothing => {}
            }
            if self.tries == 0 {
                self.round.1 = u64::MAX;
            }
            match self.late(goal)? {
                Late::More => {}
                Late::Proved(p) => return Ok(p),
                Late::Nothing => return self.at_a_dead_end(goal),
            }
        }
    }

    /// A goal that waits on a term with many cases may be given whole by a late key, which each case would take anew.
    fn short_of_its_cases(&mut self, it: Split, goal: Goal) -> Option<P> {
        let many = matches!(it, Split::Term(n) if self.has_many_cases(n));
        let work = |s: &mut Self| {
            s.way.few_cases.0 = true;
            match s.late_keys(goal)? {
                true => s.close(goal),
                false => Err(Stop::Open(None)),
            }
        };
        let due = many && !(self.ground || self.how.means.holds_back);
        due.then(|| self.a_try(LAST_KEYS, work).ok())?
    }

    fn has_many_cases(&mut self, n: terms::N) -> bool {
        let ty = self.type_head(n);
        self.data_of(ty)
            .is_some_and(|it| it.0.cons.len() > FEW_CASES)
    }

    /// What is tried once a count is met must not give a term where a refusal would leave the choice to another call.
    fn no_reader_can_tell(&mut self, goal: Goal) -> bool {
        let chooses = matches!(self.says(goal.is), Says::Sum | Says::Data | Says::Record);
        let no_guess = self.tries == self.stages && !chooses;
        let (call, tc) = (self.call, &mut *self.tc);
        call.is_as_any_other(tc) && (no_guess || call.takes_any_term(tc))
    }

    /// The late means of the stages that are on, for a case with no split left.
    fn late(&mut self, goal: Goal) -> Try<Late> {
        let narrow = self.witnesses.by_name.0 || self.witnesses.unopened.0;
        let off = [
            UNROLLS,
            if self.way.final_was_cut.0 {
                FINAL
            } else {
                UNROLLS
            },
        ];
        for stage in (0..=self.way.stage.0).filter(|&it| !off.contains(&it) && (it == 0 || !narrow))
        {
            match self.late_in(stage, goal)? {
                Late::Nothing => {}
                found => return Ok(found),
            }
        }
        Ok(Late::Nothing)
    }

    fn late_in(&mut self, stage: u64, goal: Goal) -> Try<Late> {
        match stage {
            0 => self.plain_means(goal),
            LAST => self.last_means(goal),
            FINAL => self.final_means(goal),
            UNROLLS => {
                let asked = self.a_premise_asks();
                Ok((self.may_unroll(goal)
                    || !self.ground && (self.conclude()? || self.a_premise_asks() != asked))
                    .into())
            }
            _ => self.more_keys(goal),
        }
    }

    fn plain_means(&mut self, goal: Goal) -> Try<Late> {
        if let Some(no) = self.fails_by_now(goal) {
            return Err(no);
        } else if let Some(p) = (self.a_look_inside(goal)).or_else(|| self.inverted_at_once(goal)) {
            return Ok(Late::Proved(p));
        }
        if self.is_read_again() {
            return Ok(Late::Nothing);
        } else if self.witnesses.by_name.0 {
            let more = self.late_keys(goal)? || self.conclude_so(true)?;
            return Ok((more || self.keys_up_to(6, goal)?).into());
        }
        if self.compute_further(true)?
            || self.asked_by_an_order(goal)?
            || self.late_keys(goal)?
            || self.forced_numbers()?
            || self.see_the_types_of_sums(goal)
            || self.call_equal_functions()
        {
            return Ok(Late::More);
        } else if let Some(p) = self.whole_by_a_key(goal) {
            return Ok(Late::Proved(p));
        }
        if self.fields_of_calls()?
            || self.at_the_goals_variables(false)?
            || self.two_arguments()?
            || self.asked_by_denials()?
            || self.asked_by_equal_terms(goal)?
            || self.pointwise()?
            || self.join_proofs()?
            || self.join_across(goal)?
            || self.tries_put_off(false)
            || self.ends_out_of_sight()?
        {
            return Ok(Late::More);
        }
        if let Some(p) = self.while_it_is_whole(goal) {
            return Ok(Late::Proved(p));
        } else if let Some(p) = self.try_values(goal, Moment::AtADeadEnd)? {
            return Ok(Late::Proved(p));
        }
        if self.witnesses.unopened.0 || self.way.large_wait.0 {
            return Ok(Late::Nothing);
        } else if let Some(p) = self.by_the_last_keys(goal) {
            return Ok(Late::Proved(p));
        }
        if self.open_large_records()? || self.far_laws(goal)? || self.more_instances(goal)? {
            return Ok(Late::More);
        } else if let Some(it) = self.an_order_that_was_lacked()? {
            return self.split(it, goal).map(Late::Proved);
        }
        Ok((self.by_what_it_holds(goal, true)?).map_or(Late::Nothing, Late::Proved))
    }

    /// Where the cases have failed, a large record may tell the goal whole. Not one whose type is open, since another round of cases
    /// may give a proof that names nothing open.
    pub fn by_large_records(&mut self, goal: Goal) -> Option<P> {
        let work = |s: &mut Self| {
            s.far_laws_anew();
            s.open_large_records().and_then(|_| s.close(goal))
        };
        let due = self.has_large_records() && !self.a_large_record_is_open();
        due.then(|| self.a_try(LARGE, work).ok())?
    }

    /// Beside fields of which nothing is known, the parts of an equation of values seldom follow unless the whole does, so the late
    /// means get a turn at the whole first.
    fn while_it_is_whole(&mut self, goal: Goal) -> Option<P> {
        let values = matches!(self.says(goal.is), Says::Eq(a, _) if !self.is_a_number(a));
        let first = self.tries == self.stages
            && self.way.stage.0 == 0
            && self.way.kept_whole.get().is_none();
        let left = ALL_WHOLE.saturating_sub(self.lost_whole).min(A_WHOLE);
        let off = self.ground || self.how.means.holds_back || self.witnesses.unopened.0;
        (values && first && left > 0 && !off && self.has_met_idle_fields()).then_some(())?;
        let (spent, began) = (self.spent_late, self.steps());
        let found = self.a_stage(left, |s| {
            s.way.kept_whole.set(Some(goal.is));
            s.close(goal)
        });
        if found.is_err() {
            (self.spent_late, self.lost_whole) = (spent, self.lost_whole + self.steps() - began);
        }
        found.ok()
    }

    /// The laws of large records use up instances, so the last keys of what is in use get a short turn before them.
    fn by_the_last_keys(&mut self, goal: Goal) -> Option<P> {
        let due = self.has_large_records() && !(self.ground || self.how.means.holds_back);
        let work = |s: &mut Self| {
            s.way.large_wait.0 = true;
            s.see_the_types_of_functions();
            let more = |some, stage| Ok(s.keys_up_to(stage, goal)? || some);
            match (3..=6).try_fold(false, more)? {
                true => s.close(goal),
                false => Err(Stop::Open(None)),
            }
        };
        due.then(|| self.a_try(LAST_KEYS, work).ok())?
    }

    fn last_means(&mut self, goal: Goal) -> Try<Late> {
        if !self.ground && (self.where_it_is_read(goal)? || self.at_the_goals_fields(goal)?) {
            return Ok(Late::More);
        }
        self.see_the_types_of_functions();
        if self.keys_up_to(3, goal)?
            || self.late_products()?
            || self.write_out_factors()
            || self.sums_as_successors()?
            || self.tries_put_off(true)
            || self.an_idle_split()
        {
            return Ok(Late::More);
        }
        if let Some(it) = self.order_quotients()? {
            return self.more_or_cases(it, goal);
        }
        Ok((self.by_the_order_of_factors(goal)).map_or(Late::Nothing, Late::Proved))
    }

    fn final_means(&mut self, goal: Goal) -> Try<Late> {
        self.see_the_fixed_calls();
        if self.at_some_default(goal)?
            || self.keys_up_to(4, goal)?
            || self.keys_up_to(5, goal)?
            || self.at_chosen_numbers(goal)?
            || self.how.means.exponents && self.monotone_powers()?
        {
            return Ok(Late::More);
        }
        if let found @ (Late::More | Late::Proved(_)) = self.late_values(goal, Moment::AtBounds)? {
            return Ok(found);
        }
        if let Some(it) = self.above_zero()? {
            return self.more_or_cases(it, goal);
        }
        if let Some(it) = self.a_proof_to_invert() {
            return self.split(it, goal).map(Late::Proved);
        }
        self.read_far_down().map(Late::from)
    }

    fn more_or_cases(&mut self, it: Result<(), Split>, goal: Goal) -> Try<Late> {
        it.map_or_else(
            |it| self.split(it, goal).map(Late::Proved),
            |()| Ok(Late::More),
        )
    }

    /// Values of this moment, for the goal's fields, a side of its sum, and premises.
    fn late_values(&mut self, goal: Goal, at: Moment) -> Try<Late> {
        if let Some(p) = self.try_values(goal, at)? {
            return Ok(Late::Proved(p));
        } else if let Stand::Proved(p) = self.test(goal)? {
            return Ok(Late::Proved(p));
        }
        self.conclude().map(Late::from)
    }

    fn more_keys(&mut self, goal: Goal) -> Try<Late> {
        if self.keys_up_to(6, goal)? {
            return Ok(Late::More);
        }
        if let found @ (Late::More | Late::Proved(_)) = self.late_values(goal, Moment::Solved)? {
            return Ok(found);
        }
        if self.at_successors()? {
            return Ok(Late::More);
        } else if let Some(it) = self.a_key_asks() {
            return self.split(it, goal).map(Late::Proved);
        }
        Ok(Late::Nothing)
    }

    /// The means of this stage have nothing to add: those of the next are tried on their share. If they fail, the refusal of the
    /// first stage stands.
    fn at_a_dead_end(&mut self, goal: Goal) -> Try<P> {
        self.probe();
        let stage = self.way.stage.0;
        let held = stage >= LAST && self.how.means.holds_back;
        self.met.wants.more |= held;
        let narrow = self.witnesses.by_name.0 || self.witnesses.unopened.0;
        let due = (self.tries == self.stages || self.ground)
            && !(held || narrow || self.met.a_break || self.is_read_again());
        let due = due && !self.instances.others.0;
        if let Some(p) = (due && stage == LAST)
            .then(|| self.by_the_other_calls(goal))
            .flatten()
        {
            return Ok(p);
        }
        let next: &[u64] = [
            &[LAST][..],
            &[FINAL, UNROLLS, KEYS],
            &[UNROLLS, KEYS],
            &[],
            &[],
        ][stage as usize];
        let mut cut = false;
        for &next in next.iter().filter(|_| due) {
            // (a stage that ran to its end has gone on to the next ones)
            if stage == LAST && next > FINAL && !cut {
                break;
            }
            let (began, at) = (self.steps(), next as usize - 1);
            let left = SHARES[at].saturating_sub(self.spent_late[at]);
            let free = self.ground && next != UNROLLS;
            let taken = self.of_instances.by_a_value.len();
            let done = self.a_stage(if free { u64::MAX / 2 } else { left }, |s| {
                s.way.stage.0 = next;
                s.way.final_was_cut.0 = cut;
                // (a recursion that comes round may be split from here on)
                if next == LAST && !s.awaited().is_empty() {
                    return s.close(goal);
                }
                match s.late_in(next, goal)? {
                    Late::More => s.close(goal),
                    Late::Proved(p) => Ok(p),
                    Late::Nothing => s.at_a_dead_end(goal),
                }
            });
            let took = self.steps().saturating_sub(began);
            // (what has served one case is not taken from the cases beside it)
            self.spent_late[at] += if done.is_ok() { 0 } else { took };
            let kept = &mut self.of_instances;
            let from = taken.min(kept.by_a_value.len());
            (kept.served).extend(kept.by_a_value.drain(from..).filter(|_| done.is_ok()));
            if next >= UNROLLS && done.is_err() && !self.ground {
                self.tc.gives_back(took);
            }
            if done.is_ok() || free && matches!(done, Err(Stop::Count(_))) {
                return done;
            }
            cut |= matches!(done, Err(Stop::Count(_)));
        }
        if stage > 0 {
            return Err(Stop::Open(None));
        }
        let first = self.left_open(goal);
        self.with_more_means(goal, first)
    }

    /// Before the final means, and apart from them, since each uses up the instances that the other needs.
    fn by_the_other_calls(&mut self, goal: Goal) -> Option<P> {
        let (began, at) = (self.steps(), SHARES.len() - 1);
        let left = SHARES[at].saturating_sub(self.spent_late[at]);
        let left = left.min(self.until.saturating_sub(began) / 2);
        let work = |s: &mut Self| match s.other_calls(goal)? {
            true => s.close(goal),
            false => Err(Stop::Open(None)),
        };
        let done = (!self.ground).then(|| self.a_stage(left, work).ok())?;
        if done.is_none() {
            let took = self.steps().saturating_sub(began);
            self.spent_late[at] += took;
            self.tc.gives_back(took);
        }
        done
    }

    /// A try in which the later stages are still due.
    pub fn a_stage<T>(&mut self, steps: u64, work: impl FnOnce(&mut Self) -> Try<T>) -> Try<T> {
        let outer = std::mem::replace(&mut self.stages, self.tries + 1);
        let done = self.a_try(steps, work);
        self.stages = outer;
        done
    }
}

enum Late {
    More,
    Proved(P),
    Nothing,
}

impl From<bool> for Late {
    fn from(more: bool) -> Late {
        if more { Late::More } else { Late::Nothing }
    }
}
