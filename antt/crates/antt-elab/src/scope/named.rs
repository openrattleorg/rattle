// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Named blocks, `mod X Γ where`: sections whose `pub` names are a table, and whose name is a row of the scope around.

mod parts;
mod words;

use super::*;
use crate::matter::scope::{Finding, MadeARow, WantedFor};
use layers::{Below, Module, Takes};

/// The blocks around a declaration, outermost first, each with how many levels and terms it binds.
type Chain = Arc<[(ModuleId, u32, u32)]>;

#[derive(Default)]
struct Block<'a, 't> {
    module: String,
    public: bool,
    /// each opening: its name, its declaration and its body
    parts: Vec<(TokIx, &'a cst::Decl, &'a [DeclId])>,
    /// how many of them have begun
    begun: usize,
    /// its first line was refused, or that of a block around
    refused: bool,
    /// the `module _` block in which it stands
    within: Option<DeclId>,
    /// what all its openings declare and bring
    names: Below<'a>,
    /// direct persistent `use` leaves of this block, keyed by `leaf.local()` with textual scan order
    use_leaves: crate::hash::Map<TokIx, (u32, &'a cst::UseDecl, cst::UseLeaf)>,
    /// direct persistent module aliases of this block in textual scan order (`(order, alias_name, local_tok)`)
    block_aliases: Vec<(u32, &'a str, TokIx)>,
    blocks: TextMap<&'a str, usize>,
    /// something in it is marked `pub`
    shows: bool,
    /// the type that is declared beside it under its name
    beside: Option<DeclId>,
    /// the place of its frame, while it is open
    open: Option<usize>,
    /// its frame, while it is not
    shut: Frame<'a>,
    header: Option<parts::Header<'t>>,
    chain: Chain,
    /// its row [`PARAMETERS`]
    parameters: Option<GlobalId>,
    /// its `pub` rows at its last end, as a place of this file sees them, which shares parameters with it in silence
    here: Option<Arc<ModuleExports>>,
    /// a `pub` line stands in it, or in a block to which it leads
    passes_on: bool,
}

#[derive(Default)]
pub(super) struct Blocks<'a, 't> {
    /// each after the one around it; the first stands for the file
    all: Vec<Block<'a, 't>>,
    open: Vec<usize>,
    by_module: TextMap<String, usize>,
    /// by the name on an opening: the block, and which opening it is
    parts: crate::hash::Map<TokIx, (usize, usize)>,
    /// the last step of the last walk down a path was a row
    pub(super) came_by_a_row: std::cell::Cell<bool>,
    /// the last walk down a path came to a block by the whole path of the file's own module
    pub(super) by_the_own_path: std::cell::Cell<bool>,
}

fn counts(chain: &[(ModuleId, u32, u32)]) -> (u32, u32) {
    (chain.iter()).fold((0, 0), |sum, it| (sum.0 + it.1, sum.1 + it.2))
}

fn in_common(a: &Chain, b: &Chain) -> (u32, u32) {
    let shared = a.iter().zip(&**b).take_while(|(a, b)| a.0 == b.0).count();
    counts(&a[..shared])
}

impl<'a, 't> Scoper<'a, 't> {
    pub(super) fn in_a_named_block(&self) -> bool {
        !self.named.open.is_empty()
    }

    pub(super) fn in_a_private_block(&self) -> bool {
        (self.named.open.iter()).any(|k| !self.named.all[*k].public)
    }

    fn innermost_block(&self) -> Option<&Block<'a, 't>> {
        Some(&self.named.all[*self.named.open.last()?])
    }

    /// `X.Y.`
    pub(super) fn path_of_the_block(&self) -> String {
        let path = |it: &Block<'_, '_>| format!("{}.", &it.module[self.home().len() + 1..]);
        self.innermost_block().map_or(String::new(), path)
    }

    fn home(&self) -> &str {
        self.module_name.as_deref().unwrap_or("_")
    }

    /// Finds what the file, whose declarations are `decls`, and each of its named blocks take. The file's frame is the innermost.
    pub(super) fn scan(&mut self, decls: &'a [DeclId]) {
        let mut all = vec![Block::default()];
        let mut types = TextMap::default();
        let mut scan_order: u32 = 0;
        let mut todo = Vec::from_iter(decls.iter().rev().map(|d| (*d, 0, None)));
        while let Some((d, of, within)) = todo.pop() {
            let (marks, it) = self.marks(d);
            let (it, public) = (self.whole.decl(it), marks.public.is_some());
            all[of].shows |= public;
            let mut below = |body: &[DeclId], of, within| {
                todo.extend(body.iter().rev().map(|d| (*d, of, within)));
            };
            match it {
                cst::Decl::Module {
                    name: Some(name),
                    again,
                    body,
                    ..
                } => {
                    let (new, text) = (all.len(), self.text(*name));
                    let k = match all[of].blocks.get(text) {
                        None if again.is_empty() => new,
                        Some(k) if all[*k].within == within => *k,
                        _ => continue,
                    };
                    if k == new {
                        let module = format!("{}.{}", self.home(), self.toks_view().text(*name));
                        self.named.by_module.insert(module.clone(), k);
                        all[of].blocks.insert(text, k);
                        all.push(Block {
                            module,
                            public,
                            within,
                            ..Block::default()
                        });
                    }
                    (self.named.parts).insert(*name, (k, all[k].parts.len()));
                    all[k].parts.push((*name, it, &body.items));
                    below(&body.items, k, None);
                }
                cst::Decl::Module { body, .. } => below(&body.items, of, Some(d)),
                cst::Decl::Mutual(body) => below(&body.items, of, within),
                _ => {
                    let lines = self.opened_by(&[d]).into_sorted();
                    let lines = lines.filter(|_| within.is_none() && of > 0);
                    lines.for_each(|it| all[of].names.entry(it.0).or_default().extend(it.1));
                    if within.is_none()
                        && of > 0
                        && let cst::Decl::Use(u) = it
                        && u.in_the_body
                    {
                        let leaves = u.leaves(public, marks.unfoldable.is_some());
                        for leaf in leaves.into_iter().filter(|l| !l.glob(self.src, self.toks)) {
                            scan_order = scan_order.saturating_add(1);
                            let local_tok = leaf.local();
                            if leaf.groups.is_empty() {
                                let alias_name = self.last_name(local_tok);
                                all[of]
                                    .block_aliases
                                    .push((scan_order, alias_name, local_tok));
                            }
                            all[of].use_leaves.insert(local_tok, (scan_order, u, leaf));
                        }
                    }
                    for (tok, kind, _) in self.group_names(d).into_iter().flatten() {
                        let takes = match kind {
                            GlobalKind::Con { .. } => Takes::Constructor,
                            _ => Takes::Declaration,
                        };
                        if matches!(kind, GlobalKind::Sort | GlobalKind::Record) {
                            types.entry((of, self.text(tok))).or_insert(d);
                        }
                        let name = all[of].names.entry(self.text(tok));
                        name.or_default().push((tok, takes));
                    }
                }
            }
        }
        for ((of, name), d) in types.into_sorted() {
            if let Some(k) = all[of].blocks.get(name).copied() {
                all[k].beside = Some(d);
            }
        }
        self.frames.cover(FILE, std::mem::take(&mut all[0].names));
        self.frames
            .name_the_blocks(std::mem::take(&mut all[0].blocks));
        self.named.all = all;
    }

    /// Refuses the name of a block. Then its body is not read.
    pub(super) fn check_the_name_of_a_block(&self, tok: TokIx) -> SResult<()> {
        let (name, at) = (self.text(tok), self.span(tok));
        if self.is_a_plugins() {
            return self.finds(at, Finding::NamedBlockInAPluginsLibrary);
        }
        if let Err(why) = crate::project::check_module_segment(Unmarked::of(name).characters()) {
            return self.err(at, why);
        }
        let hidden = (self.frames.means_past(name, true)).filter(|it| {
            let asked = self.header().imports.is_asked_for(name, it.at > HEADER);
            asked && self.may_head_a_pattern(&it.it)
        });
        let hidden =
            hidden.filter(|it| matches!(*it.it, Visible::Cons(_)) || it.at < self.frames.scope());
        if !self.named.parts.contains_key(&tok)
            && self.frames[self.frames.scope()].blocks.contains_key(name)
        {
            return self.err(
                at,
                "a block is opened again only where it was first opened, inside the same `mod _` or outside both: move this opening there",
            );
        }
        if !self.named.parts.contains_key(&tok)
            || (self.frames.joining(name)).any(|it| !matches!(it, Visible::Global(_)))
            || (hidden.as_ref()).is_some_and(|it| it.own || !self.is_of_the_table(it.at))
        {
            let name = self.named_at(tok);
            return self.finds(at, Finding::DeclaredAlreadyInThisBlock { name });
        }
        if self.lookup_local(name).is_some() {
            let name = self.named_at(tok);
            return self.finds(at, Finding::RedeclaresAParameterOfTheModule { name });
        }
        if name == crate::session::PRIM_MODULE_NAME {
            return self.err(
                at,
                "`Prim` is the built-in module: give this block another name",
            );
        }
        let row = self.row_spelled_for(RowFor::ModuleBrought(&Unmarked::of(name)), None);
        if let Some(made_by) = row.or(hidden.map(|_| MadeARow::AUseLineBringsIt)) {
            let name = Self::name_spelling(name);
            let wanted_for = WantedFor::ANamedBlock;
            let finding = Finding::AlreadyANameOfThisModule {
                name,
                made_by,
                wanted_for,
            };
            return self.finds(at, finding);
        }
        self.covers_no_library_of_a_line(tok)?;
        self.is_no_member_beside(name, at, &[])
    }

    /// Whether the lines of the block `at` make rows of the table in hand.
    pub(super) fn is_of_the_table(&self, at: usize) -> bool {
        at == self.frames.scope() || at == HEADER && self.frames.join_the_file()
    }

    /// Refuses a name of a block that is spelled like a member of the type which is declared beside it, and has that name in the kernel; or of a type
    /// that a line below the header brings beside it, unless `rows`, which a line brings, are that member.
    pub(super) fn is_no_member_beside(
        &self,
        name: &str,
        at: Span,
        rows: &[&Import],
    ) -> SResult<()> {
        let scope = self.frames.scope();
        let Some(open) = (self.innermost_block()).filter(|it| it.open == Some(scope)) else {
            return Ok(());
        };
        let declared = |d| {
            let names = self.group_names(d).unwrap_or_default();
            let word = crate::names::before_it_gave_way(name);
            let of = members::derived_for_one(&word).map(|it| it.0);
            (names[1..].iter().chain(&self.fields_written(d))).any(|it| self.text(it.0) == name)
                || names[0].1 == GlobalKind::Sort
                    && (members::derived_for_all(&word).is_some()
                        || names[1..].iter().any(|it| Some(self.text(it.0)) == of))
        };
        let around = &self.frames[self.frames.scope_of(scope - 1)].lines.imports;
        let covers =
            |it, row: &&Import| self.covers(it, &Import::lent_as(name.into(), row.global, None));
        match match (open.beside, around.denotes(self.text(open.parts[0].0))) {
            (Some(d), _) => declared(d),
            (_, Some(Visible::Global(it))) if rows.is_empty() => self.has_member(*it, name),
            (_, Some(Visible::Global(it))) => rows.iter().any(|row| covers(*it, row)),
            _ => false,
        } {
            true => self.finds_cold(at, |s| Finding::NameInABlockIsAMembers {
                name: Self::name_spelling(name),
                of: Box::new(s.named_at(open.parts[0].0)),
            }),
            false => Ok(()),
        }
    }

    /// The frame in which the block, or its part, that is named at `name` binds its names.
    pub(super) fn frame_of_a_named_block(&mut self, name: TokIx) -> Frame<'a> {
        let k = self.named.parts[&name].0;
        Frame {
            block: Some(k),
            locals_base: self.locals.len(),
            ..std::mem::take(&mut self.named.all[k].shut)
        }
    }

    /// The innermost frame is the body of a named block, which begins.
    pub(super) fn named_block_begins(&mut self) {
        self.a_block_or_a_line_is_read();
        let (at, chain) = (self.frames.top(), self.chain_now());
        let k = self.frames[at].block.expect("a named block's");
        let it = &mut self.named.all[k];
        (it.open, it.begun) = (Some(at), it.begun + 1);
        self.named.open.push(k);
        if it.begun == 1 {
            it.chain = chain;
            self.frames.cover(at, it.names.clone());
            self.frames.name_the_blocks(it.blocks.clone());
        } else {
            self.frames.share_again(&mut self.ops);
        }
    }

    /// The definition [`PARAMETERS`] of the block that has just begun, if it binds more than the scope around. It is a row if something of the block is seen outside.
    pub(super) fn parameters_of_the_block(
        &mut self,
        body: &[DeclId],
        admit: &mut dyn Admit,
    ) -> SResult<Option<Scoped>> {
        let (k, outer) = self.named.open.split_last().expect("begun");
        let (k, it) = (*k, &self.named.all[*k]);
        let line = |it: &&(ModuleId, u32, u32)| it.0 == ModuleId::OF_THE_LINE;
        let (around, theirs) = match outer.last().map(|k| &self.named.all[*k]) {
            Some(it) => (counts(&it.chain), it.parameters),
            None => (
                (it.chain.first().filter(line)).map_or((0, 0), |it| (it.1, it.2)),
                (self.made_rows.iter().find(|it| it.spelling == PARAMETERS)).map(|it| it.global),
            ),
        };
        let (own, name) = (counts(&it.chain), it.parts[0].0);
        let (mut back, mut made) = (None, theirs);
        if own != around && own.1 > 0 {
            let (path, seen) = (self.path_of_the_block(), it.shows);
            // (it also checks the parameters that no declaration takes)
            if seen || !body.iter().any(|d| self.takes_the_parameters(*d)) {
                let hint = format!("{path}module");
                let at = self.span(name);
                let (group, row) = self.make_the_parameters(admit, (&hint, seen), at)?;
                (back, made) = (group, seen.then_some(row.global));
            }
        }
        self.named.all[k].parameters = made;
        Ok(back)
    }

    /// The table of the open block `it`, with all that it has so far. If it has the name `next`, the other rows are left out.
    #[expect(clippy::disallowed_fields, reason = "the table is the text's own")]
    fn so_far(&self, it: &Block<'_, '_>, next: Option<&str>, taken_at: Passes) -> ModuleExports {
        let at = it.open.expect("an open block");
        let (names, lines) = (&self.frames[at].names, &self.frames[at].lines);
        let next = next.filter(|it| names.contains_key(*it) || lines.bring(it));
        let asked = |spelling: &str| next.is_none_or(|it| it == spelling);
        let mut rows = self.rows_declared_in(at, next);
        let brought = (lines.used.iter()).filter(|it| it.public && asked(&it.spelling));
        rows.extend(brought.cloned());
        rows.extend((it.parameters).map(|it| Import::lent_as(PARAMETERS.to_string(), it, None)));
        let modules = (lines.used_modules.iter()).filter(|it| asked(it.spelling.characters()));
        let mut table = self.table_of(it.module.clone(), rows, modules.cloned().collect());
        (table.takes, table.block_in) = (counts(&it.chain).0, self.home().len());
        table.taken_at = taken_at;
        table
    }

    /// `rows`, for a table: those for blocks of this file hold the view from outside.
    fn rows_for_modules<'r>(&self, rows: impl Iterator<Item = &'r ModuleRow>) -> Vec<ModuleRow> {
        let row = |row: &ModuleRow| ModuleRow {
            table: (self.view_of_a_block(&row.table))
                .map_or_else(|| Arc::clone(&row.table), |it| it.outside().into()),
            ..row.clone()
        };
        rows.map(row).collect()
    }

