// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The drivers: functions by clauses, blocks, the local `elim`, and a clause's leaf (matches 9.7, 12, 16; s4 §4.10).

use super::clauses::Whose;
use super::tm::Bound;
use super::{Judge, K, T, V, X, pats};
use crate::face::Carried;
use crate::skeleton::Implicit;
use crate::unify::Compared;
use crate::wait::{Because, Ends, Late, Mark, On, Role, Site, Speaks, Until, When};
use crate::{Called, Cx, El, Goal, Named, Out, Res};
use antt_matches::elim::{self, LocalForm};
use antt_matches::sem::*;
use antt_matches::state::{NodeKind, NodeRecord, Recursion, served_among};
use antt_matches::text::{
    Body, Call, CallArg, CallId, Clause, ClauseId, Function, FunctionId, Pat, PatPlace, PatStep,
    Plicity,
};
use antt_matches::tree;
use antt_matches::why::{Ended, Failed, Why};
use antt_tree::finding::parts::{Case as OfACase, CheckedOnly, ForTheKernel};
use antt_tree::finding::{
    BlankOrigin, CannotInfer, ExpectedDataType, Matter, Scope as OfScope, ScrutineeInCase, Thing,
    TypeMismatch,
};
use antt_tree::made::Phase;
use antt_tree::rows::Kernel;
use antt_tree::syntax::{
    self, BinderKind, Case, DeclId, DeclKind, LamBinder, List, Tm as Text_, TmId, Var,
};
use antt_tree::{Finding, Place as At};
use antt_values::globals::Sort;
use antt_values::hash::Set;
use antt_values::{Binder, BlankId, DataId, Kind, Lenv, Node, Open, Scope, Tm, Val};
use std::rc::Rc;

/// What the text of a match holds beside its patterns.
pub struct Text {
    pub at: At,
    pub local: bool,
    /// Γ
    pub outer: Cx,
    /// by `ClauseId`
    pub clauses: Vec<Written>,
    /// by `ClauseId`: the patterns that definitions head
    pub uses: Vec<pats::Uses>,
    /// if there are some in a form: for each motive, or else once, a type whose binders end in what is matched, and how many precede it
    pub over: Vec<(Val, usize)>,
    /// the subject's type
    pub under_a_motive: Option<Val>,
    /// the name that the cases may not use, and whether a case names its hypothesis
    pub subject: Option<(Var, bool)>,
    /// the functions that are compiled, with their types
    pub members: Vec<(DeclId, Val)>,
}

/// A subject's name in a case.
#[derive(Clone, Copy)]
pub struct Hidden {
    pub x: Var,
    pub outside: Named,
    case: syntax::PatId,
    pub entered_again: bool,
}

#[derive(Clone, Copy)]
pub enum Left {
    /// of the member of this number, which takes so many of its written binders
    Clause(u32, List<syntax::ArgPat>, u32),
    Case(syntax::PatId),
}

#[derive(Clone, Copy)]
pub struct Written {
    pub at: At,
    pub left: Left,
    pub body: TmId,
    pub wheres: List<DeclId>,
    /// the implicit places that lie ahead of the body
    pub ahead: u32,
    /// none: it is not checked
    pub whose: Option<Whose>,
}

impl Text {
    /// With no clause.
    pub fn aside(at: At, outer: Cx) -> Text {
        Text {
            at,
            local: false,
            outer,
            clauses: Vec::new(),
            uses: Vec::new(),
            over: Vec::new(),
            under_a_motive: None,
            subject: None,
            members: Vec::new(),
        }
    }
}

#[derive(Default)]
pub struct State {
    /// for what the match has stopped
    pub waited: Option<On>,
    /// no body is read: the run finds out whether a judgment waits
    pub dry: bool,
    /// the cases of a flat form: the constructor, the binders of its method, and what stands under them
    pub flat: Vec<(antt_values::ConId, Vec<Option<X>>, T)>,
    /// a body has been read, which is not read again
    pub has_read: bool,
    /// what a case has left open outside the form, for which the later cases wait
    pub behind: Option<On>,
    /// the witnesses of types
    pub witnessed: Vec<[Val; 2]>,
    /// under a written motive, the constructor whose cases are gone through
    pub cases_of: Option<antt_values::ConId>,
    /// the function whose clause has last taken a case
    pub member: usize,
    /// the last context in which binders were put out of reach: as it was, their levels, and as it became
    restated: Option<(antt_values::Cx, Vec<u32>, antt_values::Cx)>,
}

/// A term that was read, with its type.
type Read = (Out, Val);
/// A name's binder, type and value.
type Let = (X, T, T);

/// How a match ended short of its term.
pub enum Short {
    Waits(On, Finding),
    Refused(Box<Why<K>>, Finding),
}

impl From<Short> for Finding {
    fn from(short: Short) -> Finding {
        match short {
            Short::Waits(on, no) => no.about(crate::told::meta(on)),
            Short::Refused(_, no) => no,
        }
    }
}

impl El<'_, '_> {
    fn nothing_is_owed(&self) -> bool {
        let owed = |b| self.is_open(b) && matches!(self.role(b), Role::Free | Role::Instance);
        self.m.open_blanks()[1] == 0 && !(0..self.mark().blanks).map(BlankId).any(owed)
    }

    /// The text has a hole, or a clause was left open.
    pub fn is_not_to_be_admitted(&self) -> bool {
        self.sketch || self.matches.left_open.is_some()
    }

    /// A clause was left open, and what was open has been decided by other text.
    pub fn a_clause_was_left_open(&mut self) -> Res {
        // (or by a guess, which is no fault, unless the run before was refused for it)
        let guessed = |no: &Finding| self.guessing && self.told.refused_at != Some(no.at);
        match self.matches.left_open.take().filter(|no| !guessed(no)) {
            Some(no) if self.nothing_is_owed() && !self.sketch => Err(no),
            _ => Ok(()),
        }
    }

    /// `a_clause_was_left_open` at the end of its match; `refused`: the match is.
    fn a_clause_was_left_open_by(&mut self, refused: bool) -> Res {
        // (the match's own refusal stands, unless it may come of a call that was left as it is written)
        let of_a_call = |no: &Finding| matches!(no.matter, Matter::OfAMatch { .. });
        (self.matches.left_open).take_if(|no| refused && !of_a_call(no));
        match self.matches.left_open.is_some() && (refused || self.nothing_is_owed()) {
            true => self.a_clause_was_left_open(),
            false => Ok(()),
        }
    }

    /// Refuses a level that is still open: one that is left out is one level, in every copy of a case.
    fn leaves_no_level(&mut self, cx: Cx, mark: Mark, body: Tm, at: At) -> Res {
        let mut open = Vec::new();
        if !self.sketch && self.m.open_blanks()[1] > 0 {
            self.all_open(body, &mut open);
        }
        open.retain(|&on| !self.born_before(mark, on));
        self.stay_in_their_copy(cx, mark.levels);
        match open.first() {
            Some(&on) if open.iter().all(|on| matches!(on, On::Level(_))) => {
                let (what, open, through) = (ForTheKernel::Clause, crate::told::meta(on), None);
                Err(CannotInfer::TermForTheKernelMentionsSomethingOpen {
                    what,
                    open,
                    through,
                }
                .at(at))
            }
            _ => Ok(()),
        }
    }

