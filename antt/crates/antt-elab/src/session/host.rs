// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What the core sees of the session. A look goes through [`Seen`], which lists its read, or says at its lint why it lists none.
//! What the core's machines read of `item`, `late` and `bindings` is listed by `has_read`.

use super::*;
use crate::appended::Appended;
use crate::directory::DataInfo;
use crate::elab::seen::Seen;
use crate::sparse::Sparse;
use crate::trees::rows;
use antt_terms::globals::{DefBody, ItemRef};
use antt_terms::syntax::{DataId, DefId, RecordId};
use antt_tree::finding;
use antt_tree::ids::{Item, Ref, Sort, Table as Of};
use antt_tree::looks::{Around, Glance, Late, Looks, Mark, Prim, at_home};
use antt_tree::made::{Answer, Part};
use antt_tree::names::Made;
use antt_tree::rows::{Derived, Kernel, Row};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};

/// The rows that groups have read lately. Past so many, the groups to come begin anew.
#[derive(Default)]
pub(crate) struct ForTheCore(Mutex<Arc<Rows>>);
const MANY: usize = 1 << 16;
const MET: u32 = 9;

impl ForTheCore {
    pub(crate) fn a_row_goes(&self, g: GlobalId) {
        let mut now = self.0.lock().expect("no panic");
        if now.glances.get(g.0).and_then(OnceLock::get).is_some() {
            *now = Arc::default();
        }
    }

    fn now(&self) -> Arc<Rows> {
        let mut now = self.0.lock().expect("no panic");
        let many = now.made.load(Relaxed) > MANY;
        let before = many.then(|| std::mem::take(&mut *now));
        let kept = Arc::clone(&now);
        drop((now, before));
        kept
    }
}

/// Rows as the core reads them, made once for all threads. A row that stands for an item never changes while it does.
#[derive(Default)]
struct Rows {
    made: AtomicUsize,
    rows: Sparse<OnceLock<Box<(KernelRef, Row)>>>,
    constructors: Sparse<OnceLock<Box<[Item]>>>,
    glances: Sparse<OnceLock<Glance>>,
    /// the glances of the lists asked for last, each up to its first instance that may not stay
    lists: Mutex<VecDeque<(Vec<Item>, Vec<Glance>)>>,
}

const LISTS: usize = 32;

enum On<'a> {
    Group(RefCell<&'a mut Elaborating>),
    /// text that is read to be shown, of which nothing is put
    Apart(Seen<'a>),
}

pub(crate) struct Host<'a> {
    on: On<'a>,
    ast: &'a crate::ast::Ast,
    /// the names by which a test's fault can name the group
    #[cfg(test)]
    pub(super) declares: Vec<String>,
    around: Around,
    kept: Arc<Rows>,
    /// kept rows of other modules that were looked at lately, each with the watch that noted the look: another look lists nothing new
    met: [Cell<(u32, u64)>; 1 << MET],
    /// what is handed out and kept nowhere else
    rows: Appended<Row>,
    derived: Appended<(Sort, Derived)>,
    names: Appended<Arc<str>>,
    bytes: Appended<Vec<u8>>,
    /// what holds the body that this run owes
    promised: Option<DefId>,
    /// of the call that ended last
    pub(super) took: std::cell::Cell<u64>,
    /// what stopped the reading apart was no limit
    pub(crate) needs_a_group: std::cell::Cell<bool>,
    /// the ids that the group was given
    own: RefCell<Vec<ItemRef>>,
}

fn old(Ref(table, id): Ref) -> ItemRef {
    match table {
        Of::Def => ItemRef::Def(DefId(id)),
        Of::Data => ItemRef::Data(DataId(id)),
        Of::Record => ItemRef::Record(RecordId(id)),
    }
}

fn new(it: ItemRef) -> Ref {
    match it {
        ItemRef::Def(d) => Ref(Of::Def, d.0),
        ItemRef::Data(x) => Ref(Of::Data, x.0),
        ItemRef::Record(r) => Ref(Of::Record, r.0),
    }
}

