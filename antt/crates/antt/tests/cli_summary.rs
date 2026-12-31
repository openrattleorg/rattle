// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `antt check FILE`'s closing line counts declarations by what became of them; an error that
//! belongs to no declaration (a clause before any signature, a fixity line naming nothing,
//! `pub` on a clause) is not a declaration and is counted apart, after them (`antt report`
//! lists it as the entry of kind `none`). And goal blocks are printed for the file
//! NAMED on the command line only: a module it imports, and every module of `antt check DIR`, has
//! its errors printed in full and its holes COUNTED on its summary line — checking that module's
//! own file lists them. And a check that accepts under a step or memory limit that is not the default
//! says so on its closing line, and `antt report` under `trust`.

mod common;

use std::process::Command;

#[test]
fn an_error_outside_any_declaration_is_not_a_rejected_declaration() {
    let dir = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, std::path::PathBuf::from)
        .join(format!("antt-cli-summary-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp dir");
    common::scratch_project(&dir);
    let file = dir.join("Stray.antt");
    // two admitted declarations and one fixity line that names nothing declared here
    common::write(
        &file,
        "data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\nabbrev id : ℕ → ℕ\nid n = n\n\ninfixl 6 ◌+◌\n",
    )
    .expect("write");
    let out = Command::new(common::antt_program())
        .arg("check")
        .arg(&file)
        .output()
        .expect("antt runs");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(
        err.contains(
            "2 declaration(s) admitted, 0 rejected, 0 with holes; 1 error outside any declaration"
        ),
        "{err}"
    );
}

/// A printed note on a refused `mutual` block is labeled by the member in whose text it stands. The refusal is `fb`'s. Each other member has a
/// note at its own name that it is refused with its block. The text is that of
/// `reject/clauses/AFaultInOneMemberIsNotToldAtAnothersHelper`, as it stands and with a third member before the two.
#[test]
fn a_note_on_a_refused_block_is_labeled_by_the_member_in_which_it_stands() {
    const DATA: &str = "data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\nmutual\n  data A : Type 0 where\n    a0 : A\n    a1 : B → A\n  data B : Type 0 where\n    b1 : A → B\n";
    const THIRD: &str = "  data C : Type 0 where\n    c1 : A → C\n";
    const FA: &str = "  fa : A → ℕ\n  fa a0 = zero\n  fa (a1 b) = go (suc zero) (fb b)\n    where\n      go : ℕ → ℕ → ℕ\n      go zero zero = zero\n      go zero (suc m) = suc m\n      go (suc n) zero = suc n\n      go (suc n) (suc m) = go (suc (suc n)) m\n";
    const FB: &str = "  fb : B → ℕ\n  fb (b1 a) = a\n";
    const FZ: &str = "  fz : C → ℕ\n  fz (c1 a) = zero\n";
    let dir = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, std::path::PathBuf::from)
        .join(format!("antt-cli-note-label-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp dir");
    common::scratch_project(&dir);
    for (name, sort, first, others) in [
        ("Two.antt", "", "", &["(in `fa`)"][..]),
        ("Three.antt", THIRD, FZ, &["(in `fz`)", "(in `fa`)"][..]),
    ] {
        let file = dir.join(name);
        let text = format!("{DATA}{sort}\nabbrev mutual\n{first}{FA}{FB}");
        common::write(&file, text).expect("write");
        let out = Command::new(common::antt_program())
            .arg("check")
            .arg("--no-cache")
            .arg(&file)
            .output()
            .expect("antt runs");
        let said = String::from_utf8_lossy(&out.stdout);
        let with =
            |kind: &str| -> Vec<&str> { said.lines().filter(|l| l.contains(kind)).collect() };
        assert!(
            matches!(&with(": TypeMismatch: ")[..], [e] if e.contains("in `fb`")),
            "{name}: {said}"
        );
        let notes = with(": note: refused with its `mutual` block: see `fb` ");
        assert!(
            notes.len() == others.len()
                && notes
                    .iter()
                    .zip(others)
                    .all(|(n, member)| n.ends_with(member)),
            "{name}: {said}"
        );
    }
}

