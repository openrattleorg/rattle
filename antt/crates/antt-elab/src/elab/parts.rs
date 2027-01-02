// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The table in parts, for modules that are walked side by side. A walk writes into a part of its own. When it ends, the part is set aside,
//! and every thread can read it.
//!
//! WHAT A WALK MAY GO BY. Its own part; the parts of what it imports, which were set aside before it was begun; and what a load has brought, once that load is over: whoever finds
//! something loaded asks [`Table::a_load_is_unpublished`] AFTERWARD, and waits for the loader if so. A row that the load under way has settled still waits, to a walk, and a name
//! that it brings is not found. It can see more, half written, and nothing that it says or saves may turn on that.
//! A settled definition can get its body at any moment, so it is read once for a question; the rows of what the body names are out by then.
#![allow(
    clippy::disallowed_fields,
    clippy::disallowed_methods,
    reason = "the table's own code"
)]

use super::{Global, KernelRef, Shared, Table, Waiting, derived::SortDerived};
use crate::appended::Appended;
use crate::ast::GlobalId;
use crate::carried::shelf::Shelf;
use crate::hash::Map;
use crate::scope::GlobalTable;
use crate::sparse::{Numbers, Parts, STEP, Sparse};
use antt_terms::Globals;
use antt_terms::globals::ItemRef;
use antt_terms::syntax::{DataId, DefId, RecordId};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

type Assumed = (Option<String>, String);

/// What all tables of a session share, and may write at any time.
#[derive(Default)]
pub struct Common {
    pub(crate) cores: crate::session::refining::Cores,
    pub(crate) for_the_core: crate::session::host::ForTheCore,
    /// the session's functions by cases, for what is displayed alone ([`super::seen::Seen::shown_call`])
    pub(super) shown_calls: RwLock<super::shown_calls::Index>,
    /// the whole names of the definitions that stand in with their bodies refused, for the reports and the words of refusals (`crate::session::name_the_refused`)
    refused_bodies: RwLock<crate::hash::TextSet<String>>,
    /// [`Table::table_made`]. It is asked only of an item in hand, whose module's table is made
    pub(super) fixities: RwLock<crate::hash::TextMap<String, Option<antt_text::show::Fixity>>>,
    /// [`Table::took_on_trust`], and for each kind of item the number of the load that brought it
    pub(super) on_trust: Appended<Arc<str>>,
    pub(super) load_that_brought: [Numbers; 3],
    /// [`Table::whose`]
    whose: [Numbers; 3],
    /// how many items of each kind are the build's own
    the_builds: std::sync::OnceLock<[usize; 3]>,
    /// what the rows wait for whose kernel items have not entered, each at the number that its row holds ([`KernelRef::Waiting`]). An entry stays when
    /// its row is settled ([`Table::settle`])
    pub(super) waiting: Appended<Waits>,
    /// in a check that loads cached modules by need: which of their kernel items have entered, what each is called, and what it needs
    /// (`crate::by_need`). Empty otherwise
    by_need: RwLock<crate::by_need::Entered>,
    goes_by_need: AtomicBool,
    /// whether that has been written by a load whose rows are not set aside yet
    unpublished: AtomicBool,
    /// somebody has gone by a row that had not been looked up ([`crate::scope::NotLookedUp`], [`super::Members`])
    pub(crate) row_missed: Arc<AtomicBool>,
    /// a set has come without its members ([`super::Members`])
    pub(crate) some_sets_wait: AtomicBool,
    /// the code behind the tactics' rows, each at the number that its row holds ([`KernelRef::Tactic`])
    pub(super) tactics: super::Tactics,
    /// the hashes of the kernel items of the session that the rows stand for ([`Table::hashes`])
    pub(super) digests: super::ForTheCache,
    /// for each kernel item that was asked about, one hash of all that it rests on (`crate::carried`, `rests`): made once, since an
    /// item never changes
    rests: crate::carried::Wholes,
    /// the open parts of lower steps' modules, by the ids of the rows on their shelves, and by the modules' names
    shelves: Parts<Shelf>,
    shelves_by_name: RwLock<crate::hash::TextMap<String, Arc<Shelf>>>,
    /// how many ids from [`SHELVES`] on are spent
    spent_on_shelves: AtomicU32,
    /// the shelved rows whose items have entered, in that order
    off_the_shelves: Appended<GlobalId>,
    parts: Parts<Shared>,
    /// those of them in which something is derived
    with_derived: Appended<Arc<Shared>>,
    /// the row of each definition in the parts that were set aside
    pub(super) rows_of_definitions: Numbers,
    definitions_in_blocks: Numbers,
    /// by data declaration, and by record: the parts that say something of it
    about: [Sparse<[OnceLock<Arc<Shared>>; 3]>; 2],
    assumed: Sparse<OnceLock<Box<(u32, Assumed, bool)>>>,
    all_assumed: Appended<u32>,
    axioms: AtomicUsize,
    /// the rows of the parts that were set aside, by stable name, and how many parts that covers
    names: RwLock<(Map<Arc<str>, GlobalId>, usize)>,
    /// how many loads are over. To a walk, what the load under way brings has not come ([`Table::this_load`])
    whole: AtomicUsize,
    /// how often something was loaded
    pub(super) loads: AtomicUsize,
    parts_named: AtomicUsize,
    lists_of_fills: AtomicU64,
    /// the next free id of each run of ids that nobody is writing in, and how many runs have been dealt out
    lanes: Mutex<(Vec<u32>, u32)>,
    /// how many ids from [`FOR_LOADS`] on are spent; `u32::MAX` while a load writes there
    spent_on_loads: AtomicU32,
    /// [`super::seen::Seen::natives`]
    pub(super) natives: OnceLock<super::seen::OfNatives>,
    /// one copy of each [`Global::telescope`]
    telescopes: Mutex<crate::hash::TextMap<Telescope, Telescope>>,
}

type Telescope = Arc<[Option<crate::ast::ImplicitBinder>]>;

impl std::fmt::Debug for Common {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.parts.fmt(f)
    }
}

/// The ids from here to [`LANES`] are for the rows on the shelves.
const SHELVES: u32 = 1 << 30;
/// The ids from here to [`FOR_LOADS`] are dealt out in runs of [`LANE`].
const LANES: u32 = 1 << 31;
const LANE: u32 = 1 << 23;
/// The ids from here up are not dealt out. Loads in the middle of a walk take them one after another, since one load can bring more rows than a run holds.
const FOR_LOADS: u32 = LANES + 192 * LANE;

