// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The scope's other name-binding layers — block frames, the pending members of the group being
//! scoped, the imports — each read as a slice or by name and changed only through methods that
//! take the operator index, so that no binding can enter or leave the scope without the index
//! hearing of it. The hidden names live here too; they bind nothing, so the index does not hear
//! of them. A module of its own, as `locals` is, so that this holds by construction.

use super::late_lines::UsedHere;
use super::optable::{Layer, OpIndex};
use super::{Fixity, Frame, GlobalId, Hidden, Import, Passes, Pending, TextMap, TextSet};
use super::{ModuleExports, ModuleId, ModuleRow, NamedTables, Span, TokIx, Visible};
use crate::cst::UseDecl;
use crate::fixity::is_operator_name;
use antt_text::atoms::{self, Unmarked};
use std::borrow::Cow;
use std::sync::Arc;

/// Up to this many entries, comparing a name with each entry is faster than hashing it, so such a
/// list keeps no index.
const SHORT: usize = 8;

/// An index from each name to the positions in a vector where it occurs, in increasing order. It is
/// kept only while the vector is longer than [`SHORT`], so the short vectors of ordinary text pay
/// nothing for it. A name's entry stays, empty, after its last position goes.
#[derive(Default)]
struct Places {
    of: TextMap<String, Vec<u32>>,
    kept: bool,
}

impl Places {
    fn enter(&mut self, name: &str, at: usize) {
        match self.of.get_mut(name) {
            Some(of_name) => of_name.push(at as u32),
            None => {
                self.of.insert(name.to_string(), vec![at as u32]);
            }
        }
    }

    /// Take out the last place of `name`, which must be `at`.
    fn leave(&mut self, name: &str, at: usize) {
        let last = self.of.get_mut(name).and_then(Vec::pop);
        assert!(
            last == Some(at as u32),
            "antt's index of a list's names does not hold `{name}` at the position being removed: a bug in antt, not in your text"
        );
    }

    /// Call after the vector has grown to `len` entries, whose names `name_at` gives. While an index is
    /// kept, only the last entry may be new to it; otherwise the index is built from all of them once
    /// there are more than [`SHORT`].
    fn grown<'n>(&mut self, len: usize, name_at: impl Fn(usize) -> &'n str) {
        if len > SHORT {
            for at in if self.kept { len - 1 } else { 0 }..len {
                self.enter(name_at(at), at);
            }
            self.kept = true;
        }
    }

    /// The vector's last thing, `name`, has gone; `len` are left, whose names `name_at` gives.
    fn shrunk<'n>(&mut self, name: &str, len: usize, name_at: impl Fn(usize) -> &'n str) {
        if self.kept {
            self.leave(name, len);
            if len <= SHORT {
                self.dropped(len, name_at);
            }
        }
    }

    /// Keep no index of the vector's `len` things any more.
    fn dropped<'n>(&mut self, len: usize, name_at: impl Fn(usize) -> &'n str) {
        for at in (0..if self.kept { len } else { 0 }).rev() {
            self.leave(name_at(at), at);
        }
        self.kept = false;
    }

    /// The places of `name`; `None` while no index is kept.
    fn places(&self, name: &str) -> Option<&[u32]> {
        (self.kept).then(|| self.of.get(name).map_or(&[][..], Vec::as_slice))
    }
}

/// The frame of what the prelude, the session and the header's lines bring.
pub(super) const HEADER: usize = 0;
/// The frame of the file's own names. With the header's it makes the file's table.
pub(super) const FILE: usize = 1;

/// What the `use` lines of one block have brought.
#[derive(Default)]
pub(super) struct Lines<'a> {
    pub(super) imports: Imports,
    /// the names for modules, each one name: `X` after `use lib.X`, `Y` after `use lib.X as Y`, a named block that has ended, and `Prim` in the header's
    pub(super) qualifiers: NamedTables,
    /// the rows that they made, as the modules below and, if `pub`, all others are to see them
    pub(super) used: Vec<Import>,
    /// the rows among them that denote modules
    pub(super) used_modules: Vec<ModuleRow>,
    /// The spellings of items that have members under which a module stands too, each with its item and the place of the word that made it so.
    pub(super) shared: TextMap<String, (GlobalId, Span)>,
    /// The qualifiers whose line comes to its module through a row of another module, `use lib.A.B as Q` where `lib.A` says
    /// `pub use lib.Far as B`. The loader, which goes by the `mod` lines alone, cannot follow a path that goes down from such a one as it is written
    /// (`crate::session::tree::Tree::find_mentioned`), and is told what the path stands for ([`super::Asked::goes_through_a_row`]). With each, the whole path that its line writes, `lib.A.B`
    pub(super) through_rows: Vec<(Unmarked<'static>, String)>,
    /// in a text with named blocks, the names of types, each with the tables from which it came and its spelling there
    pub(super) types: TextMap<String, Vec<(Arc<ModuleExports>, String)>>,
    /// the names of definitions marked `pattern`
    pub(super) marked: Vec<(String, GlobalId)>,
    pub(super) told: Vec<UsedHere>,
    /// the lines that [`super::Scoper::late_line`] has read, each with the table of the module that it takes from
    pub(super) read: Vec<(&'a UseDecl, Arc<ModuleExports>)>,
    /// the names of the lines that apply a module: these hide the prelude's too, and outside named blocks instances
    pub(super) hide: Vec<String>,
    /// in named blocks, what came under the name through which it came, `use T.{T}`: the module stays in sight
    pub(super) itself: TextSet<String>,
}

impl Lines<'_> {
    pub(super) fn bring(&self, name: &str) -> bool {
        self.imports.denotes(name).is_some() || self.qualifiers.has(&Unmarked::of(name))
    }
}

/// What takes a name further down in a block.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Takes {
    Declaration,
    Constructor,
    Open,
    /// a `use` line that applies nothing: whether it is `pub`, and whether its path is this name
    Line(bool, bool),
    /// the same of one that applies a module
    Applied(bool, bool),
    /// a `use` line, for a module
    Alias,
}

impl Takes {
    pub(super) fn declares(self) -> bool {
        matches!(self, Takes::Declaration | Takes::Constructor)
    }
}

/// The names that a block takes, each with its places.
pub(super) type Below<'a> = TextMap<&'a str, Vec<(TokIx, Takes)>>;

/// What a name means as an item: in which block, and whether the text has bound it there and no line.
#[derive(Clone)]
pub(super) struct Meant<'s> {
    pub(super) at: usize,
    pub(super) it: Cow<'s, Visible>,
    pub(super) own: bool,
    /// so, or one of the constructors from further out that share the name
    pub(super) bound: bool,
}

/// What a name means before a dot.
pub(super) enum Module {
    /// what a line brings
    Table,
    /// by its number among the named blocks
    Block(usize),
}

/// The block frames, innermost last. A lookup asks only the blocks that bind something, so that
/// blocks opened around a term and still empty cost it nothing.
#[derive(Default)]
pub(super) struct Frames<'a> {
    open: Vec<Frame<'a>>,
    /// the blocks that have something, outermost first
    binding: Vec<u32>,
    /// per block: the nearest block, itself or one around it, that is not the body of a `module _`: what is declared there is bound in it
    joins: Vec<u32>,
    /// the data type of each constructor that is declared here or that a line brings
    pub(super) sorts: crate::hash::Map<GlobalId, GlobalId>,
}