    /// The first of these, or of what they wait for, that is older than the mark.
    fn waited_for_outside(&self, mark: Mark, open: &[On]) -> Option<On> {
        let (mut work, mut seen) = (Vec::from_iter(open.iter().rev().copied()), Vec::new());
        while let Some(on) = work.pop() {
            match on {
                _ if self.born_before(mark, on) => return Some(on),
                On::Blank(b) if !seen.contains(&b) => {
                    seen.push(b);
                    work.extend(self.waits_for(b).unwrap_or_default());
                }
                _ => {}
            }
        }
        None
    }

    /// What is open in the term, and in the values of the `let`s that it names other than as what a blank may read.
    fn open_with_its_lets(&mut self, cx: Cx, body: Tm) -> Vec<On> {
        let (mut open, mut work, mut seen) = (Vec::new(), vec![(body, 0)], Set::default());
        self.all_open(body, &mut open);
        while let Some((t, under)) = work.pop() {
            if self.m.terms.loose(t) <= under || !seen.insert((t, under)) {
                continue;
            }
            self.m.meter.walk(1);
            match (self.m.terms.var(t), self.m.node(t)) {
                (Some(x), _) => {
                    let value = self.m.at_level(cx.k.env, cx.depth() + under - 1 - x);
                    self.open_in_value(value, &mut open);
                }
                (_, Node::Blank(_)) => {}
                _ => work.extend(self.m.terms.kids(t).map(|(c, more)| (c, under + more))),
            }
        }
        open
    }

    /// The name at which a whole body is `elim y [ ]` (matches 4.8).
    fn body_form(&self, body: TmId, binds: impl Fn(Var) -> bool) -> Body {
        if let Text_::Elim {
            subject: Some(y),
            motives,
            cases,
        } = self.tree[body]
            && !self.built_as_a_dimension(y)
            && let Text_::Var(y) = self.tree[y]
            && motives.is_empty()
            && cases.is_empty()
            && binds(y)
        {
            return Body::ElimOfNoCase(pats::pat_var(y));
        }
        Body::Term
    }

    /// A body with no case is the compiler's to read.
    pub fn pass_over_no_case(&mut self, body: TmId) {
        if let Body::ElimOfNoCase(_) = self.body_form(body, |_| true) {
            self.pass_over(body, crate::text::Rule::NoCase);
        }
    }

    /// The leading binders of a signature as it is written.
    pub fn written_binders(&self, mut ty: TmId) -> Vec<(BinderKind, Option<Var>)> {
        let mut all = Vec::new();
        while let Text_::Pi(binders, cod) = self.tree[ty] {
            for b in &self.tree[binders] {
                all.extend(self.tree[b.vars].iter().map(|&x| (b.kind, Some(x))));
                all.extend(b.vars.is_empty().then_some((b.kind, None)));
            }
            ty = cod;
        }
        all
    }

    /// A function's clauses, numbered from `text.clauses.len()` on, with no call listed yet.
    fn function_text(&mut self, id: u32, d: DeclId, ty: Val, text: &mut Text) -> Res<Function<K>> {
        let DeclKind::Function {
            ty: signature,
            clauses: written,
        } = self.tree[d].kind
        else {
            unreachable!("a function")
        };
        let (binders, first) = (self.written_binders(signature), text.clauses.len());
        // the place behind so many explicit binders
        let places = (binders.iter().enumerate()).filter(|it| it.1.0 == BinderKind::Explicit);
        let nth = |k| places.clone().nth(k).map_or(binders.len(), |it| it.0 + 1);
        let past = |explicit: usize| explicit.checked_sub(1).map_or(0, nth);
        let (mut clauses, skeleton) = (Vec::new(), self.skeleton_of(d));
        for clause in &self.tree[written] {
            let (pats, mut next) = (clause.pats.unwrap_or_default(), 0);
            let mut position = |el: &mut El, by, after, rest| {
                let from = past(after).max(next);
                let ahead = el.past(skeleton, from as u32);
                next = from + el.place_named(d, *clause, rest, by, ahead)? + 1;
                Ok(vec![Some(next - 1)])
            };
            let mut walk = Vec::new();
            let (explicit, named) = self.patterns(&mut walk, pats, &mut position, &[])?;
            text.uses.push(walk);
            let all = || explicit.iter().chain(named.iter().map(|it| &it.pat));
            let body = self.body_form(clause.body, |y| all().any(|p| pats::binds(p, y)));
            let left = Left::Clause(id, pats, 0);
            let id = ClauseId(text.clauses.len() as u32);
            let (at, calls) = (clause.at, Vec::new());
            text.clauses.push(Written {
                at,
                left,
                body: clause.body,
                wheres: clause.wheres,
                ahead: 0,
                whose: (body == Body::Term).then_some(Whose::Function(d, clauses.len() as u32)),
            });
            clauses.push(Clause {
                id,
                at,
                explicit,
                named,
                body,
                calls,
            });
        }
        let explicit = clauses[0].explicit.len();
        let named = clauses
            .iter()
            .flat_map(|c| &c.named)
            .map(|it| it.positions[0].expect("found") + 1);
        let columns = named.fold(past(explicit), usize::max) as u32;
        for (c, it) in text.clauses[first..].iter_mut().zip(&clauses) {
            c.ahead = self.past(skeleton, columns);
            let own = it
                .named
                .iter()
                .map(|it| it.positions[0].expect("found") + 1);
            let own = own.fold(past(it.explicit.len()), usize::max) as u32;
            self.binds_no_column(
                c.body,
                self.past(skeleton, own),
                columns.saturating_sub(own),
            )?;
            if let Left::Clause(.., all) = &mut c.left {
                *all = columns;
            }
        }
        let plicity = |it: &(BinderKind, _)| match it.0 {
            BinderKind::Explicit => Plicity::Explicit,
            BinderKind::Implicit | BinderKind::Instance => Plicity::Implicit,
            BinderKind::Cof => Plicity::Constraint,
        };
        Ok(Function {
            id: FunctionId(id),
            at: self.tree[d].name.at,
            ty: ty.into(),
            binders: binders.iter().map(plicity).collect(),
            explicit,
            clauses,
        })
    }

    /// A body's `λ {x}` is for the first place of that name past its own left side. Where that is among the columns that other clauses
    /// write, it is not for a later one.
    fn binds_no_column(&mut self, body: TmId, ahead: u32, columns: u32) -> Res {
        if let Text_::Lam(binders, _) = self.tree[body]
            && let Some(&LamBinder::Implicit(label, _)) = self.tree[binders].first()
        {
            let (name, instance) = (self.name(label.label.name), label.instance);
            let mut named = (self.places(ahead).zip(0..))
                .filter(|it| it.0 == Some(Implicit { name, instance }))
                .map(|it| it.1);
            if named.clone().next().is_some_and(|k| k < columns) && named.any(|k| k >= columns) {
                let written = Thing::Label(label.label.name, label.instance);
                let it = CannotInfer::ImplicitBinderAnswersNothing { written };
                return Err(it.at(label.label.at));
            }
        }
        Ok(())
    }

    /// The body of a function by clauses, at its type.
    pub fn clauses(&mut self, cx: Cx, d: DeclId, ty: Val) -> Res<Tm> {
        Ok(self.functions(cx, &[(d, ty)], false)?[0])
    }