/// So it is where the refusal stands in a `where` function of the first member: `h` recurses on an argument whose type's index, `idx c`, is computed
/// from an earlier argument. The refusal is told of `fa`, and the note stands at `fb`'s name.
#[test]
fn a_refusal_in_a_helper_is_labeled_by_the_member_under_which_the_helper_stands() {
    const TEXT: &str = "data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\ndata Two : Type 0 where\n  lo : Two\n  hi : Two\n\nabbrev idx : Two → ℕ\nidx lo = zero\nidx hi = suc zero\n\nabbrev fst2 : ℕ → ℕ → ℕ\nfst2 x y = x\n\ndata Vc : ℕ → Type 0 where\n  vz : Vc zero\n  vz1 : Vc zero → Vc zero\n  vo : Vc (suc zero)\n  vo1 : Vc (suc zero) → Vc (suc zero)\n\nmutual\n  data A : Type 0 where\n    a0 : A\n    a1 : B → A\n  data B : Type 0 where\n    b1 : A → B\n\nabbrev mutual\n  fa : A → ℕ\n  fa a0 = zero\n  fa (a1 b) = fst2 (fb b) (h lo vz)\n    where\n      h : (c : Two) → Vc (idx c) → ℕ\n      h lo vz = zero\n      h lo (vz1 t) = h lo t\n      h hi vo = zero\n      h hi (vo1 t) = h hi t\n  fb : B → ℕ\n  fb (b1 a) = go (suc zero) (fa a)\n    where\n      go : ℕ → ℕ → ℕ\n      go zero zero = zero\n      go zero (suc m) = suc m\n      go (suc n) zero = suc n\n      go (suc n) (suc m) = go (suc (suc n)) m\n";
    let dir = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, std::path::PathBuf::from)
        .join(format!("antt-cli-note-label-later-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp dir");
    common::scratch_project(&dir);
    let file = dir.join("Later.antt");
    common::write(&file, TEXT).expect("write");
    let out = Command::new(common::antt_program())
        .arg("check")
        .arg("--no-cache")
        .arg(&file)
        .output()
        .expect("antt runs");
    let said = String::from_utf8_lossy(&out.stdout);
    let errors: Vec<&str> = (said.lines())
        .filter(|l| l.contains(": NotStructural: "))
        .collect();
    assert!(
        matches!(&errors[..], [e] if e.contains("in `fa`")),
        "{said}"
    );
    let note =
        (said.lines()).find(|l| l.contains(": note: refused with its `mutual` block: see `fa` "));
    assert!(note.is_some_and(|n| n.ends_with("(in `fb`)")), "{said}");
}

/// A note that does not fit 200 bytes is printed in lines, a sentence to a line. The first has the form of a note of one line: it
/// begins with the note's own first words and ends in the declaration's name. The others are two spaces in. A note that fits is one line.
#[test]
fn a_long_note_is_printed_in_lines() {
    const TEXT: &str = "data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\ndata T : ℕ → Type 0 where\n  tz : T zero\n  ts : (n : ℕ) → T n → T (suc n)\n\nabbrev p : (n : ℕ) → T n → T (suc n)\np n t = search (ts, tz)\n";
    let dir = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, std::path::PathBuf::from)
        .join(format!("antt-cli-note-lines-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp dir");
    common::scratch_project(&dir);
    let file = dir.join("Lines.antt");
    common::write(&file, TEXT).expect("write");
    let out = Command::new(common::antt_program())
        .arg("check")
        .arg("--no-cache")
        .arg("Lines.antt")
        .current_dir(&dir)
        .output()
        .expect("antt runs");
    let said = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        said.lines().collect::<Vec<&str>>(),
        [
            "Lines.antt:10:9: note: `search` made no use of `tz` (in `p`)",
            "Lines.antt:10:9: note: `search` stands in the body of an `abbrev`, with which others compute wherever it unfolds, so the proof that it found is part of what others read: `ts n t`. (in `p`)",
            "  There is no `Prop`, and another proof would give the `abbrev` another value.",
            "  To choose the proof yourself, write that term in place of the call of `search`.",
            "  `search` tries a listed term, then `refl`, then, of hypotheses that fit alike, the one that is bound last in the text, which need not be the last that a goal lists.",
            "  Where all that finds nothing, it tries the fields of a hypothesis that is a record",
        ],
        "{said}"
    );
}