impl<'a> std::ops::Deref for Frames<'a> {
    type Target = [Frame<'a>];
    fn deref(&self) -> &[Frame<'a>] {
        &self.open
    }
}

/// Whether a fixity of `name` is ever read.
pub(super) fn takes_a_fixity(name: &str) -> bool {
    atoms::begins_with_a_hole(name) || atoms::ends_with_a_hole(name)
}

impl<'a> Frames<'a> {
    pub(super) fn push(&mut self, frame: Frame<'a>, ops: &mut OpIndex) {
        frame.operators().for_each(|it| ops.bind(it, Layer::Frame));
        let at = self.open.len() as u32;
        self.binding.extend(frame.block.map(|_| at));
        self.joins.push(match (frame.module, self.joins.last()) {
            (Some(_), Some(&around)) if frame.block.is_none() => around,
            _ => at,
        });
        assert!(
            (self.open.last()).is_none_or(|around| around.locals_base <= frame.locals_base),
            "antt's scope checker opened a block under fewer local names than the block around it: a bug in antt, not in your text"
        );
        // defensively: a frame's opening is a change to what `local_fixity` reads (no frame
        // opens at or below a live operator-named local today — a module's opens before its
        // parameters — but the index's cache should not rest on that)
        ops.touch();
        self.open.push(frame);
    }

    /// Pop the innermost block: its names leave scope and its fixities stop applying.
    pub(super) fn pop(&mut self, ops: &mut OpIndex) -> Option<Frame<'a>> {
        let frame = self.open.pop()?;
        self.joins.pop();
        (frame.operators()).for_each(|it| ops.unbind(it, Layer::Frame));
        (self.binding).pop_if(|at| *at as usize == self.open.len());
        ops.touch();
        Some(frame)
    }

    pub(super) fn truncate(&mut self, n: usize, ops: &mut OpIndex) {
        while self.open.len() > n {
            self.pop(ops);
        }
    }

