// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The project gate: EVERY PROJECT OF THIS REPOSITORY IS HELD TO SOMETHING. The projects are found by program (every
//! `antt-project.json` under antt's folder), so that a new one is gated from the day it is committed. Each is either on
//! the written list below, [`ELSEWHERE`], which names the test that holds it and says why it is not held here, or it is
//! checked here: each of its own libraries whole, in one session, with no cache (`session::check_library`, as the port gate
//! does), and every module must load and be admitted IN FULL, on no axiom but those that the project file accepts.
//!
//! A file may say itself that one declaration of it is meant to be refused, by the header of antt's fixtures
//! (fixtures/README.md): `-- expect: reject [Kind] name` as its first line. Then `name` must end refused, its first error
//! of that kind, and every other declaration of the file admitted. A project whose texts are written for another step limit
//! than the default is checked under that limit: [`STEP_LIMITS`].
//!
//! Why it is here: the other gates each name the trees that they walk, so a project that none of them names could stop
//! checking with every test green.

use std::path::{Path, PathBuf};

use antt_elab::project::{PROJECT_FILE, Project};
use antt_elab::session::{CheckOptions, Status, check_library};
use antt_terms::store::Limits;

#[path = "../../antt-elab/tests/common/internal.rs"]
mod internal;

/// The projects that another test holds: the project's folder, from antt's own (one that ends in `/` stands for every
/// project below that folder), the test, and why the project is not checked here. An entry that meets no project fails the gate.
const ELSEWHERE: &[(&str, &str, &str)] = &[
    (
        "lib",
        "fixture_gate.rs, library_gate",
        "the same contract, and its `-- nf:` pins",
    ),
    (
        "lib/native",
        "fixture_gate.rs, native_library_gate",
        "the same contract, under `--allow-native-ext nat`",
    ),
    (
        "crates/antt/tests/trees/grind",
        "grind.rs, the_library_that_the_oracle_edits_is_admitted",
        "it wants the native numbers",
    ),
    (
        "lib/native-text",
        "fixture_gate.rs, native_text_library_gate",
        "the same contract, with the native extensions that its project file names",
    ),
    (
        "port/",
        "port_gate.rs",
        "the same contract; it finds the trees under port/ by program",
    ),
    (
        "fixtures/",
        "fixture_gate.rs",
        "many are meant to be refused, or take flags: each file is held to its own header; it finds them by program",
    ),
    (
        "docs/primer",
        "primer.rs, the_project_the_primer_ships_is_the_copy_s_and_checks",
        "src/Holes.antt is unfinished on purpose; the other files are held to be admitted in full",
    ),
    (
        "docs/callers-example",
        "callers_example.rs, the_callers_see_what_the_example_s_table_says",
        "one declaration has a hole on purpose and one caller is wrong by its type on purpose; each row of the table in its header is held",
    ),
    (
        "tools/second-reading/controls",
        "tools/second-reading/run.py, a step of the whole gate",
        "one declaration has a hole on purpose; the others are held to be admitted",
    ),
    (
        "crates/antt/tests/steps_bound_time",
        "steps_bound_time_surface_guard.rs",
        "its texts are made for a step limit of their own",
    ),
    (
        "bench/proofs/exercises/",
        "proof_bench.rs, each_exercise_has_one_hole_that_its_solution_fills",
        "each exercise's body is the hole `?answer` on purpose; filled with its solution from answers.json, it is held to be admitted in full",
    ),
    (
        "bench/proofs/fixtures/projects/",
        "proof_bench.rs, the_reader_s_projects_have_the_holes_of_their_reports",
        "their saved reports, which reader.py's tests read, show holes on purpose; each is held to those holes and to nothing else",
    ),
];

/// The projects that are checked here under a step limit other than the default: the project's folder, the limit, and why.
/// An entry that meets no project fails the gate.
const STEP_LIMITS: &[(&str, u64, &str)] = &[(
    "docs/slow-checks/toys",
    10_000_000,
    "some of its files are meant to be refused at this limit; at the default they would take five times as long, or pass; run-all.sh passes the same limit",
)];

/// Every project file below `dir`, sorted. Build products and hidden folders are passed over.
fn projects(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if p.is_dir() {
            if !name.starts_with('.') && name != "target" && name != "node_modules" {
                projects(&p, out);
            }
        } else if name == PROJECT_FILE {
            out.push(p);
        }
    }
}

/// What a module's first line says is meant to be refused: (the kind of its first error, the declaration).
fn meant_to_be_refused(src: &str) -> Option<(&str, &str)> {
    let rest = src.lines().next()?.strip_prefix("-- expect: reject [")?;
    let (kind, name) = rest.split_once("] ")?;
    Some((kind, name.trim()))
}

