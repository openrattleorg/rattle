// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What a tactic works with: the machine of its task, the call's context, and what it may ask beside.
//! Values are asked of the machine itself: `tc.m.view`, `force`, `open`, `step`, `to_call`, `conv`, `type_of`, `quote`,
//! `eval_in`, `assume`, `define`, `under`.

use crate::no::{Class, Fields, No, Part, Res};
use crate::task::with_levels;
use antt_refiner::Solver;
use antt_tree::call::{Around, Follows, For, Stands, Terms};
use antt_tree::finding::Kind;
use antt_tree::ids;
use antt_tree::looks::Looks;
use antt_tree::rows::{Implicit, Kernel, Row};
use antt_tree::syntax::TmId;
use antt_tree::{Place, Tree};
use antt_values::{
    At, BlankId, ConId, Cx, DataId, DefId, FIRST_BLANK, Level, Machine, Name, Node, RecId, Sort,
    Tm, Val, View, Writer,
};

/// No context is so deep: variables from here on stand in none.
pub const RIGID: u32 = 1 << 30;
/// The units of the machine's meter in one step.
pub(crate) const UNITS: u64 = 5;
/// By how many steps a call may move its ceiling for work that it does a second time.
const MORE: u64 = 1_000_000;

pub struct Tc<'a, 'h> {
    pub m: &'a mut Machine<'h>,
    /// where the call stands
    pub cx: Cx,
    /// the same, also while one tactic works for another under binders
    pub(crate) of_the_call: Cx,
    /// the depth to which the call has gone under its goal's binders before it took its list
    pub entered: u32,
    /// `NONE` in a shape that states its type
    pub goal: Val,
    /// the whole call, and the tactic's name in it
    pub at: Place,
    pub name_at: Place,
    /// as given, or else by default
    pub options: Vec<u64>,
    pub stands: Stands,
    /// the call begins with `only`, and some variable stands around it
    pub by_its_list_alone: bool,
    /// the levels of the hypotheses, in their order; a tactic adds those of the goal's binders that it enters.
    /// To be read after [`Tc::needs_the_hypotheses`].
    pub reach: Vec<u32>,
    /// the same, were there no `only`
    pub written: Vec<u32>,
    /// the variables of the text, each with its level
    pub bound: &'a [(antt_tree::syntax::Var, Option<u32>)],
    /// of each entry
    pub names: Vec<Name>,
    pub entries: &'a [antt_tree::call::Entry],
    pub placed: &'a [(u32, u32)],
    /// the definitions of the declaration in hand: `where`-bound functions and what a block shares
    pub locals: Vec<DefId>,
    pub local_names: Vec<&'a str>,
    pub local_rows: &'a [antt_tree::call::Local],
    /// what is open outside the call: the first blanks
    pub open: &'a [antt_tree::call::Open],
    pub(crate) made: antt_values::Map<DefId, crate::calls::Made>,
    pub(crate) clauses: crate::clauses::Clauses,
    /// `rw` seeks the places of its last equation: no search follows that may need what this one passes by
    pub reads_texts: bool,
    pub(crate) ways: crate::calls::Ways,
    pub(crate) unchanged: antt_values::Map<(Tm, u32), Val>,
    pub tree: &'a Tree,
    pub looks: &'a dyn Looks,
    pub(crate) around: &'a mut dyn Around,
    pub(crate) solver: Solver,
    /// the first level parameter that is no parameter of the declaration, nor open outside
    pub first_pattern: u32,
    /// how many level parameters the declaration has, and how many levels are open outside the call
    pub outside: (u32, u32),
    pub(crate) pattern_bounds: Vec<(u32, Level)>,
    pub(crate) rigid: u32,
    pub(crate) look_ups: u64,
    pub(crate) looked_up: antt_values::Map<Tm, Option<Val>>,
    /// a look-up that has not been made yet finds nothing
    pub(crate) asks_nothing_new: bool,
    /// by a round of `simp` over its goal
    pub refused_a_line: bool,
    /// of definitions and records, which of their first arguments stand in `⦃ ⦄`
    pub(crate) brackets: antt_values::Map<u32, u64>,
    pub matcher: crate::matcher::State,
    pub(crate) normals: crate::written::Written,
    pub(crate) rests: Vec<(TmId, Option<Val>)>,
    pub(crate) dropped: Vec<(TmId, Tm, Val)>,
    pub(crate) replaced: Vec<(TmId, Tm, Tm)>,
    pub notes: Vec<(Place, &'static str, Fields)>,
    /// what is dropped unless it stands in what the tactic gives
    pub(crate) asked: Vec<(TmId, Tm, Val)>,
    /// a data type whose derived definitions were wanted, and were refused when it was declared
    pub underived: Option<(DataId, u32)>,
    /// this run seeks advice
    pub(crate) advice: bool,
    /// and an earlier run has given the refusal
    pub is_refused: bool,
    /// advice was wanted, and is left to another run
    pub(crate) unadvised: std::cell::Cell<bool>,
    /// a last try was left out, since the call is brief or has a second course to come
    pub(crate) left_out: std::cell::Cell<bool>,
    /// a step was broken off at a bound
    pub met_a_bound: bool,
    /// [`crate::Code::tries_again`]
    pub(crate) tries_again: bool,
    pub(crate) unchecked: bool,
    /// in [`Tc::by_spelling`]
    pub(crate) spells: bool,
    /// what [`Tc::allows_more`] has allowed
    pub(crate) allowed: u64,
    pub(crate) told_what_is_open: bool,
    pub(crate) hovered: Option<(&'static str, Fields)>,
    /// the entries at blanks, by their texts and first numbers
    pub(crate) opened: Vec<((TmId, u32, u32), crate::list::Opened)>,
    /// those that have not been settled for the last time
    pub(crate) unsettled: Vec<(TmId, Vec<(BlankId, For)>, Vec<Level>)>,
    /// for an editor: see `Around::was_read_as`
    pub(crate) read_as: Vec<(TmId, u32, Tm, Val)>,
    /// the number by which an answer names each of their blanks
    pub numbers: Vec<(BlankId, u32)>,
    pub(crate) level_numbers: Vec<(u32, u32)>,
    /// what the other blanks of the task stand for, for words
    pub(crate) origins: Vec<(BlankId, Fields)>,
    pub(crate) level_origins: Vec<(u32, (antt_tree::Item, Place, u32))>,
    /// the count of steps at which the nearest ceiling stands that is the call's, or that it has set
    pub(crate) ceiling: u64,
    /// In a second course: the steps that the call asks for, and the default. [`Tc::steps`] then counts fewer steps by that ratio, so each
    /// share of steps goes further.
    pub(crate) stretch: Option<[u64; 2]>,
    /// what it is deciding, as a form, for a call that breaks off
    pub doing: Part,
    pub(crate) refused: Option<Box<No>>,
    /// what is told if a rest is refused
    pub later: Vec<(antt_tree::call::Remark, (Place, &'static str, Fields))>,
}

/// [`Tc::within`], for whoever holds the `Tc`.
pub fn within<'a, 'h: 'a, S, T>(
    holder: &mut S,
    tc: impl Fn(&mut S) -> &mut Tc<'a, 'h>,
    steps: u64,
    work: impl FnOnce(&mut S) -> T,
) -> Option<T> {
    let (doing, notes) = (tc(holder).doing.clone(), tc(holder).notes.len());
    let done = up_to(holder, &tc, (steps, false), work);
    tc(holder).doing = doing;
    if done.is_none() {
        tc(holder).notes.truncate(notes);
    }
    done
}

/// [`within`], but [`Tc::doing`] stays as the work left it; if it is the `whole` call's, so does its refusal.
pub fn up_to<'a, 'h: 'a, S, T>(
    holder: &mut S,
    tc: &impl Fn(&mut S) -> &mut Tc<'a, 'h>,
    (steps, whole): (u64, bool),
    work: impl FnOnce(&mut S) -> T,
) -> Option<T> {
    let refused = tc(holder).refused.take();
    let (around, now) = (tc(holder).ceiling, tc(holder).charged());
    tc(holder).ceiling = around.min(now.saturating_add(steps));
    let units = tc(holder).more(steps).saturating_mul(UNITS);
    let (narrowed, roads) = (
        tc(holder).m.narrow(units),
        tc(holder).matcher.other_roads.on,
    );
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(holder)));
    tc(holder).matcher.other_roads.on &= roads || result.is_ok();
    if !whole {
        tc(holder).refused = refused;
    }
    let done = tc(holder).m.widen(narrowed, result);
    tc(holder).ceiling = around;
    tc(holder).met_a_bound |= done.is_none();
    done
}

