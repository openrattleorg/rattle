// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What the session knows of a module's names beside the kernel ([`Table`], [`Global`]), what a group may see of it ([`seen`]), and the data of reports: goals, hovers, errors.
//! The rules are `antt_refiner`'s; [`shows`] and [`forms`] put what it finds into words. None of it is trusted for typing; the table and [`seen`] are trusted
//! for the cache and for the list of axioms.

pub mod around;
pub(crate) mod by_number;
mod call_words;
pub mod decl;
pub mod derived;
pub mod determined;
pub mod error;
pub mod forms;
pub(crate) mod hand;
mod idmap;
pub mod meta;
pub mod modules;
pub(crate) mod parts;
pub mod reached;
pub(crate) mod read_again;
pub mod refused;
pub(crate) mod scan;
pub mod seen;
mod shared_parts;
pub(crate) mod shown_as_variables;
pub(crate) mod shown_calls;
pub(crate) mod shown_helpers;
mod spans;
pub(crate) use parts::Common;
pub use spans::Spans;
mod surface;
pub(crate) use call_words::what_the_set_stands_for;
pub(crate) mod shows;
pub mod termmap;
pub(crate) mod twin;
pub(crate) mod unfold;

pub(crate) mod written_out;

use crate::hash::{Map, Set};
use std::rc::Rc;

use antt_terms::Globals;
use antt_terms::syntax::{ConRef, DataId, DefId, Name, RecordId, SortRef, Terms, Tm, TmId};
use antt_terms::value::Lvl;
use antt_text::refusal::Refusal;

use crate::ast::{self, BinderId, GlobalId, ImplicitBinder, TmRef};
use crate::message::Part;
use crate::scope::{GlobalKind, Site};
use crate::span::Span;
use crate::token::TokIx;
use error::ElabError;

// ------------------------------------------------------------------------ the global table

/// An implicit skeleton with §4.11's verdicts and the name messages use for its head, of a head that is not a global
/// (`r.f`'s field, an earlier field met as a variable).
pub(crate) type NamedSkeleton = (
    Vec<Option<ImplicitBinder>>,
    Vec<Option<determined::How>>,
    String,
);

/// What an admitted surface name is, beyond what the kernel knows of it (spec §1.2 "the global
/// table"): its kernel identity, its level parameters' names, which positions of its signature
/// telescope are implicit and under what names, and where it was declared.
#[derive(Clone, Debug)]
pub struct Global {
    pub name: String,
    pub kind: GlobalKind,
    pub site: Site,
    /// what the kernel admitted for it, or `Unadmitted`: fixed when the row is filled, but that a row
    /// whose item the kernel withdraws becomes `Unadmitted` ([`Table::unadmit_since`], which makes
    /// `Table::data_dir` anew). No row becomes admitted after it is filled
    pub kernel: KernelRef,
    pub level_names: Vec<String>,
    /// [`ast::Ast::levels_at_least`] of its declaration
    pub level_bounds: antt_text::copy::LevelBounds,
    /// the leading Π-binders of the declared type, in order, `Some` for an implicit one —
    /// the skeleton implicit arguments are matched against by name and brackets (spec §4.11)
    pub telescope: std::sync::Arc<[Option<ImplicitBinder>]>,
    /// per position of `telescope`: how an implicit one is determined (spec §4.11; `None` if it is not, and at
    /// explicit and instance positions). A
    /// constructor's row holds only what tells, for its fields and then its type's parameters, and may be shorter
    pub determined: Vec<Option<determined::How>>,
    /// the `module _` blocks it was declared in (spec §4.12): their parameters lead its
    /// `telescope` and their level parameters its `level_names`; empty at the top level
    pub module: ModulePrefix,
    /// for a row that stands for nothing in the kernel (one that the kernel did not admit, a `ruleset`, a tactic): the
    /// kernel-name prefix of the module that declared it (`Data.Nat.`; `None` for a file that is no module), under which
    /// the kernel would have named it. The cache's name for the row begins with it ([`Table::stable_name`]). `None` in
    /// an admitted row, whose name for the cache is made from the kernel's.
    pub home: Option<std::sync::Arc<str>>,
    /// for a `ruleset`: its members in the order written; empty in every other row
    pub set: Members,
    /// for a definition: it is marked `unfoldable` where it is declared, so whoever can name it may unfold it. Any other
    /// abstract definition is unfolded in its own module and the modules below it alone
    pub unfoldable: bool,
    /// for a name that a text declares: its declaration is not marked `pub`, so only its own module and the modules below it can write the
    /// name. `false` in every other row.
    /// [`seen::Seen::copier`] goes by it: it unfolds a private shorthand, and writes any other private item as a mark
    pub private: bool,
    /// for a definition: it is declared with `axiom`. To the kernel, and so to the hashes of its interface and its body, an
    /// axiom and a declaration with holes that stands in by its signature are alike: this is what tells them apart for the cache
    pub axiom: bool,
    /// for a definition: it is marked `pattern`
    pub pattern: bool,
    /// for a definition: it is marked `instance`
    pub instance: bool,
    /// for a field with an `open` line under it: the names that the line lists; empty for `*`, and in every other row
    pub lends: Vec<Listed>,
}

impl Global {
    pub(crate) fn opens_by(&self) -> Option<DefId> {
        crate::incr::row::Row::of(self).opens_by()
    }

    /// A public row with so many explicit arguments, no level parameter and no mark.
    pub(crate) fn bare(
        name: &str,
        (kind, kernel): (GlobalKind, KernelRef),
        site: Site,
        arguments: usize,
    ) -> Global {
        Global {
            name: name.to_string(),
            kind,
            site,
            kernel,
            level_names: Vec::new(),
            level_bounds: Default::default(),
            telescope: vec![None; arguments].into(),
            determined: Vec::new(),
            module: ModulePrefix::default(),
            home: None,
            set: Default::default(),
            unfoldable: false,
            private: false,
            axiom: false,
            pattern: false,
            instance: false,
            lends: Vec::new(),
        }
    }
}

/// A name in the list of a record's `open` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub name: String,
    /// the labels that lead to what it names, from the opened field
    pub way: Vec<String>,
    /// the fixity that the record's body declares for it
    pub fixity: Option<crate::ast::Fixity>,
}

/// One member of a `ruleset`: a lemma, a constructor, a definition to open, or another set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetEntry {
    pub member: GlobalId,
    /// marked `←`: the equation is taken right to left
    pub back: bool,
    /// what the member's name passes in the set's own file
    pub passes: ast::Passes,
}

/// A set's members. Those of a cached module's set that lie in other modules are looked up when a text takes the set ([`Table::looks_up_the_members`]).
#[derive(Clone, Debug, Default)]
pub struct Members(Vec<SetEntry>, Option<std::sync::Arc<Later>>);

#[derive(Debug)]
pub(crate) struct Later {
    /// of each entry that has no row yet: its place, its stable name, and [`antt_formats::rows::Member::home`]
    names: Vec<(usize, String, usize)>,
    found: std::sync::OnceLock<Vec<SetEntry>>,
    /// [`Common::row_missed`]
    missed: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Members {
    pub(crate) fn and_later(
        all: Vec<SetEntry>,
        names: Vec<(usize, String, usize)>,
        missed: &std::sync::Arc<std::sync::atomic::AtomicBool>,
    ) -> Members {
        let later = |names| Later {
            names,
            found: Default::default(),
            missed: missed.clone(),
        };
        let names = Some(names).filter(|it| !it.is_empty());
        Members(all, names.map(|it| later(it).into()))
    }

    /// `Err`: the names of those that have not been looked up.
    pub(crate) fn if_found(&self) -> Result<&[SetEntry], &Later> {
        match self.1.as_deref() {
            Some(later) => later.found.get().map(|it| &it[..]).ok_or(later),
            None => Ok(&self.0),
        }
    }
}

impl From<Vec<SetEntry>> for Members {
    fn from(all: Vec<SetEntry>) -> Members {
        Members(all, None)
    }
}

/// Of a set that nobody has taken: none, and the check is to start over.
impl std::ops::Deref for Members {
    type Target = [SetEntry];
    fn deref(&self) -> &[SetEntry] {
        self.if_found().unwrap_or_else(|later| {
            (later.missed).store(true, std::sync::atomic::Ordering::Relaxed);
            &[]
        })
    }
}

/// The symbols that a body stands under, and, once asked, all that they entail.
#[derive(Clone, Debug, Default)]
pub(crate) struct LineSymbols(std::sync::Arc<(Vec<DefId>, std::sync::OnceLock<Set<DefId>>)>);

impl LineSymbols {
    /// These symbols and those that they entail, worked out at the first call and kept: later calls don't run `bound`, which pushes the symbols in a symbol's bound.
    fn with_what_they_entail(&self, bound: impl Fn(DefId, &mut Vec<DefId>)) -> &Set<DefId> {
        self.0.1.get_or_init(|| {
            let (mut todo, mut all) = (self.0.0.clone(), Set::default());
            while let Some(symbol) = todo.pop() {
                if all.insert(symbol) {
                    bound(symbol, &mut todo);
                }
            }
            all
        })
    }
}

impl FromIterator<DefId> for LineSymbols {
    fn from_iter<I: IntoIterator<Item = DefId>>(symbols: I) -> Self {
        LineSymbols((Vec::from_iter(symbols), Default::default()).into())
    }
}

impl std::ops::Deref for LineSymbols {
    type Target = [DefId];
    fn deref(&self) -> &[DefId] {
        &self.0.0
    }
}

/// Whether the module whose items' kernel names begin with `own_prefix` (`lib.M.`) is the one that declares the item with
/// the kernel name `definition`, declared as `declared_as`, or stands below it: there any `unfolding` line may name a
/// definition, and any text may name a record's private field. Both prefixes end in a dot, so whole segments are compared.
pub(crate) fn at_home(definition: &str, declared_as: &str, own_prefix: &str) -> bool {
    // what the names of the items of its module begin with: its kernel name less its own
    (definition.strip_suffix(declared_as)).is_some_and(|home| {
        home == own_prefix || (!home.is_empty() && own_prefix.starts_with(home))
    })
}

/// A row's name without the named blocks around its declaration: `f` of `X.f`, and `R.f` of the field `X.R.f`.
pub(crate) fn in_its_block(name: &str, kind: GlobalKind) -> &str {
    let bare = antt_text::names::bare;
    match (kind, name.rsplit_once('.')) {
        (GlobalKind::Field { .. }, Some((record, _))) => &name[record.len() - bare(record).len()..],
        _ => bare(name),
    }
}

/// What is told of the enabled native extensions: [`seen::native_ops`], [`seen::native_proof_fields`].
#[derive(Clone, Copy)]
pub(crate) struct Natives<'n> {
    pub ops: &'n [DefId],
    pub proof_fields: &'n [(DataId, u32, u32)],
}

/// How many terms or values are looked at to find what one stuck call of a native operation waits for (`session/words/asked.rs`).
/// (Such calls share arguments, so a walk with no bound could take time exponential in their depth.)
pub(crate) const NATIVE_ARGUMENTS: usize = 1 << 10;

/// An item's name as a sentence states it ([`shows::Elab::said`]), ready to stand between backticks. It has been through [`crate::names::shown`], and may begin
/// with `package.`, which that would escape. So it is no `str`, and `shown` does not take it. Whoever makes a `String` of it keeps that from `shown`
/// themselves.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(crate) struct Said(String, bool);

impl Said {
    /// `text`, which is ready to stand between backticks.
    pub fn ready(text: String) -> Said {
        Said(text, false)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether it is a mark, `‹out of reach home.A.x›`: no text can name the item at the place, so nothing can be written with it.
    pub fn is_a_mark(&self) -> bool {
        self.1
    }
}

impl std::fmt::Display for Said {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A symbol's name read back: what `symbol` begins with, and the definitions. `None` if it is not so written.
pub(crate) fn symbol_members(symbol: &str) -> Option<(&str, Vec<&str>)> {
    antt_text::names::symbol_parts(symbol)
}

/// `Υ d₁ ∧ … ∧ Υ dₙ`, or `None` when `guard` is empty.
pub(crate) fn symbols(ts: &Terms, guard: &[DefId]) -> Option<TmId> {
    (guard.iter().map(|d| ts.add(Tm::CofSym(*d)))).reduce(|phi, psi| ts.add(Tm::CofAnd(phi, psi)))
}

/// [`symbols`] read back. `None` if `phi` is no such conjunction.
pub(crate) fn symbols_of(ts: &Terms, mut phi: TmId) -> Option<Vec<DefId>> {
    let mut found = Vec::new();
    loop {
        let (rest, last) = match ts.get(phi) {
            Tm::CofAnd(rest, last) => (Some(rest), last),
            _ => (None, phi),
        };
        let Tm::CofSym(d) = ts.get(last) else {
            return None;
        };
        found.push(d);
        let Some(rest) = rest else { break };
        phi = rest;
    }
    found.reverse();
    Some(found)
}

/// `t` without the hypotheses `[ Υ f ] →` among its first `binders` Πs, and their places. They say what is unfolded where a blank stands, and no text can write them.
fn without_the_unfoldings(
    ts: &Terms,
    stack: antt_terms::StackBudget,
    mut t: TmId,
    binders: u32,
) -> (TmId, Vec<u32>) {
    let mut telescope = Vec::new();
    while let (true, Tm::Pi(x, domain, rest)) = ((telescope.len() as u32) < binders, ts.get(t)) {
        telescope.push((x, domain));
        t = rest;
    }
    let (uncounted, mut gone) = (&mut termmap::Uncounted::in_a_task(stack), Vec::new());
    for (k, (x, domain)) in telescope.into_iter().enumerate().rev() {
        t = match ts.get(domain) {
            Tm::PrfType(phi) if symbols_of(ts, phi).is_some() => {
                gone.insert(0, k as u32);
                termmap::map_vars_of_a_graph(ts, uncounted, t, &mut |_, under, i| {
                    let outer = i.0.checked_sub(under)?.checked_sub(1);
                    let variable = |i| Tm::Var(antt_terms::syntax::Ix(i + under));
                    Some(ts.add(outer.map_or(Tm::Prf, variable)))
                })
            }
            _ => ts.add(Tm::Pi(x, domain, t)),
        };
    }
    (t, gone)
}

/// An [`Info`]'s place, what stands there, and whether its kind is [`InfoKind::Name`].
pub(crate) type Entered = (Span, About, bool);

/// The anonymous modules a name was declared under, outermost first, with how many level
/// parameters and parameters they contribute to its signature between them (spec §4.12). A use
/// from inside those same blocks applies the name to the blocks' own variables; from outside,
/// the name has its full type.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModulePrefix {
    /// per block, outermost first: its identity — the file and the block within it (block
    /// numbers restart per file, and an imported module's names share this table) —, how many
    /// level parameters and how many parameters it declares
    pub blocks: std::sync::Arc<[(BlockId, u32, u32)]>,
}

/// What hides an item of the module wherever a text of one declaration is shown, beside the variables of the text's
/// context. It is the same for every text of the declaration, whenever it is printed, but for what [`shows::Cx::place`] adds.
#[derive(Clone, Debug, Default)]
pub(crate) struct Place {
    /// [`shows::Elab::where_names`], and what [`shows::Cx::place`] adds
    pub where_names: std::sync::Arc<[std::sync::Arc<str>]>,
    /// [`shows::Elab::declared`]
    pub declared: std::sync::Arc<[std::sync::Arc<str>]>,
    /// the `module _` blocks that the declaration stands in ([`shows::Elab::modules`]): there the bare name of an item that was
    /// declared under some of them means the item at the blocks' own variables
    pub blocks: ModulePrefix,
    /// [`shows::Elab::level_bounds`]
    pub level_bounds: antt_text::copy::LevelBounds,
    /// [`shows::Elab::opened`]
    pub opened: std::sync::Arc<[crate::scope::OpenedHere]>,
    /// [`shows::Elab::body_symbols`]. Not the same for every text of the declaration: empty until the body is begun
    pub symbols: LineSymbols,
    /// [`shows::Elab::bodies_read`]
    pub read: BodiesRead,
    /// Of a normal form that is shown: the calls that stand for parts of it ([`crate::values::calls::WrittenCalls`]). Empty for every other text.
    pub written: std::sync::Arc<[antt_text::readback::WrittenCall]>,
    /// Of a text of a goal's record, or of what a refusal's side computes to, while it is printed: [`ContextNames::variables`] ([`Self::of_a_goal`]). Empty for every other text, and in every `Place`
    /// that a task hands on: a `Place` counts as holding no term (`crate::evacuate`).
    pub variables: (u32, std::sync::Arc<[(u32, TmId)]>),
    /// Of the same texts as `variables`: [`ContextNames::unnameable`].
    pub unnameable: std::sync::Arc<[(u32, TmId)]>,
    /// Of the same texts: [`ContextNames::helpers`].
    pub helpers: std::sync::Arc<[shown_helpers::Helper]>,
    /// By which numbers the task's metavariables are shown ([`shows::meta::MetaCxt::numbers`]).
    pub metas: antt_text::print::MetaNumbers,
    /// Of a hover's type: whatever can be shown unfolded is, however long the text comes out ([`seen::Unfolded`]). Not set for any other text.
    pub untried: bool,
    /// What is shown goes into a goal or a refusal, under which the `use` lines that it supposes are listed ([`Supposed`]).
    pub supposes: bool,
    /// No call is printed by an opened name. For two readings of a type that are held against each other.
    pub calls_stay: bool,
    /// [`shows::Elab::named_bare`]
    pub named_bare: Option<std::sync::Arc<NamedBare>>,
}

/// What a text names that writes no whole path to an item of its blocks; whether it has an `unfolding` line; and the definitions in the terms that are told of it.
pub(crate) type NamedBare = (Vec<GlobalId>, bool, Vec<DefId>);

impl Place {
    /// This place, for the texts of the goal's record whose context is `names`.
    pub(crate) fn of_a_goal(&self, names: &ContextNames) -> Place {
        let (over, variables) = &names.variables;
        Place {
            variables: (*over, variables[..].into()),
            unnameable: names.unnameable[..].into(),
            helpers: names.helpers[..].into(),
            ..self.clone()
        }
    }
}

/// How many variables a context has, and those of them that a text there can name and whose line shows a type, the outermost first: each by its level,
/// with that type, a term over the whole context. Among them an argument of a shown call that nothing tells is chosen (`shown_calls::Index::fill`).
pub(crate) type ContextVariables = (u32, Vec<(u32, TmId)>);

/// The definitions whose bodies a task's evaluation has looked through so far (`antt_terms::trace::ReadKind::Body`). Its copies share one list,
/// which grows while the task runs.
///
/// A stuck eliminator is shown as the call of such a definition alone (`shown_calls`): an eliminator that a function was compiled to comes into
/// a term by that function's unfolding. So what is shown hangs on nothing but the term and reads that the group's record lists anyway. A
/// function that the task has not unfolded, be it a twin of the one that it has, declared tomorrow or held by the session for another
/// module's sake, changes no text.
#[derive(Clone, Default)]
pub(crate) struct BodiesRead(std::sync::Arc<std::sync::Mutex<(usize, crate::hash::Set<DefId>)>>);

impl std::fmt::Debug for BodiesRead {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the bodies read so far")
    }
}

impl BodiesRead {
    fn list(&self) -> std::sync::MutexGuard<'_, (usize, crate::hash::Set<DefId>)> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Takes in what `trace`, the trace of the task whose list this is, has got since the last call. (A trace only grows.)
    pub(crate) fn note(&self, trace: &antt_terms::trace::Trace) {
        let mut list = self.list();
        let from = list.0;
        for read in &trace.reads[from..] {
            if let (antt_terms::trace::ReadKind::Body, antt_terms::globals::ItemRef::Def(d)) =
                (read.kind, read.item())
            {
                list.1.insert(d);
            }
        }
        list.0 = trace.reads.len();
    }

    /// A list of its own that holds what this one holds now, and what `trace`, another task's, holds.
    pub(crate) fn and(&self, trace: &antt_terms::trace::Trace) -> BodiesRead {
        let both = self.and_what_comes();
        both.note(trace);
        both
    }

    /// A list for another task, which begins with what this one holds now.
    fn and_what_comes(&self) -> BodiesRead {
        let held = (0, self.list().1.clone());
        BodiesRead(std::sync::Arc::new(std::sync::Mutex::new(held)))
    }

    pub(crate) fn holds(&self, d: DefId) -> bool {
        self.list().1.contains(&d)
    }
}

/// One `module _` block of one file of the session.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct BlockId {
    pub file: crate::scope::FileId,
    pub module: crate::scope::ModuleId,
}

impl ModulePrefix {
    pub(crate) fn take(&self, passes: &ast::Passes) -> bool {
        Self::first_takes(&self.blocks, passes)
    }

    pub(crate) fn first_takes(blocks: &[(BlockId, u32, u32)], passes: &ast::Passes) -> bool {
        let given = passes.levels().len();
        given > 0 && Self::lines_may_give(blocks).any(|it| it.0 as usize == given)
    }

    pub(crate) fn lines_may_give(
        blocks: &[(BlockId, u32, u32)],
    ) -> impl Iterator<Item = (u32, u32)> {
        antt_tree::rows::Block::lines_may_give(blocks.iter().map(crate::trees::rows::block))
    }

    /// How many level parameters the file's `module` line has, if it is among the blocks.
    pub(crate) fn levels_of_the_line(&self) -> u32 {
        let line = |it: &&(BlockId, u32, u32)| it.0.module == crate::scope::ModuleId::OF_THE_LINE;
        self.blocks.first().filter(line).map_or(0, |it| it.1)
    }

    /// How many parameters the blocks declare between them.
    pub fn params(&self) -> u32 {
        self.blocks.iter().map(|b| b.2).sum()
    }
}

/// Whether `head` is an operator that `text`, an application's source text, applies in operator form
/// (`a ∈ s`): its name is an operator's and the text nowhere spells that name with its holes
/// (`◌∈◌`, as an application by name does, qualified or projected, unless the field was
/// renamed on opening). Braces cannot be written inside that form. A test on the text, so it
/// errs where an operand spells the name (the note is dropped) and where the head is applied by
/// a name it was renamed to on import (the note is added); s5 §5.10 lists both.
pub(crate) fn in_operator_form(head: &str, text: &str) -> bool {
    let name = head.rsplit('.').next().unwrap_or(head);
    crate::fixity::is_operator_name(name) && !text.contains(name)
}

/// Whether `text`, an application's source text, projects the field of the projection function
/// `head` (`R.f`) by writing `.f`; an opened field is applied under a name of its own instead.
pub(crate) fn writes_the_projection(head: &str, text: &str) -> bool {
    let field = head.rsplit('.').next().unwrap_or(head);
    let dotted = format!(".{field}");
    if text.contains(&format!(".«{field}»")) {
        return true;
    }
    // (`.map` itself, not the start of `.mapped`)
    text.match_indices(&dotted).any(|(i, _)| {
        !text[i + dotted.len()..]
            .chars()
            .next()
            .is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '◌' | '\'' | '·' | '-'))
    })
}

/// The kernel object behind a surface global.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub enum KernelRef {
    Def(DefId),
    /// a definition that is opaque, or whose body unfolds one that is (spec §4.14): the kernel's SEALED
    /// constant `c : A [ψ ↦ u]`. A mention of the name is the reference `c`, which the kernel reads as `out_s` of
    /// the constant (`docs/kernel/sealed.md`): it is `u`, the definition's body, where `ψ` is assumed, and stuck elsewhere
    Sealed(DefId),
    Sort(SortRef),
    Con(ConRef),
    Record(RecordId),
    /// a record field's projection function — the definition `R.f` written as a name denotes
    /// (spec §4.9, Appendix B; `.f` on a record value is resolved by name against the value's
    /// type, not through this)
    Field(DefId),
    /// a `ruleset`: nothing in the kernel; its members are in the row ([`Global::set`])
    Set,
    /// a tactic: nothing in the kernel. The number finds its code in the table ([`Table::tactic`])
    Tactic(u32),
    /// declared to the scope checker but not admitted by the kernel (it had holes or an error):
    /// a dependent of it cannot be elaborated
    Unadmitted,
    /// a definition, record or field of a cached module whose kernel item has not entered the session yet (`crate::by_need`). The number
    /// finds in the table what the kernel will call the item, and where it lies ([`Table::waiting`])
    Waiting(u32),
}

impl KernelRef {
    /// The kernel item as a map's key; a field's projection function, and a sealed constant, as the definition that it is. `None` if
    /// the row stands for no item.
    fn key(self) -> Option<(u8, u32, u32)> {
        match self {
            KernelRef::Def(d) | KernelRef::Field(d) | KernelRef::Sealed(d) => Some((0, d.0, 0)),
            KernelRef::Sort(s) => Some((1, s.data.0, s.sort)),
            KernelRef::Con(c) => Some((2, c.data.0, c.con)),
            KernelRef::Record(r) => Some((3, r.0, 0)),
            KernelRef::Set
            | KernelRef::Tactic(_)
            | KernelRef::Unadmitted
            | KernelRef::Waiting(_) => None,
        }
    }
}

/// For each place, and each name declared there: the last ADMITTED row's kernel object (`Unadmitted`
/// if there is none), and whether a refused row stands there ([`Table::kernel_by_place`]). (Rows are kept by name as well as by place, because a
/// host can fill a whole module at one place.)
pub(crate) struct ByPlace(Map<Span, Map<String, (KernelRef, bool)>>);

impl ByPlace {
    fn of_rows<'t>(rows: impl Iterator<Item = &'t Global>) -> ByPlace {
        let mut at: Map<Span, Map<String, (KernelRef, bool)>> = Map::default();
        for g in rows {
            let here = at.entry(g.site.span).or_default();
            if !here.contains_key(&g.name) {
                here.insert(g.name.clone(), (g.kernel, false));
            }
            let (admitted, refused) = here.get_mut(&g.name).expect("it has just been put there");
            match g.kernel {
                KernelRef::Unadmitted => *refused = true,
                held => *admitted = held,
            }
        }
        ByPlace(at)
    }

    /// What the kernel holds for the report of `name` at `place`; `stands`: it is admitted, or
    /// admitted by its signature alone.
    ///
    /// Generated names may share an anchor, and there the name tells two declarations apart. A
    /// front end chooses its places, and can also declare one name twice at one place. A report
    /// that stands gets the last admitted row of its name there: a refused row does not hide it.
    /// One that does not stand gets that row only if no refused row, which would be its own, stands
    /// there. (A rejected data type whose type the kernel holds has one row, an admitted one.) Of
    /// two admitted rows the later answers: right for a later group's report, wrong for the earlier
    /// one's. So two declarations of one name are to have a place each.
    pub(crate) fn of(&self, place: Span, name: &str, stands: bool) -> Option<KernelRef> {
        let (admitted, refused) = *self.0.get(&place)?.get(name)?;
        Some(if stands || !refused {
            admitted
        } else {
            KernelRef::Unadmitted
        })
    }
}

/// Whether sort number `sort` of `decl` has a constructor that was declared as `name`.
fn has_a_constructor_named(decl: &antt_terms::data::DataDecl, sort: u32, name: &str) -> bool {
    (decl.cons.iter()).any(|c| c.sort == sort && c.name.rsplit('.').next() == Some(name))
}

/// [`shows::Elab::underived`]'s two families of reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UnderivedWhy {
    /// the signature qualifies; its generated definitions were refused when it was declared (that
    /// declaration's own error says which and why): whoever wants one rests on that declaration
    Refused,
    /// nothing of that kind is derived for a signature of its shape
    Shape,
}

/// The code behind the tactics' rows, each with what stands for that code in the cache ([`Table::enter_tactic`]).
#[derive(Default)]
struct Tactics(crate::appended::Appended<(std::sync::Arc<dyn crate::tactic::Tactic>, String)>);

impl std::fmt::Debug for Tactics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} tactic(s)", self.0.len())
    }
}

/// The session's table of globals, indexed by the scope checker's [`GlobalId`], as one thread has it: what all threads share ([`Shared`], whose fields it
/// derefs to), and what is this thread's alone.
#[allow(
    clippy::disallowed_fields,
    reason = "the table's own code: the impls that #[derive] writes"
)]
#[derive(Debug, Default)]
pub struct Table {
    shared: std::sync::Arc<Shared>,
    pub(crate) common: std::sync::Arc<Common>,
    /// [`Table::came_since`]
    log: parts::Log,
    /// how many rows [`Table::kernel_by_place`] and [`Table::kernel_by_place_since`] have walked, for a test of what a host's session costs
    #[cfg(test)]
    pub(crate) rows_walked_by_place: std::cell::Cell<u64>,
    /// while a module of an import graph is elaborated: how its definitions are numbered ([`Table::number_the_next`])
    numbers: std::cell::Cell<Option<Numbers>>,
    /// while a top-level group runs ([`Table::begin_a_run`]): the items that it asked for and that had not entered; `None` otherwise
    missed: std::cell::RefCell<Option<Vec<(usize, u32)>>>,
    /// a module that is still to be opened, of whose items one may have a name that was looked up: a miss too
    pub(crate) asked_of_the_unopened: std::cell::Cell<Option<usize>>,
    /// the items of which the runs that count have asked how they are written, where files may tell ([`around::Around::told_by_files`])
    pub(crate) asked_around: std::cell::RefCell<std::collections::BTreeSet<String>>,
    /// of the group whose record is judged: the reads that its look-ups make ([`crate::records::ReadKind::Instances`])
    pub(crate) instances_in_scope: Vec<crate::records::Read>,
    /// The holes of the text of the top-level group that is being admitted, in the order of their places ([`crate::scope::Scoped::holes`]): by its rank among them a hole is
    /// numbered, in its goal's id and wherever it is shown. It says nothing of any other declaration
    pub(crate) holes_of_the_group: meta::HolesOfTheText,
    supposed: std::cell::RefCell<Supposing>,
    /// while a trial run of the help with `unfolding` is under way, whose prints get less work (`seen.rs`, `MOST_MEASURED`)
    pub(crate) in_a_trial: std::cell::Cell<bool>,
    /// the module that is being checked, for whatever is printed meanwhile: its own items are written as they
    /// are written inside it. It is the default, no module, while none is being checked
    pub home: antt_text::show::Home,
    /// [`crate::session::CheckOptions::implicits_shown`] holds for that module
    pub(crate) implicits_shown: bool,
    /// While a recorded group is elaborated ([`Table::watch_rows`]): the watch's number. 0 while there is no watch
    watch: std::cell::Cell<u64>,
    /// how many watches have begun
    watches: std::cell::Cell<u64>,
    /// by row: the last watch that it was handed out under, so that a watch lists a row once
    noted: Vec<std::cell::Cell<u64>>,
    is_a_hand: bool,
    /// [`Table::begins_to_load`]
    is_loading: bool,
    /// on a hand: the last of its own definitions that `shown_calls` has read, and what the index has said since of memos and steps
    shown_to_the_hand: std::cell::RefCell<hand::ShownSoFar>,
    /// `noted`, on a hand
    noted_here: std::cell::RefCell<Map<GlobalId, u64>>,
    /// the rows that the watch has stamped
    watched: std::cell::RefCell<Watched>,
    watched_aside: std::cell::RefCell<Watched>,
    /// what [`Table::header_says`] goes by
    header: std::sync::Arc<Header>,
    /// while a group is admitted: the spellings of `header` that the group's own text binds ([`Table::group_binds`])
    header_rebound: Vec<String>,
    /// while a group is admitted: what its own text binds ([`Table::group_binds`]), one entry for each group in hand, the innermost last
    group_bound: Vec<std::sync::Arc<GroupBinds>>,
    /// how many stands have been taken ([`Table::stand`]): what is written now is stamped with it
    now: u32,
    /// where this table stands, if it was put back to a stand ([`Table::stand_at`])
    cut: Option<hand::Cut>,
    /// [`Table::promised_looks`]
    promised_looks: std::cell::RefCell<crate::hash::Set<GlobalId>>,
}

/// What the hands of one [`Table`] share ([`Table::hand`]). It cannot be written while a hand lives.
#[allow(
    clippy::disallowed_fields,
    reason = "the table's own code: the impls that #[derive] writes"
)]
#[derive(Debug, Default)]
pub struct Shared {
    /// the id of the first of `rows`
    first: u32,
    /// whether other parts have been set aside ([`Table::set_aside`])
    is_a_part: bool,
    /// [`Table::for_a_walk`]
    is_a_walks: bool,
    /// [`crate::session::CheckOptions::folds`]
    pub(crate) folds: Option<fn(&str) -> bool>,
    /// [`crate::session::CheckOptions::heads`]
    pub(crate) heads: Option<fn(&str) -> bool>,
    /// [`crate::session::CheckOptions::parts_of_the_goal`]
    pub(crate) parts_of_the_goal: Vec<crate::session::WantedArgument>,
    /// [`crate::session::CheckOptions::types_within`]
    pub(crate) types_within: Option<Span>,
    /// [`crate::session::CheckOptions::computed_types`]
    pub(crate) computed_types: bool,
    /// [`crate::session::CheckOptions::normal_form_of`]
    pub(crate) normal_form_of: Option<crate::session::TermAsked>,
    /// [`crate::session::FaultAt::NoCallShown`]: no eliminator is shown as a call
    #[cfg(test)]
    pub(crate) no_call_shown: bool,
    /// one cell per name, at its [`GlobalId`]: made empty when the name is DECLARED
    /// ([`Table::declare`]), written once when what it denotes is settled ([`Table::fill`]: for an
    /// elaborated group, after elaboration and the kernel), and never written again but by
    /// [`Table::rename`] and [`Table::unadmit_since`]. (Only [`Table::roll_back`] takes a cell away, or
    /// empties one, which is then filled anew.)
    rows: Vec<RowCell>,
    /// per cell of `rows`: what the cache calls the row and the hash of its interface record
    /// ([`Table::stable_name`], [`Table::rhash`]), each worked out when first asked for
    memo: Vec<RowMemo>,
    /// per cell of `rows`: when it was filled and settled, and whether it is promised
    came: Vec<hand::Came>,
    /// how many rows are promised ([`Table::promise`])
    promised: usize,
    /// [`Table::out_of_turn`]
    out_of_turn: Map<DefId, u32>,
    /// those rows, by the kernel's names for them
    promised_names: crate::hash::TextMap<std::sync::Arc<str>, GlobalId>,
    /// the kernel items that came while a stand was held, each with its stamp ([`Table::had_come`])
    came_lately: Map<antt_terms::globals::ItemRef, u32>,
    /// the NAMES of the definitions admitted WITHOUT their body under `--allow-holes`: by kernel id,
    /// the kernel-name prefix of the module that declared each (`None` for the entry file) and its
    /// declared name — for the report's `depends_on_holes`. WHICH definitions have no body is asked
    /// of the kernel. An axiom's name is here too, with or without the flag
    pub assumed: std::collections::BTreeMap<u32, (Option<String>, String)>,
    /// In a session of many modules: whether the module in hand reaches one that has a declaration with holes. `None`: the session holds only what it reaches.
    pub(crate) reaches_a_hole: Option<bool>,
    /// those of `assumed` that are AXIOMS, by kernel id: the kernel does not tell an axiom from a declaration
    /// with holes that stands in by its signature. Written where an axiom is admitted, and where a row that comes from the cache says that it
    /// is one ([`Global::axiom`])
    pub axioms: std::collections::BTreeSet<u32>,
    /// In-memory choice-sensitivity marks for C116 Layer 3a (single-crate, transitional; Layer 3b moves these into `Global` + artifact envelope).
    pub choice_marks:
        std::collections::BTreeMap<GlobalId, (KernelRef, antt_tree::made::ChoiceMarks)>,
    /// §6.7's derived definitions, per SORT of each data declaration that qualified (by
    /// `(DataId.0, sort index)`; a mutual signature has one entry per sort)
    pub derived: std::collections::BTreeMap<(u32, u32), derived::SortDerived>,
    /// the built-in prelude's ids once it is elaborated (the compiler of matches states its index
    /// equations with its `Id`, matches §7.2); `None` while the prelude itself is checked
    pub prim: Option<crate::session::Prim>,
    /// the entry of each admitted record's each field (its projection function `R.f`), by kernel
    /// record and field index: where `r.f` and a record literal find the field's implicit
    /// skeleton (spec §4.11 — a field's type is a declared telescope)
    pub fields: Map<(antt_terms::syntax::RecordId, u32), GlobalId>,
    /// the kernel signature each admitted data declaration was installed from, by id: the
    /// module's artifact carries it (`antt_text::binary`), since the kernel keeps only what it
    /// derived from it
    pub data_sigs: Map<DataId, antt_terms::data::DataSig>,
    /// whether the signatures of LOADED data declarations are kept there too: for a run that writes some of them again
    /// ([`crate::carried`])
    pub(crate) keeps_loaded_signatures: bool,
    /// [`Table::native_warnings`]
    native_warnings: Vec<crate::session::native_walk::NativeWarning>,
    /// the built-in modules that were loaded from the cache, without the children of those
    pub(crate) built_in_from_cache: Vec<String>,
    /// the whole names of the child modules of the native extensions that the session has enabled
    pub(crate) native_children: Vec<&'static str>,
    /// the directory of the admitted data declarations among the rows
    /// (`crate::directory::DataDir`), kept up to date by [`Table::index_data`]
    pub(crate) data_dir: crate::directory::DataDir,
    /// the ids of the rows in the order they were FILLED, for listing a module's or a group's
    /// own rows ([`Table::entered_since`]) and for whatever takes rows in as they come
    /// (`data_dir`), without assuming that this order is table position
    entered: Vec<GlobalId>,
    /// a number that no other such list of the session has, nor this one once it is cut back
    entered_as: u64,
    /// of the rows that were declared under a `module _` block and that stand for a kernel item: which row stands for
    /// which item, the first that was filled if several do ([`Table::row_in_a_block`]). No other row is left unlisted:
    /// [`Table::roll_back`] takes out the rows that were filled last, so a listed row goes only with every later row
    /// for its item, and [`Table::unadmit_since`] turns every row of an item that the kernel has withdrawn
    in_blocks: Map<(u8, u32, u32), GlobalId>,
    /// Which row stands for which kernel item, the first that was filled, for the printer ([`Table::telescopes`]); kept as
    /// `in_blocks` is. Every such row is listed, also one with no implicit position: that it has none tells in how an application of
    /// the item is printed. A program that loads a library holds tens of thousands of rows, so this is kept small: the
    /// definitions' rows by the definition's number (`u32::MAX`: none), four bytes each, and the few others in a map.
    rows_of_definitions: parts::ByDefinition,
    rows_of_other_items: Map<(u8, u32, u32), GlobalId>,
    /// while a module of an import graph is checked: the first segments of the names of the built-in
    /// modules and of those modules it reaches through its imports that brought the kernel an item
    /// ([`Table::module_named`]); `None` otherwise
    pub reach: Option<reached::Reached>,
    /// while a module of an import graph is elaborated, and for an entry file after its check too: what lies around it, for how an item is written to whose
    /// module no path leads from it ([`Table::out_of_reach`]); `None` otherwise
    pub around: Option<around::Around>,
    /// In a host's entry, where `around` is `None`: the session's modules: those that the entry's import lines loaded and those that it has begun ([`Table::in_an_entry_over`]).
    /// For [`Table::module_of`] alone: nothing is printed or decided by it.
    modules_of_an_entry: Option<std::sync::Arc<around::Nodes>>,
    /// the parts of the names of the operators among `declared_here`'s names
    declared_parts: hand::Since,
    /// the module that is being checked; the names that its `open` lines have brought so far; and the parts of the names of the
    /// operators among them ([`Table::opens_brought`])
    opened: (std::sync::Arc<str>, hand::Since, hand::Since),
    /// the module that is being checked ([`antt_text::show::Home::prefix`]), and the bare names that its groups have declared so far
    /// ([`Table::group_declares`])
    declared_here: (std::sync::Arc<str>, hand::Since),
}

