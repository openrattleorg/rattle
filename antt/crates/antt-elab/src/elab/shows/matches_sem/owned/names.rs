// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The names that the text gives to what a refusal speaks of, and where each stands in the text's patterns.
//!
//! The crate names a binder after a hint: the signature's binder, a constructor's declared field, the pattern of some clause that was alive at a split, or nothing. A refusal is read by
//! whoever wrote the clauses, and mends them by it. So, before anything is printed, each live variable that stands at a pattern place (11.1) takes the name that the text writes at that place:
//! first the clause in which the refusal lies, then the function's other clauses, in the text's order. What no clause names keeps the crate's name, and its [`m::Stands`] says so, and says which
//! argument it is, or of which argument it is a part. The cases of an `elim` expression are read as clauses are ([`Row`]). No verdict reads anything here.

use super::super::Member;
use super::*;
use crate::ast::{self, ArgPat, PatHead, TmRef};
use crate::elab::shows::{WrittenAs, kept_from_an_unwritable_binder};
use crate::scope::{self, ClauseLhs};
use crate::token::TokIx;
use antt_matches::text::Body;
use antt_terms::syntax::{Ix, Tm};

/// What a clause writes at a pattern place.
enum Writes {
    /// a name, at the place itself
    Name(TokIx),
    /// A name at a place above it: the clause has a variable where the match has taken a value apart, as an opening in the equations does with a variable at a record type (8.2).
    NameAbove(TokIx),
    /// a blank, `_`, at the place itself
    Blank(TokIx),
    /// another constructor on the way, or no pattern at all
    Nothing,
}

/// Why a clause writes no pattern at a place.
enum NoPattern {
    /// it has a name at a place above it
    NameAbove(TokIx),
    /// it leaves the place open: a blank above it, an implicit argument or field that it does not write, or a left-hand side with no patterns
    LeftOpen,
    /// another constructor, or another form of pattern, stands on the way
    Another,
}

/// A row of the text's patterns: a clause of a function, or a case of an `elim` expression.
#[derive(Clone, Copy)]
enum Row<'p, 'a> {
    Clause(&'p Member<'a>, &'p scope::Clause),
    /// Its pattern `c p̄`; its body and the body's span, and its own span. `column`: the column at which the pattern stands, that of what the `elim` matches on; none under a written motive, where the case is a match
    /// of its own and its columns are c's fields and dimensions (12.1).
    Case {
        pattern: &'p ast::Pat,
        column: Option<usize>,
        body: (TmRef, Span),
        whole: Span,
    },
}

impl Row<'_, '_> {
    /// the whole clause, or the whole case
    fn span(&self) -> Span {
        match self {
            Row::Clause(_, clause) => clause.span,
            Row::Case { whole, .. } => *whole,
        }
    }

    fn body(&self) -> Span {
        match self {
            Row::Clause(member, clause) => member.ast.span(clause.body),
            Row::Case { body, .. } => body.1,
        }
    }
}

/// Where the variables of a refusal stand, and the refusal's context with the text's names in it.
pub(super) struct Named {
    pub(super) here: Cx,
    pub(super) stands: Vec<(MVar, m::Stands)>,
    /// An entry's old binder, with the binder by which the entry was bound again: two that stand at one place. A name of the text can be given to one binder only (`Cx::alias`): the later has it, and the
    /// earlier is shown as the later.
    pub(super) bound_again: Vec<(MVar, MVar)>,
    /// The variables at whose places the clause, or the case, in which the refusal lies writes a tuple or a record's pattern of names and blanks. The match has not taken
    /// such a variable apart where the refusal is made, and the text has no name for it ([`Reads::with_the_texts_tuples`]).
    pub(super) tuples: Vec<reads::WrittenApart>,
    /// The whole arguments of a function by clauses, still variables where the refusal is made, that some clause MATCHES: it writes a constructor's pattern there. Each with its number, from 1. The
    /// text has no place to name such a one ([`Reads::closed_by_its_reason`]).
    pub(super) matched: Vec<(MVar, u32)>,
    /// The components of the variables that the match has opened and the text writes whole ([`Judge::with_what_was_opened`]).
    pub(super) opened: Vec<Opened>,
    /// The names that the clause, or the case, in which the refusal lies writes where an index equation has decided the value, each with its slot ([`Judge::with_what_was_decided`]).
    pub(super) decided: Vec<(TokIx, Slot)>,
}

/// A live component for which the text has no name: the whole's name, the component's place, and how many of that place's steps lead to the whole.
pub(super) type Opened = (Whole, PatPlace<K>, usize);

/// An opened variable, as a refusal names it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Whole {
    pub(super) name: Name,
    id: ast::BinderId,
    /// False: it is an implicit argument that no clause binds. It goes by the signature's name, as if the clause bound it so, which the refusal advises.
    pub(super) bound: bool,
}

