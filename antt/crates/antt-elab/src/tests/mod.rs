// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Unit tests of the front end's phases.

mod a_blank_left_open;
mod a_hosts_handle;
mod a_lying_table_of_calls;
mod abstract_nf;
mod advice;
mod afar;
mod apart;
mod applied_modules;
mod ascription_as_a_let;
mod assumption;
mod at_a_dimension;
mod attack_priv;
mod axioms;
mod below;
mod blanks_bound_once;
mod blanks_shown;
mod block_use;
mod blocks_cache;
mod blocks_header;
mod blocks_made;
mod blocks_parts;
mod blocks_prints;
mod blocks_scope;
mod blocks_words;
mod build;
mod built_items;
mod by_need;
mod call_task;
mod carried;
mod cc;
mod cells;
mod chains;
mod checked_file;
mod clauses_checked;
pub(crate) mod clauses_depth;
mod closing;
mod computed_goals;
mod content_hash;
mod core_normal_forms;
mod core_refusals;
mod cubical_through_the_builder;
mod cut_texts;
mod deep;
mod derived;
mod determined;
mod display_counts_nothing;
mod dropped_text;
mod edits;
mod elab;
mod elim_as_written;
mod entry;
mod extent;
mod faults;
mod filled;
mod fillings;
mod fixity;
mod from_use;
mod generated_names;
mod goals_at_a_limit;
mod goals_of_a_nest;
mod growth;
mod grw;
mod habits;
mod handed_to_threads;
mod header;
mod hidden_in_a_call;
mod hlevel;
mod holes;
mod ide;
mod identity;
mod implicits;
mod instance_binders;
mod instances;
mod interfaces;
#[path = "../../tests/common/internal.rs"]
mod internal;
mod keeps_imports;
mod kept_as_put;
mod kernel_refusals;
mod kinds;
mod last_comparison;
mod late_names;
mod layout;
mod lets_in_goals;
mod level_bounds;
mod levels_at_holes;
mod levels_from_a_host;
mod lex;
mod like_a_constructor;
mod long_forms_through_a_let;
mod lower;
mod matches_refusals;
mod matches_words;
mod matches_words_of_texts;
mod matter;
mod matter_cubical;
mod matter_decl;
mod matter_elim;
mod matter_fixity;
mod matter_front;
mod matter_late;
mod matter_matches;
mod matter_scope;
mod matter_session;
mod matter_small;
mod matter_syntax;
mod matter_tactic;
mod matter_term;
mod message;
mod metas;
mod modules;
mod mounts;
mod names;
mod names_asked;
mod narrowing;
mod native_children;
mod native_key;
mod native_warnings;
mod newcomer;
mod numbered_fields;
mod obligations_text;
mod on_trust;
mod open_by_type;
mod opened_fields;
mod parse;
mod pattern_abbrev;
mod pattern_at_an_open_type;
mod patterns_read;
mod place;
mod plugin;
mod plugin_looks;
mod plugin_tree;
mod plugin_uses;
mod prim_path;
mod print;
mod printed_beside_a_check;
mod printed_blanks;
mod prints_by_need;
mod progress;
mod prose;
mod qualified_operators;
mod read_again;
mod read_back_whole;
mod record_update;
mod records_shown_as_variables;
mod refused;
mod reify;
mod rows_of_calls;
mod ruleset;
mod rw;
mod rw_list;
mod scope;
mod search;
mod search_bundles;
mod search_closure;
mod search_congruence;
mod search_empty_type;
mod search_every_premise;
mod search_forward;
mod search_parts;
mod search_rewriting;
mod search_set_cost;
#[path = "../../tests/common/sexp.rs"]
mod sexp;
mod shapes;
mod shared_read_back;
mod shown;
mod shown_by_the_stated_lines;
mod shown_calls;
mod simp;
mod simp_iff;
mod skipped_for_anothers_sake;
mod smoke;
mod standing;
mod stretches;
mod supposed_lines;
mod system_as_a_type;
mod tactics;
mod term_names;
mod terms_as_data;
mod terms_that_wait;
mod the_builder_against_a_text;
mod the_elaborators_own_work;
mod the_universe_a_solution_owes;
mod the_walk;
mod tickets;
#[path = "../../../antt/tests/common/tree.rs"]
mod tree;
mod twin;
mod twin_prints;
mod unfold_in;
mod unfolding_blocks;
mod unfolding_help;
mod unify;
mod unlike;
mod unused;
mod visibility;
mod words;

use crate::session::hooks::{LIES, Lies};

impl crate::session::Checked {
    /// [`crate::session::Checked::type_of`] for tests whose types are shallow: it probes no stack, and
    /// gives `None` for a name that nothing admitted bears.
    pub(crate) fn ty(&self, name: &str) -> Option<String> {
        (self.type_of(name, antt_terms::StackBudget::UNLIMITED)).ok()
    }
}

/// With the blanks `?7` and `?ℓ7` numbered from 0 as they first appear: no rule says which number a blank has.
pub(crate) fn renumbered(said: &str) -> String {
    let (mut out, mut met, mut rest) = (String::new(), Vec::new(), said);
    while let Some((before, after)) = rest.split_once('?') {
        let level = if after.starts_with('ℓ') { "ℓ" } else { "" };
        let digits = after[level.len()..]
            .chars()
            .take_while(char::is_ascii_digit)
            .count();
        let (name, more) = after.split_at(level.len() + digits);
        out += before;
        if digits == 0 {
            out += &format!("?{name}");
        } else {
            met.extend((!met.contains(&name)).then_some(name));
            out += &format!(
                "?{level}{}",
                met.iter().position(|it| *it == name).expect("met")
            );
        }
        rest = more;
    }
    out + rest
}

