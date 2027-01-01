// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Left-hand sides, splits, first match, coverage (section 4); a tuple pattern's opening (8.1); a leaf (9.7).
//!
//! The tree's shape comes from the clauses' text. Two judgments are asked: the head form of the type
//! of the variable that the text has named (4.5, 5.1, 8.1), and the head form of a slot's value (4.7).
//!
//! **Who owns what.** A [`State`] goes by value down the recursion, and so does the list of clauses
//! alive; a node hands each of its cases its own. Every function that makes a part of the tree gives
//! back the part's emitted term, as [`Made`]: the variables that it bound are alive only while it
//! runs (19.4, `scope`), so there is no finished tree to emit from afterward.
//!
//! **The order at a node** (11.3): 4.7 is applied to every constraint at an indirect slot; 4.4, 4.5
//! and 4.8 say what the node is; [`crate::rec::place`] says which recursion node stands above it, or
//! that it is one; then the node is made. There is one pass, and no answer starts another (4.10).
//!
//! **The order of the clauses counts only where they overlap** (4.4, 4.5): there the first match wins. 4.7 and 4.5 go
//! slot by slot, in the order of columns, and treat at each slot all the clauses alive at once.
//!
//! The files under `tree/`: `grammar` (4.1), `indirect` (4.7), `column` (4.4, 4.5, 4.8's absurd clause),
//! `cases` (4.6, 18.7, 4.8's missing case, 4.9), `open` (8.1), `leaf` (9.7).

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use crate::deriv::NodeAt;
use crate::elim;
use crate::faces;
use crate::judge;
use crate::rec::{self, Placed};
use crate::sem::{Asked, Covers, LeafName, Premise, Rule, Sem, Tm, TypeHead, Types};
use crate::split;
use crate::state::{CubeOrigin, Entry, Label, Parts, Slot, State, served_among};
use crate::statement;
use crate::stop::{Asking, finish};
use crate::text::{
    CallId, Clause, ClauseId, Form, Function, Pat, PatPlace, PatVar, Plicity, Unserved,
};
use crate::why::{ClauseAt, Ended, FailedOf, Made, Why};

mod cases;
mod column;
mod grammar;
mod indirect;
mod leaf;
mod open;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod texts;

pub(crate) use cases::held_to_the_declaration;
pub use cases::{beneath, calls_beneath, sort, spread};
use column::Next;
pub use grammar::held_to_the_grammar;
pub(crate) use indirect::indirect;
pub(crate) use open::held_to_the_fields;

/// For each case that has come to its leaf, the places of its constructor and tuple patterns in the order in which the tree
/// took them ([`Alive::under_a_motive`]).
pub type Orders<T> = Rc<RefCell<Vec<(ClauseId, Vec<PatPlace<T>>)>>>;

/// A clause alive at a node, with its constraints (4.2).
pub struct Alive<T: Types> {
    /// Which clause.
    pub clause: ClauseId,
    /// The unsolved constraints `s /? p`: a slot against a constructor or tuple pattern, with the place of
    /// p in the clause's own text (11.1). The slot does not tell that place: 4.7's rows 5 and 6 send a
    /// constraint on to another variable's slot.
    pub open: Vec<(Slot, Pat<T>, PatPlace<T>)>,
    /// The solved ones that bind a name: each pattern variable with its slot (9.7 reads it there).
    pub names: Vec<(PatVar, Slot)>,
    /// The solved ones whose pattern is a blank: each blank's place with its slot. For [`crate::sem::Leaf::blanks`] alone.
    pub blanks: Vec<(T::At, Slot)>,
    /// The hypotheses that a case of a local `elim` names, `(r → h)`: each h with the slot of its
    /// field r (12.4). A function's clause has none (4.1).
    pub hypotheses: Vec<(PatVar, Slot)>,
    /// Every place of the clause's patterns that has been given a slot so far, a name's and a blank's
    /// too, with that slot (13.2): where the label has the place's present value. Section 13 reads it.
    pub places: Vec<(PatPlace<T>, Slot)>,
    /// The places of the clause's constructor and tuple patterns, in the order in which the tree has taken
    /// them: at a split (4.6), at an opening (8.1), at 4.7's rows 1 and 3. It is the one thing that the
    /// statement of a clause takes from the tree (13.3, 2).
    pub met: Vec<PatPlace<T>>,
    /// Where the clause is a case under a written motive (12.1), whose columns are its constructor's fields: the list, one
    /// for all the cases of that constructor, in which a case notes [`Alive::met`] when it comes to its leaf. What is
    /// stated of such a case is the constructor's method, once that is made (13.11).
    pub under_a_motive: Option<Orders<T>>,
    /// The slots above at whose split the clause had no pattern, and went to every case (4.6).
    pub copied: Vec<Slot>,
    /// [`crate::sem::Leaf::case_of`], with the slot of the matched value if the case does not write that constructor.
    pub case_of: Option<(T::Con, Option<Slot>)>,
    /// One for the clause on all paths. See [`every_clause_has_its_leaf`].
    tally: Rc<Tally>,
}
clone_struct!(Alive {
    clause,
    open,
    names,
    blanks,
    hypotheses,
    places,
    met,
    under_a_motive,
    copied,
    case_of,
    tally
});