impl<'a, 'g, 'v> Judge<'_, 'a, 'g, 'v> {
    /// The function in whose clauses `at` lies, or at whose name, by its position among those that are compiled together. None in a judge that compiles no function, and for a span that lies in
    /// neither.
    pub(super) fn member_at(&self, at: Span) -> Option<usize> {
        let within = |outer: Span| outer.start <= at.start && at.end <= outer.end;
        // (a refusal of the function as a whole is told at its name)
        (self.members.iter()).position(|m| {
            within(self.el.toks.span(m.of.name)) || m.clauses.iter().any(|c| within(c.span))
        })
    }

    /// The rows of the match of which a refusal is told: the clauses of the function `member`; in a judge for an `elim` expression, its cases, whose patterns stand at the last of the label's
    /// `columns` columns (12.2: the implicit binders that the form opens come before what it matches on). Empty in a judge that has neither.
    fn rows(&self, member: Option<usize>, columns: usize) -> Vec<Row<'_, 'a>> {
        if let Some(member) = member.and_then(|i| self.members.get(i)) {
            return (member.clauses.iter())
                .map(|c| Row::Clause(member, c))
                .collect();
        }
        let (Some(cases), Some(column)) = (self.local.as_deref(), columns.checked_sub(1)) else {
            return Vec::new();
        };
        (cases.written())
            .map(|(pattern, body, whole)| Row::Case {
                pattern,
                column: (!cases.with_a_motive).then_some(column),
                body: (body, self.el.span(body)),
                whole,
            })
            .collect()
    }

    /// `here`, a refusal's context, with each of `places` under the name that the text gives it, in the clauses of the function `member` or in the cases of the `elim` expression; and where each
    /// stands. `its_own_names`: the refusal's terms are read in the clause in which `at` lies, where another clause's names mean nothing.
    pub(super) fn as_the_text_names_them(
        &self,
        mut here: Cx,
        places: &[(MVar, PatPlace<K>)],
        member: Option<usize>,
        label: &Label<K>,
        at: Span,
        its_own_names: bool,
    ) -> Named {
        let rows = self.rows(member, label.columns.len());
        if rows.is_empty() {
            return Named {
                here,
                stands: Vec::new(),
                bound_again: Vec::new(),
                tuples: Vec::new(),
                matched: Vec::new(),
                opened: Vec::new(),
                decided: Vec::new(),
            };
        }
        // the clause, or the case, in which the refusal lies comes first
        let in_hand = |row: &Row<'_, '_>| row.span().start <= at.start && at.end <= row.span().end;
        let first = rows.iter().position(in_hand);
        // (under a written motive the label's columns are those of the one case: another case's patterns say nothing of them)
        let alone =
            matches!(rows[0], Row::Case { column: None, .. }) || (its_own_names && first.is_some());
        let others = (0..rows.len()).filter(|k| !alone && Some(*k) != first);
        let clauses = first.into_iter().chain(others);
        let decided: Vec<(TokIx, Slot)> = (first.into_iter())
            .flat_map(|k| decided_in(label).into_iter().map(move |at| (k, at)))
            .filter_map(|(k, (slot, place))| match self.writes_at(rows[k], &place) {
                Writes::Name(tok) if self.el.binder_id(tok).nameable() => Some((tok, slot)),
                _ => None,
            })
            .collect();
        let mut names: Vec<Option<TokIx>> = vec![None; places.len()];
        let mut above: Vec<Option<TokIx>> = vec![None; places.len()];
        // where the clause in which the refusal lies writes `_`
        let mut blanks: Vec<Option<TokIx>> = vec![None; places.len()];
        for clause in clauses {
            for (k, (_, place)) in places.iter().enumerate() {
                if names[k].is_some() {
                    continue;
                }
                match self.writes_at(rows[clause], place) {
                    // (a name that a host generated is no name to write the variable by: `Cx::alias`)
                    Writes::Name(tok) if !self.el.binder_id(tok).nameable() => {}
                    // (One spelling names one PLACE: a later clause's `n` is not put beside another place's `n`. Two binders can stand at one place, an entry's old binder and the one that it was
                    // bound again by: they are one entry, and go by one name.)
                    Writes::Name(tok) => {
                        let alike = |t: TokIx| self.el.text(t) == self.el.text(tok);
                        let taken = (names.iter().zip(places)).any(|(t, (_, other))| {
                            t.is_some_and(alike) && !same_place(other, place)
                        }) || decided.iter().any(|(t, _)| *t != tok && alike(*t));
                        if !taken {
                            names[k] = Some(tok);
                        }
                    }
                    Writes::NameAbove(tok) => above[k] = above[k].or(Some(tok)),
                    Writes::Blank(tok) if first == Some(clause) => {
                        blanks[k] = Some(tok);
                    }
                    Writes::Blank(_) | Writes::Nothing => {}
                }
            }
        }
        // (where no clause writes anything for an implicit argument that the match has opened: the signature's name for it, unless that spelling means something here, which to bind it so would hide)
        let passed_over: Vec<Option<&str>> = (places.iter().enumerate())
            .map(|(k, (_, place))| {
                let (Row::Clause(member, _), None, None) = (rows[0], names[k], above[k]) else {
                    return None;
                };
                let binder = *member.of.columns.get(place.column)?;
                let name = &*member.of.skeleton.get(binder)?.as_ref()?.name;
                let left_out = |row: &Row<'_, 'a>| {
                    matches!(
                        self.pattern_at(*row, &up_to(place, 0)),
                        Err(NoPattern::LeftOpen)
                    )
                };
                let projections = !place.path.is_empty()
                    && (place.path.iter()).all(|step| matches!(step, PatStep::Tuple(..)));
                let means_something = || {
                    let (el, ts) = (&*self.el, self.el.terms());
                    (names.iter().chain(&above).flatten()).any(|t| el.text(*t) == name)
                        || (here.writable_in(ts).iter().flatten())
                            .any(|(x, _)| *ts.name_str(*x) == *name)
                        || kept_from_an_unwritable_binder(el.seen, &el.brought_here(), name)
                };
                (projections && rows.iter().all(left_out) && !means_something()).then_some(name)
            })
            .collect();
        let mut stands = Vec::with_capacity(places.len());
        let mut bound_again = Vec::new();
        for (k, (x, place)) in places.iter().enumerate() {
            let later = (places.iter())
                .filter(|(y, other)| {
                    y.0.0 > x.0.0 && y.0.0 < here.lvl().0 && same_place(other, place)
                })
                .map(|(y, _)| *y)
                .max_by_key(|y| y.0.0);
            match later {
                Some(later) => bound_again.push((*x, later)),
                // (A binder that no clause names, and that the clause in hand writes as `_`, is tied to that `_`: then a refusal that shows it says where the text binds it, and to write a name
                // there: `Cx::blank_that_binds`.)
                None => {
                    if let Some(tok) = names[k].or(blanks[k]).filter(|_| x.0.0 < here.lvl().0) {
                        here = here.alias(x.0, self.el.name(tok), self.el.binder_id(tok));
                    }
                }
            }
            // ("argument 2": of a FUNCTION's clauses alone. The columns of an `elim` expression are no arguments of anything that the text declares: what it matches on, or, under a written
            // motive, the fields of a case's constructor.)
            if !matches!(rows[0], Row::Clause(..)) {
                continue;
            }
            stands.push((
                *x,
                m::Stands {
                    argument: place.column as u32 + 1,
                    whole: place.path.is_empty(),
                    named_in_the_text: names[k].is_some(),
                    part_of: above[k]
                        .filter(|_| names[k].is_none())
                        .map(|tok| self.el.named_at(tok))
                        .or_else(|| Some(self.el.named_bare(passed_over[k]?, None))),
                },
            ));
        }
        let names_alone = |parts: &[ast::Pat]| {
            (parts.iter())
                .map(|p| match p {
                    ast::Pat::Var(x) => Some(Some(*x)),
                    ast::Pat::Anon(_) => Some(None),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()
        };
        let tuples = (first.into_iter())
            .flat_map(|k| places.iter().map(move |(x, place)| (k, *x, place)))
            .filter(|(_, x, _)| x.0.0 < here.lvl().0 && !bound_again.iter().any(|it| it.0 == *x))
            .filter_map(|(k, x, place)| match self.pattern_at(rows[k], place) {
                Ok(ast::Pat::Tuple(parts)) => Some((x, names_alone(parts)?, None)),
                Ok(ast::Pat::Record(_, labels, parts)) => {
                    let labels = labels.iter().map(|t| self.el.name(*t)).collect();
                    Some((x, names_alone(parts)?, Some(labels)))
                }
                _ => None,
            })
            .collect();
        // (not where the one clause that gives names writes `_`: there a name can be written)
        let matched = (places.iter().zip(&blanks))
            .filter_map(|(place, blank)| (!alone || blank.is_none()).then_some(place))
            .filter(|(x, place)| x.0.0 < here.lvl().0 && place.path.is_empty())
            .filter(|(_, place)| {
                rows.iter().any(|row| {
                    matches!(row, Row::Clause(..))
                        && matches!(self.pattern_at(*row, place), Ok(ast::Pat::Con { .. }))
                })
            })
            .map(|(x, place)| (*x, place.column as u32 + 1))
            .collect();
        // (one spelling names one place, as above; and what lies between the whole and the component is projections alone)
        let taken =
            |tok: TokIx| (names.iter().flatten()).any(|t| self.el.text(*t) == self.el.text(tok));
        let opened = (places.iter().enumerate())
            .filter(|(k, (x, _))| {
                names[*k].is_none() && !bound_again.iter().any(|(old, _)| old == x)
            })
            .filter_map(|(k, (_, place))| {
                if let Some(name) = passed_over[k] {
                    let whole = Whole {
                        name: self.el.terms().name(name),
                        // (no text is read here: the id only says that the name can be written)
                        id: ast::BinderId::at(at),
                        bound: false,
                    };
                    return Some((whole, place.clone(), 0));
                }
                let whole =
                    above[k].filter(|tok| !taken(*tok) && self.el.binder_id(*tok).nameable())?;
                let steps = (0..place.path.len()).find(|steps| {
                    let there = up_to(place, *steps);
                    (rows.iter()).any(
                        |row| matches!(self.writes_at(*row, &there), Writes::Name(t) if t == whole),
                    )
                })?;
                (place.path[steps..]
                    .iter()
                    .all(|step| matches!(step, PatStep::Tuple(..))))
                .then(|| {
                    let whole = Whole {
                        name: self.el.name(whole),
                        id: self.el.binder_id(whole),
                        bound: true,
                    };
                    (whole, place.clone(), steps)
                })
            })
            .collect();
        Named {
            here,
            stands,
            bound_again,
            tuples,
            matched,
            opened,
            decided,
        }
    }

    /// `here`, with each name of `decided` ([`Named::decided`]) defined as what its slot holds, as at a leaf (20.7a, 2): so no other variable is shown by it. A name that `here`
    /// binds already, such as the whole of what was opened, is left alone, and so is a dimension's.
    pub(super) fn with_what_was_decided(
        &mut self,
        mut here: Cx,
        label: &Label<K>,
        decided: &[(TokIx, Slot)],
    ) -> Cx {
        for (tok, slot) in decided {
            let id = self.el.binder_id(*tok);
            let bound = (here.writable_in(self.el.terms()).iter().flatten()).any(|(_, y)| *y == id);
            if let (false, (value, Some(ty))) = (bound, label.row(*slot).held.as_held()) {
                here = here.define(self.st, self.el.name(*tok), id, ty, value);
            }
        }
        here
    }

    /// `here`, with each variable that the match has opened defined under the text's name as what its slot now holds, as at a leaf (20.7a, 2); and with the notes by which a refusal shows that value
    /// as `a`, and a component as `a.left`: the text can write neither `left` nor the record of the components. `Cx` reads only so many notes, the newest first: so the wholes are noted last,
    /// and a record's first fields, at which its equations are taken first, after its later ones.
    pub(super) fn with_what_was_opened(
        &mut self,
        here: Cx,
        label: &Label<K>,
        opened: &[Opened],
    ) -> Cx {
        if opened.is_empty() {
            return here;
        }
        let (mut here, ts) = (here.at_a_leaf(), self.el.terms());
        let mut wholes: Vec<(Whole, Lvl, Val)> = Vec::new();
        for (name, place, steps) in opened {
            if !wholes.iter().any(|(defined, ..)| defined == name)
                && let Some(slot) = slot_at(label, &up_to(place, *steps))
                && let (value, Some(ty)) = label.row(slot).held.as_held()
            {
                wholes.push((*name, here.lvl(), value));
                here = here.define(self.st, name.name, name.id, ty, value);
            }
        }
        let mut noted: crate::hash::Set<Vec<usize>> = Default::default();
        for (name, place, steps) in opened.iter().rev() {
            let Some(&(_, level, mut value)) = wholes.iter().find(|(defined, ..)| defined == name)
            else {
                continue;
            };
            let mut written = ts.add(Tm::Var(Ix(here.lvl().0 - 1 - level.0)));
            let mut way = vec![level.0 as usize];
            for step in &place.path[*steps..] {
                let forced = self.st.force(value).v;
                let (PatStep::Tuple(k, _), antt_values::View::Rec(labels, fields)) =
                    (step, self.st.m.view(forced))
                else {
                    break;
                };
                if *k >= fields.len() {
                    break;
                }
                let label = self.st.name(self.st.m.terms.labels(labels)[*k]);
                (value, written) = (fields.get(*k), ts.add(Tm::Proj(written, label)));
                way.push(*k);
                if noted.insert(way.clone()) {
                    here.the_text_writes(value, WrittenAs::Term(written, here.lvl()), None);
                }
            }
        }
        for (_, level, value) in wholes {
            here.the_text_writes(value, WrittenAs::Name(level), None);
        }
        here
    }

    /// Whether the clause, or the case, in which `at` lies writes a name at `place`.
    pub(super) fn names_the_place(
        &self,
        member: Option<usize>,
        columns: usize,
        at: Span,
        place: &PatPlace<K>,
    ) -> bool {
        let rows = self.rows(member, columns);
        let in_hand = |row: &&Row<'_, '_>| row.span().start <= at.start && at.end <= row.span().end;
        rows.iter().find(in_hand).is_some_and(|row| {
            matches!(self.writes_at(*row, place), Writes::Name(x) if self.el.binder_id(x).nameable())
        })
    }

    /// [`Self::rows`], but under a written motive only the cases of the constructor whose fields the columns are.
    fn rows_of_these_columns(&self, member: Option<usize>, columns: usize) -> Vec<Row<'_, 'a>> {
        let (mut rows, data) = (self.rows(member, columns), self.el.seen.directory());
        rows.retain(|row| match row {
            Row::Case {
                pattern:
                    ast::Pat::Con {
                        con: PatHead::Con(candidates) | PatHead::As(_, candidates),
                        ..
                    },
                column: None,
                ..
            } => (candidates.iter()).any(|g| data.con_ref(*g) == self.cases_of),
            _ => true,
        });
        rows
    }

    /// If no clause, or case, takes apart what stands at `slot`: the first name that one writes there, if any.
    pub(super) fn name_of_the_whole(
        &self,
        member: Option<usize>,
        label: &Label<K>,
        slot: Slot,
    ) -> Option<Option<TokIx>> {
        let rows = self.rows_of_these_columns(member, label.columns.len());
        let place = place_of_the_slot(label, slot)?;
        let takes_apart = |row: &Row<'_, 'a>| match self.pattern_at(*row, &place) {
            Ok(ast::Pat::Tuple(parts)) => !parts.is_empty(),
            written => matches!(written, Ok(ast::Pat::Record(..) | ast::Pat::Con { .. })),
        };
        if rows.is_empty() || rows.iter().any(takes_apart) {
            return None;
        }
        Some(
            rows.iter()
                .find_map(|row| match self.writes_at(*row, &place) {
                    Writes::Name(tok) if self.el.binder_id(tok).nameable() => Some(tok),
                    _ => None,
                }),
        )
    }

    /// The slots that an index equation has decided, and at which some clause, or case, writes a constructor's pattern.
    pub(super) fn decided_and_matched(&self, member: Option<usize>, label: &Label<K>) -> Vec<Slot> {
        let rows = self.rows_of_these_columns(member, label.columns.len());
        let written = |place: &PatPlace<K>| {
            (rows.iter())
                .any(|row| matches!(self.pattern_at(*row, place), Ok(ast::Pat::Con { .. })))
        };
        (decided_in(label).into_iter())
            .filter_map(|(slot, place)| written(&place).then_some(slot))
            .collect()
    }

    /// The field `r` beside which a case of the `elim` expression writes the name at `h`, as `(r → h)`.
    pub(super) fn field_written_with(&self, h: TokIx) -> Option<TokIx> {
        let mut to_read: Vec<&ast::Pat> = (self.local.as_deref()?.written())
            .map(|(pattern, ..)| pattern)
            .collect();
        while let Some(p) = to_read.pop() {
            match p {
                ast::Pat::Hyp(r, named) if *named == h => return Some(*r),
                ast::Pat::Tuple(parts) | ast::Pat::Record(.., parts) => to_read.extend(parts),
                ast::Pat::Con { pats, .. } => to_read.extend(pats.iter().map(|a| match a {
                    ArgPat::Explicit(p) | ArgPat::Named(_, p) => p,
                })),
                ast::Pat::Var(_) | ast::Pat::Anon(_) | ast::Pat::Hyp(..) => {}
            }
        }
        None
    }

    /// What `row` writes at `place`.
    fn writes_at(&self, row: Row<'_, 'a>, place: &PatPlace<K>) -> Writes {
        match self.pattern_at(row, place) {
            Ok(ast::Pat::Var(x) | ast::Pat::Hyp(x, _)) => Writes::Name(*x),
            Ok(ast::Pat::Anon(blank)) => Writes::Blank(*blank),
            Ok(_) | Err(NoPattern::LeftOpen | NoPattern::Another) => Writes::Nothing,
            Err(NoPattern::NameAbove(above)) => Writes::NameAbove(above),
        }
    }

    /// If the whole body of the clause, or the case, at `at` is `elim y [ ]`: the slot of `y`, if `label` has a constructor there.
    pub(super) fn split_with_no_case(
        &self,
        member: Option<usize>,
        label: &Label<K>,
        at: Span,
    ) -> Option<Slot> {
        let rows = self.rows(member, label.columns.len());
        let row = *rows.iter().find(|row| row.span() == at)?;
        let (ast, body) = match row {
            Row::Clause(member, clause) => (member.ast, clause.body),
            Row::Case { body, .. } => (self.el.ast, body.0),
        };
        let is_y = |tok| super::super::text::body_of(self.el, ast, &[tok], body) != Body::Term;
        (slots_of(label).into_iter())
            .filter(|(slot, _)| matches!(label.row(*slot).parts, Parts::Con(..)))
            .find(|(_, place)| matches!(self.writes_at(row, place), Writes::Name(tok) if is_y(tok)))
            .map(|(slot, _)| slot)
    }

    /// Where the clause, or the case, at `clause_at` writes a constructor's pattern at `place`: that pattern's span. For a refusal's `related`.
    pub(super) fn constructor_pattern_at(
        &self,
        member: Option<usize>,
        columns: usize,
        clause_at: Span,
        place: &PatPlace<K>,
    ) -> Option<Span> {
        let rows = self.rows(member, columns);
        let row = rows.iter().find(|row| row.span() == clause_at)?;
        match self.pattern_at(*row, place) {
            Ok(ast::Pat::Con { span, .. }) => Some(*span),
            _ => None,
        }
    }

    /// The body of the clause that makes the case `label`, where exactly ONE clause of the function does: a refusal of that case stands there, where the clause's variables are in scope and a hole shows the
    /// goal; a whole clause is no place for a term. A clause makes the case if, wherever the label has a constructor, it writes that constructor, or a name or a blank there or above, or nothing. None
    /// where several clauses do: such a case has no one body. (Clauses do not overlap, 4.4: so of a case that the tree has split as far as the clauses write, one clause fits.)
    pub(super) fn body_of_the_case(
        &self,
        member: Option<usize>,
        label: &Label<K>,
        of_the_cube: Option<ConRef>,
    ) -> Option<Span> {
        let rows = self.rows(member, label.columns.len());
        let data = self.el.seen.directory();
        // (Under a written motive the label holds the fields of the case's constructor, and not the constructor: the case is known by the cube's, `of_the_cube`.)
        if let Some(Row::Case { column: None, .. }) = rows.first() {
            let c = of_the_cube?;
            let is_its_case = |row: &&Row<'_, 'a>| {
                matches!(row, Row::Case { pattern: ast::Pat::Con { con: PatHead::Con(candidates) | PatHead::As(_, candidates), .. }, .. }
                    if candidates.iter().any(|g| data.con_ref(*g) == Some(c)))
            };
            return rows.iter().find(is_its_case).map(Row::body);
        }
        let held = held_by(label);
        let makes_it = |row: &&Row<'_, 'a>| self.makes_the_case(**row, &held);
        let mut making = rows.iter().filter(makes_it);
        let (one, None) = (making.next()?, making.next()) else {
            return None;
        };
        Some(one.body())
    }

    /// Where `at` is a whole clause whose body is `elim y [ ]`, which the crate tells at the clause (4.8): that body.
    pub(super) fn elim_of_no_case(&self, at: Span) -> Option<Span> {
        let member = self.members.get(self.member_at(at)?)?;
        let clause = member.clauses.iter().find(|clause| clause.span == at)?;
        matches!(member.ast.get(clause.body), ast::Tm::Elim { cases, .. } if cases.is_empty())
            .then(|| member.ast.span(clause.body))
    }

    /// Whether `row` makes the case whose label holds the constructors `held`: wherever the label has a constructor, the row writes that constructor, or a name or a blank there or above, or leaves
    /// the place open.
    fn makes_the_case(&self, row: Row<'_, 'a>, held: &[(ConRef, PatPlace<K>)]) -> bool {
        let data = self.el.seen.directory();
        held.iter()
            .all(|(c, place)| match self.pattern_at(row, place) {
                Ok(ast::Pat::Con {
                    con: PatHead::Con(candidates) | PatHead::As(_, candidates),
                    ..
                }) => candidates.iter().any(|g| data.con_ref(*g) == Some(*c)),
                Ok(ast::Pat::Var(_) | ast::Pat::Hyp(..) | ast::Pat::Anon(_)) => true,
                Ok(_) | Err(NoPattern::Another) => false,
                Err(NoPattern::NameAbove(_) | NoPattern::LeftOpen) => true,
            })
    }

    /// Where the text writes the constructor `c` of the case `label`, in which an index equation arose: the pattern of `c` in the first clause, or case of an `elim`, that makes the case and writes
    /// `c` at the place that was split. The crate tells such a refusal at `split`, which is the pattern that the FIRST clause alive at the split writes there, whatever its constructor: a clause
    /// with which nothing need be wrong. None where no row writes `c` there (a variable or a blank covers the case), or the place is not found.
    pub(super) fn pattern_of_the_case(
        &self,
        member: Option<usize>,
        label: &Label<K>,
        c: ConRef,
        split: Span,
    ) -> Option<Span> {
        let rows = self.rows(member, label.columns.len());
        let data = self.el.seen.directory();
        let writes_c = |p: &ast::Pat| match p {
            ast::Pat::Con {
                con: PatHead::Con(candidates) | PatHead::As(_, candidates),
                span,
                ..
            } if candidates.iter().any(|g| data.con_ref(*g) == Some(c)) => Some(*span),
            _ => None,
        };
        // (under a written motive the label holds the constructor's fields, and not the constructor: the case is the one whose own pattern is `c`'s)
        if let Some(Row::Case { column: None, .. }) = rows.first() {
            return rows.iter().find_map(|row| match row {
                Row::Case { pattern, .. } => writes_c(pattern),
                Row::Clause(..) => None,
            });
        }
        let held = held_by(label);
        // The place that was split: one at which the label holds `c`, and at which some row writes the pattern that stands at `split`. (A label can hold one constructor at several places.)
        let stands_at_the_split = |place: &PatPlace<K>| {
            rows.iter().any(|row| {
                matches!(self.pattern_at(*row, place), Ok(ast::Pat::Con { span, .. }) if *span == split)
            })
        };
        let (_, place) =
            (held.iter()).find(|(held, place)| *held == c && stands_at_the_split(place))?;
        (rows.iter())
            .filter(|row| self.makes_the_case(**row, &held))
            .find_map(|row| self.pattern_at(*row, place).ok().and_then(writes_c))
    }

    /// The pattern that `row` writes at `place`; or why it writes none there.
    fn pattern_at<'p>(
        &self,
        row: Row<'p, 'a>,
        place: &PatPlace<K>,
    ) -> Result<&'p ast::Pat, NoPattern> {
        let mut p = match row {
            Row::Clause(member, clause) => {
                let ClauseLhs::Patterns { pats, .. } = &clause.lhs else {
                    return Err(NoPattern::LeftOpen);
                };
                (self.at_the_column(member, pats, place.column)).ok_or(NoPattern::LeftOpen)?
            }
            // (a case writes nothing for the implicit binders that the form opens)
            Row::Case {
                pattern,
                column: Some(column),
                ..
            } => match place.column == column {
                true => pattern,
                false => return Err(NoPattern::LeftOpen),
            },
            // (under a written motive: the column is a field, or a dimension, of the case's own constructor)
            Row::Case {
                pattern,
                column: None,
                ..
            } => {
                let ast::Pat::Con {
                    con: PatHead::Con(candidates) | PatHead::As(_, candidates),
                    pats,
                    ..
                } = pattern
                else {
                    return Err(NoPattern::Another);
                };
                // (scope checking may leave several candidates of one spelling: the columns are those of the constructor whose cases are gone through)
                let data = self.el.seen.directory();
                let its_own = |g: &&_| data.con_ref(**g) == self.cases_of;
                let declared = (candidates.iter().find(its_own).into_iter())
                    .chain(candidates.iter())
                    .find_map(|g| data.constructors_of_any(*g))
                    .ok_or(NoPattern::Another)?;
                at_the_field(self.el, &declared.fields, pats, place.column)
                    .ok_or(NoPattern::LeftOpen)?
            }
        };
        let data = self.el.seen.directory();
        for step in place.path.iter() {
            p = match (step, p.within_its_name()) {
                (_, ast::Pat::Var(x) | ast::Pat::Hyp(x, _)) => {
                    return Err(NoPattern::NameAbove(*x));
                }
                (_, ast::Pat::Anon(_)) => return Err(NoPattern::LeftOpen),
                (PatStep::Tuple(..), ast::Pat::Tuple(parts)) => {
                    (Labels::places().part(parts, *step)).ok_or(NoPattern::Another)?
                }
                (PatStep::Tuple(..), ast::Pat::Record(_, labels, parts)) => {
                    let label = |k| super::super::text::label(self.el, self.el.name(labels[k]));
                    let none = match labels.rest {
                        true => NoPattern::LeftOpen,
                        false => NoPattern::Another,
                    };
                    &parts[(step.position(parts.len(), label)).ok_or(none)?]
                }
                (
                    PatStep::Con(c, k),
                    ast::Pat::Con {
                        con: PatHead::Con(candidates) | PatHead::As(_, candidates),
                        pats,
                        ..
                    },
                ) => {
                    let declared = (candidates.iter())
                        .find(|g| data.con_ref(**g) == Some(*c))
                        .and_then(|g| data.constructors_of_any(*g))
                        .ok_or(NoPattern::Another)?;
                    // (an implicit field that the pattern does not write)
                    at_the_field(self.el, &declared.fields, pats, *k).ok_or(NoPattern::LeftOpen)?
                }
                _ => return Err(NoPattern::Another),
            };
        }
        Ok(p.within_its_name())
    }

    /// The pattern that a clause writes for the column `column` (3.8), read as `text::shape` reads a left-hand side: an explicit pattern is the next explicit binder's, and `{x = p}` the next
    /// implicit binder's that is called `x`, and none beyond the next explicit one (spec §4.11).
    fn at_the_column<'p>(
        &self,
        member: &Member<'a>,
        pats: &'p [ArgPat],
        column: usize,
    ) -> Option<&'p ast::Pat> {
        let (columns, skeleton) = (&member.of.columns, &member.of.skeleton);
        let wanted = *columns.get(column)?;
        // (A binder with no name in the skeleton that is no column is a proof's, which is never written. One past the skeleton is a dimension, or a binder of what the result type computes to.)
        let explicit =
            |k: &usize| skeleton.get(*k).is_none_or(Option::is_none) && columns.contains(k);
        let end = skeleton.len().max(wanted + 1);
        let mut cursor = 0;
        for a in pats {
            let (found, p) = match a {
                ArgPat::Explicit(p) => ((cursor..end).find(explicit), p),
                ArgPat::Named(x, p) => {
                    let found = (cursor..skeleton.len())
                        .take_while(|k| !explicit(k))
                        .find(|k| skeleton[*k].as_ref().is_some_and(|b| self.el.fits(*x, b)));
                    (found, p)
                }
            };
            if found == Some(wanted) {
                return Some(p);
            }
            cursor = found.map_or(end, |k| k + 1);
        }
        None
    }
}

