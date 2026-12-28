// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Clocks, marks, and looks at a type.

use super::Costly;
use crate::tc::Tc;
use antt_refiner::{has_one_element_at_sight, is_a_statement_at_sight, may_hold_data};
use antt_values::{Cx, Held, Map, Val};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

/// The steps for which a costly means is available in one attempt.
const PAID: u64 = 1_000_000;
/// The steps of a look at a type.
const A_LOOK: u64 = 1_000;

/// What this file keeps for a call.
#[derive(Default)]
pub(super) struct Kept {
    /// of each costly means, the count of steps at its first use
    clocks: [Option<u64>; 3],
    /// how many times a clock has refused its means
    refused: u64,
    /// what looks have shown, by question, type, the symbols that hold and [`Tc::moves_in`]
    seen: Map<(Sight, Val, Held, u32), bool>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Sight {
    Statement,
    OneElement,
    Data,
}

impl Tc<'_, '_> {
    /// Starts the clock of the means at its first use; false, with `cut_short` raised, once it has run out.
    pub fn is_still_paid(&mut self, it: Costly) -> bool {
        let now = self.steps();
        let began = *self.matcher.marks.clocks[it as usize].get_or_insert(now);
        let paid = now.saturating_sub(began) <= PAID;
        self.matcher.cut_short.update(|was| was || !paid);
        self.matcher.marks.refused += u64::from(!paid);
        paid
    }

    /// How many times a clock has refused its means. What it cut short may come out otherwise once the clocks count anew.
    pub fn clocks_refused(&self) -> u64 {
        self.matcher.marks.refused
    }

    /// Resets all three clocks.
    pub fn counts_anew(&mut self) {
        self.matcher.marks.clocks = [None; 3];
    }

    /// `cut_short`, `other_roads.wanted` and `spared_less`, in this order; and `met_a_bound`.
    pub fn marks(&self) -> ([bool; 3], bool) {
        let it = &self.matcher;
        let cells = [&it.cut_short, &it.other_roads.wanted, &it.spared_less];
        (cells.map(|it| it.get()), self.met_a_bound)
    }

    /// Sets those four.
    pub fn put_back(&mut self, (had, cut): ([bool; 3], bool)) {
        let it = &self.matcher;
        it.cut_short.set(had[0]);
        it.other_roads.wanted.set(had[1]);
        it.spared_less.set(had[2]);
        self.met_a_bound = cut;
    }

    /// Runs work that serves a message: those four are afterward as before.
    pub fn for_words<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> T {
        let had = self.marks();
        let done = catch_unwind(AssertUnwindSafe(|| work(self)));
        self.put_back(had);
        done.unwrap_or_else(|it| resume_unwind(it))
    }

    /// Runs work that serves a note, as [`Tc::for_words`] around `Tc::a_later_step`, under `asks_nothing_new`. Its steps are given back
    /// (`Tc::gives_back`) and do not count on the clocks.
    pub fn for_a_note<T>(&mut self, steps: u64, work: impl FnOnce(&mut Self) -> T) -> Option<T> {
        let (began, clocks) = (self.steps(), self.matcher.marks.clocks);
        let asked = std::mem::replace(&mut self.asks_nothing_new, true);
        let work = || self.for_words(|tc| tc.a_later_step(steps, work));
        let done = catch_unwind(AssertUnwindSafe(work));
        let took = self.steps() - began;
        self.asks_nothing_new = asked;
        self.matcher.marks.clocks = clocks.map(|it| Some(it? + took));
        let done = done.unwrap_or_else(|it| resume_unwind(it));
        self.gives_back(took);
        done
    }

    /// What a look shows of the type, or else, if it breaks off, what is taken for granted.
    fn at_sight(
        &mut self,
        what: Sight,
        (cx, ty): (Cx, Val),
        look: impl FnOnce(&mut Self) -> bool,
    ) -> bool {
        let key = (what, ty, cx.held(), self.moves_in(ty));
        if let Some(&known) = self.matcher.marks.seen.get(&key) {
            return known;
        }
        let seen = self.a_look(A_LOOK, look).unwrap_or(what == Sight::Data);
        self.m.holds_beside(size_of_val(&(key, seen)));
        self.matcher.marks.seen.insert(key, seen);
        seen
    }

    /// `antt_refiner::is_a_statement_at_sight`; false if the look breaks off.
    pub fn is_a_statement(&mut self, cx: Cx, ty: Val) -> bool {
        self.at_sight(Sight::Statement, (cx, ty), |tc| {
            is_a_statement_at_sight(tc.m, cx, ty)
        })
    }

    /// `antt_refiner::has_one_element_at_sight`; false if the look breaks off.
    pub(super) fn has_one_element(&mut self, cx: Cx, ty: Val) -> bool {
        self.at_sight(Sight::OneElement, (cx, ty), |tc| {
            has_one_element_at_sight(tc.m, cx, ty)
        })
    }

    /// Whether the call's goal may carry data: a path by `antt_refiner::may_hold_data`, any other goal if it is no statement; true if the look breaks off.
    pub fn gives_a_value(&mut self) -> bool {
        let (cx, goal) = (self.cx, self.goal);
        self.at_sight(Sight::Data, (cx, goal), |tc| match tc.ends(goal) {
            Some(_) => may_hold_data(tc.m, cx, goal),
            None => !is_a_statement_at_sight(tc.m, cx, goal),
        })
    }
}
