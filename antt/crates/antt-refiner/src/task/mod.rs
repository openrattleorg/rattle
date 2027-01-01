// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A tactic's call (s4 §4.13): what is read when it is met, when it is made, and what becomes of its answer.

mod forms;
mod hand;
mod named;
mod plain;
mod said;
mod sight;

use crate::call::{Applied, End, Head, Leading};
use crate::hover::Noted;
use crate::text::{HOLE, Rule};
use crate::told::{Told, meta};
use crate::unify::{Asked, give_unit};
use crate::wait::{Because, Ending, Ends, Late, Mark, On, Role, Site, Speaks, Until, When};
use crate::{Cx, El, Goal, Named, Out, Res};
use antt_tree::bytes::Bytes;
use antt_tree::call::Remark;
use antt_tree::call::{
    self, Answer, Around, Follows, Form, No, Note, Reads, Said, Shape, Stands, Tactic, Takes, Task,
    Terms,
};
use antt_tree::finding::{
    BlankOrigin, CannotInfer, DependsOnUnadmitted, ExpectedType, Internal, Limit, Matter,
    RewriteUndetermined, Thing, TypeMismatch,
};
use antt_tree::made::{About, Ask, Hovered, Made, NoteKind, OfACall, Shows};
use antt_tree::rows::{self, Kernel};
use antt_tree::syntax::{CallId, DeclId, DeclKind, Marks, Passes, Tm as Text, TmId};
use antt_tree::{Finding, Item, Place};
use antt_values::{
    self as values, BlankId, FIRST_BLANK, Level, Map, Node, Set, Tag, Tm, Val, View, Writer,
};
use hand::{Handed, Holes, Own};
pub use plain::{
    has_one_element_at_sight, holds_data, holds_types, is_a_statement_at_sight, is_plainly_data,
    may_hold_data,
};
use sight::Door;
use std::cell::Cell;
use std::mem::take;
use std::ops::Range;
use std::rc::Rc;

/// What it takes to hand an entry to a task and to load it there.
const AN_ENTRY: u64 = 4;

#[derive(Default)]
pub struct State {
    /// for each entry that was read, the entry in whose text its call stands, and whether it is read as a term
    /// and between which numbers its reading has made levels
    entries: Vec<(u32, bool, u32, u32)>,
    /// entries whose heads had to wait, with the places that they keep
    kept_late: Vec<(u32, TmId, u32)>,
    /// instances that stand for an argument of another kind
    taken_whole: Set<BlankId>,
    /// no blank or level below these numbers is open
    closed: (u32, u32),
    answers: Answers,
    nos: Vec<(No, Option<u32>)>,
    /// nos at a ceiling with which a row has ended after going past them
    ceilings_passed: Vec<u32>,
    /// nos that are not settled, with what was open, and those at which a row or a try has stopped; see `is_final`
    for_now: Map<u32, Option<On>>,
    /// those beside nothing open but what the goal shows, and no variable names
    for_a_goal: Map<u32, Vec<On>>,
    /// of each term that is tried before one in reserve, whether it is kept
    kept: Vec<bool>,
    /// the texts that were checked against what a call had left
    left: Vec<Left>,
    remarks: Vec<(Note, Option<u32>)>,
    /// the tasks whose terms those show
    shown: Vec<(Rc<Met>, Rc<Handed>)>,
    /// the call whose task is being made
    handing: Option<Rc<Met>>,
    /// the call that was handed last stands where a form may name its term
    for_a_form: bool,
    /// the values that were not computed for such a call
    take_long: values::Set<Val>,
    /// a hole stands for a term that was refused
    past_a_no: bool,
    /// the `let`s of a context that hide what is open, until something is solved
    open_lets: (Option<(values::Cx, u32)>, Rc<[(u32, Tm)]>),
    /// the terms of `let`s, by the binders up to each
    lets: Map<Val, values::At>,
    /// over how many levels entries have been bound for the kernel
    asked: u32,
    writer: Writer,
    /// of each clause that is checked, the levels that its check does not have
    clauses: Vec<Vec<u32>>,
    placed: Vec<Vec<(u32, u32)>>,
    calls: Vec<(Option<TmId>, u64)>,
    served: Vec<named::Served>,
    standing: Vec<Standing>,
    /// blanks of entries that have outlived their calls
    obligations: Vec<On>,
    /// blanks that stay open: for want of a call's term, or (`true`) of its goal or of text that was given up
    in_vain: Map<BlankId, bool>,
    rows: Vec<Row>,
    lists: Vec<forms::Lists>,
    /// inner calls that waited to no end
    unmade: Vec<Rc<Met>>,
    /// what is passed over with a note
    not_read: Vec<TmId>,
    /// the nos in lists that rows have gone past
    passed: Vec<forms::Passed>,
}

/// Where text stands among the calls around it.
#[derive(Clone, Copy, Default)]
struct Standing {
    /// the entry of a list that is read; 0: none
    entry: u32,
    /// in a λ of that entry which was read at a type with something open
    open: bool,
    /// in the text of a call, one more than the depth of the outermost; else 0
    outermost: u32,
    /// in a row's lists or in a try; in a try, and in no entry there
    tried: bool,
    reserve: bool,
    /// one more than the innermost try's place in `State::kept`; else 0
    in_a_try: u32,
    /// in text that a task asks for, that goes to the kernel alone, or that is given to what makes a type
    aside: bool,
    /// one more than the innermost lists' place in `State::lists`; 0 outside them, and in a try inside them
    lists: u32,
    /// as `for_a_value` says
    proves: bool,
    /// the clause in whose body it stands, if that is checked; else 0
    clause: u32,
    /// the entries that the matches around have bound out of their order; 0: none
    placed: u32,
}

impl State {
    pub fn mark(&self) -> [usize; 5] {
        let (served, left) = (self.served.len(), self.left.len());
        let (unread, passed) = (self.not_read.len(), self.passed.len());
        [served, left, self.obligations.len(), unread, passed]
    }

    pub fn calls_made(&self) -> usize {
        self.calls.len()
    }

    /// For words: the calls since then were made in a run that is dropped, so they count as no case.
    pub fn are_no_cases(&mut self, since: usize) {
        self.calls[since..].iter_mut().for_each(|it| it.0 = None);
    }

    pub fn back_to(&mut self, [served, left, owed, unread, passed]: [usize; 5]) {
        self.not_read.truncate(unread);
        self.passed.truncate(passed);
        self.obligations.truncate(owed);
        self.left.truncate(left);
        self.served.truncate(served);
    }
}

struct Left {
    text: TmId,
    met: Rc<Met>,
    /// `None`: it has been shown
    ty: Option<Val>,
    notes: Range<u32>,
}

/// A text of the call that has been read.
struct Reading {
    text: TmId,
    tm: Tm,
    ty: Val,
    in_brackets: Vec<bool>,
    /// its number among the entries
    entry: u32,
    /// it is handed over no blanks, and keeps them
    subject: bool,
    /// it has met a blank that was open outside the call
    met_open: Cell<bool>,
    from: Mark,
    to: Mark,
}

impl Reading {
    /// It has made a blank or a level, or left something waiting.
    fn may_be_open(&self) -> bool {
        self.from != self.to
    }
}

enum Is {
    /// each item with the levels and terms that its name is given here
    Name(Vec<(Item, Vec<Level>, Vec<Tm>)>),
    Where(Reading, Option<Reading>),
    Term(Reading),
}

impl Is {
    fn readings(&self) -> impl Iterator<Item = &Reading> {
        let both = match self {
            Is::Name(_) => [None, None],
            Is::Term(it) => [Some(it), None],
            Is::Where(f, it) => [Some(f), it.as_ref()],
        };
        both.into_iter().flatten()
    }

    fn given(&self) -> &[(Item, Vec<Level>, Vec<Tm>)] {
        match self {
            Is::Name(all) => all,
            _ => &[],
        }
    }
}

struct Listed {
    text: TmId,
    whole: TmId,
    back: bool,
    by: Option<TmId>,
    is: Is,
}

enum Arg {
    List(Vec<Listed>),
    Subject(Reading),
    Rest,
}

impl Arg {
    fn readings(&self) -> impl Iterator<Item = &Reading> {
        let (one, all) = match self {
            Arg::Rest => (None, &[][..]),
            Arg::Subject(it) => (Some(it), &[][..]),
            Arg::List(all) => (None, &all[..]),
        };
        (one.into_iter()).chain(all.iter().flat_map(|it| it.is.readings()))
    }
}

/// A call whose text has been read.
struct Met {
    cx: Cx,
    e: TmId,
    call: CallId,
    /// None: it states its type
    goal: Option<Goal>,
    args: Vec<Arg>,
    /// where its reading began and ended, and what was open before
    begun: Mark,
    read: Mark,
    outer: Vec<On>,
    stands: Stands,
    /// the recursive calls that were served in its lists, and how much text had been dropped before it
    served: Range<usize>,
    owed: usize,
    /// of a call in a row: the row's number, and one more than the place of the call's lists
    row: Option<u32>,
    lists: u32,
}

impl Met {
    /// Of a row's call: the place of its lists.
    fn place(&self) -> usize {
        self.lists as usize - 1
    }

    fn listed(&self) -> impl Iterator<Item = &Listed> {
        self.args.iter().flat_map(|it| match it {
            Arg::List(all) => &all[..],
            _ => &[],
        })
    }

    /// The readings of the lists' entries.
    fn entries(&self) -> impl Iterator<Item = &Reading> {
        (self.listed().flat_map(|it| it.is.readings())).filter(|it| !it.subject)
    }

    /// In a row a no is passed over, so each call waits for what may prove a side condition.
    /// Text that is read while a call is made cannot wait.
    fn goes_by_hypotheses(&self, el: &El) -> bool {
        let it = self.tactic(el);
        let reads_then = it.form == Form::OrElse || it.reads == Reads::OnDemand;
        self.row.is_some() || it.by_hypotheses || reads_then
    }

    /// A call in its text goes by what is around, so it waits for that too.
    fn holds_a_call(&self, el: &El) -> bool {
        let call = |t| matches!(el.tree[t], Text::Call(_));
        let mut read = self.args.iter().flat_map(Arg::readings);
        read.any(|it| it.may_be_open() && el.find_text(it.text, call).is_some())
    }

    /// Its goal, or the type of its subject.
    fn about(&self) -> Option<Val> {
        let subject = self.args.iter().find_map(|it| match it {
            Arg::Subject(it) => Some(it.ty),
            _ => None,
        });
        self.goal.map(|it| it.ty).or(subject)
    }

    fn is_closed(&self) -> bool {
        self.entries().all(|it| !it.may_be_open())
    }

    fn tactic<'a>(&self, el: &El<'a, '_>) -> &'a Tactic {
        el.tactic_of(self.call).expect("it was met")
    }

    fn shape<'a>(&self, el: &El<'a, '_>) -> &'a Shape {
        &self.tactic(el).shapes[el.tree[self.call].shape as usize]
    }
}

fn sight_of(met: &Rc<Met>) -> crate::wait::Sees {
    let met = met.clone();
    Rc::new(move |el| (el.sees(&met), !el.cannot_work_on_its_text(&met)))
}

/// The result of a task.
enum Came {
    Term(Out, Val),
    No(Heard),
    /// for want of its goal or of an inner call's term
    Unmade,
}

/// What is taken of an answer.
#[derive(Clone, Copy, PartialEq)]
enum Wanted {
    All,
    No,
    /// a no, with its words
    Words,
}

/// A tactic's no.
#[derive(Clone)]
struct Heard {
    /// at the call's last word
    at_last: bool,
    /// as [`No::says_little`], [`No::goal_fails`] and [`No::broke_off`]
    rank: u8,
    goal_fails: bool,
    broke_off: bool,
    /// the tactic gave no answer at all
    declined: bool,
    /// what it names as open from outside
    open: Option<On>,
    /// its number, and its remarks
    answer: u32,
    notes: Range<u32>,
}

/// The answers to a group's tasks, by a hash of the call and the task. A second run takes them, but for tasks that asked something while
/// they ran. It makes a task again for words alone ([`Answer::with_the_words_of`]).
#[derive(Default)]
pub struct Answers {
    known: Map<[u64; 2], Answer>,
    /// For the run that seeks words: the no of a task that asked for look-ups alone, if it said no each time.
    said_no: Map<[u64; 2], Option<Answer>>,
    /// how many rows have begun
    rows: u32,
    /// where the rule for cases has met its bound
    at_the_bound: Set<Tm>,
    /// what the kernel has said of long comparisons
    judged: Map<Vec<u8>, antt_tree::made::Answer>,
}

impl Answers {
    /// Keeps each answer under its key, whose last bit says whether the run had turned. It is kept for the other reading too, unless a
    /// tactic asked what follows and could answer otherwise there. For a row the last answer decides.
    fn keep(&mut self, all: Vec<([u64; 2], Answer)>, told: bool) {
        let both =
            |it: &([u64; 2], Answer)| matches!(it.1.said, Said::Term(_)) == (it.0[1] & 1 == 1);
        if !told || all.last().is_some_and(both) {
            (self.known).extend(all.iter().map(|([a, b], it)| ([*a, b ^ 1], it.clone())));
        }
        self.known.extend(all);
    }
}

/// The tasks of a row so far, and their answers, as long as each can be kept.
struct Row {
    number: u32,
    answers: Option<Vec<([u64; 2], Answer)>>,
    /// so many of them are not to the call in hand
    earlier: usize,
    told: bool,
    tasks: Vec<(Rc<Met>, Task, Rc<Handed>)>,
}

