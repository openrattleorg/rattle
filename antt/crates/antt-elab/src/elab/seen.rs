// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What one declaration group's elaboration may learn of OTHER declarations, and the only way it
//! learns it. The elaborator's [`Table`], the kernel's [`Globals`] and
//! the group's [`Recorder`] are private fields of [`Seen`]. One method gives them out,
//! [`Seen::parts`], and a lint asks each use for its reason. A method that answers from a declaration lists the read for the cache itself (of a row: notes the look,
//! [`Seen::row`]).
//!
//! WHAT THIS DOES NOT PREVENT.
//! - A method whose doc says "No read" lists nothing, and says why. Nor does a read by an id that no
//!   item has.
//! - [`Seen::printer`], [`Seen::every_derived`] and [`Seen::every_derived_with_its_declaration`] list
//!   nothing either: a lint asks each use of the three for its reason.
//! - [`Seen::data_read`] and [`Seen::record_read`] hand out the kernel's whole declaration; a lint
//!   keeps code from the four fields that are no part of its interface.
//! - The session's own code holds a table: there the lints of
//!   `crates/antt-elab/clippy.toml` are all that stands.
//! - A question added to `directory.rs` must note its look by hand: no lint sees one that does
//!   not.

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_fields,
    reason = "this is where the elaborator's reads of other declarations are made and listed"
)]

use antt_terms::Globals;
use antt_terms::syntax::{DataId, DefId, RecordId, SortRef, Terms, TmId};
use antt_text::names::{Made, Segment, lifted_out, segments};

use super::OfTheHeader as Of;
use super::{KernelRef, Place, Table, derived};
use crate::ast::{GlobalId, ImplicitBinder};
pub use crate::incr::row::Row;
use crate::incr::{ReadKind, Recorder};

/// The most nodes that the body of a plain shorthand may have ([`Seen::stands_for_within`]).
const SHORTHAND_NODES: usize = 256;

/// The most steps in which [`Seen::computes_to`] types and computes a call.
const STEPS_OF_A_CLOSED_CALL: u64 = 2_048;

/// How many calls may run out of those steps in one walk before no more are tried.
const DEAR_CALLS: u32 = 16;

/// The most bytes of a literal in a datum that is shown for a call.
const BYTES_OF_A_LITERAL: usize = 16;

/// The most names that one walk may have paid for ([`Unfolded`]): half of what the copier unfolds in one walk, since it may ask about one more than once.
const MOST_PAID: usize = antt_text::copy::UNFOLDINGS as usize / 2;

/// A term that is to be printed and has more nodes than this is copied as it is: [`Seen::twins_folded`] folds nothing in it. It is also the most nodes that one
/// such fold looks at, all told. Past it a twin is shown as its body, or, where that cannot be written or nothing unfolds, by its mark or its own name.
const MOST_LOOKED_AT: usize = 65_536;

/// The most steps that [`Seen::comes_to`] makes in one walk.
const MOST_STEPS: usize = 16_384;

/// The most nodes that one walk looks at, all told, to find out what can be shown unfolded: the arguments that it measures as trees ([`Seen::small_as_trees`]), the bodies that it
/// scans ([`Seen::unfolded`], [`Seen::holds_what_is_always_shown`]), what it looks through ([`Unfolded::draw`]), and every node that a pass visits which puts arguments in
/// ([`Seen::charged`]). Such a pass walks the body that it puts them into, and each argument that lands under a binder of that body. So a long case costs its length at each
/// step, and a function whose case holds its hypothesis under a binder of its own costs the square of the length of what it recurses down; and each of many calls may be
/// looked through as far as the room goes. A longer term without free variables is measured once in a walk, and the passes do not enter it: it is the same under any
/// binders ([`Unfolded::known`], [`WORTH_REMEMBERING`]).
/// A walk that begins in a trial run of the help with `unfolding` has a sixteenth of this, since a refusal may get many such runs.
const MOST_MEASURED: usize = 4_000_000;

/// An argument of more nodes than this is measured node by node, and what is found is remembered for the walk ([`Seen::small_as_trees`], [`Unfolded::known`]).
const WORTH_REMEMBERING: usize = 64;

/// What one copier shows unfolded in the term that it is walking over ([`Seen::stands_for`], [`Seen::call_read`]).
///
/// BY TRIAL: the term is walked with all unfolded that can be, and the copy is laid out ([`Seen::count`]). If the room gave out on the way, or the text is cut, or holds an
/// eliminator in the kernel's form ([`shows_no_hindrance`]), the copier walks over the term again, and then nothing is unfolded but a plain shorthand and what antt numbered,
/// and a closed call of a name that no text writes is shown as the datum that it computes to ([`Seen::stands_for_within`]). Otherwise the copy stands, also where a name in it keeps its mark because it did not unfold: that mark would stand in the shorter
/// text too, beside the marks of all that did. The text is not read back, so the trial does not know that it pastes.
/// In a goal's record, what the copy still marks is bound by `let`s in a last walk, whose copy stands if it holds no mark and passes the trial ([`Seen::beneath_lets`]; in the first copy's place the copier asks more).
/// THE ROOM only bounds the work of a walk that unfolds: as many nodes as the print may have bytes ([`one_line_of`]), since a node that is written writes a byte or more.
/// A HOVER'S TYPE IS NOT TRIED ([`Place::untried`]): there is one walk, and its copy stands. A name that is met once the room has given out keeps its mark.
#[derive(Default)]
pub(crate) struct Unfolded {
    left: std::cell::Cell<usize>,
    /// the room gave out in this walk
    fell_short: std::cell::Cell<bool>,
    /// something was unfolded in this walk that is no plain shorthand and that antt did not number, so the copy is to be tried
    tried: std::cell::Cell<bool>,
    /// [`antt_text::copy::Walked::again`]
    again: std::cell::Cell<bool>,
    /// the definitions that `let`s bind in the last walk, each with the value of its `let` ([`Seen::beneath_lets`])
    bound: std::cell::RefCell<Vec<(antt_text::copy::Instance, TmId)>>,
    /// the shift of the term beneath those `let`s
    moved: std::cell::RefCell<super::termmap::Moved>,
    /// the most bytes of the copy beneath those `let`s, if that is less than a print on one line may have
    most_with_lets: std::cell::Cell<Option<usize>>,
    /// the room of a first walk
    whole: std::cell::Cell<usize>,
    /// how many calls ran out of steps in this walk ([`DEAR_CALLS`])
    dear: std::cell::Cell<u32>,
    /// how many level parameters have names in this copy: one past them is a level metavariable
    levels_named: std::cell::Cell<usize>,
    /// how many steps [`Seen::comes_to`] has made
    steps: std::cell::Cell<usize>,
    /// how many nodes may still be looked at ([`MOST_MEASURED`])
    trees: std::cell::Cell<usize>,
    /// what this walk has measured ([`Seen::small_as_trees`]): each node's size, and whether it has free variables
    known: std::cell::RefCell<super::termmap::Measures>,
    /// What has been paid for inside something unfolded, with what it stands for. The copier asks about each again when it comes to it, which then costs nothing.
    paid: std::cell::RefCell<Vec<(TmId, TmId)>>,
    /// the definitions that have been found to have a name here
    named: std::cell::RefCell<crate::hash::Set<DefId>>,
    /// the items that [`Seen::can_be_written`] has found to be written as they stand
    plain: std::cell::RefCell<crate::hash::Set<antt_text::copy::Referent>>,
    /// the stuck eliminators that have been paid for, and stay as they are
    stay: std::cell::RefCell<Vec<TmId>>,
    /// the symbols of the `unfolding` line of the declaration in whose body the term is shown ([`Place::symbols`]); none where the copier is told of no place
    assumed: super::LineSymbols,
    /// the definitions that the task has unfolded ([`Place::read`]); none where the copier is told of no place
    read: super::BodiesRead,
    /// [`Place::opened`]; none where the copier is told of no place
    opened: std::sync::Arc<[crate::scope::OpenedHere]>,
    /// [`Place::untried`]
    untried: bool,
    /// [`Self::copy`]'s nodes: by the definition's type or body, and the node of that
    copies: std::cell::RefCell<crate::hash::Map<TmId, crate::hash::Map<TmId, TmId>>>,
    /// A copy that was told no cap has a goal's room: it is all that its reader is shown, and nothing cuts it ([`Seen::for_a_declared_type`]).
    shown_whole: bool,
}

impl Unfolded {
    /// [`one_line_of`], taking a copy with no cap as a goal's where [`Self::shown_whole`] is set.
    fn one_line_of(&self, cap: Option<usize>) -> usize {
        one_line_of(cap.or(self.shown_whole.then_some(crate::report::GOAL_PRINT_CAP)))
    }

    /// `part` of `whole`, an admitted definition's type or body, in nodes that are made for that definition alone, each once. What is remembered here and in the copier goes by the
    /// node, and two definitions share a node or not by how they came into the session.
    fn copy(&self, ts: &antt_terms::syntax::Terms, whole: TmId, part: TmId) -> TmId {
        let mut copies = self.copies.borrow_mut();
        crate::evacuate::copied_in(ts, 0, &[part], copies.entry(whole).or_default())[0]
    }

    /// One node more is looked at. (It counts toward [`MOST_MEASURED`] too, which [`Self::trying`] does not give back: many calls may each be looked through as far as the
    /// room goes, and fail.)
    fn draw(&self) -> Option<()> {
        self.to_measure()?;
        self.measured(1);
        let left = self.left.get().checked_sub(1);
        self.fell_short.set(self.fell_short.get() || left.is_none());
        self.left.set(left?);
        Some(())
    }

    /// One step more of [`Seen::comes_to`]. `None`: there have been [`MOST_STEPS`] in this walk, which counts as room that gave out.
    fn step(&self) -> Option<()> {
        let steps = self.steps.get() + 1;
        self.steps.set(steps);
        self.fell_short
            .set(self.fell_short.get() || steps > MOST_STEPS);
        (steps <= MOST_STEPS).then_some(())
    }

    /// How many nodes more may be looked at ([`MOST_MEASURED`]). `None`: none, which counts as room that gave out.
    fn to_measure(&self) -> Option<usize> {
        let left = self.trees.get();
        self.fell_short.set(self.fell_short.get() || left == 0);
        (left > 0).then_some(left)
    }

    /// `nodes` more have been looked at. If none are left, the room has given out.
    fn measured(&self, nodes: usize) {
        let left = self.trees.get().saturating_sub(nodes);
        self.fell_short.set(self.fell_short.get() || left == 0);
        self.trees.set(left);
    }

    /// `t` is paid for, and stands for `meant`. `None`: more than [`MOST_PAID`] are, which counts as room that gave out. The copier unfolds only so many in
    /// one walk, and writes the rest by their names (`antt_text::copy`'s `UNFOLDINGS`).
    fn pay(&self, t: TmId, meant: TmId) -> Option<()> {
        let mut paid = self.paid.borrow_mut();
        paid.push((t, meant));
        self.fell_short
            .set(self.fell_short.get() || paid.len() > MOST_PAID);
        (paid.len() <= MOST_PAID).then_some(())
    }

    fn paid_for(&self, t: TmId) -> Option<TmId> {
        let paid = self.paid.borrow();
        paid.iter()
            .find(|(of, _)| *of == t)
            .map(|(_, meant)| *meant)
    }

    /// `work`, all or nothing: if it answers `None`, the room that it drew and what it paid for are given back, but not what it spent of [`MOST_MEASURED`].
    fn trying<T>(&self, work: impl FnOnce() -> Option<T>) -> Option<T> {
        let before = (
            self.left.get(),
            self.paid.borrow().len(),
            self.stay.borrow().len(),
        );
        let done = work();
        if done.is_none() {
            self.left.set(before.0);
            self.paid.borrow_mut().truncate(before.1);
            self.stay.borrow_mut().truncate(before.2);
        }
        done
    }
}

/// `ask`, for a copier, which lasts for one print: each name is asked about once, and what the answer reads is listed then.
fn once_a_name<T: Clone>(ask: impl Fn(&str) -> T) -> impl Fn(&str) -> T {
    let known = std::cell::RefCell::new(crate::hash::TextMap::<String, T>::default());
    move |name| {
        let had = known.borrow().get(name).cloned();
        had.unwrap_or_else(|| {
            let answer = ask(name);
            known.borrow_mut().insert(name.to_string(), answer.clone());
            answer
        })
    }
}

/// The most bytes that the print of a copy may have on one line if what cannot be named is to be shown unfolded in it, for a copier that was told `cap`
/// (`antt_text::copy::Copier::with_output_cap`). A copy for a goal's record is told [`crate::report::GOAL_PRINT_CAP`], and has that room; so has one that is told [`crate::report::COMPUTED_PRINT_CAP`]. Every other copy has a message's
/// ([`crate::report::PRINT_CAP`]), whatever it was told: a hover's type for a program may be megabytes long. (The bounds on a walk's work do not go by the cap.)
fn one_line_of(cap: Option<usize>) -> usize {
    match cap {
        Some(crate::report::GOAL_PRINT_CAP | crate::report::COMPUTED_PRINT_CAP) => {
            crate::report::GOAL_PRINT_CAP
        }
        _ => crate::report::PRINT_CAP,
    }
}

/// Whether `text`, a printed term with all unfolded that can be, is to stand: it is not cut and no longer than `most` bytes, and holds no eliminator in the kernel's form. That
/// form is `elim X {0} …`: a name, or a mark for one, and then a brace. The surface's is `elim x as …`, and what it eliminates stands in brackets unless it is a name alone.
/// Beside the kernel's form the marks are kept: without them the print would look as if it could be pasted. A mark (`‹private …›`) is itself no hindrance: it stands for a
/// name that did not unfold, and would stand in the shorter text too. But a text with a mark in it cannot be pasted, so it is there to be read, and is held to what `antt check`
/// shows whole ([`crate::report::WHOLE_IN_TEXT`]): of a longer one a reader would see the beginning alone, and perhaps no mark.
fn shows_no_hindrance(text: &str, most: usize) -> bool {
    let kernels = |after: &str| {
        let name = match after.strip_prefix('‹').and_then(|mark| mark.find('›')) {
            Some(end) => &after[..'‹'.len_utf8() + end + '›'.len_utf8()],
            None => after.split(' ').next().unwrap_or(""),
        };
        !name.is_empty() && !name.starts_with('(') && after[name.len()..].starts_with(" {")
    };
    let most = match text.contains('‹') {
        true => most.min(crate::report::WHOLE_IN_TEXT),
        false => most,
    };
    text.len() <= most
        && !text.ends_with(antt_text::print::CUT_MARKER)
        && !text.match_indices("elim ").any(|(at, word)| {
            // (the word, and not the end of a name such as `prelim`)
            matches!(text[..at].chars().next_back(), None | Some(' ' | '(' | '⟨'))
                && kernels(&text[at + word.len()..])
        })
}

/// `f` applied to `args`, on terms: an argument is put into a λ that it meets, of whichever sort, past a typed binder's annotation. So `fid f = f` at
/// `fid (λ y. y) b` is `b`.
fn applied_on_terms<S: super::termmap::Steps>(
    ts: &Terms,
    s: &mut S,
    f: TmId,
    args: &[TmId],
) -> TmId {
    use antt_terms::syntax::Tm;
    args.iter().fold(f, |f, u| match ts.get(f) {
        Tm::Lam(_, under) | Tm::ILam(_, under) | Tm::CLam(_, under) => {
            let under = super::termmap::past_the_annotation(ts, s, under).unwrap_or(under);
            super::termmap::subst0(ts, s, under, *u)
        }
        _ => ts.add(Tm::App(f, *u)),
    })
}

/// Whether `t` is not an introduction that is applied or projected, for which antt synthesizes no type: `(λ⟨i⟩ …) @ r`, `(a, b).0 c`.
fn synthesizes_by_its_head(ts: &Terms, t: TmId) -> bool {
    use antt_terms::syntax::Tm;
    let mut head = t;
    loop {
        head = match ts.get(head) {
            Tm::App(f, _) | Tm::Proj(f, _) => f,
            Tm::ExtApp(parts) => ts.arg(parts, 0),
            _ => break,
        };
    }
    head == t
        || !matches!(
            ts.get(head),
            Tm::Lam(..) | Tm::ILam(..) | Tm::CLam(..) | Tm::LamP(..) | Tm::ExtLam(..) | Tm::Rec(..)
        )
}

/// `t` as what is applied and its arguments.
fn spine_of(ts: &Terms, mut t: TmId) -> (TmId, Vec<TmId>) {
    let mut args = Vec::new();
    while let antt_terms::syntax::Tm::App(f, u) = ts.get(t) {
        args.push(u);
        t = f;
    }
    args.reverse();
    (t, args)
}

/// Whether `name` is that of a part of a definition which antt keeps apart, `f.@3` or `f.@call-1`. The members of a `mutual` block share such parts.
pub(crate) fn is_a_part(name: &str) -> bool {
    let last = name.rsplit('.').next().and_then(Made::at_the_start_of);
    matches!(last, Some((Made::Shared(_) | Made::Call(_), _)))
}

/// What is applied in `t`.
fn head_of(ts: &Terms, t: TmId) -> TmId {
    spine_of(ts, t).0
}

/// Of the body of a `let`: if it is `λ r̄. x ā`, with `x` the variable of the `let`, which stands nowhere in `ā`: how many λs `r̄` is. A component may be taken on the
/// way, `λ r̄. (x ā).k b̄`: functions of a `mutual` block that match on one type are the components of one eliminator's tuple (matches §11.9).
/// A λ over `𝕀` counts among `r̄`, and `x ā` may be applied at dimensions: `λ n. λ (i : 𝕀). (x n).1 @ i`.
fn applies_its_let(ts: &Terms, mut under: TmId) -> Option<usize> {
    use antt_terms::syntax::{Ix, Tm};
    let mut lams = 0;
    while let Tm::Lam(_, b) | Tm::ILam(_, b) = ts.get(under) {
        (under, lams) = (b, lams + 1);
    }
    let binders = lams as u32;
    let lacks_it = |a: TmId| !antt_text::print::occurs(ts, a, binders);
    loop {
        under = match ts.get(under) {
            Tm::App(f, a) if lacks_it(a) => f,
            Tm::ExtApp(run) if (1..run.len()).all(|k| lacks_it(ts.arg(run, k))) => ts.arg(run, 0),
            Tm::Proj(whole, _) => whole,
            Tm::Var(Ix(i)) if i == binders => return Some(lams),
            _ => return None,
        };
    }
}

/// Whether `let name = value` binds what a function by clauses was compiled to: an eliminator at its motives and cases, or, for a function that recurses below one
/// constructor, `Y.rec_below P (elim …)` (matches §11.7), which antt binds by the name `f.@elim`. No text can write that name.
fn binds_what_clauses_compile_to(ts: &Terms, name: antt_terms::syntax::Name, value: TmId) -> bool {
    matches!(ts.get(head_of(ts, value)), antt_terms::syntax::Tm::Elim(..))
        || Made::Eliminator.above(&ts.name_str(name)).is_some()
}

/// `t` with each `let f.@elim = …` put in (ζ): the compiler of matches binds eliminators so, in and around a recursion's step (matches §9.8a), and no text can write the name. Each is used once.
fn with_its_eliminators_put_in<S: super::termmap::Steps>(ts: &Terms, s: &mut S, t: TmId) -> TmId {
    use antt_terms::syntax::Tm;
    super::termmap::map_nodes_of_a_graph(ts, s, t, false, &mut |s, _, node| match ts.get(node) {
        Tm::Let(name, _, value, body) if Made::Eliminator.above(&ts.name_str(name)).is_some() => {
            let put_in = super::termmap::subst0(ts, s, body, value);
            Some(with_its_eliminators_put_in(ts, s, put_in))
        }
        _ => None,
    })
}

/// The session as one group's elaboration sees it. A copy is as good as the original: it holds
/// three borrows, which are private.
/// ```compile_fail,E0603
/// fn from_outside(_: antt_elab::elab::seen::Seen<'_>) {}
/// ```
#[derive(Clone, Copy)]
pub(crate) struct Seen<'a> {
    table: &'a Table,
    globals: &'a Globals,
    /// the group's read recorder (one that is not enabled keeps no reads)
    rec: &'a Recorder,
    /// [`Seen::on_the_stack_of`]
    callers_stack: Option<antt_terms::StackBudget>,
    /// [`Seen::by_the_header_alone`]
    by_the_header_alone: bool,
}

/// Test hook: a display that answers otherwise, for the rule that no count goes by the display.
#[cfg(test)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Display {
    AsItIs,
    /// every term is printed as `0`, and every name is out of reach
    Mute,
    /// every term is printed long, at one of 50 lengths
    Long,
    /// every name is out of reach
    OutOfReach,
    /// [`crate::session::CheckOptions::implicits_shown`]
    WithImplicits,
}

#[cfg(test)]
thread_local! {
    pub(crate) static DISPLAY: std::cell::Cell<Display> = const { std::cell::Cell::new(Display::AsItIs) };
}

/// Whether `name` is a part of one of the `operators`' names.
fn a_part_among<'n>(mut operators: impl Iterator<Item = &'n str>, name: &str) -> bool {
    operators.any(|o| super::parts_of(o).any(|part| part == name))
}

pub(crate) type Passed = (Vec<antt_terms::level::Level>, Vec<TmId>);

/// [`antt_text::copy::Copier::inside_blocks`]'s question, answered for the items that the answerer knows of.
type Also<'r> = Box<dyn Fn(antt_text::copy::Referent) -> Option<(u32, u32)> + 'r>;

/// What an interface read of a definition covers, and no more of the definition.
#[derive(Clone, Copy)]
pub(crate) struct DefIface<'a> {
    pub name: &'a std::sync::Arc<str>,
    pub level_params: u32,
    pub ty: TmId,
}

/// What a panic says if the kernel gives an item and there is no hash of it.
const HELD: &str = "there is a hash of every item that the kernel holds";

/// [`Seen`]'s reads of the kernel's declarations, each listed for the cache, without a table.
#[derive(Clone, Copy)]
pub(crate) struct Items<'a> {
    globals: &'a Globals,
    rec: &'a Recorder,
    /// where the hashes of `globals`' items are kept ([`Table::digests`])
    digests: &'a antt_text::digest::Digests,
}

impl<'a> Items<'a> {
    /// `rec`: as for [`Seen::new`].
    pub(crate) fn new(
        globals: &'a Globals,
        rec: &'a Recorder,
        digests: &'a antt_text::digest::Digests,
    ) -> Items<'a> {
        Items {
            globals,
            rec,
            digests,
        }
    }

    fn data_read(&self, id: DataId) -> Option<&'a antt_terms::data::DataDecl> {
        let d = self.globals.data(id)?;
        let hash = || self.digests.of(self.globals).data_hash(id).expect(HELD);
        self.rec.item(&d.sorts[0].name, ReadKind::Iface, hash);
        Some(d)
    }

    fn record_read(&self, id: RecordId) -> Option<&'a antt_terms::record::RecordDecl> {
        let r = self.globals.record(id)?;
        let hash = || self.digests.of(self.globals).record_hash(id).expect(HELD);
        self.rec.item(&r.name, ReadKind::Iface, hash);
        Some(r)
    }

    fn def_read(&self, id: DefId) -> Option<DefIface<'a>> {
        let d = self.globals.def(id)?;
        let iface_hash = || self.digests.of(self.globals).iface_hash(id).expect(HELD);
        self.rec.item(&d.name, ReadKind::Iface, iface_hash);
        Some(DefIface {
            name: &d.name,
            level_params: d.level_params,
            ty: d.ty,
        })
    }
}

/// The definitions for which an enabled native extension answers at literals. That is fixed by the build and by the extensions enabled.
pub(crate) fn native_ops(globals: &Globals) -> Vec<DefId> {
    (globals.natives().iter())
        .filter_map(|(_, ext)| ext.scalar())
        .flat_map(|scalar| scalar.ops().iter().filter_map(|op| globals.lookup(op)))
        .collect()
}

/// The proof fields of the data types that carry an enabled extension's literals (`antt_terms::native::Field::Proof`): the
/// declaration, the constructor's place in it, the field's place. Fixed as [`native_ops`] is.
pub(crate) fn native_proof_fields(globals: &Globals) -> Vec<(DataId, u32, u32)> {
    use antt_terms::{globals::DataName, native::Field};
    let mut out = Vec::new();
    for scalar in (globals.natives().iter()).filter_map(|(_, ext)| ext.scalar()) {
        let Some(DataName::Sort(sort)) = globals.lookup_data(scalar.sort()) else {
            continue;
        };
        for (con, fields) in (0..).zip(scalar.shape()) {
            let proofs = (0..).zip(*fields).filter(|(_, f)| **f == Field::Proof);
            out.extend(proofs.map(|(k, _)| (sort.data, con, k)));
        }
    }
    out
}

/// [`native_ops`] and [`native_proof_fields`].
pub(crate) type OfNatives = (Vec<DefId>, Vec<(DataId, u32, u32)>);