    /// The bodies of a block's functions.
    pub fn clauses_together(&mut self, cx: Cx, members: &[(DeclId, Val)]) -> Res<Vec<Tm>> {
        self.functions(cx, members, true)
    }

    fn functions(&mut self, cx: Cx, members: &[(DeclId, Val)], block: bool) -> Res<Vec<Tm>> {
        let first = self.tree[members[0].0].name;
        let mut text = Text::aside(first.at, cx);
        text.members = members.to_vec();
        let all = members
            .iter()
            .zip(0..)
            .map(|(&(d, ty), k)| self.function_text(k, d, ty, &mut text));
        let all = all.collect::<Res<Vec<_>>>()?;
        self.with_their_calls(members, &text, all, block)
    }

    /// One run of the compiler. `cx` extends `text.outer`, under which the terms stand.
    pub fn compiled(
        &mut self,
        cx: Cx,
        text: &Text,
        all: &[Function<K>],
        block: bool,
        dry: bool,
    ) -> Result<Vec<Tm>, Short> {
        let left = self.matches.left_open.is_some();
        let found = self.in_phase(Phase::Clauses, |el| {
            el.compiled_once(cx, text, all, block, dry)
        });
        if !left {
            let decided = self.a_clause_was_left_open_by(found.is_err());
            decided.map_err(|no| Short::Refused(Why::RefusedOutside.into(), no))?;
        }
        found
    }

    fn compiled_once(
        &mut self,
        cx: Cx,
        text: &Text,
        all: &[Function<K>],
        block: bool,
        dry: bool,
    ) -> Result<Vec<Tm>, Short> {
        let mut j = Judge::new(self, cx, text);
        (j.functions, j.drive.dry) = (all, dry);
        // (with no call counted, each function has its own tree)
        let made = match block && !j.el.reads_blanks(cx) {
            true => tree::compile_block(&mut j, all),
            false => all
                .iter()
                .map(|f| j.scope(|j| tree::compile(j, f)))
                .collect(),
        };
        j.finished(made)
    }

    fn cases_text(
        &mut self,
        cx: Cx,
        e: TmId,
        cases: List<Case>,
        opens: Option<usize>,
        ahead: u32,
    ) -> Res<(Text, Function<K>)> {
        let at = self.tree.at(e);
        let (mut written, mut clauses, mut calls) = (Vec::new(), Vec::new(), 0..);
        let mut uses = Vec::new();
        for (case, k) in self.tree[cases].iter().zip(0..) {
            let mut walk = Vec::new();
            let pattern = self.pattern(&mut walk, case.pat)?;
            if let (Pat::Tuple { .. }, Some(it)) = (&pattern, walk.first()) {
                return Err(self.heads_no_case(it.0, it.1));
            }
            uses.push(walk);
            let at = crate::told::up_to(self.tree.pat_at(case.pat), self.tree.at(case.body));
            let mut named = Vec::new();
            // a name for a hypothesis is a call of the form's own function at the field (matches 12.4)
            if let (
                Pat::Con {
                    explicit,
                    named: by_name,
                    ..
                },
                Some(opens),
            ) = (&pattern, opens)
            {
                for field in explicit.iter().chain(by_name.iter().map(|it| &it.pat)) {
                    if let Pat::WithHypothesis {
                        field,
                        hypothesis: Some(_),
                        at,
                    } = field
                        && let Pat::Variable { name, .. } = **field
                    {
                        let args = (0..opens)
                            .map(|_| CallArg::Blank)
                            .chain([CallArg::Variable(name, 0)]);
                        let id = CallId(calls.next().expect("a number"));
                        named.push(Call {
                            id,
                            at: *at,
                            of: FunctionId(0),
                            args: args.collect(),
                        });
                    }
                }
            }
            let body = self.body_form(case.body, |y| pats::binds(&pattern, y));
            written.push(Written {
                at,
                left: Left::Case(case.pat),
                body: case.body,
                wheres: List::EMPTY,
                ahead,
                whose: None,
            });
            clauses.push(Clause {
                id: ClauseId(k),
                at,
                explicit: vec![pattern],
                named: Vec::new(),
                body,
                calls: named,
            });
        }
        let implicit = std::iter::repeat_n(Plicity::Implicit, opens.unwrap_or(0));
        let binders = implicit.chain([Plicity::Explicit]).collect();
        let mut text = Text::aside(at, cx);
        (text.local, text.clauses, text.uses) = (true, written, uses);
        let (id, ty) = (FunctionId(0), Val::NONE.into());
        Ok((
            text,
            Function {
                id,
                at,
                ty,
                binders,
                explicit: 1,
                clauses,
            },
        ))
    }

    /// `form` is given the terms that the author wrote as values that carry them.
    fn local(
        &mut self,
        text: &Text,
        cases: &Function<K>,
        form: &dyn Fn(&mut Judge) -> LocalForm<V>,
        may_wait: bool,
    ) -> Result<Tm, Short> {
        let run = |el: &mut Self, dry| {
            let mut j = Judge::new(el, text.outer, text);
            (j.drive.dry, j.functions) = (dry, std::slice::from_ref(cases));
            j.faces.began = Some(j.el.mark());
            let form = form(&mut j);
            let since = j.el.matches.clauses.mark();
            let outer = j.el.phase(Phase::Clauses);
            let made = elim::local(&mut j, form, cases);
            j.el.phase(outer);
            let made = made.inspect(|&t| j.holds_as_it_stands(t, since));
            j.finished(made.map(|t| vec![t]))
        };
        // Whether a judgment waits is asked first, with no body read: so the whole match waits, and nothing is dropped (matches 16.3).
        if may_wait {
            let trial = self.begin_trial();
            let found = run(self, true);
            self.drop_trial(trial).does_not_count(Because::AskedAgain);
            if let Err(waits @ Short::Waits(..)) = found {
                return Err(waits);
            }
        }
        Ok(run(self, false)?[0])
    }

