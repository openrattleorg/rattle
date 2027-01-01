// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Entering a group's rows and auxiliary definitions, and what the scope checker asks of the session.

use super::*;
use crate::scope::HeldAs;

/// [`Elaborating::items_passed_on`]
pub(super) type PassedOn = (
    Vec<antt_terms::globals::ItemRef>,
    Vec<std::sync::Arc<str>>,
    Vec<usize>,
);

impl Elaborating {
    /// What stands for a line on an auxiliary definition until it is printed ([`AuxReport`]).
    pub(super) fn unprinted(&self) -> Words {
        match self.group_is_built {
            true => AuxReport::BUILT.into(),
            false => "".into(),
        }
    }

    /// Under [`CheckOptions::for_a_report`]: prints the empty lines of `all`, for a reader at `place`. Called where no record takes them: after the group's record is made, or of
    /// a declaration that the kernel has refused.
    #[expect(
        clippy::disallowed_methods,
        clippy::disallowed_fields,
        reason = "for lines that are shown: nothing that is saved goes by them"
    )]
    #[inline(never)]
    pub(super) fn print_the_auxiliaries<'r>(
        &self,
        all: impl Iterator<Item = &'r mut AuxReport>,
        place: impl FnOnce() -> crate::elab::Place,
    ) {
        use antt_terms::globals::DefBody;
        if self.block_uses.is_none() {
            return;
        }
        let (globals, place, unlisted) = (&self.globals, place(), Default::default());
        let reader = Reader::Of(&self.table, Some((&unlisted, &place)));
        for it in all.filter(|it| it.ty.is_empty()) {
            let Some(def) = globals.lookup(&it.name).and_then(|d| globals.def(d)) else {
                it.ty = "(not printed: its declaration was refused)".into();
                continue;
            };
            let stack = globals.limits().stack;
            #[cfg(test)]
            let stack = match self.cx().faulted(FaultAt::AuxiliaryLines, &it.name) {
                true => antt_terms::StackBudget::at_thread_entry(2 << 20),
                false => stack,
            };
            let line = |t| -> Words {
                let most = crate::report::SHOWN_CAP;
                if crate::elab::termmap::size_at_most(globals.terms(), t, most).is_none() {
                    return "(not printed: it has more than 4,096 nodes; `antt print` shows it)"
                        .into();
                }
                let levels = def.level_names.to_vec();
                let print = || printed_line(globals, stack, reader, levels, t);
                self.table.with_the_watch_set_aside(print).into()
            };
            it.ty = line(def.ty);
            if let (true, DefBody::Checked(body)) = (it.body.is_empty(), def.body) {
                it.body = line(body);
            }
        }
    }
}

/// [`Global::lends`] of the name `tok`, which `group` declares.
pub(super) fn lent_through(tk: Toks<'_>, group: &Scoped, tok: TokIx) -> Vec<crate::elab::Listed> {
    let ScopedKind::Record(r) = &group.kind else {
        return Vec::new();
    };
    let lines = r.fields.iter().zip(&r.field_opened);
    let own = lines.filter_map(|((field, _), line)| line.as_ref().filter(|_| *field == tok));
    let text = |tok: &TokIx| tk.text(*tok).to_string();
    let listed = |(n, fixity): (&crate::scope::OpenedName, &_)| crate::elab::Listed {
        name: text(&n.name),
        way: n.under.iter().chain([&n.field]).map(text).collect(),
        fixity: *fixity,
    };
    (own.flat_map(|line| line.names.iter().zip(&line.fixities))
        .map(listed))
    .collect()
}

/// A group's key, the rows that it refers to and its extent, or why it has no key ([`Elaborating::key_of`]).
pub(super) type Keyed = Result<crate::incr::key::KeyParts, crate::incr::key::NoKey>;

type Entered = Result<Vec<(TokIx, GlobalId)>, ScopeError>;

impl Elaborating {
    /// In a check that loads by need: the kernel items that these rows wait for enter, with all that they need, and the rows are settled
    /// (`crate::by_need::Loader::enter`). To be called where no group of the kernel's is open. If something does not come, that is
    /// noted, and the loop ends ([`Elaborating::not_entered`]).
    pub(super) fn enter_the_rows(&mut self, rows: &[GlobalId], scope: Option<&mut GlobalTable>) {
        let table = &self.table;
        let wanted = (rows.iter())
            .filter_map(|g| match table.whether_it_waits_or_not(*g).kernel {
                KernelRef::Waiting(n) => Some(table.waiting(n).item),
                _ => None,
            })
            .collect();
        self.enter(wanted, scope);
    }

    /// [`Self::enter_the_rows`], of the definitions that the reads of the record under `key` name, if the session has such a record. It is judged by what the
    /// kernel holds of them (`crate::incr::first_stale_read`), and its items mention them.
    /// It returns the names of those whose bodies were read.
    fn enter_what_its_record_read(
        &mut self,
        key: crate::records::RecordKey,
        scope: &mut GlobalTable,
    ) -> Vec<std::sync::Arc<str>> {
        use crate::records::ReadKind::{Body, Entails, Iface, Standing};
        let Some(record) = self.pack.as_ref().and_then(|pf| pf.pack.peek(&key)) else {
            return Vec::new();
        };
        let bodies = (record.reads.iter().filter(|r| r.kind == Body))
            .map(|r| r.name.clone())
            .collect();
        // (first the unopened modules in which a name that was read can lie)
        let words = (record.reads.iter()).flat_map(|r| r.name.split(' '));
        let late: Vec<usize> =
            (words.filter_map(|name| self.table.by_need().late_owner(name))).collect();
        if !late.is_empty() || self.table.a_load_is_unpublished() {
            self.load(Some(&mut *scope), |loader, g, table, rows| {
                loader.enter_and_open(g, table, (Vec::new(), late), rows)
            });
        }
        let record = (self.pack.as_ref().and_then(|pf| pf.pack.peek(&key))).expect("just seen");
        let by_need = self.table.by_need();
        let named = (record.reads.iter()).flat_map(|r| match r.kind {
            Iface | Body | Entails => vec![&*r.name],
            Standing => r.name.split(' ').collect(),
            _ => Vec::new(),
        });
        let wanted = named
            .filter_map(|name| by_need.named(name))
            .filter(|item| !by_need.has_entered(*item))
            .collect();
        drop(by_need);
        self.enter(wanted, Some(scope));
        bodies
    }

    /// The items of other modules that the `pub` rows of `own`, the module's own table, pass on, and those that list the arguments which such rows pass. They have entered.
    /// With a `scope`, those of [`Self::waiting_on_no_axiom`] have not, and are given apart, by their names. Last, for each item the index of the sort that its row names, or 0.
    #[expect(
        clippy::disallowed_fields,
        reason = "the table is the module's own, and its file has a read of what each of these items rests on"
    )]
    pub(super) fn items_passed_on(
        &mut self,
        own: &crate::scope::ModuleExports,
        scope: Option<&mut GlobalTable>,
    ) -> PassedOn {
        use antt_terms::globals::ItemRef;
        let names = || (own.and_its_blocks().flat_map(|it| it.names.iter())).filter(|i| i.public);
        let modules =
            (own.and_its_blocks().flat_map(|it| it.modules.iter())).filter(|row| row.public);
        let passes = (names().map(|i| &i.passes)).chain(modules.map(|row| &row.table.taken_at));
        let lines = passes.flat_map(|it| it.rows().map(GlobalId));
        let mut rows: Vec<GlobalId> = (names().map(|i| i.global).chain(lines))
            .filter(|g| self.table.whether_it_waits_or_not(*g).site.file != self.file)
            .collect();
        let left = match scope {
            Some(_) => self.waiting_on_no_axiom(&mut rows),
            None => Vec::new(),
        };
        self.enter_the_rows(&rows, scope);
        let (entered, sorts) = (rows.iter())
            .filter_map(|g| match self.table.whether_it_waits_or_not(*g).kernel {
                KernelRef::Def(d) | KernelRef::Sealed(d) | KernelRef::Field(d) => {
                    Some((ItemRef::Def(d), 0))
                }
                KernelRef::Sort(s) => Some((ItemRef::Data(s.data), s.sort as usize)),
                KernelRef::Con(c) => Some((ItemRef::Data(c.data), 0)),
                KernelRef::Record(r) => Some((ItemRef::Record(r), 0)),
                KernelRef::Set | KernelRef::Tactic(_) | KernelRef::Unadmitted => None,
                // (it did not come, and the check starts over)
                KernelRef::Waiting(_) => None,
            })
            .unzip();
        (entered, left, sorts)
    }

    /// The names of the definitions among `rows` that wait, and of which their file says that they rest on no axiom. They are taken out of `rows`.
    fn waiting_on_no_axiom(&self, rows: &mut Vec<GlobalId>) -> Vec<std::sync::Arc<str>> {
        let waits = |g: GlobalId| match self.table.whether_it_waits_or_not(g).kernel {
            KernelRef::Waiting(n) => Some(self.table.waiting(n)),
            _ => None,
        };
        let stays = |g| waits(g).filter(|it| self.table.by_need().rests_on_nothing(it.item.0));
        let names = rows
            .iter()
            .filter_map(|g| Some(stays(*g)?.name.clone()))
            .collect();
        rows.retain(|g| stays(*g).is_none());
        names
    }

    /// The bodies come that a group can look through which unfolds `rows`, and those of the definitions `named` (`crate::by_need::Loader::open_under`). As [`Self::enter_the_rows`].
    #[expect(
        clippy::disallowed_methods,
        reason = "the cache's own code: it finds the items whose bodies it loads"
    )]
    pub(super) fn open_under(
        &mut self,
        (rows, named): (&[GlobalId], &[std::sync::Arc<str>]),
        scope: Option<&mut GlobalTable>,
    ) {
        let sealed: Vec<_> = (rows.iter())
            .filter_map(|g| self.table.whether_it_waits_or_not(*g).opens_by())
            .collect();
        let named: Vec<_> = (named.iter().filter_map(|n| self.globals.lookup(n))).collect();
        if !(sealed.is_empty() && named.is_empty()) && self.loader.is_some() {
            let symbols = crate::by_need::entailed_by(&self.globals, &sealed, &self.table);
            self.load(scope, |loader, g, table, rows| {
                loader.open_under_symbols(g, table, (symbols, &named), rows)
            });
        }
    }

    pub(super) fn enter(&mut self, wanted: Vec<(usize, u32)>, scope: Option<&mut GlobalTable>) {
        if !wanted.is_empty() || self.table.a_load_is_unpublished() {
            self.load(scope, |loader, g, table, rows| {
                loader.enter(g, table, wanted, rows)
            });
        }
    }

    /// Those of `modules` are opened that were left for late. Their tables are among `opened_late` then.
    pub(super) fn open_late(&mut self, modules: Vec<usize>, scope: &mut GlobalTable) {
        self.load(Some(scope), |loader, g, table, rows| {
            loader.enter_and_open(g, table, (Vec::new(), modules), rows)
        });
    }

    /// The members are looked up of the sets among `rows`, and among their members. As [`Self::enter_the_rows`].
    fn takes_the_sets(&mut self, mut rows: Vec<GlobalId>, scope: &mut GlobalTable) {
        while self.not_entered.is_none() {
            let (sets, homes) = self.table.sets_that_wait(rows);
            if sets.is_empty() {
                return;
            }
            self.open_late(homes, scope);
            self.row_index.catch_up(&self.table, &self.globals);
            let found = self
                .table
                .looks_up_the_members(&self.globals, &sets, &self.row_index);
            self.not_entered = self.not_entered.take().or(found.err());
            rows = sets;
        }
    }

    fn load(
        &mut self,
        scope: Option<&mut GlobalTable>,
        load: impl FnOnce(
            &mut crate::by_need::Loader,
            &mut Globals,
            &mut Table,
            crate::by_need::Rows<'_>,
        ) -> Result<(), crate::by_need::NotEntered>,
    ) {
        let Some(lent) = self.loader.as_mut() else {
            return;
        };
        self.table.what_came_stays(&self.globals);
        let came = match lent {
            walks::Lent::Alone(loader) => {
                let rows = scope.map(|scope| (scope, &mut self.row_index, &mut self.opened_late));
                self.table.begins_to_load();
                let came = load(loader, &mut self.globals, &mut self.table, rows);
                self.table.has_loaded();
                loader.given_up = (loader.given_up.take()).or_else(|| came.clone().err());
                came
            }
            walks::Lent::Apart(lent) => {
                let ((loader, for_all), mut scope) = (&mut **lent, scope);
                let own = (self.table).loads_apart(for_all, scope.as_deref_mut());
                let mut index = crate::incr::NameIndex::default();
                let opened = &mut self.opened_late;
                let rows = (scope.as_deref_mut()).map(|scope| (scope, &mut index, opened));
                let came = load(loader, for_all, &mut self.table, rows);
                (self.table).has_loaded_apart(for_all, scope, own);
                loader.given_up = (loader.given_up.take()).or_else(|| came.clone().err());
                self.table.all_is_published(loader);
                came
            }
            walks::Lent::InTurn {
                rack,
                in_hand,
                no_attempt_brings_more,
            } => {
                let (mut loader, mut opened) = rack.take();
                let _held = walks::WhileItIsHeld(rack);
                loader.in_hand(Some(in_hand.0), in_hand.1);
                loader.none_to_be_had = no_attempt_brings_more[1];
                let mut scope = scope;
                let own = (self.table).loads_apart(&self.globals, scope.as_deref_mut());
                let mut index = crate::incr::NameIndex::default();
                let rows = (scope.as_deref_mut()).map(|scope| (scope, &mut index, &mut opened));
                let came = load(&mut loader, &mut self.globals, &mut self.table, rows);
                (self.table).has_loaded_apart(&self.globals, scope, own);
                let came = loader.given_up.take().map_or(came, Err).and_then(|()| {
                    self.table.this_load_is_whole();
                    loader.give_what_is_due(&mut self.globals, &mut self.table)
                });
                loader.given_up = came.clone().err();
                self.table.all_is_published(&loader);
                no_attempt_brings_more[1] = loader.none_to_be_had;
                rack.put(loader, opened);
                came
            }
        };
        self.table.index_data(&self.globals);
        self.table.others_came(&self.globals);
        self.table.number_the_next(&mut self.globals);
        if let Err(why) = came {
            self.not_entered.get_or_insert(why);
        }
    }

    /// The run of `group` asked for a body that had not been loaded, so it counts for nothing, and the check starts over.
    pub(super) fn a_body_was_missed(&mut self, group: &str) {
        // (where no other attempt can bring the body, the group's error stands)
        let alone = |it: &crate::by_need::Loader| {
            (!(it.holds_all_it_can || it.none_to_be_had)).then(|| it.at_turn())
        };
        let at_turn = self.loader.as_ref().and_then(|it| match it {
            walks::Lent::Alone(it) => alone(it),
            walks::Lent::Apart(it) => alone(&it.0),
            walks::Lent::InTurn {
                in_hand,
                no_attempt_brings_more,
                ..
            } => (*no_attempt_brings_more == [false; 2]).then_some(in_hand.0),
        });
        if let (None, Some(at_turn)) = (&self.not_entered, at_turn) {
            let why = format!("{group} asked for a body that had not been loaded");
            self.came_upon = Some(group.to_string());
            self.not_entered = Some((at_turn, crate::artifact::Refused::PartWay(why)));
        }
    }

    /// The name by which the kernel holds what the row `g` stands for. `None` for a row that stands for nothing in the kernel: a set, a
    /// tactic, what was not admitted.
    pub(super) fn whole_name(&self, g: GlobalId) -> Option<String> {
        whole_name(&self.table, &self.globals, g)
    }
}