impl<'a> El<'a, '_> {
    fn tactic_of(&self, call: CallId) -> Option<&'a Tactic> {
        self.tactics.tactic(self.tree[call].tactic)
    }

    /// `cap` is a form of the language, which chooses nothing.
    pub fn calls_a_tactic(&self, t: TmId) -> bool {
        matches!(self.tree[t], Text::Call(call) if self.tactic_of(call).is_none_or(|it| it.form != Form::Cap))
    }

    fn met(&mut self, e: TmId, call: CallId) -> Res<(&'a Tactic, &'a Shape)> {
        match self.tactic_of(call) {
            Some(it) => {
                // (`cap`, `first_of` and `or_else` use no set of rules, so the call's own is passed over)
                let set =
                    |&own: &TmId| matches!(self.tree[own], Text::Brought(..) | Text::Global(..));
                let own = self.tree[call].own.filter(set);
                (own.filter(|_| it.form != Form::Task))
                    .inspect(|&it| self.pass_over(it, Rule::Name));
                Ok((it, &it.shapes[self.tree[call].shape as usize]))
            }
            None => Err(Finding::internal(
                self.tree.at(e),
                "antt has no code for this tactic",
            )),
        }
    }
}

impl El<'_, '_> {
    fn refuse_tactic_in_axiom(&mut self, cx: Cx, e: TmId, call: CallId) -> Res<()> {
        let Some((form, name)) = self.tactic_of(call).map(|it| (it.form, it.name.clone())) else {
            return Ok(());
        };
        if form != Form::Cap {
            if self.ambient(cx).in_axiom_statement {
                let tactic = Thing::Item(self.tree[call].tactic);
                return Err(antt_tree::finding::Scope::TacticInAxiomStatement { tactic }
                    .at(self.tree.at(e)));
            }
            let kind = if form == Form::FirstOf {
                antt_tree::made::ChoiceKind::HeuristicCutoff(name)
            } else {
                antt_tree::made::ChoiceKind::Tactic(name)
            };
            self.note_choice_sensitivity(cx, kind, self.tree.at(e));
        }
        Ok(())
    }

    pub fn check_call(&mut self, cx: Cx, e: TmId, call: CallId, goal: Goal) -> Res<Out> {
        let (tactic, shape) = self.met(e, call)?;
        self.refuse_tactic_in_axiom(cx, e, call)?;
        if let Some((out, ty)) = self.as_first_read(cx, e)? {
            return self.meet(cx, e, out, ty, goal);
        }
        let out = match tactic.form {
            Form::Cap => self.check_cap(cx, e, call, goal),
            Form::FirstOf => self.first_of(cx, e, goal, None),
            Form::OrElse => {
                let met = Rc::new(self.begin_call(cx, e, call, Some(goal))?.0);
                self.when_it_can(met, goal.ty, move |el, met, _| {
                    // (which term serves would decide the goal)
                    match el.call_waits_for(met).filter(|_| !el.sketch) {
                        Some(open) if el.goal_is_open(met) => {
                            Err(el.waits_in_the_end(cx, (e, call), Some(goal), open))
                        }
                        _ => el.or_else(cx, e, call, goal),
                    }
                })
            }
            Form::Task => {
                let its = (!shape.states).then_some(goal);
                self.once_it_may_be_read(cx, (e, call), its, goal.ty, move |el| {
                    let met = el.read_call(cx, e, call, its)?;
                    el.made_at(Rc::new(met), goal)
                })
            }
        }?;
        self.was_read(cx, e, out)?;
        let chooses = tactic.form != Form::Task || shape.takes.iter().all(|&it| it == Takes::List);
        self.note_a_choice(cx, e, goal.ty, chooses);
        self.note_a_call(cx, e, out.tm, goal.ty);
        self.became_at_a_leaf(cx, e, out.tm, goal.ty);
        Ok(out)
    }

    pub fn synth_call(&mut self, cx: Cx, e: TmId, call: CallId) -> Res<(Out, Val)> {
        self.refuse_tactic_in_axiom(cx, e, call)?;
        if let Some(taken) = self.as_first_read(cx, e)? {
            return Ok(taken);
        }
        let (out, ty) = self.stated_by_a_call(cx, e, call)?;
        self.was_read(cx, e, out)?;
        self.note_a_choice(cx, e, ty, false);
        self.note_a_call(cx, e, out.tm, ty);
        self.became_at_a_leaf(cx, e, out.tm, ty);
        Ok((out, ty))
    }

    fn stated_by_a_call(&mut self, cx: Cx, e: TmId, call: CallId) -> Res<(Out, Val)> {
        let (tactic, shape) = self.met(e, call)?;
        if !shape.states {
            return Err(self.has_no_goal(e, call, tactic));
        }
        if tactic.form == Form::Cap {
            return self.synth_cap(cx, e, call);
        }
        if self.holds_up_its_text(cx, call, None).is_some() {
            let ty = self.type_of_a_call(cx, e, call);
            return Ok((self.check_call(cx, e, call, Goal::part(ty))?, ty));
        }
        let met = Rc::new(self.read_call(cx, e, call, None)?);
        if self.waits(&met)?.is_none() {
            return match self.make(&met, When::Ready)? {
                Came::Term(out, ty) => Ok((out, ty)),
                came => {
                    if let Came::No(no) = came {
                        self.past_or_refused(cx, &met, no)?;
                    }
                    let ty = self.type_of_a_call(cx, e, call);
                    if let View::Blank(b, _) = self.m.view(ty) {
                        self.tasks.in_vain.insert(b, false);
                    }
                    Ok((self.not_made(&met, ty, true)?, ty))
                }
            };
        }
        let ty = self.type_of_a_call(cx, e, call);
        Ok((self.made_at(met, Goal::part(ty))?, ty))
    }

    /// Such a call decides nothing in its goal.
    pub fn is_a_call_with_lists_alone(&self, t: TmId) -> bool {
        let Text::Call(call) = self.tree[t] else {
            return false;
        };
        let shape = self.tree[call].shape as usize;
        let lists = |it: &Tactic| it.shapes[shape].takes.iter().all(|&it| it == Takes::List);
        self.tactic_of(call).is_some_and(lists)
    }

    fn type_of_a_call(&mut self, cx: Cx, e: TmId, call: CallId) -> Val {
        let tactic = Thing::Item(self.tree[call].tactic);
        let what = BlankOrigin::Called { tactic };
        (self.type_blank(cx, self.tree.at(e), what, Role::Free))
            .1
            .val
    }

    fn has_no_goal(&self, e: TmId, call: CallId, row: &Tactic) -> Finding {
        let (it, took) = (self.tree[call], self.tree[call].args.len());
        let plain = row.shapes.iter().filter(|it| !it.only && !it.states);
        let lengths = || plain.clone().map(|it| it.takes.len());
        let more = lengths().any(|n| n > took);
        match () {
            _ if more && !it.options.is_empty() => CannotInfer::TacticCallEndedByAnOptionHasNoGoal,
            _ if took == 0 => CannotInfer::TacticWithNoArgumentHasNoGoal,
            _ if lengths().any(|n| n < took) => CannotInfer::TacticThatCouldTakeFewerHasNoGoal,
            _ if more => CannotInfer::TacticThatCouldTakeMoreHasNoGoal,
            _ => CannotInfer::TacticAtItsFullArityHasNoGoal,
        }
        .at(self.tree.at(e))
    }

    fn standing(&self, cx: Cx) -> Standing {
        let at = self.ambient(cx).calls.checked_sub(1);
        at.map_or_else(Standing::default, |k| self.tasks.standing[k as usize])
    }

    fn with_standing(&mut self, cx: Cx, change: impl FnOnce(&mut Standing)) -> Cx {
        let mut it = self.standing(cx);
        change(&mut it);
        self.tasks.standing.push(it);
        let at = self.tasks.standing.len() as u32;
        self.with_ambient(cx, |it| it.calls = at)
    }

    /// The context for a λ that is read at this type.
    pub fn for_a_lambda(&mut self, cx: Cx, ty: Val) -> Cx {
        let here = self.standing(cx);
        match here.entry > 0 && !here.open && self.first_open(ty).is_some() {
            true => self.with_standing(cx, |it| it.open = true),
            false => cx,
        }
    }

    /// The context for the arguments of a call. Those of a head that is written to give a type stand in a type.
    pub fn for_arguments(&mut self, cx: Cx, e: TmId, head: Head) -> Cx {
        let mut ty = match head {
            _ if !self.has_a_hole(e) => return cx,
            Head::Const(_, ty, ..) => ty,
            Head::Term(_, ty) if ty.tag() == Tag::Pi => self.m.text_in(ty),
            Head::Term(..) => return cx,
        };
        while let Node::Pi(_, cod) = self.m.node(ty) {
            ty = cod;
        }
        match self.m.node(ty) {
            Node::Type(_) => self.with_standing(cx, |it| it.aside = true),
            _ => cx,
        }
    }

    fn body_has_a_hole(&self, d: DeclId) -> bool {
        self.m.meter.probe();
        let whole = |&d: &DeclId| match self.tree[d].kind {
            DeclKind::Function { ty, .. } if self.has_a_hole(ty) => true,
            _ => self.body_has_a_hole(d),
        };
        match self.tree[d].kind {
            DeclKind::Function { clauses, .. } => self.tree[clauses]
                .iter()
                .any(|it| self.has_a_hole(it.body) || self.tree[it.wheres].iter().any(whole)),
            DeclKind::Open { value, .. } => self.has_a_hole(value),
            _ => true,
        }
    }

    fn stands(&self, cx: Cx) -> Stands {
        let (here, root) = (self.ambient(cx), self.tree[self.tree.root()]);
        let line = matches!(root.kind, DeclKind::Open { .. });
        let body = !line && (here.in_where || !here.declared_type);
        Stands {
            signature: !body,
            abbrev: body && !root.sealing.opaque,
            unfoldable: body && root.sealing.unfoldable,
            named: here.in_a_value,
            in_a_type: here.declared_type || self.is_in_a_type(cx),
            tried: self.standing(cx).reserve,
            in_a_try: self.standing(cx).tried,
            seeks: self.wording,
            ..Stands::default()
        }
    }

    /// Other declarations read a term that is made here.
    fn others_read(&self, cx: Cx, call: CallId) -> bool {
        let here = self.ambient(cx);
        let holes = || match self.tree[here.decl].kind {
            _ if !self.sketch => false,
            DeclKind::Function { ty, .. } if here.declared_type && !here.in_where => {
                let blocks = self.tree[self.tree.blocks].iter();
                let params = blocks.flat_map(|it| &self.tree[it.params]);
                (params.map(|it| it.ty).chain([ty])).any(|t| self.has_a_hole(t))
            }
            _ => self.body_has_a_hole(here.decl),
        };
        let chooses = self.tactic_of(call).is_some_and(|it| !it.chooses_nothing);
        !self.is_in_a_shut_body(cx) && chooses && !holes()
    }

    pub fn is_in_a_shut_body(&self, cx: Cx) -> bool {
        let stands = self.stands(cx);
        !(stands.abbrev || stands.unfoldable || stands.signature)
    }

    fn listed(&self, list: TmId) -> Vec<(TmId, Option<TmId>)> {
        let one = [list];
        let all = match self.tree[list] {
            Text::Tuple(parts) => &self.tree[parts],
            _ => &one[..],
        };
        let each = |&t: &TmId| match self.tree[t] {
            Text::Brought(set, members) => {
                Vec::from_iter(self.tree[members].iter().map(|&it| (it, Some(set))))
            }
            _ => vec![(t, None)],
        };
        all.iter().flat_map(each).collect()
    }

    /// The term, its type, and which of the arguments that it still takes are in `⦃ ⦄`. With no way of reading: a `where` function by
    /// itself.
    fn synth_entry(&mut self, cx: Cx, e: TmId, reads: Option<Reads>) -> Res<(Tm, Val, Vec<bool>)> {
        let (at, mut skeleton) = (self.tree.at(e), 0);
        let (out, ty) = match (self.tree[e], self.tree[self.head_and_args(e).0], reads) {
            (Text::Where(g), _, None) => {
                let (out, ty);
                (out, ty, skeleton) = self.where_head(cx, g, at)?;
                (out, ty)
            }
            (
                _,
                head @ (Text::Var(_)
                | Text::Proj(..)
                | Text::ProjN(..)
                | Text::Global(..)
                | Text::FromOutside(_)
                | Text::Con(_)
                | Text::Where(_)
                | Text::Sibling(_)
                | Text::Derived { .. }),
                _,
            ) => {
                let keeps = reads == Some(Reads::OfTheRest) && !matches!(head, Text::Sibling(_));
                let end = if keeps { End::Keep } else { End::Synth };
                let found = self.guarded_synth(cx, at, |el| {
                    let it = el.whole_call(cx, e, end, false)?;
                    let it = if keeps {
                        el.past_what_is_given(cx, at, it)?
                    } else {
                        it
                    };
                    skeleton = it.skeleton;
                    Ok((it.out, it.ty))
                })?;
                let how = antt_tree::made::Shows::Synthesized;
                self.hover_node(cx, e, how, found.0.tm, found.1);
                found
            }
            _ => self.part_by_part(|el| el.synth(cx, e, false))?,
        };
        Ok((out.tm, ty, self.in_brackets(skeleton)))
    }

    fn in_brackets(&self, skeleton: u32) -> Vec<bool> {
        let all = self.places(skeleton);
        all.map(|it| it.is_some_and(|it| it.instance)).collect()
    }

    /// The head of the entry `e` had to wait, and keeps these places.
    pub fn note_kept_late(&mut self, cx: Cx, e: TmId, skeleton: u32) {
        (self.tasks.kept_late).push((self.standing(cx).entry, e, skeleton));
    }

