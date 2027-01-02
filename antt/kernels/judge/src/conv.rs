// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Conversion. It is typed, but a type is made only where η asks for it or a variable is bound.
//!
//! Two calls of one definition are first compared by their arguments (an attempt, whose no is never the answer); else
//! the later definition is unfolded. The last premise of a rule is taken up in a loop, and what may still decide
//! after a no waits on a stack of goals.

use crate::cube::{FIELDS, INDICES, SORTS};
use crate::globals::{DataId, DefId};
use crate::limit::Grown;
use crate::limit::{Limit, filled, limit};
use crate::machine::{FEW, Machine};
use crate::reads::{Read, Reads};
use crate::term::{Node, Tm};
use crate::value::*;
use std::cmp::Ordering;

/// Attempts on a path beneath one that failed.
const TRIES: u8 = 64;
/// Inside an attempt, two calls whose arguments are refused within so many judgments are unfolded where they stand.
const AT_ONCE: u64 = 64;
/// From so many goals on, not every unfolded pair is remembered.
const MANY: usize = 1 << 12;
/// The room for goals, and for types to make.
const MOST: usize = 1 << 26;
/// How many binders in a row are gone under at once.
const RUN: usize = 32;
/// The work from which a yes, and an attempt's no, is remembered.
const WORTH: [u64; 2] = [8, 8];
/// The work from which the sides of a yes are found again until the task ends.
const DEAR: u64 = 1 << 11;

/// A table keyed by two words. It forgets all when it is full.
pub struct Pairs {
    rows: Grown<[Val; 3]>,
    taken: usize,
    by: [u64; 2],
}

impl Default for Pairs {
    fn default() -> Pairs {
        let rows = Grown(vec![[Val::NONE; 3]; Self::FIRST]);
        let by = crate::hash::drawn();
        Pairs { rows, taken: 0, by }
    }
}

impl Pairs {
    const FIRST: usize = 1 << 8;
    const MOST: usize = 1 << 22;

    fn clear(&mut self, rows: usize) {
        self.rows.clear();
        self.rows.resize(rows, [Val::NONE; 3]);
        self.taken = 0;
    }

    #[inline]
    fn row(&self, a: Val, b: Val) -> usize {
        let h = (a.0.wrapping_mul(self.by[0])).wrapping_add(b.0.wrapping_mul(self.by[1]));
        let mut at = (crate::hash::spread(h) >> (64 - self.rows.len().ilog2())) as usize;
        while self.rows[at][0] != Val::NONE && self.rows[at][..2] != [a, b] {
            at = (at + 1) & (self.rows.len() - 1);
        }
        at
    }

    #[inline]
    pub fn get(&self, a: Val, b: Val) -> Option<Val> {
        if self.taken == 0 || cfg!(antt_plain_way) {
            return None;
        }
        let row = self.rows[self.row(a, b)];
        (row[0] != Val::NONE).then_some(row[2])
    }

    pub fn put(&mut self, a: Val, b: Val, v: Val) {
        kept(a.flags() | b.flags(), v);
        if 2 * self.taken >= self.rows.len() {
            let old = std::mem::take(&mut self.rows);
            self.clear(Self::MOST.min(2 * old.len()));
            let kept = old
                .iter()
                .filter(|r| r[0] != Val::NONE && old.len() < Self::MOST);
            kept.for_each(|r| self.write(r[0], r[1], r[2]));
        }
        self.write(a, b, v);
    }

    fn write(&mut self, a: Val, b: Val, v: Val) {
        let at = self.row(a, b);
        self.taken += usize::from(self.rows[at][0] == Val::NONE);
        self.rows[at] = [a, b, v];
    }
}

/// A set of pairs of objects, keyed by their two offsets in the heap.
struct Places {
    rows: Grown<u64>,
    taken: usize,
    by: u64,
}

impl Default for Places {
    fn default() -> Places {
        let (rows, [by]) = (Grown(vec![0; Pairs::FIRST]), crate::hash::drawn());
        Places { rows, taken: 0, by }
    }
}

impl Places {
    #[inline]
    fn row(&self, key: u64) -> usize {
        let h = crate::hash::spread(key.wrapping_mul(self.by));
        let mut at = (h >> (64 - self.rows.len().ilog2())) as usize;
        while self.rows[at] != 0 && self.rows[at] != key {
            at = (at + 1) & (self.rows.len() - 1);
        }
        at
    }

    fn put(&mut self, key: u64) {
        if 2 * self.taken >= self.rows.len() {
            let wider = Grown(filled(Pairs::MOST.min(2 * self.rows.len()), 0));
            let old = std::mem::replace(&mut self.rows, wider);
            self.taken = 0;
            let kept = old.iter().filter(|&&it| it != 0 && old.len() < Pairs::MOST);
            kept.for_each(|&it| self.write(it));
        }
        self.write(key);
    }

    fn write(&mut self, key: u64) {
        let at = self.row(key);
        self.taken += usize::from(self.rows[at] == 0);
        self.rows[at] = key;
    }
}

/// Where the type of a judgment is to be had.
#[derive(Clone, Copy)]
enum How<'h> {
    Given(Val),
    /// the domain at argument k of an application or a constant
    Arg(Val, u32),
    /// entry k of a telescope of the type, at these entries
    Entry(Ty, Tele, u32, Run<'h>),
    /// what is left of the function type after these arguments
    Cod(Ty, Run<'h>),
}

/// Which telescope, and of a constructor's fields its declaration.
type Tele = (u32, Option<DataId>);

/// A place in `State::types_to_make`.
#[derive(Clone, Copy, PartialEq)]
struct Ty(u32);

/// The two sides are types.
const SORT: Ty = Ty(u32::MAX);

#[derive(Clone, Copy)]
struct Cx {
    /// no variable in hand has this level or a greater one
    depth: u32,
    /// the flags of the dimension and cofibration variables in hand
    used: u32,
    tries: u8,
    /// the same for two recursions on constructors
    calls: u8,
    /// inside an attempt; one in which two calls that are refused are unfolded where they stand, while tries are left
    flex: bool,
    exact: bool,
    /// inside `functions`, which the comparison can do without
    apart: bool,
}

#[derive(Clone, Copy)]
struct Judgment {
    cx: Cx,
    ty: Ty,
    a: Val,
    b: Val,
    /// the type has been looked at, and η does not act yet
    looked: bool,
    /// how often the sides have been unfolded side by side, and from when on their head forms are tried again
    layers: u32,
    wait: u32,
    /// `as_functions` has not decided these sides
    asked: bool,
    /// an attempt on these sides is not made again
    resumed: bool,
    /// how often it has been made again for arguments that both roads need
    rounds: u8,
}

fn judge(cx: Cx, ty: Ty, a: Val, b: Val) -> Step {
    let (looked, layers, wait, asked, resumed, rounds) = (false, 0, 0, false, false, 0);
    Next(Judgment {
        cx,
        ty,
        a,
        b,
        looked,
        layers,
        wait,
        asked,
        resumed,
        rounds,
    })
}

enum Step {
    Done(bool),
    Next(Judgment),
}
use Step::*;

#[derive(Clone, Copy, PartialEq)]
enum Then {
    Nothing,
    /// the sides are stuck, and η may still make them equal
    Eta,
    Unfold,
    /// the same after the arguments of two fields that are equal as functions
    Layer,
}

/// A judgment that holds if the one in hand does, and what to do if that one fails.
struct Goal {
    it: Judgment,
    then: Then,
    work: u64,
    judged: u64,
}

/// How many formers a look for a type's one element goes through.
const FORMERS: u32 = 256;
const UNTYPED: Val = Val(1);
/// The work that a look at a type may take where it may turn out not to be needed.
const GLANCE: u64 = 1 << 12;
/// The work after which an attempt is given up. The unfoldings then get twice as much; if they do not answer, the
/// attempt is taken up again, under the cap.
const ATTEMPT: u64 = 1 << 18;
const CAP: u64 = 1 << 30;
/// After so many attempts that failed, or layers unfolded side by side, head forms are tried: soon if the sides are
/// closed, later if not, since these may meet above what the head forms would open.
const SIDE_BY_SIDE: [[u8; 2]; 2] = [[2, 4], [16, 16]];
/// The work that a first trial of head forms may take.
const TRIAL: u64 = 1 << 14;

#[derive(Default)]
pub struct State<'h> {
    /// the attempt of the goal on top has been given up
    gave_up: bool,
    /// in this attempt a pair was refused that was not unfolded
    soft: bool,
    /// the work before which that is not looked at again, after it was in vain
    rest: u64,
    /// this run has taken one up again; in this run `dear` dies with its goal; in this run none is
    resumed: bool,
    dies: bool,
    for_good: bool,
    /// the arguments at which it stood, and the same if the unfoldings have come to them too, and when
    stood: [Val; 2],
    joined: ([Val; 2], u64),
    /// the arguments on which the attempt may then work without end, and their goal while it does
    needed: ([Val; 2], Option<usize>),
    /// the work of looks through a whole type for one element that were in vain
    sought: u64,
    /// the same of fields compared as functions, and of the attempts on their arguments
    compared: u64,
    /// a glance may take so many times twice as much; if one was cut short, the work at which it is made again
    glances: u32,
    unseen: Option<u64>,
    /// the pair at which the last one was given up, which other attempts refuse
    dear: [Val; 2],
    /// this run has had one
    marked: bool,
    /// the pairs at which half an allowance went in vain, and the work of the other roads since
    found: Pairs,
    /// the work of moves that were cut in attempts, and of fields compared in vain; how much of it came before the last attempt
    wasted: [u64; 2],
    /// after a trial that was cut short: the work before which none begins, and the least that the next may take
    trials: (u64, u64),
    /// the outermost attempt's goal, and the work at which it is given up
    attempt: (usize, u64),
    /// the types of neutrals that wait
    pub types: Pairs,
    /// what `greatest_atom` found, and under ⊤ what `least_atom` found
    pub atoms: Pairs,
    /// what `ground` found
    pub grounds: Pairs,
    /// `ground` computes what it meets; the work from which it may again, and how much it may take
    pub grounding: bool,
    pub trees: (u64, u64),
    /// what `clauses` found, and under `*` how far `holds_under` reads a long face
    pub clauses: Pairs,
    /// how many more formers `equivalent` may look at in this task, to find the same operands on both sides
    pub cof_factor_probe_left: u32,
    /// of record types, whether they were seen to have one element; types that were not cheap
    units: Pairs,
    /// fields of calls that were met applied: the application's place, or ⊥ once they have been tried as functions
    met: Pairs,
    /// what `under_frames` found under many
    piles: Pairs,
    /// what `descend` came to
    landed: Pairs,
    /// equal values; 1 if the comparison read the type, and then `typed` has the second with that type; two objects that
    /// are equal without the type are in `equal` instead
    yes: Pairs,
    equal: Places,
    typed: Pairs,
    /// values that were found different; 1 if an attempt found that
    no: Pairs,
    /// stuck values that congruence does not make equal; 1 if an attempt found that
    apart: Pairs,
    types_to_make: Grown<(How<'h>, Val)>,
    goals: Grown<Goal>,
    /// the goals below this place are not at a type that is seen to have one element
    looked: usize,
    /// the goal at this place holds, or its attempt is given up, whatever is under way above it
    cut: Option<(usize, bool)>,
    judged: u64,
    /// when the sides of a yes were last kept, and what it had cost
    kept: (u64, u64),
}

impl State<'_> {
    pub fn reset(&mut self) {
        for table in [
            &mut self.types,
            &mut self.atoms,
            &mut self.grounds,
            &mut self.clauses,
            &mut self.landed,
            &mut self.piles,
            &mut self.met,
            &mut self.units,
            &mut self.yes,
            &mut self.typed,
            &mut self.no,
            &mut self.apart,
            &mut self.found,
        ] {
            if table.taken > 0 {
                table.clear(Pairs::FIRST);
                table.rows.shrink_to(FEW);
            }
        }
        if self.equal.taken > 0 {
            self.equal.rows.truncate(Pairs::FIRST);
            self.equal.rows.shrink_to(FEW);
            self.equal.rows.fill(0);
            self.equal.taken = 0;
        }
        (self.grounding, self.trees) = (false, (0, 0));
        self.cof_factor_probe_left = 4096;
        self.types_to_make.clear();
        self.types_to_make.shrink_to(FEW);
        self.goals.clear();
        self.goals.shrink_to(FEW);
        (self.looked, self.cut, self.trials) = (0, None, (0, 0));
        (self.glances, self.unseen, self.rest) = (0, None, 0);
        (self.gave_up, self.resumed, self.dear) = (false, false, [Val::NONE; 2]);
        (self.stood, self.sought, self.wasted) = (self.dear, 0, [0; 2]);
        (self.needed, self.joined) = ((self.dear, None), (self.dear, 0));
        (self.marked, self.compared, self.kept) = (false, 0, (0, 0));
    }

    /// The goal that would have come back to that pair is answered. What attempts found may rest on its refusal.
    fn done_with_dear(&mut self) {
        if self.dies && std::mem::take(&mut self.dear) != [Val::NONE; 2] {
            self.no.clear(Pairs::FIRST);
            self.apart.clear(Pairs::FIRST);
        }
    }
}