    /// The form at its subject and motives, which have been read; it waits whole for what a judgment waits on.
    fn form_at(
        &mut self,
        cx: Cx,
        e: TmId,
        subject: Option<(Out, Val)>,
        motives: Vec<(Out, Val)>,
        goal: Goal,
        when: When,
    ) -> Res<Out> {
        self.m.meter.probe();
        let Text_::Elim {
            subject: written,
            cases,
            ..
        } = self.tree[e]
        else {
            unreachable!("an elim")
        };
        if self.wording && written.is_none() && goal.ahead != 0 {
            let named = |it: Option<crate::skeleton::Implicit>| {
                it.map(|it| crate::call::binder(it.name, it.instance))
            };
            let ahead = self.places(goal.ahead).map(named).collect();
            self.told.ahead.push((e, ahead));
        }
        let at = self.tree.at(e);
        let subject = (subject.map(|it| self.out_of_its_subtypes(cx, e, it))).transpose()?;
        let again = move |subject, motives| {
            move |el: &mut El, when| el.form_at(cx, e, subject, motives, goal, when)
        };
        let can_wait = when == When::Ready && self.now.around > 0;
        if motives.is_empty() && can_wait && self.m.open_in(goal.ty) == Open::Terms {
            let on = self.first_open(goal.ty).expect("something is open");
            if self.ambient(cx).compared > 0 {
                self.matches.late_forms.push(e);
            }
            // (at last it is read as if no call stood around, and may still have to wait)
            let go = move |el: &mut El, when| {
                let around = el.now.around;
                el.now.around *= u32::from(when == When::Ready);
                let found = again(subject, motives)(el, When::Ready);
                el.now.around = around;
                found
            };
            return self.wait(
                cx,
                goal.ty,
                at,
                Until::Solved(on),
                Speaks::AsThingsStand,
                go,
            );
        }
        self.narrow_what_waits(subject.map_or(goal.ty, |it| it.1));
        let (mut opens, mut ahead) = (0, goal.ahead);
        while subject.is_none() {
            let implicit;
            (implicit, ahead) = self.place(ahead);
            if implicit.is_none() {
                break;
            }
            opens += 1;
        }
        let (mut text, cases) =
            self.cases_text(cx, e, cases, motives.is_empty().then_some(opens), ahead)?;
        if let Some(Text_::Var(x)) = written.map(|t| self.tree[t]).filter(|_| motives.is_empty()) {
            text.subject = Some((x, cases.clauses.iter().any(|c| !c.calls.is_empty())));
        }
        text.under_a_motive = subject.filter(|_| !motives.is_empty()).map(|it| it.1);
        if text.uses.iter().any(|it| !it.is_empty()) {
            text.over = match subject {
                None => vec![(goal.ty, opens)],
                Some((_, ty)) if motives.is_empty() => {
                    let (dom, cod) = (self.quote(cx, ty), self.mk(Node::Interval));
                    let over = self.mk(Node::Pi(dom, cod));
                    vec![(self.eval(cx, over), 0)]
                }
                Some((_, ty)) => {
                    let sorts = &self.m.data(DataId(self.m.aux(ty))).sorts;
                    let own = self.m.indices(ty).len();
                    let each = |(it, sort): (&(_, Val), &Sort)| {
                        (
                            it.1,
                            if motives.len() == 1 {
                                own
                            } else {
                                sort.indices.len()
                            },
                        )
                    };
                    motives.iter().zip(sorts).map(each).collect()
                }
            };
        }
        let checked =
            self.form_to_check(e, &mut text, &cases, subject.map(|it| it.1), goal.ty, opens);
        let own = subject.filter(|_| motives.len() > 1).map_or(0, |(_, ty)| {
            self.m.part(ty, 1).as_nat().expect("a sort") as usize
        });
        let form = |j: &mut Judge| {
            let mut typed = |(out, ty): (Out, Val)| Typed {
                value: j.written(out.tm, out.val),
                ty: ty.into(),
            };
            let expected = Some(goal.ty.into());
            match subject.map(&mut typed) {
                None => LocalForm::Lambda { expected },
                Some(scrutinee) if motives.is_empty() => LocalForm::NoMotive {
                    scrutinee,
                    expected,
                },
                Some(scrutinee) => {
                    let mut others = Vec::from_iter(motives.iter().copied().map(typed));
                    let motive = others.remove(own);
                    LocalForm::Motive {
                        scrutinee,
                        motive,
                        others,
                    }
                }
            }
        };
        let given = (subject.iter().chain(&motives)).flat_map(|it| [it.0.val, it.1]);
        let open = |v| self.m.open_in(v) != Open::Nothing;
        let may_wait =
            when == When::Ready && given.skip(subject.iter().len()).chain([goal.ty]).any(open);
        match self.local(&text, &cases, &form, may_wait) {
            Ok(tm) => {
                self.compiled_form(checked, tm);
                self.became_at_a_leaf(cx, e, tm, goal.ty);
                Ok(Out::term(tm))
            }
            Err(Short::Waits(on, _)) if when == When::Ready => self.wait(
                cx,
                goal.ty,
                at,
                Until::Solved(on),
                Speaks::Refuses,
                again(subject, motives),
            ),
            Err(short) => Err(short.into()),
        }
    }

    /// The subject at the proofs of its faces and out of its subtypes, with the head form of its type.
    pub fn out_of_its_subtypes(
        &mut self,
        cx: Cx,
        e: TmId,
        (out, ty): (Out, Val),
    ) -> Res<(Out, Val)> {
        let Text_::Elim {
            subject: Some(e), ..
        } = self.tree[e]
        else {
            unreachable!("an elim with its subject")
        };
        let head = self.m.former(ty);
        let (out, inside) = self.unwrapped(cx, self.tree.at(e), out, head)?;
        let form = self.m.former(inside);
        // (for words: what is no data type is shown as it was stated)
        let none = self.m.kind_of(form) != Some(Kind::Data) && self.m.blocker(form).is_none();
        let stated = (self.wording && none && inside == head).then(|| self.m.peek(ty));
        let stated = stated.filter(|&ty| self.m.blocker(ty).is_none());
        Ok((self.valued(cx, out), stated.unwrap_or(form)))
    }

    /// The motives at the subject's type, each with its type, and the type of the whole (s4 §4.10).
    pub fn motives(
        &mut self,
        cx: Cx,
        e: TmId,
        (subject, ty): (Out, Val),
        goal: Option<Val>,
    ) -> Res<(Vec<Read>, Val, At)> {
        let Text_::Elim { motives, .. } = self.tree[e] else {
            unreachable!("an elim")
        };
        let (at, motives) = (self.tree.at(e), &self.tree[motives]);
        if self.m.kind_of(ty) != Some(Kind::Data) {
            let actual = self.show(cx, ty);
            let open = |b| ExpectedDataType::ElimWithAMotiveOnAnOpenType {
                undetermined: crate::told::blank(b),
            };
            let none = ExpectedDataType::ElimWithAMotiveOnNoDataType { actual };
            return Err(self.m.blocker(ty).map_or(none, open).at(at));
        }
        let (d, own) = (
            DataId(self.m.aux(ty)),
            self.m.part(ty, 1).as_nat().expect("a sort") as usize,
        );
        let sorts = self.m.data(d).sorts.len();
        if motives.len() > 1 && motives.len() != sorts {
            let last = motives[motives.len() - 1];
            let at = crate::told::up_to(self.tree.at(motives[1]), self.tree.at(last));
            let (written, data_type) = (motives.len() as u32, self.sort_named((d, own as u32)));
            return Err(TypeMismatch::MotivesAreNotOneForEachType { written, data_type }.at(at));
        }
        let kappa = match goal.map(|goal| self.m.sort_of(cx.depth(), goal).level()) {
            Some(Ok(level)) => level,
            _ => self.level_blank(
                self.tree.at(motives[0]),
                antt_tree::finding::LevelOrigin::OfAMotive,
            ),
        };
        let lv = Lenv::of(self.m.part(ty, 0));
        let levels = [self.m.terms.levels(lv.levels()), &[kappa]].concat();
        let lv = Lenv::new(self.m.levels(&levels), cx.k.held());
        let (mut before, shared) = (self.m.params(ty).to_vec(), self.shared_types(d));
        let (first, mut all) = (before.len(), Vec::new());
        before.resize(first + sorts, Val::STAR);
        for (k, &motive) in motives.iter().enumerate() {
            let k = first + if motives.len() == 1 { own } else { k };
            let wanted = self.m.eval_with(Scope::empty(lv), &before[..k], shared[k]);
            let read = match k == first + own {
                true => self.motive(cx, motive, wanted),
                false => self.check(cx, motive, Goal::wanted(wanted)),
            };
            all.push((read?, wanted));
        }
        let args = self.m.indices(ty).iter().chain([subject.val]);
        let own = if all.len() == 1 { 0 } else { own };
        let whole = self.m.apps(all[own].0.val, args);
        Ok((all, whole, self.tree.at(motives[own])))
    }

