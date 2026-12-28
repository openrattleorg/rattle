// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! E172: importing the same operator with two different fixities is refused in either order,
//! whether through header `use` lines, globs, or late `use` lines inside a named block.

use antt_elab::hash::Map;
use antt_elab::session::{CheckOptions, Checked, MemoryModules, check_with};

const BASE: &str = "\
infix 4 ◌≡◌
abbrev pub ◌≡◌ {a} : {A : Type a} → A → A → Type a
◌≡◌ {A = A} x y = Path A x y

abbrev pub refl {a} : {A : Type a} → {x : A} → x ≡ x
refl {x = x} = λ i. x

pub data T : Type 0 where
  a : T
  b : T
  c : T
  node : T → T → T

abbrev pub ◌⋆◌ : T → T → T
◌⋆◌ x y = node x y

pub data D : Type 0 where
  d : D
  ◌∘◌ : D → D → D

abbrev pub ⟨◌⟩ : T → T
⟨◌⟩ x = x
";

const RAW_P: &str = "\
from lib.Base use T
mod RawP (k : T) where
pub from lib.Base use ◌⋆◌, ◌∘◌, ⟨◌⟩
";

const LEFT_P: &str = "\
from lib.Base use T
mod LeftP (k : T) where
pub from lib.RawP k use ◌⋆◌, ◌∘◌, ⟨◌⟩
infixl 6 ◌⋆◌
infixl 5 ◌∘◌
";

const RIGHT_P: &str = "\
from lib.Base use T
mod RightP (k : T) where
pub from lib.RawP k use ◌⋆◌, ◌∘◌, ⟨◌⟩
infixr 6 ◌⋆◌
infixr 5 ◌∘◌
";

const LEFT: &str = "\
from lib.Base use a
pub from lib.LeftP a use ◌⋆◌, ◌∘◌, ⟨◌⟩
";

const LEFT2: &str = "\
from lib.Base use a
pub from lib.LeftP a use ◌⋆◌, ◌∘◌, ⟨◌⟩
";

const RIGHT: &str = "\
from lib.Base use a
pub from lib.RightP a use ◌⋆◌, ◌∘◌, ⟨◌⟩
";

const LIB: &str = "\
pub mod Base
pub mod RawP
pub mod LeftP
pub mod RightP
pub mod Left
pub mod Left2
pub mod Right
";

fn modules() -> Map<String, String> {
    [
        ("lib", LIB),
        ("lib.Base", BASE),
        ("lib.RawP", RAW_P),
        ("lib.LeftP", LEFT_P),
        ("lib.RightP", RIGHT_P),
        ("lib.Left", LEFT),
        ("lib.Left2", LEFT2),
        ("lib.Right", RIGHT),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect()
}

fn check(entry_name: &str, text: &str) -> Checked {
    let mut map = MemoryModules(modules());
    let text = text.to_string();
    let entry_name = entry_name.to_string();
    antt_terms::with_large_stack(move |stack| {
        check_with(&text, &entry_name, &mut map, CheckOptions::on(stack))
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
    for m in &c.modules {
        if let Some(e) = &m.stopped {
            out.push(format!("{}: {}", m.name, e.message.finding()));
        }
        for d in &m.decls {
            for e in &d.errors {
                out.push(format!("{}.{}: {}", m.name, d.name, e.message.finding()));
            }
        }
    }
    out
}

fn assert_refused_with(c: &Checked, needle: &str, ctx: &str) {
    let errs = error_texts(c);
    assert!(
        !c.accepted() && errs.iter().any(|s| s.contains(needle)),
        "{ctx}: expected refusal containing {needle:?}, got accepted={} errors={errs:?}",
        c.accepted()
    );
}

fn assert_accepted(c: &Checked, ctx: &str) {
    assert!(
        c.accepted(),
        "{ctx}: expected accepted, got errors={:?} decls={:?}",
        error_texts(c),
        c.decls
    );
}

#[test]
fn positive_control_one_global_gets_two_fixities() {
    let left_text = "\
from lib.Base use T, a, b, c, node, ◌≡◌, refl
from lib.Left use ◌⋆◌

left-assoc : a ⋆ b ⋆ c ≡ node (node a b) c
left-assoc = refl
";
    assert_accepted(&check("M", left_text), "lib.Left infixl");

    let right_text = "\
from lib.Base use T, a, b, c, node, ◌≡◌, refl
from lib.Right use ◌⋆◌

right-assoc : a ⋆ b ⋆ c ≡ node a (node b c)
right-assoc = refl
";
    assert_accepted(&check("M", right_text), "lib.Right infixr");
}

#[test]
fn header_uses_with_conflicting_fixities_are_refused_in_either_order() {
    for (first, second) in [
        ("lib.Left", "lib.Right"),
        ("lib.Right", "lib.Left"),
        ("lib.Left", "lib.Base"),
        ("lib.Base", "lib.Left"),
    ] {
        let text = format!("from {first} use ◌⋆◌\nfrom {second} use ◌⋆◌\n");
        assert_refused_with(
            &check("M", &text),
            "one name has only one fixity",
            &format!("◌⋆◌ {first} then {second}"),
        );
    }

    for (first, second) in [("lib.Left", "lib.Right"), ("lib.Right", "lib.Left")] {
        let text = format!("from lib.Base use D, d\nfrom {first} use ◌∘◌\nfrom {second} use ◌∘◌\n");
        assert_refused_with(
            &check("M", &text),
            "one name has only one fixity",
            &format!("constructor ◌∘◌ {first} then {second}"),
        );
    }
}

#[test]
fn globs_with_conflicting_fixities_are_refused_in_either_order() {
    for (first, second) in [("lib.Left", "lib.Right"), ("lib.Right", "lib.Left")] {
        let text = format!("{LIB}from {first} use *\nfrom {second} use *\n");
        assert_refused_with(
            &check("lib", &text),
            "two fixities",
            &format!("glob {first} then {second}"),
        );
    }
}

#[test]
fn late_uses_in_named_block_with_conflicting_fixities_are_refused() {
    for (first, second) in [("lib.Left", "lib.Right"), ("lib.Right", "lib.Left")] {
        let text = format!("mod M where\n  from {first} use ◌⋆◌\n  from {second} use ◌⋆◌\n");
        assert_refused_with(
            &check("Entry", &text),
            "one name has only one fixity",
            &format!("late use {first} then {second}"),
        );
    }
}

#[test]
fn same_fixity_closedfix_and_local_block_fixity_remain_accepted() {
    let same_use = "from lib.Left use ◌⋆◌\nfrom lib.Left2 use ◌⋆◌\n";
    assert_accepted(&check("M", same_use), "same fixity header uses");

    let same_glob = format!("{LIB}from lib.Left use *\nfrom lib.Left2 use *\n");
    assert_accepted(&check("lib", &same_glob), "same fixity globs");

    let closedfix = "from lib.Left use ⟨◌⟩\nfrom lib.Right use ⟨◌⟩\n";
    assert_accepted(&check("M", closedfix), "closedfix ⟨◌⟩");

    let local_block = "\
mod M where
  infixl 4 ◌⋆◌
  from lib.Left use ◌⋆◌
  from lib.Right use ◌⋆◌
";
    assert_accepted(&check("Entry", local_block), "local block fixity override");
}