    /// At the end of a scope: a `pub` definition has no private block beside it, or a path behind the name would mean its field outside.
    pub(super) fn refuse_unlike_marks(&mut self) {
        let at = self.frames.scope();
        for (name, k) in self.frames[at].blocks.sorted() {
            let own = match self.frames[at].names.get(*name) {
                Some(Visible::Global(g)) if !self.private_globals.contains(g) => Some(*g),
                _ => (self.rows().find(|it| it.public && it.spelling == *name)).map(|it| it.global),
            };
            let it = &self.named.all[*k];
            if !it.public
                && it.here.is_some()
                && own.is_some_and(|g| self.globals.get(g).kind == GlobalKind::Def)
            {
                let why = "a `pub` definition has this block's name, so the block is `pub` too: mark it so, or rename one of the two";
                (self.errors).extend(self.err::<()>(self.span(it.parts[0].0), why).err());
            }
        }
    }

    /// Whether `name` is a block's in the block of `table`, or in the file.
    pub(super) fn has_a_block(&self, table: Option<&ModuleExports>, name: &str) -> bool {
        match table {
            Some(table) => (self.block_of(table)).is_some_and(|it| it.blocks.contains_key(name)),
            None => self.frames[FILE].blocks.contains_key(name),
        }
    }

    /// The file's own table, with the tables of its blocks.
    #[expect(clippy::disallowed_fields, reason = "the table is the text's own")]
    pub(super) fn with_the_blocks(&self, module: String) -> ModuleExports {
        let modules = [HEADER, FILE].map(|at| &self.frames[at].lines.used_modules);
        let modules = self.rows_for_modules(modules.into_iter().flatten());
        let mut table = self.table_of(module, self.exports(), modules);
        let children: Set<Unmarked<'_>> = self.declared_children().collect();
        table.beside_a_child = (table.names.iter().map(|i| &i.spelling))
            .filter(|it| children.contains(&Unmarked::of(it)))
            .cloned()
            .collect();
        let both = |it: &Block<'_, '_>| {
            let whole = it.here.as_ref()?.at(Passes::default(), &|_| false);
            Some([whole.outside().into(), whole.into()])
        };
        table.with_blocks(self.named.all.iter().rev().filter_map(both).collect())
    }

