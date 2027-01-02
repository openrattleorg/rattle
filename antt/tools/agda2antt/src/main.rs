// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

//! agda2antt — translate an Agda library (elaborated, through Agda's reflection) into antt
//! surface modules. The tool was built for Agda's cubical library. See
//! tools/agda2antt/README.md.
//!
//!   agda2antt dump --library LIB --work DIR [--own [--closure [--whole-files] [--again]]
//!                   [--seed NAME]...] MODULE...            run Agda, write DIR/dumps/M.dump:
//!                                                          M's whole closure, or with --own
//!                                                          only what M's own file declares
//!                                                          (--closure: and, by need, what
//!                                                          the files those definitions
//!                                                          mention declare; README.md)
//!   agda2antt emit --library LIB --out SRC DUMP...         write antt modules under SRC
//!   agda2antt port --library LIB --work DIR --out SRC MODULE...   both
//!   agda2antt residue --root TREE --antt BIN [--work DIR]  antt report over TREE/src,
//!                                                          writes DIR/residue/ (never
//!                                                          committed)
//!   agda2antt prune --root TREE --antt BIN [--work DIR]   keep only admitted declarations
//!                                                          under TREE/src; a module with
//!                                                          none left is removed; with
//!                                                          --work, the names of what was
//!                                                          dropped are marked 'pruned' in
//!                                                          DIR/emit-names.tsv
//!   agda2antt sample --library LIB [--work DIR] --out VALUES.json (--terms TERMS.json |
//!                    --first-order --names TSV DUMP...)    Agda's values of closed terms
//!
//! The folder above SRC, which is TREE, holds the antt-project.json that lists SRC as a library's
//! "src": every 'use' path that is written begins with that library's name.
//! LIB is a library's .agda-lib file; --library is given once for every library that a root
//! module, or anything it imports, belongs to (Agda's built-in library needs none).
//! --agda-flags "FLAGS" gives the flags the generated Agda modules are checked under (default:
//! what a module that imports the cubical library needs). --header-note "TEXT" is what each
//! generated antt module says, after the libraries' names, of how to regenerate it.
#![forbid(unsafe_code)]

mod agda;
mod antt;
mod antt_library;
mod copies;
mod dropped;
mod emit;
mod eta;
mod lift;
mod lifted;
mod names;
mod params;
mod passed;
mod residue;
mod sample;
mod sexp;
mod syntax;
mod tree;
mod uncurry;
mod users;
mod withs;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

type R<T> = Result<T, Box<dyn std::error::Error>>;

struct Opts {
    cmd: String,
    libraries: Vec<PathBuf>,
    agda_flags: String,
    work: PathBuf,
    /// --work was given (the default is one directory for every run)
    work_given: bool,
    /// sample: the list of terms to evaluate
    terms: Option<PathBuf>,
    /// sample: make the list from the dumps' types instead
    first_order: bool,
    /// sample --first-order: the emit-names.tsv to take each function's antt name and tags from
    names_table: Option<PathBuf>,
    /// sample: seconds Agda may take over one term
    seconds: u64,
    /// where emit and port write the modules; they require it
    out: Option<PathBuf>,
    agda: PathBuf,
    /// what a generated module says of how to regenerate it, after the libraries' names
    header_note: String,
    support: String,
    /// the tree residue and prune work on; they require it
    root: Option<PathBuf>,
    antt: PathBuf,
    explicit: bool,
    /// emit and port: every field label is written 'Module-Record-label' (README, Commands)
    qualified_labels: bool,
    only: Vec<String>,
    /// 'dump --own' (and 'port --own'): each root's dump holds that file's own definitions only
    own: bool,
    /// with --own: the files that the dumped definitions mention are dumped too, until none is left
    closure: bool,
    /// with --own: the walk of each root starts from these of its exported names only
    seeds: Vec<String>,
    /// with --own --closure: every file reached is dumped from all its exported names, not only
    /// from those asked of it
    whole_files: bool,
    /// with --own --closure: a root is dumped again though its dump is in the work directory
    again: bool,
    rest: Vec<String>,
}

/// Prints what is wrong with the command line, then the usage; runs nothing.
fn bad_command_line(what: &str) -> ! {
    eprintln!("agda2antt: {what}");
    usage()
}

fn usage() -> ! {
    eprintln!(
        "usage: agda2antt (dump|emit|port) --library PATH/NAME.agda-lib [--library ...] [--agda-flags \"FLAGS\"] [--work DIR] --out SRC [--agda BIN] [--header-note \"TEXT\"] [--support MODULE] [--explicit-implicits] [--qualified-labels] [--only MODULE]... [--own [--closure [--whole-files] [--again]] [--seed NAME]...] ARGS...   (dump takes no --out; --only, --explicit-implicits and --qualified-labels are for emit and port, --own and what goes with it for dump and port)\n       agda2antt residue --root TREE --antt BIN [--work DIR]   (writes DIR/residue/)\n       agda2antt prune --root TREE --antt BIN [--work DIR]   (keep only admitted declarations; a module with none is left out; with --work, DIR/emit-names.tsv gets 'pruned' for the names that went)\n       agda2antt sample --library PATH/NAME.agda-lib [--library ...] [--agda-flags \"FLAGS\"] [--work DIR] --out VALUES.json (--terms TERMS.json | --first-order --names emit-names.tsv DUMP...) [--seconds N] [--agda BIN]   (Agda's values of closed terms; with --first-order the terms are made from the dumps' types and written beside VALUES.json)"
    );
    std::process::exit(2)
}

fn parse_args() -> Opts {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().unwrap_or_else(|| usage());
    let mut o = Opts {
        cmd,
        libraries: Vec::new(),
        agda_flags: agda::CUBICAL_FLAGS.into(),
        work: std::env::temp_dir().join("agda2antt"),
        work_given: false,
        terms: None,
        first_order: false,
        names_table: None,
        seconds: 60,
        out: None,
        agda: PathBuf::from("agda"),
        header_note: "Do not edit by hand: regenerate.".into(),
        support: "Cubical.Core.Everything".into(),
        root: None,
        antt: PathBuf::from("antt"),
        explicit: false,
        qualified_labels: false,
        only: Vec::new(),
        own: false,
        closure: false,
        seeds: Vec::new(),
        whole_files: false,
        again: false,
        rest: Vec::new(),
    };
    while let Some(a) = args.next() {
        let mut val = || {
            args.next()
                .unwrap_or_else(|| bad_command_line(&format!("{a} is given no value")))
        };
        match a.as_str() {
            // agda runs in the work directory, so what it is handed is made absolute
            "--library" => {
                let file = absolute(&a, val());
                if o.libraries.contains(&file) {
                    bad_command_line(&format!("--library {} is given twice", file.display()));
                }
                o.libraries.push(file);
            }
            "--agda-flags" => o.agda_flags = val(),
            "--cubical" => gone("--cubical was renamed --library"),
            "--agda-dir" => gone(
                "--agda-dir is no longer an option (Agda2Antt.agda is built into agda2antt): drop it",
            ),
            "--work" => {
                o.work = absolute(&a, val());
                o.work_given = true;
            }
            "--out" => o.out = Some(PathBuf::from(val())),
            "--terms" => o.terms = Some(PathBuf::from(val())),
            "--first-order" => o.first_order = true,
            "--names" => o.names_table = Some(PathBuf::from(val())),
            "--seconds" => {
                let v = val();
                o.seconds = v.parse().unwrap_or_else(|_| {
                    bad_command_line(&format!("--seconds {v} is not a number"))
                });
            }
            "--agda" => o.agda = PathBuf::from(val()),
            "--header-note" => o.header_note = val(),
            "--support" => o.support = val(),
            "--root" => o.root = Some(PathBuf::from(val())),
            "--antt" => o.antt = PathBuf::from(val()),
            "--only" => o.only.push(val()),
            "--own" => o.own = true,
            "--closure" => o.closure = true,
            "--seed" => o.seeds.push(val()),
            "--whole-files" => o.whole_files = true,
            "--again" => o.again = true,
            "--explicit-implicits" => o.explicit = true,
            "--qualified-labels" => o.qualified_labels = true,
            s if s.starts_with("--") => bad_command_line(&format!("there is no option {s}")),
            s => o.rest.push(s.to_string()),
        }
    }
    let cmd = o.cmd.as_str();
    let needs = match cmd {
        "dump" | "emit" | "port" | "sample" if o.libraries.is_empty() => {
            Some("--library PATH/NAME.agda-lib")
        }
        "emit" | "port" if o.out.is_none() => Some("--out SRC"),
        "sample" if o.out.is_none() => Some("--out VALUES.json"),
        "sample" if o.first_order == o.terms.is_some() => {
            Some("either --terms TERMS.json or --first-order with the dumps to read")
        }
        "sample" if o.first_order && o.rest.is_empty() => Some("a dump to read the types from"),
        "sample" if o.first_order && o.names_table.is_none() => {
            Some("--names WORK/emit-names.tsv, the names that emit gave")
        }
        "dump" | "port" if o.rest.is_empty() => Some("a module to dump"),
        "emit" if o.rest.is_empty() => Some("a dump to emit from"),
        "residue" | "prune" if o.root.is_none() => Some("--root TREE"),
        _ => None,
    };
    if let Some(what) = needs {
        bad_command_line(&format!("{cmd} needs {what}"));
    }
    // only the commands that run Agda write a libraries file; the work directory is checked as
    // it finally stands, the default too
    if matches!(cmd, "dump" | "port" | "sample") {
        for file in &o.libraries {
            in_libraries_file("--library", file);
        }
        in_libraries_file("--work", &o.work);
    }
    if cmd == "dump" && o.out.is_some() {
        bad_command_line("dump takes no --out: it writes its dumps under the --work directory");
    }
    // (an unknown command is told so before its options are judged)
    if !["dump", "emit", "port", "residue", "prune", "sample"].contains(&cmd) {
        bad_command_line(&format!("there is no command {cmd}"));
    }
    let own_options = o.own || o.closure || o.whole_files || o.again || !o.seeds.is_empty();
    if own_options && !matches!(cmd, "dump" | "port") {
        bad_command_line(&format!(
            "{cmd} takes none of --own, --closure, --whole-files, --again, --seed: they go with 'dump --own' and 'port --own', which write each root's own definitions only"
        ));
    }
    if !o.seeds.is_empty() && o.rest.len() > 1 {
        bad_command_line(
            "--seed goes with ONE root module: the names it gives are exported names of that module",
        );
    }
    if !o.seeds.is_empty() && !o.own {
        bad_command_line(
            "--seed needs --own: a dump without --own always starts from all its root's exported names",
        );
    }
    if own_options && !o.own {
        bad_command_line(
            "--closure, --whole-files and --again need --own: a dump without --own holds its root's whole closure already",
        );
    }
    if (o.whole_files || o.again) && !o.closure {
        bad_command_line(
            "--whole-files and --again need --closure: they say how the files that a closure run reaches, or finds already dumped, are treated",
        );
    }
    // --only means something to the commands that write modules, and to no other: the others
    // refuse it, so that it is not taken for a limit on what they read or dump
    if !o.only.is_empty() && !matches!(cmd, "emit" | "port") {
        let dump_note = if cmd == "dump" {
            "; what a dump holds is its root's whole closure, or with --own what the root's own file declares"
        } else {
            ""
        };
        bad_command_line(&format!(
            "{cmd} takes no --only: that option restricts which modules 'emit' and 'port' WRITE (they still read every dump they are given){dump_note}"
        ));
    }
    o
}

/// Refuses a path that Agda's libraries file cannot hold: agda2antt writes the paths of the
/// --library files and of the generated library's own file (under --work) into one, where Agda
/// ends an entry at a line end and cuts it at two dashes followed by white space (a dollar sign
/// is written doubled there, Agda::libraries_file).
fn in_libraries_file(option: &str, path: &Path) {
    if let Some(found) = cut_in_libraries_file(&path.to_string_lossy()) {
        bad_command_line(&format!(
            "{option} {path:?} has {found} in it, which Agda's libraries file cannot hold: use a path without it"
        ));
    }
}

/// What in 'text' Agda's reader of a libraries file would end or cut an entry at, if anything.
fn cut_in_libraries_file(text: &str) -> Option<&'static str> {
    if text.contains(['\n', '\r', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}']) {
        return Some("a line end");
    }
    // (every place two dashes stand, overlapping ones too: 'a--- b' is cut at its second dash)
    let chars: Vec<char> = text.chars().collect();
    chars
        .windows(3)
        .any(|w| w[0] == '-' && w[1] == '-' && w[2].is_whitespace())
        .then_some("two dashes followed by white space")
}

/// Makes the value 'path' of 'option' absolute, against the current directory when it is
/// relative (the file need not exist yet). Agda runs in the work directory, so a path that
/// cannot be made absolute is refused.
fn absolute(option: &str, path: String) -> PathBuf {
    std::path::absolute(&path)
        .unwrap_or_else(|e| bad_command_line(&format!("{option} {path:?} cannot be used: {e}")))
}

/// What the driver reads from each --library file.
fn read_libraries(o: &Opts) -> R<Vec<agda::AgdaLib>> {
    o.libraries
        .iter()
        .map(|file| agda::AgdaLib::read(file))
        .collect()
}

/// An option of an earlier version: say what to write instead and run nothing.
fn gone(what: &str) -> ! {
    eprintln!("agda2antt: {what}; nothing done");
    std::process::exit(2)
}

/// One file of an '--own' run: what its dump holds and what other dumps ask of it.
#[derive(Default)]
struct OwnFile {
    /// the file's exported names, once Agda has listed them (one Agda run, kept for a re-dump)
    exported: Option<Vec<String>>,
    /// the names its dump has a record for
    have: std::collections::HashSet<QNameKey>,
    /// the names of this file that other dumps mention or re-export
    asked: Vec<syntax::QName>,
    /// it is dumped from all its exported names BY RIGHT (a root: from --seed's, if any are
    /// given): a root given on the command line, or any file under --whole-files
    whole: bool,
    /// the seeds of its dump: of its last dump by this run, or those that a dump read from the
    /// work directory says it was made from ('None': no dump yet, or one that does not say)
    seeded: Option<std::collections::BTreeSet<String>>,
    /// that dump was made from all the file's exported names
    seeded_whole: bool,
    /// dumped by this run (and not only read)
    made: bool,
    /// its walk is WIDENED to all its exported names though it has no right to them ('whole'):
    /// a name is asked of it that no exported name fits, or that a fitting one did not bring
    widen: bool,
    /// a widened walk failed in this run (for memory, say): it is dumped from the names asked of
    /// it only, and what they do not bring is given up
    whole_failed: bool,
    /// asked names that a dump of this run did not bring: not asked for again
    given_up: std::collections::HashSet<QNameKey>,
    /// its dump file, if it has one (this run's, or one found in the work directory)
    path: Option<PathBuf>,
    /// the names of the records of a dump found in the work directory that does not say what it
    /// was made from (a new dump of the file starts from the exported names they lie under)
    old_names: Vec<String>,
}

fn key(q: &syntax::QName) -> QNameKey {
    (q.text.to_string(), q.idx, q.module_hash)
}