    fn motive(&mut self, cx: Cx, e: TmId, wanted: Val) -> Res<Out> {
        use Text_::*;
        if !matches!(
            self.tree[e],
            Var(_)
                | Con(_)
                | Global(..)
                | FromOutside(_)
                | Where(_)
                | Derived { .. }
                | App(..)
                | Proj(..)
                | ProjN(..)
        ) {
            return self.check(cx, e, Goal::wanted(wanted));
        }
        let (at, late) = (self.tree.at(e), Late::Types);
        self.guarded(cx, wanted, at, |el| {
            let (out, found) = el.synth(cx, e, true)?;
            el.same(
                Site::new(cx, at, late),
                None,
                [found, wanted],
                false,
                |el, reason| {
                    let (expected, actual) = (el.show(cx, wanted), el.show(cx, found));
                    TypeMismatch::MotiveHasAnotherType {
                        expected,
                        actual,
                        reason,
                    }
                    .at(at)
                },
            )?;
            Ok(out)
        })
    }

    pub fn sort_named(&mut self, (d, sort): super::SortId) -> Thing {
        let data = self.m.outer_id(d.0).1;
        let row = self
            .looks
            .row_of(Kernel::Sort(antt_tree::ids::Sort { data, sort }));
        row.map_or(Thing::None, Thing::Item)
    }

    pub fn check_elim(&mut self, cx: Cx, e: TmId, goal: Goal) -> Res<Out> {
        if let Some((out, ty)) = self.form_again(cx, e)? {
            return self.meet(cx, e, out, ty, goal);
        }
        let Text_::Elim {
            subject, motives, ..
        } = self.tree[e]
        else {
            unreachable!("an elim")
        };
        subject.inspect(|&t| self.matches.heads_a_check(self.tree, t));
        let subject = subject.map(|t| self.synth(cx, t, true)).transpose()?;
        let Some(subject) = subject.filter(|_| !motives.is_empty()) else {
            return self.form_at(cx, e, subject, Vec::new(), goal, When::Ready);
        };
        self.with_motives(cx, e, subject, goal, When::Ready)
    }

    fn with_motives(
        &mut self,
        cx: Cx,
        e: TmId,
        subject: (Out, Val),
        goal: Goal,
        when: When,
    ) -> Res<Out> {
        self.m.meter.probe();
        let subject = self.out_of_its_subtypes(cx, e, subject)?;
        if when == When::Ready && self.m.blocker(subject.1).is_some() {
            let go = move |el: &mut El, when| el.with_motives(cx, e, subject, goal, when);
            let (at, until) = (self.tree.at(e), Until::Head(subject.1));
            return self.wait(cx, goal.ty, at, until, Speaks::Refuses, go);
        }
        if let Some((on, no)) = self.open_parameter(cx, e, subject.1) {
            let go = move |el: &mut El, when| el.with_motives(cx, e, subject, goal, when);
            return match when {
                When::Ready => {
                    self.wait(cx, goal.ty, no.at, Until::Solved(on), Speaks::Refuses, go)
                }
                When::Last => Err(no),
            };
        }
        let (all, whole, at) = self.motives(cx, e, subject, Some(goal.ty))?;
        let site = Site::new(cx, self.tree.at(e), Late::Types);
        let met = self.compare(site, None, whole, goal.ty, false)?;
        let out = self.form_at(cx, e, Some(subject), all, Goal::part(whole), When::Ready)?;
        let Compared::Differs(reason) = met else {
            return Ok(out);
        };
        let (expected, actual) = (self.show(cx, goal.ty), self.show(cx, whole));
        Err(TypeMismatch::MotiveGivesAnotherType {
            expected,
            actual,
            reason,
        }
        .at(at))
    }

    pub fn synth_elim(&mut self, cx: Cx, e: TmId) -> Res<(Out, Val)> {
        if let Some(found) = self.form_again(cx, e)? {
            return Ok(found);
        }
        let Text_::Elim {
            subject: Some(subject),
            motives,
            ..
        } = self.tree[e]
        else {
            return Err(self.no_expected_type(e));
        };
        if motives.is_empty() {
            return Err(self.no_expected_type(e));
        }
        // (a case ends with all it has decided)
        let heads = self.matches.heads.contains(&e) && self.ambient(cx).form == 0;
        if heads {
            self.matches.heads_a_check(self.tree, subject);
        }
        let subject = self.synth(cx, subject, true)?;
        let subject = self.out_of_its_subtypes(cx, e, subject)?;
        let open = match self.open_parameter(cx, e, subject.1) {
            Some((_, no)) if self.now.around == 0 && !heads => return Err(no),
            open => open.is_some(),
        };
        let on = self.m.blocker(subject.1);
        if open || on.is_some() {
            let ty = self.type_that_waits(cx, self.tree.at(e), on);
            let out = self.with_motives(cx, e, subject, Goal::part(ty), When::Ready)?;
            return Ok((out, ty));
        }
        let (all, whole, _) = self.motives(cx, e, subject, None)?;
        let out = self.form_at(cx, e, Some(subject), all, Goal::part(whole), When::Ready)?;
        Ok((out, whole))
    }

    /// A blank in the parameters of the data type that the form splits, as they are read back, and the refusal for it. One at a type
    /// with one element is solved.
    fn open_parameter(&mut self, cx: Cx, e: TmId, ty: Val) -> Option<(On, Finding)> {
        let mut open = Vec::new();
        if ty.meta() && ty.tag() == antt_values::Tag::Data {
            let mut bare = cx.k;
            bare.lets = Val::NONE;
            for it in self.m.params(ty).iter().filter(|it| it.meta()) {
                let t =
                    (self.computed(bare, it, Val::NONE)).unwrap_or_else(|| self.m.quote(bare, it));
                self.all_open(t, &mut open);
            }
        }
        let on = open.into_iter().find(|&on| match on {
            On::Blank(b) => (self.its_one_element(b), self.is_open(b)).1,
            On::Level(_) => false,
        })?;
        let no = self.mentions_what_is_open(ForTheKernel::ParametersOfAnElim, e, on);
        Some((on, no))
    }

    fn no_expected_type(&self, e: TmId) -> Finding {
        let of = CheckedOnly::Elim;
        CannotInfer::NoTypeIsKnownHere { of }.at(self.tree.at(e))
    }

    /// The context of a recursive call's arguments, where a subject's name may be written to be compared (s4 §4.10).
    pub fn in_a_recursive_call(&mut self, cx: Cx) -> Cx {
        let cx = self.outside_a_name(cx);
        match self.matches.hidden.len() as u32 {
            0 => cx,
            compared => self.with_ambient(cx, |it| it.compared = compared),
        }
    }

    pub fn the_case(&self, hidden: u32) -> Box<OfACase> {
        let (it, tree) = (self.matches.hidden[hidden as usize], self.tree);
        Box::new(OfACase {
            variable: Thing::Var(it.x),
            pattern: tree.pat_at(it.case),
        })
    }

