// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Counterexamples to letting a new notation take a hidden operator's signs: the waiver must hold
//! at the very sign, not for the whole lookup.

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

#[test]
fn m1_an_unused_new_operator_does_not_clear_a_fixity_clash() {
    let text = "\
pub mod Base
pub mod Ops
pub data T : Type 0 where
  t : T

infixr 7 ◌⊢◌
◌⊢◌ : T → T → T
◌⊢◌ a b = a
infixr 5 ◌⊢◌∶◌
◌⊢◌∶◌ : T → T → T → T
◌⊢◌∶◌ x y z = f x y
  where
    infixr 7 ◌⊢◌⇒◌
    ◌⊢◌⇒◌ : T → T → T → T
    ◌⊢◌⇒◌ a b c = c
    f : T → T → T
    f x y = probe x y
      where
        probe : T → T → T
        probe a b = a ⊢ b
";
    assert_refused(
        &check_as("lib", text),
        "m1_an_unused_new_operator_does_not_clear_a_fixity_clash",
    );
}

#[test]
fn m2_all_the_new_operators_signs_present_but_taken_by_a_tighter_one() {
    let text = "\
pub mod Base
pub mod Ops
pub data T : Type 0 where
  t : T

infixr 7 ◌⊢◌
◌⊢◌ : T → T → T
◌⊢◌ a b = a
infixr 9 ◌⊗◌⇒◌∶◌
◌⊗◌⇒◌∶◌ : T → T → T → T → T
◌⊗◌⇒◌∶◌ a b c d = d
infixr 6 ◌⋆◌
◌⋆◌ : T → T → T
◌⋆◌ a b = b
infixr 5 ◌⊢◌∶◌
◌⊢◌∶◌ : T → T → T → T
◌⊢◌∶◌ x y z = f x y
  where
    infixr 7 ◌⊢◌⇒◌
    ◌⊢◌⇒◌ : T → T → T → T
    ◌⊢◌⇒◌ a b c = c
    f : T → T → T
    f x y = probe x y x x x x
      where
        probe : T → T → T → T → T → T → T
        probe a b c d e f = a ⊢ b ⊗ c ⇒ d ∶ e ⋆ f
";
    assert_refused(
        &check_as("lib", text),
        "m2_all_the_new_operators_signs_present_but_taken_by_a_tighter_one",
    );
}

/// A continuation of the operator already open wins over an infix of its own, so here the new
/// operator's fixity is never asked: the third slot of `◌◇◌⊢◌` takes a `U` in the `where` as it
/// does with everything visible.
#[test]
fn m8_the_continuation_wins_in_the_where_as_it_does_outside() {
    let text = "\
pub mod Base
pub mod Ops
pub data T : Type 0 where
  t : T

pub data U : Type 0 where
  u : U

infixr 6 ◌◇◌
◌◇◌ : T → T → T
◌◇◌ a b = a
infixr 6 ◌◇◌⊢◌
◌◇◌⊢◌ : T → T → U → T
◌◇◌⊢◌ a b c = a
infixr 7 ◌⊢◌
◌⊢◌ : T → T → T
◌⊢◌ x y = f x
  where
    infixr 5 ◌⊢◌!◌
    ◌⊢◌!◌ : T → T → T → T
    ◌⊢◌!◌ a b c = c
    f : T → T
    f z = probe z z u
      where
        probe : T → T → U → T
        probe a b c = a ◇ b ⊢ c
";
    assert_accepted(&check_as("lib", text), "m8");
}

#[test]
fn m9_one_genuine_use_does_not_pay_for_another_occurrence() {
    let text = "\
pub mod Base
pub mod Ops
pub data T : Type 0 where
  t : T

infixr 7 ◌⊢◌
◌⊢◌ : T → T → T
◌⊢◌ a b = a
infixr 6 ◌⋆◌
◌⋆◌ : T → T → T
◌⋆◌ a b = b
infixr 5 ◌⊢◌∶◌
◌⊢◌∶◌ : T → T → T → T
◌⊢◌∶◌ x y z = f x y
  where
    infixr 7 ◌⊢◌⇒◌
    ◌⊢◌⇒◌ : T → T → T → T
    ◌⊢◌⇒◌ a b c = c
    f : T → T → T
    f x y = probe x y x x x
      where
        probe : T → T → T → T → T → T
        probe a b c d e = a ⊢ b ⋆ c ⊢ d ⇒ e
";
    assert_refused(
        &check_as("lib", text),
        "m9_one_genuine_use_does_not_pay_for_another_occurrence",
    );
}

#[test]
fn m10_the_new_operator_itself_is_accepted() {
    let text = "\
pub mod Base
pub mod Ops
pub data T : Type 0 where
  t : T

infixr 5 ◌⊢◌∶◌
◌⊢◌∶◌ : T → T → T → T
◌⊢◌∶◌ x y z = f x y
  where
    infixr 7 ◌⊢◌⇒◌
    ◌⊢◌⇒◌ : T → T → T → T
    ◌⊢◌⇒◌ a b c = c
    f : T → T → T
    f x y = probe x y x
      where
        probe : T → T → T → T
        probe a b c = a ⊢ b ⇒ c
";
    assert_accepted(
        &check_as("lib", text),
        "m10_the_new_operator_itself_is_accepted",
    );
}

/// The hiding block belongs to a sibling.
#[test]
fn m3_a_mutual_sibling_supplies_the_ghost() {
    let text = "\
pub mod Base
pub mod Ops
pub data T : Type 0 where
  t : T

infixr 7 ◌⊢◌
◌⊢◌ : T → T → T
◌⊢◌ a b = a
mutual
  infixr 5 ◌⊢◌∶◌
  ◌⊢◌∶◌ : T → T → T → T
  ◌⊢◌∶◌ x y z = z
  g : T → T → T
  g x y = probe x y
    where
      infixr 7 ◌⊢◌⇒◌
      ◌⊢◌⇒◌ : T → T → T → T
      ◌⊢◌⇒◌ a b c = c
      probe : T → T → T
      probe a b = a ⊢ b
";
    assert_refused(
        &check_as("lib", text),
        "m3_a_mutual_sibling_supplies_the_ghost",
    );
}

/// The would-be witness is itself hidden.
#[test]
fn m5_a_hidden_new_operator_does_not_excuse_another_ghost() {
    let text = "\
pub mod Base
pub mod Ops
pub data T : Type 0 where
  t : T

infixr 7 ◌⊢◌
◌⊢◌ : T → T → T
◌⊢◌ a b = a
infixr 5 ◌⊢◌∶◌
◌⊢◌∶◌ : T → T → T → T
◌⊢◌∶◌ x y z = f x y
  where
    infixr 7 ◌⊢◌⇒◌
    ◌⊢◌⇒◌ : T → T → T
    ◌⊢◌⇒◌ u v = probe u v
      where
        probe : T → T → T
        probe a b = a ⊢ b
    f : T → T → T
    f a b = a
";
    assert_refused(
        &check_as("lib", text),
        "m5_a_hidden_new_operator_does_not_excuse_another_ghost",
    );
}