#[inline(always)]
fn same(a: Val, b: Val) -> bool {
    a == b && (!cfg!(antt_plain_way) || a.tag() < Tag::Con)
}

/// 0, which is no key, unless both offsets have 32 bits.
fn places(a: Val, b: Val) -> u64 {
    let [a, b] = [a, b].map(|it| it.offset() as u64);
    if (a | b) >> 32 == 0 { a << 32 | b } else { 0 }
}

fn is_frame(kind: Kind) -> bool {
    kind.tag() == Tag::Flex
}

impl<'h> Machine<'h> {
    /// `a ≡ b : ty`, where every variable in hand has a level below `depth`.
    pub fn conv(&mut self, depth: usize, ty: Val, a: Val, b: Val) -> bool {
        let equal = same(a, b) || self.eq_at(Self::outermost(depth, [ty, a, b]), ty, a, b);
        self.meter.lift();
        self.conv.trials = (0, 0);
        self.conv.done_with_dear();
        (self.conv.glances, self.conv.unseen) = (0, None);
        equal
    }

    /// As types, pretypes or binder sorts.
    pub fn conv_ty(&mut self, depth: usize, a: Val, b: Val) -> bool {
        let equal = self.eq(Self::outermost(depth, [a, a, b]), SORT, a, b);
        self.meter.lift();
        self.conv.trials = (0, 0);
        self.conv.done_with_dear();
        (self.conv.glances, self.conv.unseen) = (0, None);
        equal
    }

    /// `env` is on top of the stack; the caller puts `sp` back.
    pub fn conv_tele(
        &mut self,
        depth: usize,
        mut env: Env,
        tele: &[Tm],
        a: Run<'h>,
        b: Run<'h>,
    ) -> bool {
        self.meter.words(tele.len());
        tele.iter()
            .zip(a.iter().zip(b.iter()))
            .all(|(&ty, (x, y))| {
                let ok = same(x, y) || {
                    let ty = self.later(env, ty);
                    self.conv(depth, ty, x, y)
                };
                env = self.bind(env, x);
                ok
            })
    }

    fn outermost(depth: usize, all: [Val; 3]) -> Cx {
        let used = all.iter().fold(0, |used, v| used | v.flags()) as u32;
        Cx {
            depth: depth as u32,
            used,
            tries: TRIES,
            calls: TRIES,
            flex: false,
            exact: false,
            apart: false,
        }
    }

    fn will_make(&mut self, how: How<'h>) -> Ty {
        self.conv.types_to_make.push((how, Val::NONE));
        Ty(self.conv.types_to_make.len() as u32 - 1)
    }

    /// The head form of the type.
    fn made(&mut self, ty: Ty) -> Val {
        let (how, known) = self.conv.types_to_make[ty.0 as usize];
        if known != Val::NONE {
            return known;
        }
        let v = self.folded(how);
        let v = self.force(v);
        self.conv.types_to_make[ty.0 as usize].1 = v;
        v
    }

    /// The same if it is cheap; else a type that waits.
    fn glance(&mut self, ty: Ty) -> Val {
        let (how, known) = self.conv.types_to_make[ty.0 as usize];
        if known != Val::NONE {
            return known;
        }
        let v = self.folded(how);
        let v = self.cheaply(v);
        if !v.waits() {
            self.conv.types_to_make[ty.0 as usize].1 = v;
        }
        v
    }

    /// The head form of a type, if it is cheap beside the work on the sides.
    fn cheaply(&mut self, ty: Val) -> Val {
        if !ty.waits() {
            return ty;
        }
        let work = GLANCE << self.conv.glances;
        let dear =
            self.cell(ty) == Val::NONE && self.conv.units.get(ty, ty) == Some(Val::nat(work));
        let form = (!dear).then(|| self.trial(work, |m| m.force(ty))).flatten();
        form.unwrap_or_else(|| {
            self.conv.units.put(ty, ty, Val::nat(work));
            let again = self.meter.spent().saturating_add(4 * work);
            let from = self.conv.unseen.filter(|_| dear);
            self.conv.unseen = from.or((self.conv.glances < 40).then_some(again));
            ty
        })
    }

    /// The types that were dear have their next turn, with four times as much.
    fn look_again(&mut self, mut j: Judgment) -> Step {
        self.conv.glances += 2;
        (self.conv.unseen, self.conv.looked, j.looked) = (None, 0, false);
        Next(j)
    }

    fn folded(&mut self, how: How<'h>) -> Val {
        self.meter.probe();
        let v = match how {
            How::Given(v) => v,
            How::Arg(f, k) => {
                let (ty, args) = self.function(f);
                self.along(ty, args.to(k as usize), true)
            }
            How::Entry(of, (which, owner), k, entries) => {
                let of = self.made(of);
                if let Some(d) = owner {
                    self.as_kind(of, SORTS);
                    assert!(self.aux(of) == d.0);
                }
                self.entry_type(of, which, k as usize, |_, j| entries.get(j))
            }
            How::Cod(pi, xs) => {
                let pi = self.made(pi);
                self.along(pi, xs, false)
            }
        };
        self.open(v)
    }

    fn next(&mut self, cx: Cx, how: How<'h>, a: Val, b: Val) -> Step {
        let ty = self.will_make(how);
        judge(cx, ty, a, b)
    }

    fn eq_by(&mut self, cx: Cx, how: How<'h>, a: Val, b: Val) -> bool {
        same(a, b) || {
            let ty = self.will_make(how);
            let it = self.eq(cx, ty, a, b);
            self.conv.types_to_make.truncate(ty.0 as usize);
            it
        }
    }

    fn eq_at(&mut self, cx: Cx, ty: Val, a: Val, b: Val) -> bool {
        self.eq_by(cx, How::Given(ty), a, b)
    }

    #[inline]
    fn eq(&mut self, cx: Cx, ty: Ty, a: Val, b: Val) -> bool {
        same(a, b) || self.decide(judge(cx, ty, a, b))
    }

    fn decide(&mut self, step: Step) -> bool {
        self.decide_above(self.conv.goals.len(), step)
    }

