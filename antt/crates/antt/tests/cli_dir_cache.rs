// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `antt check DIR` over a library twice against one artifact cache (docs/packaging.md §4.3a):
//! the first run elaborates every module and writes its artifact, the second LOADS every module
//! (nothing is elaborated, every kernel item is admitted on trust, and it says so) and reports the
//! same number of declarations admitted. Goes through the real binary and file system, which the in-process
//! test of the same property (`antt-elab`'s `tests/modules.rs`,
//! `a_library_check_loads_its_own_unchanged_modules_and_re_elaborates_above_an_edit`) does not.

mod common;

use common::{LibSummary, lib_summary, own, summary, summary_num};
use std::path::PathBuf;
use std::process::Command;

/// The standard library: a project every module of which is admitted (a library with a
/// rejected module would still load the others warm, but exits 1).
fn stdlib() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../lib")
}

/// An entry of a cache directory if it is a file (a checked file), what it holds if it is a folder
/// (`records`).
fn in_or_under(entry: std::fs::DirEntry) -> Vec<std::fs::DirEntry> {
    match std::fs::read_dir(entry.path()) {
        Ok(held) => held.flatten().collect(),
        Err(_) => vec![entry],
    }
}

/// `--step-limit` leaves the cache on: a run under a raised limit fills it, the next loads every
/// module; the default, which is below the limit the files state,
/// elaborates them again and leaves files that serve both.
#[test]
fn a_step_limit_leaves_the_cache_on() {
    let cache = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join(format!("antt-test-step-limit-cache-{}", common::unique()));
    let check = |flags: &[&str]| {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", &cache)
            .env_remove("ANTT_CACHE_DEBUG")
            .arg("check")
            .args(flags)
            .arg(stdlib())
            .output()
            .expect("antt runs");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(0), "{flags:?}: {err}");
        summary(&err)
    };
    let raised = ["--step-limit", "100000000"];
    let (modules, loaded, admitted) = check(&raised);
    assert!(modules > 1 && loaded == 0 && admitted > 0);
    assert_eq!(check(&raised), (modules, modules, admitted));
    assert_eq!(check(&[]), (modules, 0, admitted));
    assert_eq!(check(&[]), (modules, modules, admitted));
    assert_eq!(check(&raised), (modules, modules, admitted));
    let _ = std::fs::remove_dir_all(&cache);
}

/// A native extension leaves the cache on. The bridge library, which needs `nat` and names it in its project file, and the
/// standard library under it: one run fills the cache, the next takes every module from it. A run with NO extension on is
/// refused as it is with no cache, and leaves the files it could not use for the runs that can. The standard library's
/// files, which need no extension, serve runs under `--allow-native-ext` and without it.
#[test]
fn a_native_extension_leaves_the_cache_on() {
    let cache = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join(format!("antt-test-native-cache-{}", common::unique()));
    let run = |flags: &[&str], dir: PathBuf| {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", &cache)
            .env_remove("ANTT_CACHE_DEBUG")
            .arg("check")
            .args(flags)
            .arg(dir)
            .output()
            .expect("antt runs");
        let said = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        (out.status.code(), said(&out.stdout) + &said(&out.stderr))
    };
    let accepted = |flags: &[&str], dir: PathBuf| {
        let (code, said) = run(flags, dir);
        assert_eq!(code, Some(0), "{flags:?}: {said}");
        said
    };
    let bridge = || stdlib().join("native");
    let nat = ["--allow-native-ext", "nat"];
    // (of the project's three libraries two are looked at: the bridge, and the standard library under it)
    let both = |said: &str| (lib_summary(said, "native"), lib_summary(said, "std"));
    let (cold, cold_std) = both(&accepted(&nat, bridge()));
    assert!(cold.modules >= 1 && cold.loaded == 0 && cold.admitted > 0 && cold.rejected == 0);
    assert!(cold_std.modules > 1);
    let warm = |s: LibSummary| LibSummary {
        loaded: s.modules,
        deps_loaded: s.deps,
        ..s
    };
    let all_loaded = (warm(cold), warm(cold_std));
    let said = accepted(&nat, bridge());
    assert_eq!(both(&said), all_loaded);
    // (nothing was checked in that run, so native code answered in no check of it: that is said, and that modules which
    // import the extension's module were taken from the cache. They were left unopened)
    let line = (said.lines().find(|l| l.contains("library `native`"))).expect("its summary");
    let want = "it answered in none of the checks by which this session admitted an item of this \
                library or of what it reaches; ";
    let cached = " module(s) taken from the cache import an extension's module themselves: the runs that \
                  cached them, and those that cached what rests on them, checked with native code enabled";
    assert!(line.contains(want) && line.contains(cached), "{said}");
    assert!(
        line.contains("not opened: this run's kernel saw none of their"),
        "{said}"
    );
    // (the standard library imports no extension, and its line has no such clause)
    let line = (said.lines().find(|l| l.contains("library `std`"))).expect("its summary");
    assert!(!line.contains(cached), "{said}");
    // with no extension on: refused, naming the flag, whatever the cache holds. (The bridge's own project file names its
    // extension, and a key is not inherited. So this run goes by a project file
    // that mounts the bridge and names none. A cached file goes by its library's and module's name and its
    // source's hash, not by the project's path, so this run meets the files that the runs above left.)
    let bare = cache.with_extension("no-key");
    std::fs::create_dir_all(&bare).expect("a folder for the project file");
    let native = std::fs::canonicalize(stdlib().join("native")).expect("a folder");
    let libraries = serde_json::json!({"name": "bare", "src": ".", "mounts": {"native": native}});
    std::fs::write(bare.join("Lib.antt"), "").expect("an empty root");
    std::fs::write(bare.join("antt-project.json"), libraries.to_string())
        .expect("the project file");
    let (code, said) = run(&[], bare.clone());
    assert_eq!(code, Some(1), "{said}");
    assert!(said.contains("pass `--allow-native-ext nat`"), "{said}");
    let _ = std::fs::remove_dir_all(&bare);
    // and that run took nothing from the runs that have the flag
    assert_eq!(both(&accepted(&nat, bridge())), all_loaded);
    // by its own project file the bridge needs no flag, and takes what the runs under the flag left
    assert_eq!(both(&accepted(&[], bridge())), all_loaded);
    // the standard library's files were written under the flag and need no extension: a plain
    // check of that library loads them all, and so does one under the flag
    for flags in [&[][..], &nat[..]] {
        let s = lib_summary(&accepted(flags, stdlib()), "std");
        assert_eq!(
            (s.loaded, s.modules),
            (cold_std.modules, cold_std.modules),
            "{flags:?}"
        );
    }
    let _ = std::fs::remove_dir_all(&cache);
}

/// What the rule above rests on: under a higher step limit the same elaboration runs to the same
/// end. The standard library checked into two empty caches, at the default limit and at twice
/// it, leaves the same artifacts but for the line that states the limit and the digest line.
#[test]
fn a_higher_step_limit_leaves_the_same_artifacts() {
    let fresh = |tag: &str| {
        option_env!("CARGO_TARGET_TMPDIR")
            .map_or_else(std::env::temp_dir, PathBuf::from)
            .join(format!(
                "antt-test-step-limit-same-{tag}-{}",
                common::unique()
            ))
    };
    fn artifacts(dir: &std::path::Path, root: &std::path::Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
        for e in std::fs::read_dir(dir).expect("a directory").flatten() {
            let p = e.path();
            if p.is_dir() {
                artifacts(&p, root, out);
            } else if p.to_string_lossy().ends_with(".oantt")
                && !p.to_string_lossy().ends_with(".decls.oantt")
            {
                let bytes = std::fs::read(&p).expect("a file");
                // the header's lines, the two kinds above left out; then the body
                let mut kept = Vec::new();
                let mut pos = 0;
                while bytes[pos..].starts_with(b"--@ ") {
                    let end = pos
                        + bytes[pos..]
                            .iter()
                            .position(|&b| b == b'\n')
                            .expect("a line")
                        + 1;
                    let line = String::from_utf8_lossy(&bytes[pos..end]).into_owned();
                    pos = end;
                    if ["--@ seal ", "--@ limits ", "--@ head ", "--@ digest "]
                        .iter()
                        .any(|k| line.starts_with(k))
                    {
                        continue;
                    }
                    kept.extend(line.as_bytes());
                    if line.starts_with("--@ body ") {
                        break;
                    }
                }
                kept.extend(&bytes[pos..]);
                out.push((p.strip_prefix(root).expect("under it").to_path_buf(), kept));
            }
        }
    }
    let filled = |flags: &[&str], tag: &str| {
        let cache = fresh(tag);
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", &cache)
            .env_remove("ANTT_CACHE_DEBUG")
            .arg("check")
            .args(flags)
            .arg(stdlib())
            .output()
            .expect("antt runs");
        assert_eq!(out.status.code(), Some(0), "{flags:?}");
        let mut files = Vec::new();
        artifacts(&cache, &cache, &mut files);
        files.sort();
        let _ = std::fs::remove_dir_all(&cache);
        files
    };
    let (at_default, raised) = (
        filled(&[], "default"),
        filled(&["--step-limit", "100000000"], "raised"),
    );
    assert!(at_default.len() > 1);
    assert_eq!(
        at_default.iter().map(|f| &f.0).collect::<Vec<_>>(),
        raised.iter().map(|f| &f.0).collect::<Vec<_>>()
    );
    for (a, b) in at_default.iter().zip(&raised) {
        assert!(a.1 == b.1, "{}", a.0.display());
    }
}

