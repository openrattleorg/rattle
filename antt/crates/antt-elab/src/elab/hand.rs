// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A [`Table`] for another thread ([`Table::hand`]), and the table as it stood at a group's place in its module ([`Stand`]).
#![allow(
    clippy::disallowed_fields,
    clippy::disallowed_methods,
    reason = "the table's own code"
)]

use super::{Global, GroupBinds, KernelRef, Shared, Table};
use crate::ast::GlobalId;
use antt_terms::Globals;
use antt_terms::globals::{DataName, ItemRef};
use antt_terms::syntax::DefId;
use std::sync::{Arc, PoisonError};

impl std::ops::Deref for Table {
    type Target = Shared;

    fn deref(&self) -> &Shared {
        &self.shared
    }
}

impl std::ops::DerefMut for Table {
    fn deref_mut(&mut self) -> &mut Shared {
        Arc::get_mut(&mut self.shared).expect(
            "internal error: the elaborator's table was to be written while another thread reads it; this is a bug in antt, not in the file being checked: please report this",
        )
    }
}

/// Of a row: the stamps ([`Table::stamp`]) of its fill and, with the number under which it waited, of its settling.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Came {
    pub filled: u32,
    pub settled: Option<(u32, u32)>,
    pub promised: bool,
    /// it came with a load by need
    pub loaded: bool,
}

/// The first and the last of a hand's own definitions when the index was brought up to date, if it was, and the answers since.
pub(super) type ShownSoFar = (
    Option<([Option<ItemRef>; 2], usize)>,
    crate::hash::Map<DefId, [bool; 2]>,
);

/// What the kernel's hand has admitted and not yet published.
fn tail_of(globals: &Globals) -> &[ItemRef] {
    globals.tail()
}

/// Names, each with the stamp under which it first came.
#[derive(Debug, Default)]
pub(crate) struct Since(std::collections::BTreeMap<String, u32>);

impl Since {
    /// Adds `name` at `now`, and says whether it was not there then.
    pub(super) fn gets(&mut self, name: &str, now: u32) -> bool {
        match self.0.get_mut(name) {
            Some(at) => std::mem::replace(at, now.min(*at)) > now,
            None => self.0.insert(name.to_string(), now).is_none(),
        }
    }
}

/// The last stamp that is in view.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cut {
    stamp: u32,
    /// items of cached modules are in view whenever they were loaded ([`Table::begins_to_load`])
    all_that_is_loaded: bool,
}

/// Where a table stands ([`Table::stand`]): how far it had come, and what it held of the group in hand.
#[derive(Clone, Debug)]
pub(crate) struct Stand {
    cut: Option<Cut>,
    ways: antt_text::show::Ways,
    operators: Arc<[Arc<str>]>,
    fixities: Arc<[(Arc<str>, antt_text::show::Fixity)]>,
    openers: Arc<[String]>,
    holes: super::meta::HolesOfTheText,
    header: Arc<super::Header>,
    header_rebound: Vec<String>,
    group_bound: Vec<Arc<GroupBinds>>,
}

impl Table {
    /// A table for another thread, over the same rows. Until it is dropped no table of the session can be written.
    pub(crate) fn hand(&mut self, globals: &Globals) -> Table {
        if Arc::strong_count(&self.shared) == 1 {
            self.index_data(globals);
            if self.is_a_part {
                self.tells(&mut self.common.shown_calls_to_write());
            }
        }
        Table {
            shared: Arc::clone(&self.shared),
            common: Arc::clone(&self.common),
            home: self.home.clone(),
            implicits_shown: self.implicits_shown,
            header: self.header.clone(),
            is_a_hand: true,
            now: self.now,
            ..Table::default()
        }
    }

    /// Where the table stands now. What is written from now on is out of that stand's view.
    pub(crate) fn stand(&mut self) -> Stand {
        self.log.stands = true;
        let cut = self.cut.unwrap_or(Cut {
            stamp: self.now,
            all_that_is_loaded: false,
        });
        self.now += 1;
        Stand {
            cut: Some(cut),
            ways: self.home.ways.clone(),
            operators: self.home.operators.clone(),
            fixities: self.home.fixities.clone(),
            openers: self.home.openers.clone(),
            holes: self.holes_of_the_group.clone(),
            header: self.header.clone(),
            header_rebound: self.header_rebound.clone(),
            group_bound: self.group_bound.clone(),
        }
    }

