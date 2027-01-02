// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A checking session: a [`Globals`] driven from text. [`Session::load`] parses a file and
//! submits its definitions to the kernel in order, stopping at the first error.

use crate::ast::{Clause, Decl, Span};
use crate::lexer::{LineMap, blocks, check_characters, lex, line_col};
use crate::names::quoting;
use crate::parser::{Parser, error_span};
use crate::pool::{Checked, Pool, Schedule};
use crate::print::{Names, Printer};
use crate::refusal::Refusal;
use crate::scope::{Declared, DeclaredName, KnownCon, NameEnv, Scope};
use crate::{FrontError, FrontErrorKind};
use antt_terms::globals::{Checking, DefBody, ItemRef, PreparedItem, TaskCost};
use antt_terms::store::{ResourceLimitExceeded, catch_resource_limit};
use antt_terms::syntax::{ConRef, DataId, DefId, RecordId, SortRef, Tm, TmId};
use antt_terms::trust::TrustedAdmission;
use antt_terms::{Globals, StackBudget};

/// The β-normal form of a definition that has a body.
pub type Normalizes = fn(&Globals, DefId) -> Result<TmId, Refusal>;

/// What loading a file achieved.
#[derive(Debug)]
pub struct Outcome {
    /// Definitions admitted, in order.
    pub admitted: Vec<DefId>,
    /// Data declarations admitted, in order.
    pub datas: Vec<DataId>,
    /// Record declarations admitted, in order.
    pub records: Vec<RecordId>,
}

impl Outcome {
    /// Nothing at all was admitted.
    pub fn is_empty(&self) -> bool {
        self.admitted.is_empty() && self.datas.is_empty() && self.records.is_empty()
    }
}

/// One item of the file after Phase A of [`Session::load`]: prepared by the kernel, not yet
/// checked, with what reporting its verdict and recording its admission will need.
struct Prepared {
    id: ItemRef,
    /// The item's name (a data declaration's first sort): the `definition` of an error in it
    /// and its row in the timings.
    name: String,
    /// Where a kernel error that names no subterm points: the item's name in the source.
    name_span: (usize, usize),
    /// Source span of every term of a definition, for kernel errors that name a subterm (empty
    /// for declarations, whose errors point at the name).
    spans: std::collections::BTreeMap<TmId, Span>,
    /// The top-level names the item declares and where, recorded once it is admitted.
    sites: Vec<(String, Span)>,
    field_sites: Vec<Span>,
    /// How many resolved references had been collected once this item was prepared: if the
    /// kernel rejects it, later items' references are dropped — item by item, they would never
    /// have been resolved.
    refs_end: usize,
}

/// An item of a text with its names resolved, as it is handed to the kernel ([`Session::scoped`]).
pub enum Scoped {
    Def {
        id: DefId,
        name: String,
        levels: Vec<String>,
        ty: TmId,
        body: DefBody,
    },
    Data(DataId, antt_terms::data::DataSig),
    Record(RecordId, antt_terms::record::RecordSig),
}

/// Puts into words why the kernel refuses an item, of which it has given the kind alone ([`Session::wording`]).
pub type Words = fn(&Globals, &Scoped, antt_terms::ErrorKind) -> Option<antt_terms::Error>;

/// One body for [`Session::load_bodies`]: what its items' names begin with, how many it holds, and what a refusal calls it.
pub struct Body<'a> {
    pub bytes: &'a [u8],
    pub under: String,
    pub items: usize,
    pub called: &'a str,
}

#[cfg(test)]
thread_local! {
    /// For a test: what happens between a load's admission and its installing.
    pub(crate) static MEANWHILE: std::cell::Cell<Option<Box<dyn FnOnce()>>> = const { std::cell::Cell::new(None) };
}

/// One admitted item, in file order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Def(DefId),
    Data(DataId),
    Record(RecordId),
}

/// A checking session over the kernel table `G`: its own (`Globals`, the default), or a
/// `&mut Globals` lent by a caller that cannot move its table out.
pub struct Session<G = Globals> {
    globals: G,
    /// Everything admitted so far, in order (definitions and data declarations interleaved).
    items: Vec<Item>,
    /// Per-item admission cost of what was read from a text, in admission order (`antt check --timings`; bench/ notes).
    timings: Vec<Timing>,
    /// For the editor (`crate::ide`): every identifier occurrence the scopes resolved, and where
    /// each top-level name (definition, sort, constructor, record, field) is declared.
    refs: crate::scope::RefSink,
    sites: crate::hashed::TextMap<String, Span>,
    field_sites: Vec<Span>,
    /// The numbers of the last load's checking phase (`antt check --timings`).
    stats: LoadStats,
    /// The signature each data declaration of this session was prepared from, by id (the kernel
    /// keeps only what it derives from it; the binary form of a module, `crate::binary`, carries
    /// the signature itself) — declarations later rejected included, which nobody asks about.
    data_sigs: crate::hashed::Map<DataId, antt_terms::data::DataSig>,
    /// Whether [`Session::load_items`] takes a definition with no body ([`Session::taking_bodyless`]).
    bodyless: crate::binary::Bodyless,
    /// [`Session::numbering`]
    numbering: Option<crate::binary::Numbering>,
    /// What [`Session::scoped`] collects.
    scoped: Option<Vec<Scoped>>,
    /// [`Session::wording`]
    words: Option<Words>,
}

/// How the last [`Session::load`] went, in time: preparing the file (parse, scope, derive,
/// freeze — sequential), then checking it (`pool.rs`).
#[derive(Clone, Debug, Default)]
pub struct LoadStats {
    pub preparing: std::time::Duration,
    pub checking: crate::pool::Stats,
}

/// What admitting one item cost: wall-clock time of the kernel's CHECK (type and body check for a
/// definition; signature check and boundary typing for a data declaration, and with debug assertions also the
/// checks of what was derived, whose TIME is in here though their steps are not — its
/// derivation and the freezing of every item's block happen earlier, when the item is prepared,
/// and are not included) and what its trace
/// recorded — the items whose interfaces it read and the definitions whose bodies it looked
/// through (`docs/parallelism.md`), by name, in first-read order, each at most once per list. A
/// data declaration — a reference to any sort or constructor of a mutual block included — is
/// named by its first sort, the same string as that declaration's own `name`, so every listed
/// name is the `name` of an earlier item. The workload's dependency-graph measurements are
/// computed from these (`bench/workload/README.md`).
#[derive(Clone, Debug)]
pub struct Timing {
    pub name: String,
    pub item: Item,
    pub micros: u128,
    /// The steps the check's task took (`antt_terms::store::Limits::max_steps`): what the
    /// check cost in a unit that does not move with the machine, the load or the schedule.
    pub steps: u64,
    /// The most row bytes the check's value store held (`Stats::peak_bytes`).
    pub peak_store_bytes: u64,
    /// Each of the store's tables at that peak, in declaration order (`Tables::census`): where
    /// the check's memory went.
    pub store_census: Vec<antt_terms::store::TableCensus>,
    pub interfaces: Vec<String>,
    pub bodies: Vec<String>,
}

/// How Phase B of a load admits the prepared items ([`Session::load_on`] /
/// [`Session::load_trusted`]).
enum Admit<'p> {
    /// each item checked by the kernel, on `pool` under `schedule`
    Check { pool: &'p Pool, schedule: Schedule },
    /// each item admitted on trust, unchecked (`antt_terms::trust`)
    Trust(TrustedAdmission),
}

/// Phase B under a grant of trusted admission: every item admitted in file order on this thread
/// (each one's mentions are earlier items or already installed, so in that order everything an
/// item needs is published), none checked. `stack` is this thread's budget: the scope pass, the one
/// kernel pass such an item gets, recurses on the term's nesting and probes it. The fates are
/// shaped as the pool's: `Admitted` with no cost; `Rejected` for an item whose names are taken or
/// whose data signature nothing can be derived for; `Panicked` if admitting it panicked (caught
/// here as the pool catches a check's, so that the caller installs what precedes it before
/// re-raising it); everything after either `NotChecked`.
fn admit_on_trust(
    checking: Checking,
    items: Vec<PreparedItem>,
    grant: TrustedAdmission,
    stack: antt_terms::stack::StackBudget,
) -> (Checking, Vec<Checked>, crate::pool::Stats) {
    let mut fates: Vec<Checked> = Vec::with_capacity(items.len());
    {
        // the worker's arena is a scratch over the session's shared arena, dropped with this
        // block before the caller's finish_checking
        let mut worker = checking.worker(stack);
        let mut items = items.into_iter();
        for item in items.by_ref() {
            let t = std::time::Instant::now();
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                worker.admit_trusted(grant, item)
            }));
            match outcome {
                Ok(Ok(())) => fates.push(Checked::Admitted {
                    micros: t.elapsed().as_micros(),
                    cost: TaskCost::default(),
                }),
                Ok(Err(error)) => {
                    fates.push(Checked::Rejected {
                        // (only the scope pass ran, which shows no term)
                        error: Refusal::of_words(error),
                        unworded: false,
                        micros: t.elapsed().as_micros(),
                        cost: TaskCost::default(),
                    });
                    break;
                }
                Err(panic) => {
                    fates.push(Checked::Panicked(panic));
                    break;
                }
            }
        }
        fates.extend(items.map(|_| Checked::NotChecked));
    }
    let stats = crate::pool::Stats {
        threads: 1,
        available: 1,
        ..crate::pool::Stats::default()
    };
    (checking, fates, stats)
}

impl Session {
    /// A fresh session. The kernel's built-in prelude (`Fiber`, `IsContr`, `Equiv` —
    /// `docs/kernel/universe.md`) comes with the kernel's table, so those names resolve in every
    /// file and no file may redefine them; they are not among the session's [`Session::items`].
    /// Its tasks run under the kernel's default limits and probe `stack`, the budget of the thread
    /// that it is made and used on (`antt_terms::with_large_stack` hands it over): an item that
    /// recurses deeper is rejected with `ResourceLimit`, not a stack overflow. Panics if the arena cannot be reserved; to
    /// report that instead, call `Globals::try_with_limits`, then [`Session::with_globals`].
    ///
    /// It has no kernel, so it refuses every item: `antt_elab::session::kernel::core_session` makes a session that checks.
    pub fn on_stack(stack: antt_terms::StackBudget) -> Session {
        Session::with_globals(Globals::on(stack))
    }