impl<'a> Seen<'a> {
    pub(crate) fn items(&self) -> Items<'a> {
        Items::new(self.globals, self.rec, self.table.digests())
    }

    /// For the session, which holds all three. `rec` must be the recorder of the group that is about
    /// to be elaborated: a read is listed there and nowhere else.
    pub fn new(table: &'a Table, globals: &'a Globals, rec: &'a Recorder) -> Seen<'a> {
        Seen {
            table,
            globals,
            rec,
            callers_stack: None,
            by_the_header_alone: false,
        }
    }

    /// For the core's looks, each of which lists its own read.
    pub(crate) fn parts(&self) -> (&'a Table, &'a Globals, &'a Recorder) {
        (self.table, self.globals, self.rec)
    }

    /// Whether its looks are listed where those of `other` are.
    pub(crate) fn lists_as(self, other: Seen<'_>) -> bool {
        std::ptr::eq(self.rec, other.rec)
    }

    /// For a print that is only measured, and by whose length counted work goes: its copier knows no mount, folds nothing, and takes every module to be in reach.
    pub(crate) fn by_the_header_alone(self) -> Seen<'a> {
        Seen {
            by_the_header_alone: true,
            ..self
        }
    }

    /// For an answer that is made when the check is over, perhaps on another thread than the one that checked: `stack`, the calling thread's budget, is what
    /// [`Seen::stack`] gives. The kernel's own was measured on the thread that checked, and may be asked on no other.
    pub fn on_the_stack_of(self, stack: antt_terms::StackBudget) -> Seen<'a> {
        Seen {
            callers_stack: Some(stack),
            ..self
        }
    }

    /// `work`, handed this with the recorder for a refusal's words: what it asks of the tables is a read of a refusal that is kept, and of no group that a later run admits. (What the kernel reads
    /// meanwhile stays in the task's trace.)
    #[expect(
        clippy::disallowed_methods,
        reason = "the looks are noted apart, for the refusal alone"
    )]
    pub(crate) fn for_a_refusal_alone<R>(self, work: impl FnOnce(Seen<'a>) -> R) -> R {
        let rec = self.rec.for_words();
        (self.table).with_the_watch_set_aside(|| work(Seen { rec, ..self }))
    }

    /// Runs `work`, and leaves the supposed `use` lines as they were ([`super::Supposed`]).
    pub(super) fn supposing_apart<R>(&self, work: impl FnOnce() -> R) -> R {
        struct PutBack<'t>(&'t Table, super::Supposing);
        impl Drop for PutBack<'_> {
            fn drop(&mut self) {
                *self.0.supposed() = std::mem::take(&mut self.1);
            }
        }
        let kept = std::mem::take(&mut *self.table.supposed());
        let _back = PutBack(self.table, kept);
        work()
    }

    /// Whether the session holds the item that `form`, a node of a term in hand, names, if any. No read.
    pub(super) fn holds_what_it_names(&self, form: antt_terms::syntax::Tm) -> bool {
        use antt_terms::syntax::Tm;
        match form {
            Tm::Def(d, _) | Tm::CofSym(d) => self.globals.def(d).is_some(),
            Tm::DataTy(s, _) | Tm::Elim(s, _) => self.globals.data(s.data).is_some(),
            Tm::Con(c, _) | Tm::PathCon(c, _) => self.globals.data(c.data).is_some(),
            Tm::RecordTy(r, _) => self.globals.record(r).is_some(),
            _ => true,
        }
    }

    /// The row of `item`. Lists a read of it.
    pub(super) fn row_of(&self, item: antt_text::copy::Referent) -> Option<GlobalId> {
        (self.table.row_of_item(item)).inspect(|g| _ = self.row(*g))
    }

    /// The row of a name, as far as its hash covers it ([`Row`]). Notes the look
    /// ([`Recorder::looked_at`]): when the group ends it becomes a scope-level read, unless the row is
    /// the group's own or compiled into antt.
    ///
    /// # Panics
    /// As [`Table::get`] does.
    #[track_caller]
    pub fn row(&self, g: GlobalId) -> Row<'a> {
        let row = self.table.get(g);
        self.rec.looked_at(g);
        Row::of(row)
    }

    /// In-memory C116 Layer 3a choice-sensitivity marks for `g`, guarded by its current kernel identity
    /// without triggering `row_missed` or recording a cache read.
    pub fn choice_marks(&self, g: GlobalId) -> antt_tree::made::ChoiceMarks {
        self.table.choice_marks_at(g)
    }

    /// Look up in-memory C116 Layer 3a choice-sensitivity marks by kernel identity without triggering
    /// `row_missed` or recording a cache read (Layer 3b adds persisted marks and taint-read tracking).
    /// Resolves generated `Made::Abbrev` twins back to their owning declaration by name, including
    /// twins reached through earlier abbreviations.
    pub fn choice_marks_of(
        &self,
        wanted: &[KernelRef],
    ) -> Option<(GlobalId, antt_tree::made::ChoiceMarks)> {
        if let Some(hit) = self.table.choice_marks_for(wanted) {
            return Some(hit);
        }
        for w in wanted {
            if let KernelRef::Def(d) | KernelRef::Sealed(d) | KernelRef::Field(d) = *w
                && let Some(def) = self.globals.def(d)
                && let Some(owner_name) = super::twin::wrapper_name(&def.name)
                && let Some(owner) = self.globals.lookup(owner_name)
                && let Some(hit) = self.table.choice_marks_for(&[
                    KernelRef::Def(owner),
                    KernelRef::Sealed(owner),
                    KernelRef::Field(owner),
                ])
            {
                return Some(hit);
            }
        }
        None
    }

    /// Keep a direct line after leaving anonymous blocks only if none of its
    /// arguments uses a parameter from the blocks just left.
    pub(crate) fn line_after_block(
        &self,
        passes: &crate::ast::Passes,
        here: &super::ModulePrefix,
    ) -> crate::ast::Passes {
        let [antt_text::show::Step::Terms(line)] = passes.steps() else {
            return Default::default();
        };
        let row = self.row(GlobalId(*line));
        let KernelRef::Def(d) = row.kernel else {
            return Default::default();
        };
        let Some(body) = self.def_body_read(d).and_then(|b| b.term()) else {
            return Default::default();
        };
        let shared = row.module.shared_with(here).unwrap_or_default().1;
        if self
            .line_body(body, row.module.parameters(), shared)
            .is_some()
        {
            passes.clone()
        } else {
            Default::default()
        }
    }

    fn line_body(&self, mut body: TmId, count: u32, shared: u32) -> Option<TmId> {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        for _ in 0..count {
            let (Tm::Lam(_, under) | Tm::ILam(_, under) | Tm::CLam(_, under)) = ts.get(body) else {
                return None;
            };
            body = under;
        }
        if shared < count {
            let mut lost = false;
            super::derived::free_levels(ts, body, count, &mut |level| lost |= level >= shared);
            if lost {
                return None;
            }
        }
        Some(body)
    }

    /// What a name of `gl` that passes `passes` stands applied to, in a context of `depth` entries inside `blocks`, where the level parameters have `bounds`: levels and terms. `Ok(None)`: the item takes nothing of it, or a level is not given or too large.
    /// `Err`: the row of a line that was not admitted, or that is no such line.
    pub(crate) fn passed<S: super::termmap::Steps>(
        &self,
        s: &mut S,
        (gl, passes): (&Row<'_>, &crate::ast::Passes),
        (blocks, bounds, depth): (&super::ModulePrefix, &antt_text::copy::LevelBounds, u32),
    ) -> Result<Option<Passed>, GlobalId> {
        use super::termmap::{at_levels, instantiate};
        use antt_terms::level::{Level, LevelParam};
        use antt_terms::syntax::{Ix, Tm};
        use antt_text::show::Step;
        let (ts, mut so_far) = (self.terms(), None::<Passed>);
        // (a host may pass a parameter without its bound)
        for step in crate::ast::over_bounds(passes, bounds).fewest() {
            let line = match step {
                Step::Levels(these) => {
                    let these = crate::ast::Passes::new(these.clone());
                    let given = so_far.map(|it| it.0.into_iter().map(Some).collect());
                    let these = given.map_or(these.clone(), |given| {
                        these.at((0, 0), &crate::ast::Passes::new(given))
                    });
                    let Some(levels) = these.levels().iter().cloned().collect() else {
                        return Ok(None);
                    };
                    so_far = Some((levels, Vec::new()));
                    continue;
                }
                Step::Terms(line) => GlobalId(*line),
                Step::Let(_, row) => return Err(GlobalId(*row)),
                // (a module with such names declares nothing)
                Step::Same => return Ok(None),
            };
            let row = self.row(line);
            // (the nearest line stands in blocks around the place, or in none)
            let (levels, mut terms) = so_far.unwrap_or_else(|| {
                let (levels, terms) = row.module.shared_with(blocks).unwrap_or((0, 0));
                let variable = |k| ts.add(Tm::Var(Ix(depth - 1 - k)));
                (
                    Vec::from_iter((0..levels).map(|k| Level::param(LevelParam(k), 0))),
                    Vec::from_iter((0..terms.min(depth)).map(variable)),
                )
            });
            let body = match row.kernel {
                KernelRef::Def(d) => self.def_body_read(d).and_then(|body| body.term()),
                _ => None,
            };
            let body = body.ok_or(line)?;
            let count = row.module.parameters();
            let small = |it: &&[Level]| it.iter().all(Level::is_small);
            let Some(levels) = levels.get(..row.level_names.len()).filter(small) else {
                return Ok(None);
            };
            let missing = terms.len() < count as usize;
            if missing && !matches!(passes.steps(), [Step::Terms(_)]) {
                return Ok(None);
            }
            let Some(mut body) = self.line_body(body, count, terms.len() as u32) else {
                return if missing { Ok(None) } else { Err(line) };
            };
            // Only unused innermost slots are missing. Keep outer indices stable.
            if missing {
                terms.resize(count as usize, ts.add(Tm::Prf));
            }
            let terms = &terms[..count as usize];
            // TODO: along a written path of modules, and through sets of sets, terms that name two of the step before still double
            let mut given = Vec::new();
            while let Tm::App(f, u) = ts.get(body) {
                let u = at_levels(ts, s, u, levels);
                given.push(instantiate(ts, s, u, terms));
                body = f;
            }
            given.reverse();
            let Tm::Def(_, at) = ts.get(at_levels(ts, s, body, levels)) else {
                return Err(line);
            };
            let at = (0..at.len()).map(|k| ts.level_arg(at, k));
            so_far = Some((at.collect(), given));
        }
        let mut passed = so_far.filter(|it| {
            let (levels, terms) = (it.0.len() as u32, it.1.len() as u32);
            (gl.module.lines_may_give())
                .any(|may| may.0 == levels && (!passes.gives_terms() || may.1 == terms))
        });
        // (a join that is too large is refused where the levels are used)
        if let Some(it) = &mut passed {
            _ = antt_text::copy::at_their_bounds(gl.level_bounds, &mut it.0);
        }
        Ok(passed)
    }

    /// How many parameters of the blocks of `gl` the lines give, if they give terms.
    pub(crate) fn terms_given(&self, gl: &Row<'_>, passes: &crate::ast::Passes) -> Option<u32> {
        use antt_terms::syntax::Tm;
        use antt_text::show::Step;
        passes.gives_terms().then_some(())?;
        let mut may = gl.module.lines_may_give().map(|it| it.1);
        let least = may.next().unwrap_or(0);
        let listed = |line| {
            let KernelRef::Def(d) = self.row(GlobalId(line)).kernel else {
                return None;
            };
            let (ts, mut body, mut terms) = (self.terms(), self.def_body_read(d)?.term()?, 0);
            loop {
                match ts.get(body) {
                    Tm::Lam(_, t) | Tm::ILam(_, t) | Tm::CLam(_, t) if terms == 0 => body = t,
                    Tm::App(f, _) => (body, terms) = (f, terms + 1),
                    _ => return Some(terms),
                }
            }
        };
        Some(match *passes.fewest() {
            [.., Step::Terms(line)] if may.any(|it| it != least) => listed(line).unwrap_or(least),
            [Step::Let(_, row)] => self.row(GlobalId(row)).module.parameters(),
            _ => least,
        })
    }

    /// How many of a context's first entries the terms of [`Self::passed`] may name: the parameters of the blocks in which the nearest line stands.
    pub(crate) fn passed_over(&self, passes: &crate::ast::Passes) -> u32 {
        match passes.fewest().first() {
            Some(antt_text::show::Step::Terms(line)) => {
                self.row(GlobalId(*line)).module.parameters()
            }
            _ => 0,
        }
    }

    /// A look-up goes through the instances in scope.
    pub(crate) fn instances_are_read(&self, read: crate::records::Read) {
        self.rec.instances(read);
    }

    /// The code behind a tactic's row, by the number that the row holds. It lists nothing: whoever has the number has looked
    /// at the row, whose hash holds what stands for the code ([`Table::enter_tactic`]).
    pub fn tactic(&self, number: u32) -> std::sync::Arc<dyn crate::tactic::Tactic> {
        std::sync::Arc::clone(self.table.tactic(number))
    }

    /// What the row stands for in the kernel: which item, of what kind, or that it was not admitted.
    #[track_caller]
    pub fn kernel_of(&self, g: GlobalId) -> KernelRef {
        self.row(g).kernel
    }

    /// The first row, in table order, that stands for one of `wanted` in the kernel; the look at it is
    /// noted as [`Seen::row`]'s is. A MISS tells the caller something too (that a data type has no third
    /// constructor, say), so it lists an interface read of each declaration that `wanted` points into.
    /// (Pass the forms of ONE item: on a hit the other forms' misses list nothing.)
    #[track_caller]
    pub fn row_of_kernel(&self, wanted: &[KernelRef]) -> Option<Row<'a>> {
        self.number_of_the_row(wanted).map(|g| self.row(g))
    }

    /// [`Seen::row_of_kernel`], by its number.
    #[track_caller]
    pub(crate) fn number_of_the_row(&self, wanted: &[KernelRef]) -> Option<GlobalId> {
        let Some((id, _)) = self.table.row_that_is(wanted) else {
            for w in wanted {
                match *w {
                    KernelRef::Def(d) | KernelRef::Sealed(d) | KernelRef::Field(d) => {
                        let _ = self.def_read(d);
                    }
                    KernelRef::Sort(s) => drop(self.data_read(s.data)),
                    KernelRef::Con(c) => drop(self.data_read(c.data)),
                    KernelRef::Record(r) => drop(self.record_read(r)),
                    KernelRef::Set | KernelRef::Tactic(_) | KernelRef::Unadmitted => {}
                    KernelRef::Waiting(_) => unreachable!("asked for an item that is in hand"),
                }
            }
            return None;
        };
        self.rec.looked_at(id);
        Some(id)
    }

    /// [`Seen::field_is_hidden`] of the field so labeled.
    pub(crate) fn label_is_hidden(&self, id: RecordId, label: antt_terms::syntax::Name) -> bool {
        let fields = self.record_read(id).expect("admitted").fields;
        (0..fields.len())
            .any(|k| self.terms().field(fields, k).0 == label && self.field_is_hidden(id, k))
    }

    /// [`super::shows::Elab::field_is_hidden`].
    pub(crate) fn field_is_hidden(&self, id: RecordId, k: usize) -> bool {
        let field = (self.field_row(id, k as u32)).expect("a record in view has its fields' rows");
        let crate::scope::GlobalKind::Field {
            record,
            public: false,
            ..
        } = self.row(field).kind
        else {
            return false;
        };
        !self.is_at_the_home_of(id, record)
    }

    /// Whether the module being checked is that of the record `id`, whose row is `record`, or below it.
    fn is_at_the_home_of(&self, id: RecordId, record: GlobalId) -> bool {
        let (whole, own) = (self.record_read(id), self.row(record));
        whole.is_some_and(|decl| super::at_home(&decl.name, own.name, self.prefix()))
    }

    /// If the declared record `id` opens its field `k`: whether the text being checked looks through that. Notes a look at the field's row.
    pub fn field_is_opened(&self, id: RecordId, k: usize) -> Option<bool> {
        match self.row(self.field_row(id, k as u32)?).kind {
            crate::scope::GlobalKind::Field { record, opened, .. } => {
                opened.map(|public| public || self.is_at_the_home_of(id, record))
            }
            _ => None,
        }
    }

    /// What the `open` line under the field `k` of `id` lists ([`super::Global::lends`]).
    pub fn lends(&self, id: RecordId, k: usize) -> &'a [super::Listed] {
        (self.field_row(id, k as u32)).map_or(&[], |field| self.row(field).lends)
    }

    /// Whether the text being checked looks through the field `k` of `id`: for the label `wanted` under its own name, or with none for every name.
    pub fn looks_through(&self, id: RecordId, k: usize, wanted: Option<&str>) -> bool {
        self.field_is_opened(id, k) == Some(true) && {
            let only = self.lends(id, k);
            only.is_empty()
                || (only.iter()).any(|l| Some(&*l.name) == wanted && l.way == [&*l.name])
        }
    }

    /// The table id of a record's `k`-th field (its projection function `R.f`); `None` if it has no such
    /// field. Lists an interface read of the record, whose hash covers its fields. For the row itself:
    /// [`Seen::row`].
    pub fn field_row(&self, record: RecordId, k: u32) -> Option<GlobalId> {
        self.record_read(record)?;
        (self.table).listed_by_now(*self.table.field((record, k))?)
    }

    /// The directory of all admitted data declarations: of any data type, its
    /// constructors and their fields. Each question notes a look at the row that it asks about or finds,
    /// as [`Seen::row`] does; asked by a KERNEL id, a miss notes one at the row of the data type that the
    /// id points into.
    ///
    /// # Panics
    /// As `TableData::new` does.
    pub fn directory(&self) -> crate::directory::TableData<'a> {
        crate::directory::TableData::new(self.table, self.rec)
    }

    /// `Globals::data`, listing a read of the declaration's INTERFACE (crate::incr:
    /// `Globals::data/record/def` are not the evaluator's RECORDED accessors, so a task's own trace
    /// does not see these reads).
    pub fn data_read(&self, id: DataId) -> Option<&'a antt_terms::data::DataDecl> {
        self.items().data_read(id)
    }

    /// `Globals::record`, listing an interface read (as [`Seen::data_read`]).
    pub fn record_read(&self, id: RecordId) -> Option<&'a antt_terms::record::RecordDecl> {
        self.items().record_read(id)
    }

    /// A definition's interface, listing an INTERFACE read.
    pub fn def_read(&self, id: DefId) -> Option<DefIface<'a>> {
        self.items().def_read(id)
    }

    /// [`Self::def_read`], if `id` is the constant of an `unfold … in`. No read otherwise: a name alone, of an item in a term or value that the task has in hand.
    pub(crate) fn form_read(&self, id: DefId) -> Option<DefIface<'a>> {
        (self.globals.def(id)).filter(|it| antt_text::names::names_a_form(&it.name))?;
        self.def_read(id)
    }

    /// The definition of that name. No read: the name is to come from a print that shows the definition, or from a symbol that the task has read, which enters a session with its definitions.
    pub(crate) fn definition_met(&self, whole: &str) -> Option<DefId> {
        self.globals.lookup(whole)
    }

    /// The declared name of `id`, if that is a definition that was admitted without its body, since it or its `mutual` block has holes
    /// ([`crate::elab::Shared::assumed`]). Lists a BODY read whatever the answer, since a yes changes when the holes are filled and a no when a hole is put in. `None` for an axiom,
    /// which its row tells from a hole.
    pub(crate) fn stands_by_its_signature(&self, id: DefId) -> Option<&'a str> {
        self.def_body_read(id)?;
        let (_, name) = self.table.assumed_as(id.0)?;
        (!(self.is_an_axiom(id) || self.table.is_an_axiom(id.0))).then_some(name)
    }

    /// If this is a read of the body of a definition that has none: a look at its row.
    pub(crate) fn tells_a_hole_from_an_axiom(&self, read: &antt_terms::trace::Read) {
        use antt_terms::{globals::ItemRef, trace::ReadKind};
        if let (ReadKind::Body, ItemRef::Def(d)) = (read.kind, read.item())
            && self.table.assumed_as(d.0).is_some()
        {
            self.is_an_axiom(d);
        }
    }

    /// Whether `id` stands by its signature since it was refused. (No read: only the words of a refusal hang on it.)
    pub(crate) fn stands_in_refused(&self, id: DefId) -> bool {
        (self.table.assumed_as(id.0)).is_some_and(|(prefix, name)| {
            let whole = format!("{}{name}", prefix.as_deref().unwrap_or_default());
            self.table.refused_bodies().contains(&whole)
        })
    }

    /// Whether a definition of this module, or of one that it reaches, stands by its signature ([`Self::stands_by_its_signature`]): in a run with no holes, none does. No read is
    /// listed. Whoever goes on to name one asks of that one, which lists the read; and a comparison can only be stuck on one whose body it has asked for.
    pub(crate) fn something_stands_by_its_signature(&self) -> bool {
        let own_alone = self.table.reaches_a_hole == Some(false);
        (self.table.all_assumed()).any(|(d, (prefix, _))| {
            !self.table.is_an_axiom(*d)
                && self
                    .table
                    .had_come(antt_terms::globals::ItemRef::Def(DefId(*d)))
                && (!own_alone || prefix.as_deref() == Some(&*self.table.home.prefix))
        })
    }

    /// Whether `id` is an axiom: its row says so ([`crate::elab::Global::axiom`]). Notes a look at the row, whose hash pins the answer either way.
    /// (No hash of the kernel's item would: an `abbrev` that becomes an axiom keeps its interface, and a declaration with holes that becomes one
    /// keeps its body's hash too.) A definition with no row is none.
    pub(crate) fn is_an_axiom(&self, id: DefId) -> bool {
        (self.table.row_of_definition(id)).is_some_and(|g| self.row(g).axiom)
    }

    /// The module that declares `id`, and its own name. Of a definition with no row: no module, and its whole name.
    pub(crate) fn where_a_definition_is_declared(&self, id: DefId) -> (String, String) {
        let whole = self.def_read(id).expect("admitted").name;
        let own = (self.table.row_of_definition(id)).map(|g| self.row(g).name);
        match own.and_then(|own| Some((whole.strip_suffix(own)?, own))) {
            Some((home, own)) => (home.trim_end_matches('.').to_string(), own.to_string()),
            None => (String::new(), whole.to_string()),
        }
    }

    /// A definition's body, listing a BODY read (and the interface's).
    pub fn def_body_read(&self, id: DefId) -> Option<&'a antt_terms::globals::DefBody> {
        let d = self.globals.def(id)?;
        let hashes = || self.table.hashes(self.globals);
        let iface_hash = || hashes().iface_hash(id).expect(HELD);
        let body_hash = || hashes().body_hash(id).expect(HELD);
        self.rec.item(&d.name, ReadKind::Iface, iface_hash);
        self.rec.item(&d.name, ReadKind::Body, body_hash);
        // (looked at again: a body that has come since is the one that was hashed)
        Some(&self.globals.def(id)?.body)
    }

    /// Whether `whole` is a data type's name followed by `then`, which no text can declare. No read: a data type is there before what is derived for it.
    pub(crate) fn is_a_data_types(&self, whole: &str, then: &str) -> bool {
        let named = (whole.strip_suffix(then)).and_then(|it| self.globals.lookup_data(it));
        matches!(named, Some(antt_terms::globals::DataName::Sort(_)))
    }

    /// Whether the body of `d`, with the parts that antt has made definitions of their own, holds a recursion: a case of an eliminator uses a hypothesis, or a data type's
    /// `rec_below` is called. `read`: the bodies that may be looked at. It gives up after `looks` nodes, which it counts down.
    pub(crate) fn recurses(
        &self,
        d: DefId,
        read: &crate::hash::Set<DefId>,
        looks: &std::cell::Cell<usize>,
    ) -> bool {
        use antt_terms::data::FieldKind;
        use antt_terms::syntax::{Ix, Tm};
        let (ts, mut found) = (self.terms(), false);
        let look = |n| looks.replace(looks.get().saturating_sub(n)) > 0;
        let body = |d| read.contains(&d).then(|| self.def_body_read(d)?.held())?;
        let names_its_variable = |t| {
            let (mut work, mut met) = (vec![(t, 0)], crate::hash::Set::<_>::default());
            while let Some((t, i)) = work.pop().filter(|_| look(1)) {
                if ts.get(t) == Tm::Var(Ix(i)) {
                    return true;
                }
                if met.insert((t, i)) {
                    ts.push_children_under(t, i, &mut work);
                }
            }
            false
        };
        let uses_a_hypothesis = |mut head: TmId, mut case: TmId| -> Option<()> {
            // (no further than 256 arguments, or a long spine would cost its square)
            let mut before = 0_usize;
            while let (Tm::App(f, _), ..256) = (ts.get(head), before) {
                (head, before) = (f, before + 1);
            }
            look(before);
            let Tm::Elim(of, _) = ts.get(head) else {
                return None;
            };
            let data = self.data_read(of.data)?;
            let k = before.checked_sub(data.params.len() + data.sorts.len())?;
            let con = data.cons.iter().find(|it| it.method_index as usize == k)?;
            let beneath = |t| match ts.get(t) {
                Tm::Lam(_, under) => Some(under),
                _ => None,
            };
            // (a case may be a definition of its own)
            let (shared, given) = spine_of(ts, case);
            look(given.len() + data.cons.len());
            if let Tm::Def(it, _) = ts.get(shared) {
                case = given.iter().try_fold(body(it)?, |t, _| beneath(t))?;
            }
            for kind in &con.kinds {
                case = beneath(case)?;
                if let FieldKind::Rec { .. } = kind {
                    case = beneath(case)?;
                    if names_its_variable(case) {
                        return Some(());
                    }
                }
            }
            None
        };
        let (mut parts, mut met) = (vec![d], crate::hash::Set::<_>::from_iter([d]));
        while let Some(part) = parts.pop().filter(|_| !found && look(1)) {
            ts.for_each_reachable(body(part).as_slice(), |_, node| match node {
                _ if found || !look(1) => {}
                Tm::App(f, case) => found = uses_a_hypothesis(f, case).is_some(),
                Tm::Def(e, _) if read.contains(&e) && met.insert(e) => {
                    let name = self.def_read(e).map_or("", |it| it.name);
                    found = self.is_a_data_types(name, ".rec_below");
                    parts.extend(is_a_part(name).then_some(e));
                }
                _ => {}
            });
        }
        found
    }

    /// A definition's body, listing a BODY read and no other: for whoever looks at the body and at nothing of the interface. (Of a definition that
    /// has no body, a sealed one above all, such a read holds for as long as it has none: it does not go by what is sealed.)
    pub fn def_body_alone_read(&self, id: DefId) -> Option<&'a antt_terms::globals::DefBody> {
        let d = self.globals.def(id)?;
        let body_hash = || self.table.hashes(self.globals).body_hash(id).expect(HELD);
        self.rec.item(&d.name, ReadKind::Body, body_hash);
        // (looked at again: a body that has come since is the one that was hashed)
        Some(&self.globals.def(id)?.body)
    }

    /// The derived-definition table entry of sort `s` (`Table::derived`). Lists an interface read of its declaration, and notes a look at the SORT's row, as
    /// [`Seen::row`] does, whether or not there is an entry. The row's hash covers each field of the entry, and tells a missing entry from a present one
    /// (`crate::incr::row`). The declaration's hash does neither: which positions count as dependent goes by conversion, which unfolds
    /// `abbrev`s that the declaration only names, and an entry whose definitions were refused at a limit is missing.
    pub fn derived_read(&self, s: SortRef) -> Option<derived::SortDerived> {
        self.data_read(s.data)?;
        if let Some(row) = (self.table).row_of_item(antt_text::copy::Referent::Sort(s)) {
            self.rec.looked_at(row);
        }
        self.table.derived_for_sort((s.data.0, s.sort)).cloned()
    }

    /// Whether a kernel item of exactly that name exists; the question is listed with its answer.
    pub fn name_taken(&self, name: &str) -> bool {
        self.rec.name_taken((self.table, self.globals), name)
    }

    /// The whole name of the module's own item that `name` can mean at the place: of the nearest named block around it that has one, else of the module. Each question is listed.
    pub(crate) fn own_item_named(&self, name: &str) -> Option<String> {
        let home = Some(&self.table.home).filter(|it| !it.prefix.is_empty())?;
        let all = home.ways.paths_around();
        (all.map(|path| format!("{}{path}{name}", home.prefix))).find(|it| self.name_taken(it))
    }

    /// [`Table::bound_in_the_group`]. No read is listed: the answer follows from the group's own text and the blocks around it, which are in the record's key.
    pub(crate) fn the_group_binds(&self, name: &str) -> bool {
        self.table.bound_in_the_group(name)
    }

    /// Whether the group binds `name`, or a pattern of it has that label: no name that the display makes is spelled so.
    pub(crate) fn the_group_binds_or_labels(&self, name: &str) -> bool {
        (self.table).the_group_binds(|all| all.names.contains(name) || all.labels.contains(name))
    }

    /// Whether, somewhere in the declaration at `place`, the bare name `name` means something of the declaration's own: a variable that its group
    /// binds anywhere ([`Table::bound_in_the_group`]), the declaration in hand, a constructor of it or a sibling of its `mutual` block, a `where`-bound function, or a
    /// field that an `open` line above it brings, or an operator of the blocks around it. No read is listed: all of it follows from the group's own text, the blocks around it and
    /// the `open` lines above it, which are in the record's key.
    pub(crate) fn means_something_of_the_declaration(
        &self,
        place: &super::Place,
        name: &str,
    ) -> bool {
        self.table.bound_in_the_group(name)
            || place.declared.iter().any(|d| **d == *name)
            || place.where_names.iter().any(|w| **w == *name)
            || (place.opened.iter().flat_map(|o| o.spellings())).any(|it| it == name)
    }

    /// Whether something nearer than the libraries is spelled `name` where a text of the declaration at `place` is shown, so that a whole
    /// name that begins so is hidden there, and is written behind `package.`: something of the declaration's own, an item of the
    /// module's, a name that the header brings, or a name of the prelude's, tactics included. The questions about the module and the header are listed
    /// with their answers. The prelude is compiled into antt: no read.
    pub(crate) fn hides_a_library(&self, place: &super::Place, name: &str) -> bool {
        let nearer = |name: &str| {
            self.means_something_of_the_declaration(place, name)
            || super::own_item_named(*self, name)
            // (the header's list always has `Prim`, the prelude's own qualifier, which hides nothing: an item that is brought under that word does, and a child)
            || match name == crate::session::PRIM_MODULE_NAME {
                true => [Of::AsAName, Of::AChild].iter().any(|of| self.header_says(*of, name)),
                false => self.header_brings(name),
            }
            || self.the_prelude_has(name)
            || crate::tactic::is_the_preludes(name)
            // (a line among named blocks may have brought it)
            || (self.table.home.ways.has_blocks() && self.header_says(Of::Declared, name))
        };
        nearer(name)
    }

    /// Whether the bare `name` of a definition is read otherwise before a dot in the declaration at `place`: it is being declared there, or a module has it too. The question
    /// about the module is listed with its answer.
    pub(crate) fn is_no_value_before_a_dot(&self, place: &super::Place, name: &str) -> bool {
        let a_module = |o: &crate::scope::OpenedHere| {
            o.name == name && matches!(o.head, crate::scope::OpenedFrom::UsedBehind(_))
        };
        (place.declared.iter().chain(place.where_names.iter())).any(|d| **d == *name)
            || place.opened.iter().any(a_module)
            || self.header_says(Of::AModule, name)
    }

    /// Whether the prelude, which is open in every file, has an item `name`. The prelude is compiled into antt: no read.
    pub fn the_prelude_has(&self, name: &str) -> bool {
        self.globals.name_taken(&format!("Prim.{name}"))
    }

    /// Whether a `use` line of the file's header brings `spelling`, or a declaration at or above the group in hand declares it, or it is the prelude's and the file declares it anywhere
    /// ([`Of::Brings`]); the question is listed with its answer.
    pub fn header_brings(&self, spelling: &str) -> bool {
        self.header_says(Of::Brings, spelling)
    }

    /// [`Table::header_says`]; the question is listed with its answer.
    pub fn header_says(&self, of: Of, word: &str) -> bool {
        self.rec.header_says_to_show(self.table, of, word)
    }

    /// Whether `name` is a part of the name of an operator that a `use` line of the file's header brings, that a declaration at or above the group in
    /// hand declares, or that the group binds in its own text: `x` under `◌x◌`. No binder can be written so. The question is listed with its
    /// answer. Or of one of the prelude's operators, which are in
    /// scope in every text: an item can be declared `¬`, and is then written `(¬)`. The prelude is compiled into antt: no read.
    pub fn names_a_part_of_an_operator(&self, name: &str) -> bool {
        super::PARTS_OF_THE_PRELUDES_OPERATORS.contains(&name) || self.header_says(Of::APart, name)
    }

    /// [`Self::names_a_part_of_an_operator`], or of an operator that an `open` line above the declaration at `place` brought, or that one of its `where` blocks
    /// declares. (Those lines and blocks are in the record's key: no read.)
    pub(crate) fn names_a_part_at(&self, place: &super::Place, name: &str) -> bool {
        self.names_a_part_of_an_operator(name)
            || a_part_among(place.opened.iter().filter_map(|o| o.spelling()), name)
            || a_part_among(place.where_names.iter().map(|w| &**w), name)
    }

    /// Whether `word`, a name of the prelude that antt writes bare, means something else in the module that is being checked: an item of its own,
    /// or one that a `use` line brings (`Copier::knowing_what_hides_the_prelude`). It also says yes where no header was read, but of `Path` and `cap`, the words of two forms, which were always bare there.
    /// What a "no" hangs on is listed as read. `blocks`: the `module _` blocks around the place for which the word is written; none for the file's top level.
    pub(crate) fn another_is_meant(&self, blocks: &super::ModulePrefix, word: &str) -> bool {
        match word {
            "Path" => self.another_path_is_meant(blocks),
            _ => {
                self.header_says(Of::InAPattern, word) | super::own_item_named(*self, word)
                    // (a header that was read has `Prim`)
                    || (word != "cap" && !self.header_brings(crate::session::PRIM_MODULE_NAME))
            }
        }
    }

    /// Whether the bare word `Path`, by which antt writes a type of paths that the kernel holds unfolded, means something else in the module
    /// that is being checked: an item of its own, or one that a `use` line brings (`Copier::knowing_what_hides_the_prelude`). Not a
    /// definition with no implicit position that unfolds everywhere to that very type, at whatever level, as a library's own `Path` does: the text then
    /// means the same. (One at a fixed level, `(A : Type 0) → …`, takes no type of another level, so it counts as something else.) But in a group
    /// that binds the word somewhere, whatever the header brings under it counts as something else, a library's own `Path` too: for the length
    /// of such a group the header's ways hold no start for the word, so what it denotes is not looked at. The print is then longer than it
    /// need be, and reads back.
    ///
    /// The word is judged at the place, inside `blocks`. A `Path` that was declared under some of them stands there at their own parameters and level parameters (spec
    /// §4.12): inside `module _ {ℓ} (A : Type ℓ)`, `abbrev Path : A → A → Type ℓ` takes no type. So if those blocks have any, it counts as something else there. What
    /// it would be without those parameters is not looked at. That "yes" lists the definition's row.
    ///
    /// What a "no" hangs on is listed as read: that the module has no such item and the header brings none; or the definition's row, its
    /// interface and its body, and of an imported one how the header lets it be written. A "yes" for what is no definition lists that item's declaration. A
    /// "yes" where the header's ways hold no start of the word for one item lists just that, whatever the cause ([`Of::AsOneItem`]).
    fn another_path_is_meant(&self, blocks: &super::ModulePrefix) -> bool {
        use antt_text::copy::Referent;
        let (word, home) = ("Path", &self.table.home);
        let whole: std::sync::Arc<str> = if let Some(own) = self.own_item_named(word) {
            own.into()
        // (Also where the group binds the word somewhere: outside that binder the header's item is meant, and under it the copier sees the variable.)
        } else if self.header_says(Of::InAPattern, word) {
            let brings = |start: &&antt_text::show::Start| !start.module && *start.text == *word;
            // (That question says yes with or without what took the word, so that the ways hold no start is a read of its own, [`Of::AsOneItem`],
            // whose doc lists the causes. Where they hold one, how the header lets its item be written is listed below, which goes by the ways too.)
            let Some(start) = home.ways.starts().find(brings) else {
                _ = self.header_says(Of::AsOneItem, word);
                return true;
            };
            self.written(&start.node);
            start.node.clone()
        } else {
            return false;
        };
        let Some(d) = self.definition_or_a_read_of_what_is(&whole) else {
            return true;
        };
        let at_the_blocks_own = (self.table.row_in_a_block(KernelRef::Def(d)))
            .and_then(|g| self.row(g).module.shared_with(blocks))
            .is_some_and(|shared| shared != (0, 0));
        if at_the_blocks_own {
            return true;
        }
        // (the kernel's λ has no mark for an implicit position: the row has)
        let explicit = (self.telescopes_read())(Referent::Def(d)).is_none();
        let at_any_level = self.def_read(d).is_some_and(|d| {
            antt_text::copy::takes_a_type_at_any_level(self.terms(), d.level_params, d.ty)
        });
        !(explicit
            && at_any_level
            && (self.def_body_read(d).and_then(|body| body.term()))
                .is_some_and(|body| antt_text::copy::is_the_type_of_paths(self.terms(), body)))
    }

    pub(crate) fn holds_the_clauses_of(&self, d: DefId) -> Option<DefId> {
        let name = Made::Clauses.below(self.def_read(d)?.name);
        self.name_taken(&name).then_some(())?;
        self.definition_or_a_read_of_what_is(&name)
    }

    /// The definition named `whole`, a name that is known to be taken. If a data type, a record or a constructor has the name, the interface
    /// of its declaration is listed as read, so that the question is put again once a definition has the name.
    #[expect(
        clippy::disallowed_methods,
        reason = "the caller lists that the name is taken, or how the header lets it be written; whatever has it is listed as read, here or by the caller"
    )]
    fn definition_or_a_read_of_what_is(&self, whole: &str) -> Option<DefId> {
        use antt_terms::globals::DataName;
        let found = self.table.lookup(self.globals, whole);
        if found.is_none() {
            let a_type = self.table.lookup_data(self.globals, whole);
            // (a record that has entered is not missed)
            if !matches!(a_type, Some(DataName::Record(_))) {
                self.table.was_not_found(whole);
            }
            match a_type {
                Some(DataName::Sort(sort)) => _ = self.data_read(sort.data),
                Some(DataName::Record(record)) => _ = self.record_read(record),
                None => (self.globals.cons_named(whole).iter())
                    .filter(|c| {
                        self.table
                            .had_come(antt_terms::globals::ItemRef::Data(c.data))
                    })
                    .for_each(|c| _ = self.data_read(c.data)),
            }
        }
        found
    }

    /// The data types of this module, of those that have come so far, that have a constructor `name`, by their whole names. Which they are is listed as read.
    #[expect(
        clippy::disallowed_methods,
        reason = "whether there is one, who shares its name, and each declaration are listed as read"
    )]
    pub(crate) fn types_with_the_constructor(&self, name: &str) -> Vec<std::sync::Arc<str>> {
        let all = (self.own_item_named(name)).map(|whole| self.globals.cons_named(&whole));
        let had = |c: &&antt_terms::syntax::ConRef| {
            (self.table).had_come(antt_terms::globals::ItemRef::Data(c.data))
        };
        let its_type = |c: &antt_terms::syntax::ConRef| {
            self.con_shares_its_name(*c);
            let data = self.data_read(c.data)?;
            Some(
                data.sorts[data.cons[c.con as usize].sort as usize]
                    .name
                    .clone(),
            )
        };
        (all.iter().flat_map(|all| all.iter()).filter(had))
            .filter_map(its_type)
            .collect()
    }

    /// [`Table::patterns_by_name`]. No read.
    #[expect(
        clippy::disallowed_methods,
        reason = "only the proposal of a missing case asks; no record keeps that refusal, and a line only while all that its module reaches is unchanged"
    )]
    pub(crate) fn patterns_by_name(&self) -> Vec<(String, GlobalId)> {
        self.table.patterns_by_name(self.globals)
    }

    /// `t` was printed into the group's report: lists, for each constructor that it mentions, who else
    /// has a constructor of that name, and a read of its declaration ([`Recorder::printed`]); and, for each item of another
    /// module that it mentions, how the file's header lets it be written: by a name that a line brings it under, behind a qualifier, or whole
    /// ([`Seen::written`]). Call it beside each print.
    pub fn printed(&self, t: TmId) {
        let hashes = self.table.hashes(self.globals);
        self.rec.printed(hashes, self.globals, &self.table.home, t);
    }

    /// Whether another constructor can be written as `c` is here: one of `c`'s whole name ([`Recorder::shares_its_name`]), or one with which it shares its name in this file ([`Self::shares_with_the_header`]). The answer is listed as read.
    pub(crate) fn con_shares_its_name(&self, c: antt_terms::syntax::ConRef) -> bool {
        self.rec.shares_its_name(self.globals, c)
            || (self.data_read(c.data)).is_some_and(|d| self.shares_with_the_header(&d.con(c).name))
    }

    /// [`antt_text::show::Home::shares_with_the_header`] of the constructor `name`. The answer is listed as read.
    pub(crate) fn shares_with_the_header(&self, name: &str) -> bool {
        self.rec.constructor_written(&self.table.home, name);
        self.table.home.shares_with_the_header(name)
    }

    /// `name` as [`antt_text::show::Home::written`] gives it. The question how the file's
    /// header lets it be written is listed with its answer, where that can change ([`Recorder::written`]).
    pub fn written<'n>(&self, name: &'n str) -> &'n str
    where
        'a: 'n,
    {
        self.rec.written(&self.table.home, name)
    }

    /// The whole name of the own item `name`, if a host's term of this group means something else by `name`. The question is listed as for [`Seen::written`].
    pub(crate) fn whole_where_taken(&self, name: &str) -> Option<String> {
        let home = &self.table.home;
        let whole = (home.ways.bear_on_own_items()).then(|| format!("{}{name}", home.prefix))?;
        let written = self.written(&whole);
        (written != name && written != antt_text::names::bare(name)).then_some(whole)
    }

    /// The ways to write `name` in this module other than its whole name, the best first ([`antt_text::show::Home::texts`]). The same question is
    /// listed as for [`Seen::written`], and its answer holds every way: so whoever goes through the texts needs no read of their own.
    pub fn texts<'n>(&self, name: &'n str) -> impl Iterator<Item = &'n str> + use<'n>
    where
        'a: 'n,
    {
        self.rec.written(&self.table.home, name);
        let (home, none): (&'n antt_text::show::Home, _) = (&self.table.home, self.has_no_names());
        home.texts(name).filter(move |_| !none)
    }

    /// [`antt_text::show::Home::texts_before_a_constructor`], with the question listed as for [`Seen::texts`].
    pub(crate) fn texts_before_a_constructor(
        &self,
        name: &str,
    ) -> impl Iterator<Item = &'a str> + use<'a> {
        self.rec.written(&self.table.home, name);
        let (home, none): (&'a antt_text::show::Home, _) = (&self.table.home, self.has_no_names());
        home.texts_before_a_constructor(name).filter(move |_| !none)
    }

    /// A name for `item` that a line in force at `place` has brought, and that nothing of the declaration hides.
    pub(crate) fn by_a_line(
        &self,
        place: &Place,
        item: antt_text::copy::Referent,
    ) -> Option<std::sync::Arc<str>> {
        let names = self.used_at(place)(item);
        (names.into_iter().map(|it| it.name)).find(|it| self.is_free_at(place, it))
    }

    /// A name for the definition `d`, of the whole name `whole`, that a line brought with exactly `passes`, and that nothing of the declaration hides.
    pub(crate) fn by_a_line_that_passes(
        &self,
        place: &Place,
        (d, whole): (DefId, &str),
        passes: &crate::ast::Passes,
    ) -> Option<std::sync::Arc<str>> {
        let home = &self.table.home;
        self.rec.written(home, whole);
        let of_the_header = home.ways.at_levels_to(whole);
        let of_the_header = of_the_header.map(|it| (it.0.text.clone(), it.1.clone()));
        let late = self.used_at(place)(antt_text::copy::Referent::Def(d)).into_iter();
        (of_the_header.chain(late.map(|it| (it.name, it.passes))))
            .find(|it| it.1 == *passes && self.is_free_at(place, &it.0))
            .map(|it| it.0)
    }

    fn is_free_at(&self, place: &Place, text: &str) -> bool {
        let first = antt_text::show::first_name(text);
        let mut declared = place.declared.iter().chain(place.where_names.iter());
        !self.the_group_binds(first) && !declared.any(|name| **name == *first)
    }

    /// Whether a test's display has put every name out of reach.
    fn has_no_names(&self) -> bool {
        #[cfg(test)]
        if matches!(DISPLAY.get(), Display::Mute | Display::OutOfReach) {
            return !self.by_the_header_alone;
        }
        false
    }

    /// Every way to write `item`, whose whole name is `whole`, in this module otherwise than whole, the best first ([`antt_text::show::Home::ways_to`]); and the byte of
    /// `whole` at which the item's own name begins, if that matters. [`Seen::texts`] is asked with a name alone. This is asked with the item, so it also knows the ways that
    /// go down from a module's start: `Q.T.Below`, `Z.K.x`. The same question is listed as for [`Seen::written`], and the look at the item's row is noted.
    pub(crate) fn ways_to(
        &self,
        item: antt_text::copy::Referent,
        whole: &str,
    ) -> (Vec<antt_text::show::Spelling>, Option<u32>) {
        let home = &self.table.home;
        self.rec.written(home, whole);
        let own = (home.ways.leads_down())
            .then(|| self.own_name_begins(item, whole))
            .flatten();
        (home.ways_to(whole, own), own)
    }

    /// Whether the operator whose whole name is `whole`, and which is written `bare`, is sure to be read in operator form in a text of the declaration at `place`: it can be
    /// so used everywhere in this module ([`antt_text::show::Home::in_operator_form`]), and nothing of the declaration's own gets in the way. Otherwise there may be
    /// no fixity for it there, so only its prefix form is sure to be read. Something gets in the way if a `where`-bound function of the declaration is spelled
    /// `bare`, which then means that function and not the item, or if a `where`-bound function, a name that an `open` line or the `module _` blocks
    /// brought, or a variable that the declaration's group binds is an operator that has one of its parts: two operators that share a part are read together
    /// (spec §2.4, R2). The table does not say where a group binds a variable, so one that it binds anywhere counts. The
    /// question that is listed is [`Seen::written`]'s, whose answer holds the module's half; the rest is in the record's key.
    pub(crate) fn in_operator_form_at(
        &self,
        place: &super::Place,
        whole: &str,
        bare: &str,
    ) -> bool {
        let nearer = || {
            (place.where_names.iter().map(|w| &**w))
                .chain(place.opened.iter().filter_map(|o| o.spelling()))
        };
        // (a nearer name that is spelled `bare` has its parts too)
        let shared = |p| a_part_among(nearer(), p) || self.table.a_part_bound_in_the_group(p);
        if super::parts_of(bare).any(shared) {
            return false;
        }
        self.rec.written(&self.table.home, whole);
        self.table.home.in_operator_form(whole)
    }

    /// Something here depended on HOW MUCH was left before the limit `which` ([`Recorder::limit_felt`]): the
    /// group gets no record.
    pub fn limit_felt(&self, which: super::error::Limit) {
        self.rec.limit_felt(which);
    }

    /// [`Self::limit_felt`] of the limit that ended a pass outside a task ([`super::termmap::outside_a_task`], whose error names it).
    fn felt(&self, met: &antt_text::refusal::Refusal) {
        use super::error::Limit;
        self.limit_felt(met.limit.map_or(Limit::Stack, Limit::of));
    }

    /// The session's term arena. No read: of another declaration a term holds only the id, and what an
    /// id names is learned only from the methods above, which list the read. (The arena does hold the session's history: which names and nodes were
    /// written first. Nothing stops code from looking at that.)
    pub fn terms(&self) -> &'a Terms {
        self.globals.terms()
    }

    /// A task's step limit. No read. It is in every RECORD's key, by its exact value. A checked file states it, and serves that value alone
    /// (`crate::artifact::Header`, the `limits` lines). Whoever lets something that is admitted hang on how much of it is left calls [`Self::limit_felt`].
    pub fn max_steps(&self) -> u64 {
        self.globals.limits().max_steps
    }

    /// [`crate::session::CheckOptions::parts_of_the_goal`]. No read: it is in every record's key.
    pub(crate) fn parts_of_the_goal(&self) -> &[crate::session::WantedArgument] {
        &self.table.parts_of_the_goal
    }

    /// [`crate::session::CheckOptions::types_within`]. No read: a group of which types are recorded has no record.
    pub(crate) fn types_within(&self) -> Option<crate::span::Span> {
        self.table.types_within
    }

    /// [`crate::session::CheckOptions::computed_types`]. No read, as above.
    pub(crate) fn computed_types(&self) -> bool {
        self.table.computed_types
    }

    /// [`crate::session::CheckOptions::normal_form_of`]. No read, as above.
    pub(crate) fn normal_form_of(&self) -> Option<crate::session::TermAsked> {
        self.table.normal_form_of
    }

    /// Whether [`crate::session::CheckOptions::heads`] is given. No read: that is in every record's key.
    pub(crate) fn heads_are_wanted(&self) -> bool {
        self.table.heads.is_some()
    }

    /// If the host names `d`, or the `abbrev` whose twin it is ([`crate::session::CheckOptions::heads`]): that definition, and the places of its parameters that a call of `d` lacks.
    pub(crate) fn named_by_the_host(&self, d: DefId) -> Option<(DefId, Vec<u32>)> {
        let h = self.whose_twin(d).unwrap_or(d);
        (self.table.heads?)(&self.globals.def(h)?.name).then_some(())?;
        if h == d {
            return Some((d, Vec::new()));
        }
        let wrapper = super::twin::wrapper_of(self.terms(), self.def_body_read(h)?.term()?)?;
        let lacks = (0..wrapper.lambdas).filter(|p| !wrapper.kept.contains(p));
        (wrapper.twin == d).then(|| (h, lacks.collect()))
    }

    /// The holes of the text of the top-level group that is being admitted ([`Table::holes_of_the_group`]). No read: it is of the group's own text, which is in its key.
    pub(crate) fn holes_of_the_group(&self) -> super::meta::HolesOfTheText {
        self.table.holes_of_the_group.clone()
    }

    /// The stack that a task may use. No read, and it is in NO key: how much is left depends on
    /// the thread. Ask it only in order to refuse at the limit, since such a refusal is not kept, or say [`Self::limit_felt`].
    pub fn stack(&self) -> antt_terms::StackBudget {
        (self.callers_stack).unwrap_or_else(|| self.globals.limits().stack)
    }

    /// The ids of the built-in prelude's items that the elaborator builds terms from; `None` while the
    /// prelude itself is checked. No read: the prelude is compiled into antt, and the build is in
    /// every key.
    pub fn prim(&self) -> Option<crate::session::Prim> {
        self.table.prim
    }

    /// Which native extension a data type is bound to. No read: that is fixed by the build and by the
    /// extensions enabled, and every key holds both.
    pub fn native_bindings(&self) -> &'a antt_terms::native::NativeBindings {
        self.globals.native_bindings()
    }

    /// [`OfNatives`]. No read, as for [`Seen::native_bindings`]. The answer is kept once every name is found, and used while all its items are visible:
    /// the prelude admits them before there is a second hand, and an id is issued once.
    pub(crate) fn natives(&self) -> OfNatives {
        let (globals, kept) = (self.globals, &self.table.common.natives);
        if let Some((ops, proofs)) = kept.get()
            && ops.iter().all(|d| globals.def(*d).is_some())
            && proofs.iter().all(|it| globals.data(it.0).is_some())
        {
            return (ops.clone(), proofs.clone());
        }
        let found = (native_ops(globals), native_proof_fields(globals));
        let enabled = globals.natives();
        let scalars = || (enabled.iter()).filter_map(|(_, ext)| ext.scalar());
        let a_proof = |f: &&_| **f == antt_terms::native::Field::Proof;
        let proofs = scalars().flat_map(|it| it.shape().iter().flat_map(|con| con.iter()));
        if found.0.len() == scalars().map(|it| it.ops().len()).sum::<usize>()
            && found.1.len() == proofs.filter(a_proof).count()
        {
            _ = kept.set(found.clone());
        }
        found
    }

    /// A printer over everything the kernel has admitted, on the task's stack budget ([`Seen::stack`]).
    /// It lists NOTHING: it reads the names of the
    /// items that a term mentions, and whether two constructors share a name. Call [`Seen::printed`]
    /// beside each print whose text may land in the group's report; each use says that it does, or why
    /// it need not (crates/antt-elab/clippy.toml).
    pub fn printer(&self) -> antt_text::print::Printer<'a> {
        antt_text::print::Printer::of(self.globals, self.stack())
            .for_texts_of_at_most(crate::report::GOAL_CAP)
    }

    /// [`Seen::printer`] for a term that is copied out to be printed later: it reads the same, and the
    /// shape of each constructor's declaration (a closed number is copied as a numeral). It lists
    /// only some of what it reads, so it wants [`Seen::printed`] beside each copy, also one that is dropped when a later run admits the declaration.
    pub fn copier(&self) -> antt_text::copy::Copier<'a> {
        let seen = *self;
        let room = std::rc::Rc::new(Unfolded::default());
        let (cases, mut home) = (room.clone(), self.table.home.clone());
        if self.by_the_header_alone {
            home.mounts = Default::default();
        }
        antt_text::copy::Copier::of(self.globals, self.stack())
            .for_texts_of_at_most(crate::report::GOAL_CAP)
            .writing_names(crate::names::written)
            .at_home(home)
            .keeping_a_count(self.count(&room))
            .unfolding_what_cannot_be_named(Box::new(move |t| seen.stands_for(t, &room)))
            .writing_out_the_cases_that_cannot_be_named(Box::new(move |t| seen.cases_of(t, &cases)))
            .marking_what_cannot_be_written(Box::new(move |item, whole| {
                seen.private_elsewhere(item, whole)
            }))
            .knowing_where_own_names_begin(Box::new(move |item, whole| {
                seen.own_name_begins(item, whole)
            }))
            .knowing_what_gave_way(Box::new(move |d| seen.gave_way(d)))
            .knowing_what_lies_out_of_reach(Box::new(once_a_name(move |whole| {
                seen.out_of_reach(whole)
            })))
    }

    /// How the item of the whole name `whole` is written where no shorter text for it can be and no path leads from this module to its own
    /// (`Copier::knowing_what_lies_out_of_reach`). `None`: by its whole name. The answer is listed, in the read of how the item is
    /// written ([`Seen::written`]).
    pub(crate) fn out_of_reach(&self, whole: &str) -> Option<antt_text::show::Spelling> {
        if self.by_the_header_alone {
            return None;
        } else if self.has_no_names() {
            return Some(antt_text::show::Spelling::OutOfReach([].into()));
        }
        let asked = self.table.as_asked(self.globals, whole);
        let way = self.table.out_of_reach(&asked);
        self.rec.written(&self.table.home, whole);
        self.rec.written(&self.table.home, &asked);
        self.rec.out_of_reach(&asked, way.as_ref());
        // (the path may begin in a library that is mounted)
        match &way {
            Some(antt_text::show::Spelling::Through(path)) => _ = self.written(path),
            Some(antt_text::show::Spelling::OutOfReach(ways)) => {
                ways.iter().for_each(|it| _ = self.written(&it.path()));
            }
            _ => {}
        }
        way
    }

    /// [`Table::printing_a_goal`]. No read.
    pub(crate) fn printing_a_goal(&self, hole: crate::span::Span) -> super::PrintingAGoal<'a> {
        self.table.printing_a_goal(hole)
    }

    /// `Copier::supposing_use_lines`'s question: yes for an item that stands in another module under one name, which nothing in the file's text or scope spells and no other print has taken. Not for an instance,
    /// nor in a record with a line `open f use *`.
    fn with_a_use_line(
        &self,
        item: antt_text::copy::Referent,
        whole: &str,
        path: &str,
    ) -> Option<Option<antt_text::show::Fixity>> {
        let name = &whole[self.own_name_begins(item, whole)? as usize..];
        path.rsplit_once('.').filter(|(_, last)| *last == name)?;
        self.brought_by_a_line(item, whole, name, &|| {
            let passed_on = self.passed_on_here(whole, name);
            let path = passed_on.as_deref().unwrap_or(path);
            self.table.supposed().now().takes(path)
        })
    }

    /// `Copier::supposing_use_lines`'s third question: as the first, if the levels name no parameter but the first `here`, and no other print has the line give others. Not for an operator under another name.
    fn with_an_applied_line(
        &self,
        (item, whole): (antt_text::copy::Referent, &str),
        way: &antt_text::show::Applying,
        at: antt_text::copy::AtLevels<'_>,
        here: u32,
    ) -> Option<Option<antt_text::show::Fixity>> {
        let name = way.rest.rsplit('.').next()?;
        // (an operator's fixity is known under its own name alone)
        let known = !antt_text::atoms::has_a_hole(name) || whole.ends_with(&format!(".{name}"));
        let in_view = at.levels.iter().all(|l| l.params_below(here));
        (known && in_view).then_some(())?;
        let levels = Vec::from_iter(at.levels.iter().map(at.shown)).join(", ");
        let module = self.by_the_mounts(&way.module);
        self.brought_by_a_line(item, whole, name, &|| {
            (self.table.supposed()).applies((&module, &way.rest), &levels)
        })
    }

    /// The fixity under which a line brings `item` as `name`, if one may and it `takes` the name.
    fn brought_by_a_line(
        &self,
        item: antt_text::copy::Referent,
        whole: &str,
        name: &str,
        takes: &dyn Fn() -> bool,
    ) -> Option<Option<antt_text::show::Fixity>> {
        let a_word = |word: &str| self.header_says(Of::AWord, word);
        // (a line that brought an instance would add a candidate to every look-up)
        let an_instance = match item {
            antt_text::copy::Referent::Def(d) => self.table.row_of_definition(d),
            _ => None,
        }
        .is_some_and(|g| self.row(g).instance);
        let free = !an_instance
            && !whole.starts_with(&*self.table.home.prefix)
            && a_word("")
            && !self.table.the_group_binds(|all| all.by_a_star)
            && !antt_text::atoms::atoms(name).any(a_word)
            && takes();
        let fixity = self.table.fixity_of(whole);
        if free && antt_text::atoms::has_a_hole(name) {
            // (so that the answer is listed)
            self.header_says(Of::AFixity, &format!("{whole} {fixity:?}"));
        }
        free.then_some(fixity)
    }

    /// `Copier::supposing_use_lines`'s second question. The line gives its module the levels at which the item is first met, if no arguments can tell all its levels, and the module declares
    /// it or a host's table says that it passes it on at those ([`crate::passes::Row::gives_its_levels`]). They must name no parameter but the first `here`, those of this file's `module` line.
    fn passed_by_its_line(
        &self,
        item: antt_text::copy::Referent,
        whole: &str,
        at: antt_text::copy::AtLevels<'_>,
        here: u32,
    ) -> Option<usize> {
        let row = self.table.row_of_item(item).map(|g| self.row(g));
        let takes = row.map_or(0, |row| row.module.levels_of_its_module()) as usize;
        let Some(given) = at.levels.get(..takes).filter(|it| !it.is_empty()) else {
            return Some(0);
        };
        let met = (given.iter().all(|l| l.params_below(here)))
            .then(|| Vec::from_iter(given.iter().map(at.shown)).join(", "));
        #[expect(
            clippy::disallowed_methods,
            reason = "no read holds it: a kept goal may keep a line that has gone stale"
        )]
        let way = self.table.way_that_gives_its_levels(whole);
        let path = self.by_the_mounts(way.as_deref().unwrap_or(whole));
        let settled = self.table.supposed().is_settled(&path);
        let wanted = !settled && (at.always_written)();
        match self.table.supposed().gives(&path, met.as_deref(), wanted) {
            None => Some(0),
            Some(those) => those.then_some(takes),
        }
    }

    /// [`super::Supposing::settled`]. No read.
    pub(super) fn lines_settled(&self) -> usize {
        self.table.supposed().settled()
    }

    /// [`super::Supposing::unsettles`]. No read.
    pub(super) fn unsettles_lines(&self, from: usize) -> bool {
        self.table.supposed().unsettles(from)
    }

    /// The path to the item `whole`, whose own name is `name`, through a module of the header that passes it on ([`Of::PassedOn`]). `None`: there is no such module, or no path leads to it.
    /// The answer is listed as read.
    fn passed_on_here(&self, whole: &str, name: &str) -> Option<String> {
        #[expect(clippy::disallowed_methods, reason = "listed on the next line")]
        let by = self.table.passes_on(whole);
        self.header_says(Of::PassedOn, &format!("{whole} {by}"));
        let path = (!by.is_empty()).then(|| format!("{by}.{name}"))?;
        (self.out_of_reach(&path).is_none()).then(|| self.by_the_mounts(&path).into_owned())
    }

    /// [`Table::module_of`], of an item that the asker holds. It lists no read: the read that brought the item fixes its whole name, and of that name the module is the longest beginning
    /// that is a module's name ([`super::around::Nodes::module_of`]). No module that comes or goes elsewhere can change that, so long as a module declares nothing that is spelled like a child
    /// module of its own, but for a definition, whose helpers are told by their names. It is for a datum of a message or a goal alone.
    pub(crate) fn module_of<'w>(&self, whole: &'w str) -> Option<&'w str> {
        self.table.module_of(whole)
    }

    /// [`super::around::Around::passed_on_by`], of an item of which [`Self::out_of_reach`] was asked: nothing more is listed.
    pub(crate) fn passed_on_by(&self, whole: &str) -> Option<String> {
        (self.table).passed_on_by(&self.table.as_asked(self.globals, whole))
    }

    /// [`Table::own_name_begins`]. `None`: no module's start serves the item, and it keeps its whole name. What is shown hangs on the row that the answer goes by:
    /// the look is noted.
    fn own_name_begins(&self, item: antt_text::copy::Referent, whole: &str) -> Option<u32> {
        (self.table).own_name_begins(self.globals, item, whole, |g| self.rec.looked_at(g))
    }

    /// Whether `item`, whose whole name is `whole`, is private to another module, so that no text of this module can name it
    /// (`Copier::marking_what_cannot_be_written`). What is shown then hangs on the row by which a text names the item: the look is noted.
    /// A function that a `where` block binds, `f.@where.g`, counts too: no text of any
    /// module can write such a name. That answer goes by the name alone, and no look is noted.
    fn private_elsewhere(&self, item: antt_text::copy::Referent, whole: &str) -> bool {
        // (no module is set while antt's built-in texts are checked)
        let own_prefix = &self.table.home.prefix;
        if own_prefix.is_empty() {
            return false;
        }
        if let antt_text::copy::Referent::Field(record, k) = item {
            return self.field_is_hidden(record, k as usize);
        }
        // (so too `f.@unfolding`, which holds a sealed definition's body)
        lifted_out(whole)
            || (self.table).named_by_a_row_that_is_private_elsewhere(
                self.globals,
                item,
                whole,
                |g| self.rec.looked_at(g),
            )
    }

    /// Whether antt made `d` and numbered it, `f.@3`: of a motive or a case, or of a solution that is worth sharing. No text can write such a name,
    /// and such a definition has no row.
    pub(crate) fn numbered_by_antt(&self, d: DefId) -> bool {
        self.table.row_of_definition(d).is_none()
            && (self.globals.def(d))
                .is_some_and(|def| antt_text::names::numbered_by_antt(&def.name))
    }

    /// `Some` if each of `terms` has at most as many nodes, written as a tree, as a goal's print has bytes ([`crate::report::GOAL_PRINT_CAP`]). What puts an
    /// argument under a binder walks it as a tree, and a term that is shown may be a graph that unfolds to a far
    /// larger tree. A call with a larger argument is shown as it stands. So is every call once the walk has measured all that it may
    /// ([`MOST_MEASURED`]).
    fn small_as_trees(&self, terms: &[TmId], room: &Unfolded) -> Option<()> {
        for t in terms {
            let most = room.to_measure()?.min(crate::report::GOAL_PRINT_CAP);
            // (a small term is not worth remembering: a pass is through it sooner than its nodes are entered in a table)
            let small = super::termmap::size_at_most(self.terms(), *t, WORTH_REMEMBERING.min(most));
            if let Some(size) = small {
                room.measured(size);
                continue;
            }
            let (its, visited) =
                super::termmap::measure(self.terms(), *t, &mut room.known.borrow_mut(), most);
            // (what was too large was walked as far as the bound; what this walk has measured before costs nothing)
            room.measured(visited);
            its.filter(|its| its.tree as usize <= crate::report::GOAL_PRINT_CAP)?;
        }
        Some(())
    }

    /// `body` beneath the λs at its head, `most` of them at the most, and how many those are. (A function with an `unfolding` line has cases that take a
    /// proof first, and so does a `where`-bound function under such a line.) The annotation of a typed binder, which is kept under its λ (spec §4.4), is
    /// passed with the λ: an argument is put in for the binder, and no text is left to show the annotation on. `None`: the stack gave out.
    fn beneath_its_binders(&self, mut body: TmId, most: usize) -> Option<(TmId, usize)> {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        let mut taken = 0;
        while taken < most
            && let Tm::Lam(_, b) | Tm::ILam(_, b) | Tm::CLam(_, b) | Tm::LamP(_, b) = ts.get(body)
        {
            (body, taken) = (b, taken + 1);
            let past = super::termmap::outside_a_task(self.stack(), |s| {
                super::termmap::past_the_annotation(ts, s, body)
            });
            match past {
                Ok(under) => body = under.unwrap_or(body),
                // (so this print depends on the stack or arena left: `felt` records that)
                Err(met) => {
                    self.felt(&met);
                    return None;
                }
            }
        }
        Some((body, taken))
    }

    /// If `body` is that of a function by clauses, `λ p̄. let f.@elim = elim … in λ r̄. f.@elim ā`, and `given` arguments are fewer than `p̄` and `r̄` together: how many
    /// it lacks. `None` also where one that it lacks is bound by no plain λ: a dimension, a cofibration, a proof. (The kernel's λ does not say whether its argument is
    /// implicit. A function's implicit arguments stand in its leading telescope alone, so the type that is expected at the place has a plain Π for each.)
    fn arguments_that_its_clauses_lack(&self, body: TmId, given: usize) -> Option<usize> {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        // (`taken` of the arguments go to `p̄`; the rest, if there are more than `p̄`, to `r̄`)
        let (mut inner, taken) = self.beneath_its_binders(body, given)?;
        // what is left of `p̄`
        let mut lacks = 0;
        while taken == given
            && let Tm::Lam(..) = ts.get(inner)
        {
            (inner, _) = self.beneath_its_binders(inner, 1)?;
            lacks += 1;
        }
        let Tm::Let(name, _, elim, under) = ts.get(inner) else {
            return None;
        };
        let lams =
            applies_its_let(ts, under).filter(|_| binds_what_clauses_compile_to(ts, name, elim))?;
        let lacks = (lacks + lams)
            .checked_sub(given - taken)
            .filter(|lacks| *lacks > 0)?;
        // (which of `r̄` are plain λs: η gives no other)
        let (mut plain, mut rest) = (Vec::new(), under);
        while let Tm::Lam(_, b) | Tm::ILam(_, b) = ts.get(rest) {
            plain.push(matches!(ts.get(rest), Tm::Lam(..)));
            rest = b;
        }
        (plain.iter().rev().take(lacks).all(|plain| *plain)).then_some(lacks)
    }

    /// The arguments of `t x̄` under `λ x̄`, where `t` has the arguments `args` and `x̄` are `lacks` variables: `args`, moved under those λs, and then the variables.
    fn with_the_variables_of_eta(
        &self,
        args: &[TmId],
        lacks: usize,
        room: &Unfolded,
    ) -> Option<Vec<TmId>> {
        use antt_terms::syntax::{Ix, Tm};
        let ts = self.terms();
        self.small_as_trees(args, room)?;
        let mut all = self.charged(room, |s, spare| {
            let moved = args
                .iter()
                .map(|a| super::termmap::shift_sparing(ts, s, *a, lacks as u32, spare));
            moved.collect::<Vec<_>>()
        })?;
        all.extend((0..lacks as u32).rev().map(|i| ts.add(Tm::Var(Ix(i)))));
        Some(all)
    }

    /// What `pass` answers, a pass over terms that puts arguments under binders. Each node that it visits is charged to the walk ([`MOST_MEASURED`]), and it does not enter
    /// what the walk knows to have no free variable ([`Unfolded::known`]). `None`: the walk may look at no more, which counts as room that gave out; or the stack
    /// or the arena gave out, and then what is shown goes by how much of those was left.
    fn charged<R>(
        &self,
        room: &Unfolded,
        pass: impl FnOnce(&mut super::termmap::Charged<'_>, super::termmap::Sparing<'_>) -> R,
    ) -> Option<R> {
        let spare = super::termmap::Sparing {
            known: &room.known.borrow(),
            left: &room.trees,
        };
        match super::termmap::outside_a_task_at_a_charge(self.stack(), spare, |s| pass(s, spare)) {
            Ok(Some(answer)) => Some(answer),
            Ok(None) => {
                room.fell_short.set(true);
                None
            }
            Err(met) => {
                self.felt(&met);
                None
            }
        }
    }

    /// The body of `d` at `levels`, applied to `given`, β-reduced on terms. The body is listed as read. `None`: it has none, an argument is
    /// too large ([`Self::small_as_trees`]), or the stack gave out.
    fn body_applied(
        &self,
        d: DefId,
        levels: antt_terms::syntax::LevelArgs,
        given: &[TmId],
        room: &Unfolded,
    ) -> Option<TmId> {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        self.small_as_trees(given, room)?;
        let body = self.def_body_read(d)?.term()?;
        let body = room.copy(ts, body, body);
        let body = self.charged(room, |s, _| with_its_eliminators_put_in(ts, s, body))?;
        let (body, taken) = self.beneath_its_binders(body, given.len())?;
        let at: Vec<_> = (0..levels.len()).map(|i| ts.level_arg(levels, i)).collect();
        self.charged(room, |s, spare| {
            let body = super::termmap::at_levels(ts, s, body, &at);
            let meant = super::termmap::instantiate_sparing(ts, s, body, &given[..taken], spare);
            (given[taken..].iter()).fold(meant, |f, u| ts.add(Tm::App(f, *u)))
        })
    }

    /// If `t` is an eliminator applied whose motive or some case is a reference to a definition that antt made of it (`f.3 A`: the functions of a
    /// `mutual` block share such definitions, `antt_matches::sem::Sem::shared`): `t` with each such reference replaced by the
    /// definition's body at the level arguments, applied to the reference's arguments, β-reduced on terms
    /// (`Copier::writing_out_the_cases_that_cannot_be_named`). No text can write such a name, and the surface's own `elim` wants each case a λ.
    /// What is shown then hangs on those definitions' bodies and on how the items that they name are written: all are
    /// listed as read.
    fn cases_of(&self, t: TmId, room: &Unfolded) -> Option<TmId> {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        let spine = |t: TmId| {
            let (mut head, mut args) = (t, Vec::new());
            while let Tm::App(f, u) = ts.get(head) {
                args.push(u);
                head = f;
            }
            args.reverse();
            (head, args)
        };
        // (under no module's name a copy is what the plain printer prints, as for [`Self::stands_for`])
        if self.table.home.prefix.is_empty() {
            return None;
        }
        let (head, mut args) = spine(t);
        let Tm::Elim(sort, _) = ts.get(head) else {
            return None;
        };
        let data = self.data_read(sort.data)?;
        let own = data.params.len().min(args.len())..data.elim_shared().min(args.len());
        let mut written_out = false;
        for a in &mut args[own] {
            let (named, given) = spine(*a);
            let Tm::Def(d, levels) = ts.get(named) else {
                continue;
            };
            if !self.numbered_by_antt(d) {
                continue;
            }
            let meant = self.body_applied(d, levels, &given, room)?;
            (*a, written_out) = (meant, true);
        }
        if !written_out {
            return None;
        }
        let meant = args.into_iter().fold(head, |f, u| ts.add(Tm::App(f, u)));
        // (the bodies name items that `t` does not)
        self.printed(meant);
        Some(meant)
    }

    /// If the head of `t` is a definition that antt made and numbered ([`Self::numbered_by_antt`]), which no reader can write: its body, applied
    /// ([`Self::body_applied`]), whatever that body is.
    ///
    /// If the head of `t` is another module's private `abbrev`, which a reader of this module cannot write, or a `where`-bound function, which
    /// antt writes `f.@where.go` and no text can write so: its body at the level arguments, applied to the arguments of `t`, β-reduced on
    /// terms (`Copier::unfolding_what_cannot_be_named`). What unfolds everywhere is unfolded so, and a sealed definition whose name cannot
    /// be written, at a place where it unfolds ([`Self::what_holds_its_body`]). A λ is taken off
    /// for each argument. The λs that are then left over at the head are η-contracted if all of them can be (`λ p q. op p q` is `op`:
    /// [`Self::eta_contracted`]). A function by clauses comes to its eliminator at the arguments, which is written `elim x as (…) [ … ]`, or to its case where a
    /// constructor is eliminated ([`Self::case_taken`]). Except for a plain shorthand ([`Self::stands_for_within`]), the name keeps its mark
    /// - if what it comes to does not pass [`Self::can_be_written`]: a mark is not to give way to the kernel's form, nor to text that holds a mark;
    /// - if a function by clauses is given fewer arguments than its clauses take, and one that it lacks is a dimension, a cofibration or a proof. Else it is unfolded
    ///   under the λs that η gives ([`Self::arguments_that_its_clauses_lack`]);
    /// - if `room` gives out.
    ///
    /// The text of what it comes to need not fix its type, as the name did: it may be a λ, a tuple, a constructor. The copier sees to that. It
    /// takes no such term where antt synthesizes a type, and asks what an argument tells of the argument as it is shown
    /// (`antt_text::copy`'s `Walk::meant`, `Walk::with_its_arguments_as_shown`).
    ///
    /// What is shown then hangs on the definition's row and body, on the rows of the definitions that the body names, and on how the
    /// header lets the items in the body be written: all are listed as read.
    ///
    /// `room`: the bound on this walk's work ([`Unfolded`]). What a name stands for may name others that cannot be written, each of
    /// which may name two more: they all draw on the one count. A name that keeps its mark gives back the room that it drew.
    fn stands_for(&self, t: TmId, room: &Unfolded) -> Option<TmId> {
        let work = || {
            let (meant, looked_through) = self.stands_for_within(t, room)?;
            room.tried.set(room.tried.get() || looked_through);
            Some(meant)
        };
        // (the value of a `let` of the last walk has a first walk's room)
        let bound = room.bound.borrow().iter().any(|(_, value)| *value == t);
        let left = room.left.get();
        if bound {
            room.left.set(room.whole.get());
        }
        let meant = room.paid_for(t).or_else(|| room.trying(work));
        if bound {
            room.left.set(left);
        }
        meant
    }

    /// `t` beneath a `let` for each of `marked`, which `copy` marks, and for each definition that no text can write and that their types and bodies name, except a plain shorthand, which is
    /// unfolded where it stands. The `let`s are as [`antt_text::copy::Binding`] says. Each definition is closed and unfolds here, so the term converts with `t`. `None`: one
    /// has no body to show, they have more nodes than the room has bytes, or `t` is too large.
    fn beneath_lets(
        &self,
        copy: &antt_text::show::Term,
        marked: &[antt_text::copy::Instance],
        t: TmId,
        room: &Unfolded,
    ) -> Option<(TmId, Vec<antt_text::copy::Instance>)> {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        // (in a goal's room alone: a message is cut in the middle of a long term, and the `let`s would be all that is left to read)
        if marked.is_empty() || room.untried || room.whole.get() != crate::report::GOAL_PRINT_CAP {
            return None;
        }
        // (a first copy that `antt check` shows whole does not give way to one that it cuts)
        let most = crate::report::WHOLE_IN_TEXT;
        if !room.again.get() && crate::message::antt_syntax::term(copy).len() <= most {
            room.most_with_lets.set(Some(most));
        }
        room.trees.set(MOST_MEASURED);
        (room.left).set(room.most_with_lets.get().unwrap_or(room.whole.get()));
        let (mut met, mut lets) = (Vec::new(), Vec::new());
        let found =
            (marked.iter()).try_for_each(|it| self.bind(it, true, &mut met, &mut lets, room));
        room.left.set(0);
        found?;
        let over = self.charged(room, |s, spare| {
            (room.moved.borrow_mut()).shift(ts, s, (t, 0), lets.len() as u32, spare)
        })?;
        let beneath = (lets.iter().rev()).fold(over, |body, ((d, _), ty, value)| {
            let whole = self.globals.def(*d).map_or("", |def| &*def.name);
            let own = segments(whole).rev().find_map(|it| match it {
                Segment::User(own) => Some(own),
                Segment::Made(_) => None,
            });
            let name = ts.name(match own {
                Some(own) if antt_text::atoms::has_a_hole(own) => "f",
                Some(own) if !antt_text::names::numbered_by_antt(whole) => own,
                _ => "x",
            });
            ts.add(Tm::Let(name, *ty, *value, body))
        });
        let bound = lets.iter().map(|(it, _, value)| (it.clone(), *value));
        *room.bound.borrow_mut() = bound.collect();
        Some((beneath, lets.into_iter().map(|(it, ..)| it).collect()))
    }

    /// Adds `it` to `lets`, with its type and itself as a term, after what its type and body name. `marked`: the copy marks it, so it is bound also if it is a plain shorthand.
    fn bind(
        &self,
        it: &antt_text::copy::Instance,
        marked: bool,
        met: &mut Vec<antt_text::copy::Instance>,
        lets: &mut Vec<(antt_text::copy::Instance, TmId, TmId)>,
        room: &Unfolded,
    ) -> Option<()> {
        if self.stack().exhausted() {
            self.limit_felt(super::error::Limit::Stack);
            return None;
        }
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        if met.contains(it) {
            return Some(());
        }
        met.push(it.clone());
        if room.left.get() == 0 {
            return None;
        }
        let (d, levels) = it;
        let ids: Vec<_> = levels.iter().map(|l| ts.level(l.clone())).collect();
        let value = ts.add(Tm::Def(*d, ts.level_args(&ids)));
        let declared = self.def_read(*d)?.ty;
        let declared = match ts.get(declared) {
            Tm::SubTy(a, ..) => room.copy(ts, declared, a),
            _ => room.copy(ts, declared, declared),
        };
        let ty = self.charged(room, |s, _| {
            super::termmap::at_levels(ts, s, declared, levels)
        })?;
        let (body, plain) = self.unfolded(value, room)?;
        let mut named = Vec::new();
        ts.for_each_reachable(&[ty, body], |_, node| {
            room.measured(1);
            // (a node that is written writes a byte or more)
            room.left.set(room.left.get().saturating_sub(1));
            if let Tm::Def(e, at) = node {
                named.push((e, at));
            }
        });
        for (e, at) in named {
            if self.numbered_by_antt(e) || self.cannot_be_written(e) {
                let at = (0..at.len()).map(|i| ts.level_arg(at, i)).collect();
                self.bind(&(e, at), false, met, lets, room)?;
            }
        }
        if marked || !plain {
            self.printed(ty);
            lets.push((it.clone(), ty, value));
        }
        Some(())
    }

    /// Whether a `let` of the last walk binds `d` at `levels`.
    fn is_bound(&self, d: DefId, levels: antt_terms::syntax::LevelArgs, room: &Unfolded) -> bool {
        let ts = self.terms();
        let at = || (0..levels.len()).map(|i| ts.level_arg(levels, i));
        (room.bound.borrow().iter()).any(|((e, its), _)| *e == d && its.iter().cloned().eq(at()))
    }

    /// The work of [`Self::stands_for`], which gives the room back if this answers `None`. With the term: whether it has been looked through and counted
    /// ([`Self::can_be_written`]). A definition that antt numbered and a plain shorthand are given out as they are, room or none, in both walks, as long as any of [`MOST_MEASURED`] is left, and are not tried. (A plain
    /// shorthand may be one that is out of reach, so it can be unfolded beside a mark that stays.)
    /// Any other is given out as what it comes to at its head ([`Self::comes_to`]); in the second walk, as the datum that it computes to ([`Self::computes_to`]).
    fn stands_for_within(&self, t: TmId, room: &Unfolded) -> Option<(TmId, bool)> {
        // (this and [`Self::can_be_written`] call each other, once for each name that stands within another's body)
        if self.stack().exhausted() {
            self.limit_felt(super::error::Limit::Stack);
            return None;
        }
        // (a component of what such a definition gives, `(pf n).0 m`, and what it gives at a dimension, `lp i`, are for [`Self::comes_to`] as they stand)
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        let (meant, as_it_is) = match ts.get(head_of(ts, t)) {
            Tm::Proj(whole, _) if self.is_headed_by_a_name_no_text_writes(whole) => (t, false),
            Tm::ExtApp(run) if self.is_headed_by_a_name_no_text_writes(ts.arg(run, 0)) => {
                (t, false)
            }
            _ => match self.unfolded(t, room) {
                Some(unfolded) => unfolded,
                None if room.again.get() && self.is_headed_by_a_name_no_text_writes(t) => {
                    (self.computes_to(t, room)?, true)
                }
                None => return None,
            },
        };
        if as_it_is {
            self.printed(meant);
            return Some((meant, false));
        }
        let meant = self.comes_to(meant, room)?;
        // (a mark is short and says what it is: it gives way only to what passes this look-through)
        if !self.can_be_written(meant, room) {
            return None;
        }
        self.printed(meant);
        Some((meant, true))
    }

    /// `t`, an application of a definition whose name cannot be written, or such a definition alone, with that definition unfolded once: [`Self::stands_for`]
    /// says how. With the term: whether antt numbered the definition, or it is a plain shorthand. What holds a sealed definition's body is not unfolded where it
    /// can be written by that definition's name ([`Self::by_the_sealed_name`]): that counts as a plain shorthand.
    fn unfolded(&self, t: TmId, room: &Unfolded) -> Option<(TmId, bool)> {
        // (it calls itself, once for each field that stands before an applied field, and once for a sealed definition)
        if self.stack().exhausted() {
            self.limit_felt(super::error::Limit::Stack);
            return None;
        }
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        let (head, args) = spine_of(ts, t);
        // (A field of what stands for a record value, applied: `(ops T).op U`. The printer takes a field's component by itself only where the field is
        // not applied, `antt_text::copy`'s `component_meant`.)
        if let (Tm::Proj(of, field), false) = (ts.get(head), args.is_empty()) {
            let (value, plain) = self.unfolded(of, room)?;
            let Tm::Rec(fields) = ts.get(value) else {
                return None;
            };
            let component = (0..fields.len())
                .map(|k| ts.field(fields, k))
                .find_map(|(label, component)| (label == field).then_some(component))?;
            let meant = self.charged(room, |s, _| applied_on_terms(ts, s, component, &args))?;
            return synthesizes_by_its_head(ts, meant).then_some((meant, plain));
        }
        let Tm::Def(d, levels) = ts.get(head) else {
            return None;
        };
        // (no module is set while antt's built-in texts are checked)
        if self.table.home.prefix.is_empty() {
            return None;
        }
        // (the `coe` that a tactic wrote under a name, which takes no room)
        if let (true, [r, s, family, x, more @ ..]) =
            (self.prim().is_some_and(|p| p.coerced == d), &args[..])
            && let Tm::ILam(i, line) = ts.get(*family)
        {
            let coe = ts.add(Tm::Coe(*r, *s, ts.add(Tm::Bind(i, line)), *x));
            return Some((more.iter().fold(coe, |f, a| ts.add(Tm::App(f, *a))), true));
        }
        // (a definition that antt made and numbered, wherever it stands: no reader can write its name)
        if self.numbered_by_antt(d) {
            let meant = (self.as_a_field(d, levels, &args, room))
                .or_else(|| self.the_call_around(t, room))
                .or_else(|| self.body_applied(d, levels, &args, room));
            return Some((meant?, true));
        }
        if let Some(call) = self.by_the_sealed_name(d, levels, &args, &room.assumed) {
            return Some((call, true));
        }
        if room.named.borrow().contains(&d) || !self.cannot_be_written(d) {
            room.named.borrow_mut().insert(d);
            return None;
        }
        // (a sealed definition, where it unfolds, is what holds its body)
        if let Some(held) = self.what_holds_its_body(d, levels, room) {
            let call = args.iter().fold(held, |f, a| ts.add(Tm::App(f, *a)));
            return self.unfolded(call, room);
        }
        let body = self.def_body_read(d)?.term()?;
        // (a function by clauses that is given fewer arguments than its clauses take, `map localTy xs`, is unfolded under the λs that η gives)
        match self.arguments_that_its_clauses_lack(body, args.len()) {
            Some(lacks) => {
                let args = self.with_the_variables_of_eta(&args, lacks, room)?;
                let (unfolded, _) = self.at_its_arguments(body, levels, &args, room)?;
                let x = ts.name("x");
                let under = (0..lacks).fold(unfolded, |body, _| ts.add(Tm::Lam(x, body)));
                Some((under, false))
            }
            None => self.at_its_arguments(body, levels, &args, room),
        }
    }

    /// If `t` applies the definition that antt admitted for a function's eliminator alone (matches §9.8a): the call of that function which unfolds to `t`, if a text can write it.
    fn the_call_around(&self, t: TmId, room: &Unfolded) -> Option<TmId> {
        use antt_terms::syntax::Tm;
        let (ts, how) = (self.terms(), (false, None));
        let call = self.call_read(t, &room.assumed, &room.read, &[], None, how)?;
        let levels: Vec<_> = call.levels.into_iter().map(|l| ts.level(l)).collect();
        let head = ts.add(Tm::Def(call.shown, ts.level_args(&levels)));
        let applied = |f, arg: Option<super::shown_calls::Solution>| {
            Some(ts.add(Tm::App(f, arg.filter(|arg| arg.beneath == 0)?.body)))
        };
        (call.args.into_iter().try_fold(head, applied))
            .filter(|_| !self.cannot_be_written(call.shown))
    }

    /// Whether the node `part` may stand in a plain shorthand: no elimination, no binder but a λ's or a Π's, no name that
    /// antt made.
    fn may_stand_in_a_plain_shorthand(&self, part: TmId) -> bool {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        match ts.get(part) {
            // (a typed binder's annotation, which is shown on its binder)
            Tm::Let(..) if super::termmap::keeps_an_annotation(ts, part) => true,
            Tm::Elim(..) | Tm::Let(..) | Tm::ExtLam(..) | Tm::Ext(..) | Tm::Bind(..) => false,
            // (One with no row is one that antt made: another module's `where`-bound function, an auxiliary definition. A twin counts as the `abbrev`
            // whose body it holds: [`super::twin`].)
            Tm::Def(named, _) => (self.table)
                .row_of_definition(self.whose_twin(named).unwrap_or(named))
                .is_some_and(|g| self.row(g).kind != crate::scope::GlobalKind::Lifted),
            _ => true,
        }
    }

    /// `body`, the body of a definition whose name cannot be written, at `levels` and `args`: the rest of [`Self::unfolded`], which says what is answered.
    fn at_its_arguments(
        &self,
        whole: TmId,
        levels: antt_terms::syntax::LevelArgs,
        args: &[TmId],
        room: &Unfolded,
    ) -> Option<(TmId, bool)> {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        let (mut body, mut taken) = self.beneath_its_binders(whole, args.len())?;
        // A function by clauses is `λ p̄. let f.@elim = elim … in λ r̄. f.@elim ā`: the variable of the `let` stands once, at the head. (Or `(f.@elim ā).k b̄`, or with
        // `Y.rec_below P (elim …)` for the value: [`applies_its_let`], [`binds_what_clauses_compile_to`].) Such a `let` is put in; any other is printed as it stands.
        let mut compiled = None;
        if let Tm::Let(name, _, elim, under) = ts.get(body)
            && binds_what_clauses_compile_to(ts, name, elim)
            && let Some(lams) = applies_its_let(ts, under)
        {
            // (a guard: η has given a call all the arguments that it can be given, so this is one that lacks a dimension, a cofibration or a proof)
            if args.len() - taken < lams {
                return None;
            }
            let (before, mut rest) = (taken, under);
            for _ in 0..lams {
                let (Tm::Lam(_, b) | Tm::ILam(_, b)) = ts.get(rest) else {
                    return None;
                };
                (rest, taken) = (b, taken + 1);
            }
            (compiled, body) = (Some((elim, before)), rest);
        }
        // A PLAIN SHORTHAND: no elimination, binders by λ and Π alone, no name that antt made, at most [`SHORTHAND_NODES`] nodes.
        // (The scan also bounds the work: what any other body comes to is counted as a tree, below.)
        let parts = [Some(body), compiled.map(|(elim, _)| elim)];
        let (mut todo, mut met) = (
            parts.into_iter().flatten().collect::<Vec<_>>(),
            crate::hash::Set::<TmId>::default(),
        );
        let mut plain = true;
        while let Some(part) = todo.pop() {
            if !met.insert(part) {
                continue;
            }
            if met.len() > crate::report::GOAL_PRINT_CAP.min(room.to_measure()?) {
                room.measured(met.len());
                return None;
            }
            plain &= self.may_stand_in_a_plain_shorthand(part);
            // (With no room left, as in the second walk, what is not plain would be turned down: no work is done for it.)
            if !plain && room.left.get() == 0 {
                room.measured(met.len());
                room.fell_short.set(true);
                return None;
            }
            ts.each_child(part, &mut |child| todo.push(child));
        }
        // (as a tree: equal nodes of an admitted body are one, and each is written out)
        let mut as_a_tree: Vec<TmId> = parts.into_iter().flatten().collect();
        for _ in 0..SHORTHAND_NODES {
            let Some(part) = as_a_tree.pop() else { break };
            ts.each_child(part, &mut |child| as_a_tree.push(child));
        }
        plain &= as_a_tree.is_empty();
        room.measured(met.len());
        if !plain && room.left.get() == 0 {
            room.fell_short.set(true);
            return None;
        }
        self.small_as_trees(args, room)?;
        let body = room.copy(ts, whole, body);
        let compiled = compiled.map(|(elim, before)| (room.copy(ts, whole, elim), before));
        // (after the count: it walks what stands beneath the λs once for each of them)
        let body = match compiled {
            Some(_) => body,
            None => self.eta_contracted(body)?,
        };
        let at: Vec<_> = (0..levels.len()).map(|i| ts.level_arg(levels, i)).collect();
        let meant = self.charged(room, |s, spare| {
            let body = super::termmap::at_levels(ts, s, body, &at);
            let body = with_its_eliminators_put_in(ts, s, body);
            let given = match compiled {
                None => args[..taken].to_vec(),
                Some((elim, before)) => {
                    let elim = super::termmap::at_levels(ts, s, elim, &at);
                    let elim = with_its_eliminators_put_in(ts, s, elim);
                    let elim =
                        super::termmap::instantiate_sparing(ts, s, elim, &args[..before], spare);
                    [&args[..before], &[elim], &args[before..taken]].concat()
                }
            };
            super::termmap::instantiate_sparing(ts, s, body, &given, spare)
        })?;
        // (The arguments that are left over go beneath a `let` ([`Self::at_by_beta`]), or into a λ that they meet.)
        let meant = match ts.get(meant) {
            Tm::Let(..) if taken < args.len() => self.at_by_beta(meant, &args[taken..], room)?,
            _ => self.charged(room, |s, _| applied_on_terms(ts, s, meant, &args[taken..]))?,
        };
        // (What the arguments make when they are put in is contracted: `fst p = p.0` at `(b, b)` is `b`. What is left at the head after that, a path's λ
        // or a record value that is applied or projected, is something for which antt synthesizes no type.)
        if !synthesizes_by_its_head(ts, meant) {
            return None;
        }
        Some((meant, plain))
    }

    /// `terms`, each as it reads beneath one binder more than it stands beneath. `None`: one is too large ([`Self::small_as_trees`]), or too little stack was left.
    fn beneath_one_binder_more(&self, terms: &[TmId], room: &Unfolded) -> Option<Vec<TmId>> {
        let ts = self.terms();
        self.small_as_trees(terms, room)?;
        self.charged(room, |s, spare| {
            let moved = terms
                .iter()
                .map(|a| super::termmap::shift_sparing(ts, s, *a, 1, spare));
            moved.collect()
        })
    }

    /// What `t` comes to at its head, on terms: a definition there whose name cannot be written is unfolded ([`Self::unfolded`]); what an eliminator there
    /// eliminates is brought to ITS head's form first; and where that is a constructor, the case is taken ([`Self::case_taken`]). So `pre (dd zero)` comes to
    /// `pre zero` and then to a case of `pre`, where `elim (elim 0 as …) as …` would not be read. An eliminator's cases that are definitions which antt numbered are written
    /// out before all that ([`Self::cases_of`]), also where it is stuck. What a projection there is taken from is brought to its head's form too, and where that is a tuple, the
    /// component is taken; where it is a `let`, the projection and the arguments go beneath it. So too what is applied at dimensions: a λ over all of them
    /// is met by them. A `let` at the head stays, and what stands beneath it is brought to its head's form, with the arguments; an eliminator goes beneath a
    /// `let` around what it eliminates. Only the `let` of an `elim e [ … ]` with no motive gives way, where `e` comes to a constructor whose case can be taken
    /// ([`Self::case_of_what_a_let_binds`]). `t` itself if nothing of that stands at its head.
    /// `None`: a name there does not unfold, or there were too many steps or too little stack.
    fn comes_to(&self, mut t: TmId, room: &Unfolded) -> Option<TmId> {
        use antt_terms::syntax::Tm;
        if self.stack().exhausted() {
            self.limit_felt(super::error::Limit::Stack);
            return None;
        }
        let ts = self.terms();
        loop {
            room.step()?;
            let (head, mut args) = spine_of(ts, t);
            t = match ts.get(head) {
                Tm::Def(d, _) if self.numbered_by_antt(d) || self.cannot_be_written(d) => {
                    self.unfolded(t, room)?.0
                }
                // (A function of a `mutual` block that shares the type it matches on with another is a component of what their one eliminator gives, `(elim … n).1 ā`.)
                Tm::Proj(whole, label) if self.may_compute(whole) => {
                    let came_to = self.comes_to(whole, room)?;
                    // (The projection and the arguments go beneath a `let`, as arguments do in [`Self::at_by_beta`]: antt synthesizes no type for
                    // `(let y : ℕ = 0 in (y, y)).0`.)
                    if let Tm::Let(x, ty, value, under) = ts.get(came_to) {
                        let moved = self.beneath_one_binder_more(&args, room)?;
                        let head = ts.add(Tm::Proj(under, label));
                        let beneath = moved.iter().fold(head, |f, a| ts.add(Tm::App(f, *a)));
                        let beneath = self.comes_to(beneath, room)?;
                        return Some(ts.add(Tm::Let(x, ty, value, beneath)));
                    }
                    let component = match ts.get(came_to) {
                        Tm::Rec(fields) => (0..fields.len())
                            .map(|k| ts.field(fields, k))
                            .find_map(|(l, component)| (l == label).then_some(component)),
                        _ => None,
                    };
                    match component {
                        Some(component) => self.at_by_beta(component, &args, room)?,
                        None if came_to == whole => return Some(t),
                        None => {
                            let head = ts.add(Tm::Proj(came_to, label));
                            return Some(args.iter().fold(head, |f, a| ts.add(Tm::App(f, *a))));
                        }
                    }
                }
                // (An application at dimensions: what is applied is brought to its head's form, and a λ over all the dimensions is met by them. antt synthesizes no type
                // for `(λ i. loop i) j`.)
                Tm::ExtApp(run) if self.may_compute(ts.arg(run, 0)) => {
                    let of = ts.arg(run, 0);
                    let came_to = self.comes_to(of, room)?;
                    let mut at: Vec<TmId> = (1..run.len()).map(|k| ts.arg(run, k)).collect();
                    // (how many dimensions it binds, beneath the `let`s that [`Self::at_by_beta`] goes beneath)
                    let (mut binds, mut under) = (0, came_to);
                    loop {
                        (binds, under) = match ts.get(under) {
                            Tm::ExtLam(_, b) => (binds + 1, b),
                            Tm::Let(_, _, _, b) => (binds, b),
                            _ => break,
                        };
                    }
                    if binds >= at.len() {
                        at.extend(&args);
                        self.at_by_beta(came_to, &at, room)?
                    } else if came_to == of {
                        return Some(t);
                    } else {
                        at.insert(0, came_to);
                        let head = ts.add(Tm::ExtApp(ts.args(&at)));
                        return Some(args.iter().fold(head, |f, a| ts.add(Tm::App(f, *a))));
                    }
                }
                // (the `let` of an `elim e [ … ]` with no motive, where `e` comes to a constructor whose case can be taken: that case)
                Tm::Let(x, _, value, under)
                    if let Some(case) =
                        self.case_of_what_a_let_binds(x, value, under, &args, room) =>
                {
                    case
                }
                // (What stands beneath a `let` is brought to its head's form there, with the arguments, which go beneath it as in [`Self::at_by_beta`].)
                Tm::Let(x, ty, value, under) => {
                    let moved = self.beneath_one_binder_more(&args, room)?;
                    let beneath = moved.iter().fold(under, |f, a| ts.add(Tm::App(f, *a)));
                    let came_to = self.comes_to(beneath, room)?;
                    return Some(match came_to == under {
                        true => t,
                        false => ts.add(Tm::Let(x, ty, value, came_to)),
                    });
                }
                // (the functions of a `mutual` block share their cases, each a definition that antt made and numbered: those are written out first)
                Tm::Elim(..) if let Some(written_out) = self.cases_of(t, room) => written_out,
                Tm::Elim(sort, _) => {
                    let d = self.data_read(sort.data)?;
                    let at = d.elim_shared() + d.sorts[sort.sort as usize].nindices as usize;
                    let Some(&eliminated) = args.get(at) else {
                        return Some(t);
                    };
                    args[at] = self.comes_to(eliminated, room)?;
                    // (The eliminator goes beneath a `let` around what it eliminates, as a projection does above: the compiler of matches puts one around a case of a
                    // function into an indexed family, `let n' : ℕ = suc n in vcons …`, and the constructor beneath it is what the case is taken at.)
                    if let Tm::Let(x, ty, value, under) = ts.get(args[at]) {
                        let (before, after) = args.split_at(at);
                        let others: Vec<TmId> = before.iter().chain(&after[1..]).copied().collect();
                        let moved = self.beneath_one_binder_more(&others, room)?;
                        let its = moved[..at].iter().chain([&under]).chain(&moved[at..]);
                        let beneath = its.fold(head, |f, a| ts.add(Tm::App(f, *a)));
                        let beneath = self.comes_to(beneath, room)?;
                        return Some(ts.add(Tm::Let(x, ty, value, beneath)));
                    }
                    match self.case_taken(sort, head, &args, room) {
                        Some(case) => case,
                        None if args[at] == eliminated => return Some(t),
                        None => return Some(args.iter().fold(head, |f, a| ts.add(Tm::App(f, *a)))),
                    }
                }
                _ => return Some(t),
            };
        }
    }

    /// The datum that the closed call `t` computes to: constructors that can be written here, and literals, in no more nodes than the call has, since nothing tries
    /// the second walk's length. `None` also if `t` is large, has a free variable, or is refused by the kernel's rules as `antt-values` has them, which refuse a metavariable, a level parameter, and a
    /// term with no type, as a refused declaration's print may hold. The task assumes nothing, so the call and the datum are equal wherever they are shown. The task's
    /// steps count against [`MOST_MEASURED`].
    fn computes_to(&self, t: TmId, room: &Unfolded) -> Option<TmId> {
        use crate::values::read::{Q, Unfolding};
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        room.to_measure()?;
        let nodes = super::termmap::size_at_most(ts, t, SHORTHAND_NODES)?;
        room.measured(nodes);
        if room.dear.get() == DEAR_CALLS || !antt_text::print::free_indices(ts, t).0.is_empty() {
            return None;
        }
        let session = self.globals.limits();
        let limits = antt_terms::store::Limits {
            stack: self.stack(),
            ..session.with_max_steps(session.max_steps.min(STEPS_OF_A_CLOSED_CALL))
        };
        let mut blank = false;
        ts.for_each_reachable(&[t], |_, form| blank |= matches!(form, Tm::Meta(_)));
        let made = crate::values::computing(*self, limits, |r| {
            let at = r.holding(&[]);
            (!blank && r.checks(at, t, None)).then_some(())?;
            let value = r.eval(at, t);
            Some(r.quote_in(Q::new(0), value, Unfolding::Everything))
        });
        room.measured(made.steps as usize);
        let datum = match made.or_noted(self.rec)? {
            Ok(datum) => datum?,
            // (the bound above is the same in every run, so the print may be saved; a lower `--step-limit` or any other limit is this run's, so it may not)
            Err(met) => {
                let met = super::error::Limit::of(met.resource);
                let of_steps = met.rank() == super::error::Limit::Steps.rank();
                if !of_steps || limits.max_steps != STEPS_OF_A_CLOSED_CALL {
                    self.limit_felt(met);
                }
                room.dear.set(room.dear.get() + 1);
                return None;
            }
        };
        super::termmap::size_at_most(ts, datum, nodes)?;
        let mut todo = vec![datum];
        while let Some(part) = todo.pop() {
            match ts.get(part) {
                Tm::Con(c, _) if !self.has_no_text(antt_text::copy::Referent::Con(c)) => {}
                Tm::Lit(l) if ts.with_lit(l, |lit| lit.bytes.len() <= BYTES_OF_A_LITERAL) => {}
                _ => return None,
            }
            ts.each_child(part, &mut |child| todo.push(child));
        }
        Some(datum)
    }

    /// What the copier is given so that `room` starts afresh at each walk, and the copy is tried (`antt_text::copy::Copier::keeping_a_count`; [`Unfolded`]).
    fn count(self, room: &std::rc::Rc<Unfolded>) -> antt_text::copy::Count<'a> {
        let (begun, asked, binds) = (room.clone(), room.clone(), room.clone());
        let with_lets = room.clone();
        antt_text::copy::Count {
            begins: Box::new(move |walk| {
                begun.fell_short.set(false);
                begun.tried.set(false);
                begun.again.set(walk.again);
                begun.dear.set(0);
                begun.levels_named.set(walk.levels_named);
                begun.steps.set(0);
                let share = if self.table.in_a_trial.get() { 16 } else { 1 };
                begun.trees.set(MOST_MEASURED / share);
                begun.known.borrow_mut().clear();
                begun.paid.borrow_mut().clear();
                begun.stay.borrow_mut().clear();
                begun.whole.set(begun.one_line_of(walk.cap));
                begun
                    .left
                    .set(if walk.again { 0 } else { begun.whole.get() });
                if !walk.again && !walk.with_lets {
                    begun.bound.borrow_mut().clear();
                    begun.moved.take();
                    begun.most_with_lets.take();
                }
            }),
            binding: Box::new(move |copy, marked, t| self.beneath_lets(copy, marked, t, &binds)),
            stands: Box::new(move |copy| {
                let text = crate::message::antt_syntax::term(copy);
                let (marks, most) = (
                    crate::report::marks_in(&text),
                    (with_lets.most_with_lets.get()).unwrap_or(with_lets.one_line_of(copy.cap())),
                );
                !marks.item && !marks.hidden && shows_no_hindrance(&text, most)
            }),
            again: Box::new(move |copy| {
                if asked.untried {
                    return false;
                }
                let tried = asked.tried.get() || !asked.stay.borrow().is_empty();
                asked.fell_short.get()
                    || (tried
                        && !shows_no_hindrance(
                            &crate::message::antt_syntax::term(copy),
                            asked.one_line_of(copy.cap()),
                        ))
            }),
        }
    }

    /// Whether no text of this module can write the name of the definition `d`: it is private to another module, a `where` block binds it, antt
    /// generated the name (`hint.@generated`: the value of an `open` line that is a call), or it is out of reach
    /// ([`Self::would_be_marked_out_of_reach`]). The look at its row is noted.
    fn cannot_be_written(&self, d: DefId) -> bool {
        use crate::scope::GlobalKind;
        let Some(whole) = self.globals.def(d).map(|def| &def.name) else {
            return false;
        };
        if Made::Generated.above(whole).is_some() || self.has_no_names() {
            return true;
        }
        match self.table.row_of_definition(d).map(|g| self.row(g)) {
            Some(row) if row.kind == GlobalKind::Def => self.is_kept_from_here(d, whole, &row),
            // (A `where`-bound function; one of another module has no row. So too `f.@unfolding`, which holds a sealed definition's body.)
            row => row.is_none_or(|row| row.kind == GlobalKind::Lifted) && lifted_out(whole),
        }
    }

    /// Whether the definition `d`, of the whole name `whole` and the row `row`, is private to another module or out of reach ([`Self::would_be_marked_out_of_reach`]).
    fn is_kept_from_here(&self, d: DefId, whole: &str, row: &Row<'_>) -> bool {
        (row.private && self.table.keeps_from_here(whole, row.name, row.kind))
            || self.would_be_marked_out_of_reach(d, whole)
    }

    /// Whether the definition `d` was declared by a text and is private to another module or out of reach: no text can write its name, wherever in this module the text
    /// stands. Narrower than [`Self::cannot_be_written`], which also holds of names that antt made. Some of those a text can write in another way, at some places: a
    /// `where`-bound function by its own name inside its declaration; a field of an `open` line's value by the name that the line gives it, within the line's reach; a twin by
    /// its `abbrev`'s name. The copier knows the place. The look at the row is noted.
    pub(crate) fn is_written_nowhere_here(&self, d: DefId) -> bool {
        // (no module is set while antt's built-in texts are checked)
        if self.table.home.prefix.is_empty() {
            return false;
        }
        let Some(whole) = self.globals.def(d).map(|def| &def.name) else {
            return false;
        };
        let made_by_antt = Made::Generated.above(whole).is_some() || lifted_out(whole);
        !made_by_antt
            && (self.table.row_of_definition(d).map(|g| self.row(g))).is_some_and(|row| {
                row.kind.may_be_unfolded() && self.is_kept_from_here(d, whole, &row)
            })
    }

    /// Whether the definition `d`, of the whole name `whole`, would be printed as the mark `‹out of reach …›` where nothing nearer hides a name: no path
    /// leads to its module, and no module that the file reaches passes it or that module on.
    ///
    /// This runs for every definition that a printed term mentions, and [`Self::out_of_reach`] lists a read at each call. So that is called only where the
    /// copier calls it (`antt_text::copy`'s `Walk::reference`): the header has no text for the name, or only a qualifier for a module above the
    /// definition's own. How the header lets the name be written is listed as read, as it is when the name is printed.
    fn would_be_marked_out_of_reach(&self, d: DefId, whole: &str) -> bool {
        use antt_text::show::Spelling;
        let (item, home) = (antt_text::copy::Referent::Def(d), &self.table.home);
        self.rec.written(home, whole);
        let own = (home.ways.leads_down())
            .then(|| self.own_name_begins(item, whole))
            .flatten();
        let asks = match home.written_where(whole, own, &|_| 0).0 {
            Spelling::ByName | Spelling::Whole => true,
            Spelling::Behind(_, from) => own.is_some_and(|own| own > from),
            _ => false,
        };
        asks && self.is_out_of_reach(item)
    }

    /// Whether `t`, which would be shown in the place of a name that cannot be written, is itself text that antt reads:
    /// - each eliminator in it computes to such text ([`Self::comes_to`]), or has the surface's form ([`Self::opens`]). One that lacks what it eliminates is taken under the λs
    ///   that η gives, where antt checks it against a type;
    /// - nothing is applied or projected from that has no type to give ([`Self::gives_no_type`]);
    /// - each definition in it that cannot be written stands for such text in its turn, and where antt synthesizes a type for text that has one to give, as
    ///   `antt_text::copy`'s `Walk::meant` asks. Every place counts as one where a type is synthesized but those that are known to be checked;
    /// - it names no item that is private to another module or out of reach and has no body.
    ///
    /// Not looked at: a record's private FIELD, which the display writes like any other. `t` is walked as a tree, and each node draws on `room`.
    /// Where `room` gives out, the answer is no.
    fn can_be_written(&self, t: TmId, room: &Unfolded) -> bool {
        use antt_terms::syntax::Tm;
        use antt_text::copy::Referent;
        let ts = self.terms();
        let fails = |item, test: fn(&Self, Referent) -> bool| {
            let fails = !room.plain.borrow().contains(&item) && test(self, item);
            if !fails {
                room.plain.borrow_mut().insert(item);
            }
            fails
        };
        // (each with whether antt synthesizes a type there)
        let mut todo = vec![(t, false)];
        while let Some((part, synthesized)) = todo.pop() {
            if room.draw().is_none() {
                return false;
            }
            let (head, args) = spine_of(ts, part);
            let checked =
                |todo: &mut Vec<_>, parts: &[TmId]| todo.extend(parts.iter().map(|p| (*p, false)));
            match ts.get(head) {
                Tm::Elim(sort, levels) => {
                    // (what it comes to, if it computes, is looked through in its place, and is what the copier is given)
                    let Some(came_to) = self.comes_to(part, room) else {
                        return false;
                    };
                    if came_to != part {
                        if synthesized && !self.is_read_with_its_type(came_to) {
                            return false;
                        }
                        if room.pay(part, came_to).is_none() {
                            return false;
                        }
                        // (what it comes to may name items that `part` does not)
                        self.printed(came_to);
                        todo.push((came_to, synthesized));
                        continue;
                    }
                    // (An eliminator that lacks what it eliminates is written under the λs that η gives, `λ x. elim x as … [ … ]`, where antt checks it against a type:
                    // so it stands as an argument of `Y.rec_below`.)
                    if let Some(lacks) = self.lacks_what_it_eliminates(sort, args.len()) {
                        let Some(all) = (!synthesized)
                            .then(|| self.with_the_variables_of_eta(&args, lacks, room))
                            .flatten()
                        else {
                            return false;
                        };
                        let call = all.iter().fold(head, |f, a| ts.add(Tm::App(f, *a)));
                        let x = ts.name("x");
                        let under = (0..lacks).fold(call, |body, _| ts.add(Tm::Lam(x, body)));
                        if room.pay(part, under).is_none() {
                            return false;
                        }
                        todo.push((under, false));
                        continue;
                    }
                    let Some((eliminated, applied)) = self.opens(sort, levels, &args, room) else {
                        return false;
                    };
                    room.stay.borrow_mut().push(part);
                    // (of a case that is written applied, what is applied is looked through: its λs hold nothing more)
                    todo.extend((args.iter().enumerate()).map(|(k, a)| {
                        match applied.iter().find(|(case, _)| *case == k) {
                            Some((_, function)) => (*function, true),
                            None => (*a, k == eliminated),
                        }
                    }));
                }
                Tm::Def(d, levels) if self.is_bound(d, levels, room) => checked(&mut todo, &args),
                Tm::Def(d, _)
                    if !room.plain.borrow().contains(&Referent::Def(d))
                        && (self.numbered_by_antt(d) || self.cannot_be_written(d)) =>
                {
                    let Some((meant, looked_through)) = self.stands_for_within(part, room) else {
                        return false;
                    };
                    if synthesized && !self.is_read_with_its_type(meant) {
                        return false;
                    }
                    if room.pay(part, meant).is_none() {
                        return false;
                    }
                    if !looked_through {
                        todo.push((meant, synthesized));
                    }
                }
                Tm::Def(d, _) if fails(Referent::Def(d), Self::is_out_of_reach) => return false,
                // (a component of what an eliminator gives: as for an eliminator, what it comes to is looked through in its place)
                Tm::Proj(whole, _) if self.may_compute(whole) => {
                    let Some(came_to) = self.comes_to(part, room) else {
                        return false;
                    };
                    if came_to != part {
                        if synthesized && !self.is_read_with_its_type(came_to) {
                            return false;
                        }
                        if room.pay(part, came_to).is_none() {
                            return false;
                        }
                        self.printed(came_to);
                        todo.push((came_to, synthesized));
                        continue;
                    }
                    if self.gives_no_type(whole) {
                        return false;
                    }
                    room.stay.borrow_mut().push(part);
                    todo.push((whole, true));
                    checked(&mut todo, &args);
                }
                // (so too what an eliminator or such a definition gives at dimensions)
                Tm::ExtApp(run) if self.may_compute(ts.arg(run, 0)) => {
                    let Some(came_to) = self.comes_to(part, room) else {
                        return false;
                    };
                    if came_to != part {
                        if synthesized && !self.is_read_with_its_type(came_to) {
                            return false;
                        }
                        if room.pay(part, came_to).is_none() {
                            return false;
                        }
                        self.printed(came_to);
                        todo.push((came_to, synthesized));
                        continue;
                    }
                    if self.gives_no_type(ts.arg(run, 0)) {
                        return false;
                    }
                    room.stay.borrow_mut().push(part);
                    todo.push((ts.arg(run, 0), true));
                    let at: Vec<TmId> = (1..run.len()).map(|k| ts.arg(run, k)).collect();
                    checked(&mut todo, &at);
                    checked(&mut todo, &args);
                }
                // (a type or a constructor has no body to show in its place)
                Tm::DataTy(sort, _) if fails(Referent::Sort(sort), Self::has_no_text) => {
                    return false;
                }
                Tm::Con(c, _) | Tm::PathCon(c, _) if fails(Referent::Con(c), Self::has_no_text) => {
                    return false;
                }
                Tm::RecordTy(r, _) if fails(Referent::Record(r), Self::has_no_text) => {
                    return false;
                }
                _ if !args.is_empty() => {
                    if self.gives_no_type(head) {
                        return false;
                    }
                    todo.push((head, true));
                    checked(&mut todo, &args);
                }
                Tm::Proj(whole, _) if self.gives_no_type(whole) => return false,
                Tm::Lam(_, b) | Tm::ILam(_, b) | Tm::CLam(_, b) | Tm::ExtLam(_, b) => {
                    checked(&mut todo, &[b]);
                }
                Tm::Pi(_, a, b) => checked(&mut todo, &[a, b]),
                // (antt reads an extension type's family as a type, and checks what stands at a face against it)
                Tm::Ext(..) if let Some((_, family, faces)) = ts.ext_parts(part) => {
                    checked(&mut todo, &[family]);
                    for (formula, at_the_face) in ts.sys_parts(faces) {
                        checked(&mut todo, &[formula, at_the_face]);
                    }
                }
                // (antt reads the line of a `coe` as a type, and checks what is carried against it)
                Tm::Coe(..) => ts.each_child(part, &mut |child| todo.push((child, false))),
                // (It checks the cap and the tubes of an `hcom` against the type that it checks the `hcom` against (`hcom`, there), so they stand as the `hcom` stands. What a
                // line or a tube binds stands as the line or the tube does.)
                Tm::HCom(..) | Tm::Bind(..) => {
                    ts.each_child(part, &mut |child| todo.push((child, synthesized)));
                }
                // (no text can write a name that antt made, `f.@elim`)
                Tm::Let(name, ..) if ts.name_str(name).contains('.') => return false,
                Tm::Let(_, ty, value, body) => {
                    checked(&mut todo, &[ty, value]);
                    todo.push((body, synthesized));
                }
                Tm::Con(..) | Tm::Rec(..) | Tm::RecTy(..) | Tm::Spec(_) => {
                    ts.each_child(part, &mut |child| todo.push((child, false)));
                }
                _ => ts.each_child(part, &mut |child| todo.push((child, true))),
            }
        }
        true
    }

    /// What `(let x : T = value in under) args` computes to by ζ and ι, if `under` is an eliminator that eliminates `x`, which stands nowhere else in it, so that nothing is copied
    /// twice, and `value` comes to a constructor whose case can be taken ([`Self::case_taken`]). That `let` is what antt makes of an `elim e [ … ]` with no motive (matches §12.3).
    /// The copier puts `e` back in the eliminator's place (`antt_text::copy`'s `with_what_it_eliminates_in_place`), but only after this look-through runs. Without this function
    /// the case would therefore not be taken, and `elim (nd g) as …` would be shown.
    fn case_of_what_a_let_binds(
        &self,
        x: antt_terms::syntax::Name,
        value: TmId,
        under: TmId,
        args: &[TmId],
        room: &Unfolded,
    ) -> Option<TmId> {
        use antt_terms::syntax::{Ix, Tm};
        let ts = self.terms();
        let (elim, own) = spine_of(ts, under);
        let Tm::Elim(sort, _) = ts.get(elim) else {
            return None;
        };
        let at = self.data_read(sort.data)?.elim_prefix(sort.sort);
        if ts.get(*own.get(at)?) != Tm::Var(Ix(0)) {
            return None;
        }
        let value = self.comes_to(value, room)?;
        let elsewhere = |(k, a): (usize, &TmId)| k != at && antt_text::print::occurs(ts, *a, 0);
        if !matches!(ts.get(head_of(ts, value)), Tm::Con(..) | Tm::PathCon(..))
            || own.iter().enumerate().any(elsewhere)
        {
            return None;
        }
        let put_in = self.at_by_beta(ts.add(Tm::Lam(x, under)), &[value], room)?;
        let all = [spine_of(ts, put_in).1.as_slice(), args].concat();
        self.case_taken(sort, elim, &all, room)
    }

    /// If `elim`, the eliminator of `sort`, is applied in `args` to a constructor: what that computes to by the ι-rule, made on terms. It is the constructor's case at
    /// the fields, each recursive field followed by its hypothesis, which is the eliminator of the field's type at that field, with the same motives and cases; then the arguments that are left over. (Of a field `r`
    /// that is a function into the type, the hypothesis is `λ ȳ. elim … (r ȳ)`: [`Self::hypothesis_of_a_function`].) The λs of the case are taken off (β). antt reads no
    /// `elim nil as …`, and the case says more. At a path constructor the case is met by the dimensions too, if it binds them all. In an indexed family the hypothesis
    /// stands at the field's own indices, which the declaration gives as terms over the parameters and the earlier fields; not for a field that is a function into one.
    /// `None` also where [`Self::at_by_beta`] answers so.
    fn case_taken(
        &self,
        sort: SortRef,
        elim: TmId,
        args: &[TmId],
        room: &Unfolded,
    ) -> Option<TmId> {
        use antt_terms::data::FieldKind;
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        let d = self.data_read(sort.data)?;
        let (shared, eliminated) = (d.elim_shared(), d.elim_prefix(sort.sort));
        if args.len() <= eliminated {
            return None;
        }
        let Tm::Elim(_, levels) = ts.get(elim) else {
            return None;
        };
        // the constructor, and what it is applied to after the parameters: its fields, and a path constructor's dimensions
        let (head, applied_to) = spine_of(ts, args[eliminated]);
        let (c, met): (_, Vec<TmId>) = match ts.get(head) {
            Tm::Con(c, fields) if applied_to.is_empty() => {
                (c, (0..fields.len()).map(|k| ts.arg(fields, k)).collect())
            }
            Tm::PathCon(c, _) => (c, applied_to.get(d.nparams()..)?.to_vec()),
            _ => return None,
        };
        let con = d.cons.get(c.con as usize).filter(|_| c.data == sort.data)?;
        let case = args[d.nparams() + d.nsorts() + c.con as usize];
        if met.len() != con.kinds.len() + con.dims as usize || !self.binds_its_dimensions(case, con)
        {
            return None;
        }
        // (a field of another type of a `mutual` block is eliminated by that type's eliminator, at the same motives and cases)
        let elim_of = |of: u32| match of == sort.sort {
            true => elim,
            false => ts.add(Tm::Elim(SortRef { sort: of, ..sort }, levels)),
        };
        // (the eliminator's levels are the declaration's, and then the motives')
        let at_levels: Vec<_> = (0..levels.len()).map(|i| ts.level_arg(levels, i)).collect();
        // the indices at which the recursive field `k` stands
        let indices_of = |k: usize, indices: antt_terms::syntax::Args| {
            let over: Vec<TmId> = (args[..d.nparams()].iter().chain(&met[..k]))
                .copied()
                .collect();
            if !indices.is_empty() {
                self.small_as_trees(&over, room)?;
            }
            self.charged(room, |s, spare| {
                let index = |j| {
                    let index = super::termmap::at_levels(ts, s, ts.arg(indices, j), &at_levels);
                    super::termmap::instantiate_sparing(ts, s, index, &over, spare)
                };
                (0..indices.len()).map(index).collect::<Vec<_>>()
            })
        };
        let mut given = Vec::new();
        for (k, (field, kind)) in met.iter().copied().zip(&con.kinds).enumerate() {
            given.push(field);
            match kind {
                FieldKind::Ext => {}
                FieldKind::Rec {
                    sort,
                    arity: 0,
                    indices,
                } => {
                    let indices = indices_of(k, *indices)?;
                    let its = args[..shared].iter().chain(&indices).chain([&field]);
                    given.push(its.fold(elim_of(*sort), |f, a| ts.add(Tm::App(f, *a))));
                }
                FieldKind::Rec {
                    sort,
                    arity,
                    indices,
                } if indices.is_empty() => {
                    let (elim, shared) = (elim_of(*sort), &args[..shared]);
                    given.push(self.hypothesis_of_a_function(elim, shared, field, *arity, room)?);
                }
                FieldKind::Rec { .. } => return None,
            }
        }
        given.extend(&met[con.kinds.len()..]);
        given.extend(&args[eliminated + 1..]);
        self.at_by_beta(case, &given, room)
    }

    /// Whether `case`, the case of the constructor `con`, is a λ over each field and hypothesis and then over each dimension. (A case may leave its dimensions unbound: a path
    /// that is named. To apply that takes another node than an application.)
    fn binds_its_dimensions(&self, mut case: TmId, con: &antt_terms::data::ConDecl) -> bool {
        use antt_terms::data::FieldKind;
        use antt_terms::syntax::Tm;
        if con.dims == 0 {
            return true;
        }
        let ts = self.terms();
        let recursive = |kind: &&FieldKind| matches!(kind, FieldKind::Rec { .. });
        for _ in 0..con.kinds.len() + con.kinds.iter().filter(recursive).count() {
            let Tm::Lam(_, under) = ts.get(case) else {
                return false;
            };
            case = under;
        }
        for _ in 0..con.dims {
            let Tm::ExtLam(_, under) = ts.get(case) else {
                return false;
            };
            case = under;
        }
        true
    }

    /// `f` at `given`, with the λs at the head of `f` taken off (β). The annotation of a typed binder goes with its λ, as in [`Self::beneath_its_binders`]. Arguments go
    /// beneath a `let` that would be applied: `(let y : ℕ = 0 in λ n. y) a`, for which antt synthesizes no type, is `let y : ℕ = 0 in y`. `None`: an argument is too
    /// large ([`Self::small_as_trees`]), or too little stack was left.
    fn at_by_beta(&self, f: TmId, given: &[TmId], room: &Unfolded) -> Option<TmId> {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        self.small_as_trees(given, room)?;
        self.charged(room, |s, spare| {
            let (mut f, mut left, mut lets) = (f, given.to_vec(), Vec::new());
            // (All the λs at the head are taken off in one pass: a pass for each would walk what the earlier ones put in again. What that makes may have λs at its
            // head in its turn.)
            loop {
                let (mut body, mut met) = (f, 0);
                // (a λ over a dimension too: a path constructor's case in [`Self::case_taken`], what is applied at dimensions in [`Self::comes_to`])
                while met < left.len()
                    && let Tm::Lam(_, under) | Tm::ILam(_, under) | Tm::ExtLam(_, under) =
                        ts.get(body)
                {
                    let past = super::termmap::past_the_annotation(ts, s, under);
                    (body, met) = (past.unwrap_or(under), met + 1);
                }
                if met > 0 {
                    f = super::termmap::instantiate_open_sparing(ts, s, body, &left[..met], spare);
                    left.drain(..met);
                    continue;
                }
                let Tm::Let(x, ty, value, under) = ts.get(f) else {
                    break;
                };
                if left.is_empty() {
                    break;
                }
                lets.push((x, ty, value));
                for a in &mut left {
                    *a = super::termmap::shift_sparing(ts, s, *a, 1, spare);
                }
                f = under;
            }
            let applied = left.iter().fold(f, |f, a| ts.add(Tm::App(f, *a)));
            (lets.into_iter().rev()).fold(applied, |body, (x, ty, value)| {
                ts.add(Tm::Let(x, ty, value, body))
            })
        })
    }

    /// The hypothesis of the recursive field `field`, a function of `arity` arguments into the type that `elim` at `shared` eliminates: `λ ȳ. elim shared (field ȳ)`, as the
    /// kernel's ι-rule has it (`FieldKind::Rec`). Where the field is itself a λ, `field ȳ` is its body. `None`: as for [`Self::case_taken`].
    fn hypothesis_of_a_function(
        &self,
        elim: TmId,
        shared: &[TmId],
        field: TmId,
        arity: u32,
        room: &Unfolded,
    ) -> Option<TmId> {
        use antt_terms::syntax::{Ix, Tm};
        let ts = self.terms();
        self.small_as_trees(shared, room)?;
        self.small_as_trees(&[field], room)?;
        self.charged(room, |s, spare| {
            let mut same = elim;
            for a in shared {
                let a = super::termmap::shift_sparing(ts, s, *a, arity, spare);
                same = ts.add(Tm::App(same, a));
            }
            // (The λs at the field's head are met by the first of the new variables, in their order. So the field's own binders become those variables as they stand,
            // and every index in the body beneath them, bound by one of them or free, grows by the number of new variables that are left: one pass, or none.)
            let (mut at, mut met) = (field, 0);
            while met < arity
                && let Tm::Lam(_, body) = ts.get(at)
            {
                (at, met) = (body, met + 1);
            }
            at = super::termmap::shift_sparing(ts, s, at, arity - met, spare);
            for i in (0..arity - met).rev() {
                at = ts.add(Tm::App(at, ts.add(Tm::Var(Ix(i)))));
            }
            let y = ts.name("y");
            (0..arity).fold(ts.add(Tm::App(same, at)), |body, _| {
                ts.add(Tm::Lam(y, body))
            })
        })
    }

    /// If the eliminator of `sort` has its motives and cases among `given` arguments and not yet what it eliminates: how many arguments it lacks up to that one, the
    /// indices among them.
    fn lacks_what_it_eliminates(&self, sort: SortRef, given: usize) -> Option<usize> {
        let d = self.data_read(sort.data)?;
        let needs = d.elim_shared() + d.sorts[sort.sort as usize].nindices as usize + 1;
        (d.elim_shared()..needs)
            .contains(&given)
            .then(|| needs - given)
    }

    /// Whether an eliminator, a definition whose name cannot be written or that antt numbered, a tuple, a λ over a dimension or a `let` stands at the head of `t`, beneath applications, also at
    /// dimensions, and projections: of a projection from such a `t`, or of its application at dimensions, [`Self::comes_to`] may have something to do.
    fn may_compute(&self, t: TmId) -> bool {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        let mut head = t;
        loop {
            head = match ts.get(head) {
                Tm::App(f, _) | Tm::Proj(f, _) => f,
                Tm::ExtApp(run) => ts.arg(run, 0),
                _ => break,
            };
        }
        matches!(
            ts.get(head),
            Tm::Elim(..) | Tm::Rec(..) | Tm::Let(..) | Tm::ExtLam(..)
        ) || self.is_headed_by_a_name_no_text_writes(head)
    }

    /// Whether a definition whose name cannot be written, or that antt numbered, stands at the head of `t`, beneath applications, also at dimensions, and projections.
    fn is_headed_by_a_name_no_text_writes(&self, t: TmId) -> bool {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        let mut head = t;
        loop {
            head = match ts.get(head) {
                Tm::App(f, _) | Tm::Proj(f, _) => f,
                Tm::ExtApp(run) => ts.arg(run, 0),
                _ => break,
            };
        }
        matches!(ts.get(head), Tm::Def(d, _) if self.numbered_by_antt(d) || self.cannot_be_written(d))
    }

    /// Whether antt synthesizes no type for the text of `t`, whatever stands around it: it is a λ with no type on its binder, a tuple or a record value, or a `let` around
    /// one. So it can be neither applied nor projected from.
    fn gives_no_type(&self, mut t: TmId) -> bool {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        loop {
            t = match ts.get(t) {
                Tm::Let(_, _, _, body) => body,
                Tm::Lam(_, body) => return !super::termmap::keeps_an_annotation(ts, body),
                Tm::ILam(..) | Tm::CLam(..) | Tm::LamP(..) | Tm::ExtLam(..) | Tm::Rec(..) => {
                    return true;
                }
                _ => return false,
            };
        }
    }

    /// Whether antt synthesizes a type for the text of `u`, by its form, as `antt_text::copy`'s `Walk::is_read_with_its_type` asks, and stricter: at its head
    /// stands a variable, a data or record type, a definition that can be written, or an eliminator, whose surface form states its motives. (Whether it has that form
    /// is [`Self::opens`]'s to say.) antt gives a `let` the type of its body, so a `let` counts if its body does.
    fn is_read_with_its_type(&self, u: TmId) -> bool {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        let mut head = u;
        loop {
            head = match ts.get(head) {
                Tm::App(f, _) | Tm::Proj(f, _) | Tm::Let(_, _, _, f) => f,
                Tm::ExtApp(run) => ts.arg(run, 0),
                Tm::Var(_) | Tm::DataTy(..) | Tm::RecordTy(..) | Tm::Elim(..) => return true,
                Tm::Def(d, _) => return !self.numbered_by_antt(d) && !self.cannot_be_written(d),
                _ => return false,
            };
        }
    }

    /// Whether `t` holds what a print always shows (`antt_text::copy`'s `always_shown`): a metavariable, or a level metavariable, which is a level parameter
    /// past the first `named`. The surface's `elim` leaves out the levels, the parameters and the indices, and is not written if one of them holds such a thing.
    /// It counts toward what the walk may look at ([`MOST_MEASURED`]). With nothing left to look at, `t` counts as holding such a thing, and the call keeps its mark.
    fn holds_what_is_always_shown(&self, t: TmId, named: u32, room: &Unfolded) -> bool {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        let open = |ls: antt_terms::syntax::LevelArgs| {
            (0..ls.len()).any(|i| !ts.level_arg(ls, i).params_below(named))
        };
        let most = (room.to_measure()).map_or(0, |left| left.min(crate::report::GOAL_PRINT_CAP));
        let (mut todo, mut met) = (vec![t], crate::hash::Set::<TmId>::default());
        while let Some(part) = todo.pop() {
            if !met.insert(part) {
                continue;
            }
            let shown = match ts.get(part) {
                Tm::Meta(_) => true,
                Tm::Type(l) => !ts.get_level(l).params_below(named),
                Tm::Def(_, ls) | Tm::DataTy(_, ls) | Tm::RecordTy(_, ls) => open(ls),
                Tm::Elim(_, ls) | Tm::PathCon(_, ls) => open(ls),
                _ => false,
            };
            if shown || met.len() > most {
                room.measured(met.len());
                return true;
            }
            ts.each_child(part, &mut |child| todo.push(child));
        }
        room.measured(met.len());
        false
    }

    /// The whole name of `item`.
    fn whole_name(&self, item: antt_text::copy::Referent) -> Option<&'a std::sync::Arc<str>> {
        use antt_text::copy::Referent;
        let data = |d| self.globals.data(d);
        match item {
            Referent::Def(d) => self.globals.def(d).map(|d| &d.name),
            Referent::Sort(s) => {
                (data(s.data).and_then(|d| d.sorts.get(s.sort as usize))).map(|s| &s.name)
            }
            Referent::Con(c) => {
                (data(c.data).and_then(|d| d.cons.get(c.con as usize))).map(|c| &c.name)
            }
            Referent::Record(r) => self.globals.record(r).map(|r| &r.name),
            _ => None,
        }
    }

    /// Whether `item` would be printed as the mark `‹out of reach …›` if no shorter text stood for it ([`Self::out_of_reach`], which lists its answer as read).
    fn is_out_of_reach(&self, item: antt_text::copy::Referent) -> bool {
        let way = self
            .whole_name(item)
            .and_then(|whole| self.out_of_reach(whole));
        way.is_some_and(|it| it.is_out_of_reach())
    }

    /// Whether no text of this module stands for `item`, a data type, a constructor or a record type: it is private to another module
    /// ([`Self::private_elsewhere`]), or out of reach.
    fn has_no_text(&self, item: antt_text::copy::Referent) -> bool {
        (self.whole_name(item)).is_some_and(|whole| self.private_elsewhere(item, whole))
            || self.is_out_of_reach(item)
    }

    /// Whether a path leads to `node`.
    pub(crate) fn a_path_leads_to(&self, node: antt_terms::syntax::Tm) -> bool {
        use antt_terms::syntax::Tm;
        use antt_text::copy::Referent;
        let item = match node {
            Tm::Def(d, _) if self.can_be_written_here(d) => Referent::Def(d),
            Tm::Con(c, _) | Tm::PathCon(c, _) => Referent::Con(c),
            Tm::DataTy(s, _) => Referent::Sort(s),
            Tm::RecordTy(r, _) => Referent::Record(r),
            _ => return false,
        };
        let elsewhere = |whole: &str| self.short(whole) == whole && self.module_of(whole).is_some();
        self.whole_name(item).is_some_and(|it| elsewhere(it)) && !self.has_no_text(item)
    }

    /// Whether the eliminator of `sort` at `levels` and `args` is written `elim x as (…) [ … ]`, and antt reads that. If so: which of `args` is eliminated, and each case that
    /// is written applied, with what is applied. The tests are those of `antt_text::copy`'s `open_an_elim_keeping` and `nothing_always_shown_is_left_out`, or stricter:
    /// - applied as far as what it eliminates. Over a `mutual` block it is `as P Q`, with the cases of every type;
    /// - no implicit field that is recursive; each constructor's name can be written; a case that binds fewer than the fields and their hypotheses has a type to give under its
    ///   λs, since it is written applied to the rest, `tt n x ↦ (elim n as … [ … ]) x`. (So is a path constructor's case to the dimensions that it does not bind, `loop i ↦ p i`.)
    /// - no metavariable in what the form leaves out ([`Self::holds_what_is_always_shown`]);
    /// - what is eliminated tells its type: a variable, a definition, an eliminator or a `coe` stands at its head. Or it is itself a composition: the copier writes that
    ///   with its type there, `elim (let x : A = hcom … in x) as …`. Not one that stands beneath an application or a projection. At the head of
    ///   an application the copier writes no type, and antt refuses `elim (hcom … a) as …`, as it does `elim nil as …`. One that is projected from, or applied to a
    ///   dimension, would be read: to say no to those too is the simpler test, and errs toward the mark.
    fn opens(
        &self,
        sort: SortRef,
        levels: antt_terms::syntax::LevelArgs,
        args: &[TmId],
        room: &Unfolded,
    ) -> Option<(usize, Vec<(usize, TmId)>)> {
        use antt_terms::data::FieldKind;
        use antt_terms::syntax::{ConRef, Tm};
        let ts = self.terms();
        let d = self.data_read(sort.data)?;
        let (parameters, indices) = (d.nparams(), d.sorts[sort.sort as usize].nindices as usize);
        let needs = d.elim_shared() + indices + 1;
        if args.len() < needs {
            return None;
        }
        let named = room.levels_named.get() as u32;
        let left_out = (args[..parameters].iter()).chain(&args[needs - 1 - indices..needs - 1]);
        if (0..levels.len()).any(|i| !ts.level_arg(levels, i).params_below(named))
            || left_out
                .into_iter()
                .any(|a| self.holds_what_is_always_shown(*a, named, room))
        {
            return None;
        }
        let telescopes = self.telescopes_read();
        let mut applied = Vec::new();
        for (k, con) in d.cons.iter().enumerate() {
            let c = ConRef {
                data: sort.data,
                con: k as u32,
            };
            let item = antt_text::copy::Referent::Con(c);
            let recursive = |kind: &FieldKind| matches!(kind, FieldKind::Rec { .. });
            let implicit = telescopes(item).is_some_and(|fields| {
                (fields.iter().zip(&con.kinds)).any(|(field, kind)| {
                    *field != antt_text::copy::Position::Explicit && recursive(kind)
                })
            });
            if implicit || self.has_no_text(item) {
                return None;
            }
            let binds = con.kinds.len() + con.kinds.iter().filter(|kind| recursive(kind)).count();
            let case = parameters + d.nsorts() + k;
            let mut body = args[case];
            for _ in 0..binds {
                let Tm::Lam(_, under) = ts.get(body) else {
                    if self.gives_no_type(body) {
                        return None;
                    }
                    applied.push((case, body));
                    break;
                };
                body = under;
            }
        }
        let mut head = args[needs - 1];
        if let Tm::HCom(..) = ts.get(head) {
            return Some((needs - 1, applied));
        }
        loop {
            head = match ts.get(head) {
                Tm::App(f, _) | Tm::Proj(f, _) => f,
                Tm::ExtApp(parts) => ts.arg(parts, 0),
                Tm::Var(_) | Tm::Def(..) | Tm::Elim(..) | Tm::Coe(..) => {
                    return Some((needs - 1, applied));
                }
                _ => return None,
            };
        }
    }

    /// `t` with the λs at its head η-contracted, all or none: `λ p. λ q. op a p q` is `op a`; `λ k. W (V k)` and `λ x. λ y. f x x y` stay.
    /// (η for functions is definitional: docs/kernel/core.md.) Only where a definition is applied beneath the λs and no dropped argument
    /// stands at an implicit position of it: antt reads the text `op` of `op : {A : Type 0} → A → T` with an `{A}` inserted, so that text
    /// does not stand for `λ A x. op {A} x`.
    /// `None`: too little stack was left.
    fn eta_contracted(&self, t: TmId) -> Option<TmId> {
        use antt_terms::syntax::{Ix, Tm};
        let ts = self.terms();
        // (how many λs stand at the head, and what stands beneath them)
        let (mut lams, mut inner) = (0, t);
        while let Tm::Lam(_, b) = ts.get(inner) {
            (lams, inner) = (lams + 1, b);
        }
        // (from the innermost λ out: its variable is the last argument, and stands nowhere else)
        let mut contracted = 0;
        while contracted < lams
            && let Tm::App(f, u) = ts.get(inner)
            && ts.get(u) == Tm::Var(Ix(0))
            && !antt_text::print::occurs(ts, f, 0)
        {
            // (the variable does not occur, so nothing is put in for it: the other free variables come down by one)
            let lowered = super::termmap::outside_a_task(self.stack(), |s| {
                super::termmap::subst0(ts, s, f, u)
            });
            let lowered = match lowered {
                Ok(lowered) => lowered,
                Err(met) => {
                    self.felt(&met);
                    return None;
                }
            };
            (inner, contracted) = (lowered, contracted + 1);
        }
        // (all or none: `λ x. Op x x` for `λ x y. Op x x y` would be no shorter to read)
        if contracted < lams || lams == 0 {
            return Some(t);
        }
        let (mut head, mut kept) = (inner, 0);
        while let Tm::App(f, _) = ts.get(head) {
            (head, kept) = (f, kept + 1);
        }
        let read_alike = match ts.get(head) {
            // (One with no row is turned down by the caller's scan. Of a variable's positions nothing is known here: its type may take
            // an implicit argument too, and an argument of the shorthand may come to stand in its place.)
            Tm::Def(d, _) => self.table.row_of_definition(d).is_some_and(|g| {
                let mut gone = self.row(g).telescope.iter().skip(kept).take(lams);
                gone.all(Option::is_none)
            }),
            _ => false,
        };
        Some(if read_alike { inner } else { t })
    }

    /// The call that `t`, an application of an eliminator, is displayed as (`shown_calls`) where the symbols `assumed` hold
    /// and the task has looked through the bodies `read`. A function is shown so only if
    /// - the task has unfolded it, or another function of its `mutual` block ([`super::BodiesRead`]);
    /// - it equals its body there: it is no sealed constant, or each symbol of its seal is among `assumed` or is entailed by one of them;
    /// - it has a row, for a definition that the user wrote.
    ///
    /// Two functions may have one eliminator (`plus n m`, and `m + n` that matches on its second argument). Each is convertible with the
    /// application. The one is shown that this declaration unfolds by its own line; failing that, one of this module or of a module above
    /// it; then one that the header brings; then any other, by its whole name. Of two alike in that, the one whose whole name comes first.
    ///
    /// What is shown hangs on the term, on which bodies the task has read, and on the rows and the bodies of the definitions that the answer
    /// went by. All of those are among the group's reads.
    ///
    /// `written`: the calls that the read-back of a normal form kept, sorted by `computed`. One of them is shown in the place of what it has computed to.
    ///
    /// `context`, `blocks`: the variables among which an argument that nothing tells is chosen, and the `module _` blocks that the place lies in
    /// ([`Self::choose_from_the_context`]).
    fn shown_call(
        &self,
        t: TmId,
        assumed: &super::LineSymbols,
        read: &super::BodiesRead,
        written: &[antt_text::readback::WrittenCall],
        (room, standing): (&Unfolded, antt_text::copy::Standing),
        (mut context, blocks): (super::shown_calls::Context<'_>, &super::ModulePrefix),
    ) -> Option<antt_text::copy::ShownCall> {
        let how = (true, Some(context));
        let kept = self.kept_for(t, written, standing, room);
        let mut call = self.call_read(t, assumed, read, kept.as_slice(), Some(room), how)?;
        let told: Vec<bool> = call.args.iter().map(Option::is_some).collect();
        // (a variable that no text can name is not chosen for a blank)
        context.unnameable = &[];
        // (with a blank that nothing decides the call does not paste, and the eliminator does)
        if self.choose_from_the_context(&mut call, context, Some(blocks)) && self.stays(t, room) {
            return None;
        }
        let only_by_a_line = self.a_line_names(call.shown, room)
            && self.cannot_be_written(call.shown)
            && self.stays(t, room);
        let mut shown = antt_text::copy::ShownCall::new(
            call.shown,
            call.levels,
            (call.args.into_iter().zip(told))
                .map(|(arg, told)| {
                    use antt_text::copy::ShownArg;
                    let arg = arg?;
                    Some(match (told, self.at_the_place(&arg)) {
                        (true, Some(term)) => ShownArg::new(term, 0, Vec::new()),
                        (true, None) => ShownArg::new(arg.body, arg.beneath, arg.bound),
                        (false, _) => ShownArg::chosen(arg.body),
                    })
                })
                .collect(),
            call.matched,
        );
        shown.only_by_a_line = only_by_a_line;
        Some(shown)
    }

    /// Whether a `use` line in force brings a name that passes something to `d`.
    fn a_line_names(&self, d: DefId, room: &Unfolded) -> bool {
        use crate::scope::OpenedFrom;
        let (Some(g), Some(def)) = (self.table.row_of_definition(d), self.globals.def(d)) else {
            return false;
        };
        let brings = |o: &crate::scope::OpenedHere| match &o.head {
            OpenedFrom::Used(it, _) => *it == g,
            OpenedFrom::UsedBehind(all) => all.paths.binary_search_by_key(&g, |it| it.0).is_ok(),
            _ => false,
        };
        let mut applied = self.table.home.ways.at_levels_to(&def.name);
        applied.next().is_some() || room.opened.iter().any(brings)
    }

    /// The operator by which a type of paths is written at `place`: one that is defined as that type, whose body the task has read, as for [`Self::shown_call`], and that is read in operator
    /// form there. Of several, the one whose whole name comes first.
    fn operator_for_paths(&self, place: &super::Place) -> Option<DefId> {
        // (a text with no module's name is held to the plain printer)
        (!self.table.home.prefix.is_empty()).then_some(())?;
        let index = self.table.shown_calls_now(self.globals);
        let read = Vec::from_iter(
            index
                .paths
                .iter()
                .filter(|d| place.read.holds(**d))
                .copied(),
        );
        drop(index);
        let serves = |d: DefId| {
            let whole = self.def_read(d)?.name.clone();
            self.def_body_read(d);
            let of_a_block = (self.table.row_in_a_block(KernelRef::Def(d)))
                .and_then(|g| self.row(g).module.shared_with(&place.blocks))
                .is_some_and(|shared| shared != (0, 0));
            let reads = self.in_operator_form_at(place, &whole, self.written(&whole));
            (reads && !of_a_block && !self.cannot_be_written(d)).then_some((whole, d))
        };
        Some(read.into_iter().filter_map(serves).min()?.1)
    }

    /// The call of `written` (sorted by `computed`) that was kept for `t`, as a call of the place where `t` stands: beneath the `let`s of [`Self::beneath_lets`] it is shifted as the term was. `None`: no call was
    /// kept for `t`, or `t` stands at another depth.
    fn kept_for(
        &self,
        t: TmId,
        written: &[antt_text::readback::WrittenCall],
        standing: antt_text::copy::Standing,
        room: &Unfolded,
    ) -> Option<antt_text::readback::WrittenCall> {
        let was = room.moved.borrow().was(t);
        let kept = written.get(written.partition_point(|kept| kept.computed < was));
        let kept = kept.filter(|kept| kept.computed == was)?;
        let (depth, lets) = (standing.depth as u32, room.bound.borrow().len() as u32);
        (depth == kept.depth + lets).then_some(())?;
        if lets == 0 {
            return Some(*kept);
        }
        let under = kept.depth.checked_sub(standing.context as u32)?;
        let call = self.charged(room, |s, spare| {
            let moved = &mut room.moved.borrow_mut();
            moved.shift(self.terms(), s, (kept.call, under), lets, spare)
        })?;
        Some(antt_text::readback::WrittenCall {
            computed: t,
            call,
            depth,
            ..*kept
        })
    }

    /// `arg`, which the match found beneath binders of the eliminator, `λ ȳ. body`, as a term of the place where the eliminator stands. The body mentions none of those binders but `ȳ`, so it is the
    /// same term but for the numbers of its variables. The copier asks nothing of an argument that stands in a deeper context: it would tell no implicit argument and no level, and those
    /// would be written out, `map {A = A} {B = B} f xs`. Each of `ȳ` gets a λ over a term. (Were one of them a dimension, the kernel's
    /// own form would be another λ. No text is known that comes to that.) `None`: it stands beneath none, and is such a term already; or too little stack was left.
    ///
    /// # Panics
    /// If the body mentions a binder that it stands beneath and does not bind ([`super::shown_calls::Solution`]).
    fn at_the_place(&self, arg: &super::shown_calls::Solution) -> Option<TmId> {
        use antt_terms::syntax::{Ix, Tm};
        if arg.beneath == 0 {
            return None;
        }
        let (ts, binds) = (self.terms(), arg.bound.len() as u32);
        let made = super::termmap::outside_a_task(self.stack(), |s| {
            let renumbered = &mut |_: &mut _, under: u32, i: Ix| {
                let free = i.0.checked_sub(under)?;
                let now = match arg.beneath.checked_sub(1 + free) {
                    // (one of the binders that it stands beneath: one of `ȳ`)
                    Some(level) => {
                        let which = arg.bound.iter().position(|(l, _)| *l == level);
                        binds - 1 - which.expect("it mentions no other of them") as u32
                    }
                    None => free - arg.beneath + binds,
                };
                Some(ts.add(Tm::Var(Ix(now + under))))
            };
            let body = super::termmap::map_vars_with(ts, s, arg.body, 0, false, renumbered);
            (arg.bound.iter().rev()).fold(body, |body, (_, x)| {
                ts.add(Tm::Lam(x.unwrap_or_else(|| ts.name("x")), body))
            })
        });
        match made {
            // (The λs are the match's own, made for `F ȳ` in the function's text. Where they only apply a definition they are taken off again: `map entry xs`, not `map (λ x. entry x) xs`.)
            Ok(term) => Some(self.eta_contracted(term).unwrap_or(term)),
            Err(met) => {
                self.felt(&met);
                None
            }
        }
    }

    /// Whether the stuck eliminator `t` can be shown as it is ([`Self::can_be_written`]). It is paid for once.
    fn stays(&self, t: TmId, room: &Unfolded) -> bool {
        let paid = room.stay.borrow().contains(&t);
        paid || (room.trying(|| self.can_be_written(t, room).then_some(()))).is_some()
    }

    /// Where the match found nothing for an argument of `call`, a variable of `context` that has the argument's declared type stands for it, if there is
    /// one, or else a field of one or a closed term ([`super::shown_calls::Index::fill`]). The function's declared type counts as read. `blocks`: the `module _` blocks that the place lies in. Of a function
    /// that was declared under some of them the bare name is written, which means the call at those blocks' own variables ([`Self::inside_the_blocks_at`]): so
    /// those stand for its first arguments, and nothing is chosen there. `None`: the call is written with all its arguments, wherever the place lies.
    /// The answer: whether a blank is known to be left that no type decides and that antt does not look up.
    fn choose_from_the_context(
        &self,
        call: &mut super::shown_calls::Read,
        context: super::shown_calls::Context<'_>,
        blocks: Option<&super::ModulePrefix>,
    ) -> bool {
        use antt_terms::syntax::Tm;
        // (no variable and no field is on offer: the types of the text's variables are not known)
        let untold = context.variables.is_empty() && context.fields.is_none();
        if untold || call.args.iter().all(Option::is_some) {
            return false;
        }
        let ts = self.terms();
        let Some(mut rest) = self.def_read(call.shown).map(|def| def.ty) else {
            return false;
        };
        // (a sealed constant has the type `A [ψ ↦ u]`)
        if let Tm::SubTy(of, _, _) = ts.get(rest) {
            rest = of;
        }
        // (A type that ends in a name for a function type, `List Val → ℕ → W 𝓤 Val`, is not looked behind. The arguments that fall inside the name have their types in
        // what is left, `rest`.)
        let mut domains = Vec::with_capacity(call.args.len());
        for _ in &call.args {
            let Tm::Pi(_, domain, codomain) = ts.get(rest) else {
                break;
            };
            domains.push(domain);
            rest = codomain;
        }
        let index = (self.table.common.shown_calls.read())
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let declared = (&domains[..], rest);
        let natives = self.native_bindings();
        let own = (self.table.row_in_a_block(KernelRef::Def(call.shown)))
            .and_then(|g| self.row(g).module.shared_with(blocks?))
            .map_or(0, |(_, variables)| variables as usize);
        // (asking notes a look at the row, so only where a variable that no text can name is on offer)
        let may_be_left_out: Vec<bool> = match context.unnameable.is_empty() {
            true => Vec::new(),
            false => {
                use antt_text::copy::{Position, Referent, Told};
                let telescope = (self.telescopes_read())(Referent::Def(call.shown));
                (telescope.as_deref().unwrap_or(&[]).iter())
                    .map(|it| matches!(it, Position::Implicit { told_by, .. } if *told_by != Told::BY_NONE))
                    .collect()
            }
        };
        // (Out of stack: the blanks stay. Which of the two is shown then hangs on how much stack was left, so this goal goes into no record.)
        let binders = (own, &may_be_left_out[..]);
        let constant = |sort| self.constant_of(sort);
        let stack = self.stack();
        let undecided = index.fill(
            ts, stack, call, declared, binders, context, natives, &constant,
        );
        let Ok(undecided) = undecided else {
            self.limit_felt(super::error::Limit::Stack);
            return false;
        };
        !undecided.is_empty() && {
            use antt_text::copy::{Position, Referent};
            let telescope = (self.telescopes_read())(Referent::Def(call.shown));
            let at = |k: usize| telescope.as_deref().and_then(|it| it.get(k));
            let looked_up =
                |k: usize| matches!(at(k), Some(Position::Implicit { name, .. }) if name.instance);
            undecided.into_iter().any(|k| !looked_up(k))
        }
    }

    /// The first constructor of `sort`, a type with no indices, that has no field and no dimension, and that a text here can write.
    fn constant_of(&self, sort: SortRef) -> Option<antt_terms::syntax::ConRef> {
        let data = self.data_read(sort.data)?;
        let its = data
            .sorts
            .get(sort.sort as usize)
            .filter(|it| it.nindices == 0)?;
        (its.cons.iter())
            .map(|&con| antt_terms::syntax::ConRef {
                data: sort.data,
                con,
            })
            .filter(|c| data.con(*c).fields.is_empty() && data.con(*c).dims == 0)
            .find(|c| !self.has_no_text(antt_text::copy::Referent::Con(*c)))
    }

    /// For [`super::shown_calls::Context::fields`]: the fields that a text here can name, of each of `variables` whose type is a declared record at all its parameters. `over`: how many
    /// variables the context has.
    fn fields_in_view(
        &self,
        over: u32,
        variables: &[(u32, TmId)],
    ) -> super::shown_calls::FieldsInView {
        use antt_terms::syntax::{Ix, Tm};
        use antt_text::copy::{Position, Referent};
        let (ts, mut found) = (self.terms(), Vec::new());
        let telescopes = self.telescopes_read();
        let done = super::termmap::outside_a_task(self.stack(), |s| {
            for &(level, ty) in variables {
                let (head, mut before) = spine_of(ts, ty);
                let Tm::RecordTy(id, levels) = ts.get(head) else {
                    continue;
                };
                let Some(record) = (self.record_read(id)).filter(|it| it.nparams() == before.len())
                else {
                    continue;
                };
                let levels: Vec<_> = (0..levels.len()).map(|k| ts.level_arg(levels, k)).collect();
                let variable = ts.add(Tm::Var(Ix(over - 1 - level)));
                for k in 0..record.fields.len() {
                    let (label, declared) = ts.field(record.fields, k);
                    // (antt would put implicit arguments behind such a field. The telescope is that of `R.f`, which begins with the parameters and the record.)
                    let implicit = |at: &Position| matches!(at, Position::Implicit { .. });
                    let telescope = telescopes(Referent::Field(id, k as u32));
                    let own = record.nparams() + 1;
                    let bare = !telescope.is_some_and(|it| it.iter().skip(own).any(implicit));
                    if bare && !self.field_is_hidden(id, k) {
                        let declared = super::termmap::at_levels(ts, s, declared, &levels);
                        let ty = super::termmap::instantiate(ts, s, declared, &before);
                        found.push((level, label, ty));
                    }
                    before.push(ts.add(Tm::Proj(variable, label)));
                }
            }
        });
        if let Err(met) = done {
            self.felt(&met);
        }
        found.into()
    }

    /// The whole name of `d`, for the words of the audit's panic (`crate::session::audit_shown_calls`).
    pub(crate) fn name_of_a_definition(&self, d: DefId) -> String {
        (self.globals.def(d)).map_or_else(|| format!("<def #{}>", d.0), |def| def.name.to_string())
    }

    /// Whether a call of `d` can be shown by the name of `d`: the user wrote the definition.
    pub(crate) fn is_a_written_definition(&self, d: DefId) -> bool {
        (self.table.row_of_definition(d))
            .is_some_and(|g| self.row(g).kind == crate::scope::GlobalKind::Def)
    }

    pub(crate) fn is_a_pattern(&self, d: DefId) -> bool {
        (self.table.row_of_definition(d)).is_some_and(|g| self.row(g).pattern)
    }

    /// Whether a text of this module can write the name of `d` ([`Self::cannot_be_written`]), and antt did not make and number it.
    pub(crate) fn can_be_written_here(&self, d: DefId) -> bool {
        !self.numbered_by_antt(d) && !self.cannot_be_written(d)
    }

    /// Whether every eliminator that waits in `t`, the term of a stuck value, is shown as a call ([`Self::shown_call`]) of which each argument is
    /// told: the outermost, the one that it waits on, and so on down to what is no elimination. The read-back keeps a call of its own only where the answer is no. The answer is not in all
    /// things what the display then does: it is yes of a function whose name the place cannot write, which the display prints unfolded (the case "beneath a projection, and
    /// beneath binders", lists where the two differ).
    pub(crate) fn eliminators_are_shown_as_calls(
        &self,
        mut t: TmId,
        assumed: &super::LineSymbols,
        read: &super::BodiesRead,
    ) -> bool {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        loop {
            if super::shown_calls::is_an_elimination(ts, t) {
                // (no variable's type is known here: where one is wanted the read-back keeps its own call)
                let how = (false, Some(Default::default()));
                let Some(call) = self.call_read(t, assumed, read, &[], None, how) else {
                    // (A projection that is no function's own component: `(gv v).1`. The copier, which is told no call for the whole either, goes on to what stands beneath it.)
                    let Tm::Proj(of, _) = ts.get(head_of(ts, t)) else {
                        return false;
                    };
                    t = of;
                    continue;
                };
                // (a call that stands written, or is read off the eliminator's closure, says more than one with a blank)
                let (Some(Some(stuck_on)), true) = (
                    call.args.get(call.matched),
                    call.args.iter().all(Option::is_some),
                ) else {
                    return false;
                };
                t = stuck_on.body;
                continue;
            }
            match ts.get(t) {
                Tm::App(of, _) | Tm::Proj(of, _) => t = of,
                Tm::ExtApp(run) => t = ts.arg(run, 0),
                _ => return true,
            }
        }
    }

    /// The calls that an eliminator in a function's body may be, if they can be shown by name. The function's body counts as read.
    pub(crate) fn clauses(
        &self,
        motive: super::shown_calls::Eliminator,
    ) -> Vec<antt_text::readback::EliminatorOf> {
        let index = self.table.shown_calls_now(self.globals);
        let had_come = |d| self.table.had_come(antt_terms::globals::ItemRef::Def(d));
        let all = index.clauses(motive, had_come);
        if all.len() > 8
            || !all
                .iter()
                .all(|it| self.is_a_written_definition(it.0.function))
        {
            return Vec::new();
        }
        let one = |(clause, holder): &&(antt_text::readback::EliminatorOf, DefId)| {
            self.def_body_read(*holder);
            clause.clone()
        };
        all.iter().map(one).collect()
    }

    /// [`super::shown_calls::Index::by_cases`], where the symbols `assumed` hold. The body that the answer goes by counts as read. A sealed function that does not equal its body
    /// there gets no answer: its call does not unfold, so nothing hangs on the answer, and a group that has not read the body is not to hang on it.
    pub(crate) fn by_cases(
        &self,
        d: DefId,
        assumed: &super::LineSymbols,
    ) -> Option<antt_text::readback::ByCases> {
        if !self.equals_its_body(d, assumed) {
            return None;
        }
        let index = self.table.shown_calls_now(self.globals);
        let (kind, holder) = index.by_cases(d)?;
        self.def_body_read(holder);
        Some(kind)
    }

    /// [`super::shown_calls::Index::is_a_memo_of`]
    pub(crate) fn is_a_memo_of(&self, d: DefId, step: TmId) -> bool {
        let index = self.table.shown_calls_now(self.globals);
        index.is_a_memo_of(d, step)
    }

    /// [`super::shown_calls::Index::is_a_memo`]
    pub(crate) fn is_a_memo(&self, d: DefId) -> bool {
        self.table.is_a_memo_or_a_step(self.globals, d)[0]
    }

    /// [`super::shown_calls::Index::is_a_step`]
    pub(crate) fn is_a_step(&self, d: DefId) -> bool {
        self.table.is_a_memo_or_a_step(self.globals, d)[1]
    }

    /// Whether the definition `d` equals its body where the symbols `assumed` hold: it is no sealed constant, or each symbol of its seal is among them or is
    /// entailed by one of them, standing in the bound of a symbol that holds.
    fn equals_its_body(&self, d: DefId, assumed: &super::LineSymbols) -> bool {
        use antt_terms::globals::DefBody;
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        let symbols_of = |phi: TmId, symbols: &mut Vec<DefId>| {
            let (mut parts, mut only_symbols) = (vec![phi], true);
            while let Some(phi) = parts.pop() {
                match ts.get(phi) {
                    Tm::CofAnd(a, b) => parts.extend([a, b]),
                    Tm::CofSym(s) => symbols.push(s),
                    Tm::CofTop => {}
                    _ => only_symbols = false,
                }
            }
            only_symbols
        };
        let holds = |symbol: DefId| {
            let all = assumed.with_what_they_entail(|s, below| {
                if let Some(DefBody::Symbol(bound)) = self.globals.def(s).map(|d| d.body) {
                    symbols_of(bound, below);
                }
            });
            all.contains(&symbol)
        };
        let Some(def) = self.globals.def(d) else {
            return false;
        };
        match (def.body, ts.get(def.ty)) {
            (DefBody::Checked(_), _) => true,
            (DefBody::Sealed, Tm::SubTy(_, psi, _)) => {
                let mut seal = Vec::new();
                symbols_of(psi, &mut seal) && seal.into_iter().all(holds)
            }
            _ => false,
        }
    }

    /// If `d` is a sealed definition, `d : A [ψ ↦ d.@unfolding]` (spec §4.14; with a proof, as [`Self::by_the_sealed_name`] says), and `ψ` holds at the place that `room` is of: what `d` equals there, at `levels`. By the
    /// owner's rule a private definition may stand in a body that other modules see if that body's `unfolding` line names it. Whoever unfolds that
    /// body unfolds the private definition with it, since the one symbol entails the other: so there its name, which cannot be written, gives way to its body. The
    /// type of `d` is listed as read.
    fn what_holds_its_body(
        &self,
        d: DefId,
        levels: antt_terms::syntax::LevelArgs,
        room: &Unfolded,
    ) -> Option<TmId> {
        use antt_terms::globals::DefBody;
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        if !matches!(self.globals.def(d)?.body, DefBody::Sealed)
            || !self.equals_its_body(d, &room.assumed)
        {
            return None;
        }
        let Tm::SubTy(_, _, equals) = ts.get(self.def_read(d)?.ty) else {
            return None;
        };
        let at: Vec<_> = (0..levels.len()).map(|i| ts.level_arg(levels, i)).collect();
        self.charged(room, |s, _| super::termmap::at_levels(ts, s, equals, &at))
    }

    /// `d` at `levels` and `args`, written by the name of the sealed definition `f` whose body `d` holds. antt admits a definition that does
    /// not unfold everywhere as `f : A [ψ ↦ f.@unfolding *]`, and its body as the ordinary definition `f.@unfolding`, which no text can write (spec
    /// §4.14). Where `ψ` holds the two are equal, and `f` is what the author wrote. The holder takes a proof first if the body was elaborated under symbols
    /// of its own; a call of `f` takes none. `None`: `d` is no such holder, `f` does not unfold where `assumed` hold, or the name of `f` cannot be written either, be it
    /// private elsewhere or of antt's own making.
    ///
    /// `f` is found by the holder's name and then held to its type, which names the holder. What is shown hangs on that type, which is listed as read, and on
    /// the row of `f`.
    fn by_the_sealed_name(
        &self,
        d: DefId,
        levels: antt_terms::syntax::LevelArgs,
        args: &[TmId],
        assumed: &super::LineSymbols,
    ) -> Option<TmId> {
        use antt_terms::syntax::Tm;
        let ts = self.terms();
        let whole = &self.globals.def(d)?.name;
        let f = self.globals.lookup(Made::Unfolding.above(whole)?)?;
        let Tm::SubTy(_, _, equals) = ts.get(self.def_read(f)?.ty) else {
            return None;
        };
        let (held, proofs) = spine_of(ts, equals);
        if !matches!(ts.get(held), Tm::Def(held, _) if held == d)
            || args.len() < proofs.len()
            // (not the constant that antt makes of an `unfold … in`, `x.@unfold-1`, which no text can write either)
            || !self.is_a_written_definition(f)
            || !self.equals_its_body(f, assumed)
            || self.cannot_be_written(f)
        {
            return None;
        }
        // (a mention of a sealed definition is a reference like any other: spec §4.14, "A mention")
        let mention = ts.add(Tm::Def(f, levels));
        Some((args[proofs.len()..].iter()).fold(mention, |call, a| ts.add(Tm::App(call, *a))))
    }

    /// `Some` if the type of `d`, unfolded where `assumed` hold, has one element at most by its shape: an empty type, `∥ A ∥₁`, a path with both ends or `Id` in a set,
    /// or a record of or a function into such. `None` at a definition that stays shut, or when the steps run out.
    fn gives_a_proof(&self, d: DefId, assumed: &super::LineSymbols) -> Option<()> {
        use antt_terms::{data::FieldKind, globals::DefBody, syntax::Tm};
        let ts = self.terms();
        // (scopes: each has its variable's value with that value's scope, if known, and its parent; 0 is the empty scope, its own parent)
        let mut binders = vec![(None, 0)];
        let under = |all: &mut Vec<_>, around: usize, given: Option<(TmId, usize)>| {
            all.push((given, around));
            all.len() - 1
        };
        // (`set`: beneath a path or `Id`, where being a set is enough)
        let (mut todo, mut left) = (vec![(self.globals.def(d)?.ty, 0, false)], 256u32);
        while let Some((mut it, mut at, mut set)) = todo.pop() {
            let mut args = Vec::new();
            let (of_an_item, parts) = loop {
                left = left.checked_sub(1)?;
                (it, at) = match ts.get(it) {
                    Tm::SubTy(base, ..) => (base, at),
                    Tm::App(f, u) => {
                        args.push((u, at));
                        (f, at)
                    }
                    Tm::Pi(.., end) => (end, under(&mut binders, at, None)),
                    Tm::Lam(_, body) | Tm::ILam(_, body) | Tm::LamP(_, body) => {
                        (body, under(&mut binders, at, args.pop()))
                    }
                    Tm::Let(_, _, value, body) => {
                        (body, under(&mut binders, at, Some((value, at))))
                    }
                    Tm::Var(i) => binders[(0..i.0).fold(at, |at, _| binders[at].1)].0?,
                    Tm::Def(e, _) => {
                        match (ts.get(self.def_read(e)?.ty), self.globals.def(e)?.body) {
                            (Tm::SubTy(.., equals), DefBody::Sealed) => {
                                (self.equals_its_body(e, assumed).then_some(equals)?, 0)
                            }
                            _ => (self.def_body_read(e)?.held()?, 0),
                        }
                    }
                    Tm::Ext(..) => {
                        let (dimensions, family, faces) = ts.ext_parts(it)?;
                        set |= dimensions.len() == 1 && ts.as_path_boundary(faces).is_some();
                        let beneath = |at, _| under(&mut binders, at, None);
                        (family, dimensions.iter().fold(at, beneath))
                    }
                    Tm::RecTy(fields) => break (false, vec![(fields, &[][..])]),
                    Tm::RecordTy(r, _) => {
                        break (true, vec![(self.record_read(r)?.fields, &[][..])]);
                    }
                    Tm::DataTy(s, _) => match self.data_read(s.data)? {
                        it if &*it.sorts[0].name == "Prim.∥◌∥₁" => {
                            break (true, Vec::new());
                        }
                        it if &*it.sorts[0].name == "Prim.Id" => {
                            set = true;
                            std::mem::take(&mut args).pop()?
                        }
                        it => {
                            // (such data is a set if its fields that do not recurse are)
                            let plain = matches!(&it.sorts[..], [one] if one.nindices == 0)
                                && it.cons.iter().all(|con| con.dims == 0);
                            (it.cons.is_empty() || set && plain).then_some(())?;
                            let cons = it.cons.iter().map(|con| (con.fields, &con.kinds[..]));
                            break (true, cons.collect());
                        }
                    },
                    _ => return None,
                };
            };
            if of_an_item {
                let given = |at, u| under(&mut binders, at, Some(u));
                at = args.into_iter().rev().fold(0, given);
            }
            for (fields, kinds) in parts {
                let mut at = at;
                for k in 0..fields.len() {
                    if kinds.get(k).is_none_or(|it| *it == FieldKind::Ext) {
                        todo.push((ts.field(fields, k).1, at, set));
                    }
                    at = under(&mut binders, at, None);
                }
            }
        }
        Some(())
    }

    /// The constant `d` of an `unfold … in` of `x`, at `levels` and `args`, as the field of `x` that it is: `(x a).law b`. `None`: `x` cannot be written, or does not unfold under the line;
    /// the constant does not stand beneath its λs, `let`s and record values alone, at the variables of those λs; or `x` is private or abstract, so that nothing has held the field to one element, and the reader is to see what it waits for.
    fn as_a_field(
        &self,
        d: DefId,
        levels: antt_terms::syntax::LevelArgs,
        args: &[TmId],
        room: &Unfolded,
    ) -> Option<TmId> {
        use antt_terms::syntax::{Ix, Tm};
        let ts = self.terms();
        let (of, last) = self.globals.def(d)?.name.rsplit_once('.')?;
        matches!(Made::at_the_start_of(last), Some((Made::Form(_), ""))).then_some(())?;
        let x = (self.globals.lookup(of)).filter(|&x| self.can_be_written_here(x))?;
        let row = self.row(self.table.row_of_definition(x)?);
        (self.equals_its_body(x, &room.assumed)).then_some(())?;
        let holder = self.globals.lookup(&Made::Unfolding.below(of));
        // (a form of the signature, or one inside it, may have any type)
        let (ty, shut) = match ts.get(self.def_read(x)?.ty) {
            Tm::SubTy(ty, face, _) => (ty, super::symbols_of(ts, face)?),
            _ => (self.def_read(x)?.ty, Vec::new()),
        };
        let its_own = |it: &DefId| {
            let members = |it: &str| antt_text::names::symbol_members(it);
            (self.globals.def(*it)).is_some_and(|it| members(&it.name).iter().any(|it| it == of))
        };
        (row.unfoldable || !shut.iter().any(its_own)).then_some(())?;
        let own = |it| match it {
            antt_terms::globals::ItemRef::Def(it) => self.globals.def(it)?.name.strip_prefix(of),
            _ => None,
        };
        let mut named = crate::by_need::named_in(self.globals, ty).into_iter();
        let of_the_body = !named.any(|it| own(it).is_some_and(|it| it.starts_with(".@")));
        (!row.private && of_the_body).then_some(())?;
        let mut body = self.def_body_read(holder.unwrap_or(x))?.held()?;
        if let Tm::LamP(_, beneath) = ts.get(body) {
            body = beneath;
        }
        // (with how many binders lie around, and the way there: the level of a λ, or a label)
        let (mut todo, mut seen) = (
            vec![(body, 0, Vec::<Result<u32, _>>::new())],
            crate::hash::Set::new(),
        );
        while let Some((t, depth, mut way)) = todo.pop() {
            room.measured(1 + way.len());
            let lams = way.iter().filter(|it| it.is_ok()).count();
            if !seen.insert((t, depth, lams, lams < way.len())) {
                continue;
            }
            let (head, given) = spine_of(ts, t);
            match ts.get(head) {
                Tm::Lam(_, it) if given.is_empty() => {
                    way.push(Ok(depth));
                    todo.push((it, depth + 1, way));
                }
                Tm::Let(.., it) if given.is_empty() => todo.push((it, depth + 1, way)),
                Tm::The(_, it) if given.is_empty() => todo.push((it, depth, way)),
                Tm::Rec(fields) => todo.extend((0..fields.len()).map(|k| {
                    let (label, it) = ts.field(fields, k);
                    (it, depth, [&way[..], &[Err(label)]].concat())
                })),
                Tm::Def(it, _) if it == d && lams < way.len() && given.len() <= args.len() => {
                    let both = given.iter().zip(args);
                    let mut both = both.filter(|it| ts.get(*it.0) != Tm::Prf);
                    let theirs = way.iter().flatten().map(|l| Tm::Var(Ix(depth - 1 - l)));
                    if both.clone().map(|it| ts.get(*it.0)).eq(theirs) {
                        let step = |f, step: &Result<u32, _>| match *step {
                            Ok(_) => ts.add(Tm::App(f, *both.next().expect("as many").1)),
                            Err(label) => ts.add(Tm::Proj(f, label)),
                        };
                        let field = way.iter().fold(ts.add(Tm::Def(x, levels)), step);
                        let rest = args[given.len()..].iter();
                        return Some(rest.fold(field, |f, a| ts.add(Tm::App(f, *a))));
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// `t`, a term that stands at `standing` in a text shown at `place`, with each twin in it written by its `abbrev` `h` where that gives a text ([`super::twin`]).
    /// The two are equal by unfolding `h`, whatever stands at the positions that the twin lacks.
    /// 1. Where the place shares the blocks' variables and levels with `h`, and each argument of the twin that stands for one of the variables is that
    ///    variable: `h` at those variables, which prints as a mention of `h` there always has. This is the inverse of the citation.
    /// 2. Else, in a text over the whole context of a goal's record: `h` at all its parameters, if something can be chosen for EVERY
    ///    position that the twin lacks ([`Self::choose_from_the_context`]). A blank there would be decided by nothing. The variable is one that a
    ///    text can name. Failing that, at an implicit position that the print leaves out ([`Self::writes_none_that_cannot_be_named`]), it need not be: a block's
    ///    `{M : Type 1}` is often "(not in scope)" in a goal.
    /// 3. What is not folded is left, for [`Self::stands_for`] to write as its body: so too where `h` itself cannot be written.
    ///
    /// `stays`: the nodes that must keep their numbers (`antt_text::copy::InPlaceOf`). They are left alone, with all beneath them.
    pub(crate) fn twins_folded(
        &self,
        place: &Place,
        t: TmId,
        standing: antt_text::copy::Standing,
        stays: &dyn Fn(TmId) -> bool,
    ) -> TmId {
        let at = (standing.context as u32, standing.depth as u32);
        let left = std::cell::Cell::new(MOST_LOOKED_AT);
        // (what the budget does not reach stays as it is)
        let stays = |node| stays(node) || left.replace(left.get().saturating_sub(1)) == 0;
        match self.mentions_a_twin(t) {
            true => self.twins_folded_beneath(place, t, at, &stays),
            false => t,
        }
    }

    /// The `abbrev` whose twin `d` is, by its name. No read: a name alone, and the twin stands in a term that the task has in hand.
    pub(crate) fn whose_twin(&self, d: DefId) -> Option<DefId> {
        (self.globals).lookup(super::twin::wrapper_name(&self.globals.def(d)?.name)?)
    }

    /// Whether `t` has at most [`MOST_LOOKED_AT`] nodes and mentions a twin. Most terms mention none, and this look is cheaper than the fold.
    fn mentions_a_twin(&self, t: TmId) -> bool {
        let ts = self.terms();
        let (mut met, mut work) = (crate::hash::Set::<TmId>::default(), vec![(t, 0)]);
        let mut found = false;
        while let Some((node, _)) = work.pop() {
            if !met.insert(node) {
                continue;
            }
            if met.len() > MOST_LOOKED_AT {
                return false;
            }
            found |= matches!(ts.get(node), antt_terms::syntax::Tm::Def(d, _) if self.whose_twin(d).is_some());
            ts.push_children_under(node, 0, &mut work);
        }
        found
    }

    /// `copier`, for a closed type that the session itself prints once the check has ended, of an item that stands in `blocks` (`antt type`, a hover): twins are
    /// written as anywhere ([`Self::twins_folded`]). The blocks' variables are the type's leading binders, so a sibling stands there at all its parameters.
    /// What no text of the module can name is unfolded, as in a goal ([`Self::stands_for`]).
    pub(crate) fn for_a_declared_type<'r>(
        &self,
        copier: antt_text::copy::Copier<'r>,
        blocks: super::ModulePrefix,
    ) -> antt_text::copy::Copier<'r>
    where
        'a: 'r,
    {
        let seen = *self;
        let place = Place {
            blocks,
            ..Default::default()
        };
        let room = std::rc::Rc::new(Unfolded {
            shown_whole: true,
            ..Default::default()
        });
        let cases = room.clone();
        let copier = copier.keeping_a_count(self.count(&room));
        let copier =
            copier.unfolding_what_cannot_be_named(Box::new(move |t| seen.stands_for(t, &room)));
        let copier = copier.writing_out_the_cases_that_cannot_be_named(Box::new(move |t| {
            seen.cases_of(t, &cases)
        }));
        copier.copying_in_place_of(Box::new(move |t, standing, stays| {
            seen.twins_folded(&place, t, standing, stays)
        }))
    }

    /// `copier`, folding twins at `place` ([`Self::twins_folded`]) and unfolding nothing: one that is not folded is written by its own name.
    pub(crate) fn folding_twins<'r>(
        &self,
        copier: antt_text::copy::Copier<'r>,
        place: &Place,
    ) -> antt_text::copy::Copier<'r>
    where
        'a: 'r,
    {
        let (seen, place) = (*self, place.clone());
        copier.copying_in_place_of(Box::new(move |t, standing, stays| {
            seen.twins_folded(&place, t, standing, stays)
        }))
    }

    /// [`Self::twins_folded`] for `t`, a part of a text over `scope` variables that stands under `depth`.
    fn twins_folded_beneath(
        &self,
        place: &Place,
        t: TmId,
        (scope, depth): (u32, u32),
        stays: &dyn Fn(TmId) -> bool,
    ) -> TmId {
        let uncounted = &mut super::termmap::Uncounted::in_a_task(self.stack());
        let at = &mut |_: &mut _, under, node| match stays(node) {
            true => Some(node),
            false => self.twin_folded(place, node, (scope, depth + under), stays),
        };
        super::termmap::map_nodes_of_a_graph(self.terms(), uncounted, t, false, at)
    }

    /// [`Self::twins_folded`] for the one node `node`. `None`: `node` is not a twin applied to exactly the arguments that stand before its last dropped position, or
    /// it cannot be folded.
    fn twin_folded(
        &self,
        place: &Place,
        node: TmId,
        (scope, depth): (u32, u32),
        stays: &dyn Fn(TmId) -> bool,
    ) -> Option<TmId> {
        // (this and [`Self::twins_folded_beneath`] call each other, once for each twin that stands in an argument of another)
        if self.stack().exhausted() {
            self.limit_felt(super::error::Limit::Stack);
            return None;
        }
        use super::shown_calls::{Context, Read, Solution};
        use antt_terms::syntax::{Ix, Tm};
        let ts = self.terms();
        let (head, args) = spine_of(ts, node);
        let Tm::Def(twin, levels) = ts.get(head) else {
            return None;
        };
        let h = self.whose_twin(twin)?;
        let wrapper = super::twin::wrapper_of(ts, self.def_body_read(h)?.term()?)?;
        let kept = |p: &u32| wrapper.kept.contains(p);
        // (up to the last position that the twin lacks; what comes after it stands in the spine as it is written, for both)
        let upto = (0..wrapper.lambdas).rev().find(|p| !kept(p))? + 1;
        if wrapper.twin != twin
            || args.len() != (0..upto).filter(kept).count()
            || self.cannot_be_written(h)
        {
            return None;
        }
        let mention = ts.add(Tm::Def(h, levels));
        let (own_levels, shared) = (self.table.row_in_a_block(KernelRef::Def(h)))
            .and_then(|g| self.row(g).module.shared_with(&place.blocks))
            .unwrap_or((0, 0));
        let at_its_own =
            |(a, p): (&TmId, &u32)| matches!(ts.get(*a), Tm::Var(Ix(i)) if i + 1 + *p == depth);
        // (at the blocks' own levels too: at others the variables that the twin lacks would not have their types)
        let at_their_own_levels = (0..own_levels as usize).all(|i| {
            let own = antt_text::copy::own_level(&place.level_bounds, i as u32);
            i < levels.len() && ts.level_arg(levels, i) == own
        });
        if upto <= shared
            && shared <= depth
            && at_their_own_levels
            && args.iter().zip(&wrapper.kept).all(at_its_own)
        {
            let own = |p: u32| ts.add(Tm::Var(Ix(depth - 1 - p)));
            return Some((0..upto).fold(mention, |call, p| ts.add(Tm::App(call, own(p)))));
        }
        let (over, variables) = (place.variables.0, &place.variables.1[..]);
        if scope != over || variables.is_empty() {
            return None;
        }
        let mut told = args.iter();
        let mut call = Read {
            shown: h,
            levels: (0..levels.len()).map(|i| ts.level_arg(levels, i)).collect(),
            args: (0..upto)
                .map(|p| {
                    kept(&p).then(|| Solution {
                        body: *told.next().expect("as many arguments as positions kept"),
                        beneath: 0,
                        bound: Vec::new(),
                    })
                })
                .collect(),
            matched: usize::MAX,
            short: 0,
        };
        // (Variables that a text can name come first: a choice that holds among them is not given up for one that reaches a variable no text can name.)
        let kept_alone = call.args.clone();
        let mut whole = None;
        for unnameable in [&[][..], &place.unnameable[..]] {
            let context = Context {
                over,
                depth,
                variables,
                unnameable,
                fields: None,
            };
            call.args.clone_from(&kept_alone);
            // (the arguments are not the blocks' own variables, so none counts as told by a bare name)
            self.choose_from_the_context(&mut call, context, None);
            whole = (call.args.iter())
                .map(|arg| arg.as_ref().map(|arg| arg.body))
                .collect::<Option<Vec<TmId>>>();
            if whole.is_some() || place.unnameable.is_empty() {
                break;
            }
        }
        let whole = whole.filter(|args| {
            let chosen = |p: usize| !kept(&(p as u32));
            self.writes_none_that_cannot_be_named(place, h, args, &chosen, depth)
        });
        Some((whole?.into_iter()).fold(mention, |call, a| {
            let a = self.twins_folded_beneath(place, a, (scope, depth), stays);
            ts.add(Tm::App(call, a))
        }))
    }

    /// Whether a print of `h` at `args`, which stands under `depth` variables in a goal's record, writes none of the arguments that were `chosen` and that no text
    /// can name ([`Place::unnameable`]): each such is an implicit argument that the copier leaves out, by the copier's own test
    /// (`antt_text::copy::implicits_told`). Only a variable that a text can name counts here as telling its type, which is stricter than the copier: the copier may
    /// leave out more. It leaves out less where a later argument of the same name is written, or two implicit arguments might wait for each other.
    fn writes_none_that_cannot_be_named(
        &self,
        place: &Place,
        h: DefId,
        args: &[TmId],
        chosen: &dyn Fn(usize) -> bool,
        depth: u32,
    ) -> bool {
        use antt_terms::syntax::{Ix, Tm};
        use antt_text::copy::{Referent, implicits_told};
        let ts = self.terms();
        let among = |list: &[(u32, TmId)], a: TmId| match ts.get(a) {
            Tm::Var(Ix(i)) => list.iter().any(|(level, _)| level + 1 + i == depth),
            _ => false,
        };
        let unnamed = |p: usize| chosen(p) && among(&place.unnameable, args[p]);
        if !(0..args.len()).any(unnamed) {
            return true;
        }
        let Some(telescope) = (self.telescopes_read())(Referent::Def(h)) else {
            return false;
        };
        let (mut types, mut rest) = (Vec::new(), self.def_read(h).map(|def| def.ty));
        while let Some(Tm::Pi(_, domain, codomain)) = rest.map(|ty| ts.get(ty)) {
            types.push(domain);
            rest = Some(codomain);
        }
        let tells = |j: usize| among(&place.variables.1, args[j]);
        let told = implicits_told(
            ts,
            &telescope,
            &types,
            args.len(),
            [&tells, &|_| false, &|_| false],
        );
        (0..args.len()).all(|p| !unnamed(p) || matches!(told[p], Some((_, true))))
    }

    /// [`Self::shown_call`], as what the match found. `inside`: where nothing else names `t`, it is held against the eliminators inside the functions' cases, and then with fields for variables. Not for the read-back, which has
    /// a closure to look those up by. `context`: where `t` stands; with none, whether the call is well typed is not asked.
    pub(crate) fn call_read(
        &self,
        t: TmId,
        assumed: &super::LineSymbols,
        read: &super::BodiesRead,
        written: &[antt_text::readback::WrittenCall],
        room: Option<&Unfolded>,
        (inside, context): (bool, Option<super::shown_calls::Context<'_>>),
    ) -> Option<super::shown_calls::Read> {
        use antt_terms::{globals::DefBody, syntax::Tm};
        let own_prefix = &self.table.home.prefix;
        // (a text with no module's name has no place to be shown from)
        if own_prefix.is_empty() {
            return None;
        }
        #[cfg(test)]
        if self.table.no_call_shown {
            return None;
        }
        let ts = self.terms();
        // (A function whose name cannot be written here is shown unfolded: its eliminator stays, if that can be written. Else the call,
        // with a mark. `room` is `None` for the read-back and the audit, which want the call. Where a line names the function, the copier decides.)
        let unfolded = |call: &super::shown_calls::Read| {
            let Some(room) = room.filter(|_| self.cannot_be_written(call.shown)) else {
                return false;
            };
            !self.a_line_names(call.shown, room) && self.stays(t, room)
        };
        if let Some(kept) = written.iter().find(|kept| kept.computed == t) {
            let call = super::shown_calls::Read::of_a_written_call(ts, kept)?;
            return (!unfolded(&call)).then_some(call);
        }
        if let Tm::Con(..) = ts.get(t) {
            return None;
        }
        let may = |d: DefId, holder: DefId, family: &[DefId]| {
            // (an eliminator that a function was compiled to comes into a term by that function's unfolding, or by that of another
            // function of its `mutual` block, which calls it)
            if !read.holds(holder) && !family.iter().any(|member| read.holds(*member)) {
                return None;
            }
            let def = self.globals.def(d)?;
            let unfolds = self.equals_its_body(d, assumed);
            let g = self.table.row_of_definition(d).filter(|_| unfolds)?;
            let row = self.row(g);
            if row.kind != crate::scope::GlobalKind::Def {
                return None;
            }
            // (first what this declaration unfolds by its own line, then what this module or one above it declares, then what the header brings)
            let home = super::at_home(&def.name, row.name, own_prefix);
            // (the very item, and not only its spelling: what is written whole is not brought)
            let brought = !std::ptr::eq(self.written(&def.name), &*def.name);
            // (one that the module's text does not let it name is written by its whole name, or as a mark if it is private, as every such item is)
            Some(match (def.body, home, brought) {
                (DefBody::Sealed, _, _) => 0,
                (_, true, _) => 1,
                (_, false, true) => 2,
                (_, false, false) => 3,
            })
        };
        let index = self.table.shown_calls_now(self.globals);
        // (Out of stack: the eliminator is shown as it is. Which of the two is shown then hangs on how much stack was left: no record.)
        let natives = self.native_bindings();
        let (globals, stack) = (self.globals, self.stack());
        let declared = |item| match item {
            Tm::Def(d, _) => Some(self.def_read(d)?.ty),
            Tm::DataTy(x, _) => Some(self.data_read(x.data)?.sorts[x.sort as usize].formation_ty),
            Tm::RecordTy(r, _) => Some(self.record_read(r)?.formation_ty),
            _ => None,
        };
        let declared = super::shown_calls::Declared {
            ty: &declared,
            body: &|d| self.def_body_read(d)?.term(),
        };
        let context = context.map(|it| (&declared, it));
        let read = match index.read(globals, stack, t, &may, natives, (None, false), context) {
            Ok(None) if inside => {
                // (of a function whose name cannot be written here the eliminator stays as it is)
                let may = |d, holder, family: &[DefId]| {
                    may(d, holder, family).filter(|_| !self.cannot_be_written(d))
                };
                let place = |arg: &super::shown_calls::Solution| self.at_the_place(arg);
                let how = (Some(&place as &super::shown_calls::AtThePlace<'_>), false);
                index.read(globals, stack, t, &may, natives, how, context)
            }
            read => read,
        };
        let read = match read {
            Ok(None) if inside => {
                index.read(globals, stack, t, &may, natives, (None, true), context)
            }
            read => read,
        };
        // (`unfolded`, below, may come back here)
        drop(index);
        let Ok(read) = read else {
            self.limit_felt(super::error::Limit::Stack);
            return None;
        };
        let (call, went_by) = read?;
        for holder in went_by {
            self.def_body_read(holder);
        }
        // (A call that is short of its last arguments is written so only if all of those are explicit: antt would fill an implicit one in.)
        let lacks_an_implicit = call.short > 0
            && (self.table.row_of_definition(call.shown)).is_none_or(|g| {
                let telescope = &self.row(g).telescope;
                telescope.iter().skip(call.args.len()).any(Option::is_some)
            });
        (!lacks_an_implicit && !unfolded(&call)).then_some(call)
    }

    /// `copier`, told what hides an item of the module at `place` (`Copier::hidden_by`, `Copier::inside_blocks`), and which names `open`
    /// lines brought there (`Copier::knowing_the_opened`; the look at each one's rows is noted when the copier first asks). An answer
    /// about an item that was declared under some `module _` block, and has not left it, notes a look at its row, as [`Seen::row`] does (for
    /// a derived definition: at its data type's). For any other item no look is noted for that.
    /// Where the header has a qualifier from which a path goes down, a look at the row of each item that is copied is noted
    /// ([`Seen::own_name_begins`]).
    pub fn at_place(
        &self,
        copier: antt_text::copy::Copier<'a>,
        place: &Place,
    ) -> antt_text::copy::Copier<'a> {
        self.placed(copier, place, None)
    }

    /// [`Seen::at_place`]. `also`, if given, answers [`antt_text::copy::Copier::inside_blocks`]'s question for an item that has no row.
    fn placed<'r>(
        &self,
        copier: antt_text::copy::Copier<'r>,
        place: &Place,
        also: Option<Also<'r>>,
    ) -> antt_text::copy::Copier<'r>
    where
        'a: 'r,
    {
        let seen = *self;
        // (one count for all that is shown unfolded in one printed term, be it a name or a stuck eliminator)
        let room = std::rc::Rc::new(Unfolded {
            assumed: place.symbols.clone(),
            read: place.read.clone(),
            opened: place.opened.clone(),
            untried: place.untried,
            ..Default::default()
        });
        let (stuck, cases) = (room.clone(), room.clone());
        let copier = copier.keeping_a_count(self.count(&room));
        let copier = copier.with_level_bounds(place.level_bounds.clone());
        let copier =
            copier.unfolding_what_cannot_be_named(Box::new(move |t| seen.stands_for(t, &room)));
        let copier = copier.writing_out_the_cases_that_cannot_be_named(Box::new(move |t| {
            seen.cases_of(t, &cases)
        }));
        let copier = copier.marking_what_cannot_be_written(Box::new(move |item, whole| {
            seen.private_elsewhere(item, whole)
        }));
        let copier =
            copier.knowing_what_lies_out_of_reach(Box::new(move |whole| seen.out_of_reach(whole)));
        let symbols = place.symbols.clone();
        let (read, mut written) = (place.read.clone(), place.written.to_vec());
        written.sort_by_key(|kept| kept.computed);
        let ((over, variables), blocks) = (place.variables.clone(), place.blocks.clone());
        let unnameable = place.unnameable.clone();
        let fields = std::cell::OnceCell::new();
        let copier = copier.showing_calls(Box::new(move |t, standing| {
            let fields = || (fields.get_or_init(|| seen.fields_in_view(over, &variables))).clone();
            // (A text that stands over fewer variables than the goal, as a kept value does, is not read where all of them are in scope.)
            let whole = standing.context == over as usize;
            let context = super::shown_calls::Context {
                over,
                depth: standing.depth as u32,
                variables: if whole { &variables } else { &[] },
                unnameable: if whole { &unnameable } else { &[] },
                fields: whole.then_some(&fields),
            };
            let room = (&*stuck, standing);
            seen.shown_call(t, &symbols, &read, &written, room, (context, &blocks))
        }));
        let helpers = place.helpers.clone();
        let copier = copier.naming_local_functions((!helpers.is_empty()).then(|| {
            Box::new(move |t, standing| {
                super::shown_helpers::call_of(seen, &helpers, (t, standing))
            }) as _
        }));
        let (here, operator) = (place.clone(), std::cell::OnceCell::new());
        let copier = copier.writing_paths_by(Some(Box::new(move || {
            *operator.get_or_init(|| seen.operator_for_paths(&here))
        })));
        // (kept calls nest: `known` keeps the free indices of the parts, so that most of them are not walked again)
        let mut known = antt_text::print::FreeIndices::default();
        let only_in_a_call = place.written.iter().flat_map(|kept| {
            let mut free = |t| known.of(self.terms(), t, u32::MAX).0;
            let (of_the_call, used) = (free(kept.call), free(kept.computed));
            let unused = of_the_call.into_iter().filter(move |i| !used.contains(i));
            unused.filter_map(|i| Some(kept.depth.checked_sub(1 + i)? as usize))
        });
        let copier = copier.naming_what_only_a_call_mentions(only_in_a_call.collect());
        let here = place.clone();
        let copier = copier.copying_in_place_of(Box::new(move |t, standing, stays| {
            // (a part for which a call was kept is known by its number too: [`Self::call_read`])
            let stays = |node| stays(node) || here.written.iter().any(|kept| kept.computed == node);
            seen.twins_folded(&here, t, standing, &stays)
        }));
        #[cfg(test)]
        let copier = match (DISPLAY.get(), self.by_the_header_alone) {
            (Display::Mute | Display::Long, false) => {
                use antt_terms::syntax::Tm;
                let (ts, long) = (self.terms(), DISPLAY.get() == Display::Long);
                copier.copying_in_place_of(Box::new(move |t, _, _| {
                    let arrows = if long { 900 + t.index() % 50 } else { 0 };
                    let arrow = |to, _| ts.add(Tm::Pi(ts.name("_"), ts.add(Tm::I1), to));
                    (0..arrows).fold(ts.add(Tm::I0), arrow)
                }))
            }
            _ => copier,
        };
        let copier = self.knowing_the_names_at(copier, place);
        let copier = match place.supposes {
            true => {
                let here = place.blocks.levels_of_the_line();
                copier.supposing_use_lines(
                    Box::new(move |item, whole, path| seen.with_a_use_line(item, whole, path)),
                    Box::new(move |item, whole, at| seen.passed_by_its_line(item, whole, at, here)),
                    Box::new(move |item, whole, way, at| {
                        seen.with_an_applied_line((item, whole), way, at, here)
                    }),
                )
            }
            false => copier,
        };
        let assumed = place.symbols.clone();
        let asked = move |d, written| {
            let blank = seen.gives_a_proof(d, &assumed).is_some();
            seen.table.supposed().now().left_blank |= blank && written;
            blank
        };
        let of_a_goal = self.table.supposed().is_of_a_goal();
        let copier = copier.leaving_forms_blank(of_a_goal.then(|| Box::new(asked) as _));
        let folds = self.table.folds.filter(|_| !self.by_the_header_alone);
        let copier = copier.folding_what_is_passed_on(folds);
        let shown = self.table.implicits_shown;
        #[cfg(test)]
        let shown = shown || DISPLAY.get() == Display::WithImplicits;
        let copier = copier.showing_implicits(shown && !self.by_the_header_alone);
        let copier = copier.numbering_the_metavariables(place.metas.clone());
        let copier = copier.hidden_by(place.where_names.clone());
        let copier = match place.opened.is_empty() {
            true => copier,
            false => {
                let (opened, calls_stay) = (place.opened.clone(), place.calls_stay);
                let lends = opened.iter().any(|o| !o.by_an_open() && !o.operator);
                (copier.with_names_that_are_lent(lends))
                    .knowing_the_opened(Box::new(move || seen.opened(&opened, calls_stay)))
            }
        };
        let is_used = |o: &crate::scope::OpenedHere| o.by_an_open() && o.labels.is_empty();
        let copier = match place.opened.iter().any(is_used) {
            true => copier.knowing_what_lines_pass(self.used_at(place)),
            false => copier,
        };
        self.inside_the_blocks_at(copier, place, also)
    }

    /// [`super::Filled::by_lines`] of `t`, which stands at `place`.
    pub(crate) fn names_by_lines(&self, place: &Place, t: TmId) -> Vec<super::ByALine> {
        use antt_terms::syntax::Tm;
        use antt_text::copy::Referent;
        let (ts, used, mut names) = (self.terms(), self.used_at(place), Vec::new());
        ts.for_each_reachable(&[t], |node, it| {
            let (item, levels) = match it {
                Tm::Def(d, levels) => (Referent::Def(d), levels),
                Tm::DataTy(sort, levels) => (Referent::Sort(sort), levels),
                Tm::RecordTy(record, levels) => (Referent::Record(record), levels),
                _ => return,
            };
            let levels = Vec::from_iter((0..levels.len()).map(|k| ts.level_arg(levels, k)));
            names.extend(used(item).into_iter().map(|it| super::ByALine {
                item: node,
                name: it.name.to_string(),
                over: levels.starts_with(&it.levels).then_some(it.over),
                terms: it.terms,
            }));
        });
        names
    }

    /// [`antt_text::copy::Copier::knowing_what_lines_pass`]'s question.
    fn used_at(&self, place: &Place) -> antt_text::copy::AsksForUsed<'a> {
        use crate::scope::OpenedFrom;
        use antt_text::copy::Referent;
        let (seen, opened, blocks) = (*self, place.opened.clone(), place.blocks.clone());
        let bounds = place.level_bounds.clone();
        Box::new(move |item| {
            #[expect(
                clippy::disallowed_methods,
                reason = "the group's key has the stable names of these rows, and the look at the row is noted below"
            )]
            let Some(g) = &seen.table.row_of_item(item) else {
                return Vec::new();
            };
            let mut its = Vec::new();
            for o in opened.iter().filter(|o| !o.bound_in_the_group) {
                match &o.head {
                    OpenedFrom::Used(it, passes) if it == g => its.push((o, &o.name, passes)),
                    OpenedFrom::UsedBehind(all) => {
                        let from = all.paths.partition_point(|it| it.0 < *g);
                        let paths = all.paths[from..].iter().take_while(|it| it.0 == *g);
                        let free =
                            |it: &str| !o.name.is_empty() || !seen.table.bound_in_the_group(it);
                        its.extend(paths.filter(|it| free(&it.1)).map(|it| (o, &it.1, &it.2)));
                    }
                    _ => {}
                }
            }
            // (a named block further in may have the name; a type and a block share theirs)
            let has = |name: &str| seen.header_says(Of::InABlock, name);
            its.retain(|(o, name, _)| match &o.head {
                _ if !seen.table.home.ways.has_blocks() => true,
                OpenedFrom::UsedBehind(it) if name.contains('.') => {
                    it.of_the_header || !has(&o.name)
                }
                _ => !has(name) || has(&format!("{name}.")),
            });
            type Its<'o> = (
                &'o crate::scope::OpenedHere,
                &'o String,
                &'o crate::ast::Passes,
            );
            let told = |(o, name, passes): Its<'_>| {
                let over = seen.passed_over(passes);
                let passed = super::termmap::outside_a_task(seen.stack(), |s| {
                    seen.passed(s, (&seen.row(*g), passes), (&blocks, &bounds, over))
                });
                let passed = passed.ok()?.ok()?;
                let a_constructor = matches!(item, Referent::Con(_));
                let (mut levels, mut terms) =
                    passed.or((a_constructor || passes.is_empty()).then(Default::default))?;
                // (what the place shares with a name of a named block is passed in silence)
                let shared = seen.row(*g).module.shared_with(&blocks);
                let mut over = over;
                if let Some((l, t)) = shared.filter(|_| !a_constructor && !passes.gives_terms()) {
                    use antt_terms::syntax::{Ix, Tm};
                    if passes.is_empty() {
                        levels.extend((0..l).map(|k| antt_text::copy::own_level(&bounds, k)));
                    }
                    let variable = |k| seen.terms().add(Tm::Var(Ix(t - 1 - k)));
                    (terms, over) = ((0..t).map(variable).collect(), t);
                }
                Some(antt_text::copy::Used {
                    name: name.as_str().into(),
                    levels,
                    terms,
                    over,
                    passes: passes.clone(),
                    operator: o.operator,
                    fixity: o.fixity.map(crate::ast::Fixity::for_the_printer),
                })
            };
            let mut used = Vec::from_iter(its.into_iter().filter_map(told));
            used.sort_by(|a, b| {
                antt_text::show::Ways::rank(&a.name).cmp(&antt_text::show::Ways::rank(&b.name))
            });
            used
        })
    }

    /// `copier`, told which items were declared under the `module _` blocks that `place` lies in (`Copier::inside_blocks`). Such an item at the blocks' own
    /// parameters is written by its bare name. Anywhere else it is written by its module's whole path with its arguments. So in a closed
    /// term an item that takes a variable of the blocks is never bare. `also`: as for [`Seen::placed`].
    pub(crate) fn inside_the_blocks_at<'r>(
        &self,
        copier: antt_text::copy::Copier<'r>,
        place: &Place,
        also: Option<Also<'r>>,
    ) -> antt_text::copy::Copier<'r>
    where
        'a: 'r,
    {
        let seen = *self;
        if place.blocks.blocks.is_empty() && also.is_none() {
            return copier;
        }
        let mine = place.blocks.clone();
        // (asked anew for each copier, whose reads it is)
        let (here, known) = (place.clone(), std::cell::OnceCell::new());
        let alone = move || *known.get_or_init(|| seen.keeps_to_the_blocks(&here));
        let copier = copier.at_the_blocks_alone(Box::new(alone));
        copier.inside_blocks(Box::new(move |item| {
            (seen.passed_in(&mine, item))
                .or_else(|| also.as_ref()?(item))
                .unwrap_or((0, 0))
        }))
    }

    /// Whether the text at `place`, and all of its blocks to which it leads through types and declarations, has the blocks' items at their own levels and parameters alone. Not if a
    /// definition among these may unfold: no body is read.
    pub(crate) fn keeps_to_the_blocks(&self, place: &Place) -> bool {
        (place.named_bare.as_deref()).is_some_and(|it| self.keep_to_the_blocks(place, it))
    }

    fn keep_to_the_blocks(
        &self,
        place: &Place,
        &(ref named, unfolds, ref told): &super::NamedBare,
    ) -> bool {
        use crate::hash::Set;
        use antt_terms::syntax::{ConRef, Ix, Tm};
        use antt_text::copy::{Referent, own_level};
        let (ts, mut todo, mut met, mut declared) =
            (self.terms(), Vec::new(), Set::new(), Set::new());
        let fields = |all: antt_terms::syntax::Fields, under: usize| {
            (0..all.len()).map(move |k| (ts.field(all, k).1, (under + k) as u32))
        };
        let opens = std::cell::Cell::new(false);
        let mut of = |it: KernelRef, todo: &mut Vec<(TmId, u32)>| match it {
            KernelRef::Def(d) | KernelRef::Sealed(d) | KernelRef::Field(d)
                if declared.insert((0, d.0)) =>
            {
                let Some(ty) = self.def_read(d).map(|it| it.ty) else {
                    return;
                };
                let made = matches!(it, KernelRef::Field(_)) || self.sort_that_derived(d).is_some();
                opens
                    .set(opens.get() || !made && (unfolds || !matches!(ts.get(ty), Tm::SubTy(..))));
                todo.push((ty, 0));
            }
            KernelRef::Sort(SortRef { data, .. }) | KernelRef::Con(ConRef { data, .. })
                if declared.insert((1, data.0)) =>
            {
                let Some(it) = self.data_read(data) else {
                    return;
                };
                todo.extend(it.sorts.iter().map(|sort| (sort.formation_ty, 0)));
                for con in &it.cons {
                    match con.path {
                        None => todo.push((con.ctor_ty, 0)),
                        Some(_) => todo.extend(fields(con.fields, it.nparams())),
                    }
                }
            }
            KernelRef::Record(r) if declared.insert((2, r.0)) => {
                todo.extend(
                    self.record_read(r)
                        .into_iter()
                        .flat_map(|it| fields(it.fields, it.nparams())),
                );
            }
            _ => {}
        };
        let shares = |g: &GlobalId| {
            self.row(*g)
                .module
                .shared_with(&place.blocks)
                .is_some_and(|it| it != (0, 0))
        };
        (named.iter().copied().filter(shares)).for_each(|g| of(self.row(g).kernel, &mut todo));
        // (the twin of an `abbrev` of this module has no row)
        let twin = |d| {
            (self.globals.def(d)).is_some_and(|it| {
                Made::Abbrev.above(&it.name).is_some() && self.short(&it.name) != &*it.name
            })
        };
        let theirs = |d: &&DefId| {
            self.passed_in(&place.blocks, Referent::Def(**d))
                .is_some_and(|it| it != (0, 0))
        };
        if told.iter().any(|&d| twin(d)) {
            return false;
        }
        told.iter()
            .filter(theirs)
            .for_each(|d| of(KernelRef::Def(*d), &mut todo));
        while let Some((whole, under)) = todo.pop() {
            if opens.get() || met.len() > 1 << 14 {
                return false;
            }
            if !met.insert((whole, under)) {
                continue;
            }
            let (mut head, mut arguments) = (whole, Vec::new());
            while let Tm::App(f, x) = ts.get(head) {
                arguments.push(x);
                head = f;
            }
            arguments.reverse();
            let item = match ts.get(head) {
                Tm::Def(d, _) if twin(d) => return false,
                Tm::Def(d, levels) => Some((Referent::Def(d), KernelRef::Def(d), levels)),
                Tm::DataTy(s, levels) => Some((Referent::Sort(s), KernelRef::Sort(s), levels)),
                Tm::RecordTy(r, levels) => {
                    Some((Referent::Record(r), KernelRef::Record(r), levels))
                }
                Tm::PathCon(c, levels) => Some((Referent::Con(c), KernelRef::Con(c), levels)),
                _ => None,
            };
            if let Some((item, declaration, given)) = item
                && let Some((levels, variables)) = self
                    .passed_in(&place.blocks, item)
                    .filter(|it| *it != (0, 0))
            {
                let level = |k: u32| {
                    (k as usize) < given.len()
                        && ts.level_arg(given, k as usize) == own_level(&place.level_bounds, k)
                };
                let own = |k: u32| {
                    k < under
                        && arguments
                            .get(k as usize)
                            .is_some_and(|&it| ts.get(it) == Tm::Var(Ix(under - 1 - k)))
                };
                if !(0..levels).all(level) || !(0..variables).all(own) {
                    return false;
                }
                of(declaration, &mut todo);
            }
            todo.extend(arguments.into_iter().map(|it| (it, under)));
            ts.push_children_under(head, under, &mut todo);
        }
        !opens.get()
    }

    /// To how many level parameters and variables of `blocks` a use of `item`'s name stands applied there, unwritten. `None` if `item` has no row in a block that it shares with them.
    fn passed_in(
        &self,
        blocks: &super::ModulePrefix,
        item: antt_text::copy::Referent,
    ) -> Option<(u32, u32)> {
        use antt_text::copy::Referent;
        let row = |item| self.table.row_in_a_block(item);
        let g = match item {
            Referent::Def(d) => {
                row(KernelRef::Def(d)).or_else(|| row(KernelRef::Sort(self.sort_that_derived(d)?)))
            }
            Referent::Sort(s) => row(KernelRef::Sort(s)),
            Referent::Record(r) => row(KernelRef::Record(r)),
            // (asked of a path constructor alone: a point constructor is printed with its fields only)
            Referent::Con(c) => row(KernelRef::Con(c)),
            Referent::Variable(_) | Referent::Field(..) | Referent::ConOfParameters(_) => None,
        };
        self.row(g?).module.shared_with(blocks)
    }

    /// `copier`, told what holds of any text shown at `place`, whether a term of the declaration's context or a closed one: an item's implicit positions, the
    /// record that a definition's call is of, and what a bare name means there. Each answer is listed as a read, or follows from what the record's key
    /// holds: the group's text, the `open` lines above it and its `where` blocks.
    pub(crate) fn knowing_the_names_at<'r>(
        &self,
        copier: antt_text::copy::Copier<'r>,
        place: &Place,
    ) -> antt_text::copy::Copier<'r>
    where
        'a: 'r,
    {
        let (seen, supposes) = (*self, place.supposes);
        let copier = copier.knowing_where_own_names_begin(Box::new(move |item, whole| {
            seen.own_name_begins(item, whole)
        }));
        let copier = copier.knowing_what_gave_way(Box::new(move |d| seen.gave_way(d)));
        // (each answer is listed as read: an interface, or a body)
        let copier = copier.reading_definitions(Box::new(move |d, part| match part {
            antt_text::copy::Part::DeclaredType => seen.def_read(d).map(|iface| iface.ty),
            antt_text::copy::Part::Body => seen.def_body_read(d)?.term(),
        }));
        // (both questions are listed with their answers, as for a variable's display name)
        let copier = copier.knowing_what_a_pattern_reads_as_an_item(Box::new(move |name| {
            // (The header is asked as a pattern reads it: what the group binds somewhere counts too, but for a word that is only a qualifier's first segment. The
            // prelude is open everywhere, and is compiled into antt: no read.)
            super::own_item_named(seen, name)
                || seen.header_says(Of::InAPattern, name)
                || (seen.table.home.ways.has_blocks() && seen.header_says(Of::Declared, name))
                || seen.globals.name_taken(&format!("Prim.{name}"))
                || (supposes && seen.table.supposed().now().has_or_bars(name, false))
        }));
        let operators = place
            .where_names
            .iter()
            .filter(|w| w.contains(antt_text::atoms::HOLE));
        let (parts, wheres) = (place.opened.clone(), Vec::from_iter(operators.cloned()));
        let copier = copier.knowing_the_parts_of_operators(Box::new(move |name| {
            // (as [`Seen::names_a_part_at`])
            seen.names_a_part_of_an_operator(name)
                || a_part_among(parts.iter().filter_map(|o| o.spelling()), name)
                || a_part_among(wheres.iter().map(|w| &**w), name)
                || (supposes && seen.table.supposed().now().has_or_bars(name, true))
        }));
        let at = place.clone();
        let hides = once_a_name(move |name| {
            seen.hides_a_library(&at, name)
                || (supposes && seen.table.supposed().now().has_or_bars(name, false))
        });
        let copier = copier.knowing_what_hides_a_library(Box::new(hides));
        let at = place.clone();
        let copier = copier.knowing_what_hides_the_prelude(Box::new(move |name| {
            (at.opened.iter().flat_map(|o| o.spellings()))
                .any(|it| antt_text::show::first_name(it) == name)
                // (an item is whole in a declaration that binds its word anywhere, as one that the header brings is)
                || seen.means_something_of_the_declaration(&at, name)
                || seen.another_is_meant(&at.blocks, name)
        }));
        let at = place.clone();
        let copier = copier.knowing_what_is_no_value_before_a_dot(Box::new(move |name| {
            seen.is_no_value_before_a_dot(&at, name)
        }));
        let copier = copier.knowing_what_begins_a_path(Box::new(move |word| {
            seen.header_says(Of::BeginsAPath, word)
                || (!seen.by_the_header_alone && seen.rec.begins_a_path(seen.table, word))
        }));
        let copier = copier.knowing_the_parents(self.parents_read());
        copier.knowing_implicits(self.telescopes_read())
    }

    /// [`Seen::copier`] at `place` ([`Seen::at_place`]) for the terms that `refused` shows: what the kernel refuses of a declaration that
    /// stands there, after its elaboration ([`super::Teller::tell`]). No table holds a data declaration that was refused, so the refusal lends it
    /// (`Showing::of`). In its own text a sort of it is written without the variables of the blocks, and a path constructor of it
    /// without any parameter. Any other item of the module that has no row is written whole inside blocks, with all its arguments: the group's own,
    /// which gets its row once the group is admitted, and what antt made for some declaration. Nothing at hand says which blocks' variables it
    /// takes first, so its bare name could mean it applied to others.
    ///
    /// `lent`: [`super::Lent`].
    pub(crate) fn copier_of<'r>(
        &self,
        refused: &'r antt_terms::Error,
        place: &Place,
        lent: super::Lent<'r>,
    ) -> antt_text::copy::Copier<'r>
    where
        'a: 'r,
    {
        use antt_text::copy::{Copier, Position, Referent};
        let (seen, over) = (*self, self.globals.showing().of(refused));
        let copier = Copier::of_a_refusal(over)
            .writing_names(crate::names::written)
            .at_home(self.table.home.clone());
        let blocks = (place.blocks.blocks.iter()).fold((0, 0), |(l, v), b| (l + b.1, v + b.2));
        let own = move |data| {
            let lent = over.items().data(data)?;
            seen.globals.data(data).is_none().then_some(lent)
        };
        // (more than any spine gives, so the bare name never stands for it: `Copier::inside_blocks`)
        let never_bare = (blocks != (0, 0)).then_some((u32::MAX, u32::MAX));
        // (another module's item has no shorter name that could be taken for it at the blocks' variables)
        let at_home = move |name: &str| seen.table.home.short(name).len() != name.len();
        let rowless_at_home = move |item| {
            let name = match item {
                Referent::Def(d) => &over.items().def(d)?.name,
                Referent::Sort(s) => &over.items().data(s.data)?.sorts.get(s.sort as usize)?.name,
                Referent::Record(r) => &over.items().record(r)?.name,
                _ => return None,
            };
            (seen.table.row_of_item(item).is_none() && at_home(name)).then_some(())
        };
        let also = move |item| match item {
            Referent::Sort(s) if own(s.data).is_some() => Some(blocks),
            Referent::Con(c) => own(c.data).map(|d| (d.level_params, d.params.len() as u32)),
            _ => rowless_at_home(item).and(never_bare),
        };
        let copier = self.placed(copier, place, Some(Box::new(also)));
        let copier =
            copier.for_the_text_of_a_data_declaration(Box::new(move |data| own(data).is_some()));
        let of_a_row = self.telescopes_read();
        let positions = |skeleton: &[Option<ImplicitBinder>]| {
            let position = |x: &Option<ImplicitBinder>| match x {
                None => Position::Explicit,
                // (always written: a refusal is printed in full)
                Some(x) => Position::Implicit {
                    name: x.into(),
                    told_by: Default::default(),
                },
            };
            (skeleton.iter().any(Option::is_some)).then(|| skeleton.iter().map(position).collect())
        };
        copier.knowing_implicits(Box::new(move |item| match item {
            Referent::Con(c) if own(c.data).is_some() => {
                positions(lent.fields.get(c.con as usize)?)
            }
            Referent::ConOfParameters(c) if let Some(d) = own(c.data) => {
                let parameters = vec![Some(ImplicitBinder::in_braces("_")); d.params.len()];
                positions(&[&parameters[..], lent.fields.get(c.con as usize)?].concat())
            }
            Referent::Sort(s) if own(s.data).is_some() => {
                positions(&lent.formers.get(s.sort as usize)?.0)
            }
            _ => of_a_row(item),
        }))
    }

    /// What a copier is told of the fields that the text being checked looks through (`antt_text::copy::Copier::knowing_the_parents`), each answer listed as a read.
    pub(crate) fn parents_read<'r>(&self) -> antt_text::copy::LooksThrough<'r>
    where
        'a: 'r,
    {
        let seen = *self;
        Box::new(move |record, k, wanted| seen.looks_through(record, k, Some(wanted)))
    }

    /// What a copier is told of the items' implicit positions (`antt_text::copy::Copier::knowing_implicits`), each answer listed as a read.
    fn telescopes_read<'r>(&self) -> antt_text::copy::Telescopes<'r>
    where
        'a: 'r,
    {
        let seen = *self;
        // (which of an item's positions are implicit, and how each is determined, is read off its row: the look is noted)
        let telescopes = seen.table.telescopes(seen.globals, move |g| {
            seen.row(g);
        });
        // (what is printed of `r.f` hangs on the declaration of the record too: which fields it has, and of what types)
        // (and of a definition that is derived for a data type, on how many parameters the type's declaration has)
        Box::new(move |item| {
            match item {
                antt_text::copy::Referent::Field(record, _) => _ = seen.record_read(record),
                antt_text::copy::Referent::ConOfParameters(c) => _ = seen.data_read(c.data),
                antt_text::copy::Referent::Def(d) if seen.table.row_of_item(item).is_none() => {
                    _ = seen.sort_that_derived(d).map(|s| seen.data_read(s.data));
                }
                _ => {}
            }
            telescopes(item)
        })
    }

    /// Which of the first 64 arguments of `head` a text at `place` leaves out as a rule, a bit for each: the implicit ones, and the variables of the `module _` blocks around both `head`'s declaration and `place`.
    pub(crate) fn left_out_at(&self, place: &Place, head: antt_terms::syntax::Tm) -> u64 {
        use antt_terms::syntax::Tm;
        use antt_text::copy::{Position, Referent};
        let item = match head {
            Tm::Def(d, _) => Referent::Def(d),
            Tm::DataTy(s, _) => Referent::Sort(s),
            Tm::RecordTy(r, _) => Referent::Record(r),
            Tm::Con(c, _) => Referent::Con(c),
            _ => return 0,
        };
        let passed = match (item, place.blocks.blocks.is_empty()) {
            (Referent::Con(_), _) | (_, true) => None,
            _ => self.passed_in(&place.blocks, item),
        };
        let passed = passed.map_or(0, |(_, variables)| variables.min(63));
        let telescope = self.telescopes_read()(item);
        (telescope.iter().flat_map(|it| it.iter()).zip(0..64))
            .filter(|(position, _)| matches!(position, Position::Implicit { .. }))
            .fold((1 << passed) - 1, |bits, (_, k)| bits | 1 << k)
    }

    /// `opened` for the copier. Left out: a field's name that the group's own text binds somewhere, and a name whose value's head the kernel did not
    /// admit as a definition.
    fn opened(
        &self,
        opened: &[crate::scope::OpenedHere],
        calls_stay: bool,
    ) -> Vec<antt_text::copy::Opened> {
        use crate::scope::OpenedFrom;
        use antt_text::copy::OpenedHead;
        let one = |o: &crate::scope::OpenedHere| {
            // (A parameter or a definition of the blocks is written by its own name whatever the group binds. Where a nearer binder takes the
            // spelling, the copier sees that binder.)
            if o.bound_in_the_group && o.by_an_open() {
                return None;
            }
            let head = match &o.head {
                OpenedFrom::Parameter(k) => OpenedHead::Variable(*k),
                OpenedFrom::Lent => OpenedHead::Lent,
                OpenedFrom::Used(..) | OpenedFrom::UsedBehind(_) => return None,
                OpenedFrom::Global(g) => match self.row(*g).kernel {
                    KernelRef::Def(d) | KernelRef::Sealed(d) => OpenedHead::Def(d),
                    KernelRef::Con(c) if o.lent && o.name.contains('.') => OpenedHead::Con(c),
                    _ if !o.operator && (!o.by_an_open() || o.name.contains('.')) => {
                        OpenedHead::Lent
                    }
                    _ => return None,
                },
            };
            let for_the_copier = |implicit| antt_text::copy::Opened {
                name: o.name.as_str().into(),
                head,
                labels: o.labels.iter().map(|l| l.as_str().into()).collect(),
                through: o.through,
                operator: o.operator,
                fixity: o.fixity.map(crate::ast::Fixity::for_the_printer),
                implicit,
                names_calls: o.by_an_open() && !o.lent && !calls_stay,
            };
            // (an operator of the blocks' own: a parameter or a definition. Or a label of a record type with no name, whose type binds no implicit argument.
            // Or a path that a host lends)
            let Some(field) = o.field else {
                return Some(for_the_copier(false));
            };
            // (the entry of `R.f` lists the record's parameters, the record, and then the field's own telescope)
            let field = self.row(field);
            let crate::scope::GlobalKind::Field { record, .. } = field.kind else {
                return None;
            };
            let KernelRef::Record(id) = self.row(record).kernel else {
                return None;
            };
            let own = field
                .telescope
                .get(self.record_read(id)?.params.len() + 1..);
            Some(for_the_copier(
                own.unwrap_or(&[]).iter().any(Option::is_some),
            ))
        };
        opened.iter().filter_map(one).collect()
    }

    /// [`Table::gave_way`], with its read listed.
    fn gave_way(&self, d: DefId) -> Option<String> {
        (self.table).gave_way(self.globals, d, |data| _ = self.data_read(data))
    }

    /// [`Table::sort_that_derived`]
    fn sort_that_derived(&self, d: DefId) -> Option<SortRef> {
        self.table.sort_that_derived(self.globals, d)
    }

    /// What the names of the checked module's own items begin with: `lib.M.`. No read: it is in every key. (`Seen` hands out no more of [`Table::home`]: how the
    /// header lets the items of other modules be written is asked of [`Seen::written`] and its kin, which list the question.)
    pub(crate) fn prefix(&self) -> &'a std::sync::Arc<str> {
        &self.table.home.prefix
    }

    /// An item's name as it is written inside the checked module ([`antt_text::show::Home::short`]): one of the module's own items loses the prefix. It goes by
    /// the prefix, and by which modules BENEATH this one the file reaches through its imports. No key holds
    /// those.
    ///
    /// It lists no read, and nothing checks that this is safe. It is safe only if the caller passes the name of an item that it already holds:
    /// - Another module's item could not stand in a term here unless its module were reached. So the read that brought the item fixes the answer.
    /// - An own item's name does not lie under a child module's prefix: every dotted name of its own is headed by an item of its own, and only a definition
    ///   may be spelled like a child, whose helpers are told by their names. (Not followed: a host's entry, where the modules beneath are those that were begun earlier.)
    pub(crate) fn short<'s>(&self, name: &'s str) -> &'s str {
        self.table.home.short(name)
    }

    /// [`antt_text::show::Home::in_its_block`]. No read, as above.
    pub(crate) fn in_its_block<'s>(&self, name: &'s str) -> &'s str {
        self.table.home.in_its_block(name)
    }

    /// [`antt_text::show::Mounts::written`] for this module. The read of how `whole` is written holds the answer.
    pub(crate) fn by_the_mounts<'s>(&self, whole: &'s str) -> std::borrow::Cow<'s, str> {
        self.rec.written(&self.table.home, whole);
        self.table.home.mounts.written(whole)
    }

    /// The mark for the item `whole`, to which no path leads.
    pub(crate) fn out_of_reach_mark(&self, whole: &str) -> String {
        let shown = self.table.home.mounts.in_a_mark(whole);
        format!("‹out of reach {}›", crate::names::written(&shown))
    }

    /// [`Self::by_the_mounts`] of an item's whole name; through a child that is in sight, if its library is mounted as one. It ends in the name under which the item was declared.
    pub(crate) fn whole_by_the_mounts(&self, whole: &str) -> String {
        let library = antt_text::show::first_name(whole);
        let mut children = self.table.home.mounts.children.iter();
        match (children.find(|it| it.1 == library)).and_then(|_| self.out_of_reach(whole)) {
            Some(antt_text::show::Spelling::Through(path))
                if self.passed_on_by(whole).is_none() =>
            {
                self.by_the_mounts(&path).into()
            }
            _ => self.by_the_mounts(whole).into(),
        }
    }

    /// [`Self::short`] for a sentence that is worded after a task, with no place at hand. Where no path leads from this module to the item's own, it is the path through a
    /// module that passes the item on, as in a term that is printed here ([`Self::out_of_reach`], which lists the read).
    pub(crate) fn short_or_through(&self, name: &str) -> String {
        match self.out_of_reach(name) {
            Some(antt_text::show::Spelling::Through(path)) => self.by_the_mounts(&path).into(),
            _ if self.short(name) != name && !self.table.home.ways.has_blocks() => {
                self.short(name).into()
            }
            _ => self.by_the_mounts(name).into(),
        }
    }

    /// Every sort's derived-definition entry, by `(DataId.0, sort index)`. It lists NOTHING, so each
    /// use says why it needs no read (crates/antt-elab/clippy.toml). For one sort's entry:
    /// [`Seen::derived_read`].
    pub fn every_derived(&self) -> impl Iterator<Item = &'a derived::SortDerived> + use<'a> {
        self.table.all_derived().map(|it| it.1)
    }

    /// [`Seen::every_derived`]'s entries, each with its data declaration (an entry whose declaration is
    /// not installed is left out). It lists NOTHING, so each use says why it needs no read.
    pub fn every_derived_with_its_declaration(
        &self,
    ) -> impl Iterator<Item = (&'a derived::SortDerived, &'a antt_terms::data::DataDecl)> {
        let globals = self.globals;
        (self.every_derived()).filter_map(move |s| Some((s, globals.data(s.sort.data)?)))
    }
}