/// Test hook: a run of `feels_the_bytes` counts as stopped by every byte budget below the default, and one of `feels_the_stack` or `feels_the_steps` as stopped at that limit under every step limit below the default.
pub(crate) fn feels(
    name: &str,
    limits: antt_terms::store::Limits,
) -> Option<crate::elab::error::Limit> {
    use crate::elab::error::Limit;
    use antt_terms::store::Limits;
    match name {
        "feels_the_bytes" if limits.max_bytes < Limits::DEFAULT_MAX_BYTES => Some(Limit::Bytes),
        "feels_the_stack" if limits.max_steps < Limits::DEFAULT_MAX_STEPS => Some(Limit::Stack),
        "feels_the_steps" if limits.max_steps < Limits::DEFAULT_MAX_STEPS => Some(Limit::Steps),
        _ => None,
    }
}

/// Makes a link at `at` that leads to `to`, which a relative `to` reads from the folder of `at`. False if the system refuses it for want of the right to make links, which Windows
/// does to a user who has neither administrator rights nor developer mode: the test is then to run without the link, and to say so.
pub(crate) fn try_link(to: impl AsRef<std::path::Path>, at: impl AsRef<std::path::Path>) -> bool {
    let (to, at) = (to.as_ref(), at.as_ref());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(to, at).expect("a link");
        true
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::{symlink_dir, symlink_file};
        // (the system wants to know what the link leads to, and reads `/` in a target as a mistake)
        let to_dir = at.parent().is_some_and(|folder| folder.join(to).is_dir());
        let to = std::path::PathBuf::from(to.to_string_lossy().replace('/', "\\"));
        let made = if to_dir {
            symlink_dir(&to, at)
        } else {
            symlink_file(&to, at)
        };
        // (1314: the process does not hold the privilege that a link wants)
        match made {
            Ok(()) => true,
            Err(e) if e.raw_os_error() == Some(1314) => {
                eprintln!("no link at {}: {e}", at.display());
                false
            }
            Err(e) => panic!("a link: {e}"),
        }
    }
}

/// Whether the test program has a build id, which lets the built-in modules be cached ([`crate::artifact::build_is_identified`]). It must have one, except on Windows: the tests are linked
/// there without `/Brepro`, so the id is not told from the binary's bytes, and no cache keeps the built-in modules. A test that holds the cache's files to what they are says it from here.
/// Were the tests linked with `/Brepro` there, this is where it shows, and the Windows side goes.
pub(crate) fn has_a_build_id() -> bool {
    let identified = crate::artifact::build_is_identified();
    assert_eq!(
        identified,
        !cfg!(windows),
        "a build id where the tests are linked with it"
    );
    identified
}

/// A path as the tests write it, with `/` between its parts. Windows writes `\` there, in the paths that a run reports and in the names that it finds under a folder; elsewhere
/// a path is left as it is, so that a `\` that a test did not mean to be in it is seen.
pub(crate) fn slashed(path: &str) -> String {
    if cfg!(windows) {
        path.replace('\\', "/")
    } else {
        path.to_string()
    }
}

/// Where the two records of what was judged lie in the cache directory `dir` (`crate::judged`): that of the runs without `--allow-holes`, and that of the runs under it.
/// Neither is a module's file.
pub(crate) fn records_in(dir: &std::path::Path) -> [std::path::PathBuf; 2] {
    [crate::judged::Of::Plain, crate::judged::Of::WithHoles].map(|of| dir.join(of.file()))
}

/// Removes the records of what was judged from the cache directory `dir`, both of them ([`records_in`]): a run under `--allow-holes` goes by either. For a test of the road behind the
/// record: how a checked file is judged by its reads, found out as damaged, left unopened, or loaded by need. With a record, a root that reaches nothing that has changed is not visited, so the
/// next run would not come to what such a test is about.
pub(crate) fn without_the_record(dir: &std::path::Path) {
    for record in records_in(dir) {
        let _ = std::fs::remove_file(record);
    }
}

/// Makes `run`, a check over a cache directory, twice: over `dir`, which keeps its record of what was judged; and over a copy of `dir` as it lay before that, of the same name with
/// `-behind` after it, from which the record is removed ([`without_the_record`]), so that every module is visited and its checked file is judged. The two must give the same, which is
/// handed back. For a test that holds what a run says of a module's checked file after this or that edit.
pub(crate) fn on_both_roads<R: PartialEq + std::fmt::Debug>(
    dir: &std::path::Path,
    run: impl Fn(std::path::PathBuf) -> R,
) -> R {
    let mut behind = dir.as_os_str().to_owned();
    behind.push("-behind");
    let behind = std::path::PathBuf::from(behind);
    let _ = std::fs::remove_dir_all(&behind);
    if dir.is_dir() {
        edits::copy_dir(dir, &behind);
    }
    without_the_record(&behind);
    let with_the_record = run(dir.to_path_buf());
    assert_eq!(
        run(behind),
        with_the_record,
        "without the record of what was judged, and with it"
    );
    with_the_record
}

/// Two definitions, of which the kernel is handed the second for the first while a [`TheDoorLies`] lives.
macro_rules! honest_and_liar {
    () => {
        "abbrev honest {ℓ} : {B : Type ℓ} → B → B → B\nhonest x y = x\n\nabbrev liar {ℓ} : {B : Type ℓ} → B → B → B\nliar x y = y\n\n"
    };
}
pub(crate) const HONEST_AND_LIAR: &str = honest_and_liar!();