    /// The block `at`, which is about to get something.
    fn binding_in(&mut self, at: usize) -> &mut Frame<'a> {
        if let Err(place) = self.binding.binary_search(&(at as u32)) {
            self.binding.insert(place, at as u32);
        }
        &mut self.open[at]
    }

    pub(super) fn lines_mut(&mut self, at: usize) -> &mut Lines<'a> {
        &mut self.binding_in(at).lines
    }

    pub(super) fn top(&self) -> usize {
        self.open.len() - 1
    }

    /// The blocks that have something, from the innermost.
    pub(super) fn outward(&self) -> impl Iterator<Item = (usize, &Frame<'a>)> + Clone {
        (self.binding.iter().rev()).map(|&at| (at as usize, &self.open[at as usize]))
    }

    /// Whether what is declared in the innermost block is bound in the file's own: it is that block, or a module's body
    /// in it at any depth.
    pub(super) fn join_the_file(&self) -> bool {
        self.scope() == FILE
    }

    /// The block in which the declarations of the block `frame` are bound.
    pub(super) fn scope_of(&self, frame: usize) -> usize {
        self.joins[frame] as usize
    }

    /// [`Self::scope_of`] the innermost block.
    pub(super) fn scope(&self) -> usize {
        self.scope_of(self.top())
    }

    /// Whether the innermost block's names are rows of a table: the file's, or a named block's.
    pub(super) fn join_a_table(&self) -> bool {
        self.join_the_file() || self.open[self.scope()].block.is_some()
    }

    /// The blocks from the innermost to its scope: what they have stands beside what is declared here.
    pub(super) fn beside(&self) -> impl Iterator<Item = &Frame<'a>> {
        let from = self.scope();
        (self.outward().take_while(move |it| it.0 >= from)).map(|it| it.1)
    }

    /// What those bind `name` to.
    pub(super) fn joining<'s>(&'s self, name: &str) -> impl Iterator<Item = &'s Visible> {
        self.beside().filter_map(move |it| it.names.get(name))
    }

    /// Every spelling that a block binds, block by block from the outermost, each block's in their order; one that two blocks bind comes twice.
    pub(super) fn spellings(&self) -> impl Iterator<Item = &str> {
        (self.binding.iter())
            .flat_map(|&at| self.open[at as usize].names.sorted())
            .map(|(spelling, _)| spelling.as_str())
    }

    /// What the lines of each block have brought, from the header's on.
    pub(super) fn lines(&self) -> impl DoubleEndedIterator<Item = &Lines<'a>> + Clone {
        (self.binding.iter()).map(|&at| &self.open[at as usize].lines)
    }

    /// A name under which a line has brought `g`, if it means that here.
    pub(super) fn spelling_of(&self, g: GlobalId) -> Option<&str> {
        let holds =
            |(at, it): &(usize, &str)| self.means(it).is_some_and(|it| it.own || it.at == *at);
        let all =
            (self.outward()).filter_map(|(at, f)| Some((at, f.lines.imports.spelling_of(g)?)));
        all.filter(holds).map(|it| it.1).min()
    }

    /// [`Self::spellings`], and those that lines and the prelude bring.
    pub(super) fn all_spellings(&self) -> impl Iterator<Item = &str> {
        (self.spellings()).chain(self.lines().flat_map(|it| it.imports.spellings()))
    }

    /// What `name` means as an item: what the nearest block has that has one. A name further down does not count here ([`Self::below`]).
    pub(super) fn means(&self, name: &str) -> Option<Meant<'_>> {
        self.means_past(name, false)
    }

    /// A module or a block of that name hides all but what the prelude alone has, unless `modules` are passed.
    pub(super) fn means_past(&self, name: &str, modules: bool) -> Option<Meant<'_>> {
        self.means_around(self.open.len(), name, modules)
    }

    /// The same by the blocks around the block `from`.
    fn means_around(&self, from: usize, name: &str, modules: bool) -> Option<Meant<'_>> {
        let mut hidden = false;
        for (at, f) in self.outward().skip_while(|it| it.0 >= from) {
            let (own, brought) = (f.names.get(name), f.lines.imports.denotes(name));
            let Some(it) = own.or(brought) else {
                if !modules && f.has_a_module(at, name) {
                    (!f.lines.hide.iter().any(|it| it == name)).then_some(())?;
                    hidden = true;
                }
                continue;
            };
            (!hidden || !f.lines.imports.is_asked_for(name, at > HEADER)).then_some(())?;
            let (mut it, shared) = (Cow::Borrowed(it), f.shared.get(name));
            let beside = match (own, brought) {
                (Some(_), Some(Visible::Cons(all))) => &all[..],
                _ => &[],
            };
            let around = shared.map_or(&[][..], |it| &it.0);
            if let (Visible::Cons(all), 1..) = (&*it, around.len() + beside.len()) {
                let beside = beside.iter().filter(|it| !all.contains(it));
                let all = around.iter().chain(beside).chain(all);
                it = Cow::Owned(Visible::Cons(all.copied().collect()));
            }
            let (own, bound) = (own.is_some(), shared.is_some_and(|it| it.1));
            let bound = own || bound;
            return Some(Meant { at, it, own, bound });
        }
        None
    }

    /// The constructors that have `name` around the block `at`, unless they are the prelude's, or a named block between declares the name further down.
    pub(super) fn constructors_around(&self, at: usize, name: &str) -> Option<Meant<'_>> {
        let it = self.means_around(at, name, false)?;
        let declares = |f: &Frame<'_>| {
            let all = f.below.get(name).filter(|_| f.block.is_some());
            all.is_some_and(|it| it.iter().any(|it| it.1 == Takes::Declaration))
        };
        (matches!(*it.it, Visible::Cons(_))
            && (self.open[HEADER].lines.imports).is_asked_for(name, it.at > HEADER)
            && !self.open[it.at + 1..at].iter().any(declares))
        .then_some(it)
    }

    /// Constructors come under `name` in the block `at`, with `fixity`: the text's `own`, or a line's. From now on those around share the name, if they are of other types and have that fixity, or
    /// none beside the text's own; else they stay hidden. A fixity that is never read counts only for a line that `applies` a module.
    pub(super) fn share(
        &mut self,
        (at, name): (usize, &str),
        (fixity, [own, applies]): (Option<Fixity>, [bool; 2]),
        ops: &mut OpIndex,
    ) {
        let Some(around) = self.constructors_around(at, name) else {
            return;
        };
        let Visible::Cons(all) = &*around.it else {
            unreachable!("they are constructors")
        };
        let (theirs, read) = (self.fixity_of(&around, name), takes_a_fixity(name));
        let brought = |g| {
            let mut all = self.lines().flat_map(|it| it.imports.members(name));
            all.find(|it| it.global == g).map_or(theirs, |it| it.fixity)
        };
        let alike = |g: &GlobalId| match read {
            true => fixity == theirs || own && theirs.is_none(),
            false => !applies || fixity == brought(*g),
        };
        let here = (self.means_around(at + 1, name, false)).filter(|it| it.at == at);
        let hidden = (self.open[at].shared.get(name)).map_or(&[][..], |it| &it.2);
        let new = |it: &GlobalId| {
            !hidden.contains(it)
                && (here.as_ref()).is_none_or(|here| !self.has_one_of_its_type(&here.it, *it))
        };
        let (new, hidden): (Vec<_>, Vec<_>) = all.iter().copied().filter(new).partition(alike);
        let bound = around.bound && !new.is_empty();
        if here.is_none() && !new.is_empty() {
            ops.bind(name, Layer::Frame);
            (self.binding_in(at).names).insert(name.into(), Visible::Cons(Vec::new()));
        }
        let shared = self.open[at].shared.entry(name.into()).or_default();
        shared.0.extend(new);
        shared.1 |= bound;
        shared.2.extend(hidden);
        ops.touch();
    }

    /// A line of the block `at` has brought constructors under `name`: they count once.
    pub(super) fn constructors_came(&mut self, at: usize, name: &str) {
        let f = &mut self.open[at];
        if let Some(Visible::Cons(brought)) = f.lines.imports.denotes(name) {
            let shared = f.shared.entry(name.into()).or_default();
            shared.0.retain(|it| !brought.contains(it));
        }
    }

    /// The innermost block is opened again: its constructors share their names with those that have come since.
    pub(super) fn share_again(&mut self, ops: &mut OpIndex) {
        let (at, f) = (self.top(), &self.open[self.top()]);
        let all = (f.names.sorted().map(|it| &**it.0)).chain(f.lines.imports.spellings());
        let all = (all.filter(|name| !f.has_a_module(at, name)))
            .filter_map(|name| Some((name.to_string(), self.constructors(name)?)));
        let all = all.map(|(name, it)| (self.fixity_of(&it, &name), it.own, name));
        for (fixity, own, name) in Vec::from_iter(all) {
            let hidden = self.open[at].shared.get(&name).map_or(0, |it| it.2.len());
            self.share((at, &name), (fixity, [own, false]), ops);
            (self.open[at].shared.get_mut(&name).into_iter()).for_each(|it| it.2.truncate(hidden));
        }
    }

    /// Whether `these` have the constructor `it`, or another of its data type, which could not tell the two apart.
    fn has_one_of_its_type(&self, these: &Visible, it: GlobalId) -> bool {
        let sort = self.sorts.get(&it);
        let alike = |a: &GlobalId| *a == it || sort.is_some() && self.sorts.get(a) == sort;
        matches!(these, Visible::Cons(all) if all.iter().any(alike))
    }

    /// [`Self::means`], past what the text binds but for the file's declarations, if a line has brought it.
    pub(super) fn brought(&self, name: &str) -> Option<Meant<'_>> {
        let mut it = self.means(name)?;
        while it.own && (it.at > FILE || matches!(*it.it, Visible::Opened(_))) {
            it = self.means_around(it.at, name, false)?;
        }
        (!it.own).then_some(it)
    }

    /// [`Self::means`], if the text has bound it.
    pub(super) fn innermost(&self, name: &str) -> Option<Meant<'_>> {
        self.means(name).filter(|it| it.own)
    }

    /// [`Self::means`], if these are constructors that have the name in the scope of the innermost block.
    pub(super) fn constructors(&self, name: &str) -> Option<Meant<'_>> {
        (self.means(name)).filter(|it| matches!(*it.it, Visible::Cons(_)) && it.at >= self.scope())
    }

    /// What `name` passes where it means `g`. (What a host lends is bound as the text's own.)
    pub(super) fn passes(&self, name: &str, g: GlobalId) -> Passes {
        let at = self.means(name).filter(|it| !it.own).map(|it| it.at);
        self.open[at.unwrap_or(HEADER)]
            .lines
            .imports
            .passes(name, g)
    }

    /// The module or block that `name` means, and in which block. An item hides what is further out, but for [`Lines::itself`]; and a line that stands in no
    /// named block hides no block.
    pub(super) fn module(&self, name: &str) -> Option<(usize, Module)> {
        self.module_past(name, false)
    }

    /// With `own`, what the text binds is passed.
    pub(super) fn module_past(&self, name: &str, own: bool) -> Option<(usize, Module)> {
        let (plain, mut tables, mut passed) = (Unmarked::of(name), true, false);
        for (at, f) in self.outward() {
            let alias = |it: &Vec<(_, Takes)>| it.iter().any(|it| it.1 == Takes::Alias);
            match (f.blocks.get(name), f.lines.qualifiers.has(&plain)) {
                (Some(k), _) => return Some((at, Module::Block(*k))),
                (None, true) => return tables.then_some((at, Module::Table)),
                _ if !own && f.names.contains_key(name) => return None,
                _ if passed && f.below.get(name).is_some_and(alias) => return None,
                _ if f.lines.itself.contains(name) => passed = true,
                _ if f.lines.imports.denotes(name).is_none() => {}
                _ if f.block.is_some() => return None,
                _ => tables = false,
            }
        }
        None
    }

    /// Whether a named block around has `name`, now or further down, but for [`Lines::itself`]: then it hides a child.
    pub(super) fn a_table_has(&self, name: &str) -> bool {
        let mut named = self.outward().filter(|it| it.1.block.is_some());
        named.any(|(at, f)| {
            f.names.contains_key(name)
                || f.below.get(name).is_some_and(|it| !it.is_empty())
                || f.lines.imports.denotes(name).is_some() && !f.lines.itself.contains(name)
                || f.has_a_module(at, name)
        })
    }

    /// The names that lines give to modules here, and those of the blocks that have ended, in their order; also those that the text's own names hide.
    pub(super) fn qualifiers(&self) -> Vec<(&str, &Arc<ModuleExports>)> {
        let all = self.outward().flat_map(|(at, f)| {
            let holds =
                move |it: &(&str, _)| self.module_past(it.0, true).map(|it| it.0) == Some(at);
            f.lines.qualifiers.in_words().filter(holds)
        });
        let mut all = Vec::from_iter(all);
        all.sort_by_key(|it| it.0);
        all
    }

    /// The least of them for `module`.
    pub(super) fn qualifier_of(&self, module: &str) -> Option<(&str, &Arc<ModuleExports>)> {
        (self.qualifiers().into_iter()).find(|it| it.1.module == module)
    }

    /// The table for which `name` is one of them.
    pub(super) fn qualifier(&self, name: &str) -> Option<&Arc<ModuleExports>> {
        let at = self.module_past(name, true)?.0;
        self.open[at].lines.qualifiers.get(&Unmarked::of(name))
    }

    /// What takes `name` further down, nearer than any block that has it, so that it is refused here, and in which block. A constructor
    /// that will share it does not count. What the file declares counts inside named blocks, and where the prelude has the name.
    pub(super) fn below(&self, name: &str) -> Option<(TokIx, Takes, usize)> {
        let (mut waits, mut named) = (None, false);
        // (outside named blocks a line that applies nothing hides the prelude's names alone)
        let yields = |at: usize, it| matches!(it, Takes::Line(..)) && self.open[at].block.is_none();
        let header = &self.open[HEADER].lines.imports;
        // (under a `module` line, a name that the file is still to share yields to the lines below)
        let line =
            (self.open.get(FILE + 1)).is_some_and(|it| it.module == Some(ModuleId::OF_THE_LINE));
        for (at, f) in self.outward() {
            let own = f.names.get(name);
            let to_share =
                line && at == FILE && matches!(own, Some(Visible::Cons(it)) if it.is_empty());
            let own = own.filter(|_| !to_share);
            match own.or(f.lines.imports.denotes(name)) {
                Some(Visible::Cons(_)) if f.lines.imports.is_asked_for(name, at > HEADER) => {
                    return None;
                }
                Some(_) if f.lines.imports.is_asked_for(name, at > HEADER) => {
                    return waits.filter(|&(_, takes, at)| !yields(at, takes));
                }
                Some(_) => return waits,
                None => {}
            }
            let counts = |it: &&(TokIx, Takes)| match it.1.declares() {
                true if at == FILE => {
                    !header.is_asked_for(name, false) && (named || header.denotes(name).is_some())
                }
                // (a second line gives the name to the same module, or is refused)
                _ if it.1 == Takes::Alias => !f.lines.qualifiers.has(&Unmarked::of(name)),
                // (outside named blocks such a line hides no constructor)
                _ => {
                    !matches!(it.1, Takes::Line(..))
                        || waits.is_none() && !to_share
                        || f.block.is_some()
                }
            };
            let all = f.below.get(name).into_iter().flatten().filter(counts);
            if let Some(&(tok, takes)) = all.min_by_key(|it| yields(at, it.1)) {
                waits = waits.or(Some((tok, takes, at)));
                if takes != Takes::Constructor && !yields(at, takes) {
                    return waits;
                }
            }
            // (a named block's first line is read before it takes a name)
            named |= f.block.is_some() && !(f.below.is_empty() && f.blocks.is_empty());
        }
        waits
    }

    /// Whether a block around, the file included, declares `name` further down, nearer than any block that has it.
    pub(super) fn declares_below(&self, name: &str) -> bool {
        (self.outward())
            .take_while(|(_, f)| !f.names.contains_key(name))
            .any(|(_, f)| {
                (f.below.get(name)).is_some_and(|all| all.iter().any(|it| it.1.declares()))
            })
    }

    /// From now on the block `at` takes these names further down.
    pub(super) fn cover(&mut self, at: usize, names: Below<'a>) {
        for (name, mut all) in names.into_sorted() {
            let below = self.binding_in(at).below.entry(name).or_default();
            all.append(below);
            *below = all;
        }
    }

    /// Takes `which` out of what takes `name` further down, each with its block.
    pub(super) fn uncover(
        &mut self,
        name: &'a str,
        which: impl Fn(&(TokIx, Takes)) -> bool,
    ) -> Vec<(usize, Below<'a>)> {
        let mut out = Vec::new();
        for &at in &self.binding {
            if let Some(all) = self.open[at as usize].below.get_mut(name) {
                let taken = Vec::from_iter(all.extract_if(.., |it| which(it)));
                out.push((at as usize, Below::from_iter([(name, taken)])));
            }
        }
        out
    }

    pub(super) fn name_the_blocks(&mut self, blocks: TextMap<&'a str, usize>) {
        self.binding_in(self.top()).blocks = blocks;
    }

    /// Whether the innermost binding of `name` in a block is a declaration of the module itself ([`Self::of_the_module`]): no nearer block binds it, a `where` block or a record's body, and no
    /// `open` line brought it.
    pub(super) fn nearest_is_of_the_module(&self, name: &str) -> bool {
        (self.innermost(name)).is_some_and(|it| it.at == FILE) && self.of_the_module(name).is_some()
    }

    /// What the module itself has declared under `name` so far, at its top or in a `module _` block. A name that an `open` line brought does not count.
    /// With it: whether such a block that is still open declares it.
    pub(super) fn of_the_module(&self, name: &str) -> Option<(bool, &Visible)> {
        let section = (self.open.get(FILE + 1)).filter(|_| self.scope_of(FILE + 1) == FILE);
        let since = |g: &GlobalId| section.is_some_and(|it| it.declared.contains(g));
        match self.open[FILE].names.get(name)? {
            it @ Visible::Global(g) => Some((since(g), it)),
            it @ Visible::Cons(all) if !all.is_empty() => Some((all.iter().any(since), it)),
            _ => None,
        }
    }

    /// The innermost block has declared a name that means `first` already, and that declaration was refused. Of a use written
    /// after the refusal, in that block, nobody can tell which of the two is meant ([`super::Scoper::recovering`]).
    pub(super) fn note_declared_twice(&mut self, first: GlobalId) {
        self.binding_in(self.top()).twice.push(first);
    }

    /// The first declaration of each definition that an open block declares twice.
    pub(super) fn declared_twice(&self) -> impl Iterator<Item = GlobalId> {
        (self.binding.iter()).flat_map(|at| self.open[*at as usize].twice.iter().copied())
    }

    /// Bind `name` to `v`: an item in the scope of the innermost block, anything else in that block. Constructors overload.
    /// Anything else is refused if the block binds the name already, and the name comes back.
    pub(super) fn bind_top(
        &mut self,
        name: String,
        v: Visible,
        ops: &mut OpIndex,
    ) -> Result<(), String> {
        let (at, items) = match &v {
            Visible::Global(g) => (self.scope(), std::slice::from_ref(g)),
            Visible::Cons(all) => (self.scope(), &all[..]),
            _ => (self.top(), &[][..]),
        };
        if let Some(section) = self.open.get_mut(FILE + 1).filter(|_| at == FILE) {
            section.declared.extend(items.iter().copied());
        }
        // (a line of a `mod _` block around that takes the name is refused, or this declaration was: then it hides what that brought)
        for &k in (self.binding.iter().rev()).take_while(|k| **k as usize > at) {
            let f = &mut self.open[k as usize];
            f.below.remove(&*name);
            match (&v, f.lines.imports.denotes(&name)) {
                (Visible::Cons(new), Some(Visible::Cons(_))) => {
                    let shared = f.shared.entry(name.clone()).or_default();
                    shared.0.extend(new);
                    shared.1 = true;
                }
                _ if f.lines.bring(&name) && !f.names.contains_key(&name) => {
                    ops.bind(&name, Layer::Frame);
                    f.names.insert(name.clone(), v.clone());
                }
                _ => {}
            }
        }
        let f = self.binding_in(at);
        if let (Visible::Cons(_), Some(Visible::Cons(_))) = (&v, f.lines.imports.denotes(&name)) {
            f.shared.entry(name.clone()).or_default();
        }
        let names = &mut f.names;
        match (names.get_mut(&name), v) {
            (Some(Visible::Cons(cs)), Visible::Cons(more)) => {
                cs.extend(more);
                ops.touch();
                Ok(())
            }
            (Some(_), _) => Err(name),
            (None, v) => {
                ops.bind(&name, Layer::Frame);
                names.insert(name, v);
                Ok(())
            }
        }
    }

    /// Bind `name` in the innermost block, which must not bind it yet, without telling the operator
    /// index.
    #[cfg(test)]
    pub(super) fn bind_top_untold(&mut self, name: String, v: Visible) {
        self.binding_in(self.top()).names.insert(name, v);
    }

    /// Record a fixity declared in the innermost block (the caller has checked it is the
    /// first for that name there).
    pub(super) fn declare_fixity(
        &mut self,
        name: String,
        fixity: Fixity,
        tok: TokIx,
        ops: &mut OpIndex,
    ) {
        let top = self.open.last_mut().expect("a frame");
        top.fixities.insert(name, (fixity, tok));
        ops.touch();
    }

    /// `name` is declared in the `mod _` blocks around.
    pub(super) fn is_declared_in_the_sections(&mut self, name: &str) {
        let scope = self.scope();
        if is_operator_name(name) {
            for f in &mut self.open[scope + 1..] {
                f.operators.insert(name.to_string());
            }
        }
    }

    /// The block whose fixity holds for `name`, which is bound in `at`: the innermost `mod _` block in which it was declared, while that is open.
    pub(super) fn holder(&self, at: usize, name: &str) -> usize {
        let its = |k: &usize| self.scope_of(*k) == at && self.open[*k].operators.contains(name);
        (at..self.open.len()).rfind(its).unwrap_or(at)
    }

    /// The fixity block `frame` declares for a name declared in that block (a fixity names a
    /// binding of its own block, never one of the same spelling elsewhere).
    pub(super) fn fixity(&self, frame: usize, name: &str) -> Option<Fixity> {
        self.open[frame].fixities.get(name).map(|(fx, _)| *fx)
    }

    /// The fixity of `name`, which means `it`.
    pub(super) fn fixity_of(&self, it: &Meant<'_>, name: &str) -> Option<Fixity> {
        match it.own {
            true => self.fixity(self.holder(it.at, name), name).or_else(|| {
                (self.fixity(it.at, name)).filter(|_| self.open[it.at].shared.contains_key(name))
            }),
            false => self.open[it.at].lines.imports.fixity(name),
        }
    }

    /// The fixity for an operator-named local that may carry one (a module parameter, a
    /// record field), bound in slot `level`: the one ITS block declares — the first frame,
    /// going outward, that opened at or below its slot; no other block's, whatever it
    /// declares for the same spelling (a fixity names a binding of its own block).
    pub(super) fn local_fixity(&self, name: &str, level: usize) -> Option<Fixity> {
        // (a binary search is valid: a block never opens under fewer locals than the block around it,
        // which `push` asserts)
        let opened_by_then = self.open.partition_point(|f| f.locals_base <= level);
        let its_block = self.open[..opened_by_then].last()?;
        its_block.fixities.get(name).map(|(fx, _)| *fx)
    }
}