    /// A fresh session over a kernel table the caller configured — [`Globals::with_limits`]
    /// for another memory budget or stack budget. Unless a kernel is behind the table ([`Globals::before`]), it refuses every item.
    ///
    /// # Panics
    /// If the table holds anything but the kernel's prelude.
    pub fn with_globals(globals: Globals) -> Session {
        assert!(
            globals.holds_only_prelude(),
            "Session::with_globals: the table must hold nothing but the kernel's prelude"
        );
        Session {
            globals,
            items: Vec::new(),
            timings: Vec::new(),
            refs: Default::default(),
            sites: Default::default(),
            field_sites: Vec::new(),
            stats: LoadStats::default(),
            data_sigs: Default::default(),
            bodyless: Default::default(),
            numbering: None,
            scoped: None,
            words: None,
        }
    }
}

/// The table a session holds as `G`. (Functions with the bound written out, so that this file
/// need not import the `Borrow` traits: with them in scope, `self.refs.borrow_mut()`, on an
/// `Rc<RefCell<…>>`, would resolve to the trait's method and not `RefCell`'s.)
fn table<G: std::borrow::Borrow<Globals>>(held: &G) -> &Globals {
    held.borrow()
}

fn table_mut<G: std::borrow::BorrowMut<Globals>>(held: &mut G) -> &mut Globals {
    held.borrow_mut()
}

impl<G: std::borrow::BorrowMut<Globals>> Session<G> {
    /// How the last load went, in time.
    pub fn stats(&self) -> &LoadStats {
        &self.stats
    }

    /// Every identifier occurrence resolved so far (`crate::scope::Ref`), in source order of
    /// resolution — including those of a declaration that was then rejected.
    pub fn refs(&self) -> Vec<crate::scope::Ref> {
        self.refs.borrow().clone()
    }

    /// Where the top-level name `name` is declared in the loaded text: its name at the head of
    /// its type signature, its `data`/`record` header, or its constructor line — a constructor
    /// by its sort, `X.c`, the one spelling that is unique (`docs/kernel/signatures.md`, "Names").
    pub fn site(&self, name: &str) -> Option<Span> {
        self.sites.get(name).copied()
    }

    /// Where record fields are declared (by position only: field names are per record).
    pub fn field_sites(&self) -> &[Span] {
        &self.field_sites
    }

    pub fn globals(&self) -> &Globals {
        table(&self.globals)
    }

    /// A session over a table that ALREADY holds items (the kernel's prelude and whatever an
    /// elaborator or earlier loads admitted): a text loaded into it resolves the names it does not
    /// declare against that table (`Globals::lookup`), so a module's core text can name the
    /// items of the modules before it. What [`Session::with_globals`] is for a fresh table.
    pub fn on_globals(globals: G) -> Session<G> {
        Session {
            globals,
            items: Vec::new(),
            timings: Vec::new(),
            refs: Default::default(),
            sites: Default::default(),
            field_sites: Vec::new(),
            stats: LoadStats::default(),
            data_sigs: Default::default(),
            bodyless: Default::default(),
            numbering: None,
            scoped: None,
            words: None,
        }
    }

    /// This session with `words` for the refusals of a text's items. What it finds is told in place of the kind alone.
    #[must_use]
    pub fn wording(mut self, words: Words) -> Session<G> {
        self.words = Some(words);
        self
    }

    /// This session with its binary loads ([`Session::load_items`], [`Session::load_items_trusted`])
    /// told what to do with a definition that has no body: refused unless this says otherwise.
    #[must_use]
    pub fn taking_bodyless(mut self, bodyless: crate::binary::Bodyless) -> Session<G> {
        self.bodyless = bodyless;
        self
    }

    /// This session with each of its binary loads ([`Session::load_items`], [`Session::load_items_trusted`]) told which numbers the
    /// definitions that it prepares get. Unless this is called they get the number that the kernel's table was last given.
    #[must_use]
    pub fn numbering(mut self, numbering: crate::binary::Numbering) -> Session<G> {
        self.numbering = Some(numbering);
        self
    }

    /// The table (or the `&mut` to it) back, with everything this session admitted in it.
    pub fn into_globals(self) -> G {
        self.globals
    }

    /// Everything admitted so far, in file order.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Per-item admission cost of what was read from a text, in file order.
    pub fn timings(&self) -> &[Timing] {
        &self.timings
    }

    fn note_timing(&mut self, name: &str, item: Item, micros: u128, cost: TaskCost) {
        use antt_terms::trace::ReadKind;
        let trace = match item {
            Item::Def(d) => table(&self.globals).def(d).map(|x| &x.trace),
            Item::Data(d) => table(&self.globals).data(d).map(|x| &x.trace),
            Item::Record(r) => table(&self.globals).record(r).map(|x| &x.trace),
        };
        let (mut interfaces, mut bodies) = (Vec::new(), Vec::new());
        for r in trace.into_iter().flat_map(|t| &t.reads) {
            let dep = table(&self.globals).items().name_of(r.item());
            let dep = dep.expect("what was read is held").to_string();
            let def = |d| table(&self.globals).def(d).map(|it| it.body);
            let symbol =
                matches!(r.item(), ItemRef::Def(d) if matches!(def(d), Some(DefBody::Symbol(_))));
            match r.kind {
                ReadKind::Interface => interfaces.push(dep),
                ReadKind::Body if symbol => {}
                ReadKind::Body => bodies.push(dep),
                // (the ordinary read of the same item is recorded beside it; a rank is neither)
                ReadKind::Answer | ReadKind::Rank => {}
            }
        }
        self.timings.push(Timing {
            name: name.to_string(),
            item,
            micros,
            steps: cost.steps,
            peak_store_bytes: cost.peak_store_bytes,
            store_census: cost.store_census,
            interfaces,
            bodies,
        });
    }

    /// The whole session printed back as a file in the text format (what the round-trip test
    /// and `antt print` of a core file use). `stack` is the calling thread's budget ([`print_def_term`]).
    /// `Err` with `ResourceLimit` names the first item that nests deeper than `stack` can follow.
    pub fn print_all(&self, stack: StackBudget) -> Result<String, Refusal> {
        let items: Vec<ItemRef> = (self.items.iter())
            .map(|item| match *item {
                Item::Def(d) => ItemRef::Def(d),
                Item::Data(d) => ItemRef::Data(d),
                Item::Record(r) => ItemRef::Record(r),
            })
            .collect();
        // (no bound: an item read from a text is no larger as a tree than that text)
        print_items_of_at_most(table(&self.globals), &items, stack, u64::MAX)
    }

    /// Parse `src` and admit its definitions in order. On error nothing later is attempted; what
    /// was admitted before the error stays admitted.
    ///
    /// Two phases (`docs/parallelism.md`, stage two): first every item of the file is parsed,
    /// scoped against the names declared before it, and PREPARED — its terms built and frozen into
    /// its block, its kernel id fixed, a data declaration's sorts, constructors and eliminators
    /// derived — without anything being checked; then the prepared items are checked and
    /// published in file order. A text with a forbidden character anywhere in it, or with a token
    /// before its first declaration, is refused before any of that. Otherwise the outcome, the
    /// error, the refs and sites collected and what ends up admitted are exactly what admitting
    /// item by item would give: preparing stops
    /// at the first item that cannot be prepared (a parse or scope error, a duplicate name),
    /// checking stops at the first item the kernel rejects, and the earlier of the two in the file
    /// is the error — an item the kernel rejects precedes any item that could not be prepared,
    /// since only items before that one are submitted.
    pub fn load(&mut self, src: &str) -> Result<Outcome, FrontError> {
        self.load_on(src, &Pool::new(0), Schedule::Fifo)
    }

    /// [`Session::load`] with the checking phase run on `pool`'s threads as well as this one,
    /// under `schedule` (`pool.rs`): items starting as soon as everything they mention is
    /// admitted. The outcome, the error, the refs and the resulting table are the same for every
    /// pool and schedule. The pool may be shared with other sessions; their loads take turns.
    pub fn load_on(
        &mut self,
        src: &str,
        pool: &Pool,
        schedule: Schedule,
    ) -> Result<Outcome, FrontError> {
        self.load_guarded(src, Admit::Check { pool, schedule })
    }

    /// [`Session::load`] with every prepared item ADMITTED ON TRUST instead of checked
    /// (`antt_terms::trust`; `grant` is the user's grant of it): Phase A as always — the whole
    /// text parsed, scoped and prepared, so a text that does not read back admits nothing — then
    /// each item installed in file order with no CHECK task — its names still required to be
    /// free, the kernel's scope pass run over its terms (in a task whose cost is not reported),
    /// nothing typed. The outcome and the resulting table are those [`Session::load`] gives for a text
    /// whose every item the kernel admits; the timings record no steps. The text-format twin of
    /// [`Session::load_items_trusted`], which is what antt-elab's artifact loader uses for a file
    /// of the cache; this one is exercised by the crate's tests of the
    /// trusted door.
    pub fn load_trusted(
        &mut self,
        src: &str,
        grant: TrustedAdmission,
    ) -> Result<Outcome, FrontError> {
        self.load_guarded(src, Admit::Trust(grant))
    }

    /// The signature data declaration `x` of this session was prepared from (by a text load or
    /// [`Session::load_items`]); `None` for an id this session did not prepare.
    pub fn data_sig(&self, x: DataId) -> Option<&antt_terms::data::DataSig> {
        self.data_sigs.get(&x)
    }

    /// Load a module's items from their BINARY form (`crate::binary` — what a checked-module
    /// artifact's body holds) instead of from text: every item decoded and prepared in file
    /// order (names interned, references resolved in this session's tables, terms rebuilt in the
    /// arena, data declarations derived by the kernel), then checked on `pool` under `schedule`
    /// and installed as [`Session::load_on`] checks and installs a text's items.
    /// The body goes in
    /// WHOLE OR NOT AT ALL (there is no prefix of a record or of a module's file worth keeping —
    /// unlike a text, whose items before an error are admitted), but for one case: if another hand takes a name while the
    /// items are installed, those before it stay, and [`Session::items`] lists them. One that does not wholly decode
    /// is a `Parse` error naming the byte, or a `ResourceLimit` one if its names take more room than they may;
    /// an item the kernel rejects is its error, with no position (there is no text). No refs, sites or timings' positions are recorded.
    ///
    /// `under`: what every item's name must begin with (`crate::binary::decode`; `""` for any name).
    pub fn load_items(
        &mut self,
        bytes: &[u8],
        under: &str,
        pool: &Pool,
        schedule: Schedule,
    ) -> Result<Outcome, FrontError> {
        self.load_items_guarded(bytes, under, Admit::Check { pool, schedule })
    }

