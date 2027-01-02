// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What `omega` says when it proves nothing (spec §4.13, "`omega L`"), through the built binary, over the real
//! libraries. What it proves stands in `lib/native/src/OmegaExamples.antt`, which is checked with its library.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

const HEAD: &str = "\
from Prim.Native.Nat use ℕ, zero, suc, ◌+◌, ◌*◌, ◌-◌, ◌/◌, ◌^◌, ◌≤◌, ◌<◌
from std.Path use ◌≡◌
from std.Logic use ◌≢◌
from Prim.Native.Nat.Arith use arith

";

/// `antt check` of a file with `HEAD` and `text`, in a project of its own beside the libraries: what it printed.
fn check(tag: &str, text: &str) -> String {
    check_beside(tag, None, text)
}

/// [`check`], with a module `Other` of the text `other` beside the file.
fn check_beside(tag: &str, other: Option<&str>, text: &str) -> String {
    let out = run("check", tag, other, text);
    // (a long message is broken into lines: the words are what is held)
    let printed =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    printed.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `antt {command}` of a file with `HEAD` and `text`, in a project of its own beside the libraries, with `other` as [`check_beside`] has it.
fn run(command: &str, tag: &str, other: Option<&str>, text: &str) -> std::process::Output {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    // (two tests may use one tag at the same time)
    let test = std::thread::current().id();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("omega-{tag}-{test:?}-{}", std::process::id()));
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
    let file = match other {
        None => "Lib.antt",
        Some(other) => {
            std::fs::write(dir.join("Lib.antt"), "pub mod Other\npub mod Main\n").unwrap();
            std::fs::write(dir.join("Other.antt"), other).unwrap();
            "Main.antt"
        }
    };
    std::fs::write(dir.join(file), format!("{HEAD}{text}")).unwrap();
    // (one cache for the whole test program: the libraries are elaborated once)
    let cache = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("omega-cache-{}", std::process::id()));
    let out = Command::new(common::antt_program())
        .env("ANTT_CACHE_DIR", cache)
        .arg(command)
        .arg(dir.join(file))
        .output()
        .expect("antt runs");
    let _ = std::fs::remove_dir_all(&dir);
    out
}

/// The first error's `"matter"` in what `antt report` writes of a file with `HEAD` and `text`, with each term put in by its text.
fn matter(tag: &str, text: &str) -> serde_json::Value {
    use serde_json::Value;
    fn first_error(v: &Value) -> Option<&Value> {
        match v {
            Value::Object(o) if o.contains_key("matter") => Some(v),
            Value::Object(o) => o.values().find_map(first_error),
            Value::Array(a) => a.iter().find_map(first_error),
            _ => None,
        }
    }
    fn by_their_texts(v: &mut Value, terms: &Value) {
        if let Some(k) = v.get("term").and_then(Value::as_u64) {
            *v = terms[k as usize]["text"].clone();
        } else if let Some(o) = v.as_object_mut() {
            o.values_mut().for_each(|v| by_their_texts(v, terms));
        } else if let Some(a) = v.as_array_mut() {
            a.iter_mut().for_each(|v| by_their_texts(v, terms));
        }
    }
    let out = run("report", tag, None, text);
    let doc: Value = serde_json::from_slice(&out.stdout).expect("stdout is JSON");
    let error = first_error(&doc).unwrap_or_else(|| panic!("no error with a matter: {doc}"));
    let mut matter = error["matter"].clone();
    by_their_texts(&mut matter, &error["terms"]);
    matter
}

/// The first error's whole `"message"` in what `antt report` writes of a file with `HEAD` and `text`. (The report cuts a long message, and says that it has: none of these is cut.)
fn said(tag: &str, text: &str) -> String {
    use serde_json::Value;
    fn first_error(v: &Value) -> Option<&Value> {
        match v {
            Value::Object(o) if o.contains_key("matter") => Some(v),
            Value::Object(o) => o.values().find_map(first_error),
            Value::Array(a) => a.iter().find_map(first_error),
            _ => None,
        }
    }
    let out = run("report", tag, None, text);
    let doc: Value = serde_json::from_slice(&out.stdout).expect("stdout is JSON");
    let error = first_error(&doc).unwrap_or_else(|| panic!("no error with a matter: {doc}"));
    assert!(error.get("abridged").is_none(), "{tag}: the message is cut");
    error["message"].as_str().expect("a message").to_string()
}

/// What `omega` says, whole. The tests below hold parts of these sentences, and [`refusals_as_data`] the data; since the expressions that made the messages before are deleted, nothing else holds a sentence
/// whole. (Clauses that these texts do not draw are held by hand-made values: `antt-elab/src/matter/tests.rs`.)
#[test]
fn what_each_refusal_says() {
    let mut wrong = Vec::new();
    for (tag, text, wanted) in [
        (
            "w-model",
            "t : (a b : ℕ) → a ≤ b → b ≤ a\nt a b h = omega arith\n",
            "`omega`: the goal does not follow from what it read. All of that holds, and the goal fails, at `b` = 1, `a` = 0. It read 1 hypothesis about numbers. A fact that it needs may stand in no hypothesis: hand it over in the list, `omega h`; `grind` with the same list may prove it: it also splits on the premise of a hypothesis, opens more records and compares products by their factors",
        ),
        (
            "w-mark",
            "t : (a b : ℕ) (h : a ≤ b) → a ≤ b\nt a b h = omega (arith, ← h)\n",
            "`omega` takes a fact either way round, so its list has no use for the mark in `← h`: take it off",
        ),
    ] {
        let found = said(tag, text);
        if found != wanted {
            wrong.push(format!("SAID {tag} {found:?},"));
        }
    }
    assert!(
        wrong.is_empty(),
        "these say something else:\n{}",
        wrong.join("\n")
    );
}

/// A blank that an entry leaves open is looked for by `omega` and `grind`, and not by `grind_qf`.
#[test]
fn a_blank_in_an_entry_is_looked_for() {
    let law = "shut : ℕ → ℕ\nshut n = n\n\nlaw : (a b : ℕ) → shut a ≤ a + b\nunfolding shut\nlaw a b = omega arith\n\n";
    for (tactic, proves) in [("omega", true), ("grind", true), ("grind_qf", false)] {
        let by =
            format!("{law}u : (a : ℕ) → shut (a + 1) ≤ a + 3\nu a = {tactic} (arith, law _ 2)\n");
        let out = run("check", &format!("blank-{tactic}"), None, &by);
        assert_eq!(out.status.success(), proves, "{tactic}: {out:?}");
    }
}

/// A refusal names an entry whose blank at a record is decided in part, and says nothing of one whose blank is left open whole.
#[test]
fn a_refusal_names_an_entry_that_leaves_fields_open() {
    let law = "record Box : Type 0 where\n  low : ℕ\n  more : ℕ\n\nroom : Box → ℕ\nroom b = b.low + b.more\n\n\
        enough : (b : Box) → 1 ≤ b.low → 1 ≤ room b\nunfolding room\nenough b h = omega arith\n\n";
    for (tactic, entry, named) in [
        ("omega", "enough _ h", true),
        ("search", "enough _ h", true),
        ("omega", "enough _", false),
    ] {
        let by = format!(
            "{law}u : (b : Box) → 1 ≤ b.low → 2 ≤ room b\nu b h = {tactic} (arith, {entry})\n"
        );
        let out = check("fields-open", &by);
        let said = "write out the record or tuple left blank in `enough _ h`";
        assert!(out.contains("1 rejected"), "{out}");
        assert_eq!(out.contains(said), named, "{out}");
    }
}

