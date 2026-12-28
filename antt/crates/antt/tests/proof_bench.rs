// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! The exercises of the proof benchmark (`bench/proofs/exercises`, from the agent tools RFC) are projects of one declaration
//! each, whose body is the hole `?answer`. `bench/proofs/answers.json` gives a solution and an ill-typed term for each. This
//! test holds each exercise to what the benchmark takes from it: as shipped, its one declaration has holes and nothing is
//! wrong besides; with `?answer` replaced by the solution, as `exercise.py` replaces it, the project is admitted in full, on
//! no axiom; with the ill-typed term, the declaration is rejected with a type mismatch.
//!
//! The projects of `bench/proofs/fixtures/projects`, whose saved reports the tests of `reader.py` read, have holes on
//! purpose too. Each is held here to the holes that its report shows, and to nothing else.
//!
//! Why it is here: an exercise or a fixture project has a hole on purpose, so it can never be admitted in full, which is
//! what the project gate asks of a project (`project_gate.rs`). The gate leaves them to this test.

use std::path::{Path, PathBuf};

use antt_elab::project::{PROJECT_FILE, Project};
use antt_elab::session::{CheckOptions, Status, check_library};

mod common;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("antt's folder")
}

/// What a check of the project in `dir` says, with no cache and in one session, as the project gate checks a project: each
/// declaration of its own libraries (those whose sources lie in its folder; what it mounts of another project is a
/// dependency), with its status and the kind of its first error. What would stop the gate on its own (a module that does not
/// load, an axiom that the project file does not accept, a file that is not a module) is a panic.
fn check(dir: &Path) -> Vec<(String, Status, Option<String>)> {
    let project = Project::read(&dir.join(PROJECT_FILE)).unwrap_or_else(|e| panic!("{e}"));
    let folder = dir.canonicalize().expect("the project's folder");
    let own = |k: usize| {
        let src = project.libraries[k].src().expect("a library of files");
        std::fs::canonicalize(src).is_ok_and(|src| src.starts_with(&folder))
    };
    let own: Vec<usize> = (0..project.libraries.len()).filter(|&k| own(k)).collect();
    assert!(!own.is_empty(), "{}: no library of its own", dir.display());
    antt_terms::with_large_stack(move |stack| {
        let mut found = Vec::new();
        for lib in own {
            // (a project file turns on the native extensions that it names)
            let offered = antt_terms::native::NativeRegistry::new(antt_native::ALL);
            let options = CheckOptions {
                natives: antt_terms::native::NativeSet::none_of(offered),
                ..CheckOptions::on(stack)
            };
            let checked = check_library(&project, lib, options)
                .unwrap_or_else(|e| panic!("{}: {e}", project.file.display()));
            assert!(checked.unusable.is_empty(), "{:?}", checked.unusable);
            for m in checked.own_modules() {
                assert!(m.stopped.is_none(), "{} stopped", m.name);
                assert!(m.not_accepted.is_empty(), "{} rests on an axiom", m.name);
                for d in &m.decls {
                    let first = d.errors.first().map(|e| e.kind.name().to_string());
                    found.push((d.name.clone(), d.status, first));
                }
            }
        }
        found
    })
}

/// Holds `found` to `expected`: each declaration that it names has that status, and the kind of its first error if it gives
/// one, and every other declaration is admitted.
fn holds(
    what: &str,
    found: &[(String, Status, Option<String>)],
    expected: &[(&str, Status, Option<&str>)],
) {
    for (name, status, first) in found {
        match expected.iter().find(|(it, _, _)| it == name) {
            None => assert_eq!(*status, Status::Admitted, "{what}: `{name}` ({first:?})"),
            Some((_, wanted, kind)) => {
                assert_eq!(status, wanted, "{what}: `{name}` ({first:?})");
                if let Some(kind) = kind {
                    assert_eq!(first.as_deref(), Some(*kind), "{what}: `{name}`");
                }
            }
        }
    }
    for (name, _, _) in expected {
        assert!(
            found.iter().any(|(it, _, _)| it == name),
            "{what}: no declaration `{name}`"
        );
    }
}