    /// Of the places that an entry keeps, the first are filled if they take a proof or the one element of a type.
    pub fn past_what_is_given(&mut self, cx: Cx, at: Place, mut it: Applied) -> Res<Applied> {
        while it.skeleton != 0 {
            let (pi, (implicit, rest)) = (self.m.former(it.ty), self.place(it.skeleton));
            if self.m.kind_of(pi) != Some(values::Kind::Pi) {
                break;
            }
            if let Some(phi) = self.partial(pi) {
                if !self.behind_proofs(self.m.text_in(pi), it.skeleton) {
                    break;
                }
                (it.out, it.ty) = self.at_its_proof(cx, at, it.out, pi, phi)?;
            } else {
                let dom = self.m.pi_dom(pi);
                let Some(x) = implicit.and_then(|_| self.m.only_element(cx.depth(), dom)) else {
                    break;
                };
                let value = self.later(cx, x);
                it.out = Out::term(self.m.out().app(it.out.tm, &[x]));
                it.ty = self.m.pi_cod(pi, value);
            }
            it.skeleton = rest;
        }
        Ok(it)
    }

    /// What the blocks around and the `use` lines pass to the items of a bare name.
    fn given_here(&mut self, cx: Cx, e: TmId) -> Res<Vec<(Item, Vec<Level>, Vec<Tm>)>> {
        let (at, blocks) = (self.tree.at(e), &self.looks.around().blocks);
        let (items, passes) = match self.tree[e] {
            Text::Global(g, passes) if !(blocks.is_empty() && passes.steps.is_empty()) => {
                (vec![g], passes)
            }
            Text::Con(all) if !(blocks.is_empty() || self.is_apart_from_its_blocks(e)) => {
                (self.tree[all].to_vec(), Passes::default())
            }
            _ => return Ok(Vec::new()),
        };
        let mut all = Vec::new();
        for g in items {
            let of = match self.looks.row(g).kind {
                rows::Kind::Con { sort } => sort,
                _ => g,
            };
            let shared = self.looks.row(of).shared_with(blocks).unwrap_or_default();
            let it = self.passed_silently(cx, of, shared, Some(passes), at)?;
            let shared = (0..it.shared.0).map(|p| self.m.level_param(p));
            let levels = shared.chain(it.levels).collect();
            let args = match it.leading {
                Leading::Passed(terms) => self.m.parts(terms).to_vec(),
                _ => self.block_parameters_for(cx, of, it.shared.1, at)?,
            };
            let args = args.into_iter().map(|v| self.quote(cx, v)).collect();
            all.push((g, levels, args));
        }
        Ok(all)
    }

    /// Where the text of a new entry stands, and its number.
    fn a_new_entry(&mut self, cx: Cx, applied: bool) -> (Cx, u32) {
        let cx = self.inside_a_call(cx);
        let (around, levels) = (self.standing(cx).entry, self.mark().levels);
        (self.tasks.entries).push((around, applied, levels, u32::MAX));
        let number = self.tasks.entries.len() as u32;
        let cx = self.with_standing(cx, |it| {
            (it.entry, it.open, it.reserve) = (number, false, false)
        });
        (cx, number)
    }

    fn reading(&mut self, cx: Cx, text: TmId, reads: Option<Reads>, entry: bool) -> Res<Reading> {
        let applied = entry && reads == Some(Reads::Applied);
        let (from, (cx, number)) = (self.mark(), self.a_new_entry(cx, applied));
        let outer = self.told.in_hand.replace(text);
        let found = self.synth_entry(cx, text, reads);
        self.told.in_hand = outer;
        self.tasks.entries[number as usize - 1].3 = self.mark().levels;
        // (the members of a set share its place)
        let member = self.tree.marks(text).has(Marks::BROUGHT).then_some(text);
        let (tm, ty, in_brackets) = found.map_err(|no| no.in_text(member))?;
        self.mark_read(text);
        match (self.m.open(ty), self.m.terms.var(tm), self.tree.at(text)) {
            _ if matches!(self.tree[text], Text::Hole { .. }) => {}
            (Val::INTERVAL, None, at) => return Err(CannotInfer::DimensionWhereATermIsRead.at(at)),
            (Val::COF_SORT, None, at) => return Err(ExpectedType::CofibrationAsATerm.at(at)),
            _ => {}
        }
        Ok(Reading {
            text,
            tm,
            ty,
            in_brackets,
            entry: number,
            subject: !entry,
            met_open: Cell::default(),
            from,
            to: self.mark(),
        })
    }

    /// The blank is an entry's, and a match may read a level off its type.
    pub fn shows_a_level(&mut self, b: BlankId) -> Option<On> {
        let entry = self.standing(self.origin(b).cx).entry.checked_sub(1)?;
        let open = self.first_open(self.m.row(b).ty);
        open.filter(|on| self.tasks.entries[entry as usize].1 && matches!(on, On::Level(_)))
    }

    /// A look-up in an entry waits no longer if types have decided its argument, or if it stands under an instance of the entry's own.
    /// `after`: the task has been made; a tactic that may match the argument goes first.
    fn look_ups_end(&mut self, met: &Met, after: bool) -> Res {
        let matches = met.tactic(self).reads == Reads::Applied;
        if self.nothing_waits() || matches != after {
            return Ok(());
        }
        for it in met.entries().filter(|it| it.may_be_open()) {
            for b in (it.from.blanks..self.mark().blanks).map(BlankId) {
                let (origin, here) = (self.origin(b), self.ambient(met.cx).instances);
                let own = !matches && self.ambient(origin.cx).instances != here;
                let ends = origin.role == Role::Instance && (own || !self.is_open(b));
                if ends && self.made_in(it.entry, b) {
                    self.its_last_word(b, Ending::Text)?;
                }
            }
        }
        Ok(())
    }

    /// A comparison in the call's text has solved the instance, or another blank by it alone.
    fn types_decide(&mut self, met: &Met, b: BlankId) -> bool {
        let is_it = |el: &mut Self, other| {
            let v =
                el.m.solution(other)
                    .filter(|_| el.role(other) == Role::Free);
            let v = v.map(|v| el.m.open(v));
            v.is_some_and(|v| matches!(el.m.view(v), View::Blank(it, _) if it == b))
        };
        let mut others = (met.begun.blanks..self.mark().blanks).map(BlankId);
        self.m.meter.walk(others.len() as u64);
        !self.is_open(b)
            || self.tasks.taken_whole.contains(&b)
            || b.0 >= met.begun.blanks && others.any(|it| is_it(self, it))
    }

    /// Notes for `types_decide` an argument that a call's types have given, for which no blank was made.
    pub fn types_give(&mut self, v: Val) {
        if let (true, View::Blank(b, _)) = (v.stale(), self.m.view(v))
            && self.role(b) == Role::Instance
        {
            self.tasks.taken_whole.insert(b);
        }
    }

    pub(super) fn ends_in_a_path(&mut self, cx: Cx, ty: Val) -> bool {
        let end = self.under_its_arguments(cx, ty);
        matches!(self.m.view(end), View::Ext(1, ..))
    }

    pub(super) fn under_its_arguments(&mut self, cx: Cx, mut ty: Val) -> Val {
        let mut k = cx.k;
        loop {
            ty = self.m.former(ty);
            let View::Pi(..) = self.m.view(ty) else {
                return ty;
            };
            let (dom, x);
            dom = self.m.pi_dom(ty);
            (k, x) = self.m.assume(k, dom);
            ty = self.m.pi_cod(ty, x);
        }
    }

    /// What is open outside, for which the end of an entry's type waits: whether the entry is an equation is not known.
    fn an_entry_of_no_known_form(&mut self, met: &Met) -> Option<On> {
        let named = self.named_outside(met);
        met.entries().find_map(|it| {
            let end = self.under_its_arguments(met.cx, it.ty);
            let on = On::Blank(self.m.blocker(end)?);
            let from = self.comes_from_outside(it, &named, on)?;
            self.is_older(met.begun, from).then_some(from)
        })
    }

    /// `made`: none if the call is not made, and no name is read.
    fn entry(
        &mut self,
        cx: Cx,
        (whole, by): (TmId, Option<TmId>),
        (reads, made): (Reads, Option<&Tactic>),
        alone: bool,
    ) -> Res<Listed> {
        let constructors = made.map(|it| it.takes_constructors);
        let lists = self.lists_around(cx);
        let (text, back) = match self.tree[whole] {
            Text::Back(text) => (text, true),
            _ => (whole, false),
        };
        if let (Text::Con(all), Some(true)) = (self.tree[text], constructors)
            && reads != Reads::OnDemand
        {
            let unadmitted = |&g: &Item| self.looks.row(g).kernel == Kernel::Unadmitted;
            if self.tree[all].iter().all(unadmitted) {
                let call = self.tree.at(text);
                let it = DependsOnUnadmitted::DataTypeOfAConstructorNotAdmitted { call };
                return Err(it.at(call));
            }
        }
        let a_name = match self.tree[text] {
            _ if reads == Reads::OnDemand && constructors.is_some() => true,
            _ if lists.is_some_and(|k| self.tasks.lists[k].checked.contains(&text)) => true,
            Text::Global(g, _) if constructors.is_some() => match self.looks.row(g).kernel {
                Kernel::Def(_) | Kernel::Sealed(_) => true,
                Kernel::Field(_) => false,
                _ => by.is_some(),
            },
            Text::Global(..) => true,
            Text::FromOutside(_) => constructors.is_none(),
            // (a square is no lemma)
            Text::Con(all) if constructors == Some(true) => self.tree[all].iter().any(|&g| {
                let Kernel::Con(c) = self.looks.row(g).kernel else {
                    return true;
                };
                let c = self.m.con_id(c.data, c.con);
                self.m.con_of(c).2.dims < 2
            }),
            Text::Con(_) => constructors.is_none(),
            _ => false,
        };
        if back {
            self.mark_read(whole);
        }
        if let (true, Text::Global(..) | Text::FromOutside(_) | Text::Con(_)) =
            (a_name, self.tree[text])
        {
            self.pass_over(text, Rule::Name);
        }
        let is = match self.tree[text] {
            _ if a_name && constructors.is_none() => Is::Name(Vec::new()),
            _ if a_name => Is::Name(self.given_here(cx, text)?),
            Text::Where(_) => {
                let f = self.reading(cx, text, None, true)?;
                // (`rw` may be meant to open its calls, if it stands among others with no mark)
                let a_term = made.is_some_and(|it| {
                    reads == Reads::Applied && (it.by_hypotheses || !it.matches)
                        || it.matches && (alone || back || self.ends_in_a_path(cx, f.ty))
                });
                let trial = self.begin_trial();
                match self.reading(cx, text, Some(reads), true) {
                    Err(no) if !(no.is_declined() || a_term) => {
                        self.drop_trial(trial).does_not_count(Because::ItsNoAlone);
                        self.passes_over(&no);
                        Is::Where(f, None)
                    }
                    term => Is::Where(f, Some(self.keep_with(trial, term)?)),
                }
            }
            _ => Is::Term(self.reading(cx, text, Some(reads), true)?),
        };
        Ok(Listed {
            text,
            whole,
            back,
            by,
            is,
        })
    }

    /// The call with its subject read, and its lists, whose entries are yet to be read.
    fn begin_call(
        &mut self,
        cx: Cx,
        e: TmId,
        call: CallId,
        goal: Option<Goal>,
    ) -> Res<(Met, Vec<(usize, TmId)>)> {
        let (it, shape) = (self.tree[call], self.met(e, call)?.1);
        let (mut args, mut lists, served) = (Vec::new(), Vec::new(), self.tasks.served.len());
        let (begun, outer, owed) = (self.mark(), self.open_now(), self.owed().len());
        let own = it.own.map(|own| (own, Takes::List));
        let all = self.tree[it.args]
            .iter()
            .copied()
            .zip(shape.takes.iter().copied());
        for (text, takes) in all.chain(own) {
            lists.extend((takes == Takes::List).then_some((args.len(), text)));
            args.push(match takes {
                Takes::List => Arg::List(Vec::new()),
                Takes::Rest => Arg::Rest,
                Takes::Subject => {
                    Arg::Subject(self.reading(cx, text, Some(Reads::Applied), false)?)
                }
            });
        }
        let met = Met {
            cx,
            e,
            call,
            goal,
            args,
            begun,
            read: self.mark(),
            outer,
            stands: Stands {
                probe: (self.mode.probe)
                    .filter(|(at, _)| at.start <= it.name_at.start && it.name_at.end <= at.end)
                    .map(|it| it.1),
                ..self.stands(cx)
            },
            served: served..self.tasks.served.len(),
            owed,
            row: None,
            lists: 0,
        };
        Ok((met, lists))
    }

    /// The text of a call, read once, when the call is met (s4 §4.13).
    fn read_call(&mut self, cx: Cx, e: TmId, call: CallId, goal: Option<Goal>) -> Res<Met> {
        let (mut met, lists) = self.begin_call(cx, e, call, goal)?;
        let it = met.tactic(self);
        let reads = (it.reads, Some(it));
        self.read_lists(cx, &mut met, lists, reads).map(|()| met)
    }

    /// The tuple of a list and the sets in it are no terms.
    pub(super) fn takes_apart(&mut self, list: TmId) {
        let (tree, one) = (self.tree, [list]);
        let all = match tree[list] {
            Text::Tuple(parts) => {
                self.mark_read(list);
                &tree[parts]
            }
            _ => &one[..],
        };
        for &it in all {
            if let Text::Brought(set, _) = tree[it] {
                self.mark_read(it);
                self.pass_over(set, Rule::Name);
            }
        }
    }