/// For the tests that hold open a road from some text to the kernel: text that only the kernel refuses. The two components of a `vin` must agree
/// where its dimension is 0. Those of `vin j a (honest (e.0 a) b)` do, but not in what the kernel is handed under a [`TheDoorLies`]
/// (`BoundaryMismatch`, [`KERNELS_WORDS`]). These declarations go before the text.
pub(crate) const KERNEL_ONLY_PRE: &str = concat!(
    honest_and_liar!(),
    "\
abbrev KoPath : (A : Type 0) → A → A → Type 0
KoPath A a b = (i : 𝕀) → A [ i = 0 ↦ a | i = 1 ↦ b ]

abbrev KoFib : (A B : Type 0) (f : A → B) (b : B) → Type 0
KoFib A B f b = (a : A) × KoPath B (f a) b

abbrev KoContr : (C : Type 0) → Type 0
KoContr C = (c : C) × ((x : C) → KoPath C x c)

abbrev KoEqv : (A B : Type 0) → Type 0
KoEqv A B = (f : A → B) × ((b : B) → KoContr (KoFib A B f b))

abbrev ko : {X : Type 0} → ((A B : Type 0) (e : KoEqv A B) (j : 𝕀) → A → B → V j A B e) → X → X
ko p x = x

"
);

/// After [`KERNEL_ONLY_PRE`]: the faces of a system `[ … ]` at `[ i = 0 ] → Bool`. Both are `true`, so
/// they agree. The second holds the text that the kernel refuses, and a system's value keeps only
/// the first of two faces that overlap: evaluation and reading back lose that text.
pub(crate) const KERNEL_ONLY_FACE: &str =
    "i = 0 ↦ true | i = 0 ↦ ko (λ A B e j a b. vin j a (honest {0} {B = B} (e.0 a) b)) true";

/// After [`KERNEL_ONLY_PRE`]: the identity at any type of `Type 0`, which holds such text.
pub(crate) const KERNEL_ONLY_ID: &str = "ko (λ A B e j a b. vin j a (honest (e.0 a) b))";

/// While a value of this type lives, the kernel is handed the text's `liar` for its `honest` ([`HONEST_AND_LIAR`]). Create it on the thread that
/// runs the check: inside the closure given to `with_large_stack` when the test uses one.
pub(crate) struct TheDoorLies;

impl TheDoorLies {
    pub(crate) fn here() -> Self {
        LIES.set(Some(Lies::Everywhere));
        TheDoorLies
    }

    pub(crate) fn in_forms() -> Self {
        LIES.set(Some(Lies::InForms));
        TheDoorLies
    }

    pub(crate) fn in_the_clause_check() -> Self {
        LIES.set(Some(Lies::InTheClauseCheck));
        TheDoorLies
    }
}

impl Drop for TheDoorLies {
    fn drop(&mut self) {
        LIES.set(None);
    }
}

/// The kind of the kernel's refusal of [`KERNEL_ONLY_FACE`]. The elaborator's own refusal of a `vin` is a plain `BoundaryMismatch`, which prints alike.
pub(crate) const KERNELS_KIND: crate::elab::error::ElabErrorKind =
    crate::elab::error::ElabErrorKind::KernelRejected(antt_terms::ErrorKind::BoundaryMismatch);

/// How the kernel's refusal of [`KERNEL_ONLY_FACE`] begins.
pub(crate) const KERNELS_WORDS: &str = "vin: under r = 0 the B-component differs";

/// Count CPU time on this thread and on threads that [`with_large_stack`] starts for it.
/// Waiting for the scheduler on a busy machine does not count. Linux reads nanoseconds from
/// `/proc/thread-self/schedstat` and macOS uses `CLOCK_THREAD_CPUTIME_ID`. On Linux a reading
/// can lag by a millisecond or so, so measure at least tens of milliseconds. If no thread
/// clock is available, fall back to wall time.
pub(crate) struct OnCpu {
    used: Option<std::time::Duration>,
    wall: std::time::Instant,
}

thread_local! {
    /// Processor time used by threads this thread started through [`with_large_stack`] and waited for.
    static ON_ITS_BEHALF: std::cell::Cell<std::time::Duration> = const { std::cell::Cell::new(std::time::Duration::ZERO) };
}

fn used_so_far() -> Option<std::time::Duration> {
    #[cfg(target_os = "macos")]
    let used = antt_process_sys::thread_cpu_time()?;
    #[cfg(not(target_os = "macos"))]
    let used = {
        let line = std::fs::read_to_string("/proc/thread-self/schedstat").ok()?;
        let nanos = line.split_whitespace().next()?.parse().ok()?;
        std::time::Duration::from_nanos(nanos)
    };
    Some(used + ON_ITS_BEHALF.get())
}

impl OnCpu {
    pub(crate) fn start() -> Self {
        OnCpu {
            used: used_so_far(),
            wall: std::time::Instant::now(),
        }
    }

    pub(crate) fn elapsed(&self) -> std::time::Duration {
        match (self.used, used_so_far()) {
            (Some(then), Some(now)) => now.saturating_sub(then),
            _ => self.wall.elapsed(),
        }
    }
}

/// What a refusal for missing cases says to write, read off `words`, which are its advice or hold it: each clause or case up to its `…`, as `f zero = ` or `b ↦ `. One that
/// is told whole, `f zero i = elim i [ ]`, is given whole.
pub(crate) fn told_to_write(words: &str) -> Vec<String> {
    (told_to_write_whole(words).into_iter())
        .map(|t| t.strip_suffix('…').map_or(t.clone(), String::from))
        .collect()
}

/// The same, each as it is told: `f zero = …`, `b ↦ …`. One is told in the sentence, several on a line each.
pub(crate) fn told_to_write_whole(words: &str) -> Vec<String> {
    let told: Vec<&str> = [
        ("write the clause `", "write the clauses:\n"),
        ("write the case `", "write the cases:\n"),
    ]
    .into_iter()
    .find_map(|(one, several)| {
        let one = (words.split_once(one))
            .and_then(|(_, rest)| rest.split_once('`'))
            .map(|(told, _)| vec![told]);
        let several = || {
            let (_, rest) = words.split_once(several)?;
            Some(
                (rest.lines().map(str::trim))
                    .take_while(|l| !l.is_empty())
                    .collect(),
            )
        };
        one.or_else(several)
    })
    .unwrap_or_default();
    told.into_iter().map(String::from).collect()
}