    /// The body of the innermost block has been `read`, or given up. Its frame closes, and from now on its name is a row of the scope around.
    #[expect(clippy::disallowed_fields, reason = "the table is the text's own")]
    pub(super) fn named_block_ends(&mut self, read: bool) {
        let it = self.innermost_block().expect("begun");
        if it.begun == it.parts.len() {
            (self.errors).extend(self.check_fixities_bound().err().filter(|_| read));
            self.refuse_unlike_marks();
        }
        let k = self.named.open.pop().expect("begun");
        let it = &self.named.all[k];
        let all = self.so_far(it, None, Passes::same());
        let names = Vec::from_iter(all.names.iter().filter(|it| it.public).cloned());
        let modules = self.rows_for_modules(all.modules.iter().filter(|it| it.public));
        let mut here = self.table_of(it.module.clone(), names, modules);
        let lines = &self.frames[self.frames.top()].lines;
        let left = (all.names.iter().filter(|it| !it.public)).map(|it| &*it.spelling);
        let brought = (lines.imports.spellings()).chain(lines.qualifiers.in_words().map(|it| it.0));
        let no_row =
            |it: &&str| here.names.named(it).is_empty() && here.modules.spelled(it).is_none();
        let shut = (all.modules.iter().filter(|it| !it.public)).map(|it| it.spelling.characters());
        let left = left.chain(shut).chain(brought.filter(no_row));
        here.hidden = LeftOut::new(left.map(String::from).collect());
        (here.takes, here.block_in, here.taken_at) = (all.takes, all.block_in, all.taken_at);
        let below = |it: &ModuleRow| self.block_of(&it.table).is_some_and(|it| it.passes_on);
        let passes_on = lines.used.iter().any(|it| it.public) || here.modules.iter().any(below);
        let (tok, public, table) = (it.parts[it.begun - 1].0, it.public, Arc::new(here));
        let frame = self.frames.pop(&mut self.ops).expect("pushed");
        let it = &mut self.named.all[k];
        (it.open, it.shut, it.passes_on) = (None, frame, passes_on);
        let again = it.here.replace(Arc::clone(&table)).is_some();
        let (name, scope) = (self.text(tok), self.frames.scope());
        let (spelling, lines) = (Unmarked::of(name).kept(), self.frames.lines_mut(scope));
        lines.qualifiers.enter(&spelling, Arc::clone(&table));
        if again {
            lines.used_modules.retain(|it| it.spelling != spelling);
        }
        lines.used_modules.push(ModuleRow {
            spelling,
            table,
            public,
        });
        self.settle_what_is_shared(name, self.span(tok), scope);
        if passes_on {
            self.tell_of_the_block(name, scope);
        }
        self.record_binding(tok, ResKind::Module);
        self.a_block_or_a_line_is_read();
    }