/// Each constructor that `label` holds, with its place.
fn held_by(label: &Label<K>) -> Vec<(ConRef, PatPlace<K>)> {
    let mut held = Vec::new();
    let mut to_read: Vec<(Slot, PatPlace<K>)> = (label.columns.iter().enumerate())
        .map(|(k, slot)| (*slot, PatPlace::column(k)))
        .collect();
    while let Some((slot, place)) = to_read.pop() {
        let parts = &label.row(slot).parts;
        to_read.extend(parts.steps().map(|(step, s)| (s, place.then(step))));
        if let Parts::Con(c, _) = parts {
            held.push((*c, place));
        }
    }
    held
}

pub(super) fn same_place(a: &PatPlace<K>, b: &PatPlace<K>) -> bool {
    a.column == b.column && a.path == b.path
}

/// The pattern place of each slot of `label` that holds a variable of its own, read off the label: a column, then a step for each constructor or tuple on the way (11.1). A refusal that is made with a label
/// and no state in hand tells of no places (`Failed::placed`); and a label can be older than the refusal, and hold the old binder of an entry that has been bound again since.
pub(super) fn places_of(label: &Label<K>) -> Vec<(MVar, PatPlace<K>)> {
    (wholes_of(label).into_iter())
        .filter_map(|(slot, place)| Some((label.row(slot).own?, place)))
        .collect()
}