/// The exported name of 'file' to start from for the name 'text' of that file: the name itself
/// if it is listed (a constructor 'D.c' and a field 'R.f' are), else the longest listed name
/// that it lies under; the parts that anonymous modules add ('_') do not count. None where no
/// exported name fits. A name that fits by its spelling need not lead there.
fn seed_for(file: &str, text: &str, exported: &[String]) -> Option<String> {
    let rest = text.strip_prefix(file)?.strip_prefix('.')?;
    let parts: Vec<&str> = rest
        .split('.')
        .filter(|s| !s.is_empty() && *s != "_")
        .collect();
    (1..=parts.len())
        .rev()
        .map(|k| parts[..k].join("."))
        .find(|c| exported.contains(c))
}

fn dump(o: &Opts, libraries: &[agda::AgdaLib], modules: &[String]) -> R<Vec<PathBuf>> {
    if let Some(flag) = agda::hides_marks(&o.agda_flags) {
        return Err(format!(
            "--agda-flags has {flag}: nothing is dumped. Under that flag Agda takes marks on binders that its reflection does not show ('@♭', '@++', '@tick'), so no dump would have them, and the translation would leave them out without a word. Take the flag out if the library checks without it; if not, the library has no translation."
        )
        .into());
    }
    if o.agda_flags
        .split_whitespace()
        .any(|w| w == "--erased-cubical")
    {
        return Err("--agda-flags has --erased-cubical: nothing is dumped. When a module under that flag imports a --cubical module, Agda treats every name of it as erased, and the dump would mark its constructors erased. Use --cubical: such a module imports both kinds.".into());
    }
    let ag = agda::Agda {
        agda: o.agda.clone(),
        libraries: libraries.to_vec(),
        flags: o.agda_flags.clone(),
        work: o.work.clone(),
        own: o.own,
    };
    let dumps = o.work.join("dumps");
    std::fs::create_dir_all(&dumps)?;
    if !o.own {
        // a whole-closure dump of each root, one after another
        let mut out = Vec::new();
        for m in modules {
            let t0 = std::time::Instant::now();
            let names = ag.module_contents(m)?;
            eprintln!(
                "agda2antt: {m}: {} exported names ({:.1}s)",
                names.len(),
                t0.elapsed().as_secs_f64()
            );
            let t1 = std::time::Instant::now();
            let text = ag.dump(m, &names)?;
            let n = text.lines().filter(|l| l.starts_with("(entry ")).count();
            let path = dumps.join(format!("{m}.dump"));
            std::fs::write(&path, &text)?;
            eprintln!(
                "agda2antt: {m}: {n} definitions in its closure dumped to {} ({:.1}s)",
                path.display(),
                t1.elapsed().as_secs_f64()
            );
            out.push(path);
        }
        return Ok(out);
    }
    // --own: each file's dump holds that file's own definitions. The roots are dumped from all
    // their exported names (or from --seed's); with --closure every file of which a dumped
    // definition mentions a name, or a root re-exports one, is dumped too, from the names asked
    // of it (from all its exported names with --whole-files), and a file whose dump is already
    // in the work directory is read instead (the conditions stand at 'found_here' below): so a
    // run that failed part-way is taken up again by the same command.
    let mut finder = {
        let mut roots: Vec<PathBuf> = libraries
            .iter()
            .flat_map(|lib| lib.include.iter().cloned())
            .collect();
        if let Some(p) = prim_root(&o.agda) {
            roots.push(p);
        }
        names::Names::new(roots)
    };
    let mut files: std::collections::BTreeMap<String, OwnFile> = std::collections::BTreeMap::new();
    let mut todo: std::collections::VecDeque<String> = modules.iter().cloned().collect();
    for m in modules {
        files.entry(m.clone()).or_default().whole = true;
    }
    let mut failed: Vec<(String, String)> = Vec::new();
    // names whose file could not be found: their guessed module is no file to dump (a guess is
    // remembered per file, so the later names of that file come back with it and no new guess)
    let mut homeless: Vec<String> = Vec::new();
    let mut guessed_files: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut agda_runs = 0usize;
    while let Some(m) = todo.pop_front() {
        if failed.iter().any(|(f, _)| *f == m) {
            continue;
        }
        let is_root = modules.contains(&m);
        let st = files.entry(m.clone()).or_default();
        if o.whole_files {
            st.whole = true;
        }
        let path = dumps.join(format!("{m}.dump"));
        // A dump that is already in the work directory (--closure only: a plain --own dumps what
        // it is given). What it says it was made from is taken over in every case, so that a
        // new dump of the file keeps what the old one held (another root's run in the same
        // work directory may need it). The dump itself is read in place of a run of Agda,
        // unless it is a root's under --again, older than its own source, cut short, or made by an
        // older agda2antt.
        let mut text: Option<String> = None;
        let mut found_here: Option<usize> = None;
        if o.closure && st.path.is_none() && !st.made && st.seeded.is_none() && path.is_file() {
            let found = std::fs::read_to_string(&path)?;
            match found
                .lines()
                .map(str::trim)
                .find(|l| l.starts_with("(seeds"))
            {
                Some("(seeds-all)") => {
                    st.seeded = Some(Default::default());
                    st.seeded_whole = true;
                }
                Some(l) => {
                    st.seeded = Some(
                        l.trim_start_matches("(seeds")
                            .trim_end_matches(')')
                            .split_whitespace()
                            .map(str::to_string)
                            .collect(),
                    );
                }
                None => {}
            }
            // (a dump that was cut short is not one: its records must parse, and the macro's own
            // count of them must match the '(entry' lines)
            let parsed = emit::Library::parse(&found);
            let declared = found.lines().find_map(|l| {
                l.strip_prefix("(end ")?
                    .strip_suffix(')')?
                    .parse::<usize>()
                    .ok()
            });
            let entry_lines = found.lines().filter(|l| l.starts_with("(entry ")).count();
            let when = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
            let newer_source = match (finder.source_file(&m).and_then(|s| when(&s)), when(&path)) {
                (Some(s), Some(d)) => s > d,
                _ => false,
            };
            if is_root && o.again {
                // (said nothing: it was asked for)
            } else if newer_source {
                eprintln!(
                    "agda2antt: {m}: its dump in the work directory is older than its source: dumped again"
                );
            } else if parsed.is_err() || declared != Some(entry_lines) {
                eprintln!(
                    "agda2antt: {m}: its dump in the work directory is not whole ({entry_lines} records{}; the macro's count says {declared:?}): dumped again",
                    if parsed.is_err() {
                        ", one of which cannot be read"
                    } else {
                        ""
                    }
                );
            } else if let Ok(lib) = &parsed
                && lib.entries.values().any(|e| {
                    matches!(e.defn, syntax::Defn::Function(_))
                        && e.principal == syntax::Principal::NotSaid
                })
            {
                eprintln!(
                    "agda2antt: {m}: its dump in the work directory was made by an older agda2antt (its functions lack '(principal …)'): dumped again"
                );
            } else if let Ok(lib) = &parsed {
                st.have = lib.order.iter().map(key).collect();
                st.path = Some(path.clone());
                found_here = Some(lib.order.len());
                text = Some(found.clone());
            }
            // (a dump that does not say what it was made from: the exported names that its
            // records lie under are found when the file's exported names are known, below; its
            // records' names are kept for that even where the dump itself is not used)
            if st.seeded.is_none()
                && let Ok(lib) = &parsed
            {
                st.old_names = lib.order.iter().map(|q| q.text.to_string()).collect();
            }
        }
        // what is asked of it and not there
        let lacking: Vec<syntax::QName> = st
            .asked
            .iter()
            .filter(|q| !st.have.contains(&key(q)) && !st.given_up.contains(&key(q)))
            .cloned()
            .collect();
        // (a root, or any file with --whole-files, wants a dump made from all the exported names:
        // a dump that says it was made from some of them will not do; one that does not say is
        // taken on trust)
        let seeded_root = is_root && !o.seeds.is_empty();
        let wants_whole = st.whole && !seeded_root;
        let not_whole = wants_whole && st.seeded.is_some() && !st.seeded_whole;
        // (a root with --seed whose dump in the work directory was made from other names)
        let other_seeds = seeded_root
            && st.path.is_some()
            && !st.seeded_whole
            && !o
                .seeds
                .iter()
                .all(|s| st.seeded.as_ref().is_some_and(|had| had.contains(s)));
        let must_run = st.path.is_none() || !lacking.is_empty() || not_whole || other_seeds;
        if let Some(n) = found_here {
            if other_seeds {
                eprintln!(
                    "agda2antt: {m}: its dump in the work directory ({n} definitions) was made from other names than --seed gives now: dumped again, from those and these"
                );
            } else if not_whole && lacking.is_empty() {
                eprintln!(
                    "agda2antt: {m}: its dump in the work directory ({n} definitions) was made from some of its exported names and all are wanted here: dumped again"
                );
            } else if lacking.is_empty() {
                eprintln!(
                    "agda2antt: {m}: its dump is already in the work directory ({n} definitions): read, not dumped again"
                );
            } else {
                eprintln!(
                    "agda2antt: {m}: its dump in the work directory ({n} definitions) lacks {} name(s) asked of it ({})",
                    lacking.len(),
                    preview_line(
                        &lacking
                            .iter()
                            .map(|q| &*q.text)
                            .collect::<Vec<_>>()
                            .join(" "),
                        300
                    )
                );
            }
        }
        let again = st.made;
        if must_run {
            'run: {
                // (a dump that stands and was made from all the exported names cannot be
                // bettered: the names it lacks are given up without a run of Agda)
                if st.path.is_some() && st.seeded_whole && !other_seeds && !not_whole {
                    for q in &lacking {
                        eprintln!(
                            "agda2antt: {m}: {} is asked of it and its dump, made from all its exported names, does not hold it; it is named again in the closing line, and emit writes a hole where it is used",
                            q.text
                        );
                        st.given_up.insert(key(q));
                    }
                    break 'run;
                }
                let t0 = std::time::Instant::now();
                let exported = match &st.exported {
                    Some(e) => e.clone(),
                    None => match ag.module_contents(&m) {
                        Ok(e) => {
                            eprintln!(
                                "agda2antt: {m}: {} exported names ({:.1}s)",
                                e.len(),
                                t0.elapsed().as_secs_f64()
                            );
                            st.exported = Some(e.clone());
                            e
                        }
                        Err(e) if o.closure => {
                            eprintln!("agda2antt: {m}: NOT dumped: {e}");
                            failed.push((m.clone(), e.to_string()));
                            // (what its older dump, if one was read, mentions is still followed)
                            break 'run;
                        }
                        Err(e) => return Err(e),
                    },
                };
                // The seeds. What its dump was made from before (this run's last dump of it, or what
                // a dump read from the work directory says; for one that does not say, the exported
                // names that its records lie under), so that the new dump holds what the old one
                // held: other dumps, of this run or of another root's run in the same work
                // directory, may need it. Then: all the exported names for a file that wants them;
                // --seed's for a root; and what is asked of it.
                let mut seeds: std::collections::BTreeSet<String> =
                    st.seeded.clone().unwrap_or_default();
                if st.seeded_whole {
                    seeds.extend(exported.iter().cloned());
                }
                if st.seeded.is_none() {
                    seeds.extend(
                        st.old_names
                            .iter()
                            .filter_map(|text| seed_for(&m, text, &exported)),
                    );
                }
                if seeded_root {
                    let absent: Vec<&String> =
                        o.seeds.iter().filter(|s| !exported.contains(s)).collect();
                    if !absent.is_empty() {
                        return Err(format!(
                            "{m} exports no {} (its exported names: {})",
                            absent
                                .iter()
                                .map(|s| s.as_str())
                                .collect::<Vec<_>>()
                                .join(", "),
                            preview_line(&exported.join(" "), 600)
                        )
                        .into());
                    }
                    seeds.extend(o.seeds.iter().cloned());
                } else if st.whole {
                    seeds.extend(exported.iter().cloned());
                }
                // what is asked of it: the exported names that fit; a name that none fits makes all
                // the exported names the seeds, unless the walk from all of them has failed
                // before in this run ('narrow' is what is fallen back to then)
                let mut narrow = seeds.clone();
                if !wants_whole {
                    let mut unfit: Vec<&syntax::QName> = Vec::new();
                    for q in &st.asked {
                        match seed_for(&m, &q.text, &exported) {
                            Some(s) => {
                                seeds.insert(s);
                            }
                            None => unfit.push(q),
                        }
                    }
                    narrow = seeds.clone();
                    if let Some(q) = unfit.first()
                        && !st.whole_failed
                        && !st.given_up.contains(&key(q))
                    {
                        eprintln!(
                            "agda2antt: {m}: {} is asked of it and no exported name of it leads there by its spelling: it is dumped from all its {} exported names (this can bring more than the closure needs)",
                            q.text,
                            exported.len()
                        );
                        st.widen = true;
                    }
                    // (or an earlier dump of it did not bring what a fitting name should have)
                    if st.widen && !st.whole_failed {
                        seeds.extend(exported.iter().cloned());
                    }
                }
                // The same seeds as its dump was made from bring the same dump: what it lacks it will
                // lack again. Then all the exported names are tried (the exported name that fits a
                // name's spelling need not lead to it); where the dump was made from all of them
                // already, the names are given up. Either way what the dump mentions is read below.
                let made_from: std::collections::BTreeSet<String> = if st.seeded_whole {
                    exported.iter().cloned().collect()
                } else {
                    st.seeded.clone().unwrap_or_default()
                };
                let mut run = true;
                let every: std::collections::BTreeSet<String> = exported.iter().cloned().collect();
                if st.path.is_some()
                    && st.seeded.is_some()
                    && made_from == seeds
                    && !not_whole
                    && !other_seeds
                {
                    if !seeded_root && made_from != every && !st.whole_failed {
                        eprintln!(
                            "agda2antt: {m}: {} name(s) asked of it are not in its dump, which was made from the exported names that fit them ({}): it is dumped once more, from all its exported names",
                            lacking.len(),
                            preview_line(
                                &lacking
                                    .iter()
                                    .map(|q| &*q.text)
                                    .collect::<Vec<_>>()
                                    .join(" "),
                                300
                            )
                        );
                        st.widen = true;
                        seeds.extend(exported.iter().cloned());
                    } else {
                        for q in &lacking {
                            eprintln!(
                                "agda2antt: {m}: {} is asked of it and its dump, made from the same exported names as would be taken now, does not hold it; it is named again in the closing line, and emit writes a hole where it is used",
                                q.text
                            );
                            st.given_up.insert(key(q));
                        }
                        run = false;
                    }
                }
                if run {
                    let list: Vec<String> = exported
                        .iter()
                        .filter(|n| seeds.contains(*n))
                        .cloned()
                        .collect();
                    let t1 = std::time::Instant::now();
                    let mut list = list;
                    let dumped = match ag.dump(&m, &list) {
                        Ok(t) => t,
                        // A walk that was WIDENED to all the exported names (for a name that no
                        // exported name fits, or that a fitting one did not bring) and fails,
                        // for memory say, is not the file's failure: the walk from the names
                        // that fit is what the closure needs; what it does not bring is given up.
                        Err(e) if o.closure && seeds != narrow && !wants_whole => {
                            eprintln!(
                                "agda2antt: {m}: the walk from all its exported names failed ({}); the walk from the {} that fit what is asked of it is what its dump holds, or is made now, and what that does not bring is given up",
                                preview_line(e.to_string().lines().next().unwrap_or(""), 200),
                                narrow.len()
                            );
                            st.whole_failed = true;
                            st.widen = false;
                            seeds = narrow.clone();
                            if st.path.is_some() && made_from == seeds {
                                // (its dump as it stands is that walk's)
                                for q in &lacking {
                                    eprintln!(
                                        "agda2antt: {m}: {} is asked of it and its dump does not hold it (the exported names that fit did not bring it, and the walk from all of them failed); it is named again in the closing line, and emit writes a hole where it is used",
                                        q.text
                                    );
                                    st.given_up.insert(key(q));
                                }
                                break 'run;
                            }
                            list = exported
                                .iter()
                                .filter(|n| seeds.contains(*n))
                                .cloned()
                                .collect();
                            match ag.dump(&m, &list) {
                                Ok(t) => t,
                                Err(e) => {
                                    eprintln!("agda2antt: {m}: NOT dumped: {e}");
                                    failed.push((m.clone(), e.to_string()));
                                    break 'run;
                                }
                            }
                        }
                        Err(e) if o.closure => {
                            eprintln!("agda2antt: {m}: NOT dumped: {e}");
                            failed.push((m.clone(), e.to_string()));
                            // (what its older dump, if one was read, mentions is still followed)
                            break 'run;
                        }
                        Err(e) => return Err(e),
                    };
                    agda_runs += 1;
                    let n = dumped.lines().filter(|l| l.starts_with("(entry ")).count();
                    // the dump says what it was made from (a line that no reader of records looks at), so
                    // that a later run that finds it knows; written beside and renamed, so that a dump
                    // in the work directory is never half a dump
                    let all = list.len() == exported.len();
                    let dumped = format!(
                        "{}\n{dumped}",
                        if all {
                            "(seeds-all)".to_string()
                        } else {
                            format!("(seeds {})", list.join(" "))
                        }
                    );
                    let beside = dumps.join(format!("{m}.dump.writing"));
                    std::fs::write(&beside, &dumped)?;
                    std::fs::rename(&beside, &path)?;
                    eprintln!(
                        "agda2antt: {m}: {n} definitions of its own dumped{} to {} from {} ({:.1}s); the rest of its closure is left to other dumps",
                        if again {
                            format!(" again ({} more name(s) asked of it)", lacking.len())
                        } else {
                            String::new()
                        },
                        path.display(),
                        if list.len() == exported.len() {
                            format!("all its {} exported names", exported.len())
                        } else {
                            format!("{} of its {} exported names", list.len(), exported.len())
                        },
                        t1.elapsed().as_secs_f64()
                    );
                    let lib = emit::Library::parse(&dumped)?;
                    st.have = lib.order.iter().map(key).collect();
                    st.seeded = Some(seeds);
                    st.seeded_whole = all;
                    st.made = true;
                    st.path = Some(path.clone());
                    let still: Vec<&syntax::QName> = lacking
                        .iter()
                        .filter(|q| !st.have.contains(&key(q)))
                        .collect();
                    if !still.is_empty() && !all && !seeded_root && !st.whole_failed {
                        // an exported name that fits a name's spelling need not lead to it: all the
                        // exported names are tried before the name is given up
                        eprintln!(
                            "agda2antt: {m}: {} name(s) asked of it are not in its dump ({}): it is dumped once more, from all its exported names",
                            still.len(),
                            preview_line(
                                &still.iter().map(|q| &*q.text).collect::<Vec<_>>().join(" "),
                                300
                            )
                        );
                        st.widen = true;
                        if !todo.contains(&m) {
                            todo.push_back(m.clone());
                        }
                    } else {
                        for q in still {
                            eprintln!(
                                "agda2antt: {m}: {} was asked of it and its dump does not hold it (a seed that Agda would not take, a name that no exported name leads to where the walk from all of them failed or was the one made, or a root limited by --seed); it is named again in the closing line, and emit writes a hole where it is used",
                                q.text
                            );
                            st.given_up.insert(key(q));
                        }
                    }
                    text = Some(dumped);
                }
            }
        }
        let Some(text) = text else {
            continue;
        };
        // the names that this file's dump leaves to other dumps: what its definitions mention
        // and have no record here, and what the root re-exports
        let lib = emit::Library::parse(&text)?;
        let mut elsewhere = emit::Library::elsewhere(&text)?;
        let reexported = elsewhere.len();
        for q in &lib.order {
            emit::entry_mentions(&lib.entries[q], &mut elsewhere);
        }
        if reexported > 0 {
            eprintln!(
                "agda2antt: {m}: {reexported} of its exported names belong to other files (it re-exports them): they are left to those files' dumps"
            );
        }
        let mut seen: std::collections::HashSet<QNameKey> = std::collections::HashSet::new();
        let mut more: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for q in elsewhere.iter().filter(|q| !lib.entries.contains_key(*q)) {
            if !seen.insert(key(q)) {
                continue;
            }
            let guesses = finder.guessed().len();
            let f = finder.module_of(q);
            if finder.guessed().len() > guesses {
                guessed_files.insert(f.clone());
            }
            if guessed_files.contains(&f) {
                homeless.push(q.text.to_string());
                continue;
            }
            // (asked even where its dump holds the name already: a later dump of that file is
            // seeded from all that is asked of it, and must not lose what this one needs)
            let other = files.entry(f.clone()).or_default();
            if other.asked.iter().any(|a| a == q) {
                continue;
            }
            other.asked.push(q.clone());
            if !other.have.contains(&key(q)) {
                more.insert(f);
            }
        }
        if more.is_empty() {
            continue;
        }
        if o.closure {
            let fresh: Vec<&String> = more
                .iter()
                .filter(|f| files[*f].path.is_none() && !todo.contains(*f))
                .collect();
            if !fresh.is_empty() {
                eprintln!(
                    "agda2antt: {m}: it leads to {} more file(s): {}",
                    fresh.len(),
                    fresh
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                );
            }
            for f in more {
                if !todo.contains(&f) {
                    todo.push_back(f);
                }
            }
        } else {
            let absent: Vec<&String> = more
                .iter()
                .filter(|f| !modules.contains(*f) && !dumps.join(format!("{f}.dump")).is_file())
                .collect();
            if !absent.is_empty() {
                eprintln!(
                    "agda2antt: {m}: what it leaves to other dumps is in {} file(s) that are neither among the roots given nor dumped in the work directory (a dump that IS there may have been made by need and lack what is asked here: only the --closure command looks): {}",
                    absent.len(),
                    absent
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                );
            }
        }
    }
    // the closing line: over every dump of the closure, this run's and those it read
    // (checked against the dump files themselves, not against what the loop remembers of them)
    let out: Vec<PathBuf> = files.values().filter_map(|f| f.path.clone()).collect();
    let mut held: std::collections::HashSet<QNameKey> = std::collections::HashSet::new();
    let mut wanted: Vec<syntax::QName> = Vec::new();
    for p in &out {
        let text = std::fs::read_to_string(p)?;
        let lib = emit::Library::parse(&text)?;
        wanted.extend(emit::Library::elsewhere(&text)?);
        for q in &lib.order {
            emit::entry_mentions(&lib.entries[q], &mut wanted);
            held.insert(key(q));
        }
    }
    let records = held.len();
    let mut missing: Vec<String> = wanted
        .iter()
        .filter(|q| !held.contains(&key(q)))
        .map(|q| q.text.to_string())
        .collect();
    missing.sort();
    missing.dedup();
    let made = files.values().filter(|f| f.made).count();
    let read = files
        .values()
        .filter(|f| f.path.is_some() && !f.made)
        .count();
    eprintln!(
        "agda2antt: {} file(s) in all: {made} dumped by this run in {agda_runs} run(s) of the walk{}{}; {records} definitions; {} name(s) that they mention are in none of these dumps{}",
        out.len(),
        if agda_runs > made {
            format!(" ({} of them again, as more was asked)", agda_runs - made)
        } else {
            String::new()
        },
        if o.closure {
            format!(", {read} read from the work directory as they were")
        } else {
            String::new()
        },
        missing.len(),
        if missing.is_empty() {
            String::new()
        } else {
            format!(
                " (emit writes a hole where one is used): {}",
                preview_line(&missing.join(" "), 2000)
            )
        }
    );
    homeless.sort();
    homeless.dedup();
    for g in &homeless {
        eprintln!(
            "agda2antt: no source file was found for {g}: it is in no dump; pass the library that declares it with --library"
        );
    }
    if !failed.is_empty() {
        return Err(format!(
            "{} file(s) could not be dumped (the others are in {}; once what failed is mended, a larger heap say, the same command again dumps only those files and what they lead to): {}",
            failed.len(),
            dumps.display(),
            failed
                .iter()
                .map(|(m, e)| format!("{m} ({})", preview_line(e.lines().next().unwrap_or(""), 200)))
                .collect::<Vec<_>>()
                .join("; ")
        )
        .into());
    }
    Ok(out)
}