    fn read_lists(
        &mut self,
        cx: Cx,
        met: &mut Met,
        lists: Vec<(usize, TmId)>,
        reads: (Reads, Option<&Tactic>),
    ) -> Res {
        for (k, list) in lists {
            self.takes_apart(list);
            let all = self.listed(list).into_iter();
            let alone = all.len() == 1;
            let all = all.map(|entry| match met.lists {
                0 => self.entry(cx, entry, reads, alone),
                _ => self.entry_of_a_row(met, entry.0, |el| el.entry(cx, entry, reads, alone)),
            });
            let mut all = all.collect::<Res<Vec<_>>>()?;
            for it in &mut all {
                if let Is::Term(it) = &mut it.is {
                    it.subject = met.tactic(self).goes_by_types() && self.has_a_hole(it.text);
                }
            }
            met.args[k] = Arg::List(all);
        }
        (met.read, met.served.end) = (self.mark(), self.tasks.served.len());
        if !met.outer.is_empty() {
            let named = self.named_outside(met);
            for it in met.entries().filter(|it| it.may_be_open()) {
                (it.met_open).set(self.meets_what_is_open(it, &named));
            }
        }
        Ok(())
    }

    /// What the comparisons in its text force is solved.
    fn lists_end(&mut self, met: &Met) -> Res {
        match self.nothing_open() || met.read == met.begun {
            true => Ok(()),
            false => self.horizon_between([met.begun, met.read, self.mark()], Ends::ItsOwn),
        }
    }

    fn waits(&mut self, met: &Met) -> Res<Option<On>> {
        self.lists_end(met)?;
        let (whole, refused) = (self.tree.at(met.e), self.told.refused_at);
        let refused = refused.is_some_and(|it| whole.start <= it.start && it.end <= whole.end);
        while refused && self.guess()? {
            self.lists_end(met)?;
        }
        let mut found = self.call_waits_for(met);
        while let Some(On::Blank(b)) = found {
            give_unit(self, b);
            if self.is_open(b) {
                break;
            }
            self.settle()?;
            found = self.call_waits_for(met);
        }
        Ok(found)
    }

    /// Where others read the term, the call's text decides nothing around it: it is read when all that is known.
    pub(super) fn once_it_may_be_read(
        &mut self,
        cx: Cx,
        (e, call): (TmId, CallId),
        goal: Option<Goal>,
        ty: Val,
        go: impl FnOnce(&mut El<'_, '_>) -> Res<Out> + 'static,
    ) -> Res<Out> {
        if self.holds_up_its_text(cx, call, goal).is_none() {
            return go(self);
        }
        let until = Until::Asked(Box::new(move |el| el.holds_up_its_text(cx, call, goal)));
        let at = self.tree.at(e);
        self.wait(cx, ty, at, until, Speaks::Refuses, move |el, when| {
            let last = when == When::Last && el.ending() != Ending::Dropped;
            while let Some(open) = last.then(|| el.holds_up_its_text(cx, call, goal)).flatten() {
                if let On::Blank(b) = open {
                    el.its_one_element(b);
                }
                if el.still_open(open) {
                    return Err(el.waits_in_the_end(cx, (e, call), goal, open));
                }
                el.settle()?;
            }
            go(el)
        })
    }

    pub(super) fn waits_in_the_end(
        &mut self,
        cx: Cx,
        (e, call): (TmId, CallId),
        goal: Option<Goal>,
        open: On,
    ) -> Finding {
        let (tactic, open) = (Thing::Item(self.tree[call].tactic), meta(open));
        let goal = self.show(cx, goal.map_or(Val::INTERVAL, |it| it.ty));
        let no = match self.others_read(cx, call) {
            true => RewriteUndetermined::WaitsWhereItsTermIsRead { tactic, open, goal },
            false => RewriteUndetermined::WaitsForWhatItGoesBy { tactic, open, goal },
        };
        no.at(self.tree.at(e)).about(open)
    }

    /// `go` is run when the call waits for nothing, or for its last word.
    fn when_it_can(
        &mut self,
        met: Rc<Met>,
        ty: Val,
        go: impl FnOnce(&mut El<'_, '_>, &Rc<Met>, When) -> Res<Out> + 'static,
    ) -> Res<Out> {
        self.waiting(met, ty, false, go)
    }

    /// `for_a_match`: the call stands in an entry, and says nothing before the match of that.
    fn waiting(
        &mut self,
        met: Rc<Met>,
        ty: Val,
        for_a_match: bool,
        go: impl FnOnce(&mut El<'_, '_>, &Rc<Met>, When) -> Res<Out> + 'static,
    ) -> Res<Out> {
        self.m.meter.probe();
        match self.waits(&met)? {
            Some(first) => self.waits_to_be_made(met, ty, (first, for_a_match), go),
            None => go(self, &met, When::Ready),
        }
    }

    fn waits_to_be_made(
        &mut self,
        met: Rc<Met>,
        ty: Val,
        (first, for_a_match): (On, bool),
        go: impl FnOnce(&mut El<'_, '_>, &Rc<Met>, When) -> Res<Out> + 'static,
    ) -> Res<Out> {
        let (it, read, tactic) = (
            met.clone(),
            self.others_read(met.cx, met.call),
            met.tactic(self),
        );
        // (at an open goal these have nothing to say but no)
        let lists_alone = met.shape(self).takes.iter().all(|&it| it == Takes::List);
        let for_its_goal = (tactic.asks_for_its_goal || lists_alone) && self.goal_is_open(&met);
        let nearly = self.lacks_side_conditions_alone(&met);
        let stuck = self.cannot_work_on_its_text(&met);
        let late = self.has_an_open_equation(&met);
        // (its last term may tell what the match of the call around seeks)
        let decides = nearly && met.args.iter().any(|it| matches!(it, Arg::Rest));
        let until = Until::Asked(Box::new(move |el| match el.still_open(first) {
            true => Some(first),
            false if for_its_goal && !el.goal_is_open(&it) => None,
            false if !nearly && el.lacks_side_conditions_alone(&it) => None,
            false if stuck && !el.cannot_work_on_its_text(&it) => None,
            false if late && !el.has_an_open_equation(&it) => None,
            false => el.call_waits_for(&it),
        }));
        // (while it waits it can only be refused, so it lets all others speak)
        let barred = tactic.by_hypotheses && self.passes_over_nothing(&met);
        // (a call that cannot take an entry as it is refuses)
        let hindered = |it| matches!(self.hinders_binding(&met, it, false), Some((_, false)));
        let speaks = match () {
            _ if read || for_its_goal || for_a_match || barred => Speaks::Refuses,
            _ if stuck || !tactic.matches && met.entries().any(hindered) => Speaks::AfterItsText,
            _ if met.goes_by_hypotheses(self) => Speaks::ByWhatIsKnown,
            _ if late => Speaks::ByAnOpenEquation,
            _ => Speaks::ByItsMatch,
        };
        let (at, until) = (self.tree.at(met.e), (until, Some(sight_of(&met))));
        self.wait_seeing(met.cx, ty, at, until, speaks, move |el, when| {
            let why = el.ending();
            el.before_the_woken([met.begun, met.read], |el| match when {
                When::Ready => el.when_it_can(met, ty, go),
                When::Last if why == Ending::Matching && !decides => el.waiting(met, ty, true, go),
                When::Last => {
                    el.lists_end(&met)?;
                    el.last_word(&met, (ty, why), go)
                }
            })
        })
    }

    /// A call that still waits at the end of its text is made there.
    fn last_word(
        &mut self,
        met: &Rc<Met>,
        (ty, why): (Val, Ending),
        go: impl FnOnce(&mut El<'_, '_>, &Rc<Met>, When) -> Res<Out>,
    ) -> Res<Out> {
        let (read, open_goal) = (self.others_read(met.cx, met.call), self.goal_is_open(met));
        let lists_alone = met.shape(self).takes.iter().all(|&it| it == Takes::List);
        let in_its_words = open_goal && met.tactic(self).asks_for_its_goal;
        // (a case is compiled whole, so a call in it is made)
        let around = self.lists_around(met.cx);
        let list = around.and_then(|k| self.tasks.lists[k].of_an_unmade_call());
        let why = match list.is_some_and(|it| self.in_a_case_within(met.cx, it)) {
            true if why == Ending::Dropped && !self.sketch => Ending::Text,
            _ => why,
        };
        let last = matches!(why, Ending::Text | Ending::Tried | Ending::Bound) && !read;
        let open = match why {
            Ending::Dropped if lists_alone && (open_goal || self.waited_for_a_match(met)) => {
                self.tasks.unmade.push(met.clone());
                return match met.lists.checked_sub(1) {
                    Some(k) => {
                        self.tasks.lists[k as usize].dropped = true;
                        go(self, met, When::Ready)
                    }
                    None => {
                        self.breaks_off_first(met)?;
                        self.not_made(met, ty, false)
                    }
                };
            }
            Ending::TooSoon => self.call_waits_for(met),
            // (to pass it over would give another term than the text with its type written)
            _ if !read && (!open_goal || in_its_words) => {
                if last {
                    self.last_words_inside(met)?;
                }
                (self.an_entry_of_no_known_form(met)).filter(|&on| !self.hangs_on_a_hole(on))
            }
            _ if !read => None,
            _ if in_its_words => self.variables_wait_for(met),
            _ => self.call_waits_for(met),
        };
        match open {
            Some(open) => Err(self.waits_in_the_end(met.cx, (met.e, met.call), met.goal, open)),
            None => go(self, met, if last { When::Last } else { When::Ready }),
        }
    }

    fn made_at(&mut self, met: Rc<Met>, goal: Goal) -> Res<Out> {
        self.when_it_can(met, goal.ty, move |el, met, when| {
            match el.make(met, when)? {
                Came::Term(out, _) if met.goal.is_some() => Ok(out),
                Came::Term(out, ty) => el.meet(met.cx, met.e, out, ty, goal),
                Came::Unmade => el.not_made(met, goal.ty, true),
                Came::No(no) => {
                    el.past_or_refused(met.cx, met, no)?;
                    el.not_made(met, goal.ty, true)
                }
            }
        })
    }

    /// What may follow a no of the call, as things stand.
    fn follows(&self, met: &Met, handed: &Handed) -> Follows {
        let open = !handed.open.is_empty() || !handed.levels.is_empty();
        let all = [
            (Follows::A_WORD, self.is_dropped(met.cx)),
            (Follows::A_SOLUTION, open),
            (Follows::A_READING, self.has_turned(met.cx)),
            (Follows::AN_ASK, handed.asks_again),
            (Follows::THE_WHOLE, self.mode.ask == Ask::UpToTheOpen),
            // (such a call waits for less than a search goes by)
            (Follows::THE_HOST, !met.tactic(self).by_hypotheses),
        ];
        Follows(all.iter().filter(|it| it.1).map(|it| it.0).sum())
    }

    /// The answer to a task, and the hash under which it is kept.
    fn answer_to(
        &mut self,
        met: &Met,
        handed: &mut Handed,
        (task, for_words): (&mut Task, bool),
    ) -> (Answer, Option<Finding>) {
        let (stands, mut bytes) = (task.stands, Vec::new());
        (task.stands.unread, task.stands.seeks) = (false, false);
        task.stands.follows.0 &= !Follows::A_READING;
        met.call.put(&mut bytes);
        task.put(&mut bytes);
        task.stands = stands;
        let turned = |it: Stands| it.follows.any(Follows::A_READING);
        let [key, more] = values::hash::wide(&bytes);
        let key = [key, more << 1 | u64::from(turned(stands))];
        let again = |it: &call::Term| {
            it.unchecked && !stands.unread || stands.seeks && !it.rests.is_empty()
        };
        // (the row's end gives words to the no that it tells)
        let later = met.row.is_some() && !for_words && met.is_closed();
        let tells = |it: &Answer| stands.seeks && it.notes.iter().any(|it| it.is == Remark::Later);
        let holds = |it: &&Answer| match &it.said {
            _ if tells(it) => false,
            Said::Term(it) => !again(it),
            Said::No(no) => !stands.seeks || later || !no.wants_advice(),
            _ => true,
        };
        let of_the_row = self
            .tasks
            .rows
            .iter()
            .filter(|it| Some(it.number) == met.row);
        let mut of_the_row = of_the_row.flat_map(|it| it.answers.iter().flatten().skip(it.earlier));
        let all = &self.tasks.answers;
        let said_no = all.said_no.get(&key).filter(|_| self.wording);
        let first = (of_the_row.find(|it| it.0 == key).map(|it| &it.1))
            .or(all.known.get(&key))
            .or(said_no.and_then(Option::as_ref));
        // (whether it asks for what it is barred from is seen only when it runs)
        if let Some(known) = first.filter(holds).filter(|_| !handed.barred).cloned() {
            self.tasks.calls.push((Some(met.e), 0));
            return (known, None);
        }
        let first = first.cloned();
        let (answer, asked, looked, refusal);
        (answer, [asked, looked], refusal, handed.checked) = self.run_the_task(met, handed, task);
        let answer = match first {
            Some(first) => first.with_the_words_of(answer),
            None => answer,
        };
        let keeps = !(asked || looked || refusal.is_some())
            && matches!(answer.said, Said::Term(_) | Said::No(_));
        match (self.tasks.rows.iter_mut()).find(|it| Some(it.number) == met.row) {
            Some(row) => {
                // (if the run has turned between them, the next reading would find the first alone)
                let first = row.tasks.first().map_or(stands, |it| it.1.stands);
                row.told |= handed.was_told.get();
                let apart = row.told && turned(first) != turned(stands);
                row.answers.take_if(|_| !keeps || apart);
                (row.answers.iter_mut()).for_each(|it| it.push((key, answer.clone())));
            }
            None if keeps => {
                (self.tasks.answers).keep(vec![(key, answer.clone())], handed.was_told.get())
            }
            None if self.wording => {}
            None => {
                let all = &mut self.tasks.answers.said_no;
                let no = !asked && refusal.is_none() && matches!(answer.said, Said::No(_));
                let each_time = no && all.get(&key).is_none_or(Option::is_some);
                all.insert(key, each_time.then(|| answer.clone()));
            }
        }
        (answer, refusal)
    }