/// `words` without the place of a `_` that its advice names: "that `_`" for "the `_` at 3:4".
pub(crate) fn without_the_place(words: impl ToString) -> String {
    let words = words.to_string();
    match words.split_once("replace the `_` at ") {
        Some((before, rest)) => {
            let rest = rest.split_once(' ').expect("words follow").1;
            format!("{before}replace that `_` {rest}")
        }
        None => words,
    }
}

/// The name that `text` spells in antt's own notation, or else the atom of those characters (`in`): what a test hands a door that takes a name.
///
/// # Panics
/// If it is neither.
pub(crate) fn nm(text: &str) -> crate::names::Name {
    use crate::names::Name;
    (Name::read(text).or_else(|_| Name::atom(text))).unwrap_or_else(|e| panic!("{e}"))
}

/// An item of a host's `open`, with no place of its own, by [`nm`] of each name of its path.
pub(crate) fn guest_item(name: &str, rename: Option<&str>) -> crate::session::entry::GuestItem {
    use crate::session::entry::{Brings, GuestItem};
    GuestItem::new(Brings::Item {
        path: name.split('.').map(nm).collect(),
        rename: rename.map(nm),
    })
}

/// The leaves of the `use` trees `trees`, read by [`crate::plugin::use_tree_at`], for a test to lend with a term. They have no places in any text.
pub(crate) fn leaves(trees: &[&str]) -> Vec<crate::session::entry::GuestUse> {
    let read = |tree: &&str| {
        let at = crate::span::Span::new(0, tree.len());
        crate::plugin::use_tree_at(tree, at, antt_terms::StackBudget::UNLIMITED).expect("a tree")
    };
    (trees.iter().flat_map(read))
        .map(|leaf| crate::session::entry::GuestUse::new(leaf.path, leaf.rooted, leaf.brings))
        .collect()
}

/// The kernel name of the item `name` of a text that [`crate::session::check_file`] checks.
pub(crate) fn own(name: &str) -> String {
    format!("{}.{name}", crate::session::TEXT_MODULE)
}

/// What the admitted definition `name` of `module` computes to in `c`, the session of a library's check: its β-normal form, printed plainly for a reader of that
/// module, with no table at hand. For a test that asks whether an item of such a session still computes, after a load from the cache or a plug-in's
/// build. `name` is as written in the module, or a kernel name as printed, `base.Data.Nat.two`. It runs the evaluator: call it on the session's own thread.
pub(crate) fn computes_to(
    c: &crate::session::LibraryChecked,
    module: &str,
    name: &str,
) -> Result<String, antt_text::refusal::Refusal> {
    let kname = format!("{module}.{name}");
    let unknown = || {
        let what = format!("no admitted definition named `{kname}`");
        antt_text::refusal::Refusal::new(antt_terms::ErrorKind::UnknownDefinition, what)
    };
    let d = (c.globals.lookup(&kname))
        .or_else(|| c.globals.lookup(name))
        .ok_or_else(unknown)?;
    let prefix = format!("{module}.");
    let beneath = (c.modules.iter())
        .filter(|m| m.name.starts_with(&prefix))
        .map(|m| format!("{}.", m.name).into())
        .collect();
    let home = antt_text::show::Home {
        prefix: prefix.into(),
        beneath,
        ..Default::default()
    };
    let reader = crate::session::Reader::At(&home);
    let all = (usize::MAX, u64::MAX, crate::session::Cut::Measured);
    let read = crate::session::normal_form_of(&c.globals, reader, d, all, None);
    Ok(read.ok_or_else(unknown)??.text)
}

/// A path for a text that a test holds in memory and hands to something that takes a FILE: `T.antt` in a folder of
/// this process's own that holds the one-line project file and a root `Lib.antt` that says `mod T`, so the text is the
/// module `scratch.T` ([`crate::session::resolver_for`]). No file stands at the path.
pub(crate) fn scratch_path() -> &'static std::path::Path {
    static PATH: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    PATH.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("antt-elab-scratch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let project = r#"{"name": "scratch", "src": "."}"#;
        std::fs::write(dir.join(crate::project::PROJECT_FILE), project).expect("a project file");
        let root = format!("{}.antt", crate::project::ROOT_FILE);
        std::fs::write(dir.join(root), "mod T\n").expect("the root module");
        dir.join("T.antt")
    })
}

/// [`antt_terms::with_large_stack`], for work that a stopwatch on the calling thread times.
pub(crate) fn with_large_stack<T: Send + 'static>(
    f: impl FnOnce(antt_terms::StackBudget) -> T + Send + 'static,
) -> T {
    let (out, used) = antt_terms::with_large_stack(move |stack| {
        let watch = OnCpu::start();
        let out = f(stack);
        (out, watch.elapsed())
    });
    ON_ITS_BEHALF.set(ON_ITS_BEHALF.get() + used);
    out
}

/// The stopwatch counts work done on the calling thread and on a large stack for it, and not time
/// spent waiting. One that stood still would make every bound in seconds pass.
#[test]
fn the_stopwatch_counts_work_and_not_waiting() {
    let some = std::time::Duration::from_millis(20);
    /// Computes until a stopwatch started here shows `some`.
    fn work_for(some: std::time::Duration) {
        let (watch, wall) = (OnCpu::start(), std::time::Instant::now());
        let mut x = 1u64;
        while watch.elapsed() < some {
            x = std::hint::black_box(x.wrapping_mul(31).wrapping_add(7));
            assert!(
                wall.elapsed() < std::time::Duration::from_secs(60),
                "after a minute of computing the stopwatch shows {:?}",
                watch.elapsed()
            );
        }
    }
    work_for(some);
    let watch = OnCpu::start();
    with_large_stack(move |_| work_for(some));
    let charged = watch.elapsed();
    assert!(
        charged >= some,
        "{some:?} of work on a large stack counted as {charged:?}"
    );
    #[cfg(target_os = "macos")]
    assert!(used_so_far().is_some(), "missing macOS thread clock");
    if used_so_far().is_some() {
        let watch = OnCpu::start();
        std::thread::sleep(std::time::Duration::from_millis(300));
        let asleep = watch.elapsed();
        assert!(
            asleep < some * 5,
            "[needs a calm machine] a sleep of 300 ms counted as {asleep:?}"
        );
    }
}