/// What `work` gives, unless it nests deeper than a call may.
pub fn not_too_deep<'a, 'h: 'a, S, T>(
    holder: &mut S,
    tc: impl Fn(&mut S) -> &mut Tc<'a, 'h>,
    work: impl FnOnce(&mut S) -> T,
) -> Option<T> {
    let (around, narrowed) = (tc(holder).ceiling, tc(holder).m.narrow(u64::MAX));
    let roads = tc(holder).matcher.other_roads.on;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(holder)));
    tc(holder).matcher.other_roads.on &= roads || result.is_ok();
    let too_deep = |it: &Box<dyn std::any::Any + Send>| {
        it.downcast_ref() == Some(&antt_values::Limit::Nesting)
    };
    let gives_up = result.as_ref().err().is_some_and(too_deep);
    tc(holder).ceiling = around;
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        tc(holder).m.widen(narrowed, result)
    }));
    done.unwrap_or_else(|it| {
        if gives_up {
            None
        } else {
            std::panic::resume_unwind(it)
        }
    })
}

impl<'a, 'h> Tc<'a, 'h> {
    // Terms and types.

    pub fn mk(&mut self, node: Node<'_>) -> Tm {
        self.m.out().mk(node)
    }

    /// Whether the entry of this level was handed over. If not, nothing names it, and its type has no term and equals no other.
    pub fn in_sight(&self, level: u32) -> bool {
        (self.entries.get(level as usize)).is_none_or(|it| it.ty.is_some())
    }

    /// The variable of this level, as a term of `cx`.
    pub fn var(&mut self, cx: Cx, level: u32) -> Tm {
        self.m.out().var(cx.depth - 1 - level)
    }

    pub fn app(&mut self, f: Tm, args: &[Tm]) -> Tm {
        if args.is_empty() {
            f
        } else {
            self.m.out().app(f, args)
        }
    }

    pub fn def(&mut self, d: DefId, levels: &[Level]) -> Tm {
        let levels = self.m.levels(levels);
        self.m.reference(Node::Def(d, levels))
    }