/// The end of the ids that a part may give which begins at `first`. The step after its last lies in the same run.
pub(crate) fn end_of_ids(first: u32) -> u32 {
    match first {
        ..SHELVES => SHELVES - STEP,
        FOR_LOADS.. => u32::MAX - 2 * STEP,
        _ => first - first % LANE + LANE - STEP,
    }
}

/// The run of ids in which `g` lies (0: the session's own), and its place there: for a table by row.
pub(crate) fn run_and_place(g: GlobalId) -> (u32, u32) {
    (g.0.checked_sub(SHELVES)).map_or((0, g.0), |above| (1 + above / LANE, above % LANE))
}

/// The one of `shelves` that has the row `g`.
#[inline]
pub(crate) fn shelf_with(shelves: &Parts<Shelf>, g: GlobalId) -> Option<&Shelf> {
    (SHELVES..LANES).contains(&g.0).then_some(())?;
    shelves.with(g.0).filter(|it| it.ids().contains(&g.0))
}

/// A row on a shelf, as it waits under its own id.
pub(crate) struct Shelved {
    pub entry: crate::scope::GlobalEntry,
    pub row: Global,
    pub(super) memo: super::RowMemo,
    waits: Waits,
}

impl Shelved {
    pub(crate) fn new(
        (entry, row): (crate::scope::GlobalEntry, Global),
        waiting: Waiting,
        hash: antt_text::hash::Digest,
    ) -> Shelved {
        let memo = super::RowMemo {
            name: Arc::clone(&waiting.name).into(),
            rhash: hash.into(),
        };
        let waits = Waits::new(waiting);
        Shelved {
            entry,
            row,
            memo,
            waits,
        }
    }
}

impl Common {
    /// Puts the equal telescope that is kept in the place of `telescope`.
    pub(super) fn share(&self, telescope: &mut Telescope) {
        let mut kept = (self.telescopes.lock()).unwrap_or_else(PoisonError::into_inner);
        match kept.get(&**telescope) {
            Some(kept) => *telescope = Arc::clone(kept),
            None => _ = kept.insert(Arc::clone(telescope), Arc::clone(telescope)),
        }
    }

    #[inline]
    pub(crate) fn shelf(&self, g: GlobalId) -> Option<&Shelf> {
        shelf_with(&self.shelves, g)
    }

    /// The shelved row of that stable name.
    pub(crate) fn shelved(&self, name: &str) -> Option<GlobalId> {
        let all = (self.shelves_by_name.read()).unwrap_or_else(PoisonError::into_inner);
        let mut dots = name.rmatch_indices('.').take_while(|_| !all.is_empty());
        dots.find_map(|(dot, _)| all.get(&name[..dot])?.named(name))
    }

    pub(super) fn waits(&self, n: u32) -> &Waits {
        if let Some(shelf) = self.shelf(GlobalId(n)) {
            return &shelf.row(GlobalId(n)).waits;
        }
        self.waiting
            .get(n as usize)
            .expect("a number that was given")
    }

    pub(super) fn shown_calls_to_write(&self) -> RwLockWriteGuard<'_, super::shown_calls::Index> {
        (self.shown_calls.write()).unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn named(&self, name: &str) -> Option<GlobalId> {
        let names = self.names.read().unwrap_or_else(PoisonError::into_inner);
        names.0.get(name).copied()
    }

    pub(super) fn a_list_of_fills(&self) -> u64 {
        self.lists_of_fills.fetch_add(1, Ordering::Relaxed) + 1
    }

    fn a_lane(&self) -> u32 {
        let mut lanes = self.lanes.lock().unwrap_or_else(PoisonError::into_inner);
        lanes.0.pop().unwrap_or_else(|| {
            assert!(
                lanes.1 < (FOR_LOADS - LANES) / LANE,
                "more walks at once than runs of ids"
            );
            lanes.1 += 1;
            LANES + (lanes.1 - 1) * LANE
        })
    }

    fn lane_is_free(&self, next: u32) {
        let mut lanes = self.lanes.lock().unwrap_or_else(PoisonError::into_inner);
        // (one that is half full is left)
        if next % LANE < LANE / 2 {
            lanes.0.push(next);
        }
    }
}

pub(super) struct Waits {
    pub it: Waiting,
    /// its row as it waited, made for whoever stands before the row was settled ([`Table::stand_at`])
    pub as_it_waited: OnceLock<Box<Global>>,
    /// its row as it was settled, if it had been set aside, and by which load
    pub settled: OnceLock<(Box<Global>, usize)>,
}

impl Waits {
    pub(super) fn new(it: Waiting) -> Waits {
        let (as_it_waited, settled) = Default::default();
        Waits {
            it,
            as_it_waited,
            settled,
        }
    }
}

/// Rows by the numbers of definitions: four bytes each from `first` on.
#[derive(Debug, Default)]
pub(super) struct ByDefinition {
    first: u32,
    rows: Vec<u32>,
    below: Map<u32, GlobalId>,
}

impl ByDefinition {
    #[inline]
    pub(super) fn get(&self, d: u32) -> Option<GlobalId> {
        match d.checked_sub(self.first) {
            Some(at) => (self.rows.get(at as usize).copied())
                .filter(|g| *g != u32::MAX)
                .map(GlobalId),
            None => self.below.get(&d).copied(),
        }
    }

    pub(super) fn list(&mut self, d: u32, g: GlobalId) {
        let Some(at) = d.checked_sub(self.first).map(|at| at as usize) else {
            self.below.entry(d).or_insert(g);
            return;
        };
        if self.rows.len() <= at {
            self.rows.resize(at + 1, u32::MAX);
        }
        if self.rows[at] == u32::MAX {
            self.rows[at] = g.0;
        }
    }

    pub(super) fn forget(&mut self, d: u32) {
        match d.checked_sub(self.first) {
            Some(at) => self
                .rows
                .get_mut(at as usize)
                .into_iter()
                .for_each(|g| *g = u32::MAX),
            None => _ = self.below.remove(&d),
        }
    }

    fn all(self) -> impl Iterator<Item = (u32, u32)> {
        let listed = (self.first..)
            .zip(self.rows)
            .filter(|(_, g)| *g != u32::MAX);
        listed.chain(self.below.into_sorted().map(|(d, g)| (d, g.0)))
    }
}

