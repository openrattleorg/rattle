// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! E280's hidden case where a live operator that was there before has another fixity than the
//! hidden one.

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

/// (control) With the long operator visible, the two fixities clash and the text is refused.
#[test]
fn where_both_are_visible_the_text_is_refused() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero

infixr 7 ◌⊢◌
abbrev ◌⊢◌ : ℕ → ℕ → ℕ
a ⊢ b = a

infixr 4 ◌∶◌
abbrev ◌∶◌ : ℕ → ℕ → ℕ
a ∶ b = b

infixr 5 ◌⊢◌∶◌
◌⊢◌∶◌ : ℕ → ℕ → ℕ → ℕ
◌⊢◌∶◌ x y z = x

g : ℕ
g = zero ⊢ zero ∶ zero
";
    assert_refused(
        &check_as("lib", text),
        "where_both_are_visible_the_text_is_refused",
    );
}

/// (bad) Hiding it must not make the text readable.
#[test]
fn in_the_where_of_the_long_operator_the_text_is_refused() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use ℕ, zero

infixr 7 ◌⊢◌
abbrev ◌⊢◌ : ℕ → ℕ → ℕ
a ⊢ b = a

infixr 4 ◌∶◌
abbrev ◌∶◌ : ℕ → ℕ → ℕ
a ∶ b = b

infixr 5 ◌⊢◌∶◌
◌⊢◌∶◌ : ℕ → ℕ → ℕ → ℕ
◌⊢◌∶◌ x y z = f x y z
  where
    f : ℕ → ℕ → ℕ → ℕ
    f a b c = a ⊢ b ∶ c
";
    assert_refused(
        &check_as("lib", text),
        "in_the_where_of_the_long_operator_the_text_is_refused",
    );
}