pub(super) fn old_limit(it: finding::Limit) -> Limit {
    use finding::Limit as L;
    match it {
        L::Steps => Limit::Steps,
        L::Toil => Limit::Toil,
        L::Bytes => Limit::Bytes,
        L::Rows | L::ForAll => Limit::Rows,
        L::Stack => Limit::Stack,
        L::Ids => Limit::Ids,
        L::Arena => Limit::Arena,
        L::Memory => Limit::Memory,
        L::Body => Limit::Body,
    }
}

/// A body of more nodes is not written before it is opened.
const SHORT: usize = 24;

const HELD: &str = "the core names only what its group can see";

impl<'a> Host<'a> {
    /// Inside [`Elaborating::admit_group`], in a session with a kernel behind it.
    pub(super) fn new(el: &'a mut Elaborating, group: &'a Scoped) -> Host<'a> {
        let told = match &group.kind {
            ScopedKind::Mutual(members) if !members.is_empty() => &members[0],
            _ => group,
        };
        let (rows, derived, names, bytes, own) = Default::default();
        Host {
            promised: match &el.ahead.turn {
                ahead::Turn::OnAHand(it, _) => Some(it.held),
                _ => None,
            },
            took: Default::default(),
            needs_a_group: Default::default(),
            ast: &told.ast,
            #[cfg(test)]
            declares: Default::default(),
            around: Around {
                prefix: el.kernel_prefix.clone(),
                blocks: rows::blocks(&el.stands_here.blocks.blocks),
            },
            kept: el.table.common.for_the_core.now(),
            met: [const { Cell::new((u32::MAX, 0)) }; _],
            on: On::Group(RefCell::new(el)),
            rows,
            derived,
            names,
            bytes,
            own,
        }
    }

    pub(crate) fn apart(
        seen: Seen<'a>,
        ast: &'a crate::ast::Ast,
        blocks: &crate::elab::ModulePrefix,
    ) -> Host<'a> {
        let (rows, derived, names, bytes, own) = Default::default();
        Host {
            promised: None,
            took: Default::default(),
            needs_a_group: Default::default(),
            ast,
            #[cfg(test)]
            declares: Default::default(),
            around: Around {
                prefix: seen.prefix().to_string(),
                blocks: rows::blocks(&blocks.blocks),
            },
            #[expect(
                clippy::disallowed_methods,
                reason = "rows that are kept are read through `Seen::row` first"
            )]
            kept: seen.parts().0.common.for_the_core.now(),
            met: [const { Cell::new((u32::MAX, 0)) }; _],
            on: On::Apart(seen),
            rows,
            derived,
            names,
            bytes,
            own,
        }
    }

    pub(super) fn el(&self) -> &RefCell<&'a mut Elaborating> {
        match &self.on {
            On::Group(el) => el,
            // (the text needs a definition of its own, so it is not read)
            On::Apart(_) => {
                self.needs_a_group.set(true);
                antt_values::limit::limit(antt_values::Limit::Steps)
            }
        }
    }

    fn with<T>(&self, look: impl FnOnce(&Table, &Globals, &crate::incr::Recorder) -> T) -> T {
        match &self.on {
            On::Group(el) => {
                let el = el.borrow();
                look(&el.table, &el.globals, &el.recorder)
            }
            On::Apart(seen) => {
                #[expect(clippy::disallowed_methods, reason = "each look lists its own read")]
                let (table, globals, recorder) = seen.parts();
                look(table, globals, recorder)
            }
        }
    }

    /// Whether `whole` is one name of the module or lies in one of its named blocks, or is a name that antt made below such a one.
    fn declares(&self, table: &Table, whole: &str) -> bool {
        let written = whole.split(".@").next().unwrap_or(whole);
        let own = written.strip_prefix(&self.around.prefix);
        let block = |it: (_, _)| table.home.ways.is_an_outermost_block(it.0);
        own.is_some_and(|it| it.split_once('.').is_none_or(block))
    }

    fn seen<T>(&self, look: impl FnOnce(Seen<'_>) -> T) -> T {
        self.with(|table, globals, recorder| {
            let look = || look(Seen::new(table, globals, recorder));
            // (hashing what was read can stop at a body that is not loaded)
            at_the_door(recorder, look)
        })
    }

    /// The glance, and whether it may be kept.
    #[expect(
        clippy::disallowed_methods,
        reason = "the read of the instances in scope holds the hash of each row, and the key cites those that a late line brings"
    )]
    fn glance(&self, instance: Item) -> (Glance, bool) {
        use antt_terms::syntax::Tm;
        if let Some(kept) = self.kept.glances.get(instance.0).and_then(OnceLock::get) {
            return (*kept, true);
        }
        let (found, stays) = self.with(|table, globals, _| {
            let row = table.instance_in_scope(GlobalId(instance.0));
            let named = !row.private && Made::Generated.above(&row.name).is_none();
            let (KernelRef::Def(d) | KernelRef::Sealed(d)) = row.kernel else {
                return ((None, named), false);
            };
            let (mut ty, mut class) = (globals.def(d).map(|it| it.ty), None);
            let stays = ty.is_some() && table.stays(GlobalId(instance.0));
            while let Some(it) = ty {
                ty = match globals.terms().get(it) {
                    Tm::Pi(_, dom, _) if let Tm::PrfType(_) = globals.terms().get(dom) => None,
                    Tm::Pi(_, _, rest) | Tm::SubTy(rest, ..) | Tm::App(rest, _) => Some(rest),
                    Tm::RecordTy(r, _) => class.replace(Kernel::Record(r.0)).and(None),
                    Tm::DataTy(it, _) => class.replace(rows::kernel(KernelRef::Sort(it))).and(None),
                    _ => None,
                };
            }
            ((class, named), stays)
        });
        if stays {
            _ = self.kept.glances.at(instance.0).set(found);
        }
        (found, stays)
    }

    /// The copy can hold a body that another thread has checked and not yet published. What that names is not in view, and the run stops as at a body that has not come.
    #[expect(
        clippy::disallowed_methods,
        reason = "a no is felt as a limit, so nothing is kept"
    )]
    fn is_in_view(&self, it: ItemRef) {
        if self.with(|_, g, _| g.items().name_of(it).is_none()) && !self.own.borrow().contains(&it)
        {
            self.felt(finding::Limit::Body);
            antt_values::limit::limit(antt_values::Limit::Body)
        }
    }

    /// A fault that a test has put into the group: at its first look, or where it first puts an item.
    #[cfg(test)]
    fn a_tests_fault(&self, places: &[FaultAt]) {
        let On::Group(el) = &self.on else { return };
        let el = el.borrow();
        let due = |at: &&FaultAt| **at != FaultAt::Trial || el.in_a_trial.is_some();
        for name in &self.declares {
            places
                .iter()
                .filter(due)
                .for_each(|at| el.cx().fault_here(*at, name));
        }
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the core hands in what its machine has read (`has_read`)"
    )]
    fn behind<T>(&self, ask: impl FnOnce(&dyn antt_terms::behind::Copies, &Globals) -> T) -> T {
        self.with(|_, g, recorder| {
            at_the_door(recorder, || ask(g.behind().expect("a kernel is behind"), g))
        })
    }
}