/// Checks library `lib` of `project` whole, under `steps` steps a task if that is given and under the default if not:
/// (what is wrong, how many modules were seen).
fn check(root: &Path, project: &Project, lib: usize, steps: Option<u64>) -> (Vec<String>, usize) {
    let (root, project) = (root.to_path_buf(), project.clone());
    antt_terms::with_large_stack(move |stack| {
        let shown = |p: &Path| p.strip_prefix(&root).unwrap_or(p).display().to_string();
        let options = match steps {
            Some(steps) => CheckOptions::under(Limits::on(stack).with_max_steps(steps)),
            None => CheckOptions::on(stack),
        };
        // (a project file turns on the native extensions that it names)
        let offered = antt_terms::native::NativeRegistry::new(antt_native::ALL);
        let options = CheckOptions {
            natives: antt_terms::native::NativeSet::none_of(offered),
            ..options
        };
        let checked = match check_library(&project, lib, options) {
            Ok(checked) => checked,
            Err(e) => return (vec![format!("{}: {e}", shown(&project.file))], 0),
        };
        let (mut failures, mut seen) = (Vec::new(), 0);
        for (p, why) in &checked.unusable {
            failures.push(format!("{}: {why} (docs/packaging.md §2.2)", shown(p)));
        }
        failures.extend(internal::in_modules(checked.own_modules()));
        // (a dependency's modules are for the gate of the project that holds them)
        for m in checked.own_modules() {
            seen += 1;
            let file = (m.path.as_deref()).map_or_else(|| m.name.clone(), shown);
            if let Some(e) = &m.stopped {
                failures.push(format!("{file}: stopped: {}", e.render(&m.src)));
                continue;
            }
            for axiom in &m.not_accepted {
                failures.push(format!(
                    "{file}: rests on the axiom {}, which its project file does not accept",
                    axiom.whole_name()
                ));
            }
            let meant = meant_to_be_refused(&m.src);
            if let Some((_, name)) = meant
                && !m.decls.iter().any(|d| d.name == name)
            {
                failures.push(format!(
                    "{file}: its header names `{name}`, which it does not declare"
                ));
            }
            for d in &m.decls {
                let errors = || -> String {
                    let all: Vec<String> = d.errors.iter().map(|e| e.render(&m.src)).collect();
                    all.join("; ")
                };
                match meant.filter(|(_, name)| *name == d.name) {
                    None if matches!(d.status, Status::Admitted | Status::Axiom) => {}
                    None => failures.push(format!(
                        "{file}: `{}` {} — {}",
                        d.name,
                        d.status.name(),
                        errors()
                    )),
                    Some((kind, _)) => {
                        let first = d.errors.first().map(|e| e.kind.name());
                        if d.status == Status::Admitted || first.as_deref() != Some(kind) {
                            failures.push(format!(
                                "{file}: `{}` is meant to be refused with [{kind}], by the file's header, and is {} — {}",
                                d.name,
                                d.status.name(),
                                errors()
                            ));
                        }
                    }
                }
            }
        }
        (failures, seen)
    })
}

#[test]
fn every_project_is_held_to_something() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = std::fs::canonicalize(&root).expect("antt's folder");
    let mut files = Vec::new();
    projects(&root, &mut files);
    // (the Mathlib library has a check of its own)
    files.retain(|it| !it.starts_with(root.join("mathlib")));
    let mut failures: Vec<String> = Vec::new();
    let mut met = vec![false; ELSEWHERE.len()];
    let mut limited = vec![false; STEP_LIMITS.len()];
    let mut jobs: Vec<(Project, usize, Option<u64>)> = Vec::new();
    let mut here: Vec<String> = Vec::new();
    for file in &files {
        let folder = file.parent().expect("a file lies in a folder");
        // (the entries of ELSEWHERE and STEP_LIMITS are written with `/`, which Windows does not print)
        let shown = (folder.strip_prefix(&root).expect("found below it"))
            .display()
            .to_string()
            .replace('\\', "/");
        let listed = ELSEWHERE.iter().position(|(entry, _, _)| {
            *entry == shown || (entry.ends_with('/') && shown.starts_with(entry))
        });
        if let Some(k) = listed {
            met[k] = true;
            continue;
        }
        let project = match Project::read(file) {
            Ok(project) => project,
            Err(e) => {
                failures.push(e);
                continue;
            }
        };
        // its own libraries: those whose sources lie in its folder. What it lists of another project is a dependency.
        let own = |src: &Path| std::fs::canonicalize(src).is_ok_and(|src| src.starts_with(folder));
        let steps = STEP_LIMITS.iter().position(|(entry, _, _)| *entry == shown);
        if let Some(k) = steps {
            limited[k] = true;
        }
        let steps = steps.map(|k| STEP_LIMITS[k].1);
        let before = jobs.len();
        for (k, library) in project.libraries.iter().enumerate() {
            if own(library.src().expect("a library of files")) {
                jobs.push((project.clone(), k, steps));
            }
        }
        if jobs.len() == before {
            failures.push(format!(
                "{shown}: none of its libraries has its sources in the project's own folder, so nothing of it is checked"
            ));
        }
        here.push(shown);
    }
    for ((entry, test, _), met) in ELSEWHERE.iter().zip(met) {
        if !met {
            failures.push(format!(
                "no project is at {entry}, which ELSEWHERE in this file leaves to {test}: take the entry out, or correct it"
            ));
        }
    }
    for ((entry, _, _), met) in STEP_LIMITS.iter().zip(limited) {
        if !met {
            failures.push(format!(
                "no project that is checked here is at {entry}, which STEP_LIMITS in this file names: take the entry out, or correct it"
            ));
        }
    }
    // side by side, each on a thread of its own: the sessions share nothing
    let workers: Vec<_> = (jobs.into_iter())
        .map(|(project, lib, steps)| {
            let root = root.clone();
            std::thread::spawn(move || check(&root, &project, lib, steps))
        })
        .collect();
    let mut seen = 0;
    for worker in workers {
        let (found, modules) = worker
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
        failures.extend(found);
        seen += modules;
    }
    eprintln!(
        "PROJECT-GATE: {} project(s) under {}; checked here: {} ({seen} module(s)); the others are held by the tests that ELSEWHERE names",
        files.len(),
        root.display(),
        here.join(", ")
    );
    if seen == 0 {
        failures.push("no module was checked here: the gate refuses to pass vacuously".to_string());
    }
    assert!(
        failures.is_empty(),
        "PROJECT-GATE: {} failure(s):\n{}",
        failures.len(),
        failures.join("\n")
    );
}
