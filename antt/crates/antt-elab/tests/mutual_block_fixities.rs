// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Fixity lines inside a `mutual` block must name declarations of that block, not operators brought
//! by a `use` line (R89).

use antt_elab::session::{CheckOptions, Checked, MemoryModules, Status, check_with};

const BASE: &str = "\
pub data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

abbrev pub ◌+◌ : ℕ → ℕ → ℕ
zero + m = m
suc n + m = suc (n + m)

pub data List : Type 0 where
  [] : List
  ◌∷◌ : ℕ → List → List
";

const WITH_FIXITY: &str = "\
from lib.Base use ℕ, zero, suc

infixr 5 ◌∷◌
pub data L : Type 0 where
  [] : L
  ◌∷◌ : ℕ → L → L
";

const PARAM_MOD: &str = "\
mod Param (k : ℕ) where
from lib.Base use ℕ, zero, suc

abbrev pub ◌⊕◌ : ℕ → ℕ → ℕ
a ⊕ b = k
";

const FILES: [(&str, &str); 4] = [
    (
        "lib",
        "pub mod Base\npub mod WithFixity\npub mod Param\npub mod Use\n",
    ),
    ("lib.Base", BASE),
    ("lib.WithFixity", WITH_FIXITY),
    ("lib.Param", PARAM_MOD),
];

fn run_as(module: &str, text: &str) -> Checked {
    let map = FILES
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect();
    let mut modules = MemoryModules(map);
    let (module, text) = (module.to_string(), text.to_string());
    antt_terms::with_large_stack(move |stack| {
        check_with(&text, &module, &mut modules, CheckOptions::on(stack))
    })
}

fn has_error(c: &Checked, needle: &str) -> bool {
    if let Some(e) = &c.stopped
        && e.words().contains(needle)
    {
        return true;
    }
    c.decls
        .iter()
        .flat_map(|d| d.errors.iter())
        .any(|e| e.message.to_string().contains(needle))
}

#[test]
fn mutual_refuses_fixity_for_operator_brought_by_late_use() {
    let text = "\
from lib.Base use ℕ, zero, suc

mod _ (m : ℕ) where
  from lib.Param m use ◌⊕◌
  mutual
    infixl 6 ◌⊕◌
    f : ℕ → ℕ
    f x = x
";
    let c = run_as("lib.Use", text);
    assert!(
        !c.accepted(),
        "fixity in mutual for late-brought operator must be refused, not dropped in silence"
    );
    assert!(
        has_error(&c, "is not declared in this block"),
        "stopped={:?} decls={:?}",
        c.stopped,
        c.decls
    );
}

#[test]
fn mutual_refuses_fixity_for_operator_brought_by_header_use() {
    let text = "\
from lib.Base use ℕ, zero, ◌+◌

mutual
  infixl 6 ◌+◌
  f : ℕ → ℕ
  f x = x
";
    let c = run_as("lib.Use", text);
    assert!(
        !c.accepted(),
        "fixity in mutual for header-brought operator must be refused"
    );
    assert!(
        has_error(&c, "is not declared in this block"),
        "stopped={:?} decls={:?}",
        c.stopped,
        c.decls
    );
}

#[test]
fn mutual_accepts_own_operator_shared_constructor_and_where_operator() {
    let text = "\
from lib.Base use ℕ, zero, suc
from lib.WithFixity use L, ◌∷◌

mutual
  infixr 5 ◌∷◌
  data T : Type 0 where
    ◌∷◌ : ℕ → T → T

mutual
  infixl 6 ◌*◌
  ◌*◌ : ℕ → ℕ → ℕ
  zero * m = zero
  suc n * m = h n m
    where
      infixl 6 ◌#◌
      ◌#◌ : ℕ → ℕ → ℕ
      a # b = b
      h : ℕ → ℕ → ℕ
      h a b = a # b
";
    let c = run_as("lib.Use", text);
    assert!(c.stopped.is_none(), "{:?}", c.stopped);
    for d in &c.decls {
        assert_eq!(d.status, Status::Admitted, "{}: {:?}", d.name, d.errors);
    }
}