    /// No stand is held any more.
    pub(crate) fn no_stand_is_held(&mut self) {
        self.log.stands = false;
        self.came_lately = Default::default();
    }

    /// From now on the table answers as it did at `at`, and what is written counts as written there. It returns where the table stood, to go back by.
    pub(crate) fn stand_at(&mut self, mut at: Stand) -> Stand {
        use std::mem::swap;
        swap(&mut self.cut, &mut at.cut);
        swap(&mut self.home.ways, &mut at.ways);
        swap(&mut self.home.operators, &mut at.operators);
        swap(&mut self.home.fixities, &mut at.fixities);
        swap(&mut self.home.openers, &mut at.openers);
        swap(&mut self.holes_of_the_group, &mut at.holes);
        swap(&mut self.header, &mut at.header);
        swap(&mut self.header_rebound, &mut at.header_rebound);
        swap(&mut self.group_bound, &mut at.group_bound);
        at
    }

    /// The filled row `g` may yet change ([`Table::break_promise`]), so each look at it is noted ([`Table::promised_looks`]).
    /// `items`: the kernel's, which the index of functions by cases reads when they are installed.
    pub(crate) fn promise(&mut self, g: GlobalId, items: &[DefId]) {
        self.common.shown_calls_to_write().sets_apart(items);
        let now = self.stamp();
        (self.came_lately).extend(items.iter().map(|d| (ItemRef::Def(*d), now)));
        self.marks(g, true);
    }

    /// The filled row `g`, for whoever keeps or breaks its promise.
    pub(crate) fn whatever_the_stand(&self, g: GlobalId) -> &Global {
        self.rows[self.at(g)].get().expect("filled")
    }

    /// Where the term arena stood at the definition's place in its text, if it came into the kernel later.
    pub fn out_of_turn(&self, d: DefId) -> Option<u32> {
        self.out_of_turn.get(&d).copied()
    }

    pub(crate) fn came_out_of_turn(&mut self, d: DefId, at: u32) {
        self.out_of_turn.insert(d, at);
    }

    /// The promised row `g` stays as it is.
    pub(crate) fn keep(&mut self, g: GlobalId) {
        self.marks(g, false);
    }

    /// The promised row `g` becomes `now`. The hashes of the sets that were filled after it are worked out anew.
    pub(crate) fn break_promise(&mut self, g: GlobalId, now: Global) {
        self.marks(g, false);
        let (kernel, in_a_block) = (now.kernel, !now.module.blocks.is_empty());
        let was = std::mem::replace(self.row_mut(g), now).kernel;
        self.stands_no_more_for(g, was);
        self.lists_the_row_of(g, kernel, in_a_block);
        let all: &mut Shared = self;
        for later in all.entered.iter().rev().take_while(|it| **it != g) {
            let at = (later.0 - all.first) as usize;
            if all.rows[at]
                .get()
                .is_some_and(|row| row.set.if_found().is_ok_and(|it| !it.is_empty()))
            {
                all.memo[at].rhash.take();
            }
        }
    }

    fn marks(&mut self, g: GlobalId, promised: bool) {
        let (now, at) = (self.stamp(), self.at(g));
        let all: &mut Shared = self;
        all.came[at].filled = now;
        let was = std::mem::replace(&mut all.came[at].promised, promised);
        assert!(
            was != promised && all.rows[at].get().is_some(),
            "internal error: row {} of the elaborator's table was promised twice, kept twice, or is not filled; this is a bug in antt, not in the file being checked: please report this",
            g.0
        );
        all.promised = all.promised + usize::from(promised) - usize::from(was);
        if let Some(name) = all.memo[at].name.get() {
            match promised {
                true => all.promised_names.insert(Arc::clone(name), g),
                false => all.promised_names.remove(name),
            };
        }
    }