    /// What the name stands for outside the case, if it may be written here.
    pub fn subject_named(&mut self, cx: Cx, hidden: u32, at: At) -> Res<Named> {
        let (it, case) = (self.matches.hidden[hidden as usize], self.the_case(hidden));
        match hidden < self.ambient(cx).compared {
            false => Err(ScrutineeInCase::ScrutineeUsedInACase { case }.at(at)),
            true if it.entered_again => {
                Err(ScrutineeInCase::ScrutineeInARecursiveCall { case }.at(at))
            }
            true => Ok(it.outside),
        }
    }
}

impl Judge<'_, '_, '_> {
    /// The terms under Γ, or why there are none.
    fn finished(&mut self, made: Result<Vec<T>, Ended<K, Cx>>) -> Result<Vec<Tm>, Short> {
        let failed = match made {
            Ok(_) if self.drive.dry || !self.text.local && self.el.reads_blanks(self.cx) => {
                return Ok(Vec::new());
            }
            Ok(all) => {
                let depth = self.text.outer.depth();
                let all = Vec::from_iter(all.into_iter().map(|t| self.emit(t, depth)));
                return match self.refusal.take() {
                    None => Ok(all),
                    Some(no) => Err(Short::Refused(Why::RefusedOutside.into(), no)),
                };
            }
            Err(Ended::Refused(failed)) => failed,
            Err(Ended::Stopped(stop)) => {
                use antt_matches::{state::Label, stop, text::Form};
                let asking =
                    stop::Asking::of(Asked::new(Rule::LocalElim, Premise::Guard), Vec::new());
                stop::finish(
                    self,
                    stop,
                    asking,
                    Label::empty(Form::LocalElim),
                    self.text.at,
                )
            }
        };
        Err(self.short(failed))
    }

    pub fn short(&mut self, failed: Failed<K, Cx>) -> Short {
        self.told.above = (failed.nodes().cloned()).map(|nodes| {
            let all = failed.hypotheses().iter();
            (nodes, all.map(|it| self.bound(it.0).level).collect())
        });
        let (taken, here) = antt_matches::judge::map::Taken::of(failed);
        match taken.why {
            Why::RefusedOutside => {
                let no = self.refusal.take().expect("the elaborator's refusal");
                let no = self.in_its_case(no, &taken, here);
                Short::Refused(taken.why.into(), no)
            }
            Why::WaitsOn { meta, .. } if !self.drive.has_read => {
                Short::Waits(meta, self.handed_on(&taken, here))
            }
            _ if let Some(no) = self.misfit_of_a_definition(&taken.why) => {
                Short::Refused(Why::RefusedOutside.into(), no)
            }
            _ => {
                let no = self.handed_on(&taken, here);
                Short::Refused(taken.why.into(), no)
            }
        }
    }

    pub fn goes_on_as_a_sketch(&self) -> bool {
        self.text.local || self.el.is_not_to_be_admitted()
    }

    /// The context in hand, in which only Γ and these binders can be named by what is made.
    pub fn among(&mut self, live: &[X]) -> Cx {
        let mut dead = vec![true; self.own.len()];
        live.iter()
            .for_each(|&x| dead[(self.bound(x).level - self.base) as usize] = false);
        let dead = Vec::from_iter((self.base..).zip(dead).filter(|it| it.1).map(|it| it.0));
        let mut k = match &self.drive.restated {
            Some((was, those, became)) => {
                (self.el.m).restate_beside(self.cx.k, &dead, (*was, those, *became))
            }
            None => self.el.m.restate(self.cx.k, &dead),
        };
        self.drive.restated = Some((self.cx.k, dead, k));
        // (what has kept its place has a type that names nothing dead)
        for &x in live.iter().filter(|_| !self.drive.witnessed.is_empty()) {
            let level = self.bound(x).level;
            for &[was, ty] in &self.drive.witnessed {
                if was == self.el.m.type_at(k, level) {
                    k = self.el.m.retyped(k, level, ty);
                    let its = self.el.m.outer(k, level + 1);
                    (self.el.told.stated_so).insert((level, ty), (was, its));
                }
            }
        }
        self.el.with_values(self.cx, k)
    }

    /// What stands at each place at which a copied clause takes one case of several.
    fn covered(&mut self, leaf: &Leaf<K>) -> Ask<Vec<(Tm, PatPlace<K>)>> {
        let mut all = Vec::new();
        for (place, _) in &leaf.covers {
            if let Some(slot) = leaf.slot_at(place) {
                let (now, _) = leaf.nodes.label.read(self, slot)?;
                all.push((self.el.quote(self.cx, now.val), place.clone()));
            }
        }
        Ok(all)
    }

    /// The clause's names: a binder, or a `let` of what the name stands for, which is given back (matches 9.7).
    fn with_names(&mut self, mut cx: Cx, names: &[LeafName<K>]) -> Ask<(Cx, Vec<Let>)> {
        let (mut lets, mut names, tree) = (Vec::new(), names.to_vec(), self.el.tree);
        names.sort_by_key(|it| pats::var(tree, it.name).map_or(u32::MAX, |x| tree[x].slot));
        let noted = self.el.told.hovers.len();
        for it in names {
            let (var, name) = (pats::var(tree, it.name), self.el.pattern_name(it.name));
            let Some(var) = var else {
                // (an instance field behind a definition's name)
                let ty = it.ty.expect("a field");
                let level = it.own.map_or(cx.depth(), |x| self.bound(x).level);
                if it.own.is_none() {
                    cx = self.a_let(cx, Called::Hint(name), [ty, it.value], &mut lets);
                }
                cx = self.el.a_candidate(cx, level);
                continue;
            };
            self.catches_under_another_name(var, it.catches)?;
            if let Some(ty) = it.ty.filter(|_| !it.hypothesis) {
                self.el.a_pattern_binds(var, ty.val, [true; 2]);
            }
            let depth = self.cx.depth();
            // (at a field that is a function the hypothesis comes under a λ for each argument)
            let itself = |j: &mut Self| {
                let t = j.el.quote(j.cx, it.value.val);
                let t = j.el.m.shortened(t);
                j.own_at(depth - 1 - j.el.m.terms.var(t)?)
            };
            let own = (it.own).or_else(|| it.hypothesis.then(|| itself(self))?);
            match (own, it.ty) {
                (Some(x), ty) => {
                    self.name_binder(x, name);
                    let level = self.bound(x).level;
                    let named = match ty.filter(|ty| ty.val != self.el.m.type_at(cx.k, level)) {
                        None => Named::Level(level),
                        Some(ty) => {
                            let [tm, ty] = [it.value, ty].map(|v| self.el.quote(self.cx, v.val));
                            let tm = self.el.m.shortened(tm);
                            Named::Term { tm, ty, depth }
                        }
                    };
                    cx = self.el.rename(cx, var, named);
                    if self.el.tree[var].instance {
                        cx = self.el.a_candidate(cx, level);
                    }
                }
                (None, Some(ty)) if ty.val != Val::COF_SORT => {
                    cx = self.a_let(cx, Called::Var(var), [ty, it.value], &mut lets);
                }
                (None, ty) => {
                    let (tm, ty) = (
                        self.el.quote(self.cx, it.value.val),
                        ty.map_or(Val::INTERVAL, |ty| ty.val),
                    );
                    let ty = self.el.quote(self.cx, ty);
                    cx = self.el.rename(cx, var, Named::Term { tm, ty, depth });
                }
            }
        }
        self.el.told.hovers.truncate(noted);
        Ok((cx, lets))
    }

    fn a_let(&mut self, cx: Cx, called: Called, [ty, value]: [V; 2], lets: &mut Vec<Let>) -> Cx {
        let x = Bound {
            level: cx.depth(),
            class: Binder::Term,
            val: value.val,
            name: self.el.binder_name(called),
            named: true,
            like: None,
        };
        lets.push((self.new_binder(x), self.quote_tm(ty), self.quote_tm(value)));
        self.el.define(cx, called, ty.val, value.val)
    }

    fn catches_under_another_name(
        &mut self,
        x: Var,
        catches: Option<antt_values::ConId>,
    ) -> Ask<()> {
        let Some(c) = catches else {
            return Ok(());
        };
        let sort = (self.el.m.con_ref(c).data, self.con_decl(c).sort);
        let Thing::Item(sort) = self.el.sort_named(sort) else {
            return Ok(());
        };
        let (tree, variable) = (self.el.tree, Thing::Var(x));
        match self
            .el
            .looks
            .constructor_named(sort, tree.name(tree[x].name))
        {
            Some(c)
                if matches!(
                    tree[x].origin,
                    syntax::Origin::Written | syntax::Origin::Given
                ) =>
            {
                let constructor = Thing::Item(c);
                self.outside(Err(OfScope::CatchAllNamedLikeAConstructor {
                    variable,
                    constructor,
                }
                .at(tree[x].at)))
            }
            _ => Ok(()),
        }
    }

    /// What is kept of a recursion node names the calls of this clause alone, and one more to tell that it serves some.
    fn with_its_own_calls(&self, leaf: &mut Leaf<K>) {
        let mut all = self.functions.iter().flat_map(|f| &f.clauses);
        let Some(clause) = all
            .nth(leaf.clause.0 as usize)
            .filter(|it| it.id == leaf.clause)
        else {
            return;
        };
        for node in &mut leaf.nodes.list {
            let (NodeKind::Ind(it) | NodeKind::Rec(it)) = &node.kind else {
                continue;
            };
            if it.serves.len() > 2 * clause.calls.len() + 16 {
                let own = clause
                    .calls
                    .iter()
                    .filter_map(|c| served_among(&it.serves, c.id));
                let mut serves = Vec::from_iter(it.serves.iter().take(1).chain(own).cloned());
                serves.sort_by_key(|it| it.call);
                serves.dedup_by_key(|it| it.call);
                let it = Recursion {
                    sort: it.sort,
                    place: it.place.clone(),
                    serves,
                    indices: it.indices.clone(),
                    goal: it.goal,
                    block: it.block.clone(),
                    pinned: it.pinned.clone(),
                    solved: it.solved.clone(),
                };
                *node = Rc::new(NodeRecord {
                    kind: match node.kind {
                        NodeKind::Ind(_) => NodeKind::Ind(it),
                        _ => NodeKind::Rec(it),
                    },
                    at: node.at,
                    telescope: node.telescope.clone(),
                    columns: node.columns.clone(),
                });
            }
        }
    }

    pub fn at_a_leaf(&mut self, mut leaf: Leaf<K>) -> Ask<T> {
        self.going()?;
        self.with_its_own_calls(&mut leaf);
        let (clause, against) = (self.text.clauses[leaf.clause.0 as usize], leaf.against.val);
        // (what the body binds again is not in its reach)
        let again = |j: &Self, mut x| {
            while let Some(like) = j.bound(x).like {
                x = like;
            }
            !j.hypotheses.contains(&x) && !j.records.contains(&x)
        };
        let live =
            (leaf.live.iter().copied()).filter(|&x| !leaf.left_out.contains(&x) || !again(self, x));
        let cx = self.among(&Vec::from_iter(live));
        if self.drive.dry {
            let out = self
                .el
                .blank(cx, against, clause.at, BlankOrigin::StandIn, Role::StandIn)
                .1;
            return Ok(self.here_tm(out.tm, Val::NONE));
        }
        self.drive.has_read = true;
        let (mut cx, lets) = self.with_names(cx, &leaf.names)?;
        if let (Some((x, entered_again)), Left::Case(case)) = (self.text.subject, clause.left) {
            let outside = self.el.named(cx, x).expect("a bound name");
            let hidden = &mut self.el.matches.hidden;
            hidden.push(Hidden {
                x,
                outside,
                case,
                entered_again,
            });
            let named = Named::Subject(hidden.len() as u32 - 1);
            cx = self.el.rename(cx, x, named);
            if let Some(level) = outside.entry(self.el.m.terms) {
                cx = self.el.is_taken_apart(cx, level);
            }
        }
        let cx = self.as_a_goal_lists_it(cx, &leaf);
        let mut cx = self.serving(cx, &leaf);
        if self.el.tree.calls() > 0 {
            let plain = leaf.nodes.label.plain_order().iter();
            let plain = plain.filter(|x| leaf.live.contains(x));
            let plain = plain.map(|&x| self.bound(x).level).collect();
            cx = self.el.in_plain_order(cx, plain);
        }
        if self.el.is_compiled(clause.whose) && !self.el.reads_blanks(self.cx) {
            let mut apart = self.left_out(&leaf);
            apart.extend(self.el.functions_around(cx).iter().map(|it| it.1));
            cx = self.el.in_a_checked_clause(cx, apart);
        }
        if self.el.sketch {
            let (mut hypotheses, terms) = (self.left_out(&leaf), self.el.m.terms);
            for (_, named, ..) in self.el.names_of(cx).filter(|it| it.0.is_some()) {
                hypotheses.retain(|it| Some(*it) != named.entry(terms));
            }
            cx = self.el.holes_leave_out(cx, hypotheses);
        }
        cx = self.el.in_a_copy(cx);
        cx = self.el.a_new_leaf(cx);
        let level = |el: &El, x: X| el.matches.store.binders[x.0 as usize].level;
        let its_con = leaf.case_of.map(|it| it.0);
        (self.el).note_the_places(cx, &leaf.nodes.label, its_con, level);
        if self.el.tree.calls() > 0 && !leaf.covers.is_empty() {
            let covered = self.covered(&leaf)?;
            self.el.note_the_covered(cx, self.cx.depth(), covered);
        }
        cx = self.el.beneath_a_form(cx, clause.whose);
        let places = leaf.covers.iter().map(|it| size_of_val(&it.0.path[..]));
        self.el.m.holds_beside(places.sum());
        cx = self.el.in_a_case(cx, case_of(&leaf.covers));
        if self.text.local && !leaf.covers.is_empty() {
            cx = self.el.one_copy(cx);
        }
        let (el, base) = (&mut *self.el, self.base);
        let in_parts = |it: &LeafName<K>| {
            it.own.is_none()
                && !it.hypothesis
                && el.m.reach(it.value.val, &mut el.matches.reach) > base
        };
        if !leaf.covers.is_empty() && leaf.names.iter().any(in_parts) {
            cx = self.el.with_ambient(cx, |it| it.split = true);
        }
        let tree = self.el.tree;
        for x in leaf.names.iter().filter_map(|it| pats::var(tree, it.name)) {
            self.el.hover(cx, || crate::hover::Noted::Bound(x));
        }
        let mut faces = 0;
        for &(face, value) in &leaf.boundary {
            let partial = self.el.m.mk(Kind::Delay, 0, [value.val]);
            let call = self.own_call(cx, &leaf).unwrap_or(Val::NONE);
            faces = self.el.carry(faces, Carried::OfACase(face, partial, call));
        }
        // (the block is read without the hypotheses)
        let mut block = cx;
        if !clause.wheres.is_empty() {
            let mut dead = self.left_out(&leaf);
            dead.sort_unstable();
            let live = self.el.m.restate(cx.k, &dead);
            block = self.el.with_values(cx, live);
        }
        let (mark, local) = (self.el.mark(), self.text.local);
        let around = self.el.matches.case_left_open;
        self.el.matches.case_left_open &= local;
        let (want, ahead) = (self.evaluates, clause.ahead);
        let a_copy = local && !leaf.covers.is_empty();
        let read = move |el: &mut El, _| {
            let mark = el.mark();
            let inner = el.where_block(block, clause.wheres)?;
            assert!(inner.depth() == cx.depth(), "a block binds no variable");
            let inner = el.with_values(inner, cx.k);
            let ty = el.goal_by_the_names(inner, against);
            let goal = Goal {
                ty,
                want,
                faces,
                ahead,
            };
            el.reads_the_body(inner, goal);
            let out = el.until_the_case_ends(a_copy, |el| el.check(inner, clause.body, goal))?;
            el.horizon(mark, if local { Ends::ItsOwn } else { Ends::TheWhole })?;
            let tm = el.computed_ahead(cx, out.tm);
            let tm = el.m.zonk_but_names(cx.k, tm);
            if a_copy {
                el.leaves_no_level(cx, mark, tm, clause.at)?;
            }
            el.m.is_of_type(tm, inner.k, Ok(ty));
            Ok(Out::term(tm))
        };
        let body = match self.drive.behind {
            Some(on) => {
                // (outside calls it is a form that waits, which no later case lets through)
                let speaks = match self.el.now.around {
                    0 => Speaks::RefusesLast,
                    _ => Speaks::AsThingsStand,
                };
                (self.el).wait(cx, against, clause.at, Until::Solved(on), speaks, read)
            }
            None => (self.el).in_phase(Phase::Terms, |el| read(el, When::Ready)),
        };
        if !local {
            self.el.matches.case_left_open = around;
        }
        let body = body.and_then(|body| self.closed_clause(cx, clause.at, mark, body.tm));
        let body = body.or_else(|no| {
            let for_a_hole = local && self.el.is_refused_for_a_hole(&no);
            let no = match for_a_hole {
                true => no,
                false => self.out_of_a_leaf(no, &leaf),
            };
            self.el.reads_on_past(no, !want, for_a_hole)?;
            let (what, role) = (BlankOrigin::StandIn, Role::StandIn);
            Ok(self.el.blank(cx, against, clause.at, what, role).1.tm)
        });
        let body = self.outside(body)?;
        let body = self.noted(&leaf, cx, body)?;
        self.el.note_the_reading(cx, clause, body);
        let body = antt_values::At { tm: body, cx: cx.k };
        let body = self.node(super::tm::E::At(body, Val::NONE));
        let lets = lets.into_iter().rev();
        let whole = lets.fold(body, |body, (x, ty, value)| self.let_in(x, ty, value, body));
        self.a_flat_case(&leaf, cx, whole);
        Ok(whole)
    }

    /// Refuses a body in which something is open that only another clause could decide; a level from outside may stay. What a case of a
    /// local form leaves open is first for the call around it to decide (matches 9.7).
    fn closed_clause(&mut self, cx: Cx, at: At, mark: Mark, body: Tm) -> Res<Tm> {
        self.el.no_face_waits(mark)?;
        let mut open = Vec::new();
        if self.text.local && self.el.now.around > 0 && !self.el.sketch && !self.el.nothing_open() {
            let open = self.el.open_with_its_lets(cx, body);
            let waits = |&on: &On| self.el.waited_for_outside(mark, &[on]).is_some();
            let outside = open.into_iter().find(waits);
            self.drive.behind = self.drive.behind.or(outside);
            return Ok(body);
        }
        if self.text.local
            && !self.el.sketch
            && let Some(on) = self.el.a_form_waits_for(mark)
        {
            self.drive.behind.get_or_insert(on);
            return Ok(body);
        }
        if !self.goes_on_as_a_sketch() && !self.el.reads_blanks(self.cx) {
            self.el.all_open(body, &mut open);
        }
        let (level, older) = (
            |on: &On| matches!(on, On::Level(_)),
            |el: &El, on: &On| el.born_before(mark, *on),
        );
        if (open.iter().map(|&on| self.el.cause_of(on))).all(|on| level(&on) && older(self.el, &on))
        {
            return Ok(body);
        }
        open.sort_by_key(level);
        let call = self.el.a_call_waits(&open);
        let no = call.unwrap_or_else(|| {
            let (what, open, through) = (ForTheKernel::Clause, crate::told::meta(open[0]), None);
            CannotInfer::TermForTheKernelMentionsSomethingOpen {
                what,
                open,
                through,
            }
            .at(at)
        });
        if level(&open[0]) || open.iter().any(|on| !level(on) && older(self.el, on)) {
            return Err(no);
        }
        self.el.matches.left_open = Some(no);
        Ok(body)
    }

    /// The `where` block of an absurd clause.
    pub fn block_alone(&mut self, reading: Reading<K>) -> Ask<()> {
        self.going()?;
        let clause = self.text.clauses[reading.clause.0 as usize];
        if self.drive.dry {
            return Ok(());
        }
        let cx = self.among(&reading.lambda);
        let (cx, _) = self.with_names(cx, &reading.names)?;
        let cx = self.as_a_block_lists_it(cx, &reading.lambda);
        let cx = self.el.a_new_leaf(cx);
        let cx = self.el.in_no_case(cx);
        let (cx, tree) = (self.el.in_a_copy(cx), self.el.tree);
        for x in (reading.names.iter()).filter_map(|it| pats::var(tree, it.name)) {
            self.el.hover(cx, || crate::hover::Noted::Bound(x));
        }
        let read = self.el.where_block(cx, clause.wheres);
        self.outside(read).map(drop)
    }
}

/// A key for one copy of a clause: each constructor that it covers with its place, which is written from the listed place above it.
pub fn case_of(covers: &Covers<K>) -> Vec<u32> {
    let word = |step: &PatStep<K>| match *step {
        PatStep::Con(c, k) => [c.0, k as u32],
        PatStep::Tuple(k, _) => [u32::MAX, k as u32],
    };
    let (mut all, mut from) = (Vec::new(), 0);
    for (k, (at, con)) in covers.iter().enumerate() {
        let is_above = |&j: &usize| {
            let it = &covers[j].0;
            (it.column, it.path.len() + 1) == (at.column, at.path.len())
                && (it.path.iter().zip(&at.path[..])).all(|(a, b)| word(a) == word(b))
        };
        let above = (from..k).find(is_above);
        from = above.unwrap_or(from);
        let (rest, con) = (above.map_or(0, |_| at.path.len() - 1), con.map(|c| c.0));
        let head = [above.map(|j| j as u32), con].map(|it| it.unwrap_or(u32::MAX));
        all.extend(
            head.into_iter()
                .chain([at.column as u32, at.path.len() as u32]),
        );
        all.extend(at.path[rest..].iter().flat_map(word));
    }
    all
}