    /// With whether it has asked something, and for a look-up; a refusal that it met so; and the texts that were checked.
    fn run_the_task(
        &mut self,
        met: &Met,
        handed: &Handed,
        task: &Task,
    ) -> (Answer, [bool; 2], Option<Finding>, Vec<TmId>) {
        if !self.hand_in_reads() {
            values::limit::limit(values::Limit::Body)
        }
        let (tactics, tree) = (self.tactics, self.tree);
        let mut here = Here {
            el: self,
            met,
            handed,
            asked: false,
            looked: false,
            checked: Vec::new(),
            looked_up: Vec::new(),
            ended: Vec::new(),
            refusal: None,
        };
        let answer = tactics.run(tree, met.call, task, &mut here);
        here.el.tasks.calls.push((Some(met.e), answer.steps));
        let asked = [here.asked, here.looked];
        (answer, asked, here.refusal, here.checked)
    }

    fn make(&mut self, met: &Rc<Met>, when: When) -> Res<Came> {
        self.look_ups_end(met, false)?;
        if !matches!(self.door(met), Door::NoTerm(_))
            && let Err(no) = self.entries_end(met, when)
        {
            // (in a row, a call's ceiling may come before it finds fault with a recursive call)
            let tried = met.row.is_some() && matches!(no.matter, Matter::OfAMatch { .. });
            let first = if tried {
                self.ask_if_it_breaks_off(met)?
            } else {
                None
            };
            return first.map(Came::No).ok_or(no);
        }
        if self.is_gone_past(met) || self.goes_into_no_term(met) {
            return Ok(Came::Unmade);
        }
        self.ask_the_tactic(met, self.mark(), (when == When::Last, Wanted::All))
    }

    /// If the run has stopped while a call was handed its task, that is what it was doing.
    pub fn tell_of_handing(&mut self) {
        let state = &mut self.tasks;
        let Some(met) = (state.handing.take()).filter(|it| self.told.in_hand == Some(it.e)) else {
            return;
        };
        let doing = call::Datum::Word("handing".into());
        let it = Note {
            at: self.tree.at(met.e),
            code: String::new(),
            parts: call::Parts {
                nodes: Vec::new(),
                fields: vec![("doing".into(), doing)],
            },
            is: Remark::Doing,
        };
        let k = state.remarks.len() as u32;
        state.remarks.push((it, Some(state.shown.len() as u32)));
        state.shown.push((met, Rc::default()));
        self.told.doing = Some(k);
        self.show_later(true, k);
    }

    fn ask_the_tactic(
        &mut self,
        met: &Rc<Met>,
        since: Mark,
        (at_last, mut wanted): (bool, Wanted),
    ) -> Res<Came> {
        let (door, all) = (self.door(met), wanted == Wanted::All);
        let refuse = |el: &mut Self, open| match all {
            true => Err(el.waits_in_the_end(met.cx, (met.e, met.call), met.goal, open)),
            false => Ok(Came::Unmade),
        };
        let (barred, unseen) = match door {
            Door::NoTerm(open) if all && !self.goal_is_open(met) => return refuse(self, open),
            // (it says in its own words that its goal is not known)
            Door::NoTerm(open) if all => (Some(open), None),
            Door::NoHypotheses(open) => (None, Some(open)),
            _ => (None, None),
        };
        if barred.is_some() {
            wanted = Wanted::No;
        }
        let for_words = wanted == Wanted::Words;
        if let Some(row) = (self.tasks.rows.iter_mut()).find(|it| Some(it.number) == met.row) {
            row.earlier = row
                .answers
                .as_ref()
                .filter(|_| !for_words)
                .map_or(0, Vec::len);
        }
        let once = |el: &mut Self, (holes, at_first), typed: &[Tm]| {
            el.tasks.handing = Some(met.clone());
            el.m.meter.walk(met.cx.depth().into());
            el.m.leaves_matches = true;
            let found = el.hand(met, (holes, typed), [at_first, unseen.is_some()]);
            el.m.leaves_matches = false;
            let (mut task, mut handed) = found.inspect_err(|_| el.tasks.handing = None)?;
            let seen = task.entries.iter().filter(|it| it.ty.is_some());
            el.m.meter.charge(AN_ENTRY * seen.count() as u64);
            if el.m.meter.is_past_the_limit() {
                values::limit::limit(values::Limit::Steps)
            }
            el.tasks.handing = None;
            task.stands.seeks |= for_words;
            task.stands.unread = !el.wording && el.may_leave() && el.is_all_put(met.cx);
            handed.asks_again =
                handed.hides_a_hole || handed.shows_a_hole && matches!(holes, Holes::Whole);
            task.stands.follows = el.follows(met, &handed);
            let answer = el.answer_to(met, &mut handed, (&mut task, for_words));
            Res::Ok((answer, handed, task))
        };
        // (an instance may take what the task was handed with no type)
        let mut typed = Vec::new();
        let mut ask = |el: &mut Self, how| loop {
            let asked = once(el, how, &typed)?;
            let had = typed.len();
            typed.extend(asked.1.over_bare.take());
            if typed.len() == had || asked.0.1.is_some() {
                return Res::Ok(asked);
            }
            (el.tasks.calls.last_mut().into_iter()).for_each(|it| it.0 = None);
            // (the core's steps are told two and a half times)
            el.m.meter.tick_steps(asked.1.spent.get() / 5 * 2);
        };
        let mut asked = ask(self, (Holes::Whole, true))?;
        if asked.1.lean
            && unseen.is_none()
            && asked.0.1.is_none()
            && !matches!(asked.0.0.said, Said::Term(_))
        {
            (self.tasks.calls.last_mut().into_iter()).for_each(|it| it.0 = None);
            asked = ask(self, (Holes::Whole, false))?;
        }
        let no = |it: &Answer| matches!(&it.said, Said::No(no) if no.open.is_none());
        // (what holds a hole may serve by its type)
        if asked.1.shows_a_hole
            && asked.1.checked.is_empty()
            && no(&asked.0.0)
            && let again = ask(self, (Holes::Hidden, false))?
            && let Said::Term(_) = again.0.0.said
        {
            asked = again;
        }
        // (what was not found over an unknown value may be found when the hole is filled, and the refusal says so)
        if asked.1.hides_a_hole
            && asked.1.checked.is_empty()
            && no(&asked.0.0)
            && let again = ask(self, (Holes::Shown, false))?
            && let Said::No(_) = again.0.0.said
        {
            asked = again;
        }
        let ((mut answer, refusal), handed, task) = asked;
        if let (Some(open), true, None) = (unseen, handed.wanted.get(), &refusal) {
            return refuse(self, open);
        }
        let last = self.tasks.calls.len() - 1;
        if matches!(&answer.said, Said::No(no) if no.open.is_some() || for_words) {
            self.tasks.calls[last].0 = None;
        }
        let taken = match answer.said {
            Said::No(_) | Said::Limit(Limit::Body) => !for_words || refusal.is_none(),
            Said::Limit(_) => !for_words,
            _ => wanted == Wanted::All || !for_words && refusal.is_some(),
        };
        if !taken {
            if let Said::Limit(it) = answer.said {
                self.looks.felt(it);
            }
            return barred.map_or(Ok(Came::Unmade), |open| refuse(self, open));
        }
        let making = call::Datum::Number(false, last as u64);
        (answer.notes.iter_mut())
            .for_each(|it| it.parts.fields.push(("@making".into(), making.clone())));
        let (handed, shows) = (Rc::new(handed), |it: &call::Parts| !it.fields.is_empty());
        if let Some(row) = (self.tasks.rows.iter_mut()).find(|it| Some(it.number) == met.row) {
            row.tasks.push((met.clone(), task, handed.clone()));
        }
        let shown = answer.notes.iter().any(|it| shows(&it.parts))
            || matches!(&answer.said, Said::No(no) if shows(&no.parts));
        let (state, notes) = (&mut self.tasks, answer.notes.into_iter());
        let (shown, first) = (
            shown.then_some(state.shown.len() as u32),
            state.remarks.len(),
        );
        state
            .shown
            .extend(shown.map(|_| (met.clone(), handed.clone())));
        state.remarks.extend(notes.map(|it| (it, shown)));
        let notes = first as u32..state.remarks.len() as u32;
        if let Some(refusal) = refusal {
            for k in notes {
                if let Remark::Advice | Remark::Note = self.tasks.remarks[k as usize].0.is {
                    self.remark(k);
                }
            }
            return Err(refusal);
        }
        if self.is_gone_past(met) || handed.undone.get() {
            return Ok(Came::Unmade);
        }
        if let Some(goal) = met.goal.filter(|_| handed.met_a_hole.get()) {
            if !met.tactic(self).leaves_unread {
                self.reads_what_was_left(met, &handed.checked, &[])?;
            }
            let (what, role) = (BlankOrigin::StandIn, Role::Hole);
            let waits = self.blank(met.cx, goal.ty, self.tree.at(met.e), what, role);
            return Ok(Came::Term(waits.1, goal.ty));
        }
        for k in notes.clone() {
            match self.tasks.remarks[k as usize].0.is {
                Remark::Note | Remark::Later | Remark::Advice => continue,
                Remark::Hover => self.hover(met.cx, || {
                    Noted::Plain(Hovered::Head(met.e), Shows::Account(k))
                }),
                Remark::Doing => {
                    (self.told.doing, self.told.steps_of_the_call) = (Some(k), answer.steps)
                }
            }
            self.show_later(true, k);
        }
        match answer.said {
            Said::Term(term) => {
                let lists = self.lists_around(met.cx);
                if let Some(k) = lists.filter(|_| met.goes_by_hypotheses(self)) {
                    let open = [handed.open.len(), handed.levels.len(), handed.to_come.len()];
                    self.went_by_the_hypotheses(k, met, open == [0; 3]);
                }
                self.remarks(met.cx, notes.clone());
                self.take(met, &handed, since, term, notes)
            }
            Said::No(no) => {
                let open = no.open.map(|(level, k)| match level {
                    true => On::Level(handed.levels[(k - FIRST_BLANK) as usize]),
                    false => On::Blank(BlankId(k)),
                });
                let open = open.filter(|&on| !self.hangs_on_a_hole(on));
                let heard = Heard {
                    at_last,
                    rank: no.says_little,
                    goal_fails: no.goal_fails,
                    broke_off: no.broke_off(),
                    declined: false,
                    open,
                    answer: self.tasks.nos.len() as u32,
                    notes,
                };
                let values = handed
                    .withheld
                    .iter()
                    .map(|&l| self.m.value_at(met.cx.k, l));
                let behind = Vec::from_iter(values).into_iter();
                let behind = Vec::from_iter(behind.filter_map(|v| self.first_open(v)));
                let blanks = handed.open.iter().map(|c| On::Blank(c.id));
                let levels = handed.levels.iter().map(|&p| On::Level(p));
                let around = self.variables_wait_for(met);
                let waited = [self.call_waits_for(met), self.text_waits_for(met), around];
                let mut in_its_goal = Vec::new();
                (met.goal).inspect(|it| self.open_as_read(met.cx, it.ty, &mut in_its_goal));
                let comes = |&on: &On| {
                    !matches!(on, On::Blank(b) if self.tasks.in_vain.contains_key(&b))
                        && !self.hangs_on_a_hole(on)
                };
                let all = open.into_iter().chain(blanks).chain(levels);
                let all = all.chain(behind).chain(waited.into_iter().flatten());
                let all = Vec::from_iter(all.filter(comes));
                let beside = all.first().copied();
                if beside.is_some()
                    && around.is_none()
                    && all.iter().all(|on| in_its_goal.contains(on))
                {
                    self.tasks.for_a_goal.insert(heard.answer, all);
                }
                if beside.is_some() || heard.rank == No::STANDS {
                    self.tasks.for_now.insert(heard.answer, beside);
                }
                self.tasks.nos.push((no, shown));
                Ok(Came::No(heard))
            }
            Said::Limit(limit) => crate::drive::meet(limit),
            Said::Declined(_) => Ok(Came::No(Heard {
                at_last,
                rank: No::STANDS,
                goal_fails: false,
                broke_off: false,
                declined: true,
                open: None,
                answer: u32::MAX,
                notes,
            })),
        }
    }

    fn remarks(&mut self, cx: Cx, notes: impl Iterator<Item = u32>) {
        for k in notes {
            match (self.tasks.remarks[k as usize].0.is, self.lists_around(cx)) {
                (Remark::Note, Some(lists)) => self.tasks.lists[lists].notes.push(k),
                (Remark::Note, None) => self.remark(k),
                _ => {}
            }
        }
    }

    pub fn knows(&mut self, mut answers: Answers) {
        self.unifier.at_the_bound = take(&mut answers.at_the_bound);
        self.unifier.judged = take(&mut answers.judged);
        self.tasks.answers = answers;
    }

    /// What the tactics have said goes out with the group. Returns what a run for words may take.
    pub fn tell_of_calls(&mut self, made: &mut Made) -> Answers {
        let all = || {
            made.stop
                .iter()
                .flat_map(|it| [it].into_iter().chain(&it.also))
        };
        all()
            .filter_map(|no| no.text)
            .for_each(|text| self.tell_what_was_left(text));
        for no in all() {
            if let Matter::ByATactic { answer, .. } = no.matter {
                self.show_later(false, answer);
            }
        }
        let state = take(&mut self.tasks);
        (state.rows.iter()).for_each(|it| self.tactics.row_ends(it.number));
        made.calls = state.calls;
        (made.nos, made.remarks) = (state.nos, state.remarks);
        let at_the_bound = take(&mut self.unifier.at_the_bound);
        Answers {
            at_the_bound,
            judged: take(&mut self.unifier.judged),
            ..state.answers
        }
    }

