// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Copies a kernel term out of the arena into a [`Term`]: it looks up the names of the items that the term
//! mentions, chooses a name for every binder, and recognizes the shapes that have a spelling of their own
//! (a path type, a `×` type). It walks the term as `crate::print::Printer` does, so that the names
//! are the ones that printer chooses.

use crate::names::Made;
use crate::print::{Names, Printer, free_indices, holds, occurs, positional};
use crate::show::{
    Applying, Home, ImplicitName, Item, Level, NameWriter, Node, NodeId, Ref, Spelling, Term,
    trial::{ForATrial, Trial},
};
use antt_terms::Globals;
use antt_terms::StackBudget;
use antt_terms::interval::{Cof, CofF, CofVar, Holds, I, ILvl};
use antt_terms::level::LevelParam;
use antt_terms::published::{Items, Showing};
use antt_terms::syntax::{
    Args, ConRef, DefId, Fields, LevelArgs, Name, RecordId, SortRef, Terms, Tm, TmId,
};
use std::cell::Cell;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

mod known;
use known::{Closed, Known, Shape};

/// What a node of a copy refers to by its name. A [`Term`] holds no handle into a session, so this is given beside
/// it ([`Copier::term_under_with_referents`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Referent {
    /// The variable that `taken[position]` names. It is one of the caller's if the position is below the length
    /// that `taken` had at the call, and else one that the term itself binds.
    Variable(usize),
    Def(DefId),
    Sort(SortRef),
    Record(RecordId),
    Con(ConRef),
    /// The field of that number of a declared record. No node refers to one: it is what [`Copier::knowing_implicits`]'s question is
    /// asked about for an application of `r.f`.
    Field(RecordId, u32),
    /// A constructor read as the function of its type's parameters, all implicit, and of its fields. No node refers to one either.
    ConOfParameters(ConRef),
}

type ByItem<T> = std::cell::RefCell<crate::hashed::Map<Referent, T>>;

/// Of an item, under `name`: where its own name begins in its whole name, the ways to write it, and how it is written if no path leads to its module.
struct Asked {
    name: Arc<str>,
    own: Option<u32>,
    ways: Vec<Spelling>,
    otherwise: std::cell::OnceCell<Option<Spelling>>,
    /// [`Copier::knowing_what_gave_way`]'s answer
    gave_way: Option<String>,
    used: std::cell::OnceCell<Option<Option<crate::show::Fixity>>>,
}

/// [`Copier::knowing_where_own_names_begin`]'s question.
pub type OwnNames<'g> = Box<dyn Fn(Referent, &str) -> Option<u32> + 'g>;

/// [`Copier::knowing_what_gave_way`]'s question.
pub type GaveWay<'g> = Box<dyn Fn(DefId) -> Option<String> + 'g>;

/// How many arguments, those of nested calls among them, are looked at for one mark ([`Copier::folding_what_is_passed_on`]), and how many nodes for one [`Walk::can_wait`].
const ARGUMENTS_LOOKED_AT: u32 = 1024;

/// How many calls, one inside another, are looked at for one [`Walk::wants_its_place`], and how many constructors' values for the arguments of one spine ([`Walk::tells`]). Past them the answer is no.
const CALLS_THAT_WAIT: u32 = 32;

/// [`Copier::inside_blocks`]'s question.
pub type Silent<'g> = Box<dyn Fn(Referent) -> (u32, u32) + 'g>;

/// One position of an item's telescope ([`Copier::knowing_implicits`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Position {
    Explicit,
    Implicit { name: ImplicitName, told_by: Told },
}

/// The later explicit positions whose types determine an implicit one EXACTLY, as far as antt recorded them at the item's declaration. There it stands whole, as a pattern, with
/// nothing above it that a use can make drop it: not in the spine of a variable, be that an argument, which the use supplies (`P a` at `P := λ _. ℕ` forgets `a`), or one that the
/// type binds (at a type with one element, conversion reads neither side). Nor does it stand in a part whose type depends on an earlier part that mentions it. So two applications whose
/// arguments at such a position have one type have one value here, up to computation (argued, not proved).
///
/// A bit for each of the next 64 positions. Packed: a loaded library has one for each position.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(Rust, packed)]
pub struct Told(u64);

impl Told {
    pub const BY_NONE: Told = Told(0);

    fn bit(later: usize) -> u64 {
        let bit = (later.checked_sub(1)).and_then(|it| 1u64.checked_shl(it.try_into().ok()?));
        bit.unwrap_or(0)
    }

    /// With the position that comes `later` positions after the implicit one.
    #[must_use]
    pub fn and_by(self, later: usize) -> Told {
        Told(self.0 | Told::bit(later))
    }

    pub fn is_by(self, later: usize) -> bool {
        self.0 & Told::bit(later) != 0
    }

    #[must_use]
    pub fn on_both(self, other: Told) -> Told {
        Told(self.0 & other.0)
    }

    pub fn bits(self) -> u64 {
        self.0
    }

    pub fn of_bits(bits: u64) -> Told {
        Told(bits)
    }
}

/// An implicit position of one application: a number for the head with its arguments, and the position. Applications that are written alike share it, and so do arguments in `⦃ ⦄` that are.
pub type Site = (u64, u32);

/// The position in the [`Site`] of an argument in `⦃ ⦄`.
const AN_INSTANCE: u32 = u32::MAX;

/// Who can read a print back ([`Copier::asking`]).
pub trait Reader {
    /// A hash of `t`, a type over the first `depth` variables, and of all that decides how a print of it is read. `None`: no print of it is read back.
    fn asked(&self, t: TmId, depth: usize) -> Option<u64>;
    /// Whether the variable at that level has a name that may not be used at the place.
    fn is_barred(&self, level: u32) -> bool;
    /// Whether it has all the candidates that a look-up has at the place.
    fn knows_the_instances(&self) -> bool;
    /// A hash of the term's tree, binder names apart.
    fn number(&self, t: TmId) -> u64;
    /// How `trial`, a print of the type `t` over the first `depth` variables of the context, is read there.
    fn reads(&self, trial: &Trial, t: TmId, depth: usize) -> Reading;
    fn settled(&self) -> &Settled;
}

/// The arguments that each print writes, by a hash of the type, its context and the rule's text. A [`Site`] is kept as its places in the rule's copy, since its own number depends on the depth.
pub type Settled = std::cell::RefCell<crate::hashed::Map<u64, Writes<usize>>>;

/// [`Reader::reads`]'s answer.
pub enum Reading {
    /// it is read as a type that converts with the one that was printed
    Back,
    /// these arguments, which the print leaves out, were not found
    Wants(Vec<Site>),
    /// it is refused, or read as another type
    Otherwise,
    /// it was not read
    Untried,
}

/// Which arguments in braces a copy writes.
#[derive(Clone, Default)]
pub enum Braces<S> {
    /// those that no printed argument determines ([`implicits_told`])
    #[default]
    ByTheRule,
    These(std::rc::Rc<[S]>),
    All,
}

/// The same, and which of those in `⦃ ⦄` that their rule writes, if not all.
#[derive(Clone, Default)]
pub struct Writes<S = Site>(Braces<S>, Option<std::rc::Rc<[S]>>);

impl<S> Writes<S> {
    fn by<T>(&self, others: impl Fn(&[S]) -> Option<Vec<T>>) -> Option<Writes<T>> {
        let braces = match &self.0 {
            Braces::ByTheRule => Braces::ByTheRule,
            Braces::These(these) => Braces::These(others(these)?.into()),
            Braces::All => Braces::All,
        };
        match &self.1 {
            Some(these) => Some(Writes(braces, Some(others(these)?.into()))),
            None => Some(Writes(braces, None)),
        }
    }
}

/// How many prints are read, each with more arguments put back, before the rule's print is tried.
const ROUNDS: usize = 6;

/// A longer print goes by the rule: it would take long to read.
const READ_AT_MOST: usize = 2048;

/// An instance ([`Variables::is_found_again`]): a definition or a variable by its level, under calls of these definitions, the outermost first. Each takes one instance argument, which determines its others.
pub type Found = (Vec<DefId>, Referent);

/// [`Copier::knowing_what_a_pattern_reads_as_an_item`]'s question.
pub type ItemsNamed<'g> = Box<dyn Fn(&str) -> bool + 'g>;

/// [`Copier::knowing_implicits`]'s question.
pub type Telescopes<'g> = Box<dyn Fn(Referent) -> Option<Arc<[Position]>> + 'g>;

/// [`Copier::knowing_the_parents`]'s question: of a record, a field of it by its number, and the name that is wanted behind that field.
pub type LooksThrough<'g> = Box<dyn Fn(RecordId, usize, &str) -> bool + 'g>;

/// A name that an `open` line gave a field of the value that it opened, and that is in force at the place where a term is shown
/// ([`Copier::knowing_the_opened`]). Or, with no `labels`, a variable or a definition of the `module _` blocks that is itself an operator and can
/// be used in operator form at the place; or a definition or a variable under the names that are lent for it ([`Copier::with_names_that_are_lent`]).
#[derive(Clone, Debug)]
pub struct Opened {
    pub name: Arc<str>,
    /// the head of the opened value; or the operator itself
    pub head: OpenedHead,
    /// the labels of the opened value's projections, in order, and then the field's; none for an operator of the blocks' own
    pub labels: Box<[Arc<str>]>,
    /// of a path that a host lends: the variable of the blocks that its first name means, counted as in `head`; none if it means no such variable
    pub through: Option<u32>,
    /// the name is an operator's, and can be used in operator form at the place
    pub operator: bool,
    /// the fixity that is in force for it at the place, if one is
    pub fixity: Option<crate::show::Fixity>,
    /// the field's own type has an implicit argument
    pub implicit: bool,
    /// a call that the name comes to may be printed by it
    pub names_calls: bool,
}

/// A name for an item at certain levels and leading arguments ([`Copier::knowing_what_lines_pass`]).
#[derive(Clone, Debug)]
pub struct Used {
    pub name: Arc<str>,
    pub levels: Vec<antt_terms::level::Level>,
    /// over the first `over` variables of the blocks that the place lies in
    pub terms: Vec<TmId>,
    pub over: u32,
    /// what `levels` and `terms` come from
    pub passes: crate::show::Passes,
    /// as [`Opened::operator`] and [`Opened::fixity`]
    pub operator: bool,
    pub fixity: Option<crate::show::Fixity>,
}

impl Used {
    fn as_an_operator(&self, may_be: bool) -> Opened {
        Opened {
            name: self.name.clone(),
            head: OpenedHead::Lent,
            labels: [].into(),
            through: None,
            operator: self.operator && may_be,
            fixity: self.fixity,
            implicit: false,
            names_calls: false,
        }
    }
}

pub type AsksForUsed<'g> = Box<dyn Fn(Referent) -> Vec<Used> + 'g>;

/// [`Copier::knowing_what_that_computes_to`]'s question.
pub type UsedComputed<'g> = Box<dyn Fn(&Used) -> Vec<Vec<TmId>> + 'g>;

/// The head of a value that an `open` line opened, or an operator of the blocks' own ([`Opened`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OpenedHead {
    /// a variable of the `module _` blocks that the place lies in, counted from the first of the outermost
    Variable(u32),
    /// a definition, at the blocks' own variables if it was declared under some of them
    Def(DefId),
    /// a constructor under a path that a host lends, which takes nothing of its blocks
    Con(ConRef),
    /// a variable whose name at the place is a path; or a name that a host's scope has taken, and under which nothing is written
    Lent,
}

/// What the variables of a term stand for where two terms are compared (`Walk::alike`).
#[derive(Clone, Copy)]
enum Under {
    /// the first so many variables in view at the place, which begin with those of the `module _` blocks
    First(usize),
    /// by their number in [`Walk::binders`]
    Binders(usize),
}

/// A term, and what its variables stand for.
type Closure = (TmId, Under);

/// The λs and `let`s that a body stands under.
struct Binders {
    /// what is put for each, the last first; nothing for a λ that η drops
    given: Vec<Option<Closure>>,
    /// of a definition's body: its level arguments, as the place has them
    levels: Option<Vec<antt_terms::level::Level>>,
    /// what lies outside them
    around: Under,
}

/// What an opened name comes to ([`Walk::comes_to`]).
struct ComesTo {
    head: Closure,
    /// the last first
    arguments: Vec<Closure>,
}

/// How many nodes [`Walk::alike`] compares, and how many steps [`Walk::reduced`] takes.
const ALIKE: u32 = 64;

/// How many projections [`Walk::alike`] may take for their values, for one node of the copy.
const REDUCED: u32 = 16;

/// [`Copier::knowing_the_opened`]'s question.
pub type OpenedNames<'g> = Box<dyn Fn() -> Vec<Opened> + 'g>;

/// [`Copier::unfolding_what_cannot_be_named`]'s question.
pub type StandsFor<'g> = Box<dyn Fn(TmId) -> Option<TmId> + 'g>;

/// [`Copier::copying_in_place_of`]'s question: a term, where it stands, and which of its nodes must stay the nodes that they are, with all beneath them: those
/// are known by their numbers ([`Copier::showing_as_written`]).
pub type InPlaceOf<'g> = Box<dyn Fn(TmId, Standing, &dyn Fn(TmId) -> bool) -> TmId + 'g>;

/// What [`Copier::keeping_a_count`] is given: see there.
pub struct Count<'g> {
    pub begins: Box<dyn Fn(Walked) + 'g>,
    pub again: Box<dyn Fn(&Term) -> bool + 'g>,
    pub binding: Binding<'g>,
    pub stands: Box<dyn Fn(&Term) -> bool + 'g>,
}

/// A definition at its level arguments.
pub type Instance = (DefId, Box<[antt_terms::level::Level]>);

/// [`Count::binding`]: shown a copy of a term, the definitions that it marks, and that term. The answer is the term beneath one `let` for each definition that is listed with it, the
/// outermost first. Each `let` has its definition's type, and the definition for its value.
pub type Binding<'g> = Box<dyn Fn(&Term, &[Instance], TmId) -> Option<(TmId, Vec<Instance>)> + 'g>;

/// What [`Count::begins`] is told of the walk that begins.
#[derive(Clone, Copy, Debug)]
pub struct Walked {
    /// How many level parameters have names in the copy. One past them is printed as a level metavariable.
    pub levels_named: usize,
    /// the copy that the first walk made of the same term was turned down ([`Count::again`])
    pub again: bool,
    /// the term stands beneath [`Count::binding`]'s `let`s
    pub with_lets: bool,
    /// the most bytes that a display of the copy is to hold, if the copier was told ([`Copier::with_output_cap`])
    pub cap: Option<usize>,
}

/// What [`Copier::reading_definitions`]'s question asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    DeclaredType,
    /// `None` of a definition that does not unfold everywhere
    Body,
}

/// [`Copier::reading_definitions`]'s question.
pub type Definitions<'g> = Box<dyn Fn(DefId, Part) -> Option<TmId> + 'g>;

/// [`Copier::seeing_through_seals`]'s question.
pub type BehindSeals<'g> = Box<dyn Fn(DefId) -> Option<TmId> + 'g>;

/// [`Copier::marking_what_cannot_be_written`]'s question.
pub type Unwritable<'g> = Box<dyn Fn(Referent, &str) -> bool + 'g>;

/// What one walk gives (`Copier::walk`).
type Walks = (Term, Noted, [bool; 4], Vec<Instance>);

type Noted = (Vec<(NodeId, Referent)>, ForATrial);

/// [`Copier::writing_paths_by`]'s question.
pub type OperatorForPaths<'g> = Box<dyn Fn() -> Option<DefId> + 'g>;

/// [`Copier::supposing_use_lines`]'s question.
pub type Supposed<'g> =
    Box<dyn Fn(Referent, &str, &str) -> Option<Option<crate::show::Fixity>> + 'g>;

/// [`Copier::supposing_use_lines`]'s second question.
pub type SupposedLevels<'g> = Box<dyn Fn(Referent, &str, AtLevels<'_>) -> Option<usize> + 'g>;

/// [`Copier::supposing_use_lines`]'s third question.
pub type SupposedApplied<'g> = Box<
    dyn Fn(Referent, &str, &Applying, AtLevels<'_>) -> Option<Option<crate::show::Fixity>> + 'g,
>;

/// The levels at which an item stands.
pub struct AtLevels<'a> {
    pub levels: &'a [antt_terms::level::Level],
    /// how one is written
    pub shown: &'a dyn Fn(&antt_terms::level::Level) -> Level,
    /// whether the item's levels are written wherever it stands, since no arguments can tell them all
    pub always_written: &'a dyn Fn() -> bool,
}

/// [`Copier::knowing_what_lies_out_of_reach`]'s question.
pub type OutOfReach<'g> = Box<dyn Fn(&str) -> Option<Spelling> + 'g>;

/// A stuck eliminator, read as the call of the function that it was compiled from, or constructors, read as a pattern's call ([`Copier::showing_calls`]): the function, its level
/// arguments and its arguments. Anyone can make one. Only the copier reads
/// one, and all that it makes of it are nodes of a [`Term`], which holds no handle into a session: so what is read as a call can be
/// displayed, and can be fed back to nothing. No term is built for the call. An argument is a part of the term that is being copied, or a term that whoever made the call has built for
/// the copier alone: one that was chosen ([`ShownArg::chosen`]), or a part that stood beneath binders, with its variables renumbered for the place (`Seen::shown_call` in `antt-elab`).
pub struct ShownCall {
    def: DefId,
    levels: Box<[antt_terms::level::Level]>,
    /// `None`: nothing tells this argument, because the function never uses it. Whatever stands there, the call is the same value. It is written `_`,
    /// unless whoever made the call has chosen something of the argument's type ([`ShownArg::chosen`]).
    args: Box<[Option<ShownArg>]>,
    /// which of `args` the function matches on: what the eliminator is stuck on
    matched: usize,
    /// it is shown only where a `use` line names the function at these arguments
    pub only_by_a_line: bool,
}

/// An argument of a [`ShownCall`]: `λ ȳ. body`. `body` is a term of the place where the call stands, or of a context that is deeper by `beneath` binders
/// of the term that is asked about. `bound` says which of those are `ȳ`, in order, counted from the outermost, each with a name to call it by if there is one.
/// `body` may mention no other of them. (Anyone can make one. Only the copier reads one. `antt-elab` hands every argument over as a term of the place, with `beneath` 0 and no `ȳ`, except where it
/// has too little stack left to renumber one.)
pub struct ShownArg {
    body: TmId,
    beneath: u32,
    bound: Box<[(u32, Option<Name>)]>,
    /// whether this argument was chosen from the context, and not read from the term ([`Self::chosen`])
    chosen: bool,
}

impl ShownArg {
    pub fn new(body: TmId, beneath: u32, bound: Vec<(u32, Option<Name>)>) -> ShownArg {
        ShownArg {
            body,
            beneath,
            bound: bound.into(),
            chosen: false,
        }
    }

    /// `body`, a term of the place where the call stands, for an argument that nothing tells. The function never uses it, so anything of its type
    /// gives the same value, and `body` was chosen among what has that type. It is no part of the term that is asked about.
    pub fn chosen(body: TmId) -> ShownArg {
        ShownArg {
            chosen: true,
            ..ShownArg::new(body, 0, Vec::new())
        }
    }
}

impl ShownCall {
    /// `matched`: which of `args` the function matches on.
    pub fn new(
        def: DefId,
        levels: Vec<antt_terms::level::Level>,
        args: Vec<Option<ShownArg>>,
        matched: usize,
    ) -> ShownCall {
        ShownCall {
            def,
            levels: levels.into(),
            args: args.into(),
            matched,
            only_by_a_line: false,
        }
    }

    /// Its arguments, as [`Walk::by_a_line`] takes them.
    fn told(&self) -> Vec<Option<(TmId, u32)>> {
        let told = |arg: &Option<ShownArg>| {
            let arg = arg.as_ref().filter(|arg| !arg.chosen)?;
            Some((arg.body, arg.beneath))
        };
        Vec::from_iter(self.args.iter().map(told))
    }
}

/// What may be a name in `text`, a piece of the surface language. Which words are names is not known, so each counts: a run of characters between white
/// space and the surface lexer's delimiters, `( ) { } ⦃ ⦄ . ; , @ "`, and `[ ]`. Each is given as the name that it spells ([`crate::atoms::canonical`]).
fn words_of(text: &str) -> impl Iterator<Item = std::borrow::Cow<'_, str>> {
    (text.split(|c: char| c.is_whitespace() || "(){}⦃⦄[].;,@\"".contains(c)))
        .filter(|word| !word.is_empty())
        .map(crate::atoms::canonical)
}

/// [`Copier::showing_as_written`]'s nodes, each with the text that it is shown as.
pub type Texts = Arc<[(TmId, Arc<str>)]>;

/// [`Copier::showing_calls`]'s question: of a term, and of where it stands.
pub type Calls<'g> = Box<dyn Fn(TmId, Standing) -> Option<ShownCall> + 'g>;

/// [`Copier::leaving_forms_blank`]'s question: of a constant, and whether a yes is written now.
pub type LeavesBlank<'g> = Box<dyn Fn(DefId, bool) -> bool + 'g>;

/// [`Copier::naming_local_functions`]'s question.
pub type LocalCalls<'g> = Box<dyn Fn(TmId, Standing) -> Option<(Local, Vec<TmId>)> + 'g>;

/// The name by which the text writes a function that is no item, and its telescope, as [`Variables::telescope`].
pub type Local = (Arc<str>, Option<Arc<[Position]>>);

/// Whether `t` applies an eliminator, bare or in a data type's `rec_below`, or projects from such an application, or begins with a `let` of such a term, be it under λs. `named_so`: whether a definition's name ends so.
pub fn eliminates(ts: &Terms, mut t: TmId, named_so: impl Fn(DefId, &str) -> bool) -> bool {
    let mut bound = false;
    loop {
        t = match ts.get(t) {
            Tm::Lam(_, f) if bound => f,
            Tm::App(f, _) | Tm::Proj(f, _) => f,
            Tm::Let(_, _, f, _) if !std::mem::replace(&mut bound, true) => f,
            _ => break,
        };
    }
    match ts.get(t) {
        Tm::Def(d, _) => named_so(d, ".rec_below"),
        it => matches!(it, Tm::Elim(..)),
    }
}

/// Where a part of a term that is copied stands.
#[derive(Clone, Copy, Debug)]
pub struct Standing {
    /// how many variables the term that is copied stands over: its context
    pub context: usize,
    /// how many variables are in scope at the part: those, and then the binders of the term that the part stands beneath
    pub depth: usize,
}

/// How many definitions are unfolded in one copy ([`Copier::unfolding_what_cannot_be_named`]). What one stands for may name two more, so a
/// tower of them would double at each level, and an unfolding need not write anything that a cap on the output would count.
pub const UNFOLDINGS: u32 = 4_096;

/// What a caller knows of the variables of a term's scope, each by its level, beside their names. It goes with each call and not with
/// the copier: one copier prints terms of many contexts. A closure `|level: usize, name: &str| …` is one that
/// answers [`Variables::written`] and knows no record.
pub trait Variables {
    /// Is `name`, by which the variable is printed, the very name that the reader writes it by? Only such a name is the variable's in
    /// every text about the context, so only on its strength is an implicit argument left out. A name that
    /// the display made (for a variable that cannot be written, or primed away from another name) can be something else's in the
    /// next text. Whoever does not know answers no ([`NOTHING_WRITTEN`]): more is written. Whoever prints a goal's record answers yes
    /// also for the name of a line of that record which shows the variable's type: all its texts go by one assignment of names, and the
    /// line stands with them.
    fn written(&self, level: usize, name: &str) -> bool;

    /// What stands at the head of the variable's type, if that is a declared record or a definition; `None` if it is neither, or if the caller
    /// does not know. With that, the implicit arguments of a field that is projected from the variable are copied as implicit ones
    /// ([`Copier::knowing_implicits`]). Of a function the caller may tell the whole type ([`TypeHead::Whole`]).
    fn record(&self, _level: usize) -> Option<TypeHead> {
        None
    }

    /// Can no text at the place name the variable, by any name? Such a variable is left out of the arguments that a metavariable is shown with:
    /// antt reads `?0 k` as a blank if `k` is in scope, so the print can be pasted back. Whoever does not know
    /// answers no: more is written.
    fn cannot_be_written(&self, _level: usize) -> bool {
        false
    }

    /// Would the look-up of an omitted `⦃x⦄` of its type take the variable? Whoever does not know answers no.
    fn is_an_instance(&self, _level: usize) -> bool {
        false
    }

    /// Is it known that the look-up takes `it` for an omitted `⦃x⦄` of its type? Whoever does not know answers no.
    fn is_found_again(&self, _it: &Found) -> bool {
        false
    }

    /// May a face on the scope's variables change the type of something that the look-up can take? (Asked only of what is found again.)
    fn faces_bear_on_instances(&self) -> bool {
        false
    }

    /// Is `t` read under a face that it does not show, as a value of a goal's boundary is?
    fn stands_under_a_face(&self, _t: TmId) -> bool {
        false
    }

    /// The telescope by which the text reads a call of the variable, if it has an implicit position: what [`Copier::knowing_implicits`]'s question answers of an item. A
    /// function that is being defined has one: while antt reads a clause of `f`, `f` is a variable, and the text still calls it by its signature, `f {n = 0} p`. So has an earlier field in a record's declaration. `None` of any
    /// other variable, and from whoever does not know: every argument is then written in an explicit place.
    fn telescope(&self, _level: usize) -> Option<Arc<[Position]>> {
        None
    }

    /// The `let` that is defined as `part`, by its level: what a tuple pattern binds.
    fn let_of(&self, _part: &PartOf) -> Option<usize> {
        None
    }
}

/// A variable, by its level, and the labels by which a part of it is projected, the last first.
pub type PartOf = (u32, Vec<Arc<str>>);

/// `t`, a term over `depth` variables, as a part of one of them, if `counts` says yes of that one's level.
pub fn as_a_part(
    ts: &Terms,
    (t, depth): (TmId, usize),
    counts: impl Fn(usize) -> bool,
) -> Option<PartOf> {
    let step = |t: &TmId| match ts.get(*t) {
        Tm::Proj(of, _) => Some(of),
        _ => None,
    };
    let Tm::Var(i) = ts.get(std::iter::successors(step(&t), step).last()?) else {
        return None;
    };
    let level = (depth.checked_sub(1 + i.0 as usize)).filter(|level| counts(*level))?;
    let labels = std::iter::successors(Some(t), step).filter_map(|t| match ts.get(t) {
        Tm::Proj(_, f) => Some(ts.name_str(f)),
        _ => None,
    });
    Some((level as u32, labels.collect()))
}

impl<F: Fn(usize, &str) -> bool> Variables for F {
    fn written(&self, level: usize, name: &str) -> bool {
        self(level, name)
    }
}

/// A reference to [`Variables`], given with each copy.
pub type Written<'a> = &'a dyn Variables;

/// [`Written`], for whoever does not know.
pub const NOTHING_WRITTEN: Written<'static> = &|_: usize, _: &str| false;

/// Copies kernel terms out of the arena ([`Copier::term_under`]).
pub struct Copier<'g> {
    terms: &'g Terms,
    items: Items<'g>,
    /// the prelude's `Equiv`, for [`Copier::of`]'s copier: what a V type's equivalence is held against ([`Walk::equivalences`])
    equiv: Option<DefId>,
    names: Option<NameWriter>,
    level_names: Vec<Arc<str>>,
    /// [`Copier::with_level_bounds`]
    level_bounds: LevelBounds,
    /// whether `level_names` are texts to be written as they stand ([`Copier::with_written_levels`])
    levels_written: bool,
    /// [`Copier::naming_the_levels_past_those`]
    spare_levels: Option<fn(u32) -> String>,
    stack: StackBudget,
    cap: Option<usize>,
    /// [`Copier::for_texts_of_at_most`]
    longest_text: Option<usize>,
    /// [`Copier::with_no_plain_copy`]
    no_plain_copy: bool,
    /// [`Copier::showing_implicits`]
    shows_implicits: bool,
    /// [`Copier::leaving_forms_blank`]
    leaves_forms_blank: Option<LeavesBlank<'g>>,
    /// [`Copier::wrote_a_private_field`]
    private_field: Cell<bool>,
    home: Home,
    /// [`Copier::hidden_by`]
    hiders: Arc<[Arc<str>]>,
    /// [`Copier::inside_blocks`]
    silent: Option<Silent<'g>>,
    /// [`Copier::knowing_what_lines_pass`]
    used_by_lines: Option<AsksForUsed<'g>>,
    /// [`Copier::knowing_what_that_computes_to`]
    used_computed: Option<UsedComputed<'g>>,
    /// Whether the copy in hand has left a definition folded because a `use` line names it. `None`: it leaves none so, since a copy that did could not be pasted, and unfolding may drop what was in the way.
    kept_by_a_line: Cell<Option<bool>>,
    /// [`Copier::with_names_that_are_lent`]
    lends: bool,
    /// [`Copier::at_the_blocks_alone`]
    at_the_blocks_alone: Option<Box<dyn Fn() -> bool + 'g>>,
    /// [`Copier::folding_what_is_passed_on`]
    folds: Option<fn(&str) -> bool>,
    /// [`Copier::knowing_implicits`]
    telescopes: Option<Telescopes<'g>>,
    /// [`Copier::knowing_the_parents`]
    looks_through: Option<LooksThrough<'g>>,
    /// [`Copier::term_of_a_signature`]'s
    signature: Option<Arc<[Position]>>,
    /// [`Copier::term_read_by_a_signature`]'s positions and declared type
    read_by: Option<(Arc<[Position]>, TmId)>,
    /// [`Copier::holding`]
    held: Vec<Held>,
    /// [`Copier::of_one_type_with`]
    like: Option<TmId>,
    /// [`Copier::whose_hints_are_the_names_of_a_texts_binders`]
    hints_are_a_texts: bool,
    /// [`Copier::writing_what_the_text_hides`]
    what_the_text_hides_is_written: bool,
    /// [`Copier::for_the_text_of_a_data_declaration`]
    declared_here: Option<DeclaredHere<'g>>,
    /// [`Copier::naming`]
    also: Arc<[(DefId, Arc<str>)]>,
    /// [`Copier::numbering_the_metavariables`]
    metas: crate::print::MetaNumbers,
    /// [`Copier::showing_as_written`]
    as_written: Texts,
    /// [`Copier::knowing_the_opened`], and the answer once it was asked for
    opened: Option<(OpenedNames<'g>, std::cell::OnceCell<Vec<Opened>>)>,
    /// [`Copier::unfolding_what_cannot_be_named`]
    stands_for: Option<StandsFor<'g>>,
    /// [`Copier::copying_in_place_of`]
    in_place_of: Option<InPlaceOf<'g>>,
    count: Option<Count<'g>>,
    /// [`Copier::writing_out_the_cases_that_cannot_be_named`]
    cases_of: Option<StandsFor<'g>>,
    /// [`Copier::marking_what_cannot_be_written`]
    unwritable: Option<Unwritable<'g>>,
    /// [`Copier::knowing_what_lies_out_of_reach`]
    out_of_reach: Option<OutOfReach<'g>>,
    /// [`Copier::supposing_use_lines`]
    supposed: Option<(Supposed<'g>, SupposedLevels<'g>, SupposedApplied<'g>)>,
    own_names: Option<OwnNames<'g>>,
    gave_way: Option<GaveWay<'g>>,
    /// [`Copier::reading_definitions`]
    definitions: Option<Definitions<'g>>,
    /// [`Copier::seeing_through_seals`]
    behind_seals: Option<BehindSeals<'g>>,
    /// [`Copier::typing_a_lambda_by_its_place`]
    by_place: bool,
    /// [`Copier::writing_a_blank_for_a_level_that_is_read_blank_by_blank`]
    whole_levels_blank: bool,
    /// [`Copier::leaving_the_types_of_lets_to_antt`]
    types_of_lets_blank: bool,
    /// [`Copier::showing_calls`]
    calls: Option<Calls<'g>>,
    /// [`Copier::naming_local_functions`]
    local_calls: Option<LocalCalls<'g>>,
    /// [`Copier::writing_paths_by`]
    paths: Option<OperatorForPaths<'g>>,
    /// [`Copier::naming_what_only_a_call_mentions`]
    named_for_calls: Vec<usize>,
    /// [`Copier::knowing_what_a_pattern_reads_as_an_item`]
    items_named: Option<ItemsNamed<'g>>,
    /// [`Copier::knowing_the_parts_of_operators`]
    parts_named: Option<ItemsNamed<'g>>,
    /// [`Copier::knowing_what_hides_the_prelude`]
    hides_the_prelude: Option<ItemsNamed<'g>>,
    /// [`Copier::knowing_what_hides_a_library`]
    hides_a_library: Option<ItemsNamed<'g>>,
    /// [`Copier::knowing_what_is_no_value_before_a_dot`]
    no_value: Option<ItemsNamed<'g>>,
    /// [`Copier::knowing_what_begins_a_path`]
    begins_a_path: Option<ItemsNamed<'g>>,
    /// [`Copier::asking`]
    reader: Option<&'g dyn Reader>,
    /// [`Copier::asking_of_instances`]
    of_instances: bool,
    unread: Cell<bool>,
    /// what the copy in hand, or the last one, writes
    in_braces: std::cell::RefCell<Writes>,
    /// [`Copier::writing_as`]
    braces_are_settled: bool,
    /// the copy in hand is one that `reader` has a say in
    notes_sites: Cell<bool>,
}

impl<'g> Copier<'g> {
    /// A copier over everything that `globals` has admitted. It cannot read the session's name writer from
    /// `globals`: to print as `Printer::of` does, pass the writer to [`Copier::writing_names`] and to
    /// [`crate::show::layout`]. The copy recurses as deep as the term and checks `stack`, the budget of the
    /// thread that copies (another thread's is a panic here: `StackBudget::check_thread`). When the stack
    /// runs out, the copy panics with `antt_terms::store::ResourceLimitExceeded`.
    pub fn of(globals: &'g Globals, stack: StackBudget) -> Copier<'g> {
        Copier {
            equiv: Some(globals.prelude().equiv),
            ..Copier::standing_on(globals.terms(), globals.items(), stack)
        }
    }

    /// A copier for the terms that a kernel refusal shows. `over` is `showing.of(&refusal)`, so that the sorts and constructors of
    /// a refused data declaration have their names. Otherwise as [`Copier::of`].
    pub fn of_a_refusal(over: Showing<'g>) -> Copier<'g> {
        Copier::standing_on(over.terms(), over.items(), over.stack())
    }

    fn standing_on(terms: &'g Terms, items: Items<'g>, stack: StackBudget) -> Copier<'g> {
        stack.check_thread();
        Copier {
            terms,
            items,
            equiv: None,
            names: None,
            level_names: Vec::new(),
            level_bounds: Arc::new([]),
            levels_written: false,
            spare_levels: None,
            stack,
            cap: None,
            longest_text: None,
            no_plain_copy: false,
            shows_implicits: false,
            leaves_forms_blank: None,
            private_field: false.into(),
            home: Home::default(),
            hiders: Arc::new([]),
            silent: None,
            used_by_lines: None,
            used_computed: None,
            kept_by_a_line: Cell::new(None),
            lends: false,
            at_the_blocks_alone: None,
            folds: None,
            telescopes: None,
            looks_through: None,
            signature: None,
            read_by: None,
            held: Vec::new(),
            like: None,
            hints_are_a_texts: false,
            what_the_text_hides_is_written: false,
            declared_here: None,
            also: Arc::new([]),
            metas: Default::default(),
            as_written: Arc::new([]),
            opened: None,
            stands_for: None,
            in_place_of: None,
            count: None,
            cases_of: None,
            unwritable: None,
            out_of_reach: None,
            supposed: None,
            own_names: None,
            gave_way: None,
            definitions: None,
            behind_seals: None,
            by_place: false,
            whole_levels_blank: false,
            types_of_lets_blank: false,
            calls: None,
            local_calls: None,
            paths: None,
            named_for_calls: Vec::new(),
            items_named: None,
            parts_named: None,
            hides_the_prelude: None,
            hides_a_library: None,
            no_value: None,
            begins_a_path: None,
            reader: None,
            of_instances: false,
            unread: Cell::new(false),
            in_braces: Default::default(),
            braces_are_settled: false,
            notes_sites: Cell::new(false),
        }
    }

    /// Under [`Copier::asking`]: the terms to be copied are parts of the type that `other` copied last, and write the arguments in braces that it wrote.
    #[must_use]
    pub fn writing_as(mut self, other: &Copier<'_>) -> Copier<'g> {
        self.in_braces = other.in_braces.clone();
        (self.braces_are_settled, self.notes_sites) = (true, other.notes_sites.clone());
        self
    }

    /// Each term to be copied is a type. Its arguments in `⦃ ⦄` are left out, then those in braces, and those that `reader` doesn't find are put back. The rule's print stands if it is no longer and is
    /// read back too, or if no print is read back. The print that writes them all is the last to be tried.
    #[must_use]
    pub fn asking(mut self, reader: Option<&'g dyn Reader>) -> Copier<'g> {
        self.reader = reader;
        self
    }

    /// The same of the arguments in `⦃ ⦄` alone.
    #[must_use]
    pub fn asking_of_instances(mut self, reader: &'g dyn Reader) -> Copier<'g> {
        (self.reader, self.of_instances) = (Some(reader), true);
        self
    }

    /// Under it: a copy that writes an instance was not read back.
    pub fn left_one_unread(&self) -> bool {
        self.unread.get()
    }

    /// `named` says of a bare name whether a pattern, where the terms are shown, reads it as an item: one of the module's own, one that a `use`
    /// line brings, or one of the prelude's. (A pattern looks at no variable in view, so the answer may be yes where in a term the name means a variable.) A case of an
    /// `elim` binds no variable by such a name: it would be read as a constructor. Without this call no eliminator is
    /// written as an `elim`.
    #[must_use]
    pub fn knowing_what_a_pattern_reads_as_an_item(mut self, named: ItemsNamed<'g>) -> Copier<'g> {
        self.items_named = Some(named);
        self
    }

    /// `named` says of a bare name whether, where the terms are shown, it is a part of the name of an operator that is in scope: `x` under `◌x◌`. No
    /// binder can be written so: the word would be read as the part. So no binder whose name the copier picks gets such a name, and an
    /// item that is written by such a word is marked ([`crate::show::Ref::a_part`]). And the prelude's `Path` is written
    /// `Prim.Path` where that word is such a part.
    #[must_use]
    pub fn knowing_the_parts_of_operators(mut self, named: ItemsNamed<'g>) -> Copier<'g> {
        self.parts_named = Some(named);
        self
    }

    /// `hides` says whether a bare name, where the terms are shown, means something other than the prelude's item: an item of the module's
    /// own, or one that a `use` or `open` line brings. A definition that unfolds to the same type and is called alike need not count
    /// ([`is_the_type_of_paths`]). antt writes a type of paths that the kernel holds unfolded as
    /// `Path A a b`, and as `Prim.Path A a b` where that word means something else; likewise `cap u`, and each item of the prelude, `Unit`. A word that the
    /// declaration binds somewhere is to count too. Without this call it writes those items whole, and for `Path` and `cap` looks only at variables, labels and `where`-bound functions, and at the parts of operators if it is told of those.
    #[must_use]
    pub fn knowing_what_hides_the_prelude(mut self, hides: ItemsNamed<'g>) -> Copier<'g> {
        self.hides_the_prelude = Some(hides);
        self
    }

    /// `hides` says whether a bare name, where the terms are shown, means something of the file's: an item of the module's own, one that a
    /// `use` or `open` line brings, or a name of the prelude's. It is asked of the first segment of each item's whole name, its library's.
    /// What is spelled like that hides it, so antt writes the whole name behind `package.` ([`Ref::rooted`]). Without this call it looks only at
    /// variables, labels and `where`-bound functions.
    #[must_use]
    pub fn knowing_what_hides_a_library(mut self, hides: ItemsNamed<'g>) -> Copier<'g> {
        self.hides_a_library = Some(hides);
        self
    }

    /// `no_value` says of the bare name of a definition whether, where the terms are shown, it is read otherwise before a dot: as a module's name, say. A projection from the
    /// definition is then written `(d).f`. Without this call that is so of every definition.
    #[must_use]
    pub fn knowing_what_is_no_value_before_a_dot(mut self, no_value: ItemsNamed<'g>) -> Copier<'g> {
        self.no_value = Some(no_value);
        self
    }

    /// `begins` says of a word whether a path can begin with it where no variable is called so. A projection from a variable of that name is then written
    /// `(x).f`, which is not read as a path, unless the text is known to write the variable so ([`Variables`]).
    #[must_use]
    pub fn knowing_what_begins_a_path(mut self, begins: ItemsNamed<'g>) -> Copier<'g> {
        self.begins_a_path = Some(begins);
        self
    }

    /// An application whose head is an eliminator is copied as the call that `calls` reads it as, if it reads it as one. The question is
    /// asked of the whole application. The answer must be convertible with the application where the text is shown.
    pub fn showing_calls(mut self, calls: Calls<'g>) -> Copier<'g> {
        self.calls = Some(calls);
        self
    }

    /// As [`Copier::showing_calls`], where that shows no call, for a function that is no item. Its arguments are terms of the place.
    #[must_use]
    pub fn naming_local_functions(mut self, calls: Option<LocalCalls<'g>>) -> Copier<'g> {
        self.local_calls = calls;
        self
    }

    /// `Path A a b` is written `a ≡ b` if the ends tell `A`. `operator` names the `≡`: a definition with the body and the level of the prelude's `Path`
    /// ([`is_the_type_of_paths`], [`takes_a_type_at_any_level`]) that the place can write. `None`: it is written `Path A a b`.
    #[must_use]
    pub fn writing_paths_by(mut self, operator: Option<OperatorForPaths<'g>>) -> Copier<'g> {
        self.paths = operator;
        self
    }

    /// A call that is shown can mention a variable that what it stands for does not mention: an argument that the function never uses. A binder of a function type or of a pair's type at one
    /// of `levels`, counted from the context's first variable, gets a name wherever calls are shown, though the term does not use it.
    #[must_use]
    pub fn naming_what_only_a_call_mentions(mut self, levels: Vec<usize>) -> Copier<'g> {
        self.named_for_calls = levels;
        self
    }

    /// Each node that `texts` lists is copied as the text beside it, a [`Node::Written`], and is not entered. The node is told by its handle, so the caller
    /// marks a place with a node that it has added for that place alone. The text must mean there what the node stands for.
    #[must_use]
    pub fn showing_as_written(mut self, texts: Texts) -> Copier<'g> {
        self.as_written = texts;
        self
    }

    /// The names of definitions that `globals` does not hold and a term may name all the same: the entries of a task's layer
    /// (such a reference is written by its name, like any other).
    #[must_use]
    pub fn naming(mut self, also: Arc<[(DefId, Arc<str>)]>) -> Copier<'g> {
        self.also = also;
        self
    }

    /// A metavariable is copied under the number that `metas` gives it. So a [`Node::Meta`] holds the number that is SHOWN, and whoever words something of a copy's
    /// metavariables says the same as the copy's text.
    #[must_use]
    pub fn numbering_the_metavariables(mut self, metas: crate::print::MetaNumbers) -> Copier<'g> {
        self.metas = metas;
        self
    }

    /// Write the level parameters' names through `write`. (Every other name is copied as it is, and
    /// [`crate::show::layout`] writes it.)
    #[must_use]
    pub fn writing_names(mut self, write: NameWriter) -> Copier<'g> {
        self.names = Some(write);
        self
    }

    /// Name level parameter `i` as `names[i]`. A parameter past the end of `names` is named `α` and its
    /// position, such as `α0`, unless [`Copier::naming_the_levels_past_those`] says how.
    #[must_use]
    pub fn with_level_names(mut self, names: Vec<Arc<str>>) -> Copier<'g> {
        self.level_names = names;
        self.levels_written = false;
        self
    }

    /// The reader takes each of these parameters for its join with its bound, so what lies under the bound is not written beside it.
    #[must_use]
    pub fn with_level_bounds(mut self, bounds: LevelBounds) -> Copier<'g> {
        self.level_bounds = bounds;
        self
    }

    /// Name a level parameter past the end of the names as `name` says, which is told how far past it stands: 0 for the first. It is for a term
    /// of a context that has level parameters with no names. The text is written as it stands.
    #[must_use]
    pub fn naming_the_levels_past_those(mut self, name: fn(u32) -> String) -> Copier<'g> {
        self.spare_levels = Some(name);
        self
    }

    /// [`Copier::with_level_names`] with texts that are written as they stand and not through the name writer
    /// (`Printer::with_written_levels`).
    #[must_use]
    pub fn with_written_levels(mut self, texts: Vec<Arc<str>>) -> Copier<'g> {
        self.level_names = texts;
        self.levels_written = true;
        self
    }

    /// Copy for a reader of the module `home`. The copy holds every item's name whole, and with it how the item is written where it
    /// stands ([`Ref::written`]): the module's own items as [`Home::short`] gives them, another module's in the best way that the header
    /// gives and nothing hides there, and whole where a variable or a label hides every shorter way.
    #[must_use]
    pub fn at_home(mut self, home: Home) -> Copier<'g> {
        self.home = home;
        self
    }

    /// After [`Copier::at_home`]: wherever this copier's terms are shown, each of `names` means something that is no
    /// variable of the term's context and no item of the module, such as a `where`-bound function. An item of the
    /// module that is so spelled is hidden throughout the term, and written whole (a constructor: behind its data type).
    #[must_use]
    pub fn hidden_by(mut self, names: Arc<[Arc<str>]>) -> Copier<'g> {
        self.hiders = names;
        self
    }

    /// The terms are shown at a place inside `module _` blocks. `silent` says of a definition, a data type, a record
    /// type or a path constructor how many of the blocks' level parameters, and how many of their variables, a use
    /// of its name stands applied to at that place without their being written: (0, 0) for an item that was declared
    /// under none of the blocks. Such an item applied to exactly those is copied as a [`Node::Sibling`]. Applied to
    /// anything else it is not what its name means there: the name counts as hidden once more ([`Ref::past`]). The
    /// blocks' variables are the first of a term's scope, from `taken[floor]` on (over a telescope: as far as
    /// [`Copier::term_over_a_telescope`]'s `leading` goes).
    #[must_use]
    pub fn inside_blocks(mut self, silent: Silent<'g>) -> Copier<'g> {
        self.silent = Some(silent);
        self
    }

    /// `used` gives the names that `use` lines have brought for an item at the place, the best first. An item that stands at what such a name passes is copied as a [`Node::Sibling`].
    #[must_use]
    pub fn knowing_what_lines_pass(mut self, used: AsksForUsed<'g>) -> Copier<'g> {
        self.used_by_lines = Some(used);
        self
    }

    /// The first of `lines` (`Walk::lines_that_may_name`) that passes `given` (`Walk::by_a_line`), as its terms are written, by `alike`, or else as they compute.
    fn the_line_that_passes(
        &self,
        ts: &Terms,
        lines: Vec<(Used, Option<u32>)>,
        given: &[Option<(TmId, u32)>],
        alike: &mut Alike<'_>,
    ) -> Option<Used> {
        let are_given = |terms: &[TmId], below: Option<u32>, alike: &mut Alike<'_>| {
            terms.iter().zip(given).all(|(passed, given)| {
                given.is_none_or(|(given, beneath)| {
                    below.is_some_and(|below| alike((*passed, below + beneath), given))
                })
            })
        };
        let as_written = |(used, below): &(Used, _)| are_given(&used.terms, *below, alike);
        let at = lines.iter().position(as_written).or_else(|| {
            let computed = self.used_computed.as_ref()?;
            let alike = &mut |passed, given| written_alike(ts, passed, given);
            lines.iter().position(|(used, below)| {
                below.is_some() && (computed(used).iter()).any(|it| are_given(it, *below, alike))
            })
        });
        Some(lines.into_iter().nth(at?)?.0)
    }

    /// `computed` gives other forms of [`Used::terms`], which convert with them at the place. The name stands for the item at those too.
    #[must_use]
    pub fn knowing_what_that_computes_to(mut self, computed: UsedComputed<'g>) -> Copier<'g> {
        self.used_computed = Some(computed);
        self
    }

    /// `folds` says of an item, by its whole name, whether what is passed on to it is shown as one mark, `f ‹g..› x`: three or more leading arguments, each a field of
    /// the one variable `g`, or such an item or constructor by itself or at arguments that are all so, or a tuple or record value of such. Asked of a variable's name, it says whether a field of a field counts too, at any depth. They take none of the display's room. The copy is a [`Node::Sibling`], which holds the whole
    /// application too. Its text does not read back.
    #[must_use]
    pub fn folding_what_is_passed_on(mut self, folds: Option<fn(&str) -> bool>) -> Copier<'g> {
        self.folds = folds;
        self
    }

    /// `telescopes` gives the telescope of a definition, a data type or a record type, the fields of a constructor, or (below) the
    /// telescope of a record's field, if it has an implicit position, and `None` for any other item. An argument at such a
    /// position is then copied as a [`Node::Implicit`]. It is marked as told by the arguments beside it ([`implicits_told`]) only if the telescope
    /// names an explicit position that determines it exactly, and this application has an argument there whose type antt
    /// synthesizes and its text fixes (a global, a variable of the scope under its written name ([`Written`]) or a binder whose type the
    /// text shows, applied or projected from or not; a universe; an ascription; a function of dimensions whose body is such a term, at
    /// a position that is declared to take one; a constructor's value whose fields so tell its type's parameters). An argument that holds a metavariable, a level's
    /// too, or at which a capped copy was cut short, is never so marked. The head of an application is noted if the arguments
    /// determine its level arguments ([`Walk::levels_told`]). The core text format prints the copy as it would
    /// without this call.
    ///
    /// It is asked about a field of a declared record too ([`Referent::Field`]: the telescope of its projection function `R.f`, which takes
    /// the record's parameters, then the record, then what the field's own type takes), for an application of `r.f`.
    /// The kernel's projection names no record, so that is asked only where the declared types tell which
    /// record `r` is of ([`Walk::type_of`]). It is asked, and the answer dropped, about each field that is passed through on the way
    /// to `r` too: what is printed hangs on that field's declared type, so a caller that lists what a text hangs on lists a read of
    /// the record's declaration at each such question.
    ///
    /// It is not asked about a variable. The telescope of a variable that has one goes with each copy ([`Variables::telescope`]), and is looked at only by a copier that this was
    /// called on.
    #[must_use]
    pub fn knowing_implicits(mut self, telescopes: Telescopes<'g>) -> Copier<'g> {
        self.telescopes = Some(telescopes);
        self
    }

    /// `through` says whether a declared record opens its field `m`, given by its number, for the reader. Where such a record has no field `f`, antt reads
    /// `r.f` as `r.m.f`. So the surface syntax leaves `.m` out before `.f` where the declared types tell that `r` is of such a record
    /// ([`Walk::type_of`]), the record has no field `f`, and the text fixes `r` ([`Walk::plain`]): what is read back is then the same term. The node stays in the copy, and the
    /// core text format writes it. A caller that lists what a text hangs on lists a read of the record's declaration at each question.
    #[must_use]
    pub fn knowing_the_parents(mut self, through: LooksThrough<'g>) -> Copier<'g> {
        self.looks_through = Some(through);
        self
    }

    /// `names` gives the names that `open` lines brought and that are in force at the place where the terms are shown. It is asked
    /// once. A projection of such a field from such a value is noted, and the surface syntax
    /// writes it by the name, unless a variable, a label or a `where`-bound function of that spelling hides the name there.
    /// A call that such a name comes to is copied as that projection ([`Walk::as_an_opened_field`]). A text that is cut there prints the projection. Whoever calls this answers for it that nothing else at the place is written by one of the names. The
    /// blocks' variables are where [`Copier::inside_blocks`] says.
    #[must_use]
    pub fn knowing_the_opened(mut self, names: OpenedNames<'g>) -> Copier<'g> {
        self.opened = Some((names, std::cell::OnceCell::new()));
        self
    }

    /// `so` says whether all at the place has the items of the blocks at their own parameters.
    #[must_use]
    pub fn at_the_blocks_alone(mut self, so: Box<dyn Fn() -> bool + 'g>) -> Copier<'g> {
        self.at_the_blocks_alone = Some(so);
        self
    }

    /// Among those names are some for a definition itself, with no labels and no operator: it is written so, unless the first of them is hidden.
    #[must_use]
    pub fn with_names_that_are_lent(mut self, lends: bool) -> Copier<'g> {
        self.lends = lends;
        self
    }

    /// `stands_for` is asked about each definition that a term mentions, bare or with all the arguments that it is applied to, and about each
    /// projection and each application at dimensions, likewise. It answers
    /// with a term of the same arena and the same context that is definitionally equal, if the reader cannot name the definition and
    /// it unfolds at the place: another module's private `abbrev`, a `where`-bound function or a sealed definition that unfolds there, unfolded and applied,
    /// or a definition that antt made of a case, `f.@3`. That term is copied in its
    /// place, in every syntax, and is asked about in its turn. Its text need not fix its type: where antt synthesizes one, a term
    /// that has none to give is not taken. `None`: the definition is written by its name. So is each one past the first
    /// [`UNFOLDINGS`] of a copy. Within one walk an answer is kept, and the question may come early: a `None` must stay one for that walk, and a
    /// `Some` must stay the same term.
    #[must_use]
    pub fn unfolding_what_cannot_be_named(mut self, stands_for: StandsFor<'g>) -> Copier<'g> {
        self.stands_for = Some(stands_for);
        self
    }

    /// `in_place_of` is asked of each term that is copied, whole, before anything is decided from it, and so of each term that
    /// [`Copier::unfolding_what_cannot_be_named`] or [`Copier::writing_out_the_cases_that_cannot_be_named`] has answered. It answers with a term of the same arena
    /// and the same context that is definitionally equal, and that term is copied.
    #[must_use]
    pub fn copying_in_place_of(mut self, in_place_of: InPlaceOf<'g>) -> Copier<'g> {
        self.in_place_of = Some(in_place_of);
        self
    }

    /// For questions that keep a count for one printed term, as one copier may copy many. `count.begins` is called before each walk over a term. After the
    /// first walk `count.again` is shown the copy. If it says yes, the copy is dropped, and the term is walked once more, with [`Walked::again`] set: so the
    /// questions can answer all or nothing, by what the whole came to. If `count.binding` then binds what the copy in hand marks, its term is walked too, as that copy's was, with each use of a bound definition
    /// written as the `let`'s variable, and that copy is taken if `count.stands` says so (in the first copy's place, only if it writes no private field). The plain copy beside a copy that shows calls ([`Term::plain`]) is made as the first or the
    /// second walk was, never with the `let`s, so it can hold marks that the copy does not.
    #[must_use]
    pub fn keeping_a_count(mut self, count: Count<'g>) -> Copier<'g> {
        self.count = Some(count);
        self
    }

    /// `cases_of` is asked about each application of an eliminator that no call is shown for ([`Copier::showing_calls`]). It answers with a term
    /// of the same arena and the same context that is definitionally equal: the application with its motive and cases written out, where
    /// they were references to definitions that antt made of them, `f.3 A`, names that no text can write. That term is copied in its place,
    /// in every syntax. `None`: it has no such reference. It counts among the [`UNFOLDINGS`] of a copy.
    #[must_use]
    pub fn writing_out_the_cases_that_cannot_be_named(
        mut self,
        cases_of: StandsFor<'g>,
    ) -> Copier<'g> {
        self.cases_of = Some(cases_of);
        self
    }

    /// `unwritable` is asked about each definition, data type, record and constructor that a term mentions, with the item's whole name (not
    /// about the data type that a raw eliminator names; about a field only beneath [`Count::binding`]'s `let`s). It says whether the item is private to another module, or a `where` block binds it, so that no text
    /// can name it where the copy is shown. The copy says so of each use of such an item ([`Ref::private`]), and the layout writes a mark.
    /// Without this call the item is written by its whole name, which is refused when it is read.
    #[must_use]
    pub fn marking_what_cannot_be_written(mut self, unwritable: Unwritable<'g>) -> Copier<'g> {
        self.unwritable = Some(unwritable);
        self
    }

    /// `supposed` is asked about an item of another module that would be written by a whole path, with its whole name and that path. `Some`: the copy is to be read as if a `use`
    /// line brought the item from there, so it is written by its last name ([`Spelling::Used`]), with this fixity. The plain reading ([`Term::plain`]) keeps the path.
    /// `levels` is then asked how many of the item's levels that line passes. `None`: it passes others, so the path stays. `applied` is asked as `supposed` is, of an item that is out of
    /// reach but for a line that gives a module these levels.
    #[must_use]
    pub fn supposing_use_lines(
        mut self,
        supposed: Supposed<'g>,
        levels: SupposedLevels<'g>,
        applied: SupposedApplied<'g>,
    ) -> Copier<'g> {
        self.supposed = Some((supposed, levels, applied));
        self
    }

    /// `out_of_reach` is asked about an item that would be written by its whole name, or down from a qualifier for a module above its own,
    /// with its whole name. `None`: it is written so.
    /// Else no path leads from where the copy is shown to the item's module: its library is none that the reader's library declares, say. The answer
    /// is how the item is written instead: through a module that passes it on ([`Spelling::Through`]), or as a mark ([`Spelling::OutOfReach`]). It
    /// counts only for an item that was declared under a name ([`Copier::knowing_where_own_names_begin`]).
    /// Without this call such an item is written by its whole name, which is refused when it is read.
    #[must_use]
    pub fn knowing_what_lies_out_of_reach(mut self, out_of_reach: OutOfReach<'g>) -> Copier<'g> {
        self.out_of_reach = Some(out_of_reach);
        self
    }

    /// `own_names` is asked about each definition, data type, record and constructor that a term mentions, with the item's whole name. It says at
    /// which byte of that the name begins under which the item was declared, so that what stands before it is its module's name; `None` for an
    /// item that was declared under no name, which antt made. With it an item is written behind the qualifier of a module ABOVE its own too,
    /// `Q.S.x` ([`Home::ways_to`]). Without this call no such way is taken.
    #[must_use]
    pub fn knowing_where_own_names_begin(mut self, own_names: OwnNames<'g>) -> Copier<'g> {
        self.own_names = Some(own_names);
        self
    }

    /// `gave_way` is asked about each definition that a term mentions. It answers for one that was derived for a data type which has a constructor of the same name: with the
    /// name that a text writes behind the type, `below'` for `N.below`.
    #[must_use]
    pub fn knowing_what_gave_way(mut self, gave_way: GaveWay<'g>) -> Copier<'g> {
        self.gave_way = Some(gave_way);
        self
    }

    /// `definitions` answers with a definition's declared type, or with its body. With it, the text of a definition's call tells which
    /// declared record the call is a value of, so the implicit arguments of a field that is projected from it are written as such:
    /// `𝓣.comp {X = A} {Y = B} {Z = C} f g` ([`Walk::type_of`]). And a type tells its record through a
    /// shorthand: `LargeCategory C = Category C`. The copier could read both for itself. It asks, so that whoever saves what is printed
    /// hears of each look.
    #[must_use]
    pub fn reading_definitions(mut self, definitions: Definitions<'g>) -> Copier<'g> {
        self.definitions = Some(definitions);
        self
    }

    /// `behind` answers with what an abstract definition equals where it is unfolded. For a text in which everything is unfolded, a normal form: there a type
    /// is followed to its head through such a definition too ([`Walk::shape`]). Nothing else goes by the answer.
    #[must_use]
    pub fn seeing_through_seals(mut self, behind: BehindSeals<'g>) -> Copier<'g> {
        self.behind_seals = Some(behind);
        self
    }

    /// In the copies, a λ's binder counts as one that shows its type where the λ stands in a place whose type the text fixes
    /// ([`Walk::fixed`]). For a text that is read on its own: a goal, a line of its context. Not for a text that a
    /// reader holds against another one, the two sides of a refusal, or a term that was looked for and the term in which it was not
    /// found. A λ that is one of those texts writes what its variable does not tell, `λ x. S {A = ℕ} x x`. The same λ inside the other
    /// text would leave it out, `K (λ x. S x x)`, and the reader could not see where the two differ.
    #[must_use]
    pub fn typing_a_lambda_by_its_place(mut self) -> Copier<'g> {
        self.by_place = true;
        self
    }

    /// In the copies, a level that antt would read blank by blank is written `_`. A level metavariable is written `?ℓ3`, and
    /// that is read as a blank. A level that holds one beside other summands, `κ ⊔ ?ℓ3`, is read as ONE blank with a condition, which whatever the
    /// level is compared with decides. Not so where some parameter's offset is below every blank's, `κ ⊔ (?ℓ3 + 1)`: that is read blank by
    /// blank, and stays open wherever several levels fit the blank. `_` for the whole level is read as one blank,
    /// which the comparison decides. The bound that the level shows is lost, so this is for texts that are pasted back (a goal, a line of its
    /// context) and not for a message, whose legend explains `?ℓ3` by that name. Such copies also leave out what a blank is applied to if that could not be read
    /// ([`Walk::is_left_out_of_a_blanks_arguments`]).
    #[must_use]
    pub fn writing_a_blank_for_a_level_that_is_read_blank_by_blank(mut self) -> Copier<'g> {
        self.whole_levels_blank = true;
        self.leaving_the_types_of_lets_to_antt()
    }

    /// A `let` whose type is `antt_terms::quote::LEFT_OUT` is written `let x : _ = …`. It is left out, as a blank's `let` is, if the text does not show its variable.
    #[must_use]
    pub fn leaving_the_types_of_lets_to_antt(mut self) -> Copier<'g> {
        self.types_of_lets_blank = true;
        self
    }

    /// Whether [`Copier::inside_blocks`] was called: the copies may then differ from what the plain printer prints.
    pub fn is_inside_blocks(&self) -> bool {
        self.silent.is_some()
    }

    /// The names in `t` that cannot be renamed, each once, as they are written: what
    /// `Printer::collect_fixed_names` lists, with the module's own items short. A short name that is written with a dot
    /// (`Bool.no_confusion`, `Low.not`) is read back through its first segment, an item of the module or a qualifier of its header, which is
    /// listed too where a module is set. The first segment of a whole name (`mid.Second.B`) is a library's, and is not listed: under a variable that
    /// is spelled like the library the name is written behind `package.` ([`Ref::rooted`]). A binder of `t` keeps off all that
    /// is listed. Whoever names the variables of `t`'s context may let one that the reader wrote keep such a
    /// short spelling: it hides the item, which is then written in the next way that is free, or whole ([`Ref::written`]), or, a
    /// constructor, behind its data type.
    pub fn collect_fixed_names(&self, t: TmId, out: &mut Names) {
        let mut labels = Names::default();
        self.fixed_names_but(t, out, &mut labels, &|_| false);
        (0..labels.len()).for_each(|i| out.push_new(labels[i].clone()));
    }

    /// [`Copier::collect_fixed_names`] with the labels of record types listed apart. NO VARIABLE OF `t`'s CONTEXT GIVES WAY TO A LABEL: it has
    /// its name already, in the reader's text and in what else is shown beside `t`. A label is met late, and cannot be written in another way. So it is pushed
    /// where it binds, as a binder is. If it hides a variable there, the field's binder is written apart from it, `x as x' : A`; in core text the variable is
    /// written as a hidden one is, `x@1`. Whoever names the context reserves the labels
    /// AFTER it: the binders of `t` itself keep off them, so that none of those is hidden for nothing.
    pub fn collect_fixed_names_and_labels(&self, t: TmId, out: &mut Names, labels: &mut Names) {
        self.fixed_names_but(t, out, labels, &|_| false);
    }

    /// [`Copier::collect_fixed_names_and_labels`], less each short spelling of an own item of which `held` says that a variable in view where
    /// `t` is read holds it.
    fn fixed_names_but(
        &self,
        t: TmId,
        out: &mut Names,
        labels: &mut Names,
        held: &dyn Fn(&str) -> bool,
    ) {
        let printer = Printer::new(self.terms, self.items, self.stack);
        if self.home.prefix.is_empty() {
            return printer.collect_fixed_names_and_labels(t, true, out, labels);
        }
        let mut whole = Names::default();
        printer.collect_fixed_names_and_labels(t, false, &mut whole, labels);
        for i in 0..whole.len() {
            let short = self.home.written(&whole[i]);
            if *short == *whole[i] {
                out.push_new(whole[i].clone());
                continue;
            }
            let head = short.split_once('.').map(|(head, _)| head);
            for name in [Some(short), head].into_iter().flatten() {
                if !held(name) {
                    out.push_new(name.into());
                }
            }
        }
    }

    /// Copy `t` in a scope whose variables, outermost first, have the given name hints (`Printer::term`). A hint
    /// that is the short spelling of an own item is the variable's to keep, and the item is written whole: the hints
    /// are either names that were decided already, or all that is known of the variables.
    pub fn term(&self, scope: &[Name], t: TmId) -> Term {
        self.over(scope, ByLevel::default(), &[], 0, u32::MAX, t)
    }

    /// [`Copier::term`] for a scope whose names a display has decided. By level ([`Variables`]): `written`, whether that name is the one
    /// that the reader writes the variable by, and `records`, what stands at the head of the variable's type. A level
    /// past the end of either counts as not, or as none.
    pub fn term_of_a_context(
        &self,
        scope: &[Name],
        written: &[bool],
        records: &[Option<TypeHead>],
        t: TmId,
    ) -> Term {
        let known = ByLevel {
            written,
            records,
            ..ByLevel::default()
        };
        self.term_of_a_context_leaving_out(scope, known, t)
    }

    /// [`Copier::term_of_a_context`] for a caller that knows more of the variables than those two lists say: `known`.
    pub fn term_of_a_context_leaving_out(
        &self,
        scope: &[Name],
        known: ByLevel<'_>,
        t: TmId,
    ) -> Term {
        self.over(scope, known, &[], 0, u32::MAX, t)
    }

    /// [`Copier::term_of_a_context_leaving_out`] for `t`, a term over the first `depth` variables of `scope`, shown to a reader of the whole scope: a value that a goal's
    /// context keeps. Each later variable whose `written` flag is set hides whatever else is so spelled, as [`Copier::term_under`]'s `hidden` does. `depth` is at most
    /// `scope.len()`; at that depth no variable is later.
    pub fn term_of_an_earlier_line(
        &self,
        scope: &[Name],
        depth: usize,
        known: ByLevel<'_>,
        t: TmId,
    ) -> Term {
        let later: Vec<Arc<str>> = (depth..scope.len())
            .filter(|&l| known.written.get(l).copied().unwrap_or(false))
            .map(|l| self.terms.name_str(scope[l]))
            .collect();
        self.over(
            &scope[..depth],
            known.of_the_first(depth),
            &later,
            0,
            u32::MAX,
            t,
        )
    }

    /// [`Copier::term`] of `t`, the closed declared type of an item whose telescope is `positions` ([`Telescopes`]' answer for that item). The Π at each
    /// implicit position is copied as a [`Node::ImplicitPi`], so that the surface syntax shows the signature's braces, `(n : ℕ) → {m : ℕ} → …`, and the
    /// reader sees how the item is called. Position k is the k-th Π on the way down the codomains from `t` itself: so `t` is the type as declared (of a
    /// sealed constant the `A` of its `A [ψ ↦ u]`). A Π in a binder's own type, or under anything else, is none of them: the surface language has
    /// an implicit binder in a declared type's telescope alone (docs/elaborator/s4-bidirectional-rules.md §4.11). So this is for a signature, and
    /// not for a type that is shown as a term. It uses the copier up, since no other way into a copy collects the binders' names beforehand.
    pub fn term_of_a_signature(mut self, positions: Arc<[Position]>, t: TmId) -> Term {
        self.signature = Some(positions);
        self.term(&[], t)
    }

    /// [`Copier::term`] of `t`, a closed term that is to be read as the body of an item with the telescope `positions` (empty if none is implicit)
    /// and the closed declared type `declared`, both as [`Copier::term_of_a_signature`]'s. antt reads such a body by the telescope
    /// (docs/elaborator/s4-bidirectional-rules.md §4.11, "implicit λ-insertion"): at an implicit position it binds a variable itself unless the text has
    /// `{x}` or `{x = y}` there, and a plain binder is the next explicit position's. So a λ of `t` at an implicit position is noted
    /// ([`Term::implicit_position`]), and the surface syntax writes `λ {A} x {B = B'} y. x`. Where the λs of `t` end at an implicit position, it
    /// is η-expanded there: `λ n {A}. (elim n as P [ … ]) A`, and a system is expanded in each face: `λ {A}. [ φ ↦ f A | … ]`.
    ///
    /// antt reads the value of a record's field by the field's telescope in the same way, so the same is done in a record literal, given
    /// [`Copier::knowing_implicits`]. Which record it is of is read off the declared types, as [`known`] follows them beside the term. It uses the copier up.
    pub fn term_read_by_a_signature(
        mut self,
        positions: Arc<[Position]>,
        declared: TmId,
        t: TmId,
    ) -> Term {
        self.read_by = Some((positions, declared));
        self.term(&[], t)
    }

    /// Each of `held` is a term that this copier is asked to copy, with the type that antt holds it against where its text is read: a value that a goal's context keeps, beside
    /// its line's type, a face's value, beside the goal, or a proof that a note shows. By that type the walk finds the record of a literal and the types of a λ's variables, as under [`Copier::term_read_by_a_signature`], but it is read
    /// by no telescope.
    #[must_use]
    pub fn holding(mut self, held: Vec<Held>) -> Copier<'g> {
        self.held = held;
        self
    }

    /// A record literal that this copier is asked to copy has the type of `like`, a term of the same scope. The walk finds its record by that, as far as the declared types tell.
    #[must_use]
    pub fn of_one_type_with(mut self, like: TmId) -> Copier<'g> {
        self.like = Some(like);
        self
    }

    /// The hints of a scope ([`Copier::term`]) are the names of a text's own binders, the outermost first: a declaration's parameters, then a constructor's fields. In a text a name
    /// means its nearest binder. So of two variables with one hint the inner one keeps it, which is how the text there writes it, and the outer one, which no text there can
    /// write, is primed. (Else the outer one keeps it: of binders that nobody wrote, `i` and then `i'` is what a reader expects.) An application's implicit
    /// argument that would write the outer one is left out, in a full print too: `U x` for `U {n = n'} x`. Written, it is refused; left out, antt fills in what
    /// the text forces, or says that it cannot. What that costs: two terms that differ in such arguments alone read alike ([`Copier::writing_what_the_text_hides`]).
    /// Not left out: an implicit field of a constructor of the declaration's own ([`Copier::for_the_text_of_a_data_declaration`]).
    #[must_use]
    pub fn whose_hints_are_the_names_of_a_texts_binders(mut self) -> Copier<'g> {
        self.hints_are_a_texts = true;
        self
    }

    /// Under [`Copier::whose_hints_are_the_names_of_a_texts_binders`], an implicit argument that no text can write is written all the same. For two terms of one refusal that
    /// would each lose one: that may be all that they differ in, and a reader is better served by `{k = n'}` against `{k = m'}`, which do not paste, than by one text twice.
    #[must_use]
    pub fn writing_what_the_text_hides(mut self) -> Copier<'g> {
        self.what_the_text_hides_is_written = true;
        self
    }

    /// What is copied is shown for the text of a data declaration: `declared_here` says whether a data type is that declaration's own. In that text a composition
    /// at the declaration's own type can stand in a face of a path constructor's boundary alone, and is marked so
    /// ([`crate::show::Term::stands_in_a_face`]). And a constructor of the declaration's own stands in a face alone, which wants its implicit fields given: they are always written.
    #[must_use]
    pub fn for_the_text_of_a_data_declaration(
        mut self,
        declared_here: DeclaredHere<'g>,
    ) -> Copier<'g> {
        self.declared_here = Some(declared_here);
        self
    }

    /// [`Copier::term`] where the scope is a metavariable's telescope. `scope` holds the telescope's first entries, and
    /// the first `context` Π binders of `t` stand for those after them: each keeps its hint as a variable of `scope`
    /// does. A telescope may have lost variables of the context: its first `leading` entries are the context's first
    /// variables, and of the others nothing is known ([`Copier::inside_blocks`]). For a scope that is the context
    /// itself: no Π binder, and a `leading` past every variable. `known`: what the caller knows of the variables of `scope`. `beside`: the names that the text writes, where
    /// the term is shown, for what the telescope leaves out, a `let` above all. Each hides whatever else is so spelled, as [`Copier::term_under`]'s `hidden` does.
    pub fn term_over_a_telescope(
        &self,
        scope: &[Name],
        known: ByLevel<'_>,
        beside: &[Arc<str>],
        context: u32,
        leading: u32,
        t: TmId,
    ) -> Term {
        self.over(scope, known, beside, context, leading, t)
    }

    /// The names that [`Copier::over`] gives the variables of `scope` and of the telescope's first `context` binders in a copy of `t`: all the names taken, from where in them
    /// the variables' names stand, the variables' hints, and the labels that are to be reserved after them.
    fn names_over(
        &self,
        (scope, written): (&[Name], &[bool]),
        later: &[Arc<str>],
        context: u32,
        t: TmId,
    ) -> (Names, usize, Vec<Arc<str>>, Names) {
        let ts = self.terms;
        let mut taken = Names::of_levels(&self.level_names);
        let mut keep: Vec<Arc<str>> = scope.iter().map(|&x| ts.name_str(x)).collect();
        let mut under = t;
        for _ in 0..context {
            let Tm::Pi(x, _, codomain) = ts.get(under) else {
                break;
            };
            keep.push(ts.name_str(x));
            under = codomain;
        }
        let mut labels = Names::default();
        self.fixed_names_but(t, &mut taken, &mut labels, &|name| {
            keep.iter().chain(later).any(|h| &**h == name)
        });
        // (A signature's implicit binders keep their names, as labels do: so no other binder takes one, and a variable that one of them hides
        // is seen to be hidden. [`Walk::reference`] counts on each such name being taken once before it is bound.)
        for position in self.signature.iter().flat_map(|positions| positions.iter()) {
            if let Position::Implicit { name, .. } = position
                && taken.count_of(&name.name) == 0
            {
                taken.push(name.name.clone());
            }
        }
        let floor = taken.len();
        match self.hints_are_a_texts {
            false => {
                for (k, hint) in keep[..scope.len()].iter().enumerate() {
                    let kept = written.get(k) == Some(&true)
                        && taken.held_by_a_level_alone(self.level_names.len(), hint);
                    let fresh = (!kept).then(|| taken.fresh(hint.clone()));
                    taken.push(fresh.unwrap_or_else(|| hint.clone()));
                }
            }
            // ([`Copier::whose_hints_are_the_names_of_a_texts_binders`]: the names are decided from the innermost outward. First those of the binders that the text names and no
            // nearer binder hides: each is written by its own name, so a parameter `n'` keeps it beside two fields `n`. Then those that a nearer binder hides. Last those that the
            // text leaves unnamed, `ℕ → …`, which hide nothing, and take what is left.)
            true => {
                let hints = &keep[..scope.len()];
                let mut decided: Vec<Option<Arc<str>>> = vec![None; hints.len()];
                let hidden = hidden_by_a_nearer_binder(hints);
                // (which turn a binder takes its name in)
                let turn =
                    |k: usize| match (Names::base_of(hints[k].clone()) == hints[k], hidden[k]) {
                        (true, false) => 0,
                        (true, true) => 1,
                        (false, _) => 2,
                    };
                for now in 0..3 {
                    for (k, hint) in hints.iter().enumerate().rev() {
                        if turn(k) == now {
                            let fresh = taken.fresh(hint.clone());
                            taken.reserve_quiet(&fresh);
                            decided[k] = Some(fresh);
                        }
                    }
                }
                let decided: Vec<Arc<str>> = decided.into_iter().flatten().collect();
                decided.iter().for_each(|name| taken.unreserve_quiet(name));
                decided.into_iter().for_each(|name| taken.push(name));
            }
        }
        (taken, floor, keep, labels)
    }

    /// Under [`Copier::whose_hints_are_the_names_of_a_texts_binders`]: the variables of `scope` that the text names and that a nearer binder of the same name hides where a copy
    /// of `t` is shown, the outermost first, each by the name that the copy shows it by and by its binder's own. (A binder that the text leaves unnamed is not among them: no
    /// term that comes of the text mentions it.)
    pub fn hidden_in_the_text(&self, scope: &[Name], t: TmId) -> Vec<(Arc<str>, Arc<str>)> {
        let (taken, floor, keep, _) = self.names_over((scope, &[]), &[], 0, t);
        let hidden = hidden_by_a_nearer_binder(&keep[..scope.len()]);
        (0..scope.len())
            .filter(|k| hidden[*k] && &*keep[*k] != "_")
            .map(|k| (taken[floor + k].clone(), keep[k].clone()))
            .collect()
    }

    fn over(
        &self,
        scope: &[Name],
        known: ByLevel<'_>,
        later: &[Arc<str>],
        context: u32,
        leading: u32,
        t: TmId,
    ) -> Term {
        let (mut taken, floor, keep, labels) =
            self.names_over((scope, known.written), later, context, t);
        // (where the hints are a text's names, the text has no name for a variable that is shown by another name than its hint)
        let hidden_in_the_text: Vec<bool>;
        let known = match self.hints_are_a_texts {
            true => {
                let hidden = (0..scope.len()).map(|k| taken[floor + k] != keep[k]);
                hidden_in_the_text = hidden.collect();
                ByLevel {
                    unwritable: &hidden_in_the_text,
                    ..known
                }
            }
            false => known,
        };
        // (after the context's variables, which give way to none: [`Copier::collect_fixed_names_and_labels`])
        (0..labels.len()).for_each(|i| taken.reserve_quiet(&labels[i]));
        // (a binder of the telescope that nothing mentions is written without its name, and hides all the same)
        let telescope = ((keep.len() - scope.len()) as u32, leading as usize);
        let as_decided = AsDecided { keep: &keep, known };
        // (hidden throughout the term: the telescope's binders, and the variables that were bound after `scope`)
        let hidden: Vec<Arc<str>> = keep[scope.len()..].iter().chain(later).cloned().collect();
        let scope: (&[Arc<str>], Written<'_>) = (&hidden, &as_decided);
        (self.copy(&mut taken, floor, scope, telescope, t, None)).0
    }

    /// The term is for a display of at most `bytes` bytes: [`crate::show::layout`] cuts its text there, and the
    /// copy stops once it holds more than that text shows. A front end whose spelling is shorter can come to
    /// a [`Node::Cut`] before its own text is as long. The implicit arguments that [`crate::show::Syntax::Surface`] leaves out are not counted in that, and have a room
    /// of their own among them ([`LEFT_OUT_ROOM`]): past it, one is not copied ([`Node::Uncopied`]).
    #[must_use]
    pub fn with_output_cap(mut self, bytes: usize) -> Copier<'g> {
        self.cap = Some(bytes);
        self
    }

    /// Whoever shows this copier's terms shows no text of more than `bytes` bytes, in any of their displays. So a native literal that is longer than that is not
    /// written out: [`crate::print::literal`]. It serves a copy that has no cap of its own, whose text is cut later. Of this bound and the copy's cap
    /// ([`Copier::with_output_cap`]) the lesser counts.
    #[must_use]
    pub fn for_texts_of_at_most(mut self, bytes: usize) -> Copier<'g> {
        self.longest_text = Some(bytes);
        self
    }

    /// Nobody will ask a copy for [`Term::plain`] or [`Term::shows_a_call_that_was_read`], so the walk for that is spared.
    #[must_use]
    pub fn with_no_plain_copy(mut self) -> Copier<'g> {
        self.no_plain_copy = true;
        self
    }

    /// With `yes`, the copies write their implicit arguments, their level arguments and the types of their paths.
    #[must_use]
    pub fn showing_implicits(mut self, yes: bool) -> Copier<'g> {
        self.shows_implicits = yes;
        self
    }

    /// `asked` says of the constant of an `unfold … in`, which no text can name, whether it is written `_` with its arguments, where its place gives it a type.
    #[must_use]
    pub fn leaving_forms_blank(mut self, asked: Option<LeavesBlank<'g>>) -> Copier<'g> {
        self.leaves_forms_blank = asked;
        self
    }

    /// Whether the last copy has a field that no text can write where it is shown, as far as the declared types tell.
    pub fn wrote_a_private_field(&self) -> bool {
        self.private_field.get()
    }

    /// Copy `t`, whose variables are named by `taken[floor..]`, outermost first. Before calling, add the names
    /// in `t` that cannot be renamed ([`Copier::collect_fixed_names`]). `taken` is left as it was. `hidden`: as
    /// [`Copier::hidden_by`]'s names, for this term alone: variables that are in scope where the term is shown and
    /// that `taken` does not show. For instance, those of a goal's context that were bound after a value kept in it.
    /// `written`: [`Written`].
    pub fn term_under(
        &self,
        taken: &mut Names,
        floor: usize,
        hidden: &[Arc<str>],
        written: Written<'_>,
        t: TmId,
    ) -> Term {
        let scope = (hidden, written);
        self.copy(taken, floor, scope, (0, usize::MAX), t, None).0
    }

    /// [`Copier::term_under`], and what each variable, definition, constructor, data type, record type and
    /// eliminator of the copy refers to, by node, in the order in which the nodes were made.
    pub fn term_under_with_referents(
        &self,
        taken: &mut Names,
        floor: usize,
        hidden: &[Arc<str>],
        written: Written<'_>,
        t: TmId,
    ) -> (Term, Vec<(NodeId, Referent)>) {
        let (scope, referents) = ((hidden, written), Some(Vec::new()));
        self.copy(taken, floor, scope, (0, usize::MAX), t, referents)
    }

    /// The copy of `t`, by what [`Copier::asking`] settles.
    fn copy(
        &self,
        taken: &mut Names,
        floor: usize,
        scope: (&[Arc<str>], Written<'_>),
        over: (u32, usize),
        t: TmId,
        referents: Option<Vec<(NodeId, Referent)>>,
    ) -> (Term, Vec<(NodeId, Referent)>) {
        let a_type = !self.shows_implicits && !self.held.iter().any(|held| held.term == t);
        let depth = taken.len() - floor;
        let reader = self.reader.filter(|_| a_type && !self.braces_are_settled);
        let asked = reader.and_then(|it| Some((it, it.asked(t, depth)?)));
        let read = asked.and_then(|it| self.copy_asking(it, (taken, floor), scope, over, t));
        read.unwrap_or_else(|| {
            (self.notes_sites).update(|it| it && self.braces_are_settled);
            let (term, noted) = self.copy_once(taken, floor, scope, over, t, referents);
            (self.unread).update(|it| it || self.of_instances && term.writes_an_instance());
            (term, noted.0)
        })
    }

    /// `None`: it is copied as if there were no reader.
    fn copy_asking(
        &self,
        (reader, asked): (&dyn Reader, u64),
        (taken, floor): (&mut Names, usize),
        scope: (&[Arc<str>], Written<'_>),
        over: (u32, usize),
        t: TmId,
    ) -> Option<(Term, Vec<(NodeId, Referent)>)> {
        let depth = taken.len() - floor;
        self.notes_sites.set(true);
        let mut writing = |writes: &Writes| {
            self.in_braces.replace(writes.clone());
            self.copy_once(taken, floor, scope, over, t, Some(Vec::new()))
        };
        let by_the_rule = writing(&Writes::default());
        if by_the_rule.1.1.sites.is_empty() && by_the_rule.1.1.at_the_blocks.is_empty() {
            return (!self.of_instances).then_some((by_the_rule.0, by_the_rule.1.0));
        }
        let surface = crate::show::Syntax::Surface;
        let shown = |it: &Term| crate::show::layout_as(surface, it, self.names, None);
        let text = shown(&by_the_rule.0);
        let sites = &by_the_rule.1.1.sites;
        let hidden =
            |level: u32| scope.1.cannot_be_written(level as usize) || reader.is_barred(level);
        // (the key holds the text too: one type is printed in several ways)
        let mut of = std::hash::DefaultHasher::new();
        let out_of_reach = by_the_rule.0.variables_of_the_context().map(hidden);
        (asked, &text, Vec::from_iter(out_of_reach)).hash(&mut of);
        let of = of.finish();
        let settled = reader.settled().borrow().get(&of).cloned();
        let at = |places: &[usize]| places.iter().map(|k| Some(sites.get(*k)?.2)).collect();
        if let Some(writes) = settled.and_then(|it| it.by(at)) {
            let (term, noted) = writing(&writes);
            return Some((term, noted.0));
        }
        let in_hand = |level: u32| scope.1.telescope(level as usize).is_some();
        let hindered = |it: &Term| crate::show::shows_a_hindrance(it, &|l| hidden(l as u32));
        let may_be_hindered = hindered(&by_the_rule.0);
        let read =
            |(term, noted): &(Term, Noted)| match term.for_a_trial(noted, [&in_hand, &hidden]) {
                _ if !may_be_hindered && hindered(term) => Reading::Otherwise,
                Some(trial) => reader.reads(&trial, t, depth),
                None => Reading::Untried,
            };
        let looks_up = reader.knows_the_instances() && by_the_rule.0.writes_an_instance();
        let (mut these, mut fewer) = (Vec::<Site>::new(), None);
        for _ in 0..ROUNDS * usize::from(looks_up) {
            let copy = writing(&Writes(Braces::ByTheRule, Some(these[..].into())));
            let its = shown(&copy.0);
            match (its.len() <= READ_AT_MOST).then(|| read(&copy)) {
                Some(Reading::Wants(more))
                    if more.iter().all(|it| it.1 == AN_INSTANCE)
                        && more.iter().any(|it| !these.contains(it)) =>
                {
                    these.extend(more)
                }
                reading => {
                    fewer = matches!(reading, Some(Reading::Back)).then_some(its);
                    break;
                }
            }
        }
        (fewer.is_some() || !self.of_instances).then_some(())?;
        let instances = fewer.as_ref().map(|_| these.into());
        let text = fewer.as_ref().unwrap_or(&text);
        let rule = || {
            fewer
                .as_ref()
                .map_or_else(|| read(&by_the_rule), |_| Reading::Back)
        };
        let mut found = || {
            let mut these: Vec<Site> = Vec::new();
            for _ in 0..ROUNDS {
                let braces = Braces::These(these[..].into());
                let copy = writing(&Writes(braces.clone(), instances.clone()));
                match read(&copy) {
                    Reading::Back => {
                        let its = shown(&copy.0);
                        let no_better = its != *text && its.len() >= text.len();
                        let stays = no_better && matches!(rule(), Reading::Back);
                        return (!stays).then_some(braces);
                    }
                    Reading::Wants(more) if more[0].1 != AN_INSTANCE => these.extend(more),
                    Reading::Wants(_) | Reading::Otherwise => break,
                    Reading::Untried => return None,
                }
            }
            if let Reading::Back | Reading::Untried = rule() {
                return None;
            }
            let all = writing(&Writes(Braces::All, None));
            matches!(read(&all), Reading::Back).then_some(Braces::All)
        };
        let short = text.len() <= READ_AT_MOST && !self.of_instances;
        let braces = short.then(&mut found).flatten().unwrap_or_default();
        let writes = Writes(braces, instances);
        let by_place = writes.by(|these| {
            let known = (these.iter()).all(|site| sites.iter().any(|it| it.2 == *site));
            known.then(|| Vec::from_iter((0..sites.len()).filter(|k| these.contains(&sites[*k].2))))
        });
        (reader.settled().borrow_mut()).extend(by_place.map(|it| (of, it)));
        // (again, for what the copier keeps of its last copy)
        let (term, noted) = writing(&writes);
        Some((term, noted.0))
    }

    /// One copy of `t`. If an eliminator was copied as a call ([`Copier::showing_calls`]), `t` is copied once more with that question never
    /// asked, and the copy holds the second beside it ([`Term::plain`]): so the plain print is, by how it is made, what is printed
    /// where no call is shown at all, down to what each of the two leaves out.
    fn copy_once(
        &self,
        taken: &mut Names,
        floor: usize,
        scope: (&[Arc<str>], Written<'_>),
        over: (u32, usize),
        t: TmId,
        referents: Option<Vec<(NodeId, Referent)>>,
    ) -> (Term, Noted) {
        let held = self.held.iter().find(|held| held.term == t).copied();
        let under_a_face = scope.1.stands_under_a_face(t);
        let t = match &self.in_place_of {
            Some(in_place_of) => {
                let stays = |node| self.as_written.iter().any(|(at, _)| *at == node);
                let context = taken.len() - floor;
                let standing = Standing {
                    context,
                    depth: context,
                };
                in_place_of(t, standing, &stays)
            }
            None => t,
        };
        // A binder of `t` keeps off each word of a text ([`Copier::showing_as_written`]), which it would capture. The words are taken only here, once the
        // variables of `t`'s context have their names: a text names those, and they are not to keep off themselves.
        let mut words: Vec<std::borrow::Cow<'_, str>> = Vec::new();
        for (_, text) in self.as_written.iter() {
            for word in words_of(text) {
                if !taken.contains(&word) {
                    taken.reserve_quiet(&word);
                    words.push(word);
                }
            }
        }
        let mut walk = |t, referents: Option<Vec<_>>, asks, again, bound: &[Instance]| {
            let mut marked_under_a_label = Vec::new();
            loop {
                let known = marked_under_a_label.len();
                let walked = self.walk(
                    taken,
                    floor,
                    scope,
                    over,
                    t,
                    (held, under_a_face),
                    referents.clone(),
                    (asks, again),
                    (bound, &mut marked_under_a_label),
                );
                if marked_under_a_label.len() == known {
                    break walked;
                }
            }
        };
        self.kept_by_a_line.set(Some(false));
        let (walked, again) = loop {
            let mut walked = walk(t, referents.clone(), true, false, &[]);
            let again = (self.count.as_ref()).is_some_and(|count| (count.again)(&walked.0));
            if let Some(count) = &self.count {
                if again {
                    walked = walk(t, referents.clone(), true, true, &[]);
                }
                // (A `let` cannot stand above binders that are read as a telescope's. And beneath one the term is built anew, so a node that is shown as written would not be found.)
                let room_for_lets =
                    over.0 == 0 && self.signature.is_none() && self.as_written.is_empty();
                if room_for_lets
                    && let Some((beneath, bound)) = (count.binding)(&walked.0, &walked.3, t)
                {
                    let with_lets = walk(beneath, referents.clone(), true, again, &bound);
                    if (again || !with_lets.2[2]) && (count.stands)(&with_lets.0) {
                        walked = with_lets;
                    }
                }
            }
            let unwritable = |level| scope.1.cannot_be_written(level);
            if self.kept_by_a_line.get() != Some(true)
                || !crate::show::shows_a_hindrance(&walked.0, &unwritable)
            {
                break (walked, again);
            }
            self.kept_by_a_line.set(None);
        };
        let (term, referents, [call_read, used, private, local], _) = walked;
        self.private_field.set(private);
        let copied = match (call_read || used || local) && !self.no_plain_copy {
            true => {
                let (plain, ..) = walk(t, None, false, again, &[]);
                (term.beside_the_plain(plain, (call_read, used)), referents)
            }
            false => (term, referents),
        };
        words
            .into_iter()
            .for_each(|word| taken.unreserve_quiet(&word));
        copied
    }

    /// One walk over `t`. `asks`: [`Copier::showing_calls`]'s question is asked. `again`: [`Walked::again`]. `bound`: [`Binding`]'s list, if `t` is its term. Beside it
    /// [`Walk::marked_under_a_label`], to which this walk adds. With the copy: whether an eliminator was copied as a call, whether a name was written as if a line brought it, [`Walk::private_field`], and whether a local function was named; and the definitions that it marks.
    fn walk(
        &self,
        taken: &mut Names,
        floor: usize,
        (hidden, written): (&[Arc<str>], Written<'_>),
        (telescope, leading): (u32, usize),
        t: TmId,
        (held, under_a_face): (Option<Held>, bool),
        referents: Option<Vec<(NodeId, Referent)>>,
        (asks, again): (bool, bool),
        (bound, marked_under_a_label): (&[Instance], &mut Vec<usize>),
    ) -> Walks {
        let mut walk = Walk {
            of: self,
            ts: self.terms,
            floor,
            scope: taken.len(),
            given: taken.len(),
            typed: Vec::new(),
            under_labels: 0,
            copying_for: None,
            marked_under_a_label,
            in_a_fold: false,
            types: Vec::new(),
            types_moved: 0,
            defined: Vec::new(),
            at_ends: Vec::new(),
            equal_dimensions: Vec::new(),
            put_in: Default::default(),
            last_met: Default::default(),
            followed: Default::default(),
            bare_behind: Default::default(),
            asked: Default::default(),
            unwritable: Default::default(),
            used_by_lines: Default::default(),
            telescope,
            position: self.signature.as_ref().map(|_| 0),
            read_by: self.read_by.as_ref().map(|(positions, declared)| {
                Box::new(ReadBy {
                    positions: positions.clone(),
                    at: 0,
                    ty: Some(Known::Whole(Closed::with_nothing_known(*declared))),
                })
            }),
            annotates: None,
            alone: None,
            implicit_binders: Vec::new(),
            instances_bound: 0,
            faces_on_the_scope: under_a_face.into(),
            leading,
            hidden,
            written,
            whole_of: None,
            root: t,
            with_levels_of_its_own: Vec::new(),
            nodes: Vec::new(),
            always_shown: Vec::new(),
            referents,
            left: self.cap,
            pi_uses: Default::default(),
            times_uses: Default::default(),
            free: Default::default(),
            spine: None,
            quiet: Vec::new(),
            by_their_own_names: Vec::new(),
            elims: Vec::new(),
            lets: Vec::new(),
            in_faces: Vec::new(),
            values: Vec::new(),
            of_the_context: Vec::new(),
            lent_behind: Vec::new(),
            behind_prim: Vec::new(),
            wider_faces: Vec::new(),
            elims_open: Vec::new(),
            case_binders: Vec::new(),
            vague: Vec::new(),
            infix: Vec::new(),
            parts: Vec::new(),
            opened: Vec::new(),
            unfoldings_left: UNFOLDINGS,
            beside_a_tcoe: false,
            family_of_a_tcoe: None,
            fixed: false,
            synthesized: false,
            projected: None,
            stands_for: Default::default(),
            calls: self.calls.as_ref().filter(|_| asks),
            call_read: false,
            supposed: self.supposed.as_ref().filter(|_| asks),
            used: Default::default(),
            calls_read: Vec::new(),
            local_functions: Vec::new(),
            weighed: Default::default(),
            spare: self.cap.unwrap_or(0).min(LEFT_OUT_ROOM),
            in_what_is_left_out: false,
            perhaps_left_out: false,
            values_that_tell: Default::default(),
            binders: Default::default(),
            may_reduce: Default::default(),
            comes_to: Default::default(),
            begins: true,
            stays_a_field: None,
            behind_a_name: false,
            bound,
            lets_entered: 0,
            next_let: (!bound.is_empty()).then_some(t),
            marked: Vec::new(),
            private_field: false,
            marked_fields: Vec::new(),
            untold_field: false,
            last_spine: Cell::new(0),
            instance_at: Default::default(),
            levels_met: Cell::new(None),
            of_an_item_apart: false,
            spine_in_hand: 0,
            for_a_trial: Default::default(),
        };
        if let Some(count) = &self.count {
            (count.begins)(Walked {
                levels_named: self.level_names.len(),
                again,
                with_lets: !bound.is_empty(),
                cap: self.cap,
            });
        }
        if let (None, Some(held)) = (&walk.read_by, held) {
            let against = match held.over {
                NOTHING_KNOWN => Closed::with_nothing_known(held.against),
                over => Closed(held.against, walk.met_under(floor + over)),
            };
            walk.read_by = Some(ReadBy::against(Known::Whole(against)));
        }
        if let (None, Some(like), Tm::Rec(_)) = (&walk.read_by, self.like, self.terms.get(t)) {
            walk.read_by = walk.type_of(taken, like).map(ReadBy::against);
        }
        walk.alone = walk.read_by.is_none().then_some(t);
        let root = walk.go(taken, t);
        // (a head is noted when its spine is finished, so after the nodes that are noted in its arguments)
        walk.quiet.sort_unstable();
        walk.by_their_own_names.sort_unstable_by_key(|(id, _)| *id);
        walk.keep_the_parts_apart();
        walk.values.sort_unstable();
        let term = Term::new(walk.nodes, root, self.cap, self.home.clone())
            .with_the_calls_read(walk.calls_read)
            .with_quiet_nodes(walk.quiet)
            .with_own_names(walk.by_their_own_names)
            .with_elims(walk.elims)
            .with_lets(walk.lets)
            .with_nodes_in_faces(walk.in_faces)
            .with_the_contexts_variables(walk.of_the_context)
            .with_what_takes_a_dot(walk.values, walk.lent_behind)
            .with_implicit_binders(walk.implicit_binders)
            .with_words_behind_prim(walk.behind_prim)
            .with_wider_faces(walk.wider_faces)
            .with_marked_fields(walk.marked_fields, walk.untold_field)
            .with_infix_nodes(walk.infix)
            .with_opened_names(
                (walk.opened.into_iter())
                    .map(|(id, o)| (id, o.name))
                    .collect(),
            );
        let term = match self.shows_implicits {
            true => term.with_implicits_shown(),
            false => term,
        };
        let term = match self.types_of_lets_blank {
            true => crate::show::without_the_lets_that_show_no_variable(term),
            false => term,
        };
        let referents = walk.referents.unwrap_or_default();
        let local = !walk.local_functions.is_empty();
        let read = [walk.call_read, walk.used.get(), walk.private_field, local];
        (term, (referents, walk.for_a_trial), read, walk.marked)
    }
}

/// What a caller knows of the variables of a scope that it hands over as names ([`Copier::term_of_a_context_leaving_out`]): a list by level for each question of
/// [`Variables`]. Of a level past the end of a list the answer is that of whoever does not know, so an empty list says nothing. They go together, so that whoever keeps what a
/// display knew for a later print hands all of it on.
#[derive(Clone, Copy, Default)]
pub struct ByLevel<'a> {
    /// [`Variables::written`], of the name that the scope has for the variable
    pub written: &'a [bool],
    /// [`Variables::record`]
    pub records: &'a [Option<TypeHead>],
    /// [`Variables::cannot_be_written`]
    pub unwritable: &'a [bool],
    /// [`Variables::is_an_instance`]
    pub instances: &'a [bool],
    /// [`Variables::is_found_again`]
    pub found_again: &'a [Found],
    /// [`Variables::faces_bear_on_instances`]
    pub faces_bear: bool,
    /// [`Variables::stands_under_a_face`]
    pub under_a_face: &'a [TmId],
    /// [`Variables::telescope`]
    pub telescopes: &'a [Option<Arc<[Position]>>],
    /// [`Variables::let_of`]: each such `let`, by its level
    pub parts: &'a [(u32, PartOf)],
}

impl<'a> ByLevel<'a> {
    /// What is known of the first `depth` variables.
    fn of_the_first(self, depth: usize) -> ByLevel<'a> {
        fn cut<T>(list: &[T], depth: usize) -> &[T] {
            &list[..depth.min(list.len())]
        }
        ByLevel {
            written: cut(self.written, depth),
            records: cut(self.records, depth),
            unwritable: cut(self.unwritable, depth),
            instances: cut(self.instances, depth),
            telescopes: cut(self.telescopes, depth),
            ..self
        }
    }
}

/// The level parameters that have a lower bound, in rising order, each with it.
pub type LevelBounds = Arc<[(LevelParam, antt_terms::level::Level)]>;

/// What a text means by its level parameter number `k`: the parameter, joined with its bound.
pub fn own_level(bounds: &LevelBounds, k: u32) -> antt_terms::level::Level {
    let own = antt_terms::level::Level::param(LevelParam(k), 0);
    match bounds.binary_search_by_key(&k, |it| it.0.0) {
        Ok(at) => own.max(&bounds[at].1),
        Err(_) => own,
    }
}

/// Joins each of `levels`, the first level arguments of an item, with the bound of its parameter. `None`: one is too large to be written.
pub fn at_their_bounds(
    bounds: &LevelBounds,
    levels: &mut [antt_terms::level::Level],
) -> Option<()> {
    let given = levels.len();
    for (k, least) in bounds.iter().take_while(|it| (it.0.0 as usize) < given) {
        let least = level_at(least, &|p| levels[p.0 as usize].clone())?;
        levels[k.0 as usize].raise_to(&least);
    }
    Some(())
}

/// `l` with `given` put for each parameter. `None`: it is too large to be written.
pub fn level_at(
    l: &antt_terms::level::Level,
    given: &dyn Fn(LevelParam) -> antt_terms::level::Level,
) -> Option<antt_terms::level::Level> {
    let (number, summands) = l.summands();
    let mut all = antt_terms::level::Level::constant(u32::try_from(number).ok()?);
    for &(p, n) in summands {
        all.raise_to(&given(p).plus(u32::try_from(n).ok()?)?);
    }
    Some(all).filter(antt_terms::level::Level::is_small)
}

/// `l` less the summands that its summand over `p` covers, if `p` is at least `least`. `None`: it has no such summand.
pub fn above_a_bound(
    l: &antt_terms::level::Level,
    p: LevelParam,
    least: &antt_terms::level::Level,
) -> Option<antt_terms::level::Level> {
    let ((number, summands), (floor, under)) = (l.summands(), least.summands());
    let n = summands.iter().find(|it| it.0 == p)?.1;
    let stays = |(q, k): &(LevelParam, u64)| {
        *q == p || !under.iter().any(|it| it.0 == *q && *k <= it.1 + n)
    };
    let kept = Vec::from_iter(summands.iter().copied().filter(stays));
    let number = if number <= floor + n { 0 } else { number };
    antt_terms::level::Level::from_summands(number, &kept)
}

/// Of each of `hints`, the names of a text's binders from the outermost inward: whether a later one has the same name.
fn hidden_by_a_nearer_binder(hints: &[Arc<str>]) -> Vec<bool> {
    let mut nearer = std::collections::BTreeSet::new();
    let mut hidden: Vec<bool> = (hints.iter().rev())
        .map(|hint| !nearer.insert(&**hint))
        .collect();
    hidden.reverse();
    hidden
}

/// [`Variables`] of a scope that is handed over as names ([`Copier::over`]): `keep`, those names, decided ones or hints, and after them
/// those of the telescope's Π binders.
struct AsDecided<'a> {
    keep: &'a [Arc<str>],
    known: ByLevel<'a>,
}

impl Variables for AsDecided<'_> {
    /// (a name that is primed here, away from a name that this term shows, is no longer the written one)
    fn written(&self, level: usize, name: &str) -> bool {
        self.known.written.get(level) == Some(&true) && *self.keep[level] == *name
    }

    fn record(&self, level: usize) -> Option<TypeHead> {
        self.known.records.get(level).copied().flatten()
    }

    fn cannot_be_written(&self, level: usize) -> bool {
        self.known.unwritable.get(level) == Some(&true)
    }

    fn is_an_instance(&self, level: usize) -> bool {
        self.known.instances.get(level) == Some(&true)
    }

    fn is_found_again(&self, it: &Found) -> bool {
        self.known.found_again.contains(it)
    }

    fn faces_bear_on_instances(&self) -> bool {
        self.known.faces_bear
    }

    fn stands_under_a_face(&self, t: TmId) -> bool {
        self.known.under_a_face.contains(&t)
    }

    fn telescope(&self, level: usize) -> Option<Arc<[Position]>> {
        self.known.telescopes.get(level).cloned().flatten()
    }

    fn let_of(&self, part: &PartOf) -> Option<usize> {
        (self.known.parts.iter().rfind(|it| it.1 == *part)).map(|it| it.0 as usize)
    }
}

/// For [`Held::over`] and [`TypeHead::Whole`]: the type's variables are none of the scope's, and nothing is known of them.
pub const NOTHING_KNOWN: usize = usize::MAX / 2;

/// [`Copier::holding`]: a term that is copied, and the type that it is held against.
#[derive(Clone, Copy, Debug)]
pub struct Held {
    pub term: TmId,
    pub against: TmId,
    /// How many variables of the scope `against` stands over, counted from the outermost. It may be more than `term` does: a goal's record reads each type back in the whole
    /// context, and keeps a value over the variables before its own line.
    pub over: usize,
}

/// The type that antt checks a term against ([`Walk::read_by`]), with the declared telescope from one of its positions on, if the term is read by one: a
/// definition's body, a field's value, or a part of one that antt reads so. Any other term is read by none: `positions` is empty.
#[derive(Clone)]
struct ReadBy {
    positions: Arc<[Position]>,
    /// the position at which the term stands; past the last one, the term stands under the whole telescope
    at: usize,
    /// the type from that position on, if it is known
    ty: Option<Known>,
}

impl ReadBy {
    /// The name of the position, if it is an implicit one.
    fn implicit(&self) -> Option<&ImplicitName> {
        match self.positions.get(self.at) {
            Some(Position::Implicit { name, .. }) => Some(name),
            _ => None,
        }
    }

    /// A term that is read by no telescope, and is checked against `ty`.
    fn against(ty: Known) -> Box<ReadBy> {
        Box::new(ReadBy {
            positions: [].into(),
            at: 0,
            ty: Some(ty),
        })
    }

    /// From the next position on: for the body of a λ that stands at this one, which has the type `body` ([`Walk::under_a_binder`]'s answer about
    /// `ty`). `None` once nothing more is known.
    fn under_the_binder(mut self: Box<Self>, body: Option<Known>) -> Option<Box<ReadBy>> {
        self.at += 1;
        self.ty = body;
        (self.at < self.positions.len() || self.ty.is_some()).then_some(self)
    }
}

/// One copy under way.
struct Walk<'c, 'g> {
    /// the definitions that the `let`s at the root bind ([`Binding`]), of how many of them the walk is in the body, and the next of those `let`s
    bound: &'c [Instance],
    lets_entered: usize,
    next_let: Option<TmId>,
    /// Whether it may have written a field that no text can write where the copy is shown. In a definition that those `let`s bind, a field of which the declared types tell nothing counts too.
    private_field: bool,
    /// [`crate::show::Term`]'s `marked_fields`
    marked_fields: Vec<(NodeId, u32, Ref)>,
    /// [`crate::show::Term::has_a_field_of_no_known_record`]
    untold_field: bool,
    /// the definitions that were copied in a mark, each once
    marked: Vec<Instance>,
    of: &'c Copier<'g>,
    ts: &'g Terms,
    floor: usize,
    /// where the names of the term's scope end, and those of the binders that the term itself opens begin
    scope: usize,
    /// how many more Π binders, each met with no other binder open, join the scope
    /// ([`Copier::term_over_a_telescope`]'s `context`)
    telescope: u32,
    /// the term that is entered next stands under this many Πs of the root's own chain of codomains and under nothing else, where the copy is
    /// a signature's ([`Copier::term_of_a_signature`])
    position: Option<usize>,
    /// The declared type that antt checks the term against which is entered next, and the telescope by which it reads it, if it reads it by one
    /// ([`Copier::term_read_by_a_signature`], [`Self::argument_read_by`]). A caller of
    /// [`Self::go`] that knows them sets it, and `go` takes it. (Boxed: `go`'s frame is paid once for each level of a term.)
    read_by: Option<Box<ReadBy>>,
    /// The term that is entered next, if it stands directly under a λ and is that binder's annotation as the surface language's elaborator keeps it
    /// ([`Self::keeps_an_annotation`]). [`Self::run`] sets it, for the length of that one call of [`Self::go`].
    annotates: Option<TmId>,
    /// the term that is copied, if it is held against no type: a name that is shown so stands for the item ([`Self::with_its_implicit_bound`])
    alone: Option<TmId>,
    /// [`crate::show::Term`]'s `implicit_binders`
    implicit_binders: Vec<(NodeId, ImplicitName)>,
    /// how many binders in `⦃ ⦄` of λs and Πs are open
    instances_bound: usize,
    /// how many faces are open that speak of a variable of the scope ([`Self::under_the_face`])
    faces_on_the_scope: usize,
    /// [`Copier::term_over_a_telescope`]'s; for a scope that is the context itself, more than it has variables
    leading: usize,
    /// where the names that the copy was given end: every binder from there on is one that the text itself shows
    given: usize,
    /// of those binders, the open ones that show their types (a Π's, a record type's, a `let`'s), bind a dimension or a cofibration, or
    /// are a λ's that stands where the text fixes its type ([`Self::fixed`]), by position, ascending
    typed: Vec<usize>,
    /// how many labels of record types are open: under one, every variable is asked whether it is hidden
    under_labels: usize,
    /// which of a record type's two copies the walk stands in, if in one ([`Node::Parted`]). The record types within are copied alike: else each level of a nest would be copied twice over.
    copying_for: Option<crate::show::Syntax>,
    /// By position, the variables that this walk or an earlier one wrote where a label left them no name. A shown call can name a variable that does not occur in the term, so only a walk
    /// finds it. The term is then walked again, and the label gives up its binder ([`Self::binders_apart`]).
    marked_under_a_label: &'c mut Vec<usize>,
    /// Of those binders, the open ones whose type is known, each with that type, by position, ascending. The type is the one that the binder shows, or, for a
    /// λ's, the domain of the type that the λ is checked against ([`ReadBy::ty`]).
    types: Vec<(usize, Known)>,
    /// how often `types` or `at_ends` has gained or lost an entry
    types_moved: u64,
    /// The open `let`s of the term, each with its value, by position, ascending: a type may name one.
    defined: Vec<(usize, Closed)>,
    /// The dimension variables that are an end of the interval where the walk stands, under the faces around it, each by its position among the names: `true` for 1. What stands
    /// at the face `i = 0` is held against the system's type at `i = 0`.
    at_ends: Vec<(usize, bool)>,
    /// the pairs of dimension variables that the faces around the walk set equal, each variable by its position among the names
    equal_dimensions: Vec<(usize, usize)>,
    /// the cells of every [`known::Env`] of this walk
    put_in: std::cell::RefCell<Vec<known::PutIn>>,
    /// [`Self::met_under`]'s last answer, with the number of names that it was asked about
    last_met: std::cell::Cell<(usize, known::Env)>,
    /// what [`Self::type_of`] has answered
    followed: std::cell::RefCell<Followed>,
    /// what [`Self::levels_behind`] has found: by the definition, how many arguments it is applied to and how deep the look may still go, which
    /// of its own level parameters stand bare at a rigid place of its body
    bare_behind: std::cell::RefCell<BareBehind>,
    /// [`Walk::asked`], [`Walk::unwritable`]
    asked: ByItem<std::rc::Rc<Asked>>,
    unwritable: ByItem<bool>,
    /// [`Self::used_for`]
    used_by_lines: ByItem<Vec<Used>>,
    /// [`Copier::term_under`]'s
    hidden: &'c [Arc<str>],
    /// [`Copier::term_under`]'s
    written: Written<'c>,
    /// the whole of what is shown as one mark is being copied ([`Self::folded`])
    in_a_fold: bool,
    /// the application that is being copied as the second part of a [`Node::Sibling`]
    whole_of: Option<TmId>,
    root: TmId,
    /// for [`Self::own_levels_behind_a_line`]: the node, the name in it, and how many levels that has
    with_levels_of_its_own: Vec<(NodeId, NodeId, usize, Used)>,
    nodes: Vec<Node>,
    /// the places in `nodes` of those that are [`always_shown`], in order
    always_shown: Vec<usize>,
    /// what the nodes refer to, if that is asked for ([`Copier::term_under_with_referents`])
    referents: Option<Vec<(NodeId, Referent)>>,
    /// how many more bytes may be counted before the copy stops. A node that writes something has put at least what is counted for it ([`Self::add`])
    /// into [`crate::show::layout`]'s text, so once the display's bytes are counted,
    /// that text is cut already. (What stands in an implicit argument that is left out is not counted, though the argument's own node is: [`Self::left_out`].)
    left: Option<usize>,
    /// per `Pi` node met: whether its codomain mentions its variable, decided for a whole spine at once
    pi_uses: crate::hashed::Map<TmId, bool>,
    /// per positional record type met: which of its fields a later field's type mentions, decided for a whole chain of pairs at once
    times_uses: crate::print::FieldsUsed,
    /// what is remembered of nodes' free indices, for the questions that are asked again of nested parts
    free: crate::print::FreeIndices,
    /// while the function part of an application is copied: that part, and what the outermost application of the spine
    /// found ([`Walk::implicits`])
    spine: Option<(TmId, std::rc::Rc<[Marked]>)>,
    /// the number in the [`Site`]s of the spine that [`Walk::implicits_of`] was last asked about
    last_spine: Cell<u64>,
    /// the [`Site`] of an argument in `⦃ ⦄` and what it calls, by its spine and position
    instance_at: std::cell::RefCell<crate::hashed::Map<Site, (Site, Option<DefId>)>>,
    /// the levels of the data type that [`Walk::shape`] found last, if they are the place's
    levels_met: Cell<Option<LevelArgs>>,
    /// what is being copied is an argument of such an item ([`Walk::heads_apart`])
    of_an_item_apart: bool,
    /// that of `spine`
    spine_in_hand: u64,
    for_a_trial: ForATrial,
    /// the nodes of which [`crate::show::Syntax::Surface`] leaves something out (`show::Term`'s `quiet`); sorted once the walk ends
    quiet: Vec<NodeId>,
    /// `show::Term`'s `own_names`; sorted at the end
    by_their_own_names: Vec<(NodeId, Ref)>,
    /// [`crate::show::Term`]'s `elims`
    elims: Vec<(NodeId, Arc<crate::show::ElimShape>)>,
    /// [`crate::show::Term`]'s `lets`
    lets: Vec<(NodeId, Arc<str>)>,
    /// [`Term::stands_in_a_face`]'s nodes, in order
    in_faces: Vec<NodeId>,
    /// [`Self::note_a_value_before_a_dot`]
    values: Vec<NodeId>,
    /// [`crate::show::Term`]'s `of_the_context`
    of_the_context: Vec<(NodeId, u32)>,
    /// [`Self::note_what_is_lent_behind`]
    lent_behind: Vec<Arc<str>>,
    /// [`crate::show::Term`]'s `behind_prim`
    behind_prim: Vec<(NodeId, bool)>,
    /// [`crate::show::Term`]'s `wider_faces`
    wider_faces: Vec<(NodeId, NodeId)>,
    /// the eliminators that are being copied and are to be written as an `elim`: the application that reaches the scrutinee, and its shape
    elims_open: Vec<(TmId, Arc<crate::show::ElimShape>)>,
    /// of those, the λs with which a case's method begins, each with how many of its binders the case's pattern names, and whether the text
    /// fixes the method's type ([`Self::open_an_elim`]): [`Self::run`] takes its entry
    case_binders: Vec<(TmId, usize, bool)>,
    /// the variables copied so far whose names do not say which they are ([`Walk::says_which`]), in the order of their nodes
    vague: Vec<Vague>,
    /// the applications of operators that are written in operator form (`show::Term`'s `infix`), in the order of their nodes
    infix: Vec<(NodeId, crate::show::Operator)>,
    /// the name parts of those operators
    parts: Vec<Arc<str>>,
    /// the projections that are written by an opened name (`show::Term`'s `opened`), and the blocks' own operators ([`Opened`], with no labels), in
    /// the order of their nodes
    opened: Vec<(NodeId, Opened)>,
    /// how many more definitions may be unfolded ([`UNFOLDINGS`])
    unfoldings_left: u32,
    /// what is being copied is the type that is written beside what a `tcoe` moves, or a part of it ([`Self::tcoe`])
    beside_a_tcoe: bool,
    /// the `X p̄` in the line of the `tcoe` that is being copied: antt reads it as stopping before its indices, so it needs no λ ([`Self::with_its_implicit_bound`])
    family_of_a_tcoe: Option<TmId>,
    /// The term that is copied next stands where antt checks it against a type, and the text fixes that type. Whoever
    /// calls [`Self::go`] sets it, and `go` takes it: a λ's binder then counts as one that shows its type, and a λ's body and a
    /// tuple's components stand in such a place in their turn. A call may leave an implicit argument to it ([`Self::told_by_its_place`]). Every other form drops it.
    fixed: bool,
    /// The term that is copied next stands where antt synthesizes its type and checks it against none: what a field is projected from, a
    /// path that is applied to dimensions, the `v` of a `vproj`, the scrutinee of an `elim`. Whoever calls [`Self::go`] sets it, and `go` takes it: what is
    /// copied there in the place of a name must be a term whose text fixes its type ([`Self::meant`]).
    synthesized: bool,
    /// The field whose name the text has right after the term that is copied next. A projection sets it, and `go` takes it ([`Copier::knowing_the_parents`]).
    projected: Option<Name>,
    /// what [`Copier::unfolding_what_cannot_be_named`]'s question was answered, by the term that it was asked about
    stands_for: std::cell::RefCell<crate::hashed::Map<TmId, Option<TmId>>>,
    /// [`Copier::showing_calls`]'s question, if it is asked in this walk. The walk reaches it by this field alone: so a walk in which it is not
    /// asked is, in all that it can do, the walk of a copier that was never given the question
    calls: Option<&'c Calls<'g>>,
    /// an eliminator was copied as a call
    call_read: bool,
    /// [`Copier::supposing_use_lines`]'s question, if this walk asks it, and whether it has said yes
    supposed: Option<&'c (Supposed<'g>, SupposedLevels<'g>, SupposedApplied<'g>)>,
    used: std::cell::Cell<bool>,
    /// each such call that is stuck on a variable or a definition, or on a field or an application of one, and mentions no variable that the term itself binds; its
    /// head; and the argument that the function matches on
    calls_read: Vec<[NodeId; 3]>,
    /// the nodes that [`Self::named_or_written_out`] has made for functions
    local_functions: Vec<(TmId, Local)>,
    /// what [`Self::weigh`] has found, by the term
    weighed: crate::hashed::Map<TmId, Weight>,
    /// In a capped copy: how many more nodes the copies of the implicit arguments that are left out may have ([`Self::left_out`]). As many at first as the display has bytes,
    /// and [`LEFT_OUT_ROOM`] at the most.
    spare: usize,
    /// An implicit argument that is left out is being copied. What stands in it was weighed with it.
    in_what_is_left_out: bool,
    /// the walk is in a part that the surface's text may leave out, which is known only once it is copied
    perhaps_left_out: bool,
    /// what [`Walk::fields_fix_its_type`] was answered, by the value, and by how many names and typed binders stood around it
    values_that_tell: std::cell::RefCell<crate::hashed::Map<(TmId, usize, usize), bool>>,
    /// what [`Under::Binders`] numbers; what a comparison adds goes when it ends, and what `comes_to` holds stays
    binders: std::cell::RefCell<Vec<Binders>>,
    /// what is left of [`REDUCED`]
    may_reduce: Cell<u32>,
    /// [`Self::comes_to`] of each opened name, in their order
    comes_to: std::cell::OnceCell<Vec<Option<ComesTo>>>,
    /// The term that is copied next is the whole, or, of what stands so, a Π's result, a field of a Σ or record type, a `let`'s body. There a data or record type says how a proof begins, and keeps its name.
    begins: bool,
    /// what [`Self::as_an_opened_field`] has just made: it is not unfolded again
    stays_a_field: Option<TmId>,
    /// the value behind an opened name is being copied, which is not written
    behind_a_name: bool,
}

/// The most nodes that the copies of the implicit arguments that are left out have among them in one capped copy ([`Walk::spare`]): as many as a message has bytes. They are
/// written only by whoever writes a term in full, which is done in messages, and at the place where a text is cut. A goal's record has sixteen times the room for its text:
/// to fill as much with nodes that a whole text never writes took most of the time of printing a nest.
const LEFT_OUT_ROOM: usize = 4_096;

/// What [`Walk::weigh`] finds of a term.
#[derive(Clone, Copy)]
struct Weight {
    /// How many nodes its tree has: a part that stands at several places counts at each. (It stops counting at `usize::MAX`.)
    tree: usize,
    /// something stands in it whose copy is always written ([`always_shown`]): a metavariable, a level's too
    always_shown: bool,
}

/// What stands at the head of a variable's type, or the whole type, as a caller tells it ([`Variables::record`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeHead {
    /// a declared record: the type is an instance of it
    Record(RecordId),
    /// A definition, and how many arguments it is applied to. It may be a shorthand for a record type: the copier looks, if it reads definitions
    /// ([`Copier::reading_definitions`]), and each look is the caller's to note.
    Definition(DefId, usize),
    /// The whole type: for a function, a path, a tuple or a subtype, whose head tells nothing, and for a definition's call or a record's instance, whose arguments tell more. A goal's record tells it,
    /// having read the type back for the variable's line; a message tells what it has at hand. The number says over how many of the scope's first variables it stands, or is [`NOTHING_KNOWN`]. With it the type of what the variable is applied to, and of what comes of that, is known:
    /// `h (λ C X. C.id {X = X})`, `(g n).id {X = x}`.
    Whole(TmId, usize),
}

/// Through how many fields, one projected from the other, [`Walk::component_meant`] follows a value to what it is projected from; and through
/// how many shorthands [`Walk::levels_within`] follows a type to its levels.
const FIELDS_DEEP: usize = 8;

/// What it may cost to compare a subtype's cofibration and its faces' by what they mean ([`Walk::the_faces_cover_and_lie_within`]): for either of the two, the
/// clauses of its disjunctive normal form times the nodes of the other. A conjunction of disjunctions has exponentially many clauses. A hundred faces of one
/// equation each cost some 40,000.
const COFIBRATION_WORK: u64 = 1 << 18;

/// A cofibration as the kernel's formula ([`Walk::formula`]).
struct Formula {
    is: CofF,
    /// how many atoms and connectives were read
    nodes: u64,
    /// at most how many clauses its disjunctive normal form has
    clauses: u64,
}

impl Formula {
    /// The conjunction of this and `other` if `and`, else their disjunction.
    fn joined(self, and: bool, other: Formula) -> Formula {
        let (join, clauses): (fn(CofF, CofF) -> CofF, u64) = match and {
            true => (CofF::and, self.clauses.saturating_mul(other.clauses)),
            false => (CofF::or, self.clauses.saturating_add(other.clauses)),
        };
        Formula {
            is: join(self.is, other.is),
            nodes: self.nodes.saturating_add(other.nodes).saturating_add(1),
            clauses,
        }
    }
}

/// What stands below the `∧`s of the cofibration `phi`, the last first. A formula may be a graph: a conjunction that is shared is gone through once, at its last place.
pub fn conjuncts(ts: &Terms, phi: TmId) -> Vec<TmId> {
    let (mut left, mut all) = (vec![phi], Vec::new());
    let mut met = crate::hashed::Set::<TmId>::default();
    while let Some(part) = left.pop() {
        match ts.get(part) {
            Tm::CofAnd(a, b) if met.insert(part) => left.extend([a, b]),
            Tm::CofAnd(..) => {}
            _ => all.push(part),
        }
    }
    all
}

/// [`Walk::bare_behind`].
type BareBehind = crate::hashed::Map<(DefId, usize, usize), Box<[bool]>>;

/// What [`Walk::type_of`] has answered, by the term. An answer hangs on the term, on how many binders are open, and on what is known of their types
/// ([`Walk::types`]) and of the dimensions among them ([`Walk::at_ends`]). So the answers are kept while the last two stay as they are, and are dropped at the first question that finds either changed.
/// (A node may be shared between two places of a term, under other binders.)
#[derive(Default)]
struct Followed {
    /// how many binders were open
    open: usize,
    /// [`Walk::types_moved`] then
    moved: u64,
    types: crate::hashed::Map<TmId, Option<Known>>,
}

/// [`Copier::for_the_text_of_a_data_declaration`]
pub type DeclaredHere<'g> = Box<dyn Fn(antt_terms::syntax::DataId) -> bool + 'g>;

/// Whether `body` is `λ A a b. (i : 𝕀) → A [ i = 0 ↦ a | i = 1 ↦ b ]`, which the prelude's `Path` unfolds to. (What a caller answers
/// [`Copier::knowing_what_hides_the_prelude`] by: a `Path` with that body, no implicit position and a level parameter for its type's level ([`takes_a_type_at_any_level`])
/// reads as the prelude's.)
pub fn is_the_type_of_paths(ts: &Terms, body: TmId) -> bool {
    let mut t = body;
    for _ in 0..3 {
        let Tm::Lam(_, b) = ts.get(t) else {
            return false;
        };
        t = b;
    }
    let is = |t: TmId, i: u32| matches!(ts.get(t), Tm::Var(x) if x.0 == i);
    // (under `A`, `a`, `b` and the dimension)
    ts.ext_parts(t).is_some_and(|(binders, a, sys)| {
        binders.len() == 1
            && is(a, 3)
            && (ts.as_path_boundary(sys)).is_some_and(|(a0, a1)| is(a0, 2) && is(a1, 1))
    })
}

/// Whether `ty`, the declared type of a definition with `level_params` level parameters, begins `(A : Type ℓ) → …`, with `ℓ` the definition's one level parameter, as the prelude's
/// `Path` does. (A `Path` at a fixed level, `(A : Type 0) → …`, has the same body, and takes no type of another level: so it does not read as the prelude's.)
pub fn takes_a_type_at_any_level(ts: &Terms, level_params: u32, ty: TmId) -> bool {
    use antt_terms::level::{Level, LevelParam};
    let Tm::Pi(_, domain, _) = ts.get(ty) else {
        return false;
    };
    level_params == 1
        && matches!(ts.get(domain), Tm::Type(l) if ts.get_level(l) == Level::param(LevelParam(0), 0))
}

/// The declared record or the definition at the head of the type `a`, as it is written, under its arguments. (What a caller answers
/// [`Variables::record`] by, of a variable whose type it holds as a term.)
pub fn record_head(ts: &Terms, mut a: TmId) -> Option<TypeHead> {
    let mut given = 0;
    while let Tm::App(f, _) = ts.get(a) {
        (a, given) = (f, given + 1);
    }
    match ts.get(a) {
        Tm::RecordTy(record, _) => Some(TypeHead::Record(record)),
        Tm::Def(d, _) => Some(TypeHead::Definition(d, given)),
        _ => None,
    }
}

/// Whether `node` is always written: it keeps an implicit argument that holds it from being left out, any argument that holds it from
/// telling a level, and a head's level group that holds it in place. A metavariable, a level's too, of which a message's legend
/// speaks (a level is copied as its text, in which a level metavariable's name, `?ℓ0`, has a `?`); and the mark that the copy was
/// cut short there. One exception: a path constructor's level arguments and parameters are left out even where they hold a metavariable
/// ([`Walk::note_a_path_constructors_parameters`]).
fn always_shown(node: &Node) -> bool {
    let open_in = |ls: &[crate::show::Level]| ls.iter().any(|l| l.contains('?'));
    match node {
        Node::Meta(_) | Node::Cut => true,
        Node::Type(l) => l.contains('?'),
        Node::Def(_, ls)
        | Node::PathCon(_, ls)
        | Node::DataTy(_, ls)
        | Node::RecordTy(_, ls)
        | Node::Elim(_, ls) => open_in(ls),
        _ => false,
    }
}

/// Whether the nodes `a` and `b` are of one kind and name one thing, their children and the names of their binders apart.
pub fn of_one_kind(ts: &Terms, a: TmId, b: TmId) -> bool {
    let levels = |k: LevelArgs, l: LevelArgs| {
        k.len() == l.len() && (0..k.len()).all(|i| ts.level_arg_id(k, i) == ts.level_arg_id(l, i))
    };
    match (ts.get(a), ts.get(b)) {
        (Tm::Var(i), Tm::Var(j)) => i == j,
        (Tm::Meta(m), Tm::Meta(n)) => m == n,
        (Tm::Type(l), Tm::Type(m)) => l == m,
        (Tm::CofSym(p), Tm::CofSym(q)) => p == q,
        (Tm::Def(c, k), Tm::Def(d, l)) => c == d && levels(k, l),
        (Tm::Con(c, _), Tm::Con(d, _)) => c == d,
        (Tm::PathCon(c, k), Tm::PathCon(d, l)) => c == d && levels(k, l),
        (Tm::DataTy(s, k), Tm::DataTy(t, l)) | (Tm::Elim(s, k), Tm::Elim(t, l)) => {
            s == t && levels(k, l)
        }
        (Tm::RecordTy(r, k), Tm::RecordTy(s, l)) => r == s && levels(k, l),
        (Tm::Proj(_, f), Tm::Proj(_, g)) => f == g,
        (Tm::Lit(k), Tm::Lit(l)) => k == l,
        (Tm::RecTy(f), Tm::RecTy(g)) | (Tm::Rec(f), Tm::Rec(g)) => {
            f.len() == g.len() && (0..f.len()).all(|k| ts.field(f, k).0 == ts.field(g, k).0)
        }
        (x, y) => std::mem::discriminant(&x) == std::mem::discriminant(&y),
    }
}

/// The head of `t`, which stands `beneath` so many binders, and its arguments as [`Walk::by_a_line`] takes them.
fn spine(ts: &Terms, (mut t, beneath): (TmId, u32)) -> (TmId, Vec<Option<(TmId, u32)>>) {
    let mut given = Vec::new();
    while let Tm::App(f, u) = ts.get(t) {
        given.push(Some((u, beneath)));
        t = f;
    }
    given.reverse();
    (t, given)
}

/// A test like [`written_alike`].
type Alike<'t> = dyn FnMut((TmId, u32), TmId) -> bool + 't;

/// [`Walk::meant`]'s `at`.
type InView<'n> = Option<(&'n Names, u32)>;

/// Whether `a`, put under `below` more binders, and `b` are one term, node for node, but for the names of binders. No more than [`ARGUMENTS_LOOKED_AT`] times sixteen pairs are compared.
fn written_alike(ts: &Terms, (a, below): (TmId, u32), b: TmId) -> bool {
    let (mut todo, mut room) = (vec![((a, 0), b)], ARGUMENTS_LOOKED_AT * 16);
    while let Some(((a, under), b)) = todo.pop() {
        let alike = match (ts.get(a), ts.get(b)) {
            _ if a == b && below == 0 => continue,
            (Tm::Var(i), Tm::Var(j)) => i.0 + if i.0 < under { 0 } else { below } == j.0,
            _ => of_one_kind(ts, a, b),
        };
        let (of_a, of_b) = (ts.children_under(a), ts.children_under(b));
        let bind_alike = (of_a.iter().map(|it| it.1)).eq(of_b.iter().map(|it| it.1));
        if !alike || !bind_alike || room == 0 {
            return false;
        }
        room -= 1;
        let both = of_a.into_iter().zip(of_b);
        todo.extend(both.map(|((a, more), (b, _))| ((a, under + more), b)));
    }
    true
}

/// Marks in `told` the level parameter that `l` is, if it is one and nothing more.
fn mark_bare(l: &antt_terms::level::Level, told: &mut [bool]) {
    for (i, t) in told.iter_mut().enumerate() {
        *t |= *l == antt_terms::level::Level::param(antt_terms::level::LevelParam(i as u32), 0);
    }
}

/// Of one argument of a spine: `None` at an explicit position; at an implicit one its name, and whether the arguments beside
/// it tell it.
pub type Marked = Option<(ImplicitName, bool)>;

/// [`Marked`] of each of the first `arguments` arguments of a spine. `telescope`: the head's positions, from the first argument's on. `types`: the positions' declared types, as far as
/// they are known, each a term over the positions before it. `tells`: whether the text of the argument at a position fixes that argument's type.
///
/// An implicit argument is told, and so left out of a print, if a position that determines it ([`Told`]) has an argument that tells. antt reads from left to right, so what is written before
/// that argument and depends on the implicit one must be able to wait (`can_wait`). And the position's type must name no later implicit argument that only a still later position tells,
/// since the two might wait for each other. One in `⦃ ⦄` is told if `looked_up` says so, and not otherwise.
pub fn implicits_told(
    ts: &Terms,
    telescope: &[Position],
    types: &[TmId],
    arguments: usize,
    [tells, can_wait, looked_up]: [&dyn Fn(usize) -> bool; 3],
) -> Vec<Marked> {
    // From the last position to the first: whether one is left out hangs on which of the later ones are.
    let (mut marked, mut told_at): (Vec<Marked>, _) = (vec![None; arguments], vec![0; arguments]);
    for k in (0..arguments).rev() {
        let Some(Position::Implicit { name, told_by }) = telescope.get(k) else {
            continue;
        };
        let waits_for_another = |i: usize| {
            let names =
                |m: usize| (types.get(i)).is_none_or(|a| occurs(ts, *a, (i - m - 1) as u32));
            (k + 1..i).any(|m| told_at[m] > i && names(m))
        };
        let tells_it = |i: &usize| {
            let explicit = matches!(telescope.get(*i), Some(Position::Explicit));
            explicit && told_by.is_by(i - k) && !waits_for_another(*i) && tells(*i)
        };
        // (`open`: this position, and each later one whose type depends on an open one)
        let comes_in_time = |j: &usize| {
            let mut open = vec![k];
            (k + 1..*j).all(|i| {
                let names = |a: &TmId| open.iter().any(|o| occurs(ts, *a, (i - o - 1) as u32));
                let left_out = matches!(&marked[i], Some((it, true)) if !it.instance);
                if left_out || !types.get(i).is_none_or(names) {
                    return true;
                }
                open.push(i);
                matches!(marked[i], Some((_, true))) || can_wait(i)
            })
        };
        let told = match name.instance {
            true => looked_up(k),
            false => {
                let at = (k + 1..arguments).find(tells_it).filter(comes_in_time);
                told_at[k] = at.unwrap_or(0);
                told_at[k] > 0
            }
        };
        marked[k] = Some((name.clone(), told));
    }
    marked
}

/// The types of the binders with which `declared` begins (a sealed constant's: under its seal).
pub fn domains(ts: &Terms, declared: Option<TmId>) -> Vec<TmId> {
    let mut types = Vec::new();
    let mut rest = declared.map(|ty| match ts.get(ty) {
        Tm::SubTy(a, _, _) => a,
        _ => ty,
    });
    while let Some(Tm::Pi(_, a, b)) = rest.map(|ty| ts.get(ty)) {
        types.push(a);
        rest = Some(b);
    }
    types
}

/// `ask`, with its answers for the numbers below `n` kept.
fn asked_once(n: usize, ask: impl Fn(usize) -> bool) -> impl Fn(usize) -> bool {
    let answers = vec![std::cell::OnceCell::new(); n];
    move |j| *answers[j].get_or_init(|| ask(j))
}

/// A label fills the first position of its name before the next explicit argument. So an implicit argument is written if a later one of that name, before that explicit argument, is.
/// `a_proof`: the argument at a position is the proof of a face, which is never written.
fn written_before_a_namesake(marked: &mut [Marked], a_proof: &dyn Fn(usize) -> bool) {
    for k in (0..marked.len()).rev() {
        let (before, after) = marked.split_at_mut(k + 1);
        if let Some((name, told)) = &mut before[k] {
            let run = (k + 1..).zip(&*after).filter(|(j, _)| !a_proof(*j));
            let mut run = run.map_while(|(_, it)| it.as_ref());
            *told &= !run.any(|(later, told)| later == name && !told);
        }
    }
}

/// Whether the position `j` is explicit and its declared type is the position `k` itself. Not under a face: where that never holds, nothing is read.
fn is_the_type_of(
    ts: &Terms,
    (telescope, types): (&[Position], &[TmId]),
    k: usize,
    j: usize,
) -> bool {
    matches!(telescope.get(j), Some(Position::Explicit))
        && matches!(types.get(j).map(|a| ts.get(*a)), Some(Tm::Var(i)) if i.0 as usize == j - k - 1)
        && !(types[..j].iter()).any(|a| matches!(ts.get(*a), Tm::PrfType(_)))
}

/// A variable whose name does not say which it is ([`Walk::vague`]).
struct Vague {
    node: usize,
    /// its place among the names, if a binder in view answers to it
    place: Option<usize>,
    /// it is no variable of the scope and no binder of the text that shows its type
    untyped: bool,
    /// [`crate::show::Syntax::Surface`] writes it ([`Walk::not_written`])
    written: bool,
}

impl Walk<'_, '_> {
    fn add(&mut self, node: Node) -> NodeId {
        let id = NodeId(u32::try_from(self.nodes.len()).expect("a term of fewer than 2^32 nodes"));
        // (a name may be the empty string, and then a bare use of it writes nothing)
        let writes = match &node {
            Node::Var(_, r) | Node::DataTy(r, _) | Node::RecordTy(r, _) => !r.name.is_empty(),
            Node::Def(Item::Known(r), _) | Node::PathCon(Item::Known(r), _) => !r.name.is_empty(),
            Node::Con(Item::Known(r), args) => !r.name.is_empty() || !args.is_empty(),
            Node::Lit(text) | Node::TooLong(text) => !text.is_empty(),
            // (written out, the zero is a bare use of its name)
            Node::Numeral(digits, items) => {
                &**digits != "0" || !matches!(&items[0], Item::Known(r) if r.name.is_empty())
            }
            Node::Cut | Node::Uncopied | Node::Sibling(..) => false,
            _ => true,
        };
        // (a literal is written whole, in every syntax: it has put as many bytes into the text as it is long)
        // (Of an item's name half is counted, to leave room for what is copied and not written after all; one byte where that is to be expected.)
        let wrote = match &node {
            Node::Lit(text) => text.len(),
            _ if self.in_what_is_left_out || self.perhaps_left_out => 1,
            Node::Def(Item::Known(r), _) | Node::Con(Item::Known(r), _) => 1 + r.text().len() / 2,
            Node::DataTy(r, _) | Node::RecordTy(r, _) => 1 + r.text().len() / 2,
            _ => 1,
        };
        (self.always_shown).extend(always_shown(&node).then_some(self.nodes.len()));
        self.nodes.push(node);
        if let (Some(left), true) = (&mut self.left, writes) {
            *left = left.saturating_sub(wrote);
        }
        id
    }

    /// The places of the nodes from `first` on and before `end` that are [`always_shown`].
    fn always_shown_between(&self, first: usize, end: usize) -> &[usize] {
        let before = |place: usize| self.always_shown.partition_point(|it| *it < place);
        &self.always_shown[before(first)..before(end)]
    }

    /// Whether no node from `first` on is [`always_shown`].
    fn none_always_shown_since(&self, first: usize) -> bool {
        self.always_shown.last().is_none_or(|it| *it < first)
    }

    fn fresh(&self, taken: &mut Names, x: Name) -> Arc<str> {
        self.fresh_like(taken, self.ts.name_str(x))
    }

    /// A name like `base` for a binder: one that nothing taken uses ([`Names::fresh`]), and that is no part of an operator's name where the text is
    /// shown ([`Copier::knowing_the_parts_of_operators`]), nor of a variable's in view that is an operator.
    fn fresh_like(&self, taken: &mut Names, base: Arc<str>) -> Arc<str> {
        self.fresh_but(taken, base, &|_| false)
    }

    /// Whether a variable in view is itself an operator, `◌x◌`, and `name` one of its parts: under it `x` is read as the part. Asked only where the
    /// parts of operators count at all.
    fn is_a_part_of_a_variable(&self, names: &Names, name: &str) -> bool {
        self.of.parts_named.is_some()
            && (names.holed_from(self.floor))
                .any(|v| crate::atoms::alternates(v) && crate::atoms::atoms(v).any(|p| p == name))
    }

    /// [`Self::fresh_like`], and none of which `refused` says yes.
    fn fresh_but(
        &self,
        names: &mut Names,
        base: Arc<str>,
        refused: &dyn Fn(&str) -> bool,
    ) -> Arc<str> {
        let refused = |name: &str| {
            refused(name)
                || (self.of.parts_named.as_ref()).is_some_and(|part| part(name))
                || (self.lent()).any(|o| o.name.split_once('.').is_some_and(|it| it.0 == name))
        };
        // (Only in surface text, which is where `parts_named` is set: a name of antt's own making, `h.@elim`, would be refused.)
        let base = match self.of.parts_named.is_some() && base.contains('.') {
            true => "f".into(),
            false => base,
        };
        let mut passed_over = Vec::new();
        let name = loop {
            let name = names.fresh(base.clone());
            if !refused(&name) && !self.is_a_part_of_a_variable(names, &name) {
                break name;
            }
            names.reserve_quiet(&name);
            passed_over.push(name);
        };
        for name in passed_over {
            names.unreserve_quiet(&name);
        }
        name
    }

    /// `t` is the outermost application of a spine. If its head is an eliminator that is applied at least up to its scrutinee, and one can write that
    /// as `elim e as P [ … ]`, its shape is noted in `elims_open`, and the λs that its cases' patterns name in `case_binders`. Over a signature of several sorts that is `as P Q`, with the cases of every sort, or the short form, with one sort's motive and cases alone. Each method
    /// is a λ over its constructor's fields and their hypotheses: [`Self::go`] has seen to that ([`Self::with_what_its_cases_name_bound`]). Not where an implicit field is
    /// recursive and its hypothesis is used: there is no pattern for that. A function of its own, never inlined, as [`Self::implicits`] is.
    ///
    /// A path constructor's method that is a path, and no abstraction over the last of its dimensions, is written applied to them: antt makes such
    /// a method for a case that nobody wrote because a field's type is empty, `λ a. elim a as (λ x. Path B t f) [ ]`. The pattern gives each
    /// such dimension a name that is kept from every binder until the eliminator is copied ([`Self::close_an_elim`]).
    #[inline(never)]
    fn open_an_elim(&mut self, names: &mut Names, t: TmId) -> Option<()> {
        let mut kept = Vec::new();
        let opened = self.open_an_elim_keeping(names, t, &mut kept);
        if opened.is_none() {
            kept.iter().for_each(|x| names.unreserve_quiet(x));
        }
        opened
    }

    /// Gives back `copied`, the copy of what the eliminator's application `t` matches on. Where [`Self::lacks_its_type`] says so, it stands under a typed `let` in the surface's syntax:
    /// `elim (let x : List Bool = [] in x) as …`.
    #[inline(never)]
    fn with_its_type_stated(&mut self, names: &mut Names, t: TmId, copied: NodeId) -> NodeId {
        let ts = self.ts;
        let (mut head, mut spine) = (t, Vec::new());
        while let Tm::App(f, u) = ts.get(head) {
            spine.push(u);
            head = f;
        }
        let (true, Tm::Elim(sort, levels)) = (self.lacks_its_type(spine[0], copied), ts.get(head))
        else {
            return copied;
        };
        let d = self.of.items.data(sort.data).expect("its `elim` is open");
        let parameters = spine.iter().rev().take(d.nparams());
        let indices = (spine[1..=d.sorts[sort.sort as usize].nindices as usize].iter()).rev();
        // (the eliminator's last level is its motives')
        let its_own = 0..levels.len().saturating_sub(1);
        let levels: Vec<_> = its_own.map(|k| ts.level_arg_id(levels, k)).collect();
        let former = ts.add(Tm::DataTy(sort, ts.level_args(&levels)));
        let ty = (parameters.chain(indices)).fold(former, |f, u| ts.add(Tm::App(f, *u)));
        // (not by a type that cannot be pasted: now and then antt finds the parameter all the same, as a `module _` block's variable or a unit record)
        let unwritable = |i: &u32| {
            let position = names.len().saturating_sub(1 + *i as usize);
            (self.floor..self.given).contains(&position)
                && self.written.cannot_be_written(position - self.floor)
        };
        if free_indices(ts, ty).0.iter().any(unwritable) {
            return copied;
        }
        // (It is copied after the value and printed before it. It is not counted in the size cap: its arguments were counted in `t`, where the surface's syntax does not write them.)
        let room = self.left;
        let (x, ty) = (self.fresh_like(names, "x".into()), self.go(names, ty));
        self.left = room;
        let stated = self.add(Node::The(ty, copied, x));
        self.add(Node::Parted(stated, copied))
    }

    /// Whether `copied`, the copy of `u`, is a numeral, a literal, or a constructor's value with a parameter of which its text tells nothing. Levels count only if there is no parameter.
    fn lacks_its_type(&self, u: TmId, copied: NodeId) -> bool {
        let ts = self.ts;
        let (c, args, fields) = match (ts.get(u), &self.nodes[copied.0 as usize]) {
            (_, Node::Lit(_) | Node::Numeral(..)) => return true,
            (Tm::Con(c, args), Node::Con(_, fields)) if args.len() == fields.len() => {
                (c, args, fields)
            }
            _ => return false,
        };
        let Some(d) = self.of.items.data(c.data) else {
            return false;
        };
        let (con, n) = (d.con(c), d.nparams());
        let tells = |k: &usize| !self.tells_nothing(ts.arg(args, *k), fields[*k]);
        let telling: Vec<usize> = (0..args.len()).filter(tells).collect();
        let by_a_field = |p: usize, k: usize| {
            con.kinds[k] != antt_terms::data::FieldKind::Ext
                || occurs(ts, ts.field(con.fields, k).1, (n + k - 1 - p) as u32)
        };
        let by_a_parameter = |p, q| occurs(ts, ts.field(d.params, q).1, (q - 1 - p) as u32);
        let told = |p: usize| {
            telling.iter().any(|k| by_a_field(p, *k)) || (p + 1..n).any(|q| by_a_parameter(p, q))
        };
        !(0..n).all(told) || (n == 0 && d.level_params > 0 && telling.is_empty())
    }

    /// Whether `copied`, the copy of `u`, tells nothing of the type against which it is read: it is made of numerals, literals, records, and constructors of types that have parameters and no
    /// index; or it is left out.
    fn tells_nothing(&self, u: TmId, copied: NodeId) -> bool {
        let (ts, mut todo) = (self.ts, vec![(u, copied)]);
        let open = |c: ConRef| {
            (self.of.items.data(c.data))
                .is_some_and(|d| d.nparams() > 0 && d.sorts[d.con(c).sort as usize].nindices == 0)
        };
        while let Some((u, copied)) = todo.pop() {
            match (ts.get(u), &self.nodes[copied.0 as usize]) {
                (_, Node::Lit(_) | Node::Numeral(..) | Node::Implicit(_, _, true)) => {}
                (_, Node::Implicit(_, copied, false)) => todo.push((u, *copied)),
                (Tm::Rec(its), Node::Rec(fields)) if its.len() == fields.len() => {
                    todo.extend((0..its.len()).map(|k| (ts.field(its, k).1, fields[k].1)));
                }
                (Tm::Con(c, args), Node::Con(_, fields))
                    if args.len() == fields.len() && open(c) =>
                {
                    todo.extend((0..args.len()).map(|k| (ts.arg(args, k), fields[k])));
                }
                _ => return false,
            }
        }
        true
    }

    /// Whether `motive` is `λ x₁ … xₙ. Prim.Unit {κ}`. Which `κ` is not looked at: every motive of one eliminator lands in the same universe, and antt has no
    /// cumulativity, so it is the level that antt would choose again. (No user's record has that name: antt refuses a library or a file named `Prim`.)
    fn is_the_constant_unit(&self, mut motive: TmId, n: usize) -> bool {
        for _ in 0..n {
            let Tm::Lam(_, body) = self.ts.get(motive) else {
                return false;
            };
            motive = body;
        }
        matches!(self.ts.get(motive), Tm::RecordTy(r, _)
            if self.of.items.record(r).is_some_and(|unit| &*unit.name == "Prim.Unit"))
    }

    /// The eliminator of `shape` has been copied: the names that its patterns give to dimensions which no method binds are free again.
    fn close_an_elim(names: &mut Names, shape: &crate::show::ElimShape) {
        for binder in shape.cases.iter().flat_map(|case| &case.binders) {
            if let crate::show::CaseBinder::Applied(x) = binder {
                names.unreserve_quiet(x);
            }
        }
    }

    /// [`Self::open_an_elim`]. `kept`: the names that it has taken so far.
    fn open_an_elim_keeping(
        &mut self,
        names: &mut Names,
        t: TmId,
        kept: &mut Vec<Arc<str>>,
    ) -> Option<()> {
        use crate::show::{CaseBinder, ElimCase, ElimShape};
        self.of.items_named.as_ref()?;
        let ts = self.ts;
        let (mut head, mut spine) = (t, Vec::new());
        while let Tm::App(f, u) = ts.get(head) {
            spine.push((head, u));
            head = f;
        }
        let Tm::Elim(sort, _) = ts.get(head) else {
            return None;
        };
        spine.reverse();
        let d = self.of.items.data(sort.data)?;
        let (parameters, indices) = (
            d.nparams(),
            d.sorts.get(sort.sort as usize)?.nindices as usize,
        );
        // (a motive for each sort of the block, then a method for each constructor of every sort)
        let motives = d.sorts.len();
        let needs = parameters + motives + d.cons.len() + indices + 1;
        if spine.len() < needs {
            return None;
        }
        // A method's type hangs on the parameters and the motives, and a path constructor's also on the methods before it, which are written. The
        // motives are written, and the type of the scrutinee gives the parameters. So where the text fixes every motive and that type, it fixes
        // the types of what a case binds, and the type that the case's body is checked against.
        let scrutinee = spine[needs - 1].1;
        let typed = self.of.by_place
            && self.synthesizes(names, scrutinee)
            && self.fixed_as_a_term(names, scrutinee)
            && (spine[parameters..parameters + motives].iter())
                .all(|(_, motive)| self.fixed_as_a_term(names, *motive));
        let (mut cases, mut binds) = (Vec::with_capacity(d.cons.len()), Vec::new());
        // Whether nothing is computed at the other types of the block: each one's motive is the constant `Prim.Unit`, each of their cases is `record {}`, and
        // no case of this type mentions the hypothesis of a field of another. That is what antt makes of an `elim` with one motive and this type's cases
        // alone, so that shorter form is written.
        let mut alone = motives > 1
            && (spine[parameters..parameters + motives].iter().enumerate()).all(
                |(j, (_, motive))| {
                    j == sort.sort as usize
                        || self.is_the_constant_unit(*motive, d.sorts[j].nindices as usize + 1)
                },
            );
        // (methods stand in the order of the constructors' declaration)
        for (k, con) in d.cons.iter().enumerate() {
            let c = ConRef {
                data: sort.data,
                con: k as u32,
            };
            let positions = (self.of.telescopes.as_ref()).and_then(|of| of(Referent::Con(c)));
            // (the second: which of them are hypotheses of fields of another type of the block)
            let (mut binders, mut of_another_type) = (Vec::new(), Vec::new());
            for (f, kind) in con.kinds.iter().enumerate() {
                let implicit = match positions.as_ref().and_then(|p| p.get(f)) {
                    Some(Position::Implicit { name, .. }) => Some(name.clone()),
                    _ => None,
                };
                let hidden = implicit.is_some();
                binders.push((CaseBinder::Field(implicit), hidden));
                if let antt_terms::data::FieldKind::Rec { sort: of, .. } = kind {
                    if *of != sort.sort {
                        of_another_type.push(binders.len());
                    }
                    binders.push((CaseBinder::Hypothesis(false), hidden));
                }
            }
            let fields = binders.len();
            binders.extend((0..con.dims).map(|_| (CaseBinder::Dimension, false)));
            // the method: a λ for each, of the binder's kind
            let method = spine.get(parameters + motives + k)?.1;
            let (mut body, mut at_the_dimensions) = (method, method);
            // what stands directly under each of those λs
            let mut under = Vec::with_capacity(binders.len());
            // how many of them the method binds
            let mut bound = binders.len();
            for (at, (binder, _)) in binders.iter().enumerate() {
                if at == fields {
                    at_the_dimensions = body;
                }
                body = match (binder, ts.get(body)) {
                    (CaseBinder::Dimension, Tm::ExtLam(_, b)) => b,
                    (CaseBinder::Dimension, _) => {
                        bound = at;
                        break;
                    }
                    (_, Tm::Lam(_, b)) => b,
                    // (not met: every method was η-expanded before the walk came here)
                    _ => return None,
                };
                under.push(body);
            }
            if bound > fields {
                binds.push((at_the_dimensions, bound - fields, typed));
            }
            for (binder, _) in &mut binders[bound..] {
                let x = self.fresh_in_a_pattern_like(names, "i".into());
                names.reserve_quiet(&x);
                kept.push(x.clone());
                *binder = CaseBinder::Applied(x);
            }
            // (a case that binds nothing may still begin with λs, whose types the motive gives)
            let begins_with_a_lambda = matches!(
                ts.get(method),
                Tm::Lam(..) | Tm::ILam(..) | Tm::CLam(..) | Tm::ExtLam(..)
            );
            if fields > 0 || (typed && binders.is_empty() && begins_with_a_lambda) {
                binds.push((method, fields, typed));
            }
            let n = bound;
            let mut made = Vec::with_capacity(binders.len());
            for (at, (binder, hidden)) in binders.into_iter().enumerate() {
                made.push(match binder {
                    CaseBinder::Hypothesis(_) => {
                        let used = self.free.mentions_the_nearest(ts, under[at]);
                        if used && hidden {
                            return None;
                        }
                        alone &= !used || !of_another_type.contains(&at);
                        CaseBinder::Hypothesis(used)
                    }
                    CaseBinder::Field(Some(x))
                        if x.has_no_name() && self.free.mentions_the_nearest(ts, under[at]) =>
                    {
                        return None;
                    }
                    other => other,
                });
            }
            alone &= con.sort == sort.sort
                || (n == made.len()
                    && matches!(ts.get(body), Tm::Rec(fields) if fields.is_empty()));
            cases.push(ElimCase {
                constructor: self.con(c, names),
                binders: made,
            });
        }
        // (what follows the scrutinee is applied to the `elim`)
        let alone = alone.then(|| {
            let own = |k: &usize| d.cons[*k].sort == sort.sort;
            (sort.sort as usize, (0..d.cons.len()).filter(own).collect())
        });
        let shape = ElimShape {
            parameters,
            motives,
            cases,
            indices,
            alone,
        };
        self.elims_open.push((spine[needs - 1].0, Arc::new(shape)));
        self.case_binders.extend(binds);
        Some(())
    }

    /// Whether `f u` is a metavariable's application to what a text does better without: a variable of the scope that no text can name ([`Variables::cannot_be_written`]); and, in a text
    /// that is pasted back, what is written as a λ, which has no type there, or a term that holds another blank, which nothing there decides. antt reads the whole as the blank alone.
    fn is_left_out_of_a_blanks_arguments(&mut self, names: &Names, f: TmId, u: TmId) -> bool {
        let of_a_blank = |ts: &Terms| {
            let mut head = f;
            while let Tm::App(g, _) = ts.get(head) {
                head = g;
            }
            matches!(ts.get(head), Tm::Meta(m) if m != antt_terms::quote::LEFT_OUT)
        };
        let written_as_a_lambda = || self.with_its_implicit_bound(names.len(), u).is_some();
        match self.ts.get(u) {
            // (asked first: it is seldom so, and the way down to the head is as long as the spine)
            Tm::Var(i) => {
                let unnamed = (names.len().checked_sub(1 + i.0 as usize)).is_some_and(|k| {
                    (self.floor..self.given).contains(&k)
                        && self.written.cannot_be_written(k - self.floor)
                });
                (unnamed || self.of.whole_levels_blank && written_as_a_lambda())
                    && of_a_blank(self.ts)
            }
            argument => {
                self.of.whole_levels_blank
                    && of_a_blank(self.ts)
                    && (matches!(argument, Tm::Lam(..) | Tm::ILam(..) | Tm::ExtLam(..))
                        || written_as_a_lambda()
                        || self.weigh(u).always_shown)
            }
        }
    }

    /// Whether `word`, a name of the prelude that antt writes bare, means something else under `names`: a variable, a label or a
    /// `where`-bound function is spelled so, or an item ([`Copier::knowing_what_hides_the_prelude`]). Or it is read as no name at all: it is
    /// a part of the name of an operator in scope ([`Copier::knowing_the_parts_of_operators`]), or of a variable in view that is one.
    fn is_hidden_from_the_prelude(&self, names: &Names, word: &str) -> bool {
        // (A word that the names' writer does not write bare, as the core text's writer does not write its keyword `Path`, is not one that anything hides.)
        if self.of.names.is_some_and(|write| write(word) != word) {
            return false;
        }
        // (from the floor on stand the variables; before it, names that are kept: for instance of the items which the term mentions)
        names.held_from(word, self.floor) > 0
            || (self.of.hiders.iter().chain(self.hidden)).any(|h| **h == *word)
            || (self.of.hides_the_prelude.as_ref()).is_some_and(|hides| hides(word))
            || (self.of.parts_named.as_ref()).is_some_and(|part| part(word))
            || self.is_a_part_of_a_variable(names, word)
    }

    /// The word of the node that is made next is written behind `Prim`, and that behind `package` if it is hidden too.
    fn goes_behind_prim(&mut self, names: &Names) {
        self.is_behind_prim(names, NodeId(self.nodes.len() as u32));
    }

    /// [`Self::goes_behind_prim`], of `node`.
    fn is_behind_prim(&mut self, names: &Names, node: NodeId) {
        let hidden = names.held_from("Prim", self.floor) > 0
            || (self.of.hiders.iter().chain(self.hidden)).any(|h| &**h == "Prim")
            || (self.of.hides_a_library.as_ref()).is_some_and(|hides| hides("Prim"));
        self.behind_prim.push((node, hidden));
    }

    /// A name for a binder that a case's pattern names: [`Self::fresh`]'s, but none that a pattern reads as an item where the text is shown.
    fn fresh_in_a_pattern(&self, names: &mut Names, x: Name) -> Arc<str> {
        self.fresh_in_a_pattern_like(names, self.ts.name_str(x))
    }

    /// [`Self::fresh_in_a_pattern`] for a binder that has no name yet: one like `base`.
    fn fresh_in_a_pattern_like(&self, names: &mut Names, base: Arc<str>) -> Arc<str> {
        match &self.of.items_named {
            Some(named) => self.fresh_but(names, base, &|name| named(name)),
            None => self.fresh_like(names, base),
        }
    }

    /// Of an eliminator of `shape` whose copy up to its last index is `f`: whether what the surface form leaves out, the levels, the parameters and
    /// the indices, holds nothing that is always shown ([`always_shown`]): a message's legend may speak of a metavariable there. A text that is pasted back leaves one out. (A node's
    /// subterms are made before it, so an argument's nodes are those after the application before it.)
    fn nothing_always_shown_is_left_out(&self, shape: &crate::show::ElimShape, f: NodeId) -> bool {
        // the applications, the last first, each with its argument
        let (mut chain, mut head) = (Vec::new(), f);
        while let Node::App(g, u) = &self.nodes[head.0 as usize] {
            chain.push((head, *u));
            head = *g;
        }
        chain.reverse();
        let always_shown = |node: &Node| match self.of.whole_levels_blank {
            true => matches!(node, Node::Cut),
            false => always_shown(node),
        };
        // (the motives and the methods are written)
        let written = shape.parameters..shape.parameters + shape.motives + shape.cases.len();
        let mut before = head;
        for (k, (app, u)) in chain.into_iter().enumerate() {
            let places = self.always_shown_between(before.0 as usize + 1, u.0 as usize + 1);
            if !written.contains(&k) && places.iter().any(|it| always_shown(&self.nodes[*it])) {
                return false;
            }
            before = app;
        }
        !always_shown(&self.nodes[head.0 as usize])
    }

    /// Whether the argument at the position `at` of `head` is a parameter or an index of an eliminator, or a parameter of a path constructor.
    #[inline(never)]
    fn the_type_may_tell(&self, head: TmId, at: usize) -> bool {
        match self.ts.get(head) {
            Tm::Elim(sort, _) => (self.of.items.data(sort.data)).is_some_and(|d| {
                let indices = d.elim_shared()
                    ..d.elim_shared() + d.sorts[sort.sort as usize].nindices as usize;
                at < d.nparams() || indices.contains(&at)
            }),
            Tm::PathCon(c, _) => (self.of.items.data(c.data)).is_some_and(|d| at < d.nparams()),
            _ => false,
        }
    }

    /// Of each argument of the spine `t`, an application: [`Marked`] ([`Copier::knowing_implicits`]). Empty if the head has no
    /// implicit position. A function of its own, never inlined: [`Self::go`]'s frame is paid once for each level of a term.
    #[inline(never)]
    fn implicits(&self, names: &Names, t: TmId, fixed: bool) -> std::rc::Rc<[Marked]> {
        let ts = self.ts;
        let (mut head, mut args) = (t, Vec::new());
        while let Tm::App(f, u) = ts.get(head) {
            args.push(u);
            head = f;
        }
        args.reverse();
        if let Tm::PathCon(c, _) = ts.get(head) {
            // (the kernel applies one to its type's parameters, then to its fields, then to its dimensions)
            let mut marked = self.fields_marked(names, c, &args, &Cell::new(CALLS_THAT_WAIT));
            let parameters = self.of.items.data(c.data).map_or(0, |d| d.nparams());
            marked.iter_mut().take(parameters).for_each(|it| *it = None);
            return marked.into();
        }
        match self.item_at_the_head(names.len(), head) {
            Some((item, declared, skip)) => {
                let asked = (&|_| false) as &dyn Fn(usize) -> bool;
                let asked = (asked, &Cell::new(CALLS_THAT_WAIT));
                self.implicits_of(names, (item, fixed), declared, skip, &args, asked)
            }
            None => [].into(),
        }
    }

    /// What `head` names, its declared type, and how many positions of its telescope come before the first argument of a spine. `open`: how many names it stands under.
    fn item_at_the_head(&self, open: usize, head: TmId) -> Option<(Referent, Option<TmId>, usize)> {
        Some(match self.ts.get(head) {
            Tm::Def(d, _) => (Referent::Def(d), self.of.items.def(d).map(|def| def.ty), 0),
            Tm::DataTy(s, _) => {
                let sort = (self.of.items.data(s.data)).and_then(|d| d.sorts.get(s.sort as usize));
                (Referent::Sort(s), sort.map(|it| it.formation_ty), 0)
            }
            Tm::RecordTy(r, _) => {
                let record = self.of.items.record(r);
                (Referent::Record(r), record.map(|it| it.formation_ty), 0)
            }
            Tm::Var(i) => {
                // (a local function's position is counted down from the greatest)
                let local = self.local_functions.iter().position(|it| it.0 == head);
                let position = (local.map(|k| usize::MAX - k))
                    .or_else(|| open.checked_sub(1 + i.0 as usize))?;
                (Referent::Variable(position), None, 0)
            }
            Tm::Proj(r, f) => {
                let (record, k, ty, parameters) = self.field_of(open, r, f)?;
                (Referent::Field(record, k), Some(ty), parameters + 1)
            }
            _ => return None,
        })
    }

    fn telescope_of(&self, item: Referent) -> Option<Arc<[Position]>> {
        match item {
            Referent::Variable(at) if let Some(it) = self.local_functions.get(usize::MAX - at) => {
                it.1.1.clone()
            }
            // (a variable's telescope comes from this copy's [`Variables`], and only a variable of the caller's scope has one)
            Referent::Variable(position) => (self.floor..self.given)
                .contains(&position)
                .then(|| self.written.telescope(position - self.floor))
                .flatten(),
            _ => (self.of.telescopes.as_ref()).and_then(|of| of(item)),
        }
    }

    /// `t` η-expanded once, if it is a call that stops just before a `{x}` or a `⦃x⦄`. As it is, antt would fill that argument in, and read another term. Never inlined: [`Self::go`] recurses.
    #[inline(never)]
    fn with_its_implicit_bound(&self, open: usize, t: TmId) -> Option<TmId> {
        let ts = self.ts;
        let (mut head, mut given) = (t, 0usize);
        while let Tm::App(f, _) = ts.get(head) {
            (head, given) = (f, given + 1);
        }
        // (a name that is shown alone stands for the item: a lemma that a tactic tried, say; and antt looks up no index in the line of a `tcoe`)
        if given == 0 && Some(t) == self.alone || Some(t) == self.family_of_a_tcoe {
            return None;
        }
        let (item, next) = match ts.get(head) {
            // (its telescope begins after its data type's parameters)
            Tm::PathCon(c, _) => {
                let parameters = self.of.items.data(c.data)?.nparams();
                (Referent::Con(c), given.checked_sub(parameters)?)
            }
            _ => {
                let (item, _, skip) = self.item_at_the_head(open, head)?;
                (item, skip + given)
            }
        };
        match self.telescope_of(item)?.get(next)? {
            // (a lemma that a tactic's list gives its first arguments is shown alone too, as it was written)
            Position::Implicit { name, .. } if name.instance || Some(t) != self.alone => {
                let variable = Tm::Var(antt_terms::syntax::Ix(0));
                Some(ts.add(Tm::Lam(ts.name("x"), self.under_a_new_binder(t, variable))))
            }
            _ => None,
        }
    }

    /// Whether antt reads `u` only once it knows the type that is expected of it, and waits for that: a literal, or a call that has its type from its place.
    fn waits(&self, names: Option<&Names>, u: TmId, left: &Cell<u32>) -> bool {
        match self.ts.get(u) {
            Tm::Lit(_) => true,
            Tm::Con(c, _) => {
                let data = self.of.items.data(c.data);
                data.is_some_and(|d| unary_shape(d).is_some())
                    && !self.is_shared(c)
                    && !self.states_its_type(c, u)
            }
            _ => self.wants_its_place_within(names, u, left),
        }
    }

    /// Whether `u` is shown as a call with an implicit argument that only its place can tell ([`Self::told_by_its_place`]).
    fn wants_its_place(&self, names: &Names, u: TmId) -> bool {
        self.wants_its_place_within(Some(names), u, &Cell::new(CALLS_THAT_WAIT))
    }

    /// With no `names` an eliminator cannot be read as a call, and may be such a one.
    fn wants_its_place_within(&self, names: Option<&Names>, u: TmId, left: &Cell<u32>) -> bool {
        let (mut head, mut args) = (u, Vec::new());
        while let (true, Tm::App(f, a)) = (self.of.by_place, self.ts.get(head)) {
            args.push(a);
            head = f;
        }
        args.reverse();
        let call = match self.ts.get(head) {
            _ if args.is_empty() => None,
            Tm::Def(d, _) => Some((d, args)),
            Tm::Elim(..) if names.is_none() => return true,
            Tm::Elim(..) => {
                (names.and_then(|names| self.call_meant(names, u))).and_then(|(call, _)| {
                    let here = |arg: &Option<ShownArg>| {
                        Some(arg.as_ref().filter(|arg| arg.beneath == 0)?.body)
                    };
                    Some((call.def, call.args.iter().map(here).collect::<Option<_>>()?))
                })
            }
            _ => None,
        };
        call.is_some_and(|(d, args)| self.told_by_its_place(names, (d, &args), left).is_some())
    }

    /// The implicit position of `d` that is the whole type of the call at `args`, and otherwise only of arguments that wait for it, one at least: the `A` of
    /// `if b then 1 else 0`. Where the text fixes the type that is expected of the call, that tells it.
    fn told_by_its_place(
        &self,
        names: Option<&Names>,
        (d, args): (DefId, &[TmId]),
        left: &Cell<u32>,
    ) -> Option<usize> {
        left.set(left.get().checked_sub(1)?);
        let ts = self.ts;
        let (mut types, mut rest) = (Vec::new(), self.of.items.def(d)?.ty);
        if let Tm::SubTy(a, _, _) = ts.get(rest) {
            rest = a;
        }
        while let (true, Tm::Pi(_, a, b)) = (types.len() < args.len(), ts.get(rest)) {
            types.push(a);
            rest = b;
        }
        let (true, Tm::Var(i)) = (types.len() == args.len(), ts.get(rest)) else {
            return None;
        };
        let k = args.len().checked_sub(1 + i.0 as usize)?;
        let telescope = self.of.telescopes.as_ref()?(Referent::Def(d))?;
        let mut of_it = (k + 1..args.len())
            .filter(|j| occurs(ts, types[*j], (j - k - 1) as u32))
            .peekable();
        let waits =
            |j| is_the_type_of(ts, (&telescope, &types), k, j) && self.waits(names, args[j], left);
        (matches!(telescope.get(k), Some(Position::Implicit { name, .. }) if !name.instance)
            && of_it.peek().is_some()
            && of_it.all(waits))
        .then_some(k)
    }

    /// [`Self::implicits`] of a spine whose head is `item`, of the type `declared`, and whose arguments are `args`. `skip`: how many positions
    /// of the telescope come before the first of them. `mute`: which of them are asked nothing, and so tell nothing. `left`: how many more constructors' values may be looked into.
    fn implicits_of(
        &self,
        names: &Names,
        (item, fixed): (Referent, bool),
        declared: Option<TmId>,
        skip: usize,
        args: &[TmId],
        (mute, left): (&dyn Fn(usize) -> bool, &Cell<u32>),
    ) -> std::rc::Rc<[Marked]> {
        let ts = self.ts;
        let Some(telescope) = self.telescope_of(item) else {
            return [].into();
        };
        let telescope = telescope.get(skip..).unwrap_or(&[]);
        let types = domains(ts, declared);
        let of = |j: usize| types.get(j).copied();
        // (a call's arguments were unfolded already, by [`Self::with_its_arguments_as_shown`]; a constructor's fields were not)
        let fields = matches!(item, Referent::ConOfParameters(_));
        // (a recursive call's unwritten argument is read off the patterns, unless a variable or a call forces it)
        let in_hand = matches!(item, Referent::Variable(_));
        let has_fields = |u| matches!(ts.get(u), Tm::Con(c, _) if !self.states_its_type(c, u));
        let tells = asked_once(args.len(), |j| {
            !mute(j)
                && (!fields || self.is_shown_as_it_is(names, args[j]))
                && !(in_hand && has_fields(args[j]))
                && self.tells_within(names, args[j], of(j), left)
        });
        let looked_up = |j: usize| !mute(j) && self.is_looked_up(names, args[j], of(j));
        let can_wait = |j: usize| !mute(j) && self.can_wait(names, args[j]);
        let asked: [&dyn Fn(usize) -> bool; 3] = [&tells, &can_wait, &looked_up];
        let mut marked = implicits_told(ts, telescope, &types, args.len(), asked);
        if let (true, Referent::Def(d)) = (fixed && !(0..args.len()).any(mute), item)
            && let Some(k) =
                self.told_by_its_place(Some(names), (d, args), &Cell::new(CALLS_THAT_WAIT))
            && let Some((_, told)) = &mut marked[k]
        {
            *told = true;
        }
        if let Some(reader) = self.of.reader.filter(|_| self.of.notes_sites.get()) {
            let mut spine = std::hash::DefaultHasher::new();
            (item, Vec::from_iter(args.iter().map(|u| reader.number(*u)))).hash(&mut spine);
            let spine = spine.finish();
            self.last_spine.set(spine);
            let writes = self.of.in_braces.borrow();
            for (mark, k) in marked.iter_mut().zip(0..) {
                if let Some((x, told)) = mark.as_mut().filter(|_| !mute(k as usize)) {
                    let mut site = (spine, k);
                    if x.instance {
                        site = (reader.number(args[k as usize]), AN_INSTANCE);
                        let mut head = args[k as usize];
                        while let Tm::App(f, _) = ts.get(head) {
                            head = f;
                        }
                        let head = if let Tm::Def(d, _) = ts.get(head) {
                            Some(d)
                        } else {
                            None
                        };
                        (self.instance_at.borrow_mut()).insert((spine, k), (site, head));
                    }
                    *told = match (&*writes, x.instance) {
                        (Writes(Braces::These(these), _), false) => !these.contains(&site),
                        (Writes(_, Some(these)), true) => *told || !these.contains(&site),
                        (Writes(Braces::All, _), false) => false,
                        _ => *told,
                    };
                }
            }
        }
        // (`record {}` is the one element of its type, and antt puts it in by itself)
        for (mark, u) in marked.iter_mut().zip(args) {
            if let (Some((_, told)), Tm::Rec(fields)) = (mark, ts.get(*u)) {
                *told |= fields.is_empty();
            }
        }
        written_before_a_namesake(&mut marked, &|k| ts.get(args[k]) == Tm::Prf);
        marked.into()
    }

    /// Whether `u`, at a position in `⦃ ⦄` of the declared type `a`, is left out: the look-up finds it again, or it is an instance variable that no text can name. That one is
    /// found again too, or the text is refused. A cubical subtype counts as its base. (A head that is a variable has no declared type.)
    fn is_looked_up(&self, names: &Names, mut u: TmId, a: Option<TmId>) -> bool {
        while let Tm::InS(it) | Tm::OutS(it) = self.ts.get(u) {
            u = it;
        }
        let found = |it| {
            self.written.is_found_again(&it)
                && (self.faces_on_the_scope == 0 || !self.written.faces_bear_on_instances())
                && !self.binds_an_instance_around()
        };
        let left_out = match self.ts.get(u) {
            Tm::Var(i) => (names.len().checked_sub(1 + i.0 as usize))
                .filter(|k| (self.floor..self.given).contains(k))
                .map(|k| k - self.floor)
                .is_some_and(|level| {
                    self.written.is_an_instance(level)
                        && (self.written.cannot_be_written(level)
                            || found((Vec::new(), Referent::Variable(level))))
                }),
            Tm::Def(d, _) => found((Vec::new(), Referent::Def(d))),
            Tm::App(..) => (self.calls_over_an_instance(names, u))
                .is_some_and(|it| found((Vec::new(), it.1)) && found(it)),
            _ => false,
        };
        if !left_out {
            return false;
        }
        let Some(mut a) = a else {
            return true;
        };
        let mut shorthands = 0;
        loop {
            a = match self.ts.get(a) {
                Tm::Pi(_, _, rest) | Tm::Lam(_, rest) | Tm::App(rest, _) => rest,
                Tm::SubTy(rest, ..) => rest,
                Tm::RecordTy(..) | Tm::DataTy(..) | Tm::Ext(..) => return true,
                Tm::Def(d, _) if shorthands < FIELDS_DEEP => {
                    shorthands += 1;
                    match (self.of.definitions.as_ref()).and_then(|read| read(d, Part::Body)) {
                        Some(body) => body,
                        None => return false,
                    }
                }
                _ => return false,
            };
        }
    }

    /// If `u` is a call with all its arguments, and its first instance argument is such a call again, a definition or a variable of the scope: the definitions called, the outermost first, and that last definition or variable.
    fn calls_over_an_instance(&self, names: &Names, mut u: TmId) -> Option<Found> {
        let mut calls = Vec::new();
        loop {
            let mut arguments = Vec::new();
            while let Tm::App(f, x) = self.ts.get(u) {
                arguments.push(x);
                u = f;
            }
            match (self.ts.get(u), arguments.len()) {
                (Tm::Def(d, _), 0) => return Some((calls, Referent::Def(d))),
                (Tm::Var(i), 0) => {
                    let k = names.len().checked_sub(1 + i.0 as usize)?;
                    let level = k.checked_sub(self.floor).filter(|_| k < self.given)?;
                    return Some((calls, Referent::Variable(level)));
                }
                (Tm::Def(d, _), given) => {
                    let all = self.telescope_of(Referent::Def(d))?;
                    let instance = |it: &Position| matches!(it, Position::Implicit { name, .. } if name.instance);
                    (all.len() == given).then_some(())?;
                    u = arguments[given - 1 - all.iter().position(instance)?];
                    calls.push(d);
                }
                _ => return None,
            }
        }
    }

    /// The copy of `t`, which stands under the face `phi` (or `phi = 0`), a term under `open` names. If the face names a variable of the scope, instances' types can change under it,
    /// so what a look-up finds may be another.
    #[inline(never)]
    fn under_the_face(&mut self, names: &mut Names, (phi, open): (TmId, usize), t: TmId) -> NodeId {
        // (an index past all names counts too)
        let of_the_scope = |i: &u32| open.checked_sub(1 + *i as usize) < Some(self.given);
        let counts = usize::from(free_indices(self.ts, phi).0.iter().any(of_the_scope));
        self.faces_on_the_scope += counts;
        let copy = self.go(names, t);
        self.faces_on_the_scope -= counts;
        copy
    }

    /// Whether the walk may stand under a `⦃x⦄` that the term itself binds: the look-up has one more candidate there.
    fn binds_an_instance_around(&self) -> bool {
        let cases = self.elims_open.iter().flat_map(|(_, shape)| &shape.cases);
        self.instances_bound > 0
            || cases
                .flat_map(|case| &case.binders)
                .any(|it| matches!(it, crate::show::CaseBinder::Field(Some(name)) if name.instance))
    }

    /// [`Marked`] of `args`, which are for the parameters of `c`'s type and then for its fields. The parameters' entries are placeholders and are not read. In the text of its own declaration
    /// a constructor stands in a face, which wants each implicit field given: there only a look-up leaves one out.
    fn fields_marked(
        &self,
        names: &Names,
        c: ConRef,
        args: &[TmId],
        left: &Cell<u32>,
    ) -> Vec<Marked> {
        let Some(d) = self.of.items.data(c.data) else {
            return Vec::new();
        };
        let (con, parameters) = (d.con(c), d.nparams());
        let declared = con.path.as_ref().map_or(con.ctor_ty, |it| it.fn_ty);
        let asked = (&|j| j < parameters) as &dyn Fn(usize) -> bool;
        let item = (Referent::ConOfParameters(c), false);
        let mut marked =
            (self.implicits_of(names, item, Some(declared), 0, args, (asked, left))).to_vec();
        if (self.of.declared_here.as_ref()).is_some_and(|own| own(c.data)) {
            (marked.iter_mut().flatten()).for_each(|(name, told)| *told &= name.instance);
        }
        marked
    }

    /// [`Self::fields_marked`] of a point constructor's value, which holds its `fields` alone, and the number of parameters. `Prf` holds their places.
    fn value_marked(
        &self,
        names: &Names,
        (c, fields): (ConRef, Args),
        left: &Cell<u32>,
    ) -> (Vec<Marked>, usize) {
        let parameters = self.of.items.data(c.data).map_or(0, |d| d.nparams());
        let args = [
            vec![self.ts.add(Tm::Prf); parameters],
            self.ts.arg_vec(fields),
        ]
        .concat();
        (self.fields_marked(names, c, &args, left), parameters)
    }

    /// The field `f` of the declared record `record`: its number, and its declared type, a term under the record's parameters and its
    /// earlier fields.
    fn field_in(&self, record: RecordId, f: Name) -> Option<(u32, TmId)> {
        let fields = self.of.items.record(record)?.fields;
        let k = (0..fields.len()).find(|k| self.ts.field(fields, *k).0 == f)?;
        // (The question is asked for the look that it notes: what is printed now hangs on the record's declaration.)
        _ = (self.of.telescopes.as_ref()?)(Referent::Field(record, k as u32));
        Some((k as u32, self.ts.field(fields, k).1))
    }

    /// Whether antt reads `r.g` as `r.m.g`: the declared types tell which declared record `r` is of, that record opens `m`, and has
    /// no field `g` ([`Copier::knowing_the_parents`]).
    fn is_looked_through(&self, names: &Names, r: TmId, m: Name, g: Name) -> bool {
        let looked = || {
            let through = self.of.looks_through.as_ref()?;
            let record = self.record_at(self.type_of(names, r)?)?;
            let fields = self.of.items.record(record)?.fields;
            let label = |k: usize| self.ts.field(fields, k).0;
            let at = (0..fields.len()).position(|k| label(k) == m)?;
            Some(
                through(record, at, &self.ts.name_str(g))
                    && (0..fields.len()).all(|k| label(k) != g),
            )
        };
        looked().unwrap_or(false)
    }

    /// Of `r.f`, where the declared types tell which declared record `r` is of ([`Self::type_of`]): that record; the field's number in it; the
    /// field's declared type; and how many parameters the record has.
    fn field_of(&self, open: usize, r: TmId, f: Name) -> Option<(RecordId, u32, TmId, usize)> {
        let record = self.record_at(self.type_under(open, r)?)?;
        let (k, ty) = self.field_in(record, f)?;
        Some((record, k, ty, self.of.items.record(record)?.nparams()))
    }

    /// How antt reads the value of the field `f` in `literal`, a record literal or a tuple of the type `ty`: by the field's own telescope, for a declared
    /// record. For a record type written out in place, such as a tuple's: by no telescope, only against the field's type.
    fn field_read_by(
        &self,
        names: &Names,
        ty: Known,
        literal: Fields,
        f: Name,
    ) -> Option<Box<ReadBy>> {
        let ts = self.ts;
        let earlier = |g: Name| {
            let mut fields = (0..literal.len()).map(|i| ts.field(literal, i));
            fields
                .find(|(h, _)| *h == g)
                .map(|(_, v)| self.met(names, v))
        };
        let (ty, of) = self.field_at(ty, f, &earlier)?;
        let Some((record, k)) = of else {
            return Some(ReadBy::against(ty));
        };
        let positions = (self.of.telescopes.as_ref()?)(Referent::Field(record, k));
        Some(Box::new(ReadBy {
            positions: positions.unwrap_or_else(|| [].into()),
            // (the telescope is that of the projection function `R.f`, which takes the record's parameters and the record first)
            at: self.of.items.record(record)?.nparams() + 1,
            ty: Some(ty),
        }))
    }

    /// `t` η-expanded once, if it stands at an implicit position of `by` and is no λ. antt binds a variable there whatever the text has, and
    /// holds the text against the codomain: so `t` as it is would be read at the wrong type. `None` also where the declared type is not known
    /// that far. (The new binder is a plain λ: antt admits no declaration with an implicit dimension, cofibration or proof of a face.)
    fn bound_where_antt_binds(&self, by: &ReadBy, t: TmId) -> Option<TmId> {
        let ts = self.ts;
        if self.has_a_hypothesis_before_an_implicit_position(by, t) {
            // (each face of the system has the hypothesis as it reads there, so `⊤` stands for it in front of them all)
            let body = self.under_a_new_binder(t, Tm::Prf);
            return Some(ts.add(Tm::LamP(ts.add(Tm::CofTop), body)));
        }
        by.implicit()?;
        // (a binder's annotation that is kept is no part of the text's body: the λ, if there is one, stands under it)
        if self.annotates == Some(t)
            || matches!(
                ts.get(t),
                Tm::Lam(..) | Tm::ILam(..) | Tm::CLam(..) | Tm::LamP(..)
            )
        {
            return None;
        }
        let Shape::Pi(x, _, _) = self.shape(by.ty?)? else {
            return None;
        };
        let variable = Tm::Var(antt_terms::syntax::Ix(0));
        Some(ts.add(Tm::Lam(x, self.under_a_new_binder(t, variable))))
    }

    /// Whether `t` is a system in whose faces only hypotheses `[φ]`, one or more, stand before an implicit position of `by`. No text writes their binders, and behind a single one antt binds
    /// that position in front of the system.
    fn has_a_hypothesis_before_an_implicit_position(&self, by: &ReadBy, t: TmId) -> bool {
        let ts = self.ts;
        let mut todo = vec![(t, by.at)];
        while let Some((part, at)) = todo.pop() {
            match ts.get(part) {
                Tm::Sys(run) => todo.extend(ts.arg_vec(run).chunks(2).map(|it| (it[1], at))),
                Tm::LamP(_, body) if part != t => todo.push((body, at + 1)),
                _ if matches!(by.positions.get(at), Some(Position::Implicit { .. })) => {
                    return at > by.at;
                }
                _ => {}
            }
        }
        false
    }

    /// `t` under one binder more, applied to `bound`, which stands for what that binds. antt reads no system that is applied, so the application goes into the faces.
    fn under_a_new_binder(&self, t: TmId, bound: Tm) -> TmId {
        if self.of.stack.exhausted() {
            stack_exhausted(self.of.stack);
        }
        let ts = self.ts;
        match ts.get(t) {
            Tm::Lam(_, body) | Tm::LamP(_, body) => body,
            Tm::Sys(run) => {
                let face = |it: &[TmId]| {
                    let value = self.under_a_new_binder(it[1], bound);
                    [self.under_more_binders(it[0], 1), value]
                };
                let faces: Vec<TmId> = ts.arg_vec(run).chunks(2).flat_map(face).collect();
                ts.add(Tm::Sys(ts.args(&faces)))
            }
            _ => ts.add(Tm::App(self.under_more_binders(t, 1), ts.add(bound))),
        }
    }

    /// `t` as it stands under `by` more binders, none of which it mentions. The answer shares what `t` shares, and the work is linear in `t` as a graph: a term that is
    /// shown may be far larger as a tree, and `Terms::shift` walks the tree.
    fn under_more_binders(&self, t: TmId, by: u32) -> TmId {
        let moved: Result<TmId, std::convert::Infallible> = (self.ts)
            .rebuild_free_vars(t, &mut |ts, _, i, under| {
                Ok(ts.add(Tm::Var(antt_terms::syntax::Ix(i + by + under))))
            });
        let Ok(moved) = moved;
        moved
    }

    /// `t` η-expanded, if it is an eliminator with nothing to eliminate: `λ x. elim … x`, with whatever else it is not applied to bound before `x`. The surface
    /// language has no text for an eliminator that eliminates nothing, and an `elim [ … ]` in a text is read as this λ. An eliminator at its parameters, motives and methods is
    /// what a function that recurses two constructors down hands to `Y.rec_below` (matches §11.7), and what a call of `Y.below` unfolds to. One that lacks
    /// more comes from core text or a Rust caller. Never inlined: [`Self::go`] recurses.
    #[inline(never)]
    fn with_what_it_eliminates_bound(&self, t: TmId) -> Option<TmId> {
        let ts = self.ts;
        let (mut head, mut given) = (t, 0);
        while let Tm::App(f, _) = ts.get(head) {
            (head, given) = (f, given + 1);
        }
        let Tm::Elim(sort, _) = ts.get(head) else {
            return None;
        };
        let d = self.of.items.data(sort.data)?;
        let indices = d.sorts.get(sort.sort as usize)?.nindices as usize;
        // (the parameters, a motive for each sort of the block, a method for each constructor of every sort, the indices, and what is eliminated)
        let needs = d.nparams() + d.sorts.len() + d.cons.len() + indices + 1;
        let missing =
            u32::try_from(needs.checked_sub(given).filter(|missing| *missing > 0)?).ok()?;
        let mut long = self.under_more_binders(t, missing);
        for k in (0..missing).rev() {
            long = ts.add(Tm::App(long, ts.add(Tm::Var(antt_terms::syntax::Ix(k)))));
        }
        let x = ts.name("x");
        for _ in 0..missing {
            long = ts.add(Tm::Lam(x, long));
        }
        Some(long)
    }

    /// `let x : T = e in (elim x as M [ … ]) ū` as `(elim e as M [ … ]) ū`: what is eliminated put back in its place. That `let` is what antt makes of an `elim e [ … ]` with no motive
    /// (matches §12.3), and nobody wrote it. Only where `x` stands nowhere else, so that nothing is copied twice; and where antt synthesizes the type of `e` and the text of `e` fixes
    /// it ([`Self::synthesizes`]), so that the shorter text is read without `T`. That is asked of `e` as it is shown, which is what is put in place: the term that [`Self::go`] would copy for
    /// `e`. Under the `let` antt checks `e` against `T`, so what a name stands for there may be a `let` or a numeral; in the eliminator's place antt must synthesize a type. The two
    /// convert. Never inlined: [`Self::go`] recurses.
    #[inline(never)]
    fn with_what_it_eliminates_in_place(&mut self, names: &Names, t: TmId) -> Option<TmId> {
        let ts = self.ts;
        let Tm::Let(_, _, e, body) = ts.get(t) else {
            return None;
        };
        let (mut head, mut args) = (body, Vec::new());
        while let Tm::App(f, u) = ts.get(head) {
            args.push(u);
            head = f;
        }
        let Tm::Elim(sort, _) = ts.get(head) else {
            return None;
        };
        args.reverse();
        let d = self.of.items.data(sort.data)?;
        let indices = d.sorts.get(sort.sort as usize)?.nindices as usize;
        // (the parameters, a motive for each sort of the block, a method for each constructor of every sort, the indices; then what is eliminated)
        let place = d.nparams() + d.sorts.len() + d.cons.len() + indices;
        let x = Tm::Var(antt_terms::syntax::Ix(0));
        if ts.get(*args.get(place)?) != x
            || (args.iter().enumerate()).any(|(k, u)| k != place && occurs(ts, *u, 0))
        {
            return None;
        }
        // (an unfolding that leads to nothing here is not made, and costs nothing: the `let`'s value is asked about in its own turn)
        let left = self.unfoldings_left;
        // (as [`Self::as_shown`], and after each unfolding a twin's body is folded, as in [`Self::go`])
        let mut e = e;
        let at = Some((names, 0));
        while let Some(meant) = (self.meant(at, e, false)).or_else(|| self.component_meant(e)) {
            e = self.in_place_of(names, meant);
        }
        if !self.synthesizes(names, e) {
            self.unfoldings_left = left;
            return None;
        }
        // (out from under the `let`'s binder, which none of them mentions)
        let out = |u: TmId| {
            let moved: Result<TmId, std::convert::Infallible> = ts
                .rebuild_free_vars(u, &mut |ts, _, i, under| {
                    Ok(ts.add(Tm::Var(antt_terms::syntax::Ix(i - 1 + under))))
                });
            let Ok(moved) = moved;
            moved
        };
        let mut plain = head;
        for (k, u) in args.into_iter().enumerate() {
            let u = if k == place { e } else { out(u) };
            plain = ts.add(Tm::App(plain, u));
        }
        Some(plain)
    }

    /// `t`, an application of an eliminator, with each method η-expanded that is no λ over all its constructor's fields and their hypotheses: `λ n. m` becomes `λ n x. m x`.
    /// `None` if there is none. A case's pattern names them all, so the surface language has no text for the shorter method. antt makes one where clauses match on a
    /// constructor whose field is an index of its type: the field is taken apart first, by an eliminator that is a function of the later fields. It makes another where it
    /// makes a definition of a case: the method is then that definition's bare name, `w2.0`. A new binder is named as that definition's own λ is ([`Self::named_as_its_definition_names_them`]);
    /// failing that it has the field's declared name, and a hypothesis `h`. A path constructor's dimensions are left to [`Self::open_an_elim`]. Never inlined: [`Self::go`] recurses.
    #[inline(never)]
    fn with_what_its_cases_name_bound(&self, t: TmId) -> Option<TmId> {
        let ts = self.ts;
        let (mut head, mut args) = (t, Vec::new());
        while let Tm::App(f, u) = ts.get(head) {
            args.push(u);
            head = f;
        }
        let Tm::Elim(sort, _) = ts.get(head) else {
            return None;
        };
        args.reverse();
        let d = self.of.items.data(sort.data)?;
        let mut another = false;
        // (the methods follow the parameters and a motive for each sort, in the order of the constructors' declaration)
        let methods = args.iter_mut().skip(d.nparams() + d.sorts.len());
        for (con, method) in d.cons.iter().zip(methods) {
            let mut named = Vec::with_capacity(2 * con.kinds.len());
            for (f, kind) in con.kinds.iter().enumerate() {
                named.push(ts.field(con.fields, f).0);
                if let antt_terms::data::FieldKind::Rec { .. } = kind {
                    named.push(ts.name("h"));
                }
            }
            let (mut bound, mut rest) = (0, *method);
            while bound < named.len()
                && let Tm::Lam(x, under) = ts.get(rest)
            {
                named[bound] = x;
                (bound, rest) = (bound + 1, under);
            }
            let missing = (named.len() - bound) as u32;
            if missing == 0 {
                continue;
            }
            another = true;
            self.named_as_its_definition_names_them(rest, &mut named[bound..]);
            let mut long = self.under_more_binders(rest, missing);
            for k in (0..missing).rev() {
                long = ts.add(Tm::App(long, ts.add(Tm::Var(antt_terms::syntax::Ix(k)))));
            }
            *method = (named.into_iter().rev()).fold(long, |body, x| ts.add(Tm::Lam(x, body)));
        }
        another.then(|| args.into_iter().fold(head, |f, u| ts.add(Tm::App(f, u))))
    }

    /// `short` is a method, or what is left of one beneath its λs, that is about to be η-expanded, and `names` are for the new binders. Where `short` is a definition, bare or at arguments, whose
    /// body can be read and goes on with λs after those that the arguments take, each new binder is named as its λ is: `e1 (y → hy) ↦ evenE.@3 y hy`, `evenE.@3` being `λ y hy. hy`. So a case
    /// shows the names that the author gave, and none that is made up here. A name stays as it was where the definition is another module's, where the body cannot be read (an abstract
    /// definition), where the λs run out, and where a λ is named `_`. The names are only a start: each is still kept apart from what is in scope, and from what a pattern would read as an item. Whoever answers
    /// [`Copier::reading_definitions`]'s question notes the look at the body.
    fn named_as_its_definition_names_them(&self, short: TmId, names: &mut [Name]) {
        let ts = self.ts;
        let (mut head, mut given) = (short, 0);
        while let Tm::App(f, _) = ts.get(head) {
            (head, given) = (f, given + 1);
        }
        let Tm::Def(d, _) = ts.get(head) else {
            return;
        };
        // (the reader's own module's alone: so no print comes to hang on the body of another module's definition)
        let home = &self.of.home.prefix;
        if home.is_empty() || !(self.of.items.def(d)).is_some_and(|d| d.name.starts_with(&**home)) {
            return;
        }
        let Some(mut body) = (self.of.definitions.as_ref()).and_then(|read| read(d, Part::Body))
        else {
            return;
        };
        for _ in 0..given {
            let Tm::Lam(_, under) = ts.get(body) else {
                return;
            };
            body = under;
        }
        for name in names {
            let Tm::Lam(x, under) = ts.get(body) else {
                return;
            };
            if &*ts.name_str(x) != "_" {
                *name = x;
            }
            body = under;
        }
    }

    /// [`ReadBy::against`] the type `ty`, a term that stands under `names`, in the text beside what is held against it.
    fn against_the_type(&self, names: &Names, ty: TmId) -> Box<ReadBy> {
        ReadBy::against(Known::Whole(self.met(names, ty)))
    }

    /// The binder that is opened next, at `position`, is of the type `ty` ([`Self::types`]).
    fn note_its_type(&mut self, position: usize, ty: Known) {
        self.types.push((position, ty));
        self.types_moved += 1;
    }

    /// [`Self::note_its_type`] for a binder that shows its type, `a`.
    fn note_the_type_that_it_shows(&mut self, position: usize, a: TmId) {
        self.note_its_type(position, Known::Whole(Closed(a, self.met_under(position))));
    }

    /// [`Self::note_its_type`] for a `let`: the type that it shows, or that of its `value` if the text leaves the type to antt. Never inlined, as [`Self::meant`].
    #[inline(never)]
    fn note_the_type_of_a_let(&mut self, names: &Names, shown: TmId, value: Option<TmId>) {
        match value.and_then(|it| self.type_of(names, it)) {
            Some(ty) => self.note_its_type(names.len(), ty),
            None => self.note_the_type_that_it_shows(names.len(), shown),
        }
    }

    /// The binders from `position` on are closed.
    fn forget_the_types_from(&mut self, position: usize) {
        while (self.types.last()).is_some_and(|(at, _)| *at >= position) {
            self.types.pop();
            self.types_moved += 1;
        }
    }

    /// Whether the name at `position` says which variable it is, and of what type: [`Self::synthesizes`].
    fn says_which(&self, names: &Names, position: usize) -> bool {
        match position >= self.given {
            true => self.typed.binary_search(&position).is_ok() && &*names[position] != "_",
            false => (position.checked_sub(self.floor))
                .is_some_and(|level| self.written.written(level, &names[position])),
        }
    }

    /// The variable whose node is the next that is made does not say which it is.
    fn note_vague(&mut self, place: Option<usize>, untyped: bool) {
        self.vague.push(Vague {
            node: self.nodes.len(),
            place,
            untyped,
            written: true,
        });
    }

    /// [`crate::show::Syntax::Surface`] does not write the nodes from `first` to the last that was made: an implicit argument that is left
    /// out.
    fn not_written(&mut self, first: usize) {
        let from = self.vague.partition_point(|v| v.node < first);
        self.vague[from..]
            .iter_mut()
            .for_each(|v| v.written = false);
    }

    /// [`Self::not_written`] of the nodes from `first` up to `end`, which is not among them.
    fn not_written_between(&mut self, first: usize, end: usize) {
        let from = self.vague.partition_point(|v| v.node < first);
        (self.vague[from..].iter_mut())
            .take_while(|v| v.node < end)
            .for_each(|v| v.written = false);
    }

    /// Whether the nodes from `first` on, an implicit argument that was just copied, write a variable for which the text has no name
    /// ([`Copier::whose_hints_are_the_names_of_a_texts_binders`]).
    fn writes_what_the_text_hides(&self, first: usize) -> bool {
        let hidden = |position: usize| {
            (self.floor..self.given).contains(&position)
                && self.written.cannot_be_written(position - self.floor)
        };
        // (no name of such a scope counts as the written one, so each of its variables is among the vague)
        let from = self.vague.partition_point(|v| v.node < first);
        self.of.hints_are_a_texts
            && !self.of.what_the_text_hides_is_written
            && (self.vague[from..].iter()).any(|v| v.written && v.place.is_some_and(hidden))
    }

    /// The node that is made next is an application to `u`, which was just copied. If `u` is a face's proof, it is not written.
    /// That is asked of the COPY, as [`Self::note_an_operator`] asks it: in a capped copy a cut may stand where
    /// the proof stood, and the two must count the written arguments alike.
    fn a_proof_is_not_written(&mut self, u: NodeId) {
        if matches!(self.nodes[u.0 as usize], Node::Prf) {
            self.the_next_node_is_quiet();
        }
    }

    /// Marks the literal `fs` of the type `ty`, whose node is the next that is made, if it can be written `record r { f = e }`. `fields`: what was copied of it.
    #[inline(never)]
    fn note_an_update(
        &mut self,
        names: &Names,
        ty: Known,
        fs: Fields,
        fields: &[(Arc<str>, NodeId)],
    ) {
        let Some((k, base)) = crate::show::built_from(&self.nodes, fields) else {
            return;
        };
        // (`r` has no text of its own if the field is written by an opened name, or if `r`'s label is left out, as in `x.f` for `x.p.f`)
        let mut later = (self.quiet.iter().rev()).take_while(|id| **id >= base);
        if let Tm::Proj(r, _) = self.ts.get(self.ts.field(fs, k).1)
            && (self.opened.binary_search_by_key(&fields[k].1, |it| it.0)).is_err()
            && later.all(|id| *id != base)
            && (self.type_of(names, r)).is_some_and(|its| self.one_record_type(ty, its))
        {
            self.the_next_node_is_quiet();
        }
    }

    /// Whether `body`, which was made last, prints as a system that belongs to a later face. (antt binds a `{_ : A}` that comes first in front of a system, and reads
    /// `[ ]` under the faces with which the type begins. The marks of the nodes on the way were pushed last, so they are in order.)
    fn is_a_system_under_a_face(&self, body: NodeId) -> bool {
        let mut marks = self.quiet.iter().rev().peekable();
        let mut quiet = |id| {
            while marks.next_if(|it| **it > id).is_some() {}
            marks.peek() == Some(&&id)
        };
        let (mut at, mut under, mut past, mut behind) = (body, false, false, false);
        loop {
            (at, under, past, behind) = match self.nodes[at.0 as usize] {
                Node::LamP(_, it) if quiet(at) => (it, true, past, past),
                Node::InS(it) => (it, under, true, behind),
                Node::Lam(_, it) if at != body && quiet(at) => (it, under, true, behind),
                Node::Sys(ref rows) => return behind || under && !rows.is_empty(),
                ref other => return matches!(other, Node::LamP(..)),
            };
        }
    }

    /// The node that is made next is one of which [`crate::show::Syntax::Surface`] leaves something out (`show::Term`'s `quiet`).
    fn the_next_node_is_quiet(&mut self) {
        self.quiet.push(NodeId(self.nodes.len() as u32));
    }

    /// Of a part of the term that was just copied, the nodes `first..=last`, under `names`: whether the text fixes each variable that is
    /// free in it, and that variable's type. A variable that is written must say which it is ([`Self::says_which`]). One that stands
    /// only in what is not written (the whole part, if it is not `printed`; [`Self::not_written`]) has no name that is read: the rest
    /// of the text fixes what is not written, and a variable of the scope has its type from the context. A binder of the text
    /// itself must show its type either way: a λ's has it from where the λ stands.
    fn plain(&self, names: &Names, first: usize, last: usize, printed: bool) -> bool {
        let from = self.vague.partition_point(|v| v.node < first);
        !(self.vague[from..].iter())
            .take_while(|v| v.node <= last)
            // (a variable that the part itself binds is typed by the head that its binder is an argument of)
            .filter(|v| v.place.is_none_or(|place| place < names.len()))
            .any(|v| v.untyped || (printed && v.written))
    }

    /// Whether the text fixes `u`, a term that is not copied yet: no metavariable stands in it, a level's neither (what [`always_shown`] asks of a
    /// copy), and each variable that is free in it says which it is ([`Self::says_which`]).
    fn fixed_as_a_term(&self, names: &Names, u: TmId) -> bool {
        let open = |ls: LevelArgs| self.levels(ls).iter().any(|l| l.contains('?'));
        let always_shown = |tm: Tm| match tm {
            Tm::Meta(_) => true,
            Tm::Type(l) => self.level(&self.ts.get_level(l)).contains('?'),
            Tm::Def(_, ls)
            | Tm::PathCon(_, ls)
            | Tm::DataTy(_, ls)
            | Tm::RecordTy(_, ls)
            | Tm::Elim(_, ls) => open(ls),
            _ => false,
        };
        !holds(self.ts, u, &always_shown)
            && (free_indices(self.ts, u).0.iter()).all(|i| {
                (names.len().checked_sub(1 + *i as usize))
                    .is_some_and(|position| self.says_which(names, position))
            })
    }

    /// Whether `u` is a form that antt only checks and whose parts [`Self::fixed`] bears on: a λ of any kind, a record value or tuple, or
    /// a `box`, which is written as a pair.
    fn is_only_checked(&self, u: TmId) -> bool {
        matches!(
            self.ts.get(u),
            Tm::Lam(..) | Tm::ILam(..) | Tm::CLam(..) | Tm::ExtLam(..) | Tm::Rec(..) | Tm::Box(..)
        )
    }

    /// [`Self::is_only_checked`], or [`Self::wants_its_place`].
    fn goes_by_its_place(&self, names: &Names, u: TmId) -> bool {
        self.is_only_checked(u) || self.wants_its_place(names, u)
    }

    /// Whether the text fixes all that has been copied from the node `from` on: it holds nothing that is always shown
    /// ([`always_shown`]) and is plain ([`Self::plain`]). In a copy that is not [`Copier::typing_a_lambda_by_its_place`]'s the answer is no.
    fn fixed_since(&self, names: &Names, from: usize) -> bool {
        self.of.by_place
            && (self.nodes.len().checked_sub(1)).is_none_or(|last| {
                last < from
                    || (self.none_always_shown_since(from) && self.plain(names, from, last, true))
            })
    }

    /// For `u`, an argument of `f`: the type that antt checks it against, which is the domain of the type of `f` ([`Self::type_of`]). Asked only of a form that is read
    /// by its type, or holds such a form: a λ of any kind, a record literal or a tuple, a constructor with fields or of the blocks around, an `in_s`, a `let`. By that type the records of a λ's variables
    /// are found, as those of a definition's own λs are, and the record of a literal. Its telescope is empty: only a declaration's own telescope has
    /// implicit binders. Never inlined, as [`Self::checked_where_the_text_fixes_the_type`].
    #[inline(never)]
    fn argument_read_by(&self, names: &Names, f: TmId, u: TmId) -> Option<Box<ReadBy>> {
        self.read_by_the_domain(u, || self.type_of(names, f))
    }

    /// [`Self::argument_read_by`], where `of` gives the type of the function that `u` is an argument of. It is asked only if `u` is read by its type.
    #[inline(never)]
    fn read_by_the_domain(
        &self,
        u: TmId,
        of: impl FnOnce() -> Option<Known>,
    ) -> Option<Box<ReadBy>> {
        let read_by_its_type = match self.ts.get(u) {
            Tm::Lam(..) | Tm::ILam(..) | Tm::CLam(..) | Tm::LamP(..) | Tm::ExtLam(..) => true,
            Tm::Rec(..) | Tm::InS(..) | Tm::Let(..) => true,
            Tm::Con(c, fields) => !fields.is_empty() || self.is_of_the_blocks(c),
            _ => false,
        };
        if !read_by_its_type {
            return None;
        }
        match self.shape(of()?)? {
            Shape::Pi(_, domain, _) => Some(ReadBy::against(Known::Whole(domain))),
            _ => None,
        }
    }

    /// Whether `u`, the explicit argument that is copied next, stands where the text fixes the type that it is checked against
    /// ([`Self::fixed`]). `head` is the head of its spine, and what has been copied of the spine begins at the node `from`. The
    /// head's text fixes the head's type, and the text fixes the arguments before `u`: so it fixes the type of the position. None of that
    /// rests on `u` itself. A λ tells its head no implicit argument, but that a λ over dimensions tells what its body tells, and a body that
    /// tells does not go by its place ([`Self::tells`]). A λ may tell a level ([`Self::levels_told`], (3)), but only one that the types of its
    /// binders do not need. A function of its own, never inlined: [`Self::go`]'s frame is paid once
    /// for each level of a term.
    #[inline(never)]
    fn checked_where_the_text_fixes_the_type(
        &self,
        names: &Names,
        u: TmId,
        head: TmId,
        from: usize,
    ) -> bool {
        self.goes_by_its_place(names, u)
            && self.synthesizes(names, head)
            && self.fixed_since(names, from)
    }

    /// Whether `u` is a term whose type antt synthesizes and whose text fixes that type: a variable or a global, be it applied,
    /// projected from, or (a path) applied to dimensions; a universe; an ascription; a constructor of a data type with no parameter,
    /// level parameter or index ([`Self::states_its_type`]). Of the variables: a binder on `typed`, so a
    /// term's λ's only by [`Self::fixed`] and a case's only by [`Self::open_an_elim`]; or a variable of the scope of which the caller says yes ([`Variables::written`]): one
    /// that is printed by the very name that the reader writes it by, or that the goal's record lists. The name of any other is the
    /// display's own: another text about the same context may give it to something else.
    fn synthesizes(&self, names: &Names, u: TmId) -> bool {
        self.synthesizes_under(names, 0, u)
    }

    /// [`Self::synthesizes`] of a `u` that stands under `names` and then under `dimensions` binders of dimensions.
    fn synthesizes_under(&self, names: &Names, dimensions: usize, u: TmId) -> bool {
        let ts = self.ts;
        let mut head = u;
        loop {
            head = match ts.get(head) {
                Tm::Proj(..) if dimensions == 0 && self.named_part(names, head).is_some() => {
                    return true;
                }
                Tm::App(f, _) | Tm::Proj(f, _) => f,
                // (its type is the family of the path's type at those dimensions)
                Tm::ExtApp(args) => ts.arg(args, 0),
                _ => break,
            };
        }
        match ts.get(head) {
            Tm::Var(_) if self.local_functions.iter().any(|it| it.0 == head) => true,
            // (a head that is one of those dimensions tells nothing)
            Tm::Var(i) => ((names.len() + dimensions).checked_sub(1 + i.0 as usize))
                .is_some_and(|position| position < names.len() && self.says_which(names, position)),
            Tm::Def(..) | Tm::DataTy(..) | Tm::RecordTy(..) => true,
            // (what is copied as a definition's call is read as one)
            // (under dimensions the names are not those that the call would be copied under: it is asked nothing)
            Tm::Elim(..) => {
                dimensions == 0
                    && (self.call_meant(names, u).is_some()
                        || self.local_call_meant(names, u).is_some())
            }
            // (a Π or a record type is left aside: its universe hangs on the types of what it mentions)
            Tm::Type(_) | Tm::The(..) => head == u,
            Tm::Con(c, _) => head == u && self.states_its_type(c, u),
            _ => false,
        }
    }

    /// The variable that is written for `t`, a part of a variable of the scope for which the text has no name: `m` for `x.0` under `λ (m, r). …`.
    #[inline(never)]
    fn named_part(&self, names: &Names, t: TmId) -> Option<Tm> {
        let unnamed = |l| self.floor + l < self.given && self.written.cannot_be_written(l);
        let part = as_a_part(self.ts, (t, names.len() - self.floor), unnamed)?;
        let level = self.written.let_of(&part)?;
        let at = self.floor + level;
        let named = at < self.given
            && !self.written.cannot_be_written(level)
            && self.written.written(level, &names[at]);
        named.then(|| Tm::Var(antt_terms::syntax::Ix((names.len() - 1 - at) as u32)))
    }

    /// Whether the text of `u`, which the constructor `c` heads, fixes the type of `u`: the data type has no parameter, no level parameter
    /// and no index, and no other data type has a constructor of that name, unless `c` has a path ([`Self::path_past_its_type`]). That is the case in which antt-refiner
    /// gives a constructor's application a type of its own (`con.rs`): the two tests change together. A closed number is
    /// excepted: it is copied as a numeral ([`Self::successors`]), which antt reads at the type that is expected.
    fn states_its_type(&self, c: ConRef, u: TmId) -> bool {
        let Some(d) = self.of.items.data(c.data) else {
            return false;
        };
        let indices = (d.cons.get(c.con as usize)).and_then(|con| d.sorts.get(con.sort as usize));
        // (a shared name may be written bare, and then the expected type chooses: [`Self::go`])
        if d.nparams() != 0
            || d.level_params != 0
            || indices.is_none_or(|sort| sort.nindices != 0)
            || self.is_shared(c) && self.path_past_its_type(c).is_none()
        {
            return false;
        }
        let Some((zero, suc)) = unary_shape(d) else {
            return true;
        };
        let mut under = u;
        loop {
            match self.ts.get(under) {
                Tm::Con(k, args) if k.con == suc && args.len() == 1 => under = self.ts.arg(args, 0),
                Tm::Con(k, args) => return !(k.con == zero && args.is_empty()),
                _ => return true,
            }
        }
    }

    /// Whether the text of `u`, an argument at a position of the `declared` type, fixes the type of `u`: [`Self::synthesizes`]; or `u` is a
    /// function of dimensions, `λ (i : 𝕀). b`, the declared type is a function type of as many, and `b` is such a term. antt checks a
    /// λ and synthesizes no type for it. But here the declared type says that a function of a dimension is wanted, the sort of
    /// such a binder is all its type, and antt holds the type that it synthesizes for `b` against the rest. Not a call that
    /// is to have its type from its place ([`Self::wants_its_place`]), nor a constant that is left blank ([`Self::is_left_blank`]). Or [`Self::fields_fix_its_type`].
    fn tells(&self, names: &Names, u: TmId, declared: Option<TmId>) -> bool {
        self.tells_within(names, u, declared, &Cell::new(CALLS_THAT_WAIT))
    }

    /// Whether `u` is a constructor's value whose fields tell each parameter and level of its type, as a call's arguments tell its implicit ones: `x ∷ xs`, not `[]`. A shared name counts
    /// only if `declared` names the data type. Inside the blocks that declare the type antt takes the constructor at their variables (antt-refiner's `con.rs`: the two change together).
    fn fields_fix_its_type(
        &self,
        names: &Names,
        u: TmId,
        declared: Option<TmId>,
        left: &Cell<u32>,
    ) -> bool {
        let ts = self.ts;
        let Tm::Con(c, fields) = ts.get(u) else {
            return false;
        };
        let Some(d) = self.of.items.data(c.data) else {
            return false;
        };
        let (con, head) = (d.con(c), declared.map(|ty| ts.get(spine(ts, (ty, 0)).0)));
        // ([`Self::states_its_type`] handles these)
        let plain = d.nparams() == 0 && d.level_params + d.sorts[con.sort as usize].nindices == 0;
        if plain
            || self.is_shared(c) && !matches!(head, Some(Tm::DataTy(..)))
            || self.is_of_the_blocks(c)
        {
            return false;
        }
        // (each value of a nest is asked about by those around it)
        let key = (u, names.len(), self.typed.len());
        let known = self.values_that_tell.borrow().get(&key).copied();
        if known.is_some() || left.get() == 0 {
            return known == Some(true);
        }
        left.set(left.get() - 1);
        let tells = self.fields_tell(names, (c, fields), left).is_some();
        self.values_that_tell.borrow_mut().insert(key, tells);
        tells
    }

    fn fields_tell(
        &self,
        names: &Names,
        (c, fields): (ConRef, Args),
        left: &Cell<u32>,
    ) -> Option<()> {
        let (ts, d) = (self.ts, self.of.items.data(c.data)?);
        let con = d.con(c);
        let (marked, parameters) = self.value_marked(names, (c, fields), left);
        let told = |it: &Marked| matches!(it, Some((_, true)));
        marked.get(..parameters)?.iter().all(told).then_some(())?;
        let mut levels = vec![false; d.level_params as usize];
        for (j, a) in domains(ts, Some(con.ctor_ty)).into_iter().enumerate() {
            let tells =
                |u| self.is_shown_as_it_is(names, u) && self.tells_within(names, u, Some(a), left);
            if levels.contains(&false)
                && (j < parameters
                    || marked.get(j) == Some(&None) && tells(ts.arg(fields, j - parameters)))
            {
                self.levels_in(a, &mut levels);
            }
        }
        (!levels.contains(&false)).then_some(())
    }

    /// Whether `u` is printed as itself, not as what it unfolds to ([`Self::as_shown`]).
    fn is_shown_as_it_is(&self, names: &Names, mut u: TmId) -> bool {
        let mut beneath = 0;
        while let Tm::ILam(_, b) = self.ts.get(u) {
            (u, beneath) = (b, beneath + 1);
        }
        while self.would_mean(Some((names, beneath)), u).is_none() {
            let Tm::Proj(of, _) = self.ts.get(u) else {
                return true;
            };
            u = of;
        }
        false
    }

    /// Whether antt reads `u` the same if it learns the type of its place only later. Not if the print may hold an `elim` or a record update under a binder, a constructor inside the
    /// blocks that declare its type, a call of a function that is being defined, or a name that the print unfolds; nor if `u` is too large to look through.
    fn can_wait(&self, names: &Names, u: TmId) -> bool {
        let (ts, mut todo, mut room) = (self.ts, vec![(u, 0)], ARGUMENTS_LOOKED_AT);
        // (more than what `show::built_from` writes as an update)
        let kept = |(label, v)| matches!(ts.get(v), Tm::Proj(_, f) if f == label);
        let reads_at_once = |u| match ts.get(u) {
            Tm::Rec(fs) => (0..fs.len()).filter(|k| kept(ts.field(fs, *k))).count() > 1,
            it => matches!(it, Tm::Elim(..)),
        };
        while let Some((u, beneath)) = todo.pop() {
            if room == 0
                || beneath > 0 && reads_at_once(u)
                || matches!(self.item_at_the_head(names.len() + beneath as usize, u), Some((it @ Referent::Variable(_), ..)) if self.telescope_of(it).is_some())
                || matches!(ts.get(u), Tm::Con(c, _) | Tm::PathCon(c, _) if self.is_of_the_blocks(c))
                || self.would_mean(Some((names, beneath)), u).is_some()
            {
                return false;
            }
            room -= 1;
            ts.push_children_under(u, beneath, &mut todo);
        }
        true
    }

    /// Whether `c`, at the type `ty`, is written by its whole path: inside the blocks that declare its type the bare name has their levels and parameters. Where the type is not
    /// known the bare name is taken by a print that is read again, until it writes everything, in the type's own declaration, and where nothing has other parameters; not as an argument of an item that is itself apart. (A host's text takes it there always: it reads a whole path only if that is lent.)
    #[inline(never)]
    fn is_apart_from_its_blocks(&self, ty: Option<Known>, c: ConRef) -> bool {
        let all = || {
            self.of_an_item_apart
                || match self.of.notes_sites.get() {
                    true => matches!(self.of.in_braces.borrow().0, Braces::All),
                    false => {
                        !(self.of.declared_here.as_ref()).is_some_and(|own| own(c.data))
                            && !(self.of.at_the_blocks_alone.as_ref()).is_some_and(|so| so())
                    }
                }
        };
        self.is_of_the_blocks(c)
            && (self.at_the_blocks(ty, c)).map_or_else(|| !self.of.lends && all(), |own| !own)
    }

    /// Whether `head`, below the copied spine `f`, is an item of the blocks around that is not written by its bare name.
    #[inline(never)]
    fn heads_apart(&self, names: &Names, head: TmId, mut f: NodeId) -> bool {
        while let Node::App(g, _) = self.nodes[f.0 as usize] {
            f = g;
        }
        !matches!(self.nodes[f.0 as usize], Node::Sibling(..))
            && (self.item_at_the_head(names.len(), head)).is_some_and(|it| self.of_the_blocks(it.0))
    }

    fn is_of_the_blocks(&self, c: ConRef) -> bool {
        let sort = self.of.items.data(c.data).map(|d| d.con(c).sort);
        sort.is_none_or(|sort| self.of_the_blocks(Referent::Sort(SortRef { data: c.data, sort })))
    }

    /// Whether `t` is written `_` where its place gives it a type ([`Copier::leaving_forms_blank`]). `now`: the caller writes it so.
    #[inline(never)]
    fn is_left_blank(&self, t: TmId, now: bool) -> bool {
        (self.of.leaves_forms_blank.as_ref()).is_some_and(|asked| {
            !self.of.shows_implicits
                && matches!(self.ts.get(spine(self.ts, (t, 0)).0), Tm::Def(d, _)
                    if (self.of.items.def(d)).is_some_and(|it| crate::names::names_a_form(&it.name)) && asked(d, now))
        })
    }

    fn tells_within(
        &self,
        names: &Names,
        u: TmId,
        declared: Option<TmId>,
        left: &Cell<u32>,
    ) -> bool {
        if self.fields_fix_its_type(names, u, declared, left) {
            return true;
        }
        let ts = self.ts;
        let (mut body, mut rest, mut dimensions) = (u, declared, 0);
        while let (Tm::ILam(_, b), Some(Tm::Pi(_, domain, codomain))) =
            (ts.get(body), rest.map(|ty| ts.get(ty)))
            && matches!(ts.get(domain), Tm::IType)
        {
            (body, rest, dimensions) = (b, Some(codomain), dimensions + 1);
        }
        let here = (dimensions == 0).then_some(names);
        self.synthesizes_under(names, dimensions, body)
            && !self.is_left_blank(body, false)
            && !self.wants_its_place_within(here, body, &Cell::new(CALLS_THAT_WAIT))
            // (it is written as a λ)
            && (self.with_its_implicit_bound(names.len() + dimensions, body)).is_none()
    }

    /// Whether the arguments of the spine `t`, an application, determine each level argument of its head. Only an
    /// argument tells anything that holds no metavariable, was not cut short, and mentions only variables that the text fixes, with
    /// their types: `plain` says which are such ([`Self::plain_arguments`]). Such an argument tells a level parameter in one of these
    /// ways.
    /// (1) Its position's declared type is `Type ℓ`: it is a type, and a type is at one level.
    /// (2) That type is a function type that ends in `Type ℓ`, and the argument's text fixes its type ([`Self::synthesizes`]).
    /// (3) It is such a function type, the argument is a λ with a binder for each of its domains, and every level parameter that
    /// occurs in those domains is told already, without this position. (A λ's binders have their types from where it stands:
    /// `λ X. X` is of `Type ℓ → Type ℓ` for every `ℓ`.)
    /// (4) The parameter stands BARE, as `Type ℓ` or as a level argument of a data or record type, at a rigid place of the declared
    /// type of an explicit position, and the argument's text fixes its type: those type formers are injective in their levels. A definition
    /// that unfolds everywhere is seen through ([`Self::levels_in`]).
    /// In no way is a level told from under a face, `[φ] → A`: where the face never holds, nothing under it is compared.
    /// (A record value and a constructor have their types from where they stand too: `record {lower = a}` is of
    /// `ULift {ℓ, ℓ'} α` for every `ℓ'`.)
    ///
    /// `written`: how many of the levels the head's name leaves to be written, the last ones.
    #[inline(never)]
    fn levels_told(
        &self,
        names: &Names,
        (t, written): (TmId, usize),
        marked: &[Marked],
        plain: &[bool],
    ) -> bool {
        let (ts, g) = (self.ts, self.of.items);
        let (mut head, mut args) = (t, Vec::new());
        while let Tm::App(f, u) = ts.get(head) {
            args.push(u);
            head = f;
        }
        args.reverse();
        let (declared, levels) = match ts.get(head) {
            Tm::Def(d, ls) => (g.def(d).map(|def| def.ty), ls.len()),
            Tm::DataTy(s, ls) => (
                (g.data(s.data)).and_then(|d| Some(d.sorts.get(s.sort as usize)?.formation_ty)),
                ls.len(),
            ),
            Tm::RecordTy(r, ls) => (g.record(r).map(|d| d.formation_ty), ls.len()),
            _ => return false,
        };
        let levels = (levels, levels.saturating_sub(written));
        self.levels_told_of(names, declared, levels, &args, marked, plain)
    }

    /// [`Self::levels_told`] of a spine whose head has the type `declared` and `levels` level arguments, of which its name passes the first `passed`, and whose arguments are `args`.
    fn levels_told_of(
        &self,
        names: &Names,
        declared: Option<TmId>,
        (levels, passed): (usize, usize),
        args: &[TmId],
        marked: &[Marked],
        plain: &[bool],
    ) -> bool {
        let ts = self.ts;
        let mut rest = declared.map(|ty| match ts.get(ty) {
            Tm::SubTy(a, _, _) => a,
            _ => ty,
        });
        let mut told = Vec::from_iter((0..levels).map(|k| k < passed));
        // (way 3's positions: the level at the end, and which parameters occur in the domains)
        let mut by_a_lambda: Vec<(antt_terms::level::Level, Vec<bool>)> = Vec::new();
        for (position, u) in args.iter().enumerate() {
            let Some(Tm::Pi(_, a, b)) = rest.map(|ty| ts.get(ty)) else {
                break;
            };
            rest = Some(b);
            if plain.get(position) != Some(&true) {
                continue;
            }
            let fixed = self.tells(names, *u, Some(a));
            if fixed && !matches!(marked.get(position), Some(Some(_))) {
                self.levels_in(a, &mut told);
            }
            let (mut end, mut body, mut domains) = (a, Some(*u), Vec::new());
            // (not past a face, under which the end says nothing: [`Self::levels_within`])
            while let Tm::Pi(_, domain, codomain) = ts.get(end)
                && !matches!(ts.get(domain), Tm::PrfType(_))
            {
                domains.push(domain);
                end = codomain;
                body = body.and_then(|u| match ts.get(u) {
                    Tm::Lam(_, body) => Some(body),
                    _ => None,
                });
            }
            let Tm::Type(l) = ts.get(end) else { continue };
            let l = ts.get_level(l);
            if fixed || domains.is_empty() {
                mark_bare(&l, &mut told);
            } else if body.is_some() {
                let mut occur = vec![false; levels];
                domains
                    .iter()
                    .for_each(|d| self.levels_occurring(*d, &mut occur));
                by_a_lambda.push((l, occur));
            }
        }
        // (the least fixed point: a round that tells nothing new is the last)
        loop {
            let before = told.iter().filter(|t| **t).count();
            for (l, occur) in &by_a_lambda {
                if occur
                    .iter()
                    .zip(&told)
                    .all(|(occurs, told)| !occurs || *told)
                {
                    mark_bare(l, &mut told);
                }
            }
            if told.iter().filter(|t| **t).count() == before {
                break;
            }
        }
        levels > passed && told.iter().all(|t| *t)
    }

    /// An application was just copied, all but its own node, which is the next that is made. It is a `spine`, given by its head's node and
    /// by the copy of the spine less its last argument, `args` holding that argument; or it is a `constructor`'s, `args` being its fields. It is
    /// noted as one to write in operator form, `a + b`, if all of this holds:
    /// - the head is an operator that the text writes by its bare name, and no level argument of it is written;
    /// - it can be used in operator form everywhere in the module ([`Home::operators`]), or it is a name that an `open` line or an applied `use` line brought, or a
    ///   variable or a definition of the blocks around the place, and can be so used at the place ([`Opened::operator`]);
    /// - no implicit argument is written, and the arguments that are written are as many as its places, the last among them;
    /// - no name in scope is spelled like one of its parts, or is an operator that has one of them: the surface language would read
    ///   that name as the part, or the two operators together.
    fn note_an_operator(
        &mut self,
        names: &Names,
        spine: Option<(usize, NodeId)>,
        constructor: Option<(ConRef, &Ref)>,
        args: &[NodeId],
    ) {
        // (a projection that is written by an opened name, or an operator of the blocks' own: the head is the node below every application of
        // the spine)
        let opened = spine.and_then(|(_, f)| {
            let mut head = f;
            while let Some(Node::App(g, _)) = self.nodes.get(head.0 as usize) {
                head = *g;
            }
            let at = self.opened.binary_search_by_key(&head, |(node, _)| *node);
            Some((head.0 as usize, &self.opened[at.ok()?].1))
        });
        let spine = match (opened, spine) {
            (Some((head, _)), Some((_, f))) => Some((head, f)),
            _ => spine,
        };
        let home = &self.of.home;
        let as_an_operator = |r: &Ref| match r.written {
            // (a closed operator needs no fixity)
            Spelling::Used(_, fixity) => {
                let open = |end: fn(&str, char) -> bool| end(&r.text(), crate::atoms::HOLE);
                let closed = !open(|n, c| n.starts_with(c)) && !open(|n, c| n.ends_with(c));
                // (where a part stands twice in the name, a nested use without parentheses reads as the rest of the outer one)
                let text = r.text();
                let parts = crate::atoms::atoms(&text);
                let once =
                    (parts.clone()).all(|it| parts.clone().filter(|p| *p == it).count() == 1);
                (!r.private && once && (closed || fixity.is_some()), fixity)
            }
            _ => {
                // (where the header has the operator at other levels alone, it is written by its path)
                let by_its_name = home.ways.at_levels_to(&r.name).next().is_none()
                    || matches!(&r.written, Spelling::As(name) if !name.contains('.'));
                let allowed =
                    r.past == 0 && !r.private && by_its_name && home.in_operator_form(&r.name);
                (allowed, home.fixity(&r.name))
            }
        };
        let (written, allowed, fixity) = match (
            opened,
            spine.and_then(|(head, _)| self.nodes.get(head)),
            constructor,
        ) {
            (Some((_, o)), ..) => (std::borrow::Cow::Borrowed(&*o.name), o.operator, o.fixity),
            (
                None,
                Some(Node::Def(Item::Known(r), ls) | Node::DataTy(r, ls) | Node::RecordTy(r, ls)),
                _,
            ) => {
                // (a head whose level arguments are left out was noted just now)
                let quiet = |head: usize| self.quiet.last() == Some(&NodeId(head as u32));
                let heard = !ls.is_empty() && !spine.is_some_and(|(head, _)| quiet(head));
                let (allowed, fixity) = as_an_operator(r);
                (r.text(), allowed && !heard, fixity)
            }
            (None, None, Some((c, r))) if r.text().contains(crate::atoms::HOLE) => {
                let by_lines = self.used_for(Referent::Con(c)).into_iter();
                let by_lines = by_lines.filter(|it| *it.name == *r.text());
                // (a line in an inner block may bring the name again, with another fixity)
                let (allowed, fixity) = (by_lines.map(|it| (it.operator, it.fixity)))
                    .reduce(|one, other| (one.0 && one == other, one.1))
                    .unwrap_or_else(|| as_an_operator(r));
                (r.text(), allowed, fixity)
            }
            _ => return,
        };
        let written = &*written;
        let parts = crate::atoms::atoms(written);
        if written.contains('.') || !crate::atoms::alternates(written) || !allowed {
            return;
        }
        // the arguments that are written, from the last to the first
        let mut count = 0;
        let is_written = |nodes: &[Node], arg: NodeId| match nodes[arg.0 as usize] {
            Node::Implicit(_, _, told) => told.then_some(false),
            // (a face's proof is not written)
            Node::Prf => Some(false),
            _ => Some(true),
        };
        for (k, arg) in args.iter().rev().enumerate() {
            match is_written(&self.nodes, *arg) {
                Some(true) => count += 1,
                Some(false) if k > 0 => {}
                _ => return,
            }
        }
        if let Some((head, f)) = spine {
            let mut below = f.0 as usize;
            while let Some(Node::App(g, v)) = self.nodes.get(below) {
                match is_written(&self.nodes, *v) {
                    Some(true) => count += 1,
                    Some(false) => {}
                    None => return,
                }
                below = g.0 as usize;
            }
            if below != head {
                return;
            }
        }
        // (a part that would be escaped cannot be written bare)
        let bare = |part: &str| {
            self.of.names.is_none_or(|write| write(part) == part) && !home.opens_syntax(part)
        };
        // (A variable that is itself an operator, a section's parameter say, is read together with one that shares a part with it. So
        // is a function of a `where` block, which is among the names that hide an item at the place.)
        let has = |name: &str, part: &str| crate::atoms::atoms(name).any(|p| p == part);
        // (a variable that is written so is the one name of that spelling in view: [`Self::parameter_as_an_operator`])
        let is_a_variable =
            |o: &Opened| o.labels.is_empty() && matches!(o.head, OpenedHead::Variable(_));
        let itself = opened
            .filter(|(_, o)| is_a_variable(o))
            .map(|(_, o)| &*o.name);
        let shares = |part: &str| {
            // (Below the floor stand no variables, but the spellings that the term's own items keep for themselves. A name with no hole has no
            // parts; `names.contains(part)` below catches a name that equals the part.)
            names
                .holed_from(self.floor)
                .any(|name| Some(name) != itself && has(name, part))
                || (self.of.hiders.iter().chain(self.hidden)).any(|name| has(name, part))
        };
        if count != crate::atoms::holes(written)
            || parts
                .clone()
                .any(|part| !bare(part) || names.contains(part) || shares(part))
        {
            return;
        }
        let parts: Vec<Arc<str>> = parts.map(Arc::from).collect();
        let operator = crate::show::Operator::named(written, fixity);
        self.parts.extend(parts);
        self.infix.push((NodeId(self.nodes.len() as u32), operator));
    }

    /// The surface language reads a name that is spelled like a part of an operator in use as that part, or refuses it. So if the copy uses such a
    /// name anywhere, a variable's or an item's, nothing in it is written in operator form.
    fn keep_the_parts_apart(&mut self) {
        if self.infix.is_empty() {
            return;
        }
        self.parts.sort_unstable();
        self.parts.dedup();
        let is_a_part = |name: &str| self.parts.binary_search_by(|p| (**p).cmp(name)).is_ok();
        let clash = self.nodes.iter().any(|node| match node {
            Node::Var(_, r) => is_a_part(&r.name),
            Node::Def(Item::Known(r), _)
            | Node::Con(Item::Known(r), _)
            | Node::PathCon(Item::Known(r), _)
            | Node::DataTy(r, _)
            | Node::RecordTy(r, _) => is_a_part(&r.text()),
            _ => false,
        }) || self.opened.iter().any(|(_, o)| is_a_part(&o.name));
        if clash {
            self.infix.clear();
        }
    }

    /// The spine `t` was just copied: its head is the node `head`, and `f` is the copy of the spine less its last argument, whose
    /// application is the next node that is made. If the head is a path constructor that is applied to all the parameters of its data
    /// type, its name's node and those applications are noted: the surface language writes a constructor without its type's level
    /// arguments and parameters, which the type that is expected of it gives. So too where one of them holds a
    /// metavariable: antt reads no other form, and the expected type holds that metavariable as well. Not if the copy was cut short in one of them.
    fn note_a_path_constructors_parameters(&mut self, t: TmId, head: usize, f: NodeId) {
        let ts = self.ts;
        let mut below = t;
        while let Tm::App(g, _) = ts.get(below) {
            below = g;
        }
        let (Tm::PathCon(c, _), Some(Node::PathCon(..))) = (ts.get(below), self.nodes.get(head))
        else {
            return;
        };
        let Some(parameters) = self.of.items.data(c.data).map(|d| d.params.len()) else {
            return;
        };
        // the spine's applications, the innermost first once they are turned round
        let mut applications = vec![self.nodes.len()];
        let mut below = f.0 as usize;
        while let Some(Node::App(g, _)) = self.nodes.get(below) {
            applications.push(below);
            below = g.0 as usize;
        }
        applications.reverse();
        // (Inside the blocks that declare the data type, the constructor applied to the blocks' own variables is copied as one node,
        // written as its bare name ([`Node::Sibling`]); `head` is the constructor inside that node. Those variables are the first of
        // the parameters, so only the rest are left out here.)
        let (below, written, parameters) = match self.nodes.get(below) {
            Some(&Node::Sibling(written, whole)) => {
                let (mut inner, mut given) = (whole.0 as usize, 0);
                while let Some(Node::App(g, _)) = self.nodes.get(inner) {
                    (inner, given) = (g.0 as usize, given + 1);
                }
                let Some(own) = parameters.checked_sub(given) else {
                    return;
                };
                (inner, written.0 as usize, own)
            }
            _ => (below, head, parameters),
        };
        if below != head || applications.len() < parameters {
            return;
        }
        // (an application follows its argument's nodes)
        let end = applications
            .get(parameters.wrapping_sub(1))
            .map_or(head + 1, |last| *last);
        if self.nodes[head..end.min(self.nodes.len())]
            .iter()
            .any(|node| matches!(node, Node::Cut))
        {
            return;
        }
        self.quiet.push(NodeId(written as u32));
        (self.quiet).extend(applications[..parameters].iter().map(|a| NodeId(*a as u32)));
        let parameters = self.vague.partition_point(|v| v.node <= head)
            ..self.vague.partition_point(|v| v.node < end);
        self.vague[parameters]
            .iter_mut()
            .for_each(|v| v.written = false);
    }

    /// Of each argument of a spine that was just copied, first to last: whether it holds nothing that is always shown
    /// ([`always_shown`]) and is plain ([`Self::plain`]). The head is the node `head`, `f` the copy of the spine less its last argument,
    /// `last` that argument's. An argument's nodes are those between the application before it and its own last node. `None` if the
    /// copy is not of that shape.
    fn plain_arguments(
        &self,
        names: &Names,
        head: usize,
        f: NodeId,
        last: NodeId,
    ) -> Option<Vec<bool>> {
        // (from the last argument to the first: the node before the argument's first, and the argument's last)
        let (mut spans, mut below, mut end) = (Vec::new(), f, last);
        loop {
            spans.push((below.0 as usize, end.0 as usize));
            match self.nodes.get(below.0 as usize)? {
                Node::App(g, v) => (below, end) = (*g, *v),
                _ => break,
            }
        }
        (below.0 as usize == head).then(|| {
            (spans.iter().rev())
                .map(|&(before, end)| {
                    let printed = !matches!(self.nodes[end], Node::Implicit(_, _, true));
                    self.always_shown_between(before + 1, end + 1).is_empty()
                        && self.plain(names, before + 1, end, printed)
                })
                .collect()
        })
    }

    /// Marks in `occur` each level parameter that occurs anywhere in `a`.
    fn levels_occurring(&self, a: TmId, occur: &mut [bool]) {
        let ts = self.ts;
        let mut seen = |l: &antt_terms::level::Level| {
            for (p, _) in l.summands().1 {
                if let Some(o) = occur.get_mut(p.0 as usize) {
                    *o = true;
                }
            }
        };
        let mut todo = vec![a];
        while let Some(a) = todo.pop() {
            match ts.get(a) {
                Tm::Type(l) => seen(&ts.get_level(l)),
                Tm::Def(_, ls)
                | Tm::DataTy(_, ls)
                | Tm::RecordTy(_, ls)
                | Tm::Elim(_, ls)
                | Tm::PathCon(_, ls) => (0..ls.len()).for_each(|j| seen(&ts.level_arg(ls, j))),
                _ => {}
            }
            ts.each_child(a, &mut |child| todo.push(child));
        }
    }

    /// Marks in `told` each level parameter that stands bare in the type `a` at a rigid place: one that is reached through function
    /// types, the fields of record types that are written out, the arguments of data and record types, and the bodies of definitions that
    /// unfold everywhere ([`Self::levels_told`]). Not through a function type over a face, `[φ] → A`.
    fn levels_in(&self, a: TmId, told: &mut [bool]) {
        self.levels_within(a, told, FIELDS_DEEP);
    }

    /// [`Self::levels_in`], through `deep` definitions at most, one within the other.
    fn levels_within(&self, a: TmId, told: &mut [bool], deep: usize) {
        let ts = self.ts;
        let mut todo = vec![a];
        while let Some(a) = todo.pop() {
            match ts.get(a) {
                Tm::Type(l) => mark_bare(&ts.get_level(l), told),
                // (Under a face nothing is rigid: where the face never holds, `[⊥] → Type ℓ` is one type for every `ℓ`.)
                Tm::Pi(_, a, _) if matches!(ts.get(a), Tm::PrfType(_)) => {}
                Tm::Pi(_, a, b) => todo.extend([a, b]),
                Tm::RecTy(fields) => todo.extend((0..fields.len()).map(|k| ts.field(fields, k).1)),
                Tm::DataTy(_, ls) | Tm::RecordTy(_, ls) => {
                    (0..ls.len()).for_each(|j| mark_bare(&ts.level_arg(ls, j), told));
                }
                Tm::Def(d, ls) => self.levels_behind(d, ls, 0, told, deep),
                Tm::App(..) => {
                    let (mut head, mut args) = (a, Vec::new());
                    while let Tm::App(f, u) = ts.get(head) {
                        args.push(u);
                        head = f;
                    }
                    match ts.get(head) {
                        Tm::DataTy(..) | Tm::RecordTy(..) => {
                            todo.push(head);
                            todo.extend(args);
                        }
                        // (A definition may drop an argument, so nothing is looked for in its arguments. So may what a variable stands for.)
                        Tm::Def(d, ls) => self.levels_behind(d, ls, args.len(), told, deep),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    /// [`Self::levels_within`] of the definition `d` at the level arguments `ls`, applied to `given` arguments. If `d` unfolds everywhere
    /// ([`Copier::reading_definitions`], which notes the look), a level parameter of its own that stands bare at a rigid place of its body is
    /// fixed by the type that the body comes to. So the level argument that is given for it stands at a rigid place too.
    fn levels_behind(&self, d: DefId, ls: LevelArgs, given: usize, told: &mut [bool], deep: usize) {
        let ts = self.ts;
        let (Some(deeper), false) = (deep.checked_sub(1), ls.is_empty()) else {
            return;
        };
        let key = (d, given, deep);
        // (a definition may stand many times in a body, and each in the next: each is looked into once)
        if self.bare_behind.borrow().get(&key).is_none() {
            let mut own = vec![false; ls.len()];
            let mut body = (self.of.definitions.as_ref()).and_then(|read| read(d, Part::Body));
            // (The body under a λ for each argument. One with fewer λs, `S2 = Set`, is not read.)
            for _ in 0..given {
                body = body.and_then(|body| match ts.get(body) {
                    Tm::Lam(_, under) => Some(under),
                    _ => None,
                });
            }
            if let Some(body) = body {
                self.levels_within(body, &mut own, deeper);
            }
            (self.bare_behind.borrow_mut()).insert(key, own.into_boxed_slice());
        }
        let found = self.bare_behind.borrow();
        let own = found.get(&key).into_iter().flat_map(|own| own.iter());
        for (j, _) in own.enumerate().filter(|(_, bare)| **bare) {
            mark_bare(&ts.level_arg(ls, j), told);
        }
    }

    /// A use of `name` where the names from position `nearer` on are in view: how it is written there, and how many of them hide it.
    /// `alone` is how often the spelling is taken with nothing hiding it; only above that is it asked which positions hold it.
    /// `item`: what is named, if it is an item that the tables hold.
    fn reference(
        &self,
        names: &Names,
        nearer: usize,
        alone: u32,
        name: Arc<str>,
        item: Option<Referent>,
    ) -> Ref {
        // (a variable that is lent as `T.x` is read through `T`, which a label of the term's may hide)
        if item.is_none()
            && let Some((first, _)) = name.split_once('.')
            && (self.lent()).any(|o| o.head == OpenedHead::Lent && o.name == name)
        {
            return Ref {
                past: names.held_from(first, self.scope) as u32,
                name,
                private: false,
                rooted: false,
                written: Spelling::ByName,
                a_part: false,
            };
        }
        // (Whatever is spelled like a short text for an item from `nearer` on, or like the first name through which a dotted one is
        // read, is a variable of the context or a label, and hides it. So does what the copier was told of.)
        let hidden = |text: &str| {
            let otherwise = (self.of.hiders.iter().chain(self.hidden)).filter(|h| &***h == text);
            otherwise.count() + names.held_from(text, nearer)
        };
        let asked = self.asked(item, &name);
        let own = asked.own;
        let (written, past) = match Home::first_free(&asked.ways, &name, &hidden) {
            // (a host's term means something else by the own item's name, which hides it as a variable would)
            (Spelling::ByName, _) if item.is_some() && self.of.home.is_own_and_not_bare(&name) => {
                (Spelling::Whole, 1)
            }
            (Spelling::ByName, _) => {
                let past = match names.count_of(&name) > alone {
                    true => names.held_from(&name, nearer),
                    false => 0,
                };
                (Spelling::ByName, past)
            }
            settled => settled,
        };
        // (Asked last. What antt made has no name that another module could pass on.)
        // (Asked of a whole name, and of a qualifier for a module ABOVE the item's own, `A.In.x` under `use A`: what follows it goes down through
        // modules, and a `mod` line on the way may be private.)
        let asks = match &written {
            Spelling::ByName | Spelling::Whole => true,
            Spelling::Behind(_, from) => own.is_some_and(|own| own > *from),
            _ => false,
        };
        let otherwise = (item.filter(|_| asks)).and_then(|item| {
            let ask = || {
                let otherwise = self.of.out_of_reach.as_ref()?(&name)?;
                self.of.own_names.as_ref()?(item, &name)?;
                Some(otherwise)
            };
            asked.otherwise.get_or_init(ask).clone()
        });
        // (a definition that the place has under other names: [`Opened`], with no labels and no operator)
        let lent = match item {
            Some(Referent::Def(d)) => (self.lent().find(|o| o.head == OpenedHead::Def(d)))
                .filter(|o| hidden(crate::show::first_name(&o.name)) == 0),
            _ => None,
        };
        // (A name of the prelude, which is open in every file. Not a member or a name of a module below it, nor an operator, which has its own forms.)
        let of_the_prelude = || {
            let word = name.strip_prefix("Prim.").filter(|_| item.is_some())?;
            (written == Spelling::ByName
                && self.of.hides_the_prelude.is_some()
                && !word.contains(['.', crate::atoms::HOLE])
                && !self.is_hidden_from_the_prelude(names, word))
            .then_some(Spelling::From((name.len() - word.len()) as u32))
        };
        let otherwise = (lent.map(|o| Spelling::As(o.name.clone())))
            .or(otherwise)
            .or_else(of_the_prelude);
        let (written, past) = match otherwise {
            Some(otherwise) => (otherwise, 0),
            None => (written, past),
        };
        // (a library that is mounted at a path is written by that; a bare name is a variable's, a label's or a constructor's, and begins with no library)
        let placed = match &written {
            Spelling::ByName | Spelling::Whole
                if name.contains('.') && (past == 0 || written == Spelling::Whole) =>
            {
                self.of.home.mounts.written(&name)
            }
            Spelling::Through(path) => self.of.home.mounts.written(path),
            _ => "".into(),
        };
        let written = match placed {
            std::borrow::Cow::Owned(path) => Spelling::Through(path.into()),
            std::borrow::Cow::Borrowed(_) => written,
        };
        // (A whole path is read through its first segment, a library's. Whatever is spelled like that from `nearer` on hides it.)
        let path = match &written {
            Spelling::Through(path) => &**path,
            _ => &*name,
        };
        let rooted = path.split_once('.').is_some_and(|(library, _)| {
            hidden(library) > 0
                || (self.of.hides_a_library.as_ref()).is_some_and(|hides| hides(library))
        });
        let used = (item.zip(self.supposed))
            .filter(|_| past == 0 && matches!(written, Spelling::ByName | Spelling::Through(_)))
            .filter(|_| {
                let last = last_segment(path);
                (crate::atoms::atoms(last).chain([last])).all(|word| hidden(word) == 0)
            })
            // (such a constructor is written behind its type)
            .filter(|(item, _)| !matches!(item, Referent::Con(c) if self.is_shared(*c)))
            .and_then(|(item, ask)| *asked.used.get_or_init(|| ask.0(item, &name, path)));
        let written = match used {
            Some(fixity) => Spelling::Used(path.into(), fixity),
            None => written,
        };
        self.used.set(self.used.get() || used.is_some());
        let a_part =
            item.is_some() && past == 0 && self.is_read_as_a_part(names, &written.text(&name));
        let ending_in = |last: &str, path: &str| -> Arc<str> {
            format!("{}{last}", &path[..path.len() - last_segment(path).len()]).into()
        };
        let (name, written) = match (&asked.gave_way, written) {
            (Some(last), Spelling::Through(path)) => (
                ending_in(last, &name),
                Spelling::Through(ending_in(last, &path)),
            ),
            (Some(last), written) => (ending_in(last, &name), written),
            (None, written) => (name, written),
        };
        Ref {
            name,
            past: u32::try_from(past).expect("fewer than 2^32 names"),
            private: false,
            rooted,
            written,
            a_part,
        }
    }

    /// What holds of `item` wherever it stands in the term, asked once in a walk. `name` is what it is written by: a constructor may go by its type's.
    fn asked(&self, item: Option<Referent>, name: &Arc<str>) -> std::rc::Rc<Asked> {
        let kept = item.and_then(|item| self.asked.borrow().get(&item).cloned());
        if let Some(asked) = kept.filter(|asked| asked.name == *name) {
            return asked;
        }
        // (asked only where the answer can matter)
        let own = (item.zip(self.of.own_names.as_ref()))
            .filter(|_| self.of.home.ways.leads_down())
            .and_then(|(item, begins)| begins(item, name));
        let asked = std::rc::Rc::new(Asked {
            name: name.clone(),
            own,
            ways: self.of.home.ways_to(name, own),
            otherwise: Default::default(),
            gave_way: match (item, &self.of.gave_way) {
                (Some(Referent::Def(d)), Some(gave_way)) => gave_way(d),
                _ => None,
            },
            used: Default::default(),
        });
        (self.asked.borrow_mut()).extend(item.map(|item| (item, asked.clone())));
        asked
    }

    /// What the place has under names that are lent for it ([`Copier::with_names_that_are_lent`]).
    fn lent(&self) -> impl Iterator<Item = &Opened> {
        let table = self.of.opened.as_ref().filter(|_| self.of.lends);
        (table.into_iter())
            .flat_map(|(ask, answer)| answer.get_or_init(ask))
            .filter(|o| o.labels.is_empty() && !o.operator)
    }

    /// `c` by a path that is lent for it, if nothing hides that.
    #[inline(never)]
    fn by_a_lent_path(&self, names: &Names, c: ConRef) -> Option<Ref> {
        let free = |o: &&Opened| !self.is_hidden(names, crate::show::first_name(&o.name));
        let path = self
            .lent()
            .filter(free)
            .find(|o| o.head == OpenedHead::Con(c))?;
        Some(Ref {
            name: self
                .of
                .items
                .data(c.data)?
                .cons
                .get(c.con as usize)?
                .name
                .clone(),
            past: 0,
            private: false,
            rooted: false,
            a_part: false,
            written: Spelling::As(path.name.clone()),
        })
    }

    /// Notes the variable or the definition that may come to stand right before the dot of a projection from `u`, if its name is read as the value's there too.
    #[inline(never)]
    fn note_a_value_before_a_dot(&mut self, mut u: NodeId) {
        // (what stands between the two may go unwritten)
        let (r, variable) = loop {
            u = match &self.nodes[u.0 as usize] {
                Node::App(of, a)
                    if matches!(self.nodes[a.0 as usize], Node::Implicit(..) | Node::Prf) =>
                {
                    *of
                }
                Node::InS(of) | Node::OutS(of) | Node::LamP(_, of) | Node::Sibling(of, _) => *of,
                Node::Var(_, r) => break (r, true),
                Node::Def(Item::Known(r), _) => break (r, false),
                _ => {
                    if let Ok(at) = self.opened.binary_search_by_key(&u, |(id, _)| *id) {
                        self.note_what_is_lent_behind(&self.opened[at].1.name.clone());
                    }
                    return;
                }
            };
        };
        let text = r.text().into_owned();
        let marked = r.past > 0 || r.private || r.written.is_out_of_reach() || text == "_";
        let a_value = || match (text.contains('.'), &self.of.no_value) {
            // (Of the dotted names only a lent one. Whether a path goes on into a module is not known here.)
            (true, _) => {
                (self.lent()).any(|o| *o.name == *text && variable == (o.head == OpenedHead::Lent))
            }
            (false, Some(no_value)) => variable || !no_value(&text),
            (false, None) => variable,
        };
        let a_path = || {
            let at = self.of_the_context.binary_search_by_key(&u, |(id, _)| *id);
            let unwritten = |level| {
                self.written.cannot_be_written(level) || !self.written.written(level, &text)
            };
            at.is_ok_and(|at| unwritten(self.of_the_context[at].1 as usize))
                && (self.of.begins_a_path.as_ref()).is_some_and(|begins| begins(&text))
        };
        if !marked && a_value() && !a_path() {
            self.values.push(u);
            self.note_what_is_lent_behind(&text);
        }
    }

    /// Notes the names that a host has put behind `name` at the place.
    fn note_what_is_lent_behind(&mut self, name: &str) {
        let Some((ask, answer)) = &self.of.opened else {
            return;
        };
        for o in answer.get_or_init(ask) {
            let behind = (o.name.strip_prefix(name)).is_some_and(|rest| rest.starts_with('.'));
            if behind && !self.lent_behind.contains(&o.name) {
                self.lent_behind.push(o.name.clone());
            }
        }
    }

    /// Whether `text`, by which an item or a variable is written, is one bare word that is a part of the name of an operator in scope, or of a variable in view that is an
    /// operator. Not an operator's own name, which is no part, and not a dotted name, which is read as a whole.
    fn is_read_as_a_part(&self, names: &Names, text: &str) -> bool {
        !text.contains(['.', crate::atoms::HOLE])
            && ((self.of.parts_named.as_ref()).is_some_and(|part| part(text))
                || self.is_a_part_of_a_variable(names, text))
    }

    /// The node that is made next is a composition at the type `ty`. It is noted if that is a data type of the declaration for whose text the copy is shown
    /// ([`Copier::for_the_text_of_a_data_declaration`]).
    fn the_next_node_may_stand_in_a_face(&mut self, mut ty: TmId) {
        while let Tm::App(f, _) = self.ts.get(ty) {
            ty = f;
        }
        if let (Tm::DataTy(sort, _), Some(declared_here)) =
            (self.ts.get(ty), &self.of.declared_here)
            && declared_here(sort.data)
        {
            self.in_faces.push(NodeId(self.nodes.len() as u32));
        }
    }

    /// The node `id` stands where a formula has a dimension or a cofibration variable. There antt reads a name and no term: no word is a part of an operator's name, and `(x) = 0`
    /// is refused.
    fn stands_in_a_formula(&mut self, id: NodeId) -> NodeId {
        if let Node::Var(_, r) = &mut self.nodes[id.0 as usize] {
            r.a_part = false;
        }
        id
    }

    /// A use of `item`, whose name is `name`, that is no [`Node::Sibling`]. At a place inside the blocks that it was
    /// declared under, its bare name means the item at the blocks' own variables. So this use is written as a hidden
    /// name is: whole, or with `@`.
    fn item(&self, names: &Names, item: Referent, name: Arc<str>) -> Ref {
        if self.unwritable(item, &name) {
            return Self::marked(name);
        }
        let mut r = self.reference(names, self.floor, 1, name, Some(item));
        self.meant_apart_from_the_blocks(&mut r, item);
        r
    }

    /// [`Self::item`] at `levels`, by a name that passes the first of them if the header has one ([`crate::show::Ways::and_at_levels`]); and how many it passes.
    fn item_at(
        &self,
        names: &Names,
        (item, levels): (Referent, &[antt_terms::level::Level]),
        name: Arc<str>,
    ) -> (Ref, usize) {
        let r = self.item(names, item, name);
        // (a name that a line brings by itself goes before one behind a qualifier)
        let bare = r.past == 0 && matches!(&r.written, Spelling::As(it) if !it.contains('.'));
        let applied = self.brought_at(names, &r.name, levels);
        match applied.filter(|it| !(bare && it.0.text.contains('.'))) {
            Some((start, passes)) => {
                let written = Spelling::As(start.text.clone());
                let a_part = self.is_read_as_a_part(names, &start.text);
                let (past, private, rooted) = (0, false, false);
                let r = Ref {
                    name: r.name,
                    past,
                    private,
                    rooted,
                    written,
                    a_part,
                };
                (r, passes.levels().len())
            }
            None if r.written.is_out_of_reach() => self.by_what_applies(names, r, item, levels),
            None => self.by_a_line_that_is_supposed(r, item, levels),
        }
    }

    /// `r`, which is out of reach, by a path that passes the first of `levels` to `item`, or by the name that a line would bring; and how many it passes.
    fn by_what_applies(
        &self,
        names: &Names,
        r: Ref,
        item: Referent,
        levels: &[antt_terms::level::Level],
    ) -> (Ref, usize) {
        let Spelling::OutOfReach(ways) = &r.written else {
            return (r, 0);
        };
        let own = (self.of.own_names.as_ref()).and_then(|begins| begins(item, &r.name));
        let own = own.map_or("", |own| &r.name[own as usize..]);
        let member = &own[crate::show::first_name(own).len()..];
        let by = |way: &Applying| {
            let (given, passed) = way.given_for(levels)?;
            if given.is_empty() {
                let path = format!("{}{member}", way.path());
                return Some((self.through(names, r.clone(), &path), passed));
            }
            let last = last_segment(&way.rest);
            let mut words = crate::atoms::atoms(last).chain([last]);
            (!words.any(|word| self.is_hidden(names, word))).then_some(())?;
            let at = AtLevels {
                levels: &Vec::from_iter(given.levels().iter().flatten().cloned()),
                shown: &|l| self.level(l),
                always_written: &|| true,
            };
            let fixity = self.supposed?.2(item, &r.name, way, at)?;
            self.used.set(true);
            let written = match member {
                "" => Spelling::Used(way.path().into(), fixity),
                _ => Spelling::As(format!("{last}{member}").into()),
            };
            let a_part = self.is_read_as_a_part(names, &written.text(&r.name));
            let r = Ref {
                written,
                a_part,
                ..r.clone()
            };
            Some((r, passed))
        };
        ways.iter().find_map(by).unwrap_or((r.clone(), 0))
    }

    /// `r` by `path`, which begins at a library.
    fn through(&self, names: &Names, r: Ref, path: &str) -> Ref {
        let path = self.of.home.mounts.written(path);
        let library = crate::show::first_name(&path);
        let hides = self.of.hides_a_library.as_ref();
        Ref {
            rooted: self.is_hidden(names, library) || hides.is_some_and(|hides| hides(library)),
            written: Spelling::Through(path.into()),
            ..r
        }
    }

    /// Whether a variable, a label or what the copier was told of is spelled `text`.
    fn is_hidden(&self, names: &Names, text: &str) -> bool {
        (self.of.hiders.iter().chain(self.hidden)).any(|h| **h == *text)
            || names.held_from(text, self.floor) > 0
    }

    /// The best name of the header's that passes the first of `levels` to the item `name`, and that nothing hides.
    fn brought_at(
        &self,
        names: &Names,
        name: &str,
        levels: &[antt_terms::level::Level],
    ) -> Option<&(crate::show::Start, crate::show::Passes)> {
        let hidden = |text: &str| self.is_hidden(names, text);
        let fits = |(start, passes): &&(crate::show::Start, crate::show::Passes)| {
            let (given, passes) = (passes.all_given(), passes.levels());
            given
                && passes.len() <= levels.len()
                && (passes.iter().zip(levels)).all(|(passed, l)| passed.as_ref() == Some(l))
                && !hidden(&start.text)
                && !hidden(crate::show::first_name(&start.text))
        };
        self.of.home.ways.at_levels_to(name).find(fits)
    }

    /// `r`, which names `item` at `levels`, and how many of them it passes. It gets its path back if the line that it supposes passes others.
    fn by_a_line_that_is_supposed(
        &self,
        mut r: Ref,
        item: Referent,
        levels: &[antt_terms::level::Level],
    ) -> (Ref, usize) {
        let (Spelling::Used(path, _), Some(ask)) = (&r.written, self.supposed) else {
            return (r, 0);
        };
        let at = AtLevels {
            levels,
            shown: &|l| self.level(l),
            always_written: &|| !self.levels_may_be_told(item, levels.len()),
        };
        if let Some(passed) = ask.1(item, &r.name, at) {
            return (r, passed);
        }
        (r.written, r.a_part) = (Spelling::Through(path.clone()), false);
        (r, 0)
    }

    /// Whether [`Self::levels_told`] can hold of some application of `item`, which has so many `levels`.
    fn levels_may_be_told(&self, item: Referent, levels: usize) -> bool {
        let (ts, g) = (self.ts, self.of.items);
        let declared = match item {
            Referent::Def(d) => g.def(d).map(|def| def.ty),
            Referent::Sort(s) => {
                (g.data(s.data)).and_then(|d| Some(d.sorts.get(s.sort as usize)?.formation_ty))
            }
            Referent::Record(r) => g.record(r).map(|d| d.formation_ty),
            _ => None,
        };
        let mut rest = declared.map(|ty| match ts.get(ty) {
            Tm::SubTy(a, _, _) => a,
            _ => ty,
        });
        let (positions, mut told) = (self.telescope_of(item), vec![false; levels]);
        let mut positions = positions.iter().flat_map(|all| all.iter());
        while let Some(Tm::Pi(_, a, b)) = rest.map(|ty| ts.get(ty)) {
            rest = Some(b);
            if !matches!(positions.next(), Some(Position::Implicit { .. })) {
                self.levels_in(a, &mut told);
            }
            let mut end = a;
            while let Tm::Pi(_, _, codomain) = ts.get(end) {
                end = codomain;
            }
            if let Tm::Type(l) = ts.get(end) {
                mark_bare(&ts.get_level(l), &mut told);
            }
        }
        told.iter().all(|t| *t)
    }

    fn levels_at(&self, args: LevelArgs) -> Vec<antt_terms::level::Level> {
        Vec::from_iter((0..args.len()).map(|i| self.ts.level_arg(args, i)))
    }

    /// [`Self::item_at`] of the definition `d`, which is noted if it is written in a mark.
    fn definition(
        &mut self,
        names: &Names,
        d: DefId,
        levels: &[antt_terms::level::Level],
        name: Arc<str>,
    ) -> (Ref, usize) {
        let (r, passed) = self.item_at(names, (Referent::Def(d), levels), name);
        let met = |(e, at): &Instance| *e == d && **at == *levels;
        let in_a_mark = r.private || r.written.is_out_of_reach();
        if in_a_mark && !self.in_what_is_left_out && !self.marked.iter().any(met) {
            self.marked.push((d, levels.into()));
        }
        (r, passed)
    }

    /// The variable of the `let` that binds `d` at `levels`, if the walk is in its body ([`Binding`]).
    fn its_let(
        &self,
        names: &Names,
        d: DefId,
        levels: &[antt_terms::level::Level],
    ) -> Option<TmId> {
        let bound = &self.bound[..self.lets_entered];
        let nth = bound
            .iter()
            .position(|(e, at)| *e == d && **at == *levels)?;
        let index = names.len() - 1 - (self.given + nth);
        Some((self.ts).add(Tm::Var(antt_terms::syntax::Ix(index as u32))))
    }

    /// `t` with that variable at its head, if `t` is such a definition or a whole application of one.
    #[inline(never)]
    fn at_its_let(&self, names: &Names, t: TmId) -> Option<TmId> {
        let ts = self.ts;
        if self.spine.as_ref().is_some_and(|(part, _)| *part == t) {
            return None;
        }
        let (mut head, mut args) = (t, Vec::new());
        while let Tm::App(f, u) = ts.get(head) {
            args.push(u);
            head = f;
        }
        let Tm::Def(d, at) = ts.get(head) else {
            return None;
        };
        let levels: Vec<_> = (0..at.len()).map(|i| ts.level_arg(at, i)).collect();
        let variable = self.its_let(names, d, &levels)?;
        Some((args.into_iter().rev()).fold(variable, |f, u| ts.add(Tm::App(f, u))))
    }

    /// The same for a call that an eliminator is copied as, if each of its arguments is a term of this place.
    #[inline(never)]
    fn call_at_its_let(&self, names: &Names, call: &ShownCall) -> Option<TmId> {
        let variable = self.its_let(names, call.def, &call.levels)?;
        (call.args.iter()).try_fold(variable, |f, arg| {
            let arg = arg.as_ref().filter(|arg| arg.beneath == 0)?;
            Some(self.ts.add(Tm::App(f, arg.body)))
        })
    }

    /// At a place inside the blocks that `item` was declared under, `r`, a use of it, counts as hidden once more, and is written whole, or
    /// with `@`.
    fn meant_apart_from_the_blocks(&self, r: &mut Ref, item: Referent) {
        if self.of_the_blocks(item) && !r.written.is_out_of_reach() {
            r.past += 1;
            if r.written != Spelling::ByName {
                r.written = Spelling::Whole;
            }
            // (it is no longer written by its one bare word)
            r.a_part = false;
        }
    }

    /// Whether no text can name `item`, whose whole name is `name`, where the copy is shown ([`Copier::marking_what_cannot_be_written`]).
    fn unwritable(&self, item: Referent, name: &str) -> bool {
        let ask = || (self.of.unwritable.as_ref()).is_some_and(|unwritable| unwritable(item, name));
        *self.unwritable.borrow_mut().entry(item).or_insert_with(ask)
    }

    /// The whole name of the field `f` of a value whose type `ty` gives, if the declared types tell that no text can write the field where the copy is shown. Sets the walk's flags `private_field` and `untold_field`.
    #[inline(never)]
    fn name_to_mark(&mut self, f: Name, ty: &dyn Fn(&Self) -> Option<Known>) -> Option<Arc<str>> {
        self.of.unwritable.as_ref()?;
        let record = match ty(self).and_then(|ty| self.shape(ty)) {
            Some(Shape::Record(record, _)) => record,
            Some(Shape::Fields(..)) => return None,
            // (the types do not tell: a bound definition's own text could write any field of its module)
            _ => {
                let in_a_definition = self.lets_entered < self.bound.len();
                self.private_field |= in_a_definition && !self.in_what_is_left_out;
                self.untold_field |= !self.in_what_is_left_out;
                return None;
            }
        };
        let (k, _) = self.field_in(record, f)?;
        let whole = format!(
            "{}.{}",
            self.of.items.record(record)?.name,
            self.ts.name_str(f)
        );
        let private = self.unwritable(Referent::Field(record, k), &whole);
        self.private_field |= private && !self.in_what_is_left_out;
        private.then(|| whole.into())
    }

    /// The node that is made next has these fields in a mark, each with its place among the node's fields.
    #[inline(never)]
    fn mark_the_fields(&mut self, private: impl IntoIterator<Item = (u32, Arc<str>)>) {
        let next = NodeId(self.nodes.len() as u32);
        let marked = |(k, whole)| (next, k, Self::marked(whole));
        self.marked_fields.extend(private.into_iter().map(marked));
    }

    /// A use of such an item. Nothing hides a mark.
    fn marked(name: Arc<str>) -> Ref {
        Ref {
            name,
            past: 0,
            private: true,
            rooted: false,
            written: Spelling::ByName,
            a_part: false,
        }
    }

    /// [`Copier::copying_in_place_of`]'s answer for `t`, a term that is about to be copied in the place of a part. Never inlined, as [`Self::meant`].
    #[inline(never)]
    fn in_place_of(&self, names: &Names, t: TmId) -> TmId {
        self.in_place_of_beneath(names.len(), t)
    }

    /// [`Self::in_place_of`] where so many names are `open`.
    fn in_place_of_beneath(&self, open: usize, t: TmId) -> TmId {
        let Some(in_place_of) = &self.of.in_place_of else {
            return t;
        };
        let stays = |node| self.of.as_written.iter().any(|(at, _)| *at == node);
        let standing = Standing {
            context: self.given - self.floor,
            depth: open - self.floor,
        };
        in_place_of(t, standing, &stays)
    }

    /// The term that is copied in the place of `t`, if there is one ([`Copier::unfolding_what_cannot_be_named`]). A function of its own,
    /// never inlined: [`Self::go`]'s frame is paid once for each level of a term.
    ///
    /// `synthesized`: [`Self::synthesized`]. A name tells its type, and what it stands for may not: `pair.0` is read, and `(ff, tt).0` is not.
    /// `at`: the names in view, and beneath how many more binders `t` stands. With them, what a `use` line names stays.
    #[inline(never)]
    fn meant(&mut self, at: InView<'_>, t: TmId, synthesized: bool) -> Option<TmId> {
        let meant = self.would_mean(at, t)?;
        if synthesized && !self.is_read_with_its_type(meant) {
            return None;
        }
        self.unfoldings_left -= 1;
        Some(meant)
    }

    fn would_mean(&self, at: InView<'_>, t: TmId) -> Option<TmId> {
        // (the function part of an application is no whole application)
        // (nor is a node that is copied as a text asked about: [`Copier::showing_as_written`])
        if self.unfoldings_left == 0
            || !matches!(
                self.ts.get(t),
                Tm::App(..) | Tm::Def(..) | Tm::Proj(..) | Tm::ExtApp(..)
            )
            || self.spine.as_ref().is_some_and(|(part, _)| *part == t)
            || self.of.as_written.iter().any(|(at, _)| *at == t)
        {
            return None;
        }
        let stands_for = self.of.stands_for.as_ref()?;
        let lines = self.of.used_by_lines.is_some() || self.of.home.ways.some_pass_levels();
        if let Some((names, beneath)) = at.filter(|_| lines)
            && let (head, given) = spine(self.ts, (t, beneath))
            && let Tm::Def(d, at) = self.ts.get(head)
            && self.only_a_line_names(names, d, &self.levels_at(at), &given)
        {
            return None;
        }
        // (one term may be asked about three times: as an argument of its spine, in its own turn, and wherever it stands again)
        *(self.stands_for.borrow_mut().entry(t)).or_insert_with(|| stands_for(t))
    }

    /// Whether no path leads to the definition `d`, but a `use` line names it at `levels` and the arguments `given` ([`Copier::kept_by_a_line`]).
    fn only_a_line_names(
        &self,
        names: &Names,
        d: DefId,
        levels: &[antt_terms::level::Level],
        given: &[Option<(TmId, u32)>],
    ) -> bool {
        let (item, Some(def)) = (Referent::Def(d), self.of.items.def(d)) else {
            return false;
        };
        let by_a_line = || {
            let lines = self.lines_that_may_name(names, item, levels, (given.len(), false));
            let alike = &mut |passed, given| written_alike(self.ts, passed, given);
            self.of.the_line_that_passes(self.ts, lines, given, alike)
        };
        let kept = self.of.kept_by_a_line.get().is_some()
            && (self.brought_at(names, &def.name, levels).is_some() || by_a_line().is_some())
            && self
                .item(names, item, def.name.clone())
                .written
                .is_out_of_reach();
        if kept {
            self.of.kept_by_a_line.set(Some(true));
        }
        kept
    }

    /// Whether antt synthesizes a type for the text of `u`, by its form: at its head stands a variable, a definition, a data or record
    /// type, or an eliminator, whose surface form states its motives, or it is an ascription. antt gives a `let` the type of its body, so a `let` counts if its body does. (Not if that
    /// is an ascription: there the answer errs toward no.) ([`Self::synthesizes`] asks more: that the text fix the type for a reader who has the text alone.)
    fn is_read_with_its_type(&self, u: TmId) -> bool {
        let ts = self.ts;
        let mut head = u;
        loop {
            head = match ts.get(head) {
                Tm::App(f, _) | Tm::Proj(f, _) | Tm::Let(_, _, _, f) => f,
                Tm::ExtApp(args) => ts.arg(args, 0),
                _ => break,
            };
        }
        match ts.get(head) {
            Tm::Var(_) | Tm::Def(..) | Tm::DataTy(..) | Tm::RecordTy(..) | Tm::Elim(..) => true,
            Tm::The(..) => head == u,
            _ => false,
        }
    }

    /// The application `t` with each argument replaced by the term that is copied in its place ([`Self::meant`]), if there is such an
    /// argument. Whether an implicit argument or a level is left out hangs on what the arguments after it tell, and that is asked of them
    /// as they are shown: `nn` tells its type, and the `nil` that it stands for does not, so `Qf nn` is `Qf {A = Two} nil`. Not for an
    /// eliminator's arguments: nothing is left out on the strength of one, and the walk knows them by their handles
    /// ([`Self::elims_open`]). Never inlined, as [`Self::meant`].
    #[inline(never)]
    fn with_its_arguments_as_shown(&mut self, names: &Names, t: TmId) -> Option<TmId> {
        let ts = self.ts;
        if self.unfoldings_left == 0
            || !matches!(ts.get(t), Tm::App(..))
            || self.spine.as_ref().is_some_and(|(part, _)| *part == t)
        {
            return None;
        }
        let (mut head, mut args) = (t, Vec::new());
        while let Tm::App(f, u) = ts.get(head) {
            args.push(u);
            head = f;
        }
        if matches!(ts.get(head), Tm::Elim(..)) {
            return None;
        }
        // (what a name passes is not written, and is known again as it stands)
        let passed = self.at_what_a_line_passes(names, t, false);
        let written = args.len() - passed.map_or(0, |it| it.3.terms.len());
        let mut another = false;
        for u in &mut args[..written] {
            let shown = self.as_shown(Some((names, 0)), *u);
            another |= shown != *u;
            *u = shown;
        }
        another.then(|| (args.into_iter().rev()).fold(head, |f, u| ts.add(Tm::App(f, u))))
    }

    /// What `t`, a chain of fields `u.f.g`, comes to if `u` is a name that stands for a record value or a tuple ([`Self::meant`]): with
    /// `pair = (ff, tt)`, `pair.0` is `ff`. antt synthesizes no type for `(ff, tt).0`, and a field of a record value computes to that
    /// component, which is asked about in its turn. The fields that are left when something else is reached are projected from that. No
    /// more than [`FIELDS_DEEP`] fields are followed. Never inlined, as [`Self::meant`].
    #[inline(never)]
    fn component_meant(&mut self, t: TmId) -> Option<TmId> {
        let ts = self.ts;
        // the fields, the last first
        let (mut reached, mut labels) = (t, Vec::new());
        while let Tm::Proj(u, f) = ts.get(reached) {
            if labels.len() == FIELDS_DEEP {
                return None;
            }
            labels.push(f);
            reached = u;
        }
        let all = labels.len();
        while let Some(f) = labels.last() {
            // (an unfolding that leads to no record value is not made, and costs nothing)
            let left = self.unfoldings_left;
            let mut value = reached;
            while let Some(meant) = self.meant(None, value, false) {
                value = meant;
            }
            let component = match ts.get(value) {
                Tm::Rec(fields) if value != reached || labels.len() < all => (0..fields.len())
                    .map(|k| ts.field(fields, k))
                    .find_map(|(label, component)| (label == *f).then_some(component)),
                _ => None,
            };
            let Some(component) = component else {
                self.unfoldings_left = left;
                break;
            };
            reached = component;
            labels.pop();
        }
        (labels.len() < all)
            .then(|| (labels.into_iter().rev()).fold(reached, |u, f| ts.add(Tm::Proj(u, f))))
    }

    /// The term that is copied in the place of `u`, an argument that antt checks against its position's type: `u`, or what it stands for
    /// ([`Self::meant`]), which is asked about in its turn. So too beneath the λs over dimensions with which `u` begins: such a function tells
    /// what its body tells ([`Self::tells`]).
    fn as_shown(&mut self, at: InView<'_>, u: TmId) -> TmId {
        let ts = self.ts;
        let (mut binders, mut body) = (Vec::new(), u);
        while let Tm::ILam(x, b) = ts.get(body) {
            binders.push(x);
            body = b;
        }
        let at = at.map(|(names, beneath)| (names, beneath + binders.len() as u32));
        let mut shown = body;
        while let Some(meant) =
            (self.meant(at, shown, false)).or_else(|| self.component_meant(shown))
        {
            shown = meant;
        }
        match shown == body {
            true => u,
            false => (binders.into_iter().rev()).fold(shown, |b, x| ts.add(Tm::ILam(x, b))),
        }
    }

    /// The term that is copied in the place of `t`, an application of an eliminator, if there is one
    /// ([`Copier::writing_out_the_cases_that_cannot_be_named`]). Never inlined, as [`Self::meant`].
    #[inline(never)]
    fn with_its_cases_written_out(&mut self, t: TmId) -> Option<TmId> {
        if self.unfoldings_left == 0
            || !matches!(self.ts.get(t), Tm::App(..))
            || self.spine.as_ref().is_some_and(|(part, _)| *part == t)
        {
            return None;
        }
        let mut head = t;
        while let Tm::App(f, _) = self.ts.get(head) {
            head = f;
        }
        if !matches!(self.ts.get(head), Tm::Elim(..)) {
            return None;
        }
        let meant = (self.of.cases_of.as_ref()?)(t)?;
        self.unfoldings_left -= 1;
        Some(meant)
    }

    /// The call that is copied in the place of `t`, if there is one ([`Copier::showing_calls`]): asked of an application whose head is an
    /// eliminator, or a component of such an application, itself applied or not, and not of the function part of one; and of a component, however deep, of a
    /// call of a definition whose name ends in `.below`, which is how a data type's memo is named; and of a constructor with fields. Never inlined, as [`Self::meant`].
    #[inline(never)]
    #[expect(
        clippy::type_complexity,
        reason = "two results of one private function"
    )]
    fn call_meant(
        &self,
        names: &Names,
        t: TmId,
    ) -> Option<(ShownCall, Option<(usize, usize, Ref)>)> {
        if self.spine.as_ref().is_some_and(|(part, _)| *part == t) {
            return None;
        }
        let head_of = |mut t: TmId| {
            while let Tm::App(f, _) = self.ts.get(t) {
                t = f;
            }
            t
        };
        let (mut applied, mut head) = (t, head_of(t));
        if let Tm::Proj(of, _) = self.ts.get(head) {
            (applied, head) = (of, head_of(of));
        }
        let of_a_memo = || {
            let mut memo = head;
            while let Tm::Proj(of, _) = self.ts.get(memo) {
                memo = head_of(of);
            }
            matches!(self.ts.get(memo), Tm::Def(d, _)
                if (self.of.items.def(d)).is_some_and(|def| def.name.ends_with(".below")))
        };
        if (head == applied || !matches!(self.ts.get(head), Tm::Elim(..)))
            && (applied == t || !of_a_memo())
            && !matches!(self.ts.get(t), Tm::Con(_, fields) if !fields.is_empty())
        {
            return None;
        }
        let standing = Standing {
            context: self.given - self.floor,
            depth: names.len() - self.floor,
        };
        let call = (self.calls?)(t, standing)?;
        // (a call that cannot be written at the place is left as the eliminator that it is, and so is one that stops just before an argument which antt would fill in)
        let positions = self.telescope_of(Referent::Def(call.def));
        if let Some(Position::Implicit { .. }) =
            positions.as_ref().and_then(|it| it.get(call.args.len()))
        {
            return None;
        }
        if call.only_by_a_line
            && !self.only_a_line_names(names, call.def, &call.levels, &call.told())
        {
            return None;
        }
        let own = self.of_the_blocks_own(names, &call).ok()?;
        Some((call, own))
    }

    /// [`Copier::naming_local_functions`]'s answer, if nothing here hides the name. It is asked of what [`eliminates`].
    fn local_call_meant(&self, names: &Names, t: TmId) -> Option<(Local, Vec<TmId>)> {
        let ask = (self.of.local_calls.as_ref()).filter(|_| self.calls.is_some())?;
        let a_part = self.spine.as_ref().is_some_and(|(part, _)| *part == t);
        let named_so =
            |d, end: &str| (self.of.items.def(d)).is_some_and(|it| it.name.ends_with(end));
        (!a_part && eliminates(self.ts, t, named_so)).then_some(())?;
        let standing = Standing {
            context: self.given - self.floor,
            depth: names.len() - self.floor,
        };
        let ((name, positions), args) = ask(t, standing)?;
        let hidden = names.held_from(&name, self.floor) > 0 || self.hidden.contains(&name);
        // (antt would fill in an implicit argument that comes next)
        let next = positions.as_ref().and_then(|it| it.get(args.len()));
        let short = matches!(next, Some(Position::Implicit { .. }));
        (!hidden && !short).then_some(((name, positions), args))
    }

    /// [`Self::local_call_meant`] as a term, with a variable that is bound nowhere for the function; else [`Self::with_its_cases_written_out`]. Never inlined, as [`Self::meant`].
    #[inline(never)]
    fn named_or_written_out(&mut self, names: &Names, t: TmId) -> Option<TmId> {
        let Some((name, args)) = self.local_call_meant(names, t) else {
            return self.with_its_cases_written_out(t);
        };
        let ts = self.ts;
        let function = ts.add(Tm::Var(antt_terms::syntax::Ix(names.len() as u32)));
        self.local_functions.push((function, name));
        Some((args.into_iter()).fold(function, |f, x| ts.add(Tm::App(f, x))))
    }

    /// The copy of `t`, if it is such a variable, or is shown as a text ([`Copier::showing_as_written`]). Never inlined, as [`Self::meant`].
    #[inline(never)]
    fn as_words(&mut self, names: &Names, t: TmId) -> Option<NodeId> {
        if let Some((_, text)) = self.of.as_written.iter().find(|(at, _)| *at == t) {
            // (nothing is known of the text's type, so nothing is left out of the print on the strength of it)
            self.note_vague(None, true);
            return Some(self.add(Node::Written(text.clone())));
        }
        let name = (self.local_functions.iter().find(|it| it.0 == t)?.1.0).clone();
        let named = Ref {
            a_part: self.is_read_as_a_part(names, &name),
            name,
            past: 0,
            private: false,
            rooted: false,
            written: Spelling::ByName,
        };
        // (an index that no variable has, one for each name)
        let nth = (self.local_functions.iter()).position(|it| it.1.0 == named.name)?;
        Some(self.add(Node::Var(u32::MAX - nth as u32, named)))
    }

    /// If `call`'s function was declared under some of the blocks that the place lies in: how many of its level arguments and of its arguments
    /// its bare name stands for there, and the name as it is written there. That is so if those are the blocks' own level parameters and
    /// variables and nothing hides the name ([`Self::sibling`], [`Self::at_the_blocks_own`], which ask the same of a term). `Err` if they are
    /// not: then the call cannot be written there. `Ok(None)`: it was declared under none of them.
    fn of_the_blocks_own(
        &self,
        names: &Names,
        call: &ShownCall,
    ) -> Result<Option<(usize, usize, Ref)>, ()> {
        let item = Referent::Def(call.def);
        let (levels, variables) = (self.of.silent.as_ref()).map_or((0, 0), |silent| silent(item));
        if (levels, variables) == (0, 0) {
            return Ok(None);
        }
        let (levels, variables) = (levels as usize, variables as usize);
        let most = (self.scope - self.floor).min(self.leading);
        if variables > most.min(call.args.len()) || levels > call.levels.len() {
            return Err(());
        }
        // (an argument that nothing tells may as well be the block's own variable, whatever was chosen for it)
        for (k, arg) in call.args[..variables].iter().enumerate() {
            let Some(arg) = arg.as_ref().filter(|arg| !arg.chosen) else {
                continue;
            };
            match self.ts.get(arg.body) {
                Tm::Var(i)
                    if arg.bound.is_empty()
                        && (names.len() + arg.beneath as usize).checked_sub(1 + i.0 as usize)
                            == Some(self.floor + k) => {}
                _ => return Err(()),
            }
        }
        let own = |j: usize| own_level(&self.of.level_bounds, j as u32);
        if (0..levels).any(|j| call.levels[j] != own(j)) {
            return Err(());
        }
        let name = self.of.items.def(call.def).ok_or(())?.name.clone();
        let r = self.reference(names, self.floor, 1, name, Some(Referent::Def(call.def)));
        let short = self.of.home.written(&r.name);
        let head = crate::show::first_name(short);
        let mut otherwise = self.of.hiders.iter().chain(self.hidden);
        if r.past > 0 || otherwise.any(|h| **h == *short || **h == *head) {
            return Err(());
        }
        Ok(Some((levels, variables, r)))
    }

    /// Copies `call` as [`Self::go`] copies the application of a definition to those arguments: the head, then each argument and the
    /// application to it, and at the last what `go` does at the outermost application of a spine. `own`: [`Self::of_the_blocks_own`]'s answer.
    #[inline(never)]
    fn go_call(
        &mut self,
        names: &mut Names,
        call: ShownCall,
        own: Option<(usize, usize, Ref)>,
    ) -> NodeId {
        let ShownCall {
            def,
            levels,
            args,
            matched,
            only_by_a_line: _,
        } = call;
        self.call_read = true;
        let fixed = std::mem::take(&mut self.fixed);
        // (What a call waits for is told of one that mentions no variable that the term itself binds: its variables are the reader's. A path's ends
        // stand beneath the path type's own dimension, and mention it not.)
        let of_the_context = |arg: &ShownArg| {
            let beneath = names.len() + arg.beneath as usize;
            let bound = beneath.saturating_sub(self.given) as u32;
            self.free.past(self.ts, arg.body).0 as usize <= beneath
                && (self.free.of(self.ts, arg.body, bound).0.first()).is_none_or(|i| *i >= bound)
        };
        // (stuck on a variable or a definition, or on a field or an application of one)
        let on_a_name = |arg: &ShownArg| {
            let mut t = arg.body;
            loop {
                match self.ts.get(t) {
                    Tm::Var(_) | Tm::Def(..) => return true,
                    Tm::Proj(of, _) | Tm::App(of, _) => t = of,
                    _ => return false,
                }
            }
        };
        let told = args
            .get(matched)
            .is_some_and(|arg| arg.as_ref().is_some_and(on_a_name))
            && args.iter().flatten().all(of_the_context);
        let mut waits_for = None;
        let declared = self.of.items.def(def).map(|d| d.ty);
        // (Each as it is shown, as in a written application: [`Self::with_its_arguments_as_shown`]. Where nothing tells an argument, another's term
        // holds its place, and is never looked at.)
        let some = args.iter().flatten().next();
        let terms: Vec<TmId> = (args.iter())
            .filter_map(|arg| arg.as_ref().or(some))
            .map(|arg| self.as_shown(Some((names, arg.beneath)), arg.body))
            .collect();
        // (An argument that is handed over as a term of a deeper context is asked nothing: it tells no implicit argument, no level and no later argument's type, and is read by no type. That is why
        // whoever makes the call renumbers such an argument for the place, if it can. An argument that nothing tells is asked nothing either.)
        let deep = |at: usize| args[at].as_ref().is_none_or(|arg| arg.beneath > 0);
        let marked = match self.of.telescopes.is_some() {
            true => {
                let item = (Referent::Def(def), fixed);
                let asked = (&deep as &dyn Fn(usize) -> bool, &Cell::new(CALLS_THAT_WAIT));
                self.implicits_of(names, item, declared, 0, &terms, asked)
            }
            false => [].into(),
        };
        let spine = self.last_spine.get();
        let (from, mut passed) = (self.nodes.len(), 0);
        if own.is_some() {
            (self.for_a_trial.at_the_blocks).push(NodeId(from as u32));
        }
        let (first, item, shown): (usize, Item, Box<[Level]>) = match own {
            Some((own_levels, variables, r)) => (
                variables,
                Item::Known(r),
                levels[own_levels..].iter().map(|l| self.level(l)).collect(),
            ),
            None => {
                let held = self.of.items.def(def).map(|d| &d.name);
                let item = match held.cloned() {
                    Some(name) => {
                        let (r, those) = self.definition(names, def, &levels, name);
                        passed = those;
                        Item::Known(r)
                    }
                    None => Item::Lost(format!("<def #{}>", def.0).into()),
                };
                self.its_name_passes(&levels[..passed]);
                let written = levels[passed..].iter().map(|l| self.level(l));
                (0, item, written.collect())
            }
        };
        let mut f = self.add(Node::Def(item, shown));
        if let Some(referents) = &mut self.referents {
            referents.push((f, Referent::Def(def)));
        }
        let before = matched.min(args.len().saturating_sub(1));
        let (mut fold, left) = (
            self.fold_of_a_call(names, def, &args[..before], first),
            self.left,
        );
        self.in_a_fold |= fold.is_some();
        for (at, arg) in args.iter().enumerate().skip(first) {
            if let Some((_, mark)) = fold.take_if(|(given, _)| *given == at) {
                (self.in_a_fold, self.left) = (false, left);
                f = self.with_a_mark(NodeId(from as u32), mark, f);
            }
            let mark = marked.get(at).cloned().flatten();
            let begun = self.nodes.len();
            let u = match arg {
                // (nothing is known of what stands there, so nothing is left out of the print on the strength of it)
                None => {
                    self.note_vague(None, true);
                    self.add(Node::Written("_".into()))
                }
                Some(arg) => {
                    // (the head is a definition, whose type antt synthesizes)
                    self.fixed = mark.is_none()
                        && arg.bound.is_empty()
                        && self.of.telescopes.is_some()
                        && self.goes_by_its_place(names, terms[at])
                        && self.fixed_since(names, from);
                    // (Of the binders that it was found beneath, those that it binds get names, and the others, which it does not mention, are
                    // passed unnamed.)
                    let length = names.len();
                    let mut bound: Vec<Option<Arc<str>>> = vec![None; arg.bound.len()];
                    for level in 0..arg.beneath {
                        match arg.bound.iter().position(|(l, _)| *l == level) {
                            Some(j) => {
                                let x = match arg.bound[j].1 {
                                    Some(hint) => self.fresh(names, hint),
                                    None => self.fresh_like(names, "x".into()),
                                };
                                names.push(x.clone());
                                bound[j] = Some(x);
                            }
                            None => names.push("_".into()),
                        }
                    }
                    let perhaps = self.perhaps_left_out;
                    self.perhaps_left_out |= mark.is_some();
                    if !deep(at) && self.of.telescopes.is_some() {
                        let before = (0..at).map(|k| (!deep(k)).then_some(terms[k]));
                        let so_far = || self.type_of_a_call(names, def, before);
                        self.read_by = self.read_by_the_domain(terms[at], so_far);
                    }
                    let mut u = self.go(names, terms[at]);
                    self.perhaps_left_out = perhaps;
                    names.truncate(length);
                    for x in bound.into_iter().rev() {
                        u = self.add(Node::Lam(x.expect("each is one of them"), u));
                    }
                    u
                }
            };
            let u = match mark {
                None => u,
                Some((x, told)) => {
                    // (at an implicit position antt puts a blank of its own)
                    let told = arg.is_none() || (told && self.none_always_shown_since(begun));
                    let u = self.implicit_argument(begun, x, u, told);
                    self.stands_at((begun, u), (spine, at))
                }
            };
            if at + 1 == args.len() && self.of.telescopes.is_some() {
                if first == 0
                    && !always_shown(&self.nodes[from])
                    && let Some(mut plain) = self.plain_arguments(names, from, f, u)
                {
                    for (at, plain) in plain.iter_mut().enumerate() {
                        *plain &= !deep(at);
                    }
                    let levels = (levels.len(), passed);
                    if self.levels_told_of(names, declared, levels, &terms, &marked, &plain) {
                        self.quiet.push(NodeId(from as u32));
                    }
                }
                self.note_an_operator(names, Some((from, f)), None, &[u]);
            }
            self.a_proof_is_not_written(u);
            if at == matched && told {
                waits_for = Some(u);
            }
            f = self.add(Node::App(f, u));
        }
        if let Some(u) = waits_for {
            self.calls_read.push([f, NodeId(from as u32), u]);
        }
        f
    }

    /// [`Self::folded`] for a call of `def` that is shown for a stuck eliminator: how many of `args` are shown as one mark, and the mark. `args`: those before the one that it matches on, and not its last.
    fn fold_of_a_call(
        &self,
        names: &Names,
        def: DefId,
        args: &[Option<ShownArg>],
        first: usize,
    ) -> Option<(usize, String)> {
        let folds = self.of.folds.filter(|_| first == 0 && !self.in_a_fold)?;
        folds(&self.of.items.def(def)?.name).then_some(())?;
        let (mut from, mut room) = (None, ARGUMENTS_LOOKED_AT);
        let plain = |arg: &&ShownArg| !arg.chosen && arg.beneath == 0;
        let given = (args.iter().map_while(|arg| arg.as_ref().filter(plain)))
            .take_while(|arg| self.is_passed_on(names, arg.body, &mut from, &mut room))
            .count();
        Some((given, self.mark_of_a_fold(names, from, given)?))
    }

    /// Whether `item` was declared under some of the blocks that the place lies in ([`Copier::inside_blocks`]).
    fn of_the_blocks(&self, item: Referent) -> bool {
        (self.of.silent.as_ref()).is_some_and(|silent| silent(item) != (0, 0))
    }

    /// The copy of `t`, if `t` is an item applied to exactly what its bare name stands applied to at the place
    /// ([`Copier::inside_blocks`]), and nothing hides that name. A function of its own, never inlined: [`Self::go`]'s
    /// frame is paid once for each level of a term.
    #[inline(never)]
    fn sibling(&mut self, names: &mut Names, t: TmId) -> Option<NodeId> {
        let ts = self.ts;
        let by_a_line = self.at_what_a_line_passes(names, t, true);
        let (item, name, level_args, levels) = match &by_a_line {
            Some((item, r, level_args, used)) => {
                (*item, r.name.clone(), *level_args, used.levels.len())
            }
            None => self.at_the_blocks_own(names, t)?,
        };
        // (it is written under a λ, where the bare name heads the call)
        if Some(t) != self.alone
            && self.spine.as_ref().is_none_or(|(part, _)| *part != t)
            && self.with_its_implicit_bound(names.len(), t).is_some()
        {
            return None;
        }
        // (with no module set, `reference` does not look at what hides a name otherwise than by a binder)
        let (r, used) = match by_a_line {
            Some((_, r, _, used)) => (r, Some(used)),
            None => (self.reference(names, self.floor, 1, name, Some(item)), None),
        };
        let short = self.of.home.written(&r.name);
        let head = crate::show::first_name(short);
        let mut otherwise = self.of.hiders.iter().chain(self.hidden);
        if used.is_none() && (r.past > 0 || otherwise.any(|h| **h == *short || **h == *head)) {
            return None;
        }
        // (the whole application is not written, so it takes none of the display's room, and shows no mark and no call)
        let (left, marked, calls) = (self.left, self.marked.len(), self.calls_read.len());
        self.whole_of = Some(t);
        let whole = self.go(names, t);
        (self.whole_of, self.left) = (None, left);
        self.marked.truncate(marked);
        self.calls_read.truncate(calls);
        let rest: Box<[Level]> = (levels..level_args.len())
            .map(|j| self.level(&ts.level_arg(level_args, j)))
            .collect();
        // (a definition of the blocks that is an operator and can be used in operator form at the place: [`Opened`], with no labels)
        let operator = match (item, &self.of.opened) {
            _ if let Some(used) = &used => Some(used.as_an_operator(rest.is_empty())),
            (Referent::Def(d), Some((ask, answer)))
                if rest.is_empty() && r.name.contains(crate::atoms::HOLE) =>
            {
                let is_it =
                    |o: &&Opened| o.labels.is_empty() && o.operator && o.head == OpenedHead::Def(d);
                answer.get_or_init(ask).iter().find(is_it).cloned()
            }
            _ => None,
        };
        let levels = rest.len();
        let written = self.add(match item {
            Referent::Def(_) => Node::Def(Item::Known(r), rest),
            Referent::Con(c) => match self.con(c, names) {
                Item::BySort(_, own) => Node::PathCon(Item::BySort(r, own), rest),
                _ => Node::PathCon(Item::Known(r), rest),
            },
            Referent::Sort(_) => Node::DataTy(r, rest),
            _ => Node::RecordTy(r, rest),
        });
        if let Some(referents) = &mut self.referents {
            referents.push((written, item));
        }
        let sibling = self.add(Node::Sibling(written, whole));
        self.opened.extend(operator.map(|it| (sibling, it)));
        if let Some(used) = used.filter(|_| levels > 0) {
            (self.with_levels_of_its_own).push((sibling, written, levels, used));
        }
        Some(sibling)
    }

    /// The spine `t` was copied, `f` being the copy less its last argument `u`. If its head is a name that a line has brought, the item's own levels are left out where the arguments tell them.
    #[inline(never)]
    fn own_levels_behind_a_line(
        &mut self,
        names: &Names,
        (t, marked): (TmId, &[Marked]),
        (f, u): (NodeId, NodeId),
    ) -> Option<()> {
        let mut head = f;
        while let Node::App(g, _) = self.nodes.get(head.0 as usize)? {
            head = *g;
        }
        let its = (self.with_levels_of_its_own.iter()).rposition(|it| it.0 == head)?;
        let (_, written, levels, used) = self.with_levels_of_its_own.remove(its);
        let plain = self.plain_arguments(names, head.0 as usize, f, u)?;
        let plain = [vec![false; used.terms.len()], plain].concat();
        let told = !always_shown(&self.nodes[written.0 as usize])
            && self.levels_told(names, (t, levels), marked, &plain);
        told.then(|| {
            self.quiet.push(written);
            let at = self.opened.partition_point(|it| it.0 < head);
            self.opened[at].1.operator = used.operator;
        })
    }

    /// The copy of `t`, if all its arguments are shown as one mark ([`Copier::folding_what_is_passed_on`]). Never inlined, as [`Self::sibling`].
    #[inline(never)]
    fn folded(&mut self, names: &mut Names, t: TmId) -> Option<NodeId> {
        let (mut from, mut room, mut args) = (None, ARGUMENTS_LOOKED_AT, Vec::new());
        let head = self.head_that_folds(t, &mut args, &mut room)?;
        (args
            .iter()
            .all(|u| self.is_passed_on(names, *u, &mut from, &mut room)))
        .then_some(())?;
        let mark = self.mark_of_a_fold(names, from, args.len())?;
        let left = self.left;
        self.in_a_fold = true;
        let whole = self.go(names, t);
        (self.in_a_fold, self.left) = (false, left);
        let head = self.go(names, head);
        Some(self.with_a_mark(head, mark, whole))
    }

    /// The mark for `given` arguments that are passed on from the variable `from`, if they hold one. `None` if they are too few, or if the variable's name means another where it stands.
    fn mark_of_a_fold(&self, names: &Names, from: Option<TmId>, given: usize) -> Option<String> {
        (given >= 3).then_some(())?;
        let Some(Tm::Var(i)) = from.map(|from| self.ts.get(from)) else {
            return Some(format!("‹{}", crate::show::ENDS_A_FOLD));
        };
        let k = names.len().checked_sub(1 + i.0 as usize)?;
        let alone = if self.under_labels > 0 { 0 } else { 2 };
        let r = self.reference(names, k + 1, alone, names[k].clone(), None);
        (k >= self.floor && r.past == 0 && names.can_be_meant(k))
            .then(|| format!("‹{}{}", r.name, crate::show::ENDS_A_FOLD))
    }

    /// `head` with `mark` for its arguments and level arguments, in the place of `whole`.
    fn with_a_mark(&mut self, head: NodeId, mark: String, whole: NodeId) -> NodeId {
        self.quiet.push(head);
        let mark = self.add(Node::Written(mark.into()));
        let written = self.add(Node::App(head, mark));
        self.add(Node::Sibling(written, whole))
    }

    /// Whether the argument `u` is a field of the variable `from`, at any depth if the host says so of its name, or an item whose arguments are folded, a constructor that the host names (no number's) or a record value, at nothing but such arguments. `from`: the first variable that is met, if none is
    /// given. `room`: how many arguments may still be looked at.
    fn is_passed_on(
        &self,
        names: &Names,
        u: TmId,
        from: &mut Option<TmId>,
        room: &mut u32,
    ) -> bool {
        let (ts, mut todo, mut met) = (self.ts, vec![u], *from);
        while let Some(u) = todo.pop() {
            let mut field = u;
            while let Tm::Proj(of, _) = ts.get(field)
                && let Tm::Proj(..) = ts.get(of)
            {
                field = of;
            }
            let is = match ts.get(field) {
                Tm::Proj(of, ..) if let Tm::Var(i) = ts.get(of) => {
                    let at = names.len().checked_sub(1 + i.0 as usize);
                    let deep =
                        || (at.zip(self.of.folds)).is_some_and(|(k, folds)| folds(&names[k]));
                    (field == u || deep()) && ts.get(*met.get_or_insert(of)) == ts.get(of)
                }
                built @ (Tm::Rec(_) | Tm::Con(..)) => {
                    let named = match built {
                        Tm::Con(c, _) => (self.of.items.data(c.data).zip(self.of.folds))
                            .is_some_and(|(data, folds)| {
                                unary_shape(data).is_none() && folds(&data.con(c).name)
                            }),
                        _ => true,
                    };
                    let parts = ts.children_under(u);
                    *room = room.saturating_sub(parts.len() as u32);
                    todo.extend(parts.into_iter().map(|(part, _)| part));
                    named && *room > 0
                }
                _ => self.head_that_folds(u, &mut todo, room).is_some(),
            };
            if !is {
                return false;
            }
        }
        *from = met;
        true
    }

    /// The head of `t`, if it is an item whose arguments are folded. The arguments go into `args`.
    fn head_that_folds(&self, mut t: TmId, args: &mut Vec<TmId>, room: &mut u32) -> Option<TmId> {
        let (ts, g) = (self.ts, self.of.items);
        while let Tm::App(f, u) = ts.get(t) {
            *room = room.checked_sub(1)?;
            args.push(u);
            t = f;
        }
        let name = match ts.get(t) {
            Tm::Def(d, _) => g.def(d)?.name.clone(),
            Tm::DataTy(s, _) => self.sort_name(s),
            Tm::RecordTy(r, _) => g.record(r)?.name.clone(),
            _ => return None,
        };
        (self.of.folds?)(&name).then_some(t)
    }

    /// If `t` is an item at exactly what a name passes that a line has brought ([`Copier::knowing_what_lines_pass`]): the item, written by that name, and its level arguments.
    /// `all`: as for [`Self::by_a_line`].
    fn at_what_a_line_passes(
        &mut self,
        names: &Names,
        t: TmId,
        all: bool,
    ) -> Option<(Referent, Ref, LevelArgs, Used)> {
        let (ts, g) = (self.ts, self.of.items);
        self.of.used_by_lines.as_ref()?;
        let (head, given) = spine(ts, (t, 0));
        let (item, name, at) = match ts.get(head) {
            Tm::Def(d, ls) => (Referent::Def(d), g.def(d)?.name.clone(), ls),
            Tm::DataTy(s, ls) => (Referent::Sort(s), self.sort_name(s), ls),
            Tm::RecordTy(r, ls) => (Referent::Record(r), g.record(r)?.name.clone(), ls),
            _ => return None,
        };
        let (r, used) = self.by_a_line(names, (item, name), &self.levels_at(at), &given, all)?;
        Some((item, r, at, used))
    }

    /// [`Self::of_the_blocks_own`]'s answer, by a name that a line has brought.
    #[inline(never)]
    fn call_by_a_line(&mut self, names: &Names, call: &ShownCall) -> Option<(usize, usize, Ref)> {
        self.of.used_by_lines.as_ref()?;
        let name = self.of.items.def(call.def)?.name.clone();
        let item = (Referent::Def(call.def), name);
        let (r, used) = self.by_a_line(names, item, &call.levels, &call.told(), false)?;
        let own = (used.levels.len(), used.terms.len(), r);
        // (the head is the next node that is made)
        let operator = used.as_an_operator(own.0 == call.levels.len());
        (self.opened).push((NodeId(self.nodes.len() as u32), operator));
        Some(own)
    }

    /// The best name that a line has brought for `item` at `levels` and the arguments `given`, each under so many more binders than `names`; `None` for one that nothing tells. `all`: the name is to pass them all.
    fn by_a_line(
        &mut self,
        names: &Names,
        (item, name): (Referent, Arc<str>),
        levels: &[antt_terms::level::Level],
        given: &[Option<(TmId, u32)>],
        all: bool,
    ) -> Option<(Ref, Used)> {
        let (ts, of) = (self.ts, self.of);
        let lines = self.lines_that_may_name(names, item, levels, (given.len(), all));
        let used = of.the_line_that_passes(ts, lines, given, &mut |passed, given| {
            written_alike(ts, passed, given) || {
                // (as a graph: what a chain of lines passes can double with each line)
                let Ok(passed) = ts.rebuild_free_vars(passed.0, &mut |ts, _, i, under| {
                    let index = antt_terms::syntax::Ix(i + under + passed.1);
                    Ok::<_, std::convert::Infallible>(ts.add(Tm::Var(index)))
                });
                let [passed, given] = [passed, given].map(|it| self.as_shown(None, it));
                written_alike(ts, (passed, 0), given)
            }
        })?;
        if self.gives_way_to_a_bare_name(names, &used, (item, &name)) {
            return None;
        }
        let r = Ref {
            name,
            past: 0,
            private: false,
            rooted: false,
            written: Spelling::As(used.name.clone()),
            a_part: self.is_read_as_a_part(names, &used.name),
        };
        Some((r, used))
    }

    /// Whether `used` stands behind a named block of the text, and `item` has a bare name here.
    fn gives_way_to_a_bare_name(
        &self,
        names: &Names,
        used: &Used,
        (item, name): (Referent, &Arc<str>),
    ) -> bool {
        self.of.home.ways.has_blocks() && used.passes.is_empty() && used.name.contains('.') && {
            let r = self.reference(names, self.floor, 1, name.clone(), Some(item));
            let short = matches!(r.written, Spelling::As(_) | Spelling::From(_));
            short && r.past == 0 && !r.text().contains('.')
        }
    }

    /// The names that lines have brought for `item` at `levels`, which pass no more terms than are `given` (`all`: nor fewer) and which nothing hides. With each: how many
    /// names are open below the variables that its terms stand over, if those are in view.
    fn lines_that_may_name(
        &self,
        names: &Names,
        item: Referent,
        levels: &[antt_terms::level::Level],
        (given, all): (usize, bool),
    ) -> Vec<(Used, Option<u32>)> {
        let in_view = (self.scope - self.floor).min(self.leading);
        let may = |used: &Used| {
            let first = crate::show::first_name(&used.name);
            let hidden = (self.of.hiders.iter().chain(self.hidden)).any(|h| **h == *first)
                || names.held_from(first, self.floor) > 0;
            let count = given == used.terms.len() || !all && given > used.terms.len();
            !hidden && count && levels.starts_with(&used.levels)
        };
        let below = |used: Used| {
            let below = ((names.len() - self.floor) as u32).checked_sub(used.over);
            let below = below.filter(|_| used.over as usize <= in_view);
            (used, below)
        };
        let all = self.used_for(item).into_iter();
        all.filter(may).map(below).collect()
    }

    /// [`Copier::knowing_what_lines_pass`]'s answer, which is asked for once in a walk.
    fn used_for(&self, item: Referent) -> Vec<Used> {
        let Some(ask) = &self.of.used_by_lines else {
            return Vec::new();
        };
        let mut known = self.used_by_lines.borrow_mut();
        known.entry(item).or_insert_with(|| ask(item)).clone()
    }

    /// If `t` is an item that was declared under some of the blocks that the place lies in, applied to exactly what its bare name stands
    /// applied to at the place ([`Copier::inside_blocks`]): the item, its name (of a path constructor whose spelling is shared: its data
    /// type's, behind which it is written), its level arguments, and how many of those are the blocks' own.
    fn at_the_blocks_own(
        &self,
        names: &Names,
        t: TmId,
    ) -> Option<(Referent, Arc<str>, LevelArgs, usize)> {
        let (ts, g) = (self.ts, self.of.items);
        let silent = self.of.silent.as_ref()?;
        // (the blocks' variables in the spine are among the scope's first `leading`)
        let (mut head, mut given, most) = (t, 0, (self.scope - self.floor).min(self.leading));
        while let Tm::App(f, _) = ts.get(head) {
            if given == most {
                return None;
            }
            (head, given) = (f, given + 1);
        }
        let (item, name, level_args) = match ts.get(head) {
            Tm::Def(d, ls) => (Referent::Def(d), g.def(d)?.name.clone(), ls),
            Tm::DataTy(s, ls) => (Referent::Sort(s), self.sort_name(s), ls),
            Tm::RecordTy(r, ls) => (Referent::Record(r), g.record(r)?.name.clone(), ls),
            // (one whose name another data type has too is written behind its sort, whose name is then the one that can be hidden)
            Tm::PathCon(c, ls) => match self.con(c, names) {
                Item::Known(r) | Item::BySort(r, _) => (Referent::Con(c), r.name, ls),
                _ => return None,
            },
            _ => return None,
        };
        let (levels, variables) = silent(item);
        if (levels, variables) == (0, 0) || given != variables as usize {
            return None;
        }
        let mut spine = t;
        for k in (0..given).rev() {
            let (Tm::App(f, u), position) = (ts.get(spine), self.floor + k) else {
                unreachable!("the spine has that many arguments")
            };
            match ts.get(u) {
                Tm::Var(i) if names.len().checked_sub(1 + i.0 as usize) == Some(position) => {}
                _ => return None,
            }
            spine = f;
        }
        let own = |j: usize| own_level(&self.of.level_bounds, j as u32);
        let levels = levels as usize;
        if levels > level_args.len() || (0..levels).any(|j| ts.level_arg(level_args, j) != own(j)) {
            return None;
        }
        Some((item, name, level_args, levels))
    }

    /// The variable at the position `k`, if it is a variable of the `module _` blocks that is an operator and can be used in operator form at the
    /// place ([`Opened`], with no labels), and nothing nearer is spelled so. A function of its own, never inlined, as [`Self::opened_name`] is.
    #[inline(never)]
    fn parameter_as_an_operator(&self, names: &Names, k: usize) -> Option<Opened> {
        // (few variables have a hole in their names)
        if !names[k].contains(crate::atoms::HOLE) {
            return None;
        }
        let (ask, answer) = self.of.opened.as_ref()?;
        let at = k.checked_sub(self.floor)?;
        // (the blocks' variables are among the scope's first `leading`)
        if at >= (self.scope - self.floor).min(self.leading) {
            return None;
        }
        let head = OpenedHead::Variable(at as u32);
        let o = (answer.get_or_init(ask).iter())
            .find(|o| o.labels.is_empty() && o.head == head && *o.name == *names[k])?;
        let hidden = names.held_from(&o.name, k + 1) > 0
            || (self.of.hiders.iter().chain(self.hidden)).any(|h| **h == *o.name);
        (!hidden).then(|| o.clone())
    }

    /// The name that an `open` line in force at the place gave the projection `t`, if one did and nothing hides the name here
    /// ([`Copier::knowing_the_opened`]). A function of its own, never inlined: [`Self::go`]'s frame is paid once for each level of a
    /// term.
    #[inline(never)]
    fn opened_name(&self, names: &Names, t: TmId) -> Option<Opened> {
        let (ask, answer) = self.of.opened.as_ref()?;
        let table = answer.get_or_init(ask);
        let o = (self.opened_from_that_very_value(names, t, table))
            .or_else(|| self.opened_from_a_value_that_unfolds_alike(names, t, table))?;
        // (an implicit argument is written as one only where the field's telescope is known)
        let told = || self.telescope_of(self.item_at_the_head(names.len(), t)?.0);
        if o.implicit && told().is_none() {
            return None;
        }
        // (below the floor stand no variables, but the spellings that the term's own items keep for themselves)
        // (a name that equals a name part of an operator in scope IS the part: a variable may be such an operator)
        let hides = |h: &str| *h == *o.name || crate::atoms::atoms(h).any(|p| *p == *o.name);
        // (of the names in view, those of that very spelling and those with a hole are found without a look through them all)
        // (a path that a host lends, `x.old`, is read through its first name)
        let another = o.name.split_once('.').is_some_and(|(x, _)| {
            let (at, most) = (o.through.map(|k| k as usize), self.scope - self.floor);
            at.is_some_and(|k| k >= most.min(self.leading) || *names[self.floor + k] != *x)
                || names.held_from(x, self.floor + at.map_or(0, |k| k + 1)) > 0
                || (self.of.hiders.iter().chain(self.hidden)).any(|h| **h == *x)
        });
        let hidden = another
            || names.held_from(&o.name, self.floor) > 0
            || names.holed_from(self.floor).any(hides)
            || (self.of.hiders.iter().chain(self.hidden)).any(|h| hides(h));
        (!hidden).then(|| o.clone())
    }

    /// `t` as the field that an `open` line in force has named, at the arguments that are left, if its head and first arguments are what the name comes to
    /// and the name can be written here. Of several names, one that fits as it stands, then the one that takes the most arguments. `begins`: [`Self::begins`].
    #[inline(never)]
    fn as_an_opened_field(&self, names: &Names, t: TmId, begins: bool) -> Option<TmId> {
        let (ts, (ask, answer)) = (self.ts, self.of.opened.as_ref()?);
        if self.behind_a_name || self.spine.as_ref().is_some_and(|(part, _)| *part == t) {
            return None;
        }
        // the spine's parts, the whole first
        let function = |part: &TmId| match ts.get(*part) {
            Tm::App(f, _) => Some(f),
            _ => None,
        };
        let head = std::iter::successors(Some(t), function).last()?;
        let its_head = |it: &ComesTo| match (ts.get(head), ts.get(it.head.0)) {
            (Tm::Def(d, _), Tm::Def(e, _)) => d == e,
            (Tm::Proj(_, f), Tm::Proj(_, g)) => f == g,
            (Tm::DataTy(d, _), Tm::DataTy(e, _)) => d == e,
            (Tm::RecordTy(d, _), Tm::RecordTy(e, _)) => d == e,
            _ => false,
        };
        let a_type = matches!(ts.get(head), Tm::DataTy(..) | Tm::RecordTy(..));
        (a_type && !begins || matches!(ts.get(head), Tm::Def(..) | Tm::Proj(..))).then_some(())?;
        let table = answer.get_or_init(ask);
        let all = (self.comes_to).get_or_init(|| table.iter().map(|o| self.comes_to(o)).collect());
        let mut fit: Vec<(&Opened, &ComesTo)> = (table.iter().zip(all))
            .filter_map(|(o, it)| Some((o, it.as_ref().filter(|it| its_head(it))?)))
            .collect();
        (!fit.is_empty()).then_some(())?;
        // (an operator keeps its calls, unless the line's name is spelled like it)
        let whole = match ts.get(head) {
            Tm::Def(d, _) => self.of.items.def(d).map(|it| it.name.clone()),
            Tm::DataTy(s, _) => Some(self.sort_name(s)),
            Tm::RecordTy(r, _) => self.of.items.record(r).map(|it| it.name.clone()),
            _ => self.opened_name(names, head).map(|it| it.name),
        };
        let named = whole.is_some() && matches!(ts.get(head), Tm::Proj(..));
        let own = whole.as_ref().and_then(|it| it.rsplit('.').next());
        let operator = own.filter(|own| own.contains(crate::atoms::HOLE));
        fit.retain(|(o, _)| operator.is_none_or(|own| *own == *o.name));
        fit.sort_by_key(|(_, it)| std::cmp::Reverse(it.arguments.len()));
        let parts: Vec<TmId> = std::iter::successors(Some(t), function).collect();
        let argument = |part: &TmId| match ts.get(*part) {
            Tm::App(_, u) => u,
            _ => unreachable!("all parts but the last are applications"),
        };
        let had = self.binders.borrow().len();
        let fold = |&(o, it): &(&Opened, &ComesTo)| {
            self.binders.borrow_mut().truncate(had);
            let left = (parts.len() - 1).checked_sub(it.arguments.len())?;
            let (mut room, first) = (ALIKE, &parts[left..parts.len() - 1]);
            let here = Under::First(names.len() - self.floor);
            let mut alike = |u, it: &Closure| self.alike((u, here), *it, &mut room);
            // (Not folded: a call shown alone, a type with no argument left, a field that has a name already, a part shown as written.)
            if left == 0 && (a_type || Some(t) == self.alone)
                || first.is_empty() && named
                || (self.of.as_written.iter()).any(|it| parts[left..].contains(&it.0))
                || !alike(head, &it.head)
                || !(first.iter().zip(&it.arguments)).all(|(part, it)| alike(argument(part), it))
            {
                return None;
            }
            let field = self.field_named(names, o)?;
            self.opened_name(names, field)?;
            // (A call that may leave an argument out stays, since the field would write it. So does one that stops before an argument that the field has in braces.)
            let in_braces = |head, from: usize| {
                let item = self.item_at_the_head(names.len(), head);
                item.is_some_and(|(item, _, skip)| {
                    let implicit = |it: &Position| matches!(it, Position::Implicit { .. });
                    (self.telescope_of(item))
                        .is_some_and(|all| all.iter().skip(skip + from).any(implicit))
                })
            };
            let applied = |f, part| ts.add(Tm::App(f, argument(part)));
            (!in_braces(head, first.len()) && !in_braces(field, left))
                .then(|| parts[..left].iter().rev().fold(field, applied))
        };
        let folded = self.as_they_stand_first(|| fit.iter().find_map(fold));
        self.binders.borrow_mut().truncate(had);
        folded
    }

    /// Under more binders than `around`.
    fn under(
        &self,
        around: Under,
        given: Vec<Option<Closure>>,
        levels: Option<Vec<antt_terms::level::Level>>,
    ) -> Under {
        let mut all = self.binders.borrow_mut();
        all.push(Binders {
            given,
            levels,
            around,
        });
        Under::Binders(all.len() - 1)
    }

    /// What is put for `t`, if it is a variable under [`Binders`]; else `t`. `None` for a λ that η drops.
    fn meant_by(&self, mut t: Closure) -> Option<Closure> {
        let all = self.binders.borrow();
        while let (Tm::Var(i), Under::Binders(mut at)) = (self.ts.get(t.0), t.1) {
            let mut passed = 0;
            t = loop {
                if let Some(given) = all[at].given.get(i.0 as usize - passed) {
                    break (*given)?;
                }
                passed += all[at].given.len();
                match all[at].around {
                    Under::Binders(around) => at = around,
                    Under::First(n) => break (t.0, Under::First(n + passed)),
                }
            };
        }
        Some(t)
    }

    /// `l`, a level of a term that stands `under`, as the place has it.
    fn level_under(
        &self,
        l: antt_terms::level::Level,
        mut under: Under,
    ) -> Option<antt_terms::level::Level> {
        use antt_terms::level::Level;
        let all = self.binders.borrow();
        while let Under::Binders(at) = under {
            if let Some(levels) = &all[at].levels {
                let (constant, summands) = l.summands();
                let constant = Level::constant(u32::try_from(constant).ok()?);
                return summands.iter().try_fold(constant, |sum, &(p, n)| {
                    Some(sum.max(&levels.get(p.0 as usize)?.plus(u32::try_from(n).ok()?)?))
                });
            }
            under = all[at].around;
        }
        Some(l)
    }

    /// The definition whose value the line of `o` opened, with how many levels and variables of the blocks it takes. `None` also if it takes other levels.
    fn value_opened(&self, o: &Opened) -> Option<(DefId, u32, usize)> {
        let OpenedHead::Def(d) = o.head else {
            return None;
        };
        let (levels, variables) =
            (self.of.silent.as_ref()).map_or((0, 0), |of| of(Referent::Def(d)));
        (o.names_calls && self.of.items.def(d)?.level_params == levels).then_some((
            d,
            levels,
            variables as usize,
        ))
    }

    /// The projection that `o` stands for, if the blocks' variables that it takes are in scope.
    fn field_named(&self, names: &Names, o: &Opened) -> Option<TmId> {
        let (ts, (d, levels, variables)) = (self.ts, self.value_opened(o)?);
        (variables <= (self.scope - self.floor).min(self.leading)).then_some(())?;
        let own = |j| ts.level(own_level(&self.of.level_bounds, j));
        let head = ts.add(Tm::Def(
            d,
            ts.level_args(&Vec::from_iter((0..levels).map(own))),
        ));
        let value = (0..variables).fold(head, |f, k| {
            let index = (names.len() - self.floor - 1 - k) as u32;
            ts.add(Tm::App(f, ts.add(Tm::Var(antt_terms::syntax::Ix(index)))))
        });
        Some((o.labels.iter()).fold(value, |of, label| ts.add(Tm::Proj(of, ts.name(label)))))
    }

    /// The call that `o` comes to, if its line's value unfolds everywhere to a record literal that holds the field. `λ x. f x` counts as `f`.
    fn comes_to(&self, o: &Opened) -> Option<ComesTo> {
        let (ts, (d, _, variables)) = (self.ts, self.value_opened(o)?);
        let mut value = (self.of.definitions.as_ref()?)(d, Part::Body)?;
        for _ in 0..variables {
            let (Tm::Lam(_, body) | Tm::ILam(_, body) | Tm::CLam(_, body)) = ts.get(value) else {
                return None;
            };
            value = body;
        }
        let labels = o.labels.iter().rev().map(|it| (ts.name(it), Vec::new()));
        let value = (value, Under::First(variables));
        let ((mut call, around), mut arguments) = (self.reduced(value, labels.collect())?, vec![]);
        // (the λs by their places among the binders, which count the `let`s that keep their annotations)
        let (mut own, mut binders) = (Vec::new(), 0);
        while let Tm::Lam(_, body) = ts.get(call) {
            own.push(binders);
            (call, binders) = match ts.get(body) {
                Tm::Let(.., under) if self.keeps_an_annotation(body) => (under, binders + 2),
                _ => (body, binders + 1),
            };
        }
        for k in own.into_iter().rev() {
            let variable = Tm::Var(antt_terms::syntax::Ix(binders - 1 - k));
            match ts.get(call) {
                Tm::App(f, x) if ts.get(x) == variable => call = f,
                _ => return None,
            }
        }
        let mut head = (call, self.under(around, vec![None; binders as usize], None));
        // (the arguments that come later stand earlier in the list)
        for _ in 0..ALIKE {
            head = match ts.get(head.0) {
                Tm::App(f, u) => {
                    arguments.push((u, head.1));
                    (f, head.1)
                }
                Tm::Var(_) if matches!(head.1, Under::Binders(_)) => self.meant_by(head)?,
                Tm::Proj(..) if let Some(field) = self.reduced(head, Vec::new()) => field,
                _ => return Some(ComesTo { head, arguments }),
            };
        }
        None
    }

    /// What the outermost projection comes to, which is applied to nothing. `waits`: projections that wait for `t`, the outermost first, each with its arguments.
    /// `None`: definitions that unfold everywhere, β and projections do not lead to a literal that holds it.
    fn reduced(&self, mut t: Closure, mut waits: Vec<(Name, Vec<Closure>)>) -> Option<Closure> {
        let (ts, mut arguments) = (self.ts, Vec::new());
        for _ in 0..ALIKE {
            t = match ts.get(t.0) {
                Tm::App(f, u) => {
                    arguments.push((u, t.1));
                    (f, t.1)
                }
                Tm::Var(_) if matches!(t.1, Under::Binders(_)) => self.meant_by(t)?,
                Tm::Proj(of, label) => {
                    waits.push((label, std::mem::take(&mut arguments)));
                    (of, t.1)
                }
                Tm::Def(d, at) => {
                    let levels = (0..at.len()).map(|j| self.level_under(ts.level_arg(at, j), t.1));
                    let levels = Some(levels.collect::<Option<_>>()?);
                    let body = (self.of.definitions.as_ref()?)(d, Part::Body)?;
                    (body, self.under(Under::First(0), Vec::new(), levels))
                }
                Tm::Lam(_, body) | Tm::ILam(_, body) | Tm::CLam(_, body) => {
                    (body, self.under(t.1, vec![Some(arguments.pop()?)], None))
                }
                Tm::Let(_, _, value, body) => {
                    (body, self.under(t.1, vec![Some((value, t.1))], None))
                }
                Tm::Rec(fields) if arguments.is_empty() => {
                    let label;
                    (label, arguments) = waits.pop()?;
                    let mut fields = (0..fields.len()).map(|k| ts.field(fields, k));
                    let value = (fields.find(|it| it.0 == label)?.1, t.1);
                    if waits.is_empty() {
                        return arguments.is_empty().then_some(value);
                    }
                    value
                }
                _ => return None,
            };
        }
        None
    }

    /// The line of `table` that opened the very value from which `t` projects, by those labels.
    fn opened_from_that_very_value<'o>(
        &self,
        names: &Names,
        t: TmId,
        table: &'o [Opened],
    ) -> Option<&'o Opened> {
        let ts = self.ts;
        let most = table.iter().map(|o| o.labels.len()).max()?;
        // the labels, the last first, and what they are projected from
        let (mut base, mut labels) = (t, Vec::new());
        while let Tm::Proj(u, f) = ts.get(base) {
            if labels.len() == most {
                return None;
            }
            labels.push(ts.name_str(f));
            base = u;
        }
        let head = match (ts.get(base), self.at_the_blocks_own(names, base)) {
            // (the blocks' variables are among the scope's first `leading`)
            (Tm::Var(i), _) => {
                let k = (names.len().checked_sub(1 + i.0 as usize)?).checked_sub(self.floor)?;
                if k >= (self.scope - self.floor).min(self.leading) {
                    return None;
                }
                OpenedHead::Variable(k as u32)
            }
            (_, Some((Referent::Def(d), _, given, own))) if given.len() == own => {
                OpenedHead::Def(d)
            }
            (Tm::Def(d, given), None)
                if given.is_empty() && !self.of_the_blocks(Referent::Def(d)) =>
            {
                OpenedHead::Def(d)
            }
            _ => return None,
        };
        table.iter().find(|o| {
            o.head == head && o.labels.len() == labels.len() && o.labels.iter().rev().eq(&labels)
        })
    }

    /// The body of `d` under its λs, and how many they are, if antt generated the name of `d`, `hint.@generated`, and `d` unfolds everywhere. An
    /// `open` line makes such a definition of a value that is a call, `open g x use {…}`, closed over the variables of the blocks around the line.
    /// No text can write the name. Whoever answers [`Copier::reading_definitions`]'s question notes the look at the body.
    fn value_of_an_open(&self, d: DefId) -> Option<(TmId, usize)> {
        Made::Generated.above(&self.of.items.def(d)?.name)?;
        let (mut body, mut under) = ((self.of.definitions.as_ref()?)(d, Part::Body)?, 0);
        while let Tm::Lam(_, b) = self.ts.get(body) {
            (body, under) = (b, under + 1);
        }
        Some((body, under))
    }

    /// The line of `table` whose value is a definition that the line itself made ([`Self::value_of_an_open`]), if `t` projects by the line's labels from a term that is
    /// ALIKE ONCE BOTH ARE UNFOLDED. Each such line has a definition of its own. So two blocks, or two files, that open
    /// `(notation 𝓟)` mean two definitions by `∗`, which unfold to one term everywhere. What is compared: the line's value at the blocks' own variables, and the
    /// subject: unfolded if it is such a definition at arguments, else as it stands. Node by node, implicit arguments and levels too ([`Self::alike`]).
    #[inline(never)]
    fn opened_from_a_value_that_unfolds_alike<'o>(
        &self,
        names: &Names,
        t: TmId,
        table: &'o [Opened],
    ) -> Option<&'o Opened> {
        let ts = self.ts;
        let own = |j: usize| own_level(&self.of.level_bounds, j as u32);
        let unfolds_alike = |o: &&Opened| {
            let OpenedHead::Def(d) = o.head else {
                return false;
            };
            // the subject: what stands under the line's labels
            let mut subject = t;
            for label in o.labels.iter().rev() {
                match ts.get(subject) {
                    Tm::Proj(u, f) if *ts.name_str(f) == **label => subject = u,
                    _ => return false,
                }
            }
            let Some((value, variables)) = self.value_of_an_open(d) else {
                return false;
            };
            // (the blocks' variables are among the scope's first `leading`)
            if variables > (self.scope - self.floor).min(self.leading) {
                return false;
            }
            // the subject's arguments, the last first
            let (mut head, mut given) = (subject, Vec::new());
            while let Tm::App(f, u) = ts.get(head) {
                given.push(u);
                head = f;
            }
            let unfolded = match ts.get(head) {
                // (at its own level parameters alone: no level is put for another here)
                Tm::Def(h, ls) if (0..ls.len()).all(|j| ts.level_arg(ls, j) == own(j)) => self
                    .value_of_an_open(h)
                    .filter(|(_, under)| *under == given.len()),
                _ => None,
            };
            let (here, had) = (
                Under::First(names.len() - self.floor),
                self.binders.borrow().len(),
            );
            let subject = match unfolded {
                Some((body, _)) => {
                    let given = given.iter().map(|u| Some((*u, here))).collect();
                    (body, self.under(Under::First(0), given, None))
                }
                None => (subject, here),
            };
            let alike = self.alike(subject, (value, Under::First(variables)), &mut { ALIKE });
            self.binders.borrow_mut().truncate(had);
            alike
        };
        self.as_they_stand_first(|| table.iter().find(unfolds_alike))
    }

    /// What `find` finds while [`Self::alike`] takes no projection for its value; failing that, while it may do so a few times. Not for a term that is not written.
    fn as_they_stand_first<T>(&self, find: impl Fn() -> Option<T>) -> Option<T> {
        let outer = self.may_reduce.replace(0);
        let found = find().or_else(|| {
            self.may_reduce.set(REDUCED);
            (!self.behind_a_name).then(find).flatten()
        });
        self.may_reduce.set(outer);
        found
    }

    /// Whether two terms are the same, node by node, each read under what its variables stand for. Only variables, applications, projections and named items are
    /// compared: `false` of anything else, a binder or a constructor say, and where `room` runs out. A projection that is not alike as it stands counts as the field's value, if a literal holds that.
    fn alike(&self, a: Closure, b: Closure, room: &mut u32) -> bool {
        if self.of.stack.exhausted() {
            stack_exhausted(self.of.stack);
        }
        let ts = self.ts;
        let Some(left) = room.checked_sub(1) else {
            return false;
        };
        *room = left;
        let (Some(a), Some(b)) = (self.meant_by(a), self.meant_by(b)) else {
            return false;
        };
        let position = |i: antt_terms::syntax::Ix, under: &Under| match under {
            Under::First(n) => n.checked_sub(1 + i.0 as usize),
            Under::Binders(_) => None,
        };
        let levels = |ls: LevelArgs, ms: LevelArgs| {
            ls.len() == ms.len()
                && (0..ls.len()).all(|j| {
                    let l = self.level_under(ts.level_arg(ls, j), a.1);
                    l.is_some() && l == self.level_under(ts.level_arg(ms, j), b.1)
                })
        };
        let mut both = |x, y| self.alike((x, a.1), (y, b.1), room);
        let as_they_stand = match (ts.get(a.0), ts.get(b.0)) {
            (Tm::Var(i), Tm::Var(j)) => {
                let (i, j) = (position(i, &a.1), position(j, &b.1));
                i.is_some() && i == j
            }
            (Tm::App(f, x), Tm::App(g, y)) => both(f, g) && both(x, y),
            (Tm::Proj(x, f), Tm::Proj(y, g)) => f == g && both(x, y),
            (Tm::Def(d, ls), Tm::Def(e, ms)) => d == e && levels(ls, ms),
            (Tm::DataTy(d, ls), Tm::DataTy(e, ms)) => d == e && levels(ls, ms),
            (Tm::RecordTy(d, ls), Tm::RecordTy(e, ms)) => d == e && levels(ls, ms),
            (Tm::PathCon(d, ls), Tm::PathCon(e, ms)) => d == e && levels(ls, ms),
            _ => false,
        };
        let field = |it: &Closure| match ts.get(it.0) {
            Tm::Proj(..) => {
                // (a field of a variable costs nothing)
                let mut head = *it;
                while let Tm::Proj(of, _) | Tm::App(of, _) = ts.get(head.0) {
                    head = self.meant_by((of, head.1))?;
                }
                (!matches!(ts.get(head.0), Tm::Var(_))).then_some(())?;
                self.may_reduce.set(self.may_reduce.get().checked_sub(1)?);
                self.reduced(*it, Vec::new())
            }
            _ => None,
        };
        as_they_stand
            || *room != 0
                && match (field(&a), field(&b)) {
                    (None, None) => false,
                    (x, y) => self.alike(x.unwrap_or(a), y.unwrap_or(b), room),
                }
    }

    /// How large `t` is as a tree, and whether something stands in it that is always written. A term can be a graph whose tree is far larger,
    /// so each node is looked at once in a walk, however many places it stands at. In stack that does not grow with the term.
    fn weigh(&mut self, t: TmId) -> Weight {
        let ts = self.ts;
        let mut weighed = std::mem::take(&mut self.weighed);
        // (a node, and whether its parts have been weighed)
        let mut work = vec![(t, false)];
        while let Some((node, parts_weighed)) = work.pop() {
            if weighed.contains_key(&node) {
                continue;
            }
            if !parts_weighed {
                work.push((node, true));
                ts.each_child(node, &mut |part| work.push((part, false)));
                continue;
            }
            // (as [`always_shown`] reads a copy: a level is copied as its text)
            let mut weight = Weight {
                tree: 1,
                always_shown: match ts.get(node) {
                    Tm::Meta(_) => true,
                    Tm::Type(l) => self.level(&ts.get_level(l)).contains('?'),
                    Tm::Def(_, ls)
                    | Tm::PathCon(_, ls)
                    | Tm::DataTy(_, ls)
                    | Tm::RecordTy(_, ls)
                    | Tm::Elim(_, ls) => self.levels(ls).iter().any(|l| l.contains('?')),
                    _ => false,
                },
            };
            ts.each_child(node, &mut |part| {
                let part = weighed[&part];
                weight.tree = weight.tree.saturating_add(part.tree);
                weight.always_shown |= part.always_shown;
            });
            weighed.insert(node, weight);
        }
        self.weighed = weighed;
        self.weighed[&t]
    }

    /// Of `u`, an implicit argument that the arguments beside it tell: the size of its tree, if nothing in it is always written, so that it is left out and takes none of the
    /// display's room ([`Self::left_out`]). `None` in a copy without a cap, which has no room to keep, or that shows such arguments; inside an argument that is left out, which was weighed whole; and
    /// where something in `u` is always written, so that `u` is written too.
    fn takes_no_room(&mut self, u: TmId) -> Option<usize> {
        if self.left.is_none() || self.in_what_is_left_out || self.of.shows_implicits {
            return None;
        }
        let weight = self.weigh(u);
        (!weight.always_shown).then_some(weight.tree)
    }

    /// The copy of `u`, the argument at the implicit position `x`, which is left out; `tree`: [`Self::takes_no_room`]'s answer.
    ///
    /// What the surface's text leaves out takes none of a capped display's room. If it did, a nest of calls whose implicit arguments hold one another,
    /// with a text of 89 bytes and a tree of 65,608 nodes, would use the room up inside an implicit argument. Whatever holds a [`Node::Cut`] is written, so the text would
    /// have every implicit argument in it, and be cut. What bounds the walk instead: such arguments are copied, for whoever writes a term in full
    /// ([`Term::with_every_implicit_written`]), and their copies have a room of their own among them ([`Self::spare`]). One whose
    /// tree is larger than what is left of it is not copied ([`Node::Uncopied`]). A copy can be larger than its term, since a name that cannot be written is unfolded
    /// ([`Self::meant`]): so it is the copy's nodes that are counted, and where they use the room up the rest of it is not copied either. A function of its own, never
    /// inlined: [`Self::go`]'s frame is paid once for each level of a term.
    #[inline(never)]
    fn left_out(
        &mut self,
        names: &mut Names,
        read_by: Option<Box<ReadBy>>,
        u: TmId,
        x: ImplicitName,
        tree: usize,
    ) -> NodeId {
        let from = self.nodes.len();
        if tree > self.spare {
            let uncopied = self.add(Node::Uncopied);
            return self.add(Node::Implicit(x, uncopied, true));
        }
        let left = self.left.replace(self.spare);
        self.in_what_is_left_out = true;
        self.read_by = read_by;
        let u = self.go(names, u);
        self.in_what_is_left_out = false;
        self.spare = self.left.unwrap_or(0);
        // (Should the copy hold what its term does not, it is written, and takes its room.)
        let told = self.none_always_shown_since(from);
        self.left = match told {
            true => left,
            false => left.map(|left| left.saturating_sub(self.nodes.len() - from)),
        };
        self.implicit_argument(from, x, u, told)
    }

    /// The node for `u`, the copy of an argument at the implicit position `x`, which is the nodes from `from` on. `told`: the arguments beside it tell it, so it is left out. It is
    /// left out too if no text can write it ([`Self::writes_what_the_text_hides`]), and then in a full print as well: for that the application to it is marked, which must be the
    /// node that the caller makes next.
    #[inline(never)]
    fn implicit_argument(&mut self, from: usize, x: ImplicitName, u: NodeId, told: bool) -> NodeId {
        // (asked before the argument's variables are marked as not written)
        let no_text_writes_it = self.writes_what_the_text_hides(from);
        if told || no_text_writes_it {
            self.not_written(from);
        }
        let argument = self.add(Node::Implicit(x, u, told));
        // (the mark stays in a full print, as a proof's does: [`Term::with_every_implicit_written`])
        if no_text_writes_it {
            self.the_next_node_is_quiet();
        }
        argument
    }

    fn level(&self, l: &antt_terms::level::Level) -> Level {
        if self.of.whole_levels_blank {
            // (a level metavariable is known by its name, as in `always_shown`)
            let open = |a: antt_terms::level::LevelParam| {
                (self.of.level_names.get(a.0 as usize)).is_some_and(|name| name.starts_with('?'))
            };
            let summands = l.summands().1;
            let lowest = (summands.iter().filter(|(a, _)| open(*a))).map(|(_, offset)| *offset);
            if let Some(lowest) = lowest.min()
                && (summands.iter()).any(|(a, offset)| !open(*a) && *offset < lowest)
            {
                return "_".into();
            }
        }
        // (the last first, since its bound may name an earlier one)
        let mut short = None;
        for (p, least) in self.of.level_bounds.iter().rev() {
            short = above_a_bound(short.as_ref().unwrap_or(l), *p, least).or(short);
        }
        let l = short.as_ref().unwrap_or(l);
        l.show_with(&|a| match self.of.level_names.get(a.0 as usize) {
            Some(n) => match self.of.names {
                Some(write) if !self.of.levels_written => write(n).into_owned(),
                // (no writer: the same default as `Printer::q`, which quotes a level name that is a number)
                None if !self.of.levels_written => crate::print::as_it_is(n).into_owned(),
                _ => n.to_string(),
            },
            None => match self.of.spare_levels {
                Some(name) => name(a.0 - self.of.level_names.len() as u32),
                None => format!("α{}", a.0),
            },
        })
        .into()
    }

    fn levels(&self, args: LevelArgs) -> Box<[Level]> {
        self.levels_after(0, args)
    }

    fn levels_after(&self, passed: usize, args: LevelArgs) -> Box<[Level]> {
        (passed..args.len())
            .map(|i| self.level(&self.ts.level_arg(args, i)))
            .collect()
    }

    fn sort_name(&self, s: antt_terms::syntax::SortRef) -> Arc<str> {
        match (self.of.items.data(s.data)).and_then(|d| d.sorts.get(s.sort as usize)) {
            Some(sd) => sd.name.clone(),
            None => format!("<data #{}.{}>", s.data.0, s.sort).into(),
        }
    }

    /// Whether another constructor has `c`'s name where the term is shown.
    fn is_shared(&self, c: ConRef) -> bool {
        let named = || Some(&self.of.items.data(c.data)?.cons.get(c.con as usize)?.name);
        self.of.items.con_name_shared(c)
            || named().is_some_and(|name| self.of.home.shares_with_the_header(name))
    }

    /// The path through a module that passes `c` on, if its data type is out of reach and no other constructor has its whole name.
    fn path_past_its_type(&self, c: ConRef) -> Option<Arc<str>> {
        let con = self.of.items.data(c.data)?.cons.get(c.con as usize)?;
        let way = (self.of.out_of_reach.as_ref()).filter(|_| !self.of.items.con_name_shared(c))?;
        let (data, sort) = (c.data, con.sort);
        let sort = way(&self.sort_name(SortRef { data, sort }))?;
        match sort.is_out_of_reach().then(|| way(&con.name))?? {
            Spelling::Through(path) => Some(path),
            _ => None,
        }
    }

    fn con(&self, c: ConRef, names: &Names) -> Item {
        let g = self.of.items;
        let free = |text: &str| {
            let first = crate::show::first_name(text);
            names.held_from(first, self.floor) == 0
                && !(self.of.hiders.iter().chain(self.hidden)).any(|h| **h == *first)
        };
        let used = (self.used_for(Referent::Con(c)).into_iter()).find(|it| free(&it.name));
        let gives_way = |it: &Used, name| {
            !self.is_shared(c) && self.gives_way_to_a_bare_name(names, it, (Referent::Con(c), name))
        };
        let its_type = |sort| {
            let sort = SortRef { data: c.data, sort };
            let name = self.sort_name(sort);
            let mut r = self.reference(names, self.floor, 1, name, Some(Referent::Sort(sort)));
            if r.written.is_out_of_reach() {
                let by_lines = self.used_for(Referent::Sort(sort)).into_iter();
                let texts = self.of.home.texts_before_a_constructor(&r.name);
                let mut texts = texts.map(Arc::from).chain(by_lines.map(|it| it.name));
                if let Some(text) = texts.find(|it| free(it)) {
                    (r.written, r.past, r.rooted) = (Spelling::As(text), 0, false);
                } else if let Spelling::OutOfReach(ways) = &r.written
                    && let Some(path) = ways.first().map(Applying::path)
                {
                    r = self.through(names, r, &path);
                }
            }
            r
        };
        match (g.data(c.data)).and_then(|d| Some((d, d.cons.get(c.con as usize)?))) {
            Some((_, cd)) if let Some(used) = used.filter(|it| !gives_way(it, &cd.name)) => {
                Item::Known(Ref {
                    name: cd.name.clone(),
                    past: 0,
                    private: false,
                    rooted: false,
                    a_part: self.is_read_as_a_part(names, &used.name),
                    written: Spelling::As(used.name),
                })
            }
            // (behind its data type, as below, if another constructor in view has its name: the mark then tells which one is meant)
            Some((d, cd)) if self.unwritable(Referent::Con(c), &cd.name) => {
                match self.is_shared(c) {
                    true => {
                        let sort = d.sorts[cd.sort as usize].name.clone();
                        Item::BySort(Self::marked(sort), cd.name.clone())
                    }
                    false => Item::Known(Self::marked(cd.name.clone())),
                }
            }
            Some((_, cd)) if self.is_shared(c) => {
                let sort = its_type(cd.sort);
                let past = || self.path_past_its_type(c);
                match sort.written.is_out_of_reach().then(past).flatten() {
                    Some(path) => {
                        let name = cd.name.clone();
                        Item::Known(self.through(names, Ref { name, ..sort }, &path))
                    }
                    None => Item::BySort(sort, cd.name.clone()),
                }
            }
            Some((_, cd)) => {
                let own = self.reference(
                    names,
                    self.floor,
                    1,
                    cd.name.clone(),
                    Some(Referent::Con(c)),
                );
                // (A nearer name hides a constructor of the reader's own module. It would be written whole, which is read there
                // but long. `N.c` is read there too: so behind its data type, if no name
                // that is known here hides that. One that the header brings stays whole, which is read. With no module set nothing is short, and
                // the name is marked `c@1`.)
                let short = self.of.home.short(&cd.name);
                if own.past > 0 && short.len() < cd.name.len() {
                    let sort = its_type(cd.sort);
                    if sort.past == 0 {
                        return Item::BySort(sort, cd.name.clone());
                    }
                }
                // (No path leads to the constructor's module, and nothing passes the constructor on. Behind its data type it is read wherever the
                // type is: so behind that, if the type fares better.)
                if own.written.is_out_of_reach() {
                    let sort = its_type(cd.sort);
                    if !sort.written.is_out_of_reach() && sort.past == 0 {
                        return Item::BySort(sort, cd.name.clone());
                    }
                }
                Item::Known(own)
            }
            None => Item::Lost(format!("<con #{}.{}>", c.data.0, c.con).into()),
        }
    }

    /// [`Self::con`] for the node that is made next, where a type is expected, with what is noted of that node.
    fn con_that_is_made_next(&mut self, c: ConRef, names: &Names) -> Item {
        let item = self.con(c, names);
        // (In its own module one writes such a constructor by its own name, and the type that is expected chooses among those that
        // share it. Not where a nearer name hides it. Whether this is its own module is asked where it is
        // written out: `show.rs`.)
        if let Item::BySort(sort, name) = &item
            && !sort.private
        {
            let own = self.reference(names, self.floor, 1, name.clone(), Some(Referent::Con(c)));
            let next = NodeId(self.nodes.len() as u32);
            if own.past == 0 && !self.of.home.a_block_keeps(name) {
                self.quiet.push(next);
            }
            // (A word that is a part of an operator's name is noted, so that it is written `(x)`; so is a name in its named block. `From` and `ByName` are the own module's ways to write it.
            // `As` is a name that the header brings, which may be the other type's constructor.)
            let in_a_block = matches!(own.written, Spelling::From(at) if at as usize > self.of.home.prefix.len());
            if (own.a_part || in_a_block)
                && matches!(own.written, Spelling::From(_) | Spelling::ByName)
            {
                self.by_their_own_names.push((next, own));
            }
        }
        item
    }

    /// The copy of `t`, which the constructor `c` heads, if `c`'s type is shaped like the natural numbers
    /// ([`unary_shape`]) and `t` is its zero or a successor. Successors on the zero are one node, a numeral.
    /// Successors on anything else are copied one by one, as any constructor is, but by a loop: such a term is
    /// as deep as a number is large.
    fn successors(&mut self, names: &mut Names, c: ConRef, t: TmId) -> Option<NodeId> {
        let (zero, suc) = unary_shape(self.of.items.data(c.data)?)?;
        let [zero, suc] = [zero, suc].map(|con| ConRef { data: c.data, con });
        let (mut value, mut under) = (0u64, t);
        let closed = loop {
            match self.ts.get(under) {
                Tm::Con(k, args) if k == suc && args.len() == 1 => {
                    value += 1;
                    under = self.ts.arg(args, 0);
                }
                Tm::Con(k, args) => break k == zero && args.is_empty(),
                _ => break false,
            }
        };
        if closed {
            let items = Box::new([zero, suc].map(|con| self.con(con, names)));
            return Some(self.add(Node::Numeral(value.to_string().into(), items)));
        }
        if value == 0 {
            return None;
        }
        let mut id = self.go(names, under);
        let item = self.con(suc, names);
        for _ in 0..value {
            id = self.add(Node::Con(item.clone(), Box::new([id])));
            if let Some(referents) = &mut self.referents {
                referents.push((id, Referent::Con(suc)));
            }
        }
        Some(id)
    }

    /// [`Copier::naming_what_only_a_call_mentions`], of the binder that comes after `names`. The levels do not count the `let`s of [`Binding`].
    fn a_call_may_name_the_next(&self, names: &Names) -> bool {
        let level = names.len() - self.floor - self.lets_entered;
        self.calls.is_some() && (self.of.named_for_calls).contains(&level)
    }

    /// Whether the `Pi` node `t`'s codomain mentions its variable: one pass over the spine of Π's that begins
    /// at `t`, the first time any node of it is asked.
    fn pi_binder_used(&mut self, t: TmId) -> bool {
        if let Some(&u) = self.pi_uses.get(&t) {
            return u;
        }
        let ts = self.ts;
        let mut spine: Vec<(TmId, TmId)> = Vec::new();
        let mut cur = t;
        while let Tm::Pi(_, a, b) = ts.get(cur) {
            spine.push((cur, a));
            cur = b;
        }
        let n = spine.len();
        let mut used = vec![false; n];
        let free = &mut self.free;
        let mut mark = |under: usize, sub: TmId| {
            for k in free.of(ts, sub, under as u32).0 {
                if (k as usize) < under {
                    used[under - 1 - k as usize] = true;
                }
            }
        };
        // (nothing in the outermost domain is under a binder of the spine)
        for (d, &(_, a)) in spine.iter().enumerate().skip(1) {
            mark(d, a);
        }
        mark(n, cur);
        for (d, &(node, _)) in spine.iter().enumerate() {
            self.pi_uses.insert(node, used[d]);
        }
        used[0]
    }

    fn all(&mut self, names: &mut Names, ts: &[TmId]) -> Box<[NodeId]> {
        ts.iter().map(|&t| self.go(names, t)).collect()
    }

    /// The fields `given` to the point constructor `c`, which antt checks against `ty`, if that is known: each is copied beside its declared type, with the data
    /// type's parameters and the fields before it put in. Never inlined: [`Self::go`]'s frame is paid once for each level of a term.
    #[inline(never)]
    fn fields(
        &mut self,
        names: &mut Names,
        ty: Option<Known>,
        c: ConRef,
        given: Args,
    ) -> Box<[NodeId]> {
        let (marked, parameters) = match self.telescope_of(Referent::Con(c)) {
            Some(_) => self.value_marked(names, (c, given), &Cell::new(CALLS_THAT_WAIT)),
            None => (Vec::new(), 0),
        };
        let spine = self.last_spine.get();
        let given = self.ts.arg_vec(given);
        let types = self.fields_of_a_constructor(names, ty, c, &given);
        (given.iter().enumerate())
            .map(|(k, u)| {
                let read_by = types.get(k).map(|ty| ReadBy::against(*ty));
                let mark = marked.get(parameters + k).cloned().flatten();
                let from = self.nodes.len();
                if let Some((x, true)) = &mark
                    && let Some(tree) = self.takes_no_room(*u)
                {
                    let u = self.left_out(names, read_by, *u, x.clone(), tree);
                    return self.stands_at((from, u), (spine, parameters + k));
                }
                self.read_by = read_by;
                let u = self.go(names, *u);
                let Some((x, told)) = mark else {
                    return u;
                };
                let told = told && self.none_always_shown_since(from);
                if told {
                    self.not_written(from);
                }
                let u = self.add(Node::Implicit(x, u, told));
                self.stands_at((from, u), (spine, parameters + k))
            })
            .collect()
    }

    /// `argument`, a [`Node::Implicit`] whose nodes begin at `from`, noted with its [`Site`].
    fn stands_at(
        &mut self,
        (from, argument): (usize, NodeId),
        (spine, at): (u64, usize),
    ) -> NodeId {
        if self.of.notes_sites.get() {
            let site = (spine, at as u32);
            let (site, calls) =
                (self.instance_at.borrow().get(&site)).map_or((site, None), |it| *it);
            (self.for_a_trial.sites).push((from, argument, site, calls));
        }
        argument
    }

    /// The name in the node that is made next stands for its item at these first levels.
    fn its_name_passes(&mut self, levels: &[antt_terms::level::Level]) {
        if self.of.notes_sites.get() && !levels.is_empty() {
            let levels = levels.iter().map(|l| self.level(l)).collect();
            (self.for_a_trial.passed).push((NodeId(self.nodes.len() as u32), levels));
        }
    }

    /// The names of `binders`, each chosen and taken in turn. The caller pops them.
    fn bind_all(&mut self, names: &mut Names, binders: &[Name]) -> Box<[Arc<str>]> {
        (binders.iter())
            .map(|&x| {
                let x = self.fresh(names, x);
                names.push(x.clone());
                x
            })
            .collect()
    }

    /// The cofibration `c` as a formula of the kernel's, for [`Self::the_faces_cover_and_lie_within`]. The variables are numbered as they are met: `dims` and
    /// `vars` hold the indices of the dimensions and of the cofibration variables that have a number so far. `None`: `c` is of another form, as where a
    /// metavariable stands in it, or has more than [`COFIBRATION_WORK`] atoms.
    fn formula(&self, c: TmId, dims: &mut Vec<u32>, vars: &mut Vec<u32>) -> Option<Formula> {
        fn number(of: &mut Vec<u32>, index: u32) -> u32 {
            let at = of.iter().position(|i| *i == index).unwrap_or_else(|| {
                of.push(index);
                of.len() - 1
            });
            at as u32
        }
        let ts = self.ts;
        let mut dim = |r: TmId| match ts.get(r) {
            Tm::I0 => Ok(I::ZERO),
            Tm::I1 => Ok(I::ONE),
            Tm::Var(i) => Ok(I::var(number(dims, i.0))),
            _ => Err(()),
        };
        let mut atoms = 0;
        let atom = |c: TmId| {
            atoms += 1;
            let is = match ts.get(c) {
                _ if atoms > COFIBRATION_WORK => return Err(()),
                Tm::CofTop => CofF::Top,
                Tm::CofBot => CofF::Bot,
                Tm::CofEq(r, s) => CofF::eq(dim(r)?, dim(s)?),
                Tm::Var(i) => CofF::Var(CofVar::Bound(number(vars, i.0))),
                Tm::CofSym(d) => CofF::Var(CofVar::Symbol(d)),
                _ => return Err(()),
            };
            Ok(Formula {
                is,
                nodes: 1,
                clauses: 1,
            })
        };
        ts.fold_cof(c, atom, |and, a: Formula, b| a.joined(and, b))
            .ok()
    }

    /// Whether `u` is a system whose faces' cofibrations cover `phi`, and whether they also lie within it, by what the two mean and not by how they are spelled: whether `phi` entails
    /// their disjunction, and whether that entails `phi`, whatever the variables are. antt keeps a subtype's system as the clauses of the normal form of its
    /// cofibration, so what is read back spells the two apart: `j = i` beside `i = j`, `0 = 0 ∧ j = 0` beside `j = 0`, `1 = 0` beside no face at all. A
    /// proposition symbol counts as a variable: what its declaration says that it entails is not looked at. Two that are spelled apart count as different where
    /// the comparison would cost more than [`COFIBRATION_WORK`].
    fn the_faces_cover_and_lie_within(&self, phi: TmId, u: TmId) -> (bool, bool) {
        let Tm::Sys(_) = self.ts.get(u) else {
            return (false, false);
        };
        let (mut dims, mut vars) = (Vec::new(), Vec::new());
        let mut formula = |c| self.formula(c, &mut dims, &mut vars);
        let Some(phi) = formula(phi) else {
            return (false, false);
        };
        // (nested to the left, so that a subtype as it is written is alike node for node)
        let mut faces = Formula {
            is: CofF::Bot,
            nodes: 1,
            clauses: 1,
        };
        for (face, _) in self.ts.sys_parts(u) {
            let Some(face) = formula(face) else {
                return (false, false);
            };
            faces = faces.joined(false, face);
        }
        if phi.is == faces.is {
            return (true, true);
        }
        let work = |a: &Formula, b: &Formula| a.clauses.saturating_mul(b.nodes);
        if work(&phi, &faces).saturating_add(work(&faces, &phi)) > COFIBRATION_WORK {
            return (false, false);
        }
        let nothing_assumed = (vars.iter()).fold(Cof::top(ILvl(dims.len() as u32)), |theory, _| {
            theory.bind_cof_var().0
        });
        // (a disjunction entails what each clause of its normal form entails)
        let entails = |a: &CofF, b: &CofF| {
            a.dnf()
                .iter()
                .all(|clause| match nothing_assumed.clause(clause) {
                    Holds::Yes => nothing_assumed.entails(b),
                    Holds::No => true,
                    Holds::Under(assumed) => assumed.entails(b),
                })
        };
        (entails(&phi.is, &faces.is), entails(&faces.is, &phi.is))
    }

    /// A path's two endpoints, if `sys` under one binder is a path's boundary that does not mention the binder.
    fn path_boundary(&self, binders: usize, sys: TmId) -> Option<(TmId, TmId)> {
        (binders == 1)
            .then(|| self.ts.as_path_boundary(sys))
            .flatten()
            .filter(|&(a0, a1)| !occurs(self.ts, a0, 0) && !occurs(self.ts, a1, 0))
    }

    /// The copy of the type of paths in `a` from `a0` to `a1`, by [`Copier::writing_paths_by`]'s operator. The three stand beneath the dimension, and the call is copied there, so that they keep
    /// their handles. No term tells the level of `a`: it is a blank, which the text leaves out with `a`. Behind the copy stands `Path a a0 a1` over the same nodes, for a print that
    /// writes every implicit argument. That form is the copy, if the operator could not stand between the ends.
    #[inline(never)]
    fn path_by_its_operator(&mut self, names: &mut Names, parts: [TmId; 3]) -> Option<NodeId> {
        let ts = self.ts;
        let operator = self.of.paths.as_ref()?()?;
        (!occurs(ts, parts[0], 0)).then_some(())?;
        let at_0 = ts.level_args(&[ts.level(antt_terms::level::Level::constant(0))]);
        let head = ts.add(Tm::Def(operator, at_0));
        let call = (parts.iter()).fold(head, |f, u| ts.add(Tm::App(f, *u)));
        self.typed.push(names.len());
        names.push("_".into());
        let told = matches!(
            *self.implicits(names, call, false),
            [Some((_, true)), None, None]
        );
        let from = self.nodes.len();
        let copy = (told && !self.weigh(parts[0]).always_shown).then(|| self.go(names, call));
        names.pop();
        self.typed.pop();
        if let (Some(_), Some(Node::Def(_, levels))) = (copy, self.nodes.get_mut(from)) {
            *levels = ["_".into()].into();
        }
        let parts = copy.and_then(|it| crate::show::type_and_ends(&self.nodes, it));
        if let Some([a, a0, a1]) = parts.filter(|_| !self.is_hidden_from_the_prelude(names, "Path"))
        {
            self.nodes.push(Node::Path(None, a, a0, a1));
            // (not if a part was left uncopied, which the operator's form does not write)
            let uncopied = |node: &Node| matches!(node, Node::Uncopied);
            if self.infix.last().map(|it| it.0) != copy && !self.nodes[from..].iter().any(uncopied)
            {
                return Some(NodeId(self.nodes.len() as u32 - 1));
            }
        }
        copy
    }

    /// Whether `t` is `let _ : A = x in u`, where `x` is the innermost variable and `A` does not mention it. Directly under `λ x.` that is what the
    /// surface language's elaborator makes of `λ (x : A). u` in a definition's body (docs/elaborator/s4-bidirectional-rules.md §4.4).
    fn keeps_an_annotation(&self, t: TmId) -> bool {
        let ts = self.ts;
        matches!(ts.get(t), Tm::Let(x, a, d, _)
            if &*ts.name_str(x) == "_" && ts.get(d) == Tm::Var(antt_terms::syntax::Ix(0)) && !occurs(ts, a, 0))
    }

    /// A run of one-binder forms (`λ x y z.`), copied without recursion: the names outermost first, then the
    /// body, then the nodes innermost first. `sorted`: the binders join `typed`: they are dimensions or cofibrations, whose sort is all their
    /// type, or the text fixes their types. `fixed`: [`Self::fixed`] for the body. It takes [`Self::read_by`], as the caller set it for `t`.
    fn run(
        &mut self,
        names: &mut Names,
        t: TmId,
        sorted: bool,
        fixed: bool,
        layer: impl Fn(Tm) -> Option<(Name, TmId, fn(Arc<str>, NodeId) -> Node)>,
    ) -> NodeId {
        let mut made = Vec::new();
        let mut cur = t;
        // (how many of the binders a case's pattern names, and whether the text fixes the type of the case's method)
        let (named_by_a_pattern, of_a_typed_case) =
            (self.case_binders.iter().rposition(|(lam, ..)| *lam == t)).map_or((0, false), |at| {
                let (_, named, typed) = self.case_binders.swap_remove(at);
                (named, typed)
            });
        let (sorted, fixed) = (sorted || of_a_typed_case, fixed || of_a_typed_case);
        let mut in_a_pattern = named_by_a_pattern;
        let mut read_by = self.read_by.take();
        while let Some((x, body, make)) = layer(self.ts.get(cur)) {
            let x = match in_a_pattern {
                0 => self.fresh(names, x),
                _ => {
                    in_a_pattern -= 1;
                    self.fresh_in_a_pattern(names, x)
                }
            };
            if sorted {
                self.typed.push(names.len());
            }
            // (the type that the λ is checked against says what the binder's type is, and the body's)
            let under = (read_by.as_ref().and_then(|by| by.ty))
                .and_then(|ty| self.under_a_binder(ty, names.len()));
            if let Some((Some(domain), _)) = under {
                self.note_its_type(names.len(), domain);
            }
            names.push(x.clone());
            let implicit = read_by.as_ref().and_then(|by| by.implicit().cloned());
            let unwritten = (implicit.as_ref()).is_some_and(ImplicitName::has_no_name);
            made.push((x, make, implicit, unwritten && !occurs(self.ts, body, 0)));
            read_by = read_by.and_then(|by| by.under_the_binder(under.map(|(_, body)| body)));
            cur = body;
        }
        (self.fixed, self.read_by) = (fixed, read_by);
        // (the `let` that antt makes for a pattern, `λ p. let (a, b) = p in b`, looks like an annotation's, but its body mentions it)
        self.annotates = match self.ts.get(cur) {
            Tm::Let(.., body) if cur != t && self.keeps_an_annotation(cur) => {
                (!self.free.mentions_the_nearest(self.ts, body)).then_some(cur)
            }
            _ => None,
        };
        let instances = (made.iter().filter_map(|it| it.2.as_ref()))
            .filter(|it| it.instance)
            .count();
        self.instances_bound += instances;
        let mut id = self.go(names, cur);
        self.instances_bound -= instances;
        self.annotates = None;
        names.truncate(names.len() - made.len());
        self.forget_the_types_from(names.len());
        if sorted {
            self.typed.truncate(self.typed.len() - made.len());
        }
        for (at, (x, make, implicit, unwritten)) in made.into_iter().enumerate().rev() {
            id = self.add(make(x, id));
            if unwritten && matches!(self.nodes[id.0 as usize], Node::Lam(..)) {
                self.quiet.push(id);
            }
            if let Some(position) = implicit {
                self.implicit_binders.push((id, position));
            }
            // (The case's body begins here, in the middle of the run. It is written as a run of its own, so what the caller notes of the
            // outermost node, that an abstraction over dimensions is written `λ i.`, is noted of this one too.)
            if at == named_by_a_pattern
                && at > 0
                && matches!(self.nodes[id.0 as usize], Node::ExtLam(..))
            {
                self.quiet.push(id);
            }
        }
        id
    }

    /// Children are copied in the order in which they are printed, and a binder's name is chosen where the
    /// printer chooses it.
    fn go(&mut self, names: &mut Names, t: TmId) -> NodeId {
        if self.of.stack.exhausted() {
            stack_exhausted(self.of.stack);
        }
        let fixed = std::mem::take(&mut self.fixed);
        let synthesized = std::mem::take(&mut self.synthesized);
        let position = self.position.take();
        let read_by = self.read_by.take();
        let projected = self.projected.take();
        if self.left == Some(0) {
            // (what is left out is not cut short: the text does not come to it)
            return self.add(match self.in_what_is_left_out {
                true => Node::Uncopied,
                false => Node::Cut,
            });
        }
        if let Some(id) = self.as_words(names, t) {
            return id;
        }
        let ts = self.ts;
        if let Tm::Con(c, _) = ts.get(t)
            && let Some(id) = self.successors(names, c, t)
        {
            return id;
        }
        if self.lets_entered > 0
            && let Some(at_its_let) = self.at_its_let(names, t)
        {
            (self.fixed, self.synthesized, self.position) = (fixed, synthesized, position);
            self.read_by = read_by;
            return self.go(names, at_its_let);
        }
        let stays = self.stays_a_field.take() == Some(t);
        if self.of.stands_for.is_some()
            && !stays
            && let Some(meant) = (self.meant(Some((names, 0)), t, synthesized))
                .or_else(|| self.with_its_arguments_as_shown(names, t))
        {
            (self.fixed, self.synthesized, self.position) = (fixed, synthesized, position);
            self.read_by = read_by;
            let meant = self.in_place_of(names, meant);
            return self.go(names, meant);
        }
        if !(self.in_what_is_left_out || synthesized || t == self.root)
            && self.spine.as_ref().is_none_or(|(part, _)| *part != t)
            && self.is_left_blank(t, true)
        {
            self.note_vague(None, true);
            return self.add(Node::Written("_".into()));
        }
        // (Not at the function part of a spine: the arguments were judged by the field's own positions. Nor where antt synthesizes a type and
        // the component has none to give.)
        if self.of.stands_for.is_some()
            && !stays
            && matches!(ts.get(t), Tm::Proj(..))
            && self.spine.as_ref().is_none_or(|(part, _)| *part != t)
            && let Some(component) = self.component_meant(t)
            && (!synthesized || self.is_read_with_its_type(component))
        {
            (self.fixed, self.synthesized, self.position) = (fixed, synthesized, position);
            self.read_by = read_by;
            return self.go(names, component);
        }
        if self.calls.is_some()
            && let Some((call, own)) = self.call_meant(names, t)
        {
            let Some(at_its_let) = self.call_at_its_let(names, &call) else {
                self.fixed = fixed;
                let own = self.call_by_a_line(names, &call).or(own);
                return self.go_call(names, call, own);
            };
            self.call_read = true;
            (self.fixed, self.synthesized, self.position) = (fixed, synthesized, position);
            self.read_by = read_by;
            return self.go(names, at_its_let);
        }
        if let Some(meant) = self.named_or_written_out(names, t) {
            (self.fixed, self.position, self.read_by) = (fixed, position, read_by);
            let meant = self.in_place_of(names, meant);
            return self.go(names, meant);
        }
        let begins = std::mem::take(&mut self.begins);
        if !stays && let Some(field) = self.as_an_opened_field(names, t, begins) {
            (self.fixed, self.synthesized, self.position) = (fixed, synthesized, position);
            (self.read_by, self.projected) = (read_by, projected);
            self.stays_a_field = Some(field);
            return self.go(names, field);
        }
        if (self.of.silent.is_some() || self.of.used_by_lines.is_some())
            && self.whole_of != Some(t)
            && let Some(id) = self.sibling(names, t)
        {
            return id;
        }
        if self.of.folds.is_some()
            && !self.in_a_fold
            && let Some(id) = self.folded(names, t)
        {
            return id;
        }
        if let Some(by) = &read_by
            && let Some(long) = self.bound_where_antt_binds(by, t)
        {
            (self.fixed, self.read_by) = (fixed, read_by);
            return self.go(names, long);
        }
        // (Asked where the eliminators are written as the surface language has them, and not of the function part of a spine. A copier that does not know the
        // implicit positions does not say which part that is, so it is not asked there: it would bind anew at every part of a whole eliminator's spine.)
        if self.of.items_named.is_some()
            && self.of.telescopes.is_some()
            && matches!(ts.get(t), Tm::App(..) | Tm::Elim(..))
            && self.spine.as_ref().is_none_or(|(part, _)| *part != t)
            && let Some(long) = (self.with_what_it_eliminates_bound(t))
                .or_else(|| self.with_what_its_cases_name_bound(t))
        {
            (self.fixed, self.synthesized, self.position) = (fixed, synthesized, position);
            self.read_by = read_by;
            return self.go(names, long);
        }
        if self.of.telescopes.is_some()
            && self.spine.as_ref().is_none_or(|(part, _)| *part != t)
            && let Some(long) = self.with_its_implicit_bound(names.len(), t)
        {
            (self.fixed, self.synthesized, self.position) = (fixed, synthesized, position);
            self.read_by = read_by;
            return self.go(names, long);
        }
        // (Asked where the eliminators are written as the surface language has them. Not of the `let` that keeps a λ's annotation, which is not written at all.)
        if self.of.items_named.is_some()
            && matches!(ts.get(t), Tm::Let(..))
            && self.annotates != Some(t)
            && let Some(plain) = self.with_what_it_eliminates_in_place(names, t)
        {
            (self.fixed, self.synthesized, self.position) = (fixed, synthesized, position);
            self.read_by = read_by;
            return self.go(names, plain);
        }
        let perhaps = self.perhaps_left_out;
        // (these forms carry parts that the type may tell)
        self.perhaps_left_out |= matches!(
            ts.get(t),
            Tm::HCom(_) | Tm::TCoe(_) | Tm::VIn(..) | Tm::VProj(..) | Tm::Box(_) | Tm::Cap(_)
        );
        let node = match ts.get(t) {
            Tm::Var(i) => match names.len().checked_sub(1 + i.0 as usize) {
                Some(k) if k >= self.floor => {
                    if !self.says_which(names, k) {
                        let untyped = k >= self.given && self.typed.binary_search(&k).is_err();
                        self.note_vague(Some(k), untyped);
                    }
                    if let Some(operator) = self.parameter_as_an_operator(names, k) {
                        // (this node is the next that is made)
                        (self.opened).push((NodeId(self.nodes.len() as u32), operator));
                    }
                    // (no text can name a binder that was taken for unused and is not written; that should not happen)
                    let private = !names.can_be_meant(k);
                    // (Twice with nothing hiding it: a field's own label is reserved before it binds. Under a label the count is not trusted: whether each
                    // label was reserved exactly once is the caller's affair, and a mark that is left out makes a print that reads as another term.)
                    let alone = if self.under_labels > 0 { 0 } else { 2 };
                    let r = self.reference(names, k + 1, alone, names[k].clone(), None);
                    if self.under_labels > 0 && r.past > 0 {
                        self.note_a_mark_under_a_label(k);
                    }
                    // (A variable `x` that was bound before `◌x◌` came into view keeps its name, and under the operator that name is read as the part.)
                    let a_part = r.past == 0 && self.is_read_as_a_part(names, &r.name);
                    if k < self.given {
                        let next = NodeId(self.nodes.len() as u32);
                        self.of_the_context.push((next, (k - self.floor) as u32));
                    }
                    Node::Var(
                        i.0,
                        Ref {
                            private,
                            a_part,
                            ..r
                        },
                    )
                }
                _ => {
                    self.note_vague(None, true);
                    Node::Unbound(i.0)
                }
            },
            Tm::Def(d, args) => {
                let held = self.of.items.def(d).map(|def| &def.name);
                let also = || self.of.also.iter().find(|(e, _)| *e == d).map(|(_, n)| n);
                let (item, passed) = match held.or_else(also).cloned() {
                    Some(name) => {
                        let (r, passed) = self.definition(names, d, &self.levels_at(args), name);
                        (Item::Known(r), passed)
                    }
                    None => (Item::Lost(format!("<def #{}>", d.0).into()), 0),
                };
                self.its_name_passes(&self.levels_at(args)[..passed]);
                Node::Def(item, self.levels_after(passed, args))
            }
            Tm::Let(x, a, d, u) => {
                let annotates = self.annotates.take() == Some(t);
                // (the `let` that keeps an annotation is not written, so it takes no name from the binders that are)
                let x: Arc<str> = if annotates {
                    "_".into()
                } else {
                    self.fresh(names, x)
                };
                let shown = a;
                // (left to antt: a blank's `let` in a goal, or a shared part's in a hover)
                let left_to_antt = self.of.types_of_lets_blank
                    && ts.get(a) == Tm::Meta(antt_terms::quote::LEFT_OUT);
                let a = match left_to_antt {
                    true => self.add(Node::Written("_".into())),
                    false => self.go(names, a),
                };
                self.read_by = Some(self.against_the_type(names, shown));
                let from = self.nodes.len();
                let value = self.met(names, d);
                // (The body of a definition that [`Binding`] binds is as its author wrote it: no eliminator in it stands for a call.)
                let calls = self.calls.take_if(|_| self.next_let == Some(t));
                let d = self.go(names, d);
                self.calls = self.calls.or(calls);
                if annotates {
                    self.not_written(from);
                }
                self.note_the_type_of_a_let(names, shown, left_to_antt.then_some(value.0));
                self.defined.push((names.len(), value));
                self.typed.push(names.len());
                if self.next_let == Some(t) {
                    self.lets_entered += 1;
                    self.next_let = (self.lets_entered < self.bound.len()).then_some(u);
                }
                names.push(x.clone());
                self.synthesized = synthesized;
                // (The surface's text has `λ (x : A). u` and no `let`, so `u` is read as the λ's own body is.)
                if annotates {
                    self.fixed = fixed;
                }
                // (The body is read as the `let` is. `read_by`'s types carry what stands for their own variables, so they stay right under one binder more.)
                (self.read_by, self.begins) = (read_by, begins);
                let u = self.go(names, u);
                names.pop();
                self.typed.pop();
                self.defined.pop();
                self.forget_the_types_from(names.len());
                if annotates {
                    self.the_next_node_is_quiet();
                }
                Node::Let(x, a, d, u)
            }
            Tm::The(a, u) => {
                // (A fresh name, as for any binder. It is no level parameter's: antt refuses a binder that is spelled like one.)
                let x = self.fresh_like(names, "x".into());
                let shown = self.go(names, a);
                self.read_by = Some(self.against_the_type(names, a));
                Node::The(shown, self.go(names, u), x)
            }
            Tm::Type(l) => Node::Type(self.level(&ts.get_level(l))),
            Tm::Pi(x, a, b) => {
                let signature = self.of.signature.as_deref().unwrap_or_default();
                // (An implicit binder keeps its declared name, by which an argument is given to it, as a field keeps its label. It hides whatever
                // else is spelled so.)
                let implicit = match position.and_then(|k| signature.get(k)) {
                    Some(Position::Implicit { name, .. }) => Some(name.clone()),
                    _ => None,
                };
                let x = match &implicit {
                    Some(implicit) => Some(implicit.name.clone()),
                    None => (self.pi_binder_used(t) || self.a_call_may_name_the_next(names))
                        .then(|| self.fresh(names, x)),
                };
                // (a Π in the binder's own type is none of the telescope's)
                let telescope = std::mem::take(&mut self.telescope);
                let shown = a;
                let a = self.go(names, a);
                let scope = self.scope;
                if telescope > 0 && names.len() == scope {
                    (self.telescope, self.scope) = (telescope - 1, scope + 1);
                }
                self.note_the_type_that_it_shows(names.len(), shown);
                self.typed.push(names.len());
                names.push(x.clone().unwrap_or_else(|| "_".into()));
                self.position = position.map(|k| k + 1);
                let instance = usize::from(implicit.as_ref().is_some_and(|it| it.instance));
                self.instances_bound += instance;
                self.begins = begins;
                let b = match ts.get(shown) {
                    Tm::PrfType(phi) => self.under_the_face(names, (phi, names.len() - 1), b),
                    _ => self.go(names, b),
                };
                self.instances_bound -= instance;
                names.pop();
                self.typed.pop();
                self.forget_the_types_from(names.len());
                (self.telescope, self.scope) = (0, scope);
                match implicit {
                    Some(x) => Node::ImplicitPi(x, a, b),
                    None => Node::Pi(x, a, b),
                }
            }
            Tm::Lam(..) => {
                self.read_by = read_by;
                return self.run(names, t, fixed, fixed, |tm| match tm {
                    Tm::Lam(x, b) => Some((x, b, Node::Lam)),
                    _ => None,
                });
            }
            Tm::App(f, u) if self.is_left_out_of_a_blanks_arguments(names, f, u) => {
                return self.go(names, f);
            }
            Tm::App(f, u) if self.of.telescopes.is_none() => {
                let (f, u) = (self.go(names, f), self.go(names, u));
                self.a_proof_is_not_written(u);
                Node::App(f, u)
            }
            Tm::App(f, u) => {
                // (the outermost application of a spine looks for the whole spine)
                let (marked, outermost) = match self.spine.take() {
                    Some((this, marked)) if this == t => (marked, false),
                    _ => (self.implicits(names, t, fixed), true),
                };
                let spine = match outermost {
                    true => self.last_spine.get(),
                    false => self.spine_in_hand,
                };
                // (Not in a capped copy whose room is used up: the scrutinee is copied last and written first.)
                if outermost && self.left != Some(0) {
                    self.open_an_elim(names, t);
                }
                let from = self.nodes.len();
                let mut at = 0;
                let mut below = f;
                while let Tm::App(g, _) = ts.get(below) {
                    (below, at) = (g, at + 1);
                }
                let mark = marked.get(at).cloned().flatten();
                let marked_here = outermost.then(|| marked.clone());
                (self.spine, self.spine_in_hand) = (Some((f, marked)), spine);
                let function = f;
                self.synthesized = matches!(ts.get(f), Tm::HCom(_) | Tm::OutS(_));
                let f = self.go(names, f);
                self.spine = None;
                let in_braces = mark.is_some().then_some(self.nodes.len());
                let u = match mark {
                    None => {
                        self.fixed =
                            self.checked_where_the_text_fixes_the_type(names, u, below, from);
                        // (the scrutinee of an eliminator that is written `elim e as P [ … ]`)
                        let matched =
                            matches!(self.elims_open.last(), Some((open, _)) if *open == t);
                        self.synthesized = matched;
                        self.read_by = self.argument_read_by(names, function, u);
                        self.perhaps_left_out |= self.the_type_may_tell(below, at);
                        let apart = self.of.silent.is_some() && self.heads_apart(names, below, f);
                        let around = std::mem::replace(&mut self.of_an_item_apart, apart);
                        let copied = self.go(names, u);
                        self.of_an_item_apart = around;
                        self.perhaps_left_out = perhaps;
                        match matched {
                            true => self.with_its_type_stated(names, t, copied),
                            false => copied,
                        }
                    }
                    Some((x, true)) if let Some(tree) = self.takes_no_room(u) => {
                        let read_by = self.argument_read_by(names, function, u);
                        self.left_out(names, read_by, u, x, tree)
                    }
                    Some((x, told)) => {
                        // (What comes here is written, or stands inside an argument that is left out, or the copy has no cap.)
                        let from = self.nodes.len();
                        self.read_by = self.argument_read_by(names, function, u);
                        let left = self.left;
                        let u = self.go(names, u);
                        // (one that is not written after all is counted as if that had been known)
                        if self.writes_what_the_text_hides(from) {
                            let nodes = self.nodes.len() - from;
                            self.left = left.map(|left| left.saturating_sub(nodes));
                        }
                        let told = told && self.none_always_shown_since(from);
                        // (In the text of a data declaration its own constructors stand in faces, and a face wants each implicit field given: `ImplicitRequired`.
                        // So a path constructor's is written even where it shows a variable that the text hides, as a point constructor's always is.)
                        let own = |c: ConRef| {
                            (self.of.declared_here.as_ref()).is_some_and(|own| own(c.data))
                        };
                        match ts.get(below) {
                            Tm::PathCon(c, _) if own(c) => self.add(Node::Implicit(x, u, told)),
                            _ => self.implicit_argument(from, x, u, told),
                        }
                    }
                };
                if let Some(begun) = in_braces {
                    self.stands_at((begun, u), (spine, at));
                }
                // (the head is the first node of the spine that is finished)
                if let Some(marked) = &marked_here
                    && !self.with_levels_of_its_own.is_empty()
                {
                    self.own_levels_behind_a_line(names, (t, marked), (f, u));
                }
                if let Some(marked) = marked_here
                    && let Some(Node::Def(_, ls) | Node::DataTy(_, ls) | Node::RecordTy(_, ls)) =
                        self.nodes.get(from)
                    && let written = ls.len()
                    && !always_shown(&self.nodes[from])
                    && let Some(plain) = self.plain_arguments(names, from, f, u)
                    && self.levels_told(names, (t, written), &marked, &plain)
                {
                    self.quiet.push(NodeId(from as u32));
                }
                if outermost {
                    self.note_a_path_constructors_parameters(t, from, f);
                    self.note_an_operator(names, Some((from, f)), None, &[u]);
                }
                self.a_proof_is_not_written(u);
                if matches!(self.elims_open.last(), Some((open, _)) if *open == t) {
                    let (_, shape) = self.elims_open.pop().expect("just seen");
                    Self::close_an_elim(names, &shape);
                    if self.left != Some(0) && self.nothing_always_shown_is_left_out(&shape, f) {
                        // (this node is the next that is made)
                        self.elims.push((NodeId(self.nodes.len() as u32), shape));
                    }
                }
                Node::App(f, u)
            }
            Tm::RecTy(fs) if positional(ts, fs) => {
                let mut parts = Vec::with_capacity(fs.len());
                let (used, _) =
                    crate::print::fields_used(ts, t, &mut self.times_uses, &mut self.free);
                for k in 0..fs.len() {
                    let named = used[k] || self.a_call_may_name_the_next(names);
                    let x = (named && k + 1 < fs.len()).then(|| self.fresh_like(names, "x".into()));
                    self.begins = begins;
                    parts.push((x.clone(), self.go(names, ts.field(fs, k).1)));
                    self.note_the_type_that_it_shows(names.len(), ts.field(fs, k).1);
                    self.typed.push(names.len());
                    names.push(x.unwrap_or_else(|| "_".into()));
                }
                names.truncate(names.len() - fs.len());
                self.typed.truncate(self.typed.len() - fs.len());
                self.forget_the_types_from(names.len());
                Node::Times(parts.into())
            }
            Tm::RecTy(fs)
                if self.copying_for.is_none() && self.binders_apart(names, fs).contains(&true) =>
            {
                self.copied_for_each_syntax(names, t, begins)
            }
            Tm::RecTy(fs) => {
                let mut fields = Vec::with_capacity(fs.len());
                let apart = match self.copying_for {
                    Some(crate::show::Syntax::Surface) => self.binders_apart(names, fs),
                    _ => Vec::new(),
                };
                let a_label =
                    |x: &str| (0..fs.len()).any(|k| *ts.name_str(ts.field(fs, k).0) == *x);
                for i in 0..fs.len() {
                    let (f, a) = ts.field(fs, i);
                    let binder = (apart.get(i) == Some(&true))
                        .then(|| self.fresh_but(names, ts.name_str(f), &a_label));
                    self.begins = begins;
                    fields.push((ts.name_str(f), self.go(names, a), binder.clone()));
                    self.note_the_type_that_it_shows(names.len(), a);
                    self.typed.push(names.len());
                    names.push_label(binder.unwrap_or_else(|| ts.name_str(f)));
                    self.under_labels += 1;
                }
                self.under_labels -= fs.len();
                names.truncate(names.len() - fs.len());
                self.typed.truncate(self.typed.len() - fs.len());
                self.forget_the_types_from(names.len());
                Node::RecTy(fields.into())
            }
            Tm::Rec(fs) => {
                let from = self.nodes.len();
                let of = read_by.and_then(|by| by.ty);
                let mut private = Vec::new();
                let fields: Box<[_]> = (0..fs.len())
                    .map(|i| {
                        let (f, v) = ts.field(fs, i);
                        // (a later field's type may mention the earlier fields)
                        self.fixed = fixed
                            && self.goes_by_its_place(names, v)
                            && self.fixed_since(names, from);
                        private.extend(self.name_to_mark(f, &|_| of).map(|it| (i as u32, it)));
                        self.read_by = of.and_then(|ty| self.field_read_by(names, ty, fs, f));
                        (ts.name_str(f), self.go(names, v))
                    })
                    .collect();
                if let Some(ty) = of {
                    self.note_an_update(names, ty, fs, &fields);
                }
                self.mark_the_fields(private);
                Node::Rec(fields)
            }
            Tm::Proj(..) if let Some(variable) = self.named_part(names, t) => {
                self.projected = projected;
                return self.go(names, ts.add(variable));
            }
            Tm::Proj(u, f) => {
                let private = self.name_to_mark(f, &|walk| walk.type_of(names, u));
                let opened = self.opened_name(names, t);
                let (from, left) = (self.nodes.len(), self.left);
                self.synthesized = true;
                // (the field that is asked for behind this one, if antt puts this one back when it reads that one's name after `u`)
                let through = projected.filter(|g| self.is_looked_through(names, u, f, *g));
                self.projected = Some(through.unwrap_or(f));
                let behind = self.behind_a_name;
                self.behind_a_name |= opened.is_some();
                let u = self.go(names, u);
                self.behind_a_name = behind;
                self.note_a_value_before_a_dot(u);
                if through.is_some() && self.plain(names, from, self.nodes.len() - 1, true) {
                    self.the_next_node_is_quiet();
                }
                if let Some(opened) = opened {
                    // (what the name stands for is not written, and takes none of the display's room)
                    self.not_written(from);
                    self.left = left;
                    // (this node is the next that is made)
                    (self.opened).push((NodeId(self.nodes.len() as u32), opened));
                }
                self.mark_the_fields(private.map(|it| (0, it)));
                Node::Proj(u, ts.name_str(f))
            }
            Tm::Meta(m) if m == antt_terms::quote::LEFT_OUT => Node::Meta(m.0),
            Tm::Meta(m) => Node::Meta(self.of.metas.of(m.0)),
            Tm::DataTy(s, args) => {
                let at = (Referent::Sort(s), &self.levels_at(args)[..]);
                let (r, passed) = self.item_at(names, at, self.sort_name(s));
                self.its_name_passes(&self.levels_at(args)[..passed]);
                Node::DataTy(r, self.levels_after(passed, args))
            }
            Tm::RecordTy(r, args) => {
                let name = match self.of.items.record(r) {
                    Some(rd) => rd.name.clone(),
                    None => format!("<record #{}>", r.0).into(),
                };
                let at = (Referent::Record(r), &self.levels_at(args)[..]);
                let (r, passed) = self.item_at(names, at, name);
                self.its_name_passes(&self.levels_at(args)[..passed]);
                Node::RecordTy(r, self.levels_after(passed, args))
            }
            Tm::PathCon(c, args) => {
                let mut item = self.con(c, names);
                if let Item::Known(r) | Item::BySort(r, _) = &mut item {
                    self.meant_apart_from_the_blocks(r, Referent::Con(c));
                }
                Node::PathCon(item, self.levels(args))
            }
            Tm::Elim(s, args) => Node::Elim(
                self.reference(
                    names,
                    self.floor,
                    1,
                    self.sort_name(s),
                    Some(Referent::Sort(s)),
                ),
                self.levels(args),
            ),
            Tm::Con(c, args) => {
                let ty = read_by.and_then(|by| by.ty);
                let copied = self.fields(names, ty, c, args);
                let apart = self.is_apart_from_its_blocks(ty, c);
                let mut item = match synthesized || apart {
                    true => self.con(c, names),
                    false => self.con_that_is_made_next(c, names),
                };
                if apart && let Some(r) = self.by_a_lent_path(names, c) {
                    item = Item::Known(r);
                } else if let (true, Item::Known(r) | Item::BySort(r, _)) = (apart, &mut item) {
                    self.meant_apart_from_the_blocks(r, Referent::Con(c));
                } else if self.of.notes_sites.get() && self.is_of_the_blocks(c) {
                    (self.for_a_trial.at_the_blocks).push(NodeId(self.nodes.len() as u32));
                }
                if let Item::Known(r) = &item {
                    self.note_an_operator(names, None, Some((c, r)), &copied);
                }
                Node::Con(item, copied)
            }
            Tm::Lit(l) => {
                let longest = [self.of.longest_text, self.of.cap]
                    .into_iter()
                    .flatten()
                    .min();
                let natives = self.of.items.natives();
                match ts.with_lit(l, |lit| crate::print::literal(natives, lit, longest)) {
                    Ok(text) => Node::Lit(text.into()),
                    // (what is left out is not cut short: the text does not come to it)
                    Err(_) if self.in_what_is_left_out => Node::Uncopied,
                    Err(mark) => Node::TooLong(mark.into()),
                }
            }
            Tm::IType => Node::IType,
            Tm::I0 => Node::I0,
            Tm::I1 => Node::I1,
            Tm::CofType => Node::CofType,
            Tm::CofTop => Node::CofTop,
            Tm::CofBot => Node::CofBot,
            Tm::CofSym(d) => {
                let lost = || format!("<def #{}>", d.0).into();
                let symbol: Arc<str> =
                    (self.of.items.def(d)).map_or_else(lost, |def| def.name.clone());
                // (What stands behind `Υ` is what an `unfolding` line writes, and that line stands above the clauses: so the binders around the symbol do not
                // count, nor those that are hidden for this term alone. What the copier was told of still does, a `where`-bound function among it: beside
                // one, the bare name would mislead.)
                let for_this_term = std::mem::take(&mut self.hidden);
                let members = (crate::names::symbol_members(&symbol).into_iter())
                    .map(|whole| self.reference(names, names.len(), 1, whole.into(), None))
                    .collect();
                self.hidden = for_this_term;
                Node::CofSym(symbol, members)
            }
            Tm::Prf => Node::Prf,
            Tm::CofEq(a, b) | Tm::CofAnd(a, b) | Tm::CofOr(a, b) => {
                let [c, d] = [a, b].map(|part| {
                    let part = self.go(names, part);
                    self.stands_in_a_formula(part)
                });
                let (node, sign) = match ts.get(t) {
                    Tm::CofEq(..) => (Node::CofEq(c, d), None),
                    Tm::CofAnd(..) => (Node::CofAnd(c, d), Some("∧")),
                    _ => (Node::CofOr(c, d), Some("∨")),
                };
                if sign.is_some_and(|sign| self.is_hidden_from_the_prelude(names, sign)) {
                    self.goes_behind_prim(names);
                }
                node
            }
            Tm::PrfType(phi) => {
                let phi = self.go(names, phi);
                Node::PrfType(self.stands_in_a_formula(phi))
            }
            Tm::ILam(..) | Tm::CLam(..) => {
                self.read_by = read_by;
                return self.run(names, t, true, fixed, |tm| match tm {
                    Tm::ILam(x, b) => Some((x, b, Node::ILam)),
                    Tm::CLam(x, b) => Some((x, b, Node::CLam)),
                    _ => None,
                });
            }
            Tm::LamP(face, body) => {
                let carried = self.nodes.len();
                let (phi, after) = (self.go(names, face), self.nodes.len());
                // (a face's proof takes a position of the telescope too)
                let under = (read_by.as_ref().and_then(|by| by.ty))
                    .and_then(|ty| self.under_a_binder(ty, names.len()))
                    .map(|(_, body)| body);
                names.push("*".into());
                self.read_by = read_by.and_then(|by| by.under_the_binder(under));
                let body = self.under_the_face(names, (face, names.len() - 1), body);
                names.pop();
                // (One writes the body alone: a face's proof is never bound, and the type that is expected gives the face.
                // But a system that stands under a further face would be read against this one.)
                if !self.is_a_system_under_a_face(body) {
                    self.not_written_between(carried, after);
                    self.the_next_node_is_quiet();
                }
                Node::LamP(self.stands_in_a_formula(phi), body)
            }
            Tm::Ext(x, b) => match ts.ext_parts(t) {
                // (The binders are dimensions, whose sort is all their type. So they join `typed`, as do the dimensions that a λ binds and the one
                // that a line `i. A` binds.)
                None => {
                    let x = self.fresh(names, x);
                    self.typed.push(names.len());
                    names.push(x.clone());
                    let b = self.go(names, b);
                    names.pop();
                    self.typed.pop();
                    Node::ExtLayer(x, b)
                }
                Some((binders, a, sys)) => match self.path_boundary(binders.len(), sys) {
                    Some((a0, a1))
                        if let Some(copy) = self.path_by_its_operator(names, [a, a0, a1]) =>
                    {
                        return copy;
                    }
                    Some((a0, a1)) => {
                        let x = occurs(ts, a, 0).then(|| self.fresh(names, binders[0]));
                        // (The word `Path` is the prelude's. Where something else is spelled so, the item is written whole, and applied.)
                        let whole = (x.is_none() && self.is_hidden_from_the_prelude(names, "Path"))
                            .then(|| {
                                let path =
                                    self.reference(names, self.floor, 1, "Prim.Path".into(), None);
                                self.add(Node::Def(Item::Known(path), [].into()))
                            });
                        self.typed.push(names.len());
                        names.push(x.clone().unwrap_or_else(|| "_".into()));
                        let from = self.nodes.len();
                        let of_the_ends = a;
                        let a = self.go(names, a);
                        // (Each end is checked against the type that is written before it, taken at that end of the dimension. So where the
                        // text fixes that type, it fixes the types of a λ's binders there, as at an explicit argument.)
                        let told = self.fixed_since(names, from);
                        self.fixed = told && self.goes_by_its_place(names, a0);
                        self.read_by =
                            Some(ReadBy::against(self.at_an_end(names, of_the_ends, Tm::I0)));
                        let a0 = self.go(names, a0);
                        self.fixed = told && self.goes_by_its_place(names, a1);
                        self.read_by =
                            Some(ReadBy::against(self.at_an_end(names, of_the_ends, Tm::I1)));
                        let a1 = self.go(names, a1);
                        names.pop();
                        self.typed.pop();
                        match whole {
                            Some(path) => {
                                let f = self.add(Node::App(path, a));
                                Node::App(self.add(Node::App(f, a0)), a1)
                            }
                            None => Node::Path(x, a, a0, a1),
                        }
                    }
                    None => {
                        self.typed.extend(names.len()..names.len() + binders.len());
                        let xs = self.bind_all(names, &binders);
                        let of_the_faces = a;
                        let a = self.go(names, a);
                        self.read_by = Some(self.against_the_type(names, of_the_faces));
                        let sys = self.go(names, sys);
                        names.truncate(names.len() - xs.len());
                        self.typed.truncate(self.typed.len() - xs.len());
                        Node::Ext(xs, a, sys)
                    }
                },
            },
            Tm::ExtBody(a, s) => Node::ExtBody(self.go(names, a), self.go(names, s)),
            Tm::ExtLam(..) => {
                self.read_by = read_by;
                let outermost = self.run(names, t, true, fixed, |tm| match tm {
                    Tm::ExtLam(x, b) => Some((x, b, Node::ExtLam)),
                    _ => None,
                });
                // (the surface language writes one λ for every sort of binder, and the type that is expected gives the
                // sort)
                self.quiet.push(outermost);
                return outermost;
            }
            Tm::ExtApp(args) => {
                let (e, dims) = ts.ext_app_parts(args);
                self.synthesized = true;
                let head = self.go(names, e);
                Node::ExtApp(head, self.all(names, &dims))
            }
            Tm::SubTy(a, phi, u) => {
                let (cover, lie_within) = self.the_faces_cover_and_lie_within(phi, u);
                let base = [a, phi].map(|x| self.go(names, x));
                // (what stands at the faces is held against the type that is written before them)
                self.read_by = Some(self.against_the_type(names, a));
                let at_the_faces = self.under_the_face(names, (phi, names.len()), u);
                // (one writes `A [ φ₁ ↦ u₁ | … ]`)
                if cover {
                    // (this node is the next that is made)
                    self.quiet.push(NodeId(self.nodes.len() as u32));
                }
                let [a, phi] = base;
                let phi = self.stands_in_a_formula(phi);
                // (under a hypothesis `[ φ ]` the faces that are read back no longer name `φ`)
                if cover && !lie_within {
                    self.wider_faces.push((at_the_faces, phi));
                    if self.is_hidden_from_the_prelude(names, "∧") {
                        self.is_behind_prim(names, at_the_faces);
                    }
                }
                Node::SubTy(a, phi, at_the_faces)
            }
            Tm::InS(a) => {
                // (it is not written, and a subtype counts as its base: [`Self::shape`])
                self.read_by = read_by;
                let a = self.go(names, a);
                // (one never writes it: antt puts it in where a term is checked against a subtype)
                self.the_next_node_is_quiet();
                Node::InS(a)
            }
            Tm::OutS(a) => {
                // (it is not written, so `a` stands where it stood)
                self.synthesized = synthesized;
                let a = self.go(names, a);
                // (one never writes it: antt puts it in where a subtype meets its base)
                self.the_next_node_is_quiet();
                Node::OutS(a)
            }
            Tm::Sys(args) => {
                let a = ts.arg_vec(args);
                let faces: Vec<(TmId, TmId)> =
                    (0..a.len()).step_by(2).map(|k| (a[k], a[k + 1])).collect();
                // (each face's value is read as the system is)
                Node::Sys(self.pairs(names, &faces, read_by))
            }
            Tm::Bind(x, body) => {
                let x = self.fresh(names, x);
                self.typed.push(names.len());
                names.push(x.clone());
                // (A tube's body is held against what the tube is. That type was met outside the binder, and says so itself: [`Self::met`].)
                self.read_by = read_by;
                let body = self.go(names, body);
                names.pop();
                self.typed.pop();
                Node::Bind(x, body)
            }
            Tm::Coe(r, s, line, u) | Tm::FCoe(r, s, line, u) => {
                // (what is moved has the type of the line at `r`)
                let moved = self.line_at(names, line, r);
                let [r, s, line] = [r, s, line].map(|x| self.go(names, x));
                self.read_by = moved.map(ReadBy::against);
                let u = self.go(names, u);
                match ts.get(t) {
                    Tm::Coe(..) => Node::Coe(r, s, line, u),
                    _ => Node::FCoe(r, s, line, u),
                }
            }
            Tm::TCoe(args) => self.tcoe(names, args),
            Tm::Spec(run) => return self.go(names, crate::readback::spec_as_a_term(ts, run)),
            Tm::HCom(args) => {
                let a = ts.arg_vec(args);
                let ends = [a[0], a[1]].map(|x| self.go(names, x));
                let carried = self.nodes.len();
                let head = [ends[0], ends[1], self.go(names, a[2])];
                let after = self.nodes.len();
                let tubes: Vec<(TmId, TmId)> =
                    (4..a.len()).step_by(2).map(|k| (a[k], a[k + 1])).collect();
                // (the cap and each tube's body are held against the composition's type, which the kernel's term states, and are read by the telescope that it is read by)
                let ty = Known::Whole(self.met(names, a[2]));
                let mut by = read_by.unwrap_or_else(|| ReadBy::against(ty));
                by.ty = Some(ty);
                let tubes = self.pairs(names, &tubes, Some(by.clone()));
                self.read_by = Some(by);
                let cap = self.go(names, a[3]);
                // One writes the cap first and no type: antt checks a composition against a type, and that is its type.
                // The type is written all the same where antt synthesizes a type, since nothing there gives the
                // composition one, and where a metavariable or a cut stands in it. It is then written in the type of a `let`, as a
                // `vin`'s V type is.
                if !synthesized && self.always_shown_between(carried, after).is_empty() {
                    self.the_next_node_is_quiet();
                    self.not_written_between(carried, after);
                }
                self.the_next_node_may_stand_in_a_face(a[2]);
                // (this node is the next that is made)
                (self.lets).push((
                    NodeId(self.nodes.len() as u32),
                    self.fresh_like(names, "x".into()),
                ));
                Node::HCom(head, tubes, cap)
            }
            Tm::V(..) | Tm::VIn(..) | Tm::VProj(..) => {
                let (kw, children) = ts.shape(t).expect("a form of the universe");
                let children: Vec<TmId> = children.iter().map(|ch| ch.tm).collect();
                let from = self.nodes.len();
                let mut begins = Vec::with_capacity(children.len());
                let copied: Box<[NodeId]> = (children.iter().enumerate())
                    .map(|(k, child)| {
                        begins.push(self.nodes.len());
                        // (the equivalence of `V r A B e` is checked against the type of equivalences from `A` to `B`)
                        self.fixed = matches!(ts.get(t), Tm::V(..))
                            && k == 3
                            && self.is_only_checked(*child)
                            && self.fixed_since(names, from);
                        // (antt synthesizes the type of the `v` of `vproj r v e`)
                        self.synthesized = matches!(ts.get(t), Tm::VProj(..)) && k == 4;
                        // (the run of a `vin` is `r, A, B, e, u, v`, with `u` held against `A` and `v` against `B`)
                        if matches!(ts.get(t), Tm::VIn(..)) && k >= 4 {
                            self.read_by = Some(self.against_the_type(names, children[k - 3]));
                        }
                        // (each of the three runs begins `r, A, B, e`)
                        if k == 3 {
                            self.read_by = self.equivalences(names, children[1], children[2]);
                        }
                        // (`A`, `e` and the `u` of a `vin` stand under `r = 0`)
                        match (k, ts.get(t)) {
                            (1 | 3, _) | (4, Tm::VIn(..)) => {
                                self.under_the_face(names, (children[0], names.len()), *child)
                            }
                            _ => self.go(names, *child),
                        }
                    })
                    .collect();
                // One writes `vproj r v e`: antt synthesizes the type of `v`, and `A` and `B` are that type's. So they are left out where the
                // text of `v` fixes its type, and the whole holds no metavariable and no cut.
                if let (Tm::VProj(_), [_, _, _, _, v]) = (ts.get(t), &children[..])
                    && self.synthesizes(names, *v)
                    && self.plain(names, begins[4], self.nodes.len() - 1, true)
                    && self.none_always_shown_since(from)
                {
                    self.the_next_node_is_quiet();
                    self.not_written_between(begins[1], begins[3]);
                }
                // (as for `cap`. The type of a `vin` or under a `vproj` may be written too.)
                if [kw, "V"]
                    .iter()
                    .any(|word| self.is_hidden_from_the_prelude(names, word))
                {
                    self.goes_behind_prim(names);
                }
                if !matches!(ts.get(t), Tm::V(..)) {
                    // (this node is the next that is made)
                    (self.lets).push((
                        NodeId(self.nodes.len() as u32),
                        self.fresh_like(names, "x".into()),
                    ));
                }
                Node::Univalence(kw, copied)
            }
            Tm::Box(args) => {
                let a = ts.arg_vec(args);
                let from = self.nodes.len();
                let head = [a[0], a[1], a[2]].map(|x| self.go(names, x));
                // (the nodes of the ends, the cap's type and the tubes)
                let mut carried = vec![(from, self.nodes.len())];
                let sides = (4..a.len())
                    .step_by(3)
                    .map(|k| {
                        let phi = self.go(names, a[k]);
                        let phi = self.stands_in_a_formula(phi);
                        let begins = self.nodes.len();
                        let face = (a[k], names.len());
                        let tube = self.under_the_face(names, face, a[k + 1]);
                        carried.push((begins, self.nodes.len()));
                        // (a side is checked against its tube at the far end, and the cap against its type)
                        self.fixed = fixed && self.is_only_checked(a[k + 2]);
                        (phi, tube, self.under_the_face(names, face, a[k + 2]))
                    })
                    .collect();
                self.fixed = fixed && self.is_only_checked(a[3]);
                let cap = self.go(names, a[3]);
                // One writes a pair, `([ φ ↦ u ], a)`, which antt checks against a composite type: the ends, the cap's type and the tubes
                // are that type's. So they are left out where the text fixes that type, and hold no metavariable and no cut. Elsewhere
                // they are written in the type of a `let`, as a `vin`'s V type is.
                let shown = |(first, end): &(usize, usize)| {
                    !self.always_shown_between(*first, *end).is_empty()
                };
                if fixed && !carried.iter().any(shown) {
                    self.the_next_node_is_quiet();
                    for (first, end) in carried {
                        self.not_written_between(first, end);
                    }
                }
                // (this node is the next that is made)
                (self.lets).push((
                    NodeId(self.nodes.len() as u32),
                    self.fresh_like(names, "x".into()),
                ));
                Node::Box(head, sides, cap)
            }
            Tm::Cap(args) => {
                let a = ts.arg_vec(args);
                let from = self.nodes.len();
                let head = [a[0], a[1], a[2]].map(|x| self.go(names, x));
                let tubes: Vec<(TmId, TmId)> =
                    (4..a.len()).step_by(2).map(|k| (a[k], a[k + 1])).collect();
                let tubes = self.pairs(names, &tubes, None);
                let carried = self.nodes.len();
                // (antt synthesizes the type of the `u` of `cap u`)
                self.synthesized = true;
                let u = self.go(names, a[3]);
                // One writes `cap u`: the composite type is that of `u`. So its parts are left out where the text of `u` fixes its type, and
                // the whole holds no metavariable and no cut. Elsewhere they are written in the type of a `let` around `u`, as for a
                // `vproj`.
                if self.synthesizes(names, a[3])
                    && self.plain(names, carried, self.nodes.len() - 1, true)
                    && self.none_always_shown_since(from)
                {
                    self.the_next_node_is_quiet();
                    self.not_written_between(from, carried);
                }
                // (this node is the next that is made)
                let next = NodeId(self.nodes.len() as u32);
                (self.lets).push((next, self.fresh_like(names, "x".into())));
                // (The word `cap` is the prelude's. Where something else is spelled so, it is written `Prim.cap`.)
                if self.is_hidden_from_the_prelude(names, "cap") {
                    self.goes_behind_prim(names);
                }
                Node::Cap(head, tubes, u)
            }
        };
        self.perhaps_left_out = perhaps;
        let id = self.add(node);
        if let Some(referents) = &mut self.referents {
            let referent = match ts.get(t) {
                Tm::Var(i) => (names.len().checked_sub(1 + i.0 as usize))
                    .filter(|k| *k >= self.floor)
                    .map(Referent::Variable),
                Tm::Def(d, _) => Some(Referent::Def(d)),
                Tm::DataTy(s, _) | Tm::Elim(s, _) => Some(Referent::Sort(s)),
                Tm::RecordTy(r, _) => Some(Referent::Record(r)),
                Tm::Con(c, _) | Tm::PathCon(c, _) => Some(Referent::Con(c)),
                _ => None,
            };
            referents.extend(referent.map(|r| (id, r)));
        }
        id
    }

    /// What the equivalence of a V type from `a` to `b` is held against: the prelude's `Equiv a b`, which no term states. (At level 0: only heads are asked for, and
    /// no level decides one.) Never inlined, as [`Self::tcoe`].
    #[inline(never)]
    fn equivalences(&self, names: &Names, a: TmId, b: TmId) -> Option<Box<ReadBy>> {
        let (ts, equiv) = (self.ts, self.of.equiv?);
        let at_0 = ts.level_args(&[ts.level(antt_terms::level::Level::constant(0))]);
        let equiv = ts.add(Tm::Def(equiv, at_0));
        let from_a = ts.add(Tm::App(equiv, a));
        Some(self.against_the_type(names, ts.add(Tm::App(from_a, b))))
    }

    /// The copy of the `tcoe` whose run is `args`. A function of its own, never inlined: [`Self::go`]'s frame is paid once for each level of a
    /// term.
    #[inline(never)]
    fn tcoe(&mut self, names: &mut Names, args: Args) -> Node {
        let mut a = self.ts.arg_vec(args);
        let around = self.family_of_a_tcoe;
        if let Tm::Bind(z, spec) = self.ts.get(a[2])
            && let Tm::Spec(run) = self.ts.get(spec)
        {
            let family = crate::readback::spec_as_a_term(self.ts, run);
            a[2] = self.ts.add(Tm::Bind(z, family));
            self.family_of_a_tcoe = Some(family);
        }
        let [r, s, line] = [a[0], a[1], a[2]].map(|x| self.go(names, x));
        self.family_of_a_tcoe = around;
        let carried = self.nodes.len();
        let indices = self.all(names, &a[4..]);
        // (the surface language has no place for them)
        self.not_written(carried);
        let after = self.nodes.len();
        // (antt synthesizes the type of the `u` of `tcoe r s (i. X p̄) u`)
        self.synthesized = true;
        let u = self.go(names, a[3]);
        // One writes `tcoe r s (i. X p̄) u`: antt reads the indices off the type that it synthesizes for `u`. So that is all that is
        // written where the text of `u` fixes its type, and neither the indices nor `u` hold a metavariable or a cut
        if self.synthesizes(names, a[3])
            && self.plain(names, after, self.nodes.len() - 1, true)
            && self.none_always_shown_since(carried)
        {
            self.the_next_node_is_quiet();
            return Node::TCoe(r, s, line, indices, None, u);
        }
        // Elsewhere the type of `u`, which holds the indices, is written in a `let`. Only a copier that knows
        // the implicit positions ([`Copier::knowing_implicits`]) writes a type as the surface language reads it: the copy of
        // another holds none, and is written in the kernel's form.
        let known = self.of.telescopes.is_some();
        let Some(ty) = known.then(|| moved_by_a_tcoe(self.ts, &a)).flatten() else {
            return Node::TCoe(r, s, line, indices, None, u);
        };
        // The core text format does not write that type, so there it must take none of the display's room. Within it the
        // type beside another `tcoe` does take room, so that the walk stays bounded by the cap.
        let outermost = !std::mem::replace(&mut self.beside_a_tcoe, true);
        let room = (self.left, self.unfoldings_left);
        let ty = self.go(names, ty);
        if outermost {
            (self.left, self.unfoldings_left) = room;
            self.beside_a_tcoe = false;
        }
        // (the node that is returned is the next that is made)
        (self.lets).push((
            NodeId(self.nodes.len() as u32),
            self.fresh_like(names, "x".into()),
        ));
        Node::TCoe(r, s, line, indices, Some(ty), u)
    }

    /// By field of a record type: whether the surface's syntax binds it by a name apart from its label, `x as x' : A`. It does if the label is spelled like a
    /// variable that occurs in a later field, which it would hide. What [`Self::marked_under_a_label`] lists counts as occurring.
    /// (Out of line: [`Self::go`]'s frame is paid once for each level of a term.)
    #[inline(never)]
    fn binders_apart(&self, names: &Names, fs: antt_terms::syntax::Fields) -> Vec<bool> {
        let ts = self.ts;
        // (with no module set the copy is for no reader of the surface language: it holds what the plain printer prints, node for node)
        if self.of.home.prefix.is_empty() {
            return Vec::new();
        }
        let apart = |j: usize| {
            let label = ts.name_str(ts.field(fs, j).0);
            // (whether the variable at position `k` occurs in a later field; field `i` binds position `names.len() + i`)
            let later = |k: usize| {
                (j + 1..fs.len()).any(|i| {
                    let index = (names.len() + i - 1 - k) as u32;
                    self.marked_under_a_label.contains(&k) || occurs(ts, ts.field(fs, i).1, index)
                })
            };
            // (the nearest variable of that spelling; an outer record type's binder is one too)
            let hidden = (&*label != "_" && names.held_from(&label, self.floor) > 0)
                .then(|| (self.floor..names.len()).rfind(|k| names[*k] == label));
            // (and those that are lent as `T.x`, which are read through `T`)
            let behind_it =
                |k: &usize| (names[*k].split_once('.')).is_some_and(|it| it.0 == &*label);
            let lends = self.lent().next().is_some();
            // (a text that is shown as written is not entered, so each of its words counts)
            let mut words = self.of.as_written.iter().flat_map(|it| words_of(&it.1));
            (j + 1 < fs.len() && words.any(|word| *word == *label))
                || hidden.flatten().is_some_and(later)
                || (lends && (self.floor..self.given).filter(behind_it).any(later))
        };
        (0..fs.len()).map(apart).collect()
    }

    /// Adds to [`Self::marked_under_a_label`], unless the copy is one that keeps such marks.
    #[cold]
    #[inline(never)]
    fn note_a_mark_under_a_label(&mut self, position: usize) {
        let keeps =
            self.of.home.prefix.is_empty() || self.copying_for == Some(crate::show::Syntax::Core);
        if !keeps && !self.marked_under_a_label.contains(&position) {
            self.marked_under_a_label.push(position);
        }
    }

    /// The record type `t` with binders apart from labels, `record {x as x' : ℕ; y : Vec ℕ x}`, beside the type as it is, `record {x : ℕ; y : Vec ℕ x@1}`, for the core text, which
    /// reads that mark.
    #[cold]
    #[inline(never)]
    fn copied_for_each_syntax(&mut self, names: &mut Names, t: TmId, begins: bool) -> Node {
        // (the surface's syntax does not write the first copy, so it takes none of the display's room)
        let (from, room) = (self.nodes.len(), (self.left, self.unfoldings_left));
        self.copying_for = Some(crate::show::Syntax::Core);
        let as_it_is = self.go(names, t);
        self.not_written(from);
        (self.left, self.unfoldings_left) = room;
        self.copying_for = Some(crate::show::Syntax::Surface);
        self.begins = begins;
        let parted = self.go(names, t);
        self.copying_for = None;
        Node::Parted(parted, as_it_is)
    }

    /// The copies of the pairs `of`, each a face with what stands at it. `by`: how antt reads the second of each pair, if that is known.
    fn pairs(
        &mut self,
        names: &mut Names,
        of: &[(TmId, TmId)],
        by: Option<Box<ReadBy>>,
    ) -> Box<[(NodeId, NodeId)]> {
        of.iter()
            .map(|&(face, b)| {
                let a = self.go(names, face);
                let a = self.stands_in_a_formula(a);
                self.read_by = by.clone();
                let outside = (self.at_ends.len(), self.equal_dimensions.len());
                self.assume(names, face);
                let b = self.under_the_face(names, (face, names.len()), b);
                self.equal_dimensions.truncate(outside.1);
                if self.at_ends.len() > outside.0 {
                    self.at_ends.truncate(outside.0);
                    self.types_moved += 1;
                }
                (a, b)
            })
            .collect()
    }

    /// Notes which dimension variables the face `phi`, which stands under `names`, sets to an end of the interval ([`Self::at_ends`]): those of its equations, if it is an equation
    /// or a conjunction. An equation between two variables sets the one to whatever end the other is at: `i = j ∧ i = 0`. Such an equation is kept while the walk is under its
    /// face ([`Self::equal_dimensions`]), so the end may come from a face around it or from one further in. Of a disjunction nothing is noted: it does not say which of its sides holds.
    fn assume(&mut self, names: &Names, phi: TmId) {
        let (ts, before) = (self.ts, (self.at_ends.len(), self.equal_dimensions.len()));
        let position = |i: antt_terms::syntax::Ix| names.len().checked_sub(1 + i.0 as usize);
        for p in conjuncts(ts, phi) {
            let (i, end) = match ts.get(p) {
                Tm::CofEq(r, s) => match (ts.get(r), ts.get(s)) {
                    (Tm::Var(i), Tm::I0) | (Tm::I0, Tm::Var(i)) => (i, false),
                    (Tm::Var(i), Tm::I1) | (Tm::I1, Tm::Var(i)) => (i, true),
                    (Tm::Var(i), Tm::Var(j)) => {
                        self.equal_dimensions.extend(position(i).zip(position(j)));
                        continue;
                    }
                    _ => continue,
                },
                _ => continue,
            };
            self.at_ends.extend(position(i).map(|at| (at, end)));
        }
        // (An end goes from a variable to those that are equal to it, and on from those: each equation is gone along once from either side, so the cost of one call follows the
        // number of equations that are kept and of variables that are set. Of two entries for one variable the later one counts, as in [`Self::end`]. A face that adds nothing is not
        // gone through: what was kept has been followed already.)
        let adds = (self.at_ends.len(), self.equal_dimensions.len()) != before;
        if adds && !self.equal_dimensions.is_empty() {
            use std::collections::BTreeMap;
            let mut set: BTreeMap<usize, bool> = self.at_ends.iter().copied().collect();
            let mut beside: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
            for &(i, j) in &self.equal_dimensions {
                beside.entry(i).or_default().push(j);
                beside.entry(j).or_default().push(i);
            }
            let is_set = |at: &usize| set.contains_key(at);
            let mut from: Vec<usize> = beside.keys().copied().filter(is_set).collect();
            while let Some(at) = from.pop() {
                let end = set[&at];
                for &other in &beside[&at] {
                    // (what is set already stays as it is)
                    if let std::collections::btree_map::Entry::Vacant(unset) = set.entry(other) {
                        unset.insert(end);
                        self.at_ends.push((other, end));
                        from.push(other);
                    }
                }
            }
        }
        if self.at_ends.len() > before.0 {
            self.types_moved += 1;
        }
    }
}

/// The type of what a `tcoe` moves, whose run is `a`: its line at `r`, applied to its indices. `None` if the line is no binder.
fn moved_by_a_tcoe(ts: &Terms, a: &[TmId]) -> Option<TmId> {
    let Tm::Bind(_, family) = ts.get(a[2]) else {
        return None;
    };
    let at_r: Result<TmId, std::convert::Infallible> =
        ts.rebuild_free_vars(family, &mut |ts, _, i, under| {
            Ok(match i {
                0 => ts.shift(a[0], 0, under),
                _ => ts.add(Tm::Var(antt_terms::syntax::Ix(i - 1 + under))),
            })
        });
    let Ok(at_r) = at_r;
    Some(a[4..].iter().fold(at_r, |f, e| ts.add(Tm::App(f, *e))))
}

/// What stands after the last dot of an item's whole name.
fn last_segment(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// The positions of the zero and of the successor among `d`'s constructors, if `d` is shaped like the natural
/// numbers: one plain sort, no parameters or level parameters, and exactly two constructors, one without
/// fields and one whose only field is the sort itself, in either order. By shape, so that no name is
/// reserved. antt-elab reads a numeral at such a type, and a closed term of one is copied as a numeral: one
/// test serves both, so that what is shown reads back. (antt-elab reads none past 700,000. A larger number is
/// copied as a numeral all the same.)
pub fn unary_shape(d: &antt_terms::data::DataDecl) -> Option<(u32, u32)> {
    use antt_terms::data::{ConDecl, FieldKind};
    if d.nsorts() != 1 || d.nparams() != 0 || d.level_params != 0 || !d.is_plain() {
        return None;
    }
    let [a, b] = &d.cons[..] else { return None };
    let is_suc = |c: &ConDecl| {
        matches!(
            c.kinds[..],
            [FieldKind::Rec {
                sort: 0,
                arity: 0,
                ..
            }]
        )
    };
    if a.kinds.is_empty() && is_suc(b) {
        Some((0, 1))
    } else if b.kinds.is_empty() && is_suc(a) {
        Some((1, 0))
    } else {
        None
    }
}

#[cold]
#[inline(never)]
fn stack_exhausted(stack: StackBudget) -> ! {
    std::panic::panic_any(antt_terms::store::ResourceLimitExceeded {
        resource: antt_terms::store::Resource::Stack,
        bytes: 0,
        limit: stack.bytes() as u64,
        steps: 0,
    })
}
