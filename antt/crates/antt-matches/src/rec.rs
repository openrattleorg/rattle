// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Recursion (section 11).
//!
//! A split is a plain case analysis and gives no hypothesis. Recursion is a node of its own in the
//! tree, on one variable y of the state at which it stands. Where the nodes stand, which of two forms
//! each takes and which earlier arguments each lets a call vary are read from the clauses' text and
//! from declarations; the judgments that are asked are premises, whose "no" refuses. 11.3's
//! step 3 is the one that does otherwise, and the section's "Stability" says why it is harmless.
//!
//! **Who calls what.** [`crate::tree::node`] asks [`place`] at every node, once 4.5 has named the
//! column. On [`Placed::Ind`] it hands the [`NodeAt`] to [`crate::split::split`], which makes 11.6's
//! node; on [`Placed::Rec`] it calls [`node`], which makes 11.7's and calls the tree back for what
//! stands beneath. At a leaf with a call still unserved it refuses by [`left_at_a_leaf`]. The
//! elaborator calls [`serve()`] from inside a body, wherever it meets a call (11.8, 19.8).
//!
//! Functions declared together (11.9) are [`together()`]'s.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use crate::deriv::{NodeAt, Outcome, Rec, RecParts, Split};
use crate::judge::{self, Formed};
use crate::sem::{
    Ask, Asked, At, Bound, Declared, ElimHead, FaceKind, Hint, Open, Premise, Rule, SegEntry, Sem,
    SortOf, Tm, TypeHead, Typed, Types, V, Var,
};
use crate::state::{
    Down, Entry, InAStep, Label, Named, NodeId, NodeKind, NodeRecord, Nodes, Part, Parts, Role,
    State, Variable, served_among,
};

use crate::text::{CallArg, CallId, Clause, Function, Pat, PatPlace, PatVar, Pool, Unserved};
use crate::tree::{self, Alive};
use crate::why::{
    CallAt, Column, Descent, EntryKind, FailedOf, Fault, HeadKind, Invariant, Made, Passed,
    PassedWhy, Why, WhyEntry,
};
use crate::{faces, lower, split, unify};

pub(crate) mod descent;
#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod from_text;
mod reach;
mod serve;
#[cfg(test)]
mod tests;
mod together;

pub use serve::serve;

/// The names in what `clause` writes at column j; none if it writes no constructor or tuple there (11.2a).
pub fn names_beneath<T: Types>(
    f: &Function<T>,
    clause: &Clause<T>,
    j: usize,
) -> Option<Vec<PatVar>> {
    let Some(descent::Written::Pat(p @ (Pat::Con { .. } | Pat::Tuple { .. }))) =
        descent::column(f, clause, j)
    else {
        return None;
    };
    let (mut todo, mut names) = (vec![p], Vec::new());
    while let Some(p) = todo.pop() {
        match p {
            Pat::Variable { name, .. } => names.push(*name),
            Pat::Con {
                explicit, named, ..
            } => todo.extend(explicit.iter().chain(named.iter().map(|n| &n.pat))),
            Pat::Tuple { parts, .. } => todo.extend(parts),
            Pat::Blank { .. } | Pat::Dimension { .. } | Pat::WithHypothesis { .. } => {}
        }
    }
    Some(names)
}

/// Whether `a` is what `clause` writes at column j, written again; a blank inside `a` fits whatever the clause writes there (11.2).
pub fn is_written_again<T: Types>(
    f: &Function<T>,
    clause: &Clause<T>,
    j: usize,
    a: &CallArg<T>,
) -> bool {
    descent::column(f, clause, j).is_some_and(|p| descent::same(a, &p))
}

/// The part of what `clause` writes at column j to which `steps` lead, each a constructor and a position among its explicit arguments; none if the clause does not write them (11.2a).
pub fn part_written<'c, T: Types>(
    f: &Function<T>,
    clause: &'c Clause<T>,
    j: usize,
    steps: &[(T::Con, usize)],
) -> Option<&'c Pat<T>> {
    let descent::Written::Pat(whole) = descent::column(f, clause, j)? else {
        return None;
    };
    steps.iter().try_fold(whole, |p, (c, k)| match p {
        Pat::Con { cons, explicit, .. } if cons.contains(c) => explicit.get(*k),
        _ => None,
    })
}

pub use together::together;

use descent::{InClause, Reads};

/// What 11.3 says at a tree node N.
pub enum Placed<T: Types> {
    /// No recursion node stands at N.
    Nothing,
    /// N's own split is an `ind` node (11.6). What it serves leaves S.
    Ind(NodeAt<T>),
    /// A `rec` node on this variable is to stand above N, on account of this text, and a cube bars it (14.4 (a)): the variable is to be moved, and
    /// the search made again.
    InsideACube(T::Var, T::At),
    /// A `rec` node stands above N (11.7); the search is then made again at N. What it serves leaves
    /// S.
    Rec {
        /// y.
        y: T::Var,
        /// What 11.3 to 11.5 found for it.
        at: NodeAt<T>,
    },
}

/// A call's id and span, as a refusal tells them.
fn call_at<T: Types>(c: InClause<'_, T>) -> CallAt<T> {
    CallAt::of(c.call)
}

/// Whether `place` is `above`, or lies beneath it.
pub(crate) fn at_or_beneath<T: Types>(place: &PatPlace<T>, above: &PatPlace<T>) -> bool {
    place.column == above.column && place.path.starts_with(&above.path)
}

/// [`Alive::reads_at`], of the call's clause.
fn read_at<'a, T: Types>(
    alive: &'a [Alive<T>],
    c: &InClause<'_, T>,
    place: &'a PatPlace<T>,
) -> &'a PatPlace<T> {
    let clause = alive.iter().find(|a| a.clause == c.clause.id);
    clause.map_or(place, |a| a.reads_at(place))
}