fn prim_root(agda: &Path) -> Option<PathBuf> {
    let out = std::process::Command::new(agda)
        .arg("--print-agda-data-dir")
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(PathBuf::from(s).join("lib").join("prim"))
    }
}

/// What tells one Agda name from another: its text, its index in its file, its file's hash.
type QNameKey = (String, u64, u64);

/// A line for a log: at most 'n' characters of it, with a mark where it was cut.
pub fn preview_line(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(n).collect::<String>())
    }
}

/// How many lines of an emitted module hold '{-' outside a line comment (see its use in 'emit').
fn block_comment_openers(text: &str) -> usize {
    text.lines()
        .filter(|l| !l.trim_start().starts_with("--") && l.contains("{-"))
        .count()
}

/// The name table beside emit-summary.txt. emit-names.tsv: one line for each Agda name the
/// emitter gave an antt name, tab-separated, no header: the Agda qualified name, the antt module,
/// the antt identifier, the kind, what became of its declaration, the rewritings the declaration
/// went through (tags joined by commas, or '-'), and for a field how antt projects it ('.fun',
/// else '-'): README.md, "emit-names.tsv", says what each kind, state and tag means.
/// emit-units.tsv: for the same names in the same order, the antt module and the spelling of
/// the declaration that holds the name, which is what 'prune' keeps or drops. A name with a
/// tab, a space or a line break in it would break a reader of the table, so it is an error.
fn write_name_table(work: &Path, rows: &[emit::NameRow]) -> R<()> {
    let mut sorted: Vec<&emit::NameRow> = rows.iter().collect();
    sorted.sort_by(|a, b| {
        (&a.module, &a.agda, &a.identifier, &a.unit).cmp(&(
            &b.module,
            &b.agda,
            &b.identifier,
            &b.unit,
        ))
    });
    let mut names = String::new();
    let mut units = String::new();
    for r in sorted {
        let projection = r.projection.as_deref().unwrap_or("-");
        for field in [&r.agda, &r.module, &r.identifier, &r.unit, projection] {
            if field.contains(['\t', ' ', '\n']) {
                return Err(format!(
                    "emit-names.tsv and emit-units.tsv were not written (the modules were): the name '{field}' has a space, a tab or a line break in it, which the table cannot hold"
                )
                .into());
            }
        }
        let paths = if r.paths.is_empty() {
            "-".to_string()
        } else {
            r.paths.join(",")
        };
        names.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{paths}\t{projection}\n",
            r.agda, r.module, r.identifier, r.kind, r.state
        ));
        units.push_str(&format!("{}\t{}\t{}\n", r.agda, r.declared_in, r.unit));
    }
    std::fs::write(work.join("emit-names.tsv"), names)?;
    std::fs::write(work.join("emit-units.tsv"), units)?;
    Ok(())
}