    /// The same of a step that has left goals from `base` on.
    fn decide_above(&mut self, base: usize, mut step: Step) -> bool {
        self.meter.probe();
        let (types, mark) = (self.conv.types_to_make.len(), self.sp);
        let mut first = true;
        let answer = loop {
            step = match step {
                Next(j) => self.take_up(j, std::mem::take(&mut first)),
                Done(_)
                    if self
                        .conv
                        .needed
                        .1
                        .is_some_and(|at| at >= base && at + 1 >= self.conv.goals.len()) =>
                {
                    self.conv.needed = ([Val::NONE; 2], None);
                    self.conv.attempt.1 = self.meter.spent() + ATTEMPT;
                    step
                }
                Done(_) if self.conv.cut.is_some_and(|(at, _)| at < base) => {
                    self.conv.goals.truncate(base);
                    break false;
                }
                Done(_) if let Some((at, answer)) = self.conv.cut.take() => {
                    self.conv.goals.truncate(at + 1);
                    self.conv.gave_up = !answer;
                    Done(answer)
                }
                Done(answer) if self.conv.goals.len() == base => break answer,
                Done(answer) => {
                    let goal = self.conv.goals.pop().expect("a goal");
                    self.conv.looked = self.conv.looked.min(self.conv.goals.len());
                    self.settle(goal, answer)
                }
            };
            self.sp = mark;
        };
        self.conv.types_to_make.truncate(types);
        answer
    }

    fn wait(&mut self, it: Judgment, then: Then) {
        self.hold(size_of_val(&self.conv.goals[..]) + size_of_val(&self.conv.types_to_make[..]));
        if self.conv.goals.len().max(self.conv.types_to_make.len()) >= MOST {
            limit(Limit::Rows)
        }
        let (work, judged) = (self.meter.spent(), self.conv.judged);
        self.conv.goals.push(Goal {
            it,
            then,
            work,
            judged,
        });
    }

    /// The judgment that the goal waited for is decided.
    fn settle(&mut self, goal: Goal, answer: bool) -> Step {
        let Goal {
            it: mut j, then, ..
        } = goal;
        let work = self.meter.spent() - goal.work;
        if answer {
            if j.resumed {
                self.conv.rest = 0;
            }
            // (the tables forget by counts: made again, a call would have another word; what was given up is no such work)
            let (now, (at, last)) = (self.meter.spent(), self.conv.kept);
            // (a closed call is soon computed again, and then to a numeral where this walk has left a chain)
            let lasts = |v: &Val| v.waits() && v.flags() & OPEN != 0;
            let due = now - at >= DEAR / 2 || work >= 2 * last;
            if work >= DEAR && !j.resumed && due && (lasts(&j.a) || lasts(&j.b)) {
                let before = self.rows_kept();
                self.conv.kept = (now, work);
                for v in [j.a, j.b].into_iter().filter(lasts) {
                    self.keep(v, (now - at).min(8 * DEAR));
                }
                self.charge(5 * (self.rows_kept() - before));
            }
            if work >= WORTH[0] {
                let typed = !j.a.neutral() && !j.b.neutral() && j.ty != SORT;
                let ty = if typed {
                    self.conv.types_to_make[j.ty.0 as usize].1
                } else {
                    Val::NONE
                };
                if ty != Val::NONE {
                    let typed = self.mk_tuple([j.b, ty]);
                    self.conv.typed.put(j.a, typed, Val::NONE);
                }
                self.note_yes(j.a, j.b, Val::nat((ty != Val::NONE).into()));
            }
            return Done(true);
        }
        // (or the arguments were compared only because two fields are equal as functions)
        let at_once = self.conv.judged - goal.judged <= AT_ONCE
            || then == Then::Unfold
                && (self.applied_fields(j)).is_some_and(|(_, f, g)| self.was_yes(f, g).is_some());
        match then {
            Then::Eta => {
                self.conv.apart.put(j.a, j.b, Val::nat(j.cx.flex.into()));
                self.conv.goals.push(Goal {
                    then: Then::Nothing,
                    ..goal
                });
                self.eta(j)
            }
            Then::Unfold
                if let gave_up = std::mem::take(&mut self.conv.gave_up)
                    && (gave_up
                        || self.conv.soft
                            && !j.cx.flex
                            && self.meter.spent() >= self.conv.rest)
                    && !j.resumed =>
            {
                self.other_road(goal, gave_up)
            }
            Then::Layer => {
                self.conv.gave_up = false;
                self.conv.compared += work;
                self.conv.goals.push(Goal {
                    then: Then::Nothing,
                    ..goal
                });
                self.unfold_pair(j, true)
            }
            Then::Unfold if !j.cx.flex || (at_once || j.cx.exact) && j.cx.tries > 0 => {
                self.conv.goals.push(Goal {
                    then: Then::Nothing,
                    ..goal
                });
                match !j.cx.flex && self.recurs(j.a) {
                    true => j.cx.calls = j.cx.calls.saturating_sub(1),
                    false => j.cx.tries = j.cx.tries.saturating_sub(1),
                }
                self.unfold_pair(j, true)
            }
            _ => {
                self.conv.soft |= then == Then::Unfold;
                if work >= WORTH[1] && (j.cx.flex || j.a.neutral() || j.b.neutral()) {
                    self.conv.no.put(j.a, j.b, Val::nat(j.cx.flex.into()));
                }
                Done(false)
            }
        }
    }

    #[inline(always)]
    fn was_yes(&self, a: Val, b: Val) -> Option<Val> {
        let (marks, key) = (self.marks_of(a), places(a, b));
        if marks & 1 == 1 && self.conv.equal.rows[self.conv.equal.row(key)] != 0 {
            return Some(UNTYPED);
        }
        (marks & 2 == 2).then(|| self.conv.yes.get(a, b))?
    }

    fn note_yes(&mut self, a: Val, b: Val, how: Val) {
        let key = places(a, b);
        if how == UNTYPED && key >> 32 != 0 && key as u32 != 0 && !cfg!(antt_plain_way) {
            self.mark(a, 1);
            return self.conv.equal.put(key);
        }
        self.mark(a, 2);
        self.conv.yes.put(a, b, how);
    }

    fn held_at_its_type(&mut self, j: Judgment) -> bool {
        let ty = self.made(j.ty);
        let typed = self.mk_tuple([j.b, ty]);
        self.conv.typed.get(j.a, typed).is_some()
    }

    fn recall(&mut self, j: Judgment) -> Option<bool> {
        match self.was_yes(j.a, j.b) {
            Some(UNTYPED) => Some(true),
            Some(_) if j.ty != SORT && self.held_at_its_type(j) => Some(true),
            _ => {
                let tried = self.conv.no.get(j.a, j.b)? != Val::nat(0);
                self.conv.soft |= tried && j.cx.flex;
                (j.cx.flex || !tried).then_some(false)
            }
        }
    }