pub(crate) fn same_place<T: Types>(a: &PatPlace<T>, b: &PatPlace<T>) -> bool {
    a.path.len() == b.path.len() && at_or_beneath(a, b)
}

/// Beneath N₀, a split at a type that is declared with a path constructor, an entry is **later** if it
/// stands after the place where N₀'s variable stood: the reach's copies, Δ₂, and what splits and openings
/// have made of them. Any other is **earlier**: what stood before, and a case's own fields (11.3, "Beneath a
/// split at a higher inductive type"). Later entries answer to each other across N₀'s cases by their
/// places. `node` is N₀'s record.
fn later<T: Types>(node: &NodeRecord<T>, place: &PatPlace<T>) -> bool {
    node.telescope.iter().any(|row| {
        matches!(row.part, Part::Reach | Part::After)
            && row
                .place
                .as_ref()
                .is_some_and(|above| at_or_beneath(place, above))
    })
}

/// The constructor that the path has taken at a place that it has split: the label has it there.
fn taken_at<T: Types>(label: &Label<T>, place: &PatPlace<T>) -> Option<T::Con> {
    let slot = label.slot_at(place.column, &place.path)?;
    match &label.row(slot).parts {
        Parts::Con(c, _) => Some(*c),
        Parts::Whole | Parts::Tuple(..) => None,
    }
}

/// S for a candidate, with what the pool's rule wants known of it.
struct Searched<'a, T: Types> {
    /// S: the node's own; for a later candidate, S⁺(N) together with the node's own.
    calls: Vec<CallId>,
    /// The records of all the splits with a pool that the candidate is later than, N₀'s, the outermost's, first. Empty: it
    /// is later than no such split.
    later_than: Vec<&'a NodeRecord<T>>,
}

impl<T: Types> Searched<'_, T> {
    /// S for a candidate that is later than no N₀: the node's own.
    fn own(unserved: &Unserved) -> Self {
        Searched {
            calls: unserved.own.clone(),
            later_than: Vec::new(),
        }
    }
}

/// The place of the variable that a node has in hand, if it stands at one.
fn place_in_hand<T: Types>(node: &NodeRecord<T>) -> Option<&PatPlace<T>> {
    let in_hand = node.telescope.iter().find(|row| row.part == Part::InHand);
    in_hand.and_then(|row| row.place.as_ref())
}

/// S, for a candidate that stands at `place` (11.3, "Beneath a split at a higher inductive type"). A candidate
/// that is later than no N₀ above has the node's own. One that is later has S⁺(N), made from the
/// [`crate::text::Pool`] of the outermost such N₀, together with the node's own.
fn s_at<'a, S: Sem>(
    s: &mut S,
    f: &Function<S::T>,
    st: &'a State<S::T>,
    unserved: &Unserved,
    place: &PatPlace<S::T>,
) -> Made<S, Searched<'a, S::T>> {
    let is_later = |node: u32| later(st.node(NodeId(node)), place);
    let Some(pool) = unserved.pools.iter().find(|pool| is_later(pool.node)) else {
        return Ok(Searched::own(unserved));
    };
    // "Later" is told against every split with a pool that the candidate is later than, N₀ first.
    let later_than: Vec<&NodeRecord<S::T>> = (unserved.pools.iter())
        .filter(|pool| is_later(pool.node))
        .map(|pool| st.node(NodeId(pool.node)))
        .collect();
    let by = Asked::new(Rule::Search, Premise::Declared);
    // S⁺ is the pool, which is S at N₀ less what N₀ itself serves, less each call that descends at a place
    // beneath such a split's column in its own clause: that one stays in its own case's S.
    let mut calls = Vec::new();
    for c in descent::calls(f, &pool.calls) {
        let mut for_its_own_case = false;
        for x in later_than.iter().filter_map(|n| place_in_hand(n)) {
            let descends = descent::descends_beneath(s, f, c, x);
            for_its_own_case |= st.asked(descends, s, by, &[], c.call.at)?;
        }
        if !for_its_own_case {
            calls.push(c.call.id);
        }
    }
    for (number, node) in st.nodes.iter().enumerate().skip(pool.node as usize + 1) {
        let Some(split_at) = place_in_hand(node) else {
            continue;
        };
        // An earlier node takes nothing out and restricts nothing.
        if !later_than.iter().all(|n| later(n, split_at)) {
            continue;
        }
        // What a later node above N serves leaves S⁺(N).
        if let NodeKind::Ind(recursion) | NodeKind::Rec(recursion) = &node.kind {
            calls.retain(|c| served_among(&recursion.serves, *c).is_none());
        }
        // A `rec` node and an opening restrict nothing. A split with a pool of its own restricts unless the
        // candidate is later than that split too.
        let another_pool = |pool: &Pool| pool.node as usize == number && is_later(pool.node);
        if matches!(node.kind, NodeKind::Rec(_) | NodeKind::Opening(_))
            || unserved.pools.iter().any(another_pool)
        {
            continue;
        }
        // Kept are the calls whose clause writes, at the place that was split, the constructor of the case taken.
        let Some(taken) = taken_at(&st.label, split_at) else {
            continue;
        };
        let mut kept = Vec::new();
        for c in descent::calls(f, &calls) {
            let written = descent::pattern_at(s, f, c.clause, split_at, c.call.at);
            if let Some(descent::Written::Pat(pattern)) =
                st.asked(written, s, by, &[], c.call.at)?
                && descent::writes(pattern, taken)
            {
                kept.push(c.call.id);
            }
        }
        calls = kept;
    }
    // S⁺(N), together with the node's own.
    let already: HashSet<CallId> = calls.iter().copied().collect();
    calls.extend(unserved.own.iter().filter(|c| !already.contains(c)));
    Ok(Searched { calls, later_than })
}