    /// [`Session::load_items`] of one body or more, none of which names an item of another, so that the pool checks them side by side: all go in, or none.
    pub fn load_bodies(&mut self, bodies: &[Body<'_>], pool: &Pool) -> Result<Outcome, FrontError> {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let globals = table_mut(&mut self.globals);
            let mut each = bodies.iter().map(|it| {
                let read =
                    crate::binary::decode(it.bytes, globals, &it.under, &self.bodyless, None);
                let read = read.and_then(|read| match read.items.len() == it.items {
                    true => Ok(read),
                    false => Err(crate::binary::DecodeError {
                        offset: 0,
                        message: format!(
                            "its head announces {} items, and its body holds {}",
                            it.items,
                            read.items.len()
                        ),
                        at_a_limit: false,
                    }),
                });
                read.map_err(|e| crate::binary::DecodeError {
                    message: format!("{}: {}", it.called, e.message),
                    ..e
                })
            });
            let first = each.next().expect("one body");
            let all = each.fold(first, |all, more| {
                let (mut all, more) = (all?, more?);
                all.items.extend(more.items);
                all.names.extend(more.names);
                all.data_sigs.extend(more.data_sigs);
                Ok(all)
            });
            let schedule = Schedule::Fifo;
            self.admit_decoded(all, Admit::Check { pool, schedule })
        }));
        self.release_prepared(result)
    }

    /// [`Session::load_items`] with every item ADMITTED ON TRUST instead of checked, as
    /// [`Session::load_trusted`] is to [`Session::load`]: for antt-elab's artifact loader and its
    /// record installer (`Elaborating::install`), which take so what the cache holds, and
    /// nothing else.
    pub fn load_items_trusted(
        &mut self,
        bytes: &[u8],
        under: &str,
        grant: TrustedAdmission,
    ) -> Result<Outcome, FrontError> {
        self.load_items_guarded(bytes, under, Admit::Trust(grant))
    }

    /// [`Session::load_items_trusted`] of some items of a body and not all (`crate::binary::Opened::decode`, which says what `which` and
    /// `after` are): as whole as there.
    pub fn load_some_items_trusted(
        &mut self,
        body: &mut crate::binary::Opened,
        which: &[(usize, u128, crate::binary::Part)],
        after: u128,
        under: &str,
        grant: TrustedAdmission,
    ) -> Result<Outcome, FrontError> {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let bodyless = self.bodyless.clone();
            let globals = table_mut(&mut self.globals);
            let decoded = body.decode(globals, which, after, under, &bodyless);
            let outcome = self.admit_decoded(decoded, Admit::Trust(grant));
            if outcome.is_err() {
                body.forget_the_latest();
            }
            outcome
        }));
        self.release_prepared(result)
    }

    fn load_items_guarded(
        &mut self,
        bytes: &[u8],
        under: &str,
        admit: Admit<'_>,
    ) -> Result<Outcome, FrontError> {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.load_items_inner(bytes, under, admit)
        }));
        self.release_prepared(result)
    }

    /// The end of a guarded load: release whatever it prepared and did not submit, then hand on
    /// its outcome, a caught panic re-raised. The kernel refuses the release while a load is
    /// still being checked. After a panic that can be so, because a helper thread may still hold
    /// the load. The panic being re-raised is then what the caller must see, so the release is
    /// not attempted (the ids stay taken; the caller should drop the session).
    fn release_prepared<R>(&mut self, result: std::thread::Result<R>) -> R {
        let globals = table_mut(&mut self.globals);
        match result {
            Err(panic) => {
                if !globals.load_in_flight() {
                    globals.abandon_prepared();
                }
                std::panic::resume_unwind(panic)
            }
            Ok(r) => {
                globals.abandon_prepared();
                r
            }
        }
    }

    fn load_items_inner(
        &mut self,
        bytes: &[u8],
        under: &str,
        admit: Admit<'_>,
    ) -> Result<Outcome, FrontError> {
        let t_prepare = std::time::Instant::now();
        let (bodyless, numbering) = (self.bodyless.clone(), self.numbering);
        let globals = table_mut(&mut self.globals);
        let decoded = crate::binary::decode(bytes, globals, under, &bodyless, numbering);
        self.stats.preparing = t_prepare.elapsed();
        self.admit_decoded(decoded, admit)
    }

    /// The rest of a binary load: what was decoded and prepared is admitted, or the refusal is worded.
    fn admit_decoded(
        &mut self,
        decoded: Result<crate::binary::Decoded, crate::binary::DecodeError>,
        admit: Admit<'_>,
    ) -> Result<Outcome, FrontError> {
        let decoded = match decoded {
            Ok(d) => d,
            Err(e) => {
                // whatever was half-built is dead scratch; the prepared items' ids are spent
                // by the caller's `release_prepared`
                table_mut(&mut self.globals).discard_open_terms();
                return Err(FrontError {
                    kind: match e.at_a_limit {
                        true => FrontErrorKind::ResourceLimit,
                        false => FrontErrorKind::Parse,
                    },
                    message: format!("the module's binary form does not read back: {e}"),
                    pos: None,
                    span: None,
                    definition: None,
                    limit: None,
                });
            }
        };
        let refs_end = self.refs.borrow().len();
        let prepared: Vec<Prepared> = decoded
            .items
            .iter()
            .zip(decoded.names)
            .map(|(item, name)| Prepared {
                id: item.item(),
                name,
                name_span: (0, 0),
                spans: Default::default(),
                sites: Vec::new(),
                field_sites: Vec::new(),
                refs_end,
            })
            .collect();
        let outcome = self.admit_prepared(None, decoded.items, prepared, admit)?;
        self.data_sigs.extend(decoded.data_sigs);
        Ok(outcome)
    }

    /// Reads a text and resolves its names, admits nothing, and shows `look` the items up to the first that could not be read, with that error.
    pub fn scoped<R>(
        &mut self,
        src: &str,
        look: impl FnOnce(&Globals, &[Scoped], Option<FrontError>) -> R,
    ) -> R {
        self.scoped = Some(Vec::new());
        // (guarded as `load_guarded` is)
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (mut declared, mut items, mut prepared) = (Declared::default(), vec![], vec![]);
            let halted = (self.prepare_all(src, &mut declared, &mut items, &mut prepared)).err();
            let seen = self.scoped.take().unwrap_or_default();
            look(table(&self.globals), &seen, halted)
        }));
        self.scoped = None;
        self.release_prepared(result)
    }

    fn saw(&mut self, id: DefId, name: &str, levels: &[String], ty: TmId, body: DefBody) {
        if let Some(seen) = &mut self.scoped {
            seen.push(Scoped::Def {
                id,
                name: name.into(),
                levels: levels.into(),
                ty,
                body,
            });
        }
    }

    fn load_guarded(&mut self, src: &str, admit: Admit<'_>) -> Result<Outcome, FrontError> {
        // however loading ends — including a panic out of the kernel, re-raised here — no
        // prepared-but-unsubmitted item may leave the kernel's id counters ahead of its tables
        // (but for one corner: a panic with a helper thread still holding the load; see
        // `release_prepared`)
        let result =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.load_inner(src, admit)));
        self.release_prepared(result)
    }

    fn load_inner(&mut self, src: &str, admit: Admit<'_>) -> Result<Outcome, FrontError> {
        // ---- Phase A: parse, scope, prepare — the whole file, nothing checked ----
        let t_prepare = std::time::Instant::now();
        let mut declared = Declared::default();
        let mut kernel_items: Vec<PreparedItem> = Vec::new();
        let mut prepared: Vec<Prepared> = Vec::new();
        self.scoped = self.words.map(|_| Vec::new());
        let halted: Option<FrontError> = self
            .prepare_all(src, &mut declared, &mut kernel_items, &mut prepared)
            .err();
        self.stats.preparing = t_prepare.elapsed();
        let outcome = self.admit_prepared(Some(src), kernel_items, prepared, admit)?;
        match halted {
            Some(e) => Err(e),
            None => Ok(outcome),
        }
    }

    /// Phase B of a load: check every prepared item (pool.rs) — or, under a grant of trusted
    /// admission, admit each in file order unchecked — then install them in file order and
    /// build the sequential outcome. `src` is the text the items were read from, for the
    /// position of a kernel error; `None` for items that came from a module's binary form
    /// ([`Session::load_items`]), whose errors name the item only and no flag, and of which
    /// nothing is installed unless every item was admitted, and then all up to a name that another hand has taken.
    fn admit_prepared(
        &mut self,
        src: Option<&str>,
        kernel_items: Vec<PreparedItem>,
        prepared: Vec<Prepared>,
        admit: Admit<'_>,
    ) -> Result<Outcome, FrontError> {
        let (refs, scoped): (Vec<&PreparedItem>, _) =
            (kernel_items.iter().collect(), self.scoped.take());
        let checking = table_mut(&mut self.globals).begin_checking(&refs);
        // this thread checks items too: under the stack budget the session was opened with
        let stack = table(&self.globals).limits().stack;
        let (checking, mut checked, stats) = match admit {
            Admit::Check { pool, schedule } => {
                crate::pool::run(pool, checking, kernel_items, schedule, stack)
            }
            Admit::Trust(grant) => admit_on_trust(checking, kernel_items, grant, stack),
        };
        let whole =
            src.is_some() || (checked.iter()).all(|c| matches!(c, Checked::Admitted { .. }));
        #[cfg(test)]
        MEANWHILE.take().into_iter().for_each(|it| it());
        // (a load that is dropped installs nothing; the caller's `release_prepared` spends its ids)
        let installed = whole.then(|| table_mut(&mut self.globals).finish_checking(checking));
        self.stats.checking = stats;

        // ---- the outcome: the sequential one — items count up to the first not admitted ----
        let mut outcome = Outcome {
            admitted: Vec::new(),
            datas: Vec::new(),
            records: Vec::new(),
        };
        // With helpers, items past the file's first rejection may have been checked too (they
        // were ready before it failed). Their verdicts do not count — the load's outcome is the
        // sequential one — but a kernel PANIC among them is a kernel bug all the same: surfaced
        // in debug builds, so that the tests and the oracle see what a parallel run found, while
        // a release build reports the file's real first error as the sequential checker would.
        if cfg!(debug_assertions) {
            let rejected = checked
                .iter()
                .position(|c| matches!(c, Checked::Rejected { .. }));
            let panicked = checked
                .iter()
                .position(|c| matches!(c, Checked::Panicked(_)));
            if let (Some(r), Some(p)) = (rejected, panicked)
                && p > r
                && let Checked::Panicked(payload) =
                    std::mem::replace(&mut checked[p], Checked::NotChecked)
            {
                std::panic::resume_unwind(payload);
            }
        }
        for (k, (item, fate)) in prepared.into_iter().zip(checked).enumerate() {
            match fate {
                Checked::Admitted { .. } if !whole => {}
                // (what came before it stays, and is listed)
                Checked::Admitted { .. } if src.is_none() && installed == Some(k) => {
                    return Err(FrontError {
                        kind: FrontErrorKind::Kernel(antt_terms::ErrorKind::DuplicateDefinition),
                        message: "another hand took one of its names as it came in".into(),
                        pos: None,
                        span: None,
                        definition: Some(item.name),
                        limit: None,
                    });
                }
                Checked::Admitted { micros, cost } => {
                    assert!(
                        installed.is_some_and(|n| k < n),
                        "an item is reported admitted that the kernel did not install"
                    );
                    let admitted = match item.id {
                        ItemRef::Def(d) => {
                            outcome.admitted.push(d);
                            Item::Def(d)
                        }
                        ItemRef::Data(d) => {
                            outcome.datas.push(d);
                            Item::Data(d)
                        }
                        ItemRef::Record(r) => {
                            outcome.records.push(r);
                            Item::Record(r)
                        }
                    };
                    if src.is_some() {
                        self.note_timing(&item.name, admitted, micros, cost);
                    }
                    for (n, s) in item.sites {
                        self.sites.insert(n, s);
                    }
                    self.field_sites.extend(item.field_sites);
                    self.items.push(admitted);
                }
                Checked::Rejected {
                    error: e, unworded, ..
                } => {
                    assert!(
                        installed.is_none_or(|n| k == n),
                        "the first rejected item is not where the kernel stopped installing"
                    );
                    let g = table(&self.globals);
                    let asked = (self.words.zip(scoped)).filter(|_| unworded);
                    let worded = asked.and_then(|(words, all)| words(g, &all[k], e.kind));
                    let e = worded.map_or(e, |it| Refusal::of(it, g.showing()));
                    // Point at the offending subterm when the kernel names one the item's spans
                    // know (a handle of the prepared term, not of the check's read-back), else
                    // at the item's name.
                    let at = e
                        .term
                        .and_then(|t| item.spans.get(&t))
                        .map_or(item.name_span, |s| (s.start, s.end));
                    // nothing after this item was ever looked at: its references were not resolved
                    self.refs.borrow_mut().truncate(item.refs_end);
                    return Err(FrontError {
                        kind: FrontErrorKind::Kernel(e.kind),
                        limit: e.limit,
                        // (Only antt's own programs check a core text, so a refusal there may name their flag. Items in binary form are also
                        // loaded by programs that link antt-elab, which have no such flag.)
                        message: match src {
                            Some(_) => e.for_the_command(),
                            None => e.message,
                        },
                        pos: src.map(|src| line_col(src, at.0)),
                        span: src.map(|_| at),
                        definition: Some(item.name),
                    });
                }
                Checked::Panicked(panic) => {
                    // the kernel panicked on this item, and on nothing before it: the panic a
                    // sequential load would have died of
                    std::panic::resume_unwind(panic)
                }
                Checked::NotChecked => {
                    unreachable!("an item before the first failure was not checked")
                }
            }
        }
        Ok(outcome)
    }

    /// Phase A of [`Session::load`]: prepare every item of `src` in file order into `prepared`,
    /// registering its names in `declared`, until the end of the file or the first item that
    /// cannot be prepared — whose error is returned (the items before it stay prepared). A
    /// forbidden character anywhere in `src`, or a token before its first declaration, is an error
    /// with nothing prepared.
    fn prepare_all(
        &mut self,
        src: &str,
        declared: &mut Declared,
        kernel_items: &mut Vec<PreparedItem>,
        prepared: &mut Vec<Prepared>,
    ) -> Result<(), FrontError> {
        // first, so that a text with a forbidden character anywhere in it admits nothing
        check_characters(src)?;
        let mut pending: Option<(String, Vec<String>, crate::ast::Raw, Span)> = None;
        // the parser's descent is probed against the budget of the thread this session runs on
        let stack = table(&self.globals).limits().stack;
        let parse_err = |off: usize, message: String| {
            let (off, end) = error_span(src, src.len(), off);
            FrontError {
                kind: FrontErrorKind::Parse,
                message,
                pos: Some(line_col(src, off)),
                span: Some((off, end)),
                definition: None,
                limit: None,
            }
        };
        let lines = LineMap::new(src);
        // the kernel's duplicate-name verdict, given here — before anything is submitted — in
        // the kernel's words and at the place its own rejection would have been reported
        let refused = |e: antt_terms::Error, at: Span, definition: &str| FrontError {
            kind: FrontErrorKind::Kernel(e.kind),
            limit: e.limit,
            message: Refusal::of_words(e).message,
            pos: Some(line_col(src, at.start)),
            span: Some((at.start, at.end)),
            definition: Some(definition.to_owned()),
        };
        let blocks = blocks(src);
        // Before the first declaration stand comments and blank lines. A token there is on an
        // indented line, or behind a comment that opens its line: it belongs to no declaration,
        // and passing over it would leave text that reads as checked and is not.
        let first = blocks.first().map_or(src.len(), |b| b.0);
        if let Some((_, at)) = lex(src, 0, first)?.first() {
            return Err(FrontError {
                span: Some((at.start, at.end)),
                ..parse_err(
                    at.start,
                    "this belongs to no declaration: a declaration starts at the beginning of a line, with no space or comment before it".into(),
                )
            });
        }
        for (start, text) in blocks {
            match Parser::clause(src, &lines, start, start + text.len(), stack)? {
                Clause::Data(dc) => {
                    if let Some((prev, _, _, pspan)) = &pending {
                        return Err(parse_err(
                            pspan.start,
                            format!(
                                "the type signature of `{prev}` must be followed by its definition `{prev} = …`"
                            ),
                        ));
                    }
                    let (dname, dspan) = dc.names[0].clone();
                    let env = NameEnv {
                        globals: table(&self.globals),
                        declared,
                    };
                    // names first, on the raw names — the kernel's rule and words
                    // (`DataSig::first_unavailable_of`; `docs/kernel/signatures.md` "Names"): sorts
                    // unique among all names, a constructor neither another name of this
                    // declaration nor a definition's, sort's or record's. Decided before any
                    // constructor type is read, so the verdict depends on no later mention and no
                    // refused name is ever in scope while the types are resolved; reported at the
                    // offending occurrence.
                    {
                        let sorts: Vec<&str> = dc.names.iter().map(|(n, _)| n.as_str()).collect();
                        let cons: Vec<&str> = dc.cons.iter().map(|(n, _, _)| n.as_str()).collect();
                        if let Some(clash) = antt_terms::data::DataSig::first_unavailable_of(
                            &sorts,
                            &cons,
                            |n| env.taken(n),
                            |n| env.taken_for_con(n),
                        ) {
                            let (n, twice) = match clash {
                                antt_terms::data::NameClash::Taken(n) => (n, false),
                                antt_terms::data::NameClash::Twice(n) => (n, true),
                            };
                            // the occurrence refused: a taken name's first, a repeated name's second
                            let at = dc
                                .names
                                .iter()
                                .map(|(m, s)| (m, s))
                                .chain(dc.cons.iter().map(|(m, s, _)| (m, s)))
                                .filter(|(m, _)| m.as_str() == n)
                                .nth(usize::from(twice))
                                .map_or(dspan, |(_, s)| *s);
                            let e =
                                antt_terms::data::DataSig::name_error(clash, |n| env.duplicate(n));
                            return Err(refused(e, at, &dname));
                        }
                    }
                    let sig = crate::data::build_sig(src, env, &dc, Some(&self.refs)).map_err(
                        |mut e| {
                            e.definition.get_or_insert_with(|| dname.clone());
                            e
                        },
                    )?;
                    let p = table_mut(&mut self.globals).prepare_data(sig.clone());
                    let id = p.id();
                    if let Some(seen) = &mut self.scoped {
                        seen.push(Scoped::Data(id, sig.clone()));
                    }
                    self.data_sigs.insert(id, sig);
                    for (s, sort) in p.sig().sorts.iter().enumerate() {
                        let sr = SortRef {
                            data: id,
                            sort: s as u32,
                        };
                        declared.insert(&sort.name, DeclaredName::Sort(sr));
                    }
                    let mut sites: Vec<(String, Span)> = dc.names.clone();
                    for (c, (con, (_, cspan, _))) in p.sig().cons.iter().zip(&dc.cons).enumerate() {
                        let known = KnownCon {
                            name: con.name.as_str().into(),
                            cref: ConRef {
                                data: id,
                                con: c as u32,
                            },
                            arity: con.dims.is_empty().then_some(con.fields.len()),
                            sort: SortRef {
                                data: id,
                                sort: con.sort,
                            },
                            sort_name: p.sig().sorts[con.sort as usize].name.as_str().into(),
                            decl_name: p.sig().sorts[0].name.as_str().into(),
                        };
                        // the editor knows a constructor by its sort, `X.c`: unique where the
                        // bare name is not
                        sites.push((known.qualified(), *cspan));
                        declared.insert_con(&con.name, known);
                    }
                    kernel_items.push(PreparedItem::Data(p));
                    prepared.push(Prepared {
                        id: ItemRef::Data(id),
                        name: dname,
                        name_span: (dspan.start, dspan.end),
                        spans: Default::default(),
                        sites,
                        field_sites: Vec::new(),
                        refs_end: self.refs.borrow().len(),
                    });
                }
                Clause::Record(dc) => {
                    if let Some((prev, _, _, pspan)) = &pending {
                        return Err(parse_err(
                            pspan.start,
                            format!(
                                "the type signature of `{prev}` must be followed by its definition `{prev} = …`"
                            ),
                        ));
                    }
                    let (rname, rspan) = dc.names[0].clone();
                    let env = NameEnv {
                        globals: table(&self.globals),
                        declared,
                    };
                    let sig = crate::data::build_record_sig(src, env, &dc, Some(&self.refs))
                        .map_err(|mut e| {
                            e.definition.get_or_insert_with(|| rname.clone());
                            e
                        })?;
                    if env.taken(&sig.name) {
                        return Err(refused(env.duplicate(&sig.name), rspan, &rname));
                    }
                    let p = table_mut(&mut self.globals).prepare_record(&sig);
                    let id = p.id();
                    if let Some(seen) = &mut self.scoped {
                        seen.push(Scoped::Record(id, sig));
                    }
                    declared.insert(&rname, DeclaredName::Record(id));
                    kernel_items.push(PreparedItem::Record(p));
                    prepared.push(Prepared {
                        id: ItemRef::Record(id),
                        name: rname.clone(),
                        name_span: (rspan.start, rspan.end),
                        spans: Default::default(),
                        sites: vec![(rname, rspan)],
                        field_sites: dc.cons.iter().map(|(_, s, _)| *s).collect(),
                        refs_end: self.refs.borrow().len(),
                    });
                }
                Clause::Sig {
                    name,
                    level_params,
                    ty,
                    span,
                } => {
                    if let Some((prev, _, _, pspan)) = &pending {
                        return Err(parse_err(
                            pspan.start,
                            format!(
                                "the type signature of `{prev}` must be followed by its definition `{prev} = …`"
                            ),
                        ));
                    }
                    pending = Some((name, level_params, ty, span));
                }
                clause @ (Clause::Sealed { .. } | Clause::Axiom { .. }) => {
                    let axiom = matches!(clause, Clause::Axiom { .. });
                    let (Clause::Sealed {
                        name,
                        name_span,
                        level_params,
                        ty,
                    }
                    | Clause::Axiom {
                        name,
                        name_span,
                        level_params,
                        ty,
                    }) = clause
                    else {
                        unreachable!("the arm's pattern")
                    };
                    if let Some((prev, _, _, pspan)) = &pending {
                        return Err(parse_err(
                            pspan.start,
                            format!(
                                "the type signature of `{prev}` must be followed by its definition `{prev} = …`"
                            ),
                        ));
                    }
                    let env = NameEnv {
                        globals: table(&self.globals),
                        declared,
                    };
                    let (ty, spans) = {
                        let mut scope =
                            Scope::new(src, env, level_params.clone()).with_refs(Some(&self.refs));
                        let ty = scope.term(&ty).map_err(|mut e| {
                            e.definition = Some(name.clone());
                            e
                        })?;
                        (ty, scope.into_spans())
                    };
                    if env.taken(&name) {
                        return Err(refused(env.duplicate(&name), name_span, &name));
                    }
                    let names: Vec<&str> = level_params.iter().map(String::as_str).collect();
                    let table = table_mut(&mut self.globals);
                    let p = match axiom {
                        true => table.prepare_assumed_definition(&name, &names, ty),
                        false => table.prepare_sealed_definition(&name, &names, ty),
                    };
                    let id = p.id();
                    let body = [DefBody::Sealed, DefBody::Assumed][usize::from(axiom)];
                    self.saw(id, &name, &level_params, ty, body);
                    declared.insert(&name, DeclaredName::Def(id));
                    kernel_items.push(PreparedItem::Def(p));
                    prepared.push(Prepared {
                        id: ItemRef::Def(id),
                        name: name.clone(),
                        name_span: (name_span.start, name_span.end),
                        spans,
                        sites: vec![(name, name_span)],
                        field_sites: Vec::new(),
                        refs_end: self.refs.borrow().len(),
                    });
                }
                Clause::Symbol {
                    name,
                    name_span,
                    bound,
                } => {
                    if let Some((prev, _, _, pspan)) = &pending {
                        return Err(parse_err(
                            pspan.start,
                            format!(
                                "the type signature of `{prev}` must be followed by its definition `{prev} = …`"
                            ),
                        ));
                    }
                    let env = NameEnv {
                        globals: table(&self.globals),
                        declared,
                    };
                    let (bound, spans) = {
                        let mut scope =
                            Scope::new(src, env, Vec::new()).with_refs(Some(&self.refs));
                        let bound = match &bound {
                            Some(bound) => scope.term(bound).map_err(|mut e| {
                                e.definition = Some(name.clone());
                                e
                            })?,
                            None => table(&self.globals).terms().add(Tm::CofTop),
                        };
                        (bound, scope.into_spans())
                    };
                    if env.taken(&name) {
                        return Err(refused(env.duplicate(&name), name_span, &name));
                    }
                    let ty = (self.scoped.is_some())
                        .then(|| table(&self.globals).terms().add(Tm::CofType));
                    let p = table_mut(&mut self.globals).prepare_symbol(&name, bound);
                    let id = p.id();
                    if let Some(ty) = ty {
                        self.saw(id, &name, &[], ty, DefBody::Symbol(bound));
                    }
                    declared.insert(&name, DeclaredName::Def(id));
                    kernel_items.push(PreparedItem::Def(p));
                    prepared.push(Prepared {
                        id: ItemRef::Def(id),
                        name: name.clone(),
                        name_span: (name_span.start, name_span.end),
                        spans,
                        sites: vec![(name, name_span)],
                        field_sites: Vec::new(),
                        refs_end: self.refs.borrow().len(),
                    });
                }
                Clause::Def { name, body, span } => match pending.take() {
                    Some((sig_name, level_params, ty, sig_span)) if sig_name == name => {
                        // the clause head `name = …` refers to the name being defined
                        self.refs.borrow_mut().push(crate::scope::Ref {
                            span: Span {
                                start: span.start,
                                end: span.start + name.len(),
                            },
                            kind: crate::scope::RefKind::Def,
                            target: Some(name.clone()),
                        });
                        let decl = Decl {
                            name,
                            level_params,
                            ty,
                            body,
                            span: Span {
                                start: sig_span.start,
                                end: span.end,
                            },
                        };
                        let name_span = Span {
                            start: decl.span.start,
                            end: decl.span.start + decl.name.len(),
                        };
                        let in_decl = |mut e: FrontError| {
                            e.definition = Some(decl.name.clone());
                            e
                        };
                        let env = NameEnv {
                            globals: table(&self.globals),
                            declared,
                        };
                        let (ty, body, spans) = {
                            let mut scope = Scope::new(src, env, decl.level_params.clone())
                                .with_refs(Some(&self.refs));
                            let ty = scope.term(&decl.ty).map_err(in_decl)?;
                            let body = scope.term(&decl.body).map_err(in_decl)?;
                            (ty, body, scope.into_spans())
                        };
                        if env.taken(&decl.name) {
                            return Err(refused(env.duplicate(&decl.name), name_span, &decl.name));
                        }
                        let names: Vec<&str> =
                            decl.level_params.iter().map(String::as_str).collect();
                        let p = table_mut(&mut self.globals)
                            .prepare_definition(&decl.name, &names, ty, body);
                        let id = p.id();
                        let levels = &decl.level_params;
                        self.saw(id, &decl.name, levels, ty, DefBody::Checked(body));
                        declared.insert(&decl.name, DeclaredName::Def(id));
                        kernel_items.push(PreparedItem::Def(p));
                        prepared.push(Prepared {
                            id: ItemRef::Def(id),
                            name: decl.name.clone(),
                            name_span: (name_span.start, name_span.end),
                            spans,
                            sites: vec![(decl.name.clone(), name_span)],
                            field_sites: Vec::new(),
                            refs_end: self.refs.borrow().len(),
                        });
                    }
                    Some((sig_name, ..)) => {
                        return Err(parse_err(
                            span.start,
                            format!(
                                "expected the definition of `{sig_name}` after its type signature, found one for `{name}`"
                            ),
                        ));
                    }
                    None => {
                        return Err(parse_err(
                            span.start,
                            format!(
                                "`{name} = …` without a preceding type signature `{name} : …` (every definition is annotated)"
                            ),
                        ));
                    }
                },
            }
        }
        if let Some((name, _, _, span)) = pending {
            return Err(parse_err(
                span.start,
                format!(
                    "the type signature of `{name}` is not followed by its definition `{name} = …`"
                ),
            ));
        }
        Ok(())
    }

    /// Print a closed term of definition `d` (so that its level parameters print by name) in the
    /// text format: [`print_def_term`].
    pub fn print(
        &self,
        d: DefId,
        t: TmId,
        stack: StackBudget,
    ) -> Result<String, ResourceLimitExceeded> {
        print_def_term(table(&self.globals), d, t, stack)
    }

    /// A data declaration printed back in the text format (parameters, sort universe,
    /// constructors with their full field telescopes). Binders — parameters, a path
    /// constructor's fields and dimensions — and the terms under them are named by ONE settled
    /// printer scope per telescope, so a parameter the printer must rename (one spelled like a
    /// sort it writes, say) is renamed where it is bound as well as where it is used.
    pub fn print_data(
        &self,
        d: DataId,
        stack: StackBudget,
    ) -> Result<Option<String>, ResourceLimitExceeded> {
        print_data(table(&self.globals), d, stack)
    }

    /// A record declaration printed back in the text format, each field under the name it has (a
    /// projection writes it, so it cannot be renamed). A global that a later field's type means past a
    /// field of its spelling carries a mark, `c@1`.
    pub fn print_record(
        &self,
        r: RecordId,
        stack: StackBudget,
    ) -> Result<Option<String>, ResourceLimitExceeded> {
        print_record(table(&self.globals), r, stack)
    }

    /// The β-normal form of a definition's body, everything unfolded, printed in the text format: a
    /// name that needs them stands in quotes, here as in [`Session::print`] and
    /// [`Session::type_of_name`], so that what is printed reads back. `Err` with
    /// `UnknownDefinition` if there is no such definition, with `ResourceLimit` if normalizing it
    /// outgrows the task's memory, the thread's stack or the step limit (a numeral read back a million levels
    /// deep, say). Runs the evaluator to the end: call on the kernel stack.
    pub fn normal_form(&self, name: &str, by: Normalizes) -> Result<String, Refusal> {
        let (d, def) = self.def_named(name)?;
        // (a definition with no body is its own normal form, at its own levels. A sealed constant is
        // `in_s` of the reference to it, which has the base type: docs/kernel/sealed.md)
        if def.body.term().is_none() {
            let name = crate::names::text_name(&def.name).into_owned();
            let levels: Vec<_> = def
                .level_names
                .iter()
                .map(|l| crate::names::text_name(l))
                .collect();
            let sealed = def.body == antt_terms::globals::DefBody::Sealed;
            return Ok(match (levels.is_empty(), sealed) {
                (true, false) => name,
                (true, true) => format!("in_s {name}"),
                (false, false) => format!("{name} {{{}}}", levels.join(", ")),
                (false, true) => format!("in_s ({name} {{{}}})", levels.join(", ")),
            });
        }
        let stack = table(&self.globals).limits().stack;
        let nf = by(table(&self.globals), d)?;
        // (printing recurses as deep as the normal form. The task above opened with the session's
        // budget, which the store checks is this thread's: `StackBudget::check_thread`)
        (self.print(d, nf, stack)).map_err(|limit| not_printed("its normal form", limit))
    }

    /// The declared type of any top-level name — a definition's signature, a sort's or record's
    /// formation type, a constructor's function type (the constructor by its bare name if one
    /// constructor bears it, or by its sort, `X.c`) — printed. `stack` and `Err`: as for
    /// [`Session::type_of`], an ambiguous name being unknown.
    pub fn type_of_name(&self, name: &str, stack: StackBudget) -> Result<String, Refusal> {
        match self.type_of(name, stack) {
            Err(e) if e.kind == antt_terms::ErrorKind::UnknownDefinition => {
                catch_resource_limit(|| self.type_of_declared(name, stack))
                    .map_err(|limit| not_printed("its type", limit))?
                    .ok_or(e)
            }
            known => known,
        }
    }

    /// [`Session::type_of_name`] for a sort, a record or a constructor. Too deep a type unwinds.
    fn type_of_declared(&self, name: &str, stack: StackBudget) -> Option<String> {
        use antt_terms::globals::DataName;
        let g = table(&self.globals);
        let p = |names: &[std::sync::Arc<str>], t| {
            quoting(Printer::of(g, stack))
                .with_level_names(names.to_vec())
                .term(&[], t)
        };
        match g.lookup_data(name) {
            Some(DataName::Sort(s)) => {
                let d = g.data(s.data)?;
                return Some(p(&d.level_names, d.sorts[s.sort as usize].formation_ty));
            }
            Some(DataName::Record(r)) => {
                let d = g.record(r)?;
                return Some(p(&d.level_names, d.formation_ty));
            }
            None => {}
        }
        let c = match g.cons_named(name)[..] {
            [c] => c,
            _ => {
                let (sort, c) = name.rsplit_once('.')?;
                let Some(DataName::Sort(s)) = g.lookup_data(sort) else {
                    return None;
                };
                g.con_of_sort(s, c)?
            }
        };
        let d = g.data(c.data)?;
        let con = &d.cons[c.con as usize];
        let ty = con.path.as_ref().map_or(con.ctor_ty, |pc| pc.fn_ty);
        Some(p(&d.level_names, ty))
    }

    /// A definition's declared type, printed. `stack` is the calling thread's budget
    /// ([`print_def_term`]). `Err` with `UnknownDefinition` if there is no such definition, with
    /// `ResourceLimit` if the type nests deeper than `stack` can follow.
    pub fn type_of(&self, name: &str, stack: StackBudget) -> Result<String, Refusal> {
        let (d, def) = self.def_named(name)?;
        if let Some(no) = too_long_as_a_tree(table(&self.globals).terms(), def.ty, "its type") {
            return Err(no);
        }
        (self.print(d, def.ty, stack)).map_err(|limit| not_printed("its type", limit))
    }

    /// The definition that [`Session::lookup_def`] finds under `name`, or `UnknownDefinition`.
    fn def_named(&self, name: &str) -> Result<(DefId, &antt_terms::globals::Def), Refusal> {
        (self.lookup_def(name))
            .and_then(|d| Some((d, table(&self.globals).def(d)?)))
            .ok_or_else(|| {
                Refusal::new(
                    antt_terms::ErrorKind::UnknownDefinition,
                    format!("no definition named `{name}`"),
                )
            })
    }

    /// A definition by the name given to `antt nf` or `antt type`: the file's own or an earlier load's,
    /// else — the outermost scope — the kernel's built-in `Prim.name` (`Fiber`, `IsContr`, `Equiv`),
    /// which `Prim.Fiber` also names directly. (Also the Kan rules' four, which no text can mean.)
    fn lookup_def(&self, name: &str) -> Option<DefId> {
        let g = table(&self.globals);
        g.lookup(name).or_else(|| {
            // only when NOTHING installed bears the bare name (a sort, record or constructor so
            // named shadows the builtin too, and is not a definition to print)
            if g.name_taken(name) {
                return None;
            }
            g.lookup(&format!("Prim.{name}"))
                .filter(|&d| g.is_prelude(d))
        })
    }
}