/// Several antt PROCESSES may use one cache directory at the same time: six start together on the
/// standard library over one EMPTY directory, racing to write every module's artifact and record
/// pack. Each reports the counts a check alone reports, and what they leave behind is whole: every
/// file prints (which checks its digest), no temporary is left, a later check loads every module.
#[test]
fn several_processes_share_one_cache_directory_at_once() {
    let fresh = |tag: &str| {
        option_env!("CARGO_TARGET_TMPDIR")
            .map_or_else(std::env::temp_dir, PathBuf::from)
            .join(format!("antt-test-shared-{tag}-{}", common::unique()))
    };
    let check = |cache: &PathBuf| {
        Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", cache)
            // (its lines would read as complaints below)
            .env_remove("ANTT_CACHE_DEBUG")
            .arg("check")
            .arg(stdlib())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("antt starts")
    };
    let said = |p: std::process::Child| {
        let out = p.wait_with_output().expect("antt ends");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(0), "{err}");
        err
    };
    // what one check alone says, over a directory of its own
    let alone = fresh("alone");
    let lone = said(check(&alone));
    let (modules, loaded, admitted) = summary(&lone);
    assert!(modules > 1 && loaded == 0 && admitted > 0, "{lone}");
    // six at once over one empty directory
    let shared = fresh("six");
    let six: Vec<_> = (0..6).map(|_| check(&shared)).collect();
    for p in six {
        let err = said(p);
        // (how many modules it LOADED depends on who wrote what first: anything from none to all)
        let (m, _, a) = summary(&err);
        assert_eq!((m, a), (modules, admitted), "{err}");
        assert!(
            !err.contains("antt: cache:"),
            "a complaint about the cache:\n{err}"
        );
    }
    // what is left: the files that the check alone left (an artifact for each module, and a record pack for each that
    // declares something), each whole, and no temporary
    // (and the record of what was judged and the built-in modules' file: `antt print` below is not for them)
    let files_in = |cache: &PathBuf| -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(cache)
            .expect("cache dir")
            .flatten()
            .flat_map(in_or_under)
            .map(|e| e.path())
            .filter(|p| *p != cache.join("judged") && !p.ends_with("built-in"))
            .collect();
        files.sort();
        files
    };
    let left = files_in(&shared);
    assert!(
        shared.join("judged").is_file(),
        "no record of what was judged"
    );
    let as_alone = |f: &PathBuf| alone.join(f.strip_prefix(&shared).expect("below it"));
    assert_eq!(
        left.iter().map(as_alone).collect::<Vec<_>>(),
        files_in(&alone)
    );
    assert!(left.len() > modules, "{left:#?}");
    for f in &left {
        assert!(
            f.extension().is_some_and(|x| x == "oantt"),
            "a temporary left behind: {}",
            f.display()
        );
        let out = Command::new(common::antt_program())
            .arg("print")
            .arg(f)
            .output()
            .expect("antt runs");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{} does not print whole: {}",
            f.display(),
            String::from_utf8_lossy(&out.stderr)
        );
    }
    // and a later check loads every module from it
    let warm = said(check(&shared));
    assert_eq!(summary(&warm), (modules, modules, admitted), "{warm}");
    let _ = std::fs::remove_dir_all(&alone);
    let _ = std::fs::remove_dir_all(&shared);
}

/// What antt writes into its cache does not depend on the process that wrote it or on `-j`: two
/// separate processes of one executable check the standard library where it stands into two
/// empty cache directories, one at `-j 1` and one at `-j 2` (what `-j` changes on an empty cache is
/// whether a module's record pack is saved on a thread of its own), and leave the same files with
/// the same bytes, artifacts and record packs alike. (One executable on one machine: another
/// build's files name that build in their `--@ kernel` header line, by design.)
#[test]
fn two_processes_write_the_same_bytes() {
    let fresh = |tag: &str| {
        option_env!("CARGO_TARGET_TMPDIR")
            .map_or_else(std::env::temp_dir, PathBuf::from)
            .join(format!("antt-test-bytes-{tag}-{}", common::unique()))
    };
    // every file of a cache directory, by its path below it
    let files = |cache: &PathBuf| -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
        std::fs::read_dir(cache)
            .expect("the cache directory")
            .flatten()
            .flat_map(in_or_under)
            .map(|e| {
                let p = e.path();
                let rel = p
                    .strip_prefix(cache)
                    .expect("under the cache")
                    .to_path_buf();
                (rel, std::fs::read(&p).expect("a cache file"))
            })
            .collect()
    };
    // one cold check at `-j jobs`: what it reported, after requiring that it loaded nothing and
    // did write a cache directory (what it printed is in every message)
    let check = |cache: &PathBuf, jobs: &str| -> usize {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", cache)
            .args(["check", "-j", jobs])
            .arg(stdlib())
            .output()
            .expect("antt runs");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(0), "antt check -j {jobs}:\n{err}");
        let (modules, loaded, _) = summary(&err);
        assert!(
            modules > 1 && loaded == 0,
            "antt check -j {jobs} into an empty directory:\n{err}"
        );
        assert!(
            cache.is_dir(),
            "antt check -j {jobs} wrote no cache directory at {}:\n{err}",
            cache.display()
        );
        modules
    };
    let (one, two) = (fresh("j1"), fresh("j2"));
    let modules = check(&one, "1");
    assert_eq!(
        check(&two, "2"),
        modules,
        "the two runs saw different modules"
    );
    let (a, b) = (files(&one), files(&two));
    let places = format!(
        "the -j 1 run's files are under {}, the -j 2 run's under {} (both left in place)",
        one.display(),
        two.display()
    );
    // one artifact a module, and record packs among the files (the test beside this one pins
    // "two files a module" and says why)
    let pack = |p: &PathBuf| p.to_string_lossy().ends_with(".decls.oantt");
    // (beside them the record of what was judged and the built-in modules' file, whose bytes are held below like every file's)
    let record = |p: &PathBuf| p.ends_with("judged") || p.ends_with("built-in");
    assert_eq!(a.keys().filter(|p| record(p)).count(), 2, "{places}");
    assert_eq!(
        a.keys().filter(|p| !pack(p) && !record(p)).count(),
        modules,
        "not one artifact for each of the {modules} modules; {places}"
    );
    assert!(a.keys().any(pack), "no record pack was written; {places}");
    assert_eq!(
        a.keys().collect::<Vec<_>>(),
        b.keys().collect::<Vec<_>>(),
        "the two runs left different files (left: -j 1, right: -j 2); {places}"
    );
    for (rel, bytes) in &a {
        let other = &b[rel];
        let first = bytes.iter().zip(other).position(|(x, y)| x != y);
        assert!(
            bytes == other,
            "{} differs between the two runs: {} against {} bytes, first different byte at offset {:?}; {places}; compare `antt print` of the two files",
            rel.display(),
            bytes.len(),
            other.len(),
            first.unwrap_or(bytes.len().min(other.len()))
        );
    }
    let _ = std::fs::remove_dir_all(&one);
    let _ = std::fs::remove_dir_all(&two);
}

#[test]
fn a_second_directory_check_takes_every_module_from_the_cache_and_admits_the_same() {
    let cache = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join(format!("antt-test-dircache-{}", common::unique()));
    let run = || {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", &cache)
            .arg("check")
            .arg(stdlib())
            .output()
            .expect("antt runs");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(0), "{err}");
        err
    };
    let cold = run();
    let (modules, loaded, admitted) = summary(&cold);
    assert!(modules > 1 && admitted > 0, "{cold}");
    assert_eq!(loaded, 0, "a cold cache loads nothing:\n{cold}");
    let warm = run();
    assert_eq!(
        summary(&warm),
        (modules, modules, admitted),
        "warm: every module loaded, the same declarations admitted\ncold:\n{cold}\nwarm:\n{warm}"
    );
    // `antt print` of one of the artifacts just written: header lines (the reads line among
    // them), the items, then the module's recorded reads of other modules in words (format 12)
    let artifact = std::fs::read_dir(&cache)
        .expect("cache dir")
        .flatten()
        .flat_map(in_or_under)
        .map(|e| e.path())
        .find(|p| {
            let n = p.file_name().unwrap().to_string_lossy().into_owned();
            n.ends_with("Int.oantt") && !n.ends_with(".decls.oantt")
        })
        .expect("Int's artifact in the cache");
    let out = Command::new(common::antt_program())
        .arg("print")
        .arg(&artifact)
        .output()
        .expect("antt runs");
    let printed = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(printed.contains("--@ reads complete "), "{printed}");
    assert!(
        printed.contains("-- reads of other modules' items ("),
        "the reads listing closes the print-out:\n{printed}"
    );
    assert!(
        printed
            .lines()
            .any(|l| l.starts_with("--   interface ") || l.starts_with("--   scope ")),
        "at least one read of another module (Nat's) in words:\n{printed}"
    );
    assert!(
        !warm.contains(" rejected,"),
        "no module was elaborated on the warm run:\n{warm}"
    );
    // with `-j 1` each artifact is read when the import graph reaches its module; with more threads
    // all are read before that: the same modules load and the same lines are said, timing aside
    let with_jobs = |n: &str| {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", &cache)
            .args(["check", "-j", n])
            .arg(stdlib())
            .output()
            .expect("antt runs");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(0), "antt check -j {n}:\n{err}");
        err.lines()
            .map(|l| l.split(", in ").next().unwrap_or(l).to_string())
            .collect::<Vec<_>>()
    };
    let (one, four) = (with_jobs("1"), with_jobs("4"));
    assert_eq!(
        one, four,
        "a warm check says different lines on one thread (left) and on four (right), timings aside"
    );
    assert!(
        four.iter().any(|l| l.contains("loaded from the cache")),
        "no line of the warm `-j 4` check says \"loaded from the cache\":\n{four:#?}"
    );
    // with nothing to elaborate no module is opened: each line says so, with the number of the kernel items in the
    // file, and the summary says how many that this run's kernel did not see
    let per_module = warm
        .lines()
        .filter(|l| l.contains(" kernel item(s) were not checked again)"))
        .count();
    assert_eq!(
        per_module, modules,
        "one line per unopened module:
{warm}"
    );
    assert!(
        warm.contains(&format!(
            "; {modules} of the unchanged module(s) not opened: "
        )),
        "{warm}"
    );
    let items = summary_num(&warm, " item(s) (--no-cache checks everything)");
    assert!(
        items >= admitted,
        "at least one kernel item per declaration: {items} for {admitted}
{warm}"
    );
    // `antt report` says per imported module whether THIS run's kernel checked it: false for
    // every import (all loaded: the directory checks above cached them), true
    // with no cache
    let kernel_checked = |flag: Option<&str>| -> Vec<bool> {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", &cache)
            .arg("report")
            .args(flag)
            .arg(stdlib().join("src/HLevel.antt"))
            .output()
            .expect("antt runs");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let doc: serde_json::Value =
            serde_json::from_slice(&out.stdout).expect("the report is one JSON document");
        doc["modules"]
            .as_array()
            .expect("modules")
            .iter()
            .map(|m| m["kernel_checked"].as_bool().expect("kernel_checked"))
            .collect()
    };
    let trusted_imports = kernel_checked(None);
    assert!(
        !trusted_imports.is_empty() && trusted_imports.iter().all(|c| !c),
        "{trusted_imports:?}"
    );
    assert!(kernel_checked(Some("--no-cache")).iter().all(|c| *c));
    // ground truth is one flag away
    let out = Command::new(common::antt_program())
        .env("ANTT_CACHE_DIR", &cache)
        .args(["check", "--no-cache"])
        .arg(stdlib())
        .output()
        .expect("antt runs");
    let nocache = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(summary(&nocache), (modules, 0, admitted), "{nocache}");
    assert!(!nocache.contains("trust"), "{nocache}");
    let _ = std::fs::remove_dir_all(&cache);
}

