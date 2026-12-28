// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Abstract syntax (spec §3.2): a declaration's terms after scope checking and fixity
//! resolution. Names are resolved — a variable is its binder's id, a global is an entry of the
//! elaborator's table, an operator application is a tree — but nothing is typed yet. Nodes
//! live in an arena per declaration ([`Ast`], indexed by [`TmRef`]); binders keep the token
//! they were written as (its text is the name, its span the binding site); every node keeps
//! the span the elaborator reports errors and hover types at.

use crate::cst::Assoc;
use crate::deep::{
    self,
    Piece::{Field, Tree, Trees},
};
use crate::span::Span;
use crate::token::TokIx;
use antt_terms::level::{Level as KLevel, LevelParam};
use antt_text::copy::LevelBounds;
use std::fmt;

/// An entry of the elaborator's global table (definitions, sorts, constructors, records,
/// fields, `where`-lifted locals): what a non-local name resolves to. The table itself, and the
/// kernel identities behind each entry, belong to the session that admits declarations.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub struct GlobalId(pub u32);

/// Which binder a local variable is bound by. For a binder whose name is written, this is where:
/// a byte offset into the source text it was read from. (A front end that is not antt's parser
/// gives the place of the name in its own text: `crate::names`.) For a binder whose name a front
/// end generated or gave, which stands in no text, it is the name's number among such names of its
/// table. Every binder of a scoped tree has one, and no binder stands in
/// the scope of another that has the same one. A use of a local variable holds nothing else: it
/// means the enclosing binder of that id.
/// (The order is for sorted containers: which of two binders is the inner one is not read off it.)
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub struct BinderId(Id);

#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
enum Id {
    At(u32),
    Given(u32),
    Generated(u32),
    Inserted(u32),
    None,
}

impl BinderId {
    /// The id of a context slot that no variable of the scoped tree refers to.
    pub const NONE: BinderId = BinderId(Id::None);

    /// The binder whose name is written at `at`.
    pub fn at(at: crate::span::Span) -> BinderId {
        BinderId(Id::At(at.start))
    }

    /// The binder whose name is written at byte `offset`.
    pub const fn at_byte(offset: u32) -> BinderId {
        BinderId(Id::At(offset))
    }

    /// The binder whose name is the `n`-th generated name of its table
    /// ([`crate::token::Tokens::binder_id`]).
    pub(crate) const fn generated(n: u32) -> BinderId {
        BinderId(Id::Generated(n))
    }

    /// The binder that antt inserts for a `⦃x⦄` of a signature or a constructor that the text does not name. `n`: its token's number ([`TokIx::is_inserted`]).
    pub(crate) const fn inserted(n: u32) -> BinderId {
        BinderId(Id::Inserted(n))
    }

    pub(crate) fn is_inserted(self) -> bool {
        matches!(self.0, Id::Inserted(_))
    }

    /// The binder of a given name: the `n`-th, from 0, of its table's names that stand in no text
    /// ([`crate::token::Tokens::binder_id`]).
    pub(crate) const fn given(n: u32) -> BinderId {
        BinderId(Id::Given(n))
    }

    /// Where the binder's name is written, if it is written.
    pub fn place(self) -> Option<u32> {
        match self.0 {
            Id::At(byte) => Some(byte),
            Id::Given(_) | Id::Generated(_) | Id::Inserted(_) | Id::None => None,
        }
    }

    /// Whether text can name the binder by its spelling: its name is written, or given.
    pub fn nameable(self) -> bool {
        matches!(self.0, Id::At(_) | Id::Given(_))
    }

    /// Whether a front end generated the binder's name, or antt inserted the binder. No text names such a binder, whatever the
    /// text spells: a generated one is mentioned only through its `Var`.
    pub fn is_generated(self) -> bool {
        matches!(self.0, Id::Generated(_) | Id::Inserted(_))
    }

    /// The binder's number among its table's names that stand in no text (given or generated), if
    /// it has one.
    pub(crate) fn unwritten_number(self) -> Option<u32> {
        match self.0 {
            Id::Given(n) | Id::Generated(n) => Some(n),
            Id::At(_) | Id::Inserted(_) | Id::None => None,
        }
    }

    /// As one number, for [`antt_text::show::Step::Let`].
    pub(crate) fn packed(self) -> u64 {
        let (kind, n) = match self.0 {
            Id::At(n) => (0, n),
            Id::Given(n) => (1, n),
            Id::Generated(n) => (2, n),
            Id::Inserted(_) | Id::None => (3, 0),
        };
        kind << 32 | u64::from(n)
    }

    pub(crate) fn unpacked(it: u64) -> BinderId {
        BinderId(match it >> 32 {
            0 => Id::At(it as u32),
            1 => Id::Given(it as u32),
            2 => Id::Generated(it as u32),
            _ => Id::None,
        })
    }

    /// A number of its own for each id but [`BinderId::NONE`], for a table keyed on ids.
    pub(crate) fn key(self) -> u64 {
        match self.0 {
            Id::At(byte) => u64::from(byte) << 1,
            // (a table numbers given and generated names in one sequence, so `n` tells them apart)
            Id::Given(n) | Id::Generated(n) => u64::from(n) << 1 | 1,
            Id::Inserted(n) => 1 << 40 | u64::from(n),
            Id::None => u64::MAX,
        }
    }
}

/// For a message to whoever built the tree: "named at byte 12 of this text".
impl std::fmt::Display for BinderId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            Id::At(byte) => write!(f, "named at byte {byte} of this text"),
            Id::Given(n) | Id::Generated(n) => write!(
                f,
                "whose name stands in no text (number {n}, counting from 0, among such names of its table)"
            ),
            Id::Inserted(_) | Id::None => f.write_str("that has no name"),
        }
    }
}

/// A node of a declaration's [`Ast`].
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub struct TmRef(pub u32);

/// What one run of a declaration makes of a probe `{! e !}` (spec §4.7; [`Ast::take_probes`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Probed {
    /// the probe as it is written: where a type is synthesized, `e` is part of the text
    Written,
    /// a hole with nothing in it
    Bare,
    /// `e`, as if the brackets were parentheses
    Filled,
}

/// One declaration's term arena.
#[derive(Clone, Debug, Default)]
pub struct Ast {
    nodes: Vec<(Span, Tm)>,
    /// who made which nodes, where a plug-in made some, or antt read some for a plug-in or a host ([`Ast::made`]). (Boxed: few arenas
    /// have any, and an arena is moved about inside its group.)
    made: Option<Box<Runs>>,
    /// What few arenas have, boxed for the same reason as `made`. The scope checker holds arenas by value in frames that recur once for each level of nested
    /// declarations, so each field added to `Ast` makes such nests shallower (docs/elaborator/messages-as-data.md, section 6). A new list that is mostly empty goes in [`Seldom`].
    seldom: Option<Box<Seldom>>,
    /// The arena's number, which the builder that made it gave it ([`crate::build::Builder::group`]: antt's scope checker makes its arenas through a
    /// builder too). No other arena of its entry, and so of its module, has it; 0 only in an arena that holds nothing. With a node's number it
    /// tells the node from every other of the module, whatever their places: a host may build many nodes at one span. Whoever lays
    /// what the elaborator recorded over a print goes by it. It is no part of what the arena says: arenas are compared without it, and no key is made of it.
    tree: u32,
}

impl PartialEq for Ast {
    fn eq(&self, other: &Ast) -> bool {
        let Ast {
            nodes,
            made,
            // (of what `seldom` holds, only `brought` and `level_bounds` are compared)
            seldom: _,
            tree: _,
        } = self;
        (nodes, made, self.brought()) == (&other.nodes, &other.made, other.brought())
            && self.level_bounds() == other.level_bounds()
    }
}

impl Eq for Ast {}

/// [`Ast::seldom`].
#[derive(Clone, Debug, Default)]
struct Seldom {
    /// the nodes that stand for the members of sets ([`Ast::bring`]), in rising order: they stand in no text
    brought: Vec<TmRef>,
    /// The nodes that antt made for what the text means and does not write ([`Ast::made_for_no_text`]), in rising order: what a look-up goes by, the operator of a `do` block, the rest
    /// of a λ after a binder, and the value of an `open` line, built again at each use. Each has the place of the text that it was made for. It is no part of what the arena says: arenas are compared
    /// without it, and no key is made of it.
    unwritten: Vec<TmRef>,
    /// the constructors that are written by their module's whole path inside a block that declares them, in rising order. The text is in the key
    whole_paths: Vec<TmRef>,
    /// [`Ast::with_its_blocks`]: the node that each `do` block stands for, and the place of the whole block. Arenas are compared without it, and no key is made of it
    blocks: Vec<(TmRef, Span)>,
    /// what antt's scope checker noted in the terms that a front end had it read into this arena
    /// (`crate::session::entry::Entry::term`), for the session to tell with the arena's group. Empty in a file's group, which its own scope
    /// checker tells. It is no part of what the arena says: arenas are compared without it, and no key is made of it.
    noted: Vec<crate::scope::PatternRead>,
    /// `noted` of the module telescopes that were grafted in ([`Ast::graft`])
    noted_above: Vec<crate::scope::PatternRead>,
    /// the terms that a front end had antt read into this arena, in rising order. Arenas are compared without it
    guests: Vec<Guest>,
    /// [`Ast::instances`]. Arenas are compared without it, and no key is made of it
    instances: Option<std::sync::Arc<Instances>>,
    /// [`Ast::refused_for_a_form`]
    refused_for_a_form: Option<(crate::scope::ScopeError, Vec<GlobalId>)>,
    /// where probes stood in what a front end dropped, for the note that they were not judged
    probes_dropped: Vec<Span>,
    /// [`Ast::as_built`]
    made_for: Vec<(TmRef, TmRef)>,
    /// [`Ast::instances_told`]
    instances_told: Vec<InstanceTold>,
    /// [`Ast::level_bounds`]
    level_bounds: Vec<(u32, Level)>,
    /// [`crate::session::entry::Built::derives_nothing`]
    derives_nothing: bool,
}

/// Where: a block's place among those around a group, from the outermost, or `u32::MAX` for the group. The instance, what its name passes, and whether it is hidden there.
pub(crate) type InstanceTold = (u32, GlobalId, Passes, bool);

/// What a look-up in an arena's text goes by (spec §4.11a). The session writes it when it takes the group in.
#[derive(Debug)]
pub(crate) struct Instances {
    /// in the parameters of each `module _` block around, outermost first
    pub above_blocks: Vec<InScope>,
    /// everywhere else
    pub here: InScope,
    /// the group declares something `pub`
    pub public: bool,
    /// the group's binders in `⦃ ⦄`, and those of `let instance`
    pub binders: std::sync::Arc<crate::hash::Set<BinderId>>,
}

/// The definitions that are marked `instance`, at one place.
#[derive(Debug)]
pub(crate) struct InScope {
    /// a name for each: the admitted ones in scope, then the group's `where`-bound ones
    pub names: Vec<TmRef>,
    /// those in scope that were not admitted
    pub not_admitted: Vec<TmRef>,
    /// what a look-up there reads
    pub read: crate::records::Read,
}

/// A term that antt read for a front end: its nodes `from..to`, its text, the names that the text has for the variables bound around it, what else is lent to it, and what its
/// scope says of names.
#[derive(Clone, Debug)]
pub(crate) struct Guest {
    pub from: u32,
    to: u32,
    pub at: Span,
    /// the host lists instances for it, and it is not read under them; what is pasted into it may be
    pub instances_aside: bool,
    pub names: std::sync::Arc<[(BinderId, String)]>,
    pub lent: std::sync::Arc<[crate::scope::OpenedHere]>,
    pub told: std::sync::Arc<crate::scope::Told>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Runs(Vec<Made>);

/// The nodes numbered `from..to` were made while `by` was at work.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Made {
    from: u32,
    to: u32,
    by: Maker,
}

/// Who made a run of nodes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Maker {
    /// a plug-in, called for one use of its syntax
    Plugin(std::sync::Arc<ByPlugin>),
    /// antt, which a plug-in or a host asked to read this stretch of the text as a term
    Antt(Span),
}

/// One call of `crate::plugin::Plugin::build`, for the words of a refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ByPlugin {
    /// the use, delimiters included
    pub at: Span,
    /// the export's own name
    pub export: String,
    /// the module that exports it
    pub module: String,
    /// `crate::plugin::Plugin::describe`
    pub plugin: String,
}

impl ByPlugin {
    /// `what` as this plug-in's fault, at the use.
    pub(crate) fn blamed(&self, what: impl std::fmt::Display) -> String {
        format!(
            "the plug-in that builds `{}` {what}: a bug in the plug-in ({}), not in this text",
            self.export, self.plugin
        )
    }
}

impl Ast {
    pub fn push(&mut self, span: Span, tm: Tm) -> TmRef {
        self.nodes.push((span, tm));
        TmRef(self.nodes.len() as u32 - 1)
    }

    pub fn get(&self, r: TmRef) -> &Tm {
        &self.nodes[r.0 as usize].1
    }

    /// Whether `r` is an operator with a place left open.
    pub(crate) fn is_a_section(&self, r: TmRef) -> bool {
        matches!(self.get(r), Tm::OpApp { args, .. } if args.iter().any(Option::is_none))
    }

