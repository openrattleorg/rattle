// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What a group is asked for, what it puts to the kernel, and what it gives back.

use crate::Name;
use crate::call::{self, No, Task};
use crate::finding::parts::Sortless;
use crate::finding::{
    Blank, BlankOrigin, Finding, KernelKind, Limit, Said, Shown, Sym, Thing, Told, Unsolved,
};
use crate::ids::{Item, Level, Place};
use crate::rows::{Fixity, How, Implicit, Kernel};
use crate::syntax::{TmId, Var};

#[derive(Clone, Debug, PartialEq)]
pub struct Mode {
    pub ask: Ask,
    /// a declaration with holes stands by its signature
    pub allow_holes: bool,
    /// internal `--allow-holes` signature-only recovery (`signature_by_the_core`), distinct from a user-written `axiom`
    pub signature_recovery: bool,
    /// [`Made::hovers`] are wanted
    pub hovers: bool,
    /// a tactic that refuses may try more, to add advice to its words
    pub advice: bool,
    pub asked: Asked,
    /// The run tries a probe `{! e !}`: the tree has `e` where the probe stood, at this place. `true`: only the notes of the tactics in
    /// `e` are wanted.
    pub probe: Option<(Place, bool)>,
    /// the limits of the group's task: steps, bytes of values, the lowest address of the stack
    pub steps: u64,
    pub bytes: u64,
    pub floor: usize,
}

/// What else an editor asks, where hovers are wanted, or a host.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Asked {
    /// types only of what lies inside this stretch
    pub within: Option<Place>,
    /// the terms of the nodes that cover this stretch ([`Shows::Term`])
    pub terms_over: Option<Place>,
    /// [`Made::filled`], and no types; a term is read only if its place touches this stretch
    pub fillings: Option<Place>,
    /// the expected types around a refusal, and with hovers around a hole, of which the host wants parts ([`Shows::Goal`])
    pub goals: bool,
    /// the work that reading one type back may take, if more than a message's term gets
    pub work: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    Whole,
    /// An abstract function by its signature: the symbol, the holder with no body yet, the constant. The body is not read.
    Statement,
    /// Up to the `open` line at which the tree is cut off, for [`Made::opened`]. Nothing is put.
    UpToTheOpen,
    /// What is derived from the tree's data declaration, which was admitted under this id before the prelude was whole.
    Derived(u32),
}

/// One part for the kernel (docs/kernel/wire.md).
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub what: What,
    /// whether a refusal is to say more than its kind
    pub worded: bool,
    /// the item's whole name; empty for a question
    pub name: String,
    /// a part of tag 1, 2, 3 or 5 (docs/kernel/wire.md), whose names and levels count from 0
    pub bytes: Vec<u8>,
    /// where a refusal of it stands, unless it names one of these nodes
    pub place: Place,
    pub places: Vec<(u32, Place)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Def(Role),
    /// the whole names of the sorts and of the constructors
    Data(Vec<String>, Vec<String>),
    Record,
    Question(About),
}

/// Names and shapes: s4 §4.12, §4.14, §4.15; Appendix B.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// what the row stands for: a definition, an axiom, a sealed constant
    Declared,
    /// a declaration with holes, by its type alone
    Assumed,
    Symbol,
    /// `f.@unfolding`
    Holder,
    Twin,
    Where,
    Call,
    Shared,
    /// `x.@unfold-k`, and what holds its body
    Form,
    HolderOfAForm,
    /// `R.f`
    Projection,
    /// s6 §6.7
    Derived,
    /// `h.@clauses`
    Clauses,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum About {
    /// a written clause, or a case of an `elim`, computes as written
    Clause,
    /// text that was read and is in no term
    Dropped,
    /// a tactic's proof, which it writes another way after a no
    Proof,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Yes,
    /// of a question: the sides differ
    Differ,
    /// the session keeps the words under that number
    No(KernelKind, Said, Option<Place>),
    Limit(Limit, Said),
}