/// What has become of a clause so far.
#[derive(Default)]
pub struct Tally {
    /// How many leaves or absurd splits it has come to.
    ends: Cell<u32>,
    /// Whether it has gone to every case of some split.
    was_copied: Cell<bool>,
}

impl<T: Types> Alive<T> {
    /// About how many bytes a copy of it holds ([`Sem::holds`]). The patterns and the places' paths are shared.
    pub(crate) fn weight(&self) -> usize {
        size_of::<Alive<T>>()
            + size_of::<(Slot, Pat<T>, PatPlace<T>)>() * self.open.len()
            + size_of::<(PatVar, Slot)>() * (self.names.len() + self.hypotheses.len())
            + size_of::<(T::At, Slot)>() * self.blanks.len()
            + size_of::<(PatPlace<T>, Slot)>() * self.places.len()
            + size_of::<PatPlace<T>>() * self.met.len()
            + size_of::<Slot>() * self.copied.len()
    }

    /// The clause with no constraint yet.
    pub fn new(clause: ClauseId) -> Alive<T> {
        Alive {
            clause,
            open: Vec::new(),
            names: Vec::new(),
            blanks: Vec::new(),
            hypotheses: Vec::new(),
            places: Vec::new(),
            met: Vec::new(),
            under_a_motive: None,
            copied: Vec::new(),
            case_of: None,
            tally: Rc::default(),
        }
    }

    /// Notes that the clause goes to every case of the split at `slot` (4.6).
    pub(crate) fn is_copied_at(&mut self, slot: Slot) {
        self.copied.push(slot);
        self.tally.was_copied.set(true);
    }

    /// Whether the clause may be alive on another path too. Then to be dropped here does not refuse it (4.9).
    pub(crate) fn is_a_copy(&self) -> bool {
        !self.copied.is_empty()
    }

    /// From now on it counts with `other`, the same clause in another tree.
    pub(crate) fn counts_with(&mut self, other: &Alive<T>) {
        self.tally = other.tally.clone();
    }

    /// The place at which a call of the clause is read for `place` (11.2): beneath a name at which the clause was copied, that name's.
    pub(crate) fn reads_at<'a>(&'a self, place: &'a PatPlace<T>) -> &'a PatPlace<T> {
        let above = (self.places.iter())
            .find(|(above, slot)| self.copied.contains(slot) && rec::at_or_beneath(place, above));
        above.map_or(place, |(above, _)| above)
    }

    /// [`crate::sem::LeafName::catches`], of the name at `slot`.
    pub(crate) fn catches(&self, label: &Label<T>, slot: Slot) -> Option<T::Con> {
        match label.row(slot).parts {
            _ if !self.copied.contains(&slot) => None,
            Parts::Con(c, _) => Some(c),
            _ => self.case_of.map(|(c, _)| c),
        }
    }