/// [`Elaborating::whole_name`].
#[expect(
    clippy::disallowed_methods,
    reason = "the kernel's name of what a row denotes that the header brings, or that a module which this one reaches passes on, asked outside any group: it reaches a report only where the display asks how one item is written, which leaves a Brought read in the group's record and a Named read in the module's checked file"
)]
pub(super) fn whole_name(table: &Table, globals: &Globals, g: GlobalId) -> Option<String> {
    if let Some(shelf) = table.common.shelf(g) {
        return Some(shelf.whole_name(g));
    }
    match table.whether_it_waits_or_not(g).kernel {
        KernelRef::Con(c) => {
            (globals.data(c.data)).map(|d| d.cons[c.con as usize].name.to_string())
        }
        KernelRef::Def(_)
        | KernelRef::Sealed(_)
        | KernelRef::Sort(_)
        | KernelRef::Record(_)
        | KernelRef::Field(_)
        | KernelRef::Waiting(_) => Some(crate::incr::stable_name(table, globals, g)),
        KernelRef::Set | KernelRef::Tactic(_) | KernelRef::Unadmitted => None,
    }
}

/// Whether `first`, the first segment of a qualifier of the header, is spelled as a module that this one reaches is named. The first
/// answer is kept in `kept` ([`Elaborating::qualifiers_like_modules`]), and becomes a read of the module's checked file.
fn qualifier_like_a_module(
    kept: &mut std::collections::BTreeMap<String, bool>,
    table: &Table,
    globals: &Globals,
    first: &str,
) -> bool {
    if let Some(&named) = kept.get(first) {
        return named;
    }
    #[expect(
        clippy::disallowed_methods,
        reason = "asked outside any group: the answer is kept just below, and becomes a read of the module's checked file"
    )]
    let named = table.module_named(globals, first);
    kept.insert(first.to_string(), named);
    named
}

/// What [`Admit::brought`] is told, made into the ways by which a text about the module writes those items ([`Home::ways`]): by the names that the header brings
/// them under, their own or an `as` name, or behind their module's qualifier. An item that the kernel
/// holds no name for stays whole. Of several ways to write one item, the best one that nothing hides at the place counts ([`antt_text::show::Ways`]).
///
/// `table` is set for the module. `like_a_module`: whether the first segment of a qualifier is spelled as a module that this one reaches is named
/// ([`Table::module_named`]).
fn ways_by_the_header(
    table: &Table,
    globals: &Globals,
    names: &[(String, GlobalId)],
    (passes, mut unlisted): NamesPass,
    qualifiers: &[(String, String)],
    like_a_module: &mut dyn FnMut(&str) -> bool,
) -> antt_text::show::Ways {
    use antt_text::show::Start;
    // A whole name begins as its module's name does, and what is not brought is printed whole. Behind a qualifier that is
    // spelled so (`use lib.Low as lib`), `lib.x` could be another item's whole name: such a qualifier is passed over.
    let mut like_a_whole_name = |spelling: &str| {
        let first = antt_text::show::first_name(spelling);
        let named = like_a_module(first);
        named || table.home.prefix.split('.').next() == Some(first)
    };
    // A qualifier stands for its module, and behind it an item of a module below that one is written too. (The rows of the
    // module itself have starts of their own below, for whoever asks with a name alone: `Home::written`.)
    let mut starts: Vec<Start> = Vec::new();
    for (qualifier, module) in qualifiers {
        if !like_a_whole_name(qualifier) {
            starts.push(Start {
                node: module.as_str().into(),
                text: qualifier.as_str().into(),
                module: true,
            });
        }
    }
    let blocks = (qualifiers.iter()).filter(|it| table.is_a_block(&it.1));
    let blocks: crate::hash::TextSet<&str> = blocks.map(|it| &*it.0).collect();
    let operators_names = |g: GlobalId| {
        let bare = |(spelling, of): &&(String, GlobalId)| {
            *of == g && !spelling.contains('.') && spelling.contains(antt_text::atoms::HOLE)
        };
        names.iter().filter(bare).count()
    };
    let mut applied = Vec::new();
    for (spelling, g) in names {
        let Some(whole) = whole_name(table, globals, *g) else {
            continue;
        };
        let stands_for_it = match spelling.rsplit_once('.') {
            // (A name that a line of the header itself brings, the item's own or an `as` name. Not its whole name, as of an item of `Prim`. And of
            // several operators' names for one item only its own: whether a name can be used in operator form is judged name by name, and kept
            // item by item.)
            None => {
                whole != *spelling
                    && (whole.ends_with(&format!(".{spelling}"))
                        || !spelling.contains(antt_text::atoms::HOLE)
                        || operators_names(*g) < 2)
            }
            // (Behind a name for its module, or for one that passes it on, and under its own name there. A row's `as` name in another module's
            // table is not written: the checked file has a read of the item's own name in that table, and none of a spelling that may come:
            // but a file that prints is held to the whole table of a named block, so its `as` names are written, operators' apart.)
            Some((before, own)) => {
                !like_a_whole_name(spelling)
                    && (whole.ends_with(&format!(".{own}"))
                        || blocks.contains(before) && !own.contains(antt_text::atoms::HOLE))
            }
        };
        if stands_for_it {
            let start = Start {
                node: whole.into(),
                text: spelling.as_str().into(),
                module: false,
            };
            let its = passes.binary_search_by(|it| it.0.cmp(spelling));
            let row = table.whether_it_waits_or_not(*g);
            // (a name that lacks a module's arguments fits no term, but a constructor can stand behind it)
            let takes = |it: &crate::ast::Passes| {
                (row.module.take(it) || !it.all_given()) && !matches!(row.kernel, KernelRef::Con(_))
            };
            match its.ok().filter(|at| takes(&passes[*at].1)) {
                Some(at) => applied.push((start, passes[at].1.clone())),
                None => starts.push(start),
            }
        }
    }
    unlisted.retain(|it| !like_a_whole_name(&it.text));
    (antt_text::show::Ways::new(starts).and_at_levels(applied)).and_behind(unlisted)
}

/// [`Admit::names_pass`]
pub(super) type NamesPass = (
    Vec<(String, crate::ast::Passes)>,
    Vec<antt_text::show::Behind>,
);

/// What [`Admit::operators`] is told, put into the home of the module that `table` is set for: a text about the module writes an application of one of these in
/// operator form.
fn operators_by_the_header(
    table: &mut Table,
    globals: &Globals,
    own: &[(String, Option<crate::ast::Fixity>)],
    others: &[(GlobalId, Option<crate::ast::Fixity>)],
) {
    let prefix = table.home.prefix.clone();
    // (sorted by name; of two entries for a name, the first stays)
    let mut operators: std::collections::BTreeMap<std::sync::Arc<str>, _> = Default::default();
    let own = (own.iter()).map(|(spelling, fixity)| (format!("{prefix}{spelling}"), *fixity));
    let others =
        (others.iter()).filter_map(|(g, fixity)| Some((whole_name(table, globals, *g)?, *fixity)));
    for (name, fixity) in own.chain(others) {
        operators.entry(name.into()).or_insert(fixity);
    }
    table.home.fixities = (operators.iter())
        .filter_map(|(name, fixity)| Some((name.clone(), (*fixity)?.for_the_printer())))
        .collect();
    table.home.operators = operators.into_keys().collect();
}

/// Tells `table` what `group`, a group of the module that it is set for, makes of bare names for whatever is printed from here on: the names that it declares
/// ([`Table::group_declares`]), admitted or not, and what the `open` lines above it brought ([`Table::opens_brought`]). All of it is read off the scoped group.
fn names_by_the_group(table: &mut Table, tk: Toks<'_>, group: &Scoped) {
    let mut names = Vec::new();
    bare_names_declared(group, &mut names);
    table.group_declares(names.into_iter().map(|name| tk.bare(name)));
    // (A `mutual` block's members each carry the names that `open` lines brought, the same for all of them.)
    let opened = match &group.kind {
        ScopedKind::Mutual(members) if !members.is_empty() => &members[0].opened,
        _ => &group.opened,
    };
    // (not the blocks' own operators, which stand in the list too: no `open` line brought those)
    let brought = opened.iter().filter(|o| o.by_an_open());
    table.opens_brought(brought.flat_map(|o| {
        o.spellings().map(|it| match o.labels.is_empty() {
            true => antt_text::show::first_name(it),
            false => it,
        })
    }));
    // (A line binds its names after its group is made, so that group's own list lacks them.)
    if let ScopedKind::Open { names, .. } = &group.kind {
        table.opens_brought(names.iter().map(|o| tk.text(o.name)));
    }
}