#[derive(Debug, Default)]
pub struct Made {
    /// Refused, declined or at a limit. `None`: admitted, or with holes or open blanks.
    pub stop: Option<Finding>,
    /// One for each name, in order: a function; a block's members; a record, then its fields; each sort, then its constructors; what an
    /// `open` defines.
    /// Empty where the group stopped before it knew: all are then unadmitted.
    pub rows: Vec<Declared>,
    /// Of a data declaration. If one of these, or a record's projection, is refused, `stop` says so and `rows` still name the type, which
    /// stays.
    pub derived: Vec<(crate::ids::Sort, crate::rows::Derived)>,
    /// of an `open`: what each listed name is
    pub opened: Option<Vec<Opened>>,
    /// Of functions with holes or open blanks: what their bodies have put lies after this mark and goes once all is told. The signatures
    /// that were put last stay.
    pub lifted: Option<crate::looks::Mark>,
    /// how far the signature got by itself
    pub signature: Signature,
    pub holes: Vec<Hole>,
    /// blanks that nothing determined
    pub unsolved: Vec<Unsolved>,
    pub notes: Vec<Note>,
    pub hovers: Vec<Hover>,
    pub filled: Vec<Filled>,
    /// by the blank of a hole
    pub found_again: Vec<(Blank, FoundAgain)>,
    /// What tactics have said, by the numbers in `Matter::ByATactic` and `NoteKind::Tactic`, each with the number of its task if it shows
    /// terms.
    pub nos: Vec<(No, Option<u32>)>,
    pub remarks: Vec<(call::Note, Option<u32>)>,
    pub tasks: Vec<Task>,
    /// what the handles of all these stand for; a term is the number of a node of `shown`
    pub told: Told<u32, Level>,
    /// nodes as on the wire, whose names and levels count from 0, and one form more, which no kernel reads: a blank is tag 51, its number,
    /// how many of the first variables it shares, how many it skips, and the terms for the rest of its context; level blank k is parameter
    /// 65536 + k
    pub shown: Vec<u8>,
    /// Filling in `told` and `shown` stopped, at this limit or on a fault: they are empty.
    pub untold: Option<Option<Limit>>,
    /// of a definition in blocks: which of their parameters it uses
    pub uses: Option<Vec<bool>>,
    /// the holes that a group may hold though it is admitted: those of a term in reserve that was never read
    pub holes_spared: Vec<crate::syntax::TmId>,
    /// what was said where the core's code broke, in any run
    pub broke: Vec<String>,
    /// some of that was before the verdict, and not where words were made
    pub broke_deciding: bool,
    pub steps: u64,
    /// if a limit stopped the search for what determines implicit arguments: whose they are, and their names
    pub examined: Option<(Thing, Vec<String>)>,
    /// if a single charge was larger than the limit: the steps before it
    pub one_charge: Option<u64>,
    /// those of the run that took most
    pub largest: u64,
    /// the most work beside evaluation that a run did, five units to a step
    pub beside: u64,
    /// Each time a tactic was run, with the steps of its task; a note's `@making` is a number here. One that is no case of the call (it
    /// waited, or is of an earlier run) has no call.
    pub calls: Vec<(Option<crate::syntax::TmId>, u64)>,
    /// `steps`, by [`Phase`]
    pub phases: [u64; 6],
    /// a run that has guessed what is left open, and ended with nothing open: its `told.fits`
    pub guessed: Option<Box<Made>>,
    pub peak_bytes: u64,
    /// how many terms cost too much to be compared with what they were made from
    pub unheld: u32,
    /// the words of a panic while terms were compared with what they were made from, which moves no verdict
    pub hold_broke: Option<String>,
    /// of a run of many steps: the definitions that it unfolded, with how often
    pub unfolded: Vec<(u32, u64)>,
    /// the longest first
    pub solved_late: Vec<SolvedLate>,
    /// of a run of many steps: the solutions that took long to write out, the largest first
    pub large: Vec<SolvedLate>,
    /// the most steps first
    pub own_work: Vec<OwnWork>,
    /// blanks made and solved
    pub blanks: (u32, u32),
    /// clauses whose right side was carried over from the compiled case (s6 §6.8): by a rule of the text, and since it could not be read
    /// apart
    pub carried: (u32, u32),
}

/// A blank with its place, its origin and its binder's name (s7 §7.1). `steps`: in `solved_late`, how long comparisons went on without
/// it; in `large`, how long writing its solution took.
#[derive(Clone, Debug)]
pub struct SolvedLate {
    pub at: Place,
    pub origin: BlankOrigin,
    pub binder: Option<(Sym, String)>,
    pub steps: u64,
}

/// Work that no text asks for by name, where it took many steps (s7 §7.1).
#[derive(Clone, Debug)]
pub struct OwnWork {
    pub doing: Doing,
    pub whose: Option<LeftOut>,
    pub steps: u64,
    /// of the term that it made: its nodes as a graph, and as a tree if that could be counted
    pub term: Option<(u64, Option<u64>)>,
}