/// Two libraries in one project (`app` depends on `base`; the file lists app first): the check
/// takes `base` FIRST (dependencies before dependents) and, cold, `app`'s session already LOADS
/// the two modules of base that it imports from the artifacts base's own check just wrote — one artifact per module,
/// whichever session meets it (format 13) — instead of elaborating them again under their
/// `base.` names; warm, everything is loaded in both sessions; after a COMMENT is added to one of
/// `base`'s modules, base's session re-elaborates that module and LOADS the module above it
/// (nothing it read of it moved — format 12), and app's session loads both and holds its own
/// module by its reads; after the declaration moves universe, the modules above are re-elaborated
/// by their reads, each in its own library's session; the same is admitted throughout.
#[test]
fn a_dependency_library_s_modules_are_loaded_and_re_elaborated_only_when_what_they_read_moves() {
    let dir = std::env::temp_dir().join(format!("antt-dircache-deps-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (rel, text) in [
        ("base/antt-project.json", r#"{"name":"base"}"#),
        (
            "base/src/Data/Two.antt",
            "pub data Two : Type 0 where\n  ff tt : Two\n",
        ),
        (
            "base/src/Data/Flip.antt",
            "from base.Data.Two use Two, ff, tt\n\nabbrev pub flip : Two → Two\nflip ff = tt\nflip tt = ff\n",
        ),
        (
            "app/antt-project.json",
            r#"{"name": "app", "mounts": {"base": "../base"}}"#,
        ),
        (
            "app/src/Main.antt",
            "from base.Data.Flip use flip\nfrom base.Data.Two use Two, tt\n\nabbrev pub x : Two\nx = flip tt\n",
        ),
    ] {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        common::write(p, text).unwrap();
    }
    let cache = dir.join("cache");
    let run = || {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", &cache)
            .arg("check")
            .arg(dir.join("app"))
            .output()
            .expect("antt runs");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(0), "{err}");
        err
    };
    let cold = run();
    // (app's root and its one module, with one declaration, over the two modules of base that it imports)
    let app = |loaded| LibSummary {
        deps: 2,
        deps_loaded: 2,
        ..own(2, loaded, 1)
    };
    let base = |stderr: &str| {
        let s = lib_summary(stderr, "base");
        (s.modules, s.loaded)
    };
    // (base's root, `Data`, and the two under it)
    assert_eq!(base(&cold), (4, 0), "{cold}");
    // (from nothing the run elaborates base's modules, once for both libraries)
    let from_nothing = LibSummary {
        deps_loaded: 0,
        ..app(0)
    };
    assert_eq!(lib_summary(&cold, "app"), from_nothing, "{cold}");
    // (dependencies first: base's summary line precedes app's though the file lists app first)
    assert!(
        cold.find("library `base`:") < cold.find("library `app`:"),
        "{cold}"
    );
    let warm = run();
    assert_eq!(lib_summary(&warm, "app"), app(2), "{warm}");
    assert_eq!(base(&warm), (4, 4), "{warm}");
    // a comment added to base's leaf: Two is elaborated (its source changed) and Flip, which imports
    // it, is LOADED — Two moved below it, but none of its recorded reads of it reads differently
    // (format 12); Main is held by its reads likewise; the verdict and count stand
    common::write(
        dir.join("base/src/Data/Two.antt"),
        "pub data Two : Type 0 where\n  ff tt : Two\n-- edited\n",
    )
    .unwrap();
    let edited = run();
    assert_eq!(base(&edited), (4, 3), "{edited}");
    // (of base's two modules that app reaches, how many the run took from the cache)
    let with = |deps_loaded, app: LibSummary| LibSummary { deps_loaded, ..app };
    assert_eq!(lib_summary(&edited, "app"), with(1, app(2)), "{edited}");
    // base's leaf moved to another UNIVERSE (its export set unchanged, its declaration's hash
    // not): Flip read Two's interface and Main read Flip's — both elaborated again BY THEIR READS,
    // their own sources untouched, and still admitted (a `mod` line loads nothing: the modules above them, which
    // only declare them, are loaded)
    common::write(
        dir.join("base/src/Data/Two.antt"),
        "pub data Two : Type 1 where\n  ff tt : Two\n",
    )
    .unwrap();
    let moved = run();
    assert_eq!(base(&moved), (4, 2), "{moved}");
    assert_eq!(lib_summary(&moved, "app"), with(0, app(1)), "{moved}");
    assert_eq!(lib_summary(&run(), "app"), app(2));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A checked file is found by its module's name, wherever the module's source lies.
/// So over one cache directory a second checkout of a project, and a project moved elsewhere, load
/// what the first place's check wrote. A checkout whose text differs elaborates what differs, and
/// the first place then does so again: the directory holds one file a module.
#[test]
fn a_second_checkout_and_a_moved_root_load_what_the_first_wrote() {
    let dir = std::env::temp_dir().join(format!("antt-dircache-places-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let files = [
        ("base/antt-project.json", r#"{"name":"base"}"#),
        (
            "base/src/Data/Two.antt",
            "pub data Two : Type 0 where\n  ff tt : Two\n",
        ),
        (
            "app/antt-project.json",
            r#"{"name": "app", "mounts": {"base": "../base"}}"#,
        ),
        (
            "app/src/Main.antt",
            "from base.Data.Two use Two, tt\n\nabbrev pub x : Two\nx = tt\n",
        ),
    ];
    let place = |root: &str| {
        for (rel, text) in files {
            let p = dir.join(root).join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            common::write(p, text).unwrap();
        }
    };
    let cache = dir.join("cache");
    let run = |root: &str| {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", &cache)
            .arg("check")
            .arg(dir.join(root).join("app"))
            .output()
            .expect("antt runs");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(0), "{root}: {err}");
        err
    };
    // (app's root and its one module over the one module of base that it imports; cold, when the run elaborates that
    // one too, then warm, then with `Main` alone elaborated)
    let check_app = |root: &str| lib_summary(&run(root), "app");
    let cold = LibSummary {
        deps: 1,
        deps_loaded: 0,
        ..own(2, 0, 1)
    };
    let warm = LibSummary {
        loaded: 2,
        deps_loaded: 1,
        ..cold
    };
    let main_again = LibSummary { loaded: 1, ..warm };
    place("one");
    assert_eq!(check_app("one"), cold);
    assert_eq!(check_app("one"), warm);
    // a second checkout of the same sources is warm at once
    place("two");
    let second = run("two");
    assert_eq!(lib_summary(&second, "base"), own(3, 3, 1), "{second}");
    assert_eq!(lib_summary(&second, "app"), warm, "{second}");
    assert_eq!(check_app("one"), warm);
    // and so is the first checkout, moved
    std::fs::rename(dir.join("one"), dir.join("moved")).unwrap();
    let moved = run("moved");
    assert_eq!(lib_summary(&moved, "base"), own(3, 3, 1), "{moved}");
    assert_eq!(lib_summary(&moved, "app"), warm, "{moved}");
    // another text in one place: that place elaborates it, and then the other place its own
    let main = "from base.Data.Two use Two, ff\n\nabbrev pub x : Two\nx = ff\n";
    common::write(dir.join("two/app/src/Main.antt"), main).unwrap();
    assert_eq!(check_app("two"), main_again);
    assert_eq!(check_app("two"), warm);
    assert_eq!(check_app("moved"), main_again);
    assert_eq!(check_app("moved"), warm);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A cache directory that cannot be written costs one line on stderr and nothing else: the same
/// verdicts, the same exit code, the imports counted as "could not be cached" (not as "not
/// cacheable", which is about a module's content), and every later run says it again. The
/// directory here can be created by nobody, root included: its parent is a regular file.
#[test]
fn an_unwritable_cache_directory_is_said_once_and_changes_nothing_else() {
    let dir = std::env::temp_dir().join(format!("antt-unwritable-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (rel, text) in [
        ("antt-project.json", r#"{"name":"p"}"#),
        (
            "src/Two.antt",
            "pub data Two : Type 0 where\n  ff tt : Two\n",
        ),
        (
            "src/Use.antt",
            "from p.Two use Two, ff\n\nabbrev pub x : Two\nx = ff\n",
        ),
        // (a rejected declaration in a module nothing imports: the directory check then has
        // something on stdout and exits 1, with or without a cache)
        (
            "src/Bad.antt",
            "from p.Two use Two\n\nabbrev pub y : Two\ny = nothing-of-that-name\n",
        ),
        ("blocker", "a regular file where a directory is wanted\n"),
    ] {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        common::write(p, text).unwrap();
    }
    let run_on = |target: &str, cache: Option<&std::path::Path>, threads: Option<&str>| {
        let mut c = Command::new(common::antt_program());
        c.arg("check");
        if let Some(n) = threads {
            c.args(["-j", n]);
        }
        match cache {
            Some(d) => c.env("ANTT_CACHE_DIR", d),
            None => c.arg("--no-cache"),
        };
        let out = c.arg(dir.join(target)).output().expect("antt runs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let run = |target: &str, cache: Option<&std::path::Path>| run_on(target, cache, None);
    let said = |stderr: &str| {
        stderr
            .matches("could not write to the cache directory")
            .count()
    };
    let unwritable = dir.join("blocker/cache");
    for (target, exit) in [("src/Use.antt", 0), (".", 1)] {
        let (code0, out0, err0) = run(target, None);
        assert_eq!((code0, said(&err0)), (Some(exit), 0), "{err0}");
        assert_eq!(out0.is_empty(), exit == 0, "{out0}");
        for _ in 0..2 {
            let (code, out, err) = run(target, Some(&unwritable));
            assert_eq!((code, &out), (code0, &out0), "{err}");
            assert_eq!(said(&err), 1, "{err}");
            assert!(err.contains("verdicts are unaffected"), "{err}");
        }
        // the same whether a module's record pack is saved on the calling thread (`-j 1`) or on
        // one of its own (`-j 2`), whatever the machine's default
        for threads in ["1", "2"] {
            let (code, out, err) = run_on(target, Some(&unwritable), Some(threads));
            assert_eq!((code, &out), (code0, &out0), "-j {threads}: {err}");
            assert_eq!(said(&err), 1, "-j {threads}: {err}");
        }
    }
    // the file check's own line counts its import as the directory's failure, not the module's
    let (_, _, err) = run("src/Use.antt", Some(&unwritable));
    assert!(
        err.contains("; 1 imported module(s) elaborated but not written to the cache")
            && !err.contains("not cacheable"),
        "{err}"
    );
    assert!(!unwritable.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// One module's place in the cache directory cannot take a file: a folder is in the way. A module that names it, by a `use` line or by a whole
/// path alone, is left neither a file nor a marker, on one thread or on several. A module beside
/// them is cached.
#[test]
fn nothing_is_left_above_a_module_whose_file_cannot_be_written_on_any_number_of_jobs() {
    let dir = std::env::temp_dir().join(format!("antt-blocked-place-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (rel, text) in [
        ("antt-project.json", r#"{"name":"p"}"#),
        (
            "src/Two.antt",
            "pub data Two : Type 0 where\n  ff tt : Two\n",
        ),
        (
            "src/Use.antt",
            "from p.Two use Two, ff\n\nabbrev pub x : Two\nx = ff\n",
        ),
        (
            "src/ByAPath.antt",
            "abbrev pub y : p.Two.Two\ny = p.Two.ff\n",
        ),
        (
            "src/Other.antt",
            "pub data One : Type 0 where\n  one : One\n",
        ),
    ] {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        common::write(p, text).unwrap();
    }
    for jobs in ["1", "2", "4"] {
        let cache = dir.join(format!("cache-{jobs}"));
        std::fs::create_dir_all(cache.join("p.Two.oantt")).unwrap();
        for run in ["first", "second"] {
            let out = Command::new(common::antt_program())
                .env("ANTT_CACHE_DIR", &cache)
                .env_remove("ANTT_CACHE_DEBUG")
                .args(["check", "-j", jobs])
                .arg(&dir)
                .output()
                .expect("antt runs");
            let err = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(0), "-j {jobs}, {run} run: {err}");
            for (module, left) in [("Use", false), ("ByAPath", false), ("Other", true)] {
                assert_eq!(
                    cache.join(format!("p.{module}.oantt")).exists(),
                    left,
                    "-j {jobs}, {run} run: {module}: {err}"
                );
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A module with a rejected declaration gets a checked file in part from whichever library's session
/// meets it first. The file states the refusal, so the other library's session, meeting it, elaborates the module from
/// source as well and says it is not admitted in full. Both say the same on every run, the file
/// reads the same throughout, and the sound module beside it is cached and loaded as usual.
#[test]
fn a_file_in_part_that_one_root_wrote_is_met_by_the_other() {
    let dir = std::env::temp_dir().join(format!("antt-dircache-marker-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (rel, text) in [
        ("base/antt-project.json", r#"{"name":"base"}"#),
        (
            "base/src/Data/Two.antt",
            "pub data Two : Type 0 where\n  ff tt : Two\n",
        ),
        (
            "base/src/Data/Bad.antt",
            "from base.Data.Two use Two, tt\n\nabbrev pub ok : Two\nok = tt\n\nabbrev pub bad : Two\nbad = Two\n",
        ),
        (
            "app/antt-project.json",
            r#"{"name": "app", "mounts": {"base": "../base"}}"#,
        ),
        (
            "app/src/Main.antt",
            "from base.Data.Bad use ok\nfrom base.Data.Two use Two\n\nabbrev pub x : Two\nx = ok\n",
        ),
    ] {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        common::write(p, text).unwrap();
    }
    let cache = dir.join("cache");
    let run = |root: &str| {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", &cache)
            .arg("check")
            // Keep the error on one line. A long temporary directory name
            // moves the declaration label from the end to the beginning.
            .current_dir(&dir)
            .arg(root)
            .output()
            .expect("antt runs");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(1), "{root}: {err}");
        let errors = String::from_utf8_lossy(&out.stdout).into_owned();
        assert_eq!(errors.matches("(in `bad`)").count(), 1, "{root}: {errors}");
        // (what is said of Bad, but for how much of it came from the cache this time)
        let of_bad: Vec<String> = err
            .lines()
            .filter(|l| l.contains("Bad.antt"))
            .map(|l| l.split(" (unchanged since").next().unwrap_or(l))
            .map(|l| {
                (l.replace(", 0 with holes", "").split("; "))
                    .filter(|part| !part.contains("from the cache"))
                    .collect::<Vec<_>>()
                    .join("; ")
            })
            .collect();
        assert!(
            of_bad.iter().any(|l| l.contains("1 rejected")),
            "{root}: {err}"
        );
        (of_bad, err)
    };
    let left = || {
        let found = std::fs::read(cache.join("base.Data.Bad.oantt")).expect("a file");
        let head = antt_elab::artifact::Header::parse(&found).expect("a head");
        assert!(!head.source_only && head.skipped.is_none());
        assert_eq!(head.refused, ["bad"]);
        found
    };
    // base's own session writes it; app's session then meets the file
    let (from_base, _) = run("base");
    let written = left();
    let (from_app, _) = run("app");
    assert!(
        from_app
            .iter()
            .any(|l| l.contains("reached through `app`'s dependencies) not admitted in full")),
        "{from_app:?}"
    );
    assert!(
        left() == written,
        "the file reads otherwise after the other root"
    );
    assert_eq!(run("app").0, from_app);
    let (again, second) = run("base");
    assert_eq!(again, from_base);
    assert!(
        second.contains("Two.antt: 1 declaration(s) admitted (unchanged since it was last checked: loaded from the cache"),
        "{second}"
    );
    assert!(left() == written);
    let _ = std::fs::remove_dir_all(&dir);
}

/// `antt nf` and `antt type` check the file over the same cache as `antt check`: asked on an empty
/// cache they fill it, so the check that follows loads every import; asked on a full one they load
/// every import themselves (the cache's debug lines show it) and answer as they do with it off.
/// `antt info` loads them too.
#[test]
fn nf_type_and_info_use_the_checked_module_cache() {
    let dir = std::env::temp_dir().join(format!("antt-dircache-queries-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (rel, text) in [
        ("antt-project.json", r#"{"name":"lib"}"#),
        (
            "src/Data/Two.antt",
            "pub data Two : Type 0 where\n  ff tt : Two\n",
        ),
        (
            "src/Data/Flip.antt",
            "from lib.Data.Two use Two, ff, tt\n\nabbrev pub flip : Two → Two\nflip ff = tt\nflip tt = ff\n",
        ),
        (
            "src/Main.antt",
            "from lib.Data.Flip use flip\nfrom lib.Data.Two use Two, tt\n\nabbrev pub x : Two\nx = flip tt\n",
        ),
    ] {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        common::write(p, text).unwrap();
    }
    let cache = dir.join("cache");
    let main = dir.join("src/Main.antt");
    let run = |args: &[&str]| {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", &cache)
            .env("ANTT_CACHE_DEBUG", "1")
            .args(args)
            .output()
            .expect("antt runs");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(0), "{args:?}: {err}");
        (String::from_utf8_lossy(&out.stdout).into_owned(), err)
    };
    let file = main.to_str().unwrap();
    // what the two queries answer with the cache off
    let (nf, off) = run(&["nf", "--no-cache", file, "x"]);
    assert!(nf.trim().ends_with("ff"), "{nf}");
    assert!(!off.contains("antt: cache:"), "{off}");
    let (ty, _) = run(&["type", "--no-cache", file, "x"]);
    assert!(ty.trim().ends_with("Two"), "{ty}");
    // on an empty cache a query elaborates the imports and caches them
    let (cold_nf, cold) = run(&["nf", file, "x"]);
    assert_eq!(cold_nf, nf);
    assert!(cold.contains("Data.Flip: elaborating"), "{cold}");
    let (_, checked) = run(&["check", file]);
    assert!(
        checked.contains(
            "; from the cache ON TRUST, neither elaborated nor checked again (--no-cache checks everything): 2 of 2 imported module(s)"
        ),
        "{checked}"
    );
    // on a full one both load them and answer the same
    for (query, answer) in [("nf", &nf), ("type", &ty)] {
        let (out, warm) = run(&[query, file, "x"]);
        assert_eq!(&out, answer, "{query}");
        assert!(
            warm.contains("Data.Flip: loaded") && warm.contains("Data.Two: loaded"),
            "{warm}"
        );
        let anew = |it: &str| it.contains("lib.Data.") && it.contains("elaborating");
        assert!(!warm.lines().any(anew), "{warm}");
    }
    // `antt info` (on `flip` in `x = flip tt`) answers the same over the cache, loading both
    let spec = format!("{file}:5:5");
    let (info_off, _) = run(&["info", "--no-cache", &spec]);
    assert!(info_off.contains("flip : Two → Two"), "{info_off}");
    let (info_on, warm) = run(&["info", &spec]);
    assert_eq!(info_on, info_off);
    assert!(
        warm.contains("Data.Flip: loaded") && warm.contains("Data.Two: loaded"),
        "{warm}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A FILE check warm elaborates the file itself against its imports' ARTIFACTS: App.OpenMonoid
/// (library fixture `basic`) parses an opened operator by the fixity Data.Monoid's record body
/// declared (`infixr 7`), which only the field's artifact entry carries warm (surface-syntax.md
/// §2.2 "record", open) — admitted cold, it must be admitted warm with both imports loaded.
#[test]
fn a_warm_file_check_parses_an_opened_operator_by_the_fixity_its_artifact_carries() {
    let cache = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join(format!("antt-test-opencache-{}", common::unique()));
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/surface/libraries/basic/src/App/OpenMonoid.antt");
    let run = || {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", &cache)
            .arg("check")
            .arg(&file)
            .output()
            .expect("antt runs");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(0), "{err}");
        err
    };
    let cold = run();
    assert!(
        cold.contains("3 declaration(s) admitted, 0 rejected")
            && cold.contains("; nothing from the cache (2 imported module(s) elaborated)"),
        "cold:\n{cold}"
    );
    let warm = run();
    assert!(
        warm.contains("3 declaration(s) admitted, 0 rejected")
            && warm.contains(": 2 of 2 imported module(s)"),
        "warm (imports loaded from their artifacts, the opened operator still infixr 7):\n{warm}"
    );
    let _ = std::fs::remove_dir_all(&cache);
}

/// A declaration takes the same elaboration steps whether the module that it imports was elaborated
/// in the same run or came from the cache (docs/packaging.md §4.3a, "Identity"). `probe` is one
/// `rw` whose goal unfolds `T.NoConfusion` and `T.ap_mk`, two items that antt generates for `T`.
/// Elaborated, the two hold one term for the field type's codomain; from the cache, each has its
/// own. The search for `rw`'s motive remembers what it found for a term, so a remembered answer
/// must cost the steps that finding it cost.
#[test]
fn an_rw_takes_the_same_steps_over_an_import_that_was_elaborated_and_one_that_was_loaded() {
    the_probes_take_the_same_steps_over_an_import_elaborated_and_loaded(
        "rw",
        r#"{"name":"p"}"#,
        "pub data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\npub data T : Type 0 where\n  mk : (ℕ → ℕ) → T\n",
        "from p.A use ℕ, T, mk\n\ninfix 4 ◌≡◌\nabbrev pub ◌≡◌ {ℓ} : {A : Type ℓ} → A → A → Type ℓ\n◌≡◌ {A = A} a b = (i : 𝕀) → A [ i = 0 ↦ a | i = 1 ↦ b ]\n\nabbrev pub probe : (f g : ℕ → ℕ) (p : Id {0} (ℕ → ℕ) f g) (R : Type 0) (Q : ℕ → Type 0) (n m : ℕ) (e : n ≡ m)\n  → (Q m → T.NoConfusion {0} R (mk f) (mk g) (T.ap_mk f g p))\n  → Q n → T.NoConfusion {0} R (mk f) (mk g) (T.ap_mk f g p)\nprobe f g p R Q n m e h =\n  rw e h\n",
        "  rw e h\n",
        2,
    );
}

/// The same for `simp` where what it works on is a graph in memory: what stood at a place, what an equation is
/// applied to, and the two terms that the order on terms compares are gone through once for each node, not once for each mention. What is
/// shared there is shared among the VALUES of the call, which come of evaluating the goal. It must not turn on whether `wpS`, `rd` and `wr` hold
/// one term or two copies of it, which is what differs between a module that was elaborated and one that was loaded.
#[test]
fn a_simp_takes_the_same_steps_over_an_import_that_was_elaborated_and_one_that_was_loaded() {
    let statement = "wpS g ss Ψ (wr 2 (setV ((rd 2 u).0 + (rd 1 u).0) (rd 2 u)) (wr d (setV ((rd 2 u).0 + k) (rd d u)) u))";
    let a = format!(
        "from Prim.Native.Nat use ℕ, zero, suc, ◌+◌\n\ninfix 4 ◌≡◌\nabbrev pub ◌≡◌ {{ℓ}} : {{A : Type ℓ}} → A → A → Type ℓ\n◌≡◌ {{A = A}} x y = (i : 𝕀) → A [ i = 0 ↦ x | i = 1 ↦ y ]\n\n\
         abbrev pub refl {{ℓ}} : {{A : Type ℓ}} {{a : A}} → a ≡ a\nrefl {{a = a}} = λ _. a\n\ninfixr 5 ◌∷◌\npub data List (A : Type 0) : Type 0 where\n  [] : List A\n  ◌∷◌ : A → List A → List A\n\n\
         abbrev pub Cell : Type 0\nCell = ℕ × ℕ\n\nabbrev pub St : Type 0\nSt = List Cell\n\nabbrev pub hd : St → Cell\nhd [] = (0, 0)\nhd (x ∷ xs) = x\n\n\
         abbrev pub tl : St → St\ntl [] = []\ntl (x ∷ xs) = xs\n\nabbrev pub rd : ℕ → St → Cell\nrd zero u = hd u\nrd (suc n) u = rd n (tl u)\n\n\
         abbrev pub wr : ℕ → Cell → St → St\nwr zero c u = c ∷ tl u\nwr (suc n) c u = hd u ∷ wr n c (tl u)\n\nabbrev pub setV : ℕ → Cell → Cell\nsetV v c = (v, c.1)\n\n\
         pub data Stmt : Type 0 where\n  op : ℕ → ℕ → Stmt\n\nabbrev pub wpS : (ℕ → ℕ) → List Stmt → (St → Type 0) → St → Type 0\nwpS g [] Ψ u = Ψ u\n\
         wpS g (op k d ∷ ss) Ψ u = (g (rd 2 u).0 ≡ g (rd 2 u).0) × {statement}\n\nabbrev pub End : ℕ → St → Type 0\nEnd n u = rd 1 u ≡ (n, 0)\n\n\
         abbrev pub body : List Stmt\nbody = op 0 3 ∷ op 1 4 ∷ op 2 5 ∷ op 3 6 ∷ []\n"
    );
    let goal = "wpS g body (End (f n)) ((0, 0) ∷ (f n, 0) ∷ (m, 0) ∷ [])";
    let b = format!(
        "from Prim.Native.Nat use ℕ, ◌+◌\nfrom p.A use ◌≡◌, refl, List, [], ◌∷◌, wpS, End, body\n\n\
         abbrev pub probe-argument : (f g : ℕ → ℕ) (n m : ℕ) (h : (x : ℕ) → g x ≡ x) → {goal}\nprobe-argument f g n m h =\n  simp h (refl , (refl , (refl , (refl , refl))))\n\n\
         abbrev pub probe-order : (f g : ℕ → ℕ) (n m : ℕ) (cm : (x y : ℕ) → x + y ≡ y + x) → {goal}\nprobe-order f g n m cm =\n  simp cm (refl , (refl , (refl , (refl , refl))))\n"
    );
    the_probes_take_the_same_steps_over_an_import_elaborated_and_loaded(
        "simp",
        r#"{"native-extensions":["nat"],"name":"p"}"#,
        &a,
        &b,
        "  simp ",
        14,
    );
}

/// The same for what a read-back finds that a term mentions. `k` is pruned of `z`, so `f z` and `g z` are unfolded and their λs looked into. The two bodies end in the same nodes, or in two copies of them.
#[test]
fn a_pruning_takes_the_same_steps_over_an_import_that_was_elaborated_and_one_that_was_loaded() {
    the_probes_take_the_same_steps_over_an_import_elaborated_and_loaded(
        "pruning",
        r#"{"name":"p"}"#,
        "pub data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\npub ap : (ℕ → ℕ) → ℕ\nap k = k zero\n\n\
         abbrev pub f : ℕ → ℕ\nf z = ap (λ x. suc (suc (suc (suc x))))\n\nabbrev pub g : ℕ → ℕ\ng z = ap (λ x. suc (suc (suc x)))\n",
        "from p.A use ℕ, zero, f, g\n\ninfix 4 ◌≡◌\nabbrev pub ◌≡◌ {ℓ} : {A : Type ℓ} → A → A → Type ℓ\n◌≡◌ {A = A} x y = (i : 𝕀) → A [ i = 0 ↦ x | i = 1 ↦ y ]\n\n\
         abbrev pub refl {ℓ} : {A : Type ℓ} {x : A} → x ≡ x\nrefl {x = x} = λ i. x\n\n\
         abbrev pub probe : (need : (x y : ℕ) → x ≡ y → ℕ) (lam : (ℕ → ℕ) → ℕ) (two h : ℕ → ℕ → ℕ) → ℕ\nprobe need lam two h =\n  let k : ℕ = _ in\n  \
         two (lam (λ z. need k (h _ (two (f z) (g z))) refl)) (need k (h zero (two (f zero) (g zero))) refl)\n",
        "  let k ",
        4,
    );
}

/// The same for a print that unfolds two private definitions which hold one closed argument, too dear to compute twice in one print. Elaborated or loaded whole, the two share that
/// argument's node, and installed from their records they do not. What the print remembers of it must not serve both.
#[test]
fn a_goal_is_shown_alike_over_an_import_that_was_elaborated_and_one_that_was_loaded() {
    let dir = std::env::temp_dir().join(format!("antt-dircache-twins-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let dear = format!("(spin {}(s z){})", "(dbl ".repeat(11), ")".repeat(11));
    let a = format!(
        "pub data N : Type 0 where\n  z : N\n  s : N → N\n\npub data P : N → N → Type 0 where\n  mk : (a b : N) → P a b\n\npub g : N → N → N\ng a b = a\n\n\
         abbrev dbl : N → N\ndbl z = z\ndbl (s n) = s (s (dbl n))\n\nabbrev spin : N → N\nspin z = z\nspin (s n) = spin n\n\n\
         abbrev f : N → N\nf x = g x {dear}\n\nabbrev h : N → N\nh x = g {dear} x\n\npub lem : (x : N) → P (f x) (h x)\nlem x = mk (f x) (h x)\n"
    );
    let b = "from p.A use N, lem\n\nprobe : (x : N) → N\nprobe x = let e = lem x in ?\n";
    for (rel, text) in [
        ("antt-project.json", r#"{"name":"p"}"#),
        ("src/A.antt", &a),
        ("src/B.antt", b),
    ] {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        common::write(p, text).unwrap();
    }
    let antt = |args: &[&str]| {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", dir.join("cache"))
            .current_dir(dir.join("src"))
            .args(args)
            .output()
            .expect("antt runs");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let shown = |report: String| {
        let json: serde_json::Value = serde_json::from_str(&report).expect("the report is JSON");
        let probe = &json["declarations"][0];
        assert_eq!(probe["status"], "has-holes", "{probe}");
        assert_eq!(probe["reused"], false, "{probe}");
        (
            probe["steps"]["elaboration"].clone(),
            probe["goals"].clone(),
        )
    };
    let elaborated = shown(antt(&["report", "--no-cache", "B.antt"]));
    // (a check of the file A leaves its records alone)
    antt(&["check", "A.antt"]);
    assert_eq!(elaborated, shown(antt(&["report", "B.antt"])));
    let _ = std::fs::remove_dir_all(dir.join("cache"));
    // (a check of the directory leaves A's file, and none for B, which has a hole)
    antt(&["check", "-j", "1", ".."]);
    assert_eq!(elaborated, shown(antt(&["report", "B.antt"])));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Checks the project of `A.antt` and `B.antt`, which imports it, three times: with A elaborated in the same run, with A's declaration groups installed
/// from their records, and with A's artifact loaded whole. Each declaration of B whose name begins with `probe` must be admitted and take the
/// same steps each time, in elaboration and in the kernel. `within` is text that stands at the start of a line inside each of them. A has `groups` declaration groups.
fn the_probes_take_the_same_steps_over_an_import_elaborated_and_loaded(
    tag: &str,
    project: &str,
    a: &str,
    b: &str,
    within: &str,
    groups: usize,
) {
    let dir =
        std::env::temp_dir().join(format!("antt-dircache-{tag}-steps-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (rel, text) in [
        ("antt-project.json", project),
        ("src/A.antt", a),
        ("src/B.antt", b),
    ] {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        common::write(p, text).unwrap();
    }
    let cache = dir.join("cache");
    let antt = |args: &[&str]| {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", &cache)
            .current_dir(dir.join("src"))
            .args(args)
            .output()
            .expect("antt runs");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(0), "{args:?}: {err}");
        (String::from_utf8_lossy(&out.stdout).into_owned(), err)
    };
    let steps_of_the_probes = |report: &str| -> Vec<(String, u64, u64)> {
        let json: serde_json::Value = serde_json::from_str(report).expect("the report is JSON");
        let probes: Vec<(String, u64, u64)> = (json["declarations"]
            .as_array()
            .expect("declarations")
            .iter())
        .filter(|d| d["name"].as_str().is_some_and(|n| n.starts_with("probe")))
        .map(|probe| {
            assert_eq!(probe["status"], "admitted", "{probe}");
            assert_eq!(
                probe["reused"], false,
                "these are this run's steps: {probe}"
            );
            (
                probe["name"].as_str().expect("a name").to_string(),
                probe["steps"]["elaboration"].as_u64().expect("steps"),
                probe["steps"]["kernel"].as_u64().expect("steps"),
            )
        })
        .collect();
        assert!(!probes.is_empty(), "a probe is reported");
        probes
    };
    let elaborated = steps_of_the_probes(&antt(&["report", "--no-cache", "B.antt"]).0);
    // One more comment line inside each probe, so that it is elaborated again. A comment below it
    // would leave its record good, and the report would give the steps of the run that wrote it.
    let touch_b = |mark: &str| {
        let b = dir.join("src/B.antt");
        let text = std::fs::read_to_string(&b).unwrap();
        common::write(b, text.replace(within, &format!("  -- {mark}\n{within}"))).unwrap();
    };
    // The first road from the cache: a check of the FILE A leaves its declarations' records. A is
    // then read again, and its groups are installed from those records.
    antt(&["check", "A.antt"]);
    let (_, said) = antt(&["check", "B.antt"]);
    assert!(
        said.contains("from the cache ON TRUST")
            && said.contains(&format!("{groups} declaration group(s)")),
        "A's declaration groups come from their records:\n{said}"
    );
    // (that check has left A's artifact too)
    let _ = std::fs::remove_dir_all(&cache);
    antt(&["check", "A.antt"]);
    let by_groups = steps_of_the_probes(&antt(&["report", "B.antt"]).0);
    assert_eq!(
        elaborated, by_groups,
        "steps of the probes: A elaborated, A's groups installed"
    );
    // The second road: a check of the DIRECTORY leaves A's artifact, which is loaded whole.
    let _ = std::fs::remove_dir_all(&cache);
    antt(&["check", ".."]);
    touch_b("twice");
    let (_, said) = antt(&["check", "B.antt"]);
    assert!(
        said.contains(": 1 of 1 imported module(s)"),
        "A's artifact is loaded whole:\n{said}"
    );
    touch_b("thrice");
    let whole = steps_of_the_probes(&antt(&["report", "B.antt"]).0);
    assert_eq!(
        elaborated, whole,
        "steps of the probes: A elaborated, A's artifact loaded"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Wherever antt prints an elaborated module's notes it prints a loaded module's, the same lines:
/// a directory check that loads a module from the cache prints the notes its cached file kept,
/// the lines a check that elaborates the module prints, and so does a check of a file that imports
/// it. (An idle name on an `unfolding` line leaves one note.)
#[test]
fn a_loaded_modules_notes_are_printed_as_when_it_was_elaborated() {
    let dir = std::env::temp_dir().join(format!("antt-dircache-notes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (rel, text) in [
        ("antt-project.json", r#"{"name":"p"}"#),
        (
            "src/Data/Nat.antt",
            "pub data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\nabbrev idle : Type 1\nidle = Type 0\n\npub ℕ-isSet : IsSet ℕ\nunfolding idle\nℕ-isSet = hlevel\n",
        ),
        (
            "src/Use.antt",
            "from p.Data.Nat use ℕ, zero\n\nabbrev pub z : ℕ\nz = zero\n",
        ),
    ] {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        common::write(p, text).unwrap();
    }
    let cache = dir.join("cache");
    // (stdout's notes from their line and column on, `:1:10: note: …`: the file is named
    // relative to the project by a directory check and as given by a file check; and stderr. A long note goes on in lines that are two
    // spaces in.)
    let run = |args: &[&std::ffi::OsStr]| {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", &cache)
            .arg("check")
            .args(args)
            .output()
            .expect("antt runs");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(0), "{err}");
        let mut notes: Vec<String> = Vec::new();
        for l in String::from_utf8_lossy(&out.stdout).lines() {
            let begins = l
                .find(": note: ")
                .and_then(|at| l[..at].rmatch_indices(':').nth(1));
            match (begins, notes.last_mut()) {
                (Some((line_colon, _)), _) => notes.push(l[line_colon..].to_string()),
                (None, Some(note)) if l.starts_with("  ") => *note += &format!("\n{l}"),
                _ => {}
            }
        }
        (notes, err)
    };
    let (project, file) = (dir.as_os_str(), dir.join("src/Use.antt"));
    let (cold, err) = run(&[project]);
    // (four modules: the root, `Data`, `Data.Nat`, `Use`; four declarations: ℕ, `idle`,
    // `ℕ-isSet` and `z`)
    assert_eq!(lib_summary(&err, "p"), own(4, 0, 4), "{err}");
    assert!(
        // (at the idle name: line 9, the eleventh character)
        matches!(&cold[..], [n] if n.starts_with(":9:11: note: `idle` is an") && n.ends_with("(in `ℕ-isSet`)")),
        "{cold:?}"
    );
    let (warm, err) = run(&[project]);
    assert_eq!(lib_summary(&err, "p"), own(4, 4, 4), "{err}");
    assert_eq!(warm, cold, "{err}");
    // the file check: Use elaborated (it is the checked file), Data.Nat loaded
    let (of_file, err) = run(&[file.as_os_str()]);
    assert!(err.contains(": 1 of 1 imported module(s)"), "{err}");
    // (an import's note is counted)
    assert!(of_file.is_empty(), "{of_file:?}");
    let counted = ": note: 1 note(s) or warning(s) in 1 imported module(s)";
    assert!(err.contains(counted), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A term arena too small for the library (`--arena-nodes 65536`) fills while a cached module
/// loads, in a run that has something to elaborate that cites it. (The cache was filled under that same arena, a few
/// modules a run: a run does not take a file whose maker had more room.) That is this run's limit, not a fault of the file that happened to be loading: the run is
/// refused (exit 3), says which file that was and how to tell whether the cache is at fault,
/// retires nothing, and the next ordinary check loads every module. The same for a record being
/// installed, where later runs under the same arena go on installing. A source-only marker that another build left for such a case is stale to this one:
/// one check replaces it with an artifact.
#[test]
fn an_arena_that_fills_while_a_cached_module_loads_retires_no_artifact() {
    let dir = std::env::temp_dir().join(format!("antt-dircache-arena-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let nest = |depth: usize| format!("{}ff{}", "not (".repeat(depth), ")".repeat(depth));
    let mut files = vec![
        (
            "antt-project.json".to_string(),
            r#"{"name":"p"}"#.to_string(),
        ),
        (
            "src/Two.antt".to_string(),
            "pub data Two : Type 0 where\n  ff tt : Two\n\nabbrev pub not : Two → Two\nnot ff = tt\nnot tt = ff\n"
                .to_string(),
        ),
    ];
    const MODULES: usize = 48;
    for m in 0..MODULES {
        let mut text = "from p.Two use Two, ff, not\n".to_string();
        // (each over the one before, so that no two share their nodes)
        let mut over = "ff".to_string();
        for d in 0..10 {
            let nested = nest(300).replace("ff", &over);
            text += &format!("\nabbrev pub x{d} : Two\nx{d} = {nested}\n");
            over = format!("x{d}");
        }
        files.push((format!("src/M{m:02}.antt"), text));
    }
    let place = |(rel, text): &(String, String)| {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        common::write(p, text).unwrap();
    };
    let cache = dir.join("cache");
    let run = |flags: &[&str]| {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", &cache)
            .env("ANTT_CACHE_DEBUG", "1")
            .arg("check")
            .args(flags)
            .arg(&dir)
            .output()
            .expect("antt runs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let cache_files = || -> Vec<(PathBuf, String)> {
        std::fs::read_dir(&cache)
            .unwrap()
            .flatten()
            .flat_map(in_or_under)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "oantt"))
            .map(|p| {
                let head = String::from_utf8_lossy(&std::fs::read(&p).unwrap())
                    .lines()
                    .next()
                    .unwrap_or("")
                    .to_string();
                (p, head)
            })
            .collect()
    };
    let markers = || {
        cache_files()
            .iter()
            .filter(|(_, head)| head.starts_with("--@ antt-source-only"))
            .count()
    };
    // Each run elaborates the five modules that are new and leaves the others unopened. So every file states the small
    // arena, and together they hold more than it has room for.
    const SMALL: [&str; 2] = ["--arena-nodes", "65536"];
    files[..2].iter().for_each(place);
    for some in files[2..].chunks(5) {
        some.iter().for_each(place);
        let (code, said) = run(&SMALL);
        assert_eq!(code, Some(0), "{said}");
    }
    // (from nothing it does not fit)
    let (code, fresh) = run(&["--no-cache", "--arena-nodes", "65536"]);
    assert_eq!(code, Some(3), "{fresh}");
    // (with nothing changed no cached module is opened, so the small arena is never filled)
    let (code, unopened) = run(&SMALL);
    assert_eq!(code, Some(0), "{unopened}");
    assert!(!unopened.contains(": loaded ("), "{unopened}");
    let (modules, taken, admitted) = summary(&unopened);
    // (with `Two` and the root)
    assert_eq!((modules, taken), (MODULES + 2, MODULES + 2), "{unopened}");
    let artifacts = cache_files().len();
    // the refused run: said as a limit, with the file it was loading, and nothing retired. (The last module is edited to
    // import all the others and to cite their definitions. So it is elaborated, and each definition is loaded before the declaration that cites it.)
    let (last, text) = files.last().expect("the last module");
    let others: String = (0..MODULES - 1)
        .map(|m| format!("use p.M{m:02}\n"))
        .collect();
    let cited: String = (0..MODULES - 1)
        .flat_map(|m| (0..10).map(move |d| (m, d)))
        .map(|(m, d)| format!("\nabbrev y{m}x{d} : Two\ny{m}x{d} = M{m:02}.x{d}\n"))
        .collect();
    common::write(dir.join(last), format!("{others}{text}{cited}")).unwrap();
    let (code, small) = run(&SMALL);
    common::write(dir.join(last), text).unwrap();
    assert_eq!(code, Some(3), "{small}");
    // (said once: the command's panic hook leaves the limit to the command's own report)
    assert!(
        small.matches("term arena is full").count() == 1
            && small.contains("met a limit of this run, which ends it. The file is left as it is.")
            && !small.contains("panicked")
            && !small.contains("source-only"),
        "{small}"
    );
    // (it filled while the modules were loading, not before the first of them)
    assert!(small.contains(": loaded ("), "{small}");
    assert_eq!((cache_files().len(), markers()), (artifacts, 0), "{small}");
    // (the same where every module that is reached is loaded whole, as for a print of one file: there an import line is enough)
    common::write(dir.join(last), format!("{others}{text}")).unwrap();
    let out = Command::new(common::antt_program())
        .env("ANTT_CACHE_DIR", &cache)
        .env("ANTT_CACHE_DEBUG", "1")
        .arg("print")
        .args(SMALL)
        .arg(dir.join(last))
        .output()
        .expect("antt runs");
    common::write(dir.join(last), text).unwrap();
    let (code, whole) = (out.status.code(), String::from_utf8_lossy(&out.stderr));
    assert_eq!(code, Some(3), "{whole}");
    assert!(
        whole.matches("term arena is full").count() == 1
            && whole.contains("met a limit of this run, which ends it. The file is left as it is.")
            && !whole.contains("the others when they are asked for")
            && !whole.contains("panicked"),
        "{whole}"
    );
    assert_eq!((cache_files().len(), markers()), (artifacts, 0), "{whole}");
    let (code, warm) = run(&[]);
    assert_eq!(code, Some(0), "{warm}");
    assert_eq!(summary(&warm), (modules, modules, admitted), "{warm}");
    // a marker for M07 as another build writes one when its loader panics
    let (m07, head) = cache_files()
        .into_iter()
        .find(|(p, _)| p.file_name().is_some_and(|n| n == "p.M07.oantt"))
        .expect("M07's artifact");
    let format = head.rsplit(' ').next().unwrap_or("").to_string();
    // (its own source line, so that the build is all that makes the marker stale)
    let source = String::from_utf8_lossy(&std::fs::read(&m07).unwrap())
        .lines()
        .find(|l| l.starts_with("--@ source "))
        .expect("an artifact records its source's hash")
        .to_string();
    common::write(
        &m07,
        format!(
            "--@ antt-source-only {format}\n--@ kernel another-build\n{source}\n--@ why RoundTrip(\"the loader panicked\")\n"
        ),
    )
    .unwrap();
    let (code, healing) = run(&[]);
    assert_eq!(code, Some(0), "{healing}");
    assert_eq!(
        summary(&healing),
        (modules, modules - 1, admitted),
        "{healing}"
    );
    // (what the module that was elaborated reaches was loaded, and the rest was not opened)
    assert!(
        healing.contains(" kernel item(s) admitted on trust, not checked again)")
            && healing.contains(" kernel item(s) were not checked again)"),
        "{healing}"
    );
    let (code, healed) = run(&[]);
    assert_eq!(code, Some(0), "{healed}");
    assert_eq!(summary(&healed), (modules, modules, admitted), "{healed}");
    assert_eq!(markers(), 0);
    // the same for a record: with the artifacts gone every group is installed from its record, the
    // arena fills in one of them, and later runs still install them
    let records_alone = || {
        let _ = std::fs::remove_file(cache.join("judged"));
        for (p, _) in cache_files() {
            if !p.to_string_lossy().ends_with(".decls.oantt") {
                common::remove_file(p).unwrap();
            }
        }
    };
    records_alone();
    for jobs in ["1", "4"] {
        let (code, small) = run(&["-j", jobs, "--arena-nodes", "65536"]);
        assert_eq!(code, Some(3), "{small}");
        assert!(
            small.contains("term arena is full")
                && small.contains("antt: installing `")
                && small
                    .contains("met a limit of this run, which ends it. The file is left as it is.")
                && !small.contains("panicked"),
            "{small}"
        );
    }
    // (Under the same arena: a record's key carries it. What a refused run got through has its artifact again, so each
    // run gets further than the last, until one gets through.)
    for runs in 1.. {
        let (code, after) = run(&["-j", "1", "--arena-nodes", "65536"]);
        assert!(!after.contains(": not reused"), "{after}");
        match code {
            Some(0) => break,
            Some(3) if runs < 12 => {}
            _ => panic!("{code:?} at run {runs}: {after}"),
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A cache filled under the default arena is not taken by a run whose arena is smaller: that
/// run ends with the exit status of a run without the cache under the same flag, 3: out of room. It says why it passed the
/// files over, and harms none of them: the next ordinary check takes every module from the cache. WHAT IS LEFT of the
/// fault: the refused run has written files, which state its own arena, for the modules that it got through. So the same
/// command again gets further, and in the end passes, where a run without the cache never does.
#[test]
fn a_run_with_less_room_than_the_caches_maker_says_what_a_run_without_the_cache_says() {
    let dir = std::env::temp_dir().join(format!("antt-dircache-room-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let nest = |depth: usize| format!("{}ff{}", "not (".repeat(depth), ")".repeat(depth));
    let write = |rel: &str, text: &str| {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        common::write(p, text).unwrap();
    };
    write("antt-project.json", r#"{"name":"p"}"#);
    write(
        "src/Two.antt",
        "pub data Two : Type 0 where\n  ff tt : Two\n\nabbrev pub not : Two → Two\nnot ff = tt\nnot tt = ff\n",
    );
    for m in 0..40 {
        let mut text = "from p.Two use Two, ff, not\n".to_string();
        // (each over the one before, so that no two share their nodes)
        let mut over = "ff".to_string();
        for d in 0..10 {
            let nested = nest(300).replace("ff", &over);
            text += &format!("\nabbrev x{d} : Two\nx{d} = {nested}\n");
            over = format!("x{d}");
        }
        write(&format!("src/M{m:02}.antt"), &text);
    }
    let run = |flags: &[&str]| {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", dir.join("cache"))
            .env("ANTT_CACHE_DEBUG", "1")
            .arg("check")
            .args(flags)
            .arg(&dir)
            .output()
            .expect("antt runs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let (code, cold) = run(&[]);
    assert_eq!(code, Some(0), "{cold}");
    let (modules, _, admitted) = summary(&cold);
    let (fresh, _) = run(&["--no-cache", "--arena-nodes", "65536"]);
    let (cached, said) = run(&["--arena-nodes", "65536"]);
    assert_eq!((fresh, cached), (Some(3), Some(3)), "{said}");
    assert!(
        said.contains("its artifact states limits of ")
            && said.contains("and an arena of 65536 nodes, fit none of them"),
        "{said}"
    );
    // (nor did it install a group from a record that the run with more room wrote)
    assert!(!said.contains("antt: installing `"), "{said}");
    let (code, warm) = run(&[]);
    assert_eq!(code, Some(0), "{warm}");
    assert_eq!(summary(&warm), (modules, modules, admitted), "{warm}");
    // what is left (pinned as it is)
    let repeats = (1..12).find(|_| run(&["--arena-nodes", "65536"]).0 == Some(0));
    assert!(repeats.is_some(), "the command, repeated, never passed");
    assert_eq!(run(&["--no-cache", "--arena-nodes", "65536"]).0, Some(3));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Temporaries left in the cache by interrupted checks (`<name>.oantt.tmp.<pid>.<number>`) are removed
/// when a directory check starts, if their process is gone and they are old, and the check says how
/// many; anything else of that shape, or of another shape, stays.
#[test]
fn stale_temporaries_in_the_cache_are_swept_when_a_directory_check_starts() {
    let dir = std::env::temp_dir().join(format!("antt-dircache-sweep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (rel, text) in [
        ("antt-project.json", r#"{"name":"p"}"#),
        (
            "src/Two.antt",
            "pub data Two : Type 0 where\n  ff tt : Two\n",
        ),
        (
            "src/Use.antt",
            "from p.Two use Two, tt\n\nabbrev pub x : Two\nx = tt\n",
        ),
    ] {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        common::write(p, text).unwrap();
    }
    let cache = dir.join("cache");
    let run = || {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", &cache)
            .arg("check")
            .arg(&dir)
            .output()
            .expect("antt runs");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(0), "{err}");
        err
    };
    let cold = run();
    assert!(!cold.contains("stale temporary"), "{cold}");
    // a pid that is gone: a finished child's
    // (a program that every platform has: `true` is no program on Windows)
    let mut gone = Command::new(common::antt_program())
        .arg("--help")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("antt runs");
    let dead_pid = gone.id();
    gone.wait().expect("antt ends");
    let live_pid = std::process::id();
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    let plant = |name: String, age_it: bool| {
        let p = cache.join(name);
        std::fs::create_dir_all(p.parent().expect("a folder")).expect("its folder");
        common::write(&p, b"partial").expect("plant");
        if age_it {
            std::fs::File::options()
                .write(true)
                .open(&p)
                .and_then(|f| f.set_modified(old))
                .expect("age it");
        }
        p
    };
    let dead_old = plant(format!("p.Use.oantt.tmp.{dead_pid}.18a2f0c3d4e5f607"), true);
    let dead_old_records = plant(
        format!("records/p.Use.decls.oantt.tmp.{dead_pid}.18a2f0c3d4e5f608"),
        true,
    );
    // (of modules whose names have over 128 bytes: `Cache::folders`)
    let digest = "0".repeat(64);
    let dead_old_long = plant(
        format!("long/{digest}.oantt.tmp.{dead_pid}.18a2f0c3d4e5f60b"),
        true,
    );
    let dead_old_long_records = plant(
        format!("records/long/{digest}.decls.oantt.tmp.{dead_pid}.18a2f0c3d4e5f60c"),
        true,
    );
    let dead_old_lines = plant(format!("judged.tmp.{dead_pid}.18a2f0c3d4e5f60d"), true);
    let not_a_cached_files = plant(format!("p.Use.tmp.{dead_pid}.18a2f0c3d4e5f607"), true);
    let dead_young = plant(
        format!("p.Two.oantt.tmp.{dead_pid}.18a2f0c3d4e5f609"),
        false,
    );
    let live_old = plant(format!("p.Two.oantt.tmp.{live_pid}.18a2f0c3d4e5f60a"), true);
    let other_shape = plant("notes.tmp.txt".to_string(), true);
    let other_number = plant(format!("p.Use.oantt.tmp.{dead_pid}.not-hex"), true);
    let warm = run();
    assert!(
        warm.contains("antt: removed 5 stale temporary file(s)"),
        "{warm}"
    );
    assert!(!dead_old.exists() && !dead_old_records.exists(), "{warm}");
    assert!(!dead_old_lines.exists(), "{warm}");
    assert!(
        !dead_old_long.exists() && !dead_old_long_records.exists(),
        "{warm}"
    );
    assert!(
        not_a_cached_files.exists(),
        "a temporary of something that is no cached file stays"
    );
    assert!(
        dead_young.exists(),
        "a fresh temporary stays (its writer may be alive where this process cannot see its pid)"
    );
    assert!(live_old.exists(), "a live process's temporary stays");
    assert!(other_shape.exists(), "a file of another shape stays");
    assert!(
        other_number.exists(),
        "a file whose last part is no hex number stays"
    );
    // the sweep leaves the check alone: the two modules and the root load from the cache
    let (modules, loaded, _) = summary(&warm);
    assert_eq!((modules, loaded), (3, 3), "{warm}");
    assert!(!run().contains("stale temporary"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// `user` has a child `b`, and names the child's `X` by `use b.X`. Then `app` declares a dependency on a library `b`, which has an `X` of its own: the child is nearer than a
/// library, so the line means what it meant (docs/packaging.md §2.2). Then the child goes, and the same line names the library's `X`. At each step the check over
/// the cache says what a check without it says.
#[test]
fn a_dependency_declared_in_the_project_file_changes_no_path_that_a_child_heads() {
    let dir = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join(format!("antt-test-declared-dep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let x = |y: &str| {
        format!(
            "pub data Two : Type 0 where\n  ff : Two\n  tt : Two\n\nabbrev pub y : Two\ny = {y}\n"
        )
    };
    let project = |deps: &str| format!(r#"{{"name":"app","src":"app"{deps}}}"#);
    let user = "from b.X use Two, ff, y\n\n\
                abbrev pub same : (i : 𝕀) → Two [ i = 0 ↦ y | i = 1 ↦ ff ]\nsame = λ _. ff\n";
    for (rel, text) in [
        ("antt-project.json", &*project("")),
        ("b/antt-project.json", r#"{"name":"b","src":"."}"#),
        ("b/X.antt", &*x("tt")),
        ("app/user.antt", user),
        ("app/user/b/X.antt", &*x("ff")),
    ] {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        common::write(p, text).unwrap();
    }
    let check = |flags: &[&str]| {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", dir.join("cache"))
            .env_remove("ANTT_CACHE_DEBUG")
            .arg("check")
            .args(flags)
            .arg(&dir)
            .output()
            .expect("antt runs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    };
    // the child's `X`, where `y` is `ff`
    let (code, said) = check(&[]);
    assert_eq!(code, Some(0), "{said}");
    // still the child's
    common::write(
        dir.join("antt-project.json"),
        project(r#","mounts":{"b":"b"}"#),
    )
    .unwrap();
    let fresh = check(&["--no-cache"]);
    assert_eq!(fresh.0, Some(0), "{}", fresh.1);
    assert_eq!(check(&[]).0, Some(0));
    // library `b`'s `X`, where `y` is `tt`
    std::fs::remove_dir_all(dir.join("app/user/b")).unwrap();
    common::remove_file(dir.join("app/user/b.antt")).unwrap();
    let fresh = check(&["--no-cache"]);
    assert_eq!(fresh.0, Some(1), "{}", fresh.1);
    // (what is refused is `same`, and nothing else is at fault)
    assert!(
        fresh.1.contains("user.antt") && fresh.1.contains("in `same`"),
        "{}",
        fresh.1
    );
    assert_eq!(check(&[]), fresh);
    let _ = std::fs::remove_dir_all(&dir);
}

/// LOADING BY NEED GOES ON IN WALKS. One module low in the graph is stale, and three above it, which are walked side by side and cite what was left out.
/// What nothing cites (`f1`) stays out. The run says and saves what a run at `-j 1` does.
#[test]
fn loading_by_need_goes_on_in_walks() {
    let dir = std::env::temp_dir().join(format!("antt-dircache-hand-over-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let place = |rel: &str, text: &str| {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        common::write(p, text).unwrap();
    };
    place("antt-project.json", r#"{"name":"p"}"#);
    place(
        "src/Lib.antt",
        "pub mod C0\npub mod C1\npub mod L\npub mod U1\npub mod U2\npub mod U3\n",
    );
    place(
        "src/C0.antt",
        "pub data N : Type 0 where\n  z : N\n  s : N → N\n\nabbrev pub k0 : N\nk0 = z\n\npub f0 : N → N\nf0 n = n\n\nabbrev pub lone0 : N\nlone0 = s k0\n",
    );
    place(
        "src/C1.antt",
        "from p.C0 use N, s, k0, f0, lone0\n\nabbrev pub k1 : N\nk1 = f0 k0\n\npub f1 : N → N\nf1 n = f0 n\n\nabbrev pub lone1 : N\nlone1 = s lone0\n",
    );
    let low = "from p.C0 use N\nfrom p.C1 use k1\n\nabbrev pub l : N\nl = k1\n";
    let upper = |cites: &str| {
        format!(
            "from p.C0 use N, s\nfrom p.C1 use {cites}\nfrom p.L use l\n\nabbrev pub w : N\nw = s l\n\nabbrev pub y : N\ny = {cites}\n"
        )
    };
    let uppers = [
        ("src/U1.antt", "lone1"),
        ("src/U2.antt", "k1"),
        ("src/U3.antt", "lone1"),
    ];
    place("src/L.antt", low);
    for (at, cites) in uppers {
        place(at, &upper(cites));
    }
    let run = |cache: &std::path::Path, jobs: &str| {
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", cache)
            .env("ANTT_CACHE_DEBUG", "1")
            .args(["check", "-j", jobs])
            .arg(&dir)
            .output()
            .expect("antt runs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let files = |cache: &std::path::Path| -> Vec<(PathBuf, Vec<u8>)> {
        let mut all: Vec<_> = (std::fs::read_dir(cache).unwrap().flatten())
            .flat_map(in_or_under)
            .map(|e| {
                (
                    e.path().strip_prefix(cache).unwrap().to_path_buf(),
                    std::fs::read(e.path()).unwrap(),
                )
            })
            .collect();
        all.sort();
        all
    };
    let [filled, one, four] = ["filled", "one", "four"].map(|name| dir.join(name));
    let (code, _, said) = run(&filled, "1");
    assert_eq!(code, Some(0), "{said}");
    for to in [&one, &four] {
        for (at, bytes) in files(&filled) {
            std::fs::create_dir_all(to.join(&at).parent().unwrap()).unwrap();
            std::fs::write(to.join(at), bytes).unwrap();
        }
    }
    // each of the four gains a declaration; that of `L` takes some seven million steps, or so small an edit would get no copies
    let (open, close) = ("d (".repeat(20), ")".repeat(20));
    let dear = format!(
        "data M : Type 0 where\n  o : M\n  t : M → M\n\nabbrev d : M → M\nd o = o\nd (t n) = t (t (d n))\n\nabbrev all : M → M\nall o = o\nall (t n) = all n\n\nabbrev l' : Id M (all ({open}t o{close})) o\nl' = refl\n"
    );
    place("src/L.antt", &format!("{low}\n{dear}"));
    for (at, cites) in uppers {
        place(at, &format!("{}\nabbrev pub v : N\nv = w\n", upper(cites)));
    }
    let (alone, walked) = (run(&one, "1"), run(&four, "4"));
    assert_eq!(
        (alone.0, walked.0),
        (Some(0), Some(0)),
        "{}\n{}",
        alone.2,
        walked.2
    );
    assert_eq!(alone.1, walked.1);
    assert!(
        files(&one) == files(&four),
        "the two runs leave other files"
    );
    // (PREMISE: modules were walked on threads, and the check did not start over)
    let count = |words: &str| walked.2.matches(words).count();
    assert_eq!(count("the check starts over"), 0, "{}", walked.2);
    assert_eq!(
        count("the time of the thread that chooses"),
        1,
        "[needs a calm machine] {}",
        walked.2
    );
    let entered = |said: &str| {
        let (_, rest) = said.split_once("bytes held, ")?;
        rest.split(' ').next()?.parse::<usize>().ok()
    };
    assert_eq!(entered(&walked.2), entered(&alone.2), "{}", walked.2);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Two edited modules are walked side by side also where each imports a cached module of its own. One edited module, or a chain of them, stays on one thread.
#[test]
fn edited_modules_over_cached_imports_of_their_own_are_walked_on_threads() {
    let dir = std::env::temp_dir().join(format!("antt-dircache-own-below-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let place = |rel: &str, text: &str| common::write(dir.join(rel), text).unwrap();
    let below = "pub data N : Type 0 where\n  z : N\n";
    let above = |of: &str, edit: u32| {
        format!("from p.{of} use N, z\n\nabbrev pub v{edit} : N\nv{edit} = z\n")
    };
    place("antt-project.json", r#"{"name":"p"}"#);
    place(
        "src/Lib.antt",
        "pub mod A1\npub mod A2\npub mod B1\npub mod B2\n",
    );
    place("src/B1.antt", below);
    place("src/B2.antt", below);
    let on_threads = |edits: [u32; 2]| {
        place("src/A1.antt", &above("B1", edits[0]));
        place("src/A2.antt", &above("B2", edits[1]));
        let out = Command::new(common::antt_program())
            .env("ANTT_CACHE_DIR", dir.join("cache"))
            .env("ANTT_CACHE_DEBUG", "1")
            .args(["check", "-j", "4"])
            .arg(&dir)
            .output()
            .expect("antt runs");
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(0), "{said}");
        said.contains("the time of the thread that chooses")
    };
    on_threads([0, 0]);
    assert!(on_threads([1, 1]), "[needs a calm machine] both are edited");
    assert!(!on_threads([2, 1]), "one is edited");
    place("src/B2.antt", &format!("{below}  s : N → N\n"));
    assert!(!on_threads([2, 2]), "a chain is edited");
    let _ = std::fs::remove_dir_all(&dir);
}