/// A `use` line as a plug-in states it with a module that it builds: `line`, but for its place.
pub(crate) fn stated_use(line: crate::session::entry::UseLine) -> crate::plugin::BuiltUse {
    crate::plugin::BuiltUse {
        applied: line.applied,
        path: line.path,
        rename: line.rename,
        public: line.public,
        unfoldable: line.unfoldable,
        at: crate::span::Handle(2).into(),
        form: line.form,
    }
}

/// A verdict names every axiom that it rests on, also where a module only passes another on whole (`pub use Low as L`): no item of the facade names the axiom, but a user of the facade meets it (C104).
/// A table: each way in which a name travels, by each way to a verdict.
mod axioms_passed_on {
    use crate::hash::Map;
    use crate::session::{
        AcceptedAxioms, Cache, CheckOptions, LibraryChecked, MemoryModules, Verdict, check_modules,
        check_with,
    };

    const TWO: &str = "pub data Two : Type 0 where\n  ff : Two\n  tt : Two\n\n";

    /// A module `Low` that declares the axioms `a` and `P`, and a child and a block that declare one each.
    fn low() -> Vec<(&'static str, String)> {
        let own = format!(
            "pub mod Sub\n\n{TWO}axiom pub a : Two\n\naxiom pub P : Type 0\n\npub mod K where\n  axiom pub k : Two\n"
        );
        vec![
            ("Low", own),
            ("Low.Sub", "axiom pub s : Type 0\n".to_string()),
        ]
    }