    fn take_up(&mut self, mut j: Judgment, first: bool) -> Step {
        self.tick();
        self.conv.judged += 1;
        if j.a.tag() == Tag::Cell && j.b.tag() == Tag::Cell {
            let text = |m: &mut Self, v| {
                if m.kind(v) == Kind::Thunk {
                    m.uncover(v)
                } else {
                    v
                }
            };
            if same(text(self, j.a), text(self, j.b)) {
                return Done(true);
            }
        }
        (j.a, j.b) = (self.open(j.a), self.open(j.b));
        let (a, b) = (j.a, j.b);
        if same(a, b) {
            return Done(true);
        }
        if Self::is_literal(a) && Self::is_literal(b) {
            let numeral = |v: Val| v.tag() == Tag::Nat || self.kind_of(v) == Some(Kind::Big);
            assert!(numeral(a) == numeral(b) && (a.tag() == Tag::Imm) == (b.tag() == Tag::Imm));
            return Done(self.same_literal(a, b));
        }
        if let Some(known) = self.recall(j) {
            return Done(known);
        }
        if self.conv.unseen.is_some_and(|at| self.meter.spent() > at) {
            return self.look_again(j);
        }
        if j.cx.flex && ([a, b], None) == self.conv.needed {
            (self.conv.needed.1, self.conv.attempt.1) = (Some(self.conv.goals.len()), u64::MAX);
            self.wait(j, Then::Nothing);
        }
        if j.cx.flex && [a, b] == self.conv.dear {
            return Done(false);
        }
        if j.cx.flex && self.meter.spent() > self.conv.attempt.1 {
            return self.give_up(j);
        }
        if !j.cx.flex && !j.cx.apart && [a, b] == self.conv.stood {
            self.conv.joined = ([a, b], self.conv.judged);
        }
        // of a long chain of last premises some are remembered, the same ones each time
        let some = first
            || ((a.offset() ^ b.offset()) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 61 == 0;
        if a.waits() || b.waits() {
            let known = |v: Val| if v.waits() { self.cell(v) } else { v };
            if known(a) != Val::NONE && same(known(a), known(b)) {
                return Done(true);
            }
            self.wait(j, Then::Nothing);
            let alike = a.waits() && b.waits() && self.alike(a, b);
            if !alike && self.conv.goals.len() > MANY && !some {
                self.conv.goals.pop();
            }
            let may = |m: &mut Self| {
                if m.recurs(a) {
                    j.cx.calls > 0
                } else {
                    j.cx.tries > 0
                }
            };
            if alike && (j.cx.flex || may(self)) {
                let goal = self.conv.goals.last_mut().expect("a goal");
                (goal.then, goal.it.resumed) = (Then::Unfold, self.conv.for_good);
                let cx = self.begin_attempt(j.cx);
                return self.spines(cx, a, b);
            }
            return self.unfold_pair(j, alike);
        }
        if a.stuck() && b.stuck() {
            if !self.alike(a, b) {
                return self.eta(j);
            }
            self.wait(j, Then::Eta);
            return self.spines(j.cx, a, b);
        }
        if some {
            self.wait(j, Then::Nothing);
        }
        self.heads(j)
    }

    /// What a frame eliminates.
    fn below(&mut self, frame: Val) -> Val {
        self.open(self.part(frame, 0))
    }

    /// One head under the same kinds of frame. The head may be what an eliminator is about to take apart. Beneath eliminators
    /// of empty types any heads do.
    fn alike(&mut self, mut a: Val, mut b: Val) -> bool {
        while a != b {
            if !a.neutral() || !b.neutral() {
                return !a.neutral() && !b.neutral();
            }
            let like = self.one_layer(a, b);
            if !like || !is_frame(self.kind(a)) || self.take_nothing([a, b]) {
                return like;
            }
            self.tick();
            (a, b) = (self.below(a), self.below(b));
        }
        true
    }

    /// Two neutrals have the same outermost frame, or are the same head, but for their parts.
    fn one_layer(&self, a: Val, b: Val) -> bool {
        match self.kind(a) {
            kind @ (Kind::Cap | Kind::StuckHCom | Kind::HCom) => kind == self.kind(b),
            _ if self.header(a) != self.header(b) => false,
            Kind::Rigid | Kind::Call | Kind::Op => self.one_instance(a, b),
            _ => true,
        }
    }

    /// Two references to one item at the same levels, and under the same symbols, as all that is in hand is.
    fn one_instance(&self, a: Val, b: Val) -> bool {
        self.part(a, 0) == self.part(b, 0)
    }

    /// What the frames that wait stand on, and whether an eliminator or a projection is among them.
    fn under_frames(&mut self, start: Val) -> (Val, bool) {
        let (mut v, mut elim, mut walked) = (start, false, 0);
        while v.tag() == Tag::Flex {
            self.tick();
            elim |= matches!(self.kind(v), Kind::Elim | Kind::Proj);
            walked += 1;
            let known = (elim && walked > 4).then(|| self.conv.piles.get(v, v));
            v = known.flatten().unwrap_or_else(|| self.below(v));
        }
        // (a pile grows by a few frames at a time)
        let (head, mut v) = (v, start);
        for _ in 0..if walked > 32 { 8 } else { 0 } {
            self.conv.piles.put(v, v, head);
            v = self.below(v);
        }
        (head, elim)
    }

    /// Of a value that waits: the definition at its head, if it is one, and whether an eliminator or a projection waits.
    fn head_call(&mut self, v: Val) -> (Option<DefId>, bool) {
        let (v, elim) = self.under_frames(v);
        ((v.tag() == Tag::Call).then(|| DefId(self.aux(v))), elim)
    }

    /// Its frames stand on what an eliminator is about to take apart.
    fn recurs(&mut self, v: Val) -> bool {
        !self.under_frames(v).0.neutral()
    }

    /// The greater unfolds first.
    fn precedence(&mut self, d: DefId, e: DefId) -> Ordering {
        if d == e {
            return Ordering::Equal;
        }
        let [x, y] = [d, e].map(|d| self.first.binary_search(&d).is_ok());
        x.cmp(&y).then_with(|| self.rank(d).cmp(&self.rank(e)))
    }

    fn rank(&mut self, d: DefId) -> ([u64; 2], u32, DefId) {
        self.reads.note(Read::Rank, d.0);
        let (rank, outer) = self.g.rank(d);
        (rank, outer, d)
    }

    /// The task; and after a limit of steps, bytes, stack or room again: as soon as a run has taken an attempt up again, with attempts
    /// given up for good; if it found a pair dear, or half of its work went in vain in attempts, with the pair refused no
    /// longer than its goal lasts. From that run on a run has an eighth of the steps, and such a limit is not told.
    /// `last`: no larger room is to be had. With the answer, its cost.
    pub fn in_some_way<T>(
        &mut self,
        last: bool,
        mut task: impl FnMut(&mut Self) -> Result<T, Limit>,
    ) -> (Result<T, Limit>, (u64, u64)) {
        let ended = |answer: &Result<T, Limit>| match answer {
            Err(Limit::Memory) => last,
            Err(Limit::Full) => true,
            _ => matches!(answer, Err(Limit::Steps | Limit::Bytes | Limit::Stack)),
        };
        let mut said = (task(self), self.cost());
        let wasted = self.conv.wasted[0].max(self.conv.compared) > self.meter.spent() / 2;
        let mut due = [self.conv.marked || wasted, self.conv.resumed];
        let (early, mut earlier) = (due[1], None);
        for for_good in [early, !early] {
            if due[usize::from(for_good)] && ended(&said.0) {
                let whole = early && for_good;
                let rest = if whole { 0 } else { self.meter.narrow() };
                earlier.get_or_insert_with(Reads::new).add(&self.reads);
                self.reset();
                (self.conv.dies, self.conv.for_good) = (!for_good, for_good);
                let answer = task(self);
                self.meter.widen(rest);
                due[1] |= self.conv.resumed;
                if whole || !ended(&answer) {
                    said = (answer, self.cost());
                }
            }
        }
        (self.conv.dies, self.conv.for_good) = (false, false);
        // (that a later run is made rests on what the earlier ones have read)
        if let Some(earlier) = &earlier {
            self.reads.add(earlier);
        }
        said
    }

    fn give_up(&mut self, j: Judgment) -> Step {
        let first = self.conv.goals.get(self.conv.attempt.0 + 1);
        let it = first.map_or(j, |goal| goal.it);
        self.conv.stood = [it.a, it.b];
        self.conv.cut = Some((self.conv.attempt.0, false));
        Done(false)
    }

    /// The goal's attempt has spent its allowance, or has failed for a reason that more unfolding might remove.
    /// Not in line, as `decide_above` recurses.
    #[inline(never)]
    fn other_road(&mut self, goal: Goal, gave_up: bool) -> Step {
        self.meter.probe();
        let (mut j, goals, stood) = (goal.it, self.conv.goals.len(), self.conv.stood);
        match self.recurs(j.a) {
            true => j.cx.calls = j.cx.calls.saturating_sub(1),
            false => j.cx.tries = j.cx.tries.saturating_sub(1),
        }
        let (began, [a, b]) = (self.conv.judged, self.conv.dear);
        let net = |m: &Self| m.meter.spent().saturating_sub(m.conv.wasted[0]);
        let from = net(self);
        let answer = self.aside(2 * ATTEMPT, |m| {
            let step = m.unfold_pair(j, true);
            m.decide_above(goals, step)
        });
        if let Some(work) = self.conv.found.get(a, b).and_then(Val::as_nat) {
            let more = net(self).saturating_sub(from);
            self.conv.found.put(a, b, Val::nat(work + more));
        }
        let then = if answer.is_some() {
            Then::Nothing
        } else {
            Then::Unfold
        };
        let came = self.conv.joined.0 == stood && (self.conv.joined.1 > began || !self.conv.dies);
        let joined = gave_up && came && j.rounds < TRIES;
        let it = Judgment {
            resumed: !joined,
            rounds: j.rounds + u8::from(joined),
            ..goal.it
        };
        self.conv.goals.push(Goal { it, then, ..goal });
        self.conv.done_with_dear();
        if answer.is_some() || self.conv.cut.is_some() {
            return Done(answer == Some(true));
        }
        let mut until = self.meter.spent() + ATTEMPT;
        self.conv.needed = (if joined { stood } else { [Val::NONE; 2] }, None);
        if !self.conv.dies {
            self.conv.joined.0 = [Val::NONE; 2];
        }
        if gave_up && !joined {
            until = u64::MAX;
        } else if !gave_up {
            self.conv.rest = until + 32 * ATTEMPT;
        }
        self.conv.resumed |= gave_up;
        if gave_up && (!joined || self.conv.dies) {
            self.meter.cap(CAP);
        }
        self.conv.attempt = (goals, until);
        self.conv.dear = [Val::NONE; 2];
        self.conv.no.clear(Pairs::FIRST);
        self.conv.apart.clear(Pairs::FIRST);
        let (flex, exact, tries) = (true, !gave_up, TRIES);
        self.spines(
            Cx {
                flex,
                exact,
                tries,
                ..j.cx
            },
            j.a,
            j.b,
        )
    }

    /// The judgment on the sides that a move gives; inside an attempt, if it ends within what the attempt may spend.
    fn after(&mut self, mut j: Judgment, sides: impl Fn(&mut Self) -> [Val; 2]) -> Step {
        let until = [self.conv.unseen, j.cx.flex.then_some(self.conv.attempt.1)];
        let turn = until[0].filter(|&at| until[1].is_none_or(|end| at < end));
        let (from, found) = (self.meter.spent(), self.found_dear(j));
        let most = if found { ATTEMPT >> 10 } else { u64::MAX };
        let mut moved = match until.into_iter().flatten().min() {
            Some(until) => self.trial(until.saturating_sub(from).min(most), &sides),
            None => Some(sides(self)),
        };
        if j.cx.flex && moved.is_none() {
            self.conv.wasted[0] += self.meter.spent() - from;
        }
        match turn.filter(|_| moved.is_none()) {
            Some(end) if self.meter.spent() >= end => return self.look_again(j),
            // (an operation was refused: no turn helps)
            Some(_) if !j.cx.flex => moved = Some(sides(self)),
            _ => {}
        }
        let Some(both) = moved else {
            if !found && self.conv.wasted[0] - self.conv.wasted[1] >= ATTEMPT / 2 {
                self.conv.found.put(j.a, j.b, Val::nat(0));
            }
            (self.conv.dear, self.conv.marked) = ([j.a, j.b], true);
            return self.give_up(j);
        };
        ([j.a, j.b], j.asked) = (both, false);
        Next(j)
    }

    /// An attempt that has an allowance, and may be made again, stands at a pair on which half of one went in vain;
    /// the other roads have not cost a whole one since.
    fn found_dear(&self, j: Judgment) -> bool {
        let work = |v: Val| v.as_nat().is_some_and(|work| work < ATTEMPT);
        let (at, until) = self.conv.attempt;
        let again = |goal: &Goal| goal.then == Then::Unfold && !goal.it.resumed;
        j.cx.flex
            && self.conv.found.get(j.a, j.b).is_some_and(work)
            && self.conv.dies
            && until != u64::MAX
            && self.conv.goals.get(at).is_some_and(again)
    }

    fn is_introduction(&self, v: Val) -> bool {
        matches!(v.tag(), Tag::Lam | Tag::Rec)
            || matches!(
                self.kind_of(v),
                Some(Kind::ExtLam | Kind::InS | Kind::VIn | Kind::Box)
            )
    }

    /// One side at least waits, and congruence has not decided.
    fn unfold_pair(&mut self, mut j: Judgment, alike: bool) -> Step {
        self.meter.probe();
        let (a, b) = (j.a, j.b);
        let (written, other) = if a.waits() { (b, a) } else { (a, b) };
        if self.is_introduction(written) {
            let spared = other.tag() != Tag::Flex || self.expands(written, other);
            return match spared || self.look_back() || !self.try_heads(&mut j) {
                _ if self.conv.cut.is_some() => Done(false),
                true => self.eta(j),
                false => Next(j),
            };
        }
        if !j.looked && j.ty != SORT && a.neutral() && b.neutral() {
            let ty = self.glance(j.ty);
            match self.kind_of(ty) {
                Some(Kind::Pi | Kind::Ext) => return self.eta(j),
                _ if self.has_one_element(j.cx, ty, &mut { FORMERS }) => return Done(true),
                _ => j.looked = self.conv.unseen.is_none(),
            }
        }
        if same(self.field_at_hand(a), self.field_at_hand(b)) {
            return Done(true);
        }
        if self.look_back() {
            return Done(false);
        }
        if !a.waits() || !b.waits() {
            if j.cx.flex && other.flags() & OPEN == 0 && self.out_of_reach(j.ty, written) {
                return Done(false);
            }
            return self.after(j, |m| [m.force(a), m.force(b)]);
        }
        if alike && let Some(step) = self.as_functions(j) {
            return step;
        }
        let ((first, elim), (second, other)) = (self.head_call(a), self.head_call(b));
        j.layers += u32::from(first == second);
        let open = (a.flags() | b.flags()) & OPEN != 0;
        let [attempts, layers] = SIDE_BY_SIDE[usize::from(open)];
        let failed = j.cx.tries + j.cx.calls <= 2 * TRIES - attempts;
        let long = alike && failed || !alike && j.layers > layers.into();
        let closed = first.or(second).is_none() && !alike && !open;
        // (applied fields go down by layers for a while, so that they are met again; inside an attempt all fields
        // and calls of one definition, for longer)
        let soon = open && alike && j.layers <= layers.into() && self.applied_fields(j).is_some();
        let fields = self.kind(a) == Kind::Proj && self.kind(b) == Kind::Proj;
        let named = fields || alike && first.is_some();
        let more = j.cx.tries > 0 && j.layers <= TRIES.into();
        let soon = soon || open && named && j.cx.flex && more;
        let long = long && (elim || other) && !soon;
        if long || closed {
            if self.found_dear(j) {
                return self.after(j, |m| [m.force(a), m.force(b)]);
            }
            let from = self.meter.spent();
            if self.try_heads(&mut j) {
                return Next(j);
            }
            if j.cx.flex {
                self.conv.wasted[0] += self.meter.spent() - from;
            }
        }
        let sides = |m: &mut Self| match (first, second) {
            // (what a frame waits for may come to the like of the other side)
            (None, None) if (a.tag(), b.tag()) == (Tag::Flex, Tag::Cell) => [m.step(a), b],
            (None, None) if (a.tag(), b.tag()) == (Tag::Cell, Tag::Flex) => [a, m.step(b)],
            _ if first == second => [m.step(a), m.step(b)],
            (Some(d), e) if e.is_none_or(|e| m.precedence(d, e).is_lt()) => [a, m.descend(b, d)],
            (_, e) => [m.descend(a, e.expect("a definition")), b],
        };
        if first == second || j.cx.flex || j.layers >= 16 {
            return self.after(j, |m| match sides(m) {
                both if both == [a, b] => [m.step(a), m.step(b)],
                both => both,
            });
        }
        // a long descent takes turns with the head forms
        match self.trial((4 * TRIAL) << (2 * j.layers), sides) {
            Some(both) if both == [a, b] => return self.after(j, |m| [m.step(a), m.step(b)]),
            Some(both) => ([j.a, j.b], j.asked) = (both, false),
            None => {
                (j.layers, j.wait) = (j.layers + 1, 0);
                self.conv.trials.1 = self.conv.trials.1.max(TRIAL << (2 * j.layers));
                self.try_heads(&mut j);
            }
        }
        Next(j)
    }

    /// Of a projection from what has been computed, the field, as far as it has been opened.
    fn field_at_hand(&mut self, v: Val) -> Val {
        if v.tag() != Tag::Flex || self.kind(v) != Kind::Proj || cfg!(antt_plain_way) {
            return v;
        }
        let on = self.below(v);
        let Some(record) = self.at_hand(on).filter(|it| it.tag() == Tag::Rec) else {
            return v;
        };
        let field = self.replay(v, record);
        let opened = (field.tag() == Tag::Cell).then(|| self.cell(field));
        opened.filter(|&it| it != Val::NONE).unwrap_or(field)
    }

    /// Two fields of calls that are met again under other arguments are compared once, as functions. In a run in which
    /// `dear` dies, what goes in vain here stops at an allowance and an eighth of all work.
    fn as_functions(&mut self, j: Judgment) -> Option<Step> {
        let vain = self.conv.dies && self.conv.compared > ATTEMPT + self.meter.spent() / 8;
        let (applied, f, g) = self.applied_fields(j).filter(|_| !j.asked && !vain)?;
        let applied = Val::nat(applied.payload() as u64);
        let (met, known) = (self.conv.met.get(f, g), self.was_yes(f, g).is_some());
        if met.is_none() {
            self.conv.met.put(f, g, applied);
        }
        let again = met.is_some_and(|first| first != Val::BOT && first != applied);
        if !if known {
            j.cx.tries == 0
        } else {
            again && self.functions(j.cx, f, g)
        } {
            return self.conv.cut.map(|_| Done(false));
        }
        self.wait(Judgment { asked: true, ..j }, Then::Layer);
        let cx = self.begin_attempt(j.cx);
        Some(self.spines(cx, j.a, j.b))
    }

    /// Of two sides that are alike: the outermost application of a field on the left, and the two fields, if they differ.
    fn applied_fields(&mut self, j: Judgment) -> Option<(Val, Val, Val)> {
        let (mut a, mut b) = (j.a, j.b);
        while [a.tag(), b.tag()] == [Tag::Flex; 2] && a != b && !cfg!(antt_plain_way) {
            self.tick();
            let (f, g) = (self.below(a), self.below(b));
            if self.kind(a) == Kind::App && self.kind(f) == Kind::Proj {
                return (f != g && g.neutral() && self.one_layer(f, g)).then_some((a, f, g));
            }
            (a, b) = (f, g);
        }
        None
    }

    /// Whether two neutrals are found to have one type and to be equal at it, within an allowance.
    fn functions(&mut self, cx: Cx, f: Val, g: Val) -> bool {
        let (from, wasted) = (self.meter.spent(), self.conv.wasted[0]);
        self.conv.met.put(f, g, Val::BOT);
        let needed = std::mem::take(&mut self.conv.needed);
        let outer = (self.conv.attempt, self.conv.soft, needed);
        let (flex, exact, apart, tries) = (false, false, true, TRIES);
        let cx = Cx {
            flex,
            exact,
            apart,
            tries,
            ..cx
        };
        let equal = self.aside(ATTEMPT / 4, |m| {
            let (ty, other) = (m.type_of(f), m.type_of(g));
            let (x, y) = (m.force(f), m.force(g));
            m.eq(cx, SORT, ty, other) && m.eq_at(cx, ty, x, y)
        });
        (self.conv.attempt, self.conv.soft, self.conv.needed) = outer;
        if equal == Some(true) {
            self.note_yes(f, g, UNTYPED);
        } else {
            let work = self.meter.spent() - from;
            self.conv.compared += work;
            self.conv.wasted[0] = self.conv.wasted[0].max(wasted + work);
        }
        equal == Some(true)
    }

    /// A comparison as a trial.
    fn aside(&mut self, work: u64, comparison: impl FnOnce(&mut Self) -> bool) -> Option<bool> {
        let (goals, types) = (self.conv.goals.len(), self.conv.types_to_make.len());
        let answer = self.trial(work, comparison);
        self.conv.goals.truncate(goals);
        self.conv.types_to_make.truncate(types);
        self.conv.looked = self.conv.looked.min(goals);
        self.conv.cut = self.conv.cut.filter(|&(at, _)| at < goals);
        self.conv.gave_up = false;
        answer
    }

    /// The goal on top waits for an attempt.
    fn begin_attempt(&mut self, cx: Cx) -> Cx {
        if !cx.flex {
            let until = self.meter.spent() + ATTEMPT;
            (self.conv.attempt, self.conv.soft) = ((self.conv.goals.len() - 1, until), false);
            self.conv.needed = ([Val::NONE; 2], None);
            self.conv.wasted[1] = self.conv.wasted[0];
        }
        let tries = if cx.flex { cx.tries } else { TRIES };
        Cx {
            flex: true,
            tries,
            ..cx
        }
    }

    /// The value is stuck on a variable, at a type without η: nothing closed is equal to it, but by an axiom of an empty type.
    fn out_of_reach(&mut self, ty: Ty, mut v: Val) -> bool {
        while v.tag() == Tag::Ne && is_frame(self.kind(v)) {
            self.tick();
            v = self.below(v);
        }
        v.tag() == Tag::Var
            && !cfg!(antt_plain_way)
            && (ty == SORT || matches!(self.glance(ty).tag(), Tag::Data | Tag::Imm))
    }

    /// Both sides go to their head forms, if that is due and cheap enough: the longer they have been unfolded side by
    /// side, the more it may cost, and the longer the next trial waits.
    fn try_heads(&mut self, j: &mut Judgment) -> bool {
        let (from, least) = self.conv.trials;
        let worth = TRIAL
            .saturating_mul(u64::from(1 + j.layers).pow(2))
            .max(least);
        let worth = match j.cx.flex && self.conv.dies {
            true => worth.min(self.conv.attempt.1.saturating_sub(self.meter.spent())),
            false => worth,
        };
        let due = j.layers >= j.wait && self.meter.spent() >= from;
        let both = [j.a, j.b];
        match due
            .then(|| self.trial(worth, |m| both.map(|v| m.force(v))))
            .flatten()
        {
            Some(forms) => [j.a, j.b] = forms,
            None if due => {
                j.wait = 2 * j.layers + 1;
                self.conv.trials = (
                    self.meter.spent().saturating_add(worth),
                    worth.saturating_mul(2),
                );
            }
            None => {}
        }
        !j.a.waits() && !j.b.waits()
    }

    /// Does the introduction look like an η-expansion of the other side, or like a type's one element, so that η may
    /// spare computing the other side?
    fn expands(&mut self, written: Val, other: Val) -> bool {
        self.meter.many(self.header(written).len());
        match self.kind(written) {
            Kind::Rec if self.parts(written).iter().all(|v| self.is_introduction(v)) => true,
            Kind::Rec => self.parts(written).iter().any(|field| {
                let field = self.open(field);
                self.kind_of(field) == Some(Kind::Proj) && self.below(field) == other
            }),
            Kind::Clo => match self.terms.node(self.terms.lams(Tm(self.aux(written))).1) {
                Node::App(f, &[.., x]) => {
                    matches!(self.terms.node(x), Node::Var(0))
                        && !matches!(self.terms.node(f), Node::Def(..))
                }
                body => matches!(body, Node::Rec(..)),
            },
            _ => true,
        }
    }

    /// Steps while the head ranks above `floor`. A frame is made again only when what it eliminates has come to rest.
    fn descend(&mut self, start: Val, floor: DefId) -> Val {
        self.meter.probe();
        let key = Val::nat(floor.0.into());
        let (mut v, work) = (start, self.meter.spent());
        while v.waits()
            && !(v.tag() == Tag::Call && self.precedence(DefId(self.aux(v)), floor).is_le())
        {
            self.tick();
            if let Some(known) = self.conv.landed.get(v, key) {
                v = known;
                break;
            }
            let on = if v.tag() == Tag::Flex {
                self.below(v)
            } else {
                Val::NONE
            };
            if !on.waits() {
                v = self.step(v);
                continue;
            }
            let rested = self.descend(on, floor);
            if rested != on {
                v = self.replay(v, rested);
            }
            if rested.waits() {
                break;
            }
        }
        if self.meter.spent() - work >= WORTH[0] {
            #[cfg(antt_lower_at_once)]
            self.audit(start, crate::held::Held::NONE, v);
            self.conv.landed.put(start, key, v);
        }
        v
    }

    /// Before anything is computed for congruence's sake: does a goal hold by its type alone?
    fn look_back(&mut self) -> bool {
        while let Some(&Goal { it, then, .. }) = self.conv.goals.get(self.conv.looked) {
            if then != Then::Nothing && !it.looked && it.ty != SORT {
                let ty = self.glance(it.ty);
                if self.has_one_element(it.cx, ty, &mut { FORMERS }) {
                    self.conv.cut = Some((self.conv.looked, true));
                    return true;
                }
            }
            self.conv.looked += 1;
        }
        false
    }

    /// Does η alone make any two elements of this type equal? No claims nothing.
    fn has_one_element(&mut self, mut cx: Cx, ty: Val, formers: &mut u32) -> bool {
        self.meter.probe();
        *formers = formers.saturating_sub(1);
        match self.kind_of(ty) {
            _ if *formers == 0 => false,
            Some(Kind::Sub) => self.part(ty, 1) == Val::TOP,
            Some(Kind::Data) => self.is_empty(DataId(self.aux(ty))),
            Some(Kind::RecTy | Kind::Record) => {
                if let Some(known) = self.conv.units.get(ty, ty) {
                    return known == Val::TOP;
                }
                let mut earlier = Vec::new();
                let one = (0..self.tele(ty, FIELDS).len()).all(|k| {
                    let field = self.entry_type(ty, FIELDS, k, |_, j| earlier[j]);
                    earlier.push(self.bound(&mut cx, field));
                    let field = self.cheaply(field);
                    self.has_one_element(cx, field, formers)
                });
                if *formers > 0 && self.conv.unseen.is_none() || one {
                    self.conv
                        .units
                        .put(ty, ty, if one { Val::TOP } else { Val::BOT });
                }
                one
            }
            Some(Kind::Ext) => {
                let dims = self.bound_dims(&mut cx, ty);
                let faces = self.boundary(ty, dims);
                self.live(faces).is_some() || {
                    let family = self.family(ty, dims);
                    let family = self.cheaply(family);
                    self.has_one_element(cx, family, formers)
                }
            }
            Some(Kind::Pi) => {
                let dom = self.pi_dom(ty);
                if self.kind_of(dom) == Some(Kind::ProofSort) {
                    self.clauses(self.part(dom, 0)).len() == 0
                } else {
                    let x = self.bound(&mut cx, dom);
                    let cod = self.pi_cod(ty, x);
                    let cod = self.cheaply(cod);
                    self.has_one_element(cx, cod, formers)
                }
            }
            _ => false,
        }
    }

    /// It has no constructor and no index, so that any two elements are equal.
    fn is_empty(&mut self, d: DataId) -> bool {
        let data = self.data_decl(d);
        data.cons.is_empty() && data.derived.get().is_some_and(|it| it.plain)
    }

    /// Each frame takes apart an element of an empty type, not always the same one.
    fn take_nothing(&mut self, both: [Val; 2]) -> bool {
        both.into_iter().all(|v| {
            self.kind(v) == Kind::Elim && {
                let cases = self.part(v, 1);
                let d = match self.kind(cases) {
                    Kind::Cases => self.owner(Tm(self.aux(cases))),
                    kind => {
                        assert!(kind == Kind::ElimPart);
                        DataId(self.aux(cases))
                    }
                };
                self.is_empty(d)
            }
        })
    }

    /// A fresh variable of this type, 𝕀 or 𝔽.
    fn bound(&mut self, cx: &mut Cx, ty: Val) -> Val {
        let level = cx.depth as usize;
        cx.depth += 1;
        if ty != Val::INTERVAL && ty != Val::COF_SORT {
            return self.var(level, ty);
        }
        let x = fresh(cx.used.into(), level, ty);
        cx.used |= atom_bit(x) as u32;
        if ty == Val::INTERVAL {
            Val::dim(x)
        } else {
            Val::imm(Imm::CofVar, x)
        }
    }

    fn bound_dims(&mut self, cx: &mut Cx, ext: Val) -> Run<'h> {
        let Node::Ext(n, ..) = self.terms.node(Tm(self.aux(ext))) else {
            unreachable!()
        };
        let dims = Vec::from_iter((0..n).map(|_| self.bound(cx, Val::INTERVAL)));
        let dims = self.mk_tuple(dims);
        self.parts(dims)
    }

