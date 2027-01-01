// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Edits of the PROJECT FILES. Things are taken out of them one at a time: one of a library's `mounts`, a whole `mounts` key, a library
//! (from the `mounts` of the library that mounts them all, and from every `mounts`), a name of `native-extensions`, that whole key. After each,
//! `antt check DIR` over the cache as it stood before the edit must say what `antt check --no-cache DIR` says. No
//! module's text moves, so no hash of a text sees such an edit. `incremental_oracle.rs` edits inside one module, and
//! `cli_whole_file_edits.rs` adds and removes modules' files. The keys `name` and `src` stay.

mod common;

use common::num_before;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// A library's project file. Its folder has its name.
#[derive(Clone)]
struct Library {
    name: &'static str,
    /// empty: the file has no `mounts` key
    deps: Vec<&'static str>,
}

#[derive(Clone)]
struct Project {
    /// `None`: the file has no `native-extensions` key
    natives: Option<Vec<&'static str>>,
    libraries: Vec<Library>,
}

impl Project {
    /// `home` depends on every other library. It reaches `early` and `late` through `mid` too, so with either off its own `deps` what it reaches
    /// has not moved, only what it may name. `early` sorts before `home` and `late` after it, because another fault of the cache showed only in a
    /// reader whose name sorts after the modules that it names (`fixtures/surface/libraries/incr/README.md`).
    fn whole() -> Project {
        let library = |name, deps: &[&'static str]| Library {
            name,
            deps: deps.to_vec(),
        };
        Project {
            natives: Some(vec!["nat"]),
            libraries: vec![
                library("home", &["mid", "aside", "early", "late"]),
                library("mid", &["early", "late"]),
                library("aside", &[]),
                library("early", &[]),
                library("late", &[]),
            ],
        }
    }

    /// Writes a project file into each library's folder, and into `tree` that of `all`, which mounts them all.
    fn write(&self, tree: &Path) {
        let mounts = |names: &[&str], up: &str| {
            let each: Vec<String> = (names.iter().map(|n| format!("{n:?}:\"{up}{n}\""))).collect();
            format!("\"mounts\":{{{}}}", each.join(","))
        };
        let write = |folder: &str, keys: String| {
            let file = tree.join(folder).join("antt-project.json");
            std::fs::write(file, format!("{{{keys}}}")).expect("a project file");
        };
        for l in &self.libraries {
            let deps = match l.deps.is_empty() {
                true => String::new(),
                false => format!(",{}", mounts(&l.deps, "../")),
            };
            write(l.name, format!("\"name\":{:?},\"src\":\".\"{deps}", l.name));
        }
        let natives = self.natives.as_ref();
        let natives = natives.map_or(String::new(), |n| format!("\"native-extensions\":{n:?},"));
        let all: Vec<&str> = self.libraries.iter().map(|l| l.name).collect();
        write(
            "",
            format!("\"name\":\"all\",{natives}{}", mounts(&all, "")),
        );
    }

    /// The project after each edit, with what went.
    fn with_one_thing_out(&self) -> Vec<(String, Project)> {
        let mut out = Vec::new();
        for (i, l) in self.libraries.iter().enumerate() {
            // (where another library still mounts it, it is checked all the same)
            let mut without = self.clone();
            without.libraries.remove(i);
            out.push((format!("the entry of {}", l.name), without.clone()));
            if self.libraries.iter().any(|o| o.deps.contains(&l.name)) {
                for other in &mut without.libraries {
                    other.deps.retain(|d| *d != l.name);
                }
                out.push((format!("{}, with its name in every deps", l.name), without));
            }
            if l.deps.len() > 1 {
                let mut without = self.clone();
                without.libraries[i].deps.clear();
                out.push((format!("the key deps of {}", l.name), without));
            }
            for j in 0..l.deps.len() {
                let mut without = self.clone();
                let gone = without.libraries[i].deps.remove(j);
                out.push((format!("{gone} of the deps of {}", l.name), without));
            }
        }
        if let Some(natives) = &self.natives {
            let mut without = self.clone();
            without.natives = None;
            out.push(("the key native-extensions".to_string(), without));
            for j in 0..natives.len() {
                let mut fewer = natives.clone();
                let gone = fewer.remove(j);
                let mut without = self.clone();
                without.natives = Some(fewer);
                out.push((format!("{gone} of native-extensions"), without));
            }
        }
        out
    }
}