/// The head form of a variable's type at a data type, with the declaration.
struct AtData<T: Types> {
    declared: Rc<Declared<T>>,
    sort: T::Sort,
    levels: Vec<T::Lv>,
    ps: Vec<Typed<T::V>>,
    indices: Vec<Typed<T::V>>,
}

/// The head form of a candidate's type at a data type (11.3, 3; 11.9.2, 1). None: it is another former's, and the
/// candidate is passed over. A type with no head form refuses where it is asked (2.2).
fn at_data<S: Sem>(
    s: &mut S,
    st: &State<S::T>,
    candidate: &Variable<S::T>,
    at: At<S>,
) -> Made<S, Option<AtData<S::T>>> {
    let y = candidate.bound.typed();
    let by = Asked::new(Rule::Search, Premise::TypeHead);
    let (head, _) = st.formed(s, y.ty, by, at, |s| {
        let why = Why::NotData {
            x: Some(st.tell(&Entry::Variable(candidate.clone()))),
            scrutinee: y,
            pattern: at,
            head: HeadKind::Stuck,
        };
        st.refused(s, why, at)
    })?;
    let Formed::Data {
        sort,
        levels,
        ps,
        indices,
    } = head
    else {
        return Ok(None);
    };
    let declared = s.declared(sort, at);
    let by = Asked::new(Rule::Search, Premise::Declared);
    let declared = st.asked(declared, s, by, &[y], at)?;
    Ok(Some(AtData {
        declared,
        sort,
        levels,
        ps,
        indices,
    }))
}

/// The search at a tree node N (11.3, 11.4, 11.5): the first recursion candidate that is not passed
/// over, with what its node generalizes. `column` is N's split variable, if N is a split; `alive`
/// are the clauses alive at N; `unserved` is S. It asks all of 11.5's premises and refuses there. It
/// changes no state: [`crate::tree::node`] acts on the answer.
pub fn place<S: Sem>(
    s: &mut S,
    f: &Function<S::T>,
    st: &State<S::T>,
    column: Option<Var<S>>,
    alive: &[Alive<S::T>],
    unserved: &Unserved,
) -> Made<S, Placed<S::T>> {
    let search = Search {
        f,
        st,
        column: column.and_then(|x| st.position(x)),
        alive,
        unserved,
    };
    // 11.3, 2: N's split variable, then Δ's order.
    let others = (0..st.delta.len()).filter(|&i| Some(i) != search.column);
    for i in search.column.into_iter().chain(others) {
        if let Some(placed) = search.at_the_candidate(s, i, false)? {
            return Ok(placed);
        }
    }
    if let Some(i) = search.column
        && let Some(placed) = search.at_the_candidate(s, i, true)?
    {
        return Ok(placed);
    }
    search.at_a_face_that_names_a_field(s)
}

/// The rule and premise under which the text and the declarations are read.
const TEXT: Asked = Asked {
    rule: Rule::Search,
    premise: Premise::Declared,
};

/// What [`place`] has in hand at N.
struct Search<'a, T: Types> {
    f: &'a Function<T>,
    st: &'a State<T>,
    /// The position of N's split variable.
    column: Option<usize>,
    alive: &'a [Alive<T>],
    unserved: &'a Unserved,
}

/// The calls of S as a candidate sorts them (11.3, 1): those that descend, each with its steps and with how many
/// arguments an infinitary part has; and those that repeat.
type Sorted<'f, T> = (
    Vec<(InClause<'f, T>, Vec<Down<T>>, usize)>,
    Vec<InClause<'f, T>>,
);

impl<'a, T: Types> Search<'a, T> {
    fn is_alive(&self, c: &InClause<'_, T>) -> bool {
        self.alive.iter().any(|a| a.clause == c.clause.id)
    }