    /// Under each clause of `c`, with the values moved there.
    fn under_each<const N: usize>(
        &mut self,
        c: Val,
        values: [Val; N],
        mut premise: impl FnMut(&mut Self, [Val; N]) -> bool,
    ) -> bool {
        self.clauses(c).all(|s| {
            let values = values.map(|v| self.subst(v, s));
            premise(self, values)
        })
    }

    /// Domain and codomain of a Π over no proof.
    fn plain_pi(&self, t: Tm) -> Option<(Tm, Tm)> {
        match self.terms.node(t) {
            Node::Pi(a, b) if !matches!(self.terms.node(a), Node::PrfSort(_)) => Some((a, b)),
            _ => None,
        }
    }

    /// The rules that go by the type.
    fn eta(&mut self, j: Judgment) -> Step {
        let Judgment { mut cx, a, b, .. } = j;
        if j.ty == SORT {
            return Done(false);
        }
        let ty = self.made(j.ty);
        let p = |m: &Self, k| m.part(ty, k);
        match self.kind_of(ty) {
            Some(Kind::Data) => Done(self.is_empty(DataId(self.aux(ty)))),
            Some(Kind::Pi) => {
                let dom = self.pi_dom(ty);
                if self.kind_of(dom) == Some(Kind::ProofSort) {
                    return Done(self.under_each(
                        self.part(dom, 0),
                        [ty, a, b],
                        |m, [ty, a, b]| {
                            let (cod, a, b) = (
                                m.pi_cod(ty, Val::STAR),
                                m.app(a, Val::STAR),
                                m.app(b, Val::STAR),
                            );
                            m.eq_at(cx, cod, a, b)
                        },
                    ));
                }
                // as many variables as the type's text binds in a row
                let (mut env, mut t) = self.enter(ty);
                let from = env.top;
                while let Some((dom, cod)) = self.plain_pi(t).filter(|_| env.top - from < RUN) {
                    let dom = self.eval(env, dom);
                    let x = self.bound(&mut cx, dom);
                    (env, t) = (self.bind(env, x), cod);
                }
                let xs = self.mk_tuple(self.pushed(from).iter());
                let xs = self.parts(xs);
                let (a, b) = (self.apps(a, xs.iter()), self.apps(b, xs.iter()));
                self.next(cx, How::Cod(j.ty, xs), a, b)
            }
            Some(Kind::RecTy | Kind::Record) => {
                // (outside attempts the look goes as far as η would, while those in vain are an eighth of all work)
                if a.stuck() && b.stuck() {
                    let began = self.meter.spent();
                    let far = !cx.flex && !cx.apart && 8 * self.conv.sought <= began;
                    let short = if cx.flex { FORMERS } else { FORMERS / 8 };
                    let mut formers = if far { u32::MAX } else { short };
                    if self.has_one_element(cx, ty, &mut formers) {
                        return Done(true);
                    }
                    self.conv.sought += if far { self.meter.spent() - began } else { 0 };
                }
                let labels = self.terms.labels(self.labels(ty));
                let [a, b] = [a, b].map(|v| {
                    let fields = Vec::from_iter(labels.iter().map(|&l| self.proj(v, l)));
                    let fields = self.mk_tuple(fields);
                    self.parts(fields)
                });
                self.entries_equal(cx, j.ty, (FIELDS, None), a, b, |_| false)
            }
            Some(Kind::Ext) => {
                let dims = self.bound_dims(&mut cx, ty);
                let family = self.family(ty, dims);
                let (a, b) = (self.ext_app(a, dims, ty), self.ext_app(b, dims, ty));
                self.next(cx, How::Given(family), a, b)
            }
            Some(Kind::Sub) if p(self, 1) == Val::TOP => Done(true),
            Some(Kind::Sub) => {
                let (a, b) = (self.out_s(a), self.out_s(b));
                self.next(cx, How::Given(p(self, 0)), a, b)
            }
            Some(Kind::V) => {
                let [x, y] =
                    [a, b].map(|v| self.vproj(p(self, 0), p(self, 1), p(self, 2), p(self, 3), v));
                let face = self.cof_eq(p(self, 0), Val::ZERO);
                Done(
                    self.eq_at(cx, p(self, 2), x, y)
                        && self.under_each(face, [ty, a, b], |m, [ty, a, b]| m.eq_at(cx, ty, a, b)),
                )
            }
            Some(Kind::HComType) => {
                let tubes = self.parts(ty).from(4);
                let [x, y] = [a, b].map(|v| self.cap(p(self, 0), p(self, 1), p(self, 3), tubes, v));
                let [faces, _] = self.phi_n(tubes);
                Done(
                    self.eq_at(cx, p(self, 3), x, y)
                        && self
                            .under_each(faces, [ty, a, b], |m, [ty, a, b]| m.eq_at(cx, ty, a, b)),
                )
            }
            _ => Done(false),
        }
    }