/// What a header says of bare names ([`Table::header_read`]).
#[derive(Clone, Debug, Default)]
pub(crate) struct Header {
    /// the module that it was told of ([`antt_text::show::Home::prefix`])
    of: std::sync::Arc<str>,
    says: HeaderSays,
    /// of its spellings, the first segments of the header's qualifiers, sorted ([`Table::header_qualifiers_read`])
    qualifiers: Vec<String>,
    /// [`crate::scope::Admit::patterns_brought`]
    patterns: Vec<(String, GlobalId)>,
    /// the parts of the names of the operators among those spellings ([`parts_of`])
    parts: std::collections::BTreeSet<String>,
}

pub(crate) type HeaderAside = (std::sync::Arc<Header>, antt_text::show::Home);

/// What a row waits for ([`KernelRef::Waiting`]): an item of a cached module that has not entered the kernel.
#[derive(Clone, Debug)]
pub(crate) struct Waiting {
    pub row: GlobalId,
    /// what the kernel will call it
    pub name: std::sync::Arc<str>,
    /// whether it is a sealed constant ([`KernelRef::Sealed`]); else a plain definition ([`KernelRef::Def`]), a record or a field
    pub sealed: bool,
    /// where it lies: its module, by the loader's number, and its number in the body of the module's checked file (`crate::by_need`)
    pub item: (usize, u32),
}

/// How the definitions of the module that is being elaborated are numbered ([`Table::number_the_next`]).
#[derive(Clone, Copy, Debug)]
struct Numbers {
    /// the numbers of the module's first definition and of its last that has one of its own ([`crate::session::numbered`])
    first: u128,
    last: u128,
    /// how many definitions of the module the kernel holds for good, of those that came before the mark `upto` ([`Table::items_so_far`])
    counted: u128,
    /// (`usize::MAX` on a hand, which counts what it has admitted itself)
    upto: usize,
    /// the place of the top-level group in hand
    place: u32,
}

/// Where a promise's three numbers begin among those of its group: above its body's own definitions.
const PROMISED: u128 = 1 << 31;

/// What a [`Table`] holds of the one module that it is set for: what a reader of that module knows, by which a text is printed for such a reader. Each field is
/// the table's field of that name ([`Table::set_for_no_module`]). A new field of the table that is about one module belongs here too.
pub(crate) struct SetFor {
    home: antt_text::show::Home,
    implicits_shown: bool,
    reach: Option<reached::Reached>,
    around: Option<around::Around>,
    header: std::sync::Arc<Header>,
    declared_here: (std::sync::Arc<str>, hand::Since),
    declared_parts: hand::Since,
    opened: (std::sync::Arc<str>, hand::Since, hand::Since),
}

/// What the text of one group binds ([`Table::group_binds`]). It is put together once for a group: a question about it is asked for each name
/// that the group's report shows, and a group can bind thousands.
#[derive(Debug)]
struct GroupBinds {
    all: Binds,
    /// the parts of the names of the operators among its names ([`parts_of`])
    parts: crate::hash::TextSet<String>,
}

/// What is asked of the header of the module in hand about a word ([`Table::header_says`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OfTheHeader {
    /// A `use` line brings the spelling: as a name, its own or an `as` name, of one item or of several, or as what the names behind a qualifier begin with. Or a group of the
    /// module, the one in hand or one above it, declares it, admitted or not ([`Table::group_declares`]). Not a spelling that the header brings and a binder of the group in hand
    /// hides ([`Table::group_binds`]). So the answer follows from the text of the header, of the group and of the declarations above it. (With one exception: a group further
    /// down that the scope check refuses declares its names as it is refused, and whether it is refused can hang on what other modules hold.)
    Brings,
    /// The same as a pattern reads the word, which looks at no binder of the group. The display asks so too, of a variable that cannot be written at the
    /// place ([`kept_from_an_unwritable_binder`]). Not a word that is only the first segment of a qualifier, which a pattern binds like any word.
    InAPattern,
    /// it is a part of the name of an operator that a `use` line brings, that such a group declares, or that the group in hand binds: `x` under `◌x◌`; or the word of a syntax that a line brings
    APart,
    /// The header's ways, as they stand for the group in hand, hold a start that is so written and stands for one item (`antt_text::show::Start`). They hold none for a qualifier,
    /// a name of several constructors, a ruleset, a tactic, or a word that the module's text takes or the group binds. This also hangs on what the header's modules hold.
    AsOneItem,
    /// A name or an operator's part in the text, or in its scope, is spelled so. The empty word: there is a text.
    AWord,
    /// a declaration or an `open` line somewhere in the text takes the word, which is no operator's name
    Declared,
    /// The word is the first segment of a qualifier and also the name of an item that a `use` line brings. Of `Prim`, also where a group declares that name.
    AsAName,
    /// the module has a child of that name; told of `Prim` alone
    AChild,
    /// the word names a module before a dot: a qualifier's first segment, or a child of the module
    AModule,
    /// A path can begin with it where no variable is called so: it names a module, the module's own library, or a library with which a `use` line begins or from which the
    /// module takes names. (The other dependencies and mounts: [`Table::begins_a_path`].)
    BeginsAPath,
    /// an item's whole name, a space, and the module of the header that passes it on, or nothing ([`Table::passes_on`])
    PassedOn,
    /// an operator's whole name, a space, and the fixity that its module gives it
    AFixity,
    /// [`antt_text::show::Ways::a_block_has`]; `alone` if the word ends in a dot
    InABlock,
}

impl OfTheHeader {
    /// What stands before the word in the name of a recorded read. No spelling begins so, but for the last.
    const WORDS: [(OfTheHeader, &str); 13] = [
        (OfTheHeader::InABlock, "in a block: "),
        (OfTheHeader::InAPattern, "in a pattern: "),
        (OfTheHeader::APart, "a part: "),
        (OfTheHeader::AsOneItem, "as one item: "),
        (OfTheHeader::AWord, "a word: "),
        (OfTheHeader::Declared, "declared: "),
        (OfTheHeader::AsAName, "a name: "),
        (OfTheHeader::AChild, "a child: "),
        (OfTheHeader::AModule, "a module: "),
        (OfTheHeader::BeginsAPath, "begins a path: "),
        (OfTheHeader::PassedOn, "passed on: "),
        (OfTheHeader::AFixity, "a fixity: "),
        (OfTheHeader::Brings, ""),
    ];

    /// The name of the read ([`crate::records::ReadKind::HeaderBrings`]) of this question about `word`.
    pub(crate) fn read_of(self, word: &str) -> String {
        let before = Self::WORDS.iter().find(|it| it.0 == self);
        format!("{}{word}", before.expect("each has its words").1)
    }

    /// The inverse of [`OfTheHeader::read_of`].
    pub(crate) fn asked_by(read: &str) -> (OfTheHeader, &str) {
        let asked = |&(of, before)| Some((of, read.strip_prefix(before)?));
        (Self::WORDS.iter().find_map(asked)).expect("the last fits")
    }
}

/// Whole names, sorted, each with the length of its module's name.
pub type PassedOn = std::sync::Arc<[(Box<str>, usize)]>;

/// What a header says of words ([`crate::scope::Admit::header_brings`]). Each list is sorted.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeaderSays {
    pub spellings: Vec<String>,
    /// the questions that the header's text answers yes, each with its word
    pub words: Vec<(OfTheHeader, String)>,
    /// An item's whole name, and the module from which the header takes names and which passes it on. An item is listed once at most. Empty for a host's term.
    pub passed_on: Vec<(String, String)>,
    /// More such items, by the module that passes them on. One counts unless its own module is among `taken_from`.
    pub passed_on_by: Vec<(String, PassedOn)>,
    /// the modules from which the header takes names
    pub taken_from: Vec<String>,
    /// [`antt_text::show::Home::openers`]
    pub openers: Vec<String>,
}

impl HeaderSays {
    pub(crate) fn sort(&mut self) {
        self.spellings.sort();
        self.spellings.dedup();
        self.words.sort();
        self.words.dedup();
        self.passed_on.sort();
        self.taken_from.sort();
        self.openers.sort();
        self.openers.dedup();
    }
}

/// [`Supposed`] of the group in hand: for the goals of each hole, by its place, and for its other prints (`None`).
#[derive(Debug, Default)]
pub(crate) struct Supposing {
    now: Option<(u32, u32)>,
    by_hole: std::collections::BTreeMap<Option<(u32, u32)>, Supposed>,
    /// For all of them, by the item's path: the levels that its line gives to the module (`None`: it gives none), and whether the item was met at others too.
    levels: Vec<(String, Option<String>, bool)>,
    /// Likewise, of an item that has no other way: the levels, and at which byte of the path the module ends that gets them.
    applied: std::collections::BTreeMap<String, (String, usize)>,
}

impl Supposing {
    pub(crate) fn is_of_a_goal(&self) -> bool {
        self.now.is_some()
    }

    pub(crate) fn left_blank(&self, hole: Span) -> bool {
        (self.by_hole.get(&Some((hole.start, hole.end)))).is_some_and(|it| it.left_blank)
    }

    pub(crate) fn now(&mut self) -> &mut Supposed {
        self.by_hole.entry(self.now).or_default()
    }

    pub(crate) fn is_settled(&self, path: &str) -> bool {
        self.levels.iter().any(|it| it.0 == path)
    }

    /// Whether the line that brings `path` gives the levels `met`. The first call settles what it gives: `met` if `wanted`, else none. `None`: there is no such line, or it gives none.
    pub(crate) fn gives(&mut self, path: &str, met: Option<&str>, wanted: bool) -> Option<bool> {
        let name = path.rsplit('.').next().unwrap_or(path);
        self.now().lines.get(name).filter(|it| *it == path)?;
        if !self.is_settled(path) {
            let gives = met.filter(|_| wanted).map(str::to_string);
            self.levels.push((path.to_string(), gives, false));
        }
        let (_, gives, at_others) = self.levels.iter_mut().find(|it| it.0 == path)?;
        let those = gives.as_deref()? == met.unwrap_or_default();
        *at_others |= !those;
        Some(those)
    }

    /// Whether a line `from module {levels} use rest` is supposed from now on. Not if it gives other levels already.
    pub(crate) fn applies(&mut self, (module, rest): (&str, &str), levels: &str) -> bool {
        let (path, gives) = (format!("{module}.{rest}"), (levels.into(), module.len()));
        let free = self.applied.get(&path).is_none_or(|it| *it == gives);
        let takes = free && self.now().takes(&path);
        (self.applied).extend(takes.then_some((path, gives)));
        takes
    }

    /// How many are settled.
    pub(crate) fn settled(&self) -> usize {
        self.levels.len()
    }

    /// Of those that were settled after the first `from`, the lines of items that were met at other levels too give none from now on. Whether there were any: what was printed since is then void.
    pub(crate) fn unsettles(&mut self, from: usize) -> bool {
        let twice = self.levels.iter_mut().skip(from).filter(|it| it.2);
        twice.filter_map(|it| it.1.take()).count() > 0
    }

    /// The lines for the prints of `hole`, one for each module and levels. `hidden`: whether something of the file's hides that library.
    pub(crate) fn lines(
        &mut self,
        hole: Option<Span>,
        hidden: impl Fn(&str) -> bool,
    ) -> Vec<crate::message::Import> {
        let hole = hole.map(|at| (at.start, at.end));
        let of = &self.by_hole.entry(hole).or_default().lines;
        let mut by_module = std::collections::BTreeMap::<_, Vec<String>>::new();
        for (name, path) in of {
            let own = || {
                let levels = self.levels.iter().find(|it| it.0 == *path);
                let levels = levels.and_then(|it| it.1.as_deref());
                (levels, path.len() - name.len() - 1)
            };
            let (levels, ends) =
                (self.applied.get(path)).map_or_else(own, |it| (Some(&*it.0), it.1));
            (by_module.entry((&path[..ends], levels)).or_default()).push(path[ends + 1..].into());
        }
        let line = |((path, levels), names): ((&str, Option<&str>), _)| {
            let library = antt_text::show::first_name(path);
            let behind_package = of.contains_key(library) || hidden(library);
            crate::message::Import::supposed(path, levels, behind_package, names)
        };
        by_module.into_iter().map(line).collect()
    }
}

/// While it lives, what is printed is of a goal ([`Table::printing_a_goal`]).
pub(crate) struct PrintingAGoal<'t>(&'t Table);

impl Drop for PrintingAGoal<'_> {
    fn drop(&mut self) {
        self.0.supposed().now = None;
    }
}

/// The `use` lines that some prints suppose: by the last name that one brings, its path. And the words that a print has used otherwise, which no such line may bring any
/// more. The first print that wants a name has it.
#[derive(Debug, Default)]
pub(crate) struct Supposed {
    lines: std::collections::BTreeMap<String, String>,
    barred: crate::hash::TextSet<String>,
    /// [`crate::report::Goal::left_blank`]
    pub(crate) left_blank: bool,
}

impl Supposed {
    /// Whether a line brings an operator with the part `word`, or, unless `as_a_part`, `word` itself. If none does, none will.
    pub(crate) fn has_or_bars(&mut self, word: &str, as_a_part: bool) -> bool {
        use antt_text::atoms::{atoms, has_a_hole};
        // (a barred word is the part of no operator, and `takes` adds none; a plain line of that word may stand from before)
        if self.barred.contains(word) {
            return !as_a_part && !has_a_hole(word) && self.lines.contains_key(word);
        }
        let brings =
            |name: &String| (has_a_hole(name) || !as_a_part) && atoms(name).any(|it| it == word);
        let has = self.lines.keys().any(brings);
        if !has {
            self.barred.insert(word.to_string());
        }
        has
    }

    /// Whether the last name of `path` may stand for it, from now on.
    pub(crate) fn takes(&mut self, path: &str) -> bool {
        let name = path.rsplit('.').next().unwrap_or(path);
        if let Some(taken) = self.lines.get(name) {
            return taken == path;
        }
        let atoms = antt_text::atoms::atoms;
        let free = atoms(name).all(|part| {
            !self.barred.contains(part) && !self.lines.keys().any(|n| atoms(n).any(|p| p == part))
        });
        if free {
            self.lines.insert(name.into(), path.into());
        }
        free
    }
}

/// What a group's text binds ([`crate::scope::Admit::binds`]).
#[derive(Clone, Debug, Default)]
pub struct Binds {
    pub names: std::collections::BTreeSet<String>,
    /// the words that a pattern writes as a label, `{x = p}`
    pub labels: std::collections::BTreeSet<String>,
    /// it is a record with a line `open f use *`, below which a word that nothing else spells may mean a field of `f`
    pub by_a_star: bool,
    /// the nearest named block around it, `X.Y.`
    pub within: String,
    /// in a text with named blocks: what is covered where it stands ([`antt_text::show::Ways::but_not`])
    pub covered: Option<Vec<String>>,
}

/// The parts of `name`, if it is an operator's name as the reader of operators judges that ([`crate::fixity::is_operator_name`]): `if`, `then` and
/// `else` of `if◌then◌else◌`. None of any other name.
pub(crate) fn parts_of(name: &str) -> impl Iterator<Item = &str> {
    // (asked of every name in scope for every name that is shown: a name that is no operator's is not cut at all)
    let operator = crate::fixity::is_operator_name(name);
    antt_text::atoms::atoms(if operator { name } else { "" })
}

/// The parts of the names of the prelude's operators, `¬◌`, `∥◌∥₁` and `∣◌∣₁`, which are in scope in every text. A test holds the list to the prelude's text
/// (`tests::late_names`).
pub(crate) const PARTS_OF_THE_PRELUDES_OPERATORS: [&str; 5] = ["¬", "∥", "∥₁", "∣", "∣₁"];

/// Hashes to which the cache holds what it keeps: they cover the names of bound variables.
#[derive(Debug)]
struct ForTheCache(antt_text::digest::Digests);

impl Default for ForTheCache {
    fn default() -> ForTheCache {
        ForTheCache(antt_text::digest::Digests::with_bound_names())
    }
}

/// The bit of a watch's number that says it is set aside ([`Table::with_the_watch_set_aside`]).
const ASIDE: u64 = 1 << 63;

/// Row ids in the order in which a watch first saw the rows, each with the place in antt's own code
/// (file, line, column of the call) that asked. (A row taken back and entered again stands twice.)
pub(crate) type Watched = Vec<(u32, &'static std::panic::Location<'static>)>;

/// A cell of the [`Table`]: empty, or a name's row.
pub(crate) type RowCell = std::sync::OnceLock<Global>;

/// What the cache asks of a row again and again, kept once it has been worked out.
#[derive(Debug, Default)]
struct RowMemo {
    name: std::sync::OnceLock<std::sync::Arc<str>>,
    rhash: std::sync::OnceLock<antt_text::hash::Digest>,
}

/// A row that has been declared and is still to be filled: [`Table::fill`] takes it, so no row is
/// filled twice. (The compiler warns only of one thrown away where [`Table::declare`] is called.
/// One that is kept and then dropped leaves its cell empty: whoever keeps tokens checks that none is
/// left, as the session's `admit` does.)
#[must_use = "a declared row must be filled (Table::fill): reading it while it is empty panics"]
#[derive(Debug)]
pub struct Unfilled(GlobalId);

impl Unfilled {
    /// The id the name has from now on.
    pub fn id(&self) -> GlobalId {
        self.0
    }
}

/// Where a [`Table`] stood at one moment ([`Table::mark`]): [`Table::entered_since`] lists the rows
/// filled after it, [`Table::roll_back`] undoes what was done to the rows after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowMark {
    rows: usize,
    entered: usize,
}

impl RowMark {
    /// How many rows the table held at the mark: the position of the first row pushed after it.
    pub fn rows(self) -> usize {
        self.rows
    }
}

#[allow(clippy::disallowed_fields, reason = "the table's own code")]
impl Table {
    /// Bring [`Shared::data_dir`] up to date with the rows. Call it after entering rows that may
    /// be sorts or constructors and before the next definition is compiled: to ask for the directory
    /// of a table whose directory is behind is a panic (`crate::directory::TableData::new`). The session calls it as each group's
    /// admission begins. It goes by the rows
    /// FILLED since it last ran, so a cell that is declared and still empty is nothing to it.
    pub fn index_data(&mut self, globals: &Globals) {
        let all: &mut Shared = self;
        all.data_dir
            .catch_up((all.first, &all.rows), &all.entered, globals);
    }

    /// Undo what was done to the rows since `mark`: every cell made since is taken away, and every
    /// cell made BEFORE it and filled since is emptied again and handed back, oldest fill first.
    /// For rows entered since [`Table::index_data`] last ran (a cache record's, taken out again when
    /// its install fails), never ones `data_dir` covers. A mark taken after `mark` must not be used
    /// afterward.
    pub fn roll_back(&mut self, mark: RowMark) -> Vec<Unfilled> {
        assert!(
            mark.entered >= self.data_dir.covered(),
            "internal error: the table is being cut back into rows that the directory of data declarations of the compiler of matches covers; this is a bug in antt, not in the file being checked: please report this"
        );
        let mut emptied = Vec::new();
        let list = self.common.a_list_of_fills();
        (self.entered[mark.entered..].iter()).for_each(|g| self.common.for_the_core.a_row_goes(*g));
        let all: &mut Shared = self;
        let (first, kept) = (all.first, mark.rows - all.first as usize);
        all.entered_as = list;
        for g in all.entered.drain(mark.entered..) {
            let at = (g.0 - first) as usize;
            // (what the row stood for is read before the row goes)
            let item = all.rows[at].get().and_then(|row| row.kernel.key());
            match item {
                Some((0, d, _)) if all.rows_of_definitions.get(d) == Some(g) => {
                    all.rows_of_definitions.forget(d);
                }
                Some(item) if all.rows_of_other_items.get(&item) == Some(&g) => {
                    all.rows_of_other_items.remove(&item);
                }
                _ => {}
            }
            all.promised -= usize::from(std::mem::take(&mut all.came[at]).promised);
            all.choice_marks.remove(&g);
            if at < kept {
                (all.rows[at], all.memo[at]) = (RowCell::new(), RowMemo::default());
                emptied.push(Unfilled(g));
            }
        }
        let had = all.rows.len();
        all.rows.truncate(kept);
        all.memo.truncate(kept);
        all.came.truncate(kept);
        let rows = &all.rows;
        let stays = |at: usize| at >= had || rows.get(at).is_some_and(|c| c.get().is_some());
        all.in_blocks
            .retain(|_, g| stays(g.0.wrapping_sub(first) as usize));
        self.noted.truncate(kept);
        (emptied.iter()).for_each(|it: &Unfilled| self.noted[(it.0.0 - first) as usize].set(0));
        emptied
    }