// ======================================================================= printing over a table
//
// The printers above as free functions of a kernel table, so that a caller holding a `Globals`
// that is not this crate's session (the surface elaborator writing a checked module back as core
// text: antt-elab's `artifact.rs`) prints exactly what `antt print` prints.

/// What stands where a term was to be shown and nests too deep to print, for a caller whose other
/// texts are worth more than a refusal of them all (an editor's hovers, a check's report).
pub const TOO_DEEP: &str = "(nested too deep to print)";

/// The error `e` of the task that computed `what` ("its normal form") of something that checked, reworded
/// to speak of computing, because the kernel's own words speak of checking. `stack` is the budget that
/// the task ran on: the words give its size.
pub fn not_computed(what: &str, stack: StackBudget, mut e: Refusal) -> Refusal {
    e.message = match e.message.starts_with("deep recursion") {
        true => format!(
            "{what} is nested too deep to compute on the {} MiB of stack that antt runs with",
            stack.bytes() >> 20
        ),
        false => {
            let why = e.message.replace("checking this", "computing it");
            format!("{what} could not be computed: {why}")
        }
    };
    e
}

/// The `ResourceLimit` error for a print of `what` ("its type", an item's name in backquotes) that met
/// `limit`. It has words of its own: the limit's speak of checking, and what is printed was checked.
pub fn not_printed(what: &str, limit: ResourceLimitExceeded) -> Refusal {
    let message = match limit.resource {
        antt_terms::store::Resource::Stack => format!(
            "{what} is nested too deep to print on the {} MiB of stack that the printer runs with",
            limit.limit >> 20
        ),
        _ => format!("{what} was not printed: {}", crate::words::in_words(&limit)),
    };
    Refusal::new(antt_terms::ErrorKind::ResourceLimit, message)
}