/// An error's advice is kept apart from what it found; the text prints both.
#[test]
fn an_errors_advice_is_printed_after_what_it_found() {
    let dir = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, std::path::PathBuf::from)
        .join(format!("antt-cli-advice-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp dir");
    common::scratch_project(&dir);
    let file = dir.join("Advice.antt");
    // (the value of an untyped `let` must say its own type, and a tuple does not)
    common::write(
        &file,
        "data ℕ : Type 0 where\n  zero : ℕ\n\nabbrev t : ℕ\nt = let k = (zero , zero) in zero\n",
    )
    .expect("write");
    let out = Command::new(common::antt_program())
        .arg("check")
        // Test the one-line form, independent of the length of the build path.
        .current_dir(&dir)
        .arg("Advice.antt")
        .output()
        .expect("antt runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{stdout}");
    assert!(
        stdout.contains("needs a type here; use a typed `let`"),
        "{stdout}"
    );
}

#[test]
fn a_dependency_cascade_is_one_line_per_root_cause() {
    let dir = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, std::path::PathBuf::from)
        .join(format!("antt-cli-cascade-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp dir");
    common::scratch_project(&dir);
    let file = dir.join("Cascade.antt");
    // `bad` is rejected; d1 mentions bad, d2 mentions d1, d3 mentions d2
    common::write(
        &file,
        "data ℕ : Type 0 where\n  zero : ℕ\n\nabbrev bad : ℕ\nbad = zero zero\n\nabbrev d1 : ℕ\nd1 = bad\n\nabbrev d2 : ℕ\nd2 = d1\n\nabbrev d3 : ℕ\nd3 = d2\n",
    )
    .expect("write");
    let out = Command::new(common::antt_program())
        .arg("check")
        .arg(&file)
        .output()
        .expect("antt runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(
        stdout.contains(
            // (at the name `d1`, after its mark)
            ":7:8: DependsOnUnadmitted: 3 declarations that depend on `bad`, which was rejected, were not checked: d1, d2 (via d1), d3 (via d2)"
        ),
        "{stdout}"
    );
    assert_eq!(
        stdout.matches("DependsOnUnadmitted").count(),
        1,
        "one line for the cascade, not one per dependent: {stdout}"
    );
    assert!(
        err.contains("1 declaration(s) admitted, 4 rejected"),
        "{err}"
    );
}