/// [`Admit::held_as`]. It decides how an item is written, which `Recorder::written` lists with its answer.
#[expect(clippy::disallowed_methods, reason = "as for `whole_name`")]
pub(super) fn held_as(table: &Table, globals: &Globals, g: GlobalId) -> Option<HeldAs> {
    let whole_name = whole_name(table, globals, g)?;
    let (levels, sealed) = match table.common.shelf(g) {
        Some(shelf) => (shelf.levels_of_the_line(g), shelf.is_sealed(g)),
        None => (
            (table.whether_it_waits_or_not(g).module).levels_of_the_line(),
            is_sealed(table, g),
        ),
    };
    Some(HeldAs {
        whole_name,
        levels,
        sealed,
    })
}

fn is_sealed(table: &Table, g: GlobalId) -> bool {
    let row = table.whether_it_waits_or_not(g);
    match row.kernel {
        KernelRef::Waiting(n) => table.waiting(n).sealed || row.kind == GlobalKind::Bundle,
        _ => row.opens_by().is_some(),
    }
}

impl Admit for Elaborating {
    fn brought(
        &mut self,
        names: &[(String, GlobalId)],
        qualifiers: &[(String, String)],
        covered: &[String],
    ) {
        self.covered = covered.to_vec();
        let (table, globals, kept) = (
            &self.table,
            &self.globals,
            &mut self.qualifiers_like_modules,
        );
        let passes = std::mem::take(&mut self.names_pass);
        self.table.home.ways =
            ways_by_the_header(table, globals, names, passes, qualifiers, &mut |first| {
                qualifier_like_a_module(kept, table, globals, first)
            })
            .but_not(covered.iter().map(|text| text.as_str().into()).collect());
        // (BY NEED. How a type of paths is written goes by what the header brings under the bare word `Path`. antt looks that up by its
        // name, in a group that does not say the word too: `Seen::another_path_is_meant`. So it enters before the first group, where what it needs can be opened.)
        self.brought_as_path = (names.iter().filter(|(spelling, _)| spelling == "Path"))
            .map(|(_, g)| *g)
            .collect();
    }

    /// Each is asked about whether or not anything stands behind it, so that the checked file's reads go by the header's text: a file
    /// that is kept while a module behind a qualifier gets its first `pub` row is the file that a fresh check writes.
    fn qualifiers_begin_with(&mut self, heads: &[String]) {
        self.table.header_qualifiers_read(heads);
        for first in heads {
            let kept = &mut self.qualifiers_like_modules;
            qualifier_like_a_module(kept, &self.table, &self.globals, first);
        }
    }

    fn names_pass(
        &mut self,
        names: Vec<(String, crate::ast::Passes)>,
        unlisted: Vec<antt_text::show::Behind>,
    ) {
        self.names_pass = (names, unlisted);
    }

    fn header_brings(&mut self, says: crate::elab::HeaderSays) {
        self.table.header_read(says);
    }

    fn patterns_brought(&mut self, names: Vec<(String, GlobalId)>) {
        // (the words for a missing case read them, in a group that names none)
        self.brought_as_path.extend(names.iter().map(|it| it.1));
        self.table.header_patterns_read(names);
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the names go into the read that a look-up makes"
    )]
    fn instances_brought(
        &mut self,
        brought: Vec<(GlobalId, crate::ast::Passes)>,
        scope: &mut GlobalTable,
    ) {
        self.takes_the_sets(brought.iter().map(|it| it.0).collect(), scope);
        let each = |named: (GlobalId, crate::ast::Passes)| {
            let all = self.instances_named(named.clone(), &Default::default());
            (all.into_iter()).map(move |(g, passes)| (g, (passes, vec![named.clone()])))
        };
        let mut brought = Vec::from_iter(brought.into_iter().flat_map(each));
        brought.sort_by_cached_key(|(g, (passes, _))| {
            let said = self.table.passes_said(&self.globals, passes);
            (self.place_among_instances(*g, passes), said)
        });
        brought.dedup_by(|(g, it), (first, kept)| {
            let same = (*g, &it.0) == (*first, &kept.0);
            kept.1.extend(it.1.iter().filter(|_| same).cloned());
            same
        });
        let instances: Vec<_>;
        (instances, self.instances_pass) = brought.into_iter().unzip();
        // (their items enter the kernel before the first group, as `Path` does)
        self.brought_as_path.extend(&instances);
        let lines = self.instances_pass.iter().flat_map(|it| it.0.rows());
        self.brought_as_path.extend(lines.map(GlobalId));
        self.instances_brought = instances.len();
        self.instances = instances;
        self.instances_read.clear();
    }

    fn takes_names_unlisted(&self) -> bool {
        true
    }

    fn held_as(&self, g: GlobalId) -> Option<HeldAs> {
        held_as(&self.table, &self.globals, g)
    }

    fn is_sealed(&self, g: GlobalId) -> bool {
        is_sealed(&self.table, g)
    }

    fn can_stand_on_a_line(&mut self, names: Vec<(String, crate::scope::OnALine)>) {
        self.sealed_as = Some(names.into());
    }

    fn free_for_a_use_line(&mut self, names: &[String], under_a_name: &[String]) {
        self.free_names = (names.iter().map(|name| (name.clone(), None)))
            .chain((under_a_name.iter()).map(|module| (String::new(), Some(module.clone()))))
            .collect();
    }

    fn the_advised_lines_go_by<'s>(&mut self, scope: &dyn Fn() -> &'s crate::message::OwnScope) {
        for d in &mut self.decls {
            for e in &mut d.errors {
                e.message.spell_the_imports(scope);
            }
            // (the help's lines are written anew when a module comes to stand for another: [`DepGraph::hold_the_advised_use_lines`])
            if let Some(help) = d.unfolding_help.as_deref_mut()
                && let Some(with) = &mut help.with_use_lines
            {
                with.in_the_scope(scope().clone());
                let after = crate::report::unfolding_help_text(help);
                d.says_instead(NoteKind::UnfoldingHelp, &after);
            }
        }
    }

    fn operators(
        &mut self,
        own: &[(String, Option<crate::ast::Fixity>)],
        others: &[(GlobalId, Option<crate::ast::Fixity>)],
    ) {
        operators_by_the_header(&mut self.table, &self.globals, own, others);
    }

    fn rebinds(&mut self, spellings: Vec<String>) {
        self.next_rebinds = spellings;
    }

    fn binds(&mut self, all: crate::elab::Binds) {
        self.next_binds = all;
    }

    fn patterns_read(&mut self, said: Vec<crate::scope::PatternRead>) {
        self.next_patterns_read = said;
    }

    fn blocks_bind(&mut self, spellings: Vec<String>) {
        self.next_blocks_bind = spellings;
    }

    fn refused_the_open(&mut self) -> bool {
        std::mem::take(&mut self.open_refused)
    }

    fn fields_of_the_open(&mut self) -> Option<crate::scope::FieldsOpened> {
        self.fields_opened.take()
    }

    fn fields_ahead(
        &mut self,
        tk: Toks<'_>,
        scope: &mut GlobalTable,
        so_far: &Scoped,
    ) -> Option<crate::scope::FieldsOpened> {
        self.admit_kept(tk, scope).ok()?;
        let declared = Declared {
            ahead: true,
            ..Declared::default()
        };
        let reports = self.decls.len();
        self.admit_declared(tk, scope, so_far, &declared).ok()?;
        let errors = self.decls.drain(reports..).flat_map(|d| d.errors);
        let limits: Vec<ElabError> = errors.filter(|e| e.limit.is_some()).collect();
        (limits.iter().flat_map(|e| e.limit)).for_each(|limit| self.feels(limit));
        self.question_met = self.question_met.take().or(limits.into_iter().next());
        self.fields_opened.take()
    }

    fn refused_bodies_stand(&self) -> bool {
        self.allow_holes && !self.group_is_built && self.question_met.is_none()
    }

    fn a_refused_open_binds(&mut self, names: &[&str]) {
        self.table.opens_brought(names.iter().copied());
    }

    fn unscoped(
        &mut self,
        tk: Toks<'_>,
        scope: &mut GlobalTable,
        file: FileId,
        group: Option<TokIx>,
        names: &[(TokIx, GlobalKind, Option<Span>)],
        err: &ScopeError,
    ) -> Vec<(TokIx, GlobalId)> {
        self.question_met = None;
        // a group that did not scope runs no kernel task
        let mut figs = Figures::default();
        figs.pending.kind = match names.first().map(|(_, k, _)| *k) {
            Some(GlobalKind::Sort | GlobalKind::Con { .. }) => crate::report::DeclKind::Data,
            Some(GlobalKind::Record | GlobalKind::Field { .. }) => crate::report::DeclKind::Record,
            Some(GlobalKind::Set) => crate::report::DeclKind::Set,
            _ => crate::report::DeclKind::Definition,
        };
        // (its names stay bound for the text below, and count for what is printed there: [`Table::group_declares`]. Not a record's fields, which no
        // bare name means)
        let bare = names
            .iter()
            .filter(|(_, kind, _)| !matches!(kind, GlobalKind::Field { .. }));
        (self.table).group_declares(bare.map(|(name, ..)| tk.bare(*name)));
        // the elaborator's halves, Unadmitted, at the ids `enter_unscoped` gave the scope checker's
        let entered = crate::scope::enter_unscoped(tk, scope, file, names);
        for &(_, g) in &entered {
            #[expect(
                clippy::disallowed_methods,
                reason = "of the rows that were just entered for a group that did not scope: the module's own, and the group is refused"
            )]
            let e = scope.get(g);
            #[expect(clippy::disallowed_methods, reason = "as above")]
            let (pattern, instance) = (scope.is_a_pattern(g), scope.is_an_instance(g));
            self.unscoped_instances.extend(instance.then_some(g));
            self.table.push_aligned(
                g,
                Global {
                    name: e.name.clone(),
                    kind: e.kind,
                    site: e.site,
                    kernel: KernelRef::Unadmitted,
                    level_names: Vec::new(),
                    level_bounds: Default::default(),
                    telescope: Default::default(),
                    determined: Vec::new(),
                    module: crate::elab::ModulePrefix::default(),
                    home: Some(std::sync::Arc::from(&*self.kernel_prefix)),
                    set: Default::default(),
                    unfoldable: false,
                    private: false,
                    axiom: false,
                    pattern,
                    instance,
                    lends: Vec::new(),
                },
            );
        }
        let rows_of_the_scope_checker = scope.len();
        debug_assert_eq!(self.table.len(), rows_of_the_scope_checker);
        if let Some(tok) = group {
            if err.kind == crate::scope::ScopeErrorKind::NotChecked {
                // never checked, for an error reported elsewhere: rejected, with the reason as a
                // note and no error of its own — as a member of a refused `mutual` block is
                let mut rep =
                    figs.sibling_report(tk.text(tok).to_string(), tk.span(tok), Status::Rejected);
                rep.note(Note::new(
                    err.span,
                    NoteKind::NotChecked,
                    err.message.finding(),
                ));
                self.decls.push(rep);
            } else {
                self.reject(
                    &figs,
                    tk,
                    tok,
                    ElabError::from(err.clone()),
                    Vec::new(),
                    Vec::new(),
                );
                self.reported.insert(err.span);
            }
        }
        entered
    }

    fn admit(
        &mut self,
        tk: Toks<'_>,
        scope: &mut GlobalTable,
        group: &Scoped,
    ) -> Result<Vec<(TokIx, GlobalId)>, ScopeError> {
        match self.begin(tk, scope, group) {
            Err(minted) => Ok(minted),
            Ok(declared) => self.admit_declared(tk, scope, group, &declared),
        }
    }

    /// A group whose names are all read off its syntax is kept: they are declared, the scope
    /// checker goes on with them, and the group is admitted at [`Admit::admit_kept`]. Not kept: a
    /// group that is not declared ahead ([`declares_ahead`]); an `open`, whose fields the scope checker waits for.
    fn announce(&mut self, tk: Toks<'_>, scope: &mut GlobalTable, group: Scoped) -> Announced {
        if !declares_ahead(tk, &group) || matches!(group.kind, ScopedKind::Open { .. }) {
            return Announced::Now(group);
        }
        match self.begin(tk, scope, &group) {
            Err(minted) => Announced::Taken(minted),
            Ok(declared) => {
                let names = declared.names();
                self.kept.push_back((group, declared));
                #[cfg(test)]
                KEPT_AT_ONCE.with_borrow_mut(|log| log.push(self.kept.len()));
                Announced::Taken(names)
            }
        }
    }

    fn refused_too(&mut self, more: Vec<(Span, ScopeError)>) {
        for all in more.chunk_by(|a, b| a.0 == b.0) {
            let its = |d: &&mut DeclReport| d.span == all[0].0 && !d.errors.is_empty();
            if let Some(d) = self.decls.iter_mut().find(its) {
                d.errors.extend(all.iter().map(|it| it.1.clone().into()));
            }
        }
    }

    fn ends(&mut self, tk: Toks<'_>, scope: &mut GlobalTable) {
        self.settle(tk, scope);
        self.table.stands_in(&std::mem::take(&mut self.next_binds));
        self.lists_all_that_was_caught();
    }

    fn blocks_pass_on(&mut self, all: Vec<(GlobalId, String)>) {
        let start = |(g, text): (GlobalId, String)| {
            let node = whole_name(&self.table, &self.globals, g)?;
            (self.table.home.a_block_keeps(&node)).then(|| antt_text::show::Start {
                node: node.into(),
                text: text.into(),
                module: false,
            })
        };
        let all = all.into_iter().filter_map(start).collect();
        self.table.home.ways = std::mem::take(&mut self.table.home.ways).and(all);
    }

    fn admit_kept(&mut self, tk: Toks<'_>, scope: &mut GlobalTable) -> Result<(), ScopeError> {
        while let Some((group, declared)) = self.kept.pop_front() {
            let names = declared.names();
            let entered = self.admit_declared(tk, scope, &group, &declared)?;
            assert_eq!(
                entered,
                names,
                "internal error: admitting the group of `{}` entered other names (left) than were declared for it beforehand (right); this is a bug in antt, not in the file being checked: please report this",
                names.first().map_or("?", |(tok, _)| tk.text(*tok))
            );
        }
        Ok(())
    }
}