/// The `ResourceLimit` error for a print of `what`, if `t` has more than [`MOST_NODES_AS_A_TREE`] nodes when it is written out.
pub fn too_long_as_a_tree(ts: &antt_terms::syntax::Terms, t: TmId, what: &str) -> Option<Refusal> {
    let most = MOST_NODES_AS_A_TREE;
    (nodes_as_a_tree(ts, &[t]) > most).then(|| {
        let said =
            format!("{what} was not printed: written out as a tree it has more than {most} nodes");
        Refusal::new(antt_terms::ErrorKind::ResourceLimit, said)
    })
}

/// A header's level parameters, each as the text format writes a name.
fn level_names(names: &[std::sync::Arc<str>]) -> String {
    let written: Vec<_> = (names.iter()).map(|n| crate::names::text_name(n)).collect();
    written.join(" ")
}

/// A closed term of definition `d` of `g`, its level parameters printed by name. Printing recurses
/// as deep as the term, outside any task. So `stack` is the budget of the calling thread, which
/// need not be the one that `g`'s tasks ran on, and `Err` is a term nested deeper than that
/// budget can follow. The printer raises that refusal as a panic, which is caught here after the
/// process's panic hook has run. Rust's own hook writes a "thread panicked" line to stderr for each.
/// `antt_elab::panic_hook::quiet_resource_limit_unwinds` writes one line for the first; a hook that
/// returns at once for this payload writes none.
pub fn print_def_term(
    g: &Globals,
    d: DefId,
    t: TmId,
    stack: StackBudget,
) -> Result<String, ResourceLimitExceeded> {
    let names = g
        .def(d)
        .map(|def| def.level_names.to_vec())
        .unwrap_or_default();
    let p = quoting(Printer::of(g, stack)).with_level_names(names);
    catch_resource_limit(|| p.term(&[], t))
}