    /// [`crate::sem::Leaf::covers`].
    fn covers(&self, label: &Label<T>) -> Covers<T> {
        if !self.is_a_copy() {
            return Vec::new();
        }
        let placed: HashSet<Slot> = self.places.iter().map(|(_, slot)| *slot).collect();
        let solved: HashSet<Slot> = (self.names.iter().map(|(_, slot)| *slot))
            .chain(self.blanks.iter().map(|(_, slot)| *slot))
            .collect();
        let unwritten = (label.columns.iter().enumerate())
            .filter(|(_, slot)| !placed.contains(slot))
            .map(|(k, slot)| (PatPlace::column(k), *slot));
        let written = (self.places.iter().filter(|(_, slot)| solved.contains(slot))).cloned();
        // each slot beneath those, with the position of the one above it
        let mut met: Vec<(PatPlace<T>, Slot, Option<usize>)> = (written.chain(unwritten))
            .map(|(place, slot)| (place, slot, None))
            .collect();
        let (mut wanted, mut next) = (HashSet::new(), 0);
        while let Some((place, slot, _)) = met.get(next).cloned() {
            if self.copied.contains(&slot) {
                let mut up = Some(next);
                while let Some(k) = up.filter(|k| wanted.insert(*k)) {
                    up = met[k].2;
                }
            }
            let parts = label.row(slot).parts.steps();
            for (step, part) in parts.filter(|p| !placed.contains(&p.1)) {
                met.push((place.then(step), part, Some(next)));
            }
            next += 1;
        }
        let mut covers: Vec<_> = (met.into_iter().enumerate())
            .filter(|(k, _)| wanted.contains(k))
            .map(|(_, (place, slot, _))| match label.row(slot).parts {
                Parts::Con(c, _) => (place, Some(c), slot),
                _ => (place, None, slot),
            })
            .collect();
        if let Some((c, whole)) = self.case_of {
            for (place, ..) in &mut covers {
                *place = place.beneath(c);
            }
            covers.extend(whole.map(|slot| (PatPlace::column(0), Some(c), slot)));
        }
        covers
    }

    /// The clause has come to its leaf, or to the absurd split that it asks for, at the state `st`. What its left side owes is asked
    /// here, whatever its body is. Returns the names that are calls (12.4), and what the clause covers.
    fn ends<S: Sem<T = T>>(
        &self,
        s: &mut S,
        (f, st): (&Function<T>, &State<T>),
        unserved: &Unserved,
        rule: Rule,
    ) -> Made<S, (Vec<LeafName<T>>, Covers<T>)> {
        // 11.3, 6: a call still in S is refused. Only `unserved.own` is tested: the calls
        // of a pool (11.3) stand in other clauses too, and are refused at their own leaves.
        if !unserved.own.is_empty() {
            return Err(rec::left_at_a_leaf(s, f, st, unserved).into());
        }
        self.tally.ends.set(self.tally.ends.get() + 1);
        let calls = elim::names_that_are_calls(s, f, st, self)?;
        let covers = self.covers(&st.label);
        let takes = s.takes_the_case(self.clause, &covers);
        let at = clause(f, self.clause).at;
        st.asked(takes, s, Asked::new(rule, Premise::Body), &[], at)?;
        Ok((calls, covers))
    }

    /// A new constraint `slot /? pat` (4.2). One whose pattern is a variable or a blank is solved at
    /// once: the variable's slot is `slot`. A `(r → h)` is taken off first: its h, if it names one, goes
    /// to `hypotheses` with `slot`, and r is the pattern constrained (12.4). `place` is where the clause's
    /// text has the pattern.
    pub fn constrain(&mut self, slot: Slot, mut pat: Pat<T>, place: PatPlace<T>) {
        while let Pat::WithHypothesis {
            field, hypothesis, ..
        } = &pat
        {
            self.hypotheses.extend(hypothesis.map(|h| (h, slot)));
            pat = (**field).clone();
        }
        self.places.push((place.clone(), slot));
        match &pat {
            Pat::Variable { name, .. }
            | Pat::Dimension {
                name: Some(name), ..
            } => self.names.push((*name, slot)),
            Pat::Blank { at, .. } => self.blanks.push((*at, slot)),
            Pat::Dimension { name: None, .. } => {}
            Pat::Con { .. } | Pat::Tuple { .. } => self.open.push((slot, pat, place)),
            Pat::WithHypothesis { .. } => unreachable!("the loop has taken them off"),
        }
    }