    /// The kernel has withdrawn items (`Globals::end_group`): a row filled since `mark` whose item is
    /// gone stays, under its name and its id, as an unadmitted one of the module `home`, and what the
    /// table keeps by the kernel's ids of those items goes. (Those ids are never issued again.)
    #[expect(
        clippy::disallowed_methods,
        reason = "it asks what the kernel still holds once a group's admission has ended: no group's record rests on the answer"
    )]
    pub fn unadmit_since(
        &mut self,
        mark: RowMark,
        home: &Option<std::sync::Arc<str>>,
        globals: &Globals,
    ) {
        let mut taken = false;
        for k in mark.entered..self.entered.len() {
            let g = self.entered[k];
            let held = match self.get(g).kernel {
                KernelRef::Unadmitted | KernelRef::Set | KernelRef::Tactic(_) => true,
                KernelRef::Waiting(_) => unreachable!("a load that is undone so is a whole one"),
                KernelRef::Def(d) | KernelRef::Sealed(d) | KernelRef::Field(d) => {
                    globals.def(d).is_some()
                }
                KernelRef::Sort(s) => globals.data(s.data).is_some(),
                KernelRef::Con(c) => globals.data(c.data).is_some(),
                KernelRef::Record(r) => globals.record(r).is_some(),
            };
            if !held {
                let row = self.row_mut(g);
                let was = std::mem::replace(&mut row.kernel, KernelRef::Unadmitted);
                row.home = home.clone();
                row.axiom = false;
                self.stands_no_more_for(g, was);
                taken = true;
            }
        }
        // (also where no row was turned: the rows of a record that did not enter are rolled back by
        // then, and what they had written here is not)
        (self.assumed).retain(|d, _| globals.def(antt_terms::syntax::DefId(*d)).is_some());
        (self.axioms).retain(|d| globals.def(antt_terms::syntax::DefId(*d)).is_some());
        (self.derived).retain(|(x, _), _| globals.data(DataId(*x)).is_some());
        self.fields.retain(|(r, _), _| globals.record(*r).is_some());
        self.data_sigs.retain(|x, _| globals.data(*x).is_some());
        // (the directory is made of the rows and the kernel's declarations alone)
        if taken {
            self.data_dir = Default::default();
            self.index_data(globals);
        }
    }

    /// The row `g` stood for `was`: it is listed under that item no more, and its name and hash are worked out anew.
    fn stands_no_more_for(&mut self, g: GlobalId, was: KernelRef) {
        let at = self.at(g);
        self.common.for_the_core.a_row_goes(g);
        self.memo[at] = RowMemo::default();
        self.noted[at].set(0);
        if let Some(item) = was.key() {
            self.in_blocks.remove(&item);
            match item {
                (0, d, _) => self.rows_of_definitions.forget(d),
                _ => drop(self.rows_of_other_items.remove(&item)),
            }
        }
    }

    /// [`Table::roll_back`] where no cell made before the mark has been filled since. (Tests.)
    #[cfg(test)]
    pub fn truncate_rows(&mut self, mark: RowMark) {
        let emptied = self.roll_back(mark);
        assert!(
            emptied.is_empty(),
            "internal error: the elaborator's table was cut back over the fill of a row that was declared earlier; this is a bug in antt, not in the file being checked: please report this"
        );
    }

    /// Where the table stands now: hand it to [`Table::entered_since`] or [`Table::roll_back`].
    pub fn mark(&self) -> RowMark {
        assert_eq!(
            self.rows.len(),
            self.memo.len(),
            "internal error: the elaborator's table does not hold one memo per row; this is a bug in antt, not in the file being checked: please report this"
        );
        RowMark {
            rows: self.len(),
            entered: self.entered.len(),
        }
    }

    /// How the item of the whole name `whole` is written for a reader of the module that is being checked, where no shorter text for it can be and
    /// no path leads from that module to the item's ([`around::Around::way_to`]). `None`: by its whole name.
    /// Whoever asks keeps the answer in a read (`Recorder::out_of_reach`).
    pub fn out_of_reach(&self, whole: &str) -> Option<antt_text::show::Spelling> {
        (self.kept_by_a_block(whole)).or_else(|| self.around_for(whole)?.way_to(whole))
    }

    /// [`around::Around::as_asked`], of an item that has come: what to give [`Self::out_of_reach`] and its kin, and to keep the answer under.
    #[expect(
        clippy::disallowed_methods,
        clippy::disallowed_fields,
        reason = "whether an item is a member of a type goes with which item it is, and the type is there before it"
    )]
    pub(crate) fn as_asked<'w>(&self, g: &Globals, whole: &'w str) -> std::borrow::Cow<'w, str> {
        use antt_terms::globals::DataName;
        let a_member = |item: &str| {
            let ((of, name), ts) = (item.rsplit_once('.')?, g.terms());
            Some(match g.lookup_data(of)? {
                DataName::Record(r) => {
                    let all = g.record(r)?.fields;
                    (0..all.len()).any(|k| *ts.name_str(ts.field(all, k).0) == *name)
                }
                DataName::Sort(_) => self.sort_that_derived(g, g.lookup(item)?).is_some(),
            })
        };
        let asked = |it: &around::Around| it.as_asked(whole, |it| a_member(it) == Some(true));
        self.around.as_ref().map_or(whole.into(), asked)
    }

    fn kept_by_a_block(&self, whole: &str) -> Option<antt_text::show::Spelling> {
        (self.home.a_block_keeps(whole)).then(|| antt_text::show::Spelling::OutOfReach([].into()))
    }

    /// Whether the project lets a path of the module that is being checked begin with `word` ([`around::Around::begins_a_path`]). A host's entry knows its mounts alone.
    #[expect(clippy::disallowed_fields, reason = "whoever asks keeps the answer")]
    pub fn begins_a_path(&self, word: &str) -> bool {
        let mounted = || self.home.mounts.first_names().contains(word);
        (self.around.as_ref()).map_or_else(mounted, |it| it.begins_a_path(word))
    }

    #[expect(clippy::disallowed_fields, reason = "its callers say why")]
    fn around_for(&self, whole: &str) -> Option<&around::Around> {
        let around = self.around.as_ref()?;
        if around.files_may_tell(whole) {
            self.asked_around.borrow_mut().insert(whole.to_string());
        }
        Some(around)
    }

    /// The same, for whoever holds a record to the answer. The record may be stale, so this does not count for [`around::Around::told_by_files`].
    #[expect(clippy::disallowed_fields, reason = "a read is held to the answer")]
    pub(crate) fn out_of_reach_again(&self, whole: &str) -> Option<antt_text::show::Spelling> {
        (self.kept_by_a_block(whole)).or_else(|| self.around.as_ref()?.way_to(whole))
    }

    /// The module that declares the item of the whole name `whole`, which the asker holds: one of antt's built-in modules, or [`around::Around::module_of`]. It goes by the name and by which
    /// modules there are. In a host's entry, where `around` is `None`, those are the modules that the entry has loaded or begun ([`Table::in_an_entry_over`]). `None`: no beginning of the name
    /// is a module's name; or antt's built-in texts are being checked, and the table knows of no module.
    #[expect(
        clippy::disallowed_fields,
        reason = "it is a datum of a refusal or a goal, which the report shows with it; no word and no verdict goes by it"
    )]
    pub(crate) fn module_of<'w>(&self, whole: &'w str) -> Option<&'w str> {
        if antt_text::show::first_name(whole) == crate::session::PRIM_MODULE_NAME {
            return crate::session::builtin_module_of(whole, &self.native_children);
        }
        // (never both: an entry that a plug-in fills inside a file's check does not tell the table of its modules)
        match (&self.around, &self.modules_of_an_entry) {
            (Some(around), _) => around.module_of(whole),
            (None, Some(modules)) => modules.module_of(whole, None),
            (None, None) => None,
        }
    }

    /// Called by a host's entry as it is opened: `modules` has a node for each module that its import lines loaded, and the entry adds one for each module as it begins it.
    pub(crate) fn in_an_entry_over(&mut self, modules: std::sync::Arc<around::Nodes>) {
        self.modules_of_an_entry = Some(modules);
    }

    /// What lies around `module`, whose imports are `imports`, for its print. `None`: this is no host's entry.
    pub(crate) fn around_an_entry<'m>(
        &self,
        module: &str,
        imports: impl Iterator<Item = &'m str>,
    ) -> Option<around::Around> {
        let nodes = std::sync::Arc::clone(self.modules_of_an_entry.as_ref()?);
        let first = imports.filter_map(|import| nodes.of(import)).collect();
        Some(around::Around::new(module, None, first, nodes))
    }

    /// The way to the item `whole`, if it ends in a row of which a host's table says [`crate::passes::Row::gives_its_levels`]: a `use` line can give the levels to that row's module.
    /// It is for the lines that a print supposes, and no verdict goes by it. With no such row no way is looked for.
    #[expect(clippy::disallowed_fields, reason = "its caller says why")]
    pub(crate) fn way_that_gives_its_levels(&self, whole: &str) -> Option<std::sync::Arc<str>> {
        let holders = self.around.as_ref()?.give_its_levels(whole);
        (!holders.is_empty()).then_some(())?;
        let antt_text::show::Spelling::Through(way) = self.around_for(whole)?.way_to(whole)? else {
            return None;
        };
        let holder = way.rsplit_once('.')?.0;
        holders.iter().any(|it| it == holder).then_some(way)
    }

    /// Of an item that [`Self::out_of_reach`] says is written through another module: [`around::Around::passed_on_by`].
    /// It words a refusal, and no verdict goes by it.
    pub(crate) fn passed_on_by(&self, whole: &str) -> Option<String> {
        self.around_for(whole)?.passed_on_by(whole)
    }

    /// Whether `name` is a module's for the display: some kernel item's name begins `name.`, and it is
    /// an item of a module that the one being checked reaches ([`Shared::reach`]). A session also holds
    /// modules that this one does not import, and which of them it holds by now depends on the
    /// order, and on the process, in which a library's modules are checked; none of their items can
    /// be printed here. (Where no import graph says what is reached, every item the session holds
    /// counts: `Globals::name_heads_an_item`.)
    pub fn module_named(&self, globals: &Globals, name: &str) -> bool {
        match &self.reach {
            Some(reach) => reach.contains(name),
            #[expect(
                clippy::disallowed_methods,
                reason = "the raw question, asked of a qualifier of the header, whose answer becomes a read of the checked file"
            )]
            None => globals.name_heads_an_item(name),
        }
    }

    /// The header of the module that is being checked has been read ([`crate::scope::Admit::header_brings`]).
    ///
    /// The name of a syntax that stands behind a word is among its spellings, `quote {◌}`. Its word counts as a part of an operator's name does:
    /// no binder can be spelled so.
    pub fn header_read(&mut self, says: HeaderSays) {
        let word =
            |s: &String| crate::plugin::shape(s).and_then(|shape| shape.word.map(str::to_string));
        self.home.openers = says.openers.as_slice().into();
        self.header = std::sync::Arc::new(Header {
            of: self.home.prefix.clone(),
            parts: (says.spellings.iter())
                .flat_map(|s| parts_of(s).map(str::to_string).chain(word(s)))
                .collect(),
            says,
            ..Header::default()
        });
    }

    /// The text has named blocks. (A constructor of theirs may share its name with those of the header.)
    pub(crate) fn has_blocks(&mut self, all: &[crate::cst::InABlock]) {
        let dot = |block| if block { "." } else { "" };
        let own = (all.iter()).map(|(_, it, of)| (format!("{it}{}", dot(of.0)), of.1, of.2));
        let brought = self.header.says.spellings.iter();
        let names = own.chain(brought.map(|it| (it.clone(), false, false)));
        self.home.ways.among_blocks(names.collect());
    }

    pub(crate) fn stands_in(&mut self, place: &Binds) {
        self.home.ways.stand_in(&place.within);
        if let Some(covered) = &place.covered {
            let covered = covered.iter().map(|it| it.as_str().into()).collect();
            self.home.ways = std::mem::take(&mut self.home.ways).but_not(covered);
        }
    }

    /// Whether `module` is the whole name of a named block of another module.
    #[expect(
        clippy::disallowed_fields,
        reason = "whoever writes a name behind it lists that with its answer (Recorder::written)"
    )]
    pub(crate) fn is_a_block(&self, module: &str) -> bool {
        (self.around.as_ref()).is_some_and(|it| it.block_in(module) > 0)
    }

    /// The table is about to be told of another header for a while. [`Table::header_back`] takes what this gives.
    pub(crate) fn header_aside(&mut self) -> HeaderAside {
        (self.header.clone(), self.home.clone())
    }

    pub(crate) fn header_back(&mut self, was: HeaderAside) {
        (self.header, self.home) = was;
    }

    /// Removes from `home.ways` each way that begins with a name that a group of this module has declared, since some sentences of a message call the module's own item by that name.
    #[expect(
        clippy::disallowed_methods,
        reason = "whoever writes a name by these ways lists that with its answer (Recorder::written)"
    )]
    pub(crate) fn declarations_come_first(&mut self) {
        self.home.ways = self.home.ways.less(&|first| self.declares_by_now(first));
    }

    /// Whether a group of this module has declared `name`.
    pub(crate) fn declares_by_now(&self, name: &str) -> bool {
        let (of, declared) = &self.declared_here;
        *of == self.home.prefix && self.has_by_now(declared, name)
    }

    /// Notes the fixities that a module's table gives its operators, for a print that supposes a `use` line.
    #[expect(
        clippy::disallowed_fields,
        reason = "it copies what the table holds; whoever goes by a copy lists that (OfTheHeader::AFixity)"
    )]
    pub(crate) fn table_made(&mut self, made: &crate::scope::ModuleExports) {
        let tables = std::iter::once(made).chain(made.blocks().map(|it| &**it.0));
        let rows = tables.flat_map(|t| t.names.not_on_a_shelf().iter().map(|it| (&t.module, it)));
        for (module, row) in rows.filter(|it| antt_text::atoms::has_a_hole(&it.1.spelling)) {
            let fixity = row.fixity.map(crate::ast::Fixity::for_the_printer);
            let all = self.common.fixities.write();
            (all.unwrap_or_else(std::sync::PoisonError::into_inner))
                .insert(format!("{module}.{}", row.spelling), fixity);
        }
    }

    /// The fixity that its module gives the operator of that whole name.
    pub(crate) fn fixity_of(&self, whole: &str) -> Option<antt_text::show::Fixity> {
        let all = self.common.fixities.read();
        *all.unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(whole)?
    }

    pub(crate) fn printing_a_goal(&self, hole: Span) -> PrintingAGoal<'_> {
        self.supposed().now = Some((hole.start, hole.end));
        PrintingAGoal(self)
    }

    pub(crate) fn supposed(&self) -> std::cell::RefMut<'_, Supposing> {
        self.supposed.borrow_mut()
    }

    /// Said right after [`Table::header_read`]: of those spellings, the first segments of the header's qualifiers, sorted
    /// ([`crate::scope::Admit::qualifiers_begin_with`]). As such a segment a word is nothing to a pattern, which binds it as a variable.
    pub fn header_qualifiers_read(&mut self, heads: &[String]) {
        std::sync::Arc::make_mut(&mut self.header).qualifiers = heads.to_vec();
    }

    /// [`crate::scope::Admit::patterns_brought`].
    pub(crate) fn header_patterns_read(&mut self, names: Vec<(String, GlobalId)>) {
        std::sync::Arc::make_mut(&mut self.header).patterns = names;
    }

    /// The spellings that the header of the module brings, or an `open` line in force (`opened`), and that a variable `name` hides: its own.
    /// A text's scope checker works this out for itself (`Scoper::note_binder`). This is for a group that a host built.
    pub fn hidden_by_a_variable(&self, name: &str, opened: &dyn Fn(&str) -> bool) -> Vec<String> {
        let (of, spellings) = (&self.header.of, &self.header.says.spellings);
        let brought = |word: &&str| {
            (*of == self.home.prefix
                && (spellings.binary_search_by(|s| s.as_str().cmp(word))).is_ok())
                || opened(word)
        };
        (std::iter::once(name).filter(brought))
            .map(str::to_string)
            .collect()
    }

    /// A group is about to be admitted whose own text binds `all`, whose names hide the spellings `brought` that the header or an
    /// `open` line brings ([`crate::scope::Admit::rebinds`]). Somewhere in it such a spelling means the variable, so while it is
    /// admitted the header counts as not bringing it, but for [`OfTheHeader::InAPattern`]. Gives what [`Table::group_done`] wants.
    pub fn group_binds(&mut self, brought: &[String], all: &Binds) -> (usize, usize) {
        let before = (self.header_rebound.len(), self.group_bound.len());
        self.header_rebound.extend_from_slice(brought);
        self.group_bound.push(std::sync::Arc::new(GroupBinds {
            all: all.clone(),
            parts: (all.names.iter().flat_map(|s| parts_of(s)))
                .map(str::to_string)
                .collect(),
        }));
        before
    }

    /// Whether the group in hand binds `spelling` somewhere in its own text, or a `module _` block around it does ([`Table::group_binds`]). So
    /// the answer follows from the group's text and the blocks' alone.
    pub fn bound_in_the_group(&self, spelling: &str) -> bool {
        self.the_group_binds(|all| all.names.contains(spelling))
    }

    /// Whether `so` holds of what the group in hand binds.
    pub(crate) fn the_group_binds(&self, so: impl Fn(&Binds) -> bool) -> bool {
        (self.group_bound.iter()).any(|group| so(&group.all))
    }

    /// Whether one of the spellings of [`Self::bound_in_the_group`] is an operator's name that has the part `part`: `+` under a variable `◌+◌+◌`. So
    /// the answer follows from the group's text and the blocks' alone.
    fn a_part_bound_in_the_group(&self, part: &str) -> bool {
        (self.group_bound.iter()).any(|group| group.parts.contains(part))
    }

    /// That group has been admitted, or refused.
    pub fn group_done(&mut self, before: (usize, usize)) {
        self.header_rebound.truncate(before.0);
        self.group_bound.truncate(before.1);
    }

    /// Whether `of` holds of `word` in the module that is being checked.
    pub fn header_says(&self, of: OfTheHeader, word: &str) -> bool {
        use OfTheHeader as Of;
        let (header, here) = (&*self.header, self.header.of == self.home.prefix);
        let declared = |among: &hand::Since, word: &str| {
            let of = &self.declared_here.0;
            *of == self.home.prefix && !of.is_empty() && self.has_by_now(among, word)
        };
        let among = |sorted: &[String]| (sorted.binary_search_by(|s| s.as_str().cmp(word))).is_ok();
        let told = |of: Of| {
            let at = (header.says.words).binary_search_by(|it| (it.0, &*it.1).cmp(&(of, word)));
            at.is_ok()
        };
        let two = word.split_once(' ').unwrap_or((word, ""));
        match of {
            Of::Brings | Of::InAPattern => {
                let rebound = || self.header_rebound.iter().any(|s| s == word);
                let only_a_qualifier = || among(&header.qualifiers) && !told(Of::AsAName);
                (here
                    && among(&header.says.spellings)
                    && (!rebound() || (of == Of::InAPattern && !only_a_qualifier())))
                    || declared(&self.declared_here.1, word)
                    || self.home.ways.a_block_has(word, true)
                    || self.home.ways.a_block_takes(word)
            }
            Of::APart => {
                (here && header.parts.contains(word))
                    || declared(&self.declared_parts, word)
                    || self.a_part_bound_in_the_group(word)
            }
            Of::AsOneItem => {
                let brings = |start: &antt_text::show::Start| !start.module && *start.text == *word;
                self.home.ways.starts().any(brings)
            }
            Of::AWord | Of::Declared | Of::AChild => here && told(of),
            Of::AModule => (here && told(of)) || self.home.ways.a_block_has(word, true),
            // (a declaration that is named `Prim` hides the prelude's qualifier as a line's item does)
            Of::AsAName => {
                (here && told(of))
                    || (word == crate::session::PRIM_MODULE_NAME
                        && declared(&self.declared_here.1, word))
            }
            Of::BeginsAPath => {
                antt_text::show::first_name(&self.home.prefix) == word
                    || (here && (told(of) || told(Of::AModule)))
                    || self.home.ways.a_block_has(word, true)
            }
            #[expect(clippy::disallowed_methods, reason = "the table's own code")]
            Of::PassedOn => self.passes_on(two.0) == two.1,
            Of::AFixity => format!("{:?}", self.fixity_of(two.0)) == two.1,
            Of::InABlock => {
                (self.home.ways).a_block_has(word.trim_end_matches('.'), word.ends_with('.'))
            }
        }
    }

    /// The module of the header that passes the item `whole` on ([`HeaderSays::passed_on`]); empty if there is none, or the header in hand is another module's.
    pub(super) fn passes_on(&self, whole: &str) -> &str {
        let all = &self.header.says.passed_on;
        let at = all.binary_search_by(|it| it.0.as_str().cmp(whole)).ok();
        let says = &self.header.says;
        let has = |wholes: &PassedOn| {
            let from = wholes.partition_point(|it| *it.0 < *whole);
            let mut its = wholes[from..].iter().take_while(|it| *it.0 == *whole);
            its.any(|it| {
                (says
                    .taken_from
                    .binary_search_by(|m| (**m).cmp(&whole[..it.1])))
                .is_err()
            })
        };
        let more = says.passed_on_by.iter().filter(|it| has(&it.1));
        let ways = (at.map(|at| &*all[at].1).into_iter()).chain(more.map(|it| &*it.0));
        let best = ways.min_by_key(|it| antt_text::show::Ways::rank(it));
        best.filter(|_| self.header.of == self.home.prefix)
            .unwrap_or("")
    }

    /// A group of the module that is being checked declares these bare names. Said as the group's admission begins, whichever road it then takes,
    /// so that a later question has one answer whether the group is elaborated or taken from its record. (A group that the scope check refuses
    /// says it as it is refused, which can be ahead of groups above it that are still waiting: that errs on the side of a longer print.)
    pub fn group_declares<'n>(&mut self, names: impl Iterator<Item = &'n str>) {
        if self.declared_here.0 != self.home.prefix {
            self.declared_here = (self.home.prefix.clone(), Default::default());
            self.declared_parts = Default::default();
        }
        let (now, all): (_, &mut Shared) = (self.stamp(), self);
        for name in names {
            parts_of(name).for_each(|part| _ = all.declared_parts.gets(part, now));
            all.declared_here.1.gets(name, now);
        }
    }

    /// The spellings under which the module can write a definition marked `pattern` bare, each with that definition: what its header brings, then what its groups have declared so far.
    #[expect(
        clippy::disallowed_methods,
        reason = "for the words of a refusal of a missing case, which no record keeps, and a line only while all that its module reaches is unchanged"
    )]
    pub(crate) fn patterns_by_name(&self, globals: &Globals) -> Vec<(String, GlobalId)> {
        let here = |of: &std::sync::Arc<str>| *of == self.home.prefix;
        let free =
            |it: &&(String, _)| here(&self.header.of) && !self.home.ways.a_block_takes(&it.0);
        let brought = self.header.patterns.iter().filter(free);
        let declared =
            (self.names_by_now(&self.declared_here.1)).filter(|_| here(&self.declared_here.0));
        let own = declared.filter_map(|name| {
            let under = |path: &str| globals.lookup(&format!("{}{path}{name}", self.home.prefix));
            let d = self.home.ways.paths_around().find_map(under)?;
            let g = self.row_of_definition(d)?;
            let bare = || self.home.texts(&globals.def(d)?.name).find(|it| it == name);
            let holds = !self.home.ways.has_blocks() || bare().is_some();
            (holds && self.whether_it_waits_or_not(g).pattern).then(|| (name.clone(), g))
        });
        brought.cloned().chain(own).collect()
    }

    /// `open` lines of the module that is being checked brought these names: the lines above a group, or the group is itself such a line. Kept for a text
    /// that the session prints once the check has ended ([`Table::an_open_line_brought`]). A goal is given the lines in force where it stands.
    pub fn opens_brought<'n>(&mut self, names: impl Iterator<Item = &'n str>) {
        if self.opened.0 != self.home.prefix {
            self.opened = (
                self.home.prefix.clone(),
                Default::default(),
                Default::default(),
            );
        }
        let (now, all): (_, &mut Shared) = (self.stamp(), self);
        for name in names {
            // (the same few names come with every group below their line)
            if all.opened.1.gets(name, now) {
                parts_of(name).for_each(|part| _ = all.opened.2.gets(part, now));
            }
        }
    }

    /// Whether an `open` line of the module brought the name `name`, in whatever block.
    pub fn an_open_line_brought(&self, name: &str) -> bool {
        self.opened.0 == self.home.prefix && self.has_by_now(&self.opened.1, name)
    }

    /// Whether `name` is a part of the name of an operator that such a line brought.
    pub fn an_open_line_brought_the_part(&self, name: &str) -> bool {
        self.opened.0 == self.home.prefix && self.has_by_now(&self.opened.2, name)
    }

    /// Takes out of the table all that it holds of the module that it is set for ([`SetFor`]), and leaves it set for no module. So the table can be set for
    /// another module for a while. [`Table::set_for`] puts back what was taken. Called between groups: what a group in hand binds stays where it is.
    #[expect(
        clippy::disallowed_fields,
        reason = "it moves what the table holds of a module, and reads nothing"
    )]
    pub(crate) fn set_for_no_module(&mut self) -> SetFor {
        SetFor {
            home: std::mem::take(&mut self.home),
            implicits_shown: std::mem::take(&mut self.implicits_shown),
            reach: self.reach.take(),
            around: self.around.take(),
            header: std::mem::take(&mut self.header),
            declared_here: std::mem::take(&mut self.declared_here),
            declared_parts: std::mem::take(&mut self.declared_parts),
            opened: std::mem::take(&mut self.opened),
        }
    }

    /// Sets the table for the module that `module` was taken from ([`Table::set_for_no_module`]). What it held of another module is dropped.
    #[expect(
        clippy::disallowed_fields,
        reason = "it moves what the table holds of a module, and reads nothing"
    )]
    pub(crate) fn set_for(&mut self, module: SetFor) {
        let SetFor {
            home,
            implicits_shown,
            reach,
            around,
            header,
            declared_here,
            declared_parts,
            opened,
        } = module;
        self.home = home;
        self.implicits_shown = implicits_shown;
        self.reach = reach;
        self.around = around;
        self.header = header;
        self.declared_here = declared_here;
        self.declared_parts = declared_parts;
        self.opened = opened;
    }

    /// The rows filled since `mark`, in the order they were filled.
    pub fn entered_since(&self, mark: RowMark) -> &[GlobalId] {
        &self.entered[mark.entered..]
    }

    /// The rows of this part in the order in which they were filled, and a number that stays while that list only grows.
    pub(crate) fn fills(&self) -> (&[GlobalId], u64) {
        (&self.entered, self.entered_as)
    }

    /// Every row that has been filled, in the order in which they were filled; then those that have come off the shelves.
    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    pub(crate) fn all_entered(&self) -> impl Iterator<Item = GlobalId> {
        let in_parts = self.parts().flat_map(|part| &part.entered);
        in_parts.chain(self.rows_off_the_shelves()).copied()
    }

    /// How many names have a cell, filled or not.
    pub fn len(&self) -> usize {
        self.first as usize + self.rows.len()
    }

    /// Declare a name: it gets its id, an empty cell here, and its entry in the scope checker's
    /// table, which is all that scoping reads of it. The two tables stay index-aligned.
    pub fn declare(
        &mut self,
        scope: &mut crate::scope::GlobalTable,
        entry: crate::scope::GlobalEntry,
    ) -> Unfilled {
        let g = scope.push(entry);
        self.declare_aligned(g)
    }

    /// [`Table::declare`] for a name whose scope checker's entry already exists: `g`, the id that
    /// entry got, must be this table's next position (it panics otherwise).
    pub fn declare_aligned(&mut self, g: GlobalId) -> Unfilled {
        assert_eq!(
            self.len(),
            g.0 as usize,
            "internal error: the elaborator's table and the scope checker's are out of step; this is a bug in antt, not in the file being checked: please report this"
        );
        self.noted.push(Default::default());
        let all: &mut Shared = self;
        all.rows.push(RowCell::new());
        all.memo.push(RowMemo::default());
        all.came.push(Default::default());
        Unfilled(g)
    }

    /// Write a declared row. It stays, unless [`Table::roll_back`] takes it out again.
    pub fn fill(&mut self, declared: Unfilled, mut row: Global) -> GlobalId {
        let g = declared.0;
        self.common.share(&mut row.telescope);
        crate::hash::fit(&mut row.determined);
        // (rows of one block mostly follow each other, and share its list)
        let last = (self.entered.last()).and_then(|last| self.rows.get(self.at(*last))?.get());
        if let Some(last) = last.filter(|last| last.module == row.module) {
            row.module = last.module.clone();
        }
        self.lists_the_row_of(g, row.kernel, !row.module.blocks.is_empty());
        let at = self.at(g);
        let filled = self.rows[at].set(row);
        assert!(
            filled.is_ok(),
            "internal error: row {} of the elaborator's table was filled twice; this is a bug in antt, not in the file being checked: please report this",
            g.0
        );
        let (now, loaded) = (self.stamp(), self.is_loading);
        let all: &mut Shared = self;
        (all.came[at].filled, all.came[at].loaded) = (now, loaded);
        all.entered.push(g);
        g
    }

    /// The row `g` stands for `kernel` from now on: it is listed under that item, unless an earlier row is (`in_blocks`, if it was declared
    /// `in_a_block`; `rows_of_definitions`; `rows_of_other_items`).
    fn lists_the_row_of(&mut self, g: GlobalId, kernel: KernelRef, in_a_block: bool) {
        let all: &mut Shared = self;
        if let Some(item) = kernel.key().filter(|_| in_a_block) {
            all.in_blocks.entry(item).or_insert(g);
        }
        match kernel.key() {
            Some((0, d, _)) => all.rows_of_definitions.list(d, g),
            Some(item) => {
                all.rows_of_other_items.entry(item).or_insert(g);
            }
            None => {}
        }
    }

    /// Enter the row of a tactic that the module with the kernel-name prefix `home` exports as `name`, and return its id. The
    /// caller has held the shapes to be well made ([`crate::tactic::ill_shaped`]). `identity` stands for the code in the cache: it
    /// is hashed with the row, so a cached verdict of a declaration that calls the tactic holds for as long as it stays the same.
    /// It is empty for antt's own tactics, whose code is the elaborator's, which every key names.
    pub fn enter_tactic(
        &mut self,
        scope: &mut crate::scope::GlobalTable,
        name: &str,
        code: std::sync::Arc<dyn crate::tactic::Tactic>,
        identity: String,
        site: Site,
        home: &str,
    ) -> GlobalId {
        let (options, set) = (code.options(), code.its_own_set());
        let kind = GlobalKind::Tactic(code.shapes(), crate::tactic::Besides { options, set });
        let number = self.common.tactics.0.numbered((code, identity));
        let number = u32::try_from(number).expect("fewer tactics than that");
        self.enter_row(
            scope,
            Global {
                name: name.to_string(),
                kind,
                site,
                kernel: KernelRef::Tactic(number),
                level_names: Vec::new(),
                level_bounds: Default::default(),
                telescope: Default::default(),
                determined: Vec::new(),
                module: ModulePrefix::default(),
                // (so its stable name is `Prim.rw`, say, as the kernel's name of a builtin is `Prim.Fiber`)
                home: Some(home.into()),
                set: Default::default(),
                unfoldable: false,
                private: false,
                axiom: false,
                pattern: false,
                instance: false,
                lends: Vec::new(),
            },
        )
    }

    /// The code behind the tactic's row that holds `number` ([`KernelRef::Tactic`]).
    pub(crate) fn tactic(&self, number: u32) -> &std::sync::Arc<dyn crate::tactic::Tactic> {
        &self
            .common
            .tactics
            .0
            .get(number as usize)
            .expect("entered")
            .0
    }

    /// What stands for that code in the cache ([`Table::enter_tactic`]).
    pub(crate) fn tactic_identity(&self, number: u32) -> &str {
        &self
            .common
            .tactics
            .0
            .get(number as usize)
            .expect("entered")
            .1
    }

    /// Enter one row in both tables, declared and filled at once, and return its id. The scope
    /// checker's entry gets the row's name, kind and site.
    pub fn enter_row(&mut self, scope: &mut crate::scope::GlobalTable, row: Global) -> GlobalId {
        let declared = self.declare(
            scope,
            crate::scope::GlobalEntry {
                name: row.name.clone(),
                kind: row.kind,
                site: row.site,
            },
        );
        self.fill(declared, row)
    }

    /// [`Table::declare_aligned`] and [`Table::fill`] at once.
    pub fn push_aligned(&mut self, g: GlobalId, row: Global) {
        let declared = self.declare_aligned(g);
        self.fill(declared, row);
    }

    /// The row of a name. A row handed out while a recorded group is elaborated is checked against
    /// the group's recorded reads ([`Table::watch_rows`]).
    ///
    /// # Panics
    /// If the row is declared and not yet filled (whoever reads a name's row must come after the
    /// group that declares it), or if no name has that id.
    ///
    /// A row that WAITS for its kernel item ([`KernelRef::Waiting`]) is handed out as it is, and the look is noted as a miss: the group's run that is in
    /// hand counts for nothing, and the check will start over with every module loaded whole ([`Table::begin_a_run`]). Where no group's run is in hand it panics:
    /// whoever needs nothing of the kernel's item there asks [`Table::whether_it_waits_or_not`].
    #[track_caller]
    pub fn get(&self, g: GlobalId) -> &Global {
        let row = self.whether_it_waits_or_not(g);
        if let KernelRef::Waiting(n) = row.kernel {
            self.misses(self.waiting(n).item, std::panic::Location::caller());
        }
        row
    }

    /// The kernel item `item` of a cached module was asked for at `place`, and has not entered.
    fn misses(&self, item: (usize, u32), place: &std::panic::Location<'_>) {
        match &mut *self.missed.borrow_mut() {
            Some(missed) => missed.push(item),
            None => panic!(
                "internal error: `{}` was read at {place} while its kernel item had not been loaded, and outside the run of any group; this is a bug in antt, not in the file being checked: please report this",
                self.by_need().name(item)
            ),
        }
    }

    /// For whoever has looked a definition or a record up in the kernel by its name `whole`, has found neither, and would have gone on to use it: if it is one
    /// of a cached module that has not entered, that is a miss, as a look at a waiting row is ([`Table::get`]).
    #[track_caller]
    pub(crate) fn was_not_found(&self, whole: &str) {
        let item = self.by_need_if_any().and_then(|it| it.named(whole));
        if let Some(item) = item {
            self.misses(item, std::panic::Location::caller());
        }
        if let Some(module) = self.shut_owner(whole) {
            self.asked_of_the_unopened.set(Some(module));
        }
    }

    fn shut_owner(&self, whole: &str) -> Option<usize> {
        let by_need = self.by_need_if_any()?;
        match self.is_a_walks {
            true => by_need.late_owner_for_a_walk(whole),
            false => by_need.late_owner(whole),
        }
    }

    /// The definition `holder`, which was in by its statement, has got the body of the sealed constant `sealed`.
    pub(crate) fn body_came(&mut self, holder: DefId, sealed: DefId) {
        self.common
            .shown_calls_to_write()
            .came
            .push((holder, sealed));
        (self.common.loads).fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    }

    /// Whether there is a kernel item of exactly that name: in the kernel, or among the definitions of cached modules that have not entered it. No miss:
    /// the answer is the one that a session gives which holds them all.
    #[expect(
        clippy::disallowed_methods,
        reason = "the raw question: whoever asks lists it with its answer (Recorder::name_taken), or holds a read to it"
    )]
    pub(crate) fn name_taken(&self, globals: &Globals, name: &str) -> bool {
        // (first: another thread may open the module meanwhile)
        let shut = self.shut_owner(name);
        let taken = self.the_kernel_had(globals, name)
            || (self.by_need_if_any()).is_some_and(|it| it.named(name).is_some());
        if !taken && shut.is_some() {
            self.asked_of_the_unopened.set(shut);
        }
        taken
    }

    /// [`Table::get`], for whoever needs nothing of the kernel's item: a row that waits for it is handed out like any other, and no miss is noted.
    #[track_caller]
    pub fn whether_it_waits_or_not(&self, g: GlobalId) -> &Global {
        self.note(g, std::panic::Location::caller());
        #[expect(clippy::disallowed_methods, reason = "the table's own code")]
        self.filled(g).unwrap_or_else(|| {
            if (g.0 as usize) < self.len() {
                panic!(
                    "internal error: row {} of the elaborator's table was read before it was filled; this is a bug in antt, not in the file being checked: please report this",
                    g.0
                )
            }
            panic!(
                "internal error: row {} of the elaborator's table was read, and the table has {} rows; this is a bug in antt, not in the file being checked: please report this",
                g.0,
                self.len()
            )
        })
    }

    /// The row of `g` if it is filled; `None` for a declared, empty cell and past the table's end.
    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    pub fn filled(&self, g: GlobalId) -> Option<&Global> {
        let Some(row) = self.rows.get(self.at(g)) else {
            return self.set_aside_as(g);
        };
        let row = row.get()?;
        match self.cut.is_none() && self.promised == 0 {
            true => Some(row),
            false => self.as_it_stood(g, row).inspect(|_| self.looks_at(g)),
        }
    }

    /// The id of the row that stands for `item`, if that was declared under a `module _` block and has not left it. The watch does not see
    /// this look: the caller notes it.
    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    pub fn row_in_a_block(&self, item: KernelRef) -> Option<GlobalId> {
        self.listed_by_now(self.in_a_block(item.key()?)?)
    }

    /// The id of the row that stands for the definition `d`, if it has one. The watch does not see this look: the caller notes it.
    pub fn row_of_definition(&self, d: DefId) -> Option<GlobalId> {
        (self.rows_of_definitions.get(d.0))
            .or_else(|| self.common.rows_of_definitions.get(d.0).map(GlobalId))
            .and_then(|g| self.listed_by_now(g))
    }

    /// Tells `scope`, the scope checker's table, which definitions are derived for the sort `s` ([`crate::scope::GlobalTable::derived_for`]), by this table's entry for it
    /// ([`Shared::derived`]). To be called when the rows of the sort and of its constructors are in, wherever an entry is written. `Some`: the sort's row, and what
    /// `scope` held for it before. `None`: there is no entry, and nothing is told.
    #[expect(
        clippy::disallowed_fields,
        clippy::disallowed_methods,
        reason = "the table's own code: it copies what it holds, and nothing is learned"
    )]
    pub(crate) fn tell_what_is_derived(
        &self,
        scope: &mut crate::scope::GlobalTable,
        s: antt_terms::syntax::SortRef,
    ) -> Option<(GlobalId, Option<Vec<crate::ast::Derived>>)> {
        use crate::ast::Derived;
        use antt_text::copy::Referent;
        let (d, sort) = (
            self.derived_for_sort((s.data.0, s.sort))?,
            self.row_of_item(Referent::Sort(s))?,
        );
        let row = |con: u32| {
            let con = antt_terms::syntax::ConRef { data: s.data, con };
            self.row_of_item(Referent::Con(con))
        };
        let plain = [
            (d.no_confusion, Derived::NoConfusion),
            (d.no_confusion_fn, Derived::NoConfusionFn),
            (d.diag, Derived::Diag),
            (d.below_ty, Derived::BelowTy),
            (d.below, Derived::Below),
            (d.rec, Derived::RecBelow),
            (d.is_set, Derived::IsSet),
            (d.discrete, Derived::Discrete),
        ];
        let tails =
            (d.tails.iter()).flat_map(|(con, tails)| tails.iter().map(|(at, _)| (*con, *at)));
        let all: Vec<Derived> = (plain.into_iter())
            .filter_map(|(definition, which)| definition.map(|_| which))
            .chain(d.ap.keys().filter_map(|con| row(*con).map(Derived::Ap)))
            .chain(tails.filter_map(|(con, at)| Some(Derived::Tail(row(con)?, at as u32))))
            .collect();
        Some((sort, scope.derived_for.insert(sort, all)))
    }

    /// The id of the row that stands for `item`, if it has one; for a field, the row of its projection function `R.f`. The watch does not
    /// see this look: the caller notes it.
    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    pub fn row_of_item(&self, item: antt_text::copy::Referent) -> Option<GlobalId> {
        use antt_text::copy::Referent;
        let other = |item: KernelRef| self.listed_by_now(self.row_of_another_item(item.key()?)?);
        match item {
            Referent::Def(d) => self.row_of_definition(d),
            Referent::Sort(s) => other(KernelRef::Sort(s)),
            Referent::Record(r) => other(KernelRef::Record(r)),
            Referent::Con(c) | Referent::ConOfParameters(c) => other(KernelRef::Con(c)),
            Referent::Field(r, k) => self.listed_by_now(*self.field((r, k))?),
            Referent::Variable(_) => None,
        }
    }

    /// A load on trust has brought `items` of the module `module`: said by [`crate::artifact::take_on_trust`], through which every such load goes, and by nothing else.
    /// (An entry stays when its item is withdrawn: the kernel then holds no item there to ask about.)
    pub(crate) fn took_on_trust(&mut self, module: &str, items: &[antt_terms::globals::ItemRef]) {
        // (a module's groups come one by one, each from its record: those that come in a row make one entry)
        let loads = &self.common.on_trust;
        let last = (self.log.last_load).filter(|n| loads.get(*n).is_some_and(|it| **it == *module));
        let number = last.unwrap_or_else(|| loads.numbered(module.into()));
        self.log.last_load = Some(number);
        for item in items {
            let (kind, id) = parts::kind_and_id(*item);
            self.common.load_that_brought[kind].set(id, number as u32);
        }
    }

    /// What the session warns of in the native extensions that it has enabled, in the order in which they were bound: made when the
    /// session starts, for the whole run, and about no module that the run checks (`docs/native-extensions.md`, "The warning").
    pub fn native_warnings(&self) -> &[crate::session::native_walk::NativeWarning] {
        &self.native_warnings
    }

    /// The session has bound a native extension, and warns of these.
    pub(crate) fn warn_of_an_extension(
        &mut self,
        warnings: impl IntoIterator<Item = crate::session::native_walk::NativeWarning>,
    ) {
        self.native_warnings.extend(warnings);
    }

    /// A reference for the row `waiting.row`, which is about to be entered: its kernel item has not entered the session.
    pub(crate) fn waits(&mut self, waiting: Waiting) -> KernelRef {
        KernelRef::Waiting(self.common.waiting.numbered(parts::Waits::new(waiting)) as u32)
    }

    /// The hash of the row `g`, which waits, is `hash`: its module's checked file says so, among what the module shows ([`Table::rhash`]).
    pub(crate) fn its_hash_is(&self, g: GlobalId, hash: antt_text::hash::Digest) {
        let kept = self.memo_of(g).rhash.set(hash);
        assert!(kept.is_ok(), "said when the row comes, before anybody asks");
    }

    /// The sets among `rows`, and among their members, whose members have not been looked up; and the unopened modules in which these lie.
    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    pub(crate) fn sets_that_wait(&self, mut rows: Vec<GlobalId>) -> (Vec<GlobalId>, Vec<usize>) {
        let (mut met, mut sets, mut homes) = (Set::new(), Vec::new(), Vec::new());
        while let Some(g) = rows.pop() {
            let Some(row) = self.filled(g).filter(|it| it.kernel == KernelRef::Set) else {
                continue;
            };
            match row.set.if_found() {
                _ if !met.insert(g) => {}
                Ok(members) => rows.extend(members.iter().map(|it| it.member)),
                Err(later) => {
                    let by_need = self.by_need();
                    homes.extend((later.names.iter()).filter_map(|it| by_need.late_owner(&it.1)));
                    sets.push(g);
                }
            }
        }
        (sets, homes)
    }

    /// Once those modules are open. `Err`: a member is not there, or is not what the set's file says.
    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    pub(crate) fn looks_up_the_members(
        &self,
        globals: &Globals,
        sets: &[GlobalId],
        index: &crate::incr::NameIndex,
    ) -> Result<(), crate::by_need::NotEntered> {
        for &set in sets {
            let row = self.whether_it_waits_or_not(set);
            let Err(later) = row.set.if_found() else {
                continue;
            };
            let refused = |why: &str| {
                let why = format!("the set {} lists {why}", row.name);
                let module = row.site.file.0 as usize - 1;
                (module, crate::artifact::Refused::PartWay(why))
            };
            let mut whole = row.clone();
            whole.set.1 = None;
            for (at, name, home) in &later.names {
                let fits = |g: &GlobalId| {
                    crate::artifact::home_of_row(self, *g, name) == *home
                        && crate::artifact::may_be_listed(self, *g)
                };
                whole.set.0[*at].member = (index.get(name).filter(fits))
                    .ok_or_else(|| refused(&format!("{name}, which its module does not have")))?;
            }
            // (so no set reaches itself: its hash would be made of itself)
            (whole.set.iter()).for_each(|it| _ = self.rhash(globals, it.member));
            let now = || crate::incr::row::rhash_of(self, globals, (set, &whole));
            if self.unwatched(now) != self.rhash(globals, set) {
                return Err(refused(
                    "a member that has changed since the set's file was written",
                ));
            }
            _ = later.found.set(whole.set.0);
        }
        Ok(())
    }

    /// The rows that wait, from the number `from` on: each one's number and what it waits for.
    pub(crate) fn waiting_from(&self, from: usize) -> impl Iterator<Item = (u32, &Waiting)> {
        (from as u32..self.waiting_so_far() as u32).map(|n| (n, self.waiting(n)))
    }

    /// How many numbers have been given to rows that wait.
    pub(crate) fn waiting_so_far(&self) -> usize {
        self.common.waiting.len()
    }

    /// What the row that holds [`KernelRef::Waiting`] of `n` waits for, or waited for.
    pub(crate) fn waiting(&self, n: u32) -> &Waiting {
        &self.common.waits(n).it
    }

    /// The run of a top-level group begins: from now on a look at a waiting row is noted ([`Table::get`]).
    pub(crate) fn begin_a_run(&self) {
        *self.missed.borrow_mut() = Some(Vec::new());
    }

    /// The run has ended: the items that it asked for and that had not entered, each once, in their order. If there is one, the run counts for nothing.
    pub(crate) fn end_the_run(&self) -> Vec<(usize, u32)> {
        let mut missed = self.missed.borrow_mut().take().unwrap_or_default();
        missed.sort_unstable();
        missed.dedup();
        missed
    }

    /// [`Table::settle`], of the row of a record or of a field. A record comes before its fields, in one load.
    #[expect(clippy::disallowed_methods, reason = "as for `Table::settle`")]
    fn settle_a_member(&mut self, globals: &Globals, n: u32) -> Result<(), String> {
        use crate::scope::GlobalKind;
        let all = std::sync::Arc::clone(&self.common);
        let waits = all.waits(n);
        let g = waits.it.row;
        let mut copy = Box::new(self.whether_it_waits_or_not(g).clone());
        assert_eq!(copy.kernel, KernelRef::Waiting(n), "a row is settled once");
        let module = (waits.it.name.strip_suffix(&*copy.name)).and_then(|it| it.strip_suffix('.'));
        let module = module.expect("held when the row came");
        // (`row_answers` held the scope name when the row came)
        let owner = match copy.kind {
            GlobalKind::Field { record, .. } => self.whether_it_waits_or_not(record).name.len() + 1,
            _ => 0,
        };
        let row = (&*copy, &copy.name[owner..]);
        let kernel = crate::artifact::member_that_came(globals, self, row, module)?;
        let kind = copy.kind;
        copy.kernel = kernel;
        self.lists_the_row_of(g, kernel, !copy.module.blocks.is_empty());
        let (now, at) = (self.stamp(), self.at(g));
        if at >= self.rows.len() {
            assert!(waits.settled.set((copy, self.this_load())).is_ok());
        } else {
            self.row_mut(g).kernel = kernel;
            self.came[at].settled = Some((n, now));
        }
        if let GlobalKind::Field { record, index, .. } = kind
            && let Some(KernelRef::Record(r)) = self.filled(record).map(|it| it.kernel)
        {
            self.fields.insert((r, index), g);
        }
        (kind != GlobalKind::Record).then(|| self.has_the_hash_that_was_stated(globals, g));
        Ok(())
    }

    /// `Err` if the record for which row `n` waited came without a field. To be asked when all rows of a load are settled.
    #[expect(clippy::disallowed_methods, reason = "as for `Table::settle`")]
    pub(crate) fn came_whole(&self, globals: &Globals, n: u32) -> Result<(), String> {
        let Waiting { row, name, .. } = self.waiting(n);
        let KernelRef::Record(r) = self.whether_it_waits_or_not(*row).kernel else {
            return Ok(());
        };
        let fields = globals.record(r).expect("it has just come in").fields.len() as u32;
        if (0..fields).any(|i| self.field((r, i)).is_none()) {
            return Err(format!("a field of {name} did not come with it"));
        }
        self.has_the_hash_that_was_stated(globals, *row);
        Ok(())
    }

    fn has_the_hash_that_was_stated(&self, globals: &Globals, g: GlobalId) {
        debug_assert_eq!(
            self.memo_of(g).rhash.get().copied(),
            Some(self.unwatched(|| crate::incr::key::rhash(self, globals, g))),
            "the hash that a checked file states for a row is the hash of the row with its item"
        );
    }

    /// The kernel item that the row number `n` of the waiting ones waited for has entered (`d`: the definition, if it is one): the row stands for it from now on. It keeps its
    /// place, its name and its hash, which was the file's word for this very item.
    /// `Err`: the item is not what the row said that it would be.
    #[expect(
        clippy::disallowed_methods,
        reason = "the cache's own code: it holds an item that has just been loaded to the row that stands for it"
    )]
    pub(crate) fn settle(
        &mut self,
        globals: &Globals,
        n: u32,
        d: Option<DefId>,
    ) -> Result<(), String> {
        use antt_terms::globals::DefBody;
        let kind = self.whether_it_waits_or_not(self.waiting(n).row).kind;
        use crate::scope::GlobalKind::{Field, Record};
        let d = d.filter(|_| !matches!(kind, Field { .. } | Record));
        let Some(d) = d else {
            return self.settle_a_member(globals, n);
        };
        let Waiting { row, sealed, .. } = *self.waiting(n);
        let (kernel, def) = (
            match sealed {
                true => KernelRef::Sealed(d),
                false => KernelRef::Def(d),
            },
            globals.def(d).expect("it has just come in"),
        );
        assert_eq!(def.name, self.waiting(n).name, "found by this name");
        let mut anew = (self.at(row) >= self.rows.len())
            .then(|| Box::new(self.set_aside_as(row).expect("filled").clone()));
        let cell = match &mut anew {
            Some(anew) => &mut **anew,
            None => self.row_mut(row),
        };
        assert_eq!(cell.kernel, KernelRef::Waiting(n), "a row is settled once");
        // (what `crate::artifact::enter_tables` asks of a row whose item is there when the row comes)
        if sealed != (def.body == DefBody::Sealed) {
            return Err(format!(
                "the row `{}` and the kernel's item differ on whether it is a sealed constant",
                cell.name
            ));
        }
        if cell.axiom && !def.body.is_assumed() {
            return Err(format!(
                "the row `{}` says that it is an axiom, but the kernel holds a body for it",
                cell.name
            ));
        }
        cell.kernel = kernel;
        let (in_a_block, axiom, name) = (
            !cell.module.blocks.is_empty(),
            cell.axiom,
            cell.name.clone(),
        );
        if def.body.is_assumed() {
            let prefix = def.name.strip_suffix(&*name).map(str::to_string);
            self.assumed.insert(d.0, (prefix, name));
            if axiom {
                self.axioms.insert(d.0);
            }
        }
        self.lists_the_row_of(row, kernel, in_a_block);
        let (now, at) = (self.stamp(), self.at(row));
        match anew {
            Some(anew) => {
                let settled = &self.common.waits(n).settled;
                assert!(settled.set((anew, self.this_load())).is_ok());
            }
            None => self.came[at].settled = Some((n, now)),
        }
        self.has_the_hash_that_was_stated(globals, row);
        Ok(())
    }

    /// From now on the definitions that come into `globals` are those of one module of an import graph, which is elaborated, and `numbering`
    /// has the numbers for them ([`crate::session::numbered`]). `None`: no such module is in hand any more, and whoever admits a definition
    /// has said what number it gets (`Globals::set_unfold_rank`).
    pub(crate) fn number_definitions(
        &self,
        globals: &mut Globals,
        numbering: Option<antt_text::binary::Numbering>,
    ) {
        self.numbers.set(numbering.map(|n| Numbers {
            first: n.first,
            last: n.last,
            counted: 0,
            upto: self.items_so_far(globals),
            place: 0,
        }));
        self.number_the_next(globals);
    }

    /// Tells the kernel the number of the definition that comes next (`antt_terms::globals::Def::unfold_rank`), and returns the numbers from that one
    /// on. It is called before each definition of a module that is elaborated goes to the kernel.
    /// The number has the definition's PLACE behind the module's number: how many definitions of the module the kernel holds by then. An id
    /// that was spent on something refused or withdrawn counts for nothing, and what is withdrawn is what came last, so that is the place
    /// that the definition has in the module's checked file, and the number that it gets where the file is loaded.
    /// `None`, and nothing is told, while no such module is in hand.
    #[expect(
        clippy::disallowed_methods,
        reason = "which of the ids that the module in hand has spent hold a definition: a count"
    )]
    pub(crate) fn number_the_next(
        &self,
        globals: &mut Globals,
    ) -> Option<antt_text::binary::Numbering> {
        let n = self.numbers.get()?;
        let since = match n.upto {
            usize::MAX => globals.tail().len(),
            upto => self.definitions_since(globals, upto),
        };
        let next = n.first + (u128::from(n.place) << 32) + n.counted + since as u128;
        globals.set_unfold_rank(next);
        Some(antt_text::binary::Numbering {
            first: next,
            last: n.last,
            after: next,
        })
    }

    pub(crate) fn numbers_by_place(&self) -> bool {
        self.numbers.get().is_some()
    }

    /// A top-level group begins.
    pub(crate) fn next_place(&self, globals: &Globals) {
        self.go_to_place(globals, self.place() + 1);
    }

    pub(crate) fn place(&self) -> u32 {
        self.numbers.get().map_or(0, |n| n.place)
    }

    pub(crate) fn go_to_place(&self, globals: &Globals, place: u32) {
        let upto = self.items_so_far(globals);
        let there = |n| Numbers {
            counted: 0,
            upto,
            place,
            ..n
        };
        self.numbers.set(self.numbers.get().map(there));
    }

    /// The number of a promise's symbol (0), holder (1) or constant (2).
    pub(crate) fn number_the_promised(&self, globals: &mut Globals, which: u128) {
        let n = self.numbers.get().expect("a module is in hand");
        globals.set_unfold_rank(n.first + (u128::from(n.place) << 32) + PROMISED + which);
    }

    /// On a hand: what it admits is numbered below the promise whose symbol has the number `symbol`, or above it.
    pub(crate) fn number_on_a_hand(&self, globals: &mut Globals, symbol: u128, above: bool) {
        self.numbers.set(Some(Numbers {
            first: symbol - PROMISED,
            last: u128::MAX,
            counted: if above { PROMISED + 3 } else { 0 },
            upto: usize::MAX,
            place: 0,
        }));
        self.number_the_next(globals);
    }

    /// Whether the run in hand has missed an item so far, or a name was looked up in a module that was left unopened.
    pub(crate) fn has_missed(&self) -> bool {
        (self.missed.borrow().as_ref()).is_some_and(|missed| !missed.is_empty())
            || self.asked_of_the_unopened.get().is_some()
    }

    /// What has come into the kernel since [`Table::what_came_stays`] was last called is other modules': it has no place among the definitions of the module in
    /// hand (`crate::by_need::Loader::enter`).
    pub(crate) fn others_came(&self, globals: &Globals) {
        if let Some(mut n) = self.numbers.get() {
            n.upto = self.items_so_far(globals);
            self.numbers.set(Some(n));
        }
    }

    /// What the kernel holds now stays: no group of the kernel's is open. So [`Table::number_the_next`] need not count it again.
    pub(crate) fn what_came_stays(&self, globals: &Globals) {
        if let Some(mut n) = self.numbers.get() {
            n.counted += self.definitions_since(globals, n.upto) as u128;
            n.upto = self.items_so_far(globals);
            self.numbers.set(Some(n));
        }
    }

    /// Of an item that the kernel holds: the module whose load on trust brought it ([`Table::took_on_trust`]); `None` if no such load did.
    pub(crate) fn taken_on_trust_with(&self, item: antt_terms::globals::ItemRef) -> Option<&str> {
        let (kind, id) = parts::kind_and_id(item);
        let number = self.common.load_that_brought[kind].get(id)?;
        self.common.on_trust.get(number as usize).map(|it| &**it)
    }

    /// What a check has LEFT in the table, with no number of this run in it: each entry under a kind and a stable name. It is for a test that holds a session over
    /// the cache to a fresh one (`crates/antt/tests/incremental_oracle.rs`). A group that is installed from its record, and a module that is loaded from its
    /// file, are entered by other code than a group that is elaborated. A later group asks the table, so installing, loading and elaborating must leave the same.
    /// Ask it only when the check has ended: it asks every row's hash, which is then kept ([`Table::rhash`]).
    ///
    /// The table is taken apart with every field named and no `..`: whoever adds a field must say here whether it is held, or why not.
    #[expect(
        clippy::disallowed_methods,
        reason = "the table's own code, asked after the end of a check, by a test"
    )]
    pub fn left_behind(&self, globals: &Globals) -> std::collections::BTreeMap<String, String> {
        use antt_text::copy::Referent;
        let Table {
            shared,
            // NOT HELD YET: the index of functions by cases, which decides how a stuck eliminator is displayed. It is made from the kernel's items, and keeps what it
            // read of a definition that was later withdrawn. By design not the same: which items this run did not check, and what a run by need has not entered.
            // A tactic's code: its row's hash holds the identity that stands for it
            common: _,
            log: _,
            #[cfg(test)]
                rows_walked_by_place: _,
            // of the module in hand: set again for the next. What it gives is in each definition, which the test compares
            numbers: _,
            // of the module, the group or the run in hand: set again for the next
            missed: _,
            asked_of_the_unopened: _,
            asked_around: _,
            instances_in_scope: _,
            holes_of_the_group: _,
            supposed: _,
            in_a_trial: _,
            home: _,
            implicits_shown: _,
            header: _,
            header_rebound: _,
            group_bound: _,
            now: _,
            cut: _,
            promised_looks: _,
            // the bookkeeping of `Table::watch_rows`
            watch: _,
            watches: _,
            noted: _,
            noted_here: _,
            is_a_hand: _,
            is_loading: _,
            shown_to_the_hand: _,
            watched: _,
            watched_aside: _,
        } = self;
        let Shared {
            first: _,
            is_a_part: _,
            is_a_walks: _,
            // (switches and counters of antt-elab's own tests)
            #[cfg(test)]
                no_call_shown: _,
            rows: _,
            // (names and hashes that are worked out from the rows when they are asked for)
            memo: _,
            // (for bodies that are checked on other threads, while they are)
            came: _,
            promised: _,
            promised_names: _,
            out_of_turn: _,
            came_lately: _,
            assumed: _,
            axioms: _,
            // (a sort's entry is in the hash of the sort's row)
            derived: _,
            // the prelude's ids, set before any module is checked
            prim: _,
            fields: _,
            // by design not the same: a loaded declaration's signature is kept only in a run that writes it again. Only what writes saved files reads it
            data_sigs: _,
            // a switch of the run
            keeps_loaded_signatures: _,
            // made when the session starts, from the built-in modules alone
            native_warnings: _,
            // says where the built-in modules came from
            built_in_from_cache: _,
            native_children: _,
            // of the module in hand
            reaches_a_hole: _,
            // NOT HELD: the directory of data declarations. An entry goes by its row and the kernel's declaration alone, which are held, and every road fills rows by
            // `Table::fill`. It is keyed by numbers of the run
            data_dir: _,
            // an option of the session
            folds: _,
            heads: _,
            parts_of_the_goal: _,
            types_within: _,
            computed_types: _,
            normal_form_of: _,
            // NOT HELD: the order in which rows were filled. Across modules it goes by the order of loading; within a module it reaches the checked file, whose bytes
            // the test compares
            entered: _,
            entered_as: _,
            // (these three are asked below, item by item, as their readers ask them)
            in_blocks: _,
            rows_of_definitions: _,
            rows_of_other_items: _,
            // Of the module or the group in hand: each is set again for the next, or asked only under the module's own prefix, so no later module or group sees it.
            // (What is printed after a check reads `around`, `home` and `opened`.)
            reach: _,
            around: _,
            declared_parts: _,
            opened: _,
            declared_here: _,
            // which modules a host's entry has: names alone, and only a datum of a refusal's message goes by them
            modules_of_an_entry: _,
            // NOT HELD (transitional Layer 3a): in-memory, single-crate choice-sensitivity marks; Layer 3b moves these into `Global` + artifact envelope for cross-module persistence and oracle parity
            choice_marks: _,
        } = &**shared;
        let mut left: std::collections::BTreeMap<String, Vec<String>> = Default::default();
        let mut put = |kind: &str, name: &str, what: String| {
            left.entry(format!("{kind} {name}")).or_default().push(what);
        };
        let named = |g: GlobalId| self.stable_name(globals, g);
        let def_name = |d: u32| (globals.def(DefId(d))).map_or("?".into(), |d| d.name.to_string());
        for (g, row) in self.rows() {
            let name = named(g);
            put("row", &name, format!("{:?}", self.rhash(globals, g)));
            let item = match row.kernel {
                KernelRef::Def(d) | KernelRef::Sealed(d) | KernelRef::Field(d) => Referent::Def(d),
                KernelRef::Sort(s) => Referent::Sort(s),
                KernelRef::Con(c) => Referent::Con(c),
                KernelRef::Record(r) => Referent::Record(r),
                KernelRef::Set
                | KernelRef::Tactic(_)
                | KernelRef::Unadmitted
                | KernelRef::Waiting(_) => continue,
            };
            let or_none = |g: Option<GlobalId>| g.map_or("none".into(), |g| named(g).to_string());
            put("printed-by", &name, or_none(self.row_of_item(item)));
            put(
                "in-a-block",
                &name,
                or_none(self.row_in_a_block(row.kernel)),
            );
        }
        for (d, (module, declared)) in self.all_assumed() {
            put("assumed", &def_name(*d), format!("{module:?} {declared}"));
        }
        for (d, _) in self.all_assumed().filter(|(d, _)| self.is_an_axiom(**d)) {
            put("axiom", &def_name(*d), String::new());
        }
        for ((record, k), g) in self.parts().flat_map(|part| part.fields.sorted()) {
            let record = (globals.record(*record)).map_or("?".into(), |r| r.name.to_string());
            put("field", &format!("{record} {k}"), named(*g).to_string());
        }
        // (two rows can have one stable name: which came first is a number of this run)
        (left.into_iter())
            .map(|(key, mut what)| {
                what.sort();
                (key, what.join(" | "))
            })
            .collect()
    }

    /// What a copier is told of the items' implicit positions (`antt_text::copy::Copier::knowing_implicits`). An answer is made from
    /// the item's row when it is asked for (a field's: from the row of its projection function `R.f`). The caller records each look through `note`, which is called whenever the item has a
    /// row, also when the row has no implicit position. A definition that antt derives for every data type (§6.7: `X.NoConfusion` and its kin) has no row. It takes the type's parameters as the type
    /// does, and what follows them is explicit, which is how a text is read (`Elab::derived_skeleton`): so its answer is made from the type's row, which is noted.
    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    pub fn telescopes<'a>(
        &'a self,
        globals: &'a Globals,
        note: impl Fn(GlobalId) + 'a,
    ) -> antt_text::copy::Telescopes<'a> {
        use antt_text::copy::{Position, Referent};
        #[expect(
            clippy::disallowed_methods,
            reason = "the table's own code: the caller records the look at a row through `note`, and records the read of a data type's declaration, which says how many parameters it has (`Seen::telescopes_read`)"
        )]
        let row_and_length = move |item| match (self.row_of_item(item), item) {
            (Some(g), _) => Some((g, usize::MAX)),
            (None, Referent::Def(d)) => {
                let sort = self.sort_that_derived(globals, d)?;
                let parameters = globals.data(sort.data)?.nparams();
                Some((self.row_of_item(Referent::Sort(sort))?, parameters))
            }
            (None, _) => None,
        };
        Box::new(move |item| {
            let (g, length) = row_and_length(item)?;
            note(g);
            let row = self.as_it_is(g)?;
            let telescope = &row.telescope[..length.min(row.telescope.len())];
            let parameters = match item {
                Referent::ConOfParameters(c) => globals.data(c.data)?.nparams(),
                _ if telescope.iter().all(Option::is_none) => return None,
                _ => 0,
            };
            let position = |(k, x): (usize, &Option<ImplicitBinder>)| match x {
                None => Position::Explicit,
                Some(x) => Position::Implicit {
                    name: x.into(),
                    told_by: determined::told_by(row.determined.get(k).copied().flatten()),
                },
            };
            let unnamed = Some(ImplicitBinder::in_braces("_"));
            let parameters = (0..parameters).map(|k| (telescope.len() + k, &unnamed));
            let all = parameters.chain(telescope.iter().enumerate());
            Some(all.map(position).collect())
        })
    }

    /// The data type for which `d` was derived, if it was (§6.7). Such a definition has no row, and takes the parameters
    /// of the `module _` blocks as its data type does (spec §4.12). It is named `X.…` after its data type `X`; a type
    /// that is found by that name is checked to list `d`.
    #[expect(
        clippy::disallowed_methods,
        reason = "a definition's name goes with which item it is, and the data type that is found by it is checked to list the definition: so the answer hangs on `d` alone"
    )]
    fn sort_that_derived(&self, globals: &Globals, d: DefId) -> Option<SortRef> {
        let name = &globals.def(d)?.name;
        name.rmatch_indices('.').find_map(|(dot, _)| {
            let antt_terms::globals::DataName::Sort(s) = globals.lookup_data(&name[..dot])? else {
                return None;
            };
            let entry = self.derived_for_sort((s.data.0, s.sort))?;
            entry.definitions().any(|x| x == d).then_some(s)
        })
    }

    /// The name that a text writes for `d` behind its data type, if `d` was derived for one that has a constructor of `d`'s own name ([`crate::names::given_way`]).
    /// The caller records the read of the type's declaration through `note`.
    #[expect(
        clippy::disallowed_methods,
        reason = "the table's own code: a definition's name goes with which item it is, and the caller records the read of the declaration"
    )]
    pub(crate) fn gave_way(
        &self,
        globals: &Globals,
        d: DefId,
        note: impl FnOnce(DataId),
    ) -> Option<String> {
        let sort = self.sort_that_derived(globals, d)?;
        note(sort.data);
        let decl = globals.data(sort.data)?;
        let (_, plain) = globals.def(d)?.name.rsplit_once('.')?;
        let taken = |name: &str| has_a_constructor_named(decl, sort.sort, name);
        taken(plain).then(|| crate::names::given_way(plain, taken))
    }

    /// The row by which a text names `item`, and the part of `whole`, the item's whole name, that is the whole name of that row's item. An item with a row goes by its own, and
    /// by all of `whole`. A definition that antt derives for a data type (§6.7) has no row, and a text names it behind its type's name, `N.Below`: it goes by the type's row.
    /// `None` for whatever else has no row: no text names it.
    #[expect(
        clippy::disallowed_methods,
        reason = "the table's own code: the data type's name is fixed by which item this is, and whoever looks at the row that is handed out records that"
    )]
    fn row_that_names<'w>(
        &self,
        globals: &Globals,
        item: antt_text::copy::Referent,
        whole: &'w str,
    ) -> Option<(GlobalId, &'w str)> {
        use antt_text::copy::Referent;
        match (self.row_of_item(item), item) {
            (Some(g), _) => Some((g, whole)),
            (None, Referent::Def(d)) => {
                let sort = self.sort_that_derived(globals, d)?;
                let its = &globals.data(sort.data)?.sorts.get(sort.sort as usize)?.name;
                let row = self.row_of_item(Referent::Sort(sort))?;
                Some((row, whole.get(..its.len())?))
            }
            (None, _) => None,
        }
    }

    /// The byte of `whole`, the whole name of `item`, at which the name that a text uses for it begins; what stands before it is its module's name, or its named block's.
    /// It goes by the name in a row ([`Self::row_that_names`]): `None` where there is none. The caller records the look at the row through `note`.
    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    pub fn own_name_begins(
        &self,
        globals: &Globals,
        item: antt_text::copy::Referent,
        whole: &str,
        note: impl FnOnce(GlobalId),
    ) -> Option<u32> {
        let (g, declared) = self.row_that_names(globals, item, whole)?;
        note(g);
        let row = self.as_it_is(g)?;
        let own = in_its_block(&row.name, row.kind);
        let module = declared.strip_suffix(own)?.strip_suffix('.')?;
        Some(module.len() as u32 + 1)
    }

    /// Whether the row by which a text names `item` ([`Self::row_that_names`]) is private to a module that is neither this one nor above it, so that no text of this module can name the item:
    /// what is derived for a private data type is as private as the type. The caller records the look at the row through `note`.
    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    pub fn named_by_a_row_that_is_private_elsewhere(
        &self,
        globals: &Globals,
        item: antt_text::copy::Referent,
        whole: &str,
        note: impl FnOnce(GlobalId),
    ) -> bool {
        let Some((g, declared)) = self.row_that_names(globals, item, whole) else {
            return false;
        };
        note(g);
        let kept = |row: &Global| self.keeps_from_here(declared, &row.name, row.kind);
        (self.as_it_is(g)).is_some_and(|row| row.private && kept(row))
    }

    /// Whether no text here can name the item `whole`, declared as `name` with no `pub`: it is of a module that is neither this one nor above it, or of a named block that is not around the place.
    pub(crate) fn keeps_from_here(&self, whole: &str, name: &str, kind: GlobalKind) -> bool {
        let outside = || self.home.short(whole) == whole || self.home.a_block_keeps(whole);
        !at_home(whole, name, &self.home.prefix)
            || (in_its_block(name, kind).len() < name.len() && outside())
    }

    /// The filled rows with their ids: those that were set aside, those on the shelves, and this part's, each by position.
    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    pub fn rows(&self) -> impl Iterator<Item = (GlobalId, &Global)> {
        self.rows_with(None)
    }

    /// Of the shelves, only that of `shelf`, if one is named.
    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    pub(crate) fn rows_with(
        &self,
        shelf: Option<crate::scope::FileId>,
    ) -> impl Iterator<Item = (GlobalId, &Global)> {
        let here = ((self.first..).map(GlobalId).zip(&self.rows))
            .filter_map(|(g, cell)| Some((g, self.as_it_stood(g, cell.get()?)?)));
        (self.rows_set_aside().chain(self.rows_on_shelves(shelf))).chain(here)
    }

    /// The rows of `file` by the place of the declared name and that name. A report's span and name
    /// are its declaring name's, so this ties a report to its kernel item ([`ByPlace::of`]).
    ///
    /// FOR antt's OWN TEXT IT CANNOT GIVE THE WRONG ROW. (1) A report that stands does so only at a
    /// declaring token. (2) Tokens do not overlap. (3) Each declares one row. (4) Whatever else antt
    /// itself generates has a row at a ZERO-WIDTH place, or under another file's id, or none. So
    /// whoever gives such a row a place with a width, and the name of the declaration there, breaks
    /// this.
    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    pub(crate) fn kernel_by_place(&self, file: crate::scope::FileId) -> ByPlace {
        #[cfg(test)]
        (self.rows_walked_by_place).set(self.rows_walked_by_place.get() + self.rows.len() as u64);
        let rows = self.rows_with(Some(file)).map(|(_, g)| g);
        ByPlace::of_rows(rows.filter(|g| g.site.file == file))
    }

    /// The definitions, data types and records that a text or a host declared among the rows of `file` filled since `mark`, in the order in which they were filled: each row's name, what
    /// kind of declaration it is, and its place. For the reports of a module that has just been loaded from its checked file, which has none of its own for them
    /// ([`Self::kernel_by_place_since`] finds each one's item again). The cost follows the number of those rows, not the size of the table.
    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    pub(crate) fn items_declared_since(
        &self,
        file: crate::scope::FileId,
        mark: RowMark,
    ) -> Vec<(String, crate::report::DeclKind, Span)> {
        use crate::report::DeclKind;
        #[expect(clippy::disallowed_methods, reason = "the table's own code")]
        let since = self.entered_since(mark);
        (since.iter())
            .filter_map(|g| self.as_it_is(*g))
            .filter(|g| g.site.file == file)
            .filter_map(|g| {
                let kind = match g.kernel {
                    KernelRef::Def(_) | KernelRef::Sealed(_) => DeclKind::Definition,
                    KernelRef::Sort(_) => DeclKind::Data,
                    KernelRef::Record(_) => DeclKind::Record,
                    _ => return None,
                };
                Some((g.name.clone(), kind, g.site.span))
            })
            .collect()
    }

    /// Like [`Self::kernel_by_place`], over only the rows of `file` filled since `mark`, in filling order. A row from before the mark does not count, admitted
    /// or refused. The cost follows the number of those rows, not the size of the table.
    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    pub(crate) fn kernel_by_place_since(
        &self,
        file: crate::scope::FileId,
        mark: RowMark,
    ) -> ByPlace {
        #[expect(clippy::disallowed_methods, reason = "the table's own code")]
        let since = self.entered_since(mark);
        #[cfg(test)]
        (self.rows_walked_by_place).set(self.rows_walked_by_place.get() + since.len() as u64);
        let filled = since.iter().filter_map(|g| self.as_it_is(*g));
        ByPlace::of_rows(filled.filter(|g| g.site.file == file))
    }

    /// Correct a filled row's name (a record's field becomes `R.f` once the record is admitted).
    ///
    /// # Panics
    /// If the row is not filled, or if its stable name or its interface hash has been asked for:
    /// both read the name, and are kept. (So does its record's hash, through `fields`, which the
    /// field joins only after this.)
    pub fn rename(&mut self, g: GlobalId, name: String) {
        let memo = self.memo_of(g);
        assert!(
            memo.name.get().is_none() && memo.rhash.get().is_none(),
            "internal error: row {} of the elaborator's table was to be renamed `{name}` after the cache had asked for its name or its interface hash; this is a bug in antt, not in the file being checked: please report this",
            g.0
        );
        self.row_mut(g).name = name;
    }

    /// `passes` as text, with its rows by their stable names.
    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    pub(crate) fn passes_said(&self, globals: &Globals, passes: &ast::Passes) -> String {
        passes.text(&|row| self.stable_name(globals, GlobalId(row)).to_string())
    }

    /// The row's STABLE name, by which cache keys and recorded reads refer to it (ids differ from
    /// run to run; [`crate::incr::row_name`]). It is a function of the row, of its sort's or record's
    /// row, and of the kernel's item, so it is worked out once, for as long as the table lives.
    pub fn stable_name(&self, globals: &Globals, g: GlobalId) -> std::sync::Arc<str> {
        self.looks_at(g);
        let name = &self.memo_of(g).name;
        std::sync::Arc::clone(
            name.get_or_init(|| self.unwatched(|| crate::incr::row_name(self, globals, g))),
        )
    }

    /// Where the hashes of the session's kernel items are kept, each from when it is first asked for
    /// (`antt_text::digest`): for code that is handed this and not the table. They are the CACHE's: they cover the names of
    /// bound variables, which content hashes leave out (`antt_text::digest::Digests::with_bound_names`).
    pub fn digests(&self) -> &antt_text::digest::Digests {
        &self.common.digests.0
    }

    /// The cache's hashes ([`Table::digests`]) of what `globals`, the session that the rows stand for, has published.
    pub fn hashes<'a>(&'a self, globals: &'a Globals) -> antt_text::digest::DigestsOf<'a> {
        self.common.digests.0.of(globals)
    }

    /// Lets several threads make those hashes before they are asked for.
    pub(crate) fn hashes_ahead<'a>(&'a self, globals: &'a Globals) -> antt_text::digest::Ahead<'a> {
        self.common.digests.0.ahead(globals)
    }

    /// The hash of the row's interface record ([`crate::incr::key::rhash`]), worked out once, for as
    /// long as the table lives. WHEN IT MAY BE ASKED: besides the row, the hash reads its sort's,
    /// record's and fields' names, `derived` (of a sort), `fields` (of a record) and the kernel's
    /// item, and an answer given before those are complete would stick. So: once the row's group has ended or its module is
    /// loaded; a sort of the prelude's, whose `derived` is written after all its groups, once the
    /// prelude is done (nothing asks before: the prelude does not record).
    ///
    /// A `ruleset`'s hash reads its members' hashes, and sets nest as deep as a text likes. So those are worked out
    /// first, by a loop with a work list, and the hash itself only looks them up ([`Table::rhash_worked_out`]).
    pub fn rhash(&self, globals: &Globals, g: GlobalId) -> antt_text::hash::Digest {
        self.looks_at(g);
        let known = |x: GlobalId| self.memo_of(x).rhash.get().copied();
        if let Some(kept) = known(g) {
            return kept;
        }
        let mut todo = vec![g];
        let mut opened: crate::hash::Set<GlobalId> = crate::hash::Set::new();
        while let Some(&x) = todo.last() {
            if known(x).is_some() {
                todo.pop();
                continue;
            }
            let members = self.unwatched(|| self.get(x).set.iter().map(|e| e.member));
            let waiting: Vec<GlobalId> = members.filter(|m| known(*m).is_none()).collect();
            if waiting.is_empty() {
                self.its_item_is_in_view(globals, x);
                let rhash = &self.memo_of(x).rhash;
                rhash.get_or_init(|| self.unwatched(|| crate::incr::key::rhash(self, globals, x)));
                todo.pop();
                continue;
            }
            // (A set lists what was declared before it, so no set reaches itself: once its members are worked out, none is waiting.)
            assert!(
                opened.insert(x),
                "internal error: a `ruleset` lists itself, through its members; this is a bug in antt, not in the file being checked: please report this"
            );
            todo.extend(waiting);
        }
        known(g).expect("worked out above")
    }

    /// The row of an instance in scope, which the watch does not see.
    pub(crate) fn instance_in_scope(&self, g: GlobalId) -> &Global {
        self.unwatched(|| self.whether_it_waits_or_not(g))
    }

    /// The hash of a set's member, while the set's own is worked out: [`Table::rhash`] has seen to it.
    pub(crate) fn rhash_worked_out(&self, g: GlobalId) -> antt_text::hash::Digest {
        *(self.memo_of(g).rhash.get())
            .expect("a set's members are hashed before the set: Table::rhash")
    }

    /// The first filled row, in table order, for which `wanted` is true, with its id. The watch notes
    /// it as it notes a row from [`Table::get`]. `wanted` sees every filled row before that one, and
    /// those are not noted: let it look at nothing but what tells the wanted row apart.
    #[track_caller]
    pub fn find_row(&self, wanted: impl Fn(&Global) -> bool) -> Option<(GlobalId, &Global)> {
        #[expect(clippy::disallowed_methods, reason = "the table's own code")]
        let found = self.rows().find(|(_, g)| wanted(g));
        if let Some((id, _)) = found {
            self.note(id, std::panic::Location::caller());
            self.looks_at(id);
        }
        found
    }

    /// What the row stands for in the kernel, and nothing else of the row: which item, of what
    /// kind, or that it was not admitted. It is outside the watch ([`Table::watch_rows`]), so each
    /// use says why it needs no read (crates/antt-elab/clippy.toml). Panics as [`Table::get`] does.
    pub fn kernel_of(&self, g: GlobalId) -> KernelRef {
        self.unwatched(|| self.get(g).kernel)
    }

    /// From here to [`Table::rows_watched`], note each row that [`Table::get`] or [`Table::find_row`]
    /// hands out. When a recorded group is admitted, each row noted must be its own, the prelude's or
    /// the derivation library's, or among its recorded reads.
    pub(crate) fn watch_rows(&self) {
        self.watched.borrow_mut().clear();
        self.rows_watched_aside();
        self.watches.set(self.watches.get() + 1);
        self.watch.set(self.watches.get());
    }

    /// The watch that runs, if the row of `g` is set aside.
    pub(crate) fn watch_over_others(&self, g: GlobalId) -> Option<u64> {
        (self.at(g) >= self.rows.len()).then(|| self.watch.get())
    }

    /// The rows noted since [`Table::watch_rows`]; the watch ends.
    pub(crate) fn rows_watched(&self) -> Watched {
        self.watch.set(0);
        self.watched.take()
    }

    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    fn note(&self, g: GlobalId, at: &'static std::panic::Location<'static>) {
        let watch = self.watch.get();
        // (no watch running, or an id that no name has, which `get` then refuses with a message)
        let noted = match self.noted.get(self.at(g)) {
            _ if watch == 0 => return,
            Some(noted) => noted.replace(watch),
            None if self.is_a_hand || self.is_a_part || self.common.shelf(g).is_some() => {
                (self.noted_here.borrow_mut().insert(g, watch)).unwrap_or(0)
            }
            None => return,
        };
        if noted != watch {
            let list = [&self.watched, &self.watched_aside][usize::from(watch & ASIDE != 0)];
            list.borrow_mut().push((g.0, at));
        }
    }

    /// [`Self::unwatched`], for looks outside this file that are meant to be no reads of anybody's: those that make the words of a refusal's two
    /// sides, and those of a check that runs in test builds alone. Each use says what of those looks can reach anything that is saved
    /// (crates/antt-elab/clippy.toml).
    /// They are noted apart, for a refusal that is kept ([`Self::rows_watched_aside`]).
    pub(crate) fn with_the_watch_set_aside<R>(&self, f: impl FnOnce() -> R) -> R {
        let watch = self.watch.get();
        self.watched_as(if watch == 0 { 0 } else { watch | ASIDE }, f)
    }

    /// The rows noted apart since [`Table::watch_rows`].
    pub(crate) fn rows_watched_aside(&self) -> Watched {
        self.watched_aside.take()
    }

    fn unwatched<R>(&self, f: impl FnOnce() -> R) -> R {
        self.watched_as(0, f)
    }

    /// `f` under the watch `watch` (0: none), and the one that ran put back however `f` ends.
    fn watched_as<R>(&self, watch: u64, f: impl FnOnce() -> R) -> R {
        struct PutBack<'t>(&'t Table, u64);
        impl Drop for PutBack<'_> {
            fn drop(&mut self) {
                self.0.watch.set(self.1);
            }
        }
        let _put_back = PutBack(self, self.watch.replace(watch));
        f()
    }

    #[expect(clippy::disallowed_methods, reason = "the table's own code")]
    fn memo_of(&self, g: GlobalId) -> &RowMemo {
        if let Some(shelf) = self.common.shelf(g) {
            return &shelf.row(g).memo;
        }
        // (an id that no name has: `get` says so in words)
        let (part, at) = self.part(g);
        part.memo.get(at).unwrap_or_else(|| {
            self.get(g);
            unreachable!("a row without its memo")
        })
    }

    fn row_mut(&mut self, g: GlobalId) -> &mut Global {
        let at = self.at(g);
        (self.rows.get_mut(at).and_then(RowCell::get_mut)).unwrap_or_else(|| {
            panic!(
                "internal error: row {} of the elaborator's table was to be corrected and is not filled; this is a bug in antt, not in the file being checked: please report this",
                g.0
            )
        })
    }

    #[cfg(test)]
    pub(crate) fn swap_rows(&mut self, a: usize, b: usize) {
        self.rows.swap(a, b);
        self.memo.swap(a, b);
        self.came.swap(a, b);
        self.noted.swap(a, b);
    }

    /// The cells themselves, and the ids of the filled ones in the order they were filled, for
    /// the directory of data declarations (`crate::directory`).
    pub(crate) fn cells(&self) -> (u32, &[RowCell], &[GlobalId]) {
        (self.first, &self.rows, &self.entered)
    }
}