    /// The pattern that a clause writes at a place, if it writes one there.
    fn pattern<S: Sem<T = T>>(
        &self,
        s: &mut S,
        clause: &'a Clause<T>,
        place: &PatPlace<T>,
        at: T::At,
    ) -> Result<Option<&'a Pat<T>>, FailedOf<S>> {
        let pattern = descent::pattern_at(s, self.f, clause, place, at);
        Ok(match self.st.asked(pattern, s, TEXT, &[], at)? {
            Some(descent::Written::Pat(p)) => Some(p),
            Some(descent::Written::Unwritten) | None => None,
        })
    }

    /// 11.3, 1 to 4, 11.4 and 11.5 for the entry at position `i`. None: it is no candidate, or is passed over.
    /// `keeping`: the second try, in which a call may keep the place.
    fn at_the_candidate<S: Sem<T = T>>(
        &self,
        s: &mut S,
        i: usize,
        keeping: bool,
    ) -> Made<S, Option<Placed<T>>> {
        let (f, st) = (self.f, self.st);
        // A dimension's pattern holds no constructor, so no call descends at one.
        let Some((y, place)) = st.delta[i]
            .as_variable()
            .and_then(|y| Some((y, y.place.as_ref()?)))
        else {
            return Ok(None);
        };
        let searched = s_at(s, f, st, self.unserved, place)?;
        if !searched.later_than.is_empty()
            && !self.a_later_candidate_may_be_taken(s, &searched.later_than, place)?
        {
            return Ok(None);
        }
        let calls = descent::calls(f, &searched.calls);
        let Some((read, span)) = self.by_the_text(s, &calls, place, keeping)? else {
            return Ok(None);
        };
        if keeping && !s.a_call_may_keep() {
            return Ok(None);
        }
        // 11.3, 3, its first half. It is asked before 11.3, 1 is through, for X.
        let Some(data) = at_data(s, st, y, span)? else {
            return Ok(None);
        };
        let Some((served, left)) = self.sorted_at(s, read, place, &data, keeping)? else {
            return Ok(None);
        };
        // 11.3, 3, its second half.
        let splits = Some(i) == self.column;
        if !splits && data.declared.below != Open::Open {
            return Ok(None);
        }
        // 11.4.
        let deep = served.iter().find(|(_, steps, _)| steps.len() > 1);
        let form = match (deep, data.declared.below) {
            (None, _) if splits => reach::Form::Ind,
            (_, Open::Open) => reach::Form::Rec,
            (Some((c, steps, _)), Open::ClosedByShape(closed_by)) => {
                let pattern = self.pattern(s, c.clause, place, c.call.at)?;
                let why = Why::NoBelow {
                    call: call_at(*c),
                    pattern: pattern.map_or(c.call.at, Pat::at),
                    depth: steps.len() as u32,
                    family: data.sort,
                    closed_by,
                };
                return Err(st.refused(s, why, c.call.at).into());
            }
            // Not the split variable, and no `Below`: it was passed over above.
            (None, Open::ClosedByShape(_)) => return Ok(None),
        };
        // (N's own variable has been moved already, if it can be)
        if !splits && faces::first_that_bars(&st.delta[..i]).is_some() {
            return Ok(Some(Placed::InsideACube(y.bound.var, span)));
        }
        // 11.3, 4, and 11.5.
        let node = reach::Node {
            y: i,
            form,
            declared: &data.declared,
            ps: &data.ps,
            indices: &data.indices,
            served,
            left,
            beneath: searched.later_than,
            whole: None,
            at: span,
        };
        let at = reach::find(s, f, st, self.alive, node)?;
        Ok(Some(match form {
            reach::Form::Ind => Placed::Ind(at),
            reach::Form::Rec => Placed::Rec { y: y.bound.var, at },
        }))
    }

    /// A later candidate is taken only at a tree node whose own variable is later, and only where a clause alive at N
    /// writes a constructor at the candidate's place (11.3, "Beneath a split at a higher inductive type").
    fn a_later_candidate_may_be_taken<S: Sem<T = T>>(
        &self,
        s: &mut S,
        later_than: &[&NodeRecord<T>],
        place: &PatPlace<T>,
    ) -> Result<bool, FailedOf<S>> {
        let own = (self.column).and_then(|x| self.st.delta[x].as_variable()?.place.as_ref());
        if !own.is_some_and(|own| later_than.iter().all(|n| later(n, own))) {
            return Ok(false);
        }
        let is_alive = |c: &&Clause<T>| self.alive.iter().any(|a| a.clause == c.id);
        for clause in self.f.clauses.iter().filter(is_alive) {
            let pattern = self.pattern(s, clause, place, clause.at)?;
            if pattern.is_some_and(descent::is_a_constructors) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// 11.3, 1, as far as the text and the declarations say it, before any type is asked: what each call of S writes
    /// at the place, and the span of the first that writes there what is not the pattern again. None: the entry is no
    /// candidate.
    fn by_the_text<'f, S: Sem<T = T>>(
        &self,
        s: &mut S,
        calls: &[InClause<'f, T>],
        place: &PatPlace<T>,
        keeping: bool,
    ) -> Result<Option<(Vec<(InClause<'f, T>, Reads<'f, T>)>, T::At)>, FailedOf<S>> {
        let mut read = Vec::new();
        for c in calls {
            let reads = descent::reads(s, self.f, *c, read_at(self.alive, c, place));
            read.push((*c, self.st.asked(reads, s, TEXT, &[], c.call.at)?));
        }
        let mut others = read
            .iter()
            .filter(|(_, reads)| matches!(reads, Reads::Other { .. }));
        let Some(span) = others.next().map(|(c, _)| c.call.at) else {
            return Ok(None);
        };
        // "A proper part at X" (11.2) wants X, but a text that is a proper part of the pattern at the data type of NO
        // candidate of the pattern's is one at no X. So where no call descends at any X, or a call alive here does
        // neither at every X, the entry is no candidate, and its type is not asked. (Of a pooled call that is not alive
        // here, "neither" is not final until X is known: [`Search::sorted_at`].)
        let (mut descends_at_some, mut neither_at_every) = (false, false);
        for (c, reads) in &read {
            match reads {
                Reads::Repeats => {}
                Reads::Neither => neither_at_every |= self.is_alive(c),
                Reads::Other { r, p } => {
                    let part = descent::a_part_by_some_candidate(s, r, p, c.call.at);
                    match self.st.asked(part, s, TEXT, &[], c.call.at)? {
                        true => descends_at_some = true,
                        false => {
                            let keeps = match keeping {
                                true => descent::keeps_by_some_candidate(s, r, p, c.call.at),
                                false => Ok(false),
                            };
                            let keeps = self.st.asked(keeps, s, TEXT, &[], c.call.at)?;
                            neither_at_every |= !keeps && self.is_alive(c);
                        }
                    }
                }
            }
        }
        Ok((descends_at_some && !neither_at_every).then_some((read, span)))
    }

    /// 11.3, 1, the rest, at X: every call of S descends or repeats at the place, and one descends. None: some call does
    /// neither, or none descends.
    fn sorted_at<'f, S: Sem<T = T>>(
        &self,
        s: &mut S,
        read: Vec<(InClause<'f, T>, Reads<'f, T>)>,
        place: &PatPlace<T>,
        data: &AtData<T>,
        keeping: bool,
    ) -> Result<Option<Sorted<'f, T>>, FailedOf<S>>
    where
        'a: 'f,
    {
        let (mut served, mut left) = (Vec::new(), Vec::new());
        for (c, reads) in read {
            // A pooled call whose clause writes at y's place a constructor of another data type is not read at
            // y: a later entry's type can hang on N₀'s variable, and be another type in that call's case. That
            // type is not in hand, so the name's candidates in the text decide.
            let mut may_be_anothers = false;
            if !self.is_alive(&c)
                && let Some(p) = self.pattern(s, c.clause, place, c.call.at)?
            {
                let is_xs = |con| data.declared.cons.iter().any(|decl| decl.con == con);
                let candidates = descent::candidates(p);
                // None of X's: the constructor is another type's, and the call is not read at y.
                if !candidates.is_empty() && !candidates.iter().any(|con| is_xs(*con)) {
                    continue;
                }
                // Only X's: the call is read as X's.
                // Both: it is read as X's where by X's declaration it descends or repeats, and is not
                // read where by X's it does neither.
                may_be_anothers = candidates.iter().any(|con| !is_xs(*con));
            }
            let part = match reads {
                Reads::Repeats => {
                    left.push(c);
                    continue;
                }
                Reads::Neither => None,
                Reads::Other { r, p } => {
                    let part = descent::proper_part(s, &data.declared, r, p, c.call.at);
                    let part = self.st.asked(part, s, TEXT, &[], c.call.at)?;
                    if part.is_none() && keeping && descent::keeps(&data.declared, r, p) {
                        left.push(c);
                        continue;
                    }
                    part
                }
            };
            match part {
                Some((steps, applied)) => served.push((c, steps, applied)),
                None if may_be_anothers => {}
                None => return Ok(None),
            }
        }
        // "And one descends": at X, and among the calls that are read at y.
        Ok((!served.is_empty()).then_some((served, left)))
    }

    /// 11.4, the last bullet: a split on a type one of whose declared faces names a recursive field is `ind`, calls or
    /// no calls. Another former's type is the split's own to refuse (5.1); a type with no head form is refused here,
    /// where it is asked (2.2).
    fn at_a_face_that_names_a_field<S: Sem<T = T>>(&self, s: &mut S) -> Made<S, Placed<T>> {
        let (f, st) = (self.f, self.st);
        let Some((i, x)) = (self.column).and_then(|i| Some((i, st.delta[i].as_variable()?))) else {
            return Ok(Placed::Nothing);
        };
        // (with one clause alive, this can be its absurd split, whose type nothing has asked yet)
        let at = match self.alive {
            [one] => tree::clause(f, one.clause).at,
            _ => f.at,
        };
        let Some(data) = at_data(s, st, x, at)? else {
            return Ok(Placed::Nothing);
        };
        let mut faces = data.declared.cons.iter().flat_map(|c| &c.faces);
        if !faces.any(|face| matches!(face, FaceKind::Hypothesis)) {
            return Ok(Placed::Nothing);
        }
        // A variable at no place stands after no split's place that a record could tell: S is the node's own.
        let searched = match &x.place {
            Some(place) => s_at(s, f, st, self.unserved, place)?,
            None => Searched::own(self.unserved),
        };
        let node = reach::Node {
            y: i,
            form: reach::Form::Ind,
            declared: &data.declared,
            ps: &data.ps,
            indices: &data.indices,
            served: Vec::new(),
            left: descent::calls(f, &searched.calls),
            beneath: searched.later_than,
            whole: None,
            at: f.at,
        };
        Ok(Placed::Ind(reach::find(s, f, st, self.alive, node)?))
    }
}