    /// The patterns of the unsolved constraints at `slot`. Most often there is at most one; 4.7's rows
    /// 5 and 6 can send a second there (4.6).
    pub fn open_at(&self, slot: Slot) -> impl Iterator<Item = &Pat<T>> {
        self.open
            .iter()
            .filter(move |(at, ..)| *at == slot)
            .map(|(_, pat, _)| pat)
    }

    /// Takes out the unsolved constraints at `slot` whose pattern `which` picks, and gives their
    /// patterns, each with its place in the text. The tree has now met those places ([`Alive::met`]).
    pub(crate) fn take(
        &mut self,
        slot: Slot,
        which: impl Fn(&Pat<T>) -> bool,
    ) -> Vec<(Pat<T>, PatPlace<T>)> {
        let (taken, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.open)
            .into_iter()
            .partition(|(at, pat, _)| *at == slot && which(pat));
        self.open = kept;
        self.met
            .extend(taken.iter().map(|(.., place)| place.clone()));
        taken
            .into_iter()
            .map(|(_, pat, place)| (pat, place))
            .collect()
    }

    /// 8.1; 4.7, row 1: its tuples and record's patterns at `slot` hand their parts to the slots of the components.
    pub(crate) fn hand_on_the_parts(&mut self, label: &Label<T>, slot: Slot) {
        for (pat, place) in self.take(slot, is_tuple) {
            if let Pat::Tuple { parts, labels, at } = &pat {
                for (step, component) in label.row(slot).parts.steps() {
                    let part = (labels.part_or_rest(parts, step)).expect("it fits the type (8.1)");
                    let part = part.cloned().unwrap_or(Pat::blank(*at));
                    self.constrain(component, part, place.then(step));
                }
            }
        }
    }

    /// 4.7, row 5: the constructor patterns at `slot` go on to `own`, the own slot of the variable that
    /// `slot`'s value IS. They are not taken yet: the split of that variable takes them.
    pub(crate) fn send_on(&mut self, slot: Slot, own: Slot) {
        let (sent, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.open)
            .into_iter()
            .partition(|(at, pat, _)| *at == slot && is_con(pat));
        self.open = kept;
        self.open
            .extend(sent.into_iter().map(|(_, pat, place)| (own, pat, place)));
    }
}

pub(crate) fn is_con<T: Types>(pat: &Pat<T>) -> bool {
    matches!(pat, Pat::Con { .. })
}

pub(crate) fn is_tuple<T: Types>(pat: &Pat<T>) -> bool {
    matches!(pat, Pat::Tuple { .. })
}

/// The tuple of no part (8.1).
pub(crate) fn has_no_part<T: Types>(pat: &Pat<T>) -> bool {
    matches!(pat, Pat::Tuple { parts, .. } if parts.is_empty() && !is_labeled(pat))
}

/// A record's pattern (8.1).
pub(crate) fn is_labeled<T: Types>(pat: &Pat<T>) -> bool {
    matches!(pat, Pat::Tuple { labels, .. } if labels.written().is_some())
}

/// The span of the first pattern that `which` picks among the clauses' unsolved constraints at
/// `slot`: the text by which a node or a refusal at that slot is named.
fn first_at<T: Types>(
    alive: &[Alive<T>],
    slot: Slot,
    which: impl Fn(&Pat<T>) -> bool,
) -> Option<T::At> {
    alive
        .iter()
        .flat_map(|a| a.open_at(slot))
        .find(|pat| which(pat))
        .map(Pat::at)
}

/// The clause of that number.
pub(crate) fn clause<T: Types>(f: &Function<T>, id: ClauseId) -> &Clause<T> {
    f.clauses
        .iter()
        .find(|c| c.id == id)
        .expect("a clause alive is one of the function's clauses")
}

/// A clause as a refusal names it.
fn clause_at<T: Types>(f: &Function<T>, id: ClauseId) -> ClauseAt<T> {
    ClauseAt {
        id,
        at: clause(f, id).at,
    }
}