    /// The promised rows that this table has handed out, named, hashed or found since this was last asked.
    pub(crate) fn promised_looks(&self) -> Vec<GlobalId> {
        self.promised_looks.take().into_sorted().collect()
    }

    pub(crate) fn promised_looks_are(&self, looks: Vec<GlobalId>) {
        self.promised_looks.replace(looks.into_iter().collect());
    }

    pub(super) fn looks_at(&self, g: GlobalId) {
        if self.promised > 0 && (self.came.get(self.at(g))).is_some_and(|it| it.promised) {
            self.promised_looks.borrow_mut().insert(g);
        }
    }

    /// The index of functions by cases, brought up to date.
    pub(super) fn shown_calls_now(
        &self,
        globals: &Globals,
    ) -> std::sync::RwLockReadGuard<'_, super::shown_calls::Index> {
        let read = || (self.common.shown_calls.read()).unwrap_or_else(PoisonError::into_inner);
        let definition = |it: &ItemRef| match it {
            ItemRef::Def(d) => Some(*d),
            _ => None,
        };
        let tail = || {
            tail_of(globals)
                .iter()
                .filter(|_| self.is_a_hand || self.is_a_part)
                .filter_map(definition)
        };
        let is_behind = match self.is_a_hand || self.is_a_part {
            true => self.shown_to_the_hand.borrow().0 != self.how_far(globals),
            false => read().is_behind(globals),
        };
        if is_behind {
            let mut index = self.common.shown_calls_to_write();
            self.tells(&mut index);
            index.extend(globals, tail());
            (self.shown_to_the_hand).replace((self.how_far(globals), Default::default()));
        }
        read()
    }

    fn how_far(&self, globals: &Globals) -> Option<([Option<ItemRef>; 2], usize)> {
        let ends = [tail_of(globals).first(), tail_of(globals).last()].map(|it| it.copied());
        Some((ends, self.version()))
    }

    /// (Asked at each call that is read back, so a hand keeps the answers.)
    pub(super) fn is_a_memo_or_a_step(&self, globals: &Globals, d: DefId) -> [bool; 2] {
        let known = {
            let (upto, known) = &*self.shown_to_the_hand.borrow();
            let holds = *upto == self.how_far(globals);
            known.get(&d).filter(|_| holds).copied()
        };
        known.unwrap_or_else(|| {
            let index = self.shown_calls_now(globals);
            let answer = [index.is_a_memo(d), index.is_a_step(d)];
            if self.is_a_hand || self.is_a_part {
                self.shown_to_the_hand.borrow_mut().1.insert(d, answer);
            }
            answer
        })
    }

    /// The kernel has installed `tail`, what a hand admitted, in that order, with `promised`, what it was admitted for.
    pub(crate) fn installed(&mut self, globals: &Globals, tail: &[DefId], promised: &[DefId]) {
        let mut index = self.common.shown_calls_to_write();
        self.tells(&mut index);
        index.installed(globals.defs().len(), tail, promised);
        drop(index);
        let all = tail.iter().chain(promised).map(|d| ItemRef::Def(*d));
        self.came_whatever_the_stand(&all.collect::<Vec<_>>());
    }

    /// (The hash of a promised row is kept for all, so it is not to be made where the kernel hides the row's item.)
    pub(super) fn its_item_is_in_view(&self, globals: &Globals, g: GlobalId) {
        if (self.came.get(self.at(g))).is_some_and(|it| it.promised)
            && let KernelRef::Def(d) | KernelRef::Sealed(d) = self.kernel_of(g)
        {
            assert!(
                globals.items().def(d).is_some(),
                "internal error: the hash of row {} of the elaborator's table was asked for where its item is out of view; this is a bug in antt, not in the file being checked: please report this",
                g.0
            );
        }
    }

    /// What is written now is stamped with this.
    pub(super) fn stamp(&self) -> u32 {
        self.cut.map_or(self.now, |cut| cut.stamp)
    }

    /// A load by need begins. Where the table stands at a place, a later group may have loaded some of what is wanted: so from now on all that was loaded is in view.
    pub(crate) fn begins_to_load(&mut self) {
        self.is_loading = true;
        (self.cut.iter_mut()).for_each(|cut| cut.all_that_is_loaded = true);
    }

    pub(crate) fn has_loaded(&mut self) {
        self.is_loading = false;
    }

    /// Whether the row was filled, and whether it was settled if it waited.
    pub(super) fn was_there(&self, came: Came) -> [bool; 2] {
        let loaded = self.cut.is_none_or(|cut| cut.all_that_is_loaded);
        [
            self.sees(came.filled) || (loaded && came.loaded),
            loaded || came.settled.is_none_or(|(_, at)| self.sees(at)),
        ]
    }

    fn sees(&self, stamp: u32) -> bool {
        self.cut.is_none_or(|cut| stamp <= cut.stamp)
    }

    pub(super) fn has_by_now(&self, names: &Since, name: &str) -> bool {
        names.0.get(name).is_some_and(|at| self.sees(*at))
    }

    pub(super) fn names_by_now<'t>(&'t self, names: &'t Since) -> impl Iterator<Item = &'t String> {
        (names.0.iter()).filter_map(|(name, at)| self.sees(*at).then_some(name))
    }

    /// `row`, the row of `g`, as it was where the table stands. `None`: it was not filled.
    pub(super) fn as_it_stood<'t>(&'t self, g: GlobalId, row: &'t Global) -> Option<&'t Global> {
        let came = self.came[self.at(g)];
        let [filled, settled] = self.was_there(came);
        filled.then(|| match came.settled.filter(|_| !settled) {
            None => row,
            Some((n, _)) => self.common.waits(n).as_it_waited.get_or_init(|| {
                let kernel = KernelRef::Waiting(n);
                Box::new(Global {
                    kernel,
                    ..row.clone()
                })
            }),
        })
    }

    /// `g`, which is listed under a kernel item, if it was so where the table stands.
    pub(crate) fn listed_by_now(&self, g: GlobalId) -> Option<GlobalId> {
        let listed = self.cut.is_none()
            || (self.came.get(self.at(g))).is_none_or(|came| self.was_there(*came) == [true; 2]);
        listed.then(|| self.looks_at(g)).map(|()| g)
    }

    /// Whether `item` is none of those that the walk has brought or promised since the table's stand.
    pub(crate) fn had_come(&self, item: ItemRef) -> bool {
        let of_another = |module: &str| self.home.prefix.strip_suffix('.') != Some(module);
        self.cut.is_none_or(|cut| {
            (self.came_lately.get(&item)).is_none_or(|at| *at <= cut.stamp)
                || (cut.all_that_is_loaded
                    && self.taken_on_trust_with(item).is_some_and(of_another))
        })
    }

    /// Whether a promised row bears the kernel name `name`. It may yet be free, so this is a look at the row.
    fn is_promised_by_now(&self, name: &str) -> bool {
        self.promised > 0
            && (self.promised_names.get(name)).is_some_and(|g| self.listed_by_now(*g).is_some())
    }

    /// `Globals::lookup`, of what had come.
    pub(crate) fn lookup(&self, globals: &Globals, name: &str) -> Option<DefId> {
        self.is_promised_by_now(name);
        (globals.lookup(name)).filter(|d| self.had_come(ItemRef::Def(*d)) && !self.is_coming(name))
    }

    /// `Globals::lookup_data`, of what had come.
    pub(crate) fn lookup_data(&self, globals: &Globals, name: &str) -> Option<DataName> {
        let found = globals.lookup_data(name).filter(|_| !self.is_coming(name));
        found.filter(|found| match found {
            DataName::Sort(sort) => self.had_come(ItemRef::Data(sort.data)),
            DataName::Record(record) => self.had_come(ItemRef::Record(*record)),
        })
    }

    /// `Globals::name_taken`, of what had come.
    pub(super) fn the_kernel_had(&self, globals: &Globals, name: &str) -> bool {
        globals.name_taken(name)
            && (self.is_promised_by_now(name)
                || self.cut.is_none()
                || self.lookup(globals, name).is_some()
                || self.lookup_data(globals, name).is_some()
                || (globals.cons_named(name).iter()).any(|c| self.had_come(ItemRef::Data(c.data))))
    }
}
