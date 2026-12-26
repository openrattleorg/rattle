// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A cached module's INTERFACE line is bytes: it says which kernel item each of the module's names
//! stands for, and an importer's text is read through it. With the module's kernel items left
//! honest, so that the kernel's re-check of them passes, and
//! the file's digest made again, a forged
//! line that nothing held would have an honest importer, elaborated afresh under plain `antt check`, admitted for
//! statements that are false as written. So every row
//! is held to the item the kernel knows by the row's own name.

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const A: &str = "pub data Empty : Type 0 where

pub data Unit : Type 0 where
  tt : Unit

pub data Bool : Type 0 where
  true false : Bool

abbrev pub not : Bool → Bool
not true = false
not false = true

abbrev pub idb : Bool → Bool
idb b = b

pub record Pair : Type 0 where
  pub fst : Bool
  pub snd : Bool

-- (a field takes no name in the module's block: this is another `fst`)
abbrev pub fst : Pair → Bool
fst p = p.snd

pub data Is : Bool → Type 0 where
  yes : Is true
";

/// Each of these is false, or ill typed, as written: a check from source rejects all four.
const B: &str = "from t.A use Empty, Unit, tt, Bool, true, false, not, idb, Pair, fst

abbrev pub claim1 : Id Bool true false
claim1 = refl

abbrev pub claim2 : Empty
claim2 = tt

abbrev pub claim3 : (b : Bool) → Id Bool (not b) b
claim3 b = refl

abbrev pub claim4 : (p : Pair) → Id Bool (fst p) p.fst
claim4 p = refl
";

fn fresh(tag: &str) -> PathBuf {
    option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join(format!(
            "antt-test-forged-interface-{tag}-{}",
            common::unique()
        ))
}

fn antt(project: &Path, cache: &Path, args: &[&str]) -> Output {
    Command::new(common::antt_program())
        .current_dir(project)
        .env("ANTT_CACHE_DIR", cache)
        .env_remove("ANTT_CACHE_DEBUG")
        .args(args)
        .output()
        .expect("antt runs")
}

/// A's artifact under `dir`.
fn artifact_of_a(dir: &Path) -> PathBuf {
    (files_under(dir).into_iter())
        .find(|p| p.file_name().is_some_and(|n| n == "t.A.oantt"))
        .unwrap_or_else(|| panic!("no artifact of A under {}", dir.display()))
}

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let (mut todo, mut files) = (vec![dir.to_path_buf()], Vec::new());
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).expect("a directory").flatten() {
            match e.path() {
                p if p.is_dir() => todo.push(p),
                p => files.push(p),
            }
        }
    }
    files
}

/// The artifact at `path` with its interface object changed by `change` and its digest line made
/// again, as whoever can write the cache directory can.
fn forge(path: &Path, change: &dyn Fn(&mut serde_json::Value)) {
    let bytes = std::fs::read(path).expect("the artifact");
    let (mut head, mut pos) = (String::new(), 0);
    while bytes[pos..].starts_with(b"--@ ") {
        let end = pos
            + bytes[pos..]
                .iter()
                .position(|&b| b == b'\n')
                .expect("a line")
            + 1;
        let line = std::str::from_utf8(&bytes[pos..end]).expect("text");
        pos = end;
        if let Some(json) = line.strip_prefix("--@ interface ") {
            let mut iface: serde_json::Value = serde_json::from_str(json).expect("JSON");
            let before = iface.clone();
            change(&mut iface);
            assert_ne!(iface, before, "the forgery changed nothing");
            head += &format!("--@ interface {iface}\n");
            continue;
        }
        head += line;
        if line.starts_with("--@ body ") {
            break;
        }
    }
    let mut out = head.into_bytes();
    out.extend_from_slice(&bytes[pos..]);
    let out = antt_elab::artifact::resealed(&out).expect("a body line");
    common::write(path, out).expect("written");
}

fn row<'a>(iface: &'a mut serde_json::Value, name: &str) -> &'a mut serde_json::Value {
    (iface["globals"].as_array_mut().expect("globals").iter_mut())
        .find(|g| g["name"] == name)
        .unwrap_or_else(|| panic!("no row {name}"))
}