impl Frame<'_> {
    /// What the operator index counts of it.
    pub(super) fn operators(&self) -> impl Iterator<Item = &str> {
        let own = self.names.sorted_where(|it| is_operator_name(it));
        (own.map(|it| it.0.as_str())).chain(self.lines.imports.operators(is_operator_name))
    }

    /// Whether, as the block number `at`, it has a module or a block under `name` that hides the items further out. A block of the file's stands beside the header's.
    pub(super) fn has_a_module(&self, at: usize, name: &str) -> bool {
        match self.blocks.contains_key(name) {
            true => at > FILE,
            false => at > HEADER && self.lines.qualifiers.has(&Unmarked::of(name)),
        }
    }
}

/// The members of the group being scoped, not admitted yet, innermost last. A long group has an
/// index from each spelling to the members that have it ([`Places`]).
#[derive(Default)]
pub(super) struct Pendings {
    members: Vec<Pending>,
    places: Places,
}

impl std::ops::Deref for Pendings {
    type Target = [Pending];
    fn deref(&self) -> &[Pending] {
        &self.members
    }
}

impl Pendings {
    pub(super) fn push(&mut self, p: Pending, ops: &mut OpIndex) {
        ops.bind(&p.name, Layer::Pending);
        self.members.push(p);
        (self.places).grown(self.members.len(), |at| self.members[at].name.as_str());
    }