    /// What the calls say in whose last terms the refused text stands; the innermost shows what it had left.
    fn tell_what_was_left(&mut self, refused: TmId) {
        let mut left = take(&mut self.tasks.left);
        let holds = |it: &&mut Left| self.find_text(it.text, |t| t == refused).is_some();
        let mut all = Vec::from_iter(left.iter_mut().filter(holds));
        if let Some(Left { met, ty, .. }) = all.last_mut()
            && let Some(ty) = ty.take()
        {
            let (left, tactic) = (self.show(met.cx, ty), self.tree[met.call].tactic);
            let kind = NoteKind::Call(OfACall::Left(left));
            self.note(self.tree.at(met.e), kind, vec![Thing::Item(tactic)]);
        }
        let notes = Vec::from_iter(all.into_iter().rev().flat_map(|it| take(&mut it.notes)));
        self.tasks.left = left;
        for k in notes {
            let is = self.tasks.remarks[k as usize].0.is;
            if matches!(is, Remark::Later | Remark::Advice) {
                self.remark(k);
            }
        }
    }

    /// The terms in a remark, or else in a no, are shown with the group's.
    fn show_later(&mut self, remark: bool, k: u32) {
        let (state, k) = (&self.tasks, k as usize);
        let task = if remark {
            state.remarks[k].1
        } else {
            state.nos[k].1
        };
        let Some((met, handed)) = task.map(|it| state.shown[it as usize].clone()) else {
            return;
        };
        self.tell_later_in_parts(move |el, made| {
            let (parts, task) = match remark {
                true => Some(&mut made.remarks[k]).map(|it| (&mut it.0.parts, &mut it.1)),
                false => Some(&mut made.nos[k]).map(|it| (&mut it.0.parts, &mut it.1)),
            }
            .expect("it is kept");
            if task.take().is_some() && !parts.fields.is_empty() {
                Told::for_a_call(el, |el| el.as_told(&met, &handed, parts));
            }
        });
    }

    fn remark(&mut self, k: u32) {
        self.note(
            self.tasks.remarks[k as usize].0.at,
            NoteKind::Tactic(k),
            Vec::new(),
        );
        self.show_later(true, k);
    }

    /// The refusal of a call whose tactic has said no.
    fn refused(&mut self, met: &Met, heard: Heard) -> Finding {
        if heard.declined {
            let why = "this tactic gave no answer. Write the term by hand";
            return Finding::declined(self.tree.at(met.e), why);
        }
        let (answer, notes) = (heard.answer, heard.notes);
        if heard.rank == No::STANDS
            && let Some(no) = self.left_to_the_tactic(met)
        {
            return no;
        }
        notes.for_each(|k| {
            if self.tasks.remarks[k as usize].0.is == Remark::Note {
                self.remark(k);
            }
        });
        if let Some(no) = self.lists_what_is_not_admitted(met) {
            return no;
        }
        self.names_a_hole(met);
        let no = &self.tasks.nos[answer as usize].0;
        let kind = no.kind();
        let found = Finding::new(no.at, Matter::ByATactic { kind, answer });
        // (what it has waited for in vain was rigid in its task)
        let waited = |el: &mut Self| {
            let on = (heard.at_last && !heard.goal_fails).then(|| el.call_waits_for(met))??;
            (el.is_older(met.begun, on) && !el.hangs_on_a_hole(on)).then_some(on)
        };
        let beside = self.tasks.for_now.get(&answer).copied().flatten();
        match heard.open.or_else(|| waited(self)).or(beside) {
            Some(on) => found.about(meta(on)),
            None => found,
        }
    }

    /// The tactic names a hole as what is not determined.
    pub fn is_refused_for_a_hole(&self, no: &Finding) -> bool {
        let Matter::ByATactic { answer, .. } = no.matter else {
            return false;
        };
        matches!(self.tasks.nos[answer as usize].0.open,
            Some((false, k)) if self.hangs_on_a_hole(On::Blank(BlankId(k))))
    }

    fn lists_what_is_not_admitted(&self, met: &Met) -> Option<Finding> {
        self.not_admitted_among(met, |_| true)
    }

    fn not_admitted_among(&self, met: &Met, these: impl Fn(&TmId) -> bool) -> Option<Finding> {
        use DependsOnUnadmitted::{DataTypeOfAConstructorNotAdmitted, NotAdmitted};
        let missing = |g: &Item| self.looks.row(*g).kernel == Kernel::Unadmitted;
        met.listed().filter(|it| these(&it.text)).find_map(|it| {
            let call = self.tree.at(it.text);
            let no = match self.tree[it.text] {
                Text::Global(g, _) | Text::FromOutside(g) if missing(&g) => NotAdmitted {
                    item: Thing::Item(g),
                },
                Text::Con(all) if self.tree[all].iter().any(missing) => {
                    DataTypeOfAConstructorNotAdmitted { call }
                }
                _ => return None,
            };
            Some(no.at(call))
        })
    }

    /// A note on each variable in the call's text that is bound to a hole.
    fn names_a_hole(&mut self, met: &Met) {
        let (tree, mut all) = (self.tree, Vec::new());
        if !self.sketch || self.has_a_hole(met.e) {
            return;
        }
        let mut seen = Set::default();
        tree.walk(met.e, |t| {
            if let Text::Var(x) = tree[t] {
                all.extend((!all.contains(&x)).then_some(x));
            }
            seen.insert(t)
        });
        for x in all {
            if let Some(Named::Level(l)) = self.named(met.cx, x)
                && let value = self.m.value_at(met.cx.k, l)
                && self.role_of(value) == Some(Role::Hole)
            {
                let of = vec![Thing::Item(tree[met.call].tactic), Thing::Var(x)];
                self.note(tree.at(met.e), NoteKind::Call(OfACall::BoundToAHole), of);
            }
        }
    }

    /// The refusal of a recursive call in a list that still waits for what the tactic has not found (matches §11.2a).
    fn left_to_the_tactic(&mut self, met: &Met) -> Option<Finding> {
        let all = self.calls_that_wait().filter(|b| b.0 >= met.begun.blanks);
        Vec::from_iter(all)
            .into_iter()
            .find_map(|b| self.is_open(b).then(|| self.why_a_call_waits(b))?)
    }

    /// In a run for words a `let`'s body is read past a tactic's no in its value, with a hole for that, if the value is a proof and
    /// nothing is open.
    pub fn past_a_no(&mut self, cx: Cx, ty: Val, no: &Finding) -> Option<Out> {
        let reads_on = self.wording
            && !self.is_trying()
            && self.no_of(no).is_some()
            && (self.open_now().iter()).all(|on| matches!(on, On::Level(_)));
        (reads_on && !is_plainly_data(self.m, cx.k, ty)).then(|| {
            self.tasks.past_a_no = true;
            (self.blank(cx, ty, no.at, BlankOrigin::StandIn, Role::Hole)).1
        })
    }

    /// The tactic's no that the refusal is.
    fn no_of(&self, found: &Finding) -> Option<&No> {
        match found.matter {
            Matter::ByATactic { answer, .. } => Some(&self.tasks.nos[answer as usize].0),
            _ => None,
        }
    }

    /// What a tactic has chosen for blanks, closed as they were handed, and then for levels.
    fn chosen(
        &mut self,
        met: &Met,
        at: Place,
        blanks: &[hand::Closed],
        levels: &[u32],
        found: &[Option<Tm>],
    ) -> Res {
        let differ = |cx, [it, chosen]: [Val; 2]| {
            move |el: &mut Self, reason| {
                let (expected, actual) = (el.show(cx, it), el.show(cx, chosen));
                let no = TypeMismatch::ChosenByATactic {
                    expected,
                    actual,
                    reason,
                };
                no.at(at)
            }
        };
        for (&p, t) in levels.iter().zip(found.iter().skip(blanks.len())) {
            if let Some(Node::Type(l)) = t.map(|t| self.m.node(t)) {
                // (it was handed in its join with its bound)
                let (own, cx, late) = (self.m.level_param(p), met.cx, Late::Types);
                let least = self.with_bounds(own);
                let least = self.level_by(least, |q| (q != p).then_some(q));
                let both = [own, self.m.level_max(least, l)].map(|l| self.m.universe_at(l));
                self.same(Site::new(cx, at, late), None, both, false, differ(cx, both))?;
            }
        }
        // (an instance is the look-up's first, and a term that waits is its text's)
        let mut all = Vec::from_iter(blanks.iter().zip(found));
        all.sort_by_key(|it| self.role(it.0.id) != Role::Free);
        for (c, f) in all {
            let Some(f) = *f else { continue };
            let chosen = self.at_its_arguments(met.cx, c, f);
            let id = c.id;
            let (k, ty, late) = (self.m.row(id).cx, self.m.row(id).ty, Late::Types);
            let (cx, it) = (
                self.with_values(self.origin(id).cx, k),
                self.m.blank(id, k.env),
            );
            match self.role(id) {
                _ if !self.is_open(id) => {}
                Role::Free | Role::Instance => {}
                _ => continue,
            }
            let (site, both) = (Site::new(cx, at, late), [it, chosen]);
            self.same(site, Some(ty), both, false, differ(cx, both))?;
        }
        match found.iter().any(Option::is_some) {
            true => self.settle(),
            false => Ok(()),
        }
    }

    /// The blank `p` was left out as parameter `k` of `head`, which stands in the terms.
    fn keeps_its_bound(&mut self, head: Item, (k, p): (usize, u32), all: &[Tm]) {
        let (Kernel::Def(d) | Kernel::Sealed(d)) = self.looks.row(head).kernel else {
            return;
        };
        let (d, terms, mut found) = (self.m.def_id(d), self.m.terms, None);
        let names = |l: &Level| terms.level_pairs(*l).any(|it| it == (p, 0));
        let mut seen = Set::default();
        for &t in all {
            values::data::any_node(terms, t, &mut seen, |it| {
                if let Node::Def(its, ls) = it
                    && its == d
                    && terms.levels(ls).get(k).is_some_and(names)
                {
                    found = Some(&terms.levels(ls)[..k]);
                }
                found.is_some()
            });
        }
        if let Some(bound) = found.and_then(|earlier| self.bound_at(head, earlier)) {
            self.bound_level(p, bound);
        }
    }

    /// What a recursive call is given counts for the definition, also if the call is not used. A form takes no call.
    pub(super) fn with_the_calls_left(
        &mut self,
        cx: Cx,
        e: TmId,
        served: impl Iterator<Item = usize>,
        tm: Tm,
    ) -> Tm {
        let all = &self.tasks.served;
        let served = Vec::from_iter(served.filter(|&k| all.get(k).is_some_and(|it| !it.3)));
        let calls = self.served_at(cx, served.into_iter()).into_iter();
        let mut idle = Vec::from_iter(calls.map(|(call, ty)| (e, [call, self.quote(cx, ty)])));
        idle.retain(|it| {
            let mut seen = Set::default();
            values::data::any_node(self.m.terms, it.1[0], &mut seen, |n| {
                matches!(n, Node::Def(..))
            })
        });
        self.but_those_in(tm, &mut idle);
        let idle = Vec::from_iter(idle.into_iter().map(|it| it.1));
        self.under_lets(cx, values::Name(0), &idle, false, tm)
    }

    /// A variable needs no question.
    fn owe_entry(&mut self, met: &Met, tm: Tm, ty: Tm, text: TmId) {
        if self.m.terms.var(tm).is_none() {
            self.owe_term(met.cx, [tm, ty], self.tree.at(text), !met.outer.is_empty());
        }
    }

    /// Those of the terms are left that do not stand in `whole`.
    fn but_those_in(&mut self, whole: Tm, left: &mut Vec<(TmId, [Tm; 2])>) {
        left.retain(|it| self.m.terms.var(it.1[0]).is_none());
        let (mut work, mut seen) = (vec![(whole, 0)], Set::default());
        while let Some((t, under)) = work.pop().filter(|_| !left.is_empty()) {
            let (terms, weight) = (self.m.terms, self.m.terms.weight(t));
            if left.iter().any(|it| terms.weight(it.1[0]) <= weight) && seen.insert((t, under)) {
                self.m.meter.walk(1);
                let begins = |el: &mut Self, it: Tm| match (terms.app(t), terms.app(it)) {
                    (Some((f, all)), Some((g, some))) if terms.tag(f) == terms.tag(g) => {
                        let it = (some.len() < all.len()).then(|| el.m.shift(it, under));
                        let it = it.and_then(|it| terms.app(it));
                        it.is_some_and(|it| it.0 == f && all.starts_with(it.1))
                    }
                    _ => false,
                };
                left.retain(|it| {
                    self.which_call(&it.1[..1], t, under).is_none() && !begins(self, it.1[0])
                });
                work.extend(terms.kids(t).map(|(c, more)| (c, under + more)));
            }
        }
    }