/// That the match has lost no clause. It is asked of `root`, the clauses as they stood at the root, once the tree is made.
/// A clause that was copied and came to no leaf or absurd split is refused (4.9).
///
/// Any other clause has come to exactly one: it goes to one case of a split (4.6) and into an opening's one case (8.1),
/// and whatever drops it refuses the match. Another count is a fault of this crate's that nothing downstream would
/// catch: the term would be well typed, and the clause's body never read. Hence a panic in every build.
pub fn every_clause_has_its_leaf<S: Sem>(
    s: &mut S,
    form: Form,
    f: &Function<S::T>,
    root: &[Alive<S::T>],
) -> Result<(), FailedOf<S>> {
    for one in root {
        let (ends, copied) = (one.tally.ends.get(), one.tally.was_copied.get());
        if copied && ends == 0 {
            let clause = clause_at(f, one.clause);
            let at = clause.at;
            return Err(Label::empty(form).refused(s, Why::CoversNothing { clause }, at));
        }
        assert!(
            ends == 1 || copied,
            "clause {} of an admitted match came to {ends} leaves",
            one.clause.0
        );
    }
    Ok(())
}

/// The whole match (4.1 to 4.10): the crate's entry point for a function's clauses.
pub fn compile<S: Sem>(s: &mut S, f: &Function<S::T>) -> Made<S, Tm<S>> {
    whole(s, Form::Clauses, f)
}

/// The whole match, of a function's clauses or of the cases of a local `elim`'s λ form, whose tree
/// is this section's too (4.7, 12.2, 12.5). It holds the text to 4.1, makes 3.8's state by
/// [`State::initial`], has the tree made by [`node`], and binds the root's telescope round it:
/// `λ Δ. tree`, Δᵍ included (15.4).
///
/// A stop that no rule beneath has settled is settled here, with the root for its rule (19.7).
pub fn whole<S: Sem>(s: &mut S, form: Form, f: &Function<S::T>) -> Made<S, Tm<S>> {
    whole_at(s, form, f, None)
}

/// [`whole`]; with `first`, a type and a term of it, the root's first entry is bound by `let` at that term and not by a λ
/// (12.3: `let x : T = e in N[x]`).
pub fn whole_at<S: Sem>(
    s: &mut S,
    form: Form,
    f: &Function<S::T>,
    first: Option<(Tm<S>, Tm<S>)>,
) -> Made<S, Tm<S>> {
    held_to_the_grammar(s, form, f)?;
    let made = s.scope(|s| {
        let mut st = State::initial(s, form, f)?;
        let root = st.delta.clone();
        // 9.4: if the root's node is a split, it binds its eliminator by a `let`, and what stands from its reach on beneath that.
        // (Not under a cube with a face: there the tree's term is held to the faces as it stands, over all of Δ.)
        let bound_from = Rc::new(Cell::new(root.len()));
        if form == Form::Clauses && !faces::any_has_a_face(&root) {
            st.root_bound_from = Some(bound_from.clone());
        }
        let alive = at_the_root(&st, f);
        // 11.3: "at the root, every call of the function".
        let unserved = Unserved {
            own: f
                .clauses
                .iter()
                .flat_map(|c| c.calls.iter().map(|call| call.id))
                .collect(),
            pools: Vec::new(),
        };
        let start = faces::any_has_a_face(&root).then(|| st.copied(s));
        let clauses = alive.clone();
        let tree = match no_case(&st, f) {
            Some(next) => make(s, f, st, next, alive, unserved)?,
            None => node(s, f, st, alive, unserved)?,
        };
        every_clause_has_its_leaf(s, form, f, &clauses)?;
        let tree = match start {
            Some(start) => {
                let at = f.clauses.first().map_or(f.at, |clause| clause.at);
                faces::check_each(s, &start, &root, tree, at)?
            }
            None => tree,
        };
        Ok(match (first, root.first()) {
            (Some((ty, value)), Some(Entry::Variable(x))) => {
                let beneath = over_the_root(s, &root[1..], tree);
                s.let_in(x.bound.var, ty, value, beneath)
            }
            _ => over_the_root(s, &root[..bound_from.get()], tree),
        })
    });
    made.map_err(|ended| match ended {
        Ended::Stopped(stop) => {
            let asking = Asking::of(Asked::new(Rule::Root, Premise::Guard), Vec::new());
            finish(s, stop, asking, Label::empty(form), f.at).into()
        }
        refused => refused,
    })
}