/// After 'prune': the rows of WORK/emit-names.tsv (if the emission that made the tree wrote one
/// there) whose declaration is no longer in the tree get 'pruned' for their state. A row's
/// declaration is the block that WORK/emit-units.tsv names for it, found by its '-- @generated'
/// line in the module's file under ROOT/src. Returns how many rows it turned, None where there
/// is no table.
fn mark_pruned(work: &Path, root: &Path) -> R<Option<usize>> {
    let (names_file, units_file) = (work.join("emit-names.tsv"), work.join("emit-units.tsv"));
    let (names, units) = match (
        std::fs::read_to_string(&names_file),
        std::fs::read_to_string(&units_file),
    ) {
        (Ok(names), Ok(units)) => (names, units),
        (Err(_), Err(_)) => return Ok(None),
        _ => {
            return Err(format!(
                "of {} and {} only one is there: run emit again with this work directory, then prune",
                names_file.display(),
                units_file.display()
            )
            .into());
        }
    };
    if names.lines().count() != units.lines().count() {
        return Err(format!(
            "{} and {} have different numbers of lines: run emit again with this work directory, then prune",
            names_file.display(),
            units_file.display()
        )
        .into());
    }
    let mut kept: std::collections::HashMap<String, BTreeSet<String>> = Default::default();
    let mut out = String::new();
    let mut turned = 0;
    for (row, unit) in names.lines().zip(units.lines()) {
        let mut cols: Vec<&str> = row.split('\t').collect();
        let unit: Vec<&str> = unit.split('\t').collect();
        if cols.len() != 7 || unit.len() != 3 || cols[0] != unit[0] {
            return Err(format!(
                "{} and {} do not go together line by line: run emit again with this work directory, then prune",
                names_file.display(),
                units_file.display()
            )
            .into());
        }
        let module = unit[1];
        let blocks = kept.entry(module.to_string()).or_insert_with(|| {
            let file = names::Names::module_path(&root.join("src"), module);
            std::fs::read_to_string(file)
                .map(|text| {
                    text.lines()
                        .filter_map(|l| l.strip_prefix(emit::MARKER))
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default()
        });
        if !matches!(cols[4], "skipped" | "inline" | "pruned") && !blocks.contains(unit[2]) {
            cols[4] = "pruned";
            turned += 1;
        }
        out.push_str(&cols.join("\t"));
        out.push('\n');
    }
    std::fs::write(&names_file, out)?;
    Ok(Some(turned))
}

/// What emit-summary.txt says of a name whose module had to be guessed from its spelling.
const GUESSED: &str = "its module was guessed from its name";

/// The antt library that 'emit' and 'port' write modules into. They ask for it before they do anything else: a
/// project file that is missing or names no such library is then told at once, and not after Agda has
/// dumped a large library.
fn written_into(o: &Opts) -> R<antt_library::AnttLibrary> {
    let out = o
        .out
        .as_deref()
        .expect("parse_args requires --out for emit and port");
    antt_library::AnttLibrary::at(out)
}

fn emit(
    o: &Opts,
    into: &antt_library::AnttLibrary,
    libraries: &[agda::AgdaLib],
    dumps: &[PathBuf],
) -> R<bool> {
    let out = o
        .out
        .as_deref()
        .expect("parse_args requires --out for emit and port");
    let started = std::time::Instant::now();
    let mut lap = started;
    // (step, seconds) for each step before emission, printed as one line on stderr at the end
    let mut took: Vec<(&str, f64)> = Vec::new();
    let mut mark = |what: &'static str, took: &mut Vec<(&str, f64)>| {
        let now = std::time::Instant::now();
        took.push((what, now.duration_since(lap).as_secs_f64()));
        lap = now;
    };
    let mut lib: Option<emit::Library> = None;
    for d in dumps {
        let text = std::fs::read_to_string(d)?;
        let l = emit::Library::parse(&text)?;
        match &mut lib {
            None => lib = Some(l),
            Some(acc) => acc.merge(l),
        }
    }
    let Some(mut lib) = lib else {
        return Err("no dumps given".into());
    };
    mark("reading the dumps", &mut took);
    // the arguments Agda dropped from calls are written back while a copy's type still says what
    // the copy was applied to (params.rs)
    let before = params::recover(&mut lib);
    mark("arguments left out of calls (params.rs)", &mut took);
    // before names and roots are computed: what a module application copies becomes the
    // original, and the copies get no names
    let mut passes = copies::resolve(&mut lib)?.lines();
    mark("module-application copies (copies.rs)", &mut took);
    // before the calls' left-out arguments are read off types again: a copied projection's clause
    // gets the parameters Agda left out of it, and its record argument becomes a plain variable
    // (dropped.rs)
    let dropped = dropped::apply(&mut lib, o.explicit);
    passes.extend(dropped.lines());
    mark("copied fields' clauses (dropped.rs)", &mut took);
    // and again: a value declared through another application of the module had another copy of
    // the record in its type, and only now do that type and the function's type name the same
    // record
    let after = params::recover(&mut lib);
    mark("arguments left out of calls again (params.rs)", &mut took);
    if before.written + after.written + after.left > 0 {
        passes.insert(
            0,
            format!(
                "Agda leaves the leading arguments out of calls of functions it treats like projections: {} such calls got them back from the type of the next argument, {} keep '_' there (antt fills those in, or reports \"was not determined\" at the call)",
                before.written + after.written,
                after.left
            ),
        );
    }
    // after the copies pass, so that every call of a with-function is a call of the original
    // (withs.rs)
    let reordered = withs::reorder(&mut lib);
    passes.extend(reordered.lines());
    mark("with-functions' argument order (withs.rs)", &mut took);
    // a with-function that keeps a recursive field as its own argument: its calls of the parent
    // on that copy are made in the clause (lift.rs)
    let lifted = lift::apply(&mut lib, &reordered.partly);
    passes.extend(lifted.lines());
    mark(
        "with-functions' calls on recursive fields (lift.rs)",
        &mut took,
    );
    // every other call of a parent from its where- and with-functions (passed.rs)
    // (a group with a hand-written override is left alone: the override was written against the
    // signatures as they are. The names are not assigned yet, so the file is looked for by the
    // Agda name's last part, under the part before the first anonymous module)
    let port = out.parent().unwrap_or(Path::new("."));
    let spellings = match port.join("SPELLINGS.tsv") {
        table if table.is_file() => names::Spellings::read(&std::fs::read_to_string(table)?)?,
        _ => names::Spellings::default(),
    };
    let overrides = port.join("overrides");
    let overridden = |q: &syntax::QName| {
        let (path, last) = q.text.rsplit_once('.').unwrap_or(("", &q.text));
        let module = spellings.module(path.split("._").next().unwrap_or(path));
        let file = emit::override_file(&spellings.name_in(&module, last.into()));
        overrides.join(module).join(file).is_file()
    };
    let passed = passed::apply(&mut lib, &overridden);
    passes.extend(passed.lines());
    mark("helpers' calls of their parents (passed.rs)", &mut took);
    // withs::reorder reads a with-function's arguments as Agda made them, so this runs after it
    // (uncurry.rs)
    let uncurried = uncurry::apply(&mut lib);
    passes.extend(uncurried.lines());
    mark("record arguments taken apart (uncurry.rs)", &mut took);
    // last, because the passes above change types and this one compares signatures: a copy that
    // is its original applied to only some arguments binds the rest where the two differ, and a
    // definition given as a λ with hidden arguments binds those on the left (eta.rs)
    let refused = dropped.refused.iter().map(|(f, _)| f.clone()).collect();
    let expanded = eta::apply(&mut lib, o.explicit, &refused);
    passes.extend(expanded.lines());
    mark("arguments bound on the left (eta.rs)", &mut took);
    for line in &passes {
        eprintln!("agda2antt: {line}");
    }
    eprintln!(
        "agda2antt: before emission, {:.1} s for {} definitions: {}",
        started.elapsed().as_secs_f64(),
        lib.order.len(),
        took.iter()
            .map(|(what, s)| format!("{what} {s:.1} s"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let mut roots: Vec<PathBuf> = libraries
        .iter()
        .flat_map(|lib| lib.include.iter().cloned())
        .collect();
    if let Some(p) = prim_root(&o.agda) {
        roots.push(p);
    }
    let mut names = names::Names::new(roots);
    names.spellings = spellings;
    names.library = into.name().to_string();
    let entries: Vec<syntax::Entry> = lib.order.iter().map(|q| lib.entries[q].clone()).collect();
    names.assign(&entries);
    let plan = {
        let mut em = emit::Emitter::new(&lib, &names, o.explicit);
        em.overrides = Some(overrides.clone());
        emit::modules::plan(&em, into)
    };
    for layout in plan.layouts {
        names.place(layout);
    }
    for line in plan.lines {
        eprintln!("agda2antt: {line}");
        passes.push(line);
    }
    let mut em = emit::Emitter::new(&lib, &names, o.explicit);
    for (is, belongs) in &plan.misplaced {
        eprintln!("agda2antt: STALE OVERRIDE {is} is not applied: its place is {belongs}");
    }
    em.stale_overrides.set(plan.misplaced.len());
    em.dropped = plan.dropped;
    em.qualified_labels = o.qualified_labels;
    em.declined = passed.declined.iter().cloned().collect();
    // a label that two fields share is reported here and, through 'passes', in emit-summary.txt
    for line in em.labels_written_alike() {
        eprintln!("agda2antt: {line}");
        passes.push(line);
    }
    em.overrides = Some(overrides);
    em.support_module = o.support.clone();
    em.with_reordered = reordered.moved.iter().cloned().collect();
    em.calls_passed_in = passed.passed.iter().map(|(g, _)| g.clone()).collect();
    em.clause_refused = dropped.refused.iter().cloned().collect();
    em.uncurried = uncurried.split.iter().map(|(g, _)| g.clone()).collect();
    let made_from: Vec<&str> = libraries.iter().map(|lib| lib.name.as_str()).collect();
    em.provenance = format!("({}, Agda 2.8.0). {}", made_from.join(", "), o.header_note);
    // every module that has at least one name, unless --only restricts
    let mut modules: BTreeSet<String> = BTreeSet::new();
    for q in &lib.order {
        if let Some(n) = names.get(q)
            && (o.only.is_empty() || o.only.contains(&n.file))
        {
            modules.extend([n.file.clone(), n.module.clone()]);
        }
    }
    let mut all_clean = true;
    let mut name_rows: Vec<emit::NameRow> = Vec::new();
    let mut summary: String = passes.iter().map(|l| format!("{l}\n")).collect();
    let namesakes = emit::namesakes(lib.order.iter());
    if !namesakes.is_empty() {
        let files: BTreeSet<&str> = namesakes.iter().map(|(_, file)| *file).collect();
        let shown = namesakes.len().min(12);
        let line = format!(
            "{} definition(s) have the same qualified name as a definition of {} but were declared in a different file. The converter treats them as ordinary definitions, not as those built-ins, so terms that use them may become holes. If this is unexpected, rename the module that declares them. If every built-in file is listed, the dumps were not made by the Agda these hashes were taken from (2.8.0): make them with it. {}: {}",
            namesakes.len(),
            files.into_iter().collect::<Vec<_>>().join(", "),
            if shown < namesakes.len() {
                format!("The first {shown} of {}", namesakes.len())
            } else {
                "They are".to_string()
            },
            namesakes
                .iter()
                .take(shown)
                .map(|(q, _)| &*q.text)
                .collect::<Vec<_>>()
                .join(", ")
        );
        eprintln!("agda2antt: {line}");
        summary.push_str(&line);
        summary.push('\n');
    }
    for q in names.guessed() {
        summary.push_str(&format!(
            "no source file under the libraries' directories for any module that {q} could belong to: {GUESSED} (pass the library that declares it with --library)\n"
        ));
    }
    // (before the first file is written: a link met later would leave the tree half written)
    tree::refuse_links(out)?;
    for m in modules {
        if m == o.support {
            continue;
        }
        let mut mo = emit::emit_module(&em, into, &m);
        if mo.decls == 0 && !mo.passes_on {
            continue;
        }
        name_rows.append(&mut mo.names);
        let path = names::Names::module_path(out, &m);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&path, &mo.text)?;
        // The emitter writes line comments only. antt reads the text from a '{-' to a later
        // '-}' as one comment, whatever stands between, so a '{-' that some printer lets
        // through (a name that begins with a hyphen directly after a brace) can make
        // declarations vanish without a word: the run says so and does not count as clean.
        let openers = block_comment_openers(&mo.text);
        if openers > 0 {
            let line = format!(
                "{}: {openers} line(s) of the emitted text hold '{{-', which antt reads as the start of a block comment. The converter writes none, so unless a hand-written override of this module holds one, a printer has set a name that begins with a hyphen directly after a brace: what antt reads of this module may then lack whole declarations, and it is a defect of agda2antt to report",
                mo.module
            );
            eprintln!("agda2antt: {line}");
            summary.push_str(&line);
            summary.push('\n');
            all_clean = false;
        }
        let line = format!(
            "{}: {} declarations, {} with holes, {} skipped -> {}",
            mo.module,
            mo.decls,
            mo.with_holes,
            mo.skipped,
            path.display()
        );
        eprintln!("agda2antt: {line}");
        summary.push_str(&line);
        summary.push('\n');
        for (d, hs) in &mo.hole_notes {
            for h in hs {
                summary.push_str(&format!("  hole in {d}: {h}\n"));
            }
        }
        all_clean &= mo.with_holes == 0 && mo.skipped == 0;
    }
    // which file is a module antt reads off 'mod' lines: written from the files that now stand
    // under the output directory, the hand-written ones too
    if out.is_dir() {
        tree::lay(out)?;
    }
    std::fs::create_dir_all(&o.work)?;
    std::fs::write(o.work.join("emit-summary.txt"), summary)?;
    write_name_table(&o.work, &name_rows)?;
    let stale = em.stale_overrides.get();
    if stale > 0 {
        return Err(format!("{stale} override(s) not applied because they are stale (see above); update, move or delete them").into());
    }
    Ok(all_clean)
}

/// 'sample': the values Agda computes for a list of closed terms, written as VALUES.json; with
/// --first-order the list is made first, from the types in the dumps, and written beside it as
/// TERMS.json (src/sample.rs; README.md, "The name table and the value sampler"). Agda runs on
/// copies of the libraries under the work directory.
fn sample(o: &Opts, libraries: &[agda::AgdaLib]) -> R<bool> {
    let out = o
        .out
        .as_deref()
        .expect("parse_args requires --out for sample");
    fs_create(&o.work)?;
    let (asks, list_bytes) = if o.first_order {
        let mut lib: Option<emit::Library> = None;
        for d in &o.rest {
            let l = emit::Library::parse(&std::fs::read_to_string(d)?)?;
            match &mut lib {
                None => lib = Some(l),
                Some(acc) => acc.merge(l),
            }
        }
        let lib = lib.expect("parse_args requires a dump with --first-order");
        let mut roots: Vec<PathBuf> = libraries
            .iter()
            .flat_map(|lib| lib.include.iter().cloned())
            .collect();
        if let Some(p) = prim_root(&o.agda) {
            roots.push(p);
        }
        let mut names = names::Names::new(roots);
        let entries: Vec<syntax::Entry> =
            lib.order.iter().map(|q| lib.entries[q].clone()).collect();
        names.assign(&entries);
        let table =
            (o.names_table.as_ref()).expect("parse_args requires --names with --first-order");
        let table =
            std::fs::read_to_string(table).map_err(|e| format!("{}: {e}", table.display()))?;
        let terms = sample::first_order_terms(&lib, &names, &sample::name_table(&table));
        let list = out.with_file_name("TERMS.json");
        if let Some(dir) = list.parent() {
            fs_create(dir)?;
        }
        let mut sorted = serde_json::json!(terms);
        sorted.sort_all_objects();
        std::fs::write(&list, serde_json::to_string_pretty(&sorted)? + "\n")?;
        eprintln!(
            "agda2antt: sample: {} applications of first-order functions written to {}",
            terms.len(),
            list.display()
        );
        sample::read_terms(&list)?
    } else {
        sample::read_terms(o.terms.as_deref().expect("parse_args requires --terms"))?
    };
    let (_copy_directory, copied) = sample::copied_libraries(libraries, &o.work)?;
    let agda = agda::Agda {
        agda: o.agda.clone(),
        libraries: copied,
        flags: o.agda_flags.clone(),
        work: o.work.clone(),
        own: false,
    };
    let (ok, errors, skipped) = sample::write_values(
        &agda,
        &asks,
        &list_bytes,
        std::time::Duration::from_secs(o.seconds),
        out,
    )?;
    eprintln!(
        "agda2antt: sample: {} terms: {ok} evaluated; {errors} with an error (Agda refused the term, its value is not plain data, or the module that imports the terms' modules did not load: each entry says which); {skipped} not evaluated (no answer in {} s, or Agda ended); values in {}",
        asks.len(),
        o.seconds,
        out.display()
    );
    Ok(true)
}

fn fs_create(dir: &Path) -> R<()> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()).into())
}

/// The passes and the printers recurse as deep as a term is nested, and a value written out in
/// constructors (a numeral, a list) is nested as deep as it is long: on the main thread's 8 MiB a
/// numeral of 3,000 ended the run with "has overflowed its stack". So the work is done on a thread
/// with more room, which is address space that is used only as far as it is needed.
fn main() -> ExitCode {
    let room = std::thread::Builder::new()
        .name("main".into())
        .stack_size(1 << 30);
    match room.spawn(run) {
        Ok(work) => (work.join()).unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
        // (no room for such a stack, under a limit on address space; a limit that leaves room for
        // the stack and then not for the heap ends the run)
        Err(_) => run(),
    }
}