/// Definition `d` of `g` as a text-format item: `name {levels} : type` and `name = body`. A definition with no body is one line: an
/// ASSUMED one (an axiom, or under `antt check --allow-holes` a declaration with holes) prints as `axiom name {levels} : type`, a sealed
/// constant as `sealed name {levels} : type`, a proposition symbol as `symbol name ≤ bound`. `None` if `g` has no such definition; `stack`
/// and `Err`: as for [`print_def_term`].
pub fn print_def(
    g: &Globals,
    d: DefId,
    stack: StackBudget,
) -> Result<Option<String>, ResourceLimitExceeded> {
    print_def_as(g, d, &Shortened::default(), stack)
}

/// [`print_def`], with the terms of `short` in place of the definition's own.
fn print_def_as(
    g: &Globals,
    d: DefId,
    short: &Shortened,
    stack: StackBudget,
) -> Result<Option<String>, ResourceLimitExceeded> {
    let Some(def) = g.def(d) else {
        return Ok(None);
    };
    let (ty, short) = (in_short(short, def.ty, (0, 0)), |t| {
        in_short(short, t, (0, 0))
    });
    let params = if def.level_names.is_empty() {
        String::new()
    } else {
        format!(" {{{}}}", level_names(&def.level_names))
    };
    let name = crate::names::text_name(&def.name);
    let term = |t| print_def_term(g, d, t, stack);
    Ok(Some(match def.body {
        DefBody::Checked(body) => {
            format!(
                "{name}{params} : {}\n{name} = {}\n",
                term(ty)?,
                term(short(body))?
            )
        }
        DefBody::Sealed => format!("sealed {name}{params} : {}\n", term(ty)?),
        DefBody::Symbol(bound) => format!("symbol {name} ≤ {}\n", term(bound)?),
        DefBody::Assumed => format!("axiom {name}{params} : {}\n", term(ty)?),
        DefBody::Withheld => unreachable!("{:?}: it unwinds", def.body.term()),
    }))
}

/// One item of `g` as a declaration of the text format ([`print_def`], [`print_data`], [`print_record`]).
pub fn print_item(
    g: &Globals,
    item: ItemRef,
    stack: StackBudget,
) -> Result<Option<String>, ResourceLimitExceeded> {
    match item {
        ItemRef::Def(d) => print_def(g, d, stack),
        ItemRef::Data(x) => print_data(g, x, stack),
        ItemRef::Record(r) => print_record(g, r, stack),
    }
}

/// The name under which `g` holds `item`: a data declaration's is its first sort's. `None` if `g` has no such item.
pub fn item_name(g: &Globals, item: ItemRef) -> Option<&std::sync::Arc<str>> {
    match item {
        ItemRef::Def(d) => g.def(d).map(|x| &x.name),
        ItemRef::Data(x) => g.data(x).map(|x| &x.sorts[0].name),
        ItemRef::Record(r) => g.record(r).map(|x| &x.name),
    }
}

/// These items of `g`, in the order given, as a text in the text format, with an empty line after each. It is made from what the kernel holds and
/// from nothing else: whoever built the items has no say in it beyond the names that they gave. `Err` with `ResourceLimit` names the first
/// item that nests deeper than `stack` can follow, or that has more than [`MOST_NODES_AS_A_TREE`] nodes when it is written out.
pub fn print_items(g: &Globals, items: &[ItemRef], stack: StackBudget) -> Result<String, Refusal> {
    print_items_of_at_most(g, items, stack, MOST_NODES_AS_A_TREE)
}

/// [`print_items`], but that an item with more nodes than that, or a long one that they bring to an eighth, gets `let`s for the large parts that it repeats.
pub fn print_items_with_lets(
    g: &Globals,
    items: &[ItemRef],
    stack: StackBudget,
    lets: Shortens,
) -> Result<String, Refusal> {
    printed_items(g, items, stack, (MOST_NODES_AS_A_TREE, Some(lets)))
}