/// `rec y` (11.7): makes the node's state and record, has its equations taken at once, builds what
/// stands beneath by [`crate::tree::node`], and emits. `at` is what [`place`] found for the node;
/// `unserved` is S less what the node serves.
pub fn node<S: Sem>(
    s: &mut S,
    f: &Function<S::T>,
    mut st: State<S::T>,
    y: Var<S>,
    at: NodeAt<S::T>,
    alive: Vec<Alive<S::T>>,
    unserved: Unserved,
) -> Made<S, Tm<S>> {
    // The text on whose account the node stands: the first call that it serves.
    let served: Vec<CallId> = at.serves.iter().map(|served| served.call).collect();
    let span = descent::calls(f, &served)
        .first()
        .map_or(f.at, |c| c.call.at);
    let at_the_root = st.root_bound_from.take();
    let split = premises(s, &mut st, y, span, at)?;
    let head = lower::motive(s, &split);
    let head = st.asked(head, s, EMISSION, &[], span)?;
    // At the root the step is admitted once, over the entries that the node does not bind again, if each is a variable (9.8a).
    let outside = at_the_root.and_then(|_| split::not_bound_again(&split, &st.delta));
    let once = outside.is_some();
    // What the step binds, and all that stands beneath it, in one scope: a binder ends with the scope in which
    // it was made.
    s.scope(|s| {
        let front = front(s, &st, &split, &head, span)?;
        let label = st.label.copied(s);
        let Beneath { begun, rest, named } =
            beneath(s, f, st, &split, &front, (span, once), alive, unserved)?;
        let rec = Rec::new(RecParts {
            at: split,
            index_variables: front.index_variables,
            scrutinee: front.scrutinee,
            below: front.below,
            copies: begun.copies,
            equations: begun.equations,
            after: begun.after,
        });
        let step = lower::step_of(s, &rec, rest);
        let step = lower::named_above(s, named.into_iter().collect(), step);
        let step = match &outside {
            Some(outside) => {
                let r = rec.parts();
                let binders = (&r.index_variables[..], r.scrutinee, r.below);
                step_admitted_once(s, &label, binders, &head, step, outside, span)?
            }
            None => step,
        };
        let term = lower::rec(s, &rec, &head, step, span);
        Ok(label.asked(term, s, EMISSION, &[], span)?)
    })
}