    pub fn span(&self, r: TmRef) -> Span {
        self.nodes[r.0 as usize].0
    }

    /// The arena's number in its module.
    pub(crate) fn tree(&self) -> u32 {
        self.tree
    }

    /// [`crate::build::Builder::group`] alone calls it.
    pub(crate) fn set_tree(&mut self, tree: u32) {
        self.tree = tree;
    }

    /// Where the probes `{! e !}` of the arena stand, or stood in what a front end dropped.
    pub(crate) fn probes(&self) -> impl Iterator<Item = Span> + '_ {
        let here = self.nodes.iter().filter(|(_, tm)| tm.is_a_probe());
        here.map(|(at, _)| at).chain(self.probes_dropped()).copied()
    }

    pub(crate) fn probes_dropped(&self) -> &[Span] {
        self.seldom.as_ref().map_or(&[], |few| &few.probes_dropped)
    }

    /// Make of each probe `{! e !}` what `how` says of its place ([`Probed`]). `e` in
    /// the probe's place has its own span, unless it is a hole. (What a probe held stays in the arena where nothing refers to it any more. A probe inside
    /// `e` was made before the one around it, so it has been dealt with when `e` is put in that one's place.)
    pub(crate) fn take_probes(&mut self, how: &dyn Fn(Span) -> Probed) {
        for r in 0..self.nodes.len() {
            let (at, Tm::Head(Head::Hole { name, contents })) = &self.nodes[r] else {
                continue;
            };
            let Some(contents) = *contents else { continue };
            self.nodes[r] = match how(*at) {
                Probed::Written => continue,
                Probed::Bare => (
                    *at,
                    Tm::Head(Head::Hole {
                        name: *name,
                        contents: None,
                    }),
                ),
                // (contents that are a hole themselves: one place, so that it is one goal)
                Probed::Filled => match self.nodes[contents.0 as usize].clone() {
                    (_, hole @ Tm::Head(Head::Hole { .. })) => (*at, hole),
                    e => {
                        self.noted_as(contents, TmRef(r as u32));
                        e
                    }
                },
            };
        }
    }

    /// What the arena's lists say of the node `from` they say of `to`, which takes its term.
    fn noted_as(&mut self, from: TmRef, to: TmRef) {
        let innermost = self
            .runs()
            .iter()
            .position(|m| m.from <= from.0 && from.0 < m.to);
        if let Some((k, by @ Maker::Plugin(_))) = innermost.map(|k| (k, self.runs()[k].by.clone()))
        {
            let (from, to) = (to.0, to.0 + 1);
            (self.made.get_or_insert_default().0).insert(k, Made { from, to, by });
        }
        let Some(few) = &mut self.seldom else { return };
        for all in [&mut few.unwritten, &mut few.whole_paths] {
            let find = |r: TmRef| all.binary_search_by_key(&r.0, |it| it.0);
            if let (Ok(_), Err(at)) = (find(from), find(to)) {
                all.insert(at, to);
            }
        }
        let block = few
            .blocks
            .iter()
            .find(|it| it.0 == from)
            .map(|it| (to, it.1));
        few.blocks.extend(block);
    }

    /// The entries of the lists of the arena's tactic calls that are bare names of globals: the name's node, its global, and whether
    /// the entry is marked `←`. `lists`: of a tactic and the number of one of its shapes, for each argument of a call by that
    /// shape, whether it stands at a list's place.
    pub(crate) fn named_in_lists(
        &self,
        lists: &dyn Fn(GlobalId, u32) -> Vec<bool>,
    ) -> Vec<(TmRef, GlobalId, bool)> {
        let mut found = Vec::new();
        for (_, tm) in &self.nodes {
            let Tm::Tactic {
                tactic,
                shape,
                args,
                own,
                ..
            } = tm
            else {
                continue;
            };
            let at_a_list = args.iter().zip(lists(*tactic, *shape));
            for arg in (at_a_list.filter_map(|(arg, list)| list.then_some(arg))).chain(own) {
                let entries = match self.get(*arg) {
                    Tm::Tuple(items) => items.as_slice(),
                    _ => std::slice::from_ref(arg),
                };
                found.extend(entries.iter().filter_map(|e| {
                    // (through a mark; and through a probe `{! S !}`, whose contents may be put in its place later)
                    let (mut name, mut back) = (*e, false);
                    loop {
                        match self.get(name) {
                            Tm::Back(marked) => (name, back) = (*marked, true),
                            Tm::Head(Head::Hole {
                                contents: Some(held),
                                ..
                            }) => name = *held,
                            Tm::Head(Head::Global(g, _)) => return Some((name, *g, back)),
                            _ => return None,
                        }
                    }
                }));
            }
        }
        found
    }

    /// Makes of the node `name`, a set's bare name in a tactic's list, a [`Tm::Brought`] with these members, each as a text names it
    /// and with whether it is marked `←`. The new nodes have the name's place. What refers to `name` goes on doing so.
    pub(crate) fn bring(&mut self, name: TmRef, members: &[(Head, bool)]) {
        let at = self.span(name);
        let by = self.push(at, self.get(name).clone());
        let members = (members.iter())
            .map(|(member, back)| {
                let named = self.push(at, Tm::Head(member.clone()));
                self.seldom_mut().brought.push(named);
                if !back {
                    return named;
                }
                let marked = self.push(at, Tm::Back(named));
                self.seldom_mut().brought.push(marked);
                marked
            })
            .collect();
        self.replace(name, Tm::Brought { by, members });
    }

    /// Whether `r` stands for a member of a set, with its mark or without: it is written in no text, and its place is the set's
    /// name's.
    pub(crate) fn is_brought(&self, r: TmRef) -> bool {
        self.brought().binary_search_by_key(&r.0, |b| b.0).is_ok()
    }

    pub(crate) fn derives_nothing(&self) -> bool {
        (self.seldom.as_deref()).is_some_and(|it| it.derives_nothing)
    }

    pub(crate) fn derive_nothing(&mut self) {
        self.seldom_mut().derives_nothing = true;
    }

    /// `None`: no instance is in scope, and the group marks and binds none.
    pub(crate) fn instances(&self) -> Option<&Instances> {
        self.seldom.as_deref()?.instances.as_deref()
    }

    /// Of a group's first arena: its refusal, unless each `unfold … in` that other modules meet turns out to be one that they need not open; and what those open beyond the line.
    pub(crate) fn refused_for_a_form(&self) -> Option<&(crate::scope::ScopeError, Vec<GlobalId>)> {
        self.seldom.as_deref()?.refused_for_a_form.as_ref()
    }

    pub(crate) fn refuse_for_a_form(&mut self, why: crate::scope::ScopeError, of: Vec<GlobalId>) {
        self.seldom_mut().refused_for_a_form = Some((why, of));
    }

    pub(crate) fn set_instances(&mut self, instances: Instances) {
        self.seldom_mut().instances = Some(std::sync::Arc::new(instances));
    }

    /// The instances that `use` lines which are read after the header have brought or hidden, where each block around the group begins and at the group.
    pub(crate) fn instances_told(&self) -> &[InstanceTold] {
        (self.seldom.as_deref()).map_or(&[], |few| &few.instances_told)
    }

    /// The level parameters that are declared as `h ≥ ℓ`, each by its number, with the bound: those of the blocks around first.
    pub(crate) fn level_bounds(&self) -> &[(u32, Level)] {
        (self.seldom.as_deref()).map_or(&[], |few| &few.level_bounds)
    }

    /// What [`Self::level_bounds`] come to, among `levels` parameters: a parameter in a bound stands with its own bound. `Err`: the number of one whose bound cannot be one.
    pub(crate) fn levels_at_least(&self, levels: usize) -> Result<LevelBounds, u32> {
        let (mut mean, mut all) = (Vec::new(), Vec::new());
        for (k, least) in self.level_bounds() {
            let in_order = (mean.len()..levels).contains(&(*k as usize));
            mean.extend((mean.len() as u32..*k).map(|j| KLevel::param(LevelParam(j), 0)));
            let least = least.as_a_bound(&mean).filter(|_| in_order).ok_or(*k)?;
            mean.push(KLevel::param(LevelParam(*k), 0).max(&least));
            all.push((LevelParam(*k), least));
        }
        Ok(all.into())
    }

    pub(crate) fn bound_level(&mut self, k: u32, least: Level) {
        self.seldom_mut().level_bounds.push((k, least));
    }

    pub(crate) fn set_instances_told(&mut self, told: Vec<InstanceTold>) {
        if !told.is_empty() || !self.instances_told().is_empty() {
            self.seldom_mut().instances_told = told;
        }
    }

    /// [`Seldom::brought`].
    fn brought(&self) -> &[TmRef] {
        self.seldom.as_deref().map_or(&[], |few| &few.brought)
    }

    /// Notes that the nodes from number `from` on are a [`Guest`]'s.
    pub(crate) fn read_for_a_host(
        &mut self,
        (from, at, instances_aside): (u32, Span, bool),
        names: Vec<(BinderId, String)>,
        (lent, told): (
            Vec<crate::scope::OpenedHere>,
            std::sync::Arc<crate::scope::Told>,
        ),
    ) {
        let (to, names, lent) = (self.nodes.len() as u32, names.into(), lent.into());
        let guest = Guest {
            from,
            to,
            at,
            instances_aside,
            names,
            lent,
            told,
        };
        self.seldom_mut().guests.push(guest);
    }

    /// The [`Guest`] that `r` is a node of.
    pub(crate) fn guest(&self, r: TmRef) -> Option<&Guest> {
        let all = &self.seldom.as_deref()?.guests;
        (all.get(all.partition_point(|g| g.to <= r.0))).filter(|g| g.from <= r.0)
    }

    pub(crate) fn guests(&self) -> &[Guest] {
        self.seldom.as_deref().map_or(&[], |few| &few.guests)
    }

    /// The lists, to add to. (Whoever has nothing to add does not ask: the box is made here.)
    fn seldom_mut(&mut self) -> &mut Seldom {
        self.seldom.get_or_insert_default()
    }

    /// Notes that the nodes from number `from` on were made for what the text means and does not write.
    pub(crate) fn made_for_no_text(&mut self, from: usize) {
        let to = self.nodes.len();
        if from >= to {
            return;
        }
        let unwritten = &mut self.seldom_mut().unwritten;
        // (a run of such nodes may hold another, which has been noted already: an opened operator that stands for a `do` block's)
        unwritten.truncate(unwritten.partition_point(|r| (r.0 as usize) < from));
        unwritten.extend((from..to).map(|r| TmRef(r as u32)));
    }

    /// Notes that the constructor `r` is meant as other modules see it, as [`Head::FromOutside`] means an item.
    pub(crate) fn meant_from_outside(&mut self, r: TmRef) {
        self.seldom_mut().whole_paths.push(r);
    }

    pub(crate) fn is_meant_from_outside(&self, r: TmRef) -> bool {
        let all = self
            .seldom
            .as_deref()
            .map_or(&[][..], |few| &few.whole_paths);
        all.binary_search_by_key(&r.0, |it| it.0).is_ok()
    }

    /// Notes that `r` is what the `do` block at `at` stands for.
    pub(crate) fn stands_for_a_block(&mut self, r: TmRef, at: Span) {
        self.seldom_mut().blocks.push((r, at));
    }

    /// The place of `r`, with each `do` block in it whole: what a block stands for has the place of its first statement alone.
    pub(crate) fn with_its_blocks(&self, r: TmRef) -> Span {
        let blocks = self.seldom.as_deref().map_or(&[][..], |few| &few.blocks);
        let (mut todo, mut seen) = (vec![r], crate::hash::Set::new());
        while let Some(part) = todo.pop().filter(|_| !blocks.is_empty()) {
            if seen.insert(part) {
                self.children(part, &mut todo);
            }
        }
        let within = blocks.iter().filter(|(block, _)| seen.contains(block));
        within.fold(self.span(r), |all, (_, at)| all.join(*at))
    }

    /// `at`, with each `do` block whole that begins in it.
    pub(crate) fn with_the_blocks_begun_at(&self, at: Span) -> Span {
        let blocks = self.seldom.as_deref().map_or(&[][..], |few| &few.blocks);
        let begun = blocks
            .iter()
            .filter(|(_, it)| (at.start..at.end).contains(&it.start));
        begun.fold(at, |all, (_, it)| all.join(*it))
    }

    /// Whether what stands at the place of `r` is no text of `r`: antt made the node for what no text writes, it stands for a member of a set, or a plug-in
    /// made it.
    pub(crate) fn stands_in_no_text(&self, r: TmRef) -> bool {
        // (of the runs that hold a node the first noted is the innermost)
        let innermost = self.runs().iter().find(|m| m.from <= r.0 && r.0 < m.to);
        let unwritten = self.seldom.as_deref().map_or(&[][..], |few| &few.unwritten);
        unwritten.binary_search_by_key(&r.0, |u| u.0).is_ok()
            || self.is_brought(r)
            || innermost.is_some_and(|m| matches!(m.by, Maker::Plugin(_)))
    }

    /// For each node its [`antt_tree::syntax::Marks`], as far as the arena's lists say them, and `rest` on those that antt made. Empty: none has any.
    pub(crate) fn marks(&self, rest: u8) -> Vec<u8> {
        use antt_tree::syntax::Marks;
        if self.made.is_none() && self.seldom.is_none() {
            return Vec::new();
        }
        let mut all = vec![0; self.nodes.len()];
        for (mark, by) in all.iter_mut().zip(self.makers()) {
            *mark |= Marks::UNWRITTEN * u8::from(by.is_some());
        }
        let Some(few) = &self.seldom else { return all };
        (few.unwritten.iter()).for_each(|r| all[r.0 as usize] |= Marks::UNWRITTEN | rest);
        (few.brought.iter()).for_each(|r| all[r.0 as usize] |= Marks::UNWRITTEN | Marks::BROUGHT);
        for guest in &few.guests {
            let nodes = &mut all[guest.from as usize..guest.to as usize];
            nodes.iter_mut().for_each(|mark| *mark |= Marks::GUEST);
        }
        all
    }

    /// The binders and the body of `r`, if it is the rest of a λ: each binder, or group with one type, has a node ([`crate::build::Group::lam`]).
    /// With `or_nested`, a λ that was written by itself counts too, but for the whole of a guest, which is its last node.
    pub(crate) fn rest_of_a_lambda(
        &self,
        r: TmRef,
        or_nested: bool,
    ) -> Option<(&[LamBinder], TmRef)> {
        let Tm::Lam(binders, body) = self.get(r) else {
            return None;
        };
        let unwritten = self.seldom.as_deref().map_or(&[][..], |few| &few.unwritten);
        let counts = match or_nested {
            true => self.guest(r).is_none_or(|it| r.0 + 1 != it.to),
            false => unwritten.binary_search_by_key(&r.0, |u| u.0).is_ok(),
        };
        counts.then_some((binders, *body))
    }

    /// `binders` with those of the rest of their λ, and its body.
    pub(crate) fn whole_lambda(
        &self,
        binders: &[LamBinder],
        mut body: TmRef,
        or_nested: bool,
    ) -> (Vec<LamBinder>, TmRef) {
        let mut all = binders.to_vec();
        while let Some((more, under)) = self.rest_of_a_lambda(body, or_nested) {
            all.extend_from_slice(more);
            body = under;
        }
        (all, body)
    }

    /// Whether `r` is the use of a field that an `open` brought: a projection from a value that the scope checker put in, or an operator that is one.
    pub(crate) fn is_an_opened_field(&self, r: TmRef) -> bool {
        let unwritten = self.seldom.as_deref().map_or(&[][..], |few| &few.unwritten);
        match self.get(r) {
            Tm::Proj(of, _) => unwritten.binary_search_by_key(&of.0, |u| u.0).is_ok(),
            Tm::OpApp { op, .. } => matches!(op, Head::ProjOf { .. }),
            _ => false,
        }
    }

    /// Overwrite node `r`'s term, keeping its span: for a pass that must hand out a node before
    /// its contents are complete (mixfix resolution assembles `×` chains after its climb).
    pub(crate) fn replace(&mut self, r: TmRef, tm: Tm) {
        self.nodes[r.0 as usize].1 = tm;
    }

    /// The cofibration that node `r` holds, taken out of it.
    pub(crate) fn take_cof(&mut self, r: TmRef) -> Option<Cof> {
        match &mut self.nodes[r.0 as usize].1 {
            Tm::Cof(c) => Some(std::mem::replace(c, Cof::Eq(Dim::Zero, Dim::Zero))),
            _ => None,
        }
    }

    /// Writes out the levels that names pass: `f` becomes `f {σ, _}`, and an operator's application a call. `own`: how many levels of its own the item has behind those, or `None` if it takes none of them.
    /// For a derived name `own` and `stay` are asked of its data type. Left as they are: a name that passes terms, a section, a bare name among a tactic's arguments, which may be no term there, and the names that `stay`.
    pub(crate) fn write_out_what_names_pass(
        &mut self,
        own: &dyn Fn(GlobalId, &Passes) -> Option<usize>,
        stay: &dyn Fn(TmRef, GlobalId, &Passes) -> bool,
    ) {
        if !self.a_name_passes() {
            return;
        }
        let entries = self.among_the_arguments_of_tactics();
        let mut written: crate::hash::Map<TmRef, TmRef> = Default::default();
        for (at, (_, tm)) in (0..).map(TmRef).zip(&self.nodes) {
            if let Tm::App(f, Arg::Levels(_)) = tm {
                written.insert(*f, at);
            }
        }
        for at in (0..self.nodes.len() as u32).map(TmRef) {
            let (span, tm) = self.nodes[at.0 as usize].clone();
            let (g, passes, operands, derived) = match tm {
                Tm::Head(_) if entries.contains(&at) => continue,
                Tm::Head(Head::Global(g, passes)) => (g, passes, None, None),
                Tm::Head(Head::Derived(mut it)) => {
                    (it.sort, std::mem::take(&mut it.passes), None, Some(it))
                }
                Tm::OpApp {
                    op: Head::Global(g, passes),
                    args,
                    ..
                } if !args.contains(&None) => (g, passes, Some(args), None),
                _ => continue,
            };
            let passed = passes.levels().iter().flatten().map(Level::of_the_kernels);
            let mut levels = Vec::from_iter(passed);
            if levels.is_empty() || stay(at, g, &passes) {
                continue;
            }
            let more = derived
                .as_ref()
                .is_some_and(|it| it.which.has_a_level_more());
            let own = own(g, &passes).map(|own| own + usize::from(more));
            let head = Tm::Head(derived.map_or(Head::global(g), Head::Derived));
            if let (None, Some(call)) = (&operands, written.get(&at)) {
                if let (Some(_), Tm::App(_, Arg::Levels(its))) =
                    (own, &mut self.nodes[call.0 as usize].1)
                {
                    its.splice(..0, levels);
                }
                self.replace(at, head);
                continue;
            }
            let from = self.nodes.len();
            let mut call = match own {
                Some(own) => {
                    levels.extend(std::iter::repeat_n(Level::Blank, own));
                    Tm::App(self.push(span, head), Arg::Levels(levels))
                }
                None => head,
            };
            for operand in operands.into_iter().flatten().flatten() {
                call = Tm::App(self.push(span, call), Arg::Explicit(operand));
            }
            self.replace(at, call);
            let made = (from..self.nodes.len()).map(|new| (TmRef(new as u32), at));
            self.seldom_mut().made_for.extend(made);
        }
    }

    pub(crate) fn a_name_passes(&self) -> bool {
        self.terms().any(|t| match t {
            Tm::Head(h) | Tm::OpApp { op: h, .. } => h.passes().is_some_and(|it| !it.is_empty()),
            _ => false,
        })
    }

    /// The arguments of tactics' calls, and the parts of the lists among them.
    pub(crate) fn among_the_arguments_of_tactics(&self) -> crate::hash::Set<TmRef> {
        let mut entries = crate::hash::Set::new();
        let calls = self.terms().filter_map(|t| match t {
            Tm::Tactic { args, .. } => Some(args),
            _ => None,
        });
        let mut todo = Vec::from_iter(calls.flatten().copied());
        while let Some(arg) = todo.pop() {
            entries.insert(arg);
            match self.get(arg) {
                Tm::Tuple(items) => todo.extend(items),
                Tm::Back(it)
                | Tm::Head(Head::Hole {
                    contents: Some(it), ..
                }) => todo.push(*it),
                _ => {}
            }
        }
        entries
    }

    /// The node for which [`Self::write_out_what_names_pass`] made `t`, or `t`.
    pub(crate) fn as_built(&self, t: TmRef) -> TmRef {
        let made = self.seldom.as_deref().map_or(&[][..], |few| &few.made_for);
        (made.binary_search_by_key(&t.0, |it| it.0.0)).map_or(t, |at| made[at].1)
    }

    /// The pattern a transient `PatTuple` node holds, MOVED out of it (an empty tuple, which no
    /// text can write, is left): the read-back consumes each such node once; moved, not copied, so
    /// that a tuple pattern costs its size and not the square of its nesting depth. `None` for any
    /// other node.
    pub(crate) fn take_tuple_pattern(&mut self, r: TmRef) -> Option<Pat> {
        match &mut self.nodes[r.0 as usize].1 {
            Tm::PatTuple(ps) => {
                assert!(
                    !ps.is_empty(),
                    "a tuple pattern was taken out of the syntax tree a second time"
                );
                Some(Pat::Tuple(std::mem::take(ps)))
            }
            _ => None,
        }
    }

    /// The pattern a transient `PatNest` node (`{x = p}`'s `p`, or a record's pattern) holds, moved out as a tuple's is.
    pub(crate) fn take_nested_pattern(&mut self, r: TmRef) -> Option<Pat> {
        match &mut self.nodes[r.0 as usize].1 {
            Tm::PatNest(p) => {
                assert!(
                    !matches!(p, Pat::Tuple(ps) if ps.is_empty()),
                    "a nested pattern was taken out of the syntax tree a second time"
                );
                Some(std::mem::replace(p, Pat::Tuple(Vec::new())))
            }
            _ => None,
        }
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Whether a node of this arena, reachable or not, names the variable `id`. (A `where` block has an arena of its own.)
    pub(crate) fn names_the_variable(&self, id: BinderId) -> bool {
        (self.nodes.iter()).any(|(_, node)| match node {
            Tm::Head(Head::Local(x))
            | Tm::OpApp {
                op: Head::Local(x), ..
            } => *x == id,
            _ => false,
        })
    }

    /// The terms of all its nodes, reachable or not.
    pub(crate) fn terms(&self) -> impl Iterator<Item = &Tm> {
        self.nodes.iter().map(|(_, tm)| tm)
    }

    /// [`Self::terms`], to be changed in place.
    pub(crate) fn terms_mut(&mut self) -> impl Iterator<Item = &mut Tm> {
        self.nodes.iter_mut().map(|(_, tm)| tm)
    }

    /// Note that the nodes from number `from` on were made while `by` was at work. The calls nest,
    /// and each is noted as it returns: so of the runs that hold a node the first noted is the
    /// innermost.
    pub(crate) fn made(&mut self, from: u32, by: Maker) {
        let to = self.nodes.len() as u32;
        if from < to {
            let runs = self.made.get_or_insert_default();
            runs.0.push(Made { from, to, by });
        }
    }

    fn runs(&self) -> &[Made] {
        self.made.as_ref().map_or(&[], |runs| &runs.0)
    }

    /// The calls of plug-ins that made nodes here.
    pub(crate) fn plugins(&self) -> impl Iterator<Item = &std::sync::Arc<ByPlugin>> {
        self.runs().iter().filter_map(|m| match &m.by {
            Maker::Plugin(by) => Some(by),
            Maker::Antt(_) => None,
        })
    }

    /// For each node, the plug-in that made it, if one did. Empty if no run of nodes is noted.
    pub(crate) fn makers(&self) -> Vec<Option<&std::sync::Arc<ByPlugin>>> {
        if self.made.is_none() {
            return Vec::new();
        }
        let mut of = vec![None; self.nodes.len()];
        // (outermost first, so that what lies inside overwrites it)
        for m in self.runs().iter().rev() {
            of[m.from as usize..m.to as usize].fill(match &m.by {
                Maker::Plugin(by) => Some(by),
                Maker::Antt(_) => None,
            });
        }
        of
    }

    /// For each node that antt read from a stretch of the text for a plug-in or a host, that stretch. Empty if no run of nodes is noted.
    pub(crate) fn read_by_antt(&self) -> Vec<Option<Span>> {
        if self.made.is_none() {
            return Vec::new();
        }
        let mut from = vec![None; self.nodes.len()];
        // (outermost first, as above)
        for m in self.runs().iter().rev() {
            from[m.from as usize..m.to as usize].fill(match &m.by {
                Maker::Plugin(_) => None,
                Maker::Antt(at) => Some(*at),
            });
        }
        from
    }

    /// Keeps `said`, which the scope checker noted in a term that it has just read into this arena for a front end.
    pub(crate) fn note(&mut self, said: Vec<crate::scope::PatternRead>) {
        if !said.is_empty() {
            self.seldom_mut().noted.extend(said);
        }
    }

    /// What was noted in the terms read into this arena, and in those of the module telescopes that were grafted into it.
    pub(crate) fn noted(&self) -> (&[crate::scope::PatternRead], &[crate::scope::PatternRead]) {
        (self.seldom.as_deref()).map_or((&[], &[]), |few| (&few.noted, &few.noted_above))
    }

    /// The direct subterms of node `t`, pushed onto `kids`; pattern nodes and `{ℓ̄}` level-argument
    /// lists contribute none. A reference that equals the one before it is pushed once (the type of a group `(x y : A)`), so that a walk does not double at each nested group.
    pub(crate) fn children(&self, t: TmRef, kids: &mut Vec<TmRef>) {
        let mut last = None;
        self.get(t).for_each_ref(&mut |r| {
            if last.replace(r) != Some(r) {
                kids.push(r);
            }
        });
    }

    /// Whether one of the binders with which the type `t` begins is implicit.
    pub(crate) fn binds_an_implicit(&self, mut t: TmRef) -> bool {
        while let Tm::Pi(binders, rest) = self.get(t) {
            if binders.iter().any(|b| b.kind.is_implicit()) {
                return true;
            }
            t = *rest;
        }
        false
    }

    /// Append a copy of every node of `other`, its internal references shifted to their new
    /// positions; returns the shift, to apply to any reference into `other` held outside it. (A
    /// module telescope scoped once at its header is grafted into each group's arena this way.)
    pub(crate) fn graft(&mut self, other: &Ast) -> u32 {
        let shift = self.nodes.len() as u32;
        assert!(
            other.nodes.len() < (u32::MAX - shift) as usize,
            "a short tree"
        );
        for (span, tm) in &other.nodes {
            let mut tm = tm.clone();
            tm.map_refs(&mut |r| r.0 += shift);
            self.nodes.push((*span, tm));
        }
        for m in other.runs() {
            (self.made.get_or_insert_default().0).push(Made {
                from: m.from + shift,
                to: m.to + shift,
                by: m.by.clone(),
            });
        }
        if let Some(theirs) = &other.seldom {
            let mine = self.seldom_mut();
            (mine.unwritten).extend(theirs.unwritten.iter().map(|r| TmRef(r.0 + shift)));
            (mine.whole_paths).extend(theirs.whole_paths.iter().map(|r| TmRef(r.0 + shift)));
            (mine.blocks).extend(
                theirs
                    .blocks
                    .iter()
                    .map(|(r, at)| (TmRef(r.0 + shift), *at)),
            );
            (mine.noted_above).extend(theirs.noted_above.iter().chain(&theirs.noted).cloned());
            (mine.level_bounds).extend(theirs.level_bounds.iter().cloned());
            mine.guests.extend(theirs.guests.iter().map(|g| Guest {
                from: g.from + shift,
                to: g.to + shift,
                ..g.clone()
            }));
        }
        shift
    }

    /// Every node below `roots` that names, as a head or as an applied operator (a section
    /// included), a pending sibling declared by one of `toks`: the node's span (an operator's first
    /// name part) and that token, each node once, in no particular order. Only nodes below `roots`
    /// are visited (not a group's module-telescope copies); constructors in patterns are not nodes.
    pub(crate) fn mentions(&self, roots: &[TmRef], toks: &[TokIx]) -> Vec<(Span, TokIx)> {
        let mut out = Vec::new();
        let mut stack: Vec<TmRef> = roots.to_vec();
        let mut kids = Vec::new();
        // (a term shared between two places is walked once: a chain of terms each used twice by
        // the next would otherwise cost two to the power of its length)
        let mut seen = vec![false; self.nodes.len()];
        while let Some(r) = stack.pop() {
            if std::mem::replace(&mut seen[r.0 as usize], true) {
                continue;
            }
            match self.get(r) {
                Tm::Head(Head::Sibling(t)) if toks.contains(t) => out.push((self.span(r), *t)),
                // (located at the operator's first name part as written, not the whole application)
                Tm::OpApp {
                    op: Head::Sibling(t),
                    parts,
                    ..
                } if toks.contains(t) => {
                    out.push((parts.first().copied().unwrap_or_else(|| self.span(r)), *t))
                }
                _ => {}
            }
            kids.clear();
            self.children(r, &mut kids);
            stack.extend(kids.iter().copied());
        }
        out
    }

    /// Every node below `roots` that names a global as a head or as an applied operator (a section included), a constructor too: the node's span (an operator's first
    /// name part), the global, and what the `unfold … in`s around the node name. In no particular order. A node that stands in two places counts once, with the `unfold … in`s of
    /// the first place met. A node that a plug-in made is passed over, and what antt read for the plug-in below it is not: that is the author's text.
    pub(crate) fn definitions_named(
        &self,
        roots: &[TmRef],
    ) -> Vec<(Span, GlobalId, Vec<GlobalId>)> {
        let makers = self.makers();
        let by_a_plugin = |r: TmRef| makers.get(r.0 as usize).is_some_and(Option::is_some);
        let mut out = Vec::new();
        let mut stack: Vec<(TmRef, Vec<GlobalId>)> =
            roots.iter().map(|r| (*r, Vec::new())).collect();
        let mut kids = Vec::new();
        let mut seen = vec![false; self.nodes.len()];
        while let Some((r, mut unfolded)) = stack.pop() {
            if std::mem::replace(&mut seen[r.0 as usize], true) {
                continue;
            }
            // (A constructor's name stands for every constructor of that spelling in scope, and the elaborator picks one by the type. Where there is one, it is that.
            // Where there are several, none is told here. A definition that antt derives for a data type is told as the type.)
            let named = |head: &Head| match head {
                Head::Global(g, _) | Head::FromOutside(g) => Some(*g),
                Head::Con(of_the_spelling) => match &of_the_spelling[..] {
                    [only] => Some(*only),
                    _ => None,
                },
                Head::Derived(it) => Some(it.sort),
                _ => None,
            };
            // (and the definitions that list what the name passes)
            fn lines(head: &Head) -> impl Iterator<Item = GlobalId> {
                (head.passes().into_iter()).flat_map(|it| it.rows().map(GlobalId))
            }
            match self.get(r) {
                Tm::Head(head) if !by_a_plugin(r) => {
                    for g in named(head).into_iter().chain(lines(head)) {
                        out.push((self.span(r), g, unfolded.clone()));
                    }
                }
                Tm::OpApp { op, parts, .. } if !by_a_plugin(r) => {
                    for g in named(op).into_iter().chain(lines(op)) {
                        let at = parts.first().copied().unwrap_or_else(|| self.span(r));
                        out.push((at, g, unfolded.clone()));
                    }
                }
                Tm::Unfold(named, _) if !by_a_plugin(r) => {
                    unfolded.extend(named.iter().map(|(_, g)| *g));
                }
                _ => {}
            }
            kids.clear();
            self.children(r, &mut kids);
            stack.extend(kids.iter().map(|k| (*k, unfolded.clone())));
        }
        out
    }

    /// Every name that an `unfold … in` below `roots` opens, with its place, in no particular order. A node that a plug-in made is passed over.
    pub(crate) fn unfolded_below(&self, roots: &[TmRef]) -> Vec<(Span, GlobalId)> {
        let makers = self.makers();
        let by_a_plugin = |r: TmRef| makers.get(r.0 as usize).is_some_and(Option::is_some);
        let (mut out, mut stack, mut kids) = (Vec::new(), roots.to_vec(), Vec::new());
        let mut seen = vec![false; self.nodes.len()];
        while let Some(r) = stack.pop() {
            if std::mem::replace(&mut seen[r.0 as usize], true) {
                continue;
            }
            if let Tm::Unfold(named, _) = self.get(r)
                && !by_a_plugin(r)
            {
                out.extend(named.iter().copied());
            }
            kids.clear();
            self.children(r, &mut kids);
            stack.extend(kids.iter().copied());
        }
        out
    }

    /// Whether a hole stands anywhere in the arena.
    pub(crate) fn has_a_hole(&self) -> bool {
        (self.nodes.iter()).any(|it| matches!(it.1, Tm::Head(Head::Hole { .. })))
    }

    /// A copy of the nodes before `len`.
    pub(crate) fn up_to(&self, len: usize) -> Ast {
        let mut copy = Ast {
            nodes: self.nodes[..len].to_vec(),
            made: self.made.clone(),
            seldom: self.seldom.clone(),
            tree: self.tree,
        };
        copy.truncate(len);
        copy
    }

    /// Whether `roots` reach each node.
    pub(crate) fn reached_from(&self, mut roots: Vec<TmRef>) -> Vec<bool> {
        let mut reached = vec![false; self.nodes.len()];
        while let Some(r) = roots.pop() {
            if !std::mem::replace(&mut reached[r.0 as usize], true) {
                self.children(r, &mut roots);
            }
        }
        reached
    }

    /// Replaces by `𝕀`, which refers to nothing, each node that a front end made, or had antt read, and then dropped. A group's key goes by what `roots` reach, and some passes go over the whole arena.
    /// `built`: a front end made all of the arena.
    pub(crate) fn forget_what_was_dropped(&mut self, roots: Vec<TmRef>, built: bool) {
        if !built && self.made.is_none() {
            return;
        }
        let (reached, all) = (self.reached_from(roots), 0..self.nodes.len() as u32);
        let runs = self.runs().iter().map(|m| m.from..m.to);
        let foreign: Vec<_> = if built { vec![all] } else { runs.collect() };
        for r in foreign.into_iter().flatten().map(|r| r as usize) {
            if !reached[r] && std::mem::replace(&mut self.nodes[r].1, Tm::I).is_a_probe() {
                let at = self.nodes[r].0;
                self.seldom_mut().probes_dropped.push(at);
            }
        }
    }

    /// Drop the nodes from `len` on (nothing may refer to them).
    pub fn truncate(&mut self, len: usize) {
        self.nodes.truncate(len);
        if let Some(runs) = &mut self.made {
            runs.0.retain_mut(|m| {
                m.to = m.to.min(len as u32);
                m.from < m.to
            });
        }
        if let Some(few) = &mut self.seldom {
            few.brought.retain(|b| (b.0 as usize) < len);
            few.unwritten.retain(|u| (u.0 as usize) < len);
            few.whole_paths.retain(|it| (it.0 as usize) < len);
            few.blocks.retain(|(b, _)| (b.0 as usize) < len);
            few.guests.retain(|g| g.to as usize <= len);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Head {
    /// a Π/λ/let/pattern/interval/cofibration-bound variable
    Local(BinderId),
    /// a definition, sort, record or projection function (applied to parameters by ordinary
    /// application), and what the `use` line that brought its name passes to it
    Global(GlobalId, Passes),
    /// a definition, sort, record or projection function that a `module _` block around this place declares, written by its module's whole path, `lib.Own.f`: it is meant as
    /// other modules see it. [`Head::Global`] stands for the item at the blocks' own variables; this takes the blocks' level parameters
    /// and parameters as arguments
    FromOutside(GlobalId),
    /// an overloaded constructor name: every constructor so named in scope; elaboration picks
    /// by the type checked against (spec §4.5)
    Con(Vec<GlobalId>),
    /// a member of the group being scoped that the kernel has not admitted yet, by the token
    /// that declares it: the function itself inside its own clauses (a structural call or an
    /// error, matches §11.9), a sibling of a `mutual` block, a data sort or an earlier constructor inside
    /// the declaration's constructor types
    Sibling(TokIx),
    /// a function of an enclosing clause's `where` block, by the token of its signature's name:
    /// the elaborator lifts it to a global over the clause's pattern variables and applies it to
    /// them (spec §4.12)
    Where(TokIx),
    /// `?` / `?name` / `{! e !}`: the hole's name if written and its candidate contents if given
    Hole {
        name: Option<TokIx>,
        contents: Option<TmRef>,
    },
    /// `_`
    Placeholder,
    /// `Y.NoConfusion`, `Y.no_confusion`, `Y.diag`, `Y.ap_c`, `Y.tail_c_d`, `Y.Below`, `Y.below`,
    /// `Y.rec_below`, `Y.set_by_fields`, `Y.discrete_by_fields` — a definition the elaborator derives
    /// for data sort `Y` (spec §6.7, Appendix B): resolved by the sort; whether it exists for
    /// that sort (none for a HIT, no `by_fields` for an indexed family) is for elaboration to say
    Derived(Box<DerivedFor>),
    /// TRANSIENT, mixfix resolution only: the `k`-th name an `open` of this file brought in, met
    /// as an operator. The scope checker rewrites it into [`Head::ProjOf`] before the sequence is
    /// returned (scope/ops.rs `resolve_seq`), so the elaborator never sees it.
    Opened { k: u32 },
    /// an opened name heading an operator application: the field `.f` (by the token that names
    /// it in the `open`'s list) projected from the opened value `of`, rebuilt at this use —
    /// elaborated exactly as the postfix projection `of.f` is
    ProjOf { of: TmRef, field: TokIx },
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DerivedFor {
    pub sort: GlobalId,
    pub which: Derived,
    /// A `module _` block around this place declares the sort, and the name is written with the module's whole path, `lib.Own.Y.no_confusion`: it is meant as [`Head::FromOutside`] means an item.
    pub from_outside: bool,
    /// what the sort's name passes
    pub passes: Passes,
}

impl Head {
    /// What the name passes, if it is a global's or a derived definition's.
    pub fn passes(&self) -> Option<&Passes> {
        match self {
            Head::Global(_, passes) => Some(passes),
            Head::Derived(it) => Some(&it.passes),
            _ => None,
        }
    }

    /// The item with nothing from a `use` line.
    pub fn global(g: GlobalId) -> Head {
        Head::Global(g, Passes::default())
    }
}

pub use antt_text::show::Passes;

/// `passes`, with each parameter that its first levels name joined with its bound, as a text's line has it.
pub(crate) fn over_bounds(passes: &Passes, bounds: &LevelBounds) -> Passes {
    use antt_text::{copy::own_level, show::Step};
    // (one that is too large stays so, for the use to refuse)
    let one = |l: &KLevel| {
        let up = |&(p, n): &(LevelParam, u64)| own_level(bounds, p.0).plus(u32::try_from(n).ok()?);
        (l.summands().1.iter().filter_map(up)).fold(l.clone(), |l, it| l.max(&it))
    };
    let joined = |steps: &[Step]| match steps {
        [Step::Levels(first), rest @ ..] => {
            let first = Step::Levels(first.iter().map(|l| l.as_ref().map(one)).collect());
            [&[first], rest].concat()
        }
        _ => steps.to_vec(),
    };
    if bounds.is_empty() {
        return passes.clone();
    }
    let all = Passes::by(joined(passes.steps()));
    match passes.fewest().len() < passes.steps().len() {
        true => all.by_way_of(&joined(passes.fewest())),
        false => all,
    }
}

// A larger `Head` costs memory and nesting depth: `Tm::OpApp`, the largest node, holds one, and the scope checker's recursion keeps nodes on the stack.
// rustc keeps `Head`'s tag in spare values of `Head::Con`'s vector, which leaves 16 bytes for each other variant. `Global` and `Hole` use
// all 16; one byte more makes `Head` 32 bytes and each node 8 larger.
const _: () = assert!(std::mem::size_of::<Head>() == 24);

/// Which of a sort's derived definitions a [`Head::Derived`] names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Derived {
    NoConfusion,
    NoConfusionFn,
    Diag,
    /// `Y.Below`, the course-of-values memo type
    BelowTy,
    /// `Y.below`
    Below,
    /// `Y.rec_below` — recursion through the memo (GMM's `rec`; named apart from a primitive
    /// eliminator's usual `rec`)
    RecBelow,
    /// `Y.set_by_fields`
    IsSet,
    /// `Y.discrete_by_fields`
    Discrete,
    /// `ap_c` for the constructor this global is
    Ap(GlobalId),
    /// `tail_c_d`: constructor `c`'s field tail after its dependent position `d`, moved into the
    /// scrutinee side's types (§6.7)
    Tail(GlobalId, u32),
}

impl Derived {
    /// Whether it has one more level parameter than its data type.
    pub(crate) fn has_a_level_more(self) -> bool {
        use Derived::*;
        match self {
            NoConfusion | NoConfusionFn | Diag | BelowTy | Below | RecBelow => true,
            IsSet | Discrete | Ap(_) | Tail(..) => false,
        }
    }

    /// The name that a text writes for it behind its data type. `name_of` gives a constructor's name, and `taken` says whether the type has a constructor of a name
    /// ([`crate::names::given_way`]).
    pub(crate) fn written(
        self,
        name_of: impl Fn(GlobalId) -> String,
        taken: impl Fn(&str) -> bool,
    ) -> String {
        let plain = match self {
            Derived::NoConfusion => "NoConfusion".to_string(),
            Derived::NoConfusionFn => "no_confusion".to_string(),
            Derived::Diag => "diag".to_string(),
            Derived::BelowTy => "Below".to_string(),
            Derived::Below => "below".to_string(),
            Derived::RecBelow => "rec_below".to_string(),
            Derived::IsSet => "set_by_fields".to_string(),
            Derived::Discrete => "discrete_by_fields".to_string(),
            Derived::Ap(c) => format!("ap_{}", name_of(c)),
            Derived::Tail(c, d) => format!("tail_{}_{d}", name_of(c)),
        };
        crate::names::given_way(&plain, taken)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Arg {
    Explicit(TmRef),
    /// `{x = e}` or `⦃x = e⦄`
    Named(ArgLabel, TmRef),
    /// `{ℓ, …}`
    Levels(Vec<Level>),
}

/// A universe level as written (the kernel normalizes it).
pub enum Level {
    Num(u32),
    /// the k-th level parameter in scope (anonymous-module levels first, then the declaration's)
    Param(u32),
    /// `ℓ + n`; a written chain `ℓ + m + n …` is ONE node holding the (exact) sum, so its depth
    /// is never the chain's length (`scope::Scoper::level`)
    Plus(Box<Level>, u64),
    Max(Box<Level>, Box<Level>),
    /// `_`, or `?ℓN` as antt prints a level that is not yet decided: a level that is left to inference
    Blank,
}

impl Level {
    /// Its value as a bound, where `earlier` are the parameters that it may name. `None`: it holds a blank, names another, or is larger than a text may write.
    pub(crate) fn as_a_bound(&self, earlier: &[KLevel]) -> Option<KLevel> {
        let (mut all, mut todo) = (KLevel::constant(0), vec![(self, 0u64)]);
        while let Some((l, above)) = todo.pop() {
            let small = u32::try_from(above)
                .ok()
                .filter(|n| KLevel::constant(*n).is_small())?;
            match l {
                Level::Num(n) => {
                    let number = Some(KLevel::constant(*n)).filter(KLevel::is_small)?;
                    all = all.max(&number.plus(small)?)
                }
                Level::Param(k) => all = all.max(&earlier.get(*k as usize)?.plus(small)?),
                Level::Plus(l, n) => todo.push((l, above.checked_add(*n)?)),
                Level::Max(a, b) => todo.extend([(&**a, above), (&**b, above)]),
                Level::Blank => return None,
            }
        }
        Some(all)
    }
}

/// Copied by a loop, as [`Pat`] is and for the same reason.
impl Clone for Level {
    fn clone(&self) -> Level {
        enum Step<'a> {
            Down(&'a Level),
            Up(&'a Level),
        }
        use Step::{Down, Up};
        // (a leaf allocates nothing)
        match self {
            Level::Num(n) => return Level::Num(*n),
            Level::Param(k) => return Level::Param(*k),
            Level::Blank => return Level::Blank,
            Level::Plus(..) | Level::Max(..) => {}
        }
        let (mut todo, mut done) = (vec![Down(self)], Vec::new());
        let pop = |done: &mut Vec<Level>| Box::new(done.pop().expect("a child's copy"));
        while let Some(step) = todo.pop() {
            match step {
                Down(Level::Num(n)) => done.push(Level::Num(*n)),
                Down(Level::Param(k)) => done.push(Level::Param(*k)),
                Down(Level::Blank) => done.push(Level::Blank),
                Down(l @ Level::Plus(a, _)) => todo.extend([Up(l), Down(a)]),
                Down(l @ Level::Max(a, b)) => todo.extend([Up(l), Down(b), Down(a)]),
                Up(Level::Plus(_, n)) => {
                    let a = pop(&mut done);
                    done.push(Level::Plus(a, *n));
                }
                Up(Level::Max(..)) => {
                    let b = pop(&mut done);
                    let a = pop(&mut done);
                    done.push(Level::Max(a, b));
                }
                Up(Level::Num(_) | Level::Param(_) | Level::Blank) => {
                    unreachable!("a leaf has no way up")
                }
            }
        }
        done.pop().expect("the root's copy")
    }
}

impl Level {
    pub(crate) fn of_the_kernels(l: &antt_terms::level::Level) -> Level {
        let (least, over) = l.summands();
        let above = |(p, up): &(antt_terms::level::LevelParam, u64)| match up {
            0 => Level::Param(p.0),
            _ => Level::Plus(Box::new(Level::Param(p.0)), *up),
        };
        let said = over.iter().any(|it| it.1 >= least);
        let number = (!said).then(|| Level::Num(u32::try_from(least).unwrap_or(u32::MAX)));
        (number.into_iter().chain(over.iter().map(above)))
            .reduce(|a, b| Level::Max(Box::new(a), Box::new(b)))
            .expect("a number or a parameter")
    }
}

/// Compared by a loop, as [`Pat`] is and for the same reason.
impl PartialEq for Level {
    fn eq(&self, other: &Level) -> bool {
        deep::equal((self, other), |pair, todo| match pair {
            (Level::Num(m), Level::Num(n)) | (Level::Param(m), Level::Param(n)) => m == n,
            (Level::Blank, Level::Blank) => true,
            (Level::Plus(a, m), Level::Plus(b, n)) => {
                todo.push((&**a, &**b));
                m == n
            }
            (Level::Max(a, b), Level::Max(c, d)) => {
                todo.extend([(&**a, &**c), (&**b, &**d)]);
                true
            }
            (
                Level::Num(_) | Level::Param(_) | Level::Plus(..) | Level::Max(..) | Level::Blank,
                _,
            ) => false,
        })
    }
}

impl Eq for Level {}

/// Printed by a loop, as [`Pat`] is and for the same reason.
impl fmt::Debug for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        deep::write(f, self, |l, out| match l {
            Level::Num(n) => deep::tuple(out, "Num", [Field(n)]),
            Level::Param(k) => deep::tuple(out, "Param", [Field(k)]),
            Level::Plus(a, n) => deep::tuple(out, "Plus", [Tree(&**a), Field(n)]),
            Level::Max(a, b) => deep::tuple(out, "Max", [Tree(&**a), Tree(&**b)]),
            Level::Blank => out.push(deep::Piece::Text("Blank")),
        })
    }
}

/// Freed by a loop, as [`Pat`] is and for the same reason.
impl Drop for Level {
    fn drop(&mut self) {
        // (a leaf stays in its box: only what nests goes on the list, so `ℓ + 1` allocates nothing)
        fn one(l: &mut Level, todo: &mut Vec<Level>) {
            if !matches!(l, Level::Num(_) | Level::Param(_) | Level::Blank) {
                todo.push(std::mem::replace(l, Level::Num(0)));
            }
        }
        fn take(l: &mut Level, todo: &mut Vec<Level>) {
            match l {
                Level::Num(_) | Level::Param(_) | Level::Blank => {}
                Level::Plus(a, _) => one(a, todo),
                Level::Max(a, b) => {
                    one(a, todo);
                    one(b, todo);
                }
            }
        }
        let mut todo = Vec::new();
        take(self, &mut todo);
        while let Some(mut l) = todo.pop() {
            take(&mut l, &mut todo);
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Dim {
    Zero,
    One,
    Var(BinderId),
}

pub enum Cof {
    Eq(Dim, Dim),
    And(Box<Cof>, Box<Cof>),
    Or(Box<Cof>, Box<Cof>),
    /// `∀ i. φ` (binds `i` in `φ`)
    Forall(TokIx, Box<Cof>),
    Var(BinderId),
}

impl Cof {
    /// Whether `holds` is true of the formula or of some formula in it. (A loop.)
    pub(crate) fn any(&self, holds: impl Fn(&Cof) -> bool) -> bool {
        let mut todo = vec![self];
        while let Some(c) = todo.pop() {
            if holds(c) {
                return true;
            }
            match c {
                Cof::Eq(..) | Cof::Var(_) => {}
                Cof::Forall(_, a) => todo.push(a),
                Cof::And(a, b) | Cof::Or(a, b) => todo.extend([&**b, &**a]),
            }
        }
        false
    }
}

/// Copied by a loop, as [`Pat`] is and for the same reason.
impl Clone for Cof {
    fn clone(&self) -> Cof {
        enum Step<'a> {
            Down(&'a Cof),
            Up(&'a Cof),
        }
        use Step::{Down, Up};
        // (a leaf allocates nothing)
        match self {
            Cof::Eq(r, s) => return Cof::Eq(*r, *s),
            Cof::Var(x) => return Cof::Var(*x),
            Cof::And(..) | Cof::Or(..) | Cof::Forall(..) => {}
        }
        let (mut todo, mut done) = (vec![Down(self)], Vec::new());
        let pop = |done: &mut Vec<Cof>| Box::new(done.pop().expect("a child's copy"));
        while let Some(step) = todo.pop() {
            match step {
                Down(Cof::Eq(r, s)) => done.push(Cof::Eq(*r, *s)),
                Down(Cof::Var(x)) => done.push(Cof::Var(*x)),
                Down(c @ Cof::Forall(_, a)) => todo.extend([Up(c), Down(a)]),
                Down(c @ (Cof::And(a, b) | Cof::Or(a, b))) => {
                    todo.extend([Up(c), Down(b), Down(a)]);
                }
                Up(Cof::Forall(i, _)) => {
                    let a = pop(&mut done);
                    done.push(Cof::Forall(*i, a));
                }
                Up(c @ (Cof::And(..) | Cof::Or(..))) => {
                    let b = pop(&mut done);
                    let a = pop(&mut done);
                    done.push(if matches!(c, Cof::And(..)) {
                        Cof::And(a, b)
                    } else {
                        Cof::Or(a, b)
                    });
                }
                Up(Cof::Eq(..) | Cof::Var(_)) => unreachable!("a leaf has no way up"),
            }
        }
        done.pop().expect("the root's copy")
    }
}

/// Compared by a loop, as [`Pat`] is and for the same reason.
impl PartialEq for Cof {
    fn eq(&self, other: &Cof) -> bool {
        deep::equal((self, other), |pair, todo| match pair {
            (Cof::Eq(r, s), Cof::Eq(t, u)) => (r, s) == (t, u),
            (Cof::Var(x), Cof::Var(y)) => x == y,
            (Cof::Forall(i, a), Cof::Forall(j, b)) => {
                todo.push((&**a, &**b));
                i == j
            }
            (Cof::And(a, b), Cof::And(c, d)) | (Cof::Or(a, b), Cof::Or(c, d)) => {
                todo.extend([(&**a, &**c), (&**b, &**d)]);
                true
            }
            (Cof::Eq(..) | Cof::And(..) | Cof::Or(..) | Cof::Forall(..) | Cof::Var(_), _) => false,
        })
    }
}

impl Eq for Cof {}

/// Printed by a loop, as [`Pat`] is and for the same reason.
impl fmt::Debug for Cof {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        deep::write(f, self, |c, out| match c {
            Cof::Eq(r, s) => deep::tuple(out, "Eq", [Field(r), Field(s)]),
            Cof::And(a, b) => deep::tuple(out, "And", [Tree(&**a), Tree(&**b)]),
            Cof::Or(a, b) => deep::tuple(out, "Or", [Tree(&**a), Tree(&**b)]),
            Cof::Forall(i, a) => deep::tuple(out, "Forall", [Field(i), Tree(&**a)]),
            Cof::Var(x) => deep::tuple(out, "Var", [Field(x)]),
        })
    }
}

/// Freed by a loop, as [`Pat`] is and for the same reason.
impl Drop for Cof {
    fn drop(&mut self) {
        // (a leaf stays in its box, as a level's does)
        fn one(c: &mut Cof, todo: &mut Vec<Cof>) {
            if !matches!(c, Cof::Eq(..) | Cof::Var(_)) {
                todo.push(std::mem::replace(c, Cof::Eq(Dim::Zero, Dim::Zero)));
            }
        }
        fn take(c: &mut Cof, todo: &mut Vec<Cof>) {
            match c {
                Cof::Eq(..) | Cof::Var(_) => {}
                Cof::Forall(_, a) => one(a, todo),
                Cof::And(a, b) | Cof::Or(a, b) => {
                    one(a, todo);
                    one(b, todo);
                }
            }
        }
        let mut todo = Vec::new();
        take(self, &mut todo);
        while let Some(mut c) = todo.pop() {
            take(&mut c, &mut todo);
        }
    }
}

/// `φ ↦ e`; `cof_span` is the formula's own source span (a cofibration error is reported there,
/// not at the body)
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Face {
    pub cof: Cof,
    pub cof_span: Span,
    pub body: TmRef,
}

/// `φ ↦ j. u` (binds `j` in `u`)
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Tube {
    pub cof: Cof,
    pub cof_span: Span,
    pub dim: TokIx,
    pub body: TmRef,
}

/// One binder of a Π telescope or a Σ chain. `(x y : A)` gives two binders sharing one `ty`
/// node, the second with `repeats` set: the type was scoped once, under neither name, and the
/// elaborator elaborates it again for each later name under the first one's written binders
/// (spec §4.3), recording it for hover only
/// the first time. A written
/// binder — a name or `_` — has `name: Some(token)` and takes a slot in scope (unnamed when the
/// token is `_`). Anonymous binders (`A → B`'s domain, an unnamed `×` component, a `[φ]`
/// domain) have `name: None`: what follows them was scoped WITHOUT a slot for them, and the
/// elaborator weakens it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Binder {
    pub name: Option<TokIx>,
    /// for an anonymous binder (only), where the token that marks it stands (`→`, `×`, `[`)
    pub marker: Option<Span>,
    pub kind: BinderKind,
    pub ty: TmRef,
    pub repeats: bool,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum BinderKind {
    Explicit,
    Implicit,
    /// `⦃x : A⦄`
    Instance,
    /// `[φ]` as a domain: `ty` is a `Prf` node; anonymous
    Cof,
}

impl BinderKind {
    /// Whether its argument may be left out, and is given by name.
    pub fn is_implicit(self) -> bool {
        matches!(self, BinderKind::Implicit | BinderKind::Instance)
    }
}

/// The name by which an argument, a pattern or a λ's binder is given, and its brackets: `{x …}` or `⦃x …⦄`.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct ArgLabel {
    pub tok: TokIx,
    pub instance: bool,
}

/// An implicit position of a signature: its binder's name, and whether the binder is `⦃x : A⦄`.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct ImplicitBinder {
    pub name: String,
    pub instance: bool,
}

impl ImplicitBinder {
    /// The position of a binder of the kind `kind` that is called `name`; `None` if it is not implicit.
    pub fn of(kind: BinderKind, name: &str) -> Option<ImplicitBinder> {
        kind.is_implicit().then(|| ImplicitBinder {
            name: name.to_string(),
            instance: kind == BinderKind::Instance,
        })
    }

    /// `{name : …}`
    pub fn in_braces(name: impl Into<String>) -> ImplicitBinder {
        ImplicitBinder {
            name: name.into(),
            instance: false,
        }
    }

    /// Whether `label`, whose name is `spelled`, is written for this position: the names agree, and so do the brackets (spec §4.11).
    pub fn takes(&self, label: ArgLabel, spelled: &str) -> bool {
        self.name == spelled && self.instance == label.instance
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum LamBinder {
    Name(TokIx),
    /// `_`
    Anon(TokIx),
    /// `{x}` or `{x = y}`, or either in `⦃ ⦄`: the implicit's label, and the name bound (the same token for a pun)
    Implicit {
        field: ArgLabel,
        name: TokIx,
    },
    Typed {
        name: TokIx,
        ty: TmRef,
        repeats: bool,
    },
    Tuple(Vec<TuplePat>),
    /// `record { x = p; y = q }`: the labels as written, and the part for each ([`TuplePat::Record`])
    Record(Labels, Vec<TuplePat>),
    /// `((p , q) : A)` or `(record { x = p } : A)`: the parts and the type. `labels` is `None` for a tuple pattern; for a record's it has one label for each part, as in
    /// [`LamBinder::Record`]
    Annotated {
        labels: Option<Labels>,
        parts: Vec<TuplePat>,
        ty: TmRef,
    },
}

impl LamBinder {
    /// The one name token this binder binds (`_` included); `None` for a tuple pattern or a record's, which
    /// binds several.
    pub fn bound(&self) -> Option<TokIx> {
        match self {
            LamBinder::Name(t) | LamBinder::Anon(t) => Some(*t),
            LamBinder::Implicit { name, .. } | LamBinder::Typed { name, .. } => Some(*name),
            LamBinder::Tuple(_) | LamBinder::Record(..) | LamBinder::Annotated { .. } => None,
        }
    }

    /// The type written on this binder, if it is the first of its group to carry it.
    pub fn written_type(&self) -> Option<TmRef> {
        match self {
            LamBinder::Typed {
                ty, repeats: false, ..
            }
            | LamBinder::Annotated { ty, .. } => Some(*ty),
            _ => None,
        }
    }
}

/// The labels of a record's pattern, in the order written.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Labels {
    pub written: Vec<TokIx>,
    /// the pattern ends in `..`, and may leave fields out
    pub rest: bool,
}

impl std::ops::Deref for Labels {
    type Target = [TokIx];

    fn deref(&self) -> &[TokIx] {
        &self.written
    }
}

/// An irrefutable tuple pattern `(p , q , …)`; binds its names left to right.
pub enum TuplePat {
    Name(TokIx),
    Anon(TokIx),
    Tuple(Vec<TuplePat>),
    /// `record { x = p; y = q }`: the labels in the order written, each a name or a numeral, and as many parts. It binds its names left to
    /// right as written, whatever the order of the type's fields
    Record(Labels, Vec<TuplePat>),
}

/// Copied by a loop, as [`Pat`] is and for the same reason.
impl Clone for TuplePat {
    fn clone(&self) -> TuplePat {
        enum Step<'a> {
            Down(&'a TuplePat),
            Up(usize, Option<&'a Labels>),
        }
        use Step::{Down, Up};
        // (a leaf allocates nothing)
        match self {
            TuplePat::Name(t) => return TuplePat::Name(*t),
            TuplePat::Anon(t) => return TuplePat::Anon(*t),
            TuplePat::Tuple(_) | TuplePat::Record(..) => {}
        }
        let (mut todo, mut done) = (vec![Down(self)], Vec::new());
        while let Some(step) = todo.pop() {
            match step {
                Down(TuplePat::Name(t)) => done.push(TuplePat::Name(*t)),
                Down(TuplePat::Anon(t)) => done.push(TuplePat::Anon(*t)),
                Down(TuplePat::Tuple(ps)) => {
                    todo.push(Up(ps.len(), None));
                    todo.extend(ps.iter().rev().map(Down));
                }
                Down(TuplePat::Record(labels, ps)) => {
                    todo.push(Up(ps.len(), Some(labels)));
                    todo.extend(ps.iter().rev().map(Down));
                }
                Up(n, labels) => {
                    let ps = done.split_off(done.len() - n);
                    done.push(match labels {
                        None => TuplePat::Tuple(ps),
                        Some(labels) => TuplePat::Record(labels.clone(), ps),
                    });
                }
            }
        }
        done.pop().expect("the root's copy")
    }
}

/// Compared by a loop, as [`Pat`] is and for the same reason.
impl PartialEq for TuplePat {
    fn eq(&self, other: &TuplePat) -> bool {
        deep::equal((self, other), |pair, todo| match pair {
            (TuplePat::Name(s), TuplePat::Name(t)) | (TuplePat::Anon(s), TuplePat::Anon(t)) => {
                s == t
            }
            (TuplePat::Tuple(ps), TuplePat::Tuple(qs)) => {
                todo.extend(ps.iter().zip(qs));
                ps.len() == qs.len()
            }
            (TuplePat::Record(ls, ps), TuplePat::Record(ms, qs)) => {
                todo.extend(ps.iter().zip(qs));
                ls == ms && ps.len() == qs.len()
            }
            (
                TuplePat::Name(_) | TuplePat::Anon(_) | TuplePat::Tuple(_) | TuplePat::Record(..),
                _,
            ) => false,
        })
    }
}

impl Eq for TuplePat {}

/// Printed by a loop, as [`Pat`] is and for the same reason.
impl fmt::Debug for TuplePat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        deep::write(f, self, |p, out| match p {
            TuplePat::Name(t) => deep::tuple(out, "Name", [Field(t)]),
            TuplePat::Anon(t) => deep::tuple(out, "Anon", [Field(t)]),
            TuplePat::Tuple(ps) => deep::tuple(out, "Tuple", [Trees(ps.iter().collect())]),
            TuplePat::Record(labels, ps) => {
                deep::tuple(out, "Record", [Field(labels), Trees(ps.iter().collect())])
            }
        })
    }
}

/// Freed by a loop, as [`Pat`] is and for the same reason.
impl Drop for TuplePat {
    fn drop(&mut self) {
        let (TuplePat::Tuple(ps) | TuplePat::Record(_, ps)) = self else {
            return;
        };
        let mut todo = std::mem::take(ps);
        while let Some(mut p) = todo.pop() {
            if let TuplePat::Tuple(ps) | TuplePat::Record(_, ps) = &mut p {
                todo.append(ps);
            }
        }
    }
}

/// Which coercion a [`Tm::Coe`] is (spec §4.8). The three are written alike but for the word.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Coercion {
    /// `coe r s (i. A) a`: along a line of types
    Coe,
    /// `fcoe r s (i. X p̄ ē) a`: between the indices of a data type, along a line in which its parameters do not vary
    Formal,
    /// `tcoe r s (i. X p̄) a`: along the parameters of a data type that has indices. The line is the data type applied to its
    /// parameters alone: a family, not a type
    Total,
}

impl Coercion {
    /// The word that it is written with.
    pub fn keyword(self) -> crate::token::Rw {
        match self {
            Coercion::Coe => crate::token::Rw::Coe,
            Coercion::Formal => crate::token::Rw::Fcoe,
            Coercion::Total => crate::token::Rw::Tcoe,
        }
    }
}

/// The token that wrote the label of an `e.k`, if a text wrote it; none in a term that a front end built. It is where a refusal of the label stands, and what the editor is told of.
/// It is no part of what the term says: any two are equal, so terms are compared without it. A key has its place where a host has placed the group.
#[derive(Clone, Copy, Debug, Default)]
pub struct Label(pub(crate) Option<TokIx>);

impl PartialEq for Label {
    fn eq(&self, _: &Label) -> bool {
        true
    }
}

impl Eq for Label {}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Tm {
    Head(Head),
    /// text that the scope checker refused, with its refusal: made only for a probe's contents (spec §4.7). Elaborating it gives the
    /// refusal as the error
    Refused(Box<crate::scope::ScopeError>),
    /// application: to an explicit argument, an implicit one by name, or level arguments
    App(TmRef, Arg),
    /// an operator application: the operator's head, the span of each name part as written
    /// (for the resolution table and hover), and one argument per hole of its pattern, left to
    /// right — `None` for a hole a *section* leaves open, over which the elaborator λ-abstracts
    /// (spec §2.4)
    OpApp {
        op: Head,
        parts: Vec<Span>,
        args: Vec<Option<TmRef>>,
    },
    /// `.f` on a prefix; resolved against the prefix's type by the elaborator
    Proj(TmRef, TokIx),
    /// `.k`
    ProjN(TmRef, u32, Label),
    Lam(Vec<LamBinder>, TmRef),
    Pi(Vec<Binder>, TmRef),
    /// `(ī : 𝕀) → A [sys]` with an `𝕀`-only telescope: the extension type (spec §4.3)
    Ext(Vec<TokIx>, TmRef, Vec<Face>),
    /// `A [ φ ↦ u | … ]` elsewhere: the cubical subtype
    Sub(TmRef, Vec<Face>),
    /// `(a : A) × B × …`: flat, n ≥ 2, the last component a binder like the others (its name,
    /// if any, unused); a parenthesized `(B × C)` component stays a nested `Times`
    Times(Vec<Binder>),
    Tuple(Vec<TmRef>),
    RecordLit(Vec<(TokIx, TmRef)>),
    /// `record r { f = e; … }`: the value `r`, and the fields that are given anew
    RecordUpdate(TmRef, Vec<(TokIx, TmRef)>),
    /// `record { f : A; g as x : B f }`: a record type with no name. Each binder is named and explicit, none repeats, and it binds its field in the
    /// types of the later ones. Beside them the LABELS, each a name or a numeral: the binder's own token, unless `as` parts the two.
    RecTy(Vec<Binder>, Vec<TokIx>),
    Let {
        pat: LetPat,
        ty: Option<TmRef>,
        val: TmRef,
        body: TmRef,
    },
    /// `unfold ḡ in e` (spec §4.15): each `g` with where it is written, as on an `unfolding` line (`scope::Sealing`)
    Unfold(Vec<(Span, GlobalId)>, TmRef),
    Type(Level),
    /// `𝕀`
    I,
    /// `𝔽`
    F,
    /// `[φ]` standing as a type
    Prf(Cof),
    /// an interval expression where a term stands; `0` and `1` are an end of the interval or the
    /// number, by what is expected
    Dim(Dim),
    /// a numeral, always read as a number and never as an end of the interval: its decimal digits
    /// without leading zeros (zero is `"0"`). antt's own text gives those from `2` up; another front
    /// end gives `0` and `1` too (`Group::numeral`)
    Numeral(std::sync::Arc<str>),
    /// a quoted text, in its one spelling, quotes and all (`antt_text::quoted::write`)
    Text(std::sync::Arc<str>),
    /// `(φ)` — a cofibration where a term stands
    Cof(Cof),
    /// a system standing alone: a partial element
    Sys(Vec<Face>),
    Coe {
        kind: Coercion,
        r: TmRef,
        s: TmRef,
        dim: TokIx,
        line: TmRef,
        body: TmRef,
    },
    Hcom {
        r: TmRef,
        s: TmRef,
        cap: TmRef,
        tubes: Vec<Tube>,
    },
    Com {
        r: TmRef,
        s: TmRef,
        dim: TokIx,
        line: TmRef,
        cap: TmRef,
        tubes: Vec<Tube>,
    },
    V([TmRef; 4]),
    Vin([TmRef; 3]),
    Vproj([TmRef; 3]),
    InS(TmRef),
    OutS(TmRef),
    /// a call of a tactic (spec §4.13; [`crate::tactic`])
    Tactic {
        /// the tactic's row
        tactic: GlobalId,
        /// which of the tactic's shapes the call was read by
        shape: u32,
        /// where the tactic's name stands
        name_at: Span,
        /// one for each place of the shape that is no word, in the order written
        args: Vec<TmRef>,
        /// the options that the call gives ([`crate::tactic::Opt`]), in the order written: which of the tactic's options, and the number
        options: Vec<(u32, u64)>,
        /// the set that the tactic names for itself ([`crate::tactic::Tactic::its_own_set`]), which no text writes
        own: Option<TmRef>,
    },
    /// `← e`: an entry of a tactic's list under the mark
    Back(TmRef),
    /// A set's name in a tactic's list, written out (spec §4.13, "Named sets"): `by` is the name as it stands there, and `members`
    /// are the bare names of the set's members, which stand in its place, each perhaps under [`Tm::Back`]. The session makes it of
    /// the name when it takes the group in ([`Ast::bring`]). No front end builds one.
    Brought {
        by: TmRef,
        members: Vec<TmRef>,
    },
    Elim {
        scrut: Option<TmRef>,
        motives: Vec<TmRef>,
        cases: Vec<Case>,
    },

    // ---- only while a left-hand side is being resolved (unreachable from a finished group's
    // roots, though the nodes stay in its arena): what an
    // unbound name, `_`, `(x → h)`, a tuple or a `{x = p}` argument become in pattern position,
    // until the resolved tree is read back as a [`Pat`] (a tuple's and a `{x = p}`'s are emptied then)
    PatVar(TokIx),
    PatAnon(TokIx),
    PatHyp(TokIx, TokIx),
    PatTuple(Vec<Pat>),
    PatNest(Pat),
}

impl Tm {
    fn is_a_probe(&self) -> bool {
        matches!(self, Tm::Head(Head::Hole { contents, .. }) if contents.is_some())
    }

    /// Call `f` on every reference this node holds to another node, in a fixed order.
    /// [`Ast::children`] walks by this table; [`Tm::map_refs`] is its in-place twin, by which
    /// [`Ast::graft`] shifts, and must visit the same places in the same order.
    pub(crate) fn for_each_ref(&self, f: &mut dyn FnMut(TmRef)) {
        match self {
            Tm::Head(Head::Hole {
                name: _,
                contents: Some(c),
            }) => f(*c),
            Tm::Head(Head::ProjOf { of, .. }) => f(*of),
            Tm::Head(_)
            | Tm::Type(_)
            | Tm::I
            | Tm::F
            | Tm::Prf(_)
            | Tm::Dim(_)
            | Tm::Numeral(_)
            | Tm::Text(_)
            | Tm::Cof(_)
            | Tm::Refused(_)
            | Tm::PatVar(_)
            | Tm::PatAnon(_)
            | Tm::PatHyp(..)
            | Tm::PatTuple(_)
            | Tm::PatNest(_) => {}
            Tm::App(a, arg) => {
                f(*a);
                match arg {
                    Arg::Explicit(x) | Arg::Named(_, x) => f(*x),
                    Arg::Levels(_) => {}
                }
            }
            Tm::OpApp { op, parts: _, args } => {
                // an opened operator's head holds the opened value (scope/ops.rs `rewrite_opened`)
                if let Head::ProjOf { of, .. } = op {
                    f(*of);
                }
                args.iter().flatten().for_each(|a| f(*a));
            }
            Tm::Proj(a, _) | Tm::ProjN(a, ..) | Tm::InS(a) | Tm::OutS(a) => f(*a),
            Tm::Lam(bs, b) => {
                for lb in bs {
                    if let LamBinder::Typed { ty, .. } | LamBinder::Annotated { ty, .. } = lb {
                        f(*ty);
                    }
                }
                f(*b);
            }
            Tm::Pi(bs, c) => {
                bs.iter().for_each(|b| f(b.ty));
                f(*c);
            }
            Tm::Ext(_, a, fs) | Tm::Sub(a, fs) => {
                f(*a);
                fs.iter().for_each(|fc| f(fc.body));
            }
            Tm::Times(bs) | Tm::RecTy(bs, _) => bs.iter().for_each(|b| f(b.ty)),
            Tm::Tuple(es) => es.iter().for_each(|e| f(*e)),
            Tm::RecordLit(fs) => fs.iter().for_each(|(_, e)| f(*e)),
            Tm::RecordUpdate(of, fs) => {
                f(*of);
                fs.iter().for_each(|(_, e)| f(*e));
            }
            Tm::Let {
                pat: _,
                ty,
                val,
                body,
            } => {
                ty.iter().for_each(|t| f(*t));
                f(*val);
                f(*body);
            }
            Tm::Unfold(_, e) => f(*e),
            Tm::Sys(fs) => fs.iter().for_each(|fc| f(fc.body)),
            Tm::Coe {
                kind: _,
                r,
                s,
                dim: _,
                line,
                body,
            } => [*r, *s, *line, *body].into_iter().for_each(f),
            Tm::Hcom { r, s, cap, tubes } => {
                [*r, *s, *cap].into_iter().for_each(&mut *f);
                tubes.iter().for_each(|t| f(t.body));
            }
            Tm::Com {
                r,
                s,
                dim: _,
                line,
                cap,
                tubes,
            } => {
                [*r, *s, *line, *cap].into_iter().for_each(&mut *f);
                tubes.iter().for_each(|t| f(t.body));
            }
            Tm::V(a) => a.iter().for_each(|x| f(*x)),
            Tm::Vin(a) | Tm::Vproj(a) => a.iter().for_each(|x| f(*x)),
            Tm::Tactic { args, own, .. } => args.iter().chain(own).for_each(|x| f(*x)),
            Tm::Back(a) => f(*a),
            Tm::Brought { by, members } => {
                f(*by);
                members.iter().for_each(|x| f(*x));
            }
            Tm::Elim {
                scrut,
                motives,
                cases,
            } => {
                scrut.iter().for_each(|x| f(*x));
                motives.iter().for_each(|m| f(*m));
                cases.iter().for_each(|c| f(c.body));
            }
        }
    }

    /// [`Tm::for_each_ref`]'s twin over a node being rebuilt: `f` may rewrite each reference in
    /// place (same places, same order).
    pub(crate) fn map_refs(&mut self, f: &mut dyn FnMut(&mut TmRef)) {
        match self {
            Tm::Head(Head::Hole {
                name: _,
                contents: Some(c),
            }) => f(c),
            Tm::Head(Head::ProjOf { of, .. }) => f(of),
            Tm::Head(_)
            | Tm::Type(_)
            | Tm::I
            | Tm::F
            | Tm::Prf(_)
            | Tm::Dim(_)
            | Tm::Numeral(_)
            | Tm::Text(_)
            | Tm::Cof(_)
            | Tm::Refused(_)
            | Tm::PatVar(_)
            | Tm::PatAnon(_)
            | Tm::PatHyp(..)
            | Tm::PatTuple(_)
            | Tm::PatNest(_) => {}
            Tm::App(a, arg) => {
                f(a);
                match arg {
                    Arg::Explicit(x) | Arg::Named(_, x) => f(x),
                    Arg::Levels(_) => {}
                }
            }
            Tm::OpApp { op, parts: _, args } => {
                if let Head::ProjOf { of, .. } = op {
                    f(of);
                }
                args.iter_mut().flatten().for_each(&mut *f);
            }
            Tm::Proj(a, _) | Tm::ProjN(a, ..) | Tm::InS(a) | Tm::OutS(a) => f(a),
            Tm::Lam(bs, b) => {
                for lb in bs {
                    if let LamBinder::Typed { ty, .. } | LamBinder::Annotated { ty, .. } = lb {
                        f(ty);
                    }
                }
                f(b);
            }
            Tm::Pi(bs, c) => {
                bs.iter_mut().for_each(|b| f(&mut b.ty));
                f(c);
            }
            Tm::Ext(_, a, fs) | Tm::Sub(a, fs) => {
                f(a);
                fs.iter_mut().for_each(|fc| f(&mut fc.body));
            }
            Tm::Times(bs) | Tm::RecTy(bs, _) => bs.iter_mut().for_each(|b| f(&mut b.ty)),
            Tm::Tuple(es) => es.iter_mut().for_each(&mut *f),
            Tm::RecordLit(fs) => fs.iter_mut().for_each(|(_, e)| f(e)),
            Tm::RecordUpdate(of, fs) => {
                f(of);
                fs.iter_mut().for_each(|(_, e)| f(e));
            }
            Tm::Let {
                pat: _,
                ty,
                val,
                body,
            } => {
                ty.iter_mut().for_each(&mut *f);
                f(val);
                f(body);
            }
            Tm::Unfold(_, e) => f(e),
            Tm::Sys(fs) => fs.iter_mut().for_each(|fc| f(&mut fc.body)),
            Tm::Coe {
                kind: _,
                r,
                s,
                dim: _,
                line,
                body,
            } => [r, s, line, body].into_iter().for_each(f),
            Tm::Hcom { r, s, cap, tubes } => {
                [r, s, cap].into_iter().for_each(&mut *f);
                tubes.iter_mut().for_each(|t| f(&mut t.body));
            }
            Tm::Com {
                r,
                s,
                dim: _,
                line,
                cap,
                tubes,
            } => {
                [r, s, line, cap].into_iter().for_each(&mut *f);
                tubes.iter_mut().for_each(|t| f(&mut t.body));
            }
            Tm::V(a) => a.iter_mut().for_each(&mut *f),
            Tm::Vin(a) | Tm::Vproj(a) => a.iter_mut().for_each(&mut *f),
            Tm::Tactic { args, own, .. } => args.iter_mut().chain(own).for_each(&mut *f),
            Tm::Back(a) => f(a),
            Tm::Brought { by, members } => {
                f(by);
                members.iter_mut().for_each(&mut *f);
            }
            Tm::Elim {
                scrut,
                motives,
                cases,
            } => {
                scrut.iter_mut().for_each(&mut *f);
                motives.iter_mut().for_each(&mut *f);
                cases.iter_mut().for_each(|c| f(&mut c.body));
            }
        }
    }
}

/// `c p̄ ↦ body`
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Case {
    pub con: PatHead,
    pub con_span: Span,
    pub pats: Vec<ArgPat>,
    pub body: TmRef,
}

impl Case {
    /// Its left side as one pattern.
    pub fn pattern(&self) -> Pat {
        match (&self.con, &self.pats[..]) {
            (PatHead::Rest, [ArgPat::Explicit(p)]) => p.clone(),
            (con, pats) => Pat::Con {
                con: con.clone(),
                span: self.con_span,
                pats: pats.to_vec(),
            },
        }
    }
}

/// The constructor a pattern matches: admitted ones (possibly overloaded), or one of the group
/// being scoped (a `mutual` sibling's constructor), by its declaring token.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum PatHead {
    /// The constructors that have the name. With none: the empty record, where the call of a [`PatHead::Def`] has `tt`.
    Con(Vec<GlobalId>),
    Sibling(TokIx),
    /// A definition: the pattern is what its call computes to (`crate::elab::written_out`).
    Def(GlobalId),
    /// Such a definition, written out, with the constructor that heads its value. With none it stands round a tuple or the empty record, its one argument. No text and no host makes one.
    As(GlobalId, Vec<GlobalId>),
    /// None: a case `x ↦ e` or `_ ↦ e`, whose one pattern is that name or blank.
    Rest,
}

/// Constructor-argument patterns (spec §2.3 "Patterns"); each `TokIx` binds a name.
pub enum Pat {
    Var(TokIx),
    Anon(TokIx),
    /// `(x → h)`: a recursive field and its hypothesis
    Hyp(TokIx, TokIx),
    /// `(p , q , …)` at an argument or field of a `×` type: irrefutable itself (the record's
    /// η), each component any pattern again — a name, `_`, a constructor applied to patterns, a
    /// tuple — so a component may be matched (matches §8.1); `(x → h)` cannot be a component (a
    /// record's component is no recursive field). With no component it is a `_` that no text has: where the call of a [`PatHead::Def`] has an argument again
    Tuple(Vec<Pat>),
    /// `record { x = p; y = q }`: where it stands, the labels in the order written, and as many parts, each as a tuple's
    Record(Span, Labels, Vec<Pat>),
    /// a constructor applied to patterns (`{x = p}` arguments named)
    Con {
        con: PatHead,
        span: Span,
        pats: Vec<ArgPat>,
    },
}

/// Copied by a loop. The elaborator copies a pattern deep in its own descent, where little stack
/// may be left, and the derived `Clone` recurses.
impl Clone for Pat {
    fn clone(&self) -> Pat {
        enum Step<'a> {
            Down(&'a Pat),
            Up(&'a Pat),
        }
        use Step::{Down, Up};
        // (a variable, `_` or `(x → h)` allocates nothing, and a pattern of those, as `suc n` is, only what
        // it holds itself)
        let leaf = |p: &Pat| match p {
            Pat::Var(x) => Some(Pat::Var(*x)),
            Pat::Anon(t) => Some(Pat::Anon(*t)),
            Pat::Hyp(x, h) => Some(Pat::Hyp(*x, *h)),
            Pat::Tuple(_) | Pat::Record(..) | Pat::Con { .. } => None,
        };
        let flat = match self {
            Pat::Tuple(ps) => ps.iter().map(leaf).collect::<Option<_>>().map(Pat::Tuple),
            Pat::Con { con, span, pats } => (pats.iter())
                .map(|a| match a {
                    ArgPat::Explicit(p) => leaf(p).map(ArgPat::Explicit),
                    ArgPat::Named(x, p) => leaf(p).map(|p| ArgPat::Named(*x, p)),
                })
                .collect::<Option<_>>()
                .map(|pats| Pat::Con {
                    con: con.clone(),
                    span: *span,
                    pats,
                }),
            p => leaf(p),
        };
        if let Some(copy) = flat {
            return copy;
        }
        let (mut todo, mut done) = (vec![Down(self)], Vec::new());
        while let Some(step) = todo.pop() {
            match step {
                Down(Pat::Var(x)) => done.push(Pat::Var(*x)),
                Down(Pat::Anon(t)) => done.push(Pat::Anon(*t)),
                Down(Pat::Hyp(x, h)) => done.push(Pat::Hyp(*x, *h)),
                Down(p @ (Pat::Tuple(ps) | Pat::Record(.., ps))) => {
                    todo.push(Up(p));
                    todo.extend(ps.iter().rev().map(Down));
                }
                Down(p @ Pat::Con { pats, .. }) => {
                    todo.push(Up(p));
                    todo.extend(pats.iter().rev().map(|a| match a {
                        ArgPat::Explicit(p) | ArgPat::Named(_, p) => Down(p),
                    }));
                }
                Up(Pat::Tuple(ps)) => {
                    let ps = done.split_off(done.len() - ps.len());
                    done.push(Pat::Tuple(ps));
                }
                Up(Pat::Record(span, labels, ps)) => {
                    let ps = done.split_off(done.len() - ps.len());
                    done.push(Pat::Record(*span, labels.clone(), ps));
                }
                Up(Pat::Con { con, span, pats }) => {
                    let copies = done.drain(done.len() - pats.len()..);
                    let pats = (pats.iter().zip(copies))
                        .map(|(a, p)| match a {
                            ArgPat::Explicit(_) => ArgPat::Explicit(p),
                            ArgPat::Named(x, _) => ArgPat::Named(*x, p),
                        })
                        .collect();
                    let (con, span) = (con.clone(), *span);
                    done.push(Pat::Con { con, span, pats });
                }
                Up(Pat::Var(_) | Pat::Anon(_) | Pat::Hyp(..)) => {
                    unreachable!("a leaf has no way up")
                }
            }
        }
        done.pop().expect("the root's copy")
    }
}

/// Compared by a loop. A front end may compare two patterns on a thread with less stack than they are deep
/// (see the `Drop` below), and the derived `==` recurses.
impl PartialEq for Pat {
    fn eq(&self, other: &Pat) -> bool {
        deep::equal((self, other), |pair, todo| match pair {
            (Pat::Var(s), Pat::Var(t)) | (Pat::Anon(s), Pat::Anon(t)) => s == t,
            (Pat::Hyp(x, h), Pat::Hyp(y, k)) => (x, h) == (y, k),
            (Pat::Tuple(ps), Pat::Tuple(qs)) => {
                todo.extend(ps.iter().zip(qs));
                ps.len() == qs.len()
            }
            (Pat::Record(at, ls, ps), Pat::Record(at2, ms, qs)) => {
                todo.extend(ps.iter().zip(qs));
                (at, ls, ps.len()) == (at2, ms, qs.len())
            }
            (
                Pat::Con { con, span, pats },
                Pat::Con {
                    con: con2,
                    span: span2,
                    pats: pats2,
                },
            ) => {
                (con, span, pats.len()) == (con2, span2, pats2.len())
                    && pats.iter().zip(pats2).all(|args| match args {
                        (ArgPat::Explicit(p), ArgPat::Explicit(q)) => {
                            todo.push((p, q));
                            true
                        }
                        (ArgPat::Named(x, p), ArgPat::Named(y, q)) => {
                            todo.push((p, q));
                            x == y
                        }
                        (ArgPat::Explicit(_) | ArgPat::Named(..), _) => false,
                    })
            }
            (Pat::Var(_) | Pat::Anon(_) | Pat::Hyp(..) | Pat::Con { .. }, _)
            | (Pat::Tuple(_) | Pat::Record(..), _) => false,
        })
    }
}

impl Eq for Pat {}

/// Printed by a loop, for the same reason ([`deep`]).
impl fmt::Debug for Pat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        enum Part<'a> {
            Pat(&'a Pat),
            Arg(&'a ArgPat),
        }
        deep::write(f, Part::Pat(self), |part, out| match part {
            Part::Pat(Pat::Var(x)) => deep::tuple(out, "Var", [Field(x)]),
            Part::Pat(Pat::Anon(t)) => deep::tuple(out, "Anon", [Field(t)]),
            Part::Pat(Pat::Hyp(x, h)) => deep::tuple(out, "Hyp", [Field(x), Field(h)]),
            Part::Pat(Pat::Tuple(ps)) => {
                deep::tuple(out, "Tuple", [Trees(ps.iter().map(Part::Pat).collect())]);
            }
            Part::Pat(Pat::Record(span, labels, ps)) => {
                let parts = Trees(ps.iter().map(Part::Pat).collect());
                deep::tuple(out, "Record", [Field(span), Field(labels), parts]);
            }
            Part::Pat(Pat::Con { con, span, pats }) => {
                let pats = Trees(pats.iter().map(Part::Arg).collect());
                let fields = [("con", Field(con)), ("span", Field(span)), ("pats", pats)];
                deep::record(out, "Con", fields);
            }
            Part::Arg(ArgPat::Explicit(p)) => deep::tuple(out, "Explicit", [Tree(Part::Pat(p))]),
            Part::Arg(ArgPat::Named(x, p)) => {
                deep::tuple(out, "Named", [Field(x), Tree(Part::Pat(p))]);
            }
        })
    }
}

/// Freed by a loop. A front end that builds its groups itself ([`crate::build`]) can nest a pattern as
/// deep as the checking thread's stack allows and let go of it on a thread with less. The drop that
/// the compiler writes recurses: a stack frame or more for each level of nesting.
impl Drop for Pat {
    #[inline]
    fn drop(&mut self) {
        // (a leaf and a pattern of leaves, as `suc n` is, are left to the drop glue, which goes one level
        // down)
        let deep = match self {
            Pat::Var(_) | Pat::Anon(_) | Pat::Hyp(..) => false,
            Pat::Tuple(ps) | Pat::Record(.., ps) => ps.iter().any(Pat::nests),
            Pat::Con { pats, .. } => pats.iter().any(|a| match a {
                ArgPat::Explicit(p) | ArgPat::Named(_, p) => p.nests(),
            }),
        };
        if deep {
            self.free_by_a_loop();
        }
    }
}

impl Pat {
    /// Whether patterns stand under this one.
    fn nests(&self) -> bool {
        match self {
            Pat::Var(_) | Pat::Anon(_) | Pat::Hyp(..) => false,
            Pat::Tuple(ps) | Pat::Record(.., ps) => !ps.is_empty(),
            Pat::Con { pats, .. } => !pats.is_empty(),
        }
    }

    #[inline(never)]
    fn free_by_a_loop(&mut self) {
        // (only what nests goes on the list)
        fn take(p: &mut Pat, todo: &mut Vec<Pat>) {
            match p {
                Pat::Var(_) | Pat::Anon(_) | Pat::Hyp(..) => {}
                Pat::Tuple(ps) | Pat::Record(.., ps) => {
                    todo.extend(ps.drain(..).filter(Pat::nests))
                }
                Pat::Con { pats, .. } => todo.extend(
                    (pats.drain(..))
                        .map(|a| match a {
                            ArgPat::Explicit(p) | ArgPat::Named(_, p) => p,
                        })
                        .filter(Pat::nests),
                ),
            }
        }
        let mut todo = Vec::new();
        take(self, &mut todo);
        while let Some(mut p) = todo.pop() {
            take(&mut p, &mut todo);
        }
    }
}

/// A pattern in an argument place: explicit, or an implicit given by name (`{x}` / `{x = p}`, or in `⦃ ⦄`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArgPat {
    Explicit(Pat),
    Named(ArgLabel, Pat),
}

impl Pat {
    /// The tuple or empty record round which a definition that was written out stands ([`PatHead::As`]), or else itself.
    pub(crate) fn within_its_name(&self) -> &Pat {
        match self {
            Pat::Con {
                con: PatHead::As(_, none),
                pats,
                ..
            } if none.is_empty() => pats[0].pattern(),
            p => p,
        }
    }
}

impl ArgPat {
    pub(crate) fn pattern(&self) -> &Pat {
        let (ArgPat::Explicit(p) | ArgPat::Named(_, p)) = self;
        p
    }

    /// A constructor pattern's arguments: those of the text, and behind them the names that antt gave the fields `⦃x⦄` which the text passes over.
    pub(crate) fn written_and_passed_over(pats: &[ArgPat]) -> (&[ArgPat], &[ArgPat]) {
        let written = |p: &ArgPat| !matches!(p, ArgPat::Named(x, _) if x.tok.is_inserted());
        pats.split_at(pats.iter().rposition(written).map_or(0, |k| k + 1))
    }
}

/// What `let` binds.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum LetPat {
    Name(TokIx),
    /// `instance x`
    Instance(TokIx),
    /// a host's variable that lists the arguments for a module ([`crate::build::Var::gives`])
    Arguments(TokIx),
    Tuple(Vec<TuplePat>),
    /// `record { x = p; y = q }`, as [`LamBinder::Record`]
    Record(Labels, Vec<TuplePat>),
}

/// A fixity as declared.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Fixity {
    pub assoc: Assoc,
    pub level: u32,
}

impl Fixity {
    /// This fixity as the printer takes it ([`antt_text::show::Home::fixities`]).
    pub fn for_the_printer(self) -> antt_text::show::Fixity {
        antt_text::show::Fixity {
            assoc: match self.assoc {
                Assoc::Non => antt_text::show::Assoc::Non,
                Assoc::Left => antt_text::show::Assoc::Left,
                Assoc::Right => antt_text::show::Assoc::Right,
            },
            level: self.level,
        }
    }
}