/// The kernel items that have come through one table.
#[derive(Debug, Default)]
pub(crate) struct Log {
    /// those that have settled, in that order
    items: Vec<ItemRef>,
    /// how many of them the index of functions by cases has been told of
    told: std::cell::Cell<usize>,
    /// how many had come when a part was last set aside
    published: usize,
    /// [`Table::items_are`]
    whose: Option<u32>,
    pub(super) last_load: Option<usize>,
    /// whether a stand is held ([`Table::stand`])
    pub(super) stands: bool,
}

pub(super) fn kind_and_id(item: ItemRef) -> (usize, u32) {
    match item {
        ItemRef::Def(d) => (0, d.0),
        ItemRef::Data(x) => (1, x.0),
        ItemRef::Record(r) => (2, r.0),
    }
}

/// A table's own part, while it writes into another ([`Table::loads_apart`]).
pub(crate) struct Aside {
    shared: Arc<Shared>,
    noted: Vec<std::cell::Cell<u64>>,
    cut: Option<super::hand::Cut>,
    stands: bool,
    scope: Option<GlobalTable>,
}

impl Table {
    /// The place of `g` among the rows of this table's own part; past their end if it is none of them.
    #[inline]
    pub(super) fn at(&self, g: GlobalId) -> usize {
        g.0.wrapping_sub(self.first) as usize
    }

    /// The part that holds the row `g`, and its place there.
    #[inline]
    pub(crate) fn part(&self, g: GlobalId) -> (&Shared, usize) {
        let at = self.at(g);
        if self.is_a_part
            && at >= self.rows.len()
            && let Some(part) = self.common.parts.with(g.0)
        {
            return (part, (g.0 - part.first) as usize);
        }
        (self, at)
    }

    /// The row `g` of a part that was set aside, or on a shelf.
    pub(super) fn set_aside_as(&self, g: GlobalId) -> Option<&Global> {
        if let Some(shelf) = self.common.shelf(g) {
            let it = shelf.row(g);
            let settled = (it.waits.settled.get()).filter(|(_, load)| self.sees_the_load(*load));
            return Some(settled.map_or(&it.row, |(settled, _)| settled));
        }
        let part = self.common.parts.with(g.0)?;
        Some(self.settled_or_not(part.rows.get((g.0 - part.first) as usize)?.get()?))
    }

    /// Whether the row of `g`, which does not wait, is the same for all who look, and stays so: it was set aside, and never waited or was settled by a load
    /// that is over; or it is not promised, no later row is out of view, and whoever takes it back says so ([`crate::session::host::ForTheCore::a_row_goes`]).
    pub(crate) fn stays(&self, g: GlobalId) -> bool {
        if let Some(came) = self.came.get(self.at(g)) {
            return !came.promised && self.cut.is_none();
        }
        let whole = self.common.whole.load(Ordering::SeqCst);
        let settled = |it: &Waits| it.settled.get().is_some_and(|it| it.1 < whole);
        if let Some(shelf) = self.common.shelf(g) {
            return settled(&shelf.row(g).waits);
        }
        let part = self.common.parts.with(g.0);
        let row = part.and_then(|it| it.rows.get((g.0 - it.first) as usize)?.get());
        row.is_some_and(|it| match it.kernel {
            KernelRef::Waiting(n) => settled(self.common.waits(n)),
            _ => true,
        })
    }

    fn settled_or_not<'t>(&'t self, row: &'t Global) -> &'t Global {
        match row.kernel {
            KernelRef::Waiting(n) => (self.common.waits(n).settled.get())
                .filter(|(_, load)| self.sees_the_load(*load))
                .map_or(row, |(settled, _)| settled),
            _ => row,
        }
    }

    /// The rows of the constructors or fields of the type `of`. It relies on a declaration's rows being entered together: it reads on from the type's row while the rows are types,
    /// constructors or fields of the same file.
    pub(crate) fn members_of(&self, of: GlobalId) -> impl Iterator<Item = &Global> {
        use crate::scope::GlobalKind::{Con, Field, Record, Sort};
        let file = self.as_it_is(of).map(|row| row.site.file);
        let behind = (of.0 + 1..).map_while(|g| self.as_it_is(GlobalId(g)));
        let of_types = move |row: &&Global| {
            Some(row.site.file) == file
                && matches!(row.kind, Sort | Record | Con { .. } | Field { .. })
        };
        let its = move |row: &&Global| matches!(row.kind, Con { sort: it } | Field { record: it, .. } if it == of);
        behind.take_while(of_types).filter(its)
    }

    /// The row `g`, whatever the stand.
    pub(super) fn as_it_is(&self, g: GlobalId) -> Option<&Global> {
        match self.rows.get(self.at(g)) {
            Some(row) => row.get(),
            None => self.set_aside_as(g),
        }
    }

    pub(super) fn rows_set_aside(&self) -> impl Iterator<Item = (GlobalId, &Global)> {
        (self.common.parts.from(0))
            .flat_map(|part| (part.first..).map(GlobalId).zip(&part.rows))
            .filter_map(|(g, cell)| Some((g, self.settled_or_not(cell.get()?))))
    }

    /// The rows on the shelves, of the module `of` or of all.
    pub(super) fn rows_on_shelves(
        &self,
        of: Option<crate::scope::FileId>,
    ) -> impl Iterator<Item = (GlobalId, &Global)> {
        let shelves =
            (self.common.shelves.from(0)).filter(move |it| of.is_none_or(|of| of == it.file()));
        (shelves.flat_map(|it| it.ids().map(GlobalId)))
            .filter_map(|g| Some((g, self.set_aside_as(g)?)))
    }

    pub(super) fn rows_off_the_shelves(&self) -> impl Iterator<Item = &GlobalId> {
        self.common.off_the_shelves.iter()
    }

    /// The file that declares `g`.
    pub(crate) fn file_of(&self, g: GlobalId) -> crate::scope::FileId {
        match self.common.shelf(g) {
            Some(shelf) => shelf.file(),
            None => self.whether_it_waits_or_not(g).site.file,
        }
    }

