// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! E280's hidden case, the plain-name exit: a `where` block hides the enclosing operator, and its
//! sign must not be read there as a plain name from elsewhere.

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

/// (bad) In the `where` of `◌∧◌`, `∧` must not be the opened plain name.
#[test]
fn the_hidden_operators_sign_is_not_read_as_a_plain_name() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero
from lib.Ops use Plain, plain

open plain use ∧

infixr 6 ◌∧◌
◌∧◌ : ℕ → ℕ → ℕ
x ∧ y = f x
  where
    f : ℕ → ℕ
    f a = ∧ a a
";
    assert_refused(
        &check_as("lib", text),
        "the_hidden_operators_sign_is_not_read_as_a_plain_name",
    );
}

/// (control) Where `◌∧◌` is visible, its sign is no plain name.
#[test]
fn below_the_operator_the_sign_is_not_a_plain_name() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero
from lib.Ops use Plain, plain

open plain use ∧

infixr 6 ◌∧◌
◌∧◌ : ℕ → ℕ → ℕ
x ∧ y = x

g : ℕ
g = ∧ zero zero
";
    assert_refused(
        &check_as("lib", text),
        "below_the_operator_the_sign_is_not_a_plain_name",
    );
}

/// (legit) The same `where`, with the name written between parentheses.
#[test]
fn the_escaped_plain_name_in_the_where_is_accepted() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero
from lib.Ops use Plain, plain

open plain use ∧

infixr 6 ◌∧◌
◌∧◌ : ℕ → ℕ → ℕ
x ∧ y = f x
  where
    f : ℕ → ℕ
    f a = (∧) a a
";
    assert_accepted(&check_as("lib", text), "escaped plain name in the where");
}

/// (legit) The `where` block declares a new operator from the hidden operator's sign and uses it.
#[test]
fn a_new_operator_from_the_hidden_sign_in_the_where_is_accepted() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero
from lib.Ops use Plain, plain

open plain use ∧

infixr 6 ◌∧◌
◌∧◌ : ℕ → ℕ → ℕ
x ∧ y = f x y
  where
    infixr 6 ◌∧◌‼◌
    ◌∧◌‼◌ : ℕ → ℕ → ℕ → ℕ
    a ∧ b ‼ c = c
    f : ℕ → ℕ → ℕ
    f a b = a ∧ b ‼ zero
";
    assert_accepted(&check_as("lib", text), "new operator from the hidden sign");
}