    /// The variable `x`, which the call's term names, stands there once, where the kernel checks it against a type that is stated.
    /// From `outer` on the variables are those of the context.
    /// If it is the whole term, its type `ty` has to be the goal as it stands.
    fn hands_back(&mut self, met: &Met, mut t: Tm, [x, outer]: [u32; 2], ty: Val) -> bool {
        let terms = self.m.terms;
        if terms.var(t) == Some(x) {
            let mut is = |it| it == ty || self.quote(met.cx, it) == self.quote(met.cx, ty);
            return met.goal.is_some_and(|it| is(it.ty));
        }
        if met.tactic(self).sees_all {
            return false;
        }
        while terms.var(t) != Some(x) {
            let names = |it: &&(Tm, u32)| terms.mentions(it.0, x + it.1, x + it.1 + 1);
            let kids = Vec::from_iter(terms.kids(t));
            let (last, before) = kids.split_last().expect("it names the variable");
            let mut holds = before.iter().filter(names);
            let on = match (holds.next(), holds.next()) {
                (None, _) => *last,
                (Some(&it), None) if !names(&last) => it,
                _ => return false,
            };
            let states = |f| match terms.node(f) {
                Node::Var(k) => k >= outer,
                it => matches!(it, Node::Def(..)),
            };
            t = match terms.node(t) {
                Node::Coe([.., it]) | Node::Let(_, it, _) | Node::The(_, it) if on == (it, 0) => it,
                Node::App(f, _) if states(f) => on.0,
                _ => return false,
            };
        }
        true
    }

    /// The answer of a call, taken where the call stands.
    fn take(
        &mut self,
        met: &Rc<Met>,
        h: &Handed,
        since: Mark,
        mut it: call::Term,
        notes: Range<u32>,
    ) -> Res<Came> {
        let (cx, at, mut roots) = (met.cx, self.tree.at(met.e), Vec::new());
        let tactic = Thing::Item(self.tree[met.call].tactic);
        it.each_root(&mut |root| {
            roots.push(*root);
            *root = roots.len() as u32 - 1;
        });
        let left_out = |&(head, at, k): &(Item, Place, u32)| {
            let it = self.level_left_out(Thing::Item(head), k as usize, at);
            self.m.terms.atom(it).expect("a new level").0
        };
        let named = Vec::from_iter(it.levels.iter().map(left_out));
        let Some(mut all) = self.taken(h, (None, &named), (&it.nodes, &roots), it.rests.len())
        else {
            return Err(Finding::internal(at, "a tactic's term cannot be read"));
        };
        let it_is = met.tactic(self);
        let as_terms = it_is.matches || it_is.goes_by_types();
        let twins = met.listed().filter_map(|it| match &it.is {
            Is::Name(given) if as_terms => Some((self.twin_here(it.text)?, &given.first()?.2[..])),
            _ => None,
        });
        let twins = Vec::from_iter(twins);
        for (k, t) in all.iter_mut().enumerate().filter(|_| !twins.is_empty()) {
            let under = h.entries_past() + if k == 0 { it.rests.len() } else { 0 };
            *t = by_twins(self.m, &twins, *t, under as u32);
        }
        if self.infers_by_value(cx) && self.group_holds(crate::text::UNFOLD) {
            all[0] = self.parts_by_value(met, all[0], (h.entries_past() + it.rests.len()) as u32);
        }
        for (&(head, _, k), &p) in it.levels.iter().zip(&named) {
            self.keeps_its_bound(head, (k as usize, p), &all);
        }
        let here = |el: &mut Self, root: u32| el.in_context(h, &[], all[root as usize]);
        self.look_ups_end(met, true)?;
        // (also of an entry that the tactic has not opened)
        for it in met.entries().filter(|it| it.may_be_open()) {
            if met.tactic(self).matches && !self.nothing_waits() {
                let marks = [it.from, it.to, self.mark()];
                self.horizon_between(marks, Ends::AnEntry(Ending::Matched))?;
            }
        }
        if self.is_gone_past(met) {
            return Ok(Came::Unmade);
        }
        let mut named = Vec::new();
        (met.entries()).for_each(|it| self.open_in_what_is_owed(met, it, &mut named));
        named.retain(|&on| !h.own.iter().any(|it| it.1.has(on)));
        all.iter().for_each(|&t| self.all_open(t, &mut named));
        // (of an entry with blanks the task lists an instance, by value)
        let open = |text| (h.own.iter()).any(|it| it.0 == text && !it.1.blanks.is_empty());
        let unasked =
            |read: &&Reading| open(read.text) || it.dropped.iter().all(|it| it.0 != read.text);
        let (mut read, mut for_good) = (Vec::new(), false);
        for it in met.args.iter().flat_map(Arg::readings).filter(unasked) {
            // (levels between which an equation waits are not free)
            let waiting = self.still_waiting(it.from).into_iter();
            let mut tied = waiting.filter(|it| it.0.is_err()).flat_map(|it| it.3);
            let tied = tied.find(|on| named.contains(on) && !self.is_older(it.from, *on));
            match tied.map_or_else(|| self.over_its_own(met, it), |on| Ok(Err(on)))? {
                Ok(both) => read.push((it.text, both)),
                Err(waits) => {
                    named.push(waits);
                    for_good = true;
                    read.push((it.text, [it.tm, self.quote(cx, it.ty)]));
                }
            }
        }
        self.own_are_gone(met, since, (named, for_good))?;
        for &(text, tm, ty) in &it.dropped {
            let (tm, ty) = (here(self, tm), here(self, ty));
            self.owe_entry(met, tm, ty, text);
        }
        let ty = match (met.goal, it.ty) {
            (Some(goal), None) => goal.ty,
            (None, Some(ty)) => {
                let ty = here(self, ty);
                self.eval(cx, ty)
            }
            (Some(_), _) => return Err(Internal::TacticGaveATypeWhereItIsChecked { tactic }.at(at)),
            _ => return Err(Internal::TacticGaveNoTypeWhereItStatesOne { tactic }.at(at)),
        };
        if !met.tactic(self).leaves_unread {
            self.reads_what_was_left(met, &h.checked, &it.rests)?;
        } else {
            let mut left = self.read_on_demand(met);
            left.retain(|t| !h.checked.contains(t) && it.rests.iter().all(|it| it.0 != *t));
            let inside = self.inside_a_call(cx);
            for text in left {
                // (a hole in an entry is shown)
                match self.has_a_hole(text) && met.listed().any(|it| it.text == text) {
                    true => self.reads_for_the_kernel(met, text)?,
                    false => self.leave_in_reserve(inside, text, ty, met.begun)?,
                }
            }
        }
        let (mut rests, inside) = (Vec::new(), self.inside_a_call(cx));
        let served = self.tasks.served.len();
        for &(text, left) in &it.rests {
            let goal = match left {
                Some(left) => {
                    let left = here(self, left);
                    Goal::part(self.eval(cx, left))
                }
                None => Goal {
                    want: false,
                    ..met.goal.unwrap_or(Goal::part(ty))
                },
            };
            if left.is_some() && self.tells() {
                let (met, ty, notes) = (met.clone(), Some(goal.ty), notes.clone());
                (self.tasks.left).push(Left {
                    text,
                    met,
                    ty,
                    notes,
                });
            }
            let (whole, x) = (all[it.term as usize], it.rests.len() - rests.len() - 1);
            let (x, outer) = (x as u32, (h.entries_past() + it.rests.len()) as u32);
            let stays = self.m.terms.mentions(whole, x, x + 1);
            let want =
                stays && self.may_leave() && !self.hands_back(met, whole, [x, outer], goal.ty);
            let tm = self.check(inside, text, Goal { want, ..goal })?.tm;
            rests.push(tm);
            if !stays {
                let both = [tm, self.quote(cx, goal.ty)];
                self.owe_term(cx, both, self.tree.at(text), true);
            } else {
                // (it may have been taken apart)
                read.push((text, [tm, self.quote(cx, goal.ty)]));
            }
        }
        if self.is_in_a_type(cx) {
            let unread = vec![self.mk(Node::Star); rests.len()];
            let own = self.in_context(h, &unread, all[it.term as usize]);
            let call = |t| matches!(self.tree[t], Text::Call(_));
            let plain = |it: &&Reading| self.find_text(it.text, call).is_none();
            let entries = met.args.iter().flat_map(Arg::readings).filter(plain);
            let entries = Vec::from_iter(entries.map(|it| it.tm));
            let texts = it.rests.iter().map(|it| it.0).collect();
            self.a_tactic_has_made(cx, met.e, own, &entries, texts);
        }
        let tm = self.in_context(h, &rests, all[it.term as usize]);
        self.but_those_in(tm, &mut read);
        (read.into_iter()).for_each(|(text, [tm, ty])| self.owe_entry(met, tm, ty, text));
        // (a call that states its type gets no name, and stands where the kernel infers)
        let tm = match met.goal {
            Some(_) => {
                self.named_if_large(cx, met.e, ty, tm, [met.served.clone(), served..usize::MAX])?
            }
            None if !self.states_its_type(cx, tm) => {
                let ty = self.quote(cx, ty);
                self.mk(Node::The(ty, tm))
            }
            None => tm,
        };
        let tm = self.with_the_calls_left(cx, met.e, met.served.clone(), tm);
        Ok(Came::Term(Out::term(tm), ty))
    }
}

/// A name with its twin, and what the name is passed here.
type Twin<'a> = ((values::DefId, usize, Tm), &'a [Tm]);

/// A name in a list of equations or hypotheses is used as in any term: by its twin. The term stands under so many more variables.
fn by_twins(m: &mut values::Machine, twins: &[Twin], t: Tm, under: u32) -> Tm {
    m.meter.probe();
    m.rewrite(t, &mut |m, t, bound| {
        let (f, args) = values::data::spine(m.terms, t);
        let (d, levels) = m.terms.def(f)?;
        let &((_, n, call), given) = twins.iter().find(|it| it.0.0 == d)?;
        let under = under + bound;
        let mut both = given.get(..n)?.iter().zip(args.get(..n)?);
        both.all(|(&a, &b)| m.shift(a, under) == b).then_some(())?;
        let (twin, kept) = values::data::spine(m.terms, call);
        let place = |x| n - 1 - m.terms.var(x).expect("a parameter") as usize;
        let kept = Vec::from_iter(kept.into_iter().map(place).chain(n..args.len()));
        let kept = Vec::from_iter(kept.into_iter().map(|k| by_twins(m, twins, args[k], under)));
        let twin = m.reference(Node::Def(m.terms.def(twin)?.0, levels));
        Some(m.out().app(twin, &kept))
    })
}

impl El<'_, '_> {
    /// What the call has taken of a `let` that its text does not name, the whole or a field, is put in computed, if the form then takes
    /// fewer variables. The term `t` stands under so many more variables than the call.
    fn parts_by_value(&mut self, met: &Met, t: Tm, under: u32) -> Tm {
        let cx = met.cx;
        let part = |m: &mut values::Machine, t: Tm, under: u32| {
            let (mut head, mut fields) = (t, Vec::new());
            while let Node::Proj(of, _) = m.node(head) {
                fields.push(std::mem::replace(&mut head, of));
            }
            let x = m.terms.var(head)?.checked_sub(under)?;
            let (l, var) = (cx.depth() - 1 - x, m.out().var(x));
            (m.entry_at(cx.k, l) == values::Entry::Let).then_some(())?;
            let here = (fields.iter().rev()).fold(var, |of, &it| m.out().remake(it, &[of]));
            Some((here, l))
        };
        let (mut all, mut computed) = (Vec::new(), values::Map::default());
        self.m.rewrite(t, &mut |m, t, bound| {
            all.push(part(m, t, under + bound)?);
            Some(t)
        });
        let (tree, mut written) = (self.tree, Vec::new());
        tree.walk(met.e, |t| {
            if let (Text::Var(x), false) = (tree[t], all.is_empty())
                && let Some(Named::Level(l)) = self.named(cx, x)
            {
                written.push(l);
            }
            !all.is_empty()
        });
        let (mut seen, around) = (Set::default(), self.functions_around(cx));
        for (here, l) in all {
            if !seen.insert(here) || written.contains(&l) {
                continue;
            }
            let (value, whole) = (self.eval(cx, here), self.m.terms.var(here).is_some());
            let ty = whole.then(|| self.m.type_at(cx.k, l));
            let less = |el: &mut Self| {
                let it = el.computed(cx.k, value, ty.unwrap_or(Val::NONE))?;
                let mut takes = |t| el.closing_with(cx, &[], &[t], (false, true), &|_| false, &[]);
                let (before, after) = (takes(here).ok()?, takes(it).ok()?);
                let goes = |l| !after.keeps(l) && el.m.entry_at(cx.k, l) != values::Entry::Let;
                let recurs = around.iter().any(|it| after.keeps(it.1));
                let less = before.levels().into_iter().any(goes);
                (less && !recurs && !el.m.terms.hole(it)).then_some(it)
            };
            let outer = std::mem::replace(&mut self.lifts.for_a_form, true);
            let less = values::view::within(self, |el| el.m, 1 << 16, less);
            self.lifts.for_a_form = outer;
            computed.extend(less.flatten().map(|it| (here, it)));
        }
        match computed.is_empty() {
            true => t,
            false => self.m.rewrite(t, &mut |m, t, bound| {
                let it = *computed.get(&part(m, t, under + bound)?.0)?;
                Some(m.shift(it, under + bound))
            }),
        }
    }

    /// What is written with a hole is not admitted, but for a term in reserve that was never read.
    pub fn all_holes_are_met(&self) -> Res {
        let tree = self.tree;
        if self.holes_met() > 0 || !self.group_holds(HOLE) || self.mode.ask != Ask::Whole {
            return Ok(());
        }
        if !self.sketch {
            self.no_hole_is_spared_past_a_no()?;
        }
        let (mut all, spared) = ((0..tree.tms()).map(TmId::new), self.holes_in_reserve());
        let unmet = |t: &TmId| matches!(tree[*t], Text::Hole { .. }) && !spared.contains(t);
        (all.find(unmet)).map_or(Ok(()), |t| {
            Err(Finding::internal(
                tree.at(t),
                "antt did not check this hole",
            ))
        })
    }