    pub(super) fn truncate(&mut self, n: usize, ops: &mut OpIndex) {
        for p in self.members.iter().skip(n) {
            ops.unbind(&p.name, Layer::Pending);
        }
        while self.members.len() > n {
            let p = self.members.pop().expect("nonempty");
            let name_at = |at: usize| self.members[at].name.as_str();
            (self.places).shrunk(&p.name, self.members.len(), name_at);
        }
    }

    /// The members named `name`, outermost first.
    pub(super) fn named<'s>(&'s self, name: &str) -> impl DoubleEndedIterator<Item = &'s Pending> {
        let (few, places) = match self.places.places(name) {
            None => (&self.members[..], &[][..]),
            Some(places) => (&[][..], places),
        };
        let indexed = places.iter().map(move |&at| {
            let p = &self.members[at as usize];
            assert!(
                p.name == name,
                "antt's index of the group's members points `{name}` at a member of another name: a bug in antt, not in your text"
            );
            p
        });
        few.iter().filter(move |p| p.name == name).chain(indexed)
    }

    /// Take out the members `which` holds for, the others keeping their order.
    pub(super) fn remove_if(
        &mut self,
        which: impl Fn(&Pending) -> bool,
        ops: &mut OpIndex,
    ) -> Vec<Pending> {
        // (the members that stay change position, so the index is dropped here and built again below)
        (self.places).dropped(self.members.len(), |at| self.members[at].name.as_str());
        let (taken, kept): (Vec<Pending>, Vec<Pending>) = std::mem::take(&mut self.members)
            .into_iter()
            .partition(which);
        for p in &taken {
            ops.unbind(&p.name, Layer::Pending);
        }
        self.members = kept;
        (self.places).grown(self.members.len(), |at| self.members[at].name.as_str());
        taken
    }

    pub(super) fn extend(&mut self, ps: Vec<Pending>, ops: &mut OpIndex) {
        for p in ps {
            self.push(p, ops);
        }
    }
}

/// The names that cannot be used where the scope checker stands, innermost last, each with the reason.
/// Each use of a name that no binder has taken is checked against this list, so a long list keeps an
/// index by name ([`Places`]).
#[derive(Default)]
pub(super) struct Hiddens {
    names: Vec<(String, Hidden)>,
    /// for each of them
    blocks: Vec<HiddenAt>,
    places: Places,
    /// the names that a glob offers and the file names itself: they are the file's, so until it has named them nothing can be read by them
    not_yet: TextMap<String, Offered>,
}

/// What globs offer under a name that the file gives to something of its own.
#[derive(Default)]
pub(super) struct Offered {
    /// each fixity that a glob gives it, once. The order of the globs decides nothing, so of several none is the name's
    pub(super) fixities: Vec<Fixity>,
    /// the glob's items of that name, several only if they are constructors
    pub(super) items: Vec<GlobalId>,
}

/// The blocks that a hidden name has to do with, by their places among the open ones.
#[derive(Copy, Clone, Default)]
pub(super) struct HiddenAt {
    /// the block that declares its fixity, if it is declared in the text
    pub(super) declared: Option<usize>,
    /// the innermost block where it was hidden: of a `where` block's function, that block
    pub(super) hidden: usize,
}

impl std::ops::Deref for Hiddens {
    type Target = [(String, Hidden)];
    fn deref(&self) -> &[(String, Hidden)] {
        &self.names
    }
}

impl Hiddens {
    /// From now on `name` cannot be used. An operator is still read ([`Layer::Hidden`]).
    pub(super) fn hide(&mut self, name: String, why: Hidden, at: HiddenAt, ops: &mut OpIndex) {
        ops.bind(&name, Layer::Hidden);
        self.push(name, why);
        *self.blocks.last_mut().expect("just pushed") = at;
    }

    /// The names hidden since there were `n` can be used again.
    pub(super) fn show_again(&mut self, n: usize, ops: &mut OpIndex) {
        for (name, _) in &self.names[n..] {
            ops.unbind(name, Layer::Hidden);
        }
        self.truncate(n);
    }

    fn push(&mut self, name: String, why: Hidden) {
        self.names.push((name, why));
        self.blocks.push(HiddenAt::default());
        (self.places).grown(self.names.len(), |at| self.names[at].0.as_str());
    }