    /// The block of this text whose table is `table`.
    fn block_of(&self, table: &ModuleExports) -> Option<&Block<'a, 't>> {
        let k =
            (self.holds_the_block(table)).then(|| self.named.by_module.get(&table.module))??;
        Some(&self.named.all[*k])
    }

    pub(super) fn is_open(&self, table: &ModuleExports) -> bool {
        self.block_of(table).is_some_and(|it| it.open.is_some())
    }

    /// Whether what is declared here is declared in the block of `table`.
    pub(super) fn declares_in(&self, table: &ModuleExports) -> bool {
        (self.block_of(table)).is_some_and(|it| it.open == Some(self.frames.scope()))
    }

    /// Of a view of the table of a block of this text that is not open, [`Block::here`].
    pub(super) fn view_of_a_block(&self, table: &ModuleExports) -> Option<Arc<ModuleExports>> {
        (self.block_of(table).filter(|it| it.open.is_none())?.here).clone()
    }

    /// Whether `name` is a field that the `*` of an `open` line brings.
    pub(super) fn came_by_a_star(&self, name: &str) -> bool {
        matches!(self.lookup_blocks(name),
            Some(Visible::Opened(k)) if self.opened[k as usize].came_by_a_star(self.toks))
    }

    /// The named block that `name` means before a dot; and the type that it means too, whose members come first.
    pub(super) fn block_named(&self, name: &str) -> Option<(usize, Option<GlobalId>)> {
        self.toks.in_blocks.get()?;
        // (what a `*` brings yields to a path)
        let by_a_star = self.came_by_a_star(name);
        let (_, Module::Block(k)) = self.frames.module_past(name, by_a_star)? else {
            return None;
        };
        Some((k, self.type_named(name)))
    }

    pub(super) fn first_line_is_refused(&mut self, name: TokIx) {
        if let Some(&(k, 0)) = self.named.parts.get(&name) {
            self.named.all[k].refused = true;
        }
    }

    /// Else the refusal of what needs it, at `at`.
    fn was_not_refused(&self, it: &Block<'_, '_>, at: Span) -> SResult<()> {
        let name = crate::names::shown(self.text(it.parts[0].0));
        match it.refused {
            true => self.err(
                at,
                format!("the block `{name}` was refused at its first line, or with a block around it: mend that first"),
            ),
            false => Ok(()),
        }
    }

    /// Where the block number `k` is named, if it has not begun.
    pub(super) fn is_below(&self, k: usize) -> Option<TokIx> {
        let it = &self.named.all[k];
        (it.begun == 0).then(|| it.parts[0].0)
    }

    /// The line of that, for the refusal of a path at `at`; unless the block never begins.
    pub(super) fn line_below(&self, k: usize, at: Span) -> SResult<u64> {
        let it = &self.named.all[k];
        self.was_not_refused(it, at)?;
        let at = self.span(it.parts[0].0).start;
        Ok(self.lines().line_col(self.src, at).0 as u64)
    }

    /// Refuses `use X.{name}`, where `X` is a block or a module, and a type too, whose member `name` is meant by `X.name` and is not what the block has.
    pub(super) fn is_not_covered(
        &self,
        x: &str,
        name: &str,
        table: &ModuleExports,
        at: Span,
    ) -> SResult<()> {
        let covers = |it| (self.asked.named(table, name).iter()).any(|row| self.covers(it, row));
        match self.type_named(x).is_some_and(covers) {
            true => self.finds_cold(at, |_| Finding::LeafIsAMemberBesideABlock {
                name: Self::name_spelling(name),
                of: Box::new(Self::name_spelling(x)),
            }),
            false => Ok(()),
        }
    }

    /// `name`, if it is being declared in the open block of `table`, which a path has reached by its name.
    pub(super) fn being_declared_in(
        &self,
        table: &ModuleExports,
        name: &str,
    ) -> Option<(TokIx, ResKind)> {
        let (open, it) = (self.block_of(table)?.open?, self.lookup_pending(name)?);
        (table.taken_at.is_same() && self.frames.scope_of(it.frame) == open)
            .then_some((it.tok, it.kind))
    }

    /// Whether the line in hand may bring `g` under the name of the block number `k`: no member of `g` covers a name of the block, so no path behind the name changes its meaning.
    /// What the block's lines are still to bring is held to `g` then, unless this line ends before.
    pub(super) fn may_come_beside(&self, k: usize, g: GlobalId) -> bool {
        let it = &self.named.all[k];
        let frame = it.open.map_or(&it.shut, |at| &self.frames[at]);
        let ends = self.frames.scope_of(self.lines_of) != self.lines_of;
        let covered = |(name, takes): (&&str, &Vec<(_, Takes)>)| {
            let covers =
                |it: &GlobalId| self.covers(g, &Import::lent_as(name.to_string(), *it, None));
            let declared = takes.iter().any(|it| it.1.declares());
            let public =
                |it: &(_, _)| matches!(it.1, Takes::Line(true, _) | Takes::Applied(true, _));
            let brought = || (frame.lines.imports.denotes(name)).filter(|_| !declared);
            (declared || takes.iter().any(public))
                && match frame.names.get(*name).or_else(brought) {
                    Some(Visible::Global(it)) => covers(it),
                    Some(Visible::Cons(all)) if !all.is_empty() => all.iter().any(covers),
                    _ => ends && self.has_member(g, name),
                }
        };
        !self.is_a_constructor(g)
            && !it.names.sorted().any(covered)
            && !it.blocks.any(|name, _| self.has_member(g, name))
    }