// ------------------------------------------------------------------------ per-declaration state

/// A goal left by a hole (spec §7.2): the report's own record, built here.
pub use crate::report::Goal;
use crate::report::{Entry, Face, Shown};

/// A face as a goal lists it (`Elab::face_terms`): its cofibration read back in the goal's
/// context, its value there, and [`shows::PFace::call`] there.
pub(crate) type GoalFace = (TmId, TmId, Option<TmId>);

/// What a print is told of the types of some variables, each by its level.
type TypesAtSight = Vec<(usize, Option<antt_text::copy::TypeHead>)>;

/// The variables of a context as a display named them, by level, for a later print by the same names: each one's name, whether it
/// is the very name that the reader writes the variable by, or, in a goal's record, the name of a line that shows its type,
/// what stands at the head of its type or, where that tells more, the whole type or as much of it as is at hand, and whether no text can name it
/// (`antt_text::copy::Variables`).
#[derive(Clone, Debug, Default)]
pub struct ContextNames {
    pub names: Vec<String>,
    pub written: Vec<bool>,
    pub records: Vec<Option<antt_text::copy::TypeHead>>,
    /// no text can name the variable where the goal or the message stands (`antt_text::copy::Variables::cannot_be_written`)
    pub unwritable: Vec<bool>,
    /// what the variable is
    pub kinds: Vec<LevelKind>,
    /// `antt_text::copy::Variables::is_an_instance`
    pub instances: Vec<bool>,
    /// the levels of the instance variables of which `instances` says no
    pub other_instances: Few<u32>,
    /// `antt_text::copy::Variables::is_found_again`
    pub found_again: std::sync::Arc<[antt_text::copy::Found]>,
    /// `antt_text::copy::Variables::faces_bear_on_instances`
    pub faces_bear: bool,
    /// `antt_text::copy::Variables::stands_under_a_face`
    pub under_a_face: Vec<TmId>,
    /// the telescope by which the text reads a call of the variable, if it is a function that is being defined (`antt_text::copy::Variables::telescope`). The list ends at the
    /// last such variable.
    pub telescopes: Vec<Option<std::sync::Arc<[antt_text::copy::Position]>>>,
    /// In a goal's record: [`ContextVariables`]. For what a refusal's sides compute to: those of them that the quoted sides or their variables' types name ([`shows::Elab::tell_the_sides_their_variables`]). Empty elsewhere.
    pub variables: ContextVariables,
    /// In a goal's record: the variables that have a line there, "(not in scope)", and that no text can name, each by its level, with its type, a term over the whole
    /// context. One of them may stand for an implicit argument that is not written (`shown_calls::Index::fill`). Empty elsewhere.
    pub unnameable: Vec<(u32, TmId)>,
    /// the `where` functions whose calls are shown by name
    pub helpers: Vec<shown_helpers::Helper>,
    /// in a goal's record: the levels of the variables whose types were too large to write out. Empty elsewhere.
    pub too_large: Vec<u32>,
    /// The variables that no text can name where the print stands, that are shown apart from their own names, and whose own names the TEXT wrote (`LiveBinder::written`: further out, say; not one that
    /// is only declared so): each by its level, with that name, and whether a name with no entry hides it. Nearly always empty, and thin.
    pub written_elsewhere: Few<(u32, String, bool)>,
    /// `antt_text::copy::ByLevel::parts`
    pub parts: Few<(u32, antt_text::copy::PartOf)>,
}