    fn truncate(&mut self, n: usize) {
        self.blocks.truncate(n);
        while self.names.len() > n {
            let (name, _) = self.names.pop().expect("nonempty");
            (self.places).shrunk(&name, self.names.len(), |at| self.names[at].0.as_str());
        }
    }

    /// A glob offers `rows` under `name`, and the file names it itself, here or further down.
    pub(super) fn not_yet(&mut self, name: &str, rows: &[Import], ops: &mut OpIndex) {
        if !self.not_yet.contains_key(name) {
            if is_operator_name(name) {
                ops.bind(name, Layer::Hidden);
            }
            self.not_yet.insert(name.to_string(), Offered::default());
        }
        let offered = self.not_yet.get_mut(name).expect("just made");
        for fixity in rows.iter().filter_map(|row| row.fixity) {
            if !offered.fixities.contains(&fixity) {
                offered.fixities.push(fixity);
            }
        }
        offered.items.extend(rows.iter().map(|row| row.global));
    }

    /// What a glob offers as `name`, if the file names it itself.
    pub(super) fn offered(&self, name: &str) -> Option<&Offered> {
        self.not_yet.get(name)
    }

    /// Every name that the operator index counts for this list.
    pub(super) fn counted(&self) -> impl Iterator<Item = &str> {
        let not_yet = self.not_yet.sorted().map(|it| it.0.as_str());
        let not_yet = not_yet.filter(|name| is_operator_name(name));
        self.names.iter().map(|it| it.0.as_str()).chain(not_yet)
    }

    /// Whether `name` cannot be used in the blocks `frames`: not a constructor's, in its own type, that other types share.
    pub(super) fn hides(&self, name: &str, frames: &Frames<'_>) -> bool {
        let shared = |why| {
            why == Hidden::Own(crate::matter::scope::OwnPart::Type)
                && frames.constructors(name).is_some()
        };
        self.why(name).is_some_and(|why| !shared(why))
    }

    /// The blocks of the outermost entry of `name`, with [`Self::why`].
    pub(super) fn blocks(&self, name: &str) -> Option<(Hidden, HiddenAt)> {
        let at = match self.places.places(name) {
            None => self.names.iter().position(|(hidden, _)| hidden == name)?,
            Some(places) => *places.first()? as usize,
        };
        Some((self.names[at].1, self.blocks[at]))
    }

    /// Why `name` is hidden: the reasons of the entries of that spelling, outermost first.
    pub(super) fn whys(&self, name: &str) -> impl Iterator<Item = Hidden> {
        let (few, places) = match self.places.places(name) {
            None => (&self.names[..], &[][..]),
            Some(places) => (&[][..], places),
        };
        let indexed = places.iter().map(move |&at| {
            let (hidden, why) = &self.names[at as usize];
            assert!(
                hidden == name,
                "antt's index of the hidden names points `{name}` at an entry of another name: a bug in antt, not in your text"
            );
            *why
        });
        let compared = few.iter().filter(move |(hidden, _)| hidden == name);
        compared.map(|(_, why)| *why).chain(indexed)
    }

    /// Why `name` is hidden, if it is: by the outermost entry of that spelling.
    pub(super) fn why(&self, name: &str) -> Option<Hidden> {
        self.whys(name).next()
    }
}

/// The names the session and the file's `import`s made visible unqualified, grouped by
/// spelling as a lookup sees them: what each spelling denotes, and with which fixity, is
/// settled when an import is added, not on every lookup.
#[derive(Default)]
pub(super) struct Imports {
    groups: TextMap<String, ImportGroup>,
    /// the names that pass levels, each with its item; a name that a host lends too
    passing: TextMap<String, (GlobalId, Passes)>,
}

/// How a name came to be visible unqualified.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Came {
    /// with the prelude: it is `Prim`'s, and no line of the file asked for it. What a line brings under its
    /// spelling hides it
    Unasked,
    /// by an `import` line of the file, one from `Prim` too; or from the session, if `Prim` does
    /// not define it. Each line's import is checked against those of its spelling that were
    /// asked for before it ([`Imports::held_against`]), so the order of two `import` lines decides
    /// nothing
    Asked,
}

/// If the global is a constructor, its own data type. Whoever enters an import says how that is looked up: for what a `use` line brings, with
/// no mark ([`super::Said::data_type_of`]); for a name that the session lends, by a look that leaves one.
pub(super) type DataTypeOf<'f> = &'f dyn Fn(GlobalId) -> Option<GlobalId>;

/// One import under a spelling.
#[derive(Clone, Copy)]
pub(super) struct Member {
    pub(super) global: GlobalId,
    /// the fixity that it brought
    pub(super) fixity: Option<Fixity>,
    pub(super) came: Came,
}

struct ImportGroup {
    /// the imports under this spelling, in the order they came (one global twice only if the
    /// session imports it twice; `import_decl` enters an export once)
    members: Vec<Member>,
    /// what the spelling denotes unqualified: what a line asks for beats the prelude's
    /// unasked one, as a declaration would (a `using (… as Id)` is usable although the
    /// prelude exports `Id`); constructors of one spelling overload; anything else twice is
    /// ambiguous — an error on use, not on import (spec §3.1). (`import_decl` refuses such pairs
    /// at the import, and constructors that clash, [`Imports::clash`]: only a session's own
    /// imports can leave one.)
    denotes: Visible,
    /// the fixity in scope for the spelling: the one that came with the first of the imports
    /// `denotes` was chosen from — so an explicit import's, not the prelude's, when the
    /// explicit import is what the spelling denotes (s3 (9): "an imported operator's fixity
    /// is the import's")
    fixity: Option<Fixity>,
}

impl Imports {
    /// A spelling under which the global `g` was imported here, if any (for a message: a name
    /// written as exported but imported `as` another).
    pub(super) fn spelling_of(&self, g: GlobalId) -> Option<&str> {
        let mut found: Vec<&str> = self
            .groups
            .sorted()
            .filter(|(_, grp)| grp.members.iter().any(|m| m.global == g))
            .map(|(s, _)| s.as_str())
            .collect();
        found.sort_unstable();
        found.first().copied()
    }

    /// Enter the import `i`. Where a line asks for what the prelude brought unasked under the
    /// same spelling (`import Prim using (Dec)`), that is one import, which from now on counts
    /// as asked for. `data_type_of`: of a constructor, its own data type ([`DataTypeOf`]).
    pub(super) fn enter(
        &mut self,
        i: Import,
        came: Came,
        data_type_of: DataTypeOf<'_>,
        ops: &mut OpIndex,
    ) {
        self.pass(&i);
        let member = Member {
            global: i.global,
            fixity: i.fixity,
            came,
        };
        match self.groups.get_mut(&i.spelling) {
            Some(group) => {
                let unasked = |m: &Member| m.global == i.global && m.came == Came::Unasked;
                match group.members.iter().position(unasked) {
                    Some(at) if came == Came::Asked => group.members[at] = member,
                    _ => group.members.push(member),
                }
                group.settle(&i.spelling, data_type_of, ops);
            }
            None => {
                let members = vec![member];
                let (denotes, fixity) = resolve(&members, data_type_of);
                let group = ImportGroup {
                    members,
                    denotes,
                    fixity,
                };
                if group.denotes_operator() {
                    ops.bind(&i.spelling, Layer::Frame);
                }
                self.groups.insert(i.spelling, group);
            }
        }
    }

    /// Whether what has `name` is not the prelude's: it is the text's `own`, or a line has asked for it.
    pub(super) fn is_asked_for(&self, name: &str, own: bool) -> bool {
        own || self.held_against(name).next().is_some()
    }

    /// From now on the name of `i` passes what `i` says.
    pub(super) fn pass(&mut self, i: &Import) {
        match i.passes.is_empty() {
            true => _ = self.passing.remove(&i.spelling),
            false => _ = (self.passing).insert(i.spelling.clone(), (i.global, i.passes.clone())),
        }
    }

