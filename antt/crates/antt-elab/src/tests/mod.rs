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