impl ContextNames {
    fn of(scope: &crate::live_scope::LiveScope<'_>, depth: usize) -> ContextNames {
        ContextNames {
            names: (0..depth).map(|l| scope.name(l).to_string()).collect(),
            written: (0..depth)
                .map(|l| scope.written_by(l, scope.name(l)))
                .collect(),
            records: (0..depth).map(|l| scope.record(l)).collect(),
            unwritable: (0..depth).map(|l| !scope.writable(l)).collect(),
            kinds: (0..depth).map(|l| scope.kind_of(l)).collect(),
            instances: (0..depth)
                .map(|l| scope.instance(l) == Some(true))
                .collect(),
            other_instances: (0..depth as u32)
                .filter(|l| scope.instance(*l as usize) == Some(false))
                .collect::<Vec<_>>()
                .into(),
            found_again: scope.found_again.clone(),
            faces_bear: scope.faces_bear,
            under_a_face: scope.under_a_face.clone(),
            telescopes: by_level(
                (0..depth)
                    .map(|l| (Lvl(l as u32), scope.telescope_of(l)))
                    .filter(|(_, telescope)| telescope.is_some()),
            ),
            variables: Default::default(),
            unnameable: Default::default(),
            helpers: Default::default(),
            too_large: Default::default(),
            written_elsewhere: (0..depth)
                .filter(|&l| !scope.writable(l))
                .filter_map(|l| {
                    let (own, lost) = (scope.facts(l), scope.lost_its_name(l));
                    ((own.written || lost) && *own.hint != *scope.name(l))
                        .then(|| (l as u32, own.hint.to_string(), lost))
                })
                .collect::<Vec<_>>()
                .into(),
            parts: (0..depth)
                .filter_map(|l| Some((l as u32, scope.part_of(l)?)))
                .filter(|(_, part)| !scope.writable(part.0 as usize))
                .map(|(l, part)| (l, part.clone()))
                .collect::<Vec<_>>()
                .into(),
        }
    }

    /// What a later print by these names is told of the variables, beside the names.
    pub(crate) fn by_level(&self) -> antt_text::copy::ByLevel<'_> {
        antt_text::copy::ByLevel {
            written: &self.written,
            records: &self.records,
            unwritable: &self.unwritable,
            instances: &self.instances,
            found_again: &self.found_again,
            faces_bear: self.faces_bear,
            under_a_face: &self.under_a_face,
            telescopes: &self.telescopes,
            parts: &self.parts,
        }
    }

    /// The names under which the printed term `text` shows variables of this context that the source cannot name where the print stands, in the
    /// order in which it shows them. It goes by the nodes that the print writes, not by the term: an implicit argument that is
    /// left out shows nothing.
    /// (The match is by name. That is safe: the copier keeps the binders of a term off every name of the context.)
    /// `made_for`: what the elaborator made the variable at a level for ([`shows::Cx::made_for`]).
    /// `blank_at`: where the text binds the variable at a level as `_` ([`shows::Cx::blank_that_binds`]).
    /// (Out of line, as [`shows::Elab::shown`] is.)
    #[cold]
    #[inline(never)]
    pub(crate) fn not_in_scope_in(
        &self,
        text: &Part,
        made_for: &dyn Fn(Lvl) -> Option<MadeFor>,
        blank_at: &dyn Fn(Lvl) -> Option<Span>,
    ) -> Few<NotInScope> {
        let Part::Term(copy) = text else {
            return Few::default();
        };
        let shown = antt_text::show::variables_shown(antt_text::show::Syntax::Surface, copy);
        // (a function that is shown by the name which the text calls it by is in scope, though it cannot stand alone: `LiveBinder::applied_only`)
        let level = |shown: &str| {
            (self.names.iter().zip(&self.unwritable).zip(&self.written))
                .position(|((name, unwritable), written)| *unwritable && !written && name == shown)
        };
        let found: Vec<NotInScope> = (shown.into_iter())
            .filter_map(|name| {
                let level = level(&name)? as u32;
                let made_for = made_for(Lvl(level));
                // (Whether a NEARER binder hides it is sought: one at a higher level that is shown by that very name, and that the text can write.)
                let written_as = (self.written_elsewhere.iter())
                    .find(|(l, ..)| *l == level)
                    .map(|(_, own, lost)| {
                        let nearer = (self.names.iter().zip(&self.unwritable))
                            .skip(level as usize + 1)
                            .any(|(shown, unwritable)| !unwritable && shown == own);
                        Box::new((own.clone(), nearer || *lost))
                    });
                Some(NotInScope {
                    name,
                    level,
                    made_for,
                    blank: blank_at(Lvl(level)),
                    written_as,
                    instance: self.instances.get(level as usize) == Some(&true)
                        || self.other_instances.contains(&level),
                    dimension: self.kinds.get(level as usize) == Some(&LevelKind::Dim),
                })
            })
            .collect();
        found.into()
    }
}

/// A goal's context, assumed cofibration, boundary and type, printed by ONE assignment of
/// display names ([`shows::Cx::render`]).
pub(crate) struct Rendered {
    pub context: Vec<Entry>,
    /// [`Goal::opened`], [`Goal::opened_left_out`]
    pub opened: (Vec<Entry>, u32),
    /// [`Goal::records`]
    pub records: Vec<crate::report::RecordInScope>,
    /// the types of the fields in `records` that can be computed after the task: [`NfJob::fields`], and a record value that holds those types in that order
    pub field_types: Option<(Vec<(usize, usize)>, TmId)>,
    /// the same for those lines of `context` that are computed ([`NfJob::lines`])
    pub line_types: Option<(Vec<String>, TmId)>,
    /// a record value that holds the variables of `records`, in that order ([`NfJob::paths`])
    pub record_variables: Option<TmId>,
    pub unfolding: Vec<String>,
    pub cofibration: Option<String>,
    pub boundary: Vec<Face>,
    pub goal: Option<Shown>,
    /// the display name of every binder of the context, by level (hidden ones too), as the
    /// goal and the entries were printed — what a later print of the goal's normal form uses
    pub names: ContextNames,
    /// the goal's type as read back for display (before tidying): what its normal-form job
    /// re-evaluates, so that it is not read back again for that.
    pub goal_tm: Option<TmId>,
    /// the record as terms
    pub terms: Option<RecordTerms>,
    /// the `let`s that the record's types name, and those that they name in turn: each one's value, read back as `goal_tm` is, over the levels below the `let`'s; and that level
    pub lets: Vec<(TmId, u32)>,
}

/// A goal's record as the terms that it was printed from, with what it takes to print them again by the same names. A
/// metavariable may stand in a hole's record: the record is filled in when the declaration ends
/// ([`shows::Elab::finish_goal_records`]). A type in which a solution stands that may be shown as a variable then is held here with that
/// metavariable folded, while the first print shows its solution ([`shows::Cx::render`]).
#[derive(Clone, Debug)]
pub(crate) struct RecordTerms {
    /// one for each entry of [`Rendered::context`], in that order
    pub lines: Vec<LineTerms>,
    /// the goal's type as printed
    pub goal: Option<TmId>,
    /// the values that the boundary shows as terms
    pub faces: Vec<FaceTerms>,
    /// what else the record shows that can make it list a binder (assumptions, the faces' cofibrations, endpoints and patterns), each with the
    /// depth that it is scoped at. These keep their first texts
    pub beside: Vec<(TmId, u32)>,
    /// as [`Reprint`]'s
    pub names: ContextNames,
    pub place: Place,
    /// a metavariable stands in it
    pub open: bool,
    /// as [`NfSpec`]'s
    pub assumed: Vec<(TmId, u32)>,
    pub ambient: read_again::Ambient,
}

/// The value of one face of a goal's boundary ([`RecordTerms::faces`]).
#[derive(Clone, Debug)]
pub(crate) struct FaceTerms {
    /// which entry of [`Rendered::boundary`]
    pub at: usize,
    /// the value, at the context's depth
    pub value: TmId,
}

/// One line of a goal's context ([`RecordTerms::lines`]).
#[derive(Clone, Debug)]
pub(crate) struct LineTerms {
    /// the level of the context that it is for
    pub level: u32,
    /// its type, at the context's depth. A line whose type is too large to write out has none
    pub ty: Option<TmId>,
    /// its value, and the depth that the value is scoped at
    pub value: Option<(TmId, u32)>,
    /// the context defines it, whether or not the value is shown
    pub defined: bool,
    /// it is listed only while something shown mentions its binder
    pub if_mentioned: bool,
    /// its binder is anonymous, and has a name only while something shown mentions it
    pub anonymous: bool,
}

impl RecordTerms {
    /// The lines `at`, each with its type, if it has one.
    fn types_of(&self, at: &[usize]) -> Vec<(usize, TmId)> {
        (at.iter())
            .filter_map(|at| Some((*at, self.lines.get(*at)?.ty?)))
            .collect()
    }

    /// The values that `shown`, the goal of this record, shows too wide for a line.
    fn wide_values(&self, shown: &Goal) -> Vec<WideValue> {
        let lines = (self.lines.iter().zip(&shown.context).enumerate())
            .filter(|(_, (_, e))| crate::report::value_is_wide(e))
            .filter_map(|(at, (line, _))| Some((ValueOf::Line(at), line.value?, line.ty)));
        let depth = self.names.names.len() as u32;
        let faces = (self.faces.iter())
            .filter(|face| (shown.boundary.get(face.at)).is_some_and(crate::report::face_is_wide))
            .map(|face| (ValueOf::Face(face.at), (face.value, depth), self.goal));
        (lines.chain(faces))
            .map(|(of, value, against)| WideValue { of, value, against })
            .collect()
    }
}

impl Rendered {
    /// The record of a goal whose type, or a face's value, is too large to show ([`shows::read_back_to_show`]): it says
    /// so, and has nothing else. A boundary with a face missing, or a context without its goal, would
    /// mislead. (A hypothesis that is too large says so in its own line.) It is the one record of a goal with a type that has no `goal_tm`.
    pub(crate) fn not_shown() -> Rendered {
        Rendered {
            context: Vec::new(),
            opened: Default::default(),
            records: Vec::new(),
            field_types: None,
            line_types: None,
            record_variables: None,
            unfolding: Vec::new(),
            cofibration: None,
            boundary: Vec::new(),
            goal: Some(Shown::text(GOAL_NOT_SHOWN.to_string())),
            names: ContextNames::default(),
            goal_tm: None,
            terms: None,
            lets: Vec::new(),
        }
    }
}

/// What it takes to show a goal's type in NORMAL form after the declaration's task (spec §7.2
/// `Shown.normal`; [`shows::Cx::normal_form_job`]): the type cannot be normalized inside the task —
/// unfolding everything is unbounded work, and its steps and memory would be
/// the declaration's — so the goal keeps its type as a TERM over its context
/// (read back from a value, so a `let` of the context is already seen through and its level is a plain variable to it, unless the
/// type was too large to write out and names the `let`: [`NfSpec::lets`]), and the session re-evaluates it in a small task of its
/// own with its own budget ([`NF_GOAL_STEPS`]), rebuilding the context level by level — term
/// variables, dimensions, cofibration variables, proofs — and re-assuming the faces the goal
/// stands under ([`NfSpec`]). `Err`: why this goal gets no normal form —
/// its type still mentions an unsolved metavariable or another hole
/// when the task ends (no fresh task can evaluate `?k`) — or, when empty, that the type is plainly
/// its own normal form and nothing is to be said.
#[derive(Clone, Debug)]
pub(crate) struct NfJob {
    /// which of [`shows::Elab::goals`] this is for
    pub goal: usize,
    pub spec: Result<NfSpec, String>,
    /// the goal's record as terms ([`Rendered::terms`]), until [`shows::Elab::finish_goal_records`] takes it
    pub record: Option<RecordTerms>,
    /// The texts of the goal's record that change once the metavariables solved since the hole was met are filled in:
    /// [`shows::Elab::finish_nf_jobs`] sets it for the goal's type and [`shows::Elab::finish_goal_records`] for the context, and those texts are
    /// printed again. It does not hang on `spec`: an unsolved metavariable may leave the goal without a normal form, and a type with
    /// nothing to unfold never had one to compute.
    pub reprint: Option<Reprint>,
    /// set when the job is not for a goal but for a side of a refusal; `goal` is then 0 for the
    /// first side and 1 for the second
    pub side: Option<NfSide>,
    /// Not empty when the job is for lines of [`Goal::records`]: each entry is an index into those and an index into that record's fields. `spec`'s term is then a record value that holds their types, in this order. Each line
    /// gets its type's computed form.
    pub fields: Vec<(usize, usize)>,
    /// The same for lines of [`Goal::context`], by their names. A job has these or `fields`.
    pub lines: Vec<String>,
    /// The job is for [`crate::report::RecordInScope::paths`]. `spec`'s term is then a record value that holds the variables of [`Goal::records`], in that order.
    pub paths: bool,
    /// The job is for [`crate::session::CheckOptions::normal_form_of`]. `spec`'s term is then a pair of the term and its type, or `*` for none.
    pub asked: Option<TermNoted>,
}

/// See [`NfJob::asked`].
#[derive(Clone, Debug)]
pub(crate) struct TermNoted {
    /// the entry that is to hold the answer
    pub info: Info,
    /// a call's task has filled in its solutions
    pub filled_in: bool,
}

/// One side of a refusal that quotes two terms, definitions not unfolded
/// ([`shows::Elab::compute_sides_later`]). After the task the session computes each side's normal form as
/// it does a goal's, and puts what the two show before the refusal's own sentence. One that stands alone is a type in which a
/// search has found nothing ([`shows::Elab::look_later_for_what_it_is_stuck_on`]): of that only the computed form is said, if it is much shorter.
#[derive(Clone, Debug)]
pub(crate) struct NfSide {
    /// where the refusal stands
    pub at: Span,
    /// the steps that the task had taken by then
    pub spent: u64,
    /// what the two sides are: "types", "indices"
    pub what: String,
    /// the word that tells this side from the other: "expected", "found"
    pub is: String,
    /// the side as the refusal's message quotes it. With `at`, this ties the job to its refusal: if
    /// elaboration went past that refusal and ended in another, the job is dropped
    pub quoted: String,
    /// the side as a term, over the refusal's context, definitions not unfolded. `session/words/asked.rs` walks the two sides'
    /// normal forms together. A side that is plainly its own normal form is walked as this term; and so are both sides
    /// where there is no pair of normal forms, because one was not computed or could not be
    pub term: TmId,
    /// the proposition symbols that are assumed where the refusal stands: an abstract definition unfolds there if all the
    /// symbols of its seal are among them or entailed by them. A normal form mentions no such definition. In a term as quoted one may stand
    /// folded, and the term does not wait for it
    pub assumed: Vec<DefId>,
    /// the abstract definition that the side's VALUE is stuck on at its head where the refusal stands, if it is stuck on one.
    /// A term as quoted may hide it: `Pick flag`, where `Pick` unfolds, is stuck on `flag`
    pub stuck_on: Option<DefId>,
    /// `term` names a `let` that holds the constant of an `unfold … in`, which does not compute there: the term does not show what it waits for
    pub names_a_held_form: bool,
    /// the refusal stands in a signature or in a `data` or `record` declaration, of which no trial is run
    pub in_a_signature: bool,
    /// the refusal comes of a comparison of these two sides that failed. Not so for an index that a refusal names because it was not
    /// known to be equal ([`shows::Elab::the_sides_were_not_found_to_differ`])
    pub differ: bool,
    /// the side holds a hole or something undetermined, be it only a level: it is not normalized (but see `session::long_sides`)
    pub open: bool,
    /// Of a side that stands alone: `quoted` is the print of `term` itself, not of a part of it.
    pub whole: bool,
    /// No side of a comparison and no type that was searched: a term that the refusal quotes ([`shows::Elab::to_show_computed`]). Or, with `is` given, a side's second job (`session::long_sides`).
    pub only_long: bool,
    /// Of such a term, if it is no longer than a line, and no tactic has shown it or one has asked for this: the quote stays, and what it computes to is told in a line of its own.
    pub told_beside: bool,
    /// The refusal is not the declaration's first, but one that the first holds ([`ElabError::and_also`]), and only its long terms are computed. Each such refusal has a number of its own, from 1.
    pub of_a_later_refusal: Option<usize>,
    /// A side that holds a hole or something undetermined is not normalized, and its job has no [`NfSpec`]. This is then
    /// the context that it stands over, as a later task can rebuild it: a part of the side in which no metavariable stands can still
    /// be computed there (`session/words/asked.rs`). Its `goal` is this side. `None` otherwise. `None` too where this side has
    /// nothing in it to compute, and where either side mentions the constant of an `unfold … in`.
    pub over: Option<NfSpec>,
    /// `what` and `is` as data, where the place that refuses gives them as data too ([`shows::Elab::the_sides_are`]): what the session then puts before the sentence is data as well
    /// ([`crate::matter::Added::WhatTheyCompute`])
    pub as_data: Option<(crate::matter::Compared, crate::matter::SideIs)>,
    /// Set if the term is no part of the refusal's words, but of the goal: what is told of it, once it is computed.
    pub part_of_the_goal: Option<Box<error::Related>>,
    /// With that: the term is not the part itself, whose job comes later, but the type of the binder of this number, or, with no number, its [`error::PartLeft::within`].
    pub is_around_the_part: Option<Option<usize>>,
    /// Not empty if the term is the type of these entries for the editor.
    pub of_hovers: Vec<Entered>,
}

impl NfSide {
    /// Whether `e` is the refusal that each of `jobs` has a side of, but for those of later refusals. (It is spelled once for them all: its terms may be long.)
    pub(crate) fn all_of(jobs: &[NfJob], e: &ElabError) -> bool {
        let said = std::cell::LazyCell::new(|| what_it_quotes(e));
        let of_it = |it: &NfSide| {
            it.of_a_later_refusal.is_some()
                || (it.at == e.span
                    && (it.part_of_the_goal.is_some()
                        || said.contains(&format!("`{}`", it.quoted))))
        };
        (jobs.iter()).all(|job| job.side.as_ref().is_some_and(of_it))
    }
}

/// The plain reading of what `e` found, and after it, whole and in backticks, each term of which it shows only a part.
fn what_it_quotes(e: &ElabError) -> String {
    let mut said = e.message.plain().finding();
    for part in e.message.found() {
        if let (Part::Clipped(..), Some(whole)) = (part, part.quoted_whole()) {
            said.push_str(&format!(" `{}`", &*whole.print()));
        }
    }
    said
}

/// `t`, if `literal` is a record of `t`'s fields, each under its own name or as such a record in turn, as `fill` gives it. `may_be(t.f)` must hold before the λs round `t.f` are removed, which walks `t` as a tree.
fn what_it_projects<S: termmap::Steps>(
    ts: &Terms,
    s: &mut S,
    same: &mut dyn FnMut(&mut S, TmId, TmId) -> bool,
    fill: &mut dyn FnMut(&mut S, TmId) -> TmId,
    may_be: fn(&Terms, TmId) -> bool,
    literal: TmId,
) -> Option<TmId> {
    s.probe();
    let Tm::Rec(fields) = ts.get(literal) else {
        return None;
    };
    let mut whole = None;
    for (label, value) in (0..fields.len()).map(|k| ts.field(fields, k)) {
        let value = fill(s, value);
        let mut value = what_it_projects(ts, s, same, fill, may_be, value).unwrap_or(value);
        // (`λ x y. t.f x y` is `t.f`)
        let (mut body, mut bound) = (value, 0);
        while let Tm::Lam(_, under) = ts.get(body) {
            (body, bound) = (under, bound + 1);
        }
        let function = (0..bound).try_fold(body, |applied, k| match ts.get(applied) {
            Tm::App(f, x) if ts.get(x) == Tm::Var(antt_terms::syntax::Ix(k)) => Some(f),
            _ => None,
        });
        if let Some(f) = function.filter(|f| matches!(ts.get(*f), Tm::Proj(..)) && may_be(ts, *f))
            && (0..bound).all(|k| !antt_text::print::occurs(ts, f, k))
        {
            value = (0..bound).fold(f, |f, _| termmap::subst0(ts, s, f, f));
        }
        match ts.get(value) {
            // (the one value of its type)
            Tm::Rec(none) if none.is_empty() => {}
            Tm::Proj(of, field) if field == label && whole.is_none_or(|it| same(s, it, of)) => {
                whole = Some(of);
            }
            _ => return None,
        }
    }
    whole
}

/// A term that has been shown, with its print.
#[derive(Clone)]
pub(crate) struct Printed {
    quoted: String,
    term: TmId,
    names: ContextNames,
    /// whether it is told as computed
    told_computed: bool,
    /// the part that is told of, and [`NfSide::is_around_the_part`]
    a_part: Option<Box<(error::PartLeft, Option<Option<usize>>)>>,
}

/// See [`NfJob::reprint`].
#[derive(Clone, Debug)]
pub(crate) struct Reprint {
    /// the goal's type with the solutions filled in (a term, as [`NfSpec::goal`] is), if that differs from the type as recorded
    pub goal: Option<TmId>,
    /// the lines of the context that stay, in order, if the context reads otherwise than as recorded
    pub lines: Option<Vec<LineAnew>>,
    /// the values of the boundary's faces that read otherwise than as recorded, as [`RecordTerms::faces`]
    pub faces: Vec<FaceTerms>,
    /// where `faces` has any: the goal's type as the record will show it, which they are held against (`antt_text::copy::Copier::holding`)
    pub faces_against: Option<TmId>,
    /// which of the terms above [`shows::Elab::bound_once`] has made
    pub bound: Vec<Bound>,
    /// The lines of the context whose text as recorded is too wide for a line, each by its entry as recorded, with its type as recorded: that type is laid out over
    /// lines (`report::Entry::ty_lines`).
    pub wide: Vec<(usize, TmId)>,
    /// The lines' and faces' values whose text as recorded is too wide for a line: they are laid out over lines (`report::Entry::value_lines`, `report::Face::lines`).
    /// These texts stay as they are.
    pub wide_values: Vec<WideValue>,
    /// the display names by level and the place ([`NfSpec::place`]) the goal was first printed by, and the level names as the task ends
    pub names: ContextNames,
    pub level_names: Vec<std::sync::Arc<str>>,
    pub place: Place,
    /// The context in which the record's types are read back, and those types whose texts stand as recorded: each line's by its entry, and the goal's.
    #[allow(clippy::type_complexity)]
    pub to_read: Option<(read_again::Around, Vec<(Option<usize>, TmId)>)>,
}

/// A value in a goal's record whose text is too wide for a line ([`Reprint::wide_values`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct WideValue {
    pub of: ValueOf,
    /// the value, and the depth that it is scoped at
    pub value: (TmId, u32),
    /// the type that it is held against, at the context's depth (`antt_text::copy::Copier::holding`)
    pub against: Option<TmId>,
}

/// Whose value a [`WideValue`] is: a line's of the context or a face's of the boundary, by its entry as recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ValueOf {
    Line(usize),
    Face(usize),
}

/// A term of a [`Reprint`] that [`shows::Elab::bound_once`] has made, with the term that it made it of. Whether a print is fit to be pasted is settled by the
/// printer: it leaves an implicit argument out, marks an item that cannot be named, knows an `elim` by its shape. So the text of `term` is taken
/// only if it is no worse to paste than the text of `plain` (`session::bound_text_is_no_worse`).
#[derive(Clone, Debug)]
pub(crate) struct Bound {
    pub term: TmId,
    pub plain: TmId,
    /// `plain` is the term as recorded, whose text stands already
    pub as_recorded: bool,
}

/// A line of a goal's context that is still listed once the record is filled in ([`Reprint::lines`]).
#[derive(Clone, Debug)]
pub(crate) struct LineAnew {
    /// which entry of the context as recorded
    pub at: usize,
    /// its type with the solutions filled in and its blanks bound ([`shows::Elab::bound_once`]), if that differs
    pub ty: Option<TmId>,
    /// the same of its value, with the depth that the value is scoped at
    pub value: Option<(TmId, u32)>,
    /// where `value` is given: the line's type, at the context's depth, with the solutions filled in, which the value is held against (`antt_text::copy::Copier::holding`)
    pub against: Option<TmId>,
    /// the value as recorded held the place of an `unfold … in` that waited, so the source has that form
    pub held_a_form: bool,
    /// its binder is anonymous and nothing shown mentions it any more: it reads `_`
    pub unnamed: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct NfSpec {
    /// the context's depth
    pub depth: u32,
    /// what each level of the context binds, so the small task can rebuild it: a term variable
    /// (a `let` too — the type was read back, its value seen through), a dimension, a
    /// cofibration variable, or the proof of a hypothesis (whose face, unless it already held
    /// where it was introduced, is among `assumed`)
    pub kinds: Vec<LevelKind>,
    /// the faces the goal stands under, each a cofibration clause read back at the depth it was
    /// assumed at ([`shows::Cx::assuming`]), outermost first: re-assumed at that depth in the rebuild
    pub assumed: Vec<(TmId, u32)>,
    /// the goal's type read back at `depth` (metavariables filled in as far as solved when the
    /// task ends: [`shows::Elab::finish_nf_jobs`])
    pub goal: TmId,
    /// the written `let`s that `goal` names, and those that they name in turn, lowest first: the definition as [`Rendered::lets`] has it, or else as it was elaborated, a term over
    /// the levels below the `let`'s, and that level. The rebuild defines them. (Filled in as `goal` is.)
    pub lets: Vec<(TmId, u32)>,
    /// the levels of those `lets` that the text can write, lowest first
    pub named: Vec<u32>,
    /// The names that `goal` or a `let` names and that a match has defined, and the `let`s that hold the constant of an `unfold … in`: the value as the record shows it, a term over the whole context, and the name's level. In that term each
    /// such name is a variable, so `p ≔ (suc x, p.1)` computes `p.0` and leaves `p.1`. (Filled in as `goal` is.)
    pub opened: Vec<(TmId, u32)>,
    /// those names, or their projections, that are written for a constructor's value ([`shows::WrittenAs::Whole`]): terms over the whole context
    pub wholes: Vec<TmId>,
    /// the types of the term variables that `goal`, the `lets` and these types themselves name, lowest first: each a term over the levels
    /// below the variable's, and that level. The rebuild binds the variable at it, because a stuck `x @ r` or `out_s x` takes its boundary
    /// from the type of `x`. A variable that is not here is bound at a placeholder. (Filled in as `goal` is.)
    pub types: Vec<(TmId, u32)>,
    /// display names by level
    pub names: ContextNames,
    /// the declaration's level names, metavariable levels named
    pub level_names: Vec<std::sync::Arc<str>>,
    /// [`shows::Elab::place`]
    pub place: Place,
}

/// What one level of a goal's context binds ([`NfSpec::kinds`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelKind {
    Term,
    Dim,
    Cof,
    Prf,
}

/// The step budget of one goal's normal-form task ([`NfJob`]): generous for a type, far below
/// a declaration's; past it the goal says so instead of showing a normal form.
pub(crate) const NF_GOAL_STEPS: u64 = 200_000;

/// The step budget of the task that makes a hole's computed goal ([`crate::report::Goal::computed`]), and of the one for its context's lines: what the hole's author reads first. Late in a long program's proof,
/// one variable can take 300,000 steps to read.
pub(crate) const COMPUTED_GOAL_STEPS: u64 = 2_000_000;

/// The step budget of the task that unfolds one term of a refusal for a host, and of one that computes what a `use` line passes for a print.
pub(crate) const HEAD_STEPS: u64 = 16_384;

/// One entry of the info tree (spec §7.3, flattened): the type at `span` as elaborated there,
/// printed in its context — for a NAME occurrence, the name's type at that use (what the editor
/// shows as "the type under the current substitution" beside the declared signature); for any
/// other node, the type it was checked against or synthesized. Hover and `antt info` answer a
/// position with the smallest enclosing entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    pub span: Span,
    /// what stands there, for a reader who cannot go by `span`
    pub about: About,
    pub kind: InfoKind,
    pub ty: String,
    /// where `ty` names a variable of its context or an item, in the text's order
    pub names: Vec<NameIn>,
    /// if `ty` is cut (it then ends in [`antt_text::print::CUT_MARKER`]): by which bound
    pub cut: Option<crate::report::CutBy>,
    /// `None`: not known; such a record replaces the others of its node, and gives way to the next
    pub run: Option<Run>,
}

/// Where an [`Info`] was recorded. A text is read once in each copy of a catch-all clause and in each branch of a face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub(crate) copy: u32,
    /// a digest of what the branch assumes
    pub(crate) branch: u64,
    /// how many variables the context has
    pub(crate) depth: u32,
}

impl Info {
    /// Adds `it`, which stands for this record, to the readings of its node. It replaces what was read in its own branch, and beneath it, as under `[ φ ] →`: what stays is the type
    /// that the outermost rule checked the node against.
    pub(crate) fn add_reading<T>(&self, readings: &mut Vec<(Option<Run>, T)>, it: T) {
        readings.retain(|(run, _)| {
            run.zip(self.run).is_some_and(|(had, new)| {
                had.copy != new.copy || (had.branch != new.branch && had.depth <= new.depth)
            })
        });
        readings.push((self.run, it));
    }
}

/// What an [`Info`] is about. In a text `Info::span` says as much. A tree that a host built may hold many nodes and names at one span, so
/// whoever lays the types over a print of such a tree must go by this.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum About {
    /// this node of this arena ([`crate::ast::Ast::tree`]), as a whole
    Node(u32, TmRef),
    /// The name that heads this node of this arena. If the node is a name and no more, that is the node itself. If it applies an
    /// operator, it is the operator, and each part of the operator's name has such a record. If it calls a tactic, it is the tactic.
    Head(u32, TmRef),
    /// the name that this token is: a binder, or the label of a projection
    Name(TokIx),
    /// a formula, which a face or a node holds and which has no number of its own in the tree: only the span says where it stands
    Place,
}

/// Where a type is recorded: the place, and what stands there ([`shows::Elab::whole`], [`shows::Elab::head_of`], [`shows::Elab::name_at`]).
#[derive(Clone, Copy)]
pub struct At {
    span: Span,
    about: About,
}

/// The place at the beginning of the text ([`At::place`]): what a field of this type holds until something sets it.
impl Default for At {
    fn default() -> At {
        At::place(Span::at(0))
    }
}

impl At {
    /// The place `span`, at which stands neither a node nor a name of its own ([`About::Place`]).
    pub(crate) fn place(span: Span) -> At {
        At {
            span,
            about: About::Place,
        }
    }
}

/// The bounds within which the hover types of one checked file are printed whole, and what is left of the room that
/// they share. The tasks of the file's declarations hold it in turn.
#[derive(Clone)]
pub(crate) struct HoverRoom {
    left: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    limit: Option<usize>,
}

impl HoverRoom {
    pub fn new(bounds: crate::report::WholeTypes) -> HoverRoom {
        HoverRoom {
            left: std::sync::Arc::new(bounds.room.into()),
            limit: bounds.limit,
        }
    }

    /// The bytes that are left of the room.
    pub fn left(&self) -> usize {
        self.left.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Sets the bytes that are left of the room. (One thread elaborates the file that is recorded, so a read and
    /// the write that follows it need not be one step.)
    pub fn set_left(&self, bytes: usize) {
        self.left.store(bytes, std::sync::atomic::Ordering::Relaxed);
    }
}

/// A name in a printed type ([`Info::ty`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameIn {
    /// the bytes of the text at which the name is written
    pub at: std::ops::Range<u32>,
    pub of: Named,
}

/// What a name in a printed type refers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    /// a variable of the context: the byte of the elaborated file at which the name that binds it begins
    Variable(u32),
    /// a definition (a record's field among them), a data type (also where its eliminator is named), a record
    /// type or a constructor
    Item(KernelRef),
}

/// Where a printed type names an item or a variable of its context, in the text's order: the bytes, and the item
/// or the variable's level.
type Noted = Vec<(std::ops::Range<u32>, Result<Named, Lvl>)>;

/// `noted`, each variable by the place of the innermost written name that `reach` has for its level. One with no such name is left out. Where there is a variable
/// this looks through the binders in scope once.
fn names_in(noted: Noted, reach: &Reach) -> Vec<NameIn> {
    // (by level: the binder's number, and its place)
    let mut places: Map<u32, Option<(u32, u32)>> = (noted.iter())
        .filter_map(|(_, of)| Some((of.err()?.0, None)))
        .collect();
    if !places.is_empty() {
        for (nth, id, slot) in reach.surface.numbered() {
            if let Some(innermost) = slot.and_then(|(l, ..)| places.get_mut(&l.0)) {
                *innermost = (*innermost).max(id.place().map(|place| (nth, place)));
            }
        }
    }
    (noted.into_iter())
        .filter_map(|(at, of)| {
            let of = match of {
                Ok(item) => item,
                Err(lvl) => Named::Variable(places[&lvl.0]?.1),
            };
            Some(NameIn { at, of })
        })
        .collect()
}

/// What the elaboration of the entry file gathers beside its verdicts, for a command that goes on to write into the
/// file's text and elaborate that. Such a run keeps the file's declarations out of the cache's records.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Gather {
    #[default]
    Nothing,
    /// what each name of the text refers to
    Names,
    /// the names, and each blank ([`Filled`]); its solution only if it touches this span
    Fillings(Span),
    /// the names, and the types of the groups that touch this span
    Types(Span),
}

/// One blank of a declaration as its elaboration left it: where it
/// stands and what it was solved to. [`crate::fillings`] writes the solution as source text.
#[derive(Clone, Debug)]
pub struct Filled {
    pub blank: Blank,
    /// the function or constructor whose argument was omitted, by its declared name; empty for a
    /// `_`
    pub of: String,
    /// its row, unless it is of the declaration's own group
    pub head: Option<GlobalId>,
    /// where the text names it, by whatever name
    pub named: Option<NamedHead>,
    /// the blocks that the declaration stands in
    pub blocks: ModulePrefix,
    /// the omitted argument's binder in that signature; its name is empty for a `_`
    pub binder: ImplicitBinder,
    /// the `_`, or the application the argument was omitted from (as the metavariable's origin
    /// has it: [`meta::Origin`])
    pub site: Span,
    /// for each entry of the blank's context, outermost first (`solution` stands under one λ for
    /// each): the name by which text at the blank can write it and the byte where that name's
    /// binder is written; `None` if it has no such name there ([`shows::Cx::writable`])
    pub written: Vec<Option<(String, u32)>>,
    /// if there is a `solution`: for each entry likewise, the name that it was bound with (`*` for a
    /// proof). It tells which entries are proofs, and names an entry in a message. Text at the blank may
    /// not be able to write the entry by it: `written` has the name for that
    pub bound_as: Vec<String>,
    /// what it was solved to, with every solved metavariable filled in; `None` if it was not
    /// solved, still mentions something unsolved, is not under one λ for each of `written`, or met
    /// a resource limit (`at_a_limit`)
    pub solution: Option<TmId>,
    pub at_a_limit: bool,
    /// the declaration's level names, for printing a universe
    pub level_names: Vec<std::sync::Arc<str>>,
    /// the names that `use` lines have brought for items in `solution`, the best first
    pub by_lines: Vec<ByALine>,
    /// `solution` as a goal at the blank would show it, cut at [`crate::fillings::LONGEST`] bytes
    pub shown: Option<String>,
}

/// The name that heads an application, as the text has it.
#[derive(Clone, Debug)]
pub struct NamedHead {
    /// the name, or the one part of an operator between its two operands
    pub at: Span,
    /// `◌⊗◌` for `a ⊗ b`
    pub operator: Option<String>,
    /// how many leading parameters the name passes unwritten: those that a `use` line gives, or the blocks around
    pub passed: u32,
}

/// A name that a `use` line has brought for an item.
#[derive(Clone, Debug)]
pub struct ByALine {
    /// the item at its levels, as a term
    pub item: TmId,
    pub name: String,
    /// the terms that the name passes
    pub terms: Vec<TmId>,
    /// over how many variables of the blocks around they stand; none if the name passes other levels
    pub over: Option<u32>,
}

/// What kind of blank a [`Filled`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Blank {
    /// a written `_`
    Underscore,
    /// an implicit argument of a function, omitted
    Implicit,
    /// an implicit field of a constructor, omitted
    Field,
}

