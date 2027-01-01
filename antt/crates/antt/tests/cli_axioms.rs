// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `axiom f : T` at the command line: the exit status, the lines after the summary, the report's fields; cold, warm and under
//! `-j`, across two libraries; that the list follows what a check rests on; which axioms a check accepts; that `antt fmt` keeps an axiom; and a core file's
//! lines and print.

mod common;

use std::path::PathBuf;
use std::process::{Command, Output};

const PROJECT: &str = r#"{"name":"top","src":"top/src","mounts":{"low":"low"},"axioms":["low.Base.given","top.Use.own"]}"#;
const TEXTS: &[(&str, &str)] = &[
    (
        "low/antt-project.json",
        r#"{"name":"low","axioms":["low.Base.given"]}"#,
    ),
    ("low/src/Lib.antt", "pub mod Base\npub mod Over\n"),
    (
        "low/src/Base.antt",
        "pub data Two : Type 0 where\n  a : Two\n  b : Two\n\naxiom pub given : Two\n\npub proved : Two\nproved = a\n",
    ),
    (
        "low/src/Over.antt",
        "from low.Base use Two, given\n\npub over : Two\nover = given\n",
    ),
    ("top/src/Lib.antt", "pub mod Use\npub mod Free\n"),
    (
        "top/src/Use.antt",
        "from low.Base use Two\nfrom low.Over use over\n\npub uses : Two\nuses = over\n\naxiom own {ℓ} : (A : Type ℓ) → A → A\n",
    ),
    (
        "top/src/Free.antt",
        "from low.Base use Two, proved\n\npub free : Two\nfree = proved\n",
    ),
];

struct Work(PathBuf);