    /// Two tuples, entry by entry. `own`: the entry is compared at `ty` itself, of which the parameters alone are read.
    fn entries_equal(
        &mut self,
        cx: Cx,
        ty: Ty,
        which: Tele,
        a: Run<'h>,
        b: Run<'h>,
        own: impl Fn(usize) -> bool,
    ) -> Step {
        assert!(a.len() == b.len());
        self.meter.tick(a.len() as u64);
        let Some(last) = (0..a.len()).rposition(|k| !same(a.get(k), b.get(k))) else {
            return Done(true);
        };
        for k in 0..last {
            let (x, y) = (a.get(k), b.get(k));
            let how = How::Entry(ty, which, k as u32, a);
            if !if own(k) {
                self.eq(cx, ty, x, y)
            } else {
                self.eq_by(cx, how, x, y)
            } {
                return Done(false);
            }
        }
        let (x, y) = (a.get(last), b.get(last));
        match own(last) {
            true => judge(cx, ty, x, y),
            false => self.next(cx, How::Entry(ty, which, last as u32, a), x, y),
        }
    }

    /// The arguments of two applications or constants, which stand from part `front` on; the first `count` of them.
    fn arguments(&mut self, cx: Cx, a: Val, b: Val, front: usize, count: usize) -> Step {
        let (xs, ys) = (self.parts(a).from(front), self.parts(b).from(front));
        self.meter.tick(count as u64);
        let Some(last) = (0..count).rposition(|k| !same(xs.get(k), ys.get(k))) else {
            return Done(true);
        };
        if !(0..last).all(|k| self.eq_by(cx, How::Arg(a, k as u32), xs.get(k), ys.get(k))) {
            return Done(false);
        }
        self.next(cx, How::Arg(a, last as u32), xs.get(last), ys.get(last))
    }