/// A tree of at most so many nodes is left as it is.
pub const LONG: u64 = 10_000;

/// What is printed in place of a term of an item. Keyed by the term, the number of variables around it (and of faces before it), and the path constructor's number from 1 (else 0).
pub type Shortened = crate::hashed::Map<(TmId, u32, u32), TmId>;

/// The terms of an item under `let`s, and how many nodes they have then, from whoever can give the `let`s their types.
pub type Shortens = fn(&Globals, ItemRef, StackBudget) -> Option<(Shortened, u64)>;

/// How many nodes one item may have, written out as a tree, for [`print_items`] to print it. A text has no sharing, and an item's terms are a
/// graph: forty nodes, each of which holds the one before it twice, are a text of 2⁴⁰ leaves. It is the bound of a cached file's listing
/// (`PRINT_NODE_BUDGET` in `binary.rs`, whose comment gives the measurement).
pub const MOST_NODES_AS_A_TREE: u64 = crate::binary::PRINT_NODE_BUDGET;

/// [`print_items`], with the bound given.
pub(crate) fn print_items_of_at_most(
    g: &Globals,
    items: &[ItemRef],
    stack: StackBudget,
    most: u64,
) -> Result<String, Refusal> {
    printed_items(g, items, stack, (most, None))
}

fn printed_items(
    g: &Globals,
    items: &[ItemRef],
    stack: StackBudget,
    (most, lets): (u64, Option<Shortens>),
) -> Result<String, Refusal> {
    let mut text = String::new();
    for &item in items {
        let stated = || {
            let name = item_name(g, item).map(|n| crate::names::stated(n).into_owned());
            format!("`{}`", name.unwrap_or_default())
        };
        let nodes = nodes_as_a_tree(g.terms(), &printed_terms(g, item));
        let long = nodes > most;
        let short = (lets.filter(|_| nodes > LONG)).map(|shortened| shortened(g, item, stack));
        let pays = |it: &(_, u64)| it.1 <= most && (long || it.1 <= nodes / 8);
        if let Some((short, _)) = short.flatten().filter(pays) {
            let printed = match item {
                ItemRef::Def(d) => print_def_as(g, d, &short, stack),
                ItemRef::Data(d) => catch_resource_limit(|| data_text(g, d, &short, stack)),
                ItemRef::Record(r) => catch_resource_limit(|| record_text(g, r, &short, stack)),
            };
            text += &(printed.map_err(|limit| not_printed(&stated(), limit))?).unwrap_or_default();
            text.push('\n');
            continue;
        }
        if long {
            return Err(Refusal::new(
                antt_terms::ErrorKind::ResourceLimit,
                format!(
                    "{} was not printed: written out as a tree it has more than {most} nodes",
                    stated()
                ),
            ));
        }
        text += &(print_item(g, item, stack))
            .map_err(|limit| not_printed(&stated(), limit))?
            .unwrap_or_default();
        text.push('\n');
    }
    Ok(text)
}

/// `of`: the numbers by which [`Shortened`] goes.
fn in_short(short: &Shortened, t: TmId, of: (usize, u32)) -> TmId {
    short.get(&(t, of.0 as u32, of.1)).copied().unwrap_or(t)
}

/// Terms of `item` that between them hold every term that its print writes.
fn printed_terms(g: &Globals, item: ItemRef) -> Vec<TmId> {
    let ts = g.terms();
    match item {
        ItemRef::Def(d) => (g.def(d).into_iter())
            .flat_map(|def| [Some(def.ty), def.body.held()])
            .flatten()
            .collect(),
        // (a constructor's type holds its fields' types and its target)
        ItemRef::Data(x) => g.data(x).map_or_else(Vec::new, |decl| {
            let faces = |c: &antt_terms::data::ConDecl| {
                let faces = c.path.iter().flat_map(|p| &p.boundary);
                faces.map(|&(_, t)| t).collect::<Vec<_>>()
            };
            (decl.sorts.iter().map(|s| s.formation_ty))
                .chain(decl.cons.iter().map(|c| c.ctor_ty))
                .chain(decl.cons.iter().flat_map(faces))
                .collect()
        }),
        ItemRef::Record(r) => g.record(r).map_or_else(Vec::new, |decl| {
            let fields = (0..decl.fields.len()).map(|k| ts.field(decl.fields, k).1);
            std::iter::once(decl.formation_ty).chain(fields).collect()
        }),
    }
}

/// How many nodes `roots` have together when each is written out as a tree; `u64::MAX` if that is more than a `u64` holds. It takes time in
/// proportion to the graph.
pub fn nodes_as_a_tree(ts: &antt_terms::syntax::Terms, roots: &[TmId]) -> u64 {
    let mut known: crate::hashed::Map<TmId, u64> = Default::default();
    let mut work: Vec<(TmId, bool)> = roots.iter().map(|&t| (t, false)).collect();
    let mut children: Vec<(TmId, u32)> = Vec::new();
    while let Some((t, children_are_known)) = work.pop() {
        if known.contains_key(&t) {
            continue;
        }
        children.clear();
        ts.push_children_under(t, 0, &mut children);
        if children_are_known {
            let of = |c: &TmId| known.get(c).copied().unwrap_or(u64::MAX);
            let nodes = (children.iter()).fold(1u64, |n, (c, _)| n.saturating_add(of(c)));
            known.insert(t, nodes);
        } else {
            work.push((t, true));
            work.extend(children.iter().map(|&(c, _)| (c, false)));
        }
    }
    (roots.iter()).fold(0u64, |n, t| {
        n.saturating_add(known.get(t).copied().unwrap_or(u64::MAX))
    })
}

/// Where `item`'s block of terms lies in the arena of `g`. The kernel closes the blocks in the order in which the items were prepared, so
/// this puts items in that order (an empty block stands before the one that begins where it does).
/// `out_of_turn`: of a definition that was prepared later than its turn, where the arena stood then; its number orders it among its like.
fn block_of(g: &Globals, item: ItemRef, out_of_turn: &OutOfTurn<'_>) -> (u32, u32, u128) {
    if let ItemRef::Def(d) = item
        && let (Some(at), Some(def)) = (out_of_turn(d), g.def(d))
    {
        return (at, at, def.unfold_rank);
    }
    let block = match item {
        ItemRef::Def(d) => g.def(d).map(|x| &x.block),
        ItemRef::Data(x) => g.data(x).map(|x| &x.block),
        ItemRef::Record(r) => g.record(r).map(|x| &x.block),
    };
    block.map_or((u32::MAX, u32::MAX, 0), |b| (b.start, b.end, 0))
}

/// Where the arena stood when it was a definition's turn, if it was prepared later.
pub type OutOfTurn<'a> = dyn Fn(DefId) -> Option<u32> + 'a;

/// Those of `roots` that `keep` picks, and every item that `keep` picks and that they mention ([`Globals::mentions_of`]), directly or through other
/// picked items, each once. With `keep` always true that is all that `roots` rest on. Of what is mentioned, the kernel's built-in prelude is left
/// out: every session has it, and no text may declare its names. (A root is listed even if it is built in: it was asked for.)
/// They stand in the order in which the kernel prepared them, or of their turns, except that no item comes before one that it mentions.
pub fn with_what_they_mention(
    g: &Globals,
    roots: &[ItemRef],
    keep: &dyn Fn(ItemRef) -> bool,
    out_of_turn: &OutOfTurn<'_>,
) -> Vec<ItemRef> {
    let kept = |item: &ItemRef| keep(*item) && !matches!(*item, ItemRef::Def(d) if g.is_prelude(d));
    let mut listed: crate::hashed::Set<ItemRef> = Default::default();
    let (mut all, mut work): (Vec<ItemRef>, Vec<ItemRef>) = (
        Vec::new(),
        roots.iter().copied().filter(|root| keep(*root)).collect(),
    );
    while let Some(item) = work.pop() {
        if listed.insert(item) {
            all.push(item);
            work.extend(g.mentions_of(item).iter().copied().filter(kept));
        }
    }
    all.sort_by_key(|&item| (block_of(g, item, out_of_turn), item));
    // (If the blocks' order is an order of installation, one pass places everything. An item mentions only what was installed before it, so
    // every pass places something.)
    let mut placed: crate::hashed::Set<ItemRef> = Default::default();
    let mut order = Vec::with_capacity(all.len());
    while order.len() < all.len() {
        let before = order.len();
        for &item in &all {
            let ready = |m: &ItemRef| *m == item || !listed.contains(m) || placed.contains(m);
            if !placed.contains(&item) && g.mentions_of(item).iter().all(ready) {
                placed.insert(item);
                order.push(item);
            }
        }
        assert!(
            order.len() > before,
            "items of one session mention each other in a circle: a bug in antt, please report it"
        );
    }
    order
}

/// `own`, in the order given, after all else that it mentions, directly or not, but for the built-in prelude. The order of those goes by names and
/// mentions alone, so it does not turn on when an item came into the session: each item stands after what it mentions, and those go by name.
pub fn after_all_that_they_rest_on(g: &Globals, own: &[ItemRef]) -> Vec<ItemRef> {
    let by_name_last_first = |item: ItemRef| {
        let mut all = g.mentions_of(item).to_vec();
        all.retain(|it| !matches!(*it, ItemRef::Def(d) if g.is_prelude(d)));
        all.sort_by(|a, b| item_name(g, *b).cmp(&item_name(g, *a)));
        all.into_iter().map(|it| (it, false))
    };
    let is_own: crate::hashed::Set<ItemRef> = own.iter().copied().collect();
    let (mut met, mut order) = (crate::hashed::Set::new(), Vec::new());
    for &item in own {
        let mut work: Vec<_> = by_name_last_first(item).collect();
        work.retain(|it| !is_own.contains(&it.0));
        while let Some((item, after_its_mentions)) = work.pop() {
            if after_its_mentions {
                order.push(item);
            } else if met.insert(item) {
                work.push((item, true));
                work.extend(by_name_last_first(item));
            }
        }
    }
    order.extend(own.iter().filter(|item| !met.contains(item)));
    order
}

/// What the kernel holds for one declaration: `root`; the items that it mentions, at any remove, under names made from its own, as
/// `f.@where.g` is from `f` (a front end names in that way what it makes for a declaration beside the item itself); and the proposition
/// symbols that those mention, each of which is one line. In the order of [`with_what_they_mention`].
pub fn with_what_is_named_after_it(
    g: &Globals,
    root: ItemRef,
    out_of_turn: &OutOfTurn<'_>,
) -> Vec<ItemRef> {
    let after = item_name(g, root).map(|name| format!("{name}."));
    let keep = |item: ItemRef| {
        let symbol = |d| matches!(g.def(d), Some(def) if matches!(def.body, antt_terms::globals::DefBody::Symbol(_)));
        item == root
            || matches!(item, ItemRef::Def(d) if symbol(d))
            || (item_name(g, item).zip(after.as_ref()))
                .is_some_and(|(n, after)| n.starts_with(&**after))
    };
    with_what_they_mention(g, &[root], &keep, out_of_turn)
}