    /// The part of the module `k` is opened.
    pub(crate) fn shelves(
        &mut self,
        (part, k): (crate::session::tree::Part, usize),
        scope: &mut GlobalTable,
    ) -> Arc<Shelf> {
        let all = &*self.common;
        let ids = |rows: u32| {
            let rows = rows.next_multiple_of(STEP);
            let first = SHELVES + all.spent_on_shelves.fetch_add(rows, Ordering::Relaxed);
            assert!(
                rows < LANES - first,
                "a fault in antt, not in your text: the parts have more names than there are ids; please report this"
            );
            first
        };
        let shelf = Arc::new(Shelf::of(part, k, ids));
        if !shelf.ids().is_empty() {
            all.shelves.add(shelf.ids(), &shelf);
            scope.shelves(&shelf);
            let by_name = all.shelves_by_name.write();
            (by_name.unwrap_or_else(PoisonError::into_inner))
                .insert(shelf.part.1.module.clone(), Arc::clone(&shelf));
        }
        shelf
    }

    /// The cluster `k` of the part has entered: its rows stand for its items from now on.
    pub(crate) fn off_the_shelf(
        &mut self,
        globals: &Globals,
        (shelf, k): (&Shelf, u32),
    ) -> Result<(), String> {
        for g in shelf.rows_of(k) {
            let it = shelf.row(g);
            shelf.damaged.get().cloned().map_or(Ok(()), Err)?;
            if shelf.is_a_definition(g) {
                let d = globals.lookup(&it.waits.it.name);
                self.settle(globals, g.0, Some(d.expect("held to its cluster")))?;
            } else {
                let module = &shelf.part.1.module;
                let row = (&it.row, &*it.entry.name);
                let kernel = crate::artifact::member_that_came(globals, self, row, module)?;
                self.lists_the_row_of(g, kernel, !it.row.module.blocks.is_empty());
                let row = Box::new(Global {
                    kernel,
                    ..it.row.clone()
                });
                assert!(it.waits.settled.set((row, self.this_load())).is_ok());
                if let crate::scope::GlobalKind::Field { record, index, .. } = it.row.kind
                    && let Some(KernelRef::Record(r)) = self.filled(record).map(|it| it.kernel)
                {
                    self.fields.insert((r, index), g);
                }
            }
            self.common.off_the_shelves.push(g);
        }
        debug_assert!(
            shelf.rows_of(k).all(|g| shelf.row(g).memo.rhash.get()
                == Some(&self.unwatched(|| crate::incr::key::rhash(self, globals, g)))),
            "the hash that a part states for a row is the hash of the row with its item"
        );
        Ok(())
    }

    /// A module whose part has a row that could not be read, and why.
    pub(crate) fn a_shelf_is_damaged(&self) -> Option<(usize, String)> {
        (self.common.shelves.from(0)).find_map(|it| Some((it.module(), it.damaged.get()?.clone())))
    }

    pub(super) fn parts(&self) -> impl Iterator<Item = &Shared> {
        self.common.parts.from(0).chain([&**self])
    }

    fn about(&self, kind: usize, id: u32) -> impl Iterator<Item = &Shared> {
        let aside = (self.is_a_part.then(|| self.common.about[kind].get(id))).flatten();
        let aside = aside.into_iter().flatten().map_while(OnceLock::get);
        std::iter::once(&**self).chain(aside.map(|part| &**part))
    }

    /// The parts that can say something of the data declaration `x`.
    pub(crate) fn about_data(&self, x: u32) -> impl Iterator<Item = &Shared> {
        self.about(0, x)
    }

    fn about_item(&self, item: (u8, u32, u32)) -> impl Iterator<Item = &Shared> {
        self.about(usize::from(item.0 == 3), item.1)
    }

    pub(super) fn in_a_block(&self, item: (u8, u32, u32)) -> Option<GlobalId> {
        match item {
            (0, d, _) => (self.in_blocks.get(&item).copied())
                .or_else(|| self.common.definitions_in_blocks.get(d).map(GlobalId)),
            _ => (self.about_item(item)).find_map(|part| part.in_blocks.get(&item).copied()),
        }
    }

    pub(super) fn row_of_another_item(&self, item: (u8, u32, u32)) -> Option<GlobalId> {
        (self.about_item(item)).find_map(|part| part.rows_of_other_items.get(&item).copied())
    }

    /// In-memory C116 Layer 3a lookup of choice marks by kernel item.
    /// Reads raw rows directly without calling `looks_at`, `whether_it_waits_or_not`, or `Table::get`,
    /// so it neither triggers `row_missed` nor records a cache read before Layer 3b.
    pub(crate) fn choice_marks_for(
        &self,
        wanted: &[KernelRef],
    ) -> Option<(GlobalId, antt_tree::made::ChoiceMarks)> {
        for w in wanted {
            let Some(key) = w.key() else {
                continue;
            };
            let g = match key {
                (0, d, _) => self
                    .rows_of_definitions
                    .get(d)
                    .or_else(|| self.common.rows_of_definitions.get(d).map(GlobalId)),
                item => self.row_of_another_item(item),
            };
            let Some(g) = g else {
                continue;
            };
            if self.cut.is_some()
                && self
                    .came
                    .get(self.at(g))
                    .is_some_and(|came| self.was_there(*came) != [true; 2])
            {
                continue;
            }
            let (part, at) = self.part(g);
            let Some(marks) = part.choice_marks.get(&g) else {
                continue;
            };
            let Some(row) = part.rows.get(at).and_then(|c| c.get()) else {
                continue;
            };
            if row.kernel == marks.0 && wanted.contains(&row.kernel) {
                return Some((g, marks.1.clone()));
            }
        }
        None
    }

    /// In-memory C116 Layer 3a lookup of choice marks for a specific row `g` without triggering `row_missed`.
    pub(crate) fn choice_marks_at(&self, g: GlobalId) -> antt_tree::made::ChoiceMarks {
        if self.cut.is_some()
            && self
                .came
                .get(self.at(g))
                .is_some_and(|came| self.was_there(*came) != [true; 2])
        {
            return antt_tree::made::ChoiceMarks::default();
        }
        let (part, at) = self.part(g);
        let Some(marks) = part.choice_marks.get(&g) else {
            return antt_tree::made::ChoiceMarks::default();
        };
        let Some(row) = part.rows.get(at).and_then(|c| c.get()) else {
            return antt_tree::made::ChoiceMarks::default();
        };
        if row.kernel == marks.0 {
            marks.1.clone()
        } else {
            antt_tree::made::ChoiceMarks::default()
        }
    }