    /// The names that pass levels, in their order.
    pub(super) fn passing(&self) -> Vec<(String, Passes)> {
        Vec::from_iter((self.passing.sorted()).map(|(name, it)| (name.clone(), it.1.clone())))
    }

    /// What `name` passes where it means `g`.
    pub(super) fn passes(&self, name: &str, g: GlobalId) -> Passes {
        let its = self.passing.get(name).filter(|it| it.0 == g);
        its.map_or(Passes::default(), |it| it.1.clone())
    }

    /// If the import `i`, which a line of the file asks for, cannot share its spelling with an
    /// import that is there already: that import, and why. Were `i` let in, the one imported first
    /// would be the one meant, or give the fixity (E172). It is checked against
    /// [`Imports::held_against`].
    pub(super) fn clash(
        &self,
        i: &Import,
        data_type_of: DataTypeOf<'_>,
    ) -> Option<(GlobalId, Clash)> {
        let name = i.spelling.as_str();
        // (of `⟨◌⟩`, or of a name that is no operator's, no fixity is ever read)
        let fixity_matters = is_operator_name(name) && takes_a_fixity(name);
        if fixity_matters
            && let Some(m) = self
                .held_against(name)
                .find(|m| m.global == i.global && m.fixity != i.fixity)
        {
            return Some((m.global, Clash::Fixity(m.fixity)));
        }
        let its = data_type_of(i.global)?;
        self.held_against(name)
            .filter(|m| m.global != i.global)
            .find_map(|m| match data_type_of(m.global)? == its {
                true => Some((m.global, Clash::OneType(its))),
                false if fixity_matters && m.fixity != i.fixity => {
                    Some((m.global, Clash::Fixity(m.fixity)))
                }
                false => None,
            })
    }

    /// The spellings that a line of the file asked for and that denote one global alone, in the order of the spellings.
    pub(super) fn asked_alone(&self) -> Vec<(String, GlobalId)> {
        (self.groups.sorted())
            .filter_map(|(s, grp)| {
                let g = match &grp.denotes {
                    Visible::Global(g) => *g,
                    Visible::Cons(gs) if gs.len() == 1 => gs[0],
                    _ => return None,
                };
                let asked = |m: &Member| m.global == g && m.came == Came::Asked;
                grp.members.iter().any(asked).then(|| (s.clone(), g))
            })
            .collect()
    }

    /// The prelude's operators that no line of the file hides, or asks for under whatever name.
    pub(super) fn unasked_operators(&self) -> Vec<(String, GlobalId)> {
        let members = || self.groups.sorted().flat_map(|(_, grp)| &grp.members);
        let asked = |g| members().any(|m| m.global == g && m.came == Came::Asked);
        (self.groups.sorted_where(|s| is_operator_name(s)))
            .filter_map(|(s, grp)| match grp.members[..] {
                [m] if m.came == Came::Unasked && !asked(m.global) => Some((s.clone(), m.global)),
                _ => None,
            })
            .collect()
    }

    /// The spellings that a line of the file asked for, whatever they denote, in their order.
    pub(super) fn asked(&self) -> impl Iterator<Item = &str> {
        (self.groups.sorted())
            .filter(|(_, grp)| grp.members.iter().any(|m| m.came == Came::Asked))
            .map(|(s, _)| s.as_str())
    }

    /// Every spelling under which something was imported, the prelude's unasked ones too.
    pub(super) fn spellings(&self) -> impl Iterator<Item = &str> {
        self.groups.sorted().map(|(s, _)| s.as_str())
    }

    /// The fixity that the import of `global` under `name` brought, if it brought one.
    pub(super) fn fixity_brought(&self, name: &str, global: GlobalId) -> Option<Fixity> {
        (self.groups.get(name).into_iter().flat_map(|g| &g.members))
            .find_map(|m| m.fixity.filter(|_| m.global == global))
    }

    /// What `name` denotes unqualified by import, if anything was imported under it.
    pub(super) fn denotes(&self, name: &str) -> Option<&Visible> {
        self.groups.get(name).map(|g| &g.denotes)
    }

    /// The imports under `name` that a line's import under that name is checked against: those that were asked for. What the
    /// prelude brought unasked yields to any line, one that asks `Prim` itself too.
    pub(super) fn held_against(&self, name: &str) -> impl Iterator<Item = &Member> + '_ {
        self.members(name).filter(|m| m.came == Came::Asked)
    }

    /// The imports under `name`, in order (none if nothing was imported).
    pub(super) fn members(&self, name: &str) -> impl Iterator<Item = &Member> + '_ {
        self.groups.get(name).into_iter().flat_map(|g| &g.members)
    }

    pub(super) fn fixity(&self, name: &str) -> Option<Fixity> {
        self.groups.get(name).and_then(|g| g.fixity)
    }

    /// How many spellings something was imported under.
    pub(super) fn len(&self) -> usize {
        self.groups.len()
    }

    /// The sum of `measure` over the spellings that something was imported under.
    pub(super) fn sum(&self, measure: impl Fn(&str) -> usize) -> usize {
        self.groups.sum(|k, _| measure(k))
    }

    /// Every spelling that `is_op` accepts whose imports denote one global or a set of constructors
    /// (not an ambiguous set).
    pub(super) fn operators(&self, is_op: impl Fn(&str) -> bool) -> impl Iterator<Item = &str> {
        (self.groups.sorted_where(|k| is_op(k)))
            .filter(|(_, g)| g.denotes_operator())
            .map(|(k, _)| k.as_str())
    }
}

impl ImportGroup {
    fn denotes_operator(&self) -> bool {
        matches!(self.denotes, Visible::Global(_) | Visible::Cons(_))
    }

    /// Its members have changed: what `spelling` denotes is worked out again.
    fn settle(&mut self, spelling: &str, data_type_of: DataTypeOf<'_>, ops: &mut OpIndex) {
        let denoted_one = self.denotes_operator();
        (self.denotes, self.fixity) = resolve(&self.members, data_type_of);
        match (denoted_one, self.denotes_operator()) {
            (false, true) => ops.bind(spelling, Layer::Frame),
            (true, false) => ops.unbind(spelling, Layer::Frame),
            // what it denotes may still have changed (one more constructor)
            _ => ops.touch(),
        }
    }
}

/// How two constructors imported under one spelling clash ([`Imports::clash`]).
pub(super) enum Clash {
    /// both are constructors of this data type, and the expected data type alone tells
    /// constructors of one name apart
    OneType(GlobalId),
    /// the earlier one came with this other fixity, and an operator is read with only one
    Fixity(Option<Fixity>),
}

/// What the imports of one spelling denote, and with which fixity, by the rules on
/// [`ImportGroup`].
fn resolve(members: &[Member], data_type_of: DataTypeOf<'_>) -> (Visible, Option<Fixity>) {
    let mut hits = members.to_vec();
    // (what a line of the header asks for hides what the prelude brought unasked, also where the line asks `Prim` itself)
    if hits.iter().any(|m| m.came == Came::Asked) {
        hits.retain(|m| m.came == Came::Asked);
    }
    let fixity = hits.first().and_then(|m| m.fixity);
    let is_con = |g: &GlobalId| data_type_of(*g).is_some();
    let hits: Vec<GlobalId> = hits.into_iter().map(|m| m.global).collect();
    let denotes = match hits.len() {
        1 if is_con(&hits[0]) => Visible::Cons(hits),
        1 => Visible::Global(hits[0]),
        _ if hits.iter().all(is_con) => Visible::Cons(hits),
        _ => Visible::Ambiguous(hits),
    };
    (denotes, fixity)
}