const EMISSION: Asked = Asked {
    rule: Rule::Lowering,
    premise: Premise::Emission,
};

/// "With the same P" (11.7): a `rec` node's premises on T and on G are a split's, and so are its record and its
/// motive. 11.5's premises have been asked, and `at` holds their yeses.
fn premises<S: Sem>(
    s: &mut S,
    st: &mut State<S::T>,
    y: Var<S>,
    span: At<S>,
    at: NodeAt<S::T>,
) -> Made<S, Split<S::T>> {
    let (split, _) = split::premises(s, st, y, span, Some(at), Rule::Rec)?;
    let record = st.node_mut(split.parts().node);
    if let NodeKind::Ind(recursion) = &record.kind {
        record.kind = NodeKind::Rec(recursion.clone());
    }
    Ok(split)
}

/// `step`, admitted once at `Π ȳ y' H. P ȳ y'` over `outside`, and named there. To compare two memos conversion compares the steps in each method of `below`: as calls of one definition
/// they are compared by their arguments, and not run.
fn step_admitted_once<S: Sem>(
    s: &mut S,
    label: &Label<S::T>,
    (indices, scrutinee, below): (&[Bound<S::T>], Bound<S::T>, Bound<S::T>),
    head: &ElimHead<S::T>,
    step: Tm<S>,
    outside: &[SegEntry<S::T>],
    span: At<S>,
) -> Made<S, Tm<S>> {
    let mut binders: Vec<Bound<S::T>> = indices.iter().copied().chain([scrutinee]).collect();
    let result = split::motive_at(s, &head.motive, &binders);
    let result = label.asked(result, s, EMISSION, &[], span)?;
    binders.push(below);
    let ty = label.asked(lower::pi_all(s, &binders, result), s, EMISSION, &[], span)?;
    let named = split::admitted_once(s, label, outside, step, ty, span)?;
    Ok(split::at_its_binders(s, named, outside))
}

/// ȳ , y' , H: what 11.7's step binds, in that order. H stands straight after y': the step's type forces it.
struct Front<T: Types> {
    index_variables: Vec<Bound<T>>,
    scrutinee: Bound<T>,
    below: Bound<T>,
    /// The sort of H's type.
    below_sort: SortOf<T::Lv>,
}

/// The step's binders, made in the scope in which this is called. `head` has the motive at which H's type is
/// stated: the node's own; in a block of functions declared together, the tuple's (11.9.6).
fn front<S: Sem>(
    s: &mut S,
    st: &State<S::T>,
    split: &Split<S::T>,
    head: &ElimHead<S::T>,
    span: At<S>,
) -> Made<S, Front<S::T>> {
    let made = lower::indices_and_scrutinee(s, split);
    let (index_variables, scrutinee) =
        st.asked(made, s, Asked::new(Rule::Rec, Premise::Carrying), &[], span)?;
    let values: Vec<V<S>> = index_variables.iter().map(|y| y.value).collect();
    let ty = lower::below_type(s, head, &values, scrutinee.value, span);
    let ty = st.asked(ty, s, EMISSION, &[], span)?;
    let sort = s.sort(ty);
    let below_sort = st.asked(
        sort,
        s,
        Asked::new(Rule::Rec, Premise::EntrySort),
        &[],
        span,
    )?;
    Ok(Front {
        index_variables,
        scrutinee,
        below: Bound::fresh(s, ty, Hint::Below),
        below_sort,
    })
}

/// What stands beneath 11.7's step.
struct Beneath<T: Types> {
    /// Σ° , q̄ , Δ₂[ρ, ŷ]: what the step's body binds.
    begun: split::Begun<T>,
    /// The term beneath those binders: the node's steps round the subtree's.
    rest: T::Tm,
    /// The eliminator of y', if `rest` names it by a variable: it is to be bound above the step's λs.
    named: Option<Named<T>>,
}