    /// The row that stands for one of `wanted`, which are forms of one item. It is noted as a row from [`Table::get`] is.
    #[track_caller]
    pub(crate) fn row_that_is(&self, wanted: &[KernelRef]) -> Option<(GlobalId, &Global)> {
        let listed = |it: &KernelRef| match it.key()? {
            (0, d, _) => self.row_of_definition(DefId(d)),
            item => self.listed_by_now(self.row_of_another_item(item)?),
        };
        let looks = self.promised_looks();
        let is_it =
            |g: &GlobalId| (self.filled(*g)).is_some_and(|row| wanted.contains(&row.kernel));
        let found = wanted.iter().filter_map(listed).find(is_it);
        self.promised_looks_are(looks);
        found.map(|g| (g, self.whether_it_waits_or_not(g)))
    }

    /// [`Shared::fields`]
    pub(crate) fn field(&self, of: (RecordId, u32)) -> Option<&GlobalId> {
        self.about(1, of.0.0).find_map(|part| part.fields.get(&of))
    }

    /// [`Shared::derived`]
    pub(crate) fn derived_for_sort(&self, of: (u32, u32)) -> Option<&SortDerived> {
        self.about_data(of.0).find_map(|part| part.derived.get(&of))
    }

    pub(crate) fn derived_for_data(
        &self,
        x: u32,
    ) -> impl Iterator<Item = (&(u32, u32), &SortDerived)> {
        (self.about_data(x)).flat_map(move |part| part.derived.range((x, 0)..=(x, u32::MAX)))
    }

    pub(crate) fn all_derived(&self) -> impl Iterator<Item = (&(u32, u32), &SortDerived)> {
        let aside = self.common.with_derived.iter().map(|part| &**part);
        aside.chain([&**self]).flat_map(|part| &part.derived)
    }

    /// [`Shared::data_sigs`]
    pub(crate) fn data_sig(&self, x: DataId) -> Option<&antt_terms::data::DataSig> {
        self.about_data(x.0).find_map(|part| part.data_sigs.get(&x))
    }

    /// [`Shared::assumed`]
    pub(crate) fn assumed_as(&self, d: u32) -> Option<&Assumed> {
        (self.assumed.get(&d)).or_else(|| Some(&self.common.assumed.get(d)?.get()?.1))
    }

    pub(crate) fn all_assumed(&self) -> impl Iterator<Item = (&u32, &Assumed)> {
        let aside = |d: &u32| self.common.assumed.get(*d)?.get().map(|it| (&it.0, &it.1));
        (self.common.all_assumed.iter().filter_map(aside)).chain(&self.assumed)
    }

    /// [`Shared::axioms`]
    pub(crate) fn is_an_axiom(&self, d: u32) -> bool {
        let aside = || Some(self.common.assumed.get(d)?.get()?.2);
        self.axioms.contains(&d) || aside() == Some(true)
    }

    /// How many definitions have no body, and how many of them are axioms.
    pub(crate) fn with_no_body(&self) -> [usize; 2] {
        // (the axioms first: both only rise)
        let axioms = self.axioms.len() + self.common.axioms.load(Ordering::Acquire);
        [self.assumed.len() + self.common.all_assumed.len(), axioms]
    }

