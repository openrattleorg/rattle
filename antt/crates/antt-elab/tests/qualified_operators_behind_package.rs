// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Qualified operators written behind the keyword `package.` vs behind a named block `«package»` (E302).

use antt_elab::session::{CheckOptions, Checked, MemoryModules, NoModules, Status, check_with};

const X: &str = "\
pub data ℕ : Type 0 where
  zero : ℕ
  suc : ℕ → ℕ

infixl 6 ◌+◌
abbrev pub ◌+◌ : ℕ → ℕ → ℕ
zero + m = m
suc n + m = suc (n + m)
";

const FILES: [(&str, &str); 2] = [("lib", "pub mod X\npub mod Use\n"), ("lib.X", X)];

const HEADER: &str = "use lib.X\nfrom lib.X use ℕ, zero, suc\n\n";

fn run_as(files: &[(&str, &str)], module: &str, text: &str) -> Checked {
    let map = files
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect();
    let mut modules = MemoryModules(map);
    let (module, text) = (module.to_string(), text.to_string());
    antt_terms::with_large_stack(move |stack| {
        check_with(&text, &module, &mut modules, CheckOptions::on(stack))
    })
}

/// The `package.` keyword and a named block `«package»` do not name the same operators.
#[test]
fn package_keyword_and_escaped_package_block_do_not_collide() {
    let block = "\
mod «package» where
  pub mod lib where
    pub mod X where
      infixl 6 ◌+◌
      abbrev pub ◌+◌ : ℕ → ℕ → ℕ
      a + b = zero
";
    let text = format!(
        "{HEADER}{block}
first : Path ℕ ((suc zero «package».lib.X.+ suc zero) package.lib.X.+ (suc zero package.lib.X.+ suc zero)) (suc (suc zero))
first = λ i. suc (suc zero)

second : Path ℕ ((suc zero package.lib.X.+ suc zero) package.lib.X.+ (suc zero «package».lib.X.+ suc zero)) (suc (suc zero))
second = λ i. suc (suc zero)

bad : Path ℕ (suc zero «package».lib.X.+ suc zero) (suc zero package.lib.X.+ suc zero)
bad = λ i. zero
"
    );
    let c = run_as(&FILES, "lib.Use", &text);
    assert!(c.stopped.is_none(), "{:?}", c.stopped);
    for name in ["first", "second"] {
        let d = c.decls.iter().find(|d| d.name == name).expect(name);
        assert_eq!(d.status, Status::Admitted, "{name}: {:?}", d.errors);
    }
    let bad = c.decls.iter().find(|d| d.name == "bad").expect("bad");
    assert_ne!(bad.status, Status::Admitted);
}

#[test]
fn escaped_package_operator_error_does_not_double_escape() {
    let text = format!(
        "{HEADER}mod «package» where
  infixl 6 ◌+◌
  abbrev pub ◌+◌ : ℕ → ℕ → ℕ
  a + b = zero

f : ℕ
f = «package».+ zero
"
    );
    let c = run_as(&FILES, "lib.Use", &text);
    let said = c
        .stopped
        .as_ref()
        .map(|e| e.words().into_owned())
        .or_else(|| {
            c.decls
                .iter()
                .find_map(|d| d.errors.first().map(|e| e.message.to_string()))
        })
        .unwrap_or_default();
    assert!(said.contains("«package».+"), "{said}");
    assert!(!said.contains("««package»»"), "{said}");
}

#[test]
fn session_operators_distinguishes_escaped_package_from_keyword() {
    let text = "x = a «package».+ b package.lib.X.+ c\n";
    let found = antt_elab::session::operators::brought(
        "U",
        text,
        &mut NoModules,
        Default::default(),
        antt_terms::StackBudget::UNLIMITED,
    );
    let found = found.expect("it spells no operator");
    let names: Vec<&str> = found.iter().map(|(name, _)| name.as_str()).collect();
    assert!(names.contains(&"«package».+"), "{found:?}");
    assert!(names.contains(&"package.lib.X.+"), "{found:?}");
    assert!(!names.contains(&"package.+"), "{found:?}");
}