    /// Two applications of one declared constant, which has `front` parts before its arguments.
    fn constants(&mut self, cx: Cx, a: Val, b: Val, front: usize) -> Step {
        let sort = |v| self.parts(v).to(front).from(1);
        match self.header(a) == self.header(b) && self.one_instance(a, b) && sort(a).same(sort(b)) {
            true => self.arguments(cx, a, b, front, self.header(a).len() - front),
            false => Done(false),
        }
    }

    /// The eliminator of an `Elim` frame at its arguments, with the scrutinee (1) or without (0).
    fn elim_whole(&mut self, v: Val, scrutinee: usize) -> Val {
        let (part, parts) = (
            self.elim_part(self.part(v, 1), Some(self.aux(v))),
            self.parts(v),
        );
        let all = self.parts(part).iter().chain(parts.from(2).iter());
        self.mk(
            Kind::ElimPart,
            self.aux(part),
            all.chain(parts.to(scrutinee).iter()),
        )
    }

    /// Congruence, on two neutrals that are `alike`.
    fn spines(&mut self, cx: Cx, a: Val, b: Val) -> Step {
        if !(a.neutral() && b.neutral() && self.one_layer(a, b)) {
            // (a cell under a frame may have been computed since; under stuck frames there is none)
            assert!(cx.flex);
            return Done(false);
        }
        self.assert_at_rest([a, b]);
        let (kind, x, y) = (self.kind(a), self.parts(a), self.parts(b));
        if kind == Kind::Elim && (!self.below(a).neutral() || self.take_nothing([a, b])) {
            let [a, b] = [a, b].map(|v| self.elim_whole(v, 1));
            return self.constants(cx, a, b, 2);
        }
        if is_frame(kind) && !self.principals(cx, a, b) {
            return Done(false);
        }
        match kind {
            Kind::App | Kind::Rigid | Kind::Call | Kind::Op => {
                self.arguments(cx, a, b, 1, x.len() - 1)
            }
            Kind::ExtApp => Done(x.from(1).same(y.from(1))),
            Kind::Elim if !x.from(1).same(y.from(1)) || cfg!(antt_plain_way) => {
                let [a, b] = [a, b].map(|v| self.elim_whole(v, 0));
                self.constants(cx, a, b, 2)
            }
            Kind::VProj => Done(self.v_types(cx, x.from(1), y.from(1))),
            Kind::Cap => {
                let cap =
                    x.from(1).to(2).same(y.from(1).to(2)) && self.eq(cx, SORT, x.get(3), y.get(3));
                Done(cap && self.cover(cx, Val::NONE, x.from(4), y.from(4), true))
            }
            Kind::StuckCoe | Kind::Coe => self.coercions(cx, x, y),
            Kind::StuckHCom | Kind::HCom => Done(self.composites(cx, x, y)),
            Kind::StuckTCoe | Kind::TCoe => {
                let mut inner = cx;
                let z = self.bound(&mut inner, Val::INTERVAL);
                let [p, q, start] = [(x, z), (y, z), (x, x.get(0))].map(|(c, r)| {
                    let sort = self.app(c.get(2), r);
                    let sort = self.force(sort);
                    self.as_kind(sort, SORTS);
                    sort
                });
                let front = |m: &Self, v| (m.aux(v), m.part(v, 0), m.part(v, 1));
                if !x.to(2).same(y.to(2)) || front(self, p) != front(self, q) {
                    return Done(false);
                }
                let params = self.arguments(inner, p, q, 2, self.params(p).len());
                let ty = self.will_make(How::Given(start));
                if !self.decide(params) {
                    return Done(false);
                }
                let indices =
                    self.entries_equal(cx, ty, (INDICES, None), x.from(4), y.from(4), |_| false);
                match self.decide(indices) {
                    true => judge(cx, ty, x.get(3), y.get(3)),
                    false => Done(false),
                }
            }
            // (a constant's name and levels fix its boundary)
            Kind::OutS if self.header(x.get(0)).len() > 1 || self.kind(x.get(0)) == Kind::Var => {
                let [p, q] = [x, y].map(|v| {
                    let ty = self.type_of(v.get(0));
                    let ty = self.force(ty);
                    self.as_kind(ty, &[Kind::Sub])
                });
                Done(self.cover(cx, p.get(0), p.from(1), q.from(1), false))
            }
            // (one variable has one type)
            Kind::Var => {
                assert!(self.aux(a) < cx.depth, "a variable in scope");
                judge(cx, SORT, x.get(0), y.get(0))
            }
            Kind::Proj | Kind::OutS | Kind::Elim => Done(true),
            _ => unreachable!("a neutral"),
        }
    }

    /// No rule that reads ends or faces alone applies to what is compared as it stands.
    fn assert_at_rest(&mut self, both: [Val; 2]) {
        for v in both {
            use Kind::*;
            let (ends, faces) = match self.kind_of(v) {
                Some(StuckHCom | HCom | HComType | FHCom) => (0, 4),
                Some(StuckCoe | Coe | StuckTCoe | TCoe | FCoe) => (0, self.header(v).len()),
                Some(Box) => (0, 3),
                Some(Cap) => (1, 4),
                Some(kind @ (V | VIn | VProj)) => {
                    assert!(self.part(v, usize::from(kind == VProj)).atom().is_some());
                    continue;
                }
                _ => continue,
            };
            let parts = self.parts(v);
            assert!(
                parts.get(ends) != parts.get(ends + 1) && self.live(parts.from(faces)).is_none()
            );
        }
    }

    /// What two frames eliminate.
    fn principals(&mut self, cx: Cx, a: Val, b: Val) -> bool {
        let (x, y) = (self.below(a), self.below(b));
        assert!(x.neutral());
        // (two equal neutrals have one type, along which the arguments of both lie)
        if same(x, y) || y.neutral() && self.was_yes(x, y) == Some(UNTYPED) {
            return true;
        }
        if self
            .conv
            .apart
            .get(x, y)
            .is_some_and(|flex| cx.flex || flex == Val::nat(0))
        {
            return false;
        }
        self.meter.probe();
        let work = self.meter.spent();
        let step = self.spines(cx, x, y);
        let equal = self.decide(step);
        if equal && self.meter.spent() - work >= WORTH[0] {
            self.note_yes(x, y, UNTYPED);
        }
        equal
    }