/// The slots of `label` that are not taken apart and hold no variable of their own, each with its place.
fn decided_in(label: &Label<K>) -> Vec<(Slot, PatPlace<K>)> {
    let mut all = wholes_of(label);
    all.retain(|(slot, _)| label.row(*slot).own.is_none());
    all
}

/// The slots of `label` that are not taken apart, each with its place.
fn wholes_of(label: &Label<K>) -> Vec<(Slot, PatPlace<K>)> {
    let mut all = slots_of(label);
    all.retain(|(slot, _)| matches!(label.row(*slot).parts, Parts::Whole));
    all
}

/// The slots of `label`, each with its place.
fn slots_of(label: &Label<K>) -> Vec<(Slot, PatPlace<K>)> {
    let mut found = Vec::new();
    let mut to_read: Vec<(Slot, PatPlace<K>)> = (label.columns.iter().enumerate())
        .map(|(k, slot)| (*slot, PatPlace::column(k)))
        .collect();
    while let Some((slot, place)) = to_read.pop() {
        let parts = label.row(slot).parts.steps();
        to_read.extend(parts.map(|(step, s)| (s, place.then(step))));
        found.push((slot, place));
    }
    found
}

/// The pattern place of the slot `wanted` of `label`, whatever it holds.
pub(super) fn place_of_the_slot(label: &Label<K>, wanted: Slot) -> Option<PatPlace<K>> {
    let mut to_read: Vec<(Slot, PatPlace<K>)> = (label.columns.iter().enumerate())
        .map(|(k, slot)| (*slot, PatPlace::column(k)))
        .collect();
    while let Some((slot, place)) = to_read.pop() {
        if slot == wanted {
            return Some(place);
        }
        let parts = label.row(slot).parts.steps();
        to_read.extend(parts.map(|(step, s)| (s, place.then(step))));
    }
    None
}

