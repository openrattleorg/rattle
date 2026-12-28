// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Attacks on the waiver from a second model: a ghost as witness, and two declarations of one block.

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

#[test]
fn o23_a_ghost_does_not_expel_another_ghost() {
    let text = "\
pub mod Base
pub mod Ops
pub data T : Type 0 where
  t : T

infixr 7 ◌⊢◌‖◌
◌⊢◌‖◌ : T → T → T → T
◌⊢◌‖◌ a b c = c
infixr 5 ◌⊢◌∶◌
◌⊢◌∶◌ : T → T → T → T
◌⊢◌∶◌ x y z = f x y
  where
    infixr 7 ◌⊢◌
    ◌⊢◌ : T → T → T
    ◌⊢◌ a b = a
      where
        probe : T → T → T → T
        probe a b c = a ⊢ b ‖ c
    f : T → T → T
    f a b = a
";
    assert_refused(
        &check_as("lib", text),
        "o23_a_ghost_does_not_expel_another_ghost",
    );
}

#[test]
fn o24_two_old_siblings_that_clashed_still_clash() {
    let text = "\
pub mod Base
pub mod Ops
pub data T : Type 0 where
  t : T

infixr 5 ◌⊢◌∶◌
◌⊢◌∶◌ : T → T → T → T
◌⊢◌∶◌ x y z = f x y
  where
    infixr 7 ◌⊢◌‖◌
    ◌⊢◌‖◌ : T → T → T → T
    ◌⊢◌‖◌ a b c = a
    infixr 5 ◌⊢◌
    ◌⊢◌ : T → T → T
    ◌⊢◌ a b = a
      where
        probe : T → T → T → T
        probe a b c = a ⊢ b ‖ c
    f : T → T → T
    f a b = a
";
    assert_refused(
        &check_as("lib", text),
        "o24_two_old_siblings_that_clashed_still_clash",
    );
}