    /// Two head forms, not both stuck.
    fn heads(&mut self, j: Judgment) -> Step {
        let Judgment { mut cx, a, b, .. } = j;
        self.assert_at_rest([a, b]);
        let data = |v: Val| matches!(v.tag(), Tag::Con | Tag::Con0) || Self::is_literal(v);
        if data(a) && data(b) {
            let ((c, x), (d, y)) = (self.as_con(a).expect("data"), self.as_con(b).expect("data"));
            return if c == d {
                self.fields(cx, j.ty, c, x, y)
            } else {
                Done(false)
            };
        }
        if (a.tag(), b.tag()) == (Tag::Rec, Tag::Rec) {
            assert!(self.header(a) == self.header(b));
            let (x, y) = (self.parts(a), self.parts(b));
            return self.entries_equal(cx, j.ty, (FIELDS, None), x, y, |_| false);
        }
        if self.is_introduction(a) || self.is_introduction(b) {
            return self.eta(j);
        }
        if self.is_cof(a) {
            return Done(self.equivalent(a, b));
        }
        let (Some(kind), Some(other)) = (self.kind_of(a), self.kind_of(b)) else {
            return Done(false);
        };
        let (x, y) = (self.parts(a), self.parts(b));
        match kind {
            _ if kind != other => Done(false),
            Kind::Data => self.constants(cx, a, b, 2),
            Kind::Record => self.constants(cx, a, b, 1),
            Kind::Pi => {
                if self.plain_pi(Tm(self.aux(a))).is_none()
                    || self.plain_pi(Tm(self.aux(b))).is_none()
                {
                    let (dom, other) = (self.pi_dom(a), self.pi_dom(b));
                    return Done(
                        self.eq(cx, SORT, dom, other)
                            && self.under_each(
                                self.as_kind(dom, &[Kind::ProofSort]).get(0),
                                [a, b],
                                |m, both| {
                                    let [a, b] = both.map(|pi| m.pi_cod(pi, Val::STAR));
                                    m.eq(cx, SORT, a, b)
                                },
                            ),
                    );
                }
                // two frames, each with room for a run of variables
                let [(mut env, mut t), (mut other, mut u)] = [a, b].map(|pi| {
                    let entered = self.enter(pi);
                    self.raise_sp(self.sp + RUN);
                    entered
                });
                for _ in 0..RUN {
                    let (Some((dom, cod)), Some((dom2, cod2))) =
                        (self.plain_pi(t), self.plain_pi(u))
                    else {
                        break;
                    };
                    let (dom, dom2) = (self.eval(env, dom), self.eval(other, dom2));
                    if !self.eq(cx, SORT, dom, dom2) {
                        return Done(false);
                    }
                    let x = self.bound(&mut cx, dom);
                    self.slot(env.top).set(x.0);
                    self.slot(other.top).set(x.0);
                    (env.top, other.top, t, u) = (env.top + 1, other.top + 1, cod, cod2);
                }
                let (a, b) = (self.eval(env, t), self.eval(other, u));
                judge(cx, SORT, a, b)
            }
            Kind::RecTy => {
                let mut earlier = Vec::new();
                Done(
                    self.labels(a) == self.labels(b)
                        && (0..self.tele(a, FIELDS).len()).all(|k| {
                            let [p, q] =
                                [a, b].map(|v| self.entry_type(v, FIELDS, k, |_, j| earlier[j]));
                            let equal = self.eq(cx, SORT, p, q);
                            earlier.push(self.bound(&mut cx, p));
                            equal
                        }),
                )
            }
            Kind::Ext => {
                let dims = self.bound_dims(&mut cx, a);
                if !matches!(self.terms.node(Tm(self.aux(b))), Node::Ext(n, ..) if n as usize == dims.len())
                {
                    return Done(false);
                }
                let (family, other) = (self.family(a, dims), self.family(b, dims));
                let [p, q] = [a, b].map(|v| self.boundary(v, dims));
                Done(self.eq(cx, SORT, family, other) && self.cover(cx, family, p, q, false))
            }
            Kind::Sub => Done(
                self.eq(cx, SORT, x.get(0), y.get(0))
                    && self.cover(cx, x.get(0), x.from(1), y.from(1), false),
            ),
            Kind::ProofSort => Done(self.equivalent(x.get(0), y.get(0))),
            Kind::V => Done(self.v_types(cx, x, y)),
            Kind::HComType | Kind::FHCom => Done(self.composites(cx, x, y)),
            Kind::FCoe => self.coercions(cx, x, y),
            Kind::PathCon => {
                let ((_, x, r), (_, y, s)) = (self.path_parts(a), self.path_parts(b));
                match self.aux(a) == self.aux(b) && self.one_instance(a, b) && r.same(s) {
                    true => self.fields(cx, j.ty, crate::globals::ConId(self.aux(a)), x, y),
                    false => Done(false),
                }
            }
            _ => Done(false),
        }
    }

    fn fields(&mut self, cx: Cx, ty: Ty, c: crate::globals::ConId, x: Run<'h>, y: Run<'h>) -> Step {
        let con = self.g.con(c);
        let recs = &self.data_decl(con.data).info().cons[con.at as usize].recs;
        self.entries_equal(cx, ty, (con.at, Some(con.data)), x, y, |k| {
            recs[k].as_ref().is_some_and(|r| r.doms == 0)
        })
    }

    /// [i, A, B, e]
    fn v_types(&mut self, cx: Cx, x: Run<'h>, y: Run<'h>) -> bool {
        let face = self.cof_eq(x.get(0), Val::ZERO);
        let parts = [x.get(1), y.get(1), x.get(3), y.get(3), x.get(2)];
        x.get(0) == y.get(0)
            && self.eq(cx, SORT, x.get(2), y.get(2))
            && self.under_each(face, parts, |m, [a, a2, e, e2, b]| {
                let [a, a2, e, e2] = [a, a2, e, e2].map(|v| m.app(v, Val::STAR));
                let equiv = m.equiv_type(a, b);
                m.eq(cx, SORT, a, a2) && m.eq_at(cx, equiv, e, e2)
            })
    }

    /// [r, s, line, argument]
    fn coercions(&mut self, cx: Cx, x: Run<'h>, y: Run<'h>) -> Step {
        let mut inner = cx;
        let z = self.bound(&mut inner, Val::INTERVAL);
        if !x.to(2).same(y.to(2)) {
            return Done(false);
        }
        let (p, q) = (self.app(x.get(2), z), self.app(y.get(2), z));
        if !self.eq(inner, SORT, p, q) {
            return Done(false);
        }
        let start = self.app(x.get(2), x.get(0));
        self.next(cx, How::Given(start), x.get(3), y.get(3))
    }

    /// [r, s, type, cap, tubes…]
    fn composites(&mut self, cx: Cx, x: Run<'h>, y: Run<'h>) -> bool {
        x.to(2).same(y.to(2))
            && self.eq(cx, SORT, x.get(2), y.get(2))
            && self.eq_at(cx, x.get(2), x.get(3), y.get(3))
            && self.cover(cx, x.get(2), x.from(4), y.from(4), true)
    }

    /// Two systems are equal when their faces cover the same and, under each clause, the components that hold there
    /// agree. `lines`: they take a dimension, else the proof. With no type they are types.
    fn cover(&mut self, mut cx: Cx, ty: Val, x: Run<'h>, y: Run<'h>, lines: bool) -> bool {
        self.meter.words(x.len());
        if x.same(y) && !cfg!(antt_plain_way) {
            return true;
        }
        let (region, other) = (
            self.cof_any(x.iter().step_by(2)),
            self.cof_any(y.iter().step_by(2)),
        );
        let arg = if lines {
            self.bound(&mut cx, Val::INTERVAL)
        } else {
            Val::STAR
        };
        self.equivalent(region, other)
            && self.clauses(region).all(|s| {
                let [u, v] = [x, y].map(|system| {
                    let live = system
                        .iter()
                        .step_by(2)
                        .position(|c| self.holds_under(c, s));
                    let body = self.subst(system.get(2 * live.expect("a face holds") + 1), s);
                    self.app(body, arg)
                });
                match ty {
                    Val::NONE => self.eq(cx, SORT, u, v),
                    _ => {
                        let ty = self.subst(ty, s);
                        self.eq_at(cx, ty, u, v)
                    }
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{globals::Globals, machine::Memory};

    #[test]
    #[cfg(all(target_pointer_width = "64", not(antt_plain_way)))]
    #[cfg_attr(windows, ignore = "no heap passes 32 GiB there, and this takes 75")]
    fn objects_past_32_bits_are_told_from_those_below() {
        let (g, memory) = (Globals::new(1 << 16), Memory::new(1 << 33).expect("room"));
        let mut m = Machine::new(&g, &memory);
        m.begin(u64::MAX, u64::MAX, 0);
        let con = |m: &mut Machine, n| m.mk(Kind::Con, 0, [Val::nat(n)]);
        let [_, a, b] = [0, 1, 2].map(|n| con(&mut m, n));
        m.note_yes(a, b, UNTYPED);
        m.zeros_unwritten((1 << 32) - 3);
        let c = con(&mut m, 3);
        assert_eq!((a.offset() % 2, c.offset() - b.offset()), (1, 1 << 32));
        assert!(m.was_yes(a, b).is_some() && m.was_yes(a, c).is_none());
        let over = m.mk(Kind::Con, 0, [c]);
        assert!(con(&mut m, 3) == c && m.mk(Kind::Con, 0, [c]) == over && m.part(over, 0) == c);
        m.note_yes(c, a, UNTYPED);
        assert!(m.was_yes(c, a).is_some() && m.was_yes(b, a).is_none());
    }

    #[test]
    fn a_full_room_begins_the_other_runs_if_it_is_the_last() {
        let (g, memory) = (Globals::new(1 << 16), Memory::new(1 << 20).expect("room"));
        let mut m = Machine::new(&g, &memory);
        for (last, wanted) in [(false, 1), (true, 3)] {
            let mut runs = 0;
            let said: (Result<(), _>, _) = m.in_some_way(last, |m| {
                (m.conv.marked, m.conv.resumed, runs) = (true, true, runs + 1);
                Err(Limit::Memory)
            });
            assert!(said.0.is_err() && runs == wanted);
        }
    }
}