    pub(crate) fn refused_bodies(&self) -> RwLockReadGuard<'_, crate::hash::TextSet<String>> {
        (self.common.refused_bodies.read()).unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn refused_bodies_mut(&self) -> RwLockWriteGuard<'_, crate::hash::TextSet<String>> {
        (self.common.refused_bodies.write()).unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn by_need(&self) -> RwLockReadGuard<'_, crate::by_need::Entered> {
        (self.common.by_need.read()).unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn by_need_if_any(&self) -> Option<RwLockReadGuard<'_, crate::by_need::Entered>> {
        (self.common.goes_by_need.load(Ordering::Acquire)).then(|| self.by_need())
    }

    pub(crate) fn by_need_mut(&mut self) -> RwLockWriteGuard<'_, crate::by_need::Entered> {
        self.common.goes_by_need.store(true, Ordering::Release);
        self.common
            .unpublished
            .store(self.is_a_part, Ordering::SeqCst);
        (self.common.by_need.write()).unwrap_or_else(PoisonError::into_inner)
    }

    /// A load begins. It gives its number.
    pub(crate) fn this_load(&self) -> usize {
        (self.common.unpublished).store(self.is_a_part, Ordering::SeqCst);
        self.common.whole.load(Ordering::SeqCst)
    }

    /// Its rows are set aside.
    pub(crate) fn this_load_is_whole(&self) {
        self.common.whole.fetch_add(1, Ordering::SeqCst);
    }

    fn sees_the_load(&self, load: usize) -> bool {
        !self.is_a_walks || load < self.common.whole.load(Ordering::SeqCst)
    }

    /// Of a name that was just found in the kernel: whether another thread's load is bringing it.
    pub(super) fn is_coming(&self, whole: &str) -> bool {
        self.is_a_walks && self.a_load_is_unpublished() && {
            let by_need = self.by_need();
            let came = |item| {
                by_need
                    .entered_with(item)
                    .is_some_and(|it| self.sees_the_load(it))
            };
            by_need.late_owner_for_a_walk(whole).is_some()
                || by_need.named(whole).is_some_and(|item| !came(item))
        }
    }

    /// Whether what is being loaded shows in part. Then whoever has found something loaded waits for the loader before going by it.
    pub(crate) fn a_load_is_unpublished(&self) -> bool {
        self.common.unpublished.load(Ordering::SeqCst)
    }

    pub(crate) fn a_row_was_missed(&self) -> bool {
        self.common.row_missed.load(Ordering::Relaxed)
    }

    pub(crate) fn some_sets_wait(&self) -> bool {
        self.common.some_sets_wait.load(Ordering::Relaxed)
    }

    pub(crate) fn rests(&self) -> &crate::carried::Wholes {
        &self.common.rests
    }

    pub(crate) fn is_in_parts(&self) -> bool {
        self.is_a_part
    }

    /// The index of the rows that were set aside is brought up to date. It gives the first id of this table's own part. `None`: there are no parts.
    pub(crate) fn names_below_are_indexed(&self, globals: &Globals) -> Option<u32> {
        let all = &*self.common;
        if !self.is_a_part {
            return None;
        }
        if all.parts_named.load(Ordering::Acquire) < all.parts.len() {
            let mut names = all.names.write().unwrap_or_else(PoisonError::into_inner);
            for part in all.parts.from(names.1) {
                let ids = (part.first..).map(GlobalId).zip(&part.rows);
                let mut here: Map<Arc<str>, GlobalId> = Map::default();
                for (g, _) in ids.filter(|(_, cell)| cell.get().is_some()) {
                    here.insert(self.stable_name(globals, g), g);
                }
                names.0.absorb(here);
                names.1 += 1;
            }
            all.parts_named.store(names.1, Ordering::Release);
        }
        Some(self.first)
    }

    // ------------------------------------------------------------------------ the kernel's items, by who brought them

    /// How many items have come through this table: a mark for [`Table::came_since`].
    pub(crate) fn items_so_far(&self, globals: &Globals) -> usize {
        self.log.items.len() + globals.tail().len()
    }

    fn since<'t>(&'t self, globals: &'t Globals, mark: usize) -> impl Iterator<Item = ItemRef> {
        let (settled, tail) = (&self.log.items, globals.tail());
        let open = mark.saturating_sub(settled.len()).min(tail.len());
        (settled[mark.min(settled.len())..]
            .iter()
            .chain(&tail[open..]))
        .copied()
    }

    /// The items that have come through this table since `mark`: the definitions, the data declarations, the records, each by rising id.
    pub(crate) fn came_since(&self, globals: &Globals, mark: usize) -> Vec<ItemRef> {
        let mut came = Vec::from_iter(self.since(globals, mark));
        came.sort_unstable_by_key(|it| kind_and_id(*it));
        came
    }

    pub(crate) fn anything_came_since(&self, globals: &Globals, mark: usize) -> bool {
        self.items_so_far(globals) > mark
    }

    pub(super) fn definitions_since(&self, globals: &Globals, mark: usize) -> usize {
        (self
            .since(globals, mark)
            .filter(|it| matches!(it, ItemRef::Def(_))))
        .count()
    }

    /// These have settled.
    pub(crate) fn came(&mut self, items: &[ItemRef]) {
        if self.log.stands {
            let now = self.stamp();
            (self.came_lately).extend(items.iter().map(|it| (*it, now)));
        }
        self.came_whatever_the_stand(items);
    }

    pub(crate) fn came_whatever_the_stand(&mut self, items: &[ItemRef]) {
        if let Some(whose) = self.log.whose {
            for item in items {
                let (kind, id) = kind_and_id(*item);
                self.common.whose[kind].set(id, whose);
            }
        }
        self.log.items.extend(items);
    }

    /// `Globals::end_group`. What settles by it is noted.
    pub(crate) fn end_group(&mut self, globals: &mut Globals, keep: bool, is_the_last: bool) {
        let tail = (keep && is_the_last).then(|| globals.tail().to_vec());
        assert_eq!(globals.end_group(keep), keep);
        if let Some(tail) = tail.filter(|_| globals.tail().is_empty()) {
            self.came(&tail);
        }
    }

    /// What settles from now on is this module's; `None`: nobody's.
    pub(crate) fn items_are(&mut self, module: Option<usize>) {
        self.log.whose = Some(module.map_or(0, |k| k as u32 + 1));
    }

    /// Holds the lists of what came to the kernel: an item that no list has would be missing from its module's file, and from the list of what rests on an axiom. `before`: the kernel's three lengths.
    #[expect(clippy::disallowed_methods, reason = "asked once, when a run is over")]
    pub(crate) fn has_listed_all_since(&self, globals: &Globals, before: [usize; 3]) {
        fn there<T>(all: antt_terms::published::Table<'_, T>, from: usize) -> Vec<u32> {
            (all.from(from).zip(from as u32..))
                .filter_map(|(row, id)| row.map(|_| id))
                .collect()
        }
        let came = [
            there(globals.defs(), before[0]),
            there(globals.datas(), before[1]),
            there(globals.records(), before[2]),
        ];
        for (ids, whose) in came.iter().zip(&self.common.whose) {
            assert!(
                ids.iter().all(|id| whose.get(*id).is_some()),
                "a fault in antt, not in your text: the kernel holds an item that no module has listed; please report this"
            );
        }
    }

    /// Whether it is of another module than what settles now.
    pub(crate) fn is_anothers(&self, item: ItemRef) -> bool {
        (self.whose(item).flatten()).is_some_and(|k| self.log.whose != Some(k as u32 + 1))
    }

    /// What the kernel holds by now is the build's own.
    pub(crate) fn the_build_has(&self, upto: [usize; 3]) {
        _ = self.common.the_builds.set(upto);
    }

    /// `None`: the build's own. `Some(None)`: nobody's, or another thread has loaded it and not yet said whose it is.
    pub(crate) fn whose(&self, item: ItemRef) -> Option<Option<usize>> {
        let (kind, id) = kind_and_id(item);
        let later = || (self.common.the_builds.get()).is_some_and(|it| id as usize >= it[kind]);
        let whose = (self.common.whose[kind].get(id)).or_else(|| later().then_some(0))?;
        Some(whose.checked_sub(1).map(|k| k as usize))
    }

    pub(super) fn version(&self) -> usize {
        self.log.items.len() + self.common.loads.load(Ordering::Acquire)
    }

    /// In parts, the index of functions by cases goes by what it is told.
    pub(super) fn tells(&self, index: &mut super::shown_calls::Index) {
        let told = self.log.told.replace(self.log.items.len());
        if self.is_a_part && told < self.log.items.len() {
            index.is_told(self.log.items[told..].iter().filter_map(|it| match it {
                ItemRef::Def(d) => Some(*d),
                _ => None,
            }));
        }
    }

    // ------------------------------------------------------------------------ parts

    /// An empty part that begins at `first`, under the session's settings.
    fn a_part(&self, globals: &Globals, first: u32) -> Shared {
        Shared {
            first,
            entered_as: self.common.a_list_of_fills(),
            is_a_part: true,
            folds: self.folds,
            heads: self.heads,
            parts_of_the_goal: self.parts_of_the_goal.clone(),
            types_within: self.types_within,
            computed_types: self.computed_types,
            normal_form_of: self.normal_form_of,
            #[cfg(test)]
            no_call_shown: self.no_call_shown,
            prim: self.prim,
            keeps_loaded_signatures: self.keeps_loaded_signatures,
            native_warnings: self.native_warnings.clone(),
            built_in_from_cache: self.built_in_from_cache.clone(),
            native_children: self.native_children.clone(),
            modules_of_an_entry: self.modules_of_an_entry.clone(),
            rows_of_definitions: ByDefinition {
                first: globals.defs().len() as u32,
                ..ByDefinition::default()
            },
            ..Shared::default()
        }
    }

    /// This table's part is replaced by an empty one at `first`, and every thread can read it from now on.
    fn publish(&mut self, globals: &Globals, scope: Option<&mut GlobalTable>, first: u32) {
        assert!(globals.tail().is_empty() && self.promised == 0);
        assert_eq!(
            self.len(),
            scope.as_ref().map_or(self.first as usize, |it| it.len())
        );
        assert!(
            !(LANES..FOR_LOADS).contains(&self.first) || self.first / LANE == first / LANE,
            "a fault in antt, not in your text: too many names came in at once for several threads. Try -j 1, and please report this"
        );
        self.index_data(globals);
        let all = Arc::clone(&self.common);
        match self.is_a_part {
            true => self.tells(&mut all.shown_calls_to_write()),
            false => {
                (all.shown_calls_to_write()).goes_by_what_it_is_told(globals.defs().len());
                self.log.told.set(self.log.items.len());
                all.whole.fetch_add(1, Ordering::SeqCst);
            }
        }
        let fresh = self.a_part(globals, first);
        let mut part = std::mem::replace(&mut **self, fresh);
        self.noted.clear();
        self.log.published = self.log.items.len();
        for (d, g) in std::mem::take(&mut part.rows_of_definitions).all() {
            all.rows_of_definitions.set_if_none(d, g);
        }
        for (d, assumed) in std::mem::take(&mut part.assumed) {
            let is_an_axiom = part.axioms.contains(&d);
            if all
                .assumed
                .at(d)
                .set(Box::new((d, assumed, is_an_axiom)))
                .is_ok()
            {
                let _alone = all.lanes.lock().unwrap_or_else(PoisonError::into_inner);
                all.all_assumed.push(d);
                all.axioms
                    .fetch_add(usize::from(is_an_axiom), Ordering::AcqRel);
            }
        }
        let mut about: crate::hash::Set<(usize, u32)> = Default::default();
        for (item, g) in part.in_blocks.sorted() {
            match item.0 {
                0 => all.definitions_in_blocks.set_if_none(item.1, g.0),
                kind => _ = about.insert((usize::from(kind == 3), item.1)),
            }
        }
        let others = part.rows_of_other_items.sorted();
        about.extend(others.map(|(item, _)| (usize::from(item.0 == 3), item.1)));
        about.extend(part.fields.sorted().map(|((r, _), _)| (1, r.0)));
        about.extend(part.derived.keys().map(|(x, _)| (0, *x)));
        about.extend(part.data_sigs.sorted().map(|(x, _)| (0, x.0)));
        (part.is_a_part, part.came, part.came_lately) = (true, Vec::new(), Default::default());
        // (not read once a part is published: settings are read from the table's own part, and definitions in blocks from `all`)
        (part.parts_of_the_goal, part.native_children) = Default::default();
        (part.native_warnings, part.built_in_from_cache) = Default::default();
        let others = part.in_blocks.sorted_where(|item| item.0 != 0);
        part.in_blocks = others.map(|(item, g)| (*item, *g)).collect();
        crate::hash::fit(&mut part.rows);
        crate::hash::fit(&mut part.memo);
        let ids = part.first..part.first + part.rows.len() as u32;
        let part = Arc::new(part);
        for (kind, id) in about.into_sorted() {
            let mut slots = all.about[kind].at(id).iter();
            assert!(
                slots.any(|slot| slot.set(Arc::clone(&part)).is_ok()),
                "more parts than three say something of one item"
            );
        }
        if !part.derived.is_empty() {
            let _alone = all.lanes.lock().unwrap_or_else(PoisonError::into_inner);
            all.with_derived.push(Arc::clone(&part));
        }
        scope.into_iter().for_each(|scope| scope.set_aside(first));
        if !ids.is_empty() || !part.derived.is_empty() || !part.fields.is_empty() {
            all.parts.add(ids, &part);
            #[cfg(test)]
            meanwhile();
        }
    }

    fn next_step(&self) -> u32 {
        (self.len() as u32).next_multiple_of(STEP)
    }

    /// All that this table holds can be read by every thread from now on. It stays set for its module.
    pub(crate) fn set_aside(&mut self, globals: &Globals, scope: &mut GlobalTable) {
        let no_rows = self.rows.is_empty() && self.derived.is_empty() && self.assumed.is_empty();
        if self.is_a_part && no_rows && self.log.published == self.log.items.len() {
            return;
        }
        let (module, reaches_a_hole) = (self.set_for_no_module(), self.reaches_a_hole);
        let late = std::mem::take(&mut self.out_of_turn);
        self.publish(globals, Some(scope), self.next_step());
        self.set_for(module);
        (self.reaches_a_hole, self.out_of_turn) = (reaches_a_hole, late);
    }

    pub(crate) fn set_aside_if_in_parts(&mut self, globals: &Globals, scope: &mut GlobalTable) {
        if self.is_a_part {
            self.set_aside(globals, scope);
        }
    }

    /// Said by whoever has the loader, before it is given back. If it is given up, every walk is to come and hear of that.
    pub(crate) fn all_is_published(&self, loader: &crate::by_need::Loader) {
        if self.a_load_is_unpublished() {
            self.common.loads.fetch_add(1, Ordering::AcqRel);
            let is_whole = usize::from(loader.given_up.is_none());
            self.common.whole.fetch_add(is_whole, Ordering::SeqCst);
        }
        // (also what was opened before there were walks)
        let by_need = self.common.by_need.write();
        (by_need.unwrap_or_else(PoisonError::into_inner)).all_is_open();
        (self.common.unpublished).store(loader.given_up.is_some(), Ordering::SeqCst);
    }

    /// The tables for a walk through the module that this one is set for. This one is then set for none.
    pub(crate) fn for_a_walk(
        &mut self,
        globals: &Globals,
        scope: &mut GlobalTable,
    ) -> (Table, GlobalTable) {
        self.set_aside(globals, scope);
        let first = self.common.a_lane();
        let mut walk = Table {
            shared: Arc::new(self.a_part(globals, first)),
            common: Arc::clone(&self.common),
            ..Table::default()
        };
        walk.set_for(self.set_for_no_module());
        (walk.reaches_a_hole, walk.log.whose) = (self.reaches_a_hole, self.log.whose);
        walk.is_a_walks = true;
        (walk, scope.beside(first))
    }

    pub(crate) fn is_asked_under(&mut self, opts: &crate::session::CheckOptions) {
        (self.types_within, self.computed_types) = (opts.types_within, opts.computed_types);
        self.normal_form_of = opts.normal_form_of;
    }

    /// A table for a scope check that elaborates nothing, on another thread. [`Table::reading_is_over`] takes its first id back.
    pub(crate) fn for_a_reading(
        &mut self,
        globals: &Globals,
        scope: &mut GlobalTable,
    ) -> GlobalTable {
        self.set_aside(globals, scope);
        scope.beside(self.common.a_lane())
    }

    pub(crate) fn reading_is_over(&self, first: u32) {
        self.common.lane_is_free(first);
    }

    /// The walk is over, and every thread can read its rows.
    pub(crate) fn ends_its_walk(&mut self, globals: &Globals, scope: &mut GlobalTable) {
        self.set_aside(globals, scope);
        self.common.lane_is_free(self.first);
    }

    /// The walk is over, and its rows stay its own. `globals` alone sees its items.
    pub(crate) fn ends_its_walk_apart(&mut self, globals: &Globals) {
        drop(self.shown_calls_now(globals));
        self.common.lane_is_free(self.next_step());
    }

    /// What came through `walk`, which has ended, counts as having come through this table.
    pub(crate) fn takes_over(&mut self, walk: &mut Table) {
        self.out_of_turn.absorb(walk.out_of_turn.clone());
        self.log.whose = walk.log.whose;
        (self.asked_of_the_unopened).set(walk.asked_of_the_unopened.get());
        self.tells(&mut self.common.shown_calls_to_write());
        let all_published = self.log.published == self.log.items.len();
        self.log.items.append(&mut walk.log.items);
        self.log.told.set(self.log.items.len());
        if all_published {
            self.log.published = self.log.items.len();
        }
    }

    /// A load begins in the middle of a walk: what it brings is other modules', and goes into a part of its own.
    pub(crate) fn loads_apart(
        &mut self,
        globals: &Globals,
        scope: Option<&mut GlobalTable>,
    ) -> Aside {
        let first = match self.common.spent_on_loads.swap(u32::MAX, Ordering::SeqCst) {
            u32::MAX => self.common.a_lane(),
            spent => FOR_LOADS + spent,
        };
        let part = Arc::new(self.a_part(globals, first));
        Aside {
            shared: std::mem::replace(&mut self.shared, part),
            noted: std::mem::take(&mut self.noted),
            cut: self.cut.take(),
            stands: std::mem::take(&mut self.log.stands),
            scope: scope.map(|scope| {
                let fresh = scope.beside(first);
                std::mem::replace(scope, fresh)
            }),
        }
    }

    pub(crate) fn has_loaded_apart(
        &mut self,
        globals: &Globals,
        mut scope: Option<&mut GlobalTable>,
        own: Aside,
    ) {
        let next = self.next_step();
        self.publish(globals, scope.as_deref_mut(), next);
        match next.checked_sub(FOR_LOADS) {
            Some(spent) => self.common.spent_on_loads.store(spent, Ordering::SeqCst),
            None => self.common.lane_is_free(next),
        }
        (self.shared, self.noted, self.cut) = (own.shared, own.noted, own.cut);
        self.log.stands = own.stands;
        if let (Some(scope), Some(own)) = (scope, own.scope) {
            *scope = own;
        }
    }
}