impl Work {
    fn new(tag: &str) -> Work {
        let dir = option_env!("CARGO_TARGET_TMPDIR")
            .map_or_else(std::env::temp_dir, PathBuf::from)
            .join(format!("antt-cli-axioms-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let work = Work(dir);
        work.write(&[("antt-project.json", PROJECT)]);
        work.write(TEXTS);
        work
    }

    fn write(&self, texts: &[(&str, &str)]) {
        for (path, text) in texts {
            let path = self.0.join("project").join(path);
            std::fs::create_dir_all(path.parent().expect("it is in a folder")).expect("a folder");
            std::fs::write(path, text).expect("a file");
        }
    }

    fn antt(&self, args: &[&str]) -> Output {
        Command::new(common::antt_program())
            .current_dir(self.0.join("project"))
            .env("ANTT_CACHE_DIR", self.0.join("cache"))
            .env_remove("ANTT_CACHE_DEBUG")
            .args(args)
            .output()
            .expect("antt runs")
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The exit status, and the lines that tell of axioms.
fn told(out: &Output) -> (Option<i32>, Vec<String>) {
    let printed = String::from_utf8_lossy(&out.stderr);
    let lines = (printed.lines())
        .filter(|l| {
            l.contains(": axiom: ") || l.contains(" axiom, which") || l.contains(" axioms, which")
        })
        .map(|l| l.split_once(": ").map_or(l, |(_, rest)| rest).to_string());
    (out.status.code(), lines.collect())
}

/// A check of the project says the same cold, warm, with no cache and under `-j`: exit 0, a count, and a line for each axiom by its whole name.
#[test]
fn a_check_lists_every_axiom_whatever_it_opens() {
    let work = Work::new("dir");
    let wanted = (
        Some(0),
        vec![
            "what was checked declares or rests on 2 axioms, which nothing proves:".to_string(),
            "axiom: low.Base.given".to_string(),
            "axiom: top.Use.own".to_string(),
        ],
    );
    for (run, args) in [
        ("cold", &["check", "-j", "1", "."][..]),
        ("warm", &["check", "-j", "1", "."]),
        ("no cache", &["check", "--no-cache", "-j", "1", "."]),
        ("warm, on threads", &["check", "-j", "4", "."]),
        (
            "no cache, on threads",
            &["check", "--no-cache", "-j", "4", "."],
        ),
    ] {
        let out = work.antt(args);
        assert_eq!(
            told(&out),
            wanted,
            "{run}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    // cold, on threads
    std::fs::remove_dir_all(work.0.join("cache")).expect("the cache goes");
    let out = work.antt(&["check", "-j", "4", "."]);
    assert_eq!(
        told(&out),
        wanted,
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The summary line of `file`, after the file's name.
fn summary_of(out: &Output, file: &str) -> String {
    let printed = common::said(&out.stderr);
    let own = format!("{file}: ");
    (printed.lines())
        .filter(|l| l.contains(" declaration(s) admitted"))
        .find_map(|l| l.split_once(&own).map(|(_, rest)| rest.to_string()))
        .unwrap_or_else(|| panic!("no summary line of {file}: {printed}"))
}

/// A module's summary line counts the axioms that the module declares itself, beside what is admitted: where it is elaborated, where its cached file is
/// left unopened, and where that file is loaded. So does the line of a file that is checked by itself. A module that declares none has the line that it had.
#[test]
fn a_summary_line_counts_the_axioms_that_the_module_declares() {
    let work = Work::new("line");
    const ELABORATED: &str = " declaration(s) admitted, 0 rejected, 0 with holes";
    let (base, uses, over) = ("low/src/Base.antt", "top/src/Use.antt", "low/src/Over.antt");
    work.write(&[(
        uses,
        "from low.Base use Two\n\naxiom one : Two\n\naxiom other : Two\n\npub uses : Two\nuses = one\n",
    )]);
    for args in [
        &["check", "-j", "1", "."][..],
        &["check", "--no-cache", "-j", "4", "."],
    ] {
        let cold = work.antt(args);
        assert!(
            summary_of(&cold, base).starts_with(&format!("2{ELABORATED}, 1 axiom")),
            "{}",
            summary_of(&cold, base)
        );
        assert!(
            summary_of(&cold, uses).starts_with(&format!("1{ELABORATED}, 2 axioms")),
            "{}",
            summary_of(&cold, uses)
        );
        assert!(!summary_of(&cold, over).contains("axiom"));
    }
    let unopened = work.antt(&["check", "-j", "1", "."]);
    let said = summary_of(&unopened, base);
    assert!(
        said.starts_with("2 declaration(s) admitted, 1 axiom (unchanged since")
            && said.contains("was not opened"),
        "{said}"
    );
    let said = summary_of(&unopened, uses);
    assert!(
        said.starts_with("1 declaration(s) admitted, 2 axioms (unchanged since"),
        "{said}"
    );
    assert!(!summary_of(&unopened, over).contains("axiom"));
    // an edit above `Base`, for which its file is opened
    work.write(&[(
        over,
        "from low.Base use Two, given\n\npub over : Two\nover = given\n\npub again : Two\nagain = over\n",
    )]);
    let said = summary_of(&work.antt(&["check", "-j", "1", "."]), base);
    assert!(
        said.starts_with("2 declaration(s) admitted, 1 axiom (unchanged since")
            && said.contains("loaded from the cache"),
        "{said}"
    );
    // a file by itself, cold and warm
    for _ in 0..2 {
        let said = summary_of(&work.antt(&["check", uses]), uses);
        assert!(
            said.starts_with(&format!("1{ELABORATED}, 2 axioms")),
            "{said}"
        );
    }
}

/// A file's check lists what the file declares and what it rests on. `Free` imports `low.Base` and does not use its axiom: it is accepted, and
/// the report has the axiom among those that the imports reach.
#[test]
fn a_files_check_and_its_report() {
    let work = Work::new("file");
    let out = work.antt(&["check", "top/src/Use.antt"]);
    let (status, lines) = told(&out);
    assert_eq!(status, Some(0));
    assert_eq!(lines[1..], ["axiom: low.Base.given", "axiom: top.Use.own"]);
    for warm in [false, true] {
        let out = work.antt(&["report", "top/src/Use.antt"]);
        assert_eq!(out.status.code(), Some(0), "warm: {warm}");
        let doc: serde_json::Value = serde_json::from_slice(&out.stdout).expect("JSON");
        assert_eq!(doc["verdict"], "accepted:with-axioms");
        assert_eq!(
            doc["axioms"],
            serde_json::json!(["low.Base.given", "top.Use.own"])
        );
        assert_eq!(doc["trust"]["clean"], false);
        assert_eq!(doc["holes"]["declarations"], 0);
        let decl = |name: &str| {
            let all = doc["declarations"].as_array().expect("a list");
            (all.iter().find(|d| d["name"] == name))
                .unwrap_or_else(|| panic!("no {name}"))
                .clone()
        };
        assert_eq!(decl("own")["status"], "axiom");
        assert_eq!(decl("own")["assumed"], true);
        assert_eq!(decl("uses")["status"], "admitted");
        assert_eq!(
            decl("uses")["depends_on_axioms"],
            serde_json::json!(["low.Base.given"])
        );
        assert_eq!(decl("uses")["depends_on_holes"], serde_json::json!([]));
        let base = (doc["modules"].as_array().expect("a list").iter())
            .find(|m| m["name"] == "low.Base")
            .expect("low.Base");
        assert_eq!(base["verdict"], "accepted:with-axioms");
    }
    for cache in [&["--no-cache"][..], &[], &[]] {
        let free = |command| work.antt(&[&[command], cache, &["top/src/Free.antt"]].concat());
        assert_eq!(told(&free("check")), (Some(0), Vec::new()));
        let doc: serde_json::Value = serde_json::from_slice(&free("report").stdout).expect("JSON");
        assert_eq!(doc["verdict"], "accepted");
        assert!(doc.get("axioms").is_none());
        assert_eq!(doc["axioms_reached"], serde_json::json!(["low.Base.given"]));
        assert_eq!(doc["trust"]["assumed"], serde_json::json!([]));
        assert_eq!(doc["trust"]["clean"], !cache.is_empty());
        assert!(doc["declarations"][0].get("depends_on_axioms").is_none());
    }
}

/// What a library rests on follows the bodies below it. `top` cites an abstract lemma of `mid`, and reads nothing of it but its type. The lemma's proof
/// takes up an axiom, moves to another, and drops it; so does the proof of a private lemma behind it, and the type of a field. After each edit a check of
/// `top` alone says over the cache what it says with none: in the run after the edit, and in the next two, in which modules are left unopened and
/// stand as judged.
#[test]
fn what_a_library_rests_on_follows_the_bodies_below_it() {
    let work = Work::new("follows");
    work.write(&[
        ("antt-project.json", r#"{"name": "top", "src": "top/src", "mounts": {"low": "low", "mid": "mid"}, "axioms": ["low.Base.one", "low.Base.other"]}"#),
        ("low/antt-project.json", r#"{"name": "low", "axioms": ["low.Base.one", "low.Base.other"]}"#),
        ("mid/antt-project.json", r#"{"name": "mid", "mounts": {"low": "../low"}, "axioms": ["low.Base.one", "low.Base.other"]}"#),
        ("low/src/Lib.antt", "pub mod Base\n"),
        (
            "low/src/Base.antt",
            "pub data Two : Type 0 where\n  a : Two\n  b : Two\n\naxiom pub one : Two\n\naxiom pub other : Two\n",
        ),
        ("mid/src/Lib.antt", "pub mod Lemma\npub mod Passes\n"),
        (
            "mid/src/Passes.antt",
            "from low.Base use Two\nfrom mid.Lemma use lemma\n\npub passed : Two\npassed = lemma\n",
        ),
        ("top/src/Lib.antt", "pub mod Use\npub mod Free\n"),
        (
            "top/src/Use.antt",
            "from low.Base use Two\nfrom mid.Passes use passed\nfrom mid.Lemma use Box\n\npub uses : Two\nuses = passed\n\npub boxed : Box → Box\nboxed x = x\n",
        ),
        (
            "top/src/Free.antt",
            "from low.Base use Two\nfrom mid.Lemma use beside\n\npub free : Two\nfree = beside\n",
        ),
    ]);
    let lemma = |lemma: &str, behind: &str, index: &str| {
        format!(
            "from low.Base use Two\n\nbehind : Two\nbehind = {behind}\n\npub lemma : Two\nlemma = {lemma}\n\n\
             pub beside : Two\nbeside = low.Base.Two.a\n\npub unused : Two\nunused = low.Base.other\n\n\
             pub index : Two\nindex = {index}\n\npub record Box : Type 0 where\n  at : Path Two index index\n"
        )
    };
    let (a, one, other) = ("low.Base.Two.a", "low.Base.one", "low.Base.other");
    let edits: [(String, &[&str]); 7] = [
        (lemma(a, a, a), &[]),
        (lemma(one, a, a), &[one]),
        (lemma(other, a, a), &[other]),
        (lemma("behind", a, a), &[]),
        (lemma("behind", one, a), &[one]),
        (lemma("behind", one, other), &[one, other]),
        (lemma(a, one, a), &[]),
    ];
    for (k, (text, rests_on)) in edits.iter().enumerate() {
        work.write(&[("mid/src/Lemma.antt", text)]);
        let threads = if k % 2 == 0 { "1" } else { "4" };
        for cache in [&[][..], &[], &[], &["--no-cache"]] {
            let run =
                |command| work.antt(&[&[command, "-j", threads], cache, &["top/src"]].concat());
            let (status, lines) = told(&run("check"));
            let listed: Vec<&str> = (lines.iter())
                .filter_map(|l| l.strip_prefix("axiom: "))
                .collect();
            assert_eq!((status, &listed[..]), (Some(0), *rests_on), "edit {k}");
            let doc: serde_json::Value =
                serde_json::from_slice(&run("report").stdout).expect("JSON");
            let of = |name: &str| {
                let all = doc["modules"].as_array().expect("a list");
                let module = all.iter().find(|m| m["name"] == name).expect("a module");
                (module["verdict"].clone(), module["rests_on"].clone())
            };
            let (verdict, list) = match rests_on {
                [] => ("accepted", serde_json::Value::Null),
                _ => ("accepted:with-axioms", serde_json::json!(rests_on)),
            };
            assert_eq!(
                (&doc["verdict"], &doc["axioms"]),
                (&verdict.into(), &list),
                "edit {k}"
            );
            assert_eq!(doc["trust"]["assumed"], serde_json::json!(rests_on));
            assert_eq!(of("top.Use"), (verdict.into(), list), "edit {k}");
            assert_eq!(
                of("top.Free"),
                ("accepted".into(), serde_json::Value::Null),
                "edit {k}"
            );
            assert_eq!(doc["axioms_reached"], serde_json::json!([one, other]));
        }
    }
}

/// A hole beside an axiom is refused as ever, exit 1, and the axioms are listed all the same. `antt nf` says that its answer rests on axioms.
#[test]
fn a_hole_is_still_refused_and_nf_says_what_it_rests_on() {
    let work = Work::new("hole");
    let out = work.antt(&["nf", "top/src/Use.antt", "uses"]);
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(said.contains("this answer rests on 1 axiom(s)"), "{said}");
    assert!(!said.contains("--allow-holes"), "{said}");
    work.write(&[(
        "top/src/Free.antt",
        "from low.Base use Two, proved\n\npub free : Two\nfree = ?\n",
    )]);
    let (status, lines) = told(&work.antt(&["check", "-j", "1", "."]));
    assert_eq!(status, Some(1));
    assert_eq!(lines[1..], ["axiom: low.Base.given", "axiom: top.Use.own"]);
}

/// An answer about a name counts that name's axioms and no other; a name of the file comes before a mount's key; and no listed axiom is called idle while a body has a hole.
#[test]
fn answers_are_of_the_declaration_that_was_named() {
    let work = Work::new("named");
    let project = r#"{"name":"app","mounts":{"base":"../low"},"axioms":["low.Base.given"]}"#;
    let free = "from package.base.Base use Two, a, given\nuse package.base.Over\n\nabbrev base : Two\nbase = a\n\nlow : Type 1\nlow = Type 0\n";
    work.write(&[
        ("app/antt-project.json", project),
        ("app/src/Lib.antt", "pub mod Free\n"),
        ("app/src/Free.antt", free),
    ]);
    let said = |args: &[&str]| {
        let out = work.antt(args);
        [out.stdout, out.stderr].map(|it| String::from_utf8_lossy(&it).into_owned())
    };
    let asked = |cmd, name| said(&[cmd, "--no-cache", "app/src/Free.antt", name]);
    assert_eq!(asked("type", "base"), ["Two\n", ""]);
    let [_, note] = asked("nf", "low.Over.over");
    assert!(note.contains("this answer rests on 1 axiom(s)"), "{note}");
    let holed = format!("{free}\nboth : Two × Two\nboth = (given, ?)\n");
    let idle = || said(&["check", "--allow-holes", "app"])[1].contains("take it off the list");
    assert!(idle());
    work.write(&[("app/src/Free.antt", &holed)]);
    assert!(!idle());
    // (an axiom of the file counts for itself and its users alone)
    let uses = format!("{free}\nuses : Two\nuses = given\n");
    work.write(&[("app/src/Free.antt", &uses)]);
    for cmd in ["type", "nf", "print"] {
        assert_eq!(asked(cmd, "base")[1], "", "{cmd}");
        for name in ["uses", "low.Base.given", "given"] {
            let [_, note] = asked(cmd, name);
            assert!(note.contains("rests on 1 axiom(s)"), "{cmd} {name}: {note}");
        }
    }
    let [_, no] = asked("type", "low.Base.Two");
    assert!(no.contains("it is a type or a constructor"), "{no}");
    // (a definition of a mount that is spelled like a constructor of a child)
    work.write(&[
        ("app/src/Lib.antt", "pub mod Free\nmod base\n"),
        ("app/src/base.antt", "pub mod Over\n"),
        (
            "app/src/base/Over.antt",
            "pub data D : Type 0 where\n  over : D\n",
        ),
    ]);
    let lib = "pub mod Free\nmod base\nuse base.Over\nuse package.base.Over as O\n";
    work.write(&[("app/src/Lib.antt", lib)]);
    let [_, note] = said(&["nf", "--no-cache", "app/src/Lib.antt", "base.Over.over"]);
    assert!(note.contains("rests on 1 axiom(s)"), "{note}");
    // (an imported name whose kernel name also reads as a path to a definition of a child)
    work.write(&[
        (
            "app/src/Lib.antt",
            "mod low\nuse low.Base\nfrom package.base.Base use given as g\n",
        ),
        ("app/src/low.antt", "pub mod Base\n"),
        (
            "app/src/low/Base.antt",
            "pub given : Type 1\ngiven = Type 0\n",
        ),
    ]);
    let [its_type, _] = said(&["type", "--no-cache", "app/src/Lib.antt", "g"]);
    assert!(its_type.ends_with("Two\n"), "{its_type}");
}

/// A definition becomes an axiom, and an axiom a definition or a hole, under users that hang on which it is: `simp (e, f)` in another module opens
/// the calls of an `abbrev f` and refuses an axiom `f`, `rw (e, f)` notes it, and an `unfolding f` line in its own module draws a note at an axiom alone. After each
/// edit a check from the cache says what a check with no cache says. (To the kernel's hashes some of these edits are nothing: an `abbrev`
/// that becomes an axiom keeps its interface, and a hole that becomes one keeps its body's hash too. The row says which it is.)
#[test]
fn what_hangs_on_an_axiom_follows_when_it_becomes_one_or_ceases_to_be() {
    let work = Work::new("becomes");
    let low = |f: &str| {
        format!(
            "pub data Two : Type 0 where\n  a : Two\n  b : Two\n\naxiom pub c : Two\n\naxiom pub d : Two\n\n\
             axiom pub e : Path Two c d\n\n{f}\n\npub k : Two\nunfolding f\nk = f a\n"
        )
    };
    work.write(&[
        (
            "antt-project.json",
            r#"{"name":"t","src":"t","axioms":["t.Low.c","t.Low.d","t.Low.e","t.Low.f"]}"#,
        ),
        ("t/Lib.antt", "mod Low\nmod Top\n"),
        (
            "t/Top.antt",
            "from t.Low use Two, c, d, e, f\n\npub g : Path Two (f c) d\ng = simp (e, f) (λ _. d)\n\npub h : Path Two c d\nh = rw (e, f) (λ _. d)\n",
        ),
    ]);
    // what a run says at a place of a text, its errors and notes, with the indented lines that go on from them
    let said = |out: &Output| -> Vec<String> {
        let printed = [&out.stdout[..], &out.stderr[..]].concat();
        (String::from_utf8_lossy(&printed).lines())
            .filter(|l| {
                let place = l.split_once(".antt:").map_or("", |(_, rest)| rest);
                place.starts_with(|c: char| c.is_ascii_digit()) || l.starts_with(' ')
            })
            .map(str::to_string)
            .collect()
    };
    let (abbrev, axiom) = (
        "abbrev pub f : Two → Two\nf x = x",
        "axiom pub f : Two → Two",
    );
    let (shut, hole) = (
        "unfoldable pub f : Two → Two\nf x = x",
        "pub f : Two → Two\nf = ?",
    );
    let (mut statuses, mut notes) = (Vec::new(), Vec::new());
    for (k, f) in [
        abbrev, axiom, abbrev, shut, axiom, hole, axiom, hole, abbrev,
    ]
    .into_iter()
    .enumerate()
    {
        work.write(&[("t/Low.antt", &low(f))]);
        let threads = if k % 2 == 0 { "1" } else { "4" };
        // (with the flag, and where no hole stands also without it: the two share the cache's folder)
        for flags in [&["--allow-holes"][..], &[][..]] {
            if f == hole && flags.is_empty() {
                continue;
            }
            let run = |more: &[&str]| {
                work.antt(&[&["check", "-j", threads], flags, more, &["."]].concat())
            };
            let (warm, fresh) = (run(&[]), run(&["--no-cache"]));
            assert_eq!(warm.status.code(), fresh.status.code(), "{f} {flags:?}");
            assert_eq!(told(&warm), told(&fresh), "{f} {flags:?}");
            assert_eq!(said(&warm), said(&fresh), "{f} {flags:?}");
            if !flags.is_empty() {
                statuses.push(fresh.status.code());
                notes.push(
                    said(&fresh)
                        .iter()
                        .any(|l| l.contains("is an axiom, which has no body: on this")),
                );
            }
        }
    }
    // (so that the test cannot come to hold nothing: the list refuses the axiom, the hole, and the definition that does not unfold where the user stands;
    // the note comes at the axiom alone)
    let refused: Vec<bool> = statuses.iter().map(|s| *s == Some(1)).collect();
    assert_eq!(
        refused,
        [false, true, false, true, true, true, true, true, false],
        "{statuses:?}"
    );
    assert_eq!(
        notes,
        [false, true, false, false, true, false, true, false, false]
    );
}

/// The lines of `out` that refuse an axiom, or warn of one that the project file lists.
fn refusals(out: &Output) -> Vec<String> {
    (common::said(&out.stderr).lines())
        .filter(|l| l.contains(": AxiomNotAccepted: ") || l.contains("warning: \"axioms\""))
        .map(str::to_string)
        .collect()
}

/// Every file of the cache, with its bytes.
fn cached(work: &Work) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    (std::fs::read_dir(work.0.join("cache")).expect("a cache"))
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.is_file())
        .map(|path| (path.clone(), std::fs::read(path).expect("a file")))
        .collect()
}

/// An axiom is taken off the project file's list, and nothing else is edited. The next check elaborates nothing and writes nothing, and is refused in the words
/// of a check with no cache. The flag accepts the axiom for one run. With the name back on the list the check passes again.
#[test]
fn an_axiom_that_is_taken_off_the_list_refuses_the_next_check_from_the_cache() {
    let work = Work::new("taken-off");
    let check = |more: &[&str]| work.antt(&[&["check", "-j", "1"], more, &["."]].concat());
    for _ in 0..2 {
        assert_eq!(check(&[]).status.code(), Some(0));
    }
    let before = cached(&work);
    let without = PROJECT.replace(r#""low.Base.given","#, "");
    work.write(&[("antt-project.json", &without)]);
    let (warm, cold) = (check(&[]), check(&["--no-cache"]));
    assert_eq!((warm.status.code(), cold.status.code()), (Some(1), Some(1)));
    assert_eq!(
        refusals(&warm),
        [
            "./antt-project.json: AxiomNotAccepted: this check does not accept the axiom `low.Base.given`, which the modules `low.Base`, `low.Over` and `top.Use` \
             declare or rest on. To accept it, add \"low.Base.given\" to the list \"axioms\" at the top of antt-project.json, or pass `--allow-axioms low.Base.given` to `antt check`"
        ]
    );
    assert_eq!(refusals(&warm), refusals(&cold));
    let said = String::from_utf8_lossy(&warm.stderr).into_owned();
    assert!(
        said.contains("6 module(s), 3 over an axiom that is not accepted,")
            && !said.contains(" rejected, ")
            && !said.contains("not admitted in full"),
        "{said}"
    );
    let doc = work.antt(&["report", "."]).stdout;
    let doc: serde_json::Value = serde_json::from_slice(&doc).expect("JSON");
    assert_eq!(doc["verdict"], "rejected:user");
    assert_eq!(
        doc["axioms_not_accepted"],
        serde_json::json!(["low.Base.given"])
    );
    let flagged = check(&["--allow-axioms", "low.Base.given"]);
    assert_eq!(
        (flagged.status.code(), refusals(&flagged)),
        (Some(0), Vec::new())
    );
    work.write(&[("antt-project.json", PROJECT)]);
    assert_eq!(check(&[]).status.code(), Some(0));
    assert!(before == cached(&work), "a file of the cache was written");
}

/// A file is refused at the axiom that it declares, and at the first declaration that rests on another module's. A file that imports the axiom's module and
/// rests on nothing passes with no list. A library's own project file accepts nothing for a project that lists the library. A listed name on which nothing
/// rests draws a warning, and a list of another form stops the run.
#[test]
fn a_file_and_the_list() {
    let work = Work::new("list");
    let listing = |list: &str| PROJECT.replace(r#"["low.Base.given","top.Use.own"]"#, list);
    work.write(&[
        ("antt-project.json", &listing("[]")),
        (
            "low/antt-project.json",
            r#"{"name":"low","axioms":["low.Base.given"]}"#,
        ),
    ]);
    let out = work.antt(&["check", "top/src/Use.antt"]);
    let begins: Vec<String> = (refusals(&out).iter())
        .map(|l| l.split(". To accept").next().unwrap_or(l).to_string())
        .collect();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        begins,
        [
            "top/src/Use.antt:4:5: AxiomNotAccepted: this check does not accept the axiom `low.Base.given`, on which `uses` rests",
            "top/src/Use.antt:7:7: AxiomNotAccepted: this check does not accept the axiom `top.Use.own`",
        ]
    );
    let status = |args: &[&str]| work.antt(args).status.code();
    assert_eq!(status(&["check", "top/src/Free.antt"]), Some(0));
    assert_eq!(status(&["check", "low"]), Some(0));
    assert_eq!(status(&["nf", "top/src/Use.antt", "uses"]), Some(0));
    let more = listing(r#"["low.Base.given","top.Use.own","low.Base.gone"]"#);
    work.write(&[("antt-project.json", &more)]);
    let out = work.antt(&["check", "."]);
    assert_eq!(out.status.code(), Some(0));
    assert!(
        matches!(&refusals(&out)[..], [one] if one.contains("lists \"low.Base.gone\"")),
        "{:?}",
        refusals(&out)
    );
    work.write(&[("antt-project.json", &listing(r#""low.Base.given""#))]);
    assert_eq!(status(&["check", "."]), Some(2));
}

/// A goal shows a built-in axiom by its path in a file that has no `use` line for it. That text reads back. What it states then rests on the axiom, cold and
/// warm, and is refused where the axiom is not accepted.
#[test]
fn a_built_in_axiom_is_read_by_the_path_that_a_goal_shows() {
    let work = Work::new("path");
    let top = |ty: &str, body: &str| {
        format!(
            "from t.Low use decided\n\npub same : (P : Type 0) (h : IsProp P) → {ty}\nsame P h = {body}\n"
        )
    };
    work.write(&[
        (
            "antt-project.json",
            r#"{"name":"t","src":"t"}"#,
        ),
        ("t/Lib.antt", "mod Low\nmod Top\n"),
        (
            "t/Low.antt",
            "from Prim.Axiom use lem\n\nabbrev pub decided : (P : Type 0) → IsProp P → Dec P\ndecided P h = lem P h\n",
        ),
        (
            "t/Top.antt",
            &top("Path (Dec P) (decided P h) (decided P h)", "?"),
        ),
    ]);
    let shown = "Path (Dec P) (Prim.Axiom.lem {0} P h) (Prim.Axiom.lem {0} P h)";
    let out = work.antt(&["check", "t/Top.antt"]);
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(said.contains("from Prim.Axiom use lem"), "{said}");
    work.write(&[("t/Top.antt", &top(shown, "λ _. decided P h"))]);
    for cache in [&[][..], &[], &["--no-cache"]] {
        let check = |more: &[&str]| work.antt(&[&["check"], cache, more, &["t/Top.antt"]].concat());
        let (status, lines) = told(&check(&["--allow-axioms", "Prim.Axiom.lem"]));
        assert_eq!(status, Some(0), "{cache:?}");
        assert_eq!(lines[1..], ["axiom: Prim.Axiom.lem"]);
        let refused = check(&[]);
        assert_eq!(
            (refused.status.code(), refusals(&refused).len()),
            (Some(1), 1)
        );
    }
}

/// A core file: `antt check` lists its axioms, and passes if the flag names them all. `antt print` writes a text that checks and prints the same.
#[test]
fn a_core_file_lists_its_axioms_and_its_print_reads_back() {
    let work = Work::new("core");
    let text = "axiom A : Type 1\n\naxiom pick {α} : (X : Type α) → X → X\n\nuses : A → A\nuses = λ a. (pick {1}) A a\n";
    work.write(&[("a.core.antt", text)]);
    let out = work.antt(&["check", "--allow-axioms", "A", "a.core.antt"]);
    assert_eq!((out.status.code(), refusals(&out).len()), (Some(1), 1));
    let out = work.antt(&["check", "--allow-axioms", "A,pick", "a.core.antt"]);
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(0), "{said}");
    assert_eq!(
        said.lines().collect::<Vec<_>>(),
        [
            "a.core.antt: it declares 2 axioms, which nothing proves:",
            "a.core.antt: axiom: A",
            "a.core.antt: axiom: pick",
        ]
    );
    let printed = work.antt(&["print", "a.core.antt"]).stdout;
    let printed = String::from_utf8(printed).expect("a text");
    assert!(
        printed.contains("axiom A : Type 1\n") && printed.contains("axiom pick {α} : "),
        "{printed}"
    );
    work.write(&[("b.core.antt", &printed)]);
    let again = work.antt(&["check", "--allow-axioms", "A,pick", "b.core.antt"]);
    assert_eq!(again.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&work.antt(&["print", "b.core.antt"]).stdout),
        printed
    );
}

/// `antt fmt` leaves a formatted axiom as it is, and puts an unformatted one in that form.
#[test]
fn fmt_keeps_an_axiom() {
    let work = Work::new("fmt");
    let out = work.antt(&["fmt", "--check", "low/src/Base.antt", "top/src/Use.antt"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    work.write(&[("low/src/Base.antt", "pub data Two : Type 0 where\n  a : Two\n  b : Two\naxiom   pub given :   Two\npub proved : Two\nproved = a\n")]);
    let out = work.antt(&["fmt", "--stdout", "low/src/Base.antt"]);
    assert_eq!(String::from_utf8_lossy(&out.stdout), TEXTS[2].1);
}

/// The project `app` mounts `low`, which lies outside its folder. A check of the whole project passes with no list while `app`'s own code rests on
/// no axiom, and a note names `low`'s. It is refused once that code rests on one. Each step says the same cold, warm and with no cache.
#[test]
fn an_outside_dependencys_axioms_count_by_use() {
    let work = Work::new("outside");
    let project = r#"{"name":"app","mounts":{"low":"../low"}}"#;
    let main = |body: &str| format!("from low.Base use Two\n\npub it : Two\nit = {body}\n");
    work.write(&[
        ("app/antt-project.json", project),
        ("app/src/Lib.antt", "pub mod Main\n"),
    ]);
    let note = |out: &Output| -> Vec<String> {
        (String::from_utf8_lossy(&out.stderr).lines())
            .filter_map(|l| Some(l.split_once(": note: ")?.1.to_string()))
            .collect()
    };
    for (body, rests) in [
        ("low.Base.proved", false),
        ("low.Over.over", true),
        ("low.Base.proved", false),
    ] {
        work.write(&[("app/src/Main.antt", &main(body))]);
        for more in [&[][..], &[], &["-j", "4"], &["--no-cache"]] {
            let out = work.antt(&[&["check"], more, &["app"]].concat());
            let doc = work.antt(&[&["report"], more, &["app"]].concat()).stdout;
            let doc: serde_json::Value = serde_json::from_slice(&doc).expect("JSON");
            let given = serde_json::json!(["low.Base.given"]);
            if rests {
                assert_eq!(out.status.code(), Some(1), "{more:?}");
                assert!(
                    matches!(&refusals(&out)[..], [one] if one.contains("which the module `app.Main` declares or rests on")),
                    "{:?}",
                    refusals(&out)
                );
                assert_eq!(note(&out), [""; 0]);
                assert_eq!(doc["axioms_not_accepted"], given);
                assert!(doc.get("axioms_only_in_dependencies").is_none());
            } else {
                assert_eq!(told(&out), (Some(0), Vec::new()), "{more:?}");
                assert_eq!(
                    note(&out),
                    [
                        "only dependencies outside this folder declare or rest on low.Base.given; this project's own libraries do not"
                    ]
                );
                assert_eq!(doc["verdict"], "accepted");
                assert_eq!(doc["axioms_only_in_dependencies"], given);
            }
        }
    }
    // what is refused in the dependency still fails the run
    let over = TEXTS[3];
    work.write(&[(over.0, &over.1.replace("= given", "= Two"))]);
    assert_eq!(work.antt(&["check", "app"]).status.code(), Some(1));
}

/// A library counts in full if it lies in the project's folder as its path is written or on disk, however the project is named.
#[test]
#[cfg(unix)] // (links)
fn what_is_no_outside_dependency() {
    let work = Work::new("inside");
    let project = |low: &str| format!(r#"{{"name":"app","mounts":{{"low":"{low}"}}}}"#);
    work.write(&[("app/src/Lib.antt", "")]);
    for (path, text) in &TEXTS[..4] {
        work.write(&[(&path.replace("low/", "app/in/"), text)]);
    }
    for (to, link) in [("../low", "app/out"), ("app/in", "back"), ("app", "alias")] {
        std::os::unix::fs::symlink(to, work.0.join("project").join(link)).expect("a link");
    }
    for (low, status) in [
        ("../low", 0),
        ("in", 1),
        ("../app/in", 1),
        ("out", 1),
        ("../back", 1),
    ] {
        work.write(&[("app/antt-project.json", &project(low))]);
        for named in ["app", "alias", "app/antt-project.json"] {
            let out = work.antt(&["check", named]);
            let found = (out.status.code(), refusals(&out).len());
            let wanted = (Some(status), status as usize);
            assert_eq!(found, wanted, "{named}: {low}");
        }
    }
    // (a link to the project file, from a folder beside the project's)
    work.write(&[("app/antt-project.json", &project("../app/in"))]);
    std::fs::create_dir(work.0.join("project/other")).expect("a folder");
    for name in ["antt-project.json", "src"] {
        let link = work.0.join("project/other").join(name);
        std::os::unix::fs::symlink(format!("../app/{name}"), link).expect("a link");
    }
    assert_eq!(refusals(&work.antt(&["check", "other"])).len(), 1);
    // (a project file that is named with no folder before it)
    let bare = |low: &str| {
        let text = project(low).replace(r#""mounts""#, r#""src":"app/src","mounts""#);
        work.write(&[("antt-project.json", &text)]);
        work.antt(&["check", "antt-project.json"]).status.code()
    };
    std::fs::remove_file(work.0.join("project/app/antt-project.json")).expect("removed");
    std::fs::rename(work.0.join("project/low"), work.0.join("low")).expect("moved");
    assert_eq!((bare("../low"), bare("app/in")), (Some(0), Some(1)));
}

/// E269: behind a name that is both a module and a type, an operator in infix form meant the module's, and in prefix
/// form the type's member. A false equation passed. `antt check` now refuses the infix form where the type has a member
/// of that name, unless both mean one definition, and says which two it is torn between.
mod covered_module_operator {
    use super::common;

    use std::path::PathBuf;
    use std::process::Command;

    const BASE: &str = "pub data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\
infix 4 ◌≡◌\nabbrev pub ◌≡◌ {a} : {A : Type a} → A → A → Type a\n◌≡◌ {A = A} x y = Path A x y\n\
abbrev pub refl {a} : {A : Type a} → {x : A} → x ≡ x\nrefl {x = x} = λ i. x\n";

    /// The type `M` has the constructor `◌∷◌`; the module `M` has an operator of that name that returns its second operand.
    const TYPE: &str = "from lib.Base use ℕ\npub data M : Type 0 where\n  nil : M\n  infixr 5 ◌∷◌\n  ◌∷◌ : ℕ → M → M\n";
    const MODULE: &str = "from lib.Base use ℕ\nfrom lib.T use M as Ty\ninfixr 5 ◌∷◌\nabbrev pub ◌∷◌ : ℕ → Ty → Ty\n◌∷◌ x t = t\n";

    /// A library `lib` with the modules `Base`, `T`, `M`, and the module `Test` of the given text. Returns its folder.
    fn project(tag: &str, test: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("antt-e269-{tag}-{}", common::unique()));
        let files = [
            ("antt-project.json", "{\"name\": \"lib\"}"),
            (
                "src/Lib.antt",
                "pub mod Base\npub mod T\npub mod M\npub mod Test\n",
            ),
            ("src/Base.antt", BASE),
            ("src/T.antt", TYPE),
            ("src/M.antt", MODULE),
            ("src/Test.antt", test),
        ];
        std::fs::create_dir_all(dir.join("src")).expect("the folder is made");
        for (name, text) in files {
            common::write(dir.join(name), text).expect("written");
        }
        dir
    }

    fn check(dir: &PathBuf, flags: &[&str]) -> (i32, String) {
        let out = Command::new(common::antt_program())
            .arg("check")
            .args(flags)
            .arg(".")
            .current_dir(dir)
            .env("ANTT_CACHE_DIR", dir.join("cache"))
            .output()
            .expect("antt runs");
        let said =
            [out.stdout, out.stderr].map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
        (out.status.code().unwrap_or(-1), said.join("\n"))
    }

    const PREAMBLE: &str = "from lib.T use M, nil\nfrom lib.Base use ℕ, zero, ◌≡◌, refl\n";

    /// The infix form means the module's operator, so `nil ≡ zero M.∷ nil` was proved by `refl`: false as the type's member
    /// reads it. Refused now, with and without the cache, and the message names both.
    #[test]
    fn the_infix_form_behind_a_shared_name_is_refused() {
        let text =
            format!("use lib.M\n{PREAMBLE}\npub claim : nil ≡ (zero M.∷ nil)\nclaim = refl\n");
        for flags in [&[][..], &["--no-cache"]] {
            let dir = project("infix", &text);
            let (code, said) = check(&dir, flags);
            assert_eq!(code, 1, "{flags:?}: {said}");
            assert!(
                said.contains("is a member of `M`, which covers the module's"),
                "{said}"
            );
        }
    }

    /// The prefix form was always the type's member, and stays refused as the false equation it is; the infix form of the
    /// module, brought in under another name, is the module's operator and is accepted.
    #[test]
    fn the_module_is_reached_under_another_name_or_the_member_in_prefix_form() {
        let text = format!(
            "use lib.M as Other\n{PREAMBLE}\npub keeps : nil ≡ (zero Other.∷ nil)\nkeeps = refl\n"
        );
        let (code, said) = check(&project("renamed", &text), &["--no-cache"]);
        assert_eq!(code, 0, "{said}");
        let text =
            format!("use lib.M\n{PREAMBLE}\npub claim : nil ≡ M.◌∷◌ zero nil\nclaim = refl\n");
        let (code, said) = check(&project("prefix", &text), &["--no-cache"]);
        assert_eq!(code, 1, "{said}");
        assert!(said.contains("TypeMismatch"), "{said}");
    }

    /// Where the module's operator IS the type's constructor, both forms mean one thing and the infix form stays accepted.
    #[test]
    fn a_module_that_passes_on_the_constructor_keeps_the_infix_form() {
        let list = "from lib.Base use ℕ\npub data L : Type 0 where\n  nil : L\n  infixr 5 ◌∷◌\n  ◌∷◌ : ℕ → L → L\n";
        let text = "use lib.L\nfrom lib.L use L\nfrom lib.Base use ℕ, zero\n\npub term : L\nterm = zero L.∷ L.nil\n";
        let dir = project("same", text);
        common::write(dir.join("src/L.antt"), list).expect("written");
        common::write(
            dir.join("src/Lib.antt"),
            "pub mod Base\npub mod T\npub mod M\npub mod L\npub mod Test\n",
        )
        .expect("written");
        let (code, said) = check(&dir, &["--no-cache"]);
        assert_eq!(code, 0, "{said}");
    }
}