/// A copy of the exercise `name`, with `?answer` replaced by `term`, in a scratch folder that is removed when it is dropped.
struct Filled {
    dir: PathBuf,
}

impl Filled {
    fn new(exercise: &Path, name: &str, term: &str) -> Filled {
        let dir = option_env!("CARGO_TARGET_TMPDIR")
            .map_or_else(std::env::temp_dir, PathBuf::from)
            .join(format!("antt-proof-bench-{name}-{}", common::unique()));
        std::fs::create_dir_all(dir.join("src")).expect("directories");
        std::fs::copy(exercise.join(PROJECT_FILE), dir.join(PROJECT_FILE))
            .expect("the project file");
        let lib = std::fs::read_to_string(exercise.join("src/Lib.antt")).expect("the exercise");
        std::fs::write(dir.join("src/Lib.antt"), lib.replace("?answer", term)).expect("a file");
        Filled { dir }
    }
}

impl Drop for Filled {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn each_exercise_has_one_hole_that_its_solution_fills() {
    let bench = root().join("bench/proofs");
    let answers = std::fs::read_to_string(bench.join("answers.json")).expect("answers.json");
    let answers: serde_json::Value = serde_json::from_str(&answers).expect("JSON");
    let answers = answers.as_object().expect("an object");
    // the exercises are found by program, so that one with no answer, or an answer with no exercise, fails here
    let mut exercises: Vec<String> = std::fs::read_dir(bench.join("exercises"))
        .expect("the exercises")
        .flatten()
        .filter(|e| e.path().join(PROJECT_FILE).is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    exercises.sort();
    let mut answered: Vec<String> = answers.keys().cloned().collect();
    answered.sort();
    assert_eq!(exercises, answered, "the exercises and answers.json");

    for name in &exercises {
        let exercise = bench.join("exercises").join(name);
        let lib = std::fs::read_to_string(exercise.join("src/Lib.antt")).expect("the exercise");
        assert_eq!(lib.matches("?answer").count(), 1, "{name}: one `?answer`");
        holds(
            &format!("{name} as shipped"),
            &check(&exercise),
            &[(name, Status::HasHoles, None)],
        );

        let term = |key: &str| {
            answers[name][key]
                .as_str()
                .unwrap_or_else(|| panic!("{name}: no {key}"))
                .to_string()
        };
        let solved = Filled::new(&exercise, name, &term("solution"));
        holds(
            &format!("{name} with its solution"),
            &check(&solved.dir),
            &[],
        );
        let wrong = Filled::new(&exercise, name, &term("wrong"));
        holds(
            &format!("{name} with its wrong term"),
            &check(&wrong.dir),
            &[(name, Status::Rejected, Some("TypeMismatch"))],
        );
    }
}

/// Every project file below `dir`, as the folder that holds it, from `dir`, written with `/`.
fn projects(dir: &Path, from: &Path, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).expect("a folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            projects(&path, from, out);
        } else if entry.file_name() == PROJECT_FILE {
            let folder = dir.strip_prefix(from).expect("below it");
            out.push(folder.display().to_string().replace('\\', "/"));
        }
    }
}

#[test]
fn the_reader_s_projects_have_the_holes_of_their_reports() {
    let fixtures = root().join("bench/proofs/fixtures/projects");
    // (found by program, so that a new one is not left to the gate's entry with nothing to hold it)
    let mut found = Vec::new();
    projects(&fixtures, &fixtures, &mut found);
    found.sort();
    assert_eq!(found, ["dependency/app", "dependency/dep", "faces"]);

    holds(
        "faces",
        &check(&fixtures.join("faces")),
        &[("stuck", Status::HasHoles, None)],
    );
    holds(
        "dependency/dep",
        &check(&fixtures.join("dependency/dep")),
        &[("pick", Status::HasHoles, None)],
    );
    // (`twice` calls `pick`, whose hole stops it before it is checked; `flip` has a hole of its own)
    holds(
        "dependency/app",
        &check(&fixtures.join("dependency/app")),
        &[
            ("flip", Status::HasHoles, None),
            ("twice", Status::Skipped, Some("DependsOnUnadmitted")),
        ],
    );
}