/// `λ Δ. tree`: a root's telescope, as 3.8 made it, bound round the term of its tree, Δᵍ included (15.4).
pub fn over_the_root<S: Sem>(s: &mut S, root: &[Entry<S::T>], mut tree: Tm<S>) -> Tm<S> {
    for entry in root.iter().rev() {
        tree = match entry {
            Entry::Variable(v) => s.lam(v.bound.var, tree),
            // The declared type says which of the two abstractions over a dimension it is: a goal's
            // own boundary is an extension type (14.1 (b)); a dimension argument, and a
            // dimension that the rider brought in, is a Π at 𝕀 (14.1 (c), 15.4).
            Entry::Cube(c) if matches!(c.origin, CubeOrigin::Goal) => {
                let dims: Vec<_> = c.dims.iter().map(|dim| dim.0).collect();
                s.ext_lam(&dims, tree)
            }
            Entry::Cube(c) => c.dims.iter().rev().fold(tree, |t, dim| s.lam(dim.0, t)),
        };
    }
    tree
}

/// A local `elim` with no case at all, `elim [ ]` or `elim e [ ]`: 12.2's rule is a split of x, the last
/// column, whatever the cases are, and with none written it is a split "with no case written", every
/// case of which must be refuted (4.8). A function has at least one clause (4.1).
fn no_case<T: Types>(st: &State<T>, f: &Function<T>) -> Option<Next<T>> {
    let last = *st.label.columns.last().filter(|_| f.clauses.is_empty())?;
    let y = st
        .label
        .row(last)
        .own
        .filter(|y| st.variable(*y).is_some())?;
    Some(Next::Absurd { y, at: f.at })
}

/// The functions of a `mutual` block, compiled together (11.9): one term for each, in the block's
/// order.
pub fn compile_block<S: Sem>(s: &mut S, block: &[Function<S::T>]) -> Made<S, Vec<Tm<S>>> {
    crate::rec::together(s, block)
}

/// The clauses at the root (4.2): every clause is alive, with one constraint for each argument. An
/// explicit pattern stands at its explicit column, in order; `{x}` or `{x = p}` at the column of the
/// binder that the translation found for the name; an implicit that is not written is a blank (4.1).
pub fn at_the_root<T: Types>(st: &State<T>, f: &Function<T>) -> Vec<Alive<T>> {
    let columns = &st.label.columns;
    // A `[φ]` binder is no column (3.8), so a binder's column is its position less those before it.
    let column_of = |binder: usize| {
        let constraints = f.binders.iter().take(binder);
        let constraints = constraints.filter(|p| **p == Plicity::Constraint).count();
        columns.get(binder - constraints).copied()
    };
    let explicit = || {
        columns
            .iter()
            .copied()
            .filter(|&slot| !st.label.row(slot).implicit)
    };
    f.clauses
        .iter()
        .map(|clause| {
            let mut alive = Alive::new(clause.id);
            // (a column's place is its number among the columns, implicit ones counted: 11.1)
            let place = |slot: Slot| {
                let column = columns.iter().position(|c| *c == slot);
                PatPlace::column(column.expect("the slot is a column's"))
            };
            for (slot, pat) in explicit().zip(&clause.explicit) {
                alive.constrain(slot, pat.clone(), place(slot));
            }
            for named in &clause.named {
                // The translation has refused a name that no binder has, and 3.8 has brought in every
                // binder that some clause names.
                let binder = named.positions.first().copied().flatten();
                if let Some(slot) = binder.and_then(column_of) {
                    alive.constrain(slot, named.pat.clone(), place(slot));
                }
            }
            alive
        })
        .collect()
}