impl Elaborating {
    /// The first part of a group's admission, which takes its syntax alone: the entry's checks, and
    /// the declaring of its names. `Err`: the checks refused it, and it was entered unadmitted and
    /// reported there; these are the ids for the scope checker to bind.
    fn begin(
        &mut self,
        tk: Toks<'_>,
        scope: &mut GlobalTable,
        group: &Scoped,
    ) -> Result<Declared, Vec<(TokIx, GlobalId)>> {
        let rebinds = std::mem::take(&mut self.next_rebinds);
        let binds = std::mem::take(&mut self.next_binds);
        let walked = self.next_walked.take().into();
        let blocks_bind = std::mem::take(&mut self.next_blocks_bind);
        let patterns_read = std::mem::take(&mut self.next_patterns_read);
        let question_met = self.question_met.take();
        // an entry's own group is held to the entry's checks first; one that fails is entered unadmitted and
        // reported there, and nothing further runs for it. The call has returned before any
        // elaboration starts.
        if let Some(maker) = self.checks
            && let Some(minted) = entry::refused(self, tk, scope, group, maker)
        {
            return Err(minted);
        }
        // the group's names are DECLARED here, before its key is taken or anything of it is
        // elaborated or installed: they have their ids and their scope checker's entries from
        // here on, and whichever road the group takes fills their rows
        let declared = Declared {
            rebinds,
            binds,
            blocks_bind,
            patterns_read,
            question_met,
            walked,
            ..Declared::default()
        };
        if declares_ahead(tk, group) {
            let file = self.file;
            let entry_of = |tok, kind| entry_of(tk, file, tok, kind);
            declare_rows(group, scope, &mut self.table, &entry_of, &declared);
        }
        Ok(declared)
    }

    /// No group is waiting to be admitted. Asserted wherever a file has been scoped to its end: a group left behind would have no
    /// report, and the verdict is read off the reports, so its file could be accepted over text
    /// that nobody elaborated; drained later, it would be read with another file's tokens.
    pub(super) fn nothing_kept(&self) {
        assert!(
            self.kept.is_empty() && self.nothing_is_promised(),
            "internal error: {} declaration group(s) were still waiting to be elaborated when their file had been read to its end; this is a bug in antt, not in the file being checked: please report this",
            self.kept.len()
        );
    }