    /// [`Self::covered_below`] of the first name of `path`. A named block comes first, unless the name is taken in a nearer scope or the path ends in a member, and a child before the file's own declaration.
    /// An item and a module that two lines bring under one name wait for the second.
    pub(super) fn covered_before_a_dot(&self, path: &str) -> Option<(TokIx, Takes, usize)> {
        let (name, rest) = path.split_once('.').unwrap_or((path, ""));
        let below = self.covered_below(name);
        let second = || {
            let (at, f) = self.frames.outward().find(|it| it.1.lines.bring(name))?;
            let &(tok, takes) = (f.below.get(name)?.iter()).find(|it| it.1 == Takes::Alias)?;
            (!f.has_a_module(at, name)).then_some((tok, takes, at))
        };
        match self.frames.module(name) {
            Some((at, Module::Block(_))) => {
                let member = || (self.type_named(name)).is_some_and(|it| self.has_member(it, rest));
                below.filter(|it| self.frames.scope_of(it.2) > at || member())
            }
            Some((at, Module::Table)) => below.filter(|it| it.2 >= at).or_else(second),
            None => {
                let child = |it: &(_, Takes, _)| {
                    it.2 == FILE && it.1.declares() && self.own_child_named(name).is_some()
                };
                below.filter(|it| !child(it)).or_else(second)
            }
        }
    }

    /// Whether what is being declared here stands in the scope that has the nearest block `name`.
    pub(super) fn is_declared_beside_its_block(&self, name: &str) -> bool {
        let frame = self.frames.iter().rposition(|it| it.module.is_some());
        let scope = self.frames.scope_of(frame.unwrap_or(FILE));
        (self.frames.module(name)).is_some_and(|it| it.0 == scope) && !self.the_host_refuses(name)
    }

    /// The table of the block number `k`, for a path that goes on by `names`. `outside`: it began at the whole path of the file's own module.
    pub(super) fn table_of_a_block(
        &self,
        k: usize,
        names: &[&str],
        outside: bool,
    ) -> Option<Arc<ModuleExports>> {
        let at = match outside {
            true => Passes::default(),
            false => Passes::same(),
        };
        let it = &self.named.all[k];
        match it.open {
            Some(_) => Some(self.so_far(it, names.first().copied(), at).into()),
            None => Some(self.taken_at(it.here.clone()?, at)),
        }
    }

    /// The table of the block that `names` begin with, behind the file's own module or an open block: `module`, and any co-named type beside it when one name remains.
    pub(super) fn block_below(
        &self,
        module: &str,
        names: &[&str],
    ) -> Option<(Arc<ModuleExports>, Option<GlobalId>)> {
        let own = self.is_the_own_module(module);
        let open = || self.named.all[*self.named.by_module.get(module)?].open;
        let frame = &self.frames[if own { FILE } else { open()? }];
        let k = *frame.blocks.get(names[0])?;
        let header = || self.header().imports.denotes(names[0]).filter(|_| own);
        let beside = (frame.names.get(names[0])).or(frame.lines.imports.denotes(names[0]));
        let beside_item = beside.or_else(header);
        if let (Some(Visible::Global(g)), [_, member]) = (beside_item, names)
            && self.has_member(*g, member)
        {
            return None;
        }
        let beside_type = match (beside_item, names) {
            (Some(Visible::Global(g)), [_, _]) if self.globals.looks().is_namespace(*g) => Some(*g),
            _ => None,
        };
        let outside = own || self.named.by_the_own_path.get();
        let table = self.table_of_a_block(k, &names[1..], outside)?;
        self.named.by_the_own_path.set(outside);
        Some((table, beside_type))
    }

    /// `table`, for a line: behind the file's own path only a block with which the place shares nothing.
    pub(super) fn for_a_line(&self, table: Arc<ModuleExports>) -> Option<Arc<ModuleExports>> {
        if !self.named.by_the_own_path.get() {
            return Some(table);
        }
        let shared = in_common(&self.block_of(&table)?.chain, &self.chain_now());
        self.view_of_a_block(&table).filter(|_| shared == (0, 0))
    }

    fn chain_now(&self) -> Chain {
        Chain::from_iter(self.modules.iter().map(|it| it.counted()))
    }

    /// Whether `g`, at the end of the last walk, is an item of this file that is meant as other modules see it.
    pub(super) fn is_meant_from_outside(&self, g: GlobalId) -> bool {
        self.named.by_the_own_path.get() && self.globals.file_of(g) == self.file
    }

    /// Whether `table` is that of a block of this file with which the place shares a parameter.
    pub(super) fn shares_parameters_with(&self, table: &ModuleExports) -> bool {
        (self.block_of(table)).is_some_and(|it| in_common(&it.chain, &self.chain_now()) != (0, 0))
    }

    /// How many levels the place shares with the block of `table`, to which the line at `at` gives levels, or `terms`. `None`: it is no block of this file under its name.
    pub(super) fn shared_with_a_block(
        &self,
        table: &ModuleExports,
        terms: bool,
        at: Span,
    ) -> SResult<Option<u32>> {
        if table.block_in == 0 || table.taken_at.is_empty() || table.wants_its_terms() {
            return Ok(None);
        }
        let module = self.module_had(table);
        let Some(it) = self.block_of(table).filter(|_| table.taken_at.is_same()) else {
            return self.finds(at, Finding::ModuleIsAppliedAlready { module });
        };
        if it.open.is_some() {
            return self.finds(at, Finding::BlockIsAppliedInsideItself { module });
        }
        if let Some(name) = self.is_opened_again_around(&table.module) {
            let line = self.lines().line_col(self.src, self.span(name).start).0;
            let name = crate::names::shown(self.text(name));
            let why = format!(
                "`{name}` is opened again below, at line {line}, and is applied only after that: move that opening up, or this line down"
            );
            return self.err(at, why);
        }
        let shared = in_common(&it.chain, &self.chain_now());
        match terms && shared.1 == counts(&it.chain).1 {
            true => (self.was_not_refused(it, at))
                .and_then(|()| self.finds(at, Finding::BlockTakesNoTerms { module })),
            false => Ok(Some(shared.0)),
        }
    }