    /// One way in which a name travels: the modules besides `Low` and `Low.Sub`, the module `Face` whose list is asked, and the axioms that it must list.
    struct Travel {
        way: &'static str,
        more: &'static [(&'static str, &'static str)],
        expect: &'static [&'static str],
    }

    const TRAVELS: &[Travel] = &[
        Travel {
            way: "pub use as",
            more: &[("Face", "pub use Low as L\n")],
            expect: &["Low.a", "Low.P", "Low.K.k", "Low.Sub.s"],
        },
        Travel {
            way: "pub use",
            more: &[("Face", "pub use Low\n")],
            expect: &["Low.a", "Low.P", "Low.Sub.s"],
        },
        Travel {
            way: "pub use of a child",
            more: &[("Face", "pub use Low.Sub as S\n")],
            expect: &["Low.Sub.s"],
        },
        Travel {
            way: "pub use of a block",
            more: &[("Face", "pub use Low.K as K\n")],
            expect: &["Low.K.k"],
        },
        Travel {
            way: "a facade of a facade",
            more: &[
                ("Mid", "pub use Low as L\n"),
                ("Face", "pub use Mid as M\n"),
            ],
            expect: &["Low.a", "Low.Sub.s"],
        },
        Travel {
            way: "a facade of a facade of a facade",
            more: &[
                ("Mid", "pub use Low as L\n"),
                ("Mid2", "pub use Mid as M\n"),
                ("Face", "pub use Mid2 as M\n"),
            ],
            expect: &["Low.a", "Low.Sub.s"],
        },
        Travel {
            way: "one item (control)",
            more: &[("Face", "pub from Low use a\n")],
            expect: &["Low.a"],
        },
        Travel {
            way: "an axiom in a type only (control)",
            more: &[("Face", "pub t : Low.P → Low.P\nt x = x\n")],
            expect: &["Low.P"],
        },
        Travel {
            way: "an axiom in a body only (control)",
            more: &[("Face", "pub u : Low.Two\nu = Low.a\n")],
            expect: &["Low.a"],
        },
        Travel {
            way: "no axiom (control: a facade of a free module says none)",
            more: &[
                ("Free", "pub data U : Type 0 where\n  u : U\n"),
                ("Face", "pub use Free as F\n"),
            ],
            expect: &[],
        },
    ];

    /// How a check is asked: nothing is accepted, so that a verdict shows what a list holds.
    fn run(
        texts: &[(&str, String)],
        roots: &[&str],
        cache: Option<&std::path::Path>,
    ) -> LibraryChecked {
        run_accepting(texts, roots, cache, &[])
    }

    /// The same, with the axioms `accepted` (the names that a project's `axioms` line holds).
    fn run_accepting(
        texts: &[(&str, String)],
        roots: &[&str],
        cache: Option<&std::path::Path>,
        accepted: &[&str],
    ) -> LibraryChecked {
        let map: Map<String, String> = texts
            .iter()
            .map(|(n, s)| (n.to_string(), s.clone()))
            .collect();
        let roots: Vec<String> = roots.iter().map(|r| r.to_string()).collect();
        let accepted: Vec<String> = accepted.iter().map(|a| a.to_string()).collect();
        let cache = cache.map(|dir| Cache {
            dir: dir.to_path_buf(),
            threads: 0,
        });
        antt_terms::with_large_stack(move |stack| {
            let opts = CheckOptions {
                axioms: AcceptedAxioms::Only(accepted),
                cache,
                session_wanted: false,
                ..CheckOptions::on(stack)
            };
            check_modules(&roots, &mut MemoryModules(map), opts).expect("the session opens")
        })
    }

    fn texts(travel: &Travel) -> Vec<(&'static str, String)> {
        let mut all = low();
        all.extend(travel.more.iter().map(|(n, s)| (*n, s.to_string())));
        all
    }

    fn names(list: &[crate::session::RestedOn]) -> Vec<String> {
        let mut all: Vec<String> = list.iter().map(|a| a.whole_name()).collect();
        all.sort();
        all
    }

    /// The facade's list holds what it passes on: an axiom of the module itself, its child's and its block's.
    fn holds(listed: &[String], expect: &[&str], what: &str) {
        for axiom in expect {
            if !listed.iter().any(|l| l == axiom) {
                FAULTS.with(|f| {
                    f.borrow_mut()
                        .push(format!("{what}: {axiom} is not listed in {listed:?}"))
                });
            }
        }
        if expect.is_empty() && !listed.is_empty() {
            FAULTS.with(|f| {
                f.borrow_mut()
                    .push(format!("{what}: {listed:?} is listed where none is"))
            });
        }
    }

    thread_local! {
        static FAULTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    /// A verdict that is not what the way to it should give.
    fn says(ok: bool, what: String) {
        if !ok {
            FAULTS.with(|f| f.borrow_mut().push(what));
        }
    }

    /// Each way to a verdict says each axiom: a check from source; the same over the files that it wrote; and a check of a file alone.
    #[test]
    fn each_way_that_a_name_travels_lists_its_axioms_in_each_verdict() {
        for travel in TRAVELS {
            let all = texts(travel);
            let who = |route: &str| format!("{} / {route}", travel.way);
            let room = super::axioms::Room::new(&format!("passed-on-{}", travel.way.len()));
            // a check from source, and its verdict (nothing is accepted)
            let fresh = run(&all, &["Face", "Low.Sub"], Some(&room.0));
            let face = fresh.module("Face").expect("reported");
            for m in &fresh.modules {
                let first = m
                    .stopped
                    .iter()
                    .chain(m.decls.iter().flat_map(|d| &d.errors))
                    .next();
                says(
                    first.is_none(),
                    format!(
                        "{}: {} is refused: {:?}",
                        who("the texts"),
                        m.name,
                        first.map(|e| e.words().into_owned())
                    ),
                );
            }
            holds(&names(&face.rests_on), travel.expect, &who("fresh"));
            match travel.expect.is_empty() {
                true => says(face.verdict() == Verdict::Accepted, who("fresh verdict")),
                false => {
                    says(
                        face.verdict() == Verdict::RejectedUser,
                        format!("{}: {:?}", who("fresh verdict"), face.verdict()),
                    );
                    let said = crate::report::axioms_not_accepted_among(&fresh.modules).join("\n");
                    for axiom in travel.expect {
                        says(
                            said.contains(axiom),
                            format!("{}: {axiom} in {said}", who("the words")),
                        );
                    }
                }
            }
            // the same, over the files that it wrote
            let again = run(&all, &["Face", "Low.Sub"], Some(&room.0));
            let face = again.module("Face").expect("reported");
            let seen: Vec<String> = again
                .modules
                .iter()
                .map(|m| {
                    format!(
                        "{} from its file: {}",
                        m.name,
                        m.origin.taken_from_its_file().is_some()
                    )
                })
                .collect();

            says(
                face.origin.taken_from_its_file().is_some(),
                who("it is taken from its file"),
            );
            holds(
                &names(&face.rests_on),
                travel.expect,
                &format!("{} {seen:?}", who("from its file")),
            );
            says(
                (face.verdict() == Verdict::Accepted) == travel.expect.is_empty(),
                who("verdict from its file"),
            );
            // a file alone, over modules of a host
            let face_text = travel
                .more
                .iter()
                .find(|m| m.0 == "Face")
                .expect("a face")
                .1;
            let others = all.iter().filter(|(n, _)| *n != "Face");
            let map: Map<String, String> =
                others.map(|(n, s)| (n.to_string(), s.clone())).collect();
            let checked = antt_terms::with_large_stack(move |stack| {
                let opts = CheckOptions {
                    axioms: AcceptedAxioms::Only(Vec::new()),
                    ..CheckOptions::on(stack)
                };
                check_with(face_text, "Face", &mut MemoryModules(map), opts)
            });
            // (a file opens what its imports reach: a child that nothing names is not among them)
            let reached: Vec<&str> = travel
                .expect
                .iter()
                .copied()
                .filter(|a| !a.starts_with("Low.Sub."))
                .collect();
            if !reached.is_empty() || travel.expect.is_empty() {
                holds(
                    &names(&checked.axioms_rested_on()),
                    &reached,
                    &who("a file"),
                );
                says(
                    (checked.verdict() == Verdict::Accepted) == travel.expect.is_empty(),
                    who("file verdict"),
                );
            }
        }
        let faults = FAULTS.with(|f| f.take());
        assert!(
            faults.is_empty(),
            "{} faults:\n{}",
            faults.len(),
            faults.join("\n")
        );
    }

    /// Today's behavior, pinned: C104 is narrowed, not closed. A project that only passes a library on (`pub use FacC as X`), where `FacC` has a child `C` that passes `Low` on and `Low` holds an axiom, is accepted and lists none. `C` is never opened in that run, so no report is there to close over. When this is mended, this test fails: change it to expect `Low.bad`.
    #[test]
    fn a_library_passed_on_whole_whose_child_passes_a_module_on_still_lists_nothing() {
        let all = vec![
            ("Low", format!("{TWO}axiom pub bad : Two\n")),
            ("FacC", "pub mod C\n".to_string()),
            ("FacC.C", "pub use Low as L\n".to_string()),
            ("Face", "pub use FacC as X\n".to_string()),
        ];
        let checked = run(&all, &["Face"], None);
        let face = checked.module("Face").expect("reported");
        assert_eq!(names(&face.rests_on), Vec::<String>::new());
        assert_eq!(face.verdict(), Verdict::Accepted);
    }

    /// The two texts of `Low`: with the axiom `a` (public or not), and without any.
    fn low_with(axiom: Option<&str>) -> (&'static str, String) {
        ("Low", format!("{TWO}{}", axiom.unwrap_or_default()))
    }

    /// Whether the module `name` of a run was loaded from the file that an earlier check wrote.
    fn from_its_file(run: &LibraryChecked, name: &str) -> bool {
        (run.module(name)).is_some_and(|m| m.origin.taken_from_its_file().is_some())
    }

    /// A facade that passes `Low` on whole, over a cache: `Low` changes and only `Low` is checked again
    /// (which rewrites its file), then the facade is asked. Its list is never older than what `Low` has now,
    /// whether `Low` gains an axiom or loses it, and whether that axiom is public or not. Each case asserts
    /// how it got there: `Low` is checked again (not loaded) and the facade is loaded, so the list that is
    /// right is the one that a load makes over the new `Low`, and not one that a new check made.
    #[test]
    fn a_facade_names_what_its_whole_module_has_now_when_only_that_module_was_checked_again() {
        let face = ("Face", "pub use Low as L\n".to_string());
        let (none, public, private) = (None, Some("axiom pub a : Two\n"), Some("axiom a : Two\n"));
        // (before, after, whether the facade is asked in between the two, what the facade lists after)
        let cases = [
            (none, public, false, &["Low.a"][..]),
            (none, public, true, &["Low.a"]),
            (none, private, true, &["Low.a"]),
            (public, none, true, &[]),
            (public, private, true, &["Low.a"]),
        ];
        let mut faults = Vec::new();
        for (at, (before, after, between, expect)) in cases.into_iter().enumerate() {
            let room = super::axioms::Room::new(&format!("passed-on-changed-{at}"));
            let texts = |low| vec![low_with(low), face.clone()];
            let first = run(&texts(before), &["Face"], Some(&room.0));
            let listed = names(&first.module("Face").expect("reported").rests_on);
            let started: &[&str] = if before.is_some() { &["Low.a"] } else { &[] };
            if listed != started {
                faults.push(format!("case {at}: the first check lists {listed:?}"));
            }
            // only `Low` is checked again: its file is written anew
            let only_low = run(&texts(after), &["Low"], Some(&room.0));
            if from_its_file(&only_low, "Low") {
                faults.push(format!("case {at}: Low was not checked again"));
            }
            if between {
                let _ = run(&texts(after), &["Face"], Some(&room.0));
            }
            let last = run(&texts(after), &["Face"], Some(&room.0));
            let face = last.module("Face").expect("reported");
            // (the point of the test: the facade's list was not made again, it comes with the file that the
            // first check wrote, over the new file of `Low`)
            for name in ["Face", "Low"] {
                if !from_its_file(&last, name) {
                    faults.push(format!("case {at}: {name} was checked again, not loaded"));
                }
            }
            let listed = names(&face.rests_on);
            if listed != expect {
                faults.push(format!(
                    "case {at}: the facade lists {listed:?} and not {expect:?}"
                ));
            }
            if (face.verdict() == Verdict::Accepted) != expect.is_empty() {
                faults.push(format!("case {at}: the verdict is {:?}", face.verdict()));
            }
        }
        assert!(
            faults.is_empty(),
            "{} faults:\n{}",
            faults.len(),
            faults.join("\n")
        );
    }

    /// A facade that has an axiom of its own, which the project accepts, besides passing `Low` on whole.
    /// Its line over a cache has no text that states what it passes on (a module with an axiom has none),
    /// so a line that stood would say that it passes nothing on, and the second check, over the cache that the
    /// first one wrote, would accept what the first one refused. Each check, the first and the later ones, names
    /// `Low.a` and refuses.
    #[test]
    fn a_facade_with_an_axiom_of_its_own_lists_what_it_passes_on_in_every_check_over_a_cache() {
        let all = vec![
            low_with(Some("axiom pub a : Two\n")),
            (
                "Face",
                "pub use Low as L\n\naxiom pub ok : Type 0\n".to_string(),
            ),
        ];
        let room = super::axioms::Room::new("passed-on-own-axiom");
        let mut faults = Vec::new();
        for nth in 1..=3 {
            let checked = run_accepting(&all, &["Face"], Some(&room.0), &["Face.ok"]);
            let face = checked.module("Face").expect("reported");
            let listed = names(&face.rests_on);
            if !listed.iter().any(|a| a == "Low.a") {
                faults.push(format!("check {nth}: the facade lists {listed:?}"));
            }
            if face.verdict() != Verdict::RejectedUser {
                faults.push(format!("check {nth}: the verdict is {:?}", face.verdict()));
            }
            let said = crate::report::axioms_not_accepted_among(&checked.modules).join("\n");
            if !said.contains("Low.a") {
                faults.push(format!("check {nth}: Low.a is not among {said:?}"));
            }
        }
        assert!(
            faults.is_empty(),
            "{} faults:\n{}",
            faults.len(),
            faults.join("\n")
        );
    }

    /// The same for a facade that may not be left unread, as it has an axiom of its own: its line states what it passes
    /// on and nothing else. Over a cache, after `Low` or its public child has changed and was checked alone, the facade,
    /// and one that passes the facade on, list what a check from source lists, both loaded from their files.
    #[test]
    fn the_line_of_a_facade_with_an_axiom_of_its_own_is_never_older_than_what_it_passes_on() {
        let face = (
            "Face",
            "pub use Low as L\n\naxiom pub ok : Type 0\n".to_string(),
        );
        let outer = ("Outer", "pub use Face as F\n".to_string());
        let texts = |own: Option<&str>, child: &str| {
            vec![
                (
                    "Low",
                    format!("pub mod Sub\n\n{TWO}{}", own.unwrap_or_default()),
                ),
                ("Low.Sub", child.to_string()),
                face.clone(),
                outer.clone(),
            ]
        };
        let a = Some("axiom pub a : Two\n");
        let (free, s) = (
            "pub data U : Type 0 where\n  u : U\n",
            "axiom pub s : Type 0\n",
        );
        // (`Low`'s own and its child's, before and after)
        let cases = [
            ((None, free), (a, free)),
            ((a, free), (None, free)),
            ((None, free), (None, s)),
            ((None, s), (None, free)),
        ];
        let accepted = ["Face.ok"];
        let roots = ["Outer", "Face"];
        let mut faults = Vec::new();
        for (at, (before, after)) in cases.into_iter().enumerate() {
            let room = super::axioms::Room::new(&format!("passed-on-own-changed-{at}"));
            let old = texts(before.0, before.1);
            let new = texts(after.0, after.1);
            let _ = run_accepting(&old, &roots, Some(&room.0), &accepted);
            let _ = run_accepting(&old, &roots, Some(&room.0), &accepted);
            let _ = run_accepting(&new, &["Low", "Low.Sub"], Some(&room.0), &accepted);
            let fresh = run_accepting(&new, &roots, None, &accepted);
            for nth in 1..=3 {
                let last = run_accepting(&new, &roots, Some(&room.0), &accepted);
                for name in roots {
                    let of = |run: &LibraryChecked| {
                        let m = run.module(name).expect("reported");
                        (names(&m.rests_on), m.verdict())
                    };
                    let (got, want) = (of(&last), of(&fresh));
                    if got != want {
                        faults.push(format!(
                            "case {at}, check {nth}, {name}: {got:?}, not {want:?}"
                        ));
                    }
                    if !from_its_file(&last, name) {
                        faults.push(format!("case {at}, check {nth}: {name} was checked again"));
                    }
                }
            }
        }
        assert!(
            faults.is_empty(),
            "{} faults:\n{}",
            faults.len(),
            faults.join("\n")
        );
    }
}