    /// [`Self::tactic_calls`] gains those of `group`.
    fn list_the_tactics(&mut self, tk: Toks<'_>, group: &Scoped) {
        let Some(all) = &mut self.tactic_calls else {
            return;
        };
        let from = all.len();
        for (of, tactic, in_an_abstract_body, at) in group.tactic_calls() {
            #[expect(
                clippy::disallowed_methods,
                reason = "the row that the text's name was resolved to, which the module's file is held to"
            )]
            let tactic = self.table.stable_name(&self.globals, tactic).to_string();
            let declared = of
                .declared_names()
                .first()
                .map(|it| tk.text(*it).to_string());
            let declaration = declared.unwrap_or_else(|| group_name(tk, of));
            all.push(TacticCall {
                declaration,
                tactic,
                in_an_abstract_body,
                at,
            });
        }
        // (What is read up to an `open` line comes again, right after.)
        let from = (all[..from].iter())
            .rposition(|it| {
                all[from..]
                    .iter()
                    .all(|new| new.declaration != it.declaration)
            })
            .map_or(0, |before| before + 1);
        let mut new = all.split_off(from);
        let key = |it: &TacticCall| (it.declaration.clone(), it.tactic.clone());
        new.sort_by_cached_key(|it| (key(it), it.in_an_abstract_body, it.at.start));
        new.dedup_by_key(|it| key(it));
        new.sort_by_key(|it| it.at.start);
        all.append(&mut new);
    }

    /// The operators of the blocks around `group` are printed in operator form.
    fn reads_the_operators_around(&mut self, group: &Scoped) {
        let own = |o: &crate::scope::OpenedHere| match o.head {
            crate::scope::OpenedFrom::Global(g) if o.operator && !o.by_an_open() => {
                // (a promised definition is not in view here, so its name is read off its row)
                let row = self.table.whether_it_waits_or_not(g);
                let whole = match row.site.file == self.file {
                    true => format!("{}{}", self.kernel_prefix, row.name),
                    false => whole_name(&self.table, &self.globals, g)?,
                };
                Some((whole.into(), o.fixity?.for_the_printer()))
            }
            _ => None,
        };
        let opened = [group].into_iter().chain(group.below().next());
        let mut all = Vec::from_iter(opened.flat_map(|it| &it.opened).filter_map(own));
        let home = &mut self.table.home;
        let mut names = Vec::from_iter(all.iter().map(|it| &it.0).chain(&*home.operators).cloned());
        all.extend(home.fixities.iter().cloned());
        names.sort();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        (home.operators, home.fixities) = (names.into(), all.into());
    }

    /// The rest of a group's admission, its names declared ([`Elaborating::begin`]).
    fn admit_declared(
        &mut self,
        tk: Toks<'_>,
        scope: &mut GlobalTable,
        group: &Scoped,
        declared: &Declared,
    ) -> Result<Vec<(TokIx, GlobalId)>, ScopeError> {
        // The names that the group binds count for what is printed from here on, admitted or not. Said here and not where the names are declared:
        // groups are declared ahead, several at a time, and are admitted one by one in the order of the text, on either road, before the
        // group's key is taken and its record judged.
        if self.units.is_empty() {
            self.table.next_place(&self.globals);
        }
        names_by_the_group(&mut self.table, tk, group);
        // (A `where` function's holes are its function's goals, and a boundary in one member of a `mutual` block can show another member's hole: so the top-level group has one numbering.)
        if self.units.is_empty() {
            self.table.holes_of_the_group = group.holes(tk);
            self.list_the_tactics(tk, group);
        }
        // every definition is compiled inside some group's admission: whatever rows came in
        // since the last one (a group's, a loaded module's) are indexed before this one starts
        self.table.index_data(&self.globals);
        // Somewhere in this group a spelling that it binds means the variable. So while the group is admitted, which is while the
        // texts of its report are printed and its record is judged, the header counts as not bringing that spelling, but for
        // `OfTheHeader::InAPattern`.
        if let Some(all) = tk.tokens().in_blocks.get()
            && !self.table.home.ways.has_blocks()
        {
            self.table.has_blocks(all);
        }
        let ways = self.table.home.ways.clone();
        let bound_before = self.table.group_binds(&declared.rebinds, &declared.binds);
        if !declared.rebinds.is_empty() {
            let rebound = |first: &str| (declared.rebinds.iter()).any(|s| **s == *first);
            self.table.home.ways = ways.less(&rebound);
        }
        self.table.stands_in(&declared.binds);
        let home = &self.table.home;
        let operators = (home.operators.clone(), home.fixities.clone());
        if !declared.binds.within.is_empty() {
            self.reads_the_operators_around(group);
        }
        // (For the line that the unfolding help advises: where an `unfolding` line stands, only the parameters of the `module _` blocks
        // around the group are in scope. Behind a qualifier that one of them hides nothing can be written there. A bare name means
        // a definition there whatever is bound.)
        let all_sealed_as = self.sealed_as.clone();
        if let Some(sealed_as) =
            (self.sealed_as.as_mut()).filter(|_| !declared.blocks_bind.is_empty())
        {
            let free = |(spelling, _): &&(String, _)| match spelling.split_once('.') {
                Some((first, _)) => !(declared.blocks_bind.iter()).any(|s| **s == *first),
                None => true,
            };
            if !sealed_as.iter().all(|it| free(&it)) {
                *sealed_as = sealed_as.iter().filter(free).cloned().collect();
            }
        }
        let as_it_came = group;
        if self.units.is_empty() && self.table.some_sets_wait() {
            let (mut todo, mut named) = (vec![group], Vec::new());
            while let Some(g) = todo.pop() {
                named.extend(g.ast.terms().filter_map(|it| match it {
                    crate::ast::Tm::Head(crate::ast::Head::Global(g, _)) => Some(*g),
                    _ => None,
                }));
                named.extend(g.ast.instances_told().iter().map(|it| it.1));
                todo.extend(g.below());
            }
            #[expect(
                clippy::disallowed_methods,
                reason = "the cache's own code: it finds the sets whose members it looks up"
            )]
            named.retain(|g| scope.get(*g).kind == GlobalKind::Set);
            self.takes_the_sets(named, scope);
        }
        let written_out = self.sets_written_out(scope, group);
        let group = written_out.as_ref().unwrap_or(group);
        let first = declared.names().first().map(|it| it.1);
        let above = |g: &mut GlobalId| first.is_none_or(|first| *g < first);
        (self.instances).extend(self.unscoped_instances.extract_if(.., above));
        let in_one_order = self.shared_names_in_one_order(scope, group);
        let group = in_one_order.as_ref().unwrap_or(group);
        let with_instances = self.instances_written_in(tk, group);
        let group = with_instances.as_ref().unwrap_or(group);
        let within = match self.gather {
            Gather::Fillings(at) if self.pack.is_some() => Some(at),
            Gather::Types(at) => Some(at),
            _ => self.table.types_within,
        };
        let within = within.filter(|_| self.note_types && self.units.is_empty());
        // (the key holds `note_types`, and must be a check's)
        self.note_types &= within.is_none();
        // (the entry's walk holds only if the group was not rewritten above)
        let walked = (declared.walked.take()).filter(|_| std::ptr::eq(group, as_it_came));
        // (the key of a group that gets a record: [`Self::admit_recording`])
        let keyed = (self.recorder.is_enabled()).then(|| self.key_and_look(tk, group, walked));
        // (a group that touches the stretch is elaborated with its types: no record is installed or made)
        let mut pack_aside = None;
        if let Some(within) = within {
            // (asked at a place, the others go as in a check also where nothing is recorded)
            let unkeyed = keyed.is_none() && matches!(self.gather, Gather::Types(_));
            let unkeyed = unkeyed.then(|| self.key_of(tk, (group, None), &[]));
            self.note_types = match keyed.as_ref().or(unkeyed.as_ref()) {
                Some(Ok((.., extent))) => {
                    extent.bytes.0 <= within.end && within.start <= extent.bytes.1
                }
                _ => true,
            };
            pack_aside = self.pack.take_if(|_| self.note_types);
        }
        self.settle_what_it_needs(tk, scope, (group, declared), keyed.as_ref());
        // BY NEED: what a top-level group refers to enters before the group begins, while no group of the kernel's is open; and
        // what the reads of its record name, by which the record is judged. (A session with a cache records. The walk fails only by a fault of antt's own,
        // or where the group is too deep for it.)
        #[cfg(test)]
        let ahead = !crate::by_need::NOTHING_ENTERS_AHEAD.get();
        #[cfg(not(test))]
        let ahead = true;
        if self.units.is_empty() {
            let path = std::mem::take(&mut self.brought_as_path);
            self.enter_the_rows(&path, Some(&mut *scope));
        }
        if ahead
            && self.units.is_empty()
            && self.loader.is_some()
            && let Some(Ok((key, cited, extent))) = &keyed
        {
            self.enter_the_rows(cited, Some(&mut *scope));
            // (a print reads the arguments of each line in force, to see whether its name fits)
            let told = match &group.kind {
                ScopedKind::Mutual(members) if !members.is_empty() => &members[0],
                _ => group,
            };
            let lines = Vec::from_iter(told.opened.iter().flat_map(|it| it.head.lines()));
            self.enter_the_rows(&lines, Some(&mut *scope));
            let found = (self.pack.as_ref()).and_then(|pf| pf.found_without_the_flag);
            let key = found.or(key.map(|key| crate::records::RecordKey(key.0)));
            let bodies = key.map(|key| self.enter_what_its_record_read(key, scope));
            let bodies = bodies.unwrap_or_default();
            self.open_under((&extent.unfolds, &bodies), Some(&mut *scope));
            #[cfg(test)]
            #[expect(clippy::disallowed_methods, reason = "a fault that a test plants")]
            if let Some(name) = crate::by_need::LOOKS_UP.get() {
                _ = self.table.name_taken(&self.globals, name);
            }
        }
        let (began, groups) = (std::time::Instant::now(), self.group_reads.len());
        let entered = self.admit_entered(tk, scope, group, declared, keyed);
        if within.is_some() {
            self.note_types = true;
            self.pack = self.pack.take().or(pack_aside);
        }
        let installed = self.group_reads[groups..].iter().any(|g| g.installed);
        if group.sealing.opaque && !installed && !self.has_just_promised() {
            self.ahead.one_took(began.elapsed());
        }
        self.table.home.ways = ways;
        (self.table.home.operators, self.table.home.fixities) = operators;
        self.table.group_done(bound_before);
        self.sealed_as = all_sealed_as;
        // (whichever road the group took)
        let left = declared.left();
        assert!(
            left.is_empty(),
            "internal error: `{}` was declared, and its group's admission ended without filling its row in the elaborator's table ({} such name(s)); this is a bug in antt, not in the file being checked: please report this",
            left.first().map_or("?", |tok| tk.text(*tok)),
            left.len()
        );
        entered
    }

    /// The same, when all that it names has entered.
    pub(super) fn admit_entered(
        &mut self,
        tk: Toks<'_>,
        scope: &mut GlobalTable,
        group: &Scoped,
        declared: &Declared,
        mut keyed: Option<Keyed>,
    ) -> Result<Vec<(TokIx, GlobalId)>, ScopeError> {
        loop {
            match self.admit_once(tk, scope, group, declared, keyed) {
                ControlFlow::Break(entered) => return entered,
                ControlFlow::Continue(again) => keyed = again,
            }
        }
    }

    /// `Continue`: the group ran past a promise, and is to be admitted again.
    fn admit_once(
        &mut self,
        tk: Toks<'_>,
        scope: &mut GlobalTable,
        group: &Scoped,
        declared: &Declared,
        keyed: Option<Keyed>,
    ) -> ControlFlow<Entered, Option<Keyed>> {
        let again = self.may_run_again(declared, &keyed);
        let judged = match (&keyed, &self.ahead.resumed) {
            (Some(Ok(parts)), None) => {
                Some(self.judge_the_record(tk, scope, (group, declared), parts.0))
            }
            _ => None,
        };
        let judged_so = judged.as_ref().map(|it| &it.1);
        if let Some(entered) = self.promise(tk, scope, (group, declared), &keyed, judged_so) {
            return ControlFlow::Break(Ok(entered));
        }
        // (of a top-level group: where the kernel's tables stand before it)
        let came_from = (self.units.is_empty()).then(|| self.table.items_so_far(&self.globals));
        if came_from.is_some() {
            let so_far = (self.ahead.resumed.as_mut()).map(|it| std::mem::take(&mut it.supposed));
            *self.table.supposed() = so_far.unwrap_or_default();
        }
        if came_from.is_some() && self.loader.is_some() {
            self.table.begin_a_run();
        }
        self.begin_unit();
        let caught_before = self.caught.borrow().len();
        let reports_before = self.decls.len();
        self.fields_opened = None;
        let waiting = std::mem::replace(&mut self.question_met, declared.question_met.clone());
        let entered = self.admit_recording(tk, scope, group, declared, keyed, judged);
        if let Some(again) = again.filter(|_| std::mem::take(&mut self.ahead.again)) {
            self.question_met = waiting;
            let keyed = self.undo_and_settle(tk, scope, declared, (again, caught_before));
            return ControlFlow::Continue(keyed);
        }
        let mut decls = std::mem::take(&mut self.decls);
        let auxiliary = (decls[reports_before..].iter_mut()).flat_map(|d| &mut d.auxiliary);
        self.print_the_auxiliaries(auxiliary, || place_of(tk, self.file, group, declared));
        // (in no record: spelling and right are looked up at each telling)
        let errors = (decls[reports_before..].iter_mut()).flat_map(|d| &mut d.errors);
        errors.for_each(|e| self.tell_the_guess(e));
        self.decls = decls;
        if let Ok(entered) = &entered {
            // (the members of a set of the file's own are in scope by their names)
            let row = |g: &GlobalId| self.table.whether_it_waits_or_not(*g);
            let marked = |g: &GlobalId| row(g).instance && row(g).kernel != KernelRef::Set;
            let own: Vec<GlobalId> = entered.iter().map(|it| it.1).filter(marked).collect();
            self.instances.extend(own);
            self.find_the_fields_opened(tk, scope, (group, entered), declared, reports_before);
        }
        if let Some(limit) = std::mem::replace(&mut self.question_met, waiting) {
            let errors = (self.decls[reports_before..].iter_mut()).flat_map(|d| &mut d.errors);
            (errors.filter(|e| crate::scope::left_unparsed(&e.message)))
                .for_each(|e| *e = limit.clone());
        }
        // (whichever road the group took: a report from a record is numbered like one that was just made)
        if came_from.is_some() {
            for report in &mut self.decls[reports_before..] {
                report.number_the_goals(&self.table.holes_of_the_group);
            }
        }
        let noted = self.decls[reports_before..].iter().flat_map(|d| &d.noted);
        let mut warned_at: Vec<Span> =
            (noted.filter(|n| n.kind.is_a_warning()).map(|n| n.at)).collect();
        // (in no record, since every run's scope check says it anew)
        if let Some(first) = self.decls[reports_before..].first_mut() {
            // (the scope check has looked at the definition's row, so the module's file has a read of it)
            let a_constant = |g| {
                let row = self.table.whether_it_waits_or_not(g);
                let blocks = row.module.blocks.iter().map(|b| b.2 as usize).sum();
                row.telescope.iter().skip(blocks).all(Option::is_some)
            };
            let always = (declared.patterns_read.iter())
                .filter(|p| p.always && p.of_a_constant.is_none_or(a_constant));
            // (one warning for each place: the first)
            let new = |note: &Note| {
                let new = !warned_at.contains(&note.at);
                warned_at.extend(note.kind.is_a_warning().then_some(note.at));
                new
            };
            first.note_each(always.map(crate::scope::PatternRead::as_a_note).filter(new));
        }
        // (the rest is said of a refused declaration alone, once for a `mutual` block)
        let mut reports = self.decls[reports_before..].iter_mut();
        if let Some(refused) =
            reports.find(|d| d.status == Status::Rejected && !d.errors.is_empty())
        {
            // (A pattern that was read as a constructor, or a path that was read as a record, is told of only where the refusal is that it does not fit its place.
            // Others stand there too, and are about something else: a clause that is not wanted, a label that the function lacks.)
            let does_not_fit = |e: &ElabError| {
                use ElabErrorKind as K;
                matches!(
                    e.kind,
                    K::ExpectedDataType
                        | K::ConstructorOfWrongType
                        | K::ConstructorArity
                        | K::ExpectedRecord
                )
            };
            let errors = &refused.errors;
            let told = (declared.patterns_read.iter())
                .filter(|p| !p.always)
                .filter(|p| {
                    !p.there_only || errors.iter().any(|e| e.span == p.at && does_not_fit(e))
                })
                .map(|p| Note::new(p.at, NoteKind::PatternRead, &p.said));
            let told: Vec<Note> = told.collect();
            refused.note_each(told);
            for e in refused.errors.iter_mut().filter(|e| does_not_fit(e)) {
                let mut here = declared.patterns_read.iter().filter(|p| p.at == e.span);
                if let Some(name) = here.find_map(|p| p.constructor.clone()) {
                    let added = crate::matter::Added::TheNameIsAConstructor { name };
                    (e.message).adding(|| Some(added.clone()), |message| added.apply(message));
                }
            }
        }
        // (What was caught in this admission is this group's)
        for caught in &mut self.caught.borrow_mut()[caught_before..] {
            if caught.declaration.is_empty() {
                caught.declaration = group_name(tk, group);
            }
        }
        self.end_unit(entered.is_ok());
        if came_from.is_some() && self.loader.is_some() {
            let errors = self.decls[reports_before..].iter().flat_map(|d| &d.errors);
            if (errors.map(|e| e.limit).chain([self.limit_felt])).any(|at| at == Some(Limit::Body))
            {
                self.a_body_was_missed(&group_name(tk, group));
            }
            let mut missed = self.table.end_the_run();
            missed.extend(self.ahead.resumed.iter().flat_map(|it| &it.missed));
            missed.sort_unstable();
            missed.dedup();
            if let Some(first) = missed.first() {
                let (n, name) = (missed.len(), self.table.by_need().name(*first));
                let why = format!(
                    "{} asked for {n} item(s) that had not been loaded, the first {name}",
                    group_name(tk, group)
                );
                if self.not_entered.is_none() {
                    self.came_upon = Some(name.to_string());
                    self.not_entered = Some((first.0, crate::artifact::Refused::PartWay(why)));
                }
            }
        }
        if let Some(from) = came_from {
            let came = self.table.came_since(&self.globals, from);
            if came.len() > 1 {
                self.groups.push(came);
            }
        }
        ControlFlow::Break(entered)
    }
}