#[test]
fn a_forged_interface_does_not_change_what_an_importers_names_mean() {
    // what is forged, a word of the refusal it must meet, and the forgery
    type Forgery = (&'static str, &'static str, fn(&mut serde_json::Value));
    let forgeries: [Forgery; 21] = [
        // the audit's three at once, then one by one
        ("the audit's", "stands for the kernel's", |j| {
            row(j, "false")["kernel"]["con"] = 0.into();
            row(j, "Empty")["kernel"]["data"] = "t.A.Unit".into();
            row(j, "not")["kernel"]["def"] = "t.A.idb".into();
        }),
        (
            "`false` is the kernel's `true`",
            "the kernel's constructor `t.A.true`, not `t.A.false`",
            |j| row(j, "false")["kernel"]["con"] = 0.into(),
        ),
        (
            "`Empty` is the kernel's `Unit`",
            "the kernel's sort `t.A.Unit`, not `t.A.Empty`",
            |j| row(j, "Empty")["kernel"]["data"] = "t.A.Unit".into(),
        ),
        (
            "`not` is the kernel's `idb`",
            "the kernel's definition `t.A.idb`, not `t.A.not`",
            |j| row(j, "not")["kernel"]["def"] = "t.A.idb".into(),
        ),
        // a constructor number the declaration has not (once a panic)
        (
            "constructor 7 of `Bool`",
            "a constructor the kernel does not hold",
            |j| row(j, "false")["kernel"]["con"] = 7.into(),
        ),
        // the same exchanges made one step nearer the importer
        (
            "the rows `not` and `idb` exchange the names they answer to",
            "entered in scope under another name",
            |j| {
                row(j, "not")["scope_name"] = "idb".into();
                row(j, "idb")["scope_name"] = "not".into();
            },
        ),
        (
            "the rows `not` and `idb` exchange names whole",
            "stands for the kernel's definition",
            |j| {
                row(j, "not")["name"] = "tmp".into();
                row(j, "idb")["name"] = "not".into();
                row(j, "tmp")["name"] = "idb".into();
            },
        ),
        (
            "the exports `not` and `idb` exchange rows",
            "the export `",
            |j| {
                let exports = j["exports"].as_array_mut().expect("exports");
                let at = |exports: &[serde_json::Value], n: &str| {
                    (exports.iter().position(|e| e["spelling"] == n)).expect("exported")
                };
                let (a, b) = (at(exports, "not"), at(exports, "idb"));
                let (ga, gb) = (exports[a]["global"].clone(), exports[b]["global"].clone());
                exports[a]["global"] = gb;
                exports[b]["global"] = ga;
            },
        ),
        (
            "`false` is a constructor of `Unit`'s row",
            "not the type the kernel's constructor belongs to",
            |j| {
                let unit = (j["globals"].as_array().expect("globals").iter())
                    .position(|g| g["name"] == "Unit")
                    .expect("Unit");
                row(j, "false")["kind"]["con"] = unit.into();
            },
        ),
        // the export `fst`, the module's own definition, pointed at the field `Pair.fst`, which the
        // scope checker also knows as `fst`: claim4
        (
            "the export `fst` is of the field",
            "is of the field `Pair.fst`",
            |j| {
                let field = (j["globals"].as_array().expect("globals").iter())
                    .position(|g| g["name"] == "Pair.fst")
                    .expect("the field");
                let exports = j["exports"].as_array_mut().expect("exports");
                (exports.iter_mut().find(|e| e["spelling"] == "fst")).expect("exported")["global"] =
                    field.into();
            },
        ),
        ("sort 3 of `Bool`", "a sort the kernel does not hold", |j| {
            row(j, "Bool")["kernel"]["sort"] = 3.into()
        }),
        (
            "`not` is a sort",
            "is of one kind and the kernel item it stands for of another",
            |j| row(j, "not")["kind"] = "sort".into(),
        ),
        ("`Pair` is the kernel's `Bool`", "no record", |j| {
            row(j, "Pair")["kernel"]["record"] = "t.A.Bool".into()
        }),
        (
            "the fields exchange projections",
            "the kernel's projection `t.A.Pair.snd`, not `t.A.Pair.fst`",
            |j| {
                row(j, "Pair.fst")["kernel"]["fieldfn"] = "t.A.Pair.snd".into();
                row(j, "Pair.snd")["kernel"]["fieldfn"] = "t.A.Pair.fst".into();
            },
        ),
        (
            "the fields exchange indices",
            "which is not the field of that name",
            |j| {
                row(j, "Pair.fst")["kind"]["index"] = 1.into();
                row(j, "Pair.snd")["kind"]["index"] = 0.into();
            },
        ),
        (
            "field 9 of `Pair`",
            "which is not the field of that name",
            |j| row(j, "Pair.snd")["kind"]["index"] = 9.into(),
        ),
        (
            "a second row for `true`",
            "that an earlier row stands for",
            |j| {
                let again = row(j, "true").clone();
                j["globals"].as_array_mut().expect("globals").push(again);
            },
        ),
        (
            "`Bool` and `Unit` exchange a derived definition",
            "the derived definition `t.A.",
            |j| {
                let derived = j["derived"].as_array_mut().expect("derived");
                let of = |derived: &[serde_json::Value], n: &str| {
                    (derived.iter().position(|d| d["data"] == n)).expect("its entry")
                };
                let (a, b) = (of(derived, "t.A.Bool"), of(derived, "t.A.Unit"));
                let (da, db) = (
                    derived[a]["noConfusion"].clone(),
                    derived[b]["noConfusion"].clone(),
                );
                derived[a]["noConfusion"] = db;
                derived[b]["noConfusion"] = da;
            },
        ),
        // (a panic in an importer's clause compiler)
        (
            "one of `Bool`'s three is left out",
            "some are given and some are not",
            |j| {
                let derived = j["derived"].as_array_mut().expect("derived");
                (derived.iter_mut().find(|d| d["data"] == "t.A.Bool")).expect("its entry")["noConfusionFn"] =
                    serde_json::Value::Null;
            },
        ),
        // (the shape of the signature says which definitions there are)
        (
            "`Bool`, with no index, has no `set_by_fields`",
            "are not both given",
            |j| {
                let derived = j["derived"].as_array_mut().expect("derived");
                (derived.iter_mut().find(|d| d["data"] == "t.A.Bool")).expect("its entry")["isSet"] =
                    serde_json::Value::Null;
            },
        ),
        (
            "`Is`, with an index, has a `set_by_fields`",
            "whose signature has an index",
            |j| {
                let derived = j["derived"].as_array_mut().expect("derived");
                (derived.iter_mut().find(|d| d["data"] == "t.A.Is")).expect("its entry")["isSet"] =
                    "t.A.Bool.set_by_fields".into();
            },
        ),
    ];
    let project = fresh("project");
    std::fs::create_dir_all(project.join("src")).expect("mkdir");
    common::write(project.join("antt-project.json"), r#"{ "name": "t" }"#).expect("written");
    common::write(project.join("src/A.antt"), A).expect("written");
    common::write(project.join("src/B.antt"), B).expect("written");
    // what a check with no cache says of B: the lines about its four claims
    let about_claims = |o: &Output| -> Vec<String> {
        (String::from_utf8_lossy(&o.stdout).lines())
            .chain(String::from_utf8_lossy(&o.stderr).lines())
            .filter(|l| l.contains("claim") || l.contains("declaration(s) admitted"))
            // (without the summary's words on where the imports came from)
            .map(|l| {
                l.split("; from the cache")
                    .next()
                    .and_then(|l| l.split("; nothing from the cache").next())
                    .unwrap_or(l)
                    .to_string()
            })
            .collect()
    };
    let from_source = antt(
        &project,
        &fresh("none"),
        &["check", "--no-cache", "src/B.antt"],
    );
    assert_eq!(from_source.status.code(), Some(1));
    assert!(
        about_claims(&from_source)
            .iter()
            .any(|l| l.contains("0 declaration(s) admitted, 4 rejected")),
        "{:?}",
        about_claims(&from_source)
    );
    for (what, refusal, change) in forgeries {
        let cache = fresh("cache");
        // a directory check fills the cache: A is cached, B rejected
        assert_eq!(
            antt(&project, &cache, &["check", "."]).status.code(),
            Some(1)
        );
        // honest and warm, B is what it is from source
        let warm = antt(&project, &cache, &["check", "src/B.antt"]);
        assert_eq!(about_claims(&warm), about_claims(&from_source), "{what}");
        forge(&artifact_of_a(&cache), &change);
        // the run that meets the forged file judges nothing of B, says the file is at fault, and ends "could not tell" (exit status 3)
        let met = antt(&project, &cache, &["check", "src/B.antt"]);
        let said = format!(
            "{}{}",
            String::from_utf8_lossy(&met.stdout),
            String::from_utf8_lossy(&met.stderr)
        );
        assert_eq!(met.status.code(), Some(3), "{what}: {said}");
        assert!(
            said.contains("failed to load part-way (interface: ") && said.contains(refusal),
            "{what}: {said}"
        );
        // (B, whose import is in error, is not checked at all)
        assert!(
            said.contains("src/B.antt: 0 declaration(s) admitted, 0 rejected"),
            "{what}: {said}"
        );
        // and the next, the file retired, is the check from source again
        let next = antt(&project, &cache, &["check", "src/B.antt"]);
        assert_eq!(about_claims(&next), about_claims(&from_source), "{what}");
        let _ = std::fs::remove_dir_all(&cache);
    }
    let _ = std::fs::remove_dir_all(&project);
}

/// A cached module's file may hold rows only for the module's own items. Here the file of `A` also
/// has rows for the record type `R` of `A.B`, whose kernel names begin `A.` too, and for its field
/// `f` with another argument implicit; `A.B` itself is elaborated. Read by those rows, `w` would be
/// well typed.
#[test]
fn a_cached_module_with_rows_for_another_module_s_items_is_not_loaded() {
    let (project, cache) = (fresh("foreign-project"), fresh("foreign-cache"));
    std::fs::create_dir_all(project.join("src/A")).expect("mkdir");
    for (file, text) in [
        ("antt-project.json", r#"{ "name": "t" }"#),
        (
            "src/A/B.antt",
            "pub data Bool : Type 0 where\n  true false : Bool\n\npub record R : Type 0 where\n  pub f : {a : Bool} → (b : Bool) → Id Bool a a → Id Bool b true → Bool\n",
        ),
        (
            "src/A.antt",
            "from t.A.B use Bool\n\nabbrev pub g : Type 1\ng = Type 0\n",
        ),
        (
            "src/C.antt",
            "from t.A.B use Bool, true, false, R\nfrom t.A use g\n\nabbrev pub w : R → Bool\nw r = r.f false refl refl\n",
        ),
    ] {
        common::write(project.join(file), text).expect("written");
    }
    let check_c = |args: &[&str]| {
        let o = antt(
            &project,
            &cache,
            &[&["check"], args, &["src/C.antt"]].concat(),
        );
        let said = [o.stdout, o.stderr].map(|s| String::from_utf8_lossy(&s).into_owned());
        let said = said.concat();
        (
            o.status.code(),
            said.contains("0 declaration(s) admitted, 1 rejected"),
            said,
        )
    };
    let from_source = check_c(&["--no-cache"]);
    assert_eq!(
        (from_source.0, from_source.1),
        (Some(1), true),
        "{}",
        from_source.2
    );
    antt(&project, &cache, &["check", "."]);
    let of = |module: &'static str| {
        let files = files_under(&cache).into_iter();
        files.filter(move |p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            name.starts_with(&format!("t.{module}.")) || name.starts_with(&format!("{module}."))
        })
    };
    let checked = of("A.B")
        .find(|p| p.ends_with("t.A.B.oantt"))
        .expect("cached");
    let checked = String::from_utf8_lossy(&std::fs::read(checked).expect("read")).into_owned();
    let line = checked
        .lines()
        .find_map(|l| l.strip_prefix("--@ interface "));
    let mut theirs: serde_json::Value = serde_json::from_str(line.expect("a line")).expect("JSON");
    let (mut r, mut f) = (row(&mut theirs, "R").take(), row(&mut theirs, "R.f").take());
    for (key, to) in [("name", "B.R"), ("scope_name", "B.R")] {
        r[key] = to.into();
    }
    f["name"] = "B.R.f".into();
    (r["span"], f["span"]) = (serde_json::json!([0, 1]), serde_json::json!([0, 1]));
    f["telescope"] = serde_json::json!([null, null, "b", null, null]);
    f["determined"] = serde_json::json!([null, null, "args", null, null]);
    forge(&artifact_of_a(&cache), &|j| {
        let rows = j["globals"].as_array_mut().expect("globals");
        let mut f = f.clone();
        f["kind"]["field"] = rows.len().into();
        rows.extend([r.clone(), f]);
    });
    for file in of("A.B").chain(of("C")) {
        common::remove_file(file).expect("removed");
    }
    let met = check_c(&[]);
    assert_eq!((met.0, met.1), (Some(1), true), "{}", met.2);
    // (a file whose load was refused is replaced by a marker that keeps the reason)
    let marker = std::fs::read(artifact_of_a(&cache)).expect("a marker");
    let marker = String::from_utf8_lossy(&marker);
    assert!(marker.contains("a row describes `t.A.B.R`"), "{marker}");
    let _ = std::fs::remove_dir_all(&cache);
    let _ = std::fs::remove_dir_all(&project);
}