    /// Refuses `row`, which a `pub` line among declarations has taken from `from`, if it passes terms or level parameters; or if its
    /// item is this file's, and is applied or does not take all that is given to the block in which the line stands.
    pub(super) fn may_be_passed_on(
        &self,
        row: &Import,
        from: &ModuleExports,
        at: Span,
    ) -> SResult<()> {
        let may = match (self.block_of(from), self.innermost_block()) {
            _ if self.globals.file_of(row.global) != self.file => {
                row.passes.rows().next().is_none() && row.passes.begins_below(0)
            }
            (Some(its), Some(here))
                if !self.is_a_constructor(row.global)
                    && row.passes.is_empty()
                    && in_common(&its.chain, &here.chain) != counts(&here.chain) =>
            {
                let name = Self::name_spelling(&row.spelling);
                return self.finds(at, Finding::BlockTakesMoreThanItPassesOn { name });
            }
            _ => row.passes.is_empty(),
        };
        match may {
            true => Ok(()),
            false => self.finds(at, Finding::PubLineInABlockGivesArguments),
        }
    }
}

mod reservations {
    //! Stratified Layer-1/2 reservation classification and compatibility for named blocks.
    //!
    //! Integrates the valid-behavior functional core of the consolidated R92 abstract model
    //! (`R92Model/{Domain,Layer1,Layer2,Layer3}.lean`):
    //! - Layer 1 (`classify_future_reservation`): classifies future persistent reservations of an
    //!   enclosing named block using only local declaration syntax, prior persistent block aliases,
    //!   and pure module-path resolution (independent of term/level arguments in applied `use` lines).
    //! - Layer 2 (`res_compat_incoming`, `conflicts_with_future_block_reservation`): checks uniform
    //!   constructor-overloading and fixity compatibility across enclosing named-block frames.
    //! - Layer 3 observation preservation: every external module/item probe routes through
    //!   `self.module_path_read` / `self.asked`, recording dependencies for incremental cache soundness
    //!   while saving and restoring transient path-walk flags.

    use super::*;

    /// Defensive recursion bound for chained prior block aliases or nested scanned blocks.
    const MAX_RESERVATION_DEPTH: u8 = 8;

    /// Abstract reservation class for a future persistent statement in an enclosing named block
    /// (corresponds to `R92Model.ResClass`).
    pub(in crate::scope) enum FutureResClass {
        /// Non-empty set of constructors from external or resolved tables, with their data types and fixity.
        ConSet {
            globals: Vec<GlobalId>,
            sorts: Vec<GlobalId>,
            fixity: Option<Fixity>,
        },
        /// Constructor declared further down in this file (always introduces a fresh local data type).
        LocalCon { fixity: Option<Fixity> },
        /// Non-constructor declaration, non-constructor import, `open`, module alias, or nested block.
        NonCon,
        /// Unresolvable module/item or conflicting fixities within the target set (deterministically
        /// incompatible, matching `R92Model.ResClass.invalid`).
        Invalid,
    }

    /// Target of pure Layer-1 module-path resolution.
    enum ResolvedTarget {
        /// Resolved module export table.
        Table(Arc<ModuleExports>),
        /// Nested named block of this file already scanned in `self.named.all` whose `here` table
        /// has not yet been finalized.
        ScannedBlock(usize),
    }

    /// Fixity compatibility (`R92Model.fixCompat`): names whose fixity is read by mixfix parsing
    /// must agree on fixity.
    fn fix_compat(text: &str, f1: Option<Fixity>, f2: Option<Fixity>) -> bool {
        !layers::takes_a_fixity(text) || f1 == f2
    }

    impl<'a, 't> Scoper<'a, 't> {
        /// Runs `f` while saving and restoring transient path-walk flags on `self` so read-only
        /// reservation probes never perturb the caller's `late_line` state, while keeping all
        /// `self.asked` read records intact for incremental cache validation.
        fn save_and_restore_walk_cells<R>(&self, f: impl FnOnce() -> R) -> R {
            let came_by_a_row = self.named.came_by_a_row.get();
            let by_the_own_path = self.named.by_the_own_path.get();
            let came_by_a_private_row = self.came_by_a_private_row.get();
            let after_a_refusal = self.asked.after_a_refusal.get();
            let out = f();
            self.named.came_by_a_row.set(came_by_a_row);
            self.named.by_the_own_path.set(by_the_own_path);
            self.came_by_a_private_row.set(came_by_a_private_row);
            self.asked.after_a_refusal.set(after_a_refusal);
            out
        }