/// The items that `g` holds under `name`: a definition, a data declaration by one of its sorts, or a record; or else the data declarations that
/// have a constructor of that name, which are several where declarations share one. Empty if `g` holds nothing under that name.
pub fn items_named(g: &Globals, name: &str) -> Vec<ItemRef> {
    use antt_terms::globals::DataName;
    let declared = (g.lookup(name).map(ItemRef::Def)).or_else(|| {
        Some(match g.lookup_data(name)? {
            DataName::Sort(sort) => ItemRef::Data(sort.data),
            DataName::Record(r) => ItemRef::Record(r),
        })
    });
    let mut items: Vec<ItemRef> = match declared {
        Some(item) => vec![item],
        None => (g.cons_named(name).iter())
            .map(|c| ItemRef::Data(c.data))
            .collect(),
    };
    items.dedup();
    items
}

/// A data declaration of `g` printed back in the text format ([`Session::print_data`]). `None` if
/// `g` has no such declaration; `stack` and `Err`: as for [`print_def_term`].
pub fn print_data(
    g: &Globals,
    d: DataId,
    stack: StackBudget,
) -> Result<Option<String>, ResourceLimitExceeded> {
    catch_resource_limit(|| data_text(g, d, &Shortened::default(), stack))
}

/// [`print_data`]. Too deep a term unwinds.
fn data_text(g: &Globals, d: DataId, short: &Shortened, stack: StackBudget) -> Option<String> {
    let tn = |n: &str| crate::names::text_name(n).into_owned();
    use antt_terms::syntax::Tm;
    let decl = (*g).data(d)?;
    let ts = (*g).terms();
    let p = quoting(Printer::of(g, stack)).with_level_names(decl.level_names.to_vec());
    let np = decl.nparams();
    // peel the parameters off a Π-type, collecting their binders and domains
    let peel = |ty: TmId| {
        let (mut ty, mut binders) = (in_short(short, ty, (0, 0)), Vec::with_capacity(np));
        for _ in 0..np {
            let Tm::Pi(x, a, b) = ts.get(ty) else {
                unreachable!("a derived type is Π over the parameters")
            };
            binders.push((x, a));
            ty = b;
        }
        (binders, ty)
    };
    let (params, _) = peel(decl.sorts[0].formation_ty);
    // every term the declaration prints, so that one scope's names avoid all their fixed names
    let mut all_terms: Vec<TmId> = params.iter().map(|&(_, a)| a).collect();
    let declared_tys: Vec<TmId> = decl.sorts.iter().map(|s| peel(s.formation_ty).1).collect();
    all_terms.extend(&declared_tys);
    for (nth, con) in (1..).zip(&decl.cons) {
        match &con.path {
            None => all_terms.push(peel(con.ctor_ty).1),
            Some(path) => {
                let (nf, field) = (con.fields.len(), |k| ts.field(con.fields, k).1);
                all_terms.extend((0..nf).map(|k| in_short(short, field(k), (np + k, nth))));
                all_terms.push(in_short(short, path.sort_tm, (np + nf, nth)));
                let around = np + nf + path.dims.len();
                all_terms.extend(
                    (path.boundary.iter().zip(around..))
                        .map(|(it, at)| in_short(short, it.1, (at, nth))),
                );
            }
        }
    }
    let param_names: Vec<_> = params.iter().map(|&(x, _)| Some(x)).collect();
    let scope = p.scope(&param_names, &[], &[], &[], &all_terms);
    let mut header = String::new();
    for (k, &(_, a)) in params.iter().enumerate() {
        header += &format!(" ({} : {})", tn(scope.name(k)), p.term_in_at(&scope, k, a));
    }
    let declared: Vec<String> = declared_tys.iter().map(|&t| p.term_in(&scope, t)).collect();
    let levels = if decl.level_names.is_empty() {
        String::new()
    } else {
        format!(" {{{}}}", level_names(&decl.level_names))
    };
    // the shared form `data A | B (ps) : T` when every sort is declared at the same type, else
    // the per-sort form `data A (ps) : T₁ | B : T₂`
    let mut out = if declared.iter().all(|t| *t == declared[0]) {
        let sort_names: Vec<String> = decl.sorts.iter().map(|s| tn(&s.name)).collect();
        format!(
            "data {}{levels}{header} : {} where\n",
            sort_names.join(" | "),
            declared[0]
        )
    } else {
        let mut s = format!(
            "data {}{levels}{header} : {}",
            tn(&decl.sorts[0].name),
            declared[0]
        );
        for (sort, t) in decl.sorts.iter().zip(&declared).skip(1) {
            s += &format!(" | {} : {t}", tn(&sort.name));
        }
        s + " where\n"
    };
    // (a system at the end of a constructor's type is read as its boundary, so behind an index that is one the empty boundary is written)
    let no_boundary = |mut ty: TmId| {
        while let Tm::Pi(_, _, rest) = ts.get(ty) {
            ty = rest;
        }
        match ts.get(ty) {
            Tm::App(_, last) if matches!(ts.get(last), Tm::Sys(_)) => " []",
            _ => "",
        }
    };
    for (nth, con) in (1..).zip(&decl.cons) {
        match &con.path {
            // a point constructor's type is its field telescope into the sort instance
            None => {
                let ty = peel(con.ctor_ty).1;
                let (name, boundary) = (tn(&con.name), no_boundary(ty));
                out += &format!("  {name} : {}{boundary}\n", p.term_in(&scope, ty));
            }
            // a constructor with dimensions is written as read: fields, the dimensions, the
            // sort instance, then the boundary as a system over the dimensions (none if
            // empty) — under one scope for parameters, fields and dimensions
            Some(path) => {
                let nf = con.fields.len();
                let mut binders = param_names.clone();
                binders.extend((0..nf).map(|k| Some(ts.field(con.fields, k).0)));
                binders.extend(path.dims.iter().map(|&i| Some(i)));
                let sc = p.scope(&binders, &[], &[], &[], &all_terms);
                let mut ty = String::new();
                for k in 0..nf {
                    let (_, a) = ts.field(con.fields, k);
                    ty += &format!(
                        "({} : {}) → ",
                        tn(sc.name(np + k)),
                        p.term_in_at(&sc, np + k, in_short(short, a, (np + k, nth)))
                    );
                }
                for k in 0..path.dims.len() {
                    ty += &format!("({} : 𝕀) → ", tn(sc.name(np + nf + k)));
                }
                ty += &p.term_in_at(&sc, np + nf, in_short(short, path.sort_tm, (np + nf, nth)));
                if path.boundary.is_empty() {
                    ty += no_boundary(path.sort_tm);
                } else {
                    use antt_terms::data::Face;
                    let dim = |k: u32| tn(sc.name(np + nf + k as usize));
                    let faces: Vec<String> = path
                        .boundary
                        .iter()
                        .zip(binders.len()..)
                        .map(|(&(f, m), at)| {
                            let eqn = match f {
                                Face::End { dim: i, end } => {
                                    format!("{} = {}", dim(i), u8::from(end))
                                }
                                Face::Diag { lo, hi } => format!("{} = {}", dim(lo), dim(hi)),
                            };
                            let m = in_short(short, m, (at, nth));
                            format!("{eqn} ↦ {}", p.term_in(&sc, m))
                        })
                        .collect();
                    ty += &format!(" [{}]", faces.join(" | "));
                }
                out += &format!("  {} : {}\n", tn(&con.name), ty);
            }
        }
    }
    Some(out)
}

/// A record declaration of `g` printed back in the text format ([`Session::print_record`]). `None`
/// if `g` has no such declaration; `stack` and `Err`: as for [`print_def_term`].
pub fn print_record(
    g: &Globals,
    r: RecordId,
    stack: StackBudget,
) -> Result<Option<String>, ResourceLimitExceeded> {
    catch_resource_limit(|| record_text(g, r, &Shortened::default(), stack))
}

/// [`print_record`]. Too deep a term unwinds.
fn record_text(g: &Globals, r: RecordId, short: &Shortened, stack: StackBudget) -> Option<String> {
    let tn = |n: &str| crate::names::text_name(n).into_owned();
    use antt_terms::syntax::Tm;
    let decl = (*g).record(r)?;
    let ts = (*g).terms();
    let p = quoting(Printer::of(g, stack)).with_level_names(decl.level_names.to_vec());
    let mut out = format!("record {}", tn(&decl.name));
    if !decl.level_names.is_empty() {
        out += &format!(" {{{}}}", level_names(&decl.level_names));
    }
    let field = |k| {
        let (f, a) = ts.field(decl.fields, k);
        (f, in_short(short, a, (decl.nparams() + k, 0)))
    };
    let fields = || (0..decl.fields.len()).map(field);
    let mut params = Vec::new();
    let mut universe = in_short(short, decl.formation_ty, (0, 0));
    for _ in 0..decl.nparams() {
        let Tm::Pi(x, a, b) = ts.get(universe) else {
            unreachable!("formation type is Π over the parameters")
        };
        params.push((x, a));
        universe = b;
    }
    // The names that cannot be renamed come first, as in `Printer::scope`: the level parameters', and those of
    // every term to be printed.
    let mut names = Names::default();
    for n in decl.level_names.iter() {
        names.push(n.clone());
    }
    let types = (params.iter().map(|&(_, a)| a)).chain(fields().map(|(_, a)| a));
    for t in types.chain([universe]) {
        p.collect_fixed_names(t, &mut names);
    }
    let floor = names.len();
    // Where a parameter gets another name, that keeps off the fields' names too: a projection names them, so
    // they cannot be renamed. (The kernel refuses a field of a parameter's own name.)
    let mut kept = names.clone();
    for (f, _) in fields() {
        kept.push_new(ts.name_str(f));
    }
    for (x, a) in params {
        let a = p.term_under(&mut names, floor, a);
        let x = kept.fresh(ts.name_str(x));
        out += &format!(" ({} : {a})", tn(&x));
        kept.push(x.clone());
        names.push(x);
    }
    out += &format!(" : {} where\n", p.term_under(&mut names, floor, universe));
    // A field is written, and meant by the later fields, under the name it has.
    // (What a nearer name of its spelling then hides, a global above all, the printer of terms marks.)
    for (f, a) in fields() {
        let name = ts.name_str(f);
        out += &format!("  {} : {}\n", tn(&name), p.term_under(&mut names, floor, a));
        names.push_label(name);
    }
    Some(out)
}