/// The modules, each by its file under the project's folder. Those of `home` lean on the project file in these ways. They name another
/// library's items by a `use` line, or by a whole path with no line, each with and without a line beside it that
/// reaches the same library through `mid`. They take such items through `mid` alone: as `mid`'s own definitions, or passed on by its
/// `pub use` lines. They name a native extension's items by a line or by a path, or import a module that does.
const FILES: &[(&str, &str)] = &[
    ("src/Lib.antt", ""),
    ("early/Lib.antt", "pub mod A\n"),
    ("early/A.antt", "abbrev pub y : Type 1\ny = Type 0\n"),
    ("late/Lib.antt", "pub mod Z\n"),
    ("late/Z.antt", "abbrev pub v : Type 1\nv = Type 0\n"),
    ("aside/Lib.antt", "pub mod S\n"),
    ("aside/S.antt", "abbrev pub w : Type 1\nw = Type 0\n"),
    ("mid/Lib.antt", "pub mod M\npub mod Passes\n"),
    (
        "mid/M.antt",
        "from early.A use y\nfrom late.Z use v\n\nabbrev pub first : Type 1\nfirst = y\n\nabbrev pub second : Type 1\nsecond = v\n",
    ),
    (
        "mid/Passes.antt",
        "pub from early.A use y\npub from late.Z use v\n",
    ),
    (
        "home/Lib.antt",
        "mod ByLine\nmod ByLineBesideMid\nmod ByPath\nmod ByPathBesideMid\nmod ThroughMid\nmod PassedByMid\nmod Aside\nmod AsideByPath\nmod Numbers\nmod NumbersByPath\nmod NumbersImported\n",
    ),
    (
        "home/ByLine.antt",
        "from early.A use y\nfrom late.Z use v\n\nabbrev a : Type 1\na = y\n\nabbrev b : Type 1\nb = v\n",
    ),
    (
        "home/ByLineBesideMid.antt",
        "from early.A use y\nfrom late.Z use v\nfrom mid.M use first, second\n\nabbrev a : Type 1\na = y\n\nabbrev b : Type 1\nb = v\n\nabbrev c : Type 1\nc = first\n\nabbrev d : Type 1\nd = second\n",
    ),
    (
        "home/ByPath.antt",
        "abbrev a : Type 1\na = early.A.y\n\nabbrev b : Type 1\nb = late.Z.v\n",
    ),
    (
        "home/ByPathBesideMid.antt",
        "from mid.M use first, second\n\nabbrev a : Type 1\na = early.A.y\n\nabbrev b : Type 1\nb = late.Z.v\n\nabbrev c : Type 1\nc = first\n\nabbrev d : Type 1\nd = second\n",
    ),
    (
        "home/ThroughMid.antt",
        "from mid.M use first, second\n\nabbrev c : Type 1\nc = first\n\nabbrev d : Type 1\nd = second\n",
    ),
    (
        "home/PassedByMid.antt",
        "from mid.Passes use y, v\n\nabbrev a : Type 1\na = y\n\nabbrev b : Type 1\nb = v\n",
    ),
    (
        "home/Aside.antt",
        "from aside.S use w\n\nabbrev e : Type 1\ne = w\n",
    ),
    (
        "home/AsideByPath.antt",
        "abbrev e : Type 1\ne = aside.S.w\n",
    ),
    (
        "home/Numbers.antt",
        "from Prim.Native.Nat use ℕ, ◌+◌\n\nabbrev pub N : Type 0\nN = ℕ\n\npub k : N\nk = 2 + 3\n",
    ),
    (
        "home/NumbersByPath.antt",
        "k : Type 0\nk = Prim.Native.Nat.ℕ\n",
    ),
    (
        "home/NumbersImported.antt",
        "from home.Numbers use N, k\n\nj : N\nj = k\n",
    ),
];

/// The output that must match with and without the cache.
#[derive(Debug, PartialEq, Eq)]
struct Said {
    exit: Option<i32>,
    /// by module file: declarations admitted, rejected, with holes
    modules: BTreeMap<String, (usize, usize, usize)>,
    /// the run's modules, declarations admitted, declarations not admitted
    run: (usize, usize, usize),
    /// the other unindented lines but notes: the errors
    errors: BTreeSet<String>,
}