/// 11.7's state, from the state at the node and the step's binders; its equations, taken at once; and what
/// stands beneath, by [`crate::tree::node`].
fn beneath<S: Sem>(
    s: &mut S,
    f: &Function<S::T>,
    mut st: State<S::T>,
    split: &Split<S::T>,
    front: &Front<S::T>,
    (span, the_step_is_admitted_once): (At<S>, bool),
    alive: Vec<Alive<S::T>>,
    unserved: Unserved,
) -> Made<S, Beneath<S::T>> {
    let carrying = Asked::new(Rule::Rec, Premise::Carrying);
    let p = split.parts();
    let node = p.node;
    let place = st.variable(p.x.var).and_then(|y| y.place.clone());

    let (mut entries, mut rows) = (Vec::new(), Vec::new());
    for (k, bound) in front.index_variables.iter().enumerate() {
        let entry = Entry::Variable(Variable {
            bound: *bound,
            sort: SortOf::Kan(p.index_levels[k]),
            role: Role::Index { node, position: k },
            place: None,
        });
        rows.extend(split::present(&st.label, &entry, Part::Index(k)));
        entries.push(entry);
    }
    // y' stands at y's place. It has no row of its own: y's row has it for its present value.
    entries.push(Entry::Variable(Variable {
        bound: front.scrutinee,
        sort: SortOf::Kan(p.data.level),
        role: Role::Argument,
        place,
    }));
    let entry = Entry::Variable(Variable {
        bound: front.below,
        sort: front.below_sort,
        role: Role::Below { node },
        place: None,
    });
    rows.extend(split::present(&st.label, &entry, Part::Below));
    entries.push(entry);
    st.node_mut(node).telescope.extend(rows);

    // Σ° , q̄ : ȳ ≃ ē[ρ] , Δ₂[ρ, ŷ]. An equation that a recursion node puts has no place (3.6).
    let targets: Vec<Typed<V<S>>> = front.index_variables.iter().map(Bound::typed).collect();
    let begun = split::begin(
        s,
        &mut st,
        split,
        entries,
        &targets,
        front.scrutinee.value,
        Some(front.scrutinee.var),
        false,
        carrying,
    );
    let begun = st.asked(begun, s, carrying, &[], span)?;
    unify::check_the_state(s, &st, Rule::Rec, span)?;

    // "The node's equations are taken at the node, at once, by section 7." No case is in hand.
    let at_the_node = st.copied(s);
    let Outcome::Yes { mut state, steps } = unify::equations(s, st)? else {
        // One side of each is a fresh variable, which no other side names: neither a conflict nor a
        // cycle can be.
        let fault = Fault::StateBroken {
            invariant: Invariant::Telescope,
            state: at_the_node.told(),
        };
        return Err(at_the_node.refused(s, Why::Internal(fault), span).into());
    };
    let (goal, trail) = (state.goal, state.label.trail.clone());
    // 9.8a: at a type with no index a split of y' binds again all that the step binds, so its eliminator can stand above the step. (Not under a cube with a face, as at the root.)
    let named = Rc::new(RefCell::new(None));
    if !faces::any_has_a_face(&state.delta) {
        state.step_names = match front.index_variables.is_empty() {
            true => Some(InAStep::Above(front.scrutinee.var, named.clone())),
            false => the_step_is_admitted_once.then_some(InAStep::AdmittedOnce),
        };
    }
    let rest = tree::node(s, f, *state, alive, unserved)?;
    // The steps round it, with 14.5's check of every copy of a cube that a step has made.
    let rest = faces::steps(
        s,
        &at_the_node.label,
        Some((&at_the_node, &trail)),
        &steps,
        Some((rest, goal)),
        span,
    )?;
    // 14.5, "by a recursion node": a cube of Δ₂ that the node has bound again is a copy, and what stands
    // beneath it must have at each face the value that is demanded there.
    let rest = faces::check_each(s, &at_the_node, &begun.after, rest, span)?;
    let named = named.take();
    Ok(Beneath { begun, rest, named })
}

/// A call that was in S where the path split `place`, and does neither there: so no node stood there (11.3, 1). For a refusal's words.
fn barred_by<S: Sem>(
    s: &mut S,
    f: &Function<S::T>,
    st: &State<S::T>,
    place: &PatPlace<S::T>,
) -> Ask<Option<CallAt<S::T>>> {
    let mut in_hand = st.nodes.iter().map(|node| place_in_hand(node));
    let Some(above) = in_hand.position(|p| p.is_some_and(|p| same_place(p, place))) else {
        return Ok(None);
    };
    'calls: for c in descent::all_calls(f).filter(|c| c.call.of == f.id) {
        for node in st.nodes.iter().take(above) {
            if let NodeKind::Ind(recursion) | NodeKind::Rec(recursion) = &node.kind
                && served_among(&recursion.serves, c.call.id).is_some()
            {
                continue 'calls;
            }
            if let (NodeKind::Split | NodeKind::Ind(_), Some(split)) =
                (&node.kind, place_in_hand(node))
                && let Some(taken) = taken_at(&st.label, split)
                && let Some(descent::Written::Pat(p)) =
                    descent::pattern_at(s, f, c.clause, split, c.call.at)?
                && descent::is_a_constructors(p)
                && !descent::writes(p, taken)
            {
                continue 'calls;
            }
        }
        if descent::does(s, f, c, place)? == Descent::Neither {
            return Ok(Some(call_at(c)));
        }
    }
    Ok(None)
}

