// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Regression tests for openrattleorg/rattle#92 (anthropics/rattle#162):
//! `grind` constructs witnesses of record types at goals asking for one.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

const HEAD: &str = r#"from Prim.Native.Nat use ℕ, ◌≤◌
from std.Path use ◌≡◌
from std.Bool use Bool, true, false, not, ◌&&◌

record R1 : Type 0 where
  flag : Bool

record Request : Type 0 where
  force : Bool
  dry : Bool

data Mode : Type 0 where
  fast : Mode
  safe : Mode

record Config : Type 0 where
  mode : Mode
  retry : Bool

record Span : Type 0 where
  lo : ℕ
  hi : ℕ
  ordered : lo ≤ hi

record Dep : Type 0 where
  b : Bool
  ok : b ≡ true

abbrev fires : Request → Bool
fires r = r.force && not r.dry

abbrev accepts : Config → Bool
accepts c = elim c.mode [ fast ↦ c.retry | safe ↦ false ]
"#;

fn check(tag: &str, body: &str) -> std::process::Output {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let dir = tmp.join(format!("grind-rec-wit-{tag}-{}", common::unique()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // (slashes: a backslash is no letter of a JSON string)
    let at = |p: &str| root.join(p).display().to_string().replace('\\', "/");
    let project = format!(
        r#"{{ "name": "scratch", "src": ".", "native-extensions": ["nat"],
  "mounts": {{ "native": "{}", "std": "{}" }} }}"#,
        at("lib/native"),
        at("lib"),
    );
    std::fs::write(dir.join("antt-project.json"), project).unwrap();
    std::fs::write(dir.join("Lib.antt"), format!("{HEAD}\n{body}")).unwrap();
    let out = Command::new(common::antt_program())
        .env(
            "ANTT_CACHE_DIR",
            tmp.join(format!("grind-rec-wit-cache-{}", std::process::id())),
        )
        .args(["check", "--no-cache"])
        .arg(dir.join("Lib.antt"))
        .output()
        .expect("antt runs");
    let _ = std::fs::remove_dir_all(&dir);
    out
}

fn admits(tag: &str, body: &str) {
    let out = check(tag, body);
    assert!(
        out.status.success(),
        "{tag} should succeed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
}

fn refuses(tag: &str, body: &str) {
    let out = check(tag, body);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success(),
        "{tag} should be refused:\nstdout:\n{}\nstderr:\n{stderr}",
        String::from_utf8_lossy(&out.stdout),
    );
    assert!(
        !stderr.contains("0 rejected"),
        "{tag} failed to parse rather than rejecting the goal:\nstdout:\n{}\nstderr:\n{stderr}",
        String::from_utf8_lossy(&out.stdout),
    );
}

#[test]
fn single_bool_field() {
    admits(
        "single-bool-grind",
        "g : (r : R1) × (r.flag ≡ true)\ng = grind\n",
    );
    admits(
        "single-bool-grind-qf",
        "g : (r : R1) × (r.flag ≡ true)\ng = grind_qf\n",
    );
}

#[test]
fn multiple_bool_fields() {
    admits(
        "multi-bool-fields",
        "g : (r : Request) × (r.force ≡ true × r.dry ≡ false)\ng = grind\n",
    );
    admits(
        "multi-bool-expr",
        "g : (r : Request) × (r.force && not r.dry ≡ true)\ng = grind\n",
    );
    admits(
        "multi-bool-fn",
        "g : (r : Request) × (fires r ≡ true)\nunfolding fires\ng = grind\n",
    );
}

#[test]
fn enum_and_bool_fields() {
    admits(
        "enum-and-bool",
        "g : (c : Config) × (accepts c ≡ true)\nunfolding accepts\ng = grind\n",
    );
}

#[test]
fn dependent_record_fields() {
    admits(
        "dependent-span",
        "g : (s : Span) × (s.lo ≡ 2 × s.hi ≡ 5)\ng = grind\n",
    );
    admits(
        "dependent-proof",
        "g : (d : Dep) × (d.b ≡ true)\ng = grind\n",
    );
}

#[test]
fn unsatisfiable_record_goals_stay_refused() {
    refuses(
        "unsat-contradictory-field",
        "g : (r : Request) × (r.force ≡ true × r.force ≡ false)\ng = grind\n",
    );
    refuses(
        "unsat-bool-tautology-neg",
        "g : (r : Request) × (r.force && not r.force ≡ true)\ng = grind\n",
    );
    refuses(
        "unsat-ordered-span",
        "g : (s : Span) × (s.lo ≡ 5 × s.hi ≡ 2)\ng = grind\n",
    );
}

#[test]
fn nested_record_fields() {
    admits(
        "nested-simple",
        "record Outer : Type 0 where\n  inner : R1\n  tag : Bool\n\ng : (o : Outer) × (o.inner.flag ≡ true × o.tag ≡ true)\ng = grind\n",
    );
    admits(
        "nested-three-levels",
        "record Outer : Type 0 where\n  inner : R1\n  tag : Bool\n\nrecord Wrap : Type 0 where\n  outer : Outer\n\ng : (w : Wrap) × (w.outer.inner.flag ≡ true)\ng = grind\n",
    );
    admits(
        "nested-dependent-span",
        "record Holder : Type 0 where\n  span : Span\n  ok : Bool\n\ng : (h : Holder) × (h.span.lo ≡ 2 × h.span.hi ≡ 5 × h.ok ≡ true)\ng = grind\n",
    );
    refuses(
        "nested-unsat-span",
        "record Holder : Type 0 where\n  span : Span\n\ng : (h : Holder) × (h.span.lo ≡ 5 × h.span.hi ≡ 2)\ng = grind\n",
    );
    refuses(
        "nested-unsat-bool",
        "record Outer : Type 0 where\n  inner : R1\n\ng : (o : Outer) × (o.inner.flag ≡ true × o.inner.flag ≡ false)\ng = grind\n",
    );
}