/// The kernels compute `nat`, `char` and `string` themselves, by the extension's name and the operation's number. So another
/// program's extension under one of these names is not bound: its module could say that an operation means something else.
mod native_names {
    use crate::session::{CheckOptions, Checked, MemoryModules, check_with};
    use antt_terms::Error;
    use antt_terms::native::{
        ExtensionRef, Field, NativeExtension, NativeModule, NativeRegistry, Peeled, Produced,
        ScalarLiterals,
    };

    /// `nat` with a `+` of its own, which gives its left side.
    #[derive(Debug)]
    struct Left;

    const MODULE: &str = "pub data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\ninfixl 6 ◌+◌\npub ◌+◌ : ℕ → ℕ → ℕ\nm + n = m\n\n\
                      pub add_left : (m n : ℕ) → Id ℕ (m + n) m\nunfolding ◌+◌\nadd_left m n = refl\n";

    impl NativeExtension for Left {
        fn name(&self) -> &'static str {
            "nat"
        }
        fn summary(&self) -> &'static str {
            "another program's naturals"
        }
        fn scalar(&self) -> Option<&dyn ScalarLiterals> {
            Some(self)
        }
        fn module(&self) -> Option<NativeModule> {
            Some(NativeModule {
                name: "Prim.Native.Nat",
                source: MODULE,
            })
        }
    }

    impl ScalarLiterals for Left {
        fn sort(&self) -> &'static str {
            "Prim.Native.Nat.ℕ"
        }
        fn ops(&self) -> &'static [&'static str] {
            &["Prim.Native.Nat.◌+◌"]
        }
        fn shape(&self) -> &'static [&'static [Field]] {
            &[&[], &[Field::Own]]
        }
        fn witness(&self) -> Vec<u8> {
            Vec::new()
        }
        fn peel(&self, bytes: &[u8]) -> Peeled {
            let below = |n: &u8| Vec::from_iter((*n > 1).then_some(n - 1));
            Peeled {
                con: u32::from(!bytes.is_empty()),
                fields: bytes.iter().map(below).collect(),
            }
        }
        fn construct(&self, _: u32, fields: &[&[u8]]) -> Vec<u8> {
            (fields.iter())
                .map(|n| n.first().map_or(1, |n| n + 1))
                .collect()
        }
        fn is_canonical(&self, bytes: &[u8]) -> bool {
            matches!(bytes, [] | [1..=255])
        }
        fn print(&self, bytes: &[u8]) -> String {
            bytes.first().unwrap_or(&0).to_string()
        }
        fn parse(&self, text: &str) -> Option<Vec<u8>> {
            let n: u8 = text.parse().ok()?;
            Some(Vec::from_iter(Some(n).filter(|&n| n > 0)))
        }
        // (the sum, which the module above does not define)
        fn reduce(&self, _: usize, args: &[&[u8]]) -> Result<Produced, Error> {
            let sum = args.iter().map(|a| a.first().copied().unwrap_or(0)).sum();
            Ok(Produced::Lit(Vec::from_iter(
                Some(sum).filter(|&n: &u8| n > 0),
            )))
        }
    }

    static LEFT: [ExtensionRef; 1] = [&Left];

    #[test]
    fn another_program_s_extension_under_one_of_antt_s_names_is_refused() {
        // `1 + 2` is `1` by the module and `3` by the kernel's sum, so the two give `1 ≡ 3`.
        let text = "from Prim.Native.Nat use ℕ, ◌+◌, add_left\n\n\
                by_the_kernel : Id ℕ (1 + 2) 3\nby_the_kernel = refl\n\n\
                by_the_module : Id ℕ (1 + 2) 1\nby_the_module = add_left 1 2\n";
        let natives = NativeRegistry::new(&LEFT)
            .select("nat")
            .expect("the one extension");
        let c: Checked = super::with_large_stack(move |stack| {
            let options = CheckOptions {
                natives,
                ..CheckOptions::on(stack)
            };
            check_with(
                text,
                "L.Main",
                &mut MemoryModules(Default::default()),
                options,
            )
        });
        let both = c.stopped.is_none() && c.decls.iter().all(|d| d.errors.is_empty());
        assert!(!both, "two values for `1 + 2` were admitted");
        let said = c.stopped.map(|e| e.words().to_string()).unwrap_or_default();
        assert!(said.contains("as antt ships them"), "{said}");
    }
}
