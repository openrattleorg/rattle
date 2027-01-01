// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! E280's hidden case with every part still live: the long operator is hidden in its `where`, and two
//! shorter ones can read its text.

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

/// (bad) The text of the hidden operator.
#[test]
fn the_hidden_long_operators_text_is_not_read_by_two_shorter_ones() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero

infixr 5 ◌⊢◌
abbrev ◌⊢◌ : ℕ → ℕ → ℕ
a ⊢ b = a

infixr 4 ◌∶◌
abbrev ◌∶◌ : ℕ → ℕ → ℕ
a ∶ b = b

infixr 5 ◌⊢◌∶◌
◌⊢◌∶◌ : ℕ → ℕ → ℕ → ℕ
x ⊢ y ∶ z = f x y z
  where
    f : ℕ → ℕ → ℕ → ℕ
    f a b c = a ⊢ b ∶ c
";
    assert_refused(
        &check_as("lib", text),
        "the_hidden_long_operators_text_is_not_read_by_two_shorter_ones",
    );
}

/// (legit) One of the shorter operators.
#[test]
fn the_shorter_operator_alone_in_the_where_is_accepted() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero

infixr 5 ◌⊢◌
abbrev ◌⊢◌ : ℕ → ℕ → ℕ
a ⊢ b = a

infixr 4 ◌∶◌
abbrev ◌∶◌ : ℕ → ℕ → ℕ
a ∶ b = b

infixr 5 ◌⊢◌∶◌
◌⊢◌∶◌ : ℕ → ℕ → ℕ → ℕ
x ⊢ y ∶ z = f x y z
  where
    f : ℕ → ℕ → ℕ → ℕ
    f a b c = a ⊢ b
";
    assert_accepted(
        &check_as("lib", text),
        "the_shorter_operator_alone_in_the_where_is_accepted",
    );
}

/// (legit) The other reading, grouped in writing.
#[test]
fn the_grouped_reading_in_the_where_is_accepted() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero

infixr 5 ◌⊢◌
abbrev ◌⊢◌ : ℕ → ℕ → ℕ
a ⊢ b = a

infixr 4 ◌∶◌
abbrev ◌∶◌ : ℕ → ℕ → ℕ
a ∶ b = b

infixr 5 ◌⊢◌∶◌
◌⊢◌∶◌ : ℕ → ℕ → ℕ → ℕ
x ⊢ y ∶ z = f x y z
  where
    f : ℕ → ℕ → ℕ → ℕ
    f a b c = (a ⊢ b) ∶ c
";
    assert_accepted(
        &check_as("lib", text),
        "the_grouped_reading_in_the_where_is_accepted",
    );
}

/// (control) Where the long operator is visible, the text is read by it: only it takes a `Bool`
/// after `∶`.
#[test]
fn where_it_is_visible_the_text_is_read_by_the_long_operator() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero, Bool, true

infixr 5 ◌⊢◌
abbrev ◌⊢◌ : ℕ → ℕ → ℕ
a ⊢ b = a

infixr 4 ◌∶◌
abbrev ◌∶◌ : ℕ → ℕ → ℕ
a ∶ b = b

infixr 5 ◌⊢◌∶◌
abbrev ◌⊢◌∶◌ : ℕ → ℕ → Bool → ℕ
a ⊢ b ∶ c = a
g : ℕ
g = zero ⊢ zero ∶ true
";
    assert_accepted(&check_as("lib", text), "visible long operator");
}

/// (legit) The `where` block declares a new, shorter operator from the hidden operator's signs, at
/// another fixity. A cure that keeps the hidden operator in the table must not refuse this.
#[test]
fn a_new_operator_at_another_fixity_from_the_hidden_signs_is_accepted() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero

infixr 5 ◌⊢◌∶◌
◌⊢◌∶◌ : ℕ → ℕ → ℕ → ℕ
x ⊢ y ∶ z = f x y
  where
    infixr 7 ◌⊢◌
    ◌⊢◌ : ℕ → ℕ → ℕ
    a ⊢ b = a
    f : ℕ → ℕ → ℕ
    f a b = a ⊢ b
";
    assert_accepted(&check_as("lib", text), "new operator at another fixity");
}
