// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! E280's hidden case, in a face: a `where` block hides the enclosing operator (s3 §3.3, D10); its signs there must
//! not be read by another operator of the same spelling.

//! E280's covered-further-down case, with the use of the operator standing inside a `mutual`
//! block above the file's covering declaration. surface-syntax.md:358;
//! s3-scope-and-resolution.md:123-124.

use antt_elab::hash::Map;
use antt_elab::session::{CheckOptions, Checked, MemoryModules, check_with};

/// The module tree: `lib.Base` declares the operators, `lib.Ops` the records whose fields
/// re-use their signs, and `lib.App` is the text under test.
const ROOT: &str = "pub mod Base\npub mod Ops\npub mod App\n";

const BASE: &str = "\
pub data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

pub data Bool : Type 0 where
  true : Bool
  false : Bool

infixl 6 ◌+◌
abbrev pub ◌+◌ : ℕ → ℕ → ℕ
a + b = a

infixr 4 ◌⊢◌
abbrev pub ◌⊢◌ : ℕ → ℕ → ℕ
a ⊢ b = b

infixr 4 ◌⊢◌∶◌
abbrev pub ◌⊢◌∶◌ : ℕ → ℕ → ℕ → ℕ
a ⊢ b ∶ c = c
";

const OPS: &str = "\
from lib.Base use ℕ

pub record Plain : Type 0 where
  pub + : ℕ → ℕ → ℕ
  pub ⊢ : ℕ → ℕ → ℕ
  pub ∧ : ℕ → ℕ → ℕ

abbrev pub plain : Plain
plain = record { + = λ a b. b ; ⊢ = λ a b. b ; ∧ = λ a b. a }

pub record Not : Type 0 where
  infixl 6 ◌+◌
  pub ◌+◌ : ℕ → ℕ → ℕ
  infixr 4 ◌⊢◌
  pub ◌⊢◌ : ℕ → ℕ → ℕ
  infixr 6 ◌∧◌
  pub ◌∧◌ : ℕ → ℕ → ℕ

abbrev pub not : Not
not = record { ◌+◌ = λ a b. b ; ◌⊢◌ = λ a b. b ; ◌∧◌ = λ a b. a }
";

const FILES: [(&str, &str); 3] = [("lib", ROOT), ("lib.Base", BASE), ("lib.Ops", OPS)];

fn check_as(module: &str, text: &str) -> Checked {
    let map: Map<String, String> = FILES
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect();
    let mut modules = MemoryModules(map);
    let (module, text) = (module.to_string(), text.to_string());
    antt_terms::with_large_stack(move |stack| {
        check_with(&text, &module, &mut modules, CheckOptions::on(stack))
    })
}

fn error_texts(c: &Checked) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(e) = &c.stopped {
        out.push(e.message.finding());
    }
    for d in &c.decls {
        for e in &d.errors {
            out.push(e.message.finding());
        }
    }
    out
}

fn assert_refused(c: &Checked, ctx: &str) {
    eprintln!(
        "DUMP refused {ctx}: accepted={} errors={:?} decls={:?}",
        c.accepted(),
        error_texts(c),
        (c.decls.iter())
            .map(|d| (d.name.as_str(), &d.status))
            .collect::<Vec<_>>()
    );
    assert!(
        !c.accepted(),
        "{ctx}: the rules mean to refuse this, but it was accepted; errors={:?} decls={:?}",
        error_texts(c),
        (c.decls.iter())
            .map(|d| (d.name.as_str(), &d.status))
            .collect::<Vec<_>>()
    );
}

fn assert_accepted(c: &Checked, ctx: &str) {
    eprintln!(
        "DUMP accepted {ctx}: accepted={} errors={:?} decls={:?}",
        c.accepted(),
        error_texts(c),
        (c.decls.iter())
            .map(|d| (d.name.as_str(), &d.status))
            .collect::<Vec<_>>()
    );
    assert!(
        c.accepted(),
        "{ctx}: the legitimate text must stay accepted; errors={:?} decls={:?}",
        error_texts(c),
        (c.decls.iter())
            .map(|d| (d.name.as_str(), &d.status))
            .collect::<Vec<_>>()
    );
}

/// (bad) `∧` is the enclosing operator, hidden in its `where`; the face must not read the built-in.
#[test]
fn the_hidden_enclosing_connective_in_a_face_is_not_the_built_in() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero

infixr 6 ◌∧◌
◌∧◌ : (x y : 𝔽) → ℕ
x ∧ y = f x y
  where
    f : (a b : 𝔽) → ℕ
    f a b = hcom 0 1 zero [ a ∧ b ↦ j. zero ]
";
    assert_refused(
        &check_as("lib", text),
        "the_hidden_enclosing_connective_in_a_face_is_not_the_built_in",
    );
}

/// (control) Nothing names `∧` here.
#[test]
fn a_face_in_the_where_of_another_operator_reads_the_built_in() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero

infixr 6 ◌∔◌
◌∔◌ : (x y : 𝔽) → ℕ
x ∔ y = f x y
  where
    f : (a b : 𝔽) → ℕ
    f a b = hcom 0 1 zero [ a ∧ b ↦ j. zero ]
";
    assert_accepted(
        &check_as("lib", text),
        "a_face_in_the_where_of_another_operator_reads_the_built_in",
    );
}

/// (legit) The built-in by its path.
#[test]
fn the_built_in_path_in_the_where_of_the_hidden_connective_is_accepted() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero

infixr 6 ◌∧◌
◌∧◌ : (x y : 𝔽) → ℕ
x ∧ y = f x y
  where
    f : (a b : 𝔽) → ℕ
    f a b = hcom 0 1 zero [ a Prim.Cof.∧ b ↦ j. zero ]
";
    assert_accepted(
        &check_as("lib", text),
        "the_built_in_path_in_the_where_of_the_hidden_connective_is_accepted",
    );
}

/// (control) Where the file's `◌∧◌` is visible, the face does not read the built-in.
#[test]
fn below_the_files_own_connective_the_face_is_refused() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero

infixr 6 ◌∧◌
◌∧◌ : (x y : 𝔽) → ℕ
x ∧ y = zero

g : (a b : 𝔽) → ℕ
g a b = hcom 0 1 zero [ a ∧ b ↦ j. zero ]
";
    assert_refused(
        &check_as("lib", text),
        "below_the_files_own_connective_the_face_is_refused",
    );
}

/// (control) The same inside the `where` of a function that hides nothing of `∧`.
#[test]
fn in_another_functions_where_the_face_is_refused_too() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero

infixr 6 ◌∧◌
◌∧◌ : (x y : 𝔽) → ℕ
x ∧ y = zero

g : (a b : 𝔽) → ℕ
g a b = f a b
  where
    f : (c d : 𝔽) → ℕ
    f c d = hcom 0 1 zero [ c ∧ d ↦ j. zero ]
";
    assert_refused(
        &check_as("lib", text),
        "in_another_functions_where_the_face_is_refused_too",
    );
}