/// A node of the tree at a state (4.3): a leaf (4.4, 9.7), a split ([`crate::split::split`]), an
/// opening (8.1), an absurd split (4.8). The order of its steps is in the module's doc (11.3).
/// `unserved` is 11.3's S.
///
/// It gives back the term of the subtree, of type G over Γ , Δ.
pub fn node<S: Sem>(
    s: &mut S,
    f: &Function<S::T>,
    mut st: State<S::T>,
    mut alive: Vec<Alive<S::T>>,
    unserved: Unserved,
) -> Made<S, Tm<S>> {
    // The tree goes as deep as the patterns nest.
    s.probe_stack();
    let before = alive.len();
    column::without_the_copies_behind_a_match(&mut alive);
    let next = match indirect::indirect(s, f, &mut st, &mut alive)? {
        // 4.7, row 6: "w is opened along π (8.1, as a node of the tree)". One layer is opened here;
        // the node beneath meets the constraint again, at the component or at a shorter path on it.
        Some((x, at)) => Next::Open { x, at },
        None => {
            column::first_match(s, f, &st, &mut alive)?;
            column::next(s, f, &st, &alive)?
        }
    };
    let unserved = match alive.len() < before {
        true => calls_beneath(f, &alive, &unserved),
        false => unserved,
    };
    make(s, f, st, next, alive, unserved)
}

/// The node that `next` names, with the recursion node that 11.3 puts above it, if any.
fn make<S: Sem>(
    s: &mut S,
    f: &Function<S::T>,
    mut st: State<S::T>,
    next: Next<S::T>,
    alive: Vec<Alive<S::T>>,
    unserved: Unserved,
) -> Made<S, Tm<S>> {
    // 14.6: a split of an absurd subtree with a cube with a face before it is compiled at the
    // cubes' own type, and its term is applied to what stood there. That goes round the recursion
    // node too, if one is put above this node.
    if let Next::Split { x, at } | Next::Absurd { y: x, at } = next {
        let clauses: Vec<ClauseId> = alive.iter().map(|a| a.clause).collect();
        if let Some(into) = faces::absurd_subtree(s, f, &mut st, &clauses, x, at)? {
            let subtree = with_its_recursion_node(s, f, st, next, alive, unserved)?;
            return Ok(faces::applied(s, &into, subtree));
        }
        faces::out_of_the_cube(s, &mut st, x, at)?;
    }
    with_its_recursion_node(s, f, st, next, alive, unserved)
}

/// [`make`], at the goal at which the node is to be made.
fn with_its_recursion_node<S: Sem>(
    s: &mut S,
    f: &Function<S::T>,
    mut st: State<S::T>,
    next: Next<S::T>,
    alive: Vec<Alive<S::T>>,
    unserved: Unserved,
) -> Made<S, Tm<S>> {
    // (whatever this node is, no node beneath it is the root's)
    let (at_the_root, in_a_step) = (st.root_bound_from.take(), st.step_names.take());
    let split_variable = match &next {
        Next::Split { x, .. } | Next::Absurd { y: x, .. } => Some(*x),
        Next::Open { .. } | Next::Leaf(_) => None,
    };
    // At a leaf, in the one clause alive no live variable's pattern holds a constructor, so none of its
    // calls descends at one (11.2), and they give no candidate to ask after (11.3, 1). Nor does a pool's
    // call: a later candidate is never taken at a leaf (11.3, "Beneath a split at a higher inductive type").
    let mut placed = match &next {
        Next::Leaf(_) => Placed::Nothing,
        _ => rec::place(s, f, &st, split_variable, &alive, &unserved)?,
    };
    // (each round takes a variable out from behind the cube)
    while let Placed::InsideACube(y, at) = placed {
        faces::out_of_the_cube(s, &mut st, y, at)?;
        faces::inside_a_cube(s, &st, y, at)?;
        placed = rec::place(s, f, &st, split_variable, &alive, &unserved)?;
    }
    let (ind, unserved) = match placed {
        Placed::InsideACube(..) => unreachable!("the loop above has moved it"),
        // The node stands above this one. Beneath it [`node`] is called again, at the state that the
        // node leaves: 4.7, the column and the search are made anew there (11.3, 5).
        Placed::Rec { y, at } => {
            let unserved = less(unserved, &at);
            st.root_bound_from = at_the_root;
            return rec::node(s, f, st, y, at, alive, unserved);
        }
        Placed::Ind(at) => {
            let unserved = less(unserved, &at);
            (Some(at), unserved)
        }
        Placed::Nothing => (None, unserved),
    };
    match next {
        Next::Leaf(one) => leaf::leaf(s, f, st, &one, &unserved),
        Next::Split { x, at } => {
            (st.root_bound_from, st.step_names) = (at_the_root, in_a_step);
            split::split(s, f, st, x, at, ind, alive, unserved)
        }
        // 4.8: "a split of y (5.1) with no case written". The absurd clause ends here.
        Next::Absurd { y, at } => {
            for one in &alive {
                one.ends(s, (f, &st), &unserved, Rule::AbsurdSplit)?;
            }
            // 13.3, 6: the clause is walked to its empty split, and states nothing.
            statement::absurd(s, f, &st, &alive)?;
            split::split(s, f, st, y, at, ind, Vec::new(), unserved)
        }
        // An `ind` node is N's own split (11.4), and the search was told that N is none.
        Next::Open { x, at } => open::open(s, f, st, x, at, alive, unserved),
    }
}

