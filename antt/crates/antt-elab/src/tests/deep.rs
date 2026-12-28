// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Terms deeper than the stack, made with no recursion as deep as they are. A stuck elimination of a stuck
//! elimination is one flat value: evaluation adds a frame to it without stack, and read-back folds the
//! frames into a term as deep as they are many. A walk that the elaborator makes over such a term, or
//! along such a chain of values or solutions, must use no stack or refuse at the stack limit.

use crate::elab::error::ElabErrorKind as EK;
use crate::session::{CheckOptions, Status, check_file_with};
use antt_terms::StackBudget;

/// The smallest stack a budget can be made for.
const STACK: usize = 2 * StackBudget::MARGIN;

const DATA: &str = "\
data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

data P : ℕ → Type 0 where
  mk : (k : ℕ) → P k

data C : ℕ → ℕ → Type 0 where
  step : (k : ℕ) → C (suc k) k

data Box (A : Type 0) : Type 0 where
  box : A → Box A

data Q (A : Type 0) : Box A → Type 0 where
  mq : (w : Box A) → Q A w

";

/// Local definitions `q0` to `q{doublings}` of type `ty`: `q0` is `once`, and each of the others applies
/// the one before it twice. So `q{doublings}` applies `once` 2^`doublings` times, an argument being
/// evaluated before the function's body. (A top-level definition's call would wait unevaluated.)
fn doubling(doublings: u32, ty: &str, once: &str) -> String {
    let mut lets = format!("let q0 : {ty} = {once} in ");
    for k in 1..=doublings {
        lets += &format!("let q{k} : {ty} = λ y. q{j} (q{j} y) in ", j = k - 1);
    }
    lets
}

/// [`doubling`] of an elimination, which is stuck on whatever the argument is stuck on.
fn eliminations(doublings: u32) -> String {
    let once = "λ y. elim y [ zero ↦ zero | suc k ↦ zero ]";
    doubling(doublings, "ℕ → ℕ", once)
}

/// A declaration `c` in two sizes: one that any stack has room for, and a deep one.
type Text = fn(deep: bool) -> String;

fn a_candidate(deep: bool) -> String {
    let k = if deep { 14 } else { 3 };
    let lets = eliminations(k);
    format!("c : ℕ → ℕ\nc v = {lets}let m : ℕ = _ in let e : P m = mk (q{k} v) in zero\n")
}

fn an_argument_type(deep: bool) -> String {
    let k = if deep { 14 } else { 3 };
    let lets = eliminations(k);
    format!("abbrev c : (v a : ℕ) → ({lets}P (q{k} a)) → P a → ℕ\nc v a w (mk b) = zero\n")
}

fn an_index(deep: bool) -> String {
    let k = if deep { 14 } else { 3 };
    let lets = eliminations(k);
    format!("abbrev c : (v : ℕ) → ({lets}P (q{k} v)) → ℕ\nc v (mk k) = zero\n")
}

/// Coercions along a line of data types, each stuck on its argument: these nest in the value.
fn coercions(deep: bool) -> String {
    let k = if deep { 13 } else { 3 };
    let lets = doubling(k, "Box A → Box A", "λ y. coe 0 1 (i. Box (L i)) y");
    format!(
        "c : (A : Type 0) (L : (i : 𝕀) → Type 0 [ i = 0 ↦ A | i = 1 ↦ A ]) → Box A → ℕ
c A L v = {lets}let m : Box A = _ in let e : Q A (coe 0 1 (i. Box (L i)) m) = mq (q{k} v) in zero\n"
    )
}

/// Blanks `b0`, `b1`, … of which each is solved by a short chain of eliminations of the next.
fn solutions_one_over_the_next(deep: bool) -> String {
    let (k, blanks) = if deep { (8, 64) } else { (2, 4) };
    let mut body = eliminations(k);
    for j in 0..=blanks {
        body += &format!("let b{j} : ℕ = _ in ");
    }
    for j in 0..blanks {
        body += &format!("let e{j} : P b{j} = mk (q{k} b{}) in ", j + 1);
    }
    format!("c : ℕ → ℕ\nc v = {body}let e : P b{blanks} = mk v in zero\n")
}

/// Thousands of blanks, each solved by the successor of the next, and then a candidate that names the
/// first. They are written side by side, as arguments of `g`, so that the text nests little.
fn solutions_in_a_long_chain(deep: bool) -> String {
    let (links, calls) = if deep { (64, 128) } else { (2, 2) };
    let names: Vec<String> = (0..=links).map(|i| format!("a{i}")).collect();
    let steps: String = (0..links)
        .map(|i| format!(" → C a{i} a{}", i + 1))
        .collect();
    let mut body = String::new();
    for j in 0..=calls {
        body += &format!("let b{j} : ℕ = _ in ");
    }
    for j in 0..calls {
        let (blanks, made) = (" _".repeat(links - 1), " (step _)".repeat(links));
        body += &format!("let e{j} : ℕ = g b{j}{blanks} b{}{made} in ", j + 1);
    }
    format!(
        "c : (({} : ℕ){steps} → ℕ) → ℕ → ℕ
c g v = {body}let m : ℕ = _ in let e : P m = mk (suc b0) in let l : P b{calls} = mk v in zero\n",
        names.join(" ")
    )
}