/// A limit of the session's goes on as one of the core's.
fn at_the_door<T>(recorder: &crate::incr::Recorder, look: impl FnOnce() -> T) -> T {
    use antt_values::Limit as Its;
    antt_terms::store::catch_resource_limit(look).unwrap_or_else(|met| {
        let for_all = met.limit == antt_text::words::FOR_ALL_TASKS;
        let met = Limit::of(met.resource);
        recorder.limit_felt(met);
        antt_values::limit::limit(match met {
            Limit::Steps | Limit::Toil => Its::Steps,
            Limit::Arena | Limit::Memory => Its::Memory,
            Limit::Bytes => Its::Bytes,
            Limit::Rows if for_all => Its::ForAll,
            Limit::Rows => Its::Rows,
            Limit::Stack => Its::Stack,
            Limit::Ids => Its::Ids,
            Limit::Body => Its::Body,
        })
    })
}

impl Looks for Host<'_> {
    fn around(&self) -> &Around {
        &self.around
    }

    fn choice_marks(&self, g: Item) -> antt_tree::made::ChoiceMarks {
        self.seen(|seen| seen.choice_marks(GlobalId(g.0)))
    }

    fn choice_marks_of(&self, it: Kernel) -> Option<(Item, antt_tree::made::ChoiceMarks)> {
        let forms = match rows::old_kernel(it) {
            KernelRef::Def(d) | KernelRef::Sealed(d) | KernelRef::Field(d) => {
                &[KernelRef::Def(d), KernelRef::Sealed(d), KernelRef::Field(d)][..]
            }
            it => &[it],
        };
        self.seen(|seen| seen.choice_marks_of(forms).map(|(g, m)| (Item(g.0), m)))
    }

    fn row(&self, g: Item) -> &Row {
        #[cfg(test)]
        self.a_tests_fault(&[FaultAt::Signature, FaultAt::Open]);
        let met = &self.met[(g.0.wrapping_mul(0x9e37_79b1) >> (32 - MET)) as usize];
        let watch = self.with(|table, _, _| table.watch_over_others(GlobalId(g.0)));
        if watch.is_some_and(|watch| met.get() == (g.0, watch))
            && let Some(kept) = self.kept.rows.get(g.0).and_then(OnceLock::get)
        {
            return &kept.1;
        }
        self.seen(|seen| {
            let row = seen.row(GlobalId(g.0));
            #[cfg(test)]
            if row.name == "breaks" {
                self.a_tests_fault(&[FaultAt::ALook, FaultAt::Once]);
            }
            if let KernelRef::Unadmitted | KernelRef::Waiting(_) | KernelRef::Set = row.kernel {
                return self.rows.push(rows::row(row));
            }
            let made = || {
                self.kept.made.fetch_add(1, Relaxed);
                Box::new((row.kernel, rows::row(row)))
            };
            match &**self.kept.rows.at(g.0).get_or_init(made) {
                (kernel, kept) if *kernel == row.kernel => {
                    watch.inspect(|&watch| met.set((g.0, watch)));
                    kept
                }
                _ => self.rows.push(rows::row(row)),
            }
        })
    }

    fn row_of(&self, it: Kernel) -> Option<Item> {
        let forms = match rows::old_kernel(it) {
            KernelRef::Def(d) | KernelRef::Sealed(d) | KernelRef::Field(d) => {
                &[KernelRef::Def(d), KernelRef::Sealed(d), KernelRef::Field(d)][..]
            }
            it => &[it],
        };
        self.seen(|seen| seen.number_of_the_row(forms).map(|g| Item(g.0)))
    }

    fn constructors(&self, sort: Item) -> &[Item] {
        self.seen(|seen| {
            let directory = seen.directory();
            match directory.constructors(GlobalId(sort.0)) {
                [] => &[][..],
                all => {
                    let all = || all.iter().map(|c| Item(c.global.0));
                    let kept = (self.kept.constructors.at(sort.0)).get_or_init(|| all().collect());
                    assert!(
                        all().eq(kept.iter().copied()),
                        "a sort keeps its constructors"
                    );
                    kept
                }
            }
        })
    }

    fn constructor_named(&self, sort: Item, name: &str) -> Option<Item> {
        let found = |seen: Seen<'_>| seen.directory().constructor_named(GlobalId(sort.0), name);
        self.seen(found).map(|g| Item(g.0))
    }

    fn may_be_meant(&self, sort: Sort, name: &str, near: bool) -> bool {
        self.seen(|seen| {
            let directory = seen.directory();
            let capital = name.starts_with(|c: char| c.is_ascii_uppercase());
            (directory.global_of_sort(rows::old_sort(sort))).is_some_and(|row| {
                directory.constructor_named(row, name).is_some()
                    || near && directory.bare_constructor_near(row, name).is_some()
                    || near && capital && directory.all_capitals(row, name)
            })
        })
    }

    fn field(&self, record: u32, k: u32) -> Option<Item> {
        (self.seen(|seen| seen.field_row(RecordId(record), k))).map(|g| Item(g.0))
    }

    fn derived(&self, sort: Sort) -> Option<&Derived> {
        let new = || {
            let it = self.seen(|seen| seen.derived_read(rows::old_sort(sort)))?;
            Some(self.derived.push((sort, rows::derived(&it))))
        };
        let had = self.derived.iter().find(|it| it.0 == sort);
        had.or_else(new).map(|it| &it.1)
    }

    fn at_home(&self, g: Item) -> bool {
        let row = self.row(g);
        let item = match row.kernel {
            Kernel::Def(d) | Kernel::Sealed(d) | Kernel::Field(d) => Ref(Of::Def, d),
            Kernel::Record(r) => Ref(Of::Record, r),
            _ => unreachable!("asked of a definition or a record"),
        };
        at_home(self.name_of(item), &row.name, &self.around.prefix)
    }

    fn instances_are_read(&self, above_block: Option<u32>) {
        // (whoever reads a text apart lists this read)
        let On::Group(el) = &self.on else { return };
        let el = el.borrow();
        let block = |k: u32| el.stands_here.blocks.blocks[k as usize].0.module;
        let Some(all) = self.ast.instances() else {
            let none = crate::incr::instances_read(above_block.map(block), std::iter::empty());
            return el.recorder.instances(none);
        };
        let here = above_block.map_or(&all.here, |k| &all.above_blocks[k as usize]);
        el.recorder.instances(here.read.clone());
        // (one that comes to be admitted may fit)
        for &name in &here.not_admitted {
            use crate::ast::{Head, Tm};
            if let Tm::Head(Head::Global(g, _) | Head::FromOutside(g)) = self.ast.get(name) {
                el.recorder.looked_at(*g);
            }
        }
    }

    fn at_a_glance(&self, instances: &[Item]) -> Vec<Glance> {
        let lists = || self.kept.lists.lock().expect("no panic");
        let mut found = (lists().iter().filter(|it| instances.starts_with(&it.0)))
            .max_by_key(|it| it.0.len())
            .map_or(Vec::new(), |it| it.1.clone());
        let (kept, mut stay) = (found.len(), found.len());
        for &it in &instances[kept..] {
            let (its, stays) = self.glance(it);
            stay += usize::from(stays && stay == found.len());
            found.push(its);
        }
        if stay > kept {
            let mut lists = lists();
            lists.truncate(LISTS - 1);
            lists.push_front((instances[..stay].into(), found[..stay].into()));
        }
        found
    }

    fn stands_by_its_signature(&self, def: u32) -> bool {
        self.seen(|seen| seen.stands_by_its_signature(DefId(def)).is_some())
    }

    fn name_of(&self, it: Ref) -> &str {
        self.is_in_view(old(it));
        let name = self.seen(|seen| match old(it) {
            ItemRef::Def(d) => seen.def_read(d).map(|it| it.name.clone()),
            ItemRef::Data(x) => seen.data_read(x).map(|it| it.sorts[0].name.clone()),
            ItemRef::Record(r) => seen.record_read(r).map(|it| it.name.clone()),
        });
        self.names.push(name.expect(HELD))
    }

    fn name_taken(&self, whole: &str) -> bool {
        self.seen(|seen| seen.name_taken(whole))
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "an item's name says its module, and whoever holds the id has the name; the group's key holds the names of the blocks"
    )]
    fn is_declared_here(&self, it: Ref) -> bool {
        self.is_in_view(old(it));
        self.with(|table, globals, _| {
            let name = globals.items().name_of(old(it));
            name.is_some_and(|it| self.declares(table, it))
        })
    }

    fn refusal_for_a_form(&self) -> Option<(u32, Vec<Item>, bool)> {
        let tried = matches!(&self.on, On::Group(el) if el.borrow().in_a_trial.is_some());
        let (_, opened) = self.ast.refused_for_a_form()?;
        Some((0, opened.iter().map(|g| Item(g.0)).collect(), tried))
    }

    fn is_built(&self) -> bool {
        matches!(&self.on, On::Group(el) if el.borrow().group_is_built)
    }

    fn sealed_by(&self, symbol: u32) -> Vec<Item> {
        let all = antt_text::names::names_for_a_symbol(self.name_of(Ref(Of::Def, symbol)));
        let met = |it: &String| self.seen(|seen| seen.definition_met(it));
        let row = |d: DefId| self.row_of(Kernel::Def(d.0));
        let home = |it: &&String| self.with(|table, _, _| self.declares(table, it));
        (all.iter().filter(home).filter_map(met).filter_map(row)).collect()
    }

    fn clauses_of(&self, h: u32) -> Option<u32> {
        self.seen(|seen| {
            let it = seen.holds_the_clauses_of(DefId(h))?;
            seen.def_read(it).map(|_| it.0)
        })
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the name of what a goal shows, which the words have read"
    )]
    fn parts_are_wanted(&self, of: Ref, sort: u32) -> bool {
        let el = self.el().borrow();
        let items = el.globals.items();
        let name = match old(of) {
            ItemRef::Data(x) => items.data(x).map(|it| &it.sorts[sort as usize].name),
            it => items.name_of(it),
        };
        name.is_some_and(|name| (el.table.parts_of_the_goal.iter()).any(|row| *row.of == **name))
    }

    #[expect(clippy::disallowed_methods, reason = "it goes with the build")]
    fn built_in(&self, whole: &str) -> Option<u32> {
        assert!(whole.starts_with(PRIM_PREFIX));
        self.with(|table, globals, _| table.lookup(globals, whole).map(|d| d.0))
    }

    fn prim(&self) -> Option<Prim> {
        let of_the_prelude = match &self.on {
            On::Group(el) => el.borrow().prim,
            On::Apart(_) => None,
        };
        self.with(|table, _, _| table.prim.or(of_the_prelude).as_ref().map(rows::prim))
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "it goes with the build and the extensions, which every key holds"
    )]
    fn literals(&self, extension: &str) -> Option<Sort> {
        self.with(|_, g, _| {
            let (_, ext) = g.natives().iter().find(|it| it.1.name() == extension)?;
            match g.lookup_data(ext.scalar()?.sort())? {
                antt_terms::globals::DataName::Sort(sort) => {
                    g.native_bindings().ext_of(sort).map(|_| rows::sort(sort))
                }
                _ => None,
            }
        })
    }

    #[expect(
        clippy::disallowed_methods,
        clippy::disallowed_fields,
        reason = "the core hands in what its machine has read of it"
    )]
    fn item(&self, it: Ref) -> &[u8] {
        self.is_in_view(old(it));
        // (a body that is kept for a promise may be withdrawn, and its id stays)
        let owed = Some(old(it)) == self.promised.map(ItemRef::Def);
        let long = |g: &Globals| match old(it) {
            ItemRef::Def(d) if let DefBody::Checked(body) = g.def(d).expect(HELD).body => {
                crate::elab::termmap::size_at_most(g.terms(), body, SHORT).is_none()
            }
            _ => false,
        };
        self.bytes.push(self.behind(|kernel, g| {
            let long = !owed && long(g);
            let mut part = kernel.part(g.showing(), (old(it), !(owed || long)));
            if long {
                // (it ends in its kind and the number of its type; kind 5 has a body, which comes when it is opened)
                let number = part
                    .iter()
                    .rev()
                    .skip(1)
                    .take_while(|b| **b >= 0x80)
                    .count();
                let kind = part.len() - 2 - number;
                assert_eq!(std::mem::replace(&mut part[kind], 5), 4);
            }
            part
        }))
    }

    #[expect(
        clippy::disallowed_methods,
        clippy::disallowed_fields,
        reason = "the core hands in what its machine has read of it"
    )]
    fn late(&self, def: u32) -> Late<'_> {
        self.is_in_view(ItemRef::Def(DefId(def)));
        self.behind(|kernel, g| match g.def(DefId(def)).expect(HELD).body {
            DefBody::Checked(body) => {
                Late::Given(self.bytes.push(kernel.gift(g.showing(), DefId(def), body)))
            }
            DefBody::Withheld => Late::NotYet,
            _ => Late::Never,
        })
    }

    fn bindings(&self, from: usize) -> Vec<(Ref, Vec<u8>)> {
        let all = self.behind(|kernel, _| kernel.bindings(from));
        all.into_iter().map(|(it, part)| (new(it), part)).collect()
    }

    fn a_call_took(&self, steps: u64) {
        self.took.set(self.took.get().max(steps));
    }

    fn has_read(&self, reads: &[(u8, u32)]) -> bool {
        let (el, own, mut all) = (self.el().borrow(), self.own.borrow(), Default::default());
        (reads.iter()).for_each(|it| crate::values::note_a_read(&el.globals, &own, *it, &mut all));
        // (whoever has found a body wanting may have asked whether it is a hole's)
        let seen = Seen::new(&el.table, &el.globals, &el.recorder);
        (all.0.reads.iter()).for_each(|it| seen.tells_a_hole_from_an_axiom(it));
        let hashes = el.table.hashes(&el.globals);
        let others = crate::incr::of_others(hashes, all.0.reads.iter(), |it| own.contains(&it));
        match (el.recorder).kernel(hashes, &others) {
            Ok(()) => !all.1,
            Err(met) if Limit::of(met.resource) == Limit::Body => false,
            Err(met) => at_the_door(&el.recorder, || std::panic::resume_unwind(Box::new(met))),
        }
    }

    fn felt(&self, limit: finding::Limit) {
        // (what is kept of a refusal goes by the exact step limit)
        self.with(|_, _, recorder| match limit {
            finding::Limit::Steps | finding::Limit::Toil => {
                recorder.a_run_stopped_at(old_limit(limit))
            }
            _ => recorder.limit_felt(old_limit(limit)),
        });
    }

    fn new_item(&self, table: Of, whole: &str) -> (u32, u128) {
        let new = antt_terms::store::catch_resource_limit(|| {
            self.el().borrow_mut().new_item(table, whole)
        });
        let stop = |met| std::panic::resume_unwind(Box::new(met));
        let new = at_the_door(&self.el().borrow().recorder, || new.unwrap_or_else(stop));
        self.own.borrow_mut().push(old(Ref(table, new.0)));
        // (the group's own, whether it stays or not)
        let recorder = &self.el().borrow().recorder;
        if recorder.is_enabled() {
            recorder.lifts(&whole.into());
        }
        new
    }

    fn put(&self, part: &Part) -> Answer {
        #[cfg(test)]
        self.a_tests_fault(&[
            FaultAt::Body,
            FaultAt::Trial,
            FaultAt::Data,
            FaultAt::Record,
        ]);
        #[cfg(test)]
        return hooks::put(self.el(), part, &self.declares);
        #[cfg(not(test))]
        self.el().borrow_mut().put(part)
    }

    #[cfg(test)]
    fn for_a_test(&self, asked: antt_tree::looks::ForATest) -> Option<u64> {
        use antt_tree::looks::ForATest::*;
        match asked {
            Passes(door) => {
                self.a_tests_fault(&[FaultAt::At(door)]);
                if let Some(FaultAt::ALimitAt(at, met)) = TestFault::default().0.map(|it| it.at)
                    && at == door
                {
                    antt_values::limit::limit(met)
                }
                let planted = TestFault::default()
                    .0
                    .is_some_and(|it| it.at == FaultAt::At(door));
                assert!(
                    !planted || matches!(self.on, On::Group(_)),
                    "(a test's fault at {door:?})"
                );
                None
            }
            NoClausesKept => (!hooks::keeps_clauses(&self.declares)).then_some(1),
            KeepsOtherwise => (hooks::LIES.get())
                .is_some_and(|it| it != hooks::Lies::InItems)
                .then_some(1),
            EveryEquation => hooks::EVERY_EQUATION_IS_TRIED.get().then_some(1),
            StepsForRecords => hooks::COUNTS_OF_SEARCH.get()[0],
            StepsForParts => hooks::COUNTS_OF_SEARCH.get()[1],
        }
    }

    fn mark(&self) -> Mark {
        match &self.on {
            On::Group(el) => el.borrow_mut().mark(),
            On::Apart(_) => Mark(0),
        }
    }

    fn back_to(&self, mark: Mark) {
        if let On::Group(el) = &self.on {
            el.borrow_mut().back_to(mark)
        }
    }
}