/// For the words of 4.8's missing case alone, in the second run of a refused declaration (18.2; the caller has asked
/// [`Sem::seeking`]). `st` is the state at a case that no clause reaches, so the match is refused already. For each live
/// variable that a clause could name (its slot is direct, 4.8) and whose type can be empty, in Δ's order, once: an absurd
/// split of it is tried, on a copy of the state, and one that is admitted is told to the implementation ([`Sem::is_empty`]),
/// so that the refusal can say the whole clause, `f zero i = elim i [ ]`.
///
/// **The rules make no such search** (4.8; 21.2.17), and nothing here reaches them. Each trial runs apart ([`Sem::apart`]):
/// what stops in it does not stop the match (19.7), and nothing comes out of it. And it runs as a first run would
/// ([`Sem::in_a_trial`]): it ends at the first case that is not refuted, tells of none, and holds no trial itself.
fn seek_the_empty_arguments<S: Sem>(
    s: &mut S,
    f: &Function<S::T>,
    st: &State<S::T>,
    at: crate::sem::At<S>,
) {
    // (a trial makes a node of the tree)
    s.probe_stack();
    let nameable: Vec<_> = (st.delta.iter())
        .filter_map(Entry::as_variable)
        .map(|v| v.bound.var)
        .filter(|y| !st.is_dead(*y) && st.label.slot_of(*y).is_some())
        .collect();
    for y in nameable {
        s.apart(|s| {
            let ty = st.variable(y).expect("a live variable").bound.ty;
            let Ok((TypeHead::Data { sort, indices, .. }, _)) = judge::type_head_or_none(s, ty)
            else {
                return;
            };
            // (with no index there is no equation that could refute a case)
            if indices.is_empty() && s.declared(sort, at).is_ok_and(|x| !x.cons.is_empty()) {
                return;
            }
            let mut admitted = false;
            s.in_a_trial(|s| {
                let next = Next::Absurd { y, at };
                let none = (Vec::new(), Unserved::default());
                admitted = s
                    .scope(|s| make(s, f, st.clone(), next, none.0, none.1))
                    .is_ok();
            });
            if admitted {
                s.is_empty(st.told_of(y));
            }
        });
    }
}

/// 4.8's refusal of a case that no clause reaches, at the state `st`. In the second run of a refused declaration it is first
/// told to the implementation, with what was sought for its words ([`seek_the_empty_arguments`], [`Sem::is_missing`]).
fn missing<S: Sem>(
    s: &mut S,
    f: &Function<S::T>,
    st: &State<S::T>,
    at: crate::sem::At<S>,
    absurd: bool,
) -> crate::why::FailedOf<S> {
    let why = || crate::why::Why::MissingCase {
        state: st.told(),
        absurd,
    };
    if s.seeking() {
        // (a case of an absurd split is written out: its author has said that no constructor fits, and one does)
        if !absurd {
            seek_the_empty_arguments(s, f, st, at);
        }
        let case = st.refused(s, why(), at);
        s.is_missing(case);
    }
    st.refused(s, why(), at)
}

/// S less the calls that a node serves: "They leave S" (11.3, 4). A pool stays as it was made: "an earlier
/// node takes nothing out" of it, and what later nodes serve [`crate::rec`] takes out itself, from the nodes'
/// records.
fn less<T: Types>(unserved: Unserved, node: &NodeAt<T>) -> Unserved {
    let served = |call: &CallId| served_among(&node.serves, *call).is_some();
    Unserved {
        own: (unserved.own.into_iter())
            .filter(|call| !served(call))
            .collect(),
        pools: unserved.pools,
    }
}