/// What `antt check` says of the project in `dir`, and how many of its own modules each library took from the cache.
fn check(dir: &Path, cache: Option<&Path>) -> (Said, BTreeMap<String, usize>) {
    let mut antt = Command::new(common::antt_program());
    antt.current_dir(dir)
        .env_remove("ANTT_CACHE_DEBUG")
        .arg("check");
    match cache {
        Some(c) => antt.env("ANTT_CACHE_DIR", c),
        None => antt.arg("--no-cache"),
    };
    let out = antt.arg(".").output().expect("antt runs");
    let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
    let mut said = Said {
        exit: out.status.code(),
        modules: BTreeMap::new(),
        run: (0, 0, 0),
        errors: BTreeSet::new(),
    };
    let mut loaded = BTreeMap::new();
    for line in text.lines() {
        let counted = |what: &str| num_before(line, what).unwrap_or(0);
        if let Some((_, rest)) = line.split_once(": library `") {
            let name = rest.split('`').next().unwrap_or_default();
            // (its own part of the line: what follows tells of its dependencies' modules)
            let own = rest.split(", with ").next().unwrap_or_default();
            let taken = num_before(own, " unchanged, loaded from the cache").unwrap_or(0);
            loaded.insert(name.to_string(), taken);
        } else if line.contains(" checked together: ") {
            said.run = (
                counted(" module(s)"),
                counted(" declaration(s) admitted"),
                counted(" not"),
            );
        } else if let Some((file, rest)) = line.split_once(".antt: ")
            && rest.contains(" declaration(s) admitted")
        {
            // (a cached module prints no rejected or hole count: it has neither)
            let counts = (
                counted(" declaration(s) admitted"),
                counted(" rejected"),
                counted(" with holes"),
            );
            said.modules.insert(file.to_string(), counts);
        } else if !line.starts_with(' ') && !line.contains(": note: ") && !line.is_empty() {
            said.errors.insert(line.to_string());
        }
    }
    (said, loaded)
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a directory");
    for entry in std::fs::read_dir(from).expect("a directory to read") {
        let entry = entry.expect("an entry");
        let (src, dst) = (entry.path(), to.join(entry.file_name()));
        if src.is_dir() {
            copy_dir(&src, &dst);
        } else {
            std::fs::copy(&src, &dst).expect("a file copied");
        }
    }
}