/// `c`'s status and its errors, checked after [`DATA`] on a thread with [`STACK`] bytes of stack.
fn check(text: String) -> (Status, Vec<(EK, String)>) {
    std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || {
            let limits = antt_terms::store::Limits::on(antt_terms::StackBudget::UNLIMITED);
            let checked = check_file_with(
                &format!("{DATA}{text}"),
                CheckOptions::under(limits.with_stack(StackBudget::at_thread_entry(STACK))),
            );
            assert!(checked.stopped.is_none(), "{:?}", checked.stopped);
            let c = checked.decls.last().expect("c");
            let errors = c
                .errors
                .iter()
                .map(|e| (e.kind.clone(), e.message.finding()));
            (c.status, errors.collect())
        })
        .unwrap()
        .join()
        .expect("no stray panic")
}

#[test]
fn a_walk_handed_more_depth_than_there_is_stack_does_not_overflow_it() {
    // where the text beside it takes a walk deeper than the stack has room for
    let rows: [(&str, Text); 6] = [
        ("unify::stuck_on, under Scan::go", a_candidate),
        ("derived::free_levels", an_argument_type),
        ("derived::mentions", an_index),
        ("Unifier::blocker", coercions),
        ("MetaCxt::inlined_size", solutions_one_over_the_next),
        ("a chain of solutions", solutions_in_a_long_chain),
    ];
    for (place, text) in rows {
        // (an overflow ends the whole test program: under `--nocapture` the last of these lines says where)
        println!("{place}");
        let shallow = check(text(false));
        assert_eq!(
            shallow.0,
            Status::Admitted,
            "{place}: the small text should be admitted: {shallow:?}"
        );
        let (status, errors) = check(text(true));
        assert_eq!(
            status,
            Status::Rejected,
            "{place}: the deep text should be rejected: {errors:?}"
        );
        assert!(
            matches!(
                &errors[..],
                [(EK::KernelRejected(antt_terms::ErrorKind::ResourceLimit), said)]
                    if said.contains("deep recursion")
            ),
            "{place}: expected one ResourceLimit error that says \"deep recursion\": {errors:?}"
        );
    }
}

/// A goal that holds a long numeral is told, as not shown, on a stack that has no room for a frame at each of its links.
#[test]
fn a_goal_with_a_long_numeral_is_read_in_a_loop() {
    // (Three walks still go one frame down for each link while the goal is worded: `Machine::as_computed`
    // (`antt-values/src/read.rs`), `Writer::new_term` (`antt-values/src/write.rs`) and, deepest,
    // `termmap::map_nodes_remembering` (`antt-elab/src/elab/termmap.rs`). On Linux 128 MiB is too little for 300,000
    // links and 192 MiB is enough. On Windows (MSVC) the frames are bigger and 192 MiB is not enough: the run then
    // ends at the stack limit and the goal is shown as "…". So the room doubles there.)
    const ROOM: usize = if cfg!(windows) { 384 << 20 } else { 192 << 20 };
    super::clauses_depth::on_a_stack_of(ROOM, || {
        let limits = antt_terms::store::Limits::on(StackBudget::at_thread_entry(ROOM));
        let text = format!("{DATA}c : P (suc 300000)\nc = ?\n");
        let checked = check_file_with(&text, CheckOptions::under(limits));
        let c = checked.decls.last().expect("c");
        assert_eq!(c.status, Status::HasHoles, "{:?}", c.errors);
        let said = &c.goals[0].goal.as_ref().expect("a type").glued;
        assert_eq!(said, crate::elab::GOAL_NOT_SHOWN);
        assert!(c.notes.is_empty(), "{:?}", c.notes);
    })
}

/// What is made once for all tasks has a limit of its own. Its words name no option, and no checked file states it.
#[test]
fn the_limit_on_what_is_made_for_all_tasks_has_its_own_words() {
    let limits = antt_terms::store::Limits::on(StackBudget::UNLIMITED);
    let met = crate::values::met(antt_values::Limit::ForAll, limits, (0, 0));
    let words = antt_text::words::in_words(&met).to_string();
    assert!(words.contains("passes a fixed limit"), "{words}");
    assert_eq!(antt_text::words::the_commands_flag(met.resource), None);
    assert!(!crate::elab::error::Limit::of(met.resource).is_stated_in_a_file());
}