impl Elaborating {
    /// A copy of `group` in which each arena holds what a look-up goes by ([`crate::ast::Instances`]), and each clause names the `⦃x⦄` that it passes over.
    /// `None`: no instance is in scope, and the group marks and binds none. It serves every front end's groups alike.
    #[expect(
        clippy::disallowed_methods,
        clippy::disallowed_fields,
        reason = "the names go into the reads that a look-up makes, which are written here"
    )]
    fn instances_written_in(&mut self, tk: Toks<'_>, group: &Scoped) -> Option<Scoped> {
        use crate::ast::{Head, Tm};
        let blocks = match &group.kind {
            ScopedKind::Mutual(members) if !members.is_empty() => &members[0].modules,
            _ => &group.modules,
        };
        // (An instance holds in its named blocks alone: whether number `k` does under the first `depth` blocks. One that was refused has no blocks, and goes by its name.)
        let (table, globals, all) = (&self.table, &self.globals, &self.instances);
        let (brought, any) = (
            self.instances_brought,
            tk.tokens().in_blocks.get().is_some(),
        );
        let path = |name: &str| name.len() - antt_text::names::bare(name).len();
        let own = group.declared_names().first().map(|it| tk.text(*it));
        let own = own.filter(|it| antt_text::names::made_for(it) == *it);
        let holds = |k: usize, depth: usize| {
            let open = |it: &crate::elab::BlockId| blocks[..depth].iter().any(|b| b.0 == it.module);
            let own_holds = |row: &crate::elab::Global| {
                (row.module.blocks.iter()).all(|it| !it.0.module.is_named() || open(&it.0))
                    && (row.kernel != KernelRef::Unadmitted
                        || own.is_none_or(|it| it.starts_with(&row.name[..path(&row.name)])))
            };
            k < brought || !any || own_holds(table.whether_it_waits_or_not(all[k]))
        };
        let named = (blocks.iter().map(|it| it.0)).rfind(|it| it.is_named());
        // (how many of `instances` stand above, and the read of those in scope: above each block, which its first group tells, and here)
        let so_far = (all.len(), named);
        let passing = &self.instances_pass;
        let passes = |k: usize| passing.get(k).map(|it| it.0.clone()).unwrap_or_default();
        let places = blocks.iter().map(|b| Some(b.0)).chain([None]);
        let scopes: Vec<(usize, crate::records::Read)> = (places.enumerate())
            .map(|(depth, block)| {
                let name = |k: usize| match table.passes_said(globals, &passes(k)) {
                    text if text.is_empty() => table.stable_name(globals, all[k]),
                    text => format!("{} {text}", table.stable_name(globals, all[k])).into(),
                };
                let held = || (0..all.len()).filter(|k| holds(*k, depth));
                let names = || held().map(|k| (name(k), table.rhash(globals, all[k])));
                let read = || (so_far, crate::incr::instances_read(block, names()));
                let kept = self.instances_read.entry(block).or_insert_with(read);
                if block.is_none() && kept.0 != so_far {
                    *kept = read();
                }
                (kept.0.0, kept.1.clone())
            })
            .collect();
        // (each with how many blocks must be open for it)
        let least = |k| Some((k, (0..=blocks.len()).find(|depth| holds(k, *depth))?));
        let held = Vec::from_iter((0..all.len()).filter_map(least));
        self.table.instances_in_scope = scopes.iter().map(|it| it.1.clone()).collect();
        // (The key is made of the copy, so it shows these fields' names.)
        let fields = |c| (self.table.filled(c)).map_or(&[][..], |row| &row.telescope);
        let (mut todo, mut helpers, mut binds) = (vec![(group, false)], Vec::new(), false);
        while let Some((g, a_helper)) = todo.pop() {
            let (names, matches_one) = g.instance_binders(g.ast.terms(), &fields);
            binds |= g.sealing.instance || !names.is_empty() || matches_one;
            if a_helper && g.sealing.instance {
                helpers.extend(g.declared_names());
            }
            let of_clauses = matches!(g.kind, ScopedKind::Function { .. });
            todo.extend(g.below().rev().map(|below| (below, of_clauses)));
        }
        // (those that are told with the group, and so stand in its key: above each block, and here)
        let told = match &group.kind {
            ScopedKind::Mutual(members) if !members.is_empty() => &members[0],
            _ => group,
        };
        let here = blocks_of(self.file, group);
        let named = told.ast.instances_told();
        let each = |(at, g, passes, hidden): &crate::ast::InstanceTold| {
            let all = self
                .instances_named((*g, passes.clone()), &here)
                .into_iter();
            Vec::from_iter(all.map(|(g, passes)| (*at, g, passes, *hidden)))
        };
        let mut told = Vec::from_iter(named.iter().flat_map(each));
        // (an instance is hidden if all that bring it are)
        told.retain(|(at, g, passes, hidden)| {
            let mut all = self.instances.iter().zip(passing);
            let by = all.find(|it| *hidden && (it.0, &it.1.0) == (g, passes));
            let gone = |(by, its): &(_, _)| named.contains(&(*at, *by, Clone::clone(its), true));
            by.is_none_or(|it| it.1.1.iter().all(gone))
        });
        let (hidden, used): (Vec<_>, Vec<_>) = told.iter().partition(|it| it.3);
        for (_, g, passes, _) in &used {
            (self.brought_as_path).extend(passes.rows().map(GlobalId).chain([*g]));
        }
        // (other files' in the header's order, each with how many of the header's go before it; this file's last, as written)
        let (last, first): (Vec<_>, Vec<_>) =
            (used.into_iter()).partition(|it| self.is_of_the_file(it.1));
        let mut first = Vec::from_iter(
            (first.into_iter()).map(|it| (self.place_among_instances(it.1, &it.2), it)),
        );
        first.sort_by(|a, b| a.0.cmp(&b.0));
        let place = |k: usize| self.place_among_instances(self.instances[k], &passes(k));
        let after = |its| held[..brought].partition_point(|(k, _)| place(*k) <= its);
        let first = first.into_iter().map(|(its, it)| (it, after(its)));
        let used = Vec::from_iter(first.chain(last.into_iter().map(|it| (it, usize::MAX))));
        if held.is_empty() && helpers.is_empty() && !binds && used.is_empty() {
            return None;
        }
        let (mut copy, mut binders) = (group.clone(), Set::default());
        let mut todo = vec![&mut copy];
        while let Some(g) = todo.pop() {
            g.name_the_instances_passed_over(tk);
            g.name_the_fields_passed_over(tk, &fields);
            let (names, _) = g.instance_binders(g.terms_in_use(), &fields);
            binders.extend(names.into_iter().map(|x| tk.binder_id(x)));
            todo.extend(g.below_mut());
        }
        let binders = std::sync::Arc::new(binders);
        let public = group.declares_something_public(tk);
        let levels_around = blocks.iter().map(|it| it.2).sum();
        let admitted = |g| self.table.whether_it_waits_or_not(g).kernel != KernelRef::Unadmitted;
        let mut todo = vec![&mut copy];
        while let Some(g) = todo.pop() {
            let (from, ast) = (g.ast.len(), &mut g.ast);
            let mut name = |head| ast.push(Span::default(), Tm::Head(head));
            // (a host's group may stand outside the line over which a stated line passes levels)
            let here = |k| Some(passes(k)).filter(|it| it.begins_below(levels_around));
            let head = |&(k, least): &(usize, usize)| {
                let head = Head::Global(self.instances[k], here(k).unwrap_or_default());
                (k, least, name(head))
            };
            let all: Vec<_> = held.iter().map(head).collect();
            let head = |(it, after): &(&crate::ast::InstanceTold, usize)| {
                (it.0, *after, (it.1, name(Head::Global(it.1, it.2.clone()))))
            };
            let used: Vec<_> = used.iter().map(head).collect();
            let own: Vec<_> = helpers.iter().map(|it| name(Head::Where(*it))).collect();
            let in_scope = |(len, read): &(usize, crate::records::Read), at: u32, own: &[_]| {
                let mut told = used.iter().filter(|it| it.0 == at).peekable();
                let hides = |it: &&crate::ast::InstanceTold, k| {
                    (it.0, it.1) == (at, self.instances[k])
                        && it.2 == passes(k)
                        && k < self.instances_brought
                };
                let shown = (all.iter().take_while(|it| it.0 < *len))
                    .filter(|it| it.1 <= at as usize && !hidden.iter().any(|h| hides(h, it.0)));
                let mut all = Vec::new();
                for &(k, _, name) in shown {
                    let before = || told.next_if(|it| it.1 <= k);
                    all.extend(std::iter::from_fn(before).map(|it| it.2));
                    all.push((self.instances[k], name));
                }
                let all = all.into_iter().chain(told.map(|it| it.2));
                let (yes, no): (Vec<_>, Vec<_>) = all.partition(|it| admitted(it.0));
                crate::ast::InScope {
                    names: (yes.iter().map(|it| &it.1).chain(own).copied()).collect(),
                    not_admitted: no.iter().map(|it| it.1).collect(),
                    read: read.clone(),
                }
            };
            let (here, above) = scopes.split_last().expect("one for the group");
            let instances = crate::ast::Instances {
                above_blocks: ((0..).zip(above).take(g.modules.len()))
                    .map(|(k, it)| in_scope(it, k, &[]))
                    .collect(),
                here: in_scope(here, u32::MAX, &own),
                public,
                binders: binders.clone(),
            };
            g.ast.made_for_no_text(from);
            g.ast.set_instances(instances);
            if !g.ast.instances_told().is_empty() {
                g.ast.set_instances_told(told.clone());
            }
            todo.extend(g.below_mut());
        }
        Some(copy)
    }

    /// What orders the instances that lines bring from other files: the whole name, then what is passed. That does not count where terms are passed,
    /// whose names are made up: such lines keep their order.
    #[expect(
        clippy::disallowed_methods,
        reason = "the names go into the read that a look-up makes, or into the group's key"
    )]
    fn place_among_instances(
        &self,
        g: GlobalId,
        passes: &crate::ast::Passes,
    ) -> (std::sync::Arc<str>, String) {
        let said = match passes.rows().next() {
            Some(_) => String::new(),
            None => self.table.passes_said(&self.globals, passes),
        };
        (self.table.stable_name(&self.globals, g), said)
    }

    fn is_of_the_file(&self, g: GlobalId) -> bool {
        self.table.whether_it_waits_or_not(g).site.file == self.file
    }

    /// The instance, or the members of a set of instances. The module's checked file holds a read of each row of another module on the way.
    fn instances_named(
        &self,
        (g, passes): (GlobalId, crate::ast::Passes),
        here: &crate::elab::ModulePrefix,
    ) -> Vec<(GlobalId, crate::ast::Passes)> {
        let row = self.table.whether_it_waits_or_not(g);
        if row.site.file != self.file {
            self.looked_at.row(g);
        }
        if row.kernel != KernelRef::Set || !row.instance {
            return vec![(g, passes)];
        }
        let all =
            (self.members_written_out(g, (passes, here))).expect("each set is gone through once");
        // (an interface may be older than what its set lists)
        let each = |it: (_, _)| match it.0 {
            crate::ast::Head::Global(g, passes) => Some((g, passes)),
            _ => None,
        };
        let marked = |it: &(_, _)| self.table.whether_it_waits_or_not(it.0).instance;
        all.into_iter().filter_map(each).filter(marked).collect()
    }

    /// A SET IS A NAMED LIST (spec §4.13, "Named sets"): a copy of `group` in which each set's bare name that is an entry of a
    /// tactic's list has the names of the set's members in its place ([`crate::ast::Tm::Brought`]), those of the sets that it lists
    /// among them. (`← S` is refused there.) `None`: no list of the group names a set. Nothing else puts a set's members in its place. It comes before the
    /// group's key is taken, so the key holds the members' names, and before anything is elaborated, so neither the elaborator
    /// nor a tactic meets a set. It serves every front end's groups alike.
    fn sets_written_out(&self, scope: &GlobalTable, group: &Scoped) -> Option<Scoped> {
        use crate::tactic::Place;
        #[expect(
            clippy::disallowed_methods,
            reason = "the tactic stands in the group's tree, so it has a read, and its row's hash holds its shapes"
        )]
        let lists = |tactic: GlobalId, shape: u32| -> Vec<bool> {
            let GlobalKind::Tactic(shapes, _) = scope.get(tactic).kind else {
                return Vec::new();
            };
            let places = shapes.get(shape as usize).map_or(&[][..], |s| s.places);
            (places.iter().filter(|p| !matches!(p, Place::Word(_))))
                .map(|p| matches!(p, Place::List))
                .collect()
        };
        let sets_named = |ast: &crate::ast::Ast| -> Vec<(crate::ast::TmRef, GlobalId, bool)> {
            let mut named = ast.named_in_lists(&lists);
            named.retain(|(_, g, _)| {
                self.table.whether_it_waits_or_not(*g).kernel == KernelRef::Set
            });
            named
        };
        // (the groups inside a group, each with an arena of its own)
        fn inner(g: &Scoped) -> Vec<&Scoped> {
            match &g.kind {
                ScopedKind::Function { clauses, .. } => {
                    clauses.iter().flat_map(|c| c.where_.iter()).collect()
                }
                ScopedKind::Mutual(members) => members.iter().collect(),
                ScopedKind::Data(_)
                | ScopedKind::Record(_)
                | ScopedKind::Open { .. }
                | ScopedKind::Ruleset { .. } => Vec::new(),
            }
        }
        let (mut todo, mut any) = (vec![group], false);
        while let Some(g) = todo.pop() {
            any |= !sets_named(&g.ast).is_empty();
            todo.extend(inner(g));
        }
        if !any {
            return None;
        }
        let here = blocks_of(self.file, group);
        let mut copy = group.clone();
        let mut todo = vec![&mut copy];
        while let Some(g) = todo.pop() {
            for (name, set, back) in sets_named(&g.ast) {
                if self.table.get(set).instance {
                    let set = found::row(self.table.get(set));
                    let finding = crate::matter::scope::Finding::InstancesInAList { set };
                    let refusal = ScopeError {
                        span: g.ast.span(name),
                        message: crate::message::Message::of(finding),
                        kind: Default::default(),
                    };
                    (g.ast).replace(name, crate::ast::Tm::Refused(Box::new(refusal)));
                    continue;
                }
                // (a written list has no such form; whichever tactic comes to the entry gets this as its refusal)
                if back {
                    let refusal = ScopeError {
                        span: g.ast.span(name),
                        message: format!(
                            "`←` marks one equation, and `{}` is a set; mark its members where it is declared",
                            crate::names::shown(&self.table.get(set).name)
                        )
                        .into(),
                        kind: Default::default(),
                    };
                    g.ast
                        .replace(name, crate::ast::Tm::Refused(Box::new(refusal)));
                    continue;
                }
                let crate::ast::Tm::Head(crate::ast::Head::Global(_, passes)) = g.ast.get(name)
                else {
                    unreachable!("a set is named by a global's head")
                };
                match self.members_written_out(set, (passes.clone(), &here)) {
                    Some(members) => g.ast.bring(name, &members),
                    None => {
                        let finding =
                            crate::matter::resource_limit::Finding::SetStandsForTooManyEntries {
                                set: Box::new(found::row(self.table.get(set))),
                                most: SET_ENTRIES_MAX,
                            };
                        let refusal = ScopeError {
                            span: g.ast.span(name),
                            message: crate::message::Message::of(finding),
                            kind: crate::scope::ScopeErrorKind::ResourceLimit,
                        };
                        g.ast
                            .replace(name, crate::ast::Tm::Refused(Box::new(refusal)));
                    }
                }
            }
            match &mut g.kind {
                ScopedKind::Function { clauses, .. } => {
                    (clauses.iter_mut()).for_each(|c| todo.extend(&mut c.where_));
                }
                ScopedKind::Mutual(members) => todo.extend(members),
                ScopedKind::Data(_)
                | ScopedKind::Record(_)
                | ScopedKind::Open { .. }
                | ScopedKind::Ruleset { .. } => {}
            }
        }
        Some(copy)
    }

    /// THE CONSTRUCTORS THAT SHARE A NAME HAVE ONE ORDER (spec §4.5): a copy of `group` in which they stand so at each use of such a name. First those that the module declares, as it
    /// declares them; then the others, by the whole names of their data types. `None`: they stand so already. So neither the order of `use` lines nor a front end's
    /// decides anything in elaboration, and the print of a built module is held to the set alone (`crate::print::net`). It comes before the group's key is taken, so the key holds this order.
    #[expect(
        clippy::disallowed_methods,
        reason = "all that is learned is the order, which the group's key holds; each constructor stands in the group's tree, so it has a read, and its row's hash holds its data type's name"
    )]
    fn shared_names_in_one_order(&self, scope: &GlobalTable, group: &Scoped) -> Option<Scoped> {
        let name = |g| self.table.stable_name(&self.globals, g);
        let rank = |c: &GlobalId| {
            let GlobalKind::Con { sort } = scope.get(*c).kind else {
                unreachable!("the scope checker and the session's check list constructors alone");
            };
            let of = name(sort);
            // (by its name and not by its file: the modules of a host's entry are one file)
            match of.strip_prefix(&*self.kernel_prefix) {
                // (a module's names get their ids in the order declared)
                Some(own) if own == scope.get(sort).name => (None, c.0),
                // (and then by its own name: two refused data types can have one name)
                _ => (Some([of, name(*c)]), 0),
            }
        };
        if (group.shared_names().iter()).all(|cs| cs.is_sorted_by_key(rank)) {
            return None;
        }
        let mut copy = group.clone();
        for cs in copy.shared_names_mut() {
            cs.sort_by_cached_key(rank);
        }
        Some(copy)
    }

    /// The members of `set` in order, each as a text names it and with whether it is marked `←`; where it lists a set, that set's.
    /// `None`: they are more than [`SET_ENTRIES_MAX`]. (By a work list: sets nest as deep as a text likes. A set that is listed twice
    /// is written out twice, as its list would be, so thirty sets that each list the one before twice stand for 2³⁰ entries: hence the bound.)
    /// `passes`: what the set's name passes. It goes on to the members of the set's own module, and into what the others' names pass there.
    fn members_written_out(
        &self,
        set: GlobalId,
        (passes, here): (crate::ast::Passes, &crate::elab::ModulePrefix),
    ) -> Option<Vec<(crate::ast::Head, bool)>> {
        use crate::ast::Head;
        use antt_tree::rows::Block;
        let mut out = Vec::new();
        let file = |g| self.table.whether_it_waits_or_not(g).site.file;
        // (whether the levels of the nearest line name no parameter but those that a line may give to the set)
        let over_the_first = |set, passes: &crate::ast::Passes| {
            let blocks = &self.table.whether_it_waits_or_not(set).module.blocks;
            let first = Block::to_the_last_named(&crate::trees::rows::blocks(blocks)).0;
            !matches!(passes.steps().first(), Some(antt_text::show::Step::Levels(levels))
                if levels.iter().flatten().any(|l| !l.params_below(first)))
        };
        // (each set that is being written out, with how many of its entries are done)
        let (instances, mut met) = (self.table.get(set).instance, Vec::new());
        // (and the set to which `passes` were given)
        let mut open = vec![(set, 0, passes, set)];
        while let Some((at, done, passes, root)) = open.pop() {
            let Some(entry) = self.table.get(at).set.get(done) else {
                continue;
            };
            let e = (entry.member, entry.back);
            // (the blocks in which the nearest line stands, if it gives terms)
            let line = match entry.passes.steps().first() {
                Some(antt_text::show::Step::Terms(line)) => Some(GlobalId(*line)),
                _ => None,
            };
            let around = line.map(|line| &self.table.whether_it_waits_or_not(line).module.blocks);
            let around = around.map_or(&[][..], |blocks| blocks);
            let set = self.table.whether_it_waits_or_not(at);
            let shared = |blocks: &[(crate::elab::BlockId, u32, u32)]| {
                let both = (blocks.iter().zip(&*set.module.blocks)).take_while(|(a, b)| a == b);
                both.fold((0, 0), |it, b| (it.0 + b.0.1, it.1 + b.0.2))
            };
            let its = match around {
                _ if entry.passes.is_empty() && file(e.0) == file(at) => {
                    // (a member from outside the set's named block may take less than that is given)
                    let [its, of] = [e.0, root].map(|g| self.table.whether_it_waits_or_not(g));
                    let (all, both) = taken_of(&its.module, &of.module);
                    let levels = passes.levels().iter().take(both.0 as usize);
                    match its.kernel == KernelRef::Set || both.0 >= all.0 && both.1 >= all.1 {
                        true => passes.clone(),
                        false => crate::ast::Passes::new(levels.cloned().collect()),
                    }
                }
                _ if file(at) == self.file
                    && passes.is_empty()
                    && here.blocks.starts_with(around) =>
                {
                    // (levels over the blocks that the set shares with the place mean what they meant)
                    let its = &self.table.whether_it_waits_or_not(at).module.blocks;
                    let shared = (its.iter().zip(&*here.blocks)).take_while(|(a, b)| a == b);
                    let shared = (0..shared.map(|it| it.0.1).sum()).map(|k| {
                        use antt_terms::level::{Level, LevelParam};
                        Some(Level::param(LevelParam(k), 0))
                    });
                    match line {
                        Some(_) => entry.passes.clone(),
                        None => (entry.passes)
                            .at((u32::MAX, 0), &crate::ast::Passes::new(shared.collect())),
                    }
                }
                [] if line.is_none() && !over_the_first(at, &entry.passes) => Default::default(),
                [] => entry.passes.at((0, 0), &passes),
                [.., last] if last.0.module.0 >= Block::NAMED => {
                    entry.passes.at(shared(around), &passes)
                }
                // (its blocks have no parameter)
                _ if instances => entry.passes.at((0, 0), &passes),
                // A direct use line in this file can outlive an anonymous block.
                // Drop the entire line if any argument needs a departed binder.
                _ if file(at) == self.file
                    && passes.is_empty()
                    && matches!(entry.passes.steps(), [antt_text::show::Step::Terms(_)])
                    && around
                        .iter()
                        .skip(
                            around
                                .iter()
                                .zip(&*here.blocks)
                                .take_while(|(a, b)| a == b)
                                .count(),
                        )
                        .all(|b| b.1 == 0 && b.0.module.0 < Block::NAMED) =>
                {
                    crate::elab::seen::Seen::new(&self.table, &self.globals, &self.recorder)
                        .line_after_block(&entry.passes, here)
                }
                _ => Default::default(),
            };
            // (levels over parameters for which nothing is given are the tactic's to find)
            let its = Some(its).filter(|it| instances || it.all_given());
            let its = its.unwrap_or_default();
            open.push((at, done + 1, passes, root));
            let kernel = self.table.whether_it_waits_or_not(e.0).kernel;
            // (the key of a group cites what stands in a tactic's list)
            if (instances || kernel == KernelRef::Set) && file(e.0) != self.file {
                self.looked_at.row(e.0);
            }
            match kernel {
                KernelRef::Set if met.contains(&(e.0, its.clone())) => {}
                KernelRef::Set => {
                    met.extend(instances.then(|| (e.0, its.clone())));
                    let goes_on = entry.passes.is_empty() && file(e.0) == file(at);
                    open.push((e.0, 0, its, if goes_on { root } else { e.0 }));
                }
                _ if out.len() == SET_ENTRIES_MAX && !instances => return None,
                // (a text names a constructor by the constructors that share its name: here, that one)
                KernelRef::Con(_) => out.push((Head::Con(vec![e.0]), e.1)),
                _ => out.push((Head::Global(e.0, its), e.1)),
            }
        }
        Some(out)
    }
}