#[test]
fn a_check_over_the_cache_says_what_a_fresh_one_says_after_something_leaves_the_project_file() {
    let base = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join(format!("antt-project-file-edits-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (tree, cold, warm) = (base.join("tree"), base.join("cold"), base.join("warm"));
    for (file, text) in FILES {
        let path = tree.join(file);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("a folder made");
        std::fs::write(path, text).expect("a module written");
    }
    let whole = Project::whole();
    whole.write(&tree);
    let (before, _) = check(&tree, Some(&cold));
    assert_eq!(before.exit, Some(0), "the project checks: {before:?}");
    // (with nothing edited, every module comes from the cache)
    let (again, loaded) = check(&tree, Some(&cold));
    assert_eq!(again.exit, Some(0), "the project checks again: {again:?}");
    assert_eq!(
        loaded.values().sum::<usize>(),
        FILES.len(),
        "the modules taken from the cache with nothing edited: {loaded:?}"
    );
    let edits = whole.with_one_thing_out();
    let (mut differ, mut refused, mut home_from_cache) = (Vec::new(), 0, 0);
    for (what, project) in &edits {
        let _ = std::fs::remove_dir_all(&warm);
        copy_dir(&cold, &warm);
        whole.write(&tree);
        project.write(&tree);
        let (fresh, _) = check(&tree, None);
        let (cached, loaded) = check(&tree, Some(&warm));
        // (exit status 1: the project file is read, and a module is refused)
        refused += usize::from(fresh.exit == Some(1));
        home_from_cache += usize::from(loaded.get("home").is_some_and(|n| *n > 0));
        if fresh != cached {
            differ.push(format!(
                "without {what}:\n  fresh:  {fresh:?}\n  cached: {cached:?}"
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&base);
    assert!(
        differ.is_empty(),
        "a check over the old cache and a check with --no-cache differ:\n{}",
        differ.join("\n")
    );
    // (so that the test cannot pass because no edit gets a module refused, or because `home`, whose modules are the ones at stake, never
    // takes one from the cache)
    assert!(
        refused >= 10,
        "after only {refused} of {} edits is a module refused; expected 10 or more",
        edits.len()
    );
    assert!(
        home_from_cache >= 10,
        "after only {home_from_cache} of {} edits does the library home take a module from the cache; expected 10 or more",
        edits.len()
    );
}

/// The PROJECT FILE is replaced while a command on one of its libraries' folders runs. The command goes by the file as it stood when the
/// folder was looked up in it: it never checks another folder than the one that it was given. Through the built binary.
#[cfg(target_os = "linux")] // (`/proc` shows when the file is open)
mod replaced {
    use super::common;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};

    /// A project whose sources are in `src`, where a body is ill typed. In `other` lies a library with no fault. `src.json` and `other.json`
    /// are the project files that name the one and the other. They are long, so that a read of one takes a while.
    fn project() -> PathBuf {
        let root = option_env!("CARGO_TARGET_TMPDIR")
            .map_or_else(std::env::temp_dir, PathBuf::from)
            .join(format!("antt-test-project-replaced-{}", common::unique()));
        let blanks = " ".repeat(16 << 20);
        for (folder, body) in [("src", "Type 1"), ("other", "Type 0")] {
            std::fs::create_dir_all(root.join(folder)).expect("a folder");
            let text = format!("pub t : Type 1\nt = {body}\n");
            std::fs::write(root.join(folder).join("Lib.antt"), text).expect("a file");
            let text = format!("{{\"name\": \"lib\", {blanks}\"src\": \"{folder}\"}}");
            std::fs::write(root.join(format!("{folder}.json")), text).expect("a file");
        }
        root
    }

    /// Makes `at` the project file that names `folder`, in one step. (By a link: a file system may first write out a new file that is
    /// renamed over another, and the command would long be past its reads.)
    fn put(root: &Path, folder: &str, at: &Path) {
        let link = root.join("link");
        let _ = std::fs::remove_file(&link);
        std::fs::hard_link(root.join(format!("{folder}.json")), &link).expect("a link");
        std::fs::rename(link, at).expect("moved into place");
    }

    /// Waits until `run` has opened the file at `file` for the `nth` time. `false`: it ended before.
    fn has_opened(run: &mut Child, file: &Path, nth: usize) -> bool {
        let open_files = format!("/proc/{}/fd", run.id());
        let (mut times, mut was_open) = (0, false);
        while run.try_wait().expect("waited for").is_none() {
            let links = std::fs::read_dir(&open_files).into_iter().flatten();
            let is_open = (links.flatten())
                .any(|it| std::fs::read_link(it.path()).is_ok_and(|leads_to| leads_to == file));
            times += usize::from(is_open && !was_open);
            if times == nth {
                return true;
            }
            was_open = is_open;
        }
        false
    }

    /// `antt COMMAND` on the library in `folder` of the project at `root`. `antt interface` writes `root/lib.iantt`.
    fn command(command: &str, root: &Path, folder: &str) -> Command {
        let mut run = Command::new(common::antt_program());
        run.env("ANTT_CACHE_DIR", root.join("cache"))
            .arg(command)
            .arg(root.join(folder))
            .args((command == "interface").then(|| root.join("lib.iantt")))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        run
    }

    /// Runs `antt COMMAND` on `src`, and replaces the project file while it is open for the `nth` time. `None`: the command never had it open
    /// that often, in as many as `tries` runs. (A look at `/proc` can come too late for a read that was there.)
    fn replaced_at(
        name: &str,
        root: &Path,
        nth: usize,
        tries: usize,
    ) -> Option<std::process::Output> {
        let file = root.join("antt-project.json");
        (0..tries).find_map(|_| {
            put(root, "src", &file);
            let mut run = command(name, root, "src").spawn().expect("antt runs");
            let replaced = has_opened(&mut run, &file, nth);
            if replaced {
                put(root, "other", &file);
            }
            let run = run.wait_with_output().expect("antt ends");
            replaced.then_some(run)
        })
    }

    #[test]
    fn a_folder_is_checked_by_the_project_file_in_which_it_was_found() {
        let root = project().canonicalize().expect("a folder");
        let (file, interface) = (root.join("antt-project.json"), root.join("lib.iantt"));
        // (with each, the read in which the folder is looked up. Before it, `check` and `report` look for native extensions in the file.)
        for (name, looked_up) in [("check", 2), ("report", 2), ("interface", 1)] {
            // (`other` is accepted, so a command that turns to it says yes)
            put(&root, "other", &file);
            let of_other = command(name, &root, "other").output().expect("antt runs");
            let said = common::said(&of_other.stderr);
            assert!(of_other.status.success(), "`antt {name}`: {said}");
            let _ = std::fs::remove_file(&interface);
            for nth in 1..=looked_up + 1 {
                // (there should be no read after the lookup, so one run is enough to look for it)
                let tries = if nth > looked_up { 1 } else { 20 };
                let Some(run) = replaced_at(name, &root, nth, tries) else {
                    assert!(
                        nth > looked_up,
                        "`antt {name} src`: the project file was not seen open {nth} times"
                    );
                    continue;
                };
                // (1: `src` was checked, and refused. 2: the new file has no library in `src`.)
                assert!(
                    matches!(run.status.code(), Some(1 | 2)) && !interface.exists(),
                    "`antt {name} src`, the project file replaced at read {nth}: {}\n{}{}",
                    run.status,
                    common::said(&run.stdout),
                    common::said(&run.stderr)
                );
            }
        }
        let _ = std::fs::remove_dir_all(root);
    }
}