/// Which judgment produced an [`Info`] entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InfoKind {
    /// a name occurrence (a variable, global, constructor, field): its type at this use
    Name,
    /// a term checked against a type: that type
    Checked,
    /// a term whose type was synthesized: that type
    Synthesized,
    /// a projection `.f`, at its token: no type is printed for it (`ty` is empty), and the one entry of `names` is the
    /// field that it names, which only the elaborator knows. (A use of a name that an `open` brings is a projection too,
    /// whose token is the name in the `open`'s list.)
    Projection,
    /// a field's name in a record term, at its token: as for `Projection`. (Its type there is a `Name` entry of its own.)
    Label,
    /// a name that heads an application, once the application is elaborated: its type at this use, beside the
    /// `Name` entry that was made when the name was read
    HeadAtItsUse,
    /// the type that another entry at this place has, a line break, and its computed form, if that reads otherwise ([`crate::session::CheckOptions::types_within`], `computed_types`)
    Computed,
    /// the normal form of the term at this place ([`crate::session::CheckOptions::normal_form_of`])
    NormalForm,
    /// the same, in which proofs were left as they stand
    NormalFormButForProofs,
    /// why there is none
    NoNormalForm,
}

/// What a task was deciding when a resource limit stopped it ([`shows::Elab::deciding`]).
#[derive(Clone, Debug)]
pub(crate) enum Deciding {
    /// what a tactic says that it is doing
    Tactic(std::rc::Rc<dyn crate::tactic::Doing>),
    /// No question any more: a boundary comparison has failed and its two sides are being read back for the message. (Boxed: it is made only where a comparison has failed, and as the
    /// largest variant it would widen the frame of every function that keeps a [`DecidingGuard`].)
    Printing(Box<FailedFace>),
    /// no question any more: the mode switch's comparison has failed and its two types are being read back for the message
    PrintingTypes(FailedTypes),
    /// no question any more: a refusal of the declaration is finished, and more is being sought to say: one more sentence for it, or the other
    /// wrong parts of a record value or a tuple. While this is noted nothing takes its place ([`shows::Elab::deciding`],
    /// [`shows::Elab::deciding_from_here_on`]), but it may grow: whatever is asked or worded meanwhile serves only that
    Finished(Box<ElabError>),
}

/// The text at `at` has failed the mode switch's comparison of its type with the type expected of it, within `steps` steps of the
/// task (where a caller words the failure a second time, the count is taken then). Noted while the refusal's message is built: the read-back of the two types has steps of its own to take ([`SHOWN_STEPS`]).
/// The refusal's kind and place are known by then, and a limit met meanwhile does not take them away:
/// `session::limit_built` makes the refusal from this note.
#[derive(Clone, Debug)]
pub(crate) struct FailedTypes {
    pub(crate) at: Span,
    pub(crate) steps: u64,
}

impl From<FailedTypes> for Deciding {
    fn from(f: FailedTypes) -> Deciding {
        Deciding::PrintingTypes(f)
    }
}

/// A face on which a comparison has failed, of something with what the type requires there, with the cap or with another part of the same former, after `steps` steps of the task. Noted while
/// the refusal's message is built: the read-back of the two values has steps of its own to take ([`SHOWN_STEPS`]). What becomes of it: as for [`FailedTypes`].
#[derive(Clone, Debug)]
pub(crate) struct FailedFace {
    /// (a part of a message, which outlives the task: the refusal that is worded after a limit quotes it)
    pub(crate) face: Part,
    /// which two things were compared there
    pub(crate) compared: crate::matter::boundary_mismatch::ComparedOnAFace,
    /// where the refusal stands
    pub(crate) at: Span,
    pub(crate) steps: u64,
}

impl From<FailedFace> for Deciding {
    fn from(f: FailedFace) -> Deciding {
        Deciding::Printing(Box::new(f))
    }
}

impl Deciding {
    /// The words after "it stopped while".
    pub fn doing(&self) -> String {
        let question = match self {
            Deciding::Tactic(t) => t.what(),
            // (not reached: `session::limit_built` gives the refusal itself before it asks for these words)
            Deciding::Printing(_) | Deciding::PrintingTypes(_) => {
                return "writing an error message".to_string();
            }
            Deciding::Finished(_) => return "adding to a finished refusal".to_string(),
        };
        format!("deciding {question}")
    }

    /// What the question is for and the ways round it, for the end of the message.
    pub fn about(&self) -> String {
        match self {
            Deciding::Tactic(t) => t.about(),
            // (not reached, as in [`Self::doing`])
            Deciding::Printing(_) | Deciding::PrintingTypes(_) => String::new(),
            Deciding::Finished(e) => e.words().into_owned(),
        }
    }
}

/// Where a task leaves what it was [`Deciding`] when it stopped; it outlives the task.
pub(crate) type QuestionSink = std::rc::Rc<std::cell::RefCell<Option<Deciding>>>;

/// Where a task leaves the goals of the holes that it has met ([`shows::Elab::keep_goals_in`]).
pub(crate) type GoalSink = std::rc::Rc<std::cell::RefCell<Vec<Goal>>>;

/// Where a task leaves the first thing that it asked for and that was not admitted ([`shows::Elab::rests_on`], [`shows::Elab::keep_what_was_not_admitted_in`]).
pub(crate) type NotAdmittedSink = std::rc::Rc<std::cell::RefCell<Option<Box<ElabError>>>>;

/// When dropped, puts back what was noted before the question [`shows::Elab::deciding`] noted (nothing, or the
/// question it was asked inside), unless the thread is
/// unwinding: a resource-limit refusal reads the question as the unwind left it. (Inside a task, no unwind through the evaluator is
/// caught and survived.)
#[must_use = "what was noted before is put back when the guard is dropped"]
pub(crate) struct DecidingGuard {
    question: Option<QuestionSink>,
    /// what was noted when the guard was made (an enclosing question),
    /// restored when the guard is dropped
    enclosing: Option<Deciding>,
}

impl Drop for DecidingGuard {
    fn drop(&mut self) {
        if let Some(q) = &self.question
            && !std::thread::panicking()
        {
            q.replace(self.enclosing.take());
        }
    }
}

/// While this lives, a print that has no cap of its own has this bound, and not [`crate::report::TERM_CAP`].
#[must_use = "prints are whole again when the guard is dropped"]
pub(crate) struct Beginnings {
    bound: Rc<std::cell::Cell<Option<usize>>>,
    before: Option<usize>,
}

impl Drop for Beginnings {
    fn drop(&mut self) {
        self.bound.set(self.before);
    }
}

/// A list that is nearly always empty, in 8 bytes where a `Vec` takes 24.
// (the box is the point: a `Vec` takes 24 bytes, a `Box<[String]>` 16)
#[allow(clippy::box_collection)]
#[derive(Clone, Debug)]
pub struct Few<T>(Option<Box<Vec<T>>>);

/// [`Few`] names.
pub(crate) type FewNames = Few<String>;

impl<T> Default for Few<T> {
    fn default() -> Few<T> {
        Few(None)
    }
}

impl<T> std::ops::Deref for Few<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.0.as_deref().map_or(&[], Vec::as_slice)
    }
}

impl<T> From<Vec<T>> for Few<T> {
    fn from(all: Vec<T>) -> Few<T> {
        Few((!all.is_empty()).then(|| Box::new(all)))
    }
}

impl<T> Few<T> {
    fn push(&mut self, one: T) {
        self.0.get_or_insert_default().push(one);
    }

    /// Appends all of `more`.
    fn append(&mut self, more: Few<T>) {
        for one in more.0.into_iter().flat_map(|all| *all) {
            self.push(one);
        }
    }
}

impl<T: PartialEq> Few<T> {
    /// Appends each of `more` that is not yet listed.
    fn extend(&mut self, more: Few<T>) {
        for one in more.0.into_iter().flat_map(|all| *all) {
            let all = self.0.get_or_insert_default();
            if !all.contains(&one) {
                all.push(one);
            }
        }
    }
}

/// A variable of the context that a printed term shows and that the source cannot name where the print stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotInScope {
    /// the name that it is shown by
    pub name: String,
    /// its level in the context of the print
    pub level: u32,
    /// what the elaborator made it for, if the text has no binder for it at all
    pub made_for: Option<MadeFor>,
    /// where the text binds it as `_`, if it does
    pub blank: Option<Span>,
    /// Set where the variable is shown under a name other than its own and the text wrote its own name elsewhere: that name, and whether a nearer binder with the same spelling, which the text can write, hides it here.
    pub written_as: Option<Box<(String, bool)>>,
    /// it is known to be bound in `⦃ ⦄`
    pub instance: bool,
    /// it is known to be a dimension
    pub dimension: bool,
}

/// What the elaborator made a variable for that no binder of the text stands for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MadeFor {
    /// what a nested action `(← t)` of a `do` statement gave: the action's words
    AnAction(String),
    /// the open place of a section, `(◌⊕ b)`
    ASection,
    /// An argument that a function's clauses match, shown at a point that the match has not yet reached. The number is its position, counting from 1 and including implicit arguments.
    /// No printer sets this: a refusal of the compiler of matches adds it to what the printer listed (`shows/matches_sem/owned.rs`).
    AMatchedArgument(u32),
    /// A function whose clauses were being read, and which stood as a variable meanwhile: its name. For a refusal that is told when it stands so no more ([`shows::Elab::were_in_hand`]).
    AFunction(Name),
    /// An induction hypothesis that no pattern has named, at a leaf of a match: as [`Display`]'s `hypotheses_of` has it.
    AHypothesis(Option<Name>, bool),
    /// a variable that a host binds around its user's term, and lends under no name that can be written there
    AHostsOwn,
}

/// What an elaboration task's steps are spent on (`antt report`'s `steps.phases`, s7 §7.1). Each step
/// belongs to the innermost phase in progress: the unifier's run on a clause's right-hand side is
/// `Unification`'s, not `Terms`'. Except inside `Confirmation`, which is counted whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// the signature: its elaboration, its horizon, §4.11's determination
    Signature,
    /// terms: a definition's body, each clause's right-hand side, and whatever no other phase claims
    Terms,
    /// every run of the unifier, with the solving it sets off (§5): the mode switch's comparisons,
    /// and those that waited, run again
    Unification,
    /// the compiler of matches' own work. The steps of reading the bodies and the `where` blocks are `Terms`'
    Clauses,
    /// the check of antt's own work that reads each clause from its text, WHOLE: each clause's body
    /// elaborated a second time, with its unification and zonking, and the kernel's checks and comparisons
    Confirmation,
    /// replacing solved metavariables by their solutions (§5.7)
    Zonking,
}

impl Phase {
    pub const ALL: [Phase; 6] = [
        Phase::Signature,
        Phase::Terms,
        Phase::Unification,
        Phase::Clauses,
        Phase::Confirmation,
        Phase::Zonking,
    ];

    /// Its key in the report.
    pub fn name(self) -> &'static str {
        match self {
            Phase::Signature => "signature",
            Phase::Terms => "terms",
            Phase::Unification => "unification",
            Phase::Clauses => "clauses",
            Phase::Confirmation => "confirmation",
            Phase::Zonking => "zonking",
        }
    }
}

/// An elaboration task's steps by [`Phase`], in [`Phase::ALL`]'s order; they add up to the task's steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhaseSteps(pub [u64; Phase::ALL.len()]);

impl std::ops::AddAssign for PhaseSteps {
    fn add_assign(&mut self, other: PhaseSteps) {
        for (to, more) in self.0.iter_mut().zip(other.0) {
            *to += more;
        }
    }
}

/// What an elaboration task's evaluation did most, at most [`Spent::SHOWN`] rows of each
/// (`docs/elaborator/s7-report-and-formatter.md` §7.1).
/// It says where steps were spent, not whether what they computed was needed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Spent {
    /// the steps of the task (for a function run more than once, the reported run's; `DeclSteps::elaboration` adds the runs before it)
    pub of: u64,
    /// a definition by its kernel name, and how often its body was fetched; the most often first
    pub unfolded: Vec<(String, u64)>,
    /// what the text leaves out, in words; the place of the call that leaves it out; and the steps for which comparisons went on without
    /// it; the most first. Not shares of `of`: two rows can cover the same steps.
    pub solved_late: Vec<(String, Span, u64)>,
    /// the most steps first
    pub tactic_calls: Vec<DearCall>,
    /// the most steps first
    pub own_work: Vec<crate::report::OwnRow>,
}

/// A call of a tactic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DearCall {
    /// as the module that exports it names it
    pub tactic: String,
    pub at: Span,
    /// of the call's own work, which is what [`TACTIC_STEPS`] is held against
    pub steps: u64,
    /// at least once, if it was made several times
    pub gave_the_term: bool,
}

impl Spent {
    pub const SHOWN: usize = 5;
    /// A task of fewer steps than this leaves no [`Spent`]: nobody asks where so few went.
    pub const WORTH: u64 = 10_000;
}

/// What is told, outside the task that words it, of a comparison at which a run stopped or was refused.
#[derive(Default)]
pub(crate) struct ComparisonSink {
    /// the two types of the comparison that a limit stopped
    pub shown: std::cell::RefCell<Option<ShownComparison>>,
    /// the term's own type and the one expected of it, with what was solved by then; and, if a comparison that had been put off
    /// was being run again and is about another text, the place of that text
    pub by_then: std::cell::RefCell<Option<(Part, Part, Option<Span>)>>,
    /// the two calls whose comparison was not finished
    pub failed: std::cell::RefCell<Option<FailedAttempt>>,
    /// given to a second telling of a type mismatch: the place, and the expected and the found type as the refusal prints them.
    /// Where it comes to those two types, it compares them again and leaves where they part in `pointed` ([`refused`])
    pub point: std::cell::RefCell<Option<(Span, [String; 2])>>,
    pub pointed: std::cell::RefCell<Option<refused::Pointed>>,
}

/// How many steps the work of one call of a tactic may take, the terms that the user wrote inside the call left out.
/// A tactic tries things that may not work, and one such trial can be an evaluation that goes on for as long as the
/// task has steps. It lies above what the tactics' own counts of steps can add up to,
/// so that those speak first; but for `search` with `omega`'s share spent whole, and for a
/// `search` that goes on to the parts of its goal, each of which has those counts anew.
pub(crate) const TACTIC_STEPS: u64 = antt_tactics::CEILING;

/// Two folded calls of one definition whose arguments conversion compared and did not find equal, so that it unfolded both.
pub(crate) struct FailedAttempt {
    /// in the order in which a refusal shows the two types, where that is known
    pub calls: [antt_text::show::Term; 2],
    /// the place of the text that the comparison was about, if it was one that had been put off and was being run again
    pub again: Option<Span>,
    /// the steps that their comparison was given at the least
    pub given: u64,
}

/// A comparison's two sides as a message shows them ([`ComparisonSink::shown`]).
pub(crate) struct ShownComparison {
    /// the expected type and the term's own ([`shows::Elab::show_val`])
    pub expected: Part,
    pub actual: Part,
    /// the legend for them ([`shows::Elab::whose`]; empty when there is nothing to say)
    pub legend: error::Legend,
}

/// The source text a premise under a cofibration would elaborate: what is passed
/// over, with a note, if the cofibration can never hold there.
#[derive(Clone, Copy)]
pub(crate) enum Written<'t> {
    /// this term, under a face or hypothesis that is itself written
    Term(TmRef),
    /// this term, the `A`, `e` or `a` of a V form, under the form's `r = 0`
    InAV(TmRef),
    /// this term, checked at a partial type `[φ] → A`, under `φ`
    AtAPartialType(TmRef),
    /// this operator section, past a proof position of the type it is checked at
    Section(TmRef),
    /// these terms, in order, at least one, and other text besides
    TermsAnd(&'t [TmRef], More<'t>),
    /// this body of a tube of boundary terms in a constructor's face, under the tube's cofibration, which is written at the span.
    /// (The grammar of boundary terms has no `[ ]`, so a tube that can never hold is left out whole.)
    TubeInAFace(TmRef, Span),
}

/// What tells one source text from another across visits: its first term, as a node of an arena
/// (the arena given by its address).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct TextKey(usize, TmRef);

/// The text that stands under a cofibration besides the terms ([`Written::TermsAnd`]).
#[derive(Clone, Copy)]
pub(crate) enum More<'t> {
    /// a λ's binders after the proof position
    Binders,
    /// a clause's patterns after the proof position, and its `where` block if it has one, which is elaborated where the body
    /// is: the holes in that block
    Patterns(Option<&'t [(Span, Option<String>)]>),
    /// a telescope's binders after `[φ]`
    Telescope,
}

/// Source text passed over on one visit ([`shows::Elab::passed_over`]).
pub(crate) struct DeadText {
    /// its first term's span, where the note points
    at: Span,
    /// how it comes to stand under the cofibration, what becomes of it, and what to write so that the note goes,
    /// in the note's words
    stands: &'static str,
    becomes: &'static str,
    remedy: &'static str,
    /// the cofibration that could not hold, as it read on that visit
    shown: String,
    /// what the branch of that visit assumed, if anything
    assumed: Option<String>,
}

/// The words that every note of [`DeadText::message`] has. No other note made while a declaration is elaborated has them.
const NEVER_HOLDS: &str = "that can never hold here";

impl DeadText {
    /// The note's words, for text that no visit elaborated.
    fn message(&self) -> String {
        let shown = &self.shown;
        let why = match &self.assumed {
            Some(assumed) => format!("with `{assumed}` assumed it reads `{shown}`"),
            None => format!("it reads `{shown}`"),
        };
        let (stands, becomes, remedy) = (self.stands, self.becomes, self.remedy);
        format!(
            "{stands} {NEVER_HOLDS} ({why}), so it is not checked or used: {becomes}. To be rid of this note, {remedy}"
        )
    }
}

/// [`shows::Elab::named_bare`] of a name that has no whole name, since it stands for nothing in the kernel: for whoever has no elaboration in hand
/// ([`error::ElabError::of_a_name_that_was_not_admitted`]).
pub(crate) fn named_bare_with_no_whole_name(bare: &str) -> crate::matter::NamedItem {
    crate::matter::NamedItem::made(None, None, crate::names::shown(bare).into_owned(), false)
}

/// `opened` ([`shows::Elab::opened`]) with what is lent to `guest` in place of what is lent to the group's terms: another term's name means something else there, or nothing. `None`: the two are the same.
fn opened_in(
    opened: &[crate::scope::OpenedHere],
    guest: &crate::ast::Guest,
) -> Option<std::sync::Arc<[crate::scope::OpenedHere]>> {
    let alike = |a: &crate::scope::OpenedHere, b: &crate::scope::OpenedHere| {
        (&a.name, &a.head, &a.labels, a.through) == (&b.name, &b.head, &b.labels, b.through)
    };
    let mut lent = opened.iter().filter(|o| o.lent);
    if (guest.lent.iter()).all(|o| lent.next().is_some_and(|it| alike(it, o)))
        && lent.next().is_none()
    {
        return None;
    }
    let bound = |name: &str| (opened.iter()).any(|o| o.bound_in_the_group && o.name == name);
    let own = guest.lent.iter().map(|o| crate::scope::OpenedHere {
        bound_in_the_group: bound(&o.name),
        ..o.clone()
    });
    Some(
        (opened.iter().filter(|o| !o.lent).cloned())
            .chain(own)
            .collect(),
    )
}

/// How many steps the read-back of ONE value is granted where the term is only shown: in a message, in
/// a goal. (Past them, each node that was open still takes a step for each later part.)
/// A message's print is cut at
/// `report::SHOWN_CAP` bytes, and this is sixteen steps for each of them; for a goal's it is one (more freed nothing). It is a fixed number and no
/// share of the step limit, so that a larger limit always gets past the words.
pub const SHOWN_STEPS: u64 = 16 * crate::report::SHOWN_CAP as u64;

/// The most nodes of a term in which a goal's record writes a definition out by its value, before and after, and of such a value. It is small, so
/// that what is written out stays short to read.
const BY_VALUE_NODES: usize = 256;
/// The longest chain of definitions, each named by the next one's value, that the record writes out so.
pub(crate) const BY_VALUE_ROUNDS: usize = 32;
const _: () = assert!(SHOWN_STEPS == antt_text::readback::SHOWN_STEPS);

/// The most definitions that a trial run is given to try where they are only named by a hint and nothing is known to wait on them:
/// [`shows::Elab::shut_among_all_mentioned`], and a refusal's own hints where the walk over its two sides finds nothing (`session.rs`). A judgment, not measured.
pub(crate) const TRIED_AT_MOST: usize = 4;

/// What a message has in the place of a value that [`shows::read_back_to_show`] gave up on. (The number is
/// [`SHOWN_STEPS`]: a test holds the two together.)
pub(crate) const NOT_SHOWN: &str = "(not shown: writing it out takes more than 65536 steps. antt prints a top-level definition by its name, so moving a part that repeats into one may make it small enough)";

/// What a message has in the place of the sort of the pretypes, which has no name in the language.
pub(crate) const SHOWN_FOR_A_PRETYPE: &str = "(a pretype)";

/// What is held against the boundary of an extension type, as its caller names it: "this λ's body", "the `loop` case". Words, until the callers give more. The one maker, for the refusal
/// that is made at once and for the one that had to wait.
fn what_meets_a_boundary(what: &str) -> crate::matter::NotYet {
    crate::matter::NotYet::of(
        crate::matter::Outstanding::WhatMeetsABoundary,
        what.to_string().into(),
    )
}

/// What a type mismatch ends with where one of its types is quoted only as far as [`SHOWN_STEPS`] steps wrote it out: why, and what
/// may help, as [`NOT_SHOWN`] says it.
pub(crate) fn quoted_so_far() -> String {
    format!(
        " — one of these types takes more than {SHOWN_STEPS} steps to write out, so it is quoted only as far as those steps reached. antt prints a top-level definition by its name, so moving a part that repeats into such a definition may make it small enough"
    )
}

/// What a hover has for a type whose read-back takes more steps than its print's cap allows.
pub(crate) const TYPE_NOT_SHOWN: &str = "(this type is not shown: writing it out takes too many steps. antt prints a top-level definition by its name, so moving a part that repeats into one may help)";

/// What a goal's record has for its type where the type, or a face's value, is too large to show. (A hypothesis that is too large says so in its own line:
/// [`line_not_shown`].)
pub(crate) const GOAL_NOT_SHOWN: &str = "(this goal is not shown: writing out its type, or a face's value, takes more than 65536 steps. antt prints a top-level definition by its name, so moving a part that repeats into one may make it small enough)";

/// What a goal's context has, as a line's note, for a hypothesis whose type, or else (`value`) whose value, takes more than the `steps` that it was granted to write out
/// ([`LINE_GRANTS`]). `begins`: the print of the beginning of the type. It is quoted up to the first part that was not reached, and for [`BEGINNING_SHOWN`] bytes at
/// the most.
pub(crate) fn line_not_shown(value: bool, steps: u64, begins: Option<&str>) -> String {
    let what = if value { "value" } else { "type" };
    let why = match steps == SHOWN_STEPS {
        true => "",
        false => ", which is what a line gets once others have been too large",
    };
    let mark = antt_text::show::NOT_REACHED;
    // (a name with a backtick in it would unpair the quotes)
    let begins = begins.filter(|text| !text.contains('`')).map(|text| {
        let reached = text.split(mark).next().unwrap_or("").trim_end();
        let mut end = reached.len().min(BEGINNING_SHOWN);
        while !reached.is_char_boundary(end) {
            end -= 1;
        }
        // (to the end of a word)
        match end < reached.len() {
            true => reached[..end].rfind(' ').map_or("", |end| &reached[..end]),
            false => reached,
        }
    });
    match begins.filter(|reached| !reached.is_empty()) {
        Some(reached) => format!(
            "its {what} begins `{reached} {mark}`: writing it out takes more than {steps} steps{why}"
        ),
        None => {
            format!("its {what} is not shown: writing it out takes more than {steps} steps{why}")
        }
    }
}

/// The most bytes that a line's note quotes of the beginning of a type that is too large.
const BEGINNING_SHOWN: usize = 400;

/// Enough for some hundreds of bytes.
const BEGINNING_NODES: usize = 128;

/// How many of the names that `open` lines brought a goal lists.
const MOST_OPENED: usize = 24;
/// How many fields of its variables a goal lists, and of how many lines that fit it computes the type.
const MOST_FIELDS: usize = 96;

/// What a line of a goal's context is granted, in steps. The whole grant, until [`MOST_TOO_LARGE`] line of the goal, or [`MOST_TOO_LARGE_IN_ALL`] of its declaration's goals,
/// have lost it. Then a sixteenth, until [`MOST_AT_A_SIXTEENTH`] lines of the goal have lost that. Then a sixteenth of that, which still writes out a type such as `Vec ℕ n`.
/// So the small lines are always shown, and many holes under one large context cost about what they did while the first line that was too large ended each goal.
const LINE_GRANTS: [u64; 3] = [SHOWN_STEPS, SHOWN_STEPS / 16, SHOWN_STEPS / 256];
const MOST_TOO_LARGE: u32 = 1;
const MOST_TOO_LARGE_IN_ALL: u32 = 8;
const MOST_AT_A_SIXTEENTH: u32 = 8;

/// Whether a hover names the `let` at a level: it lies below `below`, and a goal at the place would name it ([`shows::Cx::lets_to_show`]).
fn a_hover_names<'a>(
    names: &'a crate::live_scope::LiveScope<'_>,
    display: &'a Display,
    below: u32,
) -> impl Fn(u32) -> bool + 'a {
    move |l| l < below && names.writable(l as usize) && !display.matched.has(Lvl(l))
}

/// What `e` says, in parts: the kernel's words; each term that it shows, copied by a copier that `copier` makes, so that
/// the module's own items read as they are written in it. A term that
/// nests too deep for the stack reads [`antt_text::session::TOO_DEEP`]: the refusal stands whether or not it can be shown.
/// `as_shown`: what is shown for a term of the kernel's. A telling substitutes the metavariables and level metavariables that the core has solved
/// ([`shows::meta::MetaCxt::zonk_to_show_what_the_kernel_shows`]); after a task there are none, and the term is shown as it is.
/// `functions`: the functions being defined that are variables of the context in which the kernel was asked, each by its level there, with its name and [`telescope_in_hand`].
pub(crate) fn said_by_the_kernel<'a>(
    e: &Denied,
    seen: &seen::Seen<'a>,
    copier: impl Fn() -> antt_text::copy::Copier<'a>,
    as_shown: impl Fn(TmId) -> TmId,
    functions: &[(Lvl, Name, Telescope)],
) -> crate::message::Parts {
    use antt_terms::error::Part as Said;
    let mut said = crate::message::Parts::default();
    for part in e.parts() {
        let shown = match part {
            Said::Words(words) => {
                said.push(words.clone());
                continue;
            }
            Said::Limit(limit) => {
                said.push(antt_text::words::in_words(limit).to_string());
                continue;
            }
            Said::Term(shown) => shown,
        };
        // (how each constructor in it prints is a recorded read, as for every term that a message shows)
        seen.printed(shown.term());
        // (the kernel hands over the names of a term's context and no types, so a function is known by its level and its name)
        let names = shown.names();
        let in_hand =
            (functions.iter()).filter(|(lvl, name, _)| names.get(lvl.0 as usize) == Some(name));
        let telescopes = by_level(in_hand.map(|(lvl, _, telescope)| (*lvl, telescope.clone())));
        let term = as_shown(shown.term());
        let known = antt_text::copy::ByLevel {
            telescopes: &telescopes,
            ..Default::default()
        };
        // (caught inside the task: these are passes over terms that evaluate nothing, so nothing is left half done)
        let copied = antt_terms::store::catch_resource_limit(|| {
            copier()
                .with_level_names(shown.level_names().to_vec())
                // (a context of the elaborator's names the declaration's own level parameters alone)
                .naming_the_levels_past_those(meta::spare_level_name)
                .with_output_cap(antt_text::print::SHOWN_BYTES)
                .term_of_a_context_leaving_out(names, known, term)
        });
        match copied {
            // (a refusal of the kernel's may be about the very thing that a print leaves out, such as a level)
            Ok(term) => said.push(Part::from(term).of_a_term_that_failed_its_check()),
            Err(limit) if limit.resource == antt_terms::store::Resource::Stack => {
                said.push(antt_text::session::TOO_DEEP)
            }
            // (The copier raises no other. `as_shown` may fill the term arena, at which the task ends, as it would at its next node. Whatever
            // else is raised is not this function's to swallow.)
            Err(limit) => std::panic::resume_unwind(Box::new(limit)),
        }
    }
    said
}

/// What a tactic that quotes a refusal of the kernel's in a sentence of its own adds to it ([`shows::Elab::said_by_the_kernel_in`]).
#[derive(Clone, Copy)]
pub(crate) struct Asker<'x> {
    /// the binders that it bound beneath the goal's context before it asked the kernel, outermost first: the name that it gave each, and whether it is a dimension
    pub(crate) bound: &'x [(Name, bool)],
    /// terms of its own that the same message shows, the body of the motive or of the line: each with how many of `bound` it stands beneath, and made ready to show
    pub(crate) beside: &'x [(usize, TmId)],
}

impl Asker<'_> {
    /// For a refusal that is told as it is.
    const NOBODY: Asker<'static> = Asker {
        bound: &[],
        beside: &[],
    };
}

/// A refusal of the kernel's as it is shown at the place where the kernel was asked ([`shows::Elab::shown_there`]).
pub(crate) struct ShownThere {
    /// the kernel's words, with its terms
    said: crate::message::Parts,
    /// the asker's own terms
    beside: Vec<Part>,
    /// the names by which all of them are shown: of the place's context, then of the binders beneath it
    names: ContextNames,
    /// the size of the place's context
    depth: usize,
    /// The binders beneath the place that a term of the kernel's mentions, each by its name, and whether it is a dimension. Empty if one of them is not the asker's, not found in
    /// its term, and not seen to be a dimension.
    beneath: Vec<(String, bool)>,
}

// ------------------------------------------------------------------------ the context

/// The kernel's refusal of a question asked inside a task, as the kernel gave it. The terms that
/// it shows are handles, which are good while the task runs (`antt_terms::error::Shown::term`): whoever holds one words
/// it before the task ends.
/// Its kind, term and limit are read through `Deref`.
#[derive(Clone, Debug)]
pub(crate) struct Denied(antt_terms::Error);

impl From<antt_terms::Error> for Denied {
    fn from(refused: antt_terms::Error) -> Denied {
        Denied(refused)
    }
}

/// The same refusal: the same kind, place and limit, the same words, and the same handles under the same names.
impl PartialEq for Denied {
    fn eq(&self, other: &Denied) -> bool {
        use antt_terms::error::Part as Said;
        let same = |a: &Said, b: &Said| match (a, b) {
            (Said::Words(a), Said::Words(b)) => a == b,
            (Said::Limit(a), Said::Limit(b)) => {
                let words = antt_text::words::in_words;
                words(a).to_string() == words(b).to_string()
            }
            (Said::Term(a), Said::Term(b)) => {
                (a.term(), a.names(), a.level_names()) == (b.term(), b.names(), b.level_names())
            }
            _ => false,
        };
        (self.kind, self.term, self.limit) == (other.kind, other.term, other.limit)
            && self.parts().len() == other.parts().len()
            && (self.parts().iter().zip(other.parts())).all(|(a, b)| same(a, b))
    }
}

impl Eq for Denied {}

impl std::ops::Deref for Denied {
    type Target = antt_terms::Error;
    fn deref(&self) -> &antt_terms::Error {
        &self.0
    }
}

/// What several kernel tasks took together: their steps summed, the most that one of them took, the
/// most toil that one of them took (`None` if none reported any), and the largest of their stores' peaks, of rows and of what the
/// memory limit was held against.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Took {
    pub steps: u64,
    pub largest: u64,
    pub toil: Option<u64>,
    pub peak: u64,
    pub peak_charged: u64,
}

impl Took {
    /// What one task took.
    pub fn of(one: &antt_terms::globals::TaskCost) -> Took {
        Took {
            steps: one.steps,
            largest: one.steps,
            toil: one.toil,
            peak: one.peak_store_bytes,
            peak_charged: one.peak_charged_bytes,
        }
    }

    /// With one more task.
    pub fn and(self, one: &antt_terms::globals::TaskCost) -> Took {
        self.with(Took::of(one))
    }

    pub fn with(self, more: Took) -> Took {
        Took {
            steps: self.steps.saturating_add(more.steps),
            largest: self.largest.max(more.largest),
            toil: self.toil.max(more.toil),
            peak: self.peak.max(more.peak),
            peak_charged: self.peak_charged.max(more.peak_charged),
        }
    }
}

/// The names that the `where` blocks of `functions`' clauses bind, however deep: their functions', and what their `open` lines bring ([`shows::Elab::where_names`]). `text`: what a
/// token spells.
pub(crate) fn where_names<'c, 't>(
    text: impl Fn(TokIx) -> &'t str,
    functions: impl Iterator<Item = &'c [crate::scope::Clause]>,
) -> std::sync::Arc<[std::sync::Arc<str>]> {
    let mut names: Vec<std::sync::Arc<str>> = Vec::new();
    let mut todo: Vec<&[crate::scope::Clause]> = functions.collect();
    while let Some(clauses) = todo.pop() {
        for g in clauses.iter().flat_map(|c| &c.where_) {
            match &g.kind {
                crate::scope::ScopedKind::Function { name, clauses, .. } => {
                    names.push(text(*name).into());
                    todo.push(clauses);
                }
                crate::scope::ScopedKind::Open { names: opened, .. } => {
                    names.extend(opened.iter().map(|n| text(n.name).into()));
                }
                _ => {}
            }
        }
    }
    names.into()
}

/// What it takes, beside the kernel's tables, to print what the kernel refuses of a declaration after its elaboration. The session makes one.
#[derive(Clone, Copy)]
pub(crate) struct Teller<'a> {
    /// the session's table
    pub table: &'a Table,
    /// the group's recorder
    pub rec: &'a crate::incr::Recorder,
    /// where the declaration stands
    pub place: &'a Place,
    /// which positions of a data declaration's own items are implicit, while it is handed over ([`Lent`]); else empty
    pub lent: Lent<'a>,
}

/// Of a data declaration that is being handed over to the kernel: which positions of its own items are implicit. No row says that until the group's rows are
/// entered, and a refusal shows those items ([`seen::Seen::copier_of`]).
#[derive(Clone, Copy, Default)]
pub(crate) struct Lent<'a> {
    /// the fields of each constructor, by the constructor's number
    pub fields: &'a [Vec<Option<ImplicitBinder>>],
    /// the parameters (the blocks' first) and indices of each sort, by the sort's number
    pub formers: &'a [decl::FormerSkeleton],
}

impl Teller<'_> {
    /// Prints `refused`, which `globals` answered to a call made for the declaration: one that would admit it or something generated for it, or a
    /// question asked closed. Call it at once, while the terms that the refusal shows can still be read. They are copied as those of a
    /// question's refusal are ([`said_by_the_kernel`]): in the surface language, the module's own items as they are written at the declaration's place.
    /// What the kernel read is listed ([`crate::incr::Recorder::refused`]).
    #[expect(
        clippy::disallowed_methods,
        reason = "said_by_the_kernel calls Seen::printed beside each copy; the other reads are of the group's own items, for their traces"
    )]
    pub fn tell(&self, globals: &Globals, refused: antt_terms::Error) -> Refusal {
        let own = globals.tail();
        let before = parts::definitions(own).filter_map(|d| Some(&globals.def(d)?.trace));
        let hashes = self.table.hashes(globals);
        (self.rec).refused(hashes, &refused, before, |it| own.contains(&it));
        let seen = seen::Seen::new(self.table, globals, self.rec);
        let refused = Denied::from(refused);
        // (what the kernel is handed after a declaration's elaboration has the names of the declaration's own binders)
        let copier = || {
            (seen.copier_of(&refused, self.place, self.lent))
                .whose_hints_are_the_names_of_a_texts_binders()
        };
        let said = said_by_the_kernel(&refused, &seen, copier, |t| t, &[]);
        // (Such a print leaves out what no text can write. Two terms may differ in just that: "`c (wi pk)` versus `c (wi pk)`". So where two different terms of the refusal
        // each lose something, every term of it is written in full.)
        let written = || copier().writing_what_the_text_hides();
        let in_full = said_by_the_kernel(&refused, &seen, written, |t| t, &[]);
        let text = |part: &Part| crate::message::antt_syntax::parts(std::slice::from_ref(part));
        let mut losing: Vec<TmId> = Vec::new();
        for ((part, short), full) in (refused.parts().iter())
            .zip(said.as_slice())
            .zip(in_full.as_slice())
        {
            if let antt_terms::error::Part::Term(shown) = part
                && !losing.contains(&shown.term())
                && text(short) != text(full)
            {
                losing.push(shown.term());
            }
        }
        let said = match losing.len() {
            0 | 1 => said,
            _ => in_full,
        };
        // A variable that the declaration's own text hides has no name where the refusal stands, so a term that shows one does not paste back. The refusal says so, as one of
        // the elaborator's does.
        let mut hidden: Vec<(std::sync::Arc<str>, std::sync::Arc<str>)> = Vec::new();
        for (part, printed) in refused.parts().iter().zip(said.as_slice()) {
            let (antt_terms::error::Part::Term(shown), Part::Term(copy)) = (part, printed) else {
                continue;
            };
            let written = antt_text::show::variables_shown(antt_text::show::Syntax::Surface, copy);
            // (the names are decided as [`said_by_the_kernel`]'s copier decides them)
            let named = copier()
                .with_level_names(shown.level_names().to_vec())
                .naming_the_levels_past_those(meta::spare_level_name)
                .hidden_in_the_text(shown.names(), shown.term());
            for variable in named {
                if written.iter().any(|name| **name == *variable.0) && !hidden.contains(&variable) {
                    hidden.push(variable);
                }
            }
        }
        let hidden: String = (hidden.iter())
            .map(|(shown_as, binder)| {
                let [shown_as, binder] = [shown_as, binder].map(|name| crate::names::written(name));
                format!(
                    " — `{shown_as}` is the `{binder}` that is bound further out, which a nearer `{binder}` hides here, so what is shown does not paste back as it stands: give one of the two another name"
                )
            })
            .collect();
        Refusal {
            message: crate::message::antt_syntax::parts(said.as_slice()) + &hidden,
            kind: refused.kind,
            term: refused.term,
            limit: refused.limit,
        }
    }
}