/// A lemma's levels are found where its arguments are, of a bare name and of an entry that leaves them open.
#[test]
fn an_entrys_levels_are_found_for_each_instance() {
    let laws = "\
from std.Path use refl
from std.Bool use Bool, true

w {ℓ} : {A : Type ℓ} → A → ℕ
w x = 0

w_le {ℓ} : {A : Type ℓ} (x : A) → w x ≤ 3
unfolding w
w_le x = omega arith

w_le' {ℓ} : {A : Type ℓ} (n : ℕ) (x : A) → w x ≤ n
unfolding w
w_le' n x = omega arith

small {ℓ} : {A : Type ℓ} → A → Bool
small x = true

forth {ℓ} : {A : Type ℓ} (x : A) → small x ≡ true → w x ≤ 1
unfolding w
forth x h = omega arith

back {ℓ} : {A : Type ℓ} (x : A) → w x ≤ 1 → small x ≡ true
unfolding small
back x h = refl

record One {ℓ} : Type ℓ where

size {ℓ} : Type ℓ → ℕ
size A = 0

one {ℓ} : size (One {ℓ}) ≤ 1
unfolding size
one = omega arith

both {ℓ} : (size (One {ℓ}) ≤ 1) × (size (One {ℓ} → One {ℓ}) ≤ 2)
unfolding size
both = omega arith

sum {ℓ} : size (One {ℓ}) + size (One {ℓ} → One {ℓ}) ≤ 3
unfolding size
sum = omega arith

unseen {ℓ} : (n : ℕ) → size ℕ ≤ n
unfolding size
unseen n = omega arith

record Sized {ℓ} (A : Type ℓ) : Type ℓ where
  sz : A → ℕ
  bound : (x : A) → sz x ≤ 3

sz_le {ℓ} : {A : Type ℓ} ⦃s : Sized A⦄ (x : A) → s.sz x ≤ 3
sz_le ⦃s⦄ x = s.bound x

ruleset mine = (arith, w_le, forth, one)

";
    let proved = "\
bare : (n : ℕ) → w n ≤ 4
bare n = omega (arith, w_le)

two_levels : (n : ℕ) (A : Type 0) → w n + w A ≤ 6
two_levels n A = omega (arith, w_le)

a_parameter {κ} : {B : Type (κ + 1)} (b : B) → w b ≤ 4
a_parameter b = omega (arith, w_le)

applied : (n : ℕ) (A : Type 0) → w n + w A ≤ 6
applied n A = omega (arith, w_le' 3)

by_grind : (n : ℕ) (A : Type 0) → w n + w A ≤ 6
by_grind n A = grind (arith, w_le' 3)

by_search : (n : ℕ) (A : Type 0) → w n + w A ≤ 6
by_search n A = search (arith, w_le' 3)

forward : (A : Type 0) → small A ≡ true → w A ≤ 2
forward A h = omega (arith, forth)

backward {κ} : {B : Type κ} (b : B) → w b ≤ 0 → small b ≡ true
backward b h = omega (arith, back)

a_constant : size (One {0}) + size (One {2}) ≤ 2
a_constant = omega (arith, one)

a_pair {κ} : size (One {κ}) + size (One {κ} → One {κ}) ≤ 3
a_pair = omega (arith, both)

a_later_atom : size (One {1} → One {1}) ≤ 3
a_later_atom = omega (arith, sum)

in_brackets {κ} : {B : Type κ} ⦃s : Sized B⦄ (b : B) → s.sz b ≤ 4
in_brackets b = omega (arith, sz_le)

by_a_set : (n : ℕ) → small n ≡ true → w n + size (One {3}) ≤ 2
by_a_set n h = omega mine

tried : (n : ℕ) → w n ≤ 4
tried n = first_of (omega (arith, one), omega (arith, w_le))

idle : (n : ℕ) → n ≤ n + 1
idle n = omega (arith, unseen)

written : size ℕ ≤ 4
written = omega (arith, unseen {0} 4)

mod _ {κ} (B : Type κ) (b : B) where
  v {ℓ} : {A : Type ℓ} → A → ℕ
  v x = w b

  v_le {ℓ} : {A : Type ℓ} (x : A) → v x ≤ w b
  unfolding v
  v_le x = omega arith

  in_a_block : (n : ℕ) → v n + v b ≤ 6
  in_a_block n = omega (arith, v_le, w_le)
";
    let out = run("check", "levels", None, &format!("{laws}{proved}"));
    assert!(out.status.success(), "{out:?}");
    for (tag, text, words) in [
        (
            "levels-false",
            "t : size (One {1}) ≤ 0\nt = omega (arith, one)\n",
            "fails, at `size (One {1})` = 1",
        ),
        (
            "levels-idle",
            "t : size ℕ ≤ 4\nt = omega (arith, one)\n",
            "`one` was not used: nothing that fits it shows its levels",
        ),
        (
            "levels-at-0",
            "t : (n : ℕ) → w (One {1}) ≤ n\nt n = grind_qf (arith, w_le' n)\n",
            "`w_le' n` leaves a level open, and was taken at 0",
        ),
        (
            "levels-unseen",
            "t : size ℕ ≤ 4\nt = omega (arith, unseen)\n",
            "write the levels",
        ),
        (
            "levels-unseen-applied",
            "t : size ℕ ≤ 4\nt = omega (arith, unseen 3)\n",
            "the level argument {ℓ} of `unseen`",
        ),
    ] {
        let said = check(tag, &format!("{laws}{text}"));
        assert!(said.contains(words), "{tag}: {said}");
        assert!(!said.contains("lemma-ℓ"), "{tag}: {said}");
    }
}

/// What `omega` finds, as data: the whole matter of each row's refusal as `antt report` writes it. Each of the eleven codes has a row.
#[test]
fn refusals_as_data() {
    use serde_json::{Value, json};
    /// A `read` value: `told`, with every other field empty.
    fn reading(told: Value) -> Value {
        let mut all = json!({
            "part": null, "turned": null, "hypotheses_read": 0, "from_fields": null, "splits": 0, "apart": 0, "untried": 0, "unread": 0, "beyond": 0,
            "fields": null, "multiplying_stopped_at": null, "a_product_was_left_past": null, "splitting_stopped_at": null, "at_atoms": null,
        });
        for (key, value) in told.as_object().expect("an object") {
            all[key] = value.clone();
        }
        all
    }
    let of = |code: &str, class: &str, found: Value| json!({ "code": code, "class": class, "tactic": { "spelled": "omega" }, "found": found });
    let at = |atom: &str, value: &str| json!({ "atom": atom, "value": value });
    let field = |name: &str| json!({ "form": "field", "name": { "spelled": name } });
    for (tag, text, wanted) in [
        // the counterexample: a signed number is written as text, since it may have up to 39 digits
        (
            "d-model",
            "t : (a b : ℕ) → a ≤ b → b ≤ a\nt a b h = omega arith\n",
            of(
                "omega-goal-does-not-follow",
                "nothing-found",
                json!({
                    "fails_at": [at("b", "1"), at("a", "0")], "atoms": 2, "at_zero": 1, "closed": null, "untied": null, "read": reading(json!({ "hypotheses_read": 1 })),
                }),
            ),
        ),
        (
            "d-counts",
            "from Prim.Native.Nat use ◌%◌\n\nt : (a b c : ℕ) → a ≢ b → c ≤ 3 → 8 ≤ a + a / 8\nt a b c n h = omega arith\n",
            of(
                "omega-goal-does-not-follow",
                "nothing-found",
                json!({
                    "fails_at": [at("a", "0"), at("a / 8", "0"), at("a % 8", "0"), at("b", "1")], "atoms": 4, "at_zero": 3, "closed": null, "untied": null,
                    "read": reading(json!({ "hypotheses_read": 2, "splits": 1, "apart": 1 })),
                }),
            ),
        ),
        // a part of the goal, with the way to it step by step
        (
            "d-part",
            "second : (a b : ℕ) → a ≤ b → (a ≤ b) × (b ≤ a) × (a ≤ a)\nsecond a b h = omega arith\n",
            of(
                "omega-goal-does-not-follow",
                "nothing-found",
                json!({
                    "fails_at": [at("b", "1"), at("a", "0")], "atoms": 2, "at_zero": 1, "closed": null, "untied": null,
                    "read": reading(json!({
                        "hypotheses_read": 1,
                        "part": { "way": [field("1")], "shown": "b ≤ a", "statement": 2, "statements": 3, "under_a_binder": false },
                    })),
                }),
            ),
        ),
        (
            "d-binder",
            "under-a-binder : (f : ℕ → ℕ) (n : ℕ) → f n ≤ n\nunder-a-binder f = omega arith\n",
            of(
                "omega-goal-does-not-follow",
                "nothing-found",
                json!({
                    "fails_at": [at("f n", "1"), at("n", "0")], "atoms": 2, "at_zero": 1, "closed": null, "untied": null,
                    "read": reading(json!({
                        "unread": 1,
                        "part": {
                            "way": [{ "form": "under", "binder": { "spelled": "n" } }], "shown": "f n ≤ n", "statement": 1, "statements": 1,
                            "under_a_binder": true,
                        },
                    })),
                }),
            ),
        ),
        // what a listed rule turned a part into. (The sentence then shows that, and not the part, which the report lists all the same, after the terms that the words show.)
        (
            "d-turned",
            "turned : (P : ℕ → ℕ → Type 0) (out : (m n : ℕ) → m < n → P m n) (a b : ℕ) → (a ≤ a) × P a b\nturned P out a b = omega (arith, out)\n",
            of(
                "omega-goal-does-not-follow",
                "nothing-found",
                json!({
                    "fails_at": [at("a", "0"), at("b", "0")], "atoms": 2, "at_zero": 2, "closed": null, "untied": null,
                    "read": reading(json!({
                        "unread": 2, "turned": "a < b",
                        "part": { "way": [field("1")], "shown": "P a b", "statement": 2, "statements": 2, "under_a_binder": false },
                    })),
                }),
            ),
        ),
        // the list
        (
            "d-entry",
            "t : (a : ℕ) (u : Unit {0}) → a ≤ 0\nt a u = omega (arith, u)\n",
            of(
                "omega-entry-is-not-read",
                "entry-unusable",
                json!({
                    "entry": "u", "its_type": "Unit {0}", "fields": { "bound": null, "above_type_0": null, "sealed": [], "and_more_sealed": false },
                }),
            ),
        ),
        (
            "d-mark",
            "t : (a b : ℕ) (h : a ≤ b) → a ≤ b\nt a b h = omega (arith, ← h)\n",
            of(
                "omega-mark-on-an-entry",
                "entry-unusable",
                json!({ "entry": "← h" }),
            ),
        ),
    ] {
        assert_eq!(matter(tag, text), wanted, "{tag}");
    }
    // a goal, or a part of one, that it does not read
    for (tag, text, found) in [
        (
            "d-unread",
            "t : ℕ\nt = omega arith\n",
            r#"{"computes_to":null,"is":{"form":"of-a-kind","kind":{"form":"data-type","name":{"module":"Prim.Native.Nat","spelled":"ℕ","whole":"Prim.Native.Nat.ℕ"}}},"shown":"ℕ","stand_ins":[],"way":[],"whole_is":null}"#,
        ),
        (
            "d-unread-part",
            "t : (P : ℕ → Type 0) (n : ℕ) → (n ≤ n) × P n\nt P n = omega arith\n",
            r#"{"computes_to":null,"is":{"form":"stuck-on-a-variable","splitting_helps":false,"variable":{"spelled":"P"}},"shown":"P n","stand_ins":[],"way":[{"form":"field","name":{"spelled":"1"}}],"whole_is":{"form":"product","of":2}}"#,
        ),
        (
            "d-unread-sealed",
            "Shut : Type 0\nShut = ℕ\n\nt : Shut\nt = omega arith\n",
            r#"{"computes_to":null,"is":{"definition":{"module":"scratch","spelled":"Shut","whole":"scratch.Shut"},"form":"stuck-on-what-does-not-unfold","in_a_signature":false},"shown":"Shut","stand_ins":[],"way":[],"whole_is":null}"#,
        ),
        (
            "d-unread-stand-in",
            "t : (G : (a : ℕ) → a ≤ a → Type 0) (a : ℕ) → (x : a ≤ a) × G a x\nt G a = omega arith\n",
            r#"{"computes_to":null,"is":{"form":"stuck-on-a-variable","splitting_helps":false,"variable":{"spelled":"G"}},"shown":"G a proof0","stand_ins":[{"variable":{"spelled":"proof0"},"way":[{"form":"field","name":{"spelled":"0"}}]}],"way":[{"form":"field","name":{"spelled":"1"}}],"whole_is":{"form":"product","of":2}}"#,
        ),
    ] {
        let found = serde_json::from_str(found).expect("it is JSON");
        let wanted = of("omega-goal-is-not-read", "call-ill-formed", found);
        assert_eq!(matter(tag, text), wanted, "{tag}");
    }
    // the elaborator's own refusal, held with its matter
    let open = matter(
        "d-open",
        "from std.Path use subst\n\nabbrev dbl : ℕ → ℕ\ndbl zero = zero\ndbl (suc n) = suc (suc (dbl n))\n\nt : (Q : ℕ → Type 0) (n : ℕ) → Q (dbl (n + 1)) → Q (dbl (suc n))\nt Q n q = subst (λ (k : ℕ). Q (dbl k)) (omega arith) q\n",
    );
    let held = &open["found"]["refusal"];
    assert_eq!(
        [&open["code"], &held["kind"], &held["matter"]["code"]],
        [
            "omega-goal-is-not-determined",
            "CannotInfer",
            "term-for-the-kernel-mentions-something-open"
        ]
    );
    // a definition that does not unfold where the call stands, by its whole name and its module, which no word prints
    let sealed = matter(
        "d-seal",
        "Sealed : ℕ → Type 0\nSealed n = (n ≤ 3) × (1 ≤ n)\n\nt : (n : ℕ) → Sealed n → n ≤ 3\nt n h = omega arith\n",
    );
    assert_eq!(sealed["found"]["read"]["from_fields"], 0, "{sealed}");
    assert_eq!(
        sealed["found"]["read"]["fields"],
        json!({
            "bound": null,
            "above_type_0": null,
            "sealed": [{ "spelled": "Sealed", "whole": "scratch.Sealed", "module": "scratch" }],
            "and_more_sealed": false,
        }),
    );
    // The walk's limit on records, with its two figures and the first record that it did not enter. Of 130 pairs side by side the last hypothesis is walked first: so `h1` is the first of the two
    // that are not entered.
    let pairs: String = (0..130)
        .map(|k| format!("(h{k} : (w {k} ≡ w {}) × (w {k} ≤ 9)) ", k + 1))
        .collect();
    let hs: String = (0..130).map(|k| format!(" h{k}")).collect();
    let cut = matter(
        "d-cut",
        &format!("axiom w : ℕ → ℕ\naxiom u : ℕ\n\nt : {pairs}→ w 0 ≡ u\nt{hs} = cc\n"),
    );
    assert_eq!(
        cut["found"]["what"]["fields"]["bound"],
        json!({ "form": "records", "most": 128, "deep": 64, "first_not_entered": "h1" }),
        "{cut}"
    );
    // the solver's steps
    let hard = hard_for_the_solver();
    let stopped = matter(
        "d-solving",
        &format!("t : (x : ℕ → ℕ) → {hard} → ⊥\nt x h = omega arith\n"),
    );
    assert_eq!(
        (
            &stopped["code"],
            &stopped["class"],
            &stopped["found"]["most"]
        ),
        (
            &json!("omega-solving-stopped"),
            &json!("bound-met"),
            &json!(200_000)
        ),
        "{stopped}"
    );
    // What a rule made of the goal is held as the sentence prints it: so the report finds it among the message's terms. (The rule's match
    // forces `dbl (suc a)`.)
    let turned = matter(
        "d-turned-plain",
        &format!(
            "abbrev dbl : ℕ → ℕ\ndbl zero = zero\ndbl (suc n) = suc (suc (dbl n))\n\nt : (P : ℕ → ℕ → Type 0) (out : (m n : ℕ) → m < n → P (suc m) n) (a : ℕ) (x : ℕ → ℕ) → (a + x 0 ≤ 1) × {hard} → P (dbl (suc a)) (x 0)\nt P out a x h = omega (arith, out)\n"
        ),
    );
    assert_eq!(
        (&turned["code"], &turned["found"]["read"]["turned"]),
        (&json!("omega-solving-stopped"), &json!("suc (dbl a) < x 0")),
        "{turned}"
    );
}

/// A tuple of facts about `x : ℕ → ℕ` that the solver does not decide within its steps: 45 numbers, each 0 or 1, and seven weighted sums that are each to be half their weights.
fn hard_for_the_solver() -> String {
    let mut seed = 7u64;
    let mut facts: Vec<String> = (0..45).map(|x| format!("(x {x} ≤ 1)")).collect();
    for _ in 0..7 {
        let mut weight = || {
            seed = (seed.wrapping_mul(6364136223846793005)).wrapping_add(1442695040888963407);
            (seed >> 33) % 100
        };
        let weights: Vec<u64> = (0..45).map(|_| weight()).collect();
        let sum: Vec<String> = (weights.iter().enumerate())
            .map(|(x, w)| format!("{w} * x {x}"))
            .collect();
        let half = weights.iter().sum::<u64>() / 2;
        facts.push(format!("({} ≡ {half})", sum.join(" + ")));
    }
    facts.join(" × ")
}

#[test]
fn each_refusal_says_why() {
    for (tag, text, said) in [
        (
            "model",
            "t : (a b : ℕ) → a ≤ b → b ≤ a\nt a b h = omega arith\n",
            &[
                "the goal does not follow from what it read",
                "`b` = 1, `a` = 0",
                "It read 1 hypothesis about numbers.",
            ][..],
        ),
        (
            "atoms",
            "t : (f : ℕ → ℕ) (a b : ℕ) → f (a + b) ≡ f (b + a)\nt f a b = omega arith\n",
            &[
                "`f (a + b)` = 1, `f (b + a)` = 0",
                "It read 0 hypotheses about numbers.",
            ],
        ),
        (
            "goal",
            "t : (a : ℕ) → ℕ\nt a = omega arith\n",
            &[
                "`omega` proves `a ≤ b`, `a < b`, `a ≡ b` and `a ≢ b` between native numbers",
                "`omega` does not read the goal: it is the data type `ℕ`. The goal is `ℕ`.",
            ],
        ),
        (
            "entry",
            "t : (a : ℕ) (u : Unit {0}) → a ≤ 0\nt a u = omega (arith, u)\n",
            &["`omega` does not read the entry `u`"],
        ),
        (
            "whole-numbers",
            "t : (x y z : ℕ) → 7 * x + 5 * y ≡ 4 * z + 8 → ⊥\nt x y z h = omega arith\n",
            &["the goal fails, at `x` = 1, `y` = 1, `z` = 1."],
        ),
        (
            "mark",
            "t : (a b : ℕ) (h : a ≤ b) → a ≤ b\nt a b h = omega (arith, ← h)\n",
            &["has no use for the mark in `← h`"],
        ),
        (
            "counts",
            "t : (a b c : ℕ) → a ≢ b → c ≤ 3 → 8 ≤ a + a / 8\nt a b c n h = omega arith\n",
            &[
                "It read 2 hypotheses about numbers",
                ", and split 1 time(s), of which this is one case.",
            ],
        ),
    ] {
        let out = check(tag, text);
        assert!(out.contains("TacticRefused"), "{tag}:\n{out}");
        for s in said {
            assert!(out.contains(s), "{tag}: no {s:?} in:\n{out}");
        }
    }
}

/// A hypothesis that the text cannot name where the call stands is not read, and one that it can is read without being listed.
#[test]
fn the_hypotheses_in_reach_are_read() {
    let out = check(
        "reach",
        "t : (a b : ℕ) → a < b → a ≤ b\nt a b h = omega arith\n\nu : (a b : ℕ) → a < b → a ≤ b\nu a b _ = omega arith\n",
    );
    assert!(
        out.contains("1 declaration(s) admitted, 1 rejected"),
        "{out}"
    );
    assert!(out.contains("(in `u`)") || out.contains("in `u`"), "{out}");
}

/// A lemma is taken at the eliminator that a fired clause leaves, and at an atom that shows its argument under a binder; not at another function's eliminator.
#[test]
fn a_lemma_is_read_late_at_an_atom() {
    let out = check(
        "late",
        "abbrev sub : ℕ → ℕ → ℕ\nsub zero n = zero\nsub (suc m) zero = suc m\nsub (suc m) (suc n) = sub m n\n\n\
         abbrev bus : ℕ → ℕ → ℕ\nbus zero n = n\nbus (suc m) zero = m\nbus (suc m) (suc n) = bus m n\n\n\
         mod _ (l : (n : ℕ) → sub n zero ≡ n) (M : (ℕ → ℕ) → ℕ) (L : (c : ℕ) → M (λ x. x + c) ≤ c) (a : ℕ) where\n\
         \x20 fired : sub (suc a) 1 < a + 1\n  fired = omega (arith, l)\n\n\
         \x20 under : M (λ x. x + a) < a + 1\n  under = omega (arith, L)\n\n\
         \x20 another : bus (suc a) 1 < a + 1\n  another = omega (arith, l)\n",
    );
    assert!(
        out.contains("4 declaration(s) admitted, 1 rejected") && out.contains("`another`"),
        "{out}"
    );
}

/// A lemma that a spent clock left out at an atom is read again once a later attempt counts anew. `B`'s instance computes for longer than reading under binders is paid for, so the first
/// attempt does not read `L` under its binder, and `first` is refused; in `after` the wider reading that `2 ^ a` asks for reads it.
#[test]
fn a_lemma_that_a_clock_left_out_is_read_again() {
    let out = check(
        "clock",
        "abbrev loop : ℕ → ℕ → ℕ\nloop zero acc = acc\nloop (suc n) acc = loop n (suc acc)\n\n\
         mod _ (M : (ℕ → ℕ) → ℕ) (B : (c : ℕ) → M (λ x. x + c) ≤ c + loop c 0) (L : (c : ℕ) → M (λ x. x + c) ≤ c) where\n\
         \x20 alone : M (λ x. x + 5000000) < 5000001\n  alone = omega (arith, L)\n\n\
         \x20 first : M (λ x. x + 5000000) < 5000001\n  first = omega (arith, B, L)\n\n\
         \x20 after : (a : ℕ) → a ≤ 2 ^ a → M (λ x. x + 5000000) < 5000001\n  after a h = omega (arith, B, L)\n",
    );
    assert!(
        out.contains("3 declaration(s) admitted, 1 rejected") && out.contains("in `first`"),
        "{out}"
    );
}

/// A rule is applied at the call that a fired clause leaves; a hole is a term like another; of a statement only the type counts.
#[test]
fn a_rule_is_read_late_and_holes_are_terms() {
    let text = "axiom P : ℕ → Type 0\naxiom g : ℕ → ℕ\n\nabbrev w : ℕ → ℕ\nw zero = 7\nw (suc k) = w k\n
axiom q : (k : ℕ) → P (w k) → g k ≤ 1\n\nlate : (m : ℕ) → P (w (suc m)) → g m ≤ 2\nlate m h = omega q\n
holes : (a b : ℕ) → a ≤ b\nholes a b = let n : ℕ = ? + 1 in let h : a ≤ n = ? in let k : n ≤ b = ? in omega\n
solved : (a : ℕ) → 0 < a → 0 < a + 1\nsolved a = λ _. let v : 0 < a + 1 = _ in let z : 0 < a + 2 = omega only in omega\n";
    let out = check("late-rule", text);
    assert!(!out.contains("TacticRefused"), "{out}");
    let text =
        "over : ℕ\nover = let x : ℕ = ? in let a : suc x ≤ 3 = ? in let r : x ≤ 3 = omega in 0\n";
    let out = check("over-a-hole", text);
    assert!(!out.contains("`omega`:"), "{out}");
    let text = "axiom l : (a : ℕ) → 1 ≤ a → 0 < 1\n\nbare : 0 < 1\nbare = l ? omega\n";
    let out = check("at-a-hole", text);
    assert!(out.contains("the goal is not yet determined"), "{out}");
    // (an entry whose check waits for a hole is refused)
    let text =
        "abbrev G : ℕ → Type 0\nG zero = ℕ\nG (suc n) = ℕ\n\naxiom l : (n k : ℕ) → 0 ≤ n + k\n
t : (n k : ℕ) → 0 ≤ n + k\nt n k = let x : ℕ = ? in let c : G x = ? in omega (l n c)\n";
    let out = check("waits-for-a-hole", text);
    assert!(
        out.contains("this entry's type is not yet determined"),
        "{out}"
    );
}

/// A hypothesis about a tuple fits any term of its type by η, and at first not again the term that this brings; another one does.
#[test]
fn a_second_fit_by_eta_comes_last() {
    let text = "mod _ (μ : ℕ × ℕ × ℕ → ℕ) (next : ℕ → ℕ → ℕ → ℕ × ℕ × ℕ) (step : (p s a : ℕ) → μ (p, s, a) ≤ μ (next p s a)) (p s a c : ℕ) where\n\
         \x20 plain : μ (next p s a) < c → μ (p, s, a) < c\n  plain h = omega arith\n\n\
         \x20 by_eta : (r : ℕ × ℕ × ℕ) → μ (next r.0 r.1 r.2) < c → μ r < c\n  by_eta r h = omega arith\n\n\
         two : (μ ν : ℕ × ℕ → ℕ) (nx : ℕ → ℕ → ℕ × ℕ) (r : ℕ × ℕ) → ((a b : ℕ) → μ (a, b) ≤ ν (nx a b)) → ((a b : ℕ) → ν (a, b) ≤ 5) → μ r ≤ 5\ntwo μ ν nx r h g = omega arith\n\n\
         twice : (μ : ℕ × ℕ → ℕ) (nx : ℕ → ℕ → ℕ × ℕ) (r : ℕ × ℕ) → ((a b : ℕ) → μ (a, b) ≡ μ (nx a b) + 1) → 2 ≤ μ r\ntwice μ nx r h = omega arith\n";
    let out = check("eta-once", text);
    assert!(out.contains("4 declaration(s) admitted"), "{out}");
}

/// `search` makes no second attempt once `grind` has refused its goal, unless `grind` asks for one.
#[test]
fn search_does_not_try_again_after_grind() {
    let text = "abbrev sub : ℕ → ℕ → ℕ\nsub zero n = zero\nsub (suc m) zero = suc m\nsub (suc m) (suc n) = sub m n\n\n\
         mod _ (l : (n : ℕ) → sub n zero ≡ n) (w : ℕ → ℕ) (a : ℕ) where\n\
         \x20 fired : w (sub (suc a) 1) ≡ a\n  fired = search (arith, l)\n\n\
         \x20 plain : w (sub a 0) ≡ a\n  plain = search (arith, l)\n";
    let law = "record Mon : Type 0 where\n  op : ℕ → ℕ → ℕ\n  e : ℕ\n  law : (x : ℕ) → op x e ≡ x\n\naxiom f : ℕ → ℕ → ℕ\naxiom f-zero : (x : ℕ) → f x 0 ≡ x\n\n\
         instance abbrev m : Mon\nm = record { op = f; e = 0; law = f-zero }\n\nunit : ⦃n : Mon⦄ (x : ℕ) → n.op x n.e ≡ x\nunit ⦃n⦄ x = n.law x\n\n\
         t : (w : ℕ → ℕ) (a b : ℕ) → b ≡ f a 0 → w b ≡ w a\nt w a b h = search (arith, unit)\n";
    let out = check("asks", law);
    assert!(out.contains(" 0 rejected"), "{out}");
    let out = run("report", "once", None, text);
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a report");
    let all = report["declarations"].as_array().expect("declarations");
    let steps = |n: usize| all[all.len() - n]["steps"]["elaboration"].as_u64().unwrap();
    assert!(2 * steps(2) < 3 * steps(1), "{} {}", steps(2), steps(1));
}

/// A term of another type at a fact about numbers is told of `omega`, which proves these, and of no laws but those of `^`, `/` and `%`. Inside another type, `simp` with the named laws works, and so does `omega` with `rw`.
#[test]
fn a_mismatch_at_a_fact_about_numbers_names_omega() {
    let goals = |by: &str| {
        let rows = [
            "0 < j → j - 1 + 1 ≡ j",
            "j < 9 → j < 10",
            "j + 1 ≤ j → ⊥",
            "j ≡ 2 → j < j + 1",
            "j * suc k ≤ 9 → j * k + j ≤ 9",
        ];
        let row = |(n, ty)| format!("t{n} : (j k : ℕ) → {ty}\nt{n} j k h = {by}\n\n");
        rows.iter().enumerate().map(row).collect::<String>()
    };
    let out = check("named", &goals("h"));
    let told = "`omega` may prove what is wanted; `omega h` also reads a term `h`";
    assert_eq!(out.matches(told).count(), 5, "{out}");
    assert!(!out.contains("unary_clauses"), "{out}");
    let out = check("named-by", &goals("omega arith"));
    assert!(out.contains("5 declaration(s) admitted"), "{out}");
    let out = check(
        "power",
        "t : (j k : ℕ) → j ^ k * j ≤ 9 → j ^ suc k ≤ 9\nt j k h = h\n",
    );
    assert!(out.contains(told) && out.contains("unary_clauses"), "{out}");
    let boxed = "data Box : Type 0 where\n  box : ℕ → Box\n\nt : (j : ℕ) → box j ≡ box j → box (j + 0) ≡ box j\nt j h = h\n";
    let out = check("boxed", boxed);
    assert!(
        !out.contains(told) && out.contains("unary_clauses"),
        "{out}"
    );
    let indexed = |of: &str| {
        format!("data V {of} : Type 0 where\n\nt : (n : ℕ) → V n → V (0 + n)\nt n v = v\n")
            .replace(": ℕ : Type", ": ℕ → Type")
    };
    for (of, in_an_index) in [(": ℕ", true), ("(n : ℕ)", false)] {
        let out = check("indexed", &indexed(of));
        assert_eq!(out.contains("index it by"), in_an_index, "{out}");
    }
    let mapped = "t : (g : ℕ → Unit {0}) (j k : ℕ) → j + 1 ≡ k → g (j + 1) ≡ g k × Unit {0}\nt g j k h = h\n\nu : (P : ℕ → Type 0) (g : ℕ → P 0) (j k : ℕ) → j + 1 ≡ k → g (j + 1) ≡ g k\nu P g j k h = h\n";
    let out = check("mapped", mapped);
    assert!(!out.contains(told), "{out}");
    let out = check(
        "divisor",
        "t : (j k : ℕ) → j ≡ j → j / k * k ≡ j\nt j k h = h\n",
    );
    assert!(out.contains(told) && out.contains("literals"), "{out}");
    let inside = |by: &str| {
        format!(
            "from native.Numerals use unary_clauses\nfrom native.Nat use zero-add\n\nt : (P : ℕ → Type 0) (n : ℕ) → P n → P (0 + n)\nt P n h = {by}\n"
        )
    };
    let out = check("inside", &inside("h"));
    assert!(!out.contains(told) && out.contains("`zero-add`"), "{out}");
    for by in [
        "simp (unary_clauses, zero-add) h",
        "let e : 0 + n ≡ n = omega arith in rw e h",
    ] {
        let out = check("inside-by", &inside(by));
        assert!(out.contains("1 declaration(s) admitted"), "{by}: {out}");
    }
}

/// The laws of an operation are not advised where the two types only mention it, or where a line cures the refusal. They stay where it keeps the two apart, also beside a shut definition.
#[test]
fn an_operation_that_is_only_mentioned_is_not_advised_on() {
    for (text, dropped) in [
        (
            "t : (P : ℕ → ℕ → Type 0) (a b r : ℕ) → P a (r + 1) → P b (r + 1)\nt P a b r h = h\n",
            Some("nothing-stands-between"),
        ),
        (
            "size : ℕ\nsize = 64\n\nat : ℕ → ℕ\nat n = n * size\n\nt : (P : ℕ → Type 0) → P (2 * 64) → P (at 2)\nunfolding at\nt P h = h\n",
            Some("a-trial-passed"),
        ),
        (
            "t : (P : ℕ → Type 0) (f : (n : ℕ) → P (suc n) → ℕ) (n : ℕ) (p : P (n + 1)) → f n p ≡ 0\nt P f n p = ?\n",
            None,
        ),
        (
            "k : ℕ\nk = 3\n\nt : (P : ℕ → ℕ → Type 0) (f : (n : ℕ) → P k (suc n) → ℕ) (n : ℕ) (p : P k (n + 1)) → f n p ≡ 0\nt P f n p = ?\n",
            None,
        ),
        (
            "same : (A : Type 0) → A → A\nsame A a = a\n\nt : (P : ℕ → ℕ → Type 0) (a b r : ℕ) → P a (r + 1) → P b (r + 1)\nt P a b r h = same _ h\n",
            Some("nothing-stands-between"),
        ),
    ] {
        let out = check("mentioned", text);
        assert!(out.contains("TypeMismatch"), "{out}");
        assert_eq!(out.contains("unary_clauses"), dropped.is_none(), "{out}");
        assert!(!out.contains("; (in"), "{out}");
        let matter = matter("mentioned-data", text);
        let mut added = matter["added"].as_array().into_iter().flatten();
        let why = added.find_map(|entry| entry["why"]["form"].as_str());
        assert_eq!(why, dropped, "{matter}");
    }
}

/// A hypothesis that the goal does not need stops nothing: not one with a long numeral, and splits that have nothing to do with the goal are not made.
#[test]
fn what_the_goal_does_not_need_stops_nothing() {
    let out = check(
        "needless",
        "t : (a b : ℕ) → b ≤ 10 ^ 160 → a ≤ a + 1\nt a b h = omega arith\n\n\
         u : (a c d e f g h i j : ℕ) → (c - d) + (d - e) + (e - f) + (f - g) + (g - h) + (h - i) + (i - j) ≤ c → a ≤ a + 1\nu a c d e f g h i j p = omega arith\n",
    );
    assert!(
        out.contains("2 declaration(s) admitted, 0 rejected"),
        "{out}"
    );
}

/// An entry that is not read is passed over by a proof that does without it, with a note if the list writes it.
#[test]
fn an_entry_that_is_not_read_stops_no_proof_that_does_without_it() {
    let text = "t : (a : ℕ) (u : Unit {0}) (f : ℕ → ℕ) → a ≤ a + 1\nt a u f = omega (arith, u, f)\n\n\
        axiom size : ℕ → ℕ\naxiom pos : (a : ℕ) → 1 ≤ size a\nruleset sizes = (pos, size)\n\n\
        by_the_set : (a : ℕ) → 0 < size a\nby_the_set a = omega (arith, sizes)\n";
    let out = check("passed-over", text);
    let notes = out.matches("`omega` does not read this entry, and went on without it");
    assert!(out.contains(" 0 rejected") && notes.count() == 2, "{out}");
}

/// The reason leads, and a name that is not read follows, whether the list writes it or a set brings it. A row still passes over the call.
#[test]
fn an_entry_that_is_not_read_does_not_hide_the_reason() {
    let text = "pair : (a : ℕ) → (a ≡ a) × (ℕ → ℕ)\npair a = (λ _. a, λ x. x)\n\nruleset both = (pair)\n\n\
        set : (a : ℕ) → a ≡ a + 1\nset a = omega both\n\nlist : (a : ℕ) → a ≡ a + 1\nlist a = omega pair\n\n\
        row : (P : ℕ → Type 0) → P 0 → P 0\nrow P p = first_of (omega both, assumption)\n\n\
        term : (Big : ℕ → Type 0) (a : ℕ) → Big a → 9 ≤ a\nterm Big a b = omega (both, b)\n";
    let out = check("reason-first", text);
    for name in ["set", "list"] {
        let lead = format!("in `{name}`: `omega`: the goal does not follow from what it read");
        assert!(out.contains(&lead), "{out}");
    }
    // (a term that is not read leads)
    assert!(
        out.contains("in `term`: `omega` does not read the entry `b`"),
        "{out}"
    );
    let besides = out.matches("Besides, `omega` does not read the entry `pair`");
    assert!(
        besides.count() == 2
            && out.contains("`first_of` passed over this call")
            && out.contains("(`both` is a set: it stands here for `pair`.)"),
        "{out}"
    );
}

/// A refusal points at an equation with a flag that no listed rule takes: of `omega` and of `search`, in reach and in a field.
#[test]
fn a_refusal_points_at_an_equation_with_a_flag() {
    let head = "data B : Type 0 where\n  on : B\n  off : B\n\naxiom below : ℕ → ℕ → B\naxiom says : (a b : ℕ) → below a b ≡ on → a < b\n\nabbrev slow : ℕ → B\nslow zero = on\nslow (suc n) = slow n\n\n";
    for (fact, call, notes) in [
        ("below a b ≡ on", "omega arith", 1),
        ("(a ≤ a) × (off ≡ below a b)", "search arith", 1),
        ("below b a ≡ on", "omega (arith, says)", 0),
        ("below b a ≡ on", "search (arith, says)", 0),
        ("on ≡ on", "omega arith", 0),
        ("slow 100000000 ≡ on", "omega arith", 1),
    ] {
        let out = check(
            "flag",
            &format!("{head}t : (a b : ℕ) → {fact} → a < b\nt a b h = {call}\n"),
        );
        let said = out
            .matches("`omega` does not read the equation, and")
            .count();
        assert!(out.contains("the goal fails, at") && said == notes, "{out}");
    }
    // (also if the later steps are cut)
    let text = format!(
        "{head}abbrev add : ℕ → ℕ → ℕ\nadd a zero = a\nadd a (suc b) = suc (add a b)\n
axiom law : (a b : ℕ) → add a b ≡ b + a\n\nt : (z : B) (x : ℕ → ℕ) → z ≡ on → {} → add (add (x 0) (x 1)) 0 ≡ 3\nt z x e h = omega law\n",
        hard_for_the_solver()
    );
    let out = check("cut", &text);
    assert!(out.contains("if `z ≡ on` is needed"), "{out}");
}

/// Numbers of any length, as they are written and on the way.
#[test]
fn long_numbers_are_read_and_multiplied() {
    let text = "t : (a : ℕ) → a ≤ 10 ^ 39 → a < 10 ^ 39 + 1\nt a h = omega arith\n\n\
                u : (x y : ℕ) → y < 2 ^ 64 → y * 14029467366897019727 / 2 ^ 64 * 11400714819323198485 / 2 ^ 64 < 2 ^ 64\nu x y p = omega arith\n\n\
                v : (a : ℕ) → a ≤ a + 10 ^ 1600\nv a = omega arith\n\n\
                w : (x y : ℕ) → (10 ^ 90 + 1) * x ≤ 3 * y + 1 → (10 ^ 80 + 7) * y ≤ 5 * x + 1 → x ≤ 0\nw x y p q = omega arith\n";
    let out = check("long-numbers", text);
    assert!(out.contains("4 declaration(s) admitted"), "{out}");
}

/// What holds at fractions and at no whole numbers is refuted; and many bounds on two atoms are no obstacle.
#[test]
fn it_decides_for_whole_numbers() {
    let bounds: String = (1..=63)
        .map(|i| {
            let (a, b) = (i + 1, i + 2);
            format!(
                "{a} * x ≤ {b} * y + 1000 → {b} * y ≤ {a} * x + {} → ",
                1000 + i
            )
        })
        .collect();
    let names: String = (1..=126).map(|j| format!(" h{j}")).collect();
    let text = format!(
        "t : (x y : ℕ) → 27 ≤ 11 * x + 13 * y → 11 * x + 13 * y ≤ 45 → 9 * y ≤ 7 * x + 10 → 7 * x ≤ 9 * y + 4 → ⊥\nt x y p q r s = omega arith\n\n\
         u : (x y z : ℕ) → 7 * x + 5 * y ≡ 4 * z + 8 → x + y + z ≤ 2 → x ≡ y\nu x y z p q = omega arith\n\n\
         v : (x y : ℕ) → {bounds}x ≤ 4000\nv x y{names} = omega arith\n"
    );
    let out = check("whole-numbers", &text);
    assert!(out.contains("3 declaration(s) admitted"), "{out}");
}

/// A chain of links that each hold by whole numbers alone; a case split may decide what is too hard without it; and a very long numeral that the proof does not need costs little.
#[test]
fn chains_hard_cases_and_idle_long_numerals() {
    let each = |n: usize, of: &dyn Fn(usize) -> String| (0..n).map(of).collect::<String>();
    let hard = hard_for_the_solver();
    let text = format!(
        "from std.Logic use ◌⊎◌\n\n\
         chain : ({}x20 : ℕ) → {}x0 ≤ x20\nchain {}x20 {}= omega arith\n\n\
         split : (x : ℕ → ℕ) → {hard} → (x 0 ≡ 5) ⊎ (x 1 ≡ 5) → ⊥\nsplit x h s = omega arith\n\n\
         idle : (x y : ℕ) → x ≤ 10 ^ 100000 → x ≤ y → y ≤ 3 → x ≤ 3\nidle x y p q r = omega arith\n",
        each(20, &|i| format!("x{i} y{i} w{i} ")),
        each(20, &|i| format!(
            "5 * x{i} + y{i} ≤ 5 * x{} + 4 → y{i} ≡ 5 * w{i} → ",
            i + 1
        )),
        each(20, &|i| format!("x{i} y{i} w{i} ")),
        each(20, &|i| format!("p{i} q{i} ")),
    );
    let out = check("chains", &text);
    assert!(out.contains("3 declaration(s) admitted"), "{out}");
}

/// Past its counts of atoms, facts, splits and cases `omega` goes by steps. What the kernel checks does not grow with what the proof leaves aside.
#[test]
fn past_its_counts_it_goes_by_steps() {
    let each = |n: usize, of: &dyn Fn(usize) -> String| (0..n).map(of).collect::<String>();
    let (xs, hs) = (
        each(200, &|i| format!("x{i} ")),
        each(200, &|i| format!("h{i} ")),
    );
    let differences = each(30, &|i| format!("(x{i} - x{}) + ", i + 1));
    let text = format!(
        "chain : ({xs}x200 : ℕ) → {}x0 ≤ x200\nchain {xs}x200 {hs}= omega arith\n\n\
         far : (f : ℕ → ℕ) (a b {xs}: ℕ) → a + 3 ≤ f b → {}a < f b + x0\nfar f a b {xs}h {hs}= omega arith\n\n\
         sum : ({xs}: ℕ) → {}0 ≡ {}0\nsum {xs}= omega arith\n\n\
         splits : ({xs}: ℕ) → x0 ≤ {differences}x1\nsplits {xs}= omega arith\n\n\
         untrue : ({xs}: ℕ) → {differences}0 ≤ x0\nuntrue {xs}= omega arith\n",
        each(200, &|i| format!("x{i} ≤ x{} → ", i + 1)),
        each(200, &|i| format!("f x{i} ≤ a + x{i} → ")),
        each(200, &|i| format!("x{i} + ")),
        each(200, &|i| format!("x{} + ", 199 - i)),
    );
    let out = run("report", "past-the-counts", None, &text);
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a report");
    let all = report["declarations"].as_array().expect("declarations");
    let of = |name: &str| (all.iter().find(|d| d["name"] == name)).expect("a row");
    for name in ["chain", "far", "sum", "splits"] {
        assert_eq!(of(name)["status"], "admitted", "{}", of(name));
    }
    let kernel = of("far")["steps"]["kernel"].as_u64().expect("steps");
    assert!(kernel < 40_000, "{kernel} steps");
    let said = of("untrue")["errors"][0]["message"].to_string();
    assert!(said.contains("the goal fails, at"), "{said}");
    // (where the steps end too, the refusal names the bound, and says that it went on)
    let hard = hard_for_the_solver();
    let out = check(
        "gave-up",
        &format!("t : (x : ℕ → ℕ) → {hard} → ⊥\nt x h = omega arith\n"),
    );
    let said = "`omega` then went on past its bounds, and gave up: for that it has 1000000 steps in a call";
    assert!(out.contains(said), "{out}");
}

#[test]
fn a_division_by_zero_is_known() {
    let text = "from Prim.Native.Nat use ◌%◌\n\nt : (d : ℕ) → (d / 0 ≡ 0) × (d % 0 ≡ d) × (5 / 0 ≡ 0)\nt d = omega arith\n";
    let out = check("by-zero", text);
    assert!(out.contains("1 declaration(s) admitted"), "{out}");
}

/// Of numerals it is worked out, as any other operation is, so that a product of two such is no unknown.
#[test]
fn a_numeral_divided_by_zero_is_a_numeral() {
    let text = "from Prim.Native.Nat use ◌%◌\n\n\
                products : ((1 / 0) * (1 % 0) ≤ 0) × ((1 % 0) * (1 % 0) ≤ 1) × ((1 / 0) * (1 / 0) ≤ 0)\n\
                products = omega arith\n\n\
                nested : (7 % (3 / 0)) * ((2 + 3) % (4 - 4)) ≡ 35\nnested = omega arith\n\n\
                long : (2 ^ 100 % 0) * (2 ^ 100 / 0 + 1) ≡ 2 ^ 100\nlong = omega arith\n\n\
                unknown : (n m : ℕ) → n ≤ m → (5 / 0) * n + (3 % 0) * n ≤ 3 * m\nunknown n m h = omega arith\n";
    let out = check("numerals-by-zero", text);
    assert!(out.contains("4 declaration(s) admitted"), "{out}");
    let out = check(
        "false-by-zero",
        "from Prim.Native.Nat use ◌%◌\n\nt : (3 % 0) * (2 % 0) ≤ 5\nt = omega arith\n",
    );
    assert!(
        out.contains("0 declaration(s) admitted, 1 rejected"),
        "{out}"
    );
    assert!(!out.contains("`3 % 0 * (2 % 0)` ="), "{out}");
}

/// Quotients and remainders come as equations, many in one goal.
#[test]
fn many_quotients_and_remainders() {
    let sum = "(a * 2 ^ 7 % 2 ^ 64 + a / 2) + b * 2 ^ 4 % 2 ^ 64 + (c * 2 ^ 9 % 2 ^ 64 + c)";
    let bytes: Vec<String> = (0..8)
        .map(|k| format!("p / 2 ^ {} % 2 ^ 8 * 2 ^ {}", 8 * k, 8 * k))
        .collect();
    let text = format!(
        "from Prim.Native.Nat use ◌%◌\n\n\
         t : (a b c : ℕ) → a ≤ 255 → b ≤ 255 → c ≤ 255 → {sum} + ({sum}) / 2 ^ 10 < 2 ^ 64\nt a b c h i j = omega arith\n\n\
         u : (p : ℕ) → p < 2 ^ 64 → {} ≡ p\nu p h = omega arith\n\n\
         w : (x v : ℕ) → x < 2 ^ 32 → v ≡ x % 256 * 16777216 + x / 256 % 256 * 65536 + x / 65536 % 256 * 256 + x / 16777216 → x / 65536 ≡ x / 256 / 256 → x / 16777216 ≡ x / 256 / 256 / 256 → x / 16777216 < 256\nw x v h i j k = omega arith\n",
        bytes.join(" + ")
    );
    let out = check("equations", &text);
    assert!(out.contains("3 declaration(s) admitted"), "{out}");
}

/// A long atom is shown as far as 300 bytes, so that what follows it is still read.
#[test]
fn a_long_atom_is_cut_in_a_counterexample() {
    let long = vec!["a"; 200].join(" ");
    let arrows = vec!["ℕ"; 201].join(" → ");
    let text =
        format!("t : (f : {arrows}) (a b : ℕ) → b ≤ f {long} → b ≤ 0\nt f a b p = omega arith\n");
    let out = check("atom-that-is-cut", &text);
    let cut = format!("`f{}…`", &" a".repeat(200)[..299]);
    assert!(out.contains(&cut), "{out}");
}

/// A value that is too long to tell is left out of the counterexample, and counted.
#[test]
fn a_long_value_is_left_out_of_a_counterexample() {
    let text = "t : (a b : ℕ) → 10 ^ 40 ≤ a → 3 ≤ b → a ≤ b\nt a b p q = omega arith\n";
    let out = check("long-value", text);
    let said = "the goal fails, at `b` = 3, and others: 1 in all, 0 of them at 0.";
    assert!(out.contains(said), "{out}");
    let text = "t : (x z : ℕ) → 10 ^ 40 ≤ z → x + z ≤ 0\nt x z p = omega arith\n\nu : (z : ℕ) → 10 ^ 40 ≤ z → z ≤ 0\nu z p = omega arith\n";
    let out = check("long-values", text);
    let said = [
        "at `x` = 0, and others: 1 in all, 0 of them at 0.",
        "fails, at values of which some are too long to tell.",
    ];
    assert!(said.iter().all(|said| out.contains(said)), "{out}");
    // hypotheses that leave the width together stop no proof that does without them
    let text = "t : (x y : ℕ) → (10 ^ 90 + 1) * x ≤ 3 * y + 1 → (10 ^ 80 + 7) * y ≤ 5 * x + 1 → x ≤ 2 → 2 * x ≤ 4\nt x y p q r = omega arith\n";
    let out = check("long-and-idle", text);
    assert!(out.contains("1 declaration(s) admitted"), "{out}");
}

/// What the walk over a record's fields could not look into is told: a definition that does not unfold where the call stands.
#[test]
fn a_seal_that_stops_the_walk_is_named() {
    let text = "Sealed : ℕ → Type 0\nSealed n = (n ≤ 3) × (1 ≤ n)\n\n\
                t : (n : ℕ) → Sealed n → n ≤ 3\nt n h = omega arith\n\n\
                u : (n : ℕ) → Sealed n → n ≤ 3\nunfolding Sealed\nu n h = omega arith\n";
    let out = check("seal", text);
    assert!(
        out.contains("2 declaration(s) admitted, 1 rejected"),
        "{out}"
    );
    assert!(
        out.contains(
            "It could not look into what is stated by `Sealed`, which does not unfold here."
        ),
        "{out}"
    );
}

/// A refusal says how many of the hypotheses have nothing to do with the goal, and its values are of the goal's part alone.
#[test]
fn what_is_apart_from_the_goal_is_counted_and_not_shown() {
    let out = check(
        "apart",
        "t : (a b c d : ℕ) → c ≤ d → a ≤ b → b ≤ a\nt a b c d p q = omega arith\n",
    );
    assert!(out.contains("`b` = 1, `a` = 0."), "{out}");
    assert!(
        out.contains(
            "It read 2 hypotheses about numbers. 1 of them has no atom in common with the goal, directly or through others, and is not absurd by itself."
        ),
        "{out}"
    );
}

/// Eight numbers up to 6 are not all different. The values that are shown break only hypotheses that were left out, which do not count as read.
#[test]
fn what_was_left_out_does_not_count_as_read() {
    let pairs = (0..8).flat_map(|i| (0..i).map(move |j| format!("x{i} ≢ x{j} → ")));
    let stated: String = (0..8)
        .map(|i| format!("x{i} ≤ 6 → "))
        .chain(pairs)
        .collect();
    let named = |x: &str, n| (0..n).map(|i| format!("{x}{i} ")).collect::<String>();
    let (xs, hs) = (named("x", 8), named("h", 36));
    let text = format!("t : ({xs}: ℕ) → {stated}⊥\nt {xs}{hs}= omega arith\n");
    let said = check("left-out", &text);
    assert!(said.contains("It read 32 hypotheses"), "{said}");
    let told = "It left out 4 in which it met a bound of its own. The values may break those";
    assert!(said.contains(told), "{said}");
}

/// A hypothesis that passes the counts by itself leaves its group empty. And an atom under one part's binder is none under another's.
#[test]
fn an_empty_group_and_binders_side_by_side() {
    let names = Vec::from_iter((0..70).map(|i| format!("x{i}")));
    let (all, sum) = (names.join(" "), names.join(" + "));
    let text = format!(
        "t : (a b {all} : ℕ) → {sum} ≤ 3 → a < b → a ≤ b\nt a b {all} h k = omega arith\n\n\
         u : (a b {all} : ℕ) → {sum} ≤ 3 → a ≤ b\nu a b {all} h = search arith\n\n\
         v : (f : ℕ → ℕ) → ((p : 0 ≤ 1) (x : ℕ) → f x ≤ 3 → f x ≤ 4) × ((q : 0 ≤ 2) (y : ℕ) → f y ≤ 5 → f y ≤ 6)\nv f = omega arith\n\n\
         w : (f : ℕ → ℕ) (l : (n : ℕ) → f n ≤ n) (a : ℕ) → (f a ≤ a + 1) × ((x : ℕ) → x ≤ x + 1) × (f a ≤ a + 2)\nw f l a = omega (arith, l)\n"
    );
    let said = check("empty-group", &text);
    assert!(
        said.contains("3 declaration(s) admitted, 1 rejected") && !said.contains("panicked"),
        "{said}"
    );
}

/// A field that the call's author could not write is not read, nor is what stands behind one.
#[test]
fn a_private_field_is_not_read() {
    let other = "from Prim.Native.Nat use ℕ, ◌≤◌\n\n\
                 pub record R : Type 0 where\n  pub m : ℕ\n  hid : m ≤ 3\n  pub shown : m ≤ 5\n\n\
                 pub record Q : Type 0 where\n  inner : R\n  pub k : ℕ\n";
    let text = "from scratch.Other use R, Q\n\n\
                t : (c : R) → c.m ≤ 5\nt c = omega arith\n\n\
                u : (c : R) → c.m ≤ 3\nu c = omega arith\n\n\
                v : (q : Q) (n : ℕ) → q.k ≤ n → n ≤ q.k\nv q n h = omega arith\n";
    let out = check_beside("private", Some(other), text);
    assert!(
        out.contains("1 declaration(s) admitted, 2 rejected"),
        "{out}"
    );
    assert!(!out.contains(".hid") && !out.contains(".inner"), "{out}");
    // (of `v`: its own hypothesis, and nothing from behind `inner`)
    assert!(out.contains("in `v`: `omega`: the goal does not follow from what it read. All of that holds, and the goal fails, at `n` = 1, `q.k` = 0. It read 1 hypothesis about numbers."), "{out}");
}

/// Nor does `cc` conclude anything of such a field from two equal records.
#[test]
fn cc_concludes_nothing_of_a_private_field() {
    let other = "from Prim.Native.Nat use ℕ\n\npub record R : Type 0 where\n  pub shown : ℕ\n  hid : ℕ\n\n\
                 abbrev pub mk : ℕ → ℕ → R\nmk a b = record { shown = a; hid = b }\n";
    let text = "from scratch.Other use mk\n\n\
                t : (a b c d : ℕ) → mk a b ≡ mk c d → a ≡ c\nt a b c d e = cc\n\n\
                u : (a b c d : ℕ) → mk a b ≡ mk c d → b ≡ d\nu a b c d e = cc\n";
    let out = check_beside("private-cc", Some(other), text);
    assert!(
        out.contains("1 declaration(s) admitted, 1 rejected") && out.contains("in `u`"),
        "{out}"
    );
}

/// `cc` joins the successor of what equals a numeral to the next numeral.
#[test]
fn cc_reads_a_numeral_as_a_successor() {
    let text = "t : (a : ℕ) → a ≡ 3 → suc a ≡ 4\nt a e = cc\n\n\
                u : (a b : ℕ) → a ≡ suc b → 2 ≡ b → 4 ≡ suc a\nu a b e e' = cc\n\n\
                v : (a : ℕ) → a ≡ 3 → suc a ≡ 5\nv a e = cc\n";
    let out = check("numeral-cc", text);
    assert!(
        out.contains("2 declaration(s) admitted, 1 rejected") && out.contains("in `v`"),
        "{out}"
    );
}

/// Where `cc` gives up on two large numerals, it names them and what to call, which passes.
#[test]
fn cc_names_two_numerals_that_it_could_not_tell_apart() {
    let text = "t : (a : ℕ) → a ≡ 20000 → a ≡ 40004 → ⊥\nt a p q = cc\n\n\
                u : (a : ℕ) → a ≡ 20000 → a ≡ 40004 → ⊥\nu a p q = grind arith\n";
    let out = check("two-numerals-cc", text);
    let said = "The equations make the different literals `20000` and `40004` equal, and `cc` takes numerals apart one `suc` at a time; `grind` tells them apart at once";
    assert!(
        out.contains("1 declaration(s) admitted, 1 rejected") && out.contains(said),
        "{out}"
    );
}

/// Parts with no case split are all asked, however many: an absurd pair behind forty parts of one fact each proves the goal.
#[test]
fn an_absurd_part_is_found_behind_many() {
    let n = 40;
    let vars: String = (1..=n).map(|i| format!(" c{i} d{i}")).collect();
    let facts: String = (1..=n).map(|i| format!("c{i} ≤ d{i} → ")).collect();
    let names: String = (1..=n).map(|i| format!(" h{i}")).collect();
    let text = format!(
        "t : (a b x y{vars} : ℕ) → a < b → b < a → {facts}x + 1 ≡ y\nt a b x y{vars} p q{names} = omega arith\n"
    );
    let out = check("many", &text);
    assert!(
        out.contains("1 declaration(s) admitted, 0 rejected"),
        "{out}"
    );
}

/// A chain of `n` records, each with the one before it, a number, and a fact that ties the two numbers. With `units`, each has a `Unit` and a pair of them besides.
fn chain(n: usize, units: bool) -> String {
    let more = match units {
        true => "  pub nothing : Unit {0}\n  pub nothings : Unit {0} × Unit {0}\n",
        false => "",
    };
    let mut text = "record At0 : Type 0 where\n  pub x0 : ℕ\n\n".to_string();
    for i in 1..=n {
        text += &format!(
            "record At{i} : Type 0 where\n  pub before : At{}\n{more}  pub x{i} : ℕ\n  pub step{i} : before.x{} ≤ x{i}\n\n",
            i - 1,
            i - 1
        );
    }
    text + &format!(
        "far : (c : At{n}) → (c{}).x0 ≤ c.x{n}\nfar c = omega arith\n",
        ".before".repeat(n)
    )
}

/// Where the goal does not follow, the refusal names `grind`, which proves what wants cases on a premise or the order of two products.
#[test]
fn grind_proves_what_the_refusal_names_it_for() {
    for (tag, goal) in [
        ("by-cases", "(a < b → c ≡ 1) → (b ≤ a → c ≡ 1) → c ≡ 1"),
        ("by-factors", "a < b → c ≤ c → a * c + c ≤ b * c"),
    ] {
        let text =
            |tactic: &str| format!("t : (a b c : ℕ) → {goal}\nt a b c h k = {tactic} arith\n");
        let out = check(tag, &text("omega"));
        assert!(
            out.contains("`grind` with the same list may prove it"),
            "{out}"
        );
        let out = check(tag, &text("grind"));
        assert!(out.contains("0 rejected"), "{out}");
    }
}

/// Where the walk over the fields stops at its bound, `cc`'s refusal says so, and names the first record that it did not enter. `omega` goes on past the bound.
#[test]
fn the_walks_bound_is_told() {
    let out = check("deep", &chain(150, false));
    assert!(out.contains(" 0 rejected"), "{out}");
    // (The count: 130 pairs side by side, the last bound first. Two are not entered, `h1` and then `h0`.)
    let pairs: String = (0..130)
        .map(|k| format!("(h{k} : (w {k} ≡ w {}) × (w {k} ≤ 9)) ", k + 1))
        .collect();
    let names: String = (0..130).map(|k| format!(" h{k}")).collect();
    let out = check(
        "count",
        &format!(
            "axiom w : ℕ → ℕ\naxiom u : ℕ\n\nby-omega : {pairs}→ w 0 ≡ u\nby-omega{names} = omega arith\n\nby-cc : {pairs}→ w 0 ≡ u\nby-cc{names} = cc\n"
        ),
    );
    let said = "it enters at most 128 records that have a field, at most 64 deep, and counts those with labels and no name apart. The first that it did not enter is `h1`.";
    assert_eq!(out.matches(said).count(), 1, "{out}");
    assert!(
        out.contains(&format!("{said} `cc` uses each equation as it stands")),
        "{out}"
    );
}

/// A record type with labels and no name has a count of its own: 96 of them leave the 128 to the declared records behind them.
#[test]
fn records_with_no_name_are_counted_apart() {
    let all = |each: &dyn Fn(usize) -> String| (5..=100).map(each).collect::<String>();
    let out = check(
        "no-name",
        &format!(
            "record Fact (a b : ℕ) : Type 0 where\n  holds : a ≤ b\n\n\
             record Other (a b : ℕ) : Type 0 where\n  n : ℕ\n\n\
             record All (a b : ℕ) : Type 0 where\n{}  last : record {{ it : record {{ fact : Fact a b }} }}\n\n\
             t : (a b : ℕ) → All a b → a ≤ b\nt a b h = omega arith\n",
            all(&|k| format!("  f{k} : record {{ other : Other a b }}\n")),
        ),
    );
    assert!(
        out.contains("4 declaration(s) admitted, 0 rejected"),
        "{out}"
    );
}

/// A record with no field is not counted: it holds nothing, and nothing lies behind it. (Here each link has three such, and one pair of them, which is counted: 2 · 60 records and `At0`, 121. With the three counted, the 128 would end at the twenty-sixth link.)
#[test]
fn a_record_with_no_field_is_not_counted() {
    let out = check("units", &chain(60, true));
    assert!(out.contains("0 rejected"), "{out}");
}

/// A field that is a record with a type in it is not entered, and the refusal names it. A hypothesis or a listed term is entered whatever its universe.
#[test]
fn a_field_above_type_0_is_not_entered() {
    let out = check(
        "large",
        "record Model : Type 1 where
  pub Carrier : Type 0
  pub n : ℕ
  pub small : n ≤ 3
  pub other : ℕ
  pub same : n ≡ other
  pub P : ℕ → Type 0
  pub lift : (a : ℕ) → a ≤ 3 → P a

record Given : Type 1 where
  pub model : Model
  pub m : ℕ
  pub fits : m ≤ 3

record Boxed {ℓ} (A : Type ℓ) : Type ℓ where
  pub it : A
  pub k : ℕ
  pub tiny : k ≤ 3

own-field : (g : Given) → g.m ≤ 4
own-field g = omega arith

a-hypothesis : (w : Model) → w.n ≤ 4
a-hypothesis w = omega arith

listed : (g : Given) → g.model.n ≤ 4
listed g = omega (arith, g.model)

listed-for-search : (g : Given) → g.model.n ≤ 3
listed-for-search g = search g.model

at-any-level : (p : Boxed (Type 0) × ℕ) → p.0.k ≤ 4
at-any-level p = omega arith

listed-for-cc : (g : Given) (f : ℕ → ℕ) → f g.model.n ≡ f g.model.other
listed-for-cc g f = cc g.model.same

by-grind : (g : Given) → g.model.n ≤ 4
by-grind g = search arith

by-omega : (g : Given) → g.model.n ≤ 4
by-omega g = omega arith

by-search : (g : Given) → g.model.n ≤ 3
by-search g = search

by-cc : (g : Given) (f : ℕ → ℕ) → f g.model.n ≡ f g.model.other
by-cc g f = cc

axiom the-given : Given

inside-an-entry : the-given.model.n ≤ 4
inside-an-entry = omega (arith, the-given)

it-is-listed : (g : Given) → g.model.n ≤ 2
it-is-listed g = omega (arith, g.model)

it-is-listed-for-search : (g : Given) → g.model.n ≤ 2
it-is-listed-for-search g = search g.model

a-function : (g : Given) (a : ℕ) → a ≤ 2 → g.model.P a
a-function g a p = omega arith

a-listed-function : (g : Given) (a : ℕ) → a ≤ 2 → g.model.P a
a-listed-function g a p = omega (arith, g.model.lift)
",
    );
    assert!(
        out.contains("11 declaration(s) admitted, 7 rejected"),
        "{out}"
    );
    let said = "It does not enter a record with a type in it, nor all records above `Type 0` if they are many; here not `g.model`: list the fact that is needed from there";
    assert_eq!(out.matches(said).count(), 3, "{out}");
    assert!(out.contains("here not `the-given.model`"), "{out}");
    assert_eq!(out.matches("It does not enter").count(), 4, "{out}");
    assert!(
        out.contains("if a function in `g.model` proves it, list that function"),
        "{out}"
    );
}

/// Such a record is entered if it holds no type.
#[test]
fn a_record_of_facts_is_entered_in_any_universe() {
    let out = check(
        "facts",
        "record Facts : Type 1 where
  pub n : ℕ
  pub small : n ≤ 3
  pub other : ℕ
  pub same : n ≡ other
  pub large : (p : ℕ → Type 0) → p n → p other

facts-for-omega : (c : Facts × ℕ) → c.0.n ≤ 4
facts-for-omega c = omega arith

facts-for-search : (c : Facts × ℕ) → c.0.n ≤ 3
facts-for-search c = search

facts-for-cc : (c : Facts × ℕ) (f : ℕ → ℕ) → f c.0.n ≡ f c.0.other
facts-for-cc c f = cc

record Cut (A : Type 0) : Type 1 where
  pub n : ℕ
  pub small : n ≤ 3
  pub lower : A → (P : Type 0) × IsProp P

a-family-in-a-pair : (c : Cut ℕ × ℕ) → c.0.n ≤ 4
a-family-in-a-pair c = omega arith

record Cuts : Type 1 where
  pub n : ℕ
  pub small : n ≤ 3
  pub at : ℕ → Cut ℕ

a-function-into-one : (c : Cuts × ℕ) → c.0.n ≤ 4
a-function-into-one c = omega arith

record Held : Type 1 where
  pub n : ℕ
  pub small : n ≤ 3
  pub cut : Cut ℕ
  pub facts : ℕ → Facts

one-as-a-value : (c : Held × ℕ) → c.0.n ≤ 4
one-as-a-value c = omega arith

",
    );
    assert!(
        out.contains("8 declaration(s) admitted, 2 rejected"),
        "{out}"
    );
    assert!(
        out.contains("in `a-family-in-a-pair`") && out.contains("in `a-function-into-one`"),
        "{out}"
    );
}

#[test]
fn a_count_that_is_met_among_such_records_is_told() {
    let many: String = (0..130).map(|i| format!("  b{i} : Big\n")).collect();
    let out = check(
        "many-large",
        &format!(
            "record Large (A : Type 0) : Type 1 where\n  it : A\n\nrecord Big : Type 1 where\n  n : ℕ\n  p : Large (n ≤ 5)\n\n\
             record All : Type 1 where\n{many}\nt : (a : All) → a.b129.n ≤ 5\nt a = search\n"
        ),
    );
    assert!(out.contains("did not enter is `a.b"), "{out}");
}

#[test]
fn a_record_that_only_wraps_is_not_counted() {
    let many: String = (0..130)
        .map(|i| format!("  w{i} : Wrap (n ≤ {i})\n"))
        .collect();
    let out = check(
        "wrapped",
        &format!(
            "record Wrap (A : Type 0) : Type 0 where\n  it : A\n\nrecord Last (n : ℕ) : Type 0 where\n  a : 7 < n\n  b : 7 < n\n\n\
             record All (n : ℕ) : Type 0 where\n{many}  last : Last n\n\nt : (n : ℕ) → All n → 7 < n\nt n a = search\n"
        ),
    );
    assert!(out.contains("4 declaration(s) admitted"), "{out}");
    // (it is counted in a walk that no depth bounds)
    let out = check(
        "wrapped-deep",
        "record Big (A : Type 0) : Type 1 where\n  it : A\n\nrecord Up (A : Type 1) : Type 1 where\n  it : A\n\n\
         abbrev B : ℕ → Type 1\nB zero = Big ℕ\nB (suc n) = Up (B n)\n\n\
         record Out (a : ℕ) : Type 1 where\n  fact : Big (a ≤ 3)\n  n : ℕ\n\n\
         u : (a : ℕ) → Out a → Up (B 3000) → a ≤ 3\nu a c d = assumption\n",
    );
    assert!(out.contains("5 declaration(s) admitted"), "{out}");
}

/// A fact in a record above `Type 0` is reached before 130 records that lie deeper; and by `omega`, which goes on past the counts, behind 130 of its kind.
#[test]
fn a_record_of_facts_is_entered_in_its_turn() {
    let calls: String = (0..130).map(|i| format!("  c{i} : Call {i}\n")).collect();
    let many: String = (0..130).map(|i| format!("  p{i} : ℕ × ℕ\n")).collect();
    let out = check(
        "in-turn",
        &format!(
            "axiom f : ℕ → ℕ\n\nrecord Large (A : Type 0) : Type 1 where\n  it : A\n\nrecord Call (k : ℕ) : Type 1 where\n  n : ℕ\n  p : Large (f k ≤ 5)\n\n\
             record Wide : Type 0 where\n{many}\nrecord All (k : ℕ) : Type 1 where\n  wide : Wide\n  call : Call k\n\n\
             t : (k : ℕ) → All k → f k ≤ 5\nt k a = search\n\n\
             record Calls (k : ℕ) : Type 1 where\n{calls}  last : Call k\n\nu : (k : ℕ) → Calls k → f k ≤ 6\nu k a = omega\n"
        ),
    );
    assert!(out.contains("7 declaration(s) admitted"), "{out}");
}

/// What the walk would spend on such a field goes to the others: the fact lies three records deep in `c`, and `g.wide` holds 130 records.
#[test]
fn a_field_above_type_0_takes_nothing_from_the_count() {
    let wide: String = (0..130).map(|i| format!("  pub p{i} : ℕ × ℕ\n")).collect();
    let out = check(
        "wide-field",
        &format!(
            "record Wide : Type 1 where\n  pub A : Type 0\n{wide}\nrecord Given : Type 1 where\n  pub wide : Wide\n\nt : (g : Given) (n : ℕ) (c : ℕ × (ℕ × (ℕ × (ℕ × (n ≤ 3))))) → n ≤ 4\nt g n c = omega arith\n"
        ),
    );
    assert!(out.contains("0 rejected"), "{out}");
}

/// A listed record behind a seal: the refusal names the seal.
#[test]
fn a_listed_record_behind_a_seal() {
    let out = check(
        "listed",
        "Sealed : ℕ → Type 0\nSealed n = (n ≤ 3) × (1 ≤ n)\n\nt : (n : ℕ) → Sealed n → n ≤ 3\nt n h = omega (arith, h)\n",
    );
    assert!(out.contains("does not read the entry `h`"), "{out}");
    assert!(
        out.contains(
            "It could not look into what is stated by `Sealed`, which does not unfold here."
        ),
        "{out}"
    );
}

/// For `search` only so many parts with case splits are read anew, and the refusal says of how many it did not find out.
#[test]
fn the_parts_that_were_not_tried_are_counted() {
    let n = 17;
    let vars: String = (0..n).map(|i| format!(" c{i} d{i}")).collect();
    let facts: String = (0..n).map(|i| format!("c{i} - d{i} ≤ 9 → ")).collect();
    let names: String = (0..n).map(|i| format!(" h{i}")).collect();
    let text = format!("t : (x y{vars} : ℕ) → {facts}x ≤ y\nt x y{vars}{names} = search arith\n");
    let out = check("untried", &text);
    assert!(out.contains("17 of them have no atom in common with the goal, directly or through others; for 1 group(s) of those it did not find out whether they are absurd by themselves."), "{out}");
}

/// Of many atoms a refusal shows those that are not 0.
#[test]
fn of_many_atoms_those_that_are_not_zero_are_shown() {
    let text = "t : (a b c d e f g h i : ℕ) → 1 ≤ a → 1 ≤ b → a + b + c + d + e + f + g + h + i ≤ 0\nt a b c d e f g h i p q = omega arith\n";
    let out = check("shown", text);
    assert!(
        out.contains("the goal fails, at `a` = 1, `b` = 1, and 0 for every other atom."),
        "{out}"
    );
}

/// A part apart from the goal that is absurd at whole numbers alone.
#[test]
fn a_part_that_is_absurd_at_whole_numbers_is_found() {
    let text = "t : (p q x y z : ℕ) → 4 * x + 5 * y + 6 * z ≡ 2 → 4 * y + 4 * z ≡ 5 * x + 1 → (y + 1000 ≤ x → ⊥) → p ≤ q\nt p q x y z h1 h2 h0 = omega arith\n";
    let out = check("order", text);
    assert!(
        out.contains("1 declaration(s) admitted, 0 rejected"),
        "{out}"
    );
}

/// An entry that is an implication is a rule: forward from a hypothesis or a field that `omega` does not read,
/// backward from a goal that it does not read.
#[test]
fn a_listed_implication_is_a_rule() {
    let text = "\
forward : (P : ℕ → ℕ → Type 0) (into : (m n : ℕ) → P m n → m < n) (a b c : ℕ) → P a b → P b c → a + 2 ≤ c\n\
forward P into a b c h k = omega (arith, into)\n\n\
backward : (P : ℕ → ℕ → Type 0) (out : (m n : ℕ) → m < n → P m n) (a b : ℕ) → a + 1 ≤ b → P a (b + 1)\n\
backward P out a b h = omega (arith, out)\n\n\
both : (P : ℕ → ℕ → Type 0) (into : (m n : ℕ) → P m n → m < n) (out : (m n : ℕ) → m < n → P m n) (a b c : ℕ) → P a b → P b c → P a c\n\
both P into out a b c h k = omega (arith, into, out)\n\n\
a_field : (P : ℕ → ℕ → Type 0) (into : (m n : ℕ) → P m n → m < n) (a b : ℕ) → ℕ × P a b → a ≤ b\n\
a_field P into a b h = omega (arith, into)\n\n\
a_listed_fact : (P : ℕ → ℕ → Type 0) (into : (m n : ℕ) → P m n → m < n) (f : (n : ℕ) → P n (n + n)) (a : ℕ) → a ≤ a + a\n\
a_listed_fact P into f a = omega (arith, f a, into)\n\n\
a-declared-name : (a b : ℕ) → IsLe (compare a b) → a ≤ b + 1\n\
a-declared-name a b h = omega (arith, le_by_compare)\n\n\
without : (P : ℕ → ℕ → Type 0) (into : (m n : ℕ) → P m n → m < n) (a b : ℕ) → P a b → a ≤ b\n\
without P into a b h = omega arith\n\n\
no-rule : (P : ℕ → ℕ → Type 0) (f : (m n : ℕ) → P m n → P n m) (a : ℕ) → a ≤ 0\n\
no-rule P f a = omega (arith, f)\n";
    let out = check(
        "rules",
        &format!(
            "from Prim.Native.Nat use compare\nfrom native.Bridge use IsLe, le_by_compare\n\n{text}"
        ),
    );
    assert!(
        out.contains("6 declaration(s) admitted, 2 rejected"),
        "{out}"
    );
    assert!(
        out.contains("in `without`: `omega`: the goal does not follow from what it read."),
        "{out}"
    );
    assert!(
        out.contains("in `no-rule`: `omega` does not read the entry `f`"),
        "{out}"
    );
    assert!(
        out.contains(
            "and a rule: a function whose last argument or whose result is such a statement or a pair of such, and not both,"
        ),
        "{out}"
    );
}

/// What a rule is, at its edges: a conclusion that is a negation; a premise that is one; an implicit argument; a
/// constructor that peels a numeral; a clause with patterns; a goal that is known only through a solved unknown; a record that a rule fits, of
/// which a field is needed too, in reach and listed.
#[test]
fn rules_at_their_edges() {
    let text = "\
neg-le : (P : ℕ → ℕ → Type 0) (into : (m n : ℕ) → P m n → m ≤ n → ⊥) (a b : ℕ) → P a b → b < a\n\
neg-le P into a b h = omega (arith, into)\n\n\
neg-ne : (P : ℕ → ℕ → Type 0) (into : (m n : ℕ) → P m n → m ≢ n) (a b : ℕ) → P a b → a ≤ b → a < b\n\
neg-ne P into a b h k = omega (arith, into)\n\n\
neg-premise : (P : ℕ → ℕ → Type 0) (out : (m n : ℕ) → (m ≤ n → ⊥) → P m n) (a b : ℕ) → b < a → P a b\n\
neg-premise P out a b h = omega (arith, out)\n\n\
peel : (P : ℕ → ℕ → Type 0) (into : (m n : ℕ) → P (suc m) n → m < n) (b : ℕ) → P 1 b → 0 < b\n\
peel P into b h = omega (arith, into)\n\n\
matched : (P : ℕ → ℕ → Type 0) (into : (m n : ℕ) → P m n → m < n) (a b : ℕ) → P a b → a ≤ b\n\
matched P into zero b h = omega (arith, into)\n\
matched P into (suc a) b h = omega (arith, into)\n\n\
need : (P : ℕ → ℕ → Type 0) {x : ℕ} → x ≡ 2 → P x 3 → ℕ\n\
need P e p = 0\n\n\
solved : (P : ℕ → ℕ → Type 0) (out : (m n : ℕ) → m < n → P m n) (b : ℕ) (e : b ≡ 2) (h : b < 3) → ℕ\n\
solved P out b e h = need P e (omega (arith, out))\n\n\
by-compare : {m n : ℕ} → IsLe (compare m n) → m ≤ n\n\
by-compare {m} {n} t = le_by_compare m n t\n\n\
implicit : (a b : ℕ) → IsLe (compare a b) → a ≤ b + 1\n\
implicit a b h = omega (arith, by-compare)\n\n\
record B (m : ℕ) : Type 0 where\n  lo : 3 ≤ m\n\n\
fits-and-root : (rule : (m : ℕ) → B m → m ≤ 3) (a : ℕ) → B a → a ≡ 3\n\
fits-and-root rule a h = omega (arith, rule)\n\n\
listed-record : (rule : (m : ℕ) → B m → m ≤ 3) (f : (m : ℕ) → B m) (a : ℕ) → a ≡ 3\n\
listed-record rule f a = omega (arith, rule, f a)\n";
    let out = check(
        "edges",
        &format!(
            "from Prim.Native.Nat use compare\nfrom native.Bridge use IsLe, le_by_compare\n\n{text}"
        ),
    );
    assert!(
        out.contains("12 declaration(s) admitted, 0 rejected"),
        "{out}"
    );
}

/// Every rule that fits a hypothesis or a field is applied to it: one lemma at two functions is two rules.
#[test]
fn every_rule_that_fits_is_applied() {
    let text = "\
axiom Made : ℕ → ℕ → Type 0\naxiom reads : (f : ℕ → ℕ) (x y : ℕ) → Made x y → f x ≡ f y\naxiom apart : (x y : ℕ) → Made x y → x ≢ y\n\n\
first : (lo up : ℕ → ℕ) (a b : ℕ) → Made a b → lo b ≤ 3 → lo a ≤ 3\nfirst lo up a b m h = omega (arith, reads lo, reads up)\n\n\
second : (lo up : ℕ → ℕ) (a b : ℕ) → Made a b → up b ≤ 3 → up a ≤ 3\nsecond lo up a b m h = omega (arith, reads lo, reads up)\n\n\
in-a-field : (up : ℕ → ℕ) (a b : ℕ) → ℕ × Made a b → a ≤ b → (a < b) × (up a ≡ up b)\nin-a-field up a b m h = omega (arith, apart, reads up)\n";
    let out = check("every-rule", text);
    assert!(out.contains(" admitted, 0 rejected"), "{out}");
}

/// An argument in `⦃ ⦄` that the match leaves is looked up, wherever it stands; at an atom it may also be a hypothesis.
#[test]
fn an_instance_argument_is_looked_up() {
    let pre = "\
record Sized (A : Type 0) : Type 0 where\n  size : A → ℕ\n\naxiom Nice : Type 0 → Type 0\naxiom Test : {A : Type 0} → A → A → Type 0\naxiom len : {A : Type 0} → A → ℕ\n\
instance axiom nice : Nice ℕ\naxiom first : {A : Type 0} ⦃n : Nice A⦄ (x : A) → len x ≤ 10\naxiom last : {A : Type 0} (x : A) ⦃n : Nice A⦄ → len x ≤ 10\n\
axiom shown : {A : Type 0} ⦃s : Sized A⦄ (x : A) → s.size x ≤ 10\naxiom alone : ⦃n : Nice ℕ⦄ → len zero ≤ 10\n\
axiom from : {A : Type 0} ⦃n : Nice A⦄ (x y : A) → Test x y → len x ≤ len y\naxiom to : {A : Type 0} ⦃n : Nice A⦄ (x y : A) → len x ≤ len y → Test x y\n\
axiom by : {A : Type 0} → Nice A → A → ℕ\naxiom later : {A : Type 0} ⦃n : Nice A⦄ (x : A) → len x + by n x ≤ 10\n\
axiom tested : {A : Type 0} (x : A) ⦃n : Nice A⦄ → Test x x → len x ≤ 10\n\
axiom W : Type 0\naxiom weigh : W → ℕ\ninstance abbrev sized : Sized W\nsized = record { size = weigh }\n\n";
    let under = "(A : Type 0) (a : A)";
    let all = [
        ("(a : ℕ) → len a ≤ 11".to_string(), "a", "first"),
        ("(a : ℕ) → len a ≤ 11".into(), "a", "last"),
        ("len zero ≤ 11".into(), "", "alone"),
        (
            "(a : ℕ) → Test a zero → len a ≤ len zero + 1".into(),
            "a h",
            "from",
        ),
        (
            "(a : ℕ) → len a < len zero → Test a zero".into(),
            "a h",
            "to",
        ),
        (
            format!("{under} (s : Sized A) → s.size a ≤ 11"),
            "A a s",
            "shown",
        ),
        // (it has unfolded)
        ("(w : W) → weigh w ≤ 11".into(), "w", "shown"),
        (format!("{under} → Nice A → len a ≤ 11"), "A a n", "first"),
        (
            format!("{under} → Nice A → len a ≤ 11"),
            "A a n",
            "first ⦃n = n⦄",
        ),
        (
            format!("{under} (n : Nice A) → by n a ≤ 11"),
            "A a n",
            "later",
        ),
        (
            format!("{under} → Nice A → Test a a → len a ≤ 11"),
            "A a n h",
            "tested",
        ),
    ];
    let each = |(n, (goal, bound, by)): (usize, &(String, &str, &str))| {
        format!("t{n} : {goal}\nt{n} {bound} = omega (arith, {by})\n\n")
    };
    let text: String = all.iter().enumerate().map(each).collect();
    let out = check("instances", &format!("{pre}{text}"));
    assert!(out.contains(" admitted, 0 rejected"), "{out}");
    let none = format!("{pre}t : {under} → len a ≤ 11\nt A a = omega (arith, first)\n");
    let out = check("no-instance", &none);
    assert!(out.contains("write it in the list"), "{out}");
}

/// What cannot fire is no rule, and is refused as an entry that is not read: a lemma no term of which shows all its arguments, one with two premises that ends in a bare
/// variable's bound, one whose premise is a function type and no denial. A variable
/// that stands twice in a premise fits only what has one thing in both places. A goal that a rule has turned is shown as it was turned.
#[test]
fn what_is_no_rule_is_refused() {
    let text = "\
bare-lemma : (f : ℕ → ℕ) (bound : (m n : ℕ) → f m ≤ f n + 3) (a : ℕ) → f a ≤ f 0 + 4\n\
bare-lemma f bound a = omega (arith, bound)\n\n\
two-premises : (P Q : ℕ → Type 0) (r : (m : ℕ) → P m → Q m → m ≤ 3) (a : ℕ) → P a → Q a → a ≤ 4\n\
two-premises P Q r a p q = omega (arith, r)\n\n\
twice : (P : ℕ → ℕ → Type 0) (into : (n : ℕ) → P n n → n ≤ 3) (a b : ℕ) → P a b → a ≤ 3\n\
twice P into a b h = omega (arith, into)\n\n\
one-way : (P : ℕ → ℕ → Type 0) (out : (m n : ℕ) → m < n → P m n) (a b : ℕ) → P a b → P a b\n\
one-way P out a b h = omega (arith, out)\n\n\
neg-unread : (P : ℕ → ℕ → Type 0) (into : (m n : ℕ) → (P m n → P n m) → n ≤ m) (a b : ℕ) → (P a b → P b a) → b ≤ a\n\
neg-unread P into a b h = omega (arith, into)\n";
    let out = check("no-rule", text);
    assert!(
        out.contains("0 declaration(s) admitted, 5 rejected"),
        "{out}"
    );
    assert!(
        out.contains("in `bare-lemma`: `omega` does not read the entry `bound`"),
        "{out}"
    );
    assert!(
        out.contains("in `two-premises`: `omega` does not read the entry `r`"),
        "{out}"
    );
    assert!(
        out.contains("in `neg-unread`: `omega` does not read the entry `into`"),
        "{out}"
    );
    assert!(
        out.contains("Any other lemma is listed with its arguments, `lemma x`."),
        "{out}"
    );
    assert!(
        out.contains("in `twice`: `omega`: the goal does not follow from what it read."),
        "{out}"
    );
    assert!(out.contains("in `one-way`: `omega`: a listed rule or a hypothesis proves the goal from `a < b`, and that does not follow from what it read. All of that holds, and it fails, at"), "{out}");
}

/// Where the statement would have to come from the proof, the refusal says that it is `omega` that waits for it.
#[test]
fn a_goal_that_is_not_determined() {
    let text = "from std.Path use subst\n\n\
                abbrev dbl : ℕ → ℕ\ndbl zero = zero\ndbl (suc n) = suc (suc (dbl n))\n\n\
                t : (Q : ℕ → Type 0) (n : ℕ) → Q (dbl (n + 1)) → Q (dbl (suc n))\n\
                t Q n q = subst (λ (k : ℕ). Q (dbl k)) (omega arith) q\n";
    let out = check("undetermined", text);
    assert!(out.contains("`omega` proves a statement that is known where the call stands; here the statement would have to come from its proof."), "{out}");
}

/// Where to see which fields are records takes much computing, the walk breaks off, and the refusal says so.
#[test]
fn the_walk_breaks_off_after_its_steps() {
    let fields: String = (0..16)
        .map(|i| {
            format!(
                "  d{i} : After {}many{} 1\n",
                "(s ".repeat(i),
                ")".repeat(i)
            )
        })
        .collect();
    let text = format!(
        "data U : Type 0 where\n  z : U\n  s : U → U\n\n\
         abbrev dbl : U → U\ndbl z = z\ndbl (s n) = s (s (dbl n))\n\n\
         abbrev many : U\nmany = {}s z{}\n\n\
         abbrev After : U → ℕ → Type 0\nAfter z m = zero ≤ m\nAfter (s n) m = After n m\n\n\
         record Inner : Type 0 where\n  p : ℕ\n  q : ℕ\n  le : p ≤ q\n\n\
         record Outer : Type 0 where\n{fields}  inner : Inner\n\n\
         t : (c : Outer) → c.inner.p ≤ c.inner.q\nt c = omega arith\n",
        "dbl (".repeat(22),
        ")".repeat(22)
    );
    let out = check("walk-steps", &text);
    assert!(out.contains("It did not look at every field: to see which of them are records took more than 1000000 steps of computing."), "{out}");
}

/// A goal that `omega` does not read is printed with its calls folded, which may show nothing of what it says. So the refusal also says what the
/// goal computes to, and what that is stuck on.
#[test]
fn a_goal_that_is_not_read_is_shown_as_it_computes() {
    let text = "data Chk : Type 1 where\n  fine : Chk\n  need : Type 0 → Chk\n\n\
         data One : Type 0 where\n  one : One\n\n\
         abbrev Dom : Chk → Type 0\nDom fine = One\nDom (need P) = P\n\n\
         record Asks : Type 1 where\n  asks : ℕ → Type 0\n\n\
         abbrev k-sub : ℕ → Asks\nk-sub b = record { asks = λ a. Dom (need (b ≤ a)) }\n\n\
         abbrev k-eq : ℕ → Asks\nk-eq b = record { asks = λ a. Dom fine }\n\n\
         Sealed : ℕ → Type 0\nSealed n = zero ≤ n\n\n\
         abbrev k-sealed : ℕ → Asks\nk-sealed b = record { asks = λ a. Dom (need (Sealed a)) }\n\n\
         read : (a b : ℕ) → b ≤ a → (k-sub b).asks a\nread a b h = omega arith\n\n\
         nothing-asked : (a b : ℕ) → (k-eq b).asks a\nnothing-asked a b = omega arith\n\n\
         stuck : (a b : ℕ) → (k-sealed b).asks a\nstuck a b = omega arith\n\n\
         as-it-stands : One\nas-it-stands = omega arith\n\n\
         abbrev k-both : ℕ → Asks\nk-both b = record { asks = λ a. Dom (need ((b ≤ a) × (zero < suc a))) }\n\n\
         a_pair : (a b : ℕ) → b ≤ a → (k-both b).asks a\na_pair a b h = omega arith\n\n\
         on-a-variable : (c : Chk) → Dom c\non-a-variable c = omega arith\n\n\
         Hidden : ℕ → Chk\nHidden n = fine\n\n\
         further-in : (a : ℕ) → Dom (Hidden a)\nfurther-in a = omega arith\n\n\
         abbrev IsLess : Ordering → Type 0\nIsLess Ordering.lt = One\nIsLess Ordering.eq = One\nIsLess Ordering.gt = One\n\n\
         on-the-native : (a b : ℕ) → IsLess (compare a b)\non-the-native a b = omega arith\n";
    let text = format!("from Prim.Native.Nat use compare, Ordering\n\n{text}");
    let out = check("computes", &text);
    assert!(!out.contains("in `read`"), "{out}");
    assert!(
        out.contains("`omega` does not read the goal: it is the data type `One`. The goal is `(k-eq b).asks a`, which computes to `One`."),
        "{out}"
    );
    assert!(
        out.contains("`omega` does not read the goal: it is stuck on `Sealed`, which does not unfold here. If this module may unfold `Sealed`, name it on an `unfolding` line under the signature; if not, use a lemma about it. The goal is `(k-sealed b).asks a`, which computes to `Sealed a`."),
        "{out}"
    );
    // (a pair of statements is proved part by part)
    assert!(!out.contains("in `a_pair`"), "{out}");
    // A stuck eliminator is shown as the call that it came of: the head form is another term and the same print, and is not said twice.
    assert!(
        out.contains("it is stuck on the variable `c`. It computes once `c` is split into its cases. The goal is `Dom c`.")
            && !out.contains("which computes to `Dom c`"),
        "{out}"
    );
    // The abstract definition is named wherever in the spine it stands.
    assert!(
        out.contains("it is stuck on `Hidden`, which does not unfold here.")
            && out.contains("The goal is `Dom (Hidden a)`."),
        "{out}"
    );
    // A native operation unfolds nowhere: there a rule is the cure, and no `unfolding` line.
    assert!(
        out.contains("it is stuck on the native operation `compare`, which computes at literals alone. List a rule that says what the statement means: `omega lemma`. The goal is `IsLess (compare a b)`.")
            && !out.contains("unfolding compare"),
        "{out}"
    );
    // (a goal that is its own head form is printed once)
    assert!(
        out.contains("The goal is `One`.") && !out.contains("`One`, which computes to"),
        "{out}"
    );
}

/// A goal that is stuck on a definition of the module gets a trial run with it unfolded.
#[test]
fn a_shut_goal_gets_a_trial_run() {
    let text =
        "Below : ℕ → Type 0\nBelow a = a ≤ a + 1\n\nt : (a : ℕ) → Below a\nt a = omega arith\n";
    let out = check("shut-goal", text);
    assert!(out.contains("write the line `unfolding Below`"), "{out}");
}

/// Texts in the manner of Agda or Lean: each refusal names a cure, and the text that takes the cure is admitted over the libraries.
#[test]
fn a_newcomers_refusal_names_a_cure_that_is_admitted() {
    let uses = "from std.Path use refl, ap, sym, ◌∙◌, conn_and, path_j, PathP\nfrom std.List use List, ◌∷◌\nfrom std.Identity use id_to_path\nfrom std.Int use ℤ, pos, neg_ℤ
from std.Bool use Bool, cond\nfrom native.Nat use zero-add, suc-add\nfrom native.Numerals use unary_clauses\n
data V : ℕ → Type 0 where\n  nil : V zero\n  cons : {n : ℕ} → V n → V (suc n)\n\nf : ℕ → ℕ\nf n = n\n\n";
    let rows = [
        (
            "t : (n : ℕ) → V (#) → ℕ\nt n (cons v) = n",
            "n + 1",
            "write `suc n`",
            "suc n",
        ),
        (
            "t : (n : ℕ) {k : ℕ} → V k → Id _ k (n + 1) → ℕ\nt n (cons v) e = n\nt n nil e = #",
            "elim e [ ]",
            "`absurd grind`",
            "absurd grind",
        ),
        (
            "t : (n : ℕ) (l : List ℕ) → Id _ ((n + 1) ∷ l) (0 ∷ l) → ℕ\nt n l e = #",
            "elim e [ ]",
            "`id_to_path e`",
            "absurd (grind (id_to_path e))",
        ),
        (
            "t : (m n : ℕ) → V (m + n) → V (suc m + n)\nt m n v = #",
            "cons v",
            "`suc-add`",
            "simp (unary_clauses, zero-add, suc-add) (cons v)",
        ),
        (
            "t : (x y : ℕ) (p : x ≡ y) → PathP (λ i. x ≡ p i) refl p\nt x y p i j = #",
            "p (i ∧ j)",
            "`conn_and p i j`",
            "conn_and p i j",
        ),
        (
            "t : (x y : ℕ) → x ≡ y → y ≡ x\nt x y p = #",
            "J ℕ x (λ y _. y ≡ x) refl y p",
            "`path_j`",
            "path_j (λ y _. y ≡ x) refl p",
        ),
        (
            "data T (A : Type 0) : Type 0 where\n  a b : T A\n  p q : a ≡ b\n  t : #",
            "p ≡ q",
            "`(k i : 𝕀) → T … [",
            "(k i : 𝕀) → T A [ k = 0 ↦ p i | k = 1 ↦ q i | i = 0 ↦ a | i = 1 ↦ b ]",
        ),
        (
            "data T : Type 0 where\n  t : #",
            "IsProp T",
            "→ x ≡ y`",
            "(x y : T) → x ≡ y",
        ),
        ("t : ℤ\nt = #", "-5", "`neg_ℤ (pos 5)`", "neg_ℤ (pos 5)"),
        (
            "t : Bool → ℕ → ℕ → ℕ\nt c a b = #",
            "if c then a else b",
            "`cond c a b`",
            "cond c a b",
        ),
        (
            "t : (x y : ℕ) → x ≡ y → suc x ≡ suc x\nt x y p = #",
            "cong suc (trans p (symm p))",
            "`ap f p`",
            "ap suc (p ∙ sym p)",
        ),
        (
            "t : ℕ\nt = #",
            "let k : ℕ → ℕ\n      k x = x in k 0",
            "= λ x. e in t`",
            "let k : ℕ → ℕ = λ x. x in k 0",
        ),
        ("# : ℕ\n# = 0", "_", "give it a name", "t"),
        (
            "t : (n : ℕ) → f n ≡ n\n#",
            "t n = simp f",
            "`unfolding` line",
            "unfolding f\nt n = refl",
        ),
        (
            "t : (n : ℕ) → f n ≡ n\n#",
            "t n = rw f",
            "`unfolding` line",
            "unfolding f\nt n = refl",
        ),
        (
            "t : (n : ℕ) → f n ≡ n\n#",
            "t n = omega f",
            "`unfolding` line",
            "unfolding f\nt n = omega",
        ),
        (
            "#",
            "g : ℕ → ℕ\nh : ℕ → ℕ\ng zero = 0\ng (suc n) = h n\nh zero = 0\nh (suc n) = g n",
            "`mutual` block",
            "mutual\n  g : ℕ → ℕ\n  g zero = 0\n  g (suc n) = h n\n  h : ℕ → ℕ\n  h zero = 0\n  h (suc n) = g n",
        ),
    ];
    for (text, first, named, cured) in rows {
        let said = check("newcomer", &format!("{uses}{}\n", text.replace('#', first)));
        assert!(said.contains(named), "{first}: {said}");
        let said = check("newcomer", &format!("{uses}{}\n", text.replace('#', cured)));
        assert!(said.contains("admitted, 0 rejected"), "{cured}: {said}");
    }
}

/// A listed definition is told to go on an `unfolding` line only where that can serve: not a lemma, a native operation or an axiom, and not in a signature.
#[test]
fn a_line_is_advised_only_where_it_can_serve() {
    let before = "f : ℕ → ℕ\nf n = n\n\nle : (n : ℕ) → n ≤ n\nle n = omega\n\naxiom g : ℕ → ℕ\n\n";
    for text in [
        "t : (n : ℕ) → f n ≡ n\nt n = simp le",
        "t : (n : ℕ) → f n ≡ n\nt n = simp ◌+◌",
        "t : (n : ℕ) → g n ≡ n\nt n = rw g",
        "t : (λ (p : f 1 ≡ 1). ℕ) (simp f)\nt = 0",
    ] {
        let said = check("no-line", &format!("{before}{text}\n"));
        assert!(said.contains("RewriteNeedsPath"), "{said}");
        assert!(!said.contains("so that it computes"), "{said}");
    }
}

/// What the texts of the tests below begin with: Rattle's shapes, made up. A record of one field that states a bound; what an operation asks, behind a
/// projection that computes; a list of claims that computes to `Unit`, or to nested pairs; a callee's lifetimes.
const SHAPES: &str = "\
record Fits (b n : ℕ) : Type 0 where\n  fits : n < b\n\n\
record Asks : Type 1 where\n  asks : ℕ → Type 0\n\n\
abbrev k-add : ℕ → Asks\nk-add b = record { asks = λ a. Fits 100 (a + b) }\n\n\
abbrev AllOf : ℕ → ℕ → Type 0\nAllOf zero a = Unit {0}\nAllOf (suc n) a = (a ≤ a + n) × AllOf n a\n\n\
abbrev L : ℕ → Type 0\nL zero = Unit {0}\nL (suc n) = ℕ × L n\n\n\
abbrev Asked : (n : ℕ) → L n → ℕ → Type 0\nAsked n κs a = (a ≤ a + n) × AllOf 0 a\n\n\
record R : Type 0 where\n  m : ℕ\n  le : m ≤ 5\n\n";

/// `omega` fills in the `{u}` of the `let` above it at its first try, and may wait for the next argument all the same.
#[test]
fn a_call_waits_though_it_gave_a_unit_its_element() {
    let text = "\
record C (n k : ℕ) : Type 0 where\n  told : {u : Unit {0}} → (k ≡ n) × (k ≡ k)\n\n\
then : (m n j : ℕ) → m ≡ n → j ≡ m → ℕ\nthen m n j e p = m\n\n\
waits : (n k : ℕ) → C n k → ℕ\nwaits n k c = let t = c.told in then _ n _ (omega (arith, t.0)) t.1\n";
    let said = check("unit-waits", text);
    assert!(
        said.contains("3 declaration(s) admitted, 0 rejected"),
        "{said}"
    );
}

/// A goal that is a record, a pair or a function is proved part by part.
#[test]
fn a_goal_with_parts_is_proved_part_by_part() {
    let text = "\
a-record : (n : ℕ) → n < 10 → Fits 20 (n + 1)\na-record n h = omega arith\n\n\
behind-a-call : (a : ℕ) → a < 10 → (k-add 5).asks a\nbehind-a-call a h = omega arith\n\n\
a-pair-with-unit : (a b : ℕ) → a ≤ b → (a ≤ b + 1) × AllOf 0 a\na-pair-with-unit a b h = omega arith\n\n\
nested : (a : ℕ) → AllOf 3 a\nnested a = omega arith\n\n\
nothing-to-prove : Unit {0}\nnothing-to-prove = omega arith\n\n\
a-function : (a : ℕ) (κs : L 0) → Asked 0 κs a\na-function a = omega arith\n\n\
two-lifetimes : (a : ℕ) (κs : L 2) → Asked 2 κs a\ntwo-lifetimes a = omega arith\n\n\
an-implication : (a b : ℕ) → a ≤ b → a ≤ b + 1\nan-implication a b = omega arith\n\n\
every-binder : (a b : ℕ) → a ≤ b → a ≤ b + 1\nevery-binder = omega arith\n\n\
a-binders-field : (c : R) → c.m ≤ 6\na-binders-field = omega arith\n\n\
in-reach-under-a-binder : (c : R) (n : ℕ) → n ≤ c.m → n ≤ 5\nin-reach-under-a-binder c = omega arith\n\n\
listed-under-a-binder : (f : (n : ℕ) → n ≤ 7) (a c : ℕ) → c ≤ a → c ≤ 7\nlisted-under-a-binder f a = omega (arith, f a)\n\n\
an-iff : (a b : ℕ) → (a ≤ b) ↔ (a < b + 1)\nan-iff a b = omega arith\n\n\
owed : (a b : ℕ) → (a ≤ b → a ≤ b + 1) × (b < a → b + 1 ≤ a) × (a ≡ b → b ≤ a) × (a ≤ 3 → b ≤ 4 → a + b ≤ 7) × (a ≤ a)\nowed a b = omega arith\n\n\
a-negation-stays : (a b : ℕ) → a < b → (b ≤ a → ⊥) × (a ≢ b)\na-negation-stays a b h = omega arith\n\n\
not-not : (a b : ℕ) → a ≡ b → (a ≢ b → ⊥)\nnot-not a b h = omega arith\n\n\
a-binders-fields-kept : (c : R) → (c.m ≤ 6) × ((n : ℕ) → n + c.m ≤ n + 6)\na-binders-fields-kept = omega arith\n\n\
walked-again : (c : R) → (c.m ≤ 6) × ((d : R) → c.m + d.m ≤ 10)\nwalked-again = omega arith\n\n\
walked-once : (c : R) → ((n : ℕ) → c.m ≤ 5 + n) × (c.m ≤ 5)\nwalked-once c = omega arith\n";
    let out = check(
        "parts",
        &format!("from std.Logic use ◌↔◌\n\n{SHAPES}{text}"),
    );
    assert!(
        out.contains("26 declaration(s) admitted, 0 rejected"),
        "{out}"
    );
}

/// A later field's type is read at the proofs of the fields before it, whether it computes them away or keeps them in an atom.
#[test]
fn a_later_field_may_mention_an_earlier_proof() {
    let text = "\
abbrev Gone : (a : ℕ) → a ≤ a + 1 → ℕ\nGone a p = a + 2\n\n\
Kept : (a : ℕ) → a ≤ a + 1 → ℕ\nKept a p = a\n\n\
record D (a : ℕ) : Type 0 where\n  first : a ≤ a + 1\n  second : a ≤ Gone a first\n  third : Kept a first ≤ Kept a first + 1\n\n\
declared : (a : ℕ) → D a\ndeclared a = omega arith\n\n\
structural : (a : ℕ) → (p : a ≤ a + 1) × (Kept a p ≤ Kept a p + a)\nstructural a = omega arith\n";
    let out = check("dependent", text);
    assert!(
        out.contains("5 declaration(s) admitted, 0 rejected"),
        "{out}"
    );
}

/// A listed rule is tried at every part before the part is entered, under binders too, where its head is a term of the call's context.
#[test]
fn rules_at_the_parts_of_a_goal() {
    let text = "\
at-a-part : (P : ℕ → ℕ → Type 0) (out : (m n : ℕ) → m < n → P m n) (a b : ℕ) → a < b → P a b × (a ≤ b)\n\
at-a-part P out a b h = omega (arith, out)\n\n\
under-binders : (P : ℕ → ℕ → Type 0) (out : (m n : ℕ) → m < n → P m n) (into : (m n : ℕ) → P m n → m < n) (a b : ℕ) → P a b → (c : ℕ) → b < c → P a c\n\
under-binders P out into a b h = omega (arith, out, into)\n\n\
on-a-binder : (P : ℕ → ℕ → Type 0) (into : (m n : ℕ) → P m n → m < n) (a b : ℕ) → P a b → a ≤ b\n\
on-a-binder P into a b = omega (arith, into)\n\n\
on-a-binders-field : (P : ℕ → ℕ → Type 0) (into : (m n : ℕ) → P m n → m < n) (a b : ℕ) → ℕ × P a b → a ≤ b\n\
on-a-binders-field P into a b = omega (arith, into)\n\n\
Kept : (a : ℕ) → a ≤ a + 1 → ℕ\nKept a p = a\n\n\
at-a-part-that-mentions-a-proof : (P : ℕ → ℕ → Type 0) (out : (m n : ℕ) → m < n → P m n) (a : ℕ) → (p : a ≤ a + 1) × P (Kept a p) (Kept a p + 1)\n\
at-a-part-that-mentions-a-proof P out a = omega (arith, out)\n\n\
only-by-the-rule : (make : (n : ℕ) → n < 9 → Fits 5 n) (n : ℕ) → n < 9 → (n ≤ n) × Fits 5 n\n\
only-by-the-rule make n h = omega (arith, make)\n\n\
no-going-back : (make : (n : ℕ) → n < 3 → Fits 9 n) (n : ℕ) → n < 9 → (n ≤ n) × Fits 9 n\n\
no-going-back make n h = omega (arith, make)\n";
    let out = check("parts-rules", &format!("{SHAPES}{text}"));
    assert!(
        out.contains("14 declaration(s) admitted, 1 rejected"),
        "{out}"
    );
    // (the record would be proved by its field; the rule comes first, and what it has turned is not entered)
    assert!(out.contains("in `no-going-back`: `omega`: a listed rule or a hypothesis proves the part `.1` of the goal from `n < 3`, and that does not follow from what it read."), "{out}");
}

/// A statement that does not follow refuses the whole call: the refusal says which part it is, what the way to it means, and which of how many.
#[test]
fn the_part_that_fails_is_named() {
    let text = "\
second : (a b : ℕ) → a ≤ b → (a ≤ b) × (b ≤ a) × (a ≤ a)\nsecond a b h = omega arith\n\n\
in-a-record : (n : ℕ) → (n ≤ n) × Fits 20 n\nin-a-record n = omega arith\n\n\
under-a-binder : (f : ℕ → ℕ) (n : ℕ) → f n ≤ n\nunder-a-binder f = omega arith\n\n\
a-name-twice : (n : ℕ) → 0 < n → (n : ℕ) → n ≤ 0\na-name-twice n h = omega arith\n\n\
named-p : (p : ℕ) → p ≤ 0\nnamed-p = omega arith\n\n\
marked : («in» : ℕ) → record { «--x» : «in» ≤ 0 }\nmarked = omega arith\n\n\
not-counted : (f g : ℕ → ℕ) → f 0 ≤ 0\nnot-counted f = omega arith\n\n\
turned : (P : ℕ → ℕ → Type 0) (out : (m n : ℕ) → m < n → P m n) (a b : ℕ) → (a ≤ a) × P a b\nturned P out a b = omega (arith, out)\n\n\
an-arrow : (x y z : ℕ) → 7 * x + 5 * y ≡ 4 * z + 8 → (x ≤ x) × ⊥\nan-arrow x y z = omega arith\n\n\
Inv : ℕ → Type 0\nInv a = a ≤ 0\n\nInw : ℕ → Type 0\nInw a = a ≤ 0\n\n\
two-seals : (a : ℕ) → Inv a → Inw a → a ≤ 0\ntwo-seals a h = omega arith\n";
    let out = check("parts-fail", &format!("{SHAPES}{text}"));
    assert!(out.contains("10 rejected"), "{out}");
    for said in [
        "(what `(p «in»).«--x»` proves if `p` proves the goal)",
        "in `second`: `omega`: the part `.1` of the goal does not follow from what it read. All of that holds, and the part fails, at `b` = 1, `a` = 0. By \"the goal\" is meant that part, `b ≤ a` (what `p.1` proves if `p` proves the goal). It read 1 hypothesis about numbers.",
        "That part is statement 2 of the 3 that the whole goal comes to; those before it are proved.",
        "in `in-a-record`: `omega`: the part `.1.fits` of the goal does not follow from what it read. All of that holds, and the part fails, at `n` = 20. By \"the goal\" is meant that part, `n < 20` (what `p.1.fits` proves if `p` proves the goal).",
        "in `under-a-binder`: `omega`: the part `n` of the goal does not follow from what it read. All of that holds, and the part fails, at `f n` = 1, `n` = 0. By \"the goal\" is meant that part, `f n ≤ n` (what `p n` proves if `p` proves the goal).",
        "hand it over in the list, `omega h`; for one that mentions a binder of the goal's own, write the binder: `λ x. omega (h x)`",
        // (a binder whose name is written already is told apart, in the way as it is in the prints)
        "in `a-name-twice`: `omega`: the part `n'` of the goal does not follow from what it read. All of that holds, and the part fails, at `n'` = 1. By \"the goal\" is meant that part, `n' ≤ 0` (what `p n'` proves if `p` proves the goal).",
        // (the proof has a name that no step of the way has)
        "in `named-p`: `omega`: the part `p` of the goal does not follow from what it read. All of that holds, and the part fails, at `p` = 1. By \"the goal\" is meant that part, `p ≤ 0` (what `q p` proves if `q` proves the goal).",
        // (`f` is in reach; the goal's own binder `g` is not counted with it)
        "at `f 0` = 1. By \"the goal\" is meant that part, `f 0 ≤ 0` (what `p g` proves if `p` proves the goal). It read 0 hypotheses about numbers. It passed over 1 in reach that it does not read.",
        "in `turned`: `omega`: a listed rule or a hypothesis proves the part `.1` of the goal from `a < b`, and that does not follow",
        "By \"the goal\" is meant what the rule proves that part from. The part is what `p.1` proves if `p` proves the goal.",
        // (an arrow's binder has no name: the prints call it `x`, and here `x'`, since an `x` is in view)
        "in `an-arrow`: `omega`: the part `(p x').1` of the goal does not follow from what it read.",
        "By \"the goal\" is meant that part, `⊥` (what `(p x').1` proves if `p` proves the goal).",
        // (what the two walks could not look into is told together: the binder's, then what is in reach)
        "It could not look into what is stated by `Inw`, `Inv`, which do not unfold here.",
    ] {
        assert!(out.contains(said), "no {said:?} in:\n{out}");
    }
}

/// Every part is looked at before anything is solved. A part that is not read refuses the call. What it is and what to do stand first, in words; then the
/// way to it, the part, and what it computes to.
#[test]
fn a_part_that_is_not_read_is_named() {
    let other = "from Prim.Native.Nat use ℕ, ◌≤◌\n\n\
                 pub record Q (n : ℕ) : Type 0 where\n  pub shown : n ≤ 5\n  hid : n ≤ 3\n\n\
                 pub Shut : ℕ → Type 0\nShut n = n ≤ n\n";
    let text = "from scratch.Other use Q, Shut\n\n\
whole-private : Q 2\nwhole-private = omega arith\n\n\
sealed-elsewhere : (n : ℕ) → Shut n\nsealed-elsewhere n = omega arith\n\n\
looked-at-first : (a b : ℕ) → (b ≤ a) × ℕ\nlooked-at-first a b = omega arith\n\n\
Inv : ℕ → Type 0\nInv a = a ≤ a\n\n\
sealed-first : (a : ℕ) → Inv a × (a ≤ a)\nsealed-first a = omega arith\n\n\
G : (a : ℕ) → a ≤ a → Type 0\nG a p = a ≤ a\n\n\
mentions-a-proof : (a : ℕ) → (x : a ≤ a) × G a x\nmentions-a-proof a = omega arith\n\n\
private : (a : ℕ) → (a ≤ a) × Q 2\nprivate a = omega arith\n\n\
another-path : (f : ℕ → ℕ) (κs : Unit {0}) → f ≡ f\nanother-path f = omega arith\n\n\
a-universe : Type 1\na-universe = omega arith\n\n\
on-a-binder : (P : ℕ → Type 0) (n : ℕ) → P n\non-a-binder = omega arith\n\n\
record Wrap : Type 0 where\n  le : 0 ≤ 1\n  held : ℕ\n\n\
in-a-record : Wrap\nin-a-record = omega arith\n\n\
of-three : (a : ℕ) → (a ≤ a) × ℕ × (a ≤ a)\nof-three a = omega arith\n";
    let out = check_beside("parts-unread", Some(other), text);
    assert!(out.contains("11 rejected"), "{out}");
    for said in [
        "in `looked-at-first`: `omega` does not read the part `.1` of the goal: it is the data type `ℕ`. Write the record or the λ yourself, with `omega` at the parts that it reads. That part (what `p.1` proves if `p` proves the goal, a pair) is `ℕ`. `omega` proves `a ≤ b`,",
        "a record, a pair or a function whose every part is one of these, and a `⊎` of which a side holds",
        "`omega` does not read the part `.0` of the goal: it is stuck on `Inv`, which does not unfold here. If this module may unfold `Inv`, name it on an `unfolding` line under the signature; if not, use a lemma about it. That part (what `p.0` proves if `p` proves the goal, a pair) is `Inv a`.",
        "it is stuck on `G`, which does not unfold here.",
        "is `G a proof0`, where `proof0` stands for a proof of the part `.0`.",
        "`omega` does not read the part `.1` of the goal: it is the record `Q`, whose field `hid` is private to another module: no proof of it can be written here. Prove it by a lemma of the module that declares the record. That part",
        "in `whole-private`: `omega` does not read the goal: it is the record `Q`, whose field `hid` is private to another module",
        "in `sealed-elsewhere`: `omega` does not read the goal: it is stuck on `Shut`, which does not unfold here. If this module may unfold `Shut`,",
        "`omega` does not read the part `κs` of the goal: it is a path with its ends in `ℕ → ℕ`, and not between native numbers.",
        "That part (what `p κs` proves if `p` proves the goal, a function) is `f ≡ f`.",
        "in `a-universe`: `omega` does not read the goal: it is a universe. The goal is `Type 1`.",
        // (a function has no cases to be split into)
        "`omega` does not read the part `P n` of the goal: it is stuck on the variable `P`. Write the record or the λ yourself, with `omega` at the parts that it reads. That part",
        "That part (what `p.held` proves if `p` proves the goal, the record `Wrap`) is `ℕ`.",
        "That part (what `p.1` proves if `p` proves the goal, a product of 3 types) is `ℕ`.",
    ] {
        assert!(out.contains(said), "no {said:?} in:\n{out}");
    }
    assert!(!out.contains("Internal"), "{out}");
}

/// A goal, and a listed lemma's premise or result, may have parts in any number and at any depth.
#[test]
fn parts_in_any_number_and_at_any_depth() {
    let binders: String = (0..100).map(|i| format!(" n{i}")).collect();
    let text = format!(
        "{SHAPES}wide : (a : ℕ) → {}\nwide a = omega arith\n\n\
         deep : ({binders} : ℕ) → n0 ≤ n0\ndeep = omega arith\n\n\
         nested : (a : ℕ) → AllOf 100 a\nnested a = omega arith\n\n\
         searched : (a : ℕ) → AllOf 100 a\nsearched a = search arith\n\n\
         abbrev Far : ℕ → ℕ → Type 0\nFar zero a = a ≤ 3\nFar (suc n) a = (a ≤ a) × Far n a\n\n\
         axiom P : ℕ → Type 0\naxiom f : ℕ → ℕ\n\
         axiom out : (a : ℕ) → P a → Far 20 a\naxiom into : (a : ℕ) → Far 20 a → P a\n\
         axiom at_f : (a : ℕ) → Far 20 (f a)\naxiom given : (a : ℕ) → Far 20 a → f a ≤ 1\n\n\
         forward : (a : ℕ) → P a → a ≤ 4\nforward a p = omega (arith, out)\n\n\
         backward : (a : ℕ) → a ≤ 2 → P a\nbackward a h = omega (arith, into)\n\n\
         a-result : (a : ℕ) → f a ≤ 4\na-result a = omega (arith, at_f)\n\n\
         a-premise : (a : ℕ) → a ≤ 2 → f a ≤ 4\na-premise a h = omega (arith, given)\n",
        vec!["(a ≤ a)"; 200].join(" × "),
    );
    let out = check("parts-many", &text);
    assert!(out.contains(" admitted, 0 rejected"), "{out}");
}

/// A goal or a lemma that computes to pairs without number is given up in words, so that `first_of` goes on.
#[test]
fn parts_without_number_are_given_up() {
    let text = "abbrev Twice : ℕ → ℕ → Type 0\nTwice zero a = a ≤ a\nTwice (suc n) a = Twice n a × Twice n a\n\n\
                axiom f : ℕ → ℕ\naxiom all : (n a : ℕ) → Twice n a\naxiom given : (a : ℕ) → Twice 30 a → f a ≤ 3\naxiom small : (a : ℕ) → f a ≤ 4\n\n\
                t : (a : ℕ) → Twice 30 a\nt a = omega arith\n\n\
                u : (a : ℕ) → Twice 30 a\nu a = first_of (omega arith, search all)\n\n\
                v : (a : ℕ) → f a ≤ 4\nv a = first_of (omega (arith, given), search small)\n";
    let out = check("parts-endless", text);
    let said = "in `t`: `omega` stopped at a bound of its own: for a goal of more than 64 parts it takes at most 3000000 steps.";
    assert!(out.contains(said), "{out}");
    assert!(out.contains(" admitted, 1 rejected"), "{out}");
}

/// Where the call's ceiling in steps is met while a part is solved, the refusal names that part.
#[test]
fn a_call_that_breaks_off_names_the_part() {
    let text = format!(
        "data U : Type 0 where\n  z : U\n  s : U → U\n\n\
         abbrev dbl : U → U\ndbl z = z\ndbl (s n) = s (s (dbl n))\n\n\
         abbrev many : U\nmany = {}s z{}\n\n\
         abbrev spin : U → ℕ\nspin z = zero\nspin (s n) = spin n\n\n\
         slow : (a : ℕ) → (a ≤ a) × (spin many ≤ a)\nslow a = omega arith\n",
        "dbl (".repeat(27),
        ")".repeat(27)
    );
    let out = check("parts-ceiling", &text);
    assert!(out.contains("`omega` broke off"), "{out}");
    assert!(out.contains("It stopped while deciding whether the part `.1` of the goal follows from the hypotheses by linear arithmetic (`omega`)."), "{out}");
}

/// Cost guard. An atom may be dear to bring to its head form: here each takes some 2,000 steps. A call reads each hypothesis up to
/// four times, and at each reading it evaluated an atom's term afresh, twice, and computed its head form each time. What a call has read back
/// and evaluated is kept for the call now.
#[test]
fn an_atoms_head_form_is_not_computed_anew_at_each_reading() {
    let w = |x: &str| format!("walk 700 (f {x})");
    let (a, b, c, d) = (w("a"), w("b"), w("c"), w("d"));
    let text = format!(
        "-- it takes some steps for each unit of its first argument, and then is its second\n\
         abbrev walk : ℕ → ℕ → ℕ\nwalk zero x = x\nwalk (suc n) x = walk n x\n\n\
         record Facts (f : ℕ → ℕ) (a b c d : ℕ) : Type 0 where\n  ab : {a} ≤ {b}\n  bc : {b} ≤ {c}\n  cd : {c} + 1 ≤ {d}\n\n\
         first-try : (f : ℕ → ℕ) (a b c d : ℕ) → {a} ≤ {b} → {b} ≤ {c} → {c} + 1 ≤ {d} → {a} < {d}\n\
         first-try f a b c d h₁ h₂ h₃ = omega arith\n\n\
         second-try : (f : ℕ → ℕ) (a b c d : ℕ) → Facts f a b c d → {a} < {d}\nsecond-try f a b c d h = omega arith\n\n\
         fails : (f : ℕ → ℕ) (a b c d : ℕ) → Facts f a b c d → {d} < {a}\nfails f a b c d h = omega arith\n\n\
         axiom Below : ℕ → ℕ → Type 0\naxiom below : (m n : ℕ) → Below m n → m ≤ n\n\n\
         by-a-rule : (f : ℕ → ℕ) (a b c : ℕ) → Below ({a}) ({b}) → Below ({b}) ({c}) → {a} ≤ {c}\nby-a-rule f a b c h₁ h₂ = omega (arith, below)\n"
    );
    let out = run("report", "dear-atoms", None, &text);
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a report");
    let of = |name: &str| {
        let all = report["declarations"].as_array().expect("declarations");
        let d = (all.iter().find(|d| d["name"] == name)).unwrap_or_else(|| panic!("no {name}"));
        let steps = d["steps"]["elaboration"].as_u64().expect("steps");
        (d["status"].as_str().expect("a status").to_string(), steps)
    };
    // measured: 11,939; 11,853; 11,769; 9,073. With each copy of an atom computed anew: 26,015; 25,946; 25,936; 17,622.
    for (name, status, bound) in [
        ("first-try", "admitted", 15_000),
        ("second-try", "admitted", 15_000),
        ("fails", "rejected", 15_000),
        ("by-a-rule", "admitted", 12_000),
    ] {
        let (is, steps) = of(name);
        assert_eq!(is, status, "{name}");
        assert!(
            steps <= bound,
            "`{name}` took {steps} elaboration steps (bound {bound}): `omega` probably computes an atom's head form anew at each reading"
        );
    }
}

/// Each atom was compared by conversion with every atom that is stuck on the same variable, and an atom stuck on an axiom with every atom that is stuck
/// neither on a variable nor on an abstract definition: with some hundreds of atoms `v 0`, `v 1`, … that was the square of their number. Atoms that differ in an argument
/// which is a literal are told apart at sight now.
#[test]
fn atoms_that_differ_in_a_literal_are_not_compared() {
    let facts = |v: &str| -> String {
        (0..150)
            .map(|i| format!("({v} {i} ≤ {v} {}) → ", i + 1))
            .collect()
    };
    let hs: String = (0..150).map(|i| format!(" h{i}")).collect();
    let text = format!(
        "axiom v : ℕ → ℕ\n\n\
         on-an-axiom : {}v 151 ≤ v 0\non-an-axiom{hs} = omega arith\n\n\
         on-a-variable : (f : ℕ → ℕ) → {}f 151 ≤ f 0\non-a-variable f{hs} = omega arith\n\n\
         proved : (f : ℕ → ℕ) → {}f 149 ≤ f 150\nproved f{hs} = omega arith\n",
        facts("v"),
        facts("f"),
        facts("f"),
    );
    let out = run("report", "many-atoms", None, &text);
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a report");
    // (with each pair compared it is four times as much and more)
    for (name, status, bound) in [
        ("on-an-axiom", "rejected", 60_000),
        ("on-a-variable", "rejected", 60_000),
        ("proved", "admitted", 40_000),
    ] {
        let all = report["declarations"].as_array().expect("declarations");
        let d = (all.iter().find(|d| d["name"] == name)).unwrap_or_else(|| panic!("no {name}"));
        let steps = d["steps"]["elaboration"].as_u64().expect("steps");
        assert_eq!(d["status"].as_str(), Some(status), "{name}");
        assert!(
            steps <= bound,
            "`{name}` took {steps} elaboration steps (bound {bound}): `omega` probably compares atoms that a literal tells apart"
        );
    }
}

/// A monomial is a term of `omega`'s own writing. It was written anew at each reading, and so compared anew with every other product. Here the hypotheses are read for each premise of the lemma.
#[test]
fn a_monomial_is_not_compared_anew_at_each_reading() {
    let each = |f: &dyn Fn(u32) -> String| (0..12).map(f).collect::<String>();
    let text = format!(
        "t : (f g : ℕ → ℕ) (small : (n : ℕ) → n ≤ 3 → f n ≤ n) ({}: ℕ) → {}f x0 ≤ 5\nt f g small {}= omega (arith, small)\n",
        each(&|i| format!("x{i} ")),
        each(&|i| format!("g x{i} * g x{} ≤ f x{i} → ", (i + 1) % 12)),
        each(&|i| format!("x{i} ")) + &each(&|i| format!("h{i} ")),
    );
    let out = run("report", "monomials", None, &text);
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a report");
    let t = &report["declarations"][0];
    let steps = t["steps"]["elaboration"].as_u64().expect("steps");
    assert_eq!(t["status"].as_str(), Some("rejected"));
    // (measured: 52,732; compared anew, 148,366)
    assert!(steps <= 80_000, "{steps}");
}

/// To tell atoms apart nothing is computed: an argument is looked at as it stands. Here it would take some two million steps to compute, in a hypothesis that has nothing to
/// do with the goal, and whose atom is compared with no other.
#[test]
fn an_atoms_argument_is_not_computed() {
    let out = run(
        "report",
        "dear-argument",
        None,
        "abbrev tree : ℕ → ℕ → ℕ\ntree zero k = k\ntree (suc n) k = tree n (2 * k) + tree n (2 * k + 1)\n\n\
         irrelevant : (f : ℕ → ℕ) (a : ℕ) → f (tree 16 1) ≤ 3 → a ≤ a\nirrelevant f a h = omega arith\n",
    );
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a report");
    let all = report["declarations"].as_array().expect("declarations");
    let d = (all.iter().find(|d| d["name"] == "irrelevant")).expect("irrelevant");
    let steps = d["steps"]["elaboration"].as_u64().expect("steps");
    assert_eq!(d["status"].as_str(), Some("admitted"));
    // measured: 139; with the argument computed, 2,097,366
    assert!(
        steps <= 1_000,
        "`irrelevant` took {steps} elaboration steps (bound 1,000): `omega` probably computes an atom's argument"
    );
}

/// `length (drop 1048576 m)` is stuck on `m`, and both its read-back and a comparison of two values of it that were made apart go a layer down for each unit of the numeral.
/// Neither the call nor the kernel is to pay for that.
#[test]
fn an_atom_that_is_long_inside_costs_no_more_than_a_variable() {
    let out = run(
        "report",
        "long-inside",
        None,
        "from std.List use List, [], ◌∷◌\n\n\
         abbrev drop : ℕ → List ℕ → List ℕ\ndrop zero xs = xs\ndrop (suc n) [] = []\ndrop (suc n) (x ∷ xs) = drop n xs\n\n\
         abbrev length : List ℕ → ℕ\nlength [] = zero\nlength (x ∷ xs) = suc (length xs)\n\n\
         in-reach : (m : List ℕ) (n : ℕ) → length (drop 1048576 m) ≤ 7 → n ≤ 5 → n ≤ 6\nin-reach m n far near = omega arith\n\n\
         used : (m : List ℕ) → length (drop 1048576 m) ≤ 5 → length (drop 1048576 m) ≤ 6\nused m h = omega arith\n\n\
         abbrev more : List ℕ → ℕ\nmore m = suc (length (drop 1048576 m))\n\n\
         under-a-top-that-is-read : (m : List ℕ) (n : ℕ) → more m ≤ n → 1 ≤ n\nunder-a-top-that-is-read m n h = omega arith\n\n\
         under-an-operation : (m : List ℕ) (n : ℕ) → n ≤ length (drop 1048576 m) - 3 → n ≤ length (drop 1048576 m)\nunder-an-operation m n h = omega arith\n\n\
         apart : (m : List ℕ) → length (drop 1048576 m) ≢ 0 → 1 ≤ length (drop 1048576 m)\napart m h = omega arith\n\n\
         record Place : Type 0 where\n  mem : List ℕ\n  far : length (drop 1048576 mem) ≤ 7\n  n : ℕ\n  near : n ≤ 5\n\n\
         beside-a-field : (c : Place) → c.n ≤ 6\nbeside-a-field c = search (arith)\n\n\
         the-field-itself : (c : Place) → length (drop 1048576 c.mem) ≤ 8\nthe-field-itself c = search (arith)\n",
    );
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a report");
    // (The bounds are wide: before, each of these met a limit or took millions of steps.)
    for name in [
        "in-reach",
        "used",
        "under-a-top-that-is-read",
        "under-an-operation",
        "apart",
        "beside-a-field",
        "the-field-itself",
    ] {
        let all = report["declarations"].as_array().expect("declarations");
        let d = (all.iter().find(|d| d["name"] == name)).unwrap_or_else(|| panic!("no {name}"));
        let steps = |of: &str| d["steps"][of].as_u64().expect("steps");
        assert_eq!(d["status"].as_str(), Some("admitted"), "{name}");
        assert!(
            steps("elaboration") <= 5_000 && steps("kernel") <= 10_000,
            "`{name}` took {} elaboration steps and {} of the kernel's (bounds 5,000 and 10,000)",
            steps("elaboration"),
            steps("kernel")
        );
    }
}

/// Atoms that are calls of operations: one that computes to its own argument, some beside a hypothesis that meets a bound, one that is named
/// twice at each of many levels, and a product of atoms that are long inside.
#[test]
fn atoms_that_are_operations_cost_the_kernel_little() {
    let atoms: Vec<String> = (0..70).map(|i| format!("a{i}")).collect();
    let (names, sum) = (atoms.join(" "), atoms[2..].join(" + "));
    let deep = (0..18).fold("x".to_string(), |inner, _| format!("d ({inner})"));
    let out = run(
        "report",
        "forms",
        None,
        &format!(
            "from std.List use List, [], ◌∷◌\nfrom Prim.Native.Nat use pred\n\n\
             itself : (a : ℕ) → pred (suc a) ≡ a\nitself a = omega arith\n\n\
             itself-by-search : (a : ℕ) → pred (suc a) ≤ a + 1\nitself-by-search a = search (arith)\n\n\
             by_clauses : (m : ℕ) → pred m ≤ m\nby_clauses zero = omega arith\nby_clauses (suc n) = omega arith\n\n\
             twice-at-a-numeral : pred (pred 1) ≤ 0\ntwice-at-a-numeral = omega arith\n\n\
             left-out : (c d e f {names} : ℕ) → c + d + e + f ≤ 5 → (a0 - a1) + {sum} ≤ c → c ≤ 5\nleft-out c d e f {names} h₁ h₂ = omega arith\n\n\
             left-out-pred : (c d {names} : ℕ) → c + d ≤ 5 → pred a0 + a1 + {sum} ≤ c → c ≤ 5\nleft-out-pred c d {names} h₁ h₂ = omega arith\n\n\
             abbrev d : ℕ → ℕ\nd a = pred a + pred a\n\n\
             named-often : (x : ℕ) → {deep} ≤ 5 → {deep} ≤ 6\nnamed-often x h = omega arith\n\n\
             abbrev drop : ℕ → List ℕ → List ℕ\ndrop zero xs = xs\ndrop (suc n) [] = []\ndrop (suc n) (x ∷ xs) = drop n xs\n\n\
             abbrev length : List ℕ → ℕ\nlength [] = zero\nlength (x ∷ xs) = suc (length xs)\n\n\
             a-product : (m : List ℕ) (y : ℕ) → length (drop 1048576 m) * y ≡ y * length (drop 1048576 m)\na-product m y = omega arith\n"
        ),
    );
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a report");
    for name in [
        "itself",
        "itself-by-search",
        "by_clauses",
        "twice-at-a-numeral",
        "left-out",
        "left-out-pred",
        "named-often",
        "a-product",
    ] {
        let all = report["declarations"].as_array().expect("declarations");
        let d = (all.iter().find(|d| d["name"] == name)).unwrap_or_else(|| panic!("no {name}"));
        assert_eq!(
            d["status"].as_str(),
            Some("admitted"),
            "{name}: {}",
            d["errors"]
        );
        let kernel = d["steps"]["kernel"].as_u64().expect("steps");
        assert!(
            kernel <= 40_000,
            "`{name}` took {kernel} of the kernel's steps"
        );
    }
}

/// What tells atoms apart at sight never parts two that convert: a literal and a constructor over one, a literal and what computes to it, an argument that is
/// a function written in two ways. And it parts what does not convert: two literals, a literal and a variable.
#[test]
fn atoms_that_convert_are_one_atom() {
    let out = check(
        "one-atom",
        "axiom v : ℕ → ℕ\naxiom w : (ℕ → ℕ) → ℕ → ℕ\n\n\
         con : (f : ℕ → ℕ) → f 5 ≤ f (suc 4)\ncon f = omega arith\n\n\
         con-on-an-axiom : v 5 ≤ v (suc 4)\ncon-on-an-axiom = omega arith\n\n\
         computed : (f : ℕ → ℕ) → f 5 ≤ f (2 + 3)\ncomputed f = omega arith\n\n\
         open-con : (f : ℕ → ℕ) (a : ℕ) → f (suc a) ≤ f (a + 1)\nopen-con f a = omega arith\n\n\
         eta : w (λ x. v x) 5 ≤ w v 5\neta = omega arith\n\n\
         second-of-two : (g : ℕ → ℕ → ℕ) (a : ℕ) → g a 5 ≤ g a (suc 4)\nsecond-of-two g a = omega arith\n",
    );
    assert!(out.contains("admitted") && !out.contains("error"), "{out}");
    for (tag, text, said) in [
        (
            "two-literals",
            "t : (f : ℕ → ℕ) → f 5 ≤ f 6\nt f = omega arith\n",
            "`f 5` = 1, `f 6` = 0",
        ),
        (
            "a-literal-and-a-variable",
            "t : (f : ℕ → ℕ) (a : ℕ) → f 5 ≤ f a\nt f a = omega arith\n",
            "`f 5` = 1, `f a` = 0",
        ),
        (
            "places",
            "t : (g : ℕ → ℕ → ℕ) (a : ℕ) → g a 5 ≤ g 5 a\nt g a = omega arith\n",
            "`g a 5` = 1, `g 5 a` = 0",
        ),
    ] {
        let out = check(tag, text);
        assert!(out.contains(said), "{tag}: {out}");
    }
}

/// `omega` stays linear in its atoms: of a monomial it knows only that it is at least 0. The values that a refusal shows are those of the
/// products that the text has. The monomials that the reading writes for itself, `a * (b * 1)`, are not shown.
#[test]
fn of_a_product_nothing_is_known_but_what_it_multiplies_out_to() {
    let out = check(
        "products",
        "not-linear : (a b : ℕ) → a * b ≤ a\nnot-linear a b = omega arith\n\n\
         either-way : (a b : ℕ) → a * b < b * a\neither-way a b = omega arith\n",
    );
    assert!(out.contains("2 rejected"), "{out}");
    for said in [
        "in `not-linear`: `omega`: the goal does not follow from what it read. All of that holds, and the goal fails, at `a` = 0, `b` = 0, `a * b` = 1.",
        "in `either-way`: `omega`: the goal does not follow from what it read. All of that holds, and the goal fails, at `a` = 0, `b` = 0, `a * b` = 0, `b * a` = 0.",
    ] {
        assert!(out.contains(said), "no {said:?} in:\n{out}");
    }
    assert!(!out.contains("* 1)"), "{out}");
}

/// Where the attempt with the products multiplied out stops at a bound of its own, `omega` goes on past it. For `search` the refusal is that of the attempt before it, and says so.
#[test]
fn the_attempt_with_the_products_multiplied_out_stops_in_words() {
    let sum = |x: &str| {
        (1..=8)
            .map(|n| format!("{x}{n}"))
            .collect::<Vec<_>>()
            .join(" + ")
    };
    let names = |x: &str| {
        (1..=8)
            .map(|n| format!("{x}{n}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let (a, b) = (sum("a"), sum("b"));
    let out = check(
        "wide",
        &format!(
            "wide : ({0} {1} : ℕ) → ({a}) * ({b}) ≡ ({b}) * ({a})\nwide = omega arith\n\nless : ({0} {1} : ℕ) → ({a}) * ({b}) < a1\nless {0} {1} = search arith\n",
            names("a"),
            names("b"),
        ),
    );
    assert!(out.contains("1 rejected"), "{out}");
    assert!(
        out.contains(
            "`omega` also tried with the products multiplied out, and stopped at a bound of its own"
        ),
        "{out}"
    );
}

#[test]
fn two_refusals_name_their_bounds() {
    let power = |first: &str| format!("({first}){}", " * (a + b)".repeat(6));
    let out = check(
        "bounds",
        &format!(
            "wide : (a b : ℕ) → {} ≡ {}\nwide a b = omega arith\n\ndeep : (P : ℕ → Type 0) → ((n : ℕ) → P n → P (suc n)) → P 0 → P 6\ndeep P step base = search\n\nby-refl : (s : ℕ) (Q : Type 0) → ((x : ℕ) → suc s ≡ suc x → Q) → Q\nby-refl s Q h = search fits 5\n",
            power("a + b"),
            power("b + a"),
        ),
    );
    for words in [
        "more than 64 monomials was not multiplied out",
        "It stopped 5 lemmas deep",
        "It stopped when its count of 5 was spent",
    ] {
        assert!(out.contains(words), "{out}");
    }
}

const SUMS: &str = "\
data T : ℕ → Type 0 where
  t : T 1

axiom is-one : (n : ℕ) → T n → n ≡ 1

";

/// A sum is taken apart where each case says something that is read, also through a rule, and for `search`. What does not follow in one case is refused.
#[test]
fn a_sum_is_taken_apart_and_each_case_must_give_the_goal() {
    let out = check(
        "sums",
        &format!(
            "from std.Logic use ◌⊎◌\nfrom Prim.Native.Nat use ◌%◌\n\n{SUMS}\
             by-a-rule : (a : ℕ) → T a ⊎ (a ≡ 2) → a ≤ 2\nby-a-rule a h = omega (arith, is-one)\n\n\
             by-search : (a : ℕ) → (a ≡ 1) ⊎ (a ≡ 2) → a ≤ 2\nby-search a h = search arith\n\n\
             one-case : (a : ℕ) → (a ≡ 3) ⊎ (a ≡ 7) → a ≡ 3\none-case a h = omega arith\n\n\
             unread : (A : Type 0) (a : ℕ) → A ⊎ (a ≡ 4) → a ≡ 4\nunread A a h = omega arith\n\n\
             listed : (A : Type 0) (a : ℕ) → A ⊎ (a ≡ 4) → a ≡ 4\nlisted A a h = omega (arith, h)\n\n\
             record Of (a : ℕ) (p : a ≤ 3) : Type 0 where\n  is : a ≡ 2\n\n\
             record Both (a : ℕ) : Type 0 where\n  p : a ≤ 3\n  of : Of a p\n\n\
             inside : (a : ℕ) → (a ≡ 1) ⊎ Both a → a ≤ 2\ninside a h = omega arith\n\n\
             by-zero : (i p : ℕ) → i % p < p\nby-zero i p = omega arith\n"
        ),
    );
    assert!(out.contains("4 rejected"), "{out}");
    for said in [
        "in `one-case`: `omega`: the goal does not follow from what it read. All of that holds, and the goal fails, at `a` = 7. It read 1 hypothesis about numbers, and split 1 time(s)",
        "It read 0 hypotheses about numbers. It passed over 2 in reach that it does not read.",
        "in `listed`: `omega` does not read the entry `h`",
        "in `by-zero`: `omega`: the goal does not follow from what it read. All of that holds, and the goal fails, at `p` = 0,",
    ] {
        assert!(out.contains(said), "no {said:?} in:\n{out}");
    }
}

/// The three tactics take their theorems from the session: the list need not name them, and may.
#[test]
fn a_call_needs_no_set() {
    let out = check(
        "no-set",
        "axiom f : ℕ → ℕ

axiom grows : (x : ℕ) → x ≤ f x

ruleset both = (arith, grows)

bare : (a b : ℕ) → a ≤ b → a < b + 1
bare a b h = omega

a_fact : (a : ℕ) → a < f a + 1
a_fact a = omega (grows a)

a_part : (a : ℕ) → a ≤ a
a_part a = omega (◌+◌, ◌*◌)

a_lemma : (a : ℕ) → a < f a + 1
a_lemma a = grind grows

in_a_set : (a : ℕ) → a < f a + 1
in_a_set a = grind both

in_a_row : (a : ℕ) → a < f a + 1
in_a_row a = first_of (grind_qf steps 5000, grind grows)

not_for_search : (a : ℕ) → a ≤ a + 2
not_for_search a = search
",
    );
    assert!(
        out.contains("1 rejected") && out.contains("in `not_for_search`"),
        "{out}"
    );
}

/// A term that a host hands over has the set if the host states the set's module, or a line of the term's scope names that module or the one above. Else the refusal holds the line as data.
#[test]
fn a_hosts_term_has_the_set_by_a_line_or_a_stated_import() {
    use antt_elab::message::Part;
    use antt_elab::names::{Name, NameTable, branded};
    use antt_elab::session::entry::{Entry, GuestScope, ImportLine};
    use antt_elab::session::{CheckOptions, NoModules};
    use antt_elab::span::Span;
    let stating = |call: &'static str, line: &'static str, stated: &'static [&str]| {
        antt_terms::with_large_stack(move |stack| {
            let nat = antt_terms::native::NativeRegistry::new(antt_native::ALL).select("nat");
            let opts = CheckOptions {
                natives: nat.expect("nat is offered"),
                ..CheckOptions::on(stack)
            };
            let parts = [
                "x",
                "(a : ℕ) → a ≤ a + 1",
                "Prim.Native.Nat.{ℕ, ◌+◌, ◌≤◌}",
                call,
                line,
            ];
            let src = parts.join(" ");
            let mut from = 0;
            let [x, ty, its_line, call, line] = parts.map(|part| {
                from += part.len() + 1;
                Span::new(from - part.len() - 1, from - 1)
            });
            let lines = Vec::from_iter(stated.iter().map(|it| ImportLine::new(*it, its_line)));
            branded(|brand| {
                let under = |line| GuestScope {
                    uses: antt_elab::plugin::use_tree_at(&src, line, stack).expect("a tree"),
                    ..GuestScope::default()
                };
                let mut entry = Entry::open("Host", &lines, &mut NoModules, opts).expect("opens");
                let mut names = NameTable::new(&src, brand);
                let mut g = entry.builder().group(&[], &[]);
                let ty = entry.term(&mut names, &mut g, ty, &under(its_line));
                let body = entry.term(&mut names, &mut g, call, &under(line));
                g.clause(
                    antt_elab::build::Lhs::Alias,
                    body.expect("read"),
                    Vec::new(),
                    x,
                );
                let f = names.name(&Name::read("x").expect("a name"), x);
                let built = g.function(f.expect("x"), ty.expect("read"));
                let reports = entry.submit(&names, &built.expect("closes")).reports;
                let spelled = |part: &Part| match part {
                    Part::Import(it) => Some(format!("LINE {}.{}", it.module, it.names.join(" "))),
                    _ => None,
                };
                let errors = reports.iter().flat_map(|it| &it.errors);
                (errors.flat_map(|e| e.lines_spelling(0, &spelled)))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
        })
    };
    let said = |call, line| stating(call, line, &["Prim.Native.Nat"]);
    for call in ["omega", "grind", "grind_qf"] {
        let both = &["Prim.Native.Nat", "Prim.Native.Nat.Arith"];
        assert_eq!(stating(call, "Prim.{Unit}", both), "", "{call}");
        let refused = said(call, "Prim.{Unit}");
        assert!(
            refused.contains("add `LINE Prim.Native.Nat.Arith.arith`"),
            "{refused}"
        );
        assert_eq!(said(call, "Prim.Native.Nat.Arith.{arith}"), "", "{call}");
        assert_eq!(said(call, "Prim.Native.Nat.{ℕ}"), "", "{call}");
    }
}

/// A call that a host built without the set is printed, though a text's call has the set. One that has a set which no text gives it is left out.
#[test]
fn a_built_call_without_the_set_is_printed() {
    use antt_elab::build::{Lhs, Node};
    use antt_elab::names::{Name, NameTable};
    use antt_elab::plugin::{
        Bracket, BuiltImport, BuiltModule, Filling, Plugin, PluginModule, Plugins, Refusal, Scope,
        WithPlugins,
    };
    use antt_elab::session::{CheckOptions, Child, NoModules, print_modules};
    use antt_elab::span::{Handle, Span};
    struct Gen;
    impl Plugin for Gen {
        fn root(&self) -> &str {
            "Gen"
        }
        fn describe(&self) -> String {
            "builds calls of tactics".into()
        }
        fn children(&self, name: &str) -> Option<Vec<Child>> {
            Some(Child::among(["Gen.M"], name))
        }
        fn module(&self, _: &str) -> Result<PluginModule, String> {
            let imports = vec![BuiltImport::new("Prim.Native.Nat.Arith", Handle(0))];
            Ok(PluginModule {
                built: Some(BuiltModule {
                    imports,
                    ..Default::default()
                }),
                syntax: Vec::new(),
                identity: String::new(),
                keeps_its_imports: false,
            })
        }
        fn build(&self, at: &Bracket<'_>, _: &mut Scope<'_, '_, '_>) -> Result<Node, Refusal> {
            Err(Refusal::new(at.whole, "it has no syntax"))
        }
        fn format(
            &self,
            at: &Bracket<'_>,
            _: &mut antt_elab::fmt::FmtScope<'_>,
        ) -> Result<String, Refusal> {
            Err(Refusal::new(at.whole, "it has no syntax"))
        }
        fn fill<'t>(
            &self,
            _: &str,
            mut m: Filling<'_, 't>,
            mut names: NameTable<'_, 't>,
        ) -> Result<(), Refusal> {
            let (at, named) = (Span::at(0), |it| Name::read(it).expect("a name"));
            let arith = m.named("Prim.Native.Nat.Arith", &named("arith"))[0].global;
            for (name, tactic, set) in [("s", "search", Some(arith)), ("t", "grind", None)] {
                let [unit, tactic] = ["Unit", tactic].map(|it| m.prelude().named(it)[0].global);
                let mut g = m.builder().group(&[], &[]);
                let (ty, mut call) = (g.global(unit, at), g.tactic(tactic, 1, at, Vec::new(), at));
                if let Some(set) = set {
                    call = g.with_its_own_set(call, set, at);
                }
                g.clause(Lhs::Alias, call, Vec::new(), at);
                let name = names.given(&named(name), "this test", at)?;
                m.submit(&names, &g.function(name, ty)?);
            }
            Ok(())
        }
    }
    let print = antt_terms::with_large_stack(|stack| {
        let nat = antt_terms::native::NativeRegistry::new(antt_native::ALL).select("nat");
        let opts = CheckOptions {
            natives: nat.expect("nat is offered"),
            ..CheckOptions::on(stack)
        };
        let plugins = Plugins::new(vec![std::sync::Arc::new(Gen)]).expect("one");
        let mut resolve = WithPlugins::new(Box::new(NoModules), plugins).expect("a library");
        let printed = print_modules(&["Gen.M".to_string()], &mut resolve, opts);
        printed.expect("it opens").prints.remove(0).1.text
    });
    assert!(print.ends_with("t = grind\n"), "{print}");
    assert!(print.contains("`s` is left out"), "{print}");
}

/// A sum is known by its shape, as a hypothesis and as a goal, at any level of its sides.
#[test]
fn a_sum_is_known_by_its_shape() {
    let out = check(
        "shape-of-a-sum",
        "from std.Logic use ◌⊎◌

data Or (A B : Type 0) : Type 0 where
  here : A → Or A B
  there : B → Or A B

mixed : (a b : ℕ) → Or (a < b) ((a ≡ b) ⊎ (a + 2 ≤ b)) → a ≤ b
mixed a b h = omega arith

large : (a : ℕ) → (Type 0 × (a ≡ 4)) ⊎ (a ≡ 4) → a ≡ 4
large a h = omega arith

nested : (a b : ℕ) → Or (a < b) (Or (a ≡ b) (b < a))
nested a b = omega arith

data Lt (a b : ℕ) : Type 0 where
  mk : a < b → Lt a b

axiom lt-of : (a b : ℕ) → Lt a b → a < b

by_a_rule : (a b : ℕ) → Lt a b ⊎ (a ≡ b) → a ≤ b
by_a_rule a b h = omega (arith, lt-of)

left_whole : (P Q : Type 0) (a b : ℕ) → (a ≡ b → Or P Q) → a ≤ b → (a < b) ⊎ Or P Q
left_whole P Q a b r h = omega (arith, r)

forced : (a b : ℕ) → (a ≤ b) ⊎ (a < b) → a ≤ b
forced a b h = omega arith

in_a_case : (P Q : Type 0) (a b : ℕ) → (Or P Q → a ≡ b) → (a < b) ⊎ Or P Q → a ≤ b
in_a_case P Q a b r h = omega (arith, r)

dropped : (b : ℕ) → ((x : ℕ) → x ≤ x + b) ⊎ Or (b ≤ 1) (b ≤ 2)
dropped b = omega arith

in_a_pair : (a b : ℕ) → ((a ≡ 1) × Or (b ≤ 1) (b ≤ 2)) ⊎ ((x : ℕ) → x ≤ x + b)
in_a_pair a b = omega arith

another_shape : (a b : ℕ) → Dec (a ≤ b)
another_shape a b = omega arith
",
    );
    assert!(
        out.contains("1 rejected") && out.contains("in `another_shape`"),
        "{out}"
    );
}

/// A sum is split only where the case at hand needs it: sixteen that touch the goal cost little if one decides it. Where all are needed, the attempt stops, and says so.
#[test]
fn sums_are_split_as_they_are_needed() {
    let text = |name: &str, case: &dyn Fn(usize) -> String, goal: &str| {
        let all = |f: &dyn Fn(usize) -> String| (0..16).map(f).collect::<Vec<_>>();
        format!(
            "{name} : (a {} : ℕ) → {} → {goal}\n{name} a {} {} = omega arith\n\n",
            all(&|i| format!("x{i}")).join(" "),
            all(case).join(" → "),
            all(&|i| format!("x{i}")).join(" "),
            all(&|i| format!("h{i}")).join(" "),
        )
    };
    let sum = (0..16).map(|i| format!("x{i}")).collect::<Vec<_>>();
    let out = check(
        "needed",
        &format!(
            "from std.Logic use ◌⊎◌\n\n{}{}",
            text(
                "one",
                &|i| format!("(x{i} ≡ a + 1) ⊎ (x{i} ≡ a + 2)"),
                "a < x0"
            ),
            text(
                "all",
                &|i| format!("(x{i} ≡ a + 1) ⊎ (x{i} ≡ a + 3)"),
                &format!("16 * a + 33 ≢ {}", sum.join(" + "))
            ),
        ),
    );
    assert!(
        out.contains("1 declaration(s) admitted, 1 rejected"),
        "{out}"
    );
    assert!(
        out.contains("stopped at a bound of its own: more than 128 case splits to make."),
        "{out}"
    );
}

/// A sum that gives nothing takes no room from one that does, beside it or within it, and costs little. Past sixteen, sums are taken with the counts off.
#[test]
fn a_sum_that_gives_nothing_takes_no_room() {
    let many = |n: usize, each: &str, between: &str| vec![each; n].join(between);
    let out = check(
        "room",
        &format!(
            "from std.Logic use ◌⊎◌\n\n\
             beside : (A : Type 0) (a : ℕ) → (a ≡ 1) ⊎ (a ≡ 2) → {} → a ≤ 2\nbeside A a = omega arith\n\n\
             within : (A : Type 0) (a : ℕ) → ({} × ((a ≡ 1) ⊎ (a ≡ 2))) ⊎ (a ≡ 1) → a ≤ 2\nwithin A a = omega arith\n\n\
             by-half : (A : Type 0) (a b : ℕ) → ((b ≤ 1) × {} × ((a ≡ 1) ⊎ (a ≡ 2))) ⊎ (a ≡ 1) → a ≤ 2\nby-half A a b = omega arith\n\n\
             past : (a b : ℕ) → (a ≡ 1) ⊎ (a ≡ 2) → {} → a ≤ 2\npast a b = omega arith\n",
            many(20, "A ⊎ A", " → "),
            many(24, "(A ⊎ A)", " × "),
            many(24, "((b ≡ 1) ⊎ A)", " × "),
            many(19, "(b ≡ 1) ⊎ (b ≡ 2)", " → "),
        ),
    );
    assert!(
        out.contains("4 declaration(s) admitted, 0 rejected"),
        "{out}"
    );
}

/// An atom whose print is long, and much shorter when computed, is shown computed in the counterexample, and so is a short one beside it, and one under a binder of the goal.
#[test]
fn a_long_atom_is_shown_computed() {
    let (table, ty) = (["a, b"; 40].join(", "), ["ℕ"; 80].join(" × "));
    let said = check(
        "long-atom",
        &format!(
            "abbrev second : {ty} → ℕ
second t = t.1

abbrev first : ℕ × ℕ → ℕ
first t = t.0

abbrev Fun : ℕ → Type 0
Fun n = (c : ℕ) → c < n

low : (f : ℕ → ℕ) (a b : ℕ) → f (first (a, b)) < f (second ({table}))
low f a b = omega arith

under : (g : ℕ → ℕ) (a b : ℕ) → Fun (g (second ({table})))
under g a b = omega arith

abbrev Names : (ℕ → ℕ) → ℕ → Type 0
Names h a = (b : ℕ) → h (second ({table})) < h (first (a, a))

names : (h : ℕ → ℕ) (a : ℕ) → Names h a
names h a = omega arith
"
        ),
    );
    assert!(
        said.contains("`f b` = 0")
            && said.contains("`f a` = 0")
            && said.contains("`g b` = 0")
            && said.contains("`h b` = 0")
            && said.contains("`h a` = 0")
            && said.matches("long terms are shown computed here").count() == 3,
        "{said}"
    );
}

#[test]
fn a_long_goal_that_is_not_read_is_shown_computed() {
    let (table, ty) = (["a, b"; 40].join(", "), ["U"; 80].join(" × "));
    let (types, sorts) = (["D a, D b"; 30].join(", "), ["Type 0"; 60].join(" × "));
    let said = check(
        "long-goal",
        &format!(
            "data U : Type 0 where
  u : U

abbrev second : {ty} → U
second t = t.1

whole : (a b : U) → a ≡ second ({table})
whole a b = omega arith

part : (a b : U) → (1 ≤ 2) × (a ≡ second ({table}))
part a b = omega arith

data D (x : U) : Type 0 where
  mk : D x

abbrev chosen : {sorts} → Type 0
chosen t = t.1

alike : (a b : U) → chosen ({types})
alike a b = omega arith
"
        ),
    );
    assert!(
        said.contains(
            "a path with its ends in `U`, and not between native numbers. The goal is `a ≡ b`"
        ) && said.contains(") is `a ≡ b`")
            && said.contains("which computes to `D b`")
            && !said.contains("The goal is `D b`"),
        "{said}"
    );
}

/// A library's own numbers, each read as `up z - down z`, with what the library says of them.
const INTEGERS: &str = "\
axiom Z : Type 0\n\
axiom up : Z → ℕ\n\
axiom down : Z → ℕ\n\
axiom add : Z → Z → Z\n\
axiom neg : Z → Z\n\
axiom back : Z → Z\n\
axiom size : Z → ℕ\n\
axiom In : Z → Type 0\n\
axiom Small : Z → Type 0\n\n\
record Fits (z : Z) : Type 0 where\n  within : In z\n\n\
axiom fits-out : (z : Z) → Fits z → (up z < down z + 128) × (down z ≤ up z + 128)\n\
axiom fits-in : (z : Z) → (up z < down z + 128) × (down z ≤ up z + 128) → Fits z\n\
axiom small-out : (z : Z) → Small z → (up z ≤ down z + 9) × (down z ≤ up z)\n\
axiom apart-out : (a b : Z) → (a ≡ b → ⊥) → up a + down b ≢ up b + down a\n\
axiom sum-is : (a b : Z) → up (add a b) + down a + down b ≡ down (add a b) + up a + up b\n\
axiom neg-is : (a : Z) → (up (neg a) ≡ down a) × (down (neg a) ≡ up a)\n\
axiom size-out : (a : Z) → size a ≡ up a + down a\n\
axiom one-side : (a : Z) → (size a ≡ up a) ⊎ (size a ≡ down a)\n\
axiom back-is : (z : Z) → (up z < down z + 128) × (down z ≤ up z + 128) → (up (back z) ≡ up z) × (down (back z) ≡ down z)\n\
axiom kept-is : (z : Z) → Fits z → Small z → size (back z) ≡ size z\n\n\
ruleset ints = (arith, fits-out, fits-in, small-out, apart-out, sum-is, neg-is, size-out, one-side, back-is, kept-is)\n\n";

/// A rule may lead from or to a pair of statements, and from a denial. A lemma is taken at each atom that fits it, and at the atoms which that brings; its premise is a hypothesis, a field, or
/// what `omega` proves. `search` hands `omega` the lemmas of its list.
#[test]
fn a_librarys_own_numbers_are_read_through_its_lemmas() {
    // (the names that the clause binds, and the type; `omega` enters what is left of it)
    let proved = [
        ("x f", "(x : Z) → Fits x → up x ≤ down x + 127"),
        ("x s", "(x : Z) → Small x → Fits x"),
        (
            "x y n h",
            "(x y : Z) → (x ≡ y → ⊥) → up x + down y ≤ up y + down x → up x + down y < up y + down x",
        ),
        (
            "x y z s t",
            "(x y z : Z) → Small x → Small y × Small z → Fits (add (add x y) (neg z))",
        ),
        ("x f", "(x : Z) → Fits x → Fits (back x)"),
        ("x", "(x : Z) → Fits x → Fits (back x)"),
        ("x f", "(x : Z) → Unit {0} × Fits x → Fits (back x)"),
        (
            "x y z s",
            "(x y z : Z) → Small x → Small y → Small z → Fits (add (back (add (back x) y)) z)",
        ),
        (
            "x f s h",
            "(x : Z) → Fits x → Unit {0} × Small x → size x ≤ 5 → size (back x) ≤ 5",
        ),
        (
            "x s h",
            "(x : Z) → Small x → size x ≤ 5 → size (back x) ≤ 5",
        ),
        ("x h", "(x : Z) → size x ≤ 5 → Fits x"),
        ("x p q", "(x : Z) → up x ≤ 5 → down x ≤ 5 → size x ≤ 5"),
        (
            "x n s h",
            "(x : Z) (n : ℕ) → Small x → n ≤ 3 → (n ≤ 4) × Fits (add x x)",
        ),
    ];
    let refused = [
        ("x f", "(x : Z) → Fits x → Fits (neg x)"),
        (
            "x y f g",
            "(x y : Z) → Fits x → Fits y → Fits (add (back (add x y)) (neg y))",
        ),
        ("x", "(x : Z) → Fits (back x)"),
    ];
    let mut text = format!("from std.Logic use ◌⊎◌\n\n{INTEGERS}");
    for (by, tactic) in [("o", "omega"), ("s", "search")] {
        for (k, (names, goal)) in proved.iter().chain(&refused).enumerate() {
            text += &format!("{by}{k} : {goal}\n{by}{k} {names} = {tactic} ints\n\n");
        }
    }
    let out = check("integers", &text);
    assert!(out.contains(" 6 rejected"), "{out}");
    for k in proved.len()..proved.len() + refused.len() {
        assert!(out.contains(&format!("in `o{k}`: `omega`")), "{out}");
        assert!(out.contains(&format!("in `s{k}`: `search`")), "{out}");
    }
    for said in [
        "Of what it read, 2 fact(s) are what lemmas of the list, or hypotheses that are functions, say of its atoms.",
        "A lemma of the list, or a hypothesis that is a function, fits an atom and was not taken there, since `omega` did not prove its premise: `up (add x y) < down (add x y) + 128 × down (add x y) ≤ up (add x y) + 128`.",
        "since `omega` did not prove its premise: `up x < down x + 128 × down x ≤ up x + 128`.",
    ] {
        assert!(out.contains(said), "no {said:?} in:\n{out}");
    }
}

/// A call whose clause gives back its argument is the same atom as that argument, and the lemma is taken at both.
#[test]
fn a_lemma_is_taken_at_the_argument_that_a_clause_gave_back() {
    let mut text = "abbrev add : ℕ → ℕ → ℕ\nadd a zero = a\nadd a (suc b) = suc (add a b)\n
is : (a b : ℕ) → add a b ≡ b + a\nis a zero = omega arith\nis a (suc b) = omega (arith, is a b)\n\n"
        .to_string();
    let goals = [
        "add (add a b) 0 ≡ add b a",
        "add (add a b) 1 ≡ suc (add b a)",
        "add (add (add a b) 0) 0 ≡ add b a",
        "add (add a b) 0 ≤ c → a ≤ c",
        "add (add a b) 0 ≡ add b b",
    ];
    for (k, goal) in goals.iter().enumerate() {
        text += &format!("t{k} : (a b c : ℕ) → {goal}\nt{k} a b c = omega (arith, is)\n\n");
    }
    let out = check("given-back", &text);
    assert!(
        out.contains(" 1 rejected") && out.contains("in `t4`"),
        "{out}"
    );
}

/// A premise that `omega` has proved is bound once, however many facts rest on it: the kernel's steps grow with a chain of them, and do not double.
#[test]
fn a_premise_is_checked_once() {
    let steps = |n: usize| {
        let chain = (0..n).fold("x".to_string(), |z, _| format!("(back (add {z} x))"));
        let text = format!(
            "from std.Logic use ◌⊎◌\n\n{INTEGERS}t : (x : Z) → Small x → Fits {chain}\nt x h = omega ints\n"
        );
        let out = run("report", &format!("chain-{n}"), None, &text);
        let doc: serde_json::Value = serde_json::from_slice(&out.stdout).expect("stdout is JSON");
        let rows = doc["declarations"].as_array().expect("declarations");
        let t = rows
            .iter()
            .find(|d| d["name"] == "t")
            .expect("the row of `t`");
        assert_eq!(t["status"], "admitted", "{t}");
        t["steps"]["kernel"].as_u64().expect("a count")
    };
    let (four, eight) = (steps(4), steps(8));
    assert!(eight < 5 * four, "four: {four}; eight: {eight}");
}

/// A lemma is taken by the first term of its conclusion that shows every variable. One that brings a larger instance of that term, or asks for one, ends at a bound: what lies nearest the goal
/// is kept, and a refusal names the bound.
#[test]
fn lemmas_at_an_atom_come_to_an_end() {
    let text = "\
from std.Logic use ◌⊎◌\n\n\
grows : (f : ℕ → ℕ) (step : (n : ℕ) → f n ≤ f (suc n)) (a : ℕ) → f a ≤ f (suc (suc a))\n\
grows f step a = omega (arith, step)\n\n\
bound : (f : ℕ → ℕ) (small : (n : ℕ) → f n ≤ 3) (a : ℕ) → f a + f 1000000 ≤ 6\n\
bound f small a = omega (arith, small)\n\n\
product : (twice : (a b : ℕ) → 2 ≤ a → 2 * b ≤ a * b) (x y : ℕ) → 3 ≤ x → y + y ≤ x * y\n\
product twice x y h = omega (arith, twice)\n\n\
numeral : (f : ℕ → ℕ) (step : (n : ℕ) → f (suc n) ≤ f n) → f 1000000 ≤ f 999998\n\
numeral f step = omega (arith, step)\n\n\
first : (f g : ℕ → ℕ) (below : (n : ℕ) → f n ≤ g n) (a : ℕ) → g a ≤ 3 → f a ≤ 3\n\
first f g below a h = omega (arith, below)\n\n\
apart : (f : ℕ → ℕ) (ne : (n : ℕ) → f n ≢ 3) (a : ℕ) → f a ≤ 3 → f a < 3\n\
apart f ne a h = omega (arith, ne)\n\n\
either : (f : ℕ → ℕ) (or : (n : ℕ) → n ≤ 5 → (f n ≡ 1) ⊎ (f n ≡ 2)) (a : ℕ) → a ≤ 3 → f a ≤ 2\n\
either f or a h = omega (arith, or)\n\n\
second : (f g : ℕ → ℕ) (below : (n : ℕ) → f n + 1 ≤ g n) (a : ℕ) → 1 ≤ g a\n\
second f g below a = omega (arith, below)\n\n\
endless : (f h : ℕ → ℕ) (from : (n : ℕ) → f (h n) ≤ 3 → f n ≤ 3) (a : ℕ) → f a ≤ 3\n\
endless f h from a = omega (arith, from)\n";
    let out = check("ends", text);
    assert!(
        out.contains("7 declaration(s) admitted, 2 rejected"),
        "{out}"
    );
    for said in [
        "in `second`: `omega`: the goal does not follow from what it read.",
        "It takes lemmas at atoms at most 64 times, follows them at most 8 times to a larger atom, and tries at most 32 statements of their premises. It has met one of these bounds, or spent the steps that it has for hypotheses that are functions, or for what lies deep in a lemma.",
    ] {
        assert!(out.contains(said), "no {said:?} in:\n{out}");
    }
}

/// What `omega` spends on a list's lemmas is not taken from what the parts of `search`'s goal may spend: here congruence closure proves each part, after `omega` has failed at it.
#[test]
fn the_parts_of_a_goal_do_not_pay_for_the_lemmas() {
    let parts: Vec<String> = (0..32)
        .map(|j| format!("(h (x + {j}) ≡ h (y + {j}))"))
        .collect();
    let text = format!(
        "axiom h : ℕ → ℕ\naxiom step : (n : ℕ) → h n ≤ h (suc n)\n\nt : (x y : ℕ) → x ≡ y → {}\nt x y p = search (arith, step)\n",
        parts.join(" × ")
    );
    let out = check("parts-and-lemmas", &text);
    assert!(out.contains(" 0 rejected"), "{out}");
}

/// An atom that chooses by a Boolean is an unknown, and the refusal says so.
#[test]
fn an_if_is_named_as_not_split() {
    let text = "from std.Bool use Bool, cond\n\nt : (b : Bool) (n : ℕ) → n ≤ cond b (n + 1) n\nt b n = TACTIC arith\n";
    let out = check("an-if", &text.replace("TACTIC", "omega"));
    assert!(
        out.contains("does not try each value of `b`: call `grind`"),
        "{out}"
    );
    let out = check("an-if-grind", &text.replace("TACTIC", "grind"));
    assert!(out.contains("1 declaration(s) admitted, 0"), "{out}");
}

/// A goal that is a sum is proved by the first side that holds.
#[test]
fn a_goal_may_be_a_sum() {
    let rows = [
        ("(j k : ℕ) → j < k + 1 → (j < k) ⊎ (j ≡ k)", true),
        ("(a b : ℕ) → a ≤ suc b → (a ≡ suc b) ⊎ (a ≤ b)", true),
        ("(a b : ℕ) → (a < b) ⊎ ((a ≡ b) ⊎ (b < a))", true),
        ("(a b : ℕ) → (a ≢ b) ⊎ (a ≡ b)", true),
        (
            "(a b m : ℕ) → m ≡ min a b → ((a ≤ b) × (m ≡ a)) ⊎ ((b < a) × (m ≡ b))",
            true,
        ),
        ("(a b : ℕ) → ((c : ℕ) → c < a → c < b + 1) ⊎ (b < a)", true),
        ("(a : ℕ) → ⊥ ⊎ ((a ≤ a) × ((a ≡ 0) ⊎ (0 < a)))", true),
        ("(a b : ℕ) → (a < b) ⊎ (b < a)", false),
        ("(A : Type 0) (a : ℕ) → A ⊎ ((a ≤ a) ⊎ ℕ)", true),
        ("(A : Type 0) (a : ℕ) → A ⊎ A", false),
    ];
    let mut text = "from std.Logic use ◌⊎◌\nfrom Prim.Native.Nat use min\n\n".to_string();
    for (n, (goal, _)) in rows.iter().enumerate() {
        text.push_str(&format!("t{n} : {goal}\nt{n} = omega arith\n\n"));
    }
    let out = run("report", "sum-goal", None, &text);
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).expect("stdout is JSON");
    let all = doc["declarations"].as_array().expect("declarations");
    for (it, (goal, admitted)) in all.iter().zip(rows) {
        assert_eq!(it["status"] == "admitted", admitted, "{goal}: {it}");
    }
}

/// A hypothesis or a field that is a function is taken as a listed lemma is: at the atoms that fit it; once, if it has no variable; and for a goal that it ends in.
#[test]
fn functions_at_hand_are_taken_as_lemmas() {
    let proved = [
        (
            "f a h p",
            "(f : ℕ → ℕ) (a : ℕ) → ((k : ℕ) → k < 9 → f k ≤ 3) → a < 5 → f a ≤ 4",
        ),
        (
            "f a",
            "(f : ℕ → ℕ) (a : ℕ) → Unit {0} × ((k : ℕ) → k < 9 → f k ≤ 3) → a < 5 → f a ≤ 4",
        ),
        ("a b h p", "(a b : ℕ) → (a < 9 → b ≤ 3) → a < 5 → b ≤ 4"),
        ("a b h p", "(a b : ℕ) → (a < 9 → a < 7 → ⊥) → a < 5 → b ≤ 4"),
        (
            "a h p",
            "(a : ℕ) → Unit {0} × (a < 9 → Done) → a < 5 → Done",
        ),
        (
            "a b h p",
            "(a b : ℕ) → Unit {0} × (a < 9 → Never) → a < 5 → b ≤ 4",
        ),
    ];
    let refused = [
        (
            "a h p",
            "(a : ℕ) → Unit {0} × (a < 9 → Done) → a ≤ 9 → Done",
        ),
        ("a b h", "(a b : ℕ) → (a < 9 → b ≤ 3) → b ≤ 4"),
    ];
    let mut text = "axiom Done : Type 0\naxiom Never : Type 0\naxiom never : Never → ⊥\n\n\
        record Held (a : ℕ) : Type 0 where\n  done : Done\n  n : ℕ\n\n"
        .to_string();
    for (by, tactic) in [("o", "omega"), ("s", "search")] {
        for (k, (names, goal)) in proved.iter().chain(&refused).enumerate() {
            text += &format!("{by}{k} : {goal}\n{by}{k} {names} = {tactic} (arith, never)\n\n");
        }
    }
    text += "held : (a : ℕ) → (a < 9 → Held a) → a < 5 → Held a\nheld a h p = omega arith\n\n";
    text += "data-goal : (a : ℕ) → (a < 9 → ℕ) → a < 5 → ℕ\ndata-goal a h p = omega arith\n";
    let out = check("functions", &text);
    assert!(out.contains(" 5 rejected"), "{out}");
    for said in [
        "in `o6`: `omega`: a listed rule or a hypothesis proves the goal from `a < 9`",
        "in `o7`: `omega`: the goal does not follow",
        "did not prove its premise: `a < 9`.",
        "in `data-goal`: `omega` does not read the goal",
        "in `s6`: `search`",
        "in `s7`: `search`",
    ] {
        assert!(out.contains(said), "no {said:?} in:\n{out}");
    }
}

/// The first atom that is read in `a * b` is `a`, of which the conclusion says nothing. In `many` the sixteen implications would use up the premises that are tried.
#[test]
fn an_implication_serves_at_each_atom_and_a_closed_goal_is_shown() {
    let mut text = "axiom small : (a b : ℕ) → a ≤ 128 → b ≤ 512 → a * b ≤ 65536

listed : (a b : ℕ) → a ≤ 100 → b ≤ 512 → a * b ≤ 70000
listed a b h k = omega (arith, small a b)

wanted : (a b : ℕ) → a ≤ 200 → b ≤ 512 → a * b ≤ 70000
wanted a b h k = omega (arith, small a b)

abbrev law : Type 0
law = 0 < 0

closed : law
closed = omega arith

"
    .to_string();
    for (k, t) in ["a * a", "a - b", "a / b"].iter().enumerate() {
        text += &format!(
            "t{k} : (a b : ℕ) → (a ≤ 128 → {t} ≤ 3) → a ≤ 100 → {t} ≤ 4\nt{k} a b h p = omega arith\n\n"
        );
    }
    text += "second : (a z w : ℕ) → (a < 9 → z + w ≤ 3) → a < 5 → w ≤ 4\nsecond a z w h p = omega arith\n";
    let each = |say: &dyn Fn(u32) -> String| (0..16).map(say).collect::<String>();
    text += &format!(
        "\naxiom f : ℕ → ℕ\naxiom key : (n : ℕ) → n ≤ 5 → f n ≤ 3\n{}\nmany : (a b n : ℕ) → a ≤ 2 → n ≤ 2 → f n + a * b ≤ a * b + 4\nmany a b n h k = omega (arith, key{})\n",
        each(&|k| format!("axiom u{k} : (a b : ℕ) → a ≤ 1000 → a * b + f {k} ≤ 100000\n")),
        each(&|k| format!(", u{k} a b"))
    );
    let out = check("each-atom", &text);
    assert!(out.contains(" 2 rejected"), "{out}");
    for said in [
        "did not prove its premise: `a ≤ 128`.",
        "the goal fails: it has no unknown, and computes to `1 ≤ 0`.",
    ] {
        assert!(out.contains(said), "no {said:?} in:\n{out}");
    }
}

/// Many implications that have nothing to do with the goal take nothing from what a listed lemma may spend.
#[test]
fn functions_at_hand_leave_the_listed_lemmas_their_bounds() {
    let many = |ends: &dyn Fn(usize) -> String| {
        let each = (0..70).map(|j| format!("(c ≤ {j} → {}) → ", ends(j)));
        each.collect::<String>()
    };
    let names: String = (0..71).map(|j| format!(" h{j}")).collect();
    let text = format!(
        "axiom f : ℕ → ℕ\naxiom fb : (k : ℕ) → k < 9 → f k ≤ 3\n\n\
         t : (n a c : ℕ) → {}a < 5 → n + f a ≤ n + 4\nt n a c{names} = omega (arith, fb)\n\n\
         u : (n a c : ℕ) → {}a < 5 → f a ≤ 4\nu n a c{names} = search (arith, fb)\n",
        many(&|j| format!("n ≤ {}", 100 + j)),
        many(&|_| "⊥ × ⊥".to_string()),
    );
    let out = check("many-functions", &text);
    assert!(out.contains(" 0 rejected"), "{out}");
}

/// A conclusion may compute with its premise though it does not depend on it, as `p 0` does with a path `p`: as a rule, as a lemma at an atom, and after an implication.
#[test]
fn a_conclusion_may_compute_with_its_premise() {
    let text = "\
from std.Bool use Bool\n\n\
axiom f : Bool → ℕ\naxiom g : ℕ → ℕ → ℕ\naxiom yes : Bool\naxiom no : Bool\n\
axiom rule : (x y : Bool) (p : x ≡ y) → f (p 0) ≤ 3\n\
axiom lemma : (x y : ℕ) (p : x ≡ y) → g (p 0) y ≤ 3\n\n\
by-a-rule : (a b : Bool) → a ≡ b → f a ≤ 4\nby-a-rule a b h = omega (arith, rule)\n\n\
at-an-atom : (a b : ℕ) → a ≤ b → b ≤ a → g a b ≤ 4\nat-an-atom a b p q = omega (arith, lemma)\n\n\
implied : (a : ℕ) → (a < 9 → yes ≡ no) → a < 5 → f yes ≤ 4\nimplied a h p = omega (arith, rule)\n";
    let out = check("computes-with", text);
    assert!(out.contains(" 0 rejected"), "{out}");
}

/// A function or a field that a `let` binds to an unknown is passed over: no proof is built on it.
#[test]
fn what_is_bound_to_an_unknown_is_passed_over() {
    let text = "\
axiom f : ℕ → ℕ\naxiom P : ℕ → Type 0\naxiom into : (n : ℕ) → P n → f n ≤ 3\n\n\
function : (a : ℕ) → a < 5 → f a ≤ 4\nfunction a p = let h : (k : ℕ) → k < 9 → f k ≤ 3 = _ in omega arith\n\n\
field : (a : ℕ) → f a ≤ 4\nfield a = let h : Unit {0} × P a = (tt, _) in omega (arith, into)\n";
    let out = check("bound-to-an-unknown", text);
    for (name, at) in [("function", "11:52"), ("field", "14:41")] {
        let said = format!("in `{name}`: write the `_` at {at}, which no tactic chooses");
        assert!(out.contains(&said), "no {said:?} in:\n{out}");
    }
    assert_eq!(
        out.matches("`omega`: the goal does not follow").count(),
        2,
        "{out}"
    );
}

#[test]
fn a_path_over_a_line_of_types_is_no_equation_of_numbers() {
    let text = "t : (p : Path (Type 0) ℕ ℕ) (n m : ℕ) → ((i : 𝕀) → p i [ i = 0 ↦ n | i = 1 ↦ m ]) → m ≤ n → m ≤ n + 1\nt p n m h k = omega arith\n\n\
u : (p : Path (Type 0) ℕ ℕ) (n m : ℕ) → ((i : 𝕀) → p i [ i = 0 ↦ n | i = 1 ↦ m ]) → n ≡ m\nu p n m h = omega arith\n";
    let out = check("over-a-line", text);
    assert!(out.contains(" 1 rejected"), "{out}");
    assert!(
        out.contains("in `u`: `omega`: the goal does not follow"),
        "{out}"
    );
}

/// To hold each function at hand against each atom is counted in their share. Here a pattern and an atom differ only at the end of a long value; 300 functions against 20 atoms ran on to the
/// call's ceiling, and congruence closure, which proves the goal, was never asked.
#[test]
fn matching_the_functions_at_hand_stops_at_their_share() {
    let functions = (0..300).map(|i| format!("((k : ℕ) → g (long 1500 {i}) k ≤ 9) → "));
    let atoms = (0..20).map(|i| format!("g (long 1500 {}) a ≤ f a → ", 1000 + i));
    let names: String = (0..320).map(|i| format!(" h{i}")).collect();
    let text = format!(
        "data L : Type 0 where\n  end : ℕ → L\n  more : L → L\n\n\
         abbrev long : ℕ → ℕ → L\nlong zero x = end x\nlong (suc n) x = more (long n x)\n\n\
         axiom f : ℕ → ℕ\naxiom g : L → ℕ → ℕ\n\n\
         t : (a b : ℕ) → {}{}a ≡ b → f a ≡ f b\nt a b{names} e = search arith\n",
        functions.collect::<String>(),
        atoms.collect::<String>()
    );
    let out = check("functions-share", &text);
    assert!(out.contains(" 0 rejected"), "{out}");
}

/// Splits are made as they are needed.
#[test]
fn splits_are_made_as_needed() {
    let text = "\
from Prim.Native.Nat use min, max\n\n\
abbrev apart : ℕ → ℕ → ℕ\napart x y = max x y - min x y\n\n\
by-way-of : (a b c d : ℕ) → apart a d ≤ apart a b + apart b c + apart c d\nby-way-of a b c d = omega arith\n\n\
with-a-product : (a b c d e f g h u v : ℕ) → min a (min b (min c (min d (min e (min f (min g h)))))) + u * v ≤ e + v * u\nwith-a-product a b c d e f g h u v = omega arith\n\n\
by-the-closure : (a b c d e p q r s t : ℕ) → a ≡ p → b ≡ q → c ≡ r → d ≡ s → e ≡ t → ((a - b) + (b - c) + (c - d) + (d - e) ≡ (p - q) + (q - r) + (r - s) + (s - t)) × ((b - c) + (c - d) + (d - e) + (e - a) ≡ (q - r) + (r - s) + (s - t) + (t - p)) × ((c - d) + (d - e) + (e - a) + (a - b) ≡ (r - s) + (s - t) + (t - p) + (p - q)) × ((d - e) + (e - a) + (a - b) + (b - c) ≡ (s - t) + (t - p) + (p - q) + (q - r))\nby-the-closure a b c d e p q r s t h1 h2 h3 h4 h5 = search arith\n\n\
untrue : (a b c d e f g h : ℕ) → (a - b) + (b - c) + (c - d) + (d - e) + (e - f) + (f - g) + (g - h) ≤ a\nuntrue a b c d e f g h = omega arith\n";
    let out = check("as-needed", text);
    assert!(out.contains(" 1 rejected"), "{out}");
    assert!(
        out.contains("in `untrue`: `omega`: the goal does not follow from what it read."),
        "{out}"
    );
}

/// The parts of a goal go on past a million steps while the call has steps left. The first two fields take them, and the last is proved at once.
#[test]
fn the_parts_of_a_goal_go_on_while_the_call_has_steps() {
    let text = "\
axiom P : Type 0\naxiom p : P\n\nrecord Three (A B C : Type 0) : Type 0 where\n  f : A\n  g : B\n  h : C\n\n\
abbrev idle : ℕ → ℕ\nidle zero = zero\nidle (suc n) = idle n\n\n\
it : (a : ℕ) → Three (idle 100000 ≡ 0) ((idle 100000 ≤ a + idle 100000) × (a ≤ a + idle 100000)) P\nit a = search (arith, p)\n";
    let out = check("parts-go-on", text);
    assert!(out.contains(" 0 rejected"), "{out}");
}

/// Cost guard: each link names the state before it several times, so the atom's tree doubles with each.
#[test]
fn a_term_that_shares_its_parts_is_not_read_as_a_tree() {
    let n = 20;
    let each = |f: &dyn Fn(usize) -> String, between: &str| {
        (1..=n).map(f).collect::<Vec<_>>().join(between)
    };
    let text = format!(
        "abbrev step : (ℕ → ℕ → ℕ → ℕ) → ℕ × ℕ → ℕ × ℕ\nstep f s = (f s.0 s.1 (s.0 + 1), s.1 + 1)\n\n\
         it : (f : ℕ → ℕ → ℕ → ℕ) (s0 {} : ℕ × ℕ) → {} → (s{n}).0 ≤ (s{n}).0 + 1\nit f s0 {} {} = rw ({}) (omega arith)\n",
        each(&|k| format!("s{k}"), " "),
        each(&|k| format!("s{k} ≡ step f s{}", k - 1), " → "),
        each(&|k| format!("s{k}"), " "),
        each(&|k| format!("h{k}"), " "),
        each(&|k| format!("h{}", n + 1 - k), ", "),
    );
    let out = run("report", "shared-atom", None, &text);
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a report");
    let all = report["declarations"].as_array().expect("declarations");
    let it = (all.iter().find(|d| d["name"] == "it")).expect("a row");
    assert_eq!(it["status"], "admitted", "{it}");
    let steps = it["steps"]["elaboration"].as_u64().expect("steps");
    assert!(steps < 400_000, "{steps} steps");
    // (beneath `pred` and in a hypothesis too; and a long sum that shares nothing is read once)
    let lets = each(&|k| format!("let a{k} : ℕ = f a{0} a{0} in ", k - 1), "");
    let sum = ["x"; 4_000].join(" + ");
    let said = check(
        "shared-atom-beneath",
        &format!(
            "it : (f : ℕ → ℕ → ℕ) (a0 : ℕ) → {lets}a{n} ≤ 3 → Prim.Native.Nat.pred a{n} ≤ 4\nit f a0 = omega arith\n\n\
             long : (x : ℕ) → {sum} ≤ {sum} + 1\nlong x = omega arith\n"
        ),
    );
    assert!(
        said.contains("2 declaration(s) admitted, 0 rejected"),
        "{said}"
    );
}

/// A goal that does not follow while a definition in it is shut: antt tries the `unfolding` line.
#[test]
fn a_goal_that_waits_for_a_definition_is_tried_with_it_unfolded() {
    let text = "twice : ℕ → ℕ\ntwice n = n + n\n\nit : (a : ℕ) → (a ≤ a) × ((b : ℕ) → b ≤ twice b)\nit a = omega arith\n";
    let said = check("waits-for-a-definition", text);
    assert!(
        said.contains("does not follow")
            && said.contains("was admitted by the kernel")
            && said.contains("`unfolding twice`"),
        "{said}"
    );
}

/// The elaboration steps of the declaration `it` of `text`, which is admitted.
fn steps_of_it(tag: &str, text: &str) -> u64 {
    let out = run("report", tag, None, text);
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a report");
    let all = report["declarations"].as_array().expect("declarations");
    let it = (all.iter().find(|d| d["name"] == "it")).expect("a row");
    assert_eq!(it["status"], "admitted", "{it}");
    it["steps"]["elaboration"].as_u64().expect("steps")
}

/// Cost guard: each bound is a call on the state of a run, whose tree doubles with each step, and computes to a small number.
#[test]
fn a_call_that_computes_to_a_number_is_not_read_back() {
    let text = |proof: &str| {
        format!(
            "record S : Type 0 where\n  p : ℕ\n  x : ℕ\n  y : ℕ\n
abbrev at : S → ℕ\nat s = s.p + 7\n\nabbrev room : ℕ → S → ℕ\nroom n s = n\n
abbrev Needs : (ℕ → ℕ → ℕ) → ℕ → ℕ → S → Type 0\nNeeds f n zero s = 0 ≤ 0
Needs f n (suc k) s = (at s + 16 ≤ room n s) × Needs f n k (record {{ p = s.p; x = f s.x s.y; y = f s.y s.x }})\n
it : (f : ℕ → ℕ → ℕ) (n a b : ℕ) → a + b + 23 ≤ n → Needs f n 30 (record {{ p = a + b; x = a; y = b }})\nit f n a b h = {proof}\n"
        )
    };
    for (tag, proof) in [("run", "omega arith"), ("run-searched", "search arith")] {
        let steps = steps_of_it(tag, &text(proof));
        assert!(steps < 60_000, "{proof}: {steps} steps");
    }
}

/// A sum that shares its summands is read as the graph that it is.
#[test]
fn a_tree_that_is_too_large_is_not_walked() {
    let said = check(
        "too-large",
        "abbrev doubled : ℕ → ℕ → ℕ\ndoubled zero a = a\ndoubled (suc n) a = doubled n (a + a)\n
alone : (a : ℕ) → a ≤ doubled 60 a\nalone = omega arith\n\nsearched : (a : ℕ) → a ≤ doubled 60 a\nsearched = search arith\n",
    );
    assert!(said.contains(" 0 rejected"), "{said}");
}

/// A power's step and a predecessor's cases go by what the atom computes to.
#[test]
fn a_power_and_a_predecessor_are_read_however_they_are_spelled() {
    let said = check(
        "spelled",
        "from Prim.Native.Nat use two, pred
from std.List use List, [], ◌∷◌

abbrev pow2 : ℕ → ℕ
pow2 k = 2 ^ k

abbrev len : List ℕ → ℕ
len [] = 0
len (x ∷ xs) = suc (len xs)

abbrev before : ℕ → ℕ
before n = pred n

abbrev copy : ℕ → ℕ
copy zero = zero
copy (suc n) = n

abbrev other : ℕ → ℕ
other zero = 7
other (suc n) = n

by_a_name : (k : ℕ) → pow2 (suc k) ≡ 2 * pow2 k
by_a_name k = omega arith

the_base : (k : ℕ) → two ^ suc k + (1 + 1) ^ suc k ≡ 4 * 2 ^ k
the_base k = omega arith

the_exponent : (x : ℕ) (xs : List ℕ) → 2 ^ len (x ∷ x ∷ xs) ≡ 4 * 2 ^ len xs
the_exponent x xs = omega arith

both_orders : (k : ℕ) → (pow2 (suc k) + 2 ^ suc k ≡ 4 * 2 ^ k) × (2 ^ suc k + pow2 (suc k) ≡ 4 * 2 ^ k)
both_orders k = omega arith

less : (n : ℕ) → (before n + pred n ≤ n + n) × (n ≤ copy n + 1) × (before (before n) ≤ n)
less n = omega arith

of_a_field : (r : ℕ × (ℕ → ℕ)) → before (r.1 r.0) ≤ r.1 r.0
of_a_field r = omega arith

abbrev above : ℕ → ℕ → ℕ
above zero m = m
above (suc n) m = suc (above n m)

no_step_is_needed : (x y k : ℕ) → 2 ^ above 100 k ≤ 5 → (x + 1) * y ≤ x * y + y + 2 ^ above 100 k
no_step_is_needed x y k h = omega arith

of_any_base : (a k : ℕ) → a ^ suc k ≡ a ^ k * a
of_any_base a k = omega arith

as_a_factor : (j k x : ℕ) → 2 ^ suc j * (x / 2) * 3 ^ suc k ≡ 6 * (2 ^ j * 3 ^ k * (x / 2))
as_a_factor j k x = omega arith

twice_a_factor : (a k : ℕ) → a ^ suc k * a ^ suc k ≡ a * a * (a ^ k * a ^ k)
twice_a_factor a k = omega arith

abbrev idle : ℕ → ℕ → ℕ
idle x zero = x
idle x (suc n) = idle x n

a_dear_exponent : (a n : ℕ) → a ^ idle 1 100000000 + before n ≤ a ^ idle 1 100000000 + n
a_dear_exponent a n = omega arith

a_long_power : (a k : ℕ) → 2 ^ (10000000 + k) ≤ a → a ^ suc k ≡ a * a ^ k
a_long_power a k h = omega arith

abbrev doubled : ℕ → ℕ → ℕ
doubled zero x = suc x
doubled (suc n) x = doubled n (x + x)

an_exponent_that_shares_its_parts : (n x y : ℕ) → y < 2 ^ doubled 40 x → copy n ≤ n
an_exponent_that_shares_its_parts n x y h = omega arith

nor_in_a_second_run
  : (p q r x y k : ℕ) → (p ≤ 1 → q + r ≤ 3) → p ≤ 1 → (x + 1) * y + r ≤ x * y + y + 3 + 2 ^ above 100 k
nor_in_a_second_run p q r x y k h l = omega arith

no_predecessor : (n : ℕ) → other n ≤ n
no_predecessor n = omega arith
",
    );
    assert!(said.contains(" 1 rejected"), "{said}");
    assert!(said.contains("in `no_predecessor`"), "{said}");
    // (a long exponent is left alone)
    let far = "abbrev above : ℕ → ℕ → ℕ\nabove zero m = m\nabove (suc n) m = suc (above n m)\n\nt : (k : ℕ) → 2 ^ above 2000 k ≤ 1\nt k = omega arith\n";
    let out = run("report", "spelled-far", None, far);
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a report");
    let steps = &report["declarations"][1]["steps"]["elaboration"];
    assert!(steps.as_u64().is_some_and(|n| n < 100_000), "{steps}");
}

/// Values are not offered as a counterexample where an atom names one of their variables.
#[test]
fn values_beside_an_untied_atom_are_told_so() {
    let said = check(
        "untied",
        "t : (a b : ℕ) → 0 < a * b → 0 < a\nt a b h = omega arith\n",
    );
    let words = "These values may be no real counterexample: `omega` takes `a * b` for a number of its own, and may not know how it depends on `a`.";
    assert!(said.contains(words), "{said}");
    // (the variable stands in a hypothesis alone)
    let said = check(
        "apart",
        "t : (b : ℕ) → b ≤ 7 → 2 ^ b ≤ 128\nt b h = omega\n",
    );
    assert!(said.contains("how it depends on `b`."), "{said}");
    let said = check(
        "tied",
        "t : (a b : ℕ) → 0 < b → 0 < a\nt a b h = omega arith\n",
    );
    assert!(!said.contains("counterexample"), "{said}");
}

/// What is large is read as what is small is: a lemma's atom stays its pattern, and the exponent of a variable is not computed.
#[test]
fn a_large_term_is_read_as_a_small_one_is() {
    for depth in [1, 300] {
        let pad = (0..depth).fold("0".to_string(), |t, _| format!("g ({t})"));
        let said = check(
            &format!("padded-{depth}"),
            &format!(
                "abbrev first : ℕ → ℕ → ℕ\nfirst x y = x\n
pattern : (g : ℕ → ℕ) → ((y : ℕ) → first y ({pad}) ≤ 3) → (a : ℕ) → a ≤ 3\npattern g h a = omega (arith, h)\n
abbrev idle : ℕ → ℕ → ℕ\nidle x zero = x\nidle x (suc n) = idle x n\n
abbrev raised : ℕ → ℕ → ℕ → ℕ\nraised zero x b = x ^ b\nraised (suc n) x b = raised n (x + x) b\n
doubled : (a b : ℕ) → raised 40 a b ≤ b → b ≤ b + 1\ndoubled a b h = omega arith\n
power : (g : ℕ → ℕ) (a : ℕ) → a ^ idle ({pad}) 100000000 ≤ a ^ idle ({pad}) 100000000 + 1\npower g a = omega arith\n"
            ),
        );
        assert!(said.contains(" 0 rejected"), "{depth}: {said}");
        // (a case of a sum names its own proof in what computes away)
        let said = check(
            &format!("padded-case-{depth}"),
            &format!(
                "from std.Logic use ◌⊎◌\n\nabbrev first : ℕ → ℕ → ℕ\nfirst x y = x\n
it : (g : ℕ → ℕ) (a : ℕ) → ((n : ℕ) × (first a (n + {pad}) ≤ 3)) ⊎ (a ≤ 2) → a ≤ 3\nit g a h = omega arith\n"
            ),
        );
        assert!(said.contains(" 0 rejected"), "{depth}: {said}");
    }
}

/// Cost guard: where nothing is open, a large type in reach is not read again to see whether it names an unknown.
#[test]
fn what_is_in_reach_is_not_read_back_where_nothing_is_open() {
    let large = (0..3_000).fold("x".to_string(), |t, _| format!("f ({t})"));
    let text = |proof: &str| {
        format!(
            "it : (P : ℕ → Type 0) (f : ℕ → ℕ) (x : ℕ) → P ({large}) → x ≤ 1 → x ≤ 2\nit P f x p h = {proof}\n"
        )
    };
    let once = steps_of_it("in-reach-once", &text("omega arith"));
    let thrice = "let a : x ≤ 3 = omega arith in let b : x ≤ 4 = omega arith in omega arith";
    let thrice = steps_of_it("in-reach-thrice", &text(thrice));
    // (each call is handed it once: 12,500 steps)
    assert!(thrice < once + 37_500, "{once} steps, then {thrice}");
}

/// Cost guard: the sides of a sum inside a sum are not put to the kernel again at each split.
#[test]
fn the_sides_of_nested_sums_are_not_checked_at_each_split() {
    let large = (0..1_500).fold("x".to_string(), |t, _| format!("f ({t})"));
    let sum = (1..12).fold("(a ≡ 0)".to_string(), |t, k| {
        format!("((P ({large}) × (a ≡ {k})) ⊎ {t})")
    });
    let text = format!(
        "from std.Logic use ◌⊎◌\n\nit : (P : ℕ → Type 0) (f : ℕ → ℕ) (x a : ℕ) → {sum} → a ≤ 5\nit P f x a h = omega arith\n"
    );
    let out = run("report", "nested-sums", None, &text);
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a report");
    let all = report["declarations"].as_array().expect("declarations");
    let it = (all.iter().find(|d| d["name"] == "it")).expect("a row");
    let steps = it["steps"]["elaboration"].as_u64().expect("steps");
    assert!(steps < 850_000, "{steps} steps; with that check, 1,170,000");
}

/// Two calls give two proofs of one bound: the mismatch says so, and the way that it names passes.
#[test]
fn two_proofs_of_one_bound_are_told_apart() {
    let text = |proof: &str| {
        format!(
            "from std.Path use refl, ap\nfrom native.Bridge use le_prop\n\n\
             abbrev at : (n i : ℕ) → suc i < n → ((j : ℕ) → j < n → ℕ) → ℕ\nat n i h f = f i (omega arith)\n\n\
             t : (n i : ℕ) (f : (j : ℕ) → j < n → ℕ) (g : i + 1 < n) (h : suc i < n) → at n i h f ≡ f i (omega (arith, g))\nt n i f g h = {proof}\n"
        )
    };
    let said = check("two-proofs", &text("refl"));
    assert!(said.contains("differ only in proofs that"), "{said}");
    let out = run("check", "one-proof", None, &text("ap (f i) (le_prop _ _)"));
    assert!(out.status.success(), "{out:?}");
    // (in a field, which the two types do not show)
    let text = |proof: &str| {
        format!(
            "from Prim.Native.Nat use ◌%◌\nfrom std.Path use refl\nfrom native.Bridge use le_prop\n\n\
             record U : Type 0 where\n  val : ℕ\n  lt : val < 256\n\n\
             abbrev u : ℕ → U\nu n = record {{ val = n % 256; lt = omega }}\n\nt : u 300 ≡ u 44\nt = {proof}\n"
        )
    };
    let said = check("in-a-field", &text("refl"));
    assert!(
        said.contains("differ only in proofs that") && !said.contains("Mark it so"),
        "{said}"
    );
    let out = run("check", "joined", None, &text("grind le_prop"));
    assert!(out.status.success(), "{out:?}");
}

/// What is told at the native integers passes when it is written.
#[test]
fn the_ways_on_at_the_native_integers_pass() {
    const USES: &str =
        "from std.Path use refl\nfrom native.Int use ℤ, of_nat, neg_of_nat, succ, computes\n\n";
    let run_it = "f : ℤ → ℤ\nf x = succ x\n\nt : f (of_nat 3) ≡ of_nat 4\n#t = refl";
    for (text, first, named, cured) in [
        ("t : ℤ\nt = #", "-5", "`neg_of_nat 5`", "neg_of_nat 5"),
        ("t : ℤ\nt = #", "5", "`of_nat 5`", "of_nat 5"),
        (run_it, "", "as `computes`", "unfolding f computes\n"),
        (
            run_it,
            "unfolding f of_nat\n",
            "as `computes`",
            "unfolding f computes\n",
        ),
    ] {
        let said = check("int", &format!("{USES}{}\n", text.replace('#', first)));
        assert!(said.contains(named), "{first}: {said}");
        let said = check("int", &format!("{USES}{}\n", text.replace('#', cured)));
        assert!(said.contains("admitted, 0 rejected"), "{cured}: {said}");
    }
}

/// Under `rw` a recursive call that a clause has left is shown as the call: among `omega`'s values, and in both of `rw`'s notes.
#[test]
fn calls_are_shown_under_rw() {
    let said = check(
        "under-rw",
        "data E : Type 0 where\n  num : ℕ → E\n  sum : E → E → E\n\nabbrev opt : E → E\nopt (num n) = num n\nopt (sum a b) = sum (opt a) (opt b)\n\n\
         t : (w : E → ℕ) (law : (x y : E) → w (sum x y) ≡ w x + w y) (a b : E) → w (opt (sum a b)) ≡ w (sum b a)\nt w law a b = rw law (omega arith)\n",
    );
    for shown in [
        "`w (opt a)` = ",
        "side in the goal, `w (sum (opt a) (opt b))`",
        "what is left: `w (opt a) + w (opt b) ≡ w (sum b a)`",
    ] {
        assert!(said.contains(shown), "{shown}: {said}");
    }
    assert!(!said.contains("elim"), "{said}");
}

/// In a face, a recursive field that has no type yet is no hypothesis, also while a blank of the declaration is open.
#[test]
fn a_recursive_field_beside_a_face_is_passed_over() {
    let text = "data P : ℕ → Type 0 where\n  mk : (n : ℕ) → P n\n\ndata C : Type 0 where\n  k0 : P _ → C\n  k : (n m : ℕ) → n + m ≡ m + n → C\n  \
        c : (n m : ℕ) (u : P 3) (x : C) (i : 𝕀) → C [ i = 0 ↦ k n m (omega arith) | i = 1 ↦ k0 u ]\n";
    let out = run("check", "beside-a-field", None, text);
    assert!(out.status.success(), "{out:?}");
}

/// A step lemma is taken at ever larger atoms, whose premises fail; `h` has `f k` under an operation; what the goal denies proves a premise.
#[test]
fn instances_that_were_left_out_get_a_turn() {
    let said = check(
        "near-first",
        "t : (a : ℕ → ℕ) (n i j l o : ℕ) (sorted : (k : ℕ) → suc k < n → a k ≤ a (suc k)) → suc i < n → a j ≤ a l → a l ≤ a o → a i ≤ a (suc i)\nt a n i j l o sorted p q r = omega arith\n\n\
         u : (a : ℕ → ℕ) (n : ℕ) (up : (k : ℕ) → suc k < n → a k ≤ a (suc k)) → 4 < n → a 3 ≤ a 4\nu a n up p = omega arith\n\n\
         v : (f : ℕ → ℕ) (a : ℕ) (h : (k : ℕ) → f k / 8 ≡ 0) → f a / 8 ≡ 0\nv f a h = omega arith\n\n\
         w : (x y n : ℕ) (h : x < n → y ≤ 3) → 4 ≤ y → n ≢ x + 1\nw x y n h p = omega arith\n",
    );
    assert!(said.contains("4 declaration(s) admitted"), "{said}");
}

#[test]
fn a_listed_constructor_serves_as_a_rule() {
    let said = check(
        "constructor-rule",
        "data Lt : ℕ → ℕ → Type 0 where\n  lt : (a b : ℕ) → a < b → Lt a b\n\nt : (a b : ℕ) → a ≤ b → Lt a (b + 1)\nt a b h = omega (arith, lt)\n",
    );
    assert!(said.contains("2 declaration(s) admitted"), "{said}");
}

/// A field that is a function is taken at an atom that names a binder of the goal's own; a premise in `⦃ ⦄` that is not looked up is proved.
#[test]
fn a_function_at_hand_serves_under_the_goals_binders() {
    let said = check(
        "under-binders",
        "record Pc : Type 0 where\n  g : ℕ\n\naxiom In : Pc → Type 0\n\nrecord Ok : Type 0 where\n  range : (p : Pc) → In p → p.g ≤ 9\n\n\
         t : Ok → (p : Pc) → In p → p.g ≤ 9\nt h = omega\n\n\
         axiom f : ℕ → ℕ\naxiom small : (n : ℕ) ⦃p : 1 ≤ n⦄ → f n ≤ 2\n\nu : (n : ℕ) → 2 ≤ n → f n ≤ 3\nu n h = omega small\n",
    );
    assert!(said.contains(" 0 rejected"), "{said}");
}

#[test]
fn a_variable_may_show_under_a_coercion_alone() {
    let said = check(
        "under-coe",
        "t : (h : ℕ → ℕ) (a : ℕ) (p : ℕ ≡ ℕ) → ((x : ℕ) → h (coe 0 1 (i. p i) x) ≤ 3) → h (coe 0 1 (i. p i) a) ≤ 4\nt h a p e = omega e\n",
    );
    assert!(said.contains(" 0 rejected"), "{said}");
}

/// A function that the goal itself binds turns no part of it, so a row goes on; at an atom it serves. One at hand turns no side that was dropped from a sum.
#[test]
fn a_function_that_the_goal_binds_turns_nothing() {
    let text = "from std.Path use refl
from std.Logic use ◌⊎◌

t : (A : Type 0) (m : ℕ) → m ≤ 2 → A → (m ≤ 3 → A) → A
t A m h = first_of (omega arith, assumption)

chosen : (A : Type 0) (m : ℕ) (h : m ≤ 2) (a : A) (f : m ≤ 3 → A) → t A m h a f ≡ a
unfolding t
chosen A m h a f = refl

s : (A : Type 0) (m : ℕ) → m ≤ 2 → (m ≤ 3 → A) → (m ≤ 1) ⊎ A → (m ≤ 1) ⊎ A
s A m h f x = first_of (omega arith, assumption)

side : (A : Type 0) (m : ℕ) (h : m ≤ 2) (f : m ≤ 3 → A) (x : (m ≤ 1) ⊎ A) → s A m h f x ≡ x
unfolding s
side A m h f x = refl

left : (P : ℕ → Type 0) (m : ℕ) → (m ≤ 3 → P m) → m ≤ 2 → P m
left P m f = omega arith

at_an_atom : (f : ℕ → ℕ) (m : ℕ) → m ≤ 2 → (m ≤ 3 → f m ≤ 3) → f m ≤ 4
at_an_atom f m = omega arith
";
    let out = run("check", "bound-by-the-goal", None, text);
    assert!(out.status.success(), "{out:?}");
    // (nor is an argument made up from a variable)
    let text = "t : (a b y : ℕ) (f : ℕ → a ≡ b) → a + 1 ≡ b + 1\nt a b y f = omega arith\n";
    let said = check("made-up", text);
    assert!(said.contains("does not follow"), "{said}");
    // (nor an instance from a field)
    let text = "record C : Type 0 where\n  n : ℕ\n\nf : ℕ → ℕ\nf a = 0\n\nlaw : ⦃m : C⦄ (a : ℕ) → f a ≤ 5\nunfolding f\nlaw a = omega arith\n
t : (a : ℕ) (p : ℕ × ℕ) → f a ≤ 6\nt a p = omega (arith, law)\n";
    let said = check("made-up-instance", text);
    assert!(said.contains("1 rejected"), "{said}");
    // (premises come last, and the empty record is no statement)
    let text = "t : (f : ℕ → ℕ) (A : Type 0) → (A → (a : ℕ) → f a ≤ 5) → A → (a : ℕ) → f a ≤ 6\nt f A l x a = omega (arith, l)\n
u : (A : Type 0) → (record {} → A) → A\nu A l = omega arith\n";
    let said = check("premise-first", text);
    assert!(said.contains("2 rejected"), "{said}");
}

/// An argument in brackets that is not looked up is a premise if it stands among the premises; before a variable it has to be at hand.
#[test]
fn an_instance_is_a_premise_in_its_place() {
    let text = "record Fact (P : Type 0) : Type 0 where
  out : P

S : ℕ → Type 0
S n = n ≤ 3

g : ℕ → ℕ → ℕ
g a b = a

last : (a b : ℕ) ⦃h : Fact (S a)⦄ → g a b ≤ 3
unfolding S g
last a b ⦃h⦄ = h.out

early : (a : ℕ) ⦃h : Fact (S a)⦄ (b : ℕ) → g a b ≤ 3
unfolding S g
early a ⦃h⦄ b = h.out

t : (a b : ℕ) → S a → g a b ≤ 4
t a b p = omega (arith, last)

u : (a b : ℕ) → Fact (S a) → g a b ≤ 4
u a b p = omega (arith, early)

v : (a b : ℕ) → S a → g a b ≤ 4
v a b p = omega (arith, early)
";
    let said = check("in-its-place", text);
    assert!(
        said.contains(" 1 rejected") && said.contains("in `v`"),
        "{said}"
    );
}

/// Nested sums are one list of sides: no rule turns the inner one.
#[test]
fn no_rule_turns_an_inner_sum() {
    let text = "from std.Logic use ◌⊎◌\n
t : (P Q : ℕ → Type 0) (r : (a : ℕ) → a ≤ 3 → P a ⊎ Q a) (a : ℕ) → (2 ≤ a) ⊎ (P a ⊎ Q a)\nt P Q r a = omega (arith, r)\n";
    let said = check("inner-sum", text);
    assert!(said.contains("does not read"), "{said}");
}

/// `omega` reads `Prim.Native.Nat.compare` and Boolean comparison wrappers (`leb`, `ltb`, `eqb`, `not`) without listed lemmas.
#[test]
fn native_compare_and_boolean_comparisons() {
    let text = "\
from Prim.Native.Nat use compare, Ordering
from std.Logic use ◌⊎◌, ◌↔◌
from std.Bool use true, false, not
from native.Bool use leb, ltb, eqb

leb_true_iff : (m n : ℕ) → (leb m n ≡ true) ↔ (m ≤ n)
leb_true_iff m n = omega arith

leb_false_iff : (m n : ℕ) → (leb m n ≡ false) ↔ (n < m)
leb_false_iff m n = omega arith

ltb_true_iff : (m n : ℕ) → (ltb m n ≡ true) ↔ (m < n)
ltb_true_iff m n = omega arith

ltb_false_iff : (m n : ℕ) → (ltb m n ≡ false) ↔ (n ≤ m)
ltb_false_iff m n = omega arith

eqb_true_iff : (m n : ℕ) → (eqb m n ≡ true) ↔ (m ≡ n)
eqb_true_iff m n = omega arith

eqb_false_iff : (m n : ℕ) → (eqb m n ≡ false) ↔ (m ≢ n)
eqb_false_iff m n = omega arith

flipped_hyp : (m n : ℕ) → true ≡ leb m n → m ≤ n
flipped_hyp m n h = omega arith

flipped_goal : (m n : ℕ) → m ≤ n → true ≡ leb m n
flipped_goal m n h = omega arith

not_leb : (m n : ℕ) → (not (leb m n) ≡ true) ↔ (n < m)
not_leb m n = omega arith

not_eqb : (m n : ℕ) → (not (eqb m n) ≡ true) ↔ (m ≢ n)
not_eqb m n = omega arith

neg_hyp : (m n : ℕ) → ¬ (leb m n ≡ true) → n < m
neg_hyp m n h = omega arith

neg_goal : (m n : ℕ) → n < m → ¬ (leb m n ≡ true)
neg_goal m n h = omega arith

trans_chain : (a b c : ℕ) → leb a b ≡ true → ltb b c ≡ true → ltb a c ≡ true
trans_chain a b c h1 h2 = omega arith

disj_goal : (a b : ℕ) → (leb a b ≡ true) ⊎ (ltb b a ≡ true)
disj_goal a b = omega arith

disj_hyp : (a b : ℕ) → (leb a b ≡ true) ⊎ (ltb a b ≡ true) → leb a b ≡ true
disj_hyp a b h = omega arith

raw_lt : (a b : ℕ) → (compare a b ≡ Ordering.lt) ↔ (a < b)
raw_lt a b = omega arith

raw_eq : (a b : ℕ) → (compare a b ≡ Ordering.eq) ↔ (a ≡ b)
raw_eq a b = omega arith

raw_gt : (a b : ℕ) → (compare a b ≡ Ordering.gt) ↔ (b < a)
raw_gt a b = omega arith
";
    let out = run("check", "compare-ok", None, text);
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let bad = "\
from std.Bool use true, false
from native.Bool use leb, ltb

bad1 : (a b : ℕ) → leb a b ≡ true → a < b
bad1 a b h = omega arith

bad2 : (a b : ℕ) → ltb a b ≡ false → b < a
bad2 a b h = omega arith
";
    let said = check("compare-bad", bad);
    assert!(said.contains("2 rejected"), "{said}");
}

/// A comparison that `omega` reads by itself is still there as it was written: a listed rule turns it, or ends in it, and a listed lemma has it as a premise.
#[test]
fn a_comparison_stays_at_hand_for_the_list() {
    let text = "\
from std.Bool use true, false
from native.Bool use leb

turned : (f : ℕ → ℕ) (a : ℕ) → ((n : ℕ) → leb n 10 ≡ true → f n ≤ 3) → leb a 10 ≡ true → f a ≤ 4
turned f a bound h = omega (arith, bound)

both : (f : ℕ → ℕ) (a : ℕ) → ((n : ℕ) → leb n 10 ≡ true → f n ≤ 3) → leb a 10 ≡ true → f a + a ≤ 13
both f a bound h = omega (arith, bound)

premise : (f : ℕ → ℕ) (a : ℕ) → ((n : ℕ) → leb n 10 ≡ true → 0 ≤ n → f n ≤ 3) → leb a 10 ≡ true → f a ≤ 4
premise f a bound h = omega (arith, bound)

denied : (f : ℕ → ℕ) (a : ℕ) → ((n : ℕ) → ¬ (leb n 10 ≡ true) → f n ≤ 3) → ¬ (leb a 10 ≡ true) → f a ≤ a
denied f a bound h = omega (arith, bound)

ended : (f g : ℕ → ℕ) (a : ℕ) → ((n : ℕ) → f n ≤ 3 → leb (f n) (g n) ≡ true) → f a ≤ 2 → leb (f a) (g a) ≡ true
ended f g a via h = omega (arith, via)
";
    let out = run("check", "compare-at-hand", None, text);
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The proof that two constructors differ eliminates into `Type 0` with a term for each constructor, so a comparison into another
/// kind of data is not read: one with a constructor that has a field, or one in a larger universe. One into plain data is.
#[test]
fn a_comparison_into_other_data_is_not_read() {
    let text = "\
from Prim.Native.Nat use compare, Ordering

data Plain : Type 0 where
  near : Plain
  far : Plain

data D : Type 0 where
  yes : D
  no : D
  payload : ℕ → D

data Large : Type 1 where
  big : Large
  small : Large

abbrev below : ℕ → ℕ → D
below a b = elim (compare a b) [ | Ordering.lt ↦ yes | Ordering.eq ↦ no | Ordering.gt ↦ no ]

abbrev below_large : ℕ → ℕ → Large
below_large a b = elim (compare a b) [ | Ordering.lt ↦ big | Ordering.eq ↦ small | Ordering.gt ↦ small ]

abbrev below_plain : ℕ → ℕ → Plain
below_plain a b = elim (compare a b) [ | Ordering.lt ↦ near | Ordering.eq ↦ far | Ordering.gt ↦ far ]

plain : (a b : ℕ) → below_plain a b ≡ near → a < b
plain a b h = omega arith

with_a_field : (a b : ℕ) → below a b ≡ yes → a < b
with_a_field a b h = omega arith

in_a_larger_universe : (a b : ℕ) → below_large a b ≡ big → a < b
in_a_larger_universe a b h = omega arith
";
    let said = check("compare-other-data", text);
    assert!(!said.contains("in `plain`"), "{said}");
    for name in ["with_a_field", "in_a_larger_universe"] {
        let refused = format!("in `{name}`: `omega`: the goal does not follow from what it read");
        assert!(said.contains(&refused), "{said}");
    }
}