/// The levels and terms that a line gives to a name in the blocks `of`, and those of them that one in `its` takes.
fn taken_of(
    its: &crate::elab::ModulePrefix,
    of: &crate::elab::ModulePrefix,
) -> ((u32, u32), (u32, u32)) {
    let all = antt_tree::rows::Block::to_the_last_named(&crate::trees::rows::blocks(&of.blocks));
    let both = (its.blocks.iter().zip(&*of.blocks)).take_while(|(a, b)| a == b);
    (all, both.fold((0, 0), |it, b| (it.0 + b.0.1, it.1 + b.0.2)))
}

/// The blocks that `group`, of `file`, stands in.
pub(super) fn blocks_of(file: FileId, group: &Scoped) -> crate::elab::ModulePrefix {
    let blocks = match &group.kind {
        ScopedKind::Mutual(members) if !members.is_empty() => &members[0].modules,
        _ => &group.modules,
    };
    let block = |module| crate::elab::BlockId { file, module };
    crate::elab::ModulePrefix {
        blocks: (blocks.iter())
            .map(|(id, bs, l)| (block(*id), *l, bs.len() as u32))
            .collect(),
    }
}

/// The most entries that a set's name in a list may stand for.
const SET_ENTRIES_MAX: usize = 1 << 16;

/// The first name of the `open` line at which `so_far` is cut off ([`Admit::fields_ahead`]); of a record, the field above the line, its last but one.
pub(super) fn the_line_ahead(so_far: &Scoped) -> TokIx {
    if let ScopedKind::Record(r) = &so_far.kind {
        return r.fields[r.fields.len() - 2].0;
    }
    let line = std::iter::successors(Some(so_far), |g| g.below().next_back()).last();
    names_opened(line.expect("the line"))[0].name
}