/// 11.3, 6: a call is still in S at a leaf. The refusal is of a call that descends at no place of its clause's patterns, which no
/// node can serve: the leaf's first, else the function's first. Where every call descends somewhere it is of the leaf's first call.
pub fn left_at_a_leaf<S: Sem>(
    s: &mut S,
    f: &Function<S::T>,
    st: &State<S::T>,
    unserved: &Unserved,
) -> FailedOf<S> {
    let calls = descent::calls(f, &unserved.own);
    let first = *calls
        .first()
        .expect("asked with a call of this function left in S");
    let text = Asked::new(Rule::Search, Premise::Declared);
    let in_another_clause = |c: &InClause<'_, S::T>| c.clause.id != first.clause.id;
    let others = descent::all_calls(f).filter(|c| c.call.of == f.id && in_another_clause(c));
    let (mut c, mut descends_at) = (first, None);
    for other in calls.into_iter().chain(others) {
        let descends = descent::descends_somewhere(s, f, other);
        match st.asked(descends, s, text, &[], other.call.at) {
            Ok(Some(place)) => descends_at = descends_at.or(Some(place)),
            Ok(None) => {
                (c, descends_at) = (other, None);
                break;
            }
            Err(stopped) => return stopped,
        }
    }
    let at = c.call.at;
    // Every place on the path: those of the nodes' telescopes, from the root down, then the leaf's.
    let mut places: Vec<PatPlace<S::T>> = Vec::new();
    let recorded = st
        .nodes
        .iter()
        .flat_map(|node| &node.telescope)
        .filter_map(|row| row.place.as_ref());
    let live = st.delta.iter().flat_map(|entry| match entry {
        Entry::Variable(v) => v.place.iter().collect::<Vec<_>>(),
        Entry::Cube(cube) => cube.places.iter().flatten().collect(),
    });
    for place in recorded.chain(live).chain(&descends_at) {
        if !places.iter().any(|seen| same_place(seen, place)) {
            places.push(place.clone());
        }
    }
    // The path is not that clause's: the columns at which it writes a constructor.
    if in_another_clause(&c) {
        let matched = |j: &usize| matches!(descent::column(f, c.clause, *j), Some(descent::Written::Pat(p)) if descent::is_a_constructors(p));
        let columns = (0..c.call.args.len()).filter(matched);
        places = columns.map(PatPlace::column).collect();
    }
    let mut columns = Vec::new();
    for place in places {
        let does = descent::does(s, f, c, &place);
        match st.asked(does, s, text, &[], at) {
            Ok(does) => columns.push(Column {
                place,
                does,
                barred_by: None,
            }),
            Err(stopped) => return stopped,
        }
    }
    // The refusal is certain. What follows is for its words, and is sought in the second run alone (18.2): at each place
    // at which the call descends, whether another call bars it, or what stood there was passed over.
    let mut passed = Vec::new();
    if s.seeking() {
        for column in columns.iter_mut().filter(|c| c.does == Descent::Descends) {
            let place = &column.place;
            let barred = barred_by(s, f, st, place);
            match st.asked(barred, s, text, &[], at) {
                Ok(None) => {}
                Ok(call) => {
                    column.barred_by = call;
                    continue;
                }
                Err(stopped) => return stopped,
            }
            let rows = st.nodes.iter().flat_map(|node| &node.telescope);
            let stood = rows
                .filter(|row| row.place.as_ref().is_some_and(|p| same_place(p, place)))
                .last();
            let Some(row) = stood else {
                continue;
            };
            let held = row.held.read(s, &st.label.trail);
            let carrying = Asked::new(Rule::Search, Premise::Carrying);
            let (value, ty) = match st.asked(held, s, carrying, &[], at) {
                Ok((value, Some(ty))) => (value, ty),
                Ok((_, None)) => continue,
                Err(stopped) => return stopped,
            };
            // (For the words of a refusal that is certain: nothing is split, opened or recursed on at this type.)
            let head = judge::type_head_or_none(s, ty);
            let about = [Typed { value, ty }];
            let by = Asked::new(Rule::Search, Premise::TypeHead);
            let why = match st.asked(head, s, by, &about, at) {
                Ok((TypeHead::Data { sort, .. }, _)) => {
                    let declared = s.declared(sort, at);
                    match st.asked(declared, s, text, &about, at) {
                        Ok(declared) => match declared.below {
                            Open::Open => continue,
                            Open::ClosedByShape(closed_by) => PassedWhy::NoBelow(closed_by),
                        },
                        Err(stopped) => return stopped,
                    }
                }
                Ok(_) => PassedWhy::NoHeadForm,
                Err(stopped) => return stopped,
            };
            let candidate = WhyEntry {
                var: row.was,
                slot: None,
                ty: Some(ty),
                kind: EntryKind::Variable,
            };
            passed.push(Passed { candidate, why });
        }
    }
    let why = Why::NotStructural {
        call: call_at(c),
        columns,
        passed,
        bound_by_a_local_elim: c.call.args.iter().any(descent::names_a_local),
    };
    st.refused(s, why, at)
}

/// What the term that a call is served by takes of the call's own arguments, for the elaborator: the places at which 11.8's
/// step 2 reads the call's value, for an entry that the serving node binds again. What the call has at any other place
/// is compared (11.8, 3) and then dropped. A datum about the derivation: it is read off the node's record, asks no
/// judgment, and decides nothing here. `None`: no node above the leaf serves the call.
pub fn takes<T: Types>(nodes: &Nodes<T>, call: CallId) -> Option<Vec<&PatPlace<T>>> {
    taken(nodes, call, true)
}

/// [`takes`], without the places at which the call has no choice: those of the entries that y's indices name, where 11.8, 5's
/// `refl`s hold what the call has to the part's own index ([`crate::state::Recursion::pinned`]), as a column that is compared is
/// held to the pattern. A datum about the derivation, as [`takes`] is.
pub fn takes_by_the_calls_choice<T: Types>(
    nodes: &Nodes<T>,
    call: CallId,
) -> Option<Vec<&PatPlace<T>>> {
    taken(nodes, call, false)
}

fn taken<T: Types>(
    nodes: &Nodes<T>,
    call: CallId,
    what_an_index_holds_too: bool,
) -> Option<Vec<&PatPlace<T>>> {
    nodes.list.iter().find_map(|node| {
        let (NodeKind::Ind(recursion) | NodeKind::Rec(recursion)) = &node.kind else {
            return None;
        };
        let served = served_among(&recursion.serves, call)?;
        // (in a block it is the callee's own telescope that step 2 goes by: 11.9.7)
        let telescope = match &recursion.block {
            Some(block) => &block.get(served.of)?.telescope,
            None => &node.telescope,
        };
        let bound_again = (telescope.iter())
            .filter(|present| matches!(present.part, Part::Reach | Part::After))
            .filter(|present| what_an_index_holds_too || !recursion.pinned.contains(&present.was));
        Some(
            bound_again
                .filter_map(|present| present.place.as_ref())
                .collect(),
        )
    })
}

/// Where a call descends, for the elaborator: the place at which the call writes the part (y's; in a block, the
/// callee's recursion variable's), the steps from the caller's y to the part, and how
/// many arguments t̄ the part `z t̄` of an infinitary field has, which [`serve()`] wants handed over.
/// `None`: no node above the leaf serves the call.
pub fn descends_at<T: Types>(
    nodes: &Nodes<T>,
    call: CallId,
) -> Option<(&PatPlace<T>, &[Down<T>], usize)> {
    nodes.list.iter().find_map(|node| {
        let (NodeKind::Ind(recursion) | NodeKind::Rec(recursion)) = &node.kind else {
            return None;
        };
        let served = served_among(&recursion.serves, call)?;
        let place =
            (recursion.block.as_ref()).map_or(&recursion.place, |block| &block[served.of].place);
        Some((place, served.steps.as_slice(), served.applied))
    })
}