#[cfg(test)]
mod tests {
    use super::{Unfolded, shows_no_hindrance};

    /// What the trial judges.
    #[test]
    fn what_sends_a_print_back_to_its_marks() {
        let most = crate::report::GOAL_PRINT_CAP;
        let stands = |text: &str| shows_no_hindrance(text, most);
        assert!(stands("P (elim n as (λ x. ℕ) [ zero ↦ 0 | suc m ↦ m ])"));
        // a mark that is left is no hindrance
        assert!(stands(
            "P (both (elim n as (λ x. ℕ) [ zero ↦ 0 | suc m ↦ m ]) (‹private lib.Low.seen› n))"
        ));
        // the kernel's form is, also where the type's name is itself a mark; `prelim {0}` is a name
        assert!(!stands("P (elim Lst {0} (?1 n) (λ x. ℕ) 0 xs)"));
        assert!(!stands(
            "P (elim ‹out of reach lib.A.In.PL› {0} (λ x. ℕ) 0 xs)"
        ));
        assert!(stands("P (prelim {0} n)"));
        // a text with no mark may be as long as the record holds; one with a mark only as long as `antt check` shows whole
        let long = "x ".repeat(crate::report::WHOLE_IN_TEXT / 2 + 1);
        assert!(long.len() <= most && stands(&long));
        assert!(!stands(&format!("{long}‹private lib.Low.seen›")));
        assert!(!stands(&"x".repeat(most + 1)));
    }

    /// What a look that fails drew of the room is given back. What it spent of all that the walk may look at is not: else each of many calls could be looked through as far as
    /// the room goes.
    #[test]
    fn a_look_that_fails_gives_back_the_room_and_not_the_work() {
        let room = Unfolded::default();
        room.trees.set(3);
        room.left.set(10);
        let failed = room.trying(|| {
            room.draw()?;
            room.draw()?;
            None::<()>
        });
        assert!(failed.is_none() && !room.fell_short.get());
        assert_eq!((room.left.get(), room.trees.get()), (10, 1));
        // (the last that may be looked at: the room has given out)
        assert!(room.draw().is_some() && room.fell_short.get());
        assert!(room.draw().is_none());
        assert_eq!((room.left.get(), room.trees.get()), (9, 0));
    }
}