/// Where the text leaves something out, what, and the name of its binder.
pub type LeftOut = (Place, BlankOrigin, Option<(Sym, String)>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    Universe,
    OneElement,
    Cutting,
    WritingOut,
    Retrying,
    ReadingBack,
}

/// What steps are spent on.
#[derive(Clone, Copy, Debug, Default)]
pub enum Phase {
    #[default]
    Signature,
    Terms,
    Unification,
    Clauses,
    Confirmation,
    Zonking,
}

/// What caused a declaration's type or body to be marked choice-sensitive (C116 Layer 3a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChoiceKind {
    /// A tactic call (excluding the cubical language primitive `cap`).
    Tactic(String),
    /// A tactic cutoff or choice-sensitive combinator (such as `first_of`).
    HeuristicCutoff(String),
    /// An `unfold … in` expression.
    UnfoldIn,
    /// A synthesized instance lookup.
    InstanceLookup,
}

impl ChoiceKind {
    /// Human-readable description for provenance diagnostics.
    pub fn describe(&self) -> String {
        match self {
            ChoiceKind::Tactic(name) => format!("tactic `{name}`"),
            ChoiceKind::HeuristicCutoff(name) => format!("heuristic choice in `{name}`"),
            ChoiceKind::UnfoldIn => "`unfold … in`".to_string(),
            ChoiceKind::InstanceLookup => "synthesized instance lookup".to_string(),
        }
    }
}

/// Required provenance witness whenever a choice-sensitivity mark is set (C116 Layer 3a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceWitness {
    pub kind: ChoiceKind,
    pub place: Place,
    /// Dependency through which this mark propagated, if indirect.
    pub through: Option<Item>,
    /// True when the mark propagated from a dependency's unfolded body under §4.14;
    /// false when it came from a signature/type.
    pub from_body: bool,
}

/// Separate type and body choice-sensitivity marks for a declaration (C116 Layer 3a).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChoiceMarks {
    pub type_choice: Option<ChoiceWitness>,
    pub body_choice: Option<ChoiceWitness>,
}

impl ChoiceMarks {
    pub fn is_any(&self) -> bool {
        self.type_choice.is_some() || self.body_choice.is_some()
    }
}