/// A variable's level, a term, and the number of variables over which the term stands.
type TermFor = (Lvl, TmId, u32);

/// How many pairs are read back where something is shown, the newest first, and among how many of the newest they are sought ([`shows::WrittenHere`]). A call that is shown mostly stands near what
/// shows it. What is not read is not put: then the hypothesis is shown with the line that says whose it is.
const MOST_PAIRS_READ: usize = 64;
const MOST_PAIRS_LOOKED_AT: usize = 1024;
/// A call that was noted under more binders than this, of those that do not stand where something is shown, says nothing there ([`shows::WrittenFor::shares`]).
const MOST_BINDERS_LEFT_OPEN: u32 = 256;
/// How deep calls are put inside calls, and how many nodes one term may cost in all: to find the instances of calls that were noted under further binders, and to write calls inside calls
/// ([`WrittenNow::put`]). Putting counts no step, so the work is bounded here. Past either bound a hypothesis is shown as it stands.
const MOST_CALLS_NESTED: usize = 64;
const MOST_NODES_MATCHED: usize = 1 << 16;
/// How many leaves, from the innermost out, are asked whether a variable is a hypothesis's name ([`shows::WrittenAtALeaf::names`]). Further out, such a name is listed with its value.
const MOST_LEAVES_ASKED: usize = 64;

/// What tells the type of such a value where it stands in a shown term. A name is written for the value only where that is the name's type, and a constructor's term does not state
/// its type's parameters: `inl x` may stand at `A ⊎ B` and at `A ⊎ C`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypeTold {
    /// the value has one type, wherever it stands
    ByTheValue,
    /// each place is asked ([`shows::WrittenHere::by_their_places`])
    ByThePlace,
}

/// What the text at some place can write ([`shows::Cx::reach`]): the place's binders in scope, and what its display leaves out. Three pointers, and taking
/// it copies nothing. A comparison that waits keeps it, so that a late refusal names the variables as the text at its place does.
#[derive(Clone, Default)]
pub(crate) struct Reach {
    surface: surface::Surface<Option<(Lvl, Name, Option<TmId>)>>,
    display: Rc<Display>,
}

impl Reach {
    /// The host's term in which the place stands, if any ([`AGuest::is`]).
    pub(crate) fn guest(&self) -> Option<(u32, u32)> {
        self.display.guest.as_ref().map(|it| it.is)
    }

    /// The binders in scope at the place, the innermost first.
    pub(crate) fn binders(&self) -> impl Iterator<Item = BinderId> {
        (self.surface.innermost_first_by_id().into_iter()).map(|(id, _)| id)
    }

    /// [`shows::Cx::writable`] of the place, whose context had `depth` variables; with each name, its binder's id.
    pub(crate) fn writable_in(&self, terms: &Terms, depth: u32) -> Vec<Option<(Name, BinderId)>> {
        writable_by(&self.surface, &self.display, depth, terms, Who::AReader)
    }

    /// The names in scope at the place that have no entry in its context ([`shows::Cx::bind_phantom`]).
    pub(crate) fn bound_with_no_entry(&self) -> Vec<Name> {
        (self.display.no_entry.iter())
            .filter_map(|&(id, name, _)| self.display.written_by(id, name))
            .collect()
    }

    /// By level, what was elaborated for each `let` and each name of a pattern that the text defines.
    fn definitions(&self, depth: u32) -> Vec<Option<TmId>> {
        let mut all = vec![None; depth as usize];
        for (_, slot) in self.surface.innermost_first_by_id() {
            if let Some((l, _, definition @ Some(_))) = slot
                && let Some(it) = all.get_mut(l.0 as usize)
            {
                *it = definition;
            }
        }
        all
    }

    /// The same, with the tuples that `let`s take apart.
    fn definitions_and_wholes(&self, depth: u32) -> Vec<Option<TmId>> {
        let mut all = self.definitions(depth);
        for &(l, whole) in self.display.wholes.iter().filter(|it| it.0.0 < depth) {
            all[l.0 as usize].get_or_insert(whole);
        }
        all
    }

    /// [`ContextNames::parts`] of the place. `unwritable`: by level.
    pub(crate) fn parts(
        &self,
        terms: &Terms,
        unwritable: &[bool],
    ) -> Vec<(u32, antt_text::copy::PartOf)> {
        let counts = |l| unwritable.get(l) == Some(&true);
        let part = |(_, slot): (_, Option<(Lvl, Name, Option<TmId>)>)| {
            let (l, _, definition) = slot?;
            let of = (definition?, l.0 as usize);
            Some((l.0, antt_text::copy::as_a_part(terms, of, counts)?))
        };
        let slots = self.surface.innermost_first_by_id();
        let mut all = Vec::from_iter(slots.into_iter().filter_map(part));
        all.reverse();
        all
    }

    /// Whether the text may not use the variable at `level`, though a print shows it with no remark: an `elim` around the place matches on it, or it is
    /// an induction hypothesis that no pattern has named.
    pub(crate) fn is_out_of_reach(&self, level: Lvl) -> bool {
        self.display.matched.has(level) || self.is_an_unnamed_hypothesis(level)
    }

    /// Whether the variable at `level` is an induction hypothesis that no pattern has named.
    pub(crate) fn is_an_unnamed_hypothesis(&self, level: Lvl) -> bool {
        self.display.unnamed.has(level)
    }

    /// [`Display::gives_way`]. But a hidden variable keeps the name of an argument that has been matched: it may be that argument's old binder.
    pub(crate) fn gives_way(&self, level: Lvl, name: Name) -> bool {
        let newest = (self.display.claims(Lvl(u32::MAX))).find(|it| it.name == name);
        let as_it_was = |it: &Claimed| it.is.is_none() && self.display.hidden.has(level);
        newest.is_some_and(|it| it.is_for_another_than(level) && !as_it_was(&it))
    }

    /// [`shows::Cx::made_for`], as far as the display tells.
    pub(crate) fn made_for(&self, level: Lvl) -> Option<MadeFor> {
        (self.display.made_for(level)).or_else(|| self.display.a_hosts_own(level))
    }

    /// [`shows::Cx::blank_that_binds`] of the place.
    pub(crate) fn blank_that_binds(&self, terms: &Terms, lvl: Lvl) -> Option<Span> {
        blank_that_binds(&self.surface, &self.display, terms, lvl)
    }
}

/// What the text writes for what it cannot write, as terms, at one place ([`shows::WrittenHere`]).
///
/// A recursive call and what was served for it are one thing in the context in which the call was read, whatever stands for the variables that the clause's body binds there. So a call that was
/// read under binders which do not stand at the place, `λ y. g n y`, is a pattern over them: `hn t` is shown as `g n t`, for any `t`.
#[derive(Clone, Debug, Default)]
pub(crate) struct WrittenNow {
    /// how many variables the context of the place has
    depth: u32,
    /// the first that fits is put
    pairs: Vec<WrittenPair>,
    /// What earlier puts have worked out of a pair that names none but shared variables, so that the many lines of one goal do not work it out again. By the pair's number, how many variables
    /// were shared and how many stood around the node: the digest of its value there, and the call as it was put.
    digests: std::cell::RefCell<Map<PairAt, crate::fillings::tree::TreeDigest>>,
    calls: std::cell::RefCell<Map<PairAt, TmId>>,
}

/// The key of [`WrittenNow`]'s `digests` and `calls`.
type PairAt = (usize, u32, u32);

/// A value that no text can write, and what the text writes for it: two terms over the context of the place and `open` more variables.
#[derive(Clone, Copy, Debug)]
struct WrittenPair {
    value: TmId,
    written: TmId,
    /// the binders under which the two were noted and that do not stand at the place
    open: u32,
    /// [`shows::WrittenAs::Call`]. A name and a projection say something only where the variable that they write stands.
    is_a_call: bool,
    /// The value stays as it is among a blank's arguments, of which the printer leaves out a variable that no text can name: [`shows::WrittenAs::InAMark`].
    stays_at_a_blank: bool,
    /// of `value` and of `written`: one more than the highest level that it names, or 0
    reach: [u32; 2],
    /// the nodes of `value`: no smaller term holds an instance of it
    size: usize,
}

impl WrittenPair {
    /// The level of the name that is written, or projected from, for a value that is no variable. `depth`: the place's.
    fn through(&self, ts: &Terms, depth: u32) -> Option<u32> {
        if self.is_a_call || matches!(ts.get(self.value), Tm::Var(_)) {
            return None;
        }
        let (index, _) = path_from_a_variable(ts, self.written)?;
        (depth + self.open).checked_sub(1 + index.0)
    }
}

impl WrittenNow {
    fn over(depth: u32) -> WrittenNow {
        WrittenNow {
            depth,
            ..Default::default()
        }
    }

    fn note(
        &mut self,
        ts: &Terms,
        [value, written]: [TmId; 2],
        open: u32,
        is_a_call: bool,
    ) -> &mut WrittenPair {
        let reach = |t: TmId| {
            let mut reach = 0;
            derived::free_levels(ts, t, self.depth + open, &mut |l| reach = reach.max(l + 1));
            reach
        };
        self.pairs.push(WrittenPair {
            value,
            written,
            open,
            is_a_call,
            stays_at_a_blank: false,
            reach: [reach(value), reach(written)],
            size: termmap::size_at_most(ts, value, MOST_NODES_MATCHED)
                .unwrap_or(MOST_NODES_MATCHED),
        });
        self.pairs.last_mut().expect("just noted")
    }

    /// `t`, a term over `over` variables, with what the text writes put for each value that it cannot write, in the arguments of a call that is put too. The variables of `t` are those of the
    /// place as far as both go: `t` stands at the place, further out, or beneath further binders. No step is counted.
    fn put(&self, by: (&Terms, antt_terms::StackBudget), over: u32, t: TmId) -> TmId {
        self.put_sharing(by, over, over, t)
    }

    /// This list without the pairs that show a value through a name at the level `end` or above.
    fn below(&self, ts: &Terms, end: u32) -> WrittenNow {
        let mut others = WrittenNow::over(self.depth);
        let stays =
            |pair: &&WrittenPair| pair.through(ts, self.depth).is_none_or(|name| name < end);
        others.pairs.extend(self.pairs.iter().filter(stays));
        others
    }

    /// This list, moved to a context whose variables are those of the place at `levels`, in that order. A pair that names any other is left out.
    fn over_the_variables(&self, ts: &Terms, levels: &[u32]) -> WrittenNow {
        let depth = levels.len() as u32;
        let moved = |t: TmId, open: u32| {
            let moved = ts.rebuild_free_vars(t, &mut |ts, node, i, bound| {
                let Some(i) = i.checked_sub(open) else {
                    return Ok(node);
                };
                let at = levels.iter().position(|l| *l == self.depth - 1 - i);
                let at = at.ok_or(())? as u32;
                let index = depth - 1 - at + open + bound;
                Ok::<_, ()>(ts.add(Tm::Var(antt_terms::syntax::Ix(index))))
            });
            moved.ok()
        };
        let mut there = WrittenNow::over(depth);
        for pair in &self.pairs {
            let both = [pair.value, pair.written].map(|t| moved(t, pair.open));
            if let [Some(value), Some(written)] = both {
                let moved = there.note(ts, [value, written], pair.open, pair.is_a_call);
                moved.stays_at_a_blank = pair.stays_at_a_blank;
            }
        }
        there
    }

    /// [`Self::put`] where no more than the first `shared` of the variables of `t` are those of the place.
    fn put_sharing(
        &self,
        (ts, stack): (&Terms, antt_terms::StackBudget),
        shared: u32,
        over: u32,
        t: TmId,
    ) -> TmId {
        let Some(largest) = self.pairs.iter().map(|pair| pair.size).max() else {
            return t;
        };
        let size = termmap::size_at_most(ts, t, largest).unwrap_or(largest);
        let shared = shared.min(self.depth);
        let (mut whole, mut patterns) = (Vec::new(), Vec::new());
        for (k, pair) in self.pairs.iter().enumerate() {
            if pair.size > size {
                continue;
            }
            // (how many of the pair's variables, the innermost, `t` does not have)
            let open = self.depth + pair.open - shared;
            match pair.reach.map(|reach| reach > shared) {
                [false, false] => whole.push((k, open)),
                // (A pattern begins with a variable that `t` has, the hypothesis: one that began with an open variable would fit any term.)
                [true, _] if pair.is_a_call => {
                    if let Some((head, parts)) = head_variable(ts, pair.value)
                        && let Some(head) = head.checked_sub(open)
                    {
                        patterns.push((k, open, (shared - 1 - head, parts)));
                    }
                }
                _ => {}
            }
        }
        let mut putting = Putting {
            ts,
            stack,
            list: self,
            over,
            shared,
            whole,
            patterns,
            trees: crate::fillings::tree::Walk::over(
                ts,
                &by_number::ByNumber,
                &crate::fillings::tree::unrenamed,
            ),
            whole_under: Default::default(),
            inside: Vec::new(),
            nested: 0,
            left: MOST_NODES_MATCHED,
            cut_short: false,
        };
        putting.put(t, 0)
    }
}

/// Whether `t`, a term over `depth` variables, names one. Under a face a value may compute to a term that names none, which any text can write.
pub(crate) fn names_a_variable(ts: &Terms, t: TmId, depth: u32) -> bool {
    let mut any = false;
    derived::free_levels(ts, t, depth, &mut |_| any = true);
    any
}

/// If `t` is a variable or a projection of one: its index, and the fields in their written order.
pub(crate) fn path_from_a_variable(
    ts: &Terms,
    mut t: TmId,
) -> Option<(antt_terms::syntax::Ix, Vec<Name>)> {
    let mut fields = Vec::new();
    while let Tm::Proj(of, field) = ts.get(t) {
        fields.push(field);
        t = of;
    }
    fields.reverse();
    match ts.get(t) {
        Tm::Var(index) => Some((index, fields)),
        _ => None,
    }
}

/// If `t` is a variable, applied and projected from or not: its index, and how many applications and projections stand around it.
fn head_variable(ts: &Terms, mut t: TmId) -> Option<(u32, usize)> {
    let mut parts = 0;
    loop {
        t = match ts.get(t) {
            Tm::Var(i) => return Some((i.0, parts)),
            Tm::App(of, _) | Tm::Proj(of, _) => of,
            Tm::ExtApp(run) => ts.arg(run, 0),
            _ => return None,
        };
        parts += 1;
    }
}

/// One run of [`WrittenNow::put`].
struct Putting<'a> {
    ts: &'a Terms,
    stack: antt_terms::StackBudget,
    list: &'a WrittenNow,
    /// how many variables the term stands over, and how many of those, the outermost, are the place's
    over: u32,
    shared: u32,
    /// The pairs that name none but the shared variables, and the calls that name others too: each by its number, with how many variables it stands over beyond the shared ones. Of the
    /// second kind also the level of the variable at the value's head, and how many applications and projections stand around it ([`head_variable`]).
    whole: Vec<(usize, u32)>,
    patterns: Vec<(usize, u32, (u32, usize))>,
    /// The arena does not share equal nodes: two terms are the same tree if they have one digest. Each node's is worked out once.
    trees: crate::fillings::tree::Walk<'a>,
    /// of `whole`, under so many binders of the term: by the digest of the value there, the pairs that have that value, in their order
    whole_under: Map<u32, Map<crate::fillings::tree::TreeDigest, Vec<(usize, u32)>>>,
    /// The calls in whose own text the walk stands. None of them is put there again: an argument that the served value drops can hold that very value.
    inside: Vec<usize>,
    /// how many calls stand around the walk
    nested: usize,
    /// what is left of [`MOST_NODES_MATCHED`]
    left: usize,
    /// one of the two bounds has been met
    cut_short: bool,
}

impl Putting<'_> {
    /// `t`, which stands under `under` binders of the whole term.
    fn put(&mut self, t: TmId, under: u32) -> TmId {
        // (uncounted, and as a graph: a term in which solutions have been filled in can unfold to a far larger tree)
        let uncounted = &mut termmap::Uncounted::in_a_task(self.stack);
        termmap::map_nodes_of_a_graph_under(self.ts, uncounted, t, under, &mut |_, under, node| {
            if let Some(spine) = self.a_metavariables_spine(node, under) {
                return Some(spine);
            }
            let (k, open, given) = self.fitting(node, under)?;
            // (a pair for which nothing is given is the same wherever it stands as deep)
            let at = (given.is_empty()).then_some((k, self.shared, self.over + under));
            if let Some(call) = at.and_then(|at| self.list.calls.borrow().get(&at).copied()) {
                return Some(call);
            }
            if self.nested > 0 {
                self.charge(self.list.pairs[k].written)?;
            }
            if !self.list.pairs[k].is_a_call || self.nested == MOST_CALLS_NESTED {
                self.cut_short |= self.list.pairs[k].is_a_call;
                return self.at(self.list.pairs[k].written, open, &given, under);
            }
            self.nested += 1;
            // (what stands for an open variable is a part of the node, and no part of the call's own text)
            let given: Vec<Option<TmId>> = (given.into_iter())
                .map(|part| part.map(|part| self.put(part, under)))
                .collect();
            let call = self.at(self.list.pairs[k].written, open, &given, under);
            self.inside.push(k);
            let call = call.map(|call| self.put(call, under));
            self.inside.pop();
            self.nested -= 1;
            // (but not one that a bound has cut short)
            if let (Some(at), Some(call), false) = (at, call, self.cut_short) {
                self.list.calls.borrow_mut().insert(at, call);
            }
            call
        })
    }

    /// `node`, if it is a metavariable applied, gone through but for each argument that is a hypothesis itself, the variable at a private field, or one that a match has left behind: the printer leaves out what no text can name.
    fn a_metavariables_spine(&mut self, node: TmId, under: u32) -> Option<TmId> {
        let (ts, mut head, mut arguments) = (self.ts, node, Vec::new());
        while let Tm::App(f, a) = ts.get(head) {
            arguments.push(a);
            head = f;
        }
        if arguments.is_empty() || !matches!(ts.get(head), Tm::Meta(_)) {
            return None;
        }
        let mut spine = head;
        for a in arguments.into_iter().rev() {
            let stays = |this: &mut Self| {
                let pair = this.fitting(a, under).map(|(k, ..)| this.list.pairs[k]);
                pair.is_some_and(|pair| pair.is_a_call || pair.stays_at_a_blank)
            };
            let a = match ts.get(a) {
                Tm::Var(_) if stays(self) => a,
                _ => self.put(a, under),
            };
            spine = ts.add(Tm::App(spine, a));
        }
        Some(spine)
    }

    /// Takes the size of `t` from what is left. `None` if it is larger, and then nothing is left.
    fn charge(&mut self, t: TmId) -> Option<()> {
        let size = termmap::size_at_most(self.ts, t, self.left);
        self.left -= size.unwrap_or(self.left);
        self.cut_short |= size.is_none();
        size.map(|_| ())
    }

    /// The first pair of whose value `node` is an instance, with how many open variables it has and what stands for each in `node`, the innermost first.
    fn fitting(&mut self, node: TmId, under: u32) -> Option<(usize, u32, Vec<Option<TmId>>)> {
        if !self.whole_under.contains_key(&under) {
            let mut by_digest: Map<_, Vec<(usize, u32)>> = Map::default();
            for (k, open) in self.whole.clone() {
                let at = (k, self.shared, self.over + under);
                let known = self.list.digests.borrow().get(&at).copied();
                let digest = known.or_else(|| {
                    let value = self.at(self.list.pairs[k].value, open, &[], under)?;
                    Some(self.trees.term(value))
                });
                if let Some(digest) = digest {
                    self.list.digests.borrow_mut().insert(at, digest);
                    by_digest.entry(digest).or_default().push((k, open));
                }
            }
            self.whole_under.insert(under, by_digest);
        }
        let digest = self.trees.term(node);
        let same = self.whole_under[&under].get(&digest).into_iter().flatten();
        let whole = same.copied().find(|(k, _)| !self.inside.contains(k));
        if let Some((k, open)) = whole {
            return Some((k, open, Vec::new()));
        }
        if self.patterns.is_empty() {
            return None;
        }
        let (head, parts) = head_variable(self.ts, node)?;
        let begins = ((self.over + under).checked_sub(1 + head)?, parts);
        for nth in 0..self.patterns.len() {
            let (k, open, its_beginning) = self.patterns[nth];
            if its_beginning != begins || self.inside.contains(&k) {
                continue;
            }
            let pair = self.list.pairs[k];
            if let Some(given) = self.given_in(pair.value, open, node)
                && let Some(value) = self.at(pair.value, open, &given, under)
                && self.trees.term(value) == digest
                && self.at(pair.written, open, &given, under).is_some()
            {
                return Some((k, open, given));
            }
        }
        None
    }

    /// What stands in `node` where `value` first names each of its `open` innermost variables. (That `node` IS `value` with these put in is for the caller to see.)
    fn given_in(&mut self, value: TmId, open: u32, node: TmId) -> Option<Vec<Option<TmId>>> {
        let ts = self.ts;
        self.left = self.left.checked_sub(open as usize)?;
        let mut given = vec![None; open as usize];
        let mut todo = vec![(value, node, 0)];
        while let Some((value, node, bound)) = todo.pop() {
            self.left = self.left.checked_sub(1)?;
            if let Tm::Var(i) = ts.get(value) {
                if let Some(slot) = (i.0.checked_sub(bound)).and_then(|i| given.get_mut(i as usize))
                    && slot.is_none()
                {
                    *slot = Some(self.moved_out_of(bound, node)?);
                }
                continue;
            }
            let (parts, theirs) = (ts.children_under(value), ts.children_under(node));
            if parts.len() != theirs.len() {
                return None;
            }
            let paired = parts.into_iter().zip(theirs);
            todo.extend(paired.map(|((part, binds), (theirs, _))| (part, theirs, bound + binds)));
        }
        Some(given)
    }

    /// `t` moved out of its `bound` innermost variables, if it names none of them.
    fn moved_out_of(&mut self, bound: u32, t: TmId) -> Option<TmId> {
        if bound == 0 {
            return Some(t);
        }
        self.charge(t)?;
        let moved = self.ts.rebuild_free_vars(t, &mut |ts, _, i, under| {
            let i = i.checked_sub(bound).ok_or(())?;
            Ok::<_, ()>(ts.add(Tm::Var(antt_terms::syntax::Ix(i + under))))
        });
        moved.ok()
    }

    /// `t`, a term of a pair with `open` variables beyond the shared ones, as a term under `under` binders of the whole term, with `given` put for those. `None` if it names one for which nothing is given.
    fn at(&self, t: TmId, open: u32, given: &[Option<TmId>], under: u32) -> Option<TmId> {
        let further = self.over - self.shared + under;
        let uncounted = &mut termmap::Uncounted::in_a_task(self.stack);
        let moved = self.ts.rebuild_free_vars(t, &mut |ts, _, i, bound| {
            if let Some(i) = i.checked_sub(open) {
                return Ok(ts.add(Tm::Var(antt_terms::syntax::Ix(i + further + bound))));
            }
            let part = given.get(i as usize).copied().flatten().ok_or(())?;
            Ok::<_, ()>(termmap::shift_a_graph(ts, uncounted, part, bound))
        });
        moved.ok()
    }
}

/// [`shows::Cx::blank_that_binds`], of a context with these binders in scope and this display.
fn blank_that_binds(
    surface: &surface::Surface<Option<(Lvl, Name, Option<TmId>)>>,
    display: &Display,
    terms: &Terms,
    lvl: Lvl,
) -> Option<Span> {
    if let Some((_, at)) = display.passed_over.iter().rev().find(|(l, _)| *l == lvl) {
        return Some(*at);
    }
    // (the innermost has the largest number)
    let (_, id, slot) = (surface.numbered().into_iter())
        .filter(|(_, _, slot)| slot.is_some_and(|slot| slot.0 == lvl))
        .max_by_key(|(nth, ..)| *nth)?;
    let start = id
        .place()
        .filter(|_| slot.is_some_and(|slot| slot.1 == terms.name("_")))?;
    Some(Span {
        start,
        end: start + 1,
    })
}

/// Who names the variables of a context ([`writable_by`]).
#[derive(Clone, Copy, PartialEq)]
enum Who {
    /// by [`Display::written_by`]
    AReader,
    /// by the binders' own names
    TheTree,
    /// and the generated binders too
    ItsBuilder,
}

/// [`shows::Cx::writable_or_generated_in`], of a context of `n` variables with these binders in scope and this display.
fn writable_by(
    surface: &surface::Surface<Option<(Lvl, Name, Option<TmId>)>>,
    display: &Display,
    n: u32,
    terms: &Terms,
    who: Who,
) -> Vec<Option<(Name, BinderId)>> {
    let mut out: Vec<Option<(Name, BinderId)>> = vec![None; n as usize];
    let mut seen: Set<std::sync::Arc<str>> = Default::default();
    // (a name with no entry hides the variables of its spelling from a reader; what a tactic can reach does not change)
    let no_entry: Map<BinderId, Name> = (display.no_entry.iter())
        .take_while(|_| who == Who::AReader)
        .filter_map(|&(id, name, _)| Some((id, display.written_by(id, name)?)))
        .collect();
    for (id, slot) in surface.innermost_first_by_id() {
        let Some((l, name, _)) = slot else {
            seen.extend(no_entry.get(&id).map(|name| terms.name_str(*name)));
            continue;
        };
        // (no text writes a generated name, and it hides no written one of its spelling)
        let by_its_var = who == Who::ItsBuilder && id.is_generated();
        let written = match who {
            Who::AReader => display.written_by(id, name),
            _ => (id.nameable() || by_its_var).then_some(name),
        };
        let Some(name) = written.filter(|_| l.0 < n) else {
            continue;
        };
        // (whoever built the tree cites it by its `Var`, so nothing hides it)
        if by_its_var {
            if out[l.0 as usize].is_none() && !display.hidden.has(l) {
                out[l.0 as usize] = Some((name, id));
            }
            continue;
        }
        let s = terms.name_str(name);
        if &*s == "_" || !seen.insert(s) {
            continue;
        }
        if out[l.0 as usize].is_none() && !display.hidden.has(l) {
            out[l.0 as usize] = Some((name, id));
        }
    }
    out
}

/// One step in the building of a [`shows::Cx`] (its `lin`): enough for the live display scope to keep
/// its binders' names in step without re-reading the whole context. Terms hang on it too
/// (`closed`, `elaborated`): whatever changes a context's `k` must record a `Bind` step for the one entry it adds, or a
/// `Kernel` step, or a metavariable beneath is shown over another context's telescope.
pub(crate) struct Lin {
    /// how many steps the chain has up to this one
    len: u32,
    /// a step further back, by Myers' rule ([`Lin::jump_of_a_step_after`]); `None`: the empty chain before the first step
    jump: Option<std::rc::Weak<Lin>>,
    /// how many entries the kernel context has after this step; 0 before the first `Bind` or `Kernel` step
    binds: u32,
    /// whether the kernel context was built one binder at a time up to this step, from the empty context or from a branch entered there
    /// before any entry (a `Kernel` step at depth 0): no ENTRY came wholesale (a branch's, a caller's)
    one_by_one: bool,
    ev: LinEv,
    parent: Option<Rc<Lin>>,
    /// for a [`LinEv::Bind`]: what the binder contributes to a telescope closed over the whole
    /// context, once that is known never to change; until then, what it contributes for now
    closed: std::cell::OnceCell<meta::ClosedEntry>,
    /// for the [`LinEv::Bind`] of a defined entry, or of a typed λ binder whose annotation is a type: what was elaborated for it
    /// ([`AsElaborated`])
    elaborated: AsElaborated,
    /// nothing of the task was open at some time after this step ([`shows::Cx::note_that_nothing_is_open`])
    determined: std::cell::Cell<bool>,
}

/// The type and the definition of a defined entry as the rule that bound it elaborated them, terms of the context before the entry;
/// `None` where the rule had only a value (an inferred type, say). Of a bound entry: the annotation of a typed λ binder, where it is a
/// type, which the elaborator has unified with the type that the entry is bound at. It may name `let`s above the entry, so a telescope
/// that puts bound entries first cannot use it.
#[derive(Clone, Copy, Default)]
pub(crate) struct AsElaborated {
    pub(crate) ty: Option<TmId>,
    pub(crate) definition: Option<TmId>,
}

/// (Freed by a loop: after a flat list of binders the last context alone owns the chain, a link for
/// each binder, and the drop glue that rustc writes would recurse along it.)
impl Drop for Lin {
    #[inline]
    fn drop(&mut self) {
        // (no parent, or one that something else holds too: the drop glue goes no further)
        if (self.parent.as_ref()).is_some_and(|parent| Rc::strong_count(parent) == 1) {
            self.free_the_chain();
        }
    }
}

impl Lin {
    #[inline(never)]
    fn free_the_chain(&mut self) {
        #[cfg(test)]
        FREEING.with(|f| f.set((f.get().0 + 1, f.get().1.max(f.get().0 + 1))));
        // (`Rc::get_mut` refuses a link while a weak pointer names it. Each link freed here drops its own jump before the loop reaches
        // the link that the jump names; this step's jump would live until after the loop, so it goes first.)
        self.jump = None;
        let mut next = self.parent.take();
        // (a link that this chain alone owns gives up its own parent before it is let go, in place)
        while let Some(mut link) = next {
            next = Rc::get_mut(&mut link).and_then(|lin| lin.parent.take());
        }
        #[cfg(test)]
        FREEING.with(|f| f.set((f.get().0 - 1, f.get().1)));
    }
}

#[cfg(test)]
thread_local! {
    /// Test hook: how many calls of [`Lin::free_the_chain`] are under way on this thread, one inside another, and the most there have been.
    static FREEING: std::cell::Cell<(u32, u32)> = const { std::cell::Cell::new((0, 0)) };
}

impl Lin {
    /// The `jump` of a step whose parent is `parent`. (Myers' skew-binary jump pointers, "An applicative random-access stack", 1983: a
    /// step jumps either to its parent or, when the parent's jump and that jump's jump are equally long, as far as the second. Then
    /// any earlier step is reached in a number of hops logarithmic in the chain's length. Weak: a step's parents own all that is before it.)
    fn jump_of_a_step_after(parent: Option<&Rc<Lin>>) -> Option<std::rc::Weak<Lin>> {
        let p = parent?;
        let len = |l: &Option<Rc<Lin>>| l.as_ref().map_or(0, |l| l.len);
        let first = p.jump.as_ref().and_then(std::rc::Weak::upgrade);
        let second =
            (first.as_ref()).and_then(|j| j.jump.as_ref().and_then(std::rc::Weak::upgrade));
        match p.len - len(&first) == len(&first) - len(&second) {
            true => second.as_ref().map(Rc::downgrade),
            false => Some(Rc::downgrade(p)),
        }
    }

    /// [`shows::Cx::binder_steps`] of the context of `depth` entries whose newest step is `newest`.
    pub(crate) fn binder_steps(newest: Option<&Lin>, depth: u32) -> Option<Vec<&Lin>> {
        let mut left = depth as usize;
        let mut newest_first = Vec::with_capacity(left);
        let mut at = newest;
        while let Some(l) = at {
            match l.ev {
                LinEv::Bind { lvl, .. } if lvl.0 as usize + 1 == left => {
                    left -= 1;
                    newest_first.push(l);
                }
                // (a branch entered at the empty context: it brings no entry)
                LinEv::Kernel { depth: 0 } if left == 0 => {}
                LinEv::Bind { .. } | LinEv::Kernel { .. } => return None,
                _ => {}
            }
            at = l.parent.as_deref();
        }
        newest_first.reverse();
        (left == 0).then_some(newest_first)
    }
}

/// The telescope by which the text reads a call of a variable, if it has an implicit position (`antt_text::copy::Variables::telescope`).
type Telescope = Option<std::sync::Arc<[antt_text::copy::Position]>>;

/// [`Telescope`] of a function that is being defined, where it is a variable ([`shows::AmbientShared::opaque_fns`]). `skeleton` has the binder of each implicit position of its signature,
/// and `told` the explicit positions that tell it. With it a call is shown as a call of an admitted function is,
/// `f p` and not `f {n = x} p`.
fn telescope_in_hand(skeleton: &[Option<ImplicitBinder>], told: &[determined::Told]) -> Telescope {
    use antt_text::copy::Position;
    let position = |(k, x): (usize, &Option<ImplicitBinder>)| match x {
        None => Position::Explicit,
        Some(x) => Position::Implicit {
            name: x.into(),
            told_by: told.get(k).copied().unwrap_or_default(),
        },
    };
    (skeleton.iter().any(Option::is_some))
        .then(|| skeleton.iter().enumerate().map(position).collect())
}

/// `telescopes` as a list by level, which ends at the last of them.
fn by_level(telescopes: impl Iterator<Item = (Lvl, Telescope)>) -> Vec<Telescope> {
    let mut list = Vec::new();
    for (lvl, telescope) in telescopes {
        let l = lvl.0 as usize;
        list.resize(list.len().max(l + 1), None);
        list[l] = telescope;
    }
    list
}

#[derive(Clone)]
pub(crate) enum LinEv {
    /// a kernel binder at level `lvl`, declared `name`; `surface`: the name its surface slot was
    /// written by, `None` for a binder that no written name finds
    Bind {
        lvl: Lvl,
        name: Name,
        surface: Option<Name>,
    },
    /// the text writes the binder at this level only applied, and reads its calls by this telescope ([`shows::Cx::bind_function`])
    AppliedOnly(Lvl, Telescope),
    /// the text reads calls of the binder at this level by this telescope ([`shows::Cx::read_by`])
    ReadBy(Lvl, Telescope),
    /// a surface name for a level already bound
    Alias { lvl: Lvl, name: Name },
    /// the kernel context was replaced by a branch's, now `depth` deep (deeper by its proof
    /// binders, or the same)
    Kernel { depth: u32 },
    /// of each level `None`: it is no longer displayed; or whether it now gives way ([`Display::gives_way`])
    Hide(Vec<(Lvl, Option<bool>)>),
    /// a host's term begins, under this many binders: they take the names that a reader has for them there
    Guest(Reach, u32),
}

/// A set of context levels, a bit a level. A nest of matches adds a level or two to [`Display`]'s sets at each match and every context
/// keeps its own, so whole copies would be the square of the nest's depth: a clone shares its chunks and copies one pointer per
/// chunk of 64 words. (The first `add` deep in a context pushes a word per 64 levels below.)
#[derive(Clone, Default)]
struct LevelSet(crate::pvec::PVec<u64>);

impl LevelSet {
    fn has(&self, l: Lvl) -> bool {
        (self.0.get(l.0 as usize / 64)).is_some_and(|bits| bits >> (l.0 % 64) & 1 == 1)
    }

    /// Put `l` in; whether it is new.
    fn add(&mut self, l: Lvl) -> bool {
        if self.has(l) {
            return false;
        }
        let word = l.0 as usize / 64;
        while self.0.len() <= word {
            self.0.push(0);
        }
        self.0.set(word, self.0[word] | 1 << (l.0 % 64));
        true
    }
}

/// Context levels in the order they were given: what the last `extend` gave, and the list before it. A clone is one pointer.
#[derive(Clone, Default)]
struct LevelList(Option<Rc<(Vec<Lvl>, LevelList)>>);

impl LevelList {
    fn extend(&mut self, run: Vec<Lvl>) {
        if !run.is_empty() {
            *self = LevelList(Some(Rc::new((run, std::mem::take(self)))));
        }
    }

    fn in_order(&self) -> Vec<Lvl> {
        let (mut runs, mut at) = (Vec::new(), self);
        while let Some(node) = &at.0 {
            runs.push(&node.0);
            at = &node.1;
        }
        runs.into_iter().rev().flatten().copied().collect()
    }
}

/// (By a loop: the list of a deep nest is as long as the nest, and the compiler's own drop would recurse along it.)
impl Drop for LevelList {
    fn drop(&mut self) {
        let mut next = self.0.take();
        while let Some(Ok((_, mut before))) = next.map(Rc::try_unwrap) {
            next = before.0.take();
        }
    }
}

