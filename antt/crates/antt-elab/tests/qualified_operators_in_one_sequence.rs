// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use antt_elab::session::{CheckOptions, Checked, MemoryModules, Status, check_with};

const X: &str = "\
pub data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

infixl 6 ◌+◌
abbrev pub ◌+◌ : ℕ → ℕ → ℕ
zero + m = m
suc n + m = suc (n + m)

infix 1 if◌then◌else◌
abbrev pub if◌then◌else◌ : ℕ → ℕ → ℕ → ℕ
if a then b else c = b
";
const FILES: [(&str, &str); 2] = [("lib", "pub mod X\npub mod Use\n"), ("lib.X", X)];
const HEADER: &str = "use lib.X\nfrom lib.X use ℕ, zero, suc\n\n";
const BLOCK: &str = "\
mod «package» where
  pub mod lib where
    pub mod X where
      infixl 6 ◌+◌
      abbrev pub ◌+◌ : ℕ → ℕ → ℕ
      a + b = zero
      infix 1 if◌then◌else◌
      abbrev pub if◌then◌else◌ : ℕ → ℕ → ℕ → ℕ
      if a then b else c = c
";

fn run(text: &str) -> Checked {
    let map = FILES
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect();
    let mut modules = MemoryModules(map);
    let text = text.to_string();
    antt_terms::with_large_stack(move |stack| {
        check_with(&text, "lib.Use", &mut modules, CheckOptions::on(stack))
    })
}
fn ok(c: &Checked, name: &str) -> bool {
    c.stopped.is_none()
        && c.decls
            .iter()
            .find(|d| d.name == name)
            .is_some_and(|d| d.status == Status::Admitted)
}
fn show(c: &Checked) -> String {
    format!(
        "stopped={:?} {:?}",
        c.stopped.as_ref().map(|e| e.words().into_owned()),
        c.decls
            .iter()
            .map(|d| (d.name.to_string(), format!("{:?}", d.status)))
            .collect::<Vec<_>>()
    )
}

#[test]
fn flat_true_is_admitted_and_flat_false_is_refused() {
    let text = format!("{HEADER}{BLOCK}
flat_true : Path ℕ (suc zero «package».lib.X.+ suc zero package.lib.X.+ suc zero) (suc zero)
flat_true = λ i. suc zero

flat_false : Path ℕ (suc zero «package».lib.X.+ suc zero package.lib.X.+ suc zero) zero
flat_false = λ i. zero

rev_true : Path ℕ (suc zero package.lib.X.+ suc zero «package».lib.X.+ suc zero) zero
rev_true = λ i. zero

rev_false : Path ℕ (suc zero package.lib.X.+ suc zero «package».lib.X.+ suc zero) (suc (suc (suc zero)))
rev_false = λ i. suc (suc (suc zero))
");
    let c = run(&text);
    let s = show(&c);
    assert!(ok(&c, "flat_true"), "flat_true must be admitted: {s}");
    assert!(!ok(&c, "flat_false"), "flat_false must be refused: {s}");
    assert!(ok(&c, "rev_true"), "rev_true must be admitted: {s}");
    assert!(!ok(&c, "rev_false"), "rev_false must be refused: {s}");
}

#[test]
fn mixfix_both_spellings_in_one_sequence() {
    let text = format!("{HEADER}{BLOCK}
m_true : Path ℕ (package.lib.X.if zero then (suc zero) else zero) (suc zero)
m_true = λ i. suc zero

n_true : Path ℕ («package».lib.X.if zero then (suc zero) else zero) zero
n_true = λ i. zero

mm_true : Path ℕ (package.lib.X.if zero then («package».lib.X.if zero then (suc zero) else zero) else zero) zero
mm_true = λ i. zero
");
    let c = run(&text);
    let s = show(&c);
    assert!(ok(&c, "m_true"), "{s}");
    assert!(ok(&c, "n_true"), "{s}");
    assert!(ok(&c, "mm_true"), "{s}");
}

#[test]
fn plain_qualified_unaffected() {
    let text = format!(
        "{HEADER}
p_true : Path ℕ (suc zero lib.X.+ suc zero lib.X.+ suc zero) (suc (suc (suc zero)))
p_true = λ i. suc (suc (suc zero))
q_true : Path ℕ (suc zero package.lib.X.+ suc zero package.lib.X.+ suc zero) (suc (suc (suc zero)))
q_true = λ i. suc (suc (suc zero))
"
    );
    let c = run(&text);
    let s = show(&c);
    assert!(ok(&c, "p_true"), "{s}");
    assert!(ok(&c, "q_true"), "{s}");
}