/// The definitions among `items`.
pub(crate) fn definitions(items: &[ItemRef]) -> impl Iterator<Item = DefId> {
    items.iter().filter_map(|it| match it {
        ItemRef::Def(d) => Some(*d),
        _ => None,
    })
}

#[cfg(test)]
thread_local! {
    /// What another thread does, once, at the next place that asks ([`meanwhile`]).
    pub(crate) static MEANWHILE: std::cell::Cell<Option<Box<dyn FnOnce()>>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
pub(crate) fn meanwhile() {
    MEANWHILE.take().into_iter().for_each(|it| it());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic = "too many names"]
    fn no_part_writes_in_the_next_run_of_ids() {
        assert!(end_of_ids(LANES).next_multiple_of(STEP) < LANES + LANE);
        let mut scope = GlobalTable::default().beside(LANES + LANE - STEP - 1);
        let row = || crate::scope::GlobalEntry {
            name: "x".into(),
            kind: crate::scope::GlobalKind::Set,
            site: crate::scope::Site {
                file: crate::scope::FileId(1),
                span: crate::span::Span::at(0),
            },
        };
        assert_eq!(scope.push(row()), GlobalId(LANES + LANE - STEP - 1));
        scope.push(row());
    }

    fn ends((table, scope): &mut (Table, GlobalTable), globals: &Globals, home: &str) {
        let row = Global {
            name: "x".into(),
            kind: crate::scope::GlobalKind::Set,
            site: crate::scope::Site {
                file: crate::scope::FileId(1),
                span: crate::span::Span::at(0),
            },
            kernel: KernelRef::Set,
            level_names: Vec::new(),
            level_bounds: Default::default(),
            telescope: Default::default(),
            determined: Vec::new(),
            module: Default::default(),
            home: Some(home.into()),
            set: Default::default(),
            unfoldable: false,
            private: false,
            axiom: false,
            pattern: false,
            instance: false,
            lends: Vec::new(),
        };
        table.enter_row(scope, row);
        table.ends_its_walk(globals, scope);
    }

    /// While `B`'s part is being set aside, another walk indexes it, and `C` ends. Whoever asks next finds `C`'s row.
    #[test]
    fn a_part_is_indexed_whatever_is_being_set_aside_beside_it() {
        let mut globals =
            crate::session::kernel::judged(Globals::on(antt_terms::StackBudget::UNLIMITED));
        let (mut table, mut scope) = (Table::default(), GlobalTable::default());
        let [mut a, mut b, mut c] = [(); 3].map(|()| table.for_a_walk(&globals, &mut scope));
        ends(&mut a, &globals, "A.");
        let (hand, found) = (globals.hand(), Arc::new(AtomicBool::new(false)));
        let says = Arc::clone(&found);
        let act = move || {
            a.0.names_below_are_indexed(&hand);
            ends(&mut c, &hand, "C.");
            c.0.names_below_are_indexed(&hand);
            says.store(c.0.common.named("C.x").is_some(), Ordering::SeqCst);
        };
        MEANWHILE.set(Some(Box::new(act)));
        ends(&mut b, &globals, "B.");
        assert!(found.load(Ordering::SeqCst));
    }
}