fn run() -> ExitCode {
    let o = parse_args();
    let root = || {
        o.root
            .as_deref()
            .expect("parse_args requires --root for residue and prune")
    };
    let result: R<bool> = match o.cmd.as_str() {
        "dump" => read_libraries(&o).and_then(|ls| dump(&o, &ls, &o.rest)).map(|_| true),
        "emit" => {
            let dumps: Vec<PathBuf> = o.rest.iter().map(PathBuf::from).collect();
            written_into(&o)
                .and_then(|into| read_libraries(&o).and_then(|ls| emit(&o, &into, &ls, &dumps)))
        }
        "port" => written_into(&o).and_then(|into| {
            let libraries = read_libraries(&o)?;
            let dumps = dump(&o, &libraries, &o.rest)?;
            emit(&o, &into, &libraries, &dumps)
        }),
        "sample" => read_libraries(&o).and_then(|ls| sample(&o, &ls)),
        "residue" => {
            let summary = o.work.join("emit-summary.txt");
            // the residue is published from the work directory, not committed
            let out_dir = o.work.join("residue");
            residue::run(
                root(),
                &o.antt,
                summary.exists().then_some(summary.as_path()),
                &out_dir,
            )
        }
        "prune" => residue::prune(root(), &o.antt).and_then(|(kept, dropped, removed)| {
            eprintln!("agda2antt: prune: {kept} declarations kept, {dropped} dropped, {removed} module(s) with none left removed (every module now admitted in full)");
            // (only a work directory that was named: the default one may hold another run's table)
            if o.work_given
                && let Some(pruned) = mark_pruned(&o.work, root())?
            {
                eprintln!("agda2antt: prune: {pruned} name(s) whose declarations are no longer in the tree are now marked pruned in {}", o.work.join("emit-names.tsv").display());
            }
            Ok(true)
        }),
        _ => unreachable!("parse_args refuses every other command"),
    };
    match result {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("agda2antt: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod command_line_tests {
    #[test]
    fn what_agda_s_libraries_file_cannot_hold_is_found() {
        use super::cut_in_libraries_file as cut;
        for ok in [
            "/a/b.agda-lib",
            "/a--b/x",
            "/a/x--",
            "/a$b/x",
            "/a -b/x",
            "/a\u{b}b/x",
        ] {
            assert_eq!(cut(ok), None, "{ok:?}");
        }
        for end in [
            "/a\nb",
            "/a\rb",
            "/a\u{c}b",
            "/a\u{85}b",
            "/a\u{2028}b",
            "/a\u{2029}b",
        ] {
            assert_eq!(cut(end), Some("a line end"), "{end:?}");
        }
        // two dashes before any white space, wherever the two stand in a longer run
        for dashes in [
            "/a -- b",
            "/a--\tb",
            "/a--\u{a0}b",
            "/a--- b",
            "/a---- b",
            "/a----- b",
        ] {
            assert_eq!(
                cut(dashes),
                Some("two dashes followed by white space"),
                "{dashes:?}"
            );
        }
    }
}

#[cfg(test)]
mod fixture_tests {
    use super::*;

    /// [`super::emit`], which takes the antt library's name from the project file beside the output
    /// folder: if the test has laid none, one is laid first, for a library 'fixture'.
    fn emit(o: &Opts, libraries: &[agda::AgdaLib], dumps: &[PathBuf]) -> R<bool> {
        let tree = o.out.as_deref().unwrap().parent().unwrap();
        if !tree.join("antt-project.json").exists() {
            std::fs::create_dir_all(tree)?;
            let project = r#"{"name": "fixture"}"#;
            std::fs::write(tree.join("antt-project.json"), project)?;
        }
        super::emit(o, &written_into(o)?, libraries, dumps)
    }

    fn files_under(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
            .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
            .flatten()
            .map(|e| e.path())
            .collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                files_under(&p, ext, out);
            } else if p.extension().and_then(|e| e.to_str()) == Some(ext) {
                out.push(p);
            }
        }
    }

    /// An Agda library that a fixture development's sources import, as the test stands in for
    /// it: neither the library nor Agda is installed where the tests run.
    struct Imported {
        /// the library's name, which each generated module gives on its second line
        library: &'static str,
        /// that library's port, under antt's top level: the generated modules import the
        /// port's hand-written modules (the support module), which the library fixture holds
        /// copies of
        port_src: &'static str,
    }

    /// Makes an empty source file under 'scratch' for each module that the fixture's
    /// imported-modules.txt lists, and returns that directory as the library 'library': the
    /// emitter asks a library only where a module's source file is.
    fn stand_in(fixture: &Path, scratch: &Path, library: &str) -> agda::AgdaLib {
        let root = scratch.join(library);
        let list = fixture.join("imported-modules.txt");
        let modules =
            std::fs::read_to_string(&list).unwrap_or_else(|e| panic!("{}: {e}", list.display()));
        for module in modules.lines().filter(|l| !l.is_empty()) {
            let file = names::Names::module_path(&root, module).with_extension("agda");
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "").unwrap();
        }
        agda::AgdaLib {
            file: root.join(format!("{library}.agda-lib")),
            name: library.to_string(),
            include: vec![root],
        }
    }

    /// A fixture development fixtures/NAME (Agda sources and their dumps, made with Agda
    /// 2.8.0: its README says how) must emit exactly the library fixture
    /// fixtures/surface/libraries/agda2antt-NAME, whose modules antt's fixture gate requires to
    /// be admitted in full. Each module there is the emitted text below the gate's header line and the license
    /// lines; a file that holds 'mod' lines alone (tree.rs) has the license lines alone above it.
    /// AGDA2ANTT_BLESS_FIXTURES=1 rewrites the library from what is emitted: read the new text
    /// against the Agda sources before committing it. Returns the run's emit-summary.txt.
    ///
    /// With 'imported', the dumps' closures reach into that library and into Agda's built-in
    /// one. The emitter finds a name's module by looking for the module's source file, so
    /// fixtures/NAME/imported-modules.txt lists those modules and the test makes an empty
    /// source file for each. The fixture library then also holds the slices of those modules
    /// that the closures reach, which are emitted and compared like the rest, and a copy of
    /// each hand-written module of the port that a generated module imports, which must equal
    /// the port's.
    fn emits_its_library(name: &str, imported: Option<&Imported>) -> String {
        emits_a_library(name, &format!("agda2antt-{name}"), None, imported)
    }

    /// emits_its_library against the library fixture 'library'. With 'labeled', only the dumps
    /// of fixtures/NAME for the modules it lists are emitted, and with --qualified-labels. With
    /// None, every dump is emitted, without the flag.
    fn emits_a_library(
        name: &str,
        library: &str,
        labeled: Option<&[&str]>,
        imported: Option<&Imported>,
    ) -> String {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let fixture = here.join("fixtures").join(name);
        let expected = here
            .join("../../fixtures/surface/libraries")
            .join(library)
            .join("src");
        let scratch = std::env::temp_dir().join(format!("{library}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        let mut dumps = Vec::new();
        files_under(&fixture.join("dumps"), "dump", &mut dumps);
        if let Some(modules) = labeled {
            dumps.retain(|p| {
                p.file_stem()
                    .and_then(|s| s.to_str())
                    .is_some_and(|m| modules.contains(&m))
            });
        }
        assert!(!dumps.is_empty(), "no dumps under {}", fixture.display());
        let src = scratch.join("src");
        let o = Opts {
            cmd: "emit".into(),
            libraries: vec![fixture.join("agda").join(format!("{name}.agda-lib"))],
            agda_flags: String::new(),
            work: scratch.join("work"),
            work_given: true,
            terms: None,
            first_order: false,
            names_table: None,
            seconds: 60,
            out: Some(src.clone()),
            // no Agda is run: asking this one where Agda keeps its primitive modules finds
            // nothing (a fixture whose dumps reach them lists them in its imported-modules.txt)
            agda: PathBuf::from("/nonexistent/agda"),
            header_note: "Do not edit by hand: regenerate.".into(),
            support: "Cubical.Core.Everything".into(),
            root: None,
            antt: PathBuf::new(),
            explicit: false,
            qualified_labels: labeled.is_some(),
            only: Vec::new(),
            own: false,
            closure: false,
            seeds: Vec::new(),
            whole_files: false,
            again: false,
            rest: Vec::new(),
        };
        let mut libraries = read_libraries(&o).unwrap();
        if let Some(imported) = imported {
            libraries.push(stand_in(&fixture, &scratch, imported.library));
        }
        // (so that the 'use' paths begin with the library fixture's name)
        std::fs::create_dir_all(&scratch).unwrap();
        let project = format!(r#"{{"name": "{library}"}}"#);
        std::fs::write(scratch.join("antt-project.json"), project).unwrap();
        let into = antt_library::AnttLibrary::at(&src).unwrap();
        let clean = emit(&o, &libraries, &dumps).unwrap();
        let summary = std::fs::read_to_string(o.work.join("emit-summary.txt")).unwrap();
        assert!(clean, "the fixture emits with holes:\n{summary}");
        assert!(
            !summary.contains(GUESSED),
            "a module is missing from the fixture's sources or its imported-modules.txt:\n{summary}"
        );
        let mut emitted = Vec::new();
        files_under(&src, "antt", &mut emitted);
        let header_of = |text: &str| match tree::only_mod_lines(text) {
            true => format!("{LICENSE}\n"),
            false => format!("{EXPECT}{LICENSE}"),
        };
        let rel = |ps: &[PathBuf], root: &Path| -> Vec<PathBuf> {
            ps.iter()
                .map(|p| p.strip_prefix(root).unwrap().to_path_buf())
                .collect()
        };
        // the port's hand-written modules that a generated module imports
        let port_src = imported.map(|i| here.join("../..").join(i.port_src));
        let mut hand_written: BTreeSet<PathBuf> = BTreeSet::new();
        if let Some(port_src) = &port_src {
            for p in &emitted {
                for line in std::fs::read_to_string(p).unwrap().lines() {
                    let import = antt_library::Import::read(line);
                    let Some(module) = import.and_then(|it| into.module_at(it.path())) else {
                        continue;
                    };
                    let at = names::Names::module_path(Path::new(""), module);
                    if !src.join(&at).exists() && port_src.join(&at).exists() {
                        hand_written.insert(at);
                    }
                }
            }
        }
        // the hand-written ones are laid beside the emitted ones, and the tree of 'mod' lines is
        // written for all of them, as a run into the port's own folder finds them
        for at in &hand_written {
            std::fs::create_dir_all(src.join(at).parent().unwrap()).unwrap();
            std::fs::copy(port_src.as_ref().unwrap().join(at), src.join(at)).unwrap();
        }
        tree::lay(&src).unwrap();
        for at in &hand_written {
            assert_eq!(
                std::fs::read_to_string(src.join(at)).unwrap(),
                std::fs::read_to_string(port_src.as_ref().unwrap().join(at)).unwrap(),
                "{}: the copy has other 'mod' lines than the port's own file",
                at.display()
            );
        }
        emitted.clear();
        files_under(&src, "antt", &mut emitted);
        if std::env::var_os("AGDA2ANTT_BLESS_FIXTURES").is_some() {
            let mut old = Vec::new();
            files_under(&expected, "antt", &mut old);
            old.retain(|it| !src.join(it.strip_prefix(&expected).unwrap()).exists());
            old.iter().for_each(|it| std::fs::remove_file(it).unwrap());
            for (from, at) in emitted.iter().zip(rel(&emitted, &src)) {
                let to = expected.join(at);
                std::fs::create_dir_all(to.parent().unwrap()).unwrap();
                let text = std::fs::read_to_string(from).unwrap();
                let text = tree::below_the_license(&text);
                // (a ported file keeps its authors' lines)
                let was = std::fs::read_to_string(&to).unwrap_or_default();
                let head = match split_head(&was).0 {
                    head if head.contains(MODIFIED) => head.to_string(),
                    _ => header_of(text),
                };
                std::fs::write(to, head + text).unwrap();
            }
        }
        let mut committed = Vec::new();
        files_under(&expected, "antt", &mut committed);
        let wanted: BTreeSet<PathBuf> = rel(&emitted, &src).into_iter().collect();
        assert_eq!(
            wanted,
            rel(&committed, &expected).into_iter().collect(),
            "the modules emitted (with the hand-written ones they import) and the modules committed"
        );
        for at in &wanted {
            let e = std::fs::read_to_string(src.join(at)).unwrap();
            let e = tree::below_the_license(&e);
            let c = std::fs::read_to_string(expected.join(at)).unwrap();
            let (head, c) = split_head(&c);
            let (expects, a_fixture) = (head.starts_with(EXPECT), !tree::only_mod_lines(e));
            assert_eq!((e, a_fixture), (c, expects), "{}", at.display());
        }
        let _ = std::fs::remove_dir_all(&scratch);
        summary
    }

    const EXPECT: &str = "-- expect: accept\n";
    const LICENSE: &str =
        "-- Copyright 2026 Anthropic PBC\n-- SPDX-License-Identifier: Apache-2.0\n";
    const MODIFIED: &str = "-- Modified by ";

    /// A committed module's head (the gate's header line, if it has one, and the license lines), and the rest.
    fn split_head(text: &str) -> (&str, &str) {
        let rest = match text.strip_prefix(EXPECT) {
            None => tree::below_the_license(text),
            Some(rest) => (rest.strip_prefix(LICENSE))
                .or_else(|| Some(rest.split_once(MODIFIED)?.1.split_once('\n')?.1))
                .unwrap_or(rest),
        };
        text.split_at(text.len() - rest.len())
    }

    /// fixtures/own-ctor-field: an own constructor of a named submodule against a later record's
    /// field of the same spelling: its whole path, never 'c : … x x' (field ≡ field).
    #[test]
    fn an_own_name_that_a_nearer_one_hides_is_a_whole_path_or_a_hole() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let fixture = here.join("fixtures").join("own-ctor-field");
        let scratch =
            std::env::temp_dir().join(format!("agda2antt-own-ctor-field-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        let mut dumps = Vec::new();
        files_under(&fixture.join("dumps"), "dump", &mut dumps);
        assert!(!dumps.is_empty(), "no dumps under {}", fixture.display());
        let src = scratch.join("src");
        let o = Opts {
            cmd: "emit".into(),
            libraries: vec![fixture.join("agda").join("own-ctor-field.agda-lib")],
            agda_flags: String::new(),
            work: scratch.join("work"),
            work_given: true,
            terms: None,
            first_order: false,
            names_table: None,
            seconds: 60,
            out: Some(src.clone()),
            agda: PathBuf::from("/nonexistent/agda"),
            header_note: "Do not edit by hand: regenerate.".into(),
            support: "Cubical.Core.Everything".into(),
            root: None,
            antt: PathBuf::new(),
            explicit: false,
            qualified_labels: false,
            only: Vec::new(),
            own: false,
            closure: false,
            seeds: Vec::new(),
            whole_files: false,
            again: false,
            rest: Vec::new(),
        };
        let clean = emit(&o, &read_libraries(&o).unwrap(), &dumps).unwrap();
        let text = std::fs::read_to_string(src.join("OwnCtorField.antt")).unwrap();
        assert!(!clean, "it must not emit as if nothing were wrong:\n{text}");
        assert!(
            text.contains("c : Base⋅.◌≡◌ {A = Sub-T} package.fixture.OwnCtorField.x x"),
            "the constructor in the record:\n{text}"
        );
        // (the same under a hidden argument of that name, which is a label and is not primed)
        assert!(
            text.contains(
                "f : {x : Sub-T} → (x' : Base⋅.◌≡◌ {A = Sub-T} x package.fixture.OwnCtorField.x) → ℕ"
            ),
            "the constructor under the hidden argument:\n{text}"
        );
        assert!(
            text.contains(
                "-- HOLE: OwnCtorField.W prints as 'W' here, and so does a hidden argument"
            ) && text.matches("-- HOLE: OwnCtorField.").count() == 1,
            "a type in its own declaration is a hole that says why:\n{text}"
        );
        let _ = std::fs::remove_dir_all(&scratch);
    }

    /// The options of an 'emit' over the library file 'library', into 'scratch'/src.
    fn emitting(library: PathBuf, scratch: &Path) -> Opts {
        Opts {
            cmd: "emit".into(),
            libraries: vec![library],
            agda_flags: String::new(),
            work: scratch.join("work"),
            work_given: true,
            terms: None,
            first_order: false,
            names_table: None,
            seconds: 60,
            out: Some(scratch.join("src")),
            agda: PathBuf::from("/nonexistent/agda"),
            header_note: "Do not edit by hand: regenerate.".into(),
            support: "Cubical.Core.Everything".into(),
            root: None,
            antt: PathBuf::new(),
            explicit: false,
            qualified_labels: false,
            only: Vec::new(),
            own: false,
            closure: false,
            seeds: Vec::new(),
            whole_files: false,
            again: false,
            rest: Vec::new(),
        }
    }

    /// fixtures/left-out and left-out-cubical: what antt's text cannot say is a hole, and the
    /// declarations beside it are whole. The texts are in each fixture's expected/
    /// (AGDA2ANTT_BLESS_FIXTURES=1 writes them: read them against the Agda sources).
    #[test]
    fn what_antt_s_text_cannot_say_is_a_hole_and_never_left_out() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
        let scratch =
            std::env::temp_dir().join(format!("agda2antt-left-out-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        for name in ["left-out-cubical", "left-out"] {
            let fixture = fixtures.join(name);
            let mut dumps = Vec::new();
            files_under(&fixture.join("dumps"), "dump", &mut dumps);
            let o = emitting(
                fixture.join(format!("agda/{name}.agda-lib")),
                &scratch.join(name),
            );
            let mut libraries = read_libraries(&o).unwrap();
            if name == "left-out-cubical" {
                libraries.push(stand_in(&fixture, &scratch, "agda-builtin"));
            }
            let clean = emit(&o, &libraries, &dumps).unwrap();
            assert!(!clean, "it must not emit as if nothing were wrong");
            for dump in &dumps {
                let module = dump.file_stem().unwrap().to_str().unwrap();
                let emitted = scratch.join(format!("{name}/src/{module}.antt"));
                let text = std::fs::read_to_string(emitted).unwrap();
                let text = format!("{LICENSE}\n{text}");
                let expected = fixture.join(format!("expected/{module}.antt"));
                if std::env::var_os("AGDA2ANTT_BLESS_FIXTURES").is_some() {
                    std::fs::write(&expected, &text).unwrap();
                }
                assert_eq!(
                    text,
                    std::fs::read_to_string(&expected).unwrap(),
                    "{module}"
                );
            }
        }
        let fixture = fixtures.join("left-out");
        let o = emitting(fixture.join("agda/left-out.agda-lib"), &scratch);
        // A constructor that the dumps do not hold, which no dump of Agda's lacks: with its line
        // left out the type would be another type.
        let whole = std::fs::read_to_string(fixture.join("dumps/LeftOut.dump")).unwrap();
        let cut: Vec<&str> = (whole.lines())
            .filter(|l| !l.starts_with("(entry [\"LeftOut.SameLevels.m1\""))
            .collect();
        assert_eq!(cut.len() + 1, whole.lines().count());
        let cut_dump = scratch.join("LeftOut.dump");
        std::fs::write(&cut_dump, cut.join("\n")).unwrap();
        emit(&o, &read_libraries(&o).unwrap(), &[cut_dump]).unwrap();
        let text = std::fs::read_to_string(scratch.join("src/LeftOut.antt")).unwrap();
        assert!(
            text.contains(
                "-- HOLE: constructor LeftOut.SameLevels.m1 has no entry in the dump: make"
            ) && text.contains("\n  m1 : ?\n"),
            "{text}"
        );
        // Likewise a constructor whose type does not begin with the data type's parameters, and a
        // record's constructor that the dumps do not hold: it alone would show an erased record.
        let broken: Vec<String> = (whole.lines())
            .filter(|l| !l.starts_with("(entry [\"LeftOut.sq\""))
            .map(|l| match (l.find(" (type "), l.find(" (data-cons ")) {
                (Some(ty), Some(defn)) if l.starts_with("(entry [\"LeftOut.SameLevels.m1\"") => {
                    format!("{} (type (sort (slit 0))){}", &l[..ty], &l[defn..])
                }
                _ => l.to_string(),
            })
            .collect();
        assert_eq!(broken.len() + 1, whole.lines().count());
        let broken_dump = scratch.join("LeftOut.dump");
        std::fs::write(&broken_dump, broken.join("\n")).unwrap();
        emit(&o, &read_libraries(&o).unwrap(), &[broken_dump]).unwrap();
        let text = std::fs::read_to_string(scratch.join("src/LeftOut.antt")).unwrap();
        assert!(
            text.contains(
                "-- HOLE: constructor LeftOut.SameLevels.m1 does not quantify the parameters"
            ) && text.contains("\n  m1 : ?\n"),
            "{text}"
        );
        assert!(
            text.contains("-- HOLE: constructor LeftOut.sq has no entry in the dump: make")
                && text.contains("\npub record Sq (_ : ?) : Type 0 where\n"),
            "{text}"
        );
        let _ = std::fs::remove_dir_all(&scratch);
    }

    /// 'dump' refuses a flag whose marks no dump shows before it runs Agda (there is none here).
    #[test]
    fn a_flag_whose_marks_reflection_does_not_show_is_refused() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/left-out");
        let scratch = std::env::temp_dir().join(format!("agda2antt-flags-{}", std::process::id()));
        let mut o = emitting(fixture.join("agda/left-out.agda-lib"), &scratch);
        o.agda_flags = "--without-K --cohesion".into();
        let said = dump(&o, &read_libraries(&o).unwrap(), &["LeftOut".to_string()]).unwrap_err();
        assert!(
            said.to_string()
                .starts_with("--agda-flags has --cohesion: nothing is dumped."),
            "{said}"
        );
        o.agda_flags = "--erased-cubical --erasure".into();
        let said = dump(&o, &read_libraries(&o).unwrap(), &["LeftOut".to_string()]).unwrap_err();
        assert!(
            said.to_string()
                .starts_with("--agda-flags has --erased-cubical: nothing is dumped."),
            "{said}"
        );
        assert!(!scratch.exists());
    }

    /// fixtures/with-named-type: a plain 'with' is matched in the clause, however Agda has written
    /// the with-function's arguments' types ('pick', also with one type unfolded in the dump by
    /// hand; the outer 'with' of 'nestq'). Another with-function's calls of its parent are passed
    /// to it: where its match determines a variable of the parent's clause ('reach'), and through a
    /// nested 'with' ('nestp'; the inner one of 'nestq'). 'deep' matches on the RECURSIVE FIELD and
    /// calls its parent on the parts: it stays a hole.
    #[test]
    fn a_with_function_s_calls_are_passed_to_it_or_its_hole_says_why() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let fixture = here.join("fixtures").join("with-named-type");
        let dump = fixture.join("dumps").join("WithNamedType.dump");
        let as_dumped = std::fs::read_to_string(&dump).unwrap();
        // in the with-function's TYPE (the first place in its entry) the name applied, 'Same k',
        // becomes what it stands for, 'k ≡ k'
        let name = r#"(def ["WithNamedType._.Same" 22 6585185611309806101] (arg vrw (var 0)))"#;
        let unfolded = r#"(def ["Base._≡_" 18 11325685553391049916] (arg hrw (def ["Base.ℕ" 2 11325685553391049916])) (arg vrw (var 0)) (arg vrw (var 0)))"#;
        let edited: String = as_dumped
            .lines()
            .map(|l| {
                if l.starts_with(r#"(entry ["WithNamedType._.with-44""#) {
                    l.replacen(name, unfolded, 1)
                } else {
                    l.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert_ne!(edited, as_dumped.lines().collect::<Vec<_>>().join("\n"));
        for (case, text_of_dump) in [("as-dumped", as_dumped.clone()), ("edited", edited)] {
            let scratch = std::env::temp_dir().join(format!(
                "agda2antt-with-named-type-{case}-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&scratch);
            std::fs::create_dir_all(scratch.join("dumps")).unwrap();
            let dump = scratch.join("dumps").join("WithNamedType.dump");
            std::fs::write(&dump, text_of_dump).unwrap();
            let src = scratch.join("src");
            let o = Opts {
                cmd: "emit".into(),
                libraries: vec![fixture.join("agda").join("with-named-type.agda-lib")],
                agda_flags: String::new(),
                work: scratch.join("work"),
                work_given: true,
                terms: None,
                first_order: false,
                names_table: None,
                seconds: 60,
                out: Some(src.clone()),
                agda: PathBuf::from("/nonexistent/agda"),
                header_note: "Do not edit by hand: regenerate.".into(),
                support: "Cubical.Core.Everything".into(),
                root: None,
                antt: PathBuf::new(),
                explicit: false,
                qualified_labels: false,
                only: Vec::new(),
                own: false,
                closure: false,
                seeds: Vec::new(),
                whole_files: false,
                again: false,
                rest: Vec::new(),
            };
            let clean = emit(&o, &read_libraries(&o).unwrap(), &[dump]).unwrap();
            let text = std::fs::read_to_string(src.join("WithNamedType.antt")).unwrap();
            assert!(!clean, "{case}: 'deep' must stay a hole:\n{text}");
            assert!(!text.contains("\n  where\n"), "{case}:\n{text}");
            // whole; a with-function that is left is a declaration of its own before its parent
            for (parent, clause) in [
                (
                    "pick",
                    "pick k s (node l r) a = (let e = even? a in (elim e [ true ↦ pick k s l (suc a) | false ↦ pick k s r (suc (suc a)) ]))",
                ),
                (
                    "reach",
                    "reach (node l r) i n = with-108 l r i (λ x. reach l i x) (λ x. reach r i x) n differ",
                ),
                (
                    "nestp",
                    "nestp (node l r) i n = with-180 l r i (λ x x'. nestp l x x') (λ x. nestp r x i) (λ x. nestp l x i) n differ",
                ),
                (
                    "nestq",
                    "nestq (node l r) b a = (let e = even? a in (elim e [ false ↦ nestq l b (suc a) | true ↦ with-250 l r a (λ x. nestq l x a) (λ x. nestq r x a) b (even? (suc a)) ]))",
                ),
            ] {
                assert!(
                    !text.contains(&format!("\n{parent} = ?\n")) && text.contains(clause),
                    "{case}, {parent}:\n{text}"
                );
            }
            assert!(
                text.contains("\nwith-108 l r i rec1 rec2 n differ = rec1 n\n")
                    && text.contains("\nwith-108 l r i rec1 rec2 _ (same refl) = rec2 i\n"),
                "{case}:\n{text}"
            );
            // 'deep' and its with-function: holes that say what is wrong with the call
            assert!(text.contains("\ndeep = ?\n"), "{case}:\n{text}");
            assert!(
                text.contains("a call in WithNamedType.with-140 has the variable 'x', which WithNamedType.with-140 binds itself, as argument 1 of WithNamedType.deep, which matches on that argument"),
                "{case}:\n{text}"
            );
            let _ = std::fs::remove_dir_all(&scratch);
        }
    }

    /// fixtures/cannot-tell: five functions whose where-helper only names a call of them. They were
    /// holes while the converter had to tell which arguments antt's induction hypothesis fixes (the
    /// fixture's README says why it could not). Now the call is written where the name stood.
    #[test]
    fn a_helper_that_only_names_a_call_is_written_out() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let fixture = here.join("fixtures").join("cannot-tell");
        let scratch =
            std::env::temp_dir().join(format!("agda2antt-cannot-tell-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        let mut dumps = Vec::new();
        files_under(&fixture.join("dumps"), "dump", &mut dumps);
        assert!(!dumps.is_empty(), "no dumps under {}", fixture.display());
        let src = scratch.join("src");
        let o = Opts {
            cmd: "emit".into(),
            libraries: vec![fixture.join("agda").join("cannot-tell.agda-lib")],
            agda_flags: String::new(),
            work: scratch.join("work"),
            work_given: true,
            terms: None,
            first_order: false,
            names_table: None,
            seconds: 60,
            out: Some(src.clone()),
            agda: PathBuf::from("/nonexistent/agda"),
            header_note: "Do not edit by hand: regenerate.".into(),
            support: "Cubical.Core.Everything".into(),
            root: None,
            antt: PathBuf::new(),
            explicit: false,
            qualified_labels: false,
            only: Vec::new(),
            own: false,
            closure: false,
            seeds: Vec::new(),
            whole_files: false,
            again: false,
            rest: Vec::new(),
        };
        let clean = emit(&o, &read_libraries(&o).unwrap(), &dumps).unwrap();
        let text = std::fs::read_to_string(src.join("CannotTell.antt")).unwrap();
        assert!(clean, "{text}");
        for parent in ["ee", "te", "ae", "pe", "ke"] {
            assert!(
                text.contains(&format!("\nabbrev pub {parent} : ")),
                "{parent}: {text}"
            );
        }
        assert!(
            !text.contains(" = ?\n") && !text.contains("\n  where\n") && !text.contains("\ngo"),
            "{text}"
        );
        let _ = std::fs::remove_dir_all(&scratch);
    }

    /// fixtures/glue-impostor: a Glue whose i = i1 face is ANOTHER module's definition called
    /// idEquiv is not antt's V and must be a hole, however that name is printed; the library's
    /// own idEquiv on both faces is V.
    #[test]
    fn a_glue_face_that_is_merely_called_idequiv_is_a_hole() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let fixture = here.join("fixtures").join("glue-impostor");
        let scratch =
            std::env::temp_dir().join(format!("agda2antt-glue-impostor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        let mut dumps = Vec::new();
        files_under(&fixture.join("dumps"), "dump", &mut dumps);
        assert!(!dumps.is_empty(), "no dumps under {}", fixture.display());
        let src = scratch.join("src");
        let o = Opts {
            cmd: "emit".into(),
            libraries: vec![fixture.join("agda").join("glue-impostor.agda-lib")],
            agda_flags: String::new(),
            work: scratch.join("work"),
            work_given: true,
            terms: None,
            first_order: false,
            names_table: None,
            seconds: 60,
            out: Some(src.clone()),
            agda: PathBuf::from("/nonexistent/agda"),
            header_note: "Do not edit by hand: regenerate.".into(),
            support: "Cubical.Core.Everything".into(),
            root: None,
            antt: PathBuf::new(),
            explicit: false,
            qualified_labels: false,
            only: Vec::new(),
            own: false,
            closure: false,
            seeds: Vec::new(),
            whole_files: false,
            again: false,
            rest: Vec::new(),
        };
        let mut libraries = read_libraries(&o).unwrap();
        libraries.push(stand_in(&fixture, &scratch, "cubical-0.9"));
        let clean = emit(&o, &libraries, &dumps).unwrap();
        let summary = std::fs::read_to_string(o.work.join("emit-summary.txt")).unwrap();
        assert!(!summary.contains(GUESSED), "{summary}");
        assert!(!clean, "the impostors must be holes:\n{summary}");
        const NOT_V: &str = "-- HOLE: Glue whose r = 1 side is not (A , idEquiv A)";
        let declaration = |text: &str, name: &str| -> String {
            let from = text
                .find(&format!("{}{name}\n", emit::MARKER))
                .unwrap_or_else(|| panic!("no declaration {name} in:\n{text}"));
            let rest = &text[from..];
            let to = rest[1..].find(emit::MARKER).map_or(rest.len(), |k| k + 1);
            rest[..to].to_string()
        };
        let used = std::fs::read_to_string(src.join("Impostor").join("Use.antt")).unwrap();
        let honest = declaration(&used, "honest");
        assert!(
            honest.contains("honest i = V i Nat Nat (") && !honest.contains("HOLE"),
            "the library's idEquiv on both faces is V:\n{honest}"
        );
        let impostor = declaration(&used, "impostor");
        assert!(
            impostor.contains(NOT_V) && impostor.contains("impostor i = ?"),
            "another module's idEquiv on the i = i1 face is a hole:\n{impostor}"
        );
        // (a function applied to a pair that holds the library's idEquiv is not that idEquiv)
        let applied = declaration(&used, "applied");
        assert!(
            applied.contains(NOT_V) && applied.contains("applied q i = ?"),
            "the second projection applied to one argument more is a hole:\n{applied}"
        );
        // (unglue over the impostor's Glue asks the same question of its equivalence system)
        let ungl = declaration(&used, "ungl");
        assert!(
            ungl.contains("-- HOLE: unglue whose r = 1 equivalence is not the identity"),
            "unglue over it is a hole:\n{ungl}"
        );
        // (a definition whose qualified name is the library's, letter for letter, in a file of
        // the development's own: the name's text is not enough)
        assert!(
            summary.lines().any(|l| l.starts_with("1 definition(s) have the same qualified name as a definition of Cubical.Foundations.Equiv.Base but were declared in a different file.")
                && l.ends_with("They are: Cubical.Foundations.Equiv.Base.idEquiv")),
            "the summary names the namesake:\n{summary}"
        );
        let spoofed = std::fs::read_to_string(src.join("Impostor").join("Spoof.antt")).unwrap();
        let spoof = declaration(&spoofed, "spoof");
        assert!(
            spoof.contains(NOT_V) && spoof.contains("spoof i = ?"),
            "a namesake of another file is a hole:\n{spoof}"
        );
        // (and a namesake of Glue itself: the same dumps with the hash of Cubical/Core/Glue.agda's
        // names changed to another file's, as a file Cubical.agda with a nested Core.Glue would
        // give them: 'honest' is then no Glue of the library's and must not come out as V)
        let doctored = scratch.join("doctored");
        std::fs::create_dir_all(&doctored).unwrap();
        let mut doctored_dumps = Vec::new();
        for d in &dumps {
            let text = std::fs::read_to_string(d).unwrap();
            assert!(
                text.contains("\"Cubical.Core.Glue.Glue\" ")
                    || !text.contains("18028724283362331725]")
            );
            let to = doctored.join(d.file_name().unwrap());
            std::fs::write(
                &to,
                text.replace("18028724283362331725]", "905512288029696967]"),
            )
            .unwrap();
            doctored_dumps.push(to);
        }
        let o2 = Opts {
            work: scratch.join("work2"),
            out: Some(scratch.join("second/src")),
            cmd: o.cmd.clone(),
            libraries: o.libraries.clone(),
            agda_flags: String::new(),
            work_given: true,
            terms: None,
            first_order: false,
            names_table: None,
            seconds: 60,
            agda: o.agda.clone(),
            header_note: o.header_note.clone(),
            support: o.support.clone(),
            root: None,
            antt: PathBuf::new(),
            explicit: false,
            qualified_labels: false,
            only: Vec::new(),
            own: false,
            closure: false,
            seeds: Vec::new(),
            whole_files: false,
            again: false,
            rest: Vec::new(),
        };
        let _ = emit(&o2, &libraries, &doctored_dumps).unwrap();
        let summary2 = std::fs::read_to_string(o2.work.join("emit-summary.txt")).unwrap();
        assert!(
            summary2
                .lines()
                .any(|l| l.contains("declared in a different file")
                    && l.contains("a definition of Cubical.Core.Glue")
                    && l.contains("Cubical.Core.Glue.Glue")),
            "{summary2}"
        );
        let used2 = std::fs::read_to_string(scratch.join("second/src/Impostor/Use.antt")).unwrap();
        assert!(
            !declaration(&used2, "honest").contains("honest i = V i"),
            "a namesake of Glue is not the library's Glue:\n{used2}"
        );
        // (the same where that module's idEquiv is the only one imported, and so printed bare)
        let only = std::fs::read_to_string(src.join("Impostor").join("Only.antt")).unwrap();
        let alone = declaration(&only, "alone");
        assert!(
            alone.contains(NOT_V) && alone.contains("alone i = ?"),
            "printed bare it is a hole too:\n{alone}"
        );
        let _ = std::fs::remove_dir_all(&scratch);
    }

    /// emit-names.tsv over the slips fixture (it has where-helpers, re-ordered and uncurried
    /// with-functions, records, constructors, fields, folded λs and Agda names that repeat):
    /// the table goes with the emitted tree, is the same on every run, and 'prune' marks in it
    /// exactly the names of a block that is gone.
    #[test]
    fn the_name_table_goes_with_the_emitted_tree_and_prune_marks_what_went() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let fixture = here.join("fixtures").join("slips");
        let scratch = std::env::temp_dir().join(format!("agda2antt-table-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        let mut dumps = Vec::new();
        files_under(&fixture.join("dumps"), "dump", &mut dumps);
        let run = |tag: &str| -> (PathBuf, PathBuf) {
            let o = Opts {
                cmd: "emit".into(),
                libraries: vec![fixture.join("agda").join("slips.agda-lib")],
                agda_flags: String::new(),
                work: scratch.join(format!("work-{tag}")),
                work_given: true,
                terms: None,
                first_order: false,
                names_table: None,
                seconds: 60,
                out: Some(scratch.join(format!("tree-{tag}")).join("src")),
                agda: PathBuf::from("/nonexistent/agda"),
                header_note: "Do not edit by hand: regenerate.".into(),
                support: "Cubical.Core.Everything".into(),
                root: None,
                antt: PathBuf::new(),
                explicit: false,
                qualified_labels: false,
                only: Vec::new(),
                own: false,
                closure: false,
                seeds: Vec::new(),
                whole_files: false,
                again: false,
                rest: Vec::new(),
            };
            let libraries = read_libraries(&o).unwrap();
            emit(&o, &libraries, &dumps).unwrap();
            (o.work.clone(), scratch.join(format!("tree-{tag}")))
        };
        let (work, tree) = run("a");
        let (work_b, _) = run("b");
        let read = |dir: &Path, file: &str| std::fs::read_to_string(dir.join(file)).unwrap();
        let (names, units) = (read(&work, "emit-names.tsv"), read(&work, "emit-units.tsv"));
        // the same on every run, byte for byte
        assert_eq!(names, read(&work_b, "emit-names.tsv"));
        assert_eq!(units, read(&work_b, "emit-units.tsv"));
        // seven columns; the units file goes with it line for line; every row that has a
        // declaration has that block's marker line in its module's file
        let rows: Vec<Vec<&str>> = names.lines().map(|l| l.split('\t').collect()).collect();
        let unit_rows: Vec<Vec<&str>> = units.lines().map(|l| l.split('\t').collect()).collect();
        assert_eq!(rows.len(), unit_rows.len());
        let module_text = |module: &str| {
            std::fs::read_to_string(names::Names::module_path(&tree.join("src"), module))
                .unwrap_or_default()
        };
        for (r, u) in rows.iter().zip(&unit_rows) {
            assert_eq!(r.len(), 7, "{r:?}");
            assert_eq!(r[0], u[0]);
            let has_block = module_text(u[1])
                .lines()
                .any(|l| l.strip_prefix(emit::MARKER) == Some(u[2]));
            assert_eq!(
                has_block,
                !matches!(r[4], "skipped" | "inline"),
                "{r:?} in block {}",
                u[2]
            );
        }
        // a field: its kind and how antt projects it; a record's constructor: no identifier
        let field = rows.iter().find(|r| r[3] == "field").expect("a field");
        assert!(field[6].starts_with('.'), "{field:?}");
        assert!(
            rows.iter().any(|r| r[3] == "record-constructor")
                && rows
                    .iter()
                    .all(|r| (r[3] == "record-constructor") == (r[2] == "-")),
            "a record's constructor, and nothing else, has no identifier"
        );
        // a with-function that the with pass re-ordered: the tag stands on its own row, which is a
        // declaration's
        let reordered: Vec<&Vec<&str>> = rows
            .iter()
            .filter(|r| r[0].contains(".with-") && r[5].split(',').any(|t| t == "with-reordered"))
            .collect();
        assert!(
            !reordered.is_empty(),
            "the fixture has re-ordered with-functions"
        );
        for w in &reordered {
            assert_eq!(
                unit_rows[rows.iter().position(|r| r == *w).unwrap()][2],
                w[2]
            );
        }
        // one whose calls of its parent are passed to it
        assert!(
            rows.iter()
                .any(|r| r[0].contains(".with-") && r[5].split(',').any(|t| t == "calls-passed-in")),
            "the fixture has with-functions that called their parents"
        );
        // an uncurried with-function that is a declaration of its own carries the tag itself
        assert!(
            rows.iter()
                .zip(&unit_rows)
                .any(|(r, u)| r[0].contains(".with-")
                    && r[2] == u[2]
                    && r[5].split(',').any(|t| t == "uncurried")),
            "the fixture has uncurried with-functions"
        );
        // prune: take one block out of one module by hand; its names turn, and nothing else
        // (a block that holds more than one name: a data type with its constructors)
        let victim = rows
            .iter()
            .zip(&unit_rows)
            .find(|(r, _)| r[3] == "data" && r[4] == "whole")
            .map(|(_, u)| (u[1].to_string(), u[2].to_string()))
            .unwrap();
        let file = names::Names::module_path(&tree.join("src"), &victim.0);
        let text = std::fs::read_to_string(&file).unwrap();
        let marker = format!("{}{}", emit::MARKER, victim.1);
        assert!(text.lines().any(|l| l == marker));
        let without: String = text
            .lines()
            .filter(|l| *l != marker)
            .map(|l| format!("{l}\n"))
            .collect();
        std::fs::write(&file, without).unwrap();
        let expected: usize = rows
            .iter()
            .zip(&unit_rows)
            .filter(|(r, u)| {
                u[1] == victim.0 && u[2] == victim.1 && !matches!(r[4], "skipped" | "inline")
            })
            .count();
        assert!(expected > 1, "the block taken out holds several names");
        assert_eq!(mark_pruned(&work, &tree).unwrap(), Some(expected));
        let after = read(&work, "emit-names.tsv");
        for ((before, now), u) in names.lines().zip(after.lines()).zip(&unit_rows) {
            let turned = u[1] == victim.0
                && u[2] == victim.1
                && !before.contains("\tskipped\t")
                && !before.contains("\tinline\t");
            if turned {
                assert_eq!(now.split('\t').nth(4), Some("pruned"), "{now}");
            } else {
                assert_eq!(before, now);
            }
        }
        // a second run marks nothing more
        assert_eq!(mark_pruned(&work, &tree).unwrap(), Some(0));
        // the two files out of step: an error, and the table as it was
        std::fs::write(
            work.join("emit-units.tsv"),
            units
                .lines()
                .skip(1)
                .map(|l| format!("{l}\n"))
                .collect::<String>(),
        )
        .unwrap();
        assert!(mark_pruned(&work, &tree).is_err());
        assert_eq!(read(&work, "emit-names.tsv"), after);
        // only one of the two files there: an error too; neither: nothing to do
        std::fs::remove_file(work.join("emit-units.tsv")).unwrap();
        assert!(mark_pruned(&work, &tree).is_err());
        std::fs::remove_file(work.join("emit-names.tsv")).unwrap();
        assert_eq!(mark_pruned(&work, &tree).unwrap(), None);
        let _ = std::fs::remove_dir_all(&scratch);
    }

    #[test]
    fn a_name_asked_of_a_file_is_dumped_from_the_exported_name_it_lies_under() {
        // (as Agda lists a module's names: a constructor both bare and under its type, a field
        // under its record; 'E.k' stands for a member that is listed under nothing)
        let exported: Vec<String> = ["f", "D", "c", "D.c", "R", "R.fld", "E", "Sub.g", "_+_"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let s = |text: &str| seed_for("A.B", text, &exported);
        assert_eq!(s("A.B.f"), Some("f".into()));
        assert_eq!(s("A.B._+_"), Some("_+_".into()));
        // a constructor and a field are listed under their type: themselves; a member that is
        // not listed: what it lies under
        assert_eq!(s("A.B.D.c"), Some("D.c".into()));
        assert_eq!(s("A.B.R.fld"), Some("R.fld".into()));
        assert_eq!(s("A.B.E.k"), Some("E".into()));
        // a member of a named submodule; the parts that anonymous modules add do not count
        assert_eq!(s("A.B.Sub.g"), Some("Sub.g".into()));
        assert_eq!(s("A.B._.f"), Some("f".into()));
        assert_eq!(s("A.B._.D.c"), Some("D.c".into()));
        // a name that no exported name leads to by its spelling (a with-function, a private
        // helper), and a name of another file
        assert_eq!(s("A.B.with-12"), None);
        assert_eq!(s("A.B..extendedlambda0"), None);
        assert_eq!(s("A.C.f"), None);
        assert_eq!(s("A.Bf"), None);
    }

    #[test]
    fn what_a_file_s_definitions_mention_is_what_a_bounded_dump_follows() {
        // 'dump --own --closure' reads, from one file's dump, which names its definitions
        // mention, and dumps the files of those it has no entry for
        let text = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/slips/dumps/HiddenIndex.dump"),
        )
        .unwrap();
        let lib = emit::Library::parse(&text).unwrap();
        let of = |name: &str| -> Vec<String> {
            let q = lib
                .order
                .iter()
                .find(|q| &*q.text == name)
                .unwrap_or_else(|| panic!("{name} is in the dump"));
            let mut out = Vec::new();
            emit::entry_mentions(&lib.entries[q], &mut out);
            out.iter().map(|q| q.text.to_string()).collect()
        };
        // a data type: its indices' types and its constructors
        let same = of("HiddenIndex.Same");
        for n in [
            "Base.ℕ",
            "HiddenIndex.Shape",
            "HiddenIndex.Same.same-leaf",
            "HiddenIndex.Same.same-node",
        ] {
            assert!(same.iter().any(|m| m == n), "Same mentions {n}: {same:?}");
        }
        // a record: its constructor and its fields (another fixture dump has one)
        let text = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/slips/dumps/Capture.dump"),
        )
        .unwrap();
        let capture = emit::Library::parse(&text).unwrap();
        let sigma = capture
            .order
            .iter()
            .find(|q| &*q.text == "Capture.Σ′")
            .expect("the record is in the dump");
        let mut out = Vec::new();
        emit::entry_mentions(&capture.entries[sigma], &mut out);
        let out: Vec<String> = out.iter().map(|q| q.text.to_string()).collect();
        for n in ["Capture._,_", "Capture.Σ′.fst", "Capture.Σ′.snd"] {
            assert!(out.iter().any(|m| m == n), "Σ' mentions {n}: {out:?}");
        }
        // a constructor: its data type; a function: what its type and clauses name
        assert!(
            of("HiddenIndex.Same.same-leaf")
                .iter()
                .any(|m| m == "HiddenIndex.Same")
        );
        let depth = of("HiddenIndex.depth");
        for n in ["Base.ℕ", "Base.ℕ.suc", "HiddenIndex.Same.same-node"] {
            assert!(
                depth.iter().any(|m| m == n),
                "depth mentions {n}: {depth:?}"
            );
        }
    }

    #[test]
    fn an_emitted_module_with_a_block_comment_opener_is_counted() {
        let text = "-- a line comment may say {- anything -}\nf : { -≟- : T} → T\ng : {-≟- : T} → T\n  h {-x- = -x-} y\n";
        assert_eq!(block_comment_openers(text), 2);
        assert_eq!(block_comment_openers("f : {A : T} → { -≟- : A} → A\n"), 0);
    }

    #[test]
    fn the_copies_fixture_emits_the_library_antt_s_fixture_gate_admits() {
        let summary = emits_its_library("copies", None);
        // what the pass said, as the summary keeps it: the copies it resolved, the
        // constructor-less types it cannot tell apart, and no refusal
        assert!(
            summary.contains("module-application copies resolved to their originals"),
            "{summary}"
        );
        assert!(
            summary.contains(
                "EmptyCopy._.Empty, Param.Empty, Under.In._.Empty are data types without constructors and of"
            ),
            "{summary}"
        );
        assert!(!summary.contains("left as Agda shows it"), "{summary}");
    }

    /// Three of the copies fixture's roots with --qualified-labels: record declarations,
    /// record literals, projections and copatterns spell a field by its record's module and
    /// name, and antt's fixture gate admits the text.
    #[test]
    fn with_qualified_labels_the_copies_fixture_emits_the_library_antt_s_fixture_gate_admits() {
        emits_a_library(
            "copies",
            "agda2antt-copies-labels",
            Some(&["Neighbor", "UsePerm", "AtValue"]),
            None,
        );
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let src = here.join("../../fixtures/surface/libraries/agda2antt-copies-labels/src");
        let read = |file: &str| std::fs::read_to_string(src.join(file)).unwrap();
        let text = read("Neighbor.antt") + &read("Neighbor/D.antt");
        // the declaration, a literal and a projection of one field
        for spelled in [
            "  pub Neighbor-R-fst0 : A",
            "Neighbor-R-fst0 = zero",
            ".Neighbor-R-fst0",
        ] {
            assert!(text.contains(spelled), "no {spelled:?} in Neighbor");
        }
    }

    /// fixtures/ownership (its README says what): a data type copied for one of its constructors
    /// lists the other as the original's own; the copy is resolved and the value is Agda's, in
    /// either order of the dumps.
    #[test]
    fn a_copy_made_for_one_constructor_gives_agda_s_value_in_either_order() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/ownership");
        let scratch =
            std::env::temp_dir().join(format!("agda2antt-ownership-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        let o = Opts {
            cmd: "emit".into(),
            libraries: vec![fixture.join("agda/ownership.agda-lib")],
            agda_flags: "--without-K".into(),
            work: scratch.join("work"),
            work_given: true,
            out: Some(scratch.join("src")),
            terms: None,
            first_order: false,
            names_table: None,
            seconds: 0,
            agda: PathBuf::from("/nonexistent/agda"),
            header_note: "Do not edit by hand: regenerate.".into(),
            support: "Cubical.Core.Everything".into(),
            root: None,
            antt: PathBuf::new(),
            explicit: false,
            qualified_labels: false,
            only: Vec::new(),
            own: false,
            closure: false,
            seeds: Vec::new(),
            whole_files: false,
            again: false,
            rest: Vec::new(),
        };
        std::fs::create_dir_all(&o.work).unwrap();
        let libraries = read_libraries(&o).unwrap();
        // what the copies pass relies on for such a copy, from source: 'w = PV.two zero (suc
        // zero)', written in UV2 after the open, has the ORIGINAL's one parameter first (one
        // hidden 'unknown', then the two fields)
        let uv2_dump = std::fs::read_to_string(fixture.join("dumps/UV2.dump")).unwrap();
        let w = uv2_dump
            .lines()
            .find(|l| l.starts_with("(entry [\"UV2.w\""))
            .expect("UV2.w in the dump");
        let two = &w[w.find("(con [\"PV.T.two\"").expect("a term of PV.T.two")..];
        assert_eq!(two.matches("(arg hrw (unknown))").count(), 1, "{two}");
        // (the two fields: 'zero', and 'suc zero' with its own argument)
        assert_eq!(two.matches("(arg vrw ").count(), 3, "{two}");
        // both orders of the dump files: with the user's first a LEFT copy would be the last type
        // that lists the original's constructor, which is where the value once came out wrong
        for order in [["WP", "UV2"], ["UV2", "WP"]] {
            let dumps: Vec<PathBuf> = order
                .iter()
                .map(|m| fixture.join(format!("dumps/{m}.dump")))
                .collect();
            emit(&o, &libraries, &dumps).unwrap();
            let wp = std::fs::read_to_string(scratch.join("src/WP.antt")).unwrap();
            assert!(wp.contains("\npl = suc zero\n"), "{order:?}: {wp}");
            // the copies pass resolves the copy, which was made for 'one' alone and lists the
            // original's 'two' (the emitter's rule for a constructor that two types list has a
            // unit test of its own in emit/mod.rs)
            let summary = std::fs::read_to_string(o.work.join("emit-summary.txt")).unwrap();
            assert!(
                summary.contains("resolved to their originals: 1 data types")
                    && !summary.contains("is left as Agda shows it"),
                "{order:?}: {summary}"
            );
            // UV2 declares no data type: its 't' and 'w' are at the original's type
            let uv2 = std::fs::read_to_string(scratch.join("src/UV2.antt")).unwrap();
            assert!(!uv2.contains("\ndata "), "{order:?}: {uv2}");
            // 'snd (one zero)' of the applied module: Agda's term is 'PV.snd _ (one zero)', and
            // the module's argument comes back from the copied constructor's declared type
            assert!(
                uv2.contains("\nt = snd (suc (suc zero)) (one zero)\n"),
                "{order:?}: {uv2}"
            );
        }
        let _ = std::fs::remove_dir_all(&scratch);
    }

    /// The ownership fixture's two dumps with every entry of the file PV cut out: what a set of
    /// '--own' dumps holds when the file declaring the data type was not dumped (outside 'dump
    /// --own''s contract: README, "Commands"). The left copy lists PV.T.two, which has no entry, and
    /// must not be taken for its type (its 0 parameters would print 'pl = zero'): 'pl' is a hole.
    #[test]
    fn own_dumps_that_lack_the_declaring_file_give_a_hole_and_no_value() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/ownership");
        let scratch =
            std::env::temp_dir().join(format!("agda2antt-ownership-cut-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        let o = Opts {
            cmd: "emit".into(),
            libraries: vec![fixture.join("agda/ownership.agda-lib")],
            agda_flags: "--without-K".into(),
            work: scratch.join("work"),
            work_given: true,
            out: Some(scratch.join("src")),
            terms: None,
            first_order: false,
            names_table: None,
            seconds: 0,
            agda: PathBuf::from("/nonexistent/agda"),
            header_note: "Do not edit by hand: regenerate.".into(),
            support: "Cubical.Core.Everything".into(),
            root: None,
            antt: PathBuf::new(),
            explicit: false,
            qualified_labels: false,
            only: Vec::new(),
            own: false,
            closure: false,
            seeds: Vec::new(),
            whole_files: false,
            again: false,
            rest: Vec::new(),
        };
        std::fs::create_dir_all(&o.work).unwrap();
        std::fs::create_dir_all(scratch.join("cut")).unwrap();
        let libraries = read_libraries(&o).unwrap();
        for m in ["WP", "UV2"] {
            let whole = std::fs::read_to_string(fixture.join(format!("dumps/{m}.dump"))).unwrap();
            let kept: Vec<&str> = whole
                .lines()
                .filter(|l| !l.starts_with("(entry [\"PV."))
                .collect();
            let n = kept.iter().filter(|l| l.starts_with("(entry ")).count();
            assert!(n < whole.lines().filter(|l| l.starts_with("(entry ")).count());
            let cut: String = kept
                .iter()
                .map(|l| {
                    if l.starts_with("(end ") {
                        format!("(end {n})\n")
                    } else {
                        format!("{l}\n")
                    }
                })
                .collect();
            std::fs::write(scratch.join(format!("cut/{m}.dump")), cut).unwrap();
        }
        for order in [["WP", "UV2"], ["UV2", "WP"]] {
            let dumps: Vec<PathBuf> = order
                .iter()
                .map(|m| scratch.join(format!("cut/{m}.dump")))
                .collect();
            emit(&o, &libraries, &dumps).unwrap();
            let wp = std::fs::read_to_string(scratch.join("src/WP.antt")).unwrap();
            assert!(!wp.contains("\npl = zero\n"), "{order:?}: {wp}");
            assert!(wp.contains("\npl = ?\n"), "{order:?}: {wp}");
            assert!(
                wp.contains("constructor PV.T.two of an undumped type"),
                "{order:?}: {wp}"
            );
            let summary = std::fs::read_to_string(o.work.join("emit-summary.txt")).unwrap();
            assert!(
                summary.contains("UV2._.T is left as Agda shows it"),
                "{order:?}: {summary}"
            );
        }
        let _ = std::fs::remove_dir_all(&scratch);
    }

    /// fixtures/cycle-order (its README says what): a where-helper whose TYPE names a sibling that
    /// names a recursive call states its type of the argument it is passed, whatever order the dump
    /// has the helpers in.
    #[test]
    fn a_helper_s_type_that_names_a_call_is_stated_of_the_argument() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/cycle-order");
        let scratch =
            std::env::temp_dir().join(format!("agda2antt-cycle-order-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        let o = Opts {
            cmd: "emit".into(),
            libraries: vec![fixture.join("agda/cycle-order.agda-lib")],
            agda_flags: "--without-K".into(),
            work: scratch.join("work"),
            work_given: true,
            out: Some(scratch.join("src")),
            terms: None,
            first_order: false,
            names_table: None,
            seconds: 0,
            agda: PathBuf::from("/nonexistent/agda"),
            header_note: "Do not edit by hand: regenerate.".into(),
            support: "Cubical.Core.Everything".into(),
            root: None,
            antt: PathBuf::new(),
            explicit: false,
            qualified_labels: false,
            only: Vec::new(),
            own: false,
            closure: false,
            seeds: Vec::new(),
            whole_files: false,
            again: false,
            rest: Vec::new(),
        };
        std::fs::create_dir_all(&o.work).unwrap();
        let libraries = read_libraries(&o).unwrap();
        let dumps: Vec<PathBuf> = ["Base", "CycleOrder"]
            .iter()
            .map(|m| fixture.join(format!("dumps/{m}.dump")))
            .collect();
        // the dump, made by need, has the helper 'typed' BEFORE the helper 'mid' that its type
        // names (the order in which the walk met them)
        let dump = std::fs::read_to_string(&dumps[1]).unwrap();
        let at = |needle: &str, text: &str| {
            text.find(needle)
                .unwrap_or_else(|| panic!("not found: {needle}"))
        };
        assert!(
            at("(entry [\"CycleOrder._.typed\"", &dump) < at("(entry [\"CycleOrder._.mid\"", &dump),
            "the fixture's dump no longer has the order it is about"
        );
        emit(&o, &libraries, &dumps).unwrap();
        let text = std::fs::read_to_string(scratch.join("src/CycleOrder.antt")).unwrap();
        assert!(
            !text.contains(" = ?\n") && !text.contains("\nmid"),
            "{text}"
        );
        let typed =
            "\nabbrev pub typed : (f : ℕ) → (n : ℕ) → (rec : ℕ) → Base⋅.◌≡◌ {A = ℕ} rec rec\n";
        let step = "\nstep f n rec = pick rec (typed f n rec)\n";
        let go = "\ngo (suc (suc f)) n = step f n (go f n)\n";
        assert!(at(typed, &text) < at(step, &text) && at(step, &text) < at(go, &text));
        let _ = std::fs::remove_dir_all(&scratch);
    }

    /// fixtures/cubical-slips: shapes over the cubical library (its README says which).
    #[test]
    fn the_cubical_slips_fixture_emits_the_library_antt_s_fixture_gate_admits() {
        emits_its_library(
            "cubical-slips",
            Some(&Imported {
                library: "cubical-0.9",
                port_src: "port/cubical/src",
            }),
        );
    }

    /// fixtures/passed: helpers that call the function they belong to (its README says which).
    #[test]
    fn the_modules_fixture_emits_the_library_antt_s_fixture_gate_admits() {
        let summary = emits_its_library("modules", None);
        let dashed = summary.lines().filter(|l| l.contains("-x: "));
        let dashed: Vec<_> = dashed.filter_map(|l| l.split(' ').nth(6)).collect();
        assert_eq!(dashed, ["Mark", "First", "parts"], "{summary}");
    }

    #[test]
    fn an_override_in_the_folder_of_the_other_form_fails_the_run() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/modules");
        let scratch =
            std::env::temp_dir().join(format!("agda2antt-misplaced-{}", std::process::id()));
        let o = emitting(fixture.join("agda/modules.agda-lib"), &scratch);
        let run = |folder: &str, name: &str| {
            let _ = std::fs::remove_dir_all(&scratch);
            let folder = scratch.join("overrides").join(folder);
            std::fs::create_dir_all(&folder).unwrap();
            let text = format!("abbrev pub {name} : ℕ\n{name} = zero\n");
            std::fs::write(folder.join(format!("{name}.antt")), text).unwrap();
            let dumps = ["Above", "Woven"].map(|m| fixture.join(format!("dumps/{m}.dump")));
            emit(&o, &read_libraries(&o).unwrap(), &dumps).is_ok()
        };
        assert!(run("Above.Scale", "one") && run("Woven", "First-a"));
        assert!(!run("Above", "Scale-one") && !run("Woven.First", "a"));
        // a small module takes the form that its overrides have
        assert!(run("Above", "Few-a") && run("Above.Few", "a"));
        let _ = std::fs::remove_dir_all(&scratch);
    }

    /// What 'emit' does with a link in its output tree (the guard is in 'emit' itself).
    #[cfg(unix)]
    #[test]
    fn emit_writes_nothing_through_a_link() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/modules");
        let scratch =
            std::env::temp_dir().join(format!("agda2antt-emit-link-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        std::fs::create_dir_all(&scratch).unwrap();
        let o = emitting(fixture.join("agda/modules.agda-lib"), &scratch);
        let dumps = ["Above", "Woven"].map(|m| fixture.join(format!("dumps/{m}.dump")));
        let emits = || emit(&o, &read_libraries(&o).unwrap(), &dumps);
        emits().unwrap();
        let (src, outside) = (scratch.join("src"), scratch.join("outside.antt"));
        let mut written = Vec::new();
        files_under(&src, "antt", &mut written);
        // the module files, not the tree's own: each in turn is a link to a file outside
        for file in &written {
            let text = std::fs::read_to_string(file).unwrap();
            std::fs::write(&outside, "mine\n").unwrap();
            std::fs::remove_file(file).unwrap();
            std::os::unix::fs::symlink(&outside, file).unwrap();
            let said = emits().unwrap_err().to_string();
            assert!(said.contains("symbolic link"), "{said}");
            assert_eq!(std::fs::read_to_string(&outside).unwrap(), "mine\n");
            std::fs::remove_file(file).unwrap();
            std::fs::write(file, text).unwrap();
        }
        assert!(!written.is_empty());
        let _ = std::fs::remove_dir_all(&scratch);
    }

    #[test]
    fn the_passed_fixture_emits_the_library_antt_s_fixture_gate_admits() {
        emits_its_library("passed", None);
    }

    #[test]
    fn the_slips_fixture_emits_the_library_antt_s_fixture_gate_admits() {
        let summary = emits_its_library("slips", None);
        // what src/params.rs said: eight calls of functions in Dropped, five in DroppedHidden, one
        // in WithDetermines ('untag h' in 'span'); calls of record fields do not count; none left
        assert!(
            summary.contains(
                "14 such calls got them back from the type of the next argument, 0 keep '_' there"
            ),
            "{summary}"
        );
    }
}