        /// Reservation compatibility predicate (`R92Model.resCompat`) between an incoming constructor
        /// set and a future persistent reservation in an enclosing named block.
        ///
        /// Contract:
        /// - Returns `true` only if `incoming_rows` is non-empty, all incoming rows are constructors,
        ///   the future reservation is a compatible constructor set (`LocalCon` or `ConSet`) with
        ///   no distinct constructor of the same data type (`packaging.md` §1.2), and fixities agree
        ///   whenever `layers::takes_a_fixity(text)` holds.
        /// - `FutureResClass::NonCon` and `FutureResClass::Invalid` always return `false`.
        fn res_compat_incoming(
            &self,
            text: &str,
            incoming_rows: &[&Import],
            incoming_fixity: Option<Fixity>,
            future: &FutureResClass,
        ) -> bool {
            if incoming_rows.is_empty()
                || !incoming_rows
                    .iter()
                    .all(|r| self.is_a_constructor(r.global))
            {
                return false;
            }
            match future {
                FutureResClass::LocalCon { fixity } => fix_compat(text, incoming_fixity, *fixity),
                FutureResClass::ConSet {
                    globals,
                    sorts,
                    fixity,
                } => {
                    if globals.is_empty()
                        || sorts.is_empty()
                        || !fix_compat(text, incoming_fixity, *fixity)
                    {
                        return false;
                    }
                    #[expect(
                        clippy::disallowed_methods,
                        reason = "the ids are of rows that a line asked a table for"
                    )]
                    let said = self.globals.looks().as_its_table_says();
                    incoming_rows.iter().all(|r| {
                        let Some(sort) = said.data_type_of(r.global) else {
                            return false;
                        };
                        !sorts.contains(&sort) || globals.contains(&r.global)
                    })
                }
                FutureResClass::NonCon | FutureResClass::Invalid => false,
            }
        }

        /// Deterministic Layer-1 classification of rows returned by an external table lookup
        /// (`R92Model.classifyLookup` + `R92Model.extractConSet`).
        fn classify_external_rows(
            &self,
            text: &str,
            block_fixity: Option<Fixity>,
            rows: &[&Import],
        ) -> FutureResClass {
            let Some(first) = rows.first() else {
                return FutureResClass::Invalid;
            };
            if !rows.iter().all(|r| self.is_a_constructor(r.global)) {
                return FutureResClass::NonCon;
            }
            let ref_fix = first.fixity;
            if layers::takes_a_fixity(text) && rows.iter().any(|r| r.fixity != ref_fix) {
                return FutureResClass::Invalid;
            }
            #[expect(
                clippy::disallowed_methods,
                reason = "the ids are of rows that a line asked a table for"
            )]
            let said = self.globals.looks().as_its_table_says();
            let mut globals = Vec::with_capacity(rows.len());
            let mut sorts = Vec::with_capacity(rows.len());
            for r in rows {
                let Some(sort) = said.data_type_of(r.global) else {
                    return FutureResClass::Invalid;
                };
                globals.push(r.global);
                if !sorts.contains(&sort) {
                    sorts.push(sort);
                }
            }
            let effective_fixity = block_fixity.or(ref_fix);
            FutureResClass::ConSet {
                globals,
                sorts,
                fixity: effective_fixity,
            }
        }

        /// Finds the latest direct persistent module alias named `seg` in `block_k` that precedes
        /// `before_order` in textual scan order (`R92Model.resolvePriorAlias`).
        /// Transient aliases inside `mod _` sections are never present in `block_aliases`.
        fn resolve_prior_block_alias(
            &self,
            block_k: usize,
            before_order: u32,
            seg: &str,
        ) -> Option<(u32, TokIx)> {
            self.named.all[block_k]
                .block_aliases
                .iter()
                .rev()
                .find(|&&(order, name, _)| order < before_order && name == seg)
                .map(|&(order, _, tok)| (order, tok))
        }

        /// Steps read-only through submodule segments `rest` starting from a resolved `target`.
        fn step_target_segments(
            &self,
            mut target: ResolvedTarget,
            rest: &[&str],
        ) -> Option<ResolvedTarget> {
            for &seg in rest {
                match target {
                    ResolvedTarget::Table(table) => {
                        let row = self.asked.module_named(&table, &Unmarked::of(seg))?;
                        target = ResolvedTarget::Table(Arc::clone(&row.table));
                    }
                    ResolvedTarget::ScannedBlock(k) => {
                        let child_k = *self.named.all[k].blocks.get(seg)?;
                        target = match &self.named.all[child_k].here {
                            Some(table) => ResolvedTarget::Table(Arc::clone(table)),
                            None => ResolvedTarget::ScannedBlock(child_k),
                        };
                    }
                }
            }
            Some(target)
        }

        /// Pure Layer-1 module-path resolution (`mod_path`, ignoring any `u.applied` term/level
        /// arguments, corresponding to `R92Model.layer1_term_independent`).
        fn resolve_future_module(
            &self,
            block_k: usize,
            before_order: u32,
            mod_path: &str,
            rooted: bool,
            at: Span,
            depth: u8,
        ) -> Option<ResolvedTarget> {
            if depth > MAX_RESERVATION_DEPTH || mod_path.is_empty() {
                return None;
            }
            let segs: Vec<&str> = mod_path.split('.').collect();
            let (&first, rest) = segs.split_first()?;

            if !rooted {
                // 1. Prior persistent module alias in the same named block (`resolvePriorAlias`).
                if let Some((alias_order, alias_tok)) =
                    self.resolve_prior_block_alias(block_k, before_order, first)
                    && let Some(&(_, alias_u, ref alias_leaf)) =
                        self.named.all[block_k].use_leaves.get(&alias_tok)
                {
                    let alias_rooted = alias_leaf.rooted(self.src, self.toks);
                    let alias_path = match &alias_u.applied {
                        Some(_) => self.text(alias_u.tree.span_tokens().0).to_string(),
                        None => alias_leaf.whole(self.src, self.toks),
                    };
                    let alias_at = self.span(alias_leaf.path);
                    let base = self.resolve_future_module(
                        block_k,
                        alias_order,
                        &alias_path,
                        alias_rooted,
                        alias_at,
                        depth + 1,
                    )?;
                    return self.step_target_segments(base, rest);
                }

                // 2. Nested named block declared in `block_k` (may not have finalized `here` yet).
                if let Some(&child_k) = self.named.all[block_k].blocks.get(first) {
                    let base = match &self.named.all[child_k].here {
                        Some(table) => ResolvedTarget::Table(Arc::clone(table)),
                        None => ResolvedTarget::ScannedBlock(child_k),
                    };
                    return self.step_target_segments(base, rest);
                }
            }

            // 3. Standard read-only module path walk (outer frames, header, libraries, mounts).
            let names = format!("{mod_path}._");
            let table = self.save_and_restore_walk_cells(|| {
                let (table, tail) = self.module_path_read(
                    Dotted {
                        rooted,
                        names: &names,
                    },
                    at,
                )?;
                if tail != "_" {
                    return None;
                }
                self.for_a_line(table)
            })?;
            Some(ResolvedTarget::Table(table))
        }

        /// Classifies an item name inside a nested named block `child_k` of this file whose `here`
        /// table has not been finalized yet.
        fn classify_in_scanned_block(
            &self,
            child_k: usize,
            item_name: &str,
            text: &str,
            block_fixity: Option<Fixity>,
            depth: u8,
        ) -> FutureResClass {
            if depth > MAX_RESERVATION_DEPTH {
                return FutureResClass::Invalid;
            }
            let child = &self.named.all[child_k];
            let Some(entries) = child.names.get(item_name) else {
                return FutureResClass::Invalid;
            };
            let Some(&(tok, takes)) = entries.first() else {
                return FutureResClass::Invalid;
            };
            match takes {
                Takes::Constructor => {
                    // Local constructor declared inside nested block `child_k` (fresh local data type).
                    let fixity = child
                        .open
                        .and_then(|open_at| {
                            self.frames[open_at].fixities.get(item_name).map(|f| f.0)
                        })
                        .or_else(|| child.shut.fixities.get(item_name).map(|f| f.0))
                        .or(block_fixity);
                    FutureResClass::LocalCon { fixity }
                }
                Takes::Line(true, _) | Takes::Applied(true, _) => {
                    let child_at = child.open.unwrap_or(FILE);
                    self.classify_future_use(child_at, child_k, tok, text, depth + 1)
                }
                Takes::Declaration | Takes::Open | Takes::Alias => FutureResClass::NonCon,
                Takes::Line(false, _) | Takes::Applied(false, _) => FutureResClass::Invalid,
            }
        }

        /// Classifies a single item `item_tail` (either `item` or `Type.con`) against a resolved
        /// `ModuleExports` table, recording the lookup in `self.asked`.
        fn classify_table_item(
            &self,
            table: &ModuleExports,
            item_tail: &str,
            text: &str,
            block_fixity: Option<Fixity>,
            plain: bool,
        ) -> FutureResClass {
            let own = item_tail.rsplit('.').next().unwrap_or(item_tail);
            let mut rows = self.asked.named(table, own);
            let behind = item_tail.len() > own.len();
            if behind {
                let of = antt_text::show::first_name(item_tail);
                let of_id = self.asked.named(table, of).first().map(|it| it.global);
                let is_con = |it: &&Import| {
                    of_id.and_then(|sort| self.globals.looks().con_of(sort, own)) == Some(it.global)
                };
                rows.retain(|it| !plain || is_con(it));
            }
            self.classify_external_rows(text, block_fixity, &rows)
        }

        /// Layer-1 classification of a future persistent `use`/`from` leaf (`Takes::Line` or
        /// `Takes::Applied`) in `block_k`.
        fn classify_future_use(
            &self,
            block_at: usize,
            block_k: usize,
            tok: TokIx,
            text: &str,
            depth: u8,
        ) -> FutureResClass {
            if depth > MAX_RESERVATION_DEPTH {
                return FutureResClass::Invalid;
            }
            let Some(&(order, u, ref leaf)) = self.named.all[block_k].use_leaves.get(&tok) else {
                return FutureResClass::Invalid;
            };
            let rooted = leaf.rooted(self.src, self.toks);
            let whole = leaf.whole(self.src, self.toks);
            let at = self.span(leaf.path);
            let block_fixity = self.frames[block_at].fixities.get(text).map(|it| it.0);
            let plain = u.applied.is_none();

            if !plain {
                let mod_path = self.text(u.tree.span_tokens().0);
                let Some(item_tail) = whole.get(mod_path.len() + 1..) else {
                    return FutureResClass::Invalid;
                };
                let Some(target) =
                    self.resolve_future_module(block_k, order, mod_path, rooted, at, depth + 1)
                else {
                    return FutureResClass::Invalid;
                };
                return match target {
                    ResolvedTarget::Table(table) => {
                        self.classify_table_item(&table, item_tail, text, block_fixity, false)
                    }
                    ResolvedTarget::ScannedBlock(child_k) => {
                        let leaf_name = item_tail.rsplit('.').next().unwrap_or(item_tail);
                        self.classify_in_scanned_block(
                            child_k,
                            leaf_name,
                            text,
                            block_fixity,
                            depth + 1,
                        )
                    }
                };
            }

            let Some((mod_path, item_name)) = whole.rsplit_once('.') else {
                return FutureResClass::Invalid;
            };
            if let Some(target) =
                self.resolve_future_module(block_k, order, mod_path, rooted, at, depth + 1)
            {
                return match target {
                    ResolvedTarget::Table(table) => {
                        self.classify_table_item(&table, item_name, text, block_fixity, true)
                    }
                    ResolvedTarget::ScannedBlock(child_k) => self.classify_in_scanned_block(
                        child_k,
                        item_name,
                        text,
                        block_fixity,
                        depth + 1,
                    ),
                };
            }

            // Fallback for `from Mod.Type use con` / `from Mod use Type.con` where `mod_path` ended at a type.
            if let Some((before, last_seg)) = mod_path.rsplit_once('.')
                && let Some(ResolvedTarget::Table(table)) =
                    self.resolve_future_module(block_k, order, before, rooted, at, depth + 1)
            {
                let tail = format!("{last_seg}.{item_name}");
                return self.classify_table_item(&table, &tail, text, block_fixity, true);
            }

            FutureResClass::Invalid
        }

        /// Classifies a single future persistent reservation entry `(tok, takes)` in enclosing named
        /// block `block_k` (`R92Model.classifyStmt`).
        fn classify_future_reservation(
            &self,
            block_at: usize,
            block_k: usize,
            tok: TokIx,
            takes: Takes,
            text: &str,
        ) -> FutureResClass {
            match takes {
                Takes::Declaration | Takes::Open | Takes::Alias => FutureResClass::NonCon,
                Takes::Constructor => {
                    let fixity = self.frames[block_at].fixities.get(text).map(|it| it.0);
                    FutureResClass::LocalCon { fixity }
                }
                Takes::Line(_, _) | Takes::Applied(_, _) => {
                    self.classify_future_use(block_at, block_k, tok, text, 0)
                }
            }
        }

        /// Layer-2 future-reservation check (`R92Model.futureCompatible` / `admitIntro`):
        /// returns `true` iff bringing `incoming_rows` under `text` inside an internal `mod _` section
        /// conflicts with any future persistent reservation (or nested block) of an enclosing named block.
        pub(in crate::scope) fn conflicts_with_future_block_reservation(
            &self,
            text: &str,
            incoming_rows: &[&Import],
            incoming_fixity: Option<Fixity>,
        ) -> bool {
            let incoming_is_cons = !incoming_rows.is_empty()
                && incoming_rows
                    .iter()
                    .all(|r| self.is_a_constructor(r.global));
            for (at, f) in self.frames.outward() {
                if at >= self.lines_of {
                    continue;
                }
                let Some(block_k) = f.block else {
                    continue;
                };
                if let Some(&nested_k) = f.blocks.get(text)
                    && (incoming_is_cons
                        || !matches!(incoming_rows, [it] if self.may_come_beside(nested_k, it.global)))
                {
                    return true;
                }
                if let Some(entries) = f.below.get(text) {
                    for &(tok, takes) in entries {
                        if !incoming_is_cons {
                            return true;
                        }
                        let future_cls =
                            self.classify_future_reservation(at, block_k, tok, takes, text);
                        if !self.res_compat_incoming(
                            text,
                            incoming_rows,
                            incoming_fixity,
                            &future_cls,
                        ) {
                            return true;
                        }
                    }
                }
            }
            false
        }
    }
}
