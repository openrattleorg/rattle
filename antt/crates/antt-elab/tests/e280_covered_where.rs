// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! E280's covered-further-down case, with the use of the operator standing inside a `where`
//! function of a declaration above the file's covering declaration.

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

#[test]
fn a_use_in_a_where_function_without_the_covering_declaration_is_accepted() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use *

bad : ℕ
bad = f zero
  where
    f : ℕ → ℕ
    f x = x + zero
";
    assert_accepted(
        &check_as("lib", text),
        "the same text without the covering declaration",
    );
}

/// The glob's `◌+◌` is covered by the file's own `◌+◌` further down; a use inside a `where`
/// function of a declaration above the covering declaration must be refused ("the file declares
/// it further down"), not silently read as the glob's operator.
#[test]
fn an_operator_covered_further_down_is_not_read_from_the_glob() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use *

bad : ℕ
bad = f zero
  where
    f : ℕ → ℕ
    f x = x + zero

infixl 6 ◌+◌
abbrev ◌+◌ : ℕ → ℕ → ℕ
◌+◌ a b = b
";
    assert_refused(
        &check_as("lib", text),
        "operator covered by a declaration further down, used in a where function",
    );
}

/// The same declaration is the new notation defined from those signs, and after it the text
/// is read by it and accepted.
#[test]
fn the_declaration_that_covers_the_glob_is_a_new_notation_and_is_accepted() {
    let text = "\
pub mod Base
pub mod Ops
from lib.Base use *

infixl 6 ◌+◌
abbrev ◌+◌ : ℕ → ℕ → ℕ
◌+◌ a b = b

good : ℕ
good = zero + zero
";
    assert_accepted(
        &check_as("lib", text),
        "the covering declaration as a new notation",
    );
}