/// The list of an `open`.
pub(super) fn names_opened(group: &Scoped) -> &[crate::scope::OpenedName] {
    match &group.kind {
        ScopedKind::Open { names, .. } => names,
        _ => &[],
    }
}

/// A `ruleset`'s members, or why it is refused.
type SetMembers = Result<Vec<crate::elab::SetEntry>, ElabError>;

/// The members of a `ruleset`, read off its list: one entry or a tuple of entries, each the bare name of an admitted
/// definition, of a constructor or of another set, a definition's or a constructor's perhaps under `←`. An entry names one item:
/// a name that several constructors share is refused. (Written out one by one they would not be the shared name: `rw` refuses a
/// shared name but takes each constructor alone.)
pub(super) fn ruleset_members(
    ast: &crate::ast::Ast,
    table: &Table,
    (list, [instances, public], parameters): (
        crate::ast::TmRef,
        [bool; 2],
        Option<&crate::elab::ModulePrefix>,
    ),
) -> SetMembers {
    use crate::ast::{Head, Tm};
    use crate::matter::rewrite_needs_path::Finding as Found;
    let items: Vec<crate::ast::TmRef> = match ast.get(list) {
        Tm::Tuple(items) => items.clone(),
        _ => vec![list],
    };
    let (mut out, bounds) = (
        Vec::new(),
        ast.levels_at_least(usize::MAX).unwrap_or_default(),
    );
    for item in items {
        let (at, back) = match ast.get(item) {
            Tm::Back(e) => (*e, true),
            _ => (item, false),
        };
        let span = ast.span(at);
        let marked =
            matches!(ast.get(item), Tm::Head(Head::Global(g, _)) if table.get(*g).instance);
        if instances && !marked {
            let finding = crate::matter::scope::Finding::EntryOfInstancesIsNoInstance;
            return Err(ElabError::of(span, finding));
        }
        let (g, passes) = match ast.get(at) {
            Tm::Head(Head::Global(g, passes)) => (g, crate::ast::over_bounds(passes, &bounds)),
            Tm::Head(Head::Con(sharing)) => match &sharing[..] {
                [one] => (one, Default::default()),
                _ => {
                    let finding = Found::RulesetEntrySharedByConstructors {
                        entry: Box::new(found::row(table.whether_it_waits_or_not(sharing[0]))),
                        data_types: found::data_types_of(table, sharing),
                        back,
                    };
                    return Err(ElabError::of(span, finding));
                }
            },
            _ => {
                return Err(ElabError::of(
                    span,
                    Found::RulesetEntryIsNoBareName { back },
                ));
            }
        };
        if instances && parameters.is_some() && !passes.is_empty() {
            let finding = crate::matter::scope::Finding::EntryOfInstancesIsGivenArguments;
            return Err(ElabError::of(span, finding));
        }
        let row = table.get(*g);
        // (another is named only inside its block, but outlives a `mod _` there)
        let blocks = parameters.map_or(&[][..], |it| &it.blocks);
        if let Some(at) = blocks.iter().rposition(|it| it.0.module.is_named())
            && let in_a_section = at + 1 < blocks.len()
            && (public || in_a_section)
        {
            let in_a_section = !public;
            let finding = crate::matter::scope::Finding::SetUnderParameters { in_a_section };
            return Err(ElabError::of(span, finding));
        }
        match row.kernel {
            KernelRef::Set if row.instance && !instances => {
                let finding = crate::matter::scope::Finding::InstancesInAList {
                    set: found::row(row),
                };
                return Err(ElabError::of(span, finding));
            }
            // (as on a `use` line)
            KernelRef::Unadmitted if instances => {}
            KernelRef::Def(_) | KernelRef::Sealed(_) | KernelRef::Con(_)
                if row.kind != GlobalKind::Bundle => {}
            KernelRef::Set if !back => {}
            KernelRef::Set => {
                let set = Box::new(found::row(row));
                return Err(ElabError::of(span, Found::BackOnASetInARuleset { set }));
            }
            KernelRef::Unadmitted => {
                // (a constructor rests on its data type, which is the declaration that was not admitted)
                use crate::matter::depends_on_unadmitted::Finding as Rests;
                let (declared, finding) = match row.kind {
                    GlobalKind::Con { sort } => (
                        &table.get(sort).name,
                        Rests::DataTypeOfAConstructorNotAdmitted {
                            constructor: found::row(row),
                            data_type: found::row(table.get(sort)),
                            one_of_several: false,
                        },
                    ),
                    _ => (
                        &row.name,
                        Rests::NotAdmitted {
                            item: found::row(row),
                        },
                    ),
                };
                let told = ElabError::of(span, finding);
                return Err(ElabError::depends_on(span, declared, told.message));
            }
            _ => {
                let entry = Box::new(found::row(row));
                return Err(ElabError::of(
                    span,
                    Found::RulesetEntryOfAKindThatNoRulesetLists { entry, back },
                ));
            }
        }
        out.push(crate::elab::SetEntry {
            member: *g,
            back,
            passes,
        });
    }
    Ok(out)
}

/// A name's entry in the scope checker's table, under the name as written.
pub(super) fn entry_of(
    tk: Toks<'_>,
    file: FileId,
    tok: TokIx,
    kind: GlobalKind,
) -> crate::scope::GlobalEntry {
    crate::scope::GlobalEntry {
        name: tk.text(tok).to_string(),
        kind,
        site: Site {
            file,
            span: tk.span(tok),
        },
    }
}

/// Where `group`, of `file`, stands.
pub(super) fn place_of(
    tk: Toks<'_>,
    file: FileId,
    group: &Scoped,
    declared: &Declared,
) -> crate::elab::Place {
    // (a `mutual` block's members each carry the names, which are the same for all of them)
    let opened = match &group.kind {
        ScopedKind::Mutual(members) if !members.is_empty() => members[0].opened.as_slice(),
        _ => group.opened.as_slice(),
    };
    // (Somewhere in this group a spelling that it binds means the variable: such a name is written in none of its texts, as
    // with what the header brings. Marked, not dropped: see `OpenedHere::bound_in_the_group`.)
    let bound = |o: &crate::scope::OpenedHere| declared.rebinds.iter().any(|s| **s == *o.name);
    let marked = |o: &crate::scope::OpenedHere| crate::scope::OpenedHere {
        bound_in_the_group: bound(o),
        ..o.clone()
    };
    // the `module _` blocks the group stands in (spec §4.12): their parameters lead every
    // signature it declares, their level parameters its level parameters. A `mutual` block's
    // members each carry the blocks, with the telescopes scoped into their own arenas (the
    // wrapper has no arena of its own): the blocks are the same for all of them — read off the
    // first —, the binders are read per member
    let group_modules: &[(crate::scope::ModuleId, Vec<crate::ast::Binder>, u32)] = match &group.kind
    {
        ScopedKind::Mutual(members) if !members.is_empty() => &members[0].modules,
        _ => &group.modules,
    };
    let module_prefix = crate::elab::ModulePrefix {
        blocks: group_modules
            .iter()
            .map(|(id, bs, l)| {
                let block = crate::elab::BlockId { file, module: *id };
                (block, *l, bs.len() as u32)
            })
            .collect(),
    };
    let members = match &group.kind {
        ScopedKind::Mutual(members) => members.as_slice(),
        _ => std::slice::from_ref(group),
    };
    // (for [`Elab::declared`], [`Elab::where_names`])
    let names = members.iter().flat_map(|m| match &m.kind {
        ScopedKind::Function { name, .. } => vec![*name],
        ScopedKind::Record(r) => vec![r.name],
        ScopedKind::Data(d) => std::iter::once(d.name)
            .chain(d.cons.iter().flat_map(|c| c.names.iter().copied()))
            .collect(),
        _ => Vec::new(),
    });
    let functions = members.iter().filter_map(|m| match &m.kind {
        ScopedKind::Function { clauses, .. } => Some(clauses.as_slice()),
        _ => None,
    });
    let first = members.first().unwrap_or(group);
    crate::elab::Place {
        where_names: match &group.kind {
            ScopedKind::Record(r) => r.listed().map(|n| tk.text(n.name).into()).collect(),
            _ => crate::elab::where_names(|name| tk.text(name), functions),
        },
        declared: names.map(|name| tk.bare(name).into()).collect(),
        blocks: module_prefix,
        level_bounds: (first.ast.levels_at_least(first.levels.len()))
            .expect("the bounds have been checked"),
        opened: opened.iter().map(marked).collect(),
        ..Default::default()
    }
}

/// Whether `group`'s names are declared before anything else is done with it ([`declare_rows`]). Not
/// an `open` that declares none; and not a `mutual` block that [`Elaborating::admit_group`] refuses
/// on its syntax (its members are of two kinds, or do not spell one list of level parameters),
/// whose names are entered at once on that road.
pub(super) fn declares_ahead(tk: Toks<'_>, group: &Scoped) -> bool {
    match &group.kind {
        ScopedKind::Open { defines, .. } => defines.is_some(),
        ScopedKind::Mutual(members) => {
            let levels = |m: &Scoped| m.levels.iter().map(|t| tk.text(*t)).collect::<Vec<_>>();
            (members
                .iter()
                .all(|m| matches!(m.kind, ScopedKind::Data(_)))
                || (members.iter()).all(|m| matches!(m.kind, ScopedKind::Function { .. })))
                && members.iter().all(|m| levels(m) == levels(&members[0]))
        }
        _ => true,
    }
}

impl Elaborating {
    /// [`Admit::admit`]'s work around [`Elaborating::admit_group`]: the group's key, the reuse
    /// rule, the read recorder. (Small on purpose: a session that records nothing, every check
    /// without the cache among them, keeps only this frame on the stack while the group is elaborated,
    /// and a deep term is refused where the stack runs out; a recording session keeps
    /// [`Self::admit_recorded`]'s, a function of its own.)
    fn admit_recording(
        &mut self,
        tk: Toks<'_>,
        scope: &mut GlobalTable,
        group: &Scoped,
        declared: &Declared,
        keyed: Option<Keyed>,
        judged: Option<(Option<crate::records::RecordKey>, RecordUse)>,
    ) -> Result<Vec<(TokIx, GlobalId)>, ScopeError> {
        // a session that records nothing: plain admission
        match keyed {
            None => {
                let reports = self.decls.len();
                let entered = self.admit_group(tk, scope, group, declared);
                self.ran_past_a_promise(reports);
                entered
            }
            Some(keyed) => self.admit_recorded(tk, scope, group, declared, keyed, judged),
        }
    }
}