    /// The kernel's typing, in `cx`. `Err`: the kind of its refusal.
    pub fn check(&mut self, cx: Cx, t: Tm, ty: Val) -> Result<(), &'static str> {
        self.typing(cx, t, |m| m.check_in(cx, t, ty))
    }

    /// What `work` gives if [`Tc::check`], [`Tc::infer`] and [`Tc::sort`] compare terms as the task does, which tells two elements of an
    /// empty type apart by how they are written. To the kernel they are equal.
    pub fn by_spelling<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> T {
        let outer = std::mem::replace(&mut self.spells, true);
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(self)));
        self.spells = outer;
        done.unwrap_or_else(|it| std::panic::resume_unwind(it))
    }

    fn typing<T>(
        &mut self,
        cx: Cx,
        t: Tm,
        ask: impl FnOnce(&mut Machine<'h>) -> Result<T, antt_values::limit::No>,
    ) -> Result<T, &'static str> {
        self.typed(cx, t)?;
        // (if `ask` unwinds, `Machine::stopped` puts the flag back)
        let outer = self.m.reads_empty_types;
        self.m.reads_empty_types &= self.spells;
        let it = ask(self.m);
        self.m.reads_empty_types = outer;
        it.map_err(|no| no.0)
    }

    /// Whether the term is a proof of the call's goal. The kernel itself is asked, if nothing is open: its check may be long,
    /// and is no work of the call's.
    pub fn check_the_proof(&mut self, t: Tm) -> Result<(), &'static str> {
        self.typed(self.cx, t)?;
        let closed = self.m.open_blanks() == [0; 2];
        let t = if closed { self.m.zonk(self.cx, t) } else { t };
        let asked = closed.then(|| self.written_down(&[Some(t)]));
        match asked.and_then(|it| self.around.holds(&it)) {
            Some(holds) => holds.then_some(()).ok_or("TypeMismatch"),
            None => self.check_what_is_made(self.cx, t, self.goal),
        }
    }

    /// The same as `check`, by the kernel's rule also in [`Tc::by_spelling`].
    pub fn check_what_is_made(&mut self, cx: Cx, t: Tm, ty: Val) -> Result<(), &'static str> {
        let outer = std::mem::take(&mut self.m.reads_empty_types);
        let it = self.check(cx, t, ty);
        self.m.reads_empty_types = outer;
        it
    }

    pub fn infer(&mut self, cx: Cx, t: Tm) -> Result<Val, &'static str> {
        self.typing(cx, t, |m| m.infer_in(cx, t))
    }

    /// It names no variable that was bound at no type (`NONE`).
    fn typed(&self, cx: Cx, t: Tm) -> Result<(), &'static str> {
        let untyped = |l| {
            self.m.type_at(cx, l) == Val::NONE
                && self.m.terms.mentions(t, cx.depth - 1 - l, cx.depth - l)
        };
        let first = cx.depth.saturating_sub(self.m.terms.loose(t));
        if (first.max(self.cx.depth)..cx.depth).any(untyped) {
            Err("TypeMismatch")
        } else {
            Ok(())
        }
    }

    /// Of a term that is to be a type.
    pub fn sort(&mut self, cx: Cx, t: Tm) -> Result<Sort, &'static str> {
        self.typing(cx, t, |m| m.sort_in(cx, t))
    }

    /// A variable that stands in no context: a pattern's, or what stands for a proof to be found.
    pub fn rigid(&mut self, ty: Val) -> (u32, Val) {
        self.rigid += 1;
        let level = RIGID + self.rigid - 1;
        (level, self.m.var(level as usize, ty))
    }

    /// The level of the next variable that `rigid` makes.
    pub fn next_rigid(&self) -> u32 {
        RIGID + self.rigid
    }

    /// Whether the blank stands in the context in hand, or in a front of it.
    pub fn is_of_the_call(&self, b: BlankId) -> bool {
        self.m.is_made_from(self.cx, self.m.row(b).cx)
    }

    /// Whether the constructor is of the declaration of this type, which is in head form.
    pub fn builds(&self, c: ConId, ty: Val) -> bool {
        matches!(self.m.view(ty), View::Data(d, ..) if d == self.m.con_ref(c).data)
    }

    /// Whether this parameter of a pattern has a least value.
    pub fn has_a_bound(&self, p: u32) -> bool {
        self.pattern_bounds.iter().any(|it| it.0 == p)
    }

    /// The parameter that stands for a lemma's level number `j` while it is matched.
    pub fn pattern_level(&self, j: u32) -> u32 {
        let p = self.first_pattern + j;
        if p >= antt_tree::call::NAMED_LEVELS {
            antt_values::limit::limit(antt_values::Limit::Ids)
        }
        p
    }

    /// Whether it assumes a symbol, or something of the call's own dimensions.
    pub fn assumes_of_the_call(&self, s: antt_values::Subst) -> bool {
        self.m.held_by(s) != antt_values::Held::NONE
            || self.m.entries(s).any(|it| it.0 < self.cx.depth)
    }

    // Items. Each look records its read.

    /// A definition of the prelude by its whole name.
    pub fn built_in(&mut self, whole: &str) -> Option<DefId> {
        Some(self.m.def_id(self.looks.built_in(whole)?))
    }

    pub fn sort_id(&mut self, s: ids::Sort) -> (DataId, u32) {
        (self.m.data_id(s.data), s.sort)
    }

    pub fn row_of_def(&self, d: DefId) -> Option<&'a Row> {
        let looks = self.looks;
        Some(looks.row(looks.row_of(Kernel::Def(self.m.outer_id(d.0).1))?))
    }

    /// Whether argument `k` of this head, one of the first 64, stands in `⦃ ⦄`.
    pub fn in_brackets(&mut self, head: Val, k: usize) -> bool {
        use antt_values::Kind::{Call, Op, Record, RecordPart, Rigid};
        let of = match self.m.kind_of(head) {
            Some(Rigid | Call | Op) => Kernel::Def,
            Some(Record | RecordPart) => Kernel::Record,
            _ => return false,
        };
        let (item, looks) = (self.m.aux(head), self.looks);
        let marks = *self.brackets.entry(item).or_insert_with(|| {
            let row = looks.row_of(of(self.m.outer_id(item).1));
            let marks = row.iter().flat_map(|&it| &looks.row(it).telescope);
            let marked = |it: &Option<Implicit>| it.as_ref().is_some_and(|it| it.instance);
            (marks.take(64).zip(0..)).fold(0, |all, (it, k)| all | u64::from(marked(it)) << k)
        });
        marks >> k & 1 == 1
    }

    /// The whole name of a definition, data type or record.
    pub fn name_of(&self, item: u32) -> &'a str {
        let (table, id) = self.m.outer_id(item);
        let table = [ids::Table::Def, ids::Table::Data, ids::Table::Record][usize::from(table)];
        self.looks.name_of(ids::Ref(table, id))
    }

    pub fn local_name(&self, d: DefId) -> Option<&'a str> {
        Some(self.local_names[self.locals.iter().position(|&it| it == d)?])
    }

    /// The call's author could not write this field.
    pub fn field_hidden(&self, r: RecId, k: u32) -> bool {
        self.looks.field_is_hidden(self.m.outer_id(r.0).1, k)
    }

    /// The record opens this field for the call's author.
    pub fn looks_through(&self, r: RecId, k: u32) -> bool {
        self.looks.looks_through(self.m.outer_id(r.0).1, k, None)
    }

    pub fn unfolds_here(&mut self, d: DefId) -> bool {
        match self.is_sealed(d) {
            true => self.m.unfolds(d, self.cx.held()),
            false => !self.looks.is_an_axiom(self.m.outer_id(d.0).1),
        }
    }

    pub fn is_sealed(&mut self, d: DefId) -> bool {
        self.m.is_sealed(d)
    }

    /// Of a sealed constant, the definition that holds its body.
    pub fn holder(&mut self, d: DefId) -> Option<DefId> {
        let ty = self.m.declared_type(d);
        let Node::Sub(_, _, u) = self.m.node(ty) else {
            return None;
        };
        let head = self.m.terms.head_of(u);
        (self.is_sealed(d).then(|| self.m.terms.def(head)).flatten()).map(|it| it.0)
    }

    // Steps.

    pub fn steps(&self) -> u64 {
        self.as_measured(self.m.meter.spent() / UNITS)
    }

    /// What a ceiling is held against: the steps, and what the meter charges to allowances alone.
    pub(crate) fn charged(&self) -> u64 {
        self.as_measured((self.m.meter.spent() + self.m.meter.tolls()) / UNITS)
    }

    /// The ceiling and the limit move out by these steps, which were taken in vain.
    pub fn gives_back(&mut self, steps: u64) {
        let (units, [left, aside, whole, done]) = (self.more(steps) * UNITS, self.m.meter.apart());
        self.m
            .meter
            .back([left + units, aside, whole, done.saturating_sub(units)]);
        self.ceiling = self.ceiling.saturating_add(steps);
    }

    /// The ceiling and the allowances that are running move out by these steps, up to [`MORE`] in a call; the limit stays. By how many.
    pub fn allows_more(&mut self, steps: u64) -> u64 {
        let steps = steps.min(MORE - self.allowed);
        self.allowed += steps;
        let (units, [left, aside, whole, done]) = (self.more(steps) * UNITS, self.m.meter.apart());
        (self.m.meter).back([left + units, aside, whole, done]);
        self.ceiling = self.ceiling.saturating_add(steps);
        steps
    }

    /// Counts work of the tactic's own.
    pub fn spend(&mut self, steps: u64) {
        self.m.meter.tick(steps * UNITS);
    }

    /// What [`Tc::spend`] adds to [`Tc::steps`], rounded down.
    pub fn as_measured(&self, steps: u64) -> u64 {
        (self.stretch).map_or(steps, |[asked, usual]| steps.saturating_mul(usual) / asked)
    }

    /// A count, raised as far as the call asks; of a number of [`Tc::steps`], what the work really took.
    pub fn more(&self, count: u64) -> u64 {
        (self.stretch).map_or(count, |[asked, usual]| count.saturating_mul(asked) / usual)
    }

    /// What `work` gives within so many steps. It may be broken off anywhere, so it must solve nothing.
    pub fn within<T>(&mut self, steps: u64, work: impl FnOnce(&mut Self) -> T) -> Option<T> {
        within(self, |tc| tc, steps, work)
    }

    /// A step that the call can do without: it is broken off at [`Tc::for_a_step`], or where it nests too deep.
    pub fn a_later_step<T>(&mut self, steps: u64, work: impl FnOnce(&mut Self) -> T) -> Option<T> {
        let (steps, doing, notes) = (self.for_a_step(steps), self.doing.clone(), self.notes.len());
        let done = not_too_deep(self, |tc| tc, |tc| tc.within(steps, work));
        self.doing = doing;
        if done.is_none() {
            self.notes.truncate(notes);
            self.matcher.cut_short.set(true);
        }
        done?
    }

    /// [`Tc::within`], leaving `met_a_bound` as it was.
    pub fn a_look<T>(&mut self, steps: u64, work: impl FnOnce(&mut Self) -> T) -> Option<T> {
        let (cut, done) = (self.met_a_bound, self.within(steps, work));
        self.met_a_bound = cut;
        done
    }

    /// A look that chooses nothing: broken off, it bars no last attempt.
    pub fn to_spare_work<T>(&mut self, steps: u64, work: impl FnOnce(&mut Self) -> T) -> Option<T> {
        let done = self.a_look(steps, work);
        (self.matcher.spared_less).update(|was| was || done.is_none());
        done
    }

    /// The work of the whole call, which is refused if it takes more steps than `ceiling`.
    pub fn under_the_ceiling<T>(
        &mut self,
        ceiling: u64,
        work: impl FnOnce(&mut Self) -> Res<T>,
    ) -> Res<T> {
        let done = up_to(self, &|tc| tc, (ceiling, true), work);
        done.unwrap_or_else(|| {
            Err((self.without_words()).unwrap_or_else(|| crate::task::broke_off(self, ceiling)))
        })
    }

    /// The refusal for whose words the work was broken off.
    pub(crate) fn without_words(&mut self) -> Option<Box<No>> {
        Some(self.refused.take()?.with("@untold", Part::Flag(true)))
    }

    /// The steps that are left under that ceiling. A call that sizes or leaves out a try goes by this; if the run's limit comes
    /// first, that is met and told.
    pub fn room(&self) -> u64 {
        self.ceiling.saturating_sub(self.charged())
    }

    /// The call asks for fewer steps, or the run's limit comes first, by more than a tenth.
    pub fn has_less_room(&self) -> bool {
        self.as_measured(self.m.meter.left() / UNITS) < self.room() / 10 * 9
    }

    /// The step count at which the call is stopped.
    pub fn ceiling(&self) -> u64 {
        self.ceiling
    }

    /// What a step may take that the call can do without: a sixteenth of the room is kept, so that it can still go on or tell its refusal.
    pub fn for_a_step(&self, steps: u64) -> u64 {
        steps.min(self.room() - self.room().div_ceil(16))
    }

    // The text.

    /// The text is to be checked against `ty`, or the goal, after the task.
    /// The call's term is built under one more variable for each rest, which is the term given: shift what was made before by one.
    pub fn rest(&mut self, text: TmId, ty: Option<Val>) -> Tm {
        self.rests.push((text, ty));
        self.m.out().var(0)
    }

    /// The text, checked now against `ty`. The core puts the term to the kernel, so it need not stand in what the tactic gives.
    pub fn checked(&mut self, text: TmId, ty: Val) -> Res<Tm> {
        let (stated, (_, levels)) = (self.m.quote(self.cx, ty), self.outside);
        let own = |it: &Result<BlankId, u32>| match *it {
            Ok(b) => b.0 as usize >= self.open.len(),
            Err(p) => p >= FIRST_BLANK + levels,
        };
        let mut open = Vec::new();
        (self.m).every_open_in_term(stated, &mut Default::default(), &mut open);
        if let Some(open) = open.into_iter().find(own) {
            let (at, code) = (
                self.tree.at(text),
                "the type that this term is checked against still has unknowns; state it",
            );
            return Err(No::in_words(at, code).about(open));
        }
        let stated = self.written_down(&[Some(stated)]);
        let kept = || No::new(Kind::CannotInfer, Class::Kept, "", self.at);
        let term = self.around.check(text, &stated).ok_or_else(kept)?;
        let term = self.read_in(&term)[0].expect("a term");
        Ok(term)
    }

    /// A term that was read and does not stand in what the tactic gives.
    pub fn dropped(&mut self, text: TmId, term: Tm, ty: Val) {
        self.dropped.push((text, term, ty));
    }

    /// As `dropped`, unless the term stands in the tactic's answer.
    pub fn dropped_unless_kept(&mut self, text: TmId, term: Tm, ty: Val) {
        self.asked.push((text, term, ty));
    }

    /// A term that was read, and for which another stands: the kernel is asked whether the two are equal, as they are written.
    pub fn replaced(&mut self, text: TmId, [term, by]: [Tm; 2], ty: Val) {
        let family = self.m.quote(self.cx, ty);
        let [family, constant] = [family, term].map(|t| self.m.shift(t, 1));
        let (path, equal) = (self.path(constant), self.path_type(family, term, by));
        self.replaced.push((text, path, equal));
    }

    /// Whether the check of the proof may be left to the kernel; a yes is noted. If the kernel refuses, that stands, so a tactic that has
    /// another term to try asks [`Tc::check_the_proof`] in place of this.
    pub fn leaves_the_check(&mut self) -> bool {
        let leaves = self.stands.unread
            && !(self.stands.tried || self.stands.in_a_try || self.read_by_others())
            && self.m.open_blanks() == [0; 2];
        self.unchecked |= leaves;
        leaves
    }

    /// The variable of this level is a `let` whose value is, or holds, a hole or a term that waits.
    pub fn has_a_value_to_come(&self, level: u32) -> bool {
        level < self.of_the_call.depth && self.around.has_a_value_to_come(level)
    }

    /// In a signature, or in the body of an `abbrev`.
    pub fn read_by_others(&self) -> bool {
        self.stands.signature || self.stands.abbrev
    }

    /// It asks for fewer steps than the default. Then the tries that come last, and seldom serve, are left out.
    pub fn is_brief(&self) -> bool {
        self.stands.follows.any(Follows::A_WORD)
    }

    /// The same, where such a try is due; the refusal tells of it.
    pub fn leaves_out_a_try(&self) -> bool {
        self.left_out.update(|was| was || self.is_brief());
        self.is_brief()
    }

    /// A second course is to come, where such a try is due. That course makes it, unless the goal fails or the core has moved.
    pub fn puts_off_a_try(&self) -> bool {
        let more = self.stands.follows.any(Follows::MORE_STEPS);
        self.left_out.update(|was| was || more);
        more
    }

    /// Whether such a try is due. In a brief call none is, but it is asked for the words of a no that is told.
    pub fn unless_brief(&mut self, due: impl FnOnce(&mut Self) -> bool) -> bool {
        if !self.is_brief() {
            return due(self);
        }
        if !(self.may_be_passed_over() || self.left_out.get()) {
            self.stands.follows.0 &= !Follows::A_WORD;
            let due = self.for_words(due);
            self.stands.follows.0 |= Follows::A_WORD;
            self.left_out.set(due);
        }
        false
    }

    /// For words alone: a no of this run may be gone past untold.
    pub fn may_be_passed_over(&self) -> bool {
        (self.stands.tried || self.stands.in_a_try) && !self.advice
    }

    /// What may follow a no, as things stand now.
    pub fn follows(&self) -> Follows {
        Follows(self.stands.follows.0 | self.around.follows().0)
    }

    /// It is not brief, no second course or reading follows, and nothing is open for which the call may yet wait.
    pub fn has_the_last_word(&self) -> bool {
        use Follows as F;
        !(self.stands.follows.any(F::A_SOLUTION)
            || self.puts_off_a_try()
            || self.leaves_out_a_try())
            && !self.follows().any(F::A_READING)
    }

    /// The no of the tactic that is called next is the call's. It counts only of a tactic that goes by the hypotheses.
    pub fn hands_the_call_on(&mut self) -> &mut Self {
        self.stands.follows.0 &= !Follows::THE_HOST;
        self
    }

    /// [`crate::Code::tries_again`]
    pub fn tries_again(&self) -> bool {
        self.tries_again
    }

    /// The call is the text's own, and nothing follows its no. What is known without asking is looked at first.
    pub fn may_try_again(&self) -> bool {
        let more = !(Follows::THE_HOST | Follows::A_WORD | Follows::MORE_STEPS);
        let may = self.tries_again && !self.stands.follows.any(more);
        may && !(self.puts_off_a_try() || self.leaves_out_a_try() || self.follows().any(more))
    }

    /// A last attempt chooses no value by a count: nothing was cut short, or the call has to close this goal, which is a statement.
    pub fn may_answer_last(&mut self, closes: Option<Val>) -> bool {
        !(self.met_a_bound || self.matcher.cut_short.get())
            || closes.is_some_and(|it| self.is_a_statement(self.cx, it))
    }

    /// Something is open around the call, for which it may come to wait.
    pub fn may_wait(&self) -> bool {
        self.stands.follows.any(Follows::A_SOLUTION) || self.around.bars_the_hypotheses()
    }

    /// Nothing at all follows a no.
    pub fn a_no_stands(&self) -> bool {
        self.follows() == Follows::default()
    }

    /// From here on any two elements of an empty type are equal, if that is new, may matter, and a no would stand.
    pub fn turns_to_eta(&mut self) -> bool {
        self.m.has_met_an_empty_type()
            && self.has_the_last_word()
            && std::mem::take(&mut self.m.reads_empty_types)
    }

    pub fn note(&mut self, at: Place, code: &'static str, fields: Fields) {
        self.notes.push((at, code, fields));
    }

    /// Notes the call's refusal. It stands if the work for its words meets the call's ceiling or nests too deep; a limit of the run ends the task.
    pub fn has_refused(&mut self, no: &No) {
        self.refused = Some(Box::new(no.clone()));
    }

    pub fn has_a_hole(&self) -> bool {
        self.around.has_a_hole()
    }

    /// Whether advice that takes more tries is sought in this run. If it is wanted and this is not the run, another run is asked for.
    pub fn advises(&self) -> bool {
        let wanted = self.around.advises();
        self.unadvised.update(|it| it || wanted && !self.advice);
        wanted && self.advice
    }

    /// Whether a no of this run may be the one that is told. Unlike `is_the_last_run`, it doesn't ask for another run.
    pub fn is_told(&self) -> bool {
        !self.is_brief() && self.has_the_last_word() || self.advice
    }

    /// Asks for the run that seeks advice, unless this is it. Whether it is.
    pub fn is_the_last_run(&self) -> bool {
        self.unadvised.update(|it| it || !self.advice);
        self.advice
    }

    /// Whether this run is the one that seeks advice.
    pub fn seeks_advice(&self) -> bool {
        self.advice
    }

    /// Ends the task if the hypotheses were not handed over: the call is then made again with them. To be called before they are read.
    pub fn needs_the_hypotheses(&self) {
        if !self.around.hands_the_hypotheses() {
            antt_values::limit::limit(antt_values::Limit::Body)
        }
    }

    /// Ends the task if it is to be made again with more types.
    fn ends_for_a_type(&self) {
        if self.around.begins_anew(self.m.meter.steps()) {
            antt_values::limit::limit(antt_values::Limit::Body)
        }
    }

    /// What an editor shows at the tactic's name.
    pub fn hover(&mut self, code: &'static str, fields: impl FnOnce(&mut Self) -> Fields) {
        if self.around.hovers() {
            let fields = |tc: &mut Self| tc.for_an_editor(fields);
            let fields = Machine::with_terms_for_nothing(self, |tc| tc.m, fields);
            self.hovered = fields.map(|it| (code, it));
        }
    }

    /// Work whose steps are not the call's. Nothing, if it meets a limit.
    pub(crate) fn for_an_editor<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> Option<T> {
        let (began, ceiling) = (self.steps(), self.ceiling);
        let work = |tc: &mut Self| {
            tc.looks.passes(antt_tree::looks::Door::ForAReader);
            work(tc)
        };
        let done = antt_values::view::for_a_reader(self, |tc| tc.m, work);
        self.ceiling = ceiling.saturating_add(self.steps() - began);
        done.ok()
    }

    /// Notes, once, the hypotheses that are passed over because something in them is open.
    pub fn tells_what_is_open(&mut self, at: Place) {
        self.needs_the_hypotheses();
        self.tells_what_is_open_in_reach(at);
    }

    /// The same for a tactic that has cut its reach down to what the goal names.
    pub fn tells_what_is_open_in_reach(&mut self, at: Place) {
        if std::mem::replace(&mut self.told_what_is_open, true) {
            return;
        }
        let mut open = Vec::new();
        for l in self.reach.clone() {
            let (ty, value) = (self.m.type_at(self.cx, l), self.m.value_at(self.cx, l));
            let found =
                (self.what_is_open("type", ty)).or_else(|| self.what_is_open("value", value));
            let withheld = || {
                self.around
                    .withholds(l)
                    .then(|| vec![("part", Part::Word("value"))])
            };
            open.extend(found.or_else(withheld).map(|mut it| {
                it.push(("of", Part::Entry(l)));
                Part::Row(it)
            }));
        }
        self.went_by(at, open);
    }

    /// Notes a listed term of this type, if something in the type is open.
    pub fn tells_of_an_open_entry(&mut self, at: Place, entry: TmId, ty: Val) {
        if let Some(mut it) = self.what_is_open("type", ty) {
            it.push(("entry", Part::Clipped(Part::Text(entry).into(), 60)));
            self.went_by(at, vec![Part::Row(it)]);
        }
    }

    fn what_is_open(&mut self, part: &'static str, v: Val) -> Option<Fields> {
        let level = self.first_open(self.cx, v)?.err();
        let level = level.map(|p| ("lacks", Part::Level(p)));
        Some(
            [("part", Part::Word(part))]
                .into_iter()
                .chain(level)
                .collect(),
        )
    }

    fn went_by(&mut self, at: Place, open: Vec<Part>) {
        if !open.is_empty() {
            self.note(
                at,
                "went-by-what-is-known",
                vec![("open", Part::List(open))],
            );
        }
    }

    pub(crate) fn written_down(&mut self, terms: &[Option<Tm>]) -> Terms {
        let (mut w, mut nodes, (declared, open)) = (Writer::default(), Vec::new(), self.outside);
        let outside = |p: u32| p.checked_sub(FIRST_BLANK).filter(|k| *k < open);
        let root = |t: &Option<Tm>| {
            let t = match open {
                0 => (*t)?,
                _ => with_levels(self.m, (*t)?, &|p| {
                    Some(outside(p).map_or(p, |k| declared + k))
                }),
            };
            Some(w.term(self.m, t))
        };
        let roots = terms.iter().map(root).collect();
        w.finish(&mut nodes);
        Terms { nodes, roots }
    }

    fn read_in(&mut self, terms: &Terms) -> Vec<Option<Tm>> {
        let roots = Vec::from_iter(terms.roots.iter().flatten().copied());
        let mut all = self.m.terms_from(&terms.nodes, &roots).expect("terms");
        let (declared, open) = self.outside;
        let outside = |p: u32| p.checked_sub(declared).filter(|k| *k < open);
        for t in all.iter_mut().filter(|_| open > 0) {
            *t = with_levels(self.m, *t, &|p| {
                Some(outside(p).map_or(p, |k| FIRST_BLANK + k))
            });
        }
        let mut all = all.into_iter();
        terms
            .roots
            .iter()
            .map(|it| it.and_then(|_| all.next()))
            .collect()
    }

    /// What fills an omitted `⦃x⦄` of type `ty` in `cx`, which extends the call's context (s4 §4.11a).
    /// None where `cx` has since bound a variable of that type, has bound a let, a dimension or a face that the type names, or assumes
    /// more of the call's dimensions.
    pub fn look_up(&mut self, cx: Cx, ty: Val) -> Option<Val> {
        self.look_ups += 1;
        let (m, here) = (&mut *self.m, self.of_the_call);
        let n = here.depth;
        (m.outer(cx, n).env == here.env && m.first_open(ty).is_none()).then_some(())?;
        let beneath = |m: &mut Machine, mut ty| loop {
            ty = m.force(ty);
            match m.view(ty) {
                View::Sub(a, ..) => ty = a,
                _ => return ty,
            }
        };
        let bare = beneath(m, ty);
        for l in n.max(self.entered)..cx.depth {
            let its = m.type_at(cx, l);
            let its = beneath(m, its);
            (!m.conv_ty(cx.depth as usize, its, bare)).then_some(())?;
        }
        let (mut goal, mut named) = (m.quote(cx, ty), Vec::new());
        for l in (n..cx.depth).rev() {
            if let Some(less) = m.moved_by(goal, [l + 1, l, l], &|_, _| None) {
                goal = less;
                continue;
            }
            (m.entry_at(cx, l) == antt_values::Entry::Var).then_some(())?;
            let (outer, of) = (m.outer(cx, l), m.type_at(cx, l));
            let of = m.quote(outer, of);
            goal = m.out().pi(Name(0), of, goal);
            named.push(l);
        }
        (!self.asks_nothing_new || self.looked_up.contains_key(&goal)).then_some(())?;
        let found = self.looked_up.get(&goal).copied().unwrap_or_else(|| {
            let asked = self.written_down(&[Some(goal)]);
            let found = self.around.look_up(&asked)?;
            if found.roots == [None] {
                self.matcher.refused.insert(goal);
                return None;
            }
            self.ends_for_a_type();
            let found = self.read_in(&found)[0]?;
            Some(self.m.eval_in(here.env, found))
        });
        self.looked_up.insert(goal, found);
        let refused = self.matcher.refused.contains(&goal);
        self.matcher.cut_short.update(|was| was || refused);
        let found = found?;
        let args = Vec::from_iter(named.iter().rev().map(|&l| self.m.value_at(cx, l)));
        Some(self.m.apps(found, args))
    }

    /// How many look-ups the call has made.
    pub fn look_ups(&self) -> u64 {
        self.look_ups
    }

    // Unknowns, for a tactic whose match solves an entry's blanks.

    /// A blank of this type in the call's context.
    pub fn blank(&mut self, ty: Val, at: Place) -> (BlankId, Tm, Val) {
        let it = (self.solver).blank(self.m, self.looks, (self.cx, ty), at, true);
        self.origins.push((it.0, vec![("at", Part::Place(at))]));
        it
    }

    /// Compares at `ty`, or as types, and solves what that forces. Whether it has held; what is solved stays solved.
    /// If a part waits for what is open outside the call, the call gives no term.
    #[must_use]
    pub fn unify(&mut self, ty: Option<Val>, a: Val, b: Val) -> bool {
        (self.solver).unify(self.m, self.looks, self.cx, ty, [a, b])
    }

    /// Gives each open blank whose type has one element that element.
    pub fn give_units(&mut self) {
        self.solver.give_units(self.m, self.looks);
    }

    /// The checks in the entry that waited for its blanks are run by the core; the blanks that stand for them are solved by
    /// what they give. `last`: one that still waits is refused.
    pub fn settle(&mut self, entry: &crate::list::Opened, last: bool) -> Res {
        let Some(k) = self.unsettled.iter().position(|it| it.0 == entry.text) else {
            return Ok(());
        };
        let (text, blanks, levels) = if last {
            self.unsettled.remove(k)
        } else {
            self.unsettled[k].clone()
        };
        self.settled(text, &blanks, &levels, last)
    }

    pub(crate) fn settled(
        &mut self,
        text: TmId,
        blanks: &[(BlankId, For)],
        levels: &[Level],
        last: bool,
    ) -> Res {
        let known = |tc: &mut Self, b| {
            let v = tc.m.solution(b)?;
            tc.m.first_open(v).is_none().then(|| tc.m.quote(tc.cx, v))
        };
        let mut found = Vec::from_iter(blanks.iter().map(|it| known(self, it.0)));
        for &l in levels {
            let l = self.m.solved_level(l);
            found.push((!self.m.terms.has_blank(l)).then(|| self.mk(Node::Type(l))));
        }
        let found = self.written_down(&found);
        let Some(back) = self.around.settle(text, &found, last) else {
            return Err(No::new(Kind::CannotInfer, Class::Kept, "", self.at));
        };
        self.ends_for_a_type();
        let back = self.read_in(&back).into_iter();
        let back = Vec::from_iter(back.map(|t| Some(self.at_levels(t?, levels))));
        for (it, &t) in blanks.iter().zip(&back) {
            if let (None, Some(t)) = (self.m.solution(it.0), t) {
                // (a text that waited goes into the term as it is written)
                let written = matches!(it.1, For::Check | For::Recursion | For::Guard);
                let (v, cx) = (self.m.eval_in(self.cx.env, t), self.cx);
                self.m.solve(it.0, v, written.then_some(At { tm: t, cx }));
            }
        }
        for (&l, t) in levels.iter().zip(back.iter().skip(blanks.len())) {
            if let (Some((p, 0)), Some(Node::Type(to))) =
                (self.m.terms.atom(l), t.map(|t| self.m.node(t)))
                && self.m.level_is_open(p)
                && let to = self.m.solved_level(to)
                && self.m.terms.level_pairs(to).all(|it| it.0 != p)
            {
                self.m.solve_level(p, to);
            }
        }
        Ok(())
    }
}