/// The part of a new row that elaboration decides; the session adds what the text says. Of a constructor, `telescope` has its fields, and
/// `determined` its fields and then its type's parameters.
#[derive(Clone, Debug, PartialEq)]
pub struct Declared {
    /// of its name
    pub place: Place,
    pub kernel: Kernel,
    pub telescope: Vec<Option<Implicit>>,
    pub determined: Vec<Option<How>>,
    /// In-memory C116 Layer 3a choice-sensitivity marks (not persisted until Layer 3b).
    pub choice: ChoiceMarks,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Opened {
    /// the field's row; none for a label of a record type with no name
    pub row: Option<Item>,
    /// the projections by which the kernel comes to it; empty: as written
    pub labels: Vec<String>,
    pub fixity: Option<Fixity>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Signature {
    #[default]
    Rejected,
    HasHoles,
    Admitted,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hole {
    pub place: Place,
    pub name: Option<Name>,
    pub is: HoleIs,
}

#[derive(Clone, Debug, PartialEq)]
pub enum HoleIs {
    /// The blank that stands for it has the goal's type and context. `boundary`: what a filling must be on each face that is carried to
    /// it; with a face of a path constructor's case, the call that it is. `probe`: `{! e !}`, and whether `e` gave the type.
    Goal {
        blank: Blank,
        boundary: Vec<(Shown, Shown, Option<Shown>)>,
        probe: Option<bool>,
        /// the signature's implicit binders that lie ahead, past an explicit one
        ahead: Vec<Thing>,
    },
    /// under this face, which cannot hold
    Unreachable(Shown),
}

/// The instances that a look-up at a hole would find: a print of its goal may leave them out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FoundAgain {
    /// instance variables
    pub levels: Vec<u32>,
    /// Chains of calls `f ⦃g ⦃… x⦄⦄`: the ids of the instances `f`, `g`, …, and of `x` its level (`Ok`) or, if it is an instance, its id.
    pub calls: Vec<(Vec<u32>, Result<u32, u32>)>,
}

/// In the order of reading: of two at one place, in one branch of one copy, the later counts.
#[derive(Clone, Debug, PartialEq)]
pub struct Hover {
    pub at: Hovered,
    pub is: Shows,
    /// which reading of a clause's text it comes from; 0 outside matches
    pub copy: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hovered {
    Node(TmId),
    /// The name that heads this application, section or call, or that the node is; of an operator, each part.
    Head(TmId),
    Binder(Var),
    /// the label of this projection
    LabelOf(TmId),
    /// the label, or the `_` of a pattern, that is written here
    Token(Place),
    Formula(Place),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shows {
    /// a name's type
    Name(Shown),
    Checked(Shown),
    Synthesized(Shown),
    /// of a head: the types of its explicit arguments, then that of the application
    AtItsUse(Vec<Shown>),
    /// of a binder: the type that the context of this handle has for it
    Bound(Shown),
    /// a type in no universe
    Sortless(Sortless),
    Dimension,
    Cofibration,
    /// field `k` of a declared record; `given`: in a record term
    Field {
        record: u32,
        k: u32,
        given: bool,
    },
    /// the node's term, and its type unless it is a pretype
    Term(Shown, Option<Shown>),
    /// what the node is checked against
    Goal(Shown),
    /// a tactic's account of its call, by its number in [`Made::remarks`]
    Account(u32),
}

impl Hover {
    pub fn shown(&self) -> impl Iterator<Item = Shown> {
        let (one, more) = match &self.is {
            Shows::Name(it) | Shows::Checked(it) | Shows::Synthesized(it) | Shows::Bound(it) => {
                ([Some(*it), None], &[][..])
            }
            Shows::Goal(it) => ([Some(*it), None], &[][..]),
            Shows::Term(t, ty) => ([Some(*t), *ty], &[][..]),
            Shows::AtItsUse(all) => ([None; 2], &all[..]),
            _ => ([None; 2], &[][..]),
        };
        one.into_iter().flatten().chain(more.iter().copied())
    }
}

/// A written `_`, or an implicit argument or field that is left out.
#[derive(Clone, Debug, PartialEq)]
pub struct Filled {
    /// the `_`, or the application up to the argument that is written next
    pub at: Place,
    /// `Written`, `Implicit` or `Field`
    pub origin: BlankOrigin,
    /// the application
    pub of: Option<TmId>,
    /// what stands there; if it is not `read`, only its context counts
    pub term: Shown,
    pub read: bool,
}

/// Said beside a verdict, whatever it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub place: Place,
    pub kind: NoteKind,
    pub of: Vec<Thing>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfACall {
    /// at the call: its last argument is refused against this type
    Left(Shown),
    /// at the blank, which the tactic has solved by its own choice
    Decided(Blank),
    /// at a call that `first_of` went past, which could not use its list or goal
    PassedOver,
    /// at a refused call in an entry, the rest of which is not read
    NotRead,
    /// at a refused call whose text names a variable, the second of `of`, that is bound to a hole
    BoundToAHole,
}

/// What is passed over under a face that can never hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dead {
    /// the body of a face or tube, the sides of a pair, the type after `[φ] →`
    Term,
    /// what a `V`, `vin` or `vproj` has where its dimension is 0
    InAV,
    /// a term that is checked at `[φ] → A`
    AtAPartialType,
    Section,
    /// the body of a λ, with the binders after the hypothesis
    Binders,
    /// the body of a clause, with the patterns after the hypothesis, and perhaps a `where` block
    Patterns {
        block: bool,
    },
    /// the rest of a telescope
    Telescope,
    /// a tube in the face of a path constructor
    TubeInAFace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteKind {
    /// a pattern's variable may be spelled like a constructor of its type, which is a data type
    VariableLikeAConstructor {
        var: Var,
        sort: crate::ids::Sort,
        in_a_match: bool,
    },
    /// the same is not known, since the variable's type takes too long to compute
    VariableAtADearType(Var),
    /// this text stands under this face, which can never hold, and is neither checked nor used
    NeverHolds(Shown, TmId, Dead),
    /// a name on an `unfolding` line or in `unfold … in` that unfolds nothing
    UnfoldsNothing,
    SignatureNotAdmitted,
    /// the cases of this `elim` were not put to the kernel, since too many others nest in it (s6 §6.8)
    NestNotChecked,
    /// a tactic's, by its number in [`Made::remarks`]
    Tactic(u32),
    /// of a call; `of` names its tactic first
    Call(OfACall),
}