#[cfg(test)]
mod tests {
    use super::super::{GlobalId, ModuleId, ResKind};
    use super::{
        Fixity, Frame, Frames, Hidden, Hiddens, OpIndex, Pending, Pendings, SHORT, TokIx, Visible,
    };
    use crate::cst::Assoc;

    fn random() -> impl FnMut(usize) -> usize {
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        move |n| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 33) as usize) % n
        }
    }

    const NAMES: [&str; 6] = ["x", "y", "f", "◌+◌", "xs", "n"];

    /// The blocks answer as a plain model of them does (a list of names for each block, asked from the
    /// innermost), under random openings, bindings in the innermost block, closings down to random
    /// depths, and declarations, which a module's body binds in the block around it. A wrong answer would resolve a name to another declaration.
    #[test]
    fn the_blocks_agree_with_a_model_that_asks_each_block() {
        // (a block of the model: whether it is a module's body; its names, each with a number and
        // whether an `open` brought it)
        type Block = (bool, Vec<(&'static str, u32, bool)>);
        let mut rnd = random();
        let (mut frames, mut ops) = (Frames::default(), OpIndex::default());
        let mut model: Vec<Block> = Vec::new();
        let number = |v: &Visible| match v {
            Visible::Global(g) => g.0,
            Visible::Opened(k) => *k,
            _ => unreachable!("nothing else is bound here"),
        };
        for step in 0..20_000_u32 {
            match rnd(8) {
                k if k < 2 || frames.is_empty() => {
                    let module = rnd(3) != 0;
                    let frame = Frame {
                        locals_base: frames.last().map_or(0, |f| f.locals_base) + rnd(2),
                        module: module.then_some(ModuleId(step)),
                        ..Frame::default()
                    };
                    frames.push(frame, &mut ops);
                    model.push((module, Vec::new()));
                }
                2 => {
                    let to = rnd(frames.len() + 1);
                    frames.truncate(to, &mut ops);
                    model.truncate(to);
                }
                4 => {
                    let fixity = Fixity {
                        assoc: Assoc::Left,
                        level: step % 7,
                    };
                    frames.declare_fixity("◌+◌".into(), fixity, TokIx(step), &mut ops);
                }
                _ => {
                    let (name, opened) = (NAMES[rnd(NAMES.len())], rnd(5) == 0);
                    let v = match opened {
                        true => Visible::Opened(step),
                        false => Visible::Global(GlobalId(step)),
                    };
                    let scope = model.iter().rposition(|(module, _)| !module).unwrap_or(0);
                    let at = if opened { model.len() - 1 } else { scope };
                    let top = &mut model[at].1;
                    let fresh = !top.iter().any(|(m, ..)| *m == name);
                    assert_eq!(frames.bind_top(name.into(), v, &mut ops).is_ok(), fresh);
                    if fresh {
                        top.push((name, step, opened));
                    }
                }
            }
            assert_eq!(frames.len(), model.len(), "step {step}");
            let bound = |at: usize, n: &str| {
                (model[at].1.iter().find(|(m, ..)| *m == n)).map(|&(_, k, _)| k)
            };
            for n in NAMES {
                let asked = (0..model.len())
                    .rev()
                    .find_map(|at| Some((at, bound(at, n)?)));
                let answered = frames.innermost(n).map(|it| (it.at, number(&it.it)));
                assert_eq!(answered, asked, "step {step}, name {n}");
                if !model.is_empty() {
                    let from = model.iter().rposition(|(module, _)| !module).unwrap_or(0);
                    let asked: Vec<u32> = (from..model.len())
                        .rev()
                        .filter_map(|at| bound(at, n))
                        .collect();
                    let answered: Vec<u32> = frames.joining(n).map(number).collect();
                    assert_eq!(
                        answered, asked,
                        "step {step}, name {n}: the blocks it joins"
                    );
                }
            }
            assert!(frames.innermost("z").is_none());
            assert_eq!(
                ops.is_part("+", u32::MAX),
                (0..model.len()).any(|at| bound(at, "◌+◌").is_some()),
                "step {step}: the operator index tracks the blocks"
            );
            for level in 0..=frames.last().map_or(0, |f| f.locals_base + 1) {
                let walked = (frames.iter().rev().find(|f| f.locals_base <= level))
                    .and_then(|f| f.fixities.get("◌+◌").map(|(fx, _)| *fx));
                assert_eq!(frames.local_fixity("◌+◌", level), walked, "step {step}");
            }
        }
    }

    /// The hidden names' index lists what comparing a name with every entry finds, in the same order.
    #[test]
    fn the_hidden_names_index_agrees_with_comparing_every_entry() {
        let mut rnd = random();
        let mut hidden = Hiddens::default();
        let whys = [Hidden::OwnWhere, Hidden::SiblingsWhere, Hidden::Fields];
        // (how many times the list grew past SHORT, so that an index is kept, and whether it is past
        // SHORT now)
        let (mut grew_long, mut was_long) = (0, false);
        for step in 0..5000 {
            match rnd(4) {
                0 => hidden.truncate(rnd(hidden.len() + 1)),
                _ => hidden.push(NAMES[rnd(NAMES.len())].to_string(), whys[rnd(whys.len())]),
            }
            for n in NAMES {
                let compared = hidden.iter().filter(|(h, _)| h == n).map(|(_, why)| *why);
                assert!(hidden.whys(n).eq(compared), "step {step}, name {n}");
                let first = hidden.iter().find(|(h, _)| h == n).map(|(_, why)| *why);
                assert!(hidden.why(n) == first, "step {step}, name {n}");
            }
            assert!(hidden.why("z").is_none());
            assert_eq!(hidden.places.kept, hidden.len() > SHORT, "step {step}");
            grew_long += usize::from(hidden.len() > SHORT && !was_long);
            was_long = hidden.len() > SHORT;
        }
        assert!(
            grew_long > 20,
            "the list outgrew SHORT only {grew_long} times"
        );
    }

    /// The members' index lists what comparing a name with every member finds, in the same order,
    /// under random pushes, truncations, and removals from the middle that are put back at the end
    /// (as a `where` block hides its function and shows it again).
    #[test]
    fn the_members_index_agrees_with_comparing_every_member() {
        let mut rnd = random();
        let (mut pending, mut ops) = (Pendings::default(), OpIndex::default());
        let (mut grew_long, mut was_long) = (0, false);
        for step in 0..5000_u32 {
            match rnd(8) {
                0 => pending.truncate(rnd(pending.len() + 1), &mut ops),
                1 => {
                    let odd = rnd(2) as u32;
                    let hidden = pending.remove_if(|p| p.tok.0 % 2 == odd, &mut ops);
                    if rnd(2) == 0 {
                        pending.extend(hidden, &mut ops);
                    }
                }
                _ => pending.push(
                    Pending {
                        name: NAMES[rnd(NAMES.len())].to_string(),
                        tok: TokIx(step),
                        kind: ResKind::Def,
                        frame: 0,
                    },
                    &mut ops,
                ),
            }
            for n in NAMES {
                let compared: Vec<TokIx> =
                    (pending.iter().filter(|p| p.name == n).map(|p| p.tok)).collect();
                let indexed: Vec<TokIx> = pending.named(n).map(|p| p.tok).collect();
                assert_eq!(indexed, compared, "step {step}, name {n}");
                let last = pending.named(n).next_back().map(|p| p.tok);
                assert_eq!(last, compared.last().copied(), "step {step}, name {n}");
            }
            assert!(pending.named("z").next().is_none());
            assert_eq!(pending.places.kept, pending.len() > SHORT, "step {step}");
            grew_long += usize::from(pending.len() > SHORT && !was_long);
            was_long = pending.len() > SHORT;
        }
        assert!(
            grew_long > 20,
            "the group outgrew SHORT only {grew_long} times"
        );
    }
}