/// The place to which the first `steps` steps of `place` lead.
fn up_to(place: &PatPlace<K>, steps: usize) -> PatPlace<K> {
    PatPlace {
        column: place.column,
        path: place.path[..steps].into(),
    }
}

/// The slot of `label` that stands at `place`; none where the label has no such column, has not been taken apart so far down, or takes a slot apart
/// otherwise than a step of `place` says (another constructor, or a tuple for a constructor).
pub(super) fn slot_at(label: &Label<K>, place: &PatPlace<K>) -> Option<Slot> {
    label.slot_at(place.column, &place.path)
}

/// Where the dimensions of a path constructor's cube stand in `label`: the places of the dimensions of each pattern of `c` that it holds, the outermost first.
pub(super) fn dimensions_of(label: &Label<K>, c: ConRef) -> Vec<PatPlace<K>> {
    let mut all: Vec<PatPlace<K>> = (places_of(label).into_iter())
        .filter(|(x, place)| {
            matches!(place.path.last(), Some(PatStep::Con(d, _)) if *d == c)
                && label
                    .slot_of(*x)
                    .is_some_and(|slot| label.row(slot).held.as_held().1.is_none())
        })
        .map(|(_, place)| place)
        .collect();
    let position = |place: &PatPlace<K>| match place.path.last() {
        Some(PatStep::Con(_, k)) => (place.path.len(), place.column, *k),
        _ => (0, 0, 0),
    };
    all.sort_by_key(position);
    all
}

/// The pattern that a constructor pattern's arguments `pats` write for field `k` of the constructor, a path constructor's dimensions counting as its last fields (11.1).
fn at_the_field<'p>(
    el: &crate::elab::shows::Elab<'_>,
    fields: &[crate::directory::FieldInfo],
    pats: &'p [ArgPat],
    k: usize,
) -> Option<&'p ast::Pat> {
    match fields.get(k).and_then(|f| f.implicit.as_ref()) {
        Some(binder) => pats.iter().find_map(|a| match a {
            ArgPat::Named(x, p) if !x.tok.is_inserted() && el.fits(*x, binder) => Some(p),
            _ => None,
        }),
        None => {
            let before = (fields.iter().take(k).filter(|f| f.implicit.is_none())).count();
            let nth = before + k.saturating_sub(fields.len());
            (pats.iter())
                .filter_map(|a| match a {
                    ArgPat::Explicit(p) => Some(p),
                    ArgPat::Named(..) => None,
                })
                .nth(nth)
        }
    }
}