/// See [`shows::Cx`]'s `display`.
#[derive(Clone, Default)]
pub(crate) struct Display {
    hidden: LevelSet,
    /// those of `hidden` that are an induction hypothesis no pattern has named (`(x → h)` names
    /// one) or a level a hypothesis had before a split re-bound it: a hole's placeholder leaves
    /// them out unless something it keeps mentions one ([`shows::meta::MetaCxt::hole`]); in the order they were given
    unnamed_hyps: LevelList,
    /// the levels of `unnamed_hyps`, as a set
    unnamed: LevelSet,
    /// the named scrutinee of an enclosing `elim`: in scope, but its cases may not use it bare
    /// — shown with that said
    matched: LevelSet,
    /// what is made beneath leaves these behind: a metavariable or a hole leaves them out of its telescope, but for one that its type mentions
    /// and for a dimension or cofibration, which every telescope keeps ([`shows::meta::MetaCxt::fresh`]). At a leaf of the compiler of matches they are: every binder of its own
    /// context that is not live there, and the variable that stands for the function
    left_behind: LevelSet,
    /// whether `left_behind` holds anything
    leaves_some_behind: bool,
    /// the binders that the elaborator made for the open places of a section, `(◌⊕ b)`: the text has no place to name one
    sections_places: LevelSet,
    /// the binders of the compiler of matches that a `_` in a pattern of the text passes over, each with the place of that `_` ([`shows::Cx::passing_over`])
    passed_over: Vec<(Lvl, Span)>,
    /// of the induction hypotheses that no pattern has named: the name of the field whose hypothesis each is, or none for the record of them by which a recursion goes more than one constructor
    /// down; and whether a pattern can name it here, `(y → hy)`, which is so of a field's in a case of an `elim` expression ([`shows::Cx::with_the_hypotheses_of`])
    hypotheses_of: Vec<(Lvl, Option<Name>, bool)>,
    /// what was elaborated for the tuples that `let`s take apart, where one may hold the constant of an `unfold … in`
    wholes: crate::pvec::PVec<(Lvl, TmId)>,
    /// the term that was read for a host, if the place lies in one
    guest: Option<Rc<AGuest>>,
    /// the named binders that have no entry ([`shows::Cx::bind_phantom`]), oldest first: each with its name and the number of entries before it
    no_entry: crate::pvec::PVec<(BinderId, Name, u32)>,
    /// oldest first; `told` never falls along it
    claimed: crate::pvec::PVec<Claimed>,
}

/// What [`shows::Cx::displaying_a_clause`] is told of the arguments.
pub(crate) type ArgumentsAtALeaf = (Vec<(Name, Option<Lvl>)>, Vec<(Lvl, Name)>);

/// A name that is not in scope and yet has a meaning when it is pasted. It is what a signature calls an argument of a function in whose clause the place lies: the refusal advises to bind
/// that argument. Or an `open f use *` above would bring it.
#[derive(Clone, Copy)]
struct Claimed {
    name: Name,
    /// The variable that it would mean, if it would mean one. [`Claimed::NOT_KNOWN`]: the claim only lifts the earlier ones.
    is: Option<Lvl>,
    /// it holds for the variables from this level on; of earlier ones a step of the lineage tells
    told: Lvl,
}

impl Claimed {
    const NOT_KNOWN: Option<Lvl> = Some(Lvl(u32::MAX));

    fn is_for_another_than(&self, level: Lvl) -> bool {
        self.is != Some(level) && self.is != Claimed::NOT_KNOWN
    }
}

/// [`crate::ast::Guest`], as a context has come into it.
struct AGuest {
    /// its arena and its first node
    is: (u32, u32),
    at: Span,
    instances_aside: bool,
    /// sorted
    names: Vec<(BinderId, Name)>,
    /// the binders that were in scope there
    around: surface::Surface<Option<(Lvl, Name, Option<TmId>)>>,
}

impl Display {
    /// The name by which a reader writes the binder `id`, which is called `name`. In a host's term a binder around the term has the name that it is lent under, or none; but one that
    /// is written in the term's own text keeps its name: what walks a term's root by itself, as of a signature's telescope, comes into the term beneath such binders.
    fn written_by(&self, id: BinderId, name: Name) -> Option<Name> {
        if let Some(guest) = &self.guest {
            if let Ok(k) = guest.names.binary_search_by_key(&id, |it| it.0) {
                return Some(guest.names[k].1);
            }
            let in_the_text = |byte| guest.at.start <= byte && byte < guest.at.end;
            if guest.around.by_id(id).is_some() && !id.place().is_some_and(in_the_text) {
                return None;
            }
        }
        id.nameable().then_some(name)
    }

    /// The claims whose `told` is at most `depth`, newest first.
    fn claims(&self, depth: Lvl) -> impl Iterator<Item = Claimed> {
        let (mut from, mut to) = (0, self.claimed.len());
        while from < to {
            let half = (from + to) / 2;
            match self.claimed[half].told <= depth {
                true => from = half + 1,
                false => to = half,
            }
        }
        (0..from).rev().map(|k| self.claimed[k])
    }

    /// What the signature calls the argument that was bound at `level` after [`shows::Cx::before_the_argument`].
    fn argument_bound_at(&self, level: Lvl) -> Option<Name> {
        let last = self.claims(level).next()?;
        (last.told == level && last.is == Some(level)).then_some(last.name)
    }

    /// Whether the variable at `level` is not to be shown as `name` where no text can write it: the name's newest claim is for something else. `depth`: as for [`Self::claims`].
    fn gives_way(&self, level: Lvl, name: Name, depth: Lvl) -> bool {
        let newest = self.claims(depth).find(|it| it.name == name);
        newest.is_some_and(|it| it.is_for_another_than(level))
    }

    fn a_hosts_own(&self, level: Lvl) -> Option<MadeFor> {
        let around = self.guest.as_ref()?.around.numbered();
        let mut its = (around.into_iter())
            .filter_map(|(_, id, slot)| {
                Some(self.written_by(id, slot.filter(|it| it.0 == level)?.1))
            })
            .peekable();
        (its.peek().is_some() && its.all(|name| name.is_none())).then_some(MadeFor::AHostsOwn)
    }

    /// What the elaborator made the variable at `level` for, if it is the open place of a section or one of `hypotheses_of`.
    fn made_for(&self, level: Lvl) -> Option<MadeFor> {
        if self.sections_places.has(level) {
            return Some(MadeFor::ASection);
        }
        let (_, field, nameable) =
            (self.hypotheses_of.iter().rev()).find(|(at, ..)| *at == level)?;
        Some(MadeFor::AHypothesis(*field, *nameable))
    }
}

#[cfg(test)]
thread_local! {
    /// (tests) how often [`shows::Cx::writable_at_levels`] has answered from the names noted; how often by going through every binder in scope;
    /// and how many answers of the first kind differed from `writable_in`'s
    pub(crate) static WAYS_TO_THE_NAMES: std::cell::Cell<(u64, u64, u64)> = const { std::cell::Cell::new((0, 0, 0)) };
}

/// (tests) `agrees`: of an answer from the names noted, whether it is `writable_in`'s. Counted, not asserted: a panic here would be caught
/// and reported as the declaration's own error, and a test that does not look at errors would pass.
#[cfg(test)]
pub(crate) fn count_the_way(agrees: Option<bool>) {
    let (noted, through_every_binder, differing) = WAYS_TO_THE_NAMES.get();
    WAYS_TO_THE_NAMES.set(match agrees {
        Some(agrees) => (
            noted + 1,
            through_every_binder,
            differing + u64::from(!agrees),
        ),
        None => (noted, through_every_binder + 1, differing),
    });
}

impl surface::Slot for Option<(Lvl, Name, Option<TmId>)> {
    fn level_and_name(self) -> Option<(u32, Name)> {
        self.map(|(l, name, _)| (l.0, name))
    }
}

// ------------------------------------------------------------ live display names (hover)

/// The display's question for a binder's written name, which the live scope's closure asks: whether a kernel item has exactly that
/// name. A module's name is not kept from a binder: beside a variable `prog` the library's item is written `package.prog.Mem.P`, which the
/// variable does not hide. A name with a dot is the whole name of the function that the variable stands for
/// ([`shows::Elab::name_in_hand`]), which may stand by its signature already.
pub(crate) fn display_name_taken(seen: seen::Seen<'_>, name: &str) -> bool {
    !name.contains('.') && seen.name_taken(name)
}

/// Whether `name` is how an item of the module being checked is written inside it: one half of the display's second question for a
/// binder's name (`LiveScope::own`; the other half is asked in [`shows::LiveNames::scope_under`]). Only the exact name is asked for, a question of a kind that is recorded
/// already: what heads a dotted name of the module, `Bool.no_confusion`, `f.@where.g`, is itself an item of it. Whether
/// some item's name BEGINS so would depend on which modules beneath this one the session holds.
pub(crate) fn own_item_named(seen: seen::Seen<'_>, name: &str) -> bool {
    seen.own_item_named(name).is_some()
}

/// The display's second question for a binder's name (`LiveScope::own`): whether `name` means something where the declaration stands, so that a binder which
/// no text can write is primed off it, and one that the reader wrote keeps it and hides that thing. It is an item of the module's own, a name that the
/// header brings, a name of the prelude's (a tactic's or a form's too), a part of an operator's name, a `where`-bound function of the declaration, or a name that an `open` line
/// brought, or a part of either; or it would be read as a section of an operator in scope.
///
/// The header is asked [`OfTheHeader::InAPattern`], so what it brings counts even where the group in hand binds the spelling somewhere. Such a binder hides the
/// header's item only from there on inward. A variable that the signature binds and the clause does not write, `{two : N}` under
/// `use lib.Low.{two}`, is not in scope at the clause's hole, so `two` written there means the item.
pub(crate) fn kept_from_an_unwritable_binder(
    seen: seen::Seen<'_>,
    here: &BroughtHere,
    name: &str,
) -> bool {
    let [names, parts] = here.words();
    let names_an_item = |word: &str| {
        // (both are asked: a promise hides the group's own item)
        seen.header_says(OfTheHeader::InAPattern, word) | own_item_named(seen, word)
            || seen.the_prelude_has(word)
            || crate::tactic::is_the_preludes(word)
            || names.contains(word)
    };
    names_an_item(name)
        || seen.names_a_part_of_an_operator(name)
        || parts.contains(name)
        // (Where nothing binds `◌+`, antt reads `◌+ z` under `◌+◌` as a section of that operator, and says nothing of the word's scope.)
        || with_a_hole_more(name).any(|operator| names_an_item(&operator))
        // (So too under an operator that is a variable: a record's earlier field, a clause's variable. It is asked whether the group's text binds the operator anywhere, so
        // the answer may be yes where that binder is not in view, which costs a variable that no text can write a prime.)
        || with_a_hole_more(name).any(|operator| seen.the_group_binds(&operator))
}

/// The names that `name`, a word with a hole, may be a section of: `name` with a hole more at its beginning, at its end, or at both. `◌+` gives `◌+◌`, and `◌∙◌` gives none. (A
/// word that lacks an inner hole of an operator is refused wherever it stands: `fixity::match_section`.)
fn with_a_hole_more(name: &str) -> impl Iterator<Item = String> {
    use antt_text::atoms::{begins_with_a_hole, ends_with_a_hole, has_a_hole};
    let (before, after) = (!begins_with_a_hole(name), !ends_with_a_hole(name));
    let more = [
        before.then(|| format!("◌{name}")),
        after.then(|| format!("{name}◌")),
        (before && after).then(|| format!("◌{name}◌")),
    ];
    (more.into_iter().flatten()).filter({
        let holed = has_a_hole(name);
        move |_| holed
    })
}

/// `ask`, put to each name once. One scope asks about the same name many times over (`LiveScope::kept`: at each decision
/// that is taken again and each suffix that is tried), and an answer costs look-ups in the kernel's tables of names.
/// No answer can change meanwhile: both callers' `ask` reads those tables through the shared borrow of a
/// [`seen::Seen`], and the tables have no interior mutability. The group's recorder keeps each name's first answer,
/// so the later questions added nothing to its reads.
fn remembered<'g>(ask: impl Fn(&str) -> bool + 'g) -> Box<dyn Fn(&str) -> bool + 'g> {
    let known = std::cell::RefCell::new(Map::<Box<str>, bool>::default());
    Box::new(move |name: &str| {
        if let Some(&answer) = known.borrow().get(name) {
            return answer;
        }
        let answer = ask(name);
        known.borrow_mut().insert(name.into(), answer);
        answer
    })
}

/// The copier that takes a term out of the arena to be shown, and the plain printer set up the same way. A build
/// with debug assertions holds the copy's layout in the core text format to what the printer prints, but only where no module is set
/// ([`antt_text::show::Home`]) and outside `module _` blocks: the printer writes every name whole, and every argument of
/// an item of a block.
struct Pens<'e> {
    printer: antt_text::print::Printer<'e>,
    copier: antt_text::copy::Copier<'e>,
}

impl Pens<'_> {
    fn with_output_cap(self, bytes: usize) -> Self {
        Pens {
            printer: self.printer.with_output_cap(bytes),
            copier: self.copier.with_output_cap(bytes),
        }
    }

    /// `t` copied under `names` (`Copier::term_under`). A build with debug assertions holds the core
    /// layout of the copy, its numerals written out, to what the plain printer prints ([`Pens`]).
    fn copy(
        &self,
        names: &mut antt_text::print::Names,
        floor: usize,
        (hidden, written): crate::live_scope::Beside<'_>,
        t: TmId,
    ) -> antt_text::show::Term {
        let term = (self.copier).term_under(names, floor, hidden, written, t);
        debug_assert!(self.agree(&term, names, floor, t));
        term
    }

    /// Whether `term`, the copy of `t`, is laid out in the core text format as the plain printer prints `t`; true without a look where a
    /// module is set ([`Pens`]), or the place lies in a `module _` block, whose items are copied otherwise, or an implicit argument that is left out was
    /// not copied, at which the core text is cut sooner than the printer's (`antt_text::show::Node::Uncopied`), or a `_` is written.
    fn agree(
        &self,
        term: &antt_text::show::Term,
        names: &mut antt_text::print::Names,
        floor: usize,
        t: TmId,
    ) -> bool {
        use antt_text::show::Node::{Uncopied, Written};
        let uncopied = |node: &_| match node {
            Written(text) => &**text == "_",
            node => matches!(node, Uncopied),
        };
        !term.home().prefix.is_empty()
            || self.copier.is_inside_blocks()
            || term.nodes().any(uncopied)
            || {
                use crate::message::antt_syntax::{LABELS, NAMES};
                antt_text::show::layout(&term.with_numerals_written_out(), NAMES, LABELS)
                    == self.printer.term_under(names, floor, t)
            }
    }

    /// [`Self::text_and_names`] of `t`, the binders of `scope` that have no name and that `t` mentions named for it. `at_sight` holds for this print alone.
    fn hover_text(
        &self,
        scope: &mut crate::live_scope::LiveScope<'_>,
        ts: &Terms,
        (depth, t): (u32, TmId),
        at_sight: &TypesAtSight,
    ) -> (String, Noted, bool) {
        let mut had = at_sight.clone();
        scope.swap_records(&mut had);
        let mut shown = self.text_and_names(scope, depth, t, &[]);
        if shown.0.contains("‹hidden›") {
            let mentioned = unnamed_mentioned(scope, ts, &[t], depth);
            shown = self.text_and_names(scope, depth, t, &mentioned);
        }
        scope.swap_records(&mut had);
        shown
    }

    /// The text of `t`, a term over the `depth` binders of `scope` (`mentioned`: as for
    /// [`crate::live_scope::LiveScope::show_at`]); where that text names an item or a variable of `scope`; and
    /// whether it shows a metavariable, a level's or a hole among them.
    fn text_and_names(
        &self,
        scope: &mut crate::live_scope::LiveScope<'_>,
        depth: u32,
        t: TmId,
        mentioned: &[usize],
    ) -> (String, Noted, bool) {
        use antt_text::copy::Referent;
        use antt_text::show::Node;
        scope.show_at(
            &self.copier,
            depth as usize,
            t,
            mentioned,
            |names, floor, (hidden, written)| {
                let (term, referents) =
                    (self.copier).term_under_with_referents(names, floor, hidden, written, t);
                debug_assert!(self.agree(&term, names, floor, t));
                use crate::message::antt_syntax::{LABELS, NAMES};
                let surface = antt_text::show::Syntax::Surface;
                let (text, noted) =
                    antt_text::show::layout_noting_names(surface, &term, NAMES, LABELS);
                let named = |id| {
                    let k = referents
                        .binary_search_by_key(&id, |(node, _)| *node)
                        .ok()?;
                    Some(match referents[k].1 {
                        // (a position past the scope's binders is that of a binder of the term itself)
                        Referent::Variable(position) => {
                            let lvl = u32::try_from(position.checked_sub(floor)?).ok()?;
                            Err((lvl < depth).then_some(Lvl(lvl))?)
                        }
                        Referent::Def(d) => Ok(Named::Item(KernelRef::Def(d))),
                        Referent::Sort(s) => Ok(Named::Item(KernelRef::Sort(s))),
                        Referent::Record(r) => Ok(Named::Item(KernelRef::Record(r))),
                        Referent::Con(c) => Ok(Named::Item(KernelRef::Con(c))),
                        // (no node refers to one)
                        Referent::Field(..) | Referent::ConOfParameters(_) => return None,
                    })
                };
                let names = (noted.into_iter())
                    .filter_map(|(id, at)| Some((at.start as u32..at.end as u32, named(id)?)))
                    .collect();
                // (A level is copied as its text, in which a level metavariable's name, `?ℓ0`, has a `?`. A declared
                // level's name may have one too: such a type is kept, and printed again as it is.)
                let open_in = |ls: &[antt_text::show::Level]| ls.iter().any(|l| l.contains('?'));
                let open = term.nodes().any(|node| match node {
                    Node::Meta(_) => true,
                    Node::Type(l) => l.contains('?'),
                    Node::Def(_, ls)
                    | Node::PathCon(_, ls)
                    | Node::DataTy(_, ls)
                    | Node::RecordTy(_, ls)
                    | Node::Elim(_, ls) => open_in(ls),
                    _ => false,
                });
                (text, names, open)
            },
        )
    }

    /// `terms`, each at `depth`, copied for one message by one assignment of names; the names that this settles stay in
    /// `scope` (`LiveScope::show_prefixes`).
    fn copy_keeping_the_names(
        &self,
        scope: &mut crate::live_scope::LiveScope<'_>,
        depth: u32,
        terms: &[TmId],
        mentioned: &[usize],
    ) -> Vec<Part> {
        let reqs: Vec<(usize, TmId)> = terms.iter().map(|&t| (depth as usize, t)).collect();
        scope.show_prefixes(&self.copier, &reqs, mentioned, |names, floor, beside, t| {
            self.copy(names, floor, beside, t).into()
        })
    }
}

/// A checkpoint of a [`shows::LiveNames`]' scope, and which it is of those that the scope has been asked for.
type Checkpoint = (crate::live_scope::LiveMark, usize);

/// A step that a [`shows::LiveNames`]' scope took, or a type printed between two steps. Taken again in their order, the
/// steps give a new scope, at each printing, the names that the first scope had there.
enum LiveStep {
    /// a new scope, under these level names
    Begin(Vec<std::sync::Arc<str>>),
    Checkpoint,
    /// back to a checkpoint: which, of those since the scope began
    Restore(usize),
    Truncate(usize),
    Push(crate::live_scope::LiveBinder),
    Assign(usize, crate::live_scope::LiveBinder),
    Hold(std::sync::Arc<str>),
    /// and whether faces bear on them
    FoundAgain(std::sync::Arc<[antt_text::copy::Found]>, bool),
    /// here a type was printed: which of [`shows::Elab::printed_early`]
    Printed(usize),
}

/// What a declaration's own text brings into scope beside its variables ([`shows::Elab::brought_here`]). Both lists are in the group's key.
#[derive(Clone)]
pub(crate) struct BroughtHere {
    /// [`shows::Elab::opened`]
    opened: std::sync::Arc<[crate::scope::OpenedHere]>,
    /// [`shows::Elab::where_names`]
    where_names: std::sync::Arc<[std::sync::Arc<str>]>,
    /// [`BroughtHere::words`], once asked
    words: std::sync::Arc<std::sync::OnceLock<[crate::hash::TextSet<String>; 2]>>,
}

impl BroughtHere {
    /// The `where` names with the first segment of each opened name; and all the names whole, with the parts of those that are operators'.
    fn words(&self) -> &[crate::hash::TextSet<String>; 2] {
        self.words.get_or_init(|| {
            let opened = || self.opened.iter().flat_map(|o| o.spellings());
            let wheres = || self.where_names.iter().map(|w| &**w);
            let names = wheres().chain(opened().map(antt_text::show::first_name));
            let parts = (opened().chain(wheres())).flat_map(|it| parts_of(it).chain([it]));
            [
                names.map(str::to_string).collect(),
                parts.map(str::to_string).collect(),
            ]
        })
    }
}

/// The levels below `depth` that have a line, outermost first, but each behind the lines that it names (as far as no two name each other). `line` is told whether the line has moved up ahead of its turn. It gives `None` for a level with no
/// line, and otherwise the terms of the line that count, each with the number of variables over which it stands.
fn each_behind_what_it_names(
    terms: &Terms,
    depth: u32,
    line: impl Fn(u32, bool) -> Option<Vec<(TmId, u32)>>,
) -> Vec<u32> {
    let (mut order, mut met) = (Vec::new(), vec![false; depth as usize]);
    // (`true`: what it names is listed already)
    let mut work: Vec<(u32, bool)> = (0..depth).rev().map(|l| (l, false)).collect();
    while let Some((l, ready)) = work.pop() {
        if ready {
            order.push(l);
        // (in its own turn only the later levels wait)
        } else if let Some(shown) = line(l, work.len() as u32 != depth - 1 - l)
            && !std::mem::replace(&mut met[l as usize], true)
        {
            work.push((l, true));
            let from = work.len();
            let mut named = |it: u32| work.extend((!met[it as usize]).then_some((it, false)));
            for (t, over) in shown {
                derived::free_levels(terms, t, over, &mut named);
            }
            work[from..].sort_unstable_by(|a, b| b.cmp(a));
        }
    }
    order
}

/// The levels below `depth` that a print of one of `terms` shows ([`derived::free_levels_once_shown`]) and `scope` has no name for (outermost first).
fn unnamed_mentioned(
    scope: &crate::live_scope::LiveScope<'_>,
    ts: &Terms,
    terms: &[TmId],
    depth: u32,
) -> Vec<usize> {
    let mut seen: Set<u32> = Set::default();
    // (a term that a zonk wrote as a graph can be a tree of any size: a node is walked once for each number of binders above it)
    let mut walked = Set::default();
    for &t in terms {
        // (what the printer leaves out of a metavariable's arguments needs no name)
        let left_out = |l: u32| !scope.writable(l as usize);
        derived::free_levels_once_shown(ts, &mut walked, t, depth, &left_out, &mut |l| {
            seen.insert(l);
        });
    }
    seen.into_sorted()
        .map(|l| l as usize)
        .filter(|&l| l < scope.depth() && !scope.shown(l))
        .collect()
}

/// `t` in the context without its last `by` variables; `None` if it names one of them.
fn moved_down(ts: &Terms, t: TmId, by: u32) -> Option<TmId> {
    let moved = ts.rebuild_free_vars(t, &mut |ts, _, i, under| match i.checked_sub(by) {
        Some(i) => Ok(ts.add(Tm::Var(antt_terms::syntax::Ix(i + under)))),
        None => Err(()),
    });
    moved.ok()
}

/// How many nodes `t`, a term over `depth` variables, has as a tree, counted no further than one past [`SHOWN_STEPS`]; and the sum of `weights`, by level, over the variables among those.
pub(crate) fn weighed(ts: &Terms, t: TmId, depth: u32, weights: &Map<u32, u64>) -> (u64, u64) {
    let (mut nodes, mut sum, mut todo) = (0, 0u64, vec![(t, 0)]);
    while nodes <= SHOWN_STEPS
        && let Some((t, under)) = todo.pop()
    {
        nodes += 1;
        if let Tm::Var(x) = ts.get(t)
            && let Some(weight) =
                termmap::level_if_free(depth, under, x).and_then(|l| weights.get(&l))
        {
            sum = sum.saturating_add(*weight);
        }
        ts.push_children_under(t, under, &mut todo);
    }
    (nodes, sum)
}

/// Whether anything in `t` could unfold or reduce when normalized: a definition, an
/// application or projection, a `let`, a metavariable, an eliminator — anything but type formers,
/// constructors, literals and variables (none marked `unstable` by level — a dimension an
/// assumed face may decide; the term is scoped at `depth`; a `let` appears only in a type that was
/// read with its sharing kept, and counts as reducible). Conservative: an unknown form counts as reducible.
fn could_reduce(ts: &Terms, t: TmId, depth: u32, unstable: &[bool]) -> bool {
    use antt_terms::syntax::Tm;
    // a variable of the context that a face may decide (a dimension) can make the type reduce;
    // one bound inside the type cannot
    let mut unfolds = false;
    derived::free_levels(ts, t, depth, &mut |l| {
        unfolds |= unstable.get(l as usize).copied().unwrap_or(false);
    });
    if unfolds {
        return true;
    }
    let (mut stack, mut seen) = (vec![t], crate::hash::Set::new());
    while let Some(t) = stack.pop() {
        if !seen.insert(t) {
            continue;
        }
        match ts.get(t) {
            Tm::Var(_)
            | Tm::Type(_)
            | Tm::DataTy(..)
            | Tm::RecordTy(..)
            | Tm::Lit(_)
            | Tm::I0
            | Tm::I1 => {}
            Tm::Pi(..) | Tm::Lam(..) | Tm::RecTy(_) | Tm::Rec(_) | Tm::Con(..) => {
                stack.extend(ts.children(t));
            }
            // an application spine: structural when its head is a type former, a constructor
            // or a variable (its arguments may still reduce); anything else may unfold
            Tm::App(..) => {
                let mut h = t;
                while let Tm::App(f, a) = ts.get(h) {
                    stack.push(a);
                    h = f;
                }
                match ts.get(h) {
                    Tm::Var(_) | Tm::DataTy(..) | Tm::RecordTy(..) | Tm::Con(..) => stack.push(h),
                    _ => return true,
                }
            }
            _ => return true,
        }
    }
    false
}

/// A printed cofibration with each equation written variable-first — `i = 0`, as declarations,
/// faces and read-back write them (a term shown as its author wrote it may hold `0 = i`).
/// Equations between two variables or two constants are left as printed, and so
/// is a trailing [`antt_text::print::CUT_MARKER`] (where the printer stopped a long text).
pub(crate) fn as_written(cof: &str) -> String {
    let (whole, mut cof) = (cof, cof);
    while let Some(text) = cof.strip_suffix(antt_text::print::CUT_MARKER) {
        cof = text.trim_end_matches(' ');
    }
    let markers = &whole[cof.len()..];
    let toks: Vec<&str> = cof.split(' ').collect();
    let mut out: Vec<String> = toks.iter().map(|s| (*s).to_string()).collect();
    let mut k = 0;
    while k + 2 < toks.len() {
        if toks[k + 1] != "=" {
            k += 1;
            continue;
        }
        let lhs = toks[k].trim_start_matches(['(', '[']);
        let open = &toks[k][..toks[k].len() - lhs.len()];
        let rhs = toks[k + 2].trim_end_matches([')', ']']);
        let close = &toks[k + 2][rhs.len()..];
        if matches!(lhs, "0" | "1") && !matches!(rhs, "0" | "1") {
            out[k] = format!("{open}{rhs}");
            out[k + 2] = format!("{lhs}{close}");
        }
        k += 3;
    }
    out.join(" ") + markers
}

// ------------------------------------------------------------------------ looking at values

/// The kind of pattern that has bound a variable.
#[derive(Clone, Copy)]
pub(crate) enum BoundIn {
    /// of a clause or a case, or a tuple inside one: a constructor can be written in the variable's place
    AMatch,
    /// the tuple pattern, or the record's pattern, of a λ or a `let`, which holds names, `_` and patterns of those two kinds alone
    ATupleOfNames,
}

/// What stands at the head of `v` AT SIGHT: nothing is forced or unfolded, so no step, toil or read is spent. For a question that may cost an admitted
/// text nothing, and whose "don't know" does no harm.
pub(crate) enum AtSight {
    /// a sort applied: `ℕ` and `Vec A n` are at sight, since a Π's domain is evaluated when the Π is
    Data(SortRef),
    /// a reference to a definition, still folded: one that unfolds, or a sealed one, which has no body to look at
    Folded(DefId),
    /// anything else, a solved metavariable and a computation that has not been run among it
    Other,
}

/// What makes something a pretype: said in a message about one when [`line_hint`] is empty.
pub(crate) const A_PRETYPE_IS: &str = " (a pretype is, or has inside it, a cubical subtype, a partial type, or a function from `𝕀` or `𝔽`)";

/// What makes `t` a pretype, marked in `found` in this order: a function from `𝕀`; one into a subtype with no faces; anything else.
fn pretype_reasons(ts: &Terms, t: TmId, found: &mut [bool; 3]) {
    let (mut work, mut met) = (vec![t], crate::hash::Set::new());
    while let Some(mut t) = work.pop() {
        if !met.insert(t) {
            continue;
        }
        let mut from_i = false;
        loop {
            match ts.get(t) {
                Tm::Pi(_, dom, cod) => {
                    match ts.get(dom) {
                        Tm::IType => from_i = true,
                        Tm::CofType | Tm::PrfType(_) => found[2] = true,
                        _ => work.push(dom),
                    }
                    t = cod;
                }
                // (a type that was read back with its sharing kept: what is bound is a part, and no type former of the whole)
                Tm::Let(.., body) => t = body,
                _ => break,
            }
        }
        found[0] |= from_i;
        if let Tm::SubTy(_, phi, _) = ts.get(t) {
            let faceless = from_i && matches!(ts.get(phi), Tm::CofBot);
            found[if faceless { 1 } else { 2 }] = true;
        }
    }
}

/// What a refusal of the pretype `t` goes on to say ([`only_lines_in_words`]).
pub(crate) fn line_hint(ts: &Terms, t: TmId) -> &'static str {
    only_lines_in_words(only_lines(ts, t).as_ref())
}

/// Whether functions from `𝕀`, or from `𝕀` into a subtype with no faces, are all that makes `t` a pretype. (Public for a tactic that refuses a pretype, as antt's own do.)
pub(crate) fn only_lines(ts: &Terms, t: TmId) -> Option<crate::matter::clauses::OnlyLines> {
    use crate::matter::clauses::OnlyLines;
    let mut found = [false; 3];
    pretype_reasons(ts, t, &mut found);
    match found {
        [true, false, false] => Some(OnlyLines::Lines),
        [true, true, false] => Some(OnlyLines::LinesIntoASubtypeWithNoFaces),
        _ => None,
    }
}

/// What a refusal of a pretype goes on to say of [`only_lines`]: what to write instead.
pub(crate) fn only_lines_in_words(
    only: Option<&crate::matter::clauses::OnlyLines>,
) -> &'static str {
    use crate::matter::clauses::OnlyLines;
    match only {
        Some(OnlyLines::Lines) => {
            "; `(i : 𝕀) → A` is a pretype: the type of lines is the extension type with no faces, `(i : 𝕀) → A [ ]`, with the same `λ i. t` and `p i` (several dimensions share one binder, `(i j : 𝕀) → A [ ]`; an `A` made with `→`, `×` or an operator goes in parentheses)"
        }
        Some(OnlyLines::LinesIntoASubtypeWithNoFaces) => {
            "; the `[ ]` in that type makes a subtype with no faces of what stands just before it, and a function from `𝕀` into that is a pretype; the type of lines is the extension type with no faces, `(i : 𝕀) → A [ ]`: name the binder, and let the `[ ]` follow the whole of `A` (a function type in parentheses: `(i : 𝕀) → (B → C) [ ]`)"
        }
        _ => "",
    }
}

#[cfg(test)]
mod level_collections {
    use super::*;

    #[test]
    fn a_level_set_answers_like_a_set_and_a_clone_is_its_own() {
        let mut s = LevelSet::default();
        assert!(!s.has(Lvl(0)) && s.add(Lvl(70)) && !s.add(Lvl(70)) && s.add(Lvl(0)));
        let kept = s.clone();
        assert!(s.add(Lvl(63)) && s.add(Lvl(64)) && s.add(Lvl(1_000_000)));
        let has =
            |s: &LevelSet| [0, 1, 63, 64, 70, 71, 1_000_000, 1_000_001].map(|l| s.has(Lvl(l)));
        assert_eq!(has(&s), [true, false, true, true, true, false, true, false]);
        assert_eq!(
            has(&kept),
            [true, false, false, false, true, false, false, false]
        );
    }

    #[test]
    fn a_level_list_keeps_the_order_given_and_a_long_one_is_dropped_without_recursion() {
        let mut l = LevelList::default();
        l.extend(vec![Lvl(5), Lvl(2)]);
        l.extend(vec![]);
        let kept = l.clone();
        l.extend(vec![Lvl(1)]);
        assert_eq!(l.in_order(), [Lvl(5), Lvl(2), Lvl(1)]);
        assert_eq!(kept.in_order(), [Lvl(5), Lvl(2)]);
        (0..1_000_000).for_each(|k| l.extend(vec![Lvl(k)]));
        assert_eq!(l.in_order().len(), 1_000_003);
    }

    /// Every step in the building of every context is one [`Lin`] on the heap.
    #[test]
    fn a_step_of_a_context_stays_small() {
        let size = std::mem::size_of::<Lin>();
        assert!(size <= 136, "a step of a context is {size} bytes");
    }

    /// A chain of a million contexts is let go on a small stack, whole: owned by its last link alone, with
    /// links held from outside too and let go before or after it, and under a context held by value.
    #[test]
    fn a_long_chain_of_contexts_is_freed_on_a_small_stack_and_whole() {
        const LINKS: usize = 1_000_000;
        // (with its jump, as `Cx::step_defining` gives it one: a weak pointer to a link keeps `Rc::get_mut` from it)
        let over = |parent: Option<Rc<Lin>>| Lin {
            len: parent.as_ref().map_or(0, |p| p.len) + 1,
            jump: Lin::jump_of_a_step_after(parent.as_ref()),
            binds: 0,
            one_by_one: false,
            ev: LinEv::Kernel { depth: 0 },
            parent,
            closed: Default::default(),
            elaborated: Default::default(),
            determined: Default::default(),
        };
        let on_a_small_stack = std::thread::Builder::new().stack_size(64 << 10);
        let freed = on_a_small_stack.spawn(move || {
            let bottom = Rc::new(over(None));
            // the chain's tip, and every `every`-th link besides
            let chain = |every: usize| {
                let (mut tip, mut held) = (Rc::clone(&bottom), Vec::new());
                for k in 0..LINKS {
                    tip = Rc::new(over(Some(tip)));
                    if k % every == 0 {
                        held.push(Rc::clone(&tip));
                    }
                }
                (tip, held)
            };
            for every in [1, 3, 100_000, LINKS + 1] {
                let (tip, held) = chain(every);
                drop(tip);
                drop(held);
                assert_eq!(Rc::strong_count(&bottom), 1, "the tip first, {every}");
                assert_eq!(Rc::weak_count(&bottom), 0, "the tip first, {every}");
                let (tip, held) = chain(every);
                drop(held);
                drop(tip);
                assert_eq!(Rc::strong_count(&bottom), 1, "the tip last, {every}");
                assert_eq!(Rc::weak_count(&bottom), 0, "the tip last, {every}");
                // (by a loop alone: no freeing inside a freeing, which a jump left alive would cause at each link that it names)
                assert_eq!(FREEING.get(), (0, 1), "{every}");
            }
            drop(over(Some(chain(LINKS + 1).0)));
            assert_eq!(
                Rc::strong_count(&bottom),
                1,
                "under a context held by value"
            );
        });
        freed.expect("a thread").join().expect("no panic");
    }
}

/// Keeps a context's number its own ([`shows::Cx::identity`]).
#[derive(Clone)]
pub(crate) struct Held(#[expect(dead_code, reason = "it is held, and not read")] Option<Rc<Lin>>);

impl NfSide {
    /// Marks `jobs`, a refusal's own and those of the refusals that it holds, as those of later refusals, by numbers that none of `before` has.
    pub(crate) fn are_of_later_refusals(jobs: &mut [NfJob], before: &[NfJob]) {
        let taken = (before.iter()).filter_map(|job| job.side.as_ref()?.of_a_later_refusal);
        let next = 1 + taken.max().unwrap_or(0);
        for side in jobs.iter_mut().filter_map(|job| job.side.as_mut()) {
            side.of_a_later_refusal = Some(next + side.of_a_later_refusal.unwrap_or(0));
        }
    }
}