    pub fn holes_in_reserve(&self) -> Vec<TmId> {
        let (tree, mut all) = (self.tree, Vec::new());
        for t in self.read.in_reserve() {
            tree.walk(t, |it| {
                all.extend(matches!(tree[it], Text::Hole { .. }).then_some(it));
                true
            });
        }
        all
    }

    /// The texts for which the task has not asked.
    fn reads_what_was_left(
        &mut self,
        met: &Met,
        asked: &[TmId],
        placed: &[(TmId, Option<call::Root>)],
    ) -> Res {
        let left = |text: &TmId| !asked.contains(text) && placed.iter().all(|it| it.0 != *text);
        // (a bare name needs no reading, if it is admitted)
        if met.tactic(self).reads == Reads::OnDemand {
            self.not_admitted_among(met, left).map_or(Ok(()), Err)?;
        }
        let mut all = self.read_on_demand(met).into_iter().filter(left);
        all.try_for_each(|text| self.reads_for_the_kernel(met, text))
    }

    fn reads_for_the_kernel(&mut self, met: &Met, text: TmId) -> Res {
        let it = self.reading(met.cx, text, Some(Reads::Applied), false)?;
        let ty = self.quote(met.cx, it.ty);
        self.owe_entry(met, it.tm, ty, text);
        Ok(())
    }
}

/// Where a running task asks.
struct Here<'e, 'a, 'h> {
    el: &'e mut El<'a, 'h>,
    met: &'e Met,
    handed: &'e Handed,
    /// it has asked something, but for look-ups that were decided
    asked: bool,
    looked: bool,
    checked: Vec<TmId>,
    looked_up: Vec<Tm>,
    /// the readings that have been settled for the last time
    ended: Vec<usize>,
    refusal: Option<Finding>,
}

impl El<'_, '_> {
    fn terms_of_a_task(&mut self, h: &Handed, own: &Own, it: &Terms) -> Option<Vec<Option<Tm>>> {
        let roots = Vec::from_iter(it.roots.iter().flatten().copied());
        let all = self.taken(h, (Some(own), &[]), (&it.nodes, &roots), 0);
        let mut all = all?.into_iter();
        let each = |root: &Option<u32>| {
            let t = root.and_then(|_| all.next())?;
            Some(self.in_context(h, &[], t))
        };
        Some(it.roots.iter().map(each).collect())
    }
}

impl Here<'_, '_, '_> {
    fn terms(&mut self, own: &Own, it: &Terms) -> Option<Vec<Option<Tm>>> {
        self.el.terms_of_a_task(self.handed, own, it)
    }

    /// Not once a text has been checked, which is not read again.
    fn hears_of(&mut self, found: &[Option<Tm>]) {
        let all = found.iter().flatten().filter(|_| self.checked.is_empty());
        all.for_each(|&it| self.handed.hears_of(self.el, it));
    }

    /// None: a call in the entry has been refused, and the row goes on.
    fn settled(&mut self, entry: TmId, found: &Terms, last: bool) -> Res<Option<Terms>> {
        let (h, at) = (self.handed, self.el.tree.at(entry));
        // (one text may be listed twice)
        let fits = |(k, it): &(usize, &(TmId, Own))| {
            let count = it.1.blanks.len() + it.1.levels.len();
            it.0 == entry && count == found.roots.len() && !self.ended.contains(k)
        };
        let own = h.own.iter().enumerate().find(fits);
        let found = own.and_then(|it| self.terms(&it.1.1, found));
        let (Some((k, (_, own))), Some(mut found)) = (own, found) else {
            return Err(Finding::internal(at, "a tactic's term cannot be read"));
        };
        let el = &mut *self.el;
        // (what the look-up has found, it finds again in its turn; what the match has found stands, if the text left the type open)
        for (c, f) in own.blanks.iter().zip(&mut found) {
            if el.role(c.id) == Role::Instance && el.is_open(c.id) {
                f.take_if(|f| self.looked_up.contains(f));
                if f.is_some() && c.has_an_open_type(el) && !el.types_decide(self.met, c.id) {
                    el.drop_filling(c.id);
                }
            }
        }
        let since = el.mark();
        let mut all = self.met.args.iter().flat_map(Arg::readings);
        let it = all.nth(k).expect("it was read");
        el.by_a_choice([self.met.begun, it.from, it.to], |el| {
            el.chosen(self.met, at, &own.blanks, &own.levels, &found)
        })?;
        if last {
            self.ended.push(k);
            el.horizon_between([it.from, it.to, since], Ends::AnEntry(Ending::Matched))?;
        }
        if el.is_gone_past(self.met) {
            return Ok(None);
        }
        let mut known = Vec::new();
        for c in &own.blanks {
            let solved = !el.is_open(c.id);
            if solved && el.names_what_it_lacks(c) {
                return Err(el.is_not_determined(entry, On::Blank(c.id)));
            }
            known.push(solved.then(|| el.as_a_function(c)));
        }
        known.extend(own.levels.iter().map(|&p| {
            let l = el.m.level_param(p);
            let l = el.m.solved_level(l);
            (!el.m.level_is_open(p)).then(|| el.mk(Node::Type(l)))
        }));
        self.hears_of(&known);
        let el = &mut *self.el;
        let known = el.hand_more(h, own, &known);
        // (what a check that waited has left open need not show in the values that the task gets)
        let mut roots = known.roots.iter().take(own.blanks.len());
        if last && !(el.sketch || el.nothing_open()) && roots.all(Option::is_some) {
            let named = el.named_outside(self.met);
            let left = el.seen(self.met, it, &named).own;
            let levels = left.levels.iter().filter(|p| !own.levels.contains(p));
            let blanks = left.blanks.iter().map(|c| On::Blank(c.id));
            if let Some(open) = blanks.chain(levels.map(|&p| On::Level(p))).next() {
                return Err(el.is_not_determined(entry, open));
            }
        }
        Ok(Some(known))
    }
}

impl Here<'_, '_, '_> {
    /// `None`: a call in it has been refused, which a row goes past; or it holds a hole.
    fn checked(&mut self, text: TmId, ty: &Terms) -> Res<Option<Terms>> {
        let (none, cx, at) = (Own::default(), self.met.cx, self.el.tree.at(text));
        let Some(&[Some(ty)]) = self.terms(&none, ty).as_deref() else {
            return Err(Finding::internal(at, "a tactic's term cannot be read"));
        };
        let el = &mut *self.el;
        let goal = Goal::wanted(el.eval(cx, ty));
        let there = el.in_its_lists(self.met);
        let there = el.with_standing(there, |it| it.aside = true);
        let undo = el.lists_around(there).and_then(|k| el.asks_in_lists(k));
        let (from, inside) = (el.mark(), el.inside_a_call(there));
        let read = |el: &mut El| {
            let found = el.check(inside, text, goal);
            found.and_then(|it| el.horizon(from, Ends::TheText).map(|()| it.tm))
        };
        // (another type than the goal is the tactic's choice)
        let the_goal = |it: Goal| el.ask(cx, None, it.ty, goal.ty) == Asked::Yes;
        let found = match self.met.goal.is_some_and(the_goal) {
            true => read(el),
            false => el.by_a_choice([self.met.begun, from, from], read),
        };
        let found = match undo {
            Some(undo) => el.was_asked_in_lists(undo, (self.met, text), found)?,
            None => Some(found?),
        };
        let Some(tm) = found else {
            self.handed.undone.set(true);
            return Ok(None);
        };
        let mut open = Vec::from_iter(el.still_waiting(from).into_iter().flat_map(|it| it.3));
        open.retain(|&on| el.is_older(from, on) && !el.hangs_on_a_hole(on));
        if open.is_empty() {
            let tm = el.m.zonk(cx.k, tm);
            let known = el.as_now_known(self.handed, cx, tm);
            let it = el.hand_more(self.handed, &none, &[Some(known)]);
            if it.roots[0].is_some() {
                el.owe_entry(self.met, tm, ty, text);
                self.checked.push(text);
                if self.met.lists != 0 {
                    el.tasks.lists[self.met.place()].checked.push(text);
                }
                return Ok(Some(it));
            }
            ([tm, known].into_iter()).for_each(|t| el.all_open(t, &mut open));
            if self.met.goal.is_some() && open.iter().any(|&on| el.hangs_on_a_hole(on)) {
                self.checked.push(text);
                self.handed.met_a_hole.set(true);
                return Ok(None);
            }
        }
        Err(match open.first() {
            Some(&on) => el.is_not_determined(text, on),
            None => Finding::internal(at, "a term cannot be handed to a tactic"),
        })
    }
}

impl Around for Here<'_, '_, '_> {
    fn advice_took(&mut self, steps: u64) {
        self.el.tasks.calls.push((None, steps));
    }

    fn withholds(&self, entry: u32) -> bool {
        self.handed.withheld.contains(&entry)
    }

    fn has_a_value_to_come(&self, entry: u32) -> bool {
        self.handed.to_come.contains(&entry)
    }

    fn is_a_term(&mut self, name: TmId) -> bool {
        self.asked = true;
        let trial = self.el.begin_trial();
        let read = (self.el).reading(self.met.cx, name, Some(Reads::Applied), true);
        (self.el.drop_trial(trial)).does_not_count(Because::TheKernelIsAsked);
        (read.map_err(|no| _ = self.refusal.get_or_insert(no))).is_ok()
    }

    fn holds(&mut self, proof: &Terms) -> Option<bool> {
        let (cx, at) = (self.met.cx, self.el.tree.at(self.met.e));
        let goal = self.met.goal?.ty;
        let proof = (*self.terms(&Own::default(), proof)?.first()?)?;
        let both = [self.el.quote(cx, goal), proof];
        // (what is open elsewhere is no part of the question)
        if !self.el.nothing_open() {
            self.el.closing(cx, &[], &both, true).ok()?;
        }
        match (self.el).ask_kernel(cx, About::Proof, &both, (&[], &[]), at) {
            Ok(holds) => Some(holds),
            Err(no) => {
                let of_the_proof = matches!(no.matter, Matter::KernelRejected(_));
                if !of_the_proof || crate::drive::at_a_limit(&no) {
                    self.refusal.get_or_insert(no);
                }
                Some(false)
            }
        }
    }

    fn unfolded(&mut self, bodies: &mut dyn Iterator<Item = u32>) {
        self.el.told.bodies_read.extend(bodies);
    }

    fn check(&mut self, text: TmId, ty: &Terms) -> Option<Terms> {
        self.asked = true;
        let it = self.checked(text, ty);
        it.map_err(|no| _ = self.refusal.get_or_insert(no)).ok()?
    }

    fn row(&self) -> Option<u32> {
        self.met.row
    }

    fn begins_anew(&self, spent: u64) -> bool {
        self.handed.spent.update(|it| it.max(spent));
        !self.handed.over_bare.borrow().is_empty() && self.refusal.is_none()
    }

    fn hands_the_hypotheses(&self) -> bool {
        self.handed.wanted.set(true);
        !(self.handed.lean || self.handed.barred)
    }

    fn bars_the_hypotheses(&self) -> bool {
        self.handed.barred
    }

    fn was_read_as(&mut self, name: TmId, left_out: u32, both: &Terms) {
        let (met, handed) = (self.met, self.handed);
        self.el.uncounted(|el| {
            let both = el.terms_of_a_task(handed, &Own::default(), both);
            if let Some(&[Some(tm), Some(ty)]) = both.as_deref() {
                let ty = el.later(met.cx, ty);
                el.hover_node(met.cx, name, Shows::Synthesized, tm, ty);
                if (met.listed()).any(|it| it.text == name && it.by.is_none()) {
                    el.hover(met.cx, || Noted::ReadAs(name, tm, left_out as usize));
                }
            }
        });
    }

    fn follows(&self) -> Follows {
        self.handed.was_told.set(true);
        self.el.follows(self.met, self.handed)
    }

    fn hovers(&self) -> bool {
        self.el.mode.hovers
    }

    fn has_a_hole(&self) -> bool {
        self.el.group_holds(crate::text::HOLE)
    }

    fn advises(&self) -> bool {
        self.el.mode.advice
    }

    fn look_up(&mut self, ty: &Terms) -> Option<Terms> {
        self.looked = true;
        let none = Own::default();
        let ty = (*self.terms(&none, ty)?.first()?)?;
        let ty = self.el.eval(self.met.cx, ty);
        let (el, met) = (&mut *self.el, self.met);
        let found = el.filled_by_a_look_up(met.cx, ty).unwrap_or_else(|short| {
            self.asked = true;
            // (that it is not decided is not that nothing fits)
            let no = match short {
                Ok(on) if !el.is_older(met.begun, on) || el.hangs_on_a_hole(on) => {
                    return Some(None);
                }
                Ok(on) => el.waits_in_the_end(met.cx, (met.e, met.call), met.goal, on),
                Err(no) => no.moved_to(el.tree.at(met.e)),
            };
            self.refusal.get_or_insert(no);
            Some(None)
        })?;
        let Some(found) = found else {
            let (nodes, roots) = (Vec::new(), vec![None]);
            return Some(Terms { nodes, roots });
        };
        self.looked_up.push(found);
        self.hears_of(&[Some(found)]);
        Some(self.el.hand_more(self.handed, &none, &[Some(found)]))
    }

    fn settle(&mut self, entry: TmId, found: &Terms, last: bool) -> Option<Terms> {
        self.asked = true;
        let known = self.settled(entry, found, last);
        known
            .map_err(|no| _ = self.refusal.get_or_insert(no))
            .ok()?
    }
}

impl El<'_, '_> {
    /// The role of the open blank that the value is.
    fn role_of(&mut self, v: Val) -> Option<Role> {
        let v = self.m.open(v);
        match self.m.view(v) {
            View::Blank(b, _) => Some(self.role(b)),
            _ => None,
        }
    }
}