/// `m` waits on `L.p`, and not on the file's own `p`, which stands later and waits on `m`. The line is the same from nothing and over the cache.
#[test]
fn a_cascade_does_not_take_another_modules_name_for_a_later_one_of_the_file() {
    let dir = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, std::path::PathBuf::from)
        .join(format!("antt-cli-cascade-namesake-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).expect("tmp dir");
    for (file, text) in [
        ("antt-project.json", "{ \"name\": \"c\" }\n"),
        ("src/Lib.antt", "pub mod L\npub mod X\n"),
        (
            "src/L.antt",
            "pub data N : Type 0 where\n  z : N\n\nbad : N\nbad = z z\n\npub p : N\np = bad\n",
        ),
        (
            "src/X.antt",
            "from c.L use N, z\nuse c.L as L\n\npub ok : N\nok = z\n\npub m : N\nm = L.p\n\npub n : N\nn = m\n\npub p : N\np = n\n",
        ),
    ] {
        common::write(dir.join(file), text).expect("write");
    }
    for run in 0..3 {
        let out = Command::new(common::antt_program())
            .args(["check", "."])
            .current_dir(&dir)
            .output()
            .expect("antt runs");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let line = "3 declarations that depend on another module's `p`, which was not admitted, were not checked: m, n (via m), p (via n)";
        assert!(stdout.contains(line), "run {run}: {stdout}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A declaration whose type mentions a rejected one only under a cofibration that can never hold does
/// not depend on it: nothing of the text that stands there is elaborated (docs/kernel/cubical.md
/// "Dead positions"). It is admitted with a note at the text, and no cascade starts.
#[test]
fn text_under_a_cofibration_that_never_holds_brings_no_dependency() {
    let dir = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, std::path::PathBuf::from)
        .join(format!("antt-cli-cascade-never-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp dir");
    common::scratch_project(&dir);
    let file = dir.join("CascadeNever.antt");
    // `bad` is rejected; w's type mentions bad where `i = 0` and `i = 1` both hold; u mentions w
    common::write(
        &file,
        "data ℕ : Type 0 where\n  zero : ℕ\n\ndata P : ℕ → Type 0 where\n  mk : (n : ℕ) → P n\n\nabbrev bad : ℕ\nbad = zero zero\n\nabbrev w : (i : 𝕀) → [ i = 0 ] → [ i = 1 ] → P bad\nw i = mk zero\n\nabbrev u : ℕ\nu = let x = w in zero\n",
    )
    .expect("write");
    let out = Command::new(common::antt_program())
        .arg("check")
        .arg(&file)
        .output()
        .expect("antt runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(
        stdout.contains(
            ":10:46: note: this stands under a face or hypothesis that can never hold here (with `i = 0` assumed it reads `0 = 1`), so it is not checked or used: the empty system `[ ]` stands for it"
        ),
        "{stdout}"
    );
    assert!(!stdout.contains("DependsOnUnadmitted"), "{stdout}");
    assert!(
        err.contains("4 declaration(s) admitted, 1 rejected"),
        "{err}"
    );
}

/// `antt check DIR` prints no goal block — each module's summary line carries its hole count —
/// while an error in any module is still printed in full; `antt check FILE` prints the named file's
/// goal blocks, and for a holed module it imports one line with the count and where to get them.
#[test]
fn goal_blocks_are_the_named_files_only() {
    let dir = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, std::path::PathBuf::from)
        .join(format!("antt-cli-goals-{}", std::process::id()));
    let src = dir.join("src");
    std::fs::create_dir_all(&src).expect("tmp dir");
    common::write(dir.join("antt-project.json"), "{ \"name\": \"probe\" }\n").expect("write");
    // A: two holes and one rejected declaration; B imports A and has one hole of its own
    common::write(
        src.join("A.antt"),
        "pub data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\nabbrev pub two : ℕ\ntwo = suc ?\n\nabbrev three : ℕ\nthree = suc (suc {! zero !})\n\nabbrev bad : ℕ\nbad = zero zero\n",
    )
    .expect("write");
    common::write(
        src.join("B.antt"),
        "from probe.A use ℕ, suc, two\n\nabbrev pub four : ℕ\nfour = suc ?f\n",
    )
    .expect("write");
    let run = |args: &[&std::ffi::OsStr]| {
        let out = Command::new(common::antt_program())
            .arg("check")
            .arg("--allow-holes")
            // (a project: keep the session from writing cache markers under ~/.cache/antt)
            .arg("--no-cache")
            .args(args)
            .current_dir(&dir)
            .output()
            .expect("antt runs");
        (common::said(&out.stdout), common::said(&out.stderr))
    };
    // the directory: no goal block anywhere; the error in full; counts on the summary lines
    let (stdout, stderr) = run(&[dir.as_os_str()]);
    assert!(
        !stdout.contains("goal ?"),
        "a directory check prints no goal block:\n{stdout}"
    );
    assert!(
        stdout.contains(
            "A.antt:12:12: TypeMismatch: too many arguments for this constructor (in `bad`)"
        ),
        "errors are printed in full:\n{stdout}"
    );
    assert!(
        stderr.contains("A.antt: 1 declaration(s) admitted, 1 rejected, 2 with holes (2 holes; admitted by their signatures: --allow-holes)"),
        "{stderr}"
    );
    assert!(
        stderr.contains("B.antt: 0 declaration(s) admitted, 0 rejected, 1 with holes (1 hole; admitted by their signatures: --allow-holes)"),
        "{stderr}"
    );
    // the file: its own goal block; the import's holes counted with where to list them, its error in full
    let (stdout, stderr) = run(&[std::ffi::OsStr::new("src/B.antt")]);
    assert!(
        stdout.contains("src/B.antt:4:12: goal ?f in `four`"),
        "{stdout}"
    );
    assert!(
        !stdout.contains("goal ? in `two`"),
        "an import's goals are not listed:\n{stdout}"
    );
    assert!(
        stdout.contains(
            "src/A.antt:12:12: TypeMismatch: too many arguments for this constructor (in `bad`)"
        ),
        "{stdout}"
    );
    assert!(
        stderr.contains("src/A.antt: module `probe.A` (imported) has 2 holes in 2 declaration(s), admitted by their signatures (--allow-holes); `antt check --allow-holes src/A.antt` shows them"),
        "{stderr}"
    );
}

/// A verdict reached under a raised limit is one a plain run may not reach, so a check that accepts
/// states each limit that is not the default on its closing line, and `antt report` under `trust`.
#[test]
fn limits_that_are_not_the_defaults_are_stated() {
    let dir = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, std::path::PathBuf::from)
        .join(format!("antt-cli-limits-{}", std::process::id()));
    // (the two lone files in a scratch library's folder, and the project beside that folder, not in it)
    let (surface, core, project) = (
        dir.join("lone/One.antt"),
        dir.join("lone/One.core.antt"),
        dir.join("p"),
    );
    for (file, text) in [
        (&surface, "data ℕ : Type 0 where\n  zero : ℕ\n"),
        (&core, "T : Type 1\nT = Type 0\n"),
        (&project.join("antt-project.json"), r#"{"name":"p"}"#),
        (
            &project.join("src/Two.antt"),
            "data Two : Type 0 where\n  ff tt : Two\n",
        ),
    ] {
        std::fs::create_dir_all(file.parent().expect("a parent")).expect("tmp dir");
        common::write(file, text).expect("write");
    }
    common::scratch_project(&dir.join("lone"));
    // stdout and stderr together
    let run = |args: &[&str], target: &std::path::Path| {
        let out = Command::new(common::antt_program())
            .args(args)
            .arg("--no-cache")
            .arg(target)
            .output()
            .expect("antt runs");
        assert_eq!(out.status.code(), Some(0), "{args:?}: {out:?}");
        String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned()
    };
    let default = antt_terms::store::Limits::on(antt_terms::StackBudget::UNLIMITED);
    let (steps, gib) = (default.max_steps, default.max_bytes >> 30);
    let said =
        |steps_used: u64| format!("{steps_used} steps (--step-limit; the default is {steps})");
    let bytes = format!("16GiB of values (--memory-limit; the default is {gib}GiB)");
    let (twice, half) = ((2 * steps).to_string(), (steps / 2).to_string());
    let raised = ["--step-limit", &twice, "--memory-limit", "16GiB"];
    let both = format!("; each task was allowed {} and {bytes}", said(2 * steps));
    for target in [&surface, &core, &project] {
        assert!(
            !run(&["check"], target).contains("each task was allowed"),
            "{target:?}"
        );
        assert!(
            run(&[&["check"], &raised[..]].concat(), target).contains(&both),
            "{target:?}"
        );
    }
    assert!(run(&[&["check", "--timings"], &raised[..]].concat(), &core).contains(&both));
    // one limit alone, a size that is no whole number of GiB, a lowered limit, a flag at the default
    let one = |args: &[&str]| run(&[&["check"], args].concat(), &surface);
    assert!(
        one(&["--memory-limit", "16GiB"]).contains(&format!("; each task was allowed {bytes}"))
    );
    assert!(one(&["--memory-limit", "1536MiB"]).contains("allowed 1536MiB of values"));
    assert!(
        one(&["--step-limit", &half])
            .contains(&format!("; each task was allowed {}", said(steps / 2)))
    );
    let at_the_default = [
        "--step-limit",
        &steps.to_string(),
        "--memory-limit",
        &format!("{gib}GiB"),
    ];
    assert!(!one(&at_the_default).contains("each task was allowed"));
    let trust = |args: &[&str]| {
        let out = run(&[&["report"], args].concat(), &surface);
        let doc: serde_json::Value = serde_json::from_str(&out).expect("the report is JSON");
        doc["trust"].clone()
    };
    let (plain, under) = (trust(&[]), trust(&raised));
    assert!(plain.get("limits").is_none(), "{plain}");
    assert!(trust(&at_the_default).get("limits").is_none());
    assert_eq!(
        under["limits"],
        serde_json::json!({"steps": 2 * steps, "parts_of_very_large_terms": 64 * steps, "memory_bytes": 16u64 << 30})
    );
    // (a raised limit leaves nothing unchecked)
    assert_eq!(
        (&plain["clean"], &under["clean"]),
        (&true.into(), &true.into())
    );
    std::fs::remove_dir_all(&dir).expect("the test's own directory");
}
