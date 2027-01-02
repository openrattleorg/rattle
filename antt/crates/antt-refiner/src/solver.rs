// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Blanks and unification for a tactic's task, which has a machine of its own and no text.

use crate::unify::{self, Compared};
use crate::wait::{Late, On, Role, Site};
use crate::{Cx, El};
use antt_tree::call::{Answer, Around, Tactic, Tactics, Task};
use antt_tree::finding::{BlankOrigin, LevelOrigin};
use antt_tree::looks::Looks;
use antt_tree::made::{Ask, Mode};
use antt_tree::syntax::CallId;
use antt_tree::{Item, Place, Tree};
use antt_values::{self as values, BlankId, Level, Machine, Tm, Val};
use std::mem::swap;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

pub(crate) struct NoCalls;

impl Tactics for NoCalls {
    fn tactic(&self, _: Item) -> Option<&Tactic> {
        None
    }
    fn run(&self, _: &Tree, _: CallId, _: &Task, _: &mut dyn Around) -> Answer {
        unreachable!("there is no text")
    }
}

#[derive(Default)]
struct Kept {
    w: crate::wait::Waiting,
    told: crate::told::Told,
    levels: crate::levels::State,
    unifier: unify::State,
}

#[derive(Default)]
pub struct Solver {
    kept: Kept,
    /// what a comparison has waited for that may not be solved here: a blank, or a level's number
    pub waited_for: Vec<Result<BlankId, u32>>,
}

impl Solver {
    fn with<T>(
        &mut self,
        m: &mut Machine,
        looks: &dyn Looks,
        k: values::Cx,
        work: impl FnOnce(&mut El, Cx) -> T,
    ) -> T {
        let (tree, kept) = (Tree::default(), &mut self.kept);
        let mode = Mode {
            ask: Ask::Whole,
            allow_holes: false,
            signature_recovery: false,
            hovers: false,
            asked: Default::default(),
            advice: true,
            probe: None,
            steps: u64::MAX,
            bytes: 0,
            floor: 0,
        };
        let mut el = El::new(m, &tree, looks, &NoCalls, &mode, Default::default());
        let mut trade = |el: &mut El| {
            swap(&mut el.w, &mut kept.w);
            swap(&mut el.told, &mut kept.told);
            swap(&mut el.levels, &mut kept.levels);
            swap(&mut el.unifier, &mut kept.unifier);
        };
        trade(&mut el);
        let cx = el.with_values(Cx::EMPTY, k);
        let frozen = el.m.freeze();
        el.m.thaw(frozen);
        let done = catch_unwind(AssertUnwindSafe(|| work(&mut el, cx)));
        if done.is_err() {
            el.m.thaw(frozen);
            el.w.break_off();
        }
        trade(&mut el);
        done.unwrap_or_else(|stopped| resume_unwind(stopped))
    }

    /// `solvable`: else it is a hole, or stands for what others decide.
    pub fn blank(
        &mut self,
        m: &mut Machine,
        looks: &dyn Looks,
        (k, ty): (values::Cx, Val),
        at: Place,
        solvable: bool,
    ) -> (BlankId, Tm, Val) {
        let role = if solvable { Role::Free } else { Role::Hole };
        let (b, out) = self.with(m, looks, k, |el, cx| {
            el.blank(cx, ty, at, BlankOrigin::Written, role)
        });
        (b, out.tm, out.val)
    }

    pub fn level(&mut self, m: &mut Machine, looks: &dyn Looks, at: Place) -> Level {
        let k = values::Cx::empty(values::Lenv::NONE);
        self.with(m, looks, k, |el, _| {
            el.level_blank(at, LevelOrigin::Written)
        })
    }

    /// Whether the comparison has held, with no part left that waits.
    #[must_use]
    pub fn unify(
        &mut self,
        m: &mut Machine,
        looks: &dyn Looks,
        k: values::Cx,
        ty: Option<Val>,
        [a, b]: [Val; 2],
    ) -> bool {
        let (held, frozen) = self.with(m, looks, k, |el, cx| {
            let (at, late, mark) = (Place::default(), Late::Types, el.mark());
            let found = match el.compare(Site::new(cx, at, late), ty, a, b, false) {
                Ok(Compared::Waits) => el.hold_with_all_means(mark).ok(),
                found => matches!(found, Ok(Compared::Held)).then_some(true),
            };
            let frozen = |on| match on {
                On::Blank(b) => el.m.is_frozen(b).then_some(Ok(b)),
                On::Level(p) => el.m.level_is_frozen(p).then_some(Err(p)),
            };
            let left = el.still_waiting(mark);
            let whole = found == Some(true) && left.is_empty();
            let left = left.into_iter().filter(|_| found.is_some());
            (whole, left.flat_map(|it| it.3).find_map(frozen))
        });
        self.waited_for.extend(frozen);
        held
    }

    pub fn give_units(&mut self, m: &mut Machine, looks: &dyn Looks) {
        let k = values::Cx::empty(values::Lenv::NONE);
        _ = self.with(m, looks, k, |el, _| unify::give_units(el, 0));
    }
}
