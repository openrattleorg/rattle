// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The types of findings' fields.

use super::{Blank, KernelKind, Limit, Meta, Place, Said, Shown, ShownLevel, Thing};

/// Binders that no text binds at the refusal's place, beneath which all its terms stand.
pub type Beneath = Vec<UnwrittenBinder>;

/// The operator of a section, if it has a name.
pub type Operator = Option<Thing>;

super::shapes! {
    /// A binder of a λ.
    enum AtBinder {
        /// a name, or `_`
        Name { written: Thing },
        /// a record's pattern
        PatternOfARecord,
        /// a tuple pattern
        TuplePattern,
    }

    /// One of the three sorts that may only be a binder's domain.
    copy enum BinderSort {
        /// `𝔽`, the cofibrations
        Cofibrations,
        /// `𝕀`, the interval
        Interval,
        /// `[φ]`, the proofs of a cofibration
        Proofs,
    }

    /// What caused a declaration's type or body to be marked choice-sensitive (C116 Layer 3a).
    copy enum ChoiceCause {
        /// a tactic call (excluding `cap`)
        Tactic,
        /// a heuristic choice (such as `first_of`)
        HeuristicCutoff,
        /// an `unfold … in` expression
        UnfoldIn,
        /// a synthesized instance lookup
        InstanceLookup,
    }

    /// A case of an `elim` on a variable.
    struct Case {
        /// the variable that the `elim` matches on
        variable: Thing,
        /// the head of the case's pattern
        pattern: Place,
    }

    /// A form that has no rule of synthesis, or none as it is written.
    copy enum CheckedOnly {
        /// `elim` without its scrutinee or its motive
        Elim,
        /// `record {}`
        EmptyRecord,
        /// `0` or `1`
        Endpoint,
        /// `hcom`
        Hcom,
        /// a λ
        Lambda,
        /// a numeral
        Numeral,
        /// a quoted text
        QuotedText,
        /// `record { … }` with fields
        RecordValue,
        /// a system
        System,
        /// a tuple
        Tuple,
        /// `unfold … in`
        Unfold,
        /// `vin`
        Vin,
    }

    /// How the way back to a `data` declaration closes, where it is not by the declaration's own name.
    struct ClosedByAConstructor {
        /// the member of the block that names the constructor: the last on the way, or the function itself
        named_by: Thing,
        constructor: Thing,
    }

    /// What names a field of a record.
    copy enum FieldNamedBy {
        /// the list of an `open`
        Open,
        /// a record's pattern
        PatternOfARecord,
        /// a projection, `.f` or `.3`
        Projection,
    }

    /// What has to be closed in the middle of a declaration.
    enum ForTheKernel {
        /// a type under a cofibration, in one of its branches
        TypeInABranch,
        /// the `B` of the V type that a `vproj` projects from
        UniverseOfAType,
        /// the parameters of the data type that an `elim … as` splits
        ParametersOfAnElim,
        /// the type that an `elim` must produce
        GoalOfAnElim,
        /// a value in the context of a recursive call
        ValueAroundACall,
        /// an entry of a tactic's list
        Entry,
        /// the body of a clause
        Clause,
        /// the type of an omitted `⦃binder⦄` of `head`, or of the variable `instance` that it may be
        InstanceArgument { binder: Thing, head: Thing, instance: Option<Thing> },
    }

    /// The call whose explicit argument was refused by its own check: for hints alone.
    struct InACall {
        call: Place,
        argument: Place,
        head: Thing,
        /// the type of what the argument is given to; `𝕀` if that is not known
        ty: Shown,
        /// the check solved something
        solved: bool,
    }

    /// What a tube or a face was written under.
    copy enum Former {
        /// a `com`, whose parts are tubes
        Com,
        /// an extension type, whose parts are faces
        ExtensionType,
        /// an `hcom`, whose parts are tubes
        Hcom,
        /// no former: a term at `[φ ∨ ψ] → A`, which is elaborated once in each branch
        PartialElement,
        /// a cubical subtype, whose parts are faces
        Subtype,
        /// a system, whose parts are faces
        System,
    }

    /// Why a text is read more than once.
    copy enum ReadAgain {
        /// names share it
        ForEachName,
        /// it stands under a face that splits
        OnEachSide,
        /// its clause covers several cases
        InEachCase,
    }

    /// What is never inferred.
    copy enum NeverInferred {
        /// a cofibration
        Cofibration,
        /// a dimension: dimension arguments are always written
        Dimension,
        /// the proof of a cofibration, which is never written either
        ProofOfACofibration,
        /// a recursive field of a constructor, which no later field's type nor the target can mention
        RecursiveField,
    }

    /// What stands where a dimension is read.
    enum NoDimension {
        /// any other form
        AnotherForm,
        /// `i ∧ j` or `i ∨ j`
        Connection,
        /// no explicit argument, in an application at an extension type. `nth`: which of the extension type's dimensions, counted from 1.
        NoArgument { nth: u32, arity: u32 },
        /// no explicit argument, among a section's operands
        NoOperand,
        /// a name that is no variable of the context here
        NoVariableHere,
        /// the numeral `0` or `1`, which only another front end makes
        Number,
        /// a variable whose type is not determined yet; whatever that becomes, it lies in a universe
        VariableOfAnOpenType { waits_on: Blank },
        /// a variable of another type
        VariableOfAnotherType { actual: Shown },
    }

    /// Why a definition is no path-type definition, one that unfolds to `(i : 𝕀) → A [ i = 0 ↦ x | i = 1 ↦ y ]` over exactly its family `A`
    /// and its endpoints `x` and `y`: the first thing in the way.
    copy enum NoPathType {
        /// what stands on a face is not one of the definition's arguments by itself
        EndpointComputed,
        /// an endpoint is not declared in the family, `(x : A)`
        EndpointNotInTheFamily,
        /// the line of the extension type is not one of the definition's arguments by itself: it is computed
        FamilyComputed,
        /// the family is not declared as `(A : Type ℓ)`
        FamilyNotAType,
        /// the definition takes an argument that is neither the family nor an endpoint
        FurtherArguments,
        /// it unfolds to something other than an extension type
        NotAnExtensionType,
        /// it, or a definition that it unfolds to, has no body to read: an axiom, say, or a declaration with holes that stands by its
        /// signature
        NotRead,
        /// the extension type's faces are not `i = 0` and `i = 1`, one of each
        NotTheTwoEndpoints,
        /// the family's universe is compound, `Type (ℓ + 1)`, or the definition has a level parameter of its own beside the family's
        OtherLevels,
        /// it, or a definition that it unfolds to, is sealed: antt looks through no sealed definition here, whatever stands behind it
        Sealed,
        /// the extension type has several dimensions
        SeveralDimensions,
        /// it unfolds to an application that computes no further
        StuckApplication,
    }

    /// How a binder is written that is not explicit.
    copy enum NotExplicit {
        /// `{x : A}`
        Implicit,
        /// `⦃x : A⦄`
        Instance,
        /// `[φ]`, the proofs of a cofibration
        Proofs,
    }

    /// Why a look-up fills nothing.
    enum NotFilled {
        /// the goal does not show every argument of the instance
        ArgumentLeftOpen { goal: Shown, instance: Thing },
        /// the goal or the instance binds a dimension, a cofibration or a proof of one
        BindsADimension { goal: Shown },
        /// the goal is a function type, and the type of the instance is stuck on one of its arguments
        EndsInAnArgument { goal: Shown, instance: Thing },
        /// what the types say of the argument does not hold of the one instance that fits
        DiffersFromTheTypes { found: Shown },
        /// the goal says what stands for a premise of the instance, and the look-up finds another or none
        GoalNamesAnother { instance: Thing, premise: Shown },
        /// what fits holds a private instance, and other modules read the text; `holds`: the instance unfolds, to text that names this private item
        IsPrivate { instance: Thing, holds: Option<Thing> },
        /// the instance fits the goal, an enclosing `elim` with no motive takes it apart, and no other fit equals it
        IsTakenApart { goal: Shown, instance: Thing },
        /// no instance fits; `premise`: one would, but nothing fits this premise of it
        NoneFits { premise: Option<Shown> },
        /// the instance may fit a premise of `of` that can lead back to itself and need not get smaller, so its own premise is not looked up;
        /// `ring`: the instances on that way, if none of them gets smaller, or else those on one shortest way from `premise` back to `of`; `fits`: another one fits the argument's type
        PremiseNotFollowed { instance: Thing, premise: Shown, of: Thing, ring: Vec<Thing>, fits: Option<Shown> },
        /// two fit, and they are not equal
        TwoFit { goal: Shown, first: Shown, second: Shown },
    }

    /// The two sides of a comparison that had to wait, as the solver recorded them: either way round.
    struct PairThatWaited {
        /// the binders that conversion went under on its way to the pair, if one of them stands in the pair
        beneath: Option<Box<Beneath>>,
        sides: SidesThatWaited,
    }

    /// A refusal of the kernel's own.
    struct Refused {
        /// the kernel's kind, which is the error's too
        kind: KernelKind,
        /// the number of the kernel's answer
        sentence: Said,
        /// the limit that was met, if the refusal names one
        limit: Option<Limit>,
    }

    /// What was compared.
    enum SidesThatWaited {
        /// two universe levels
        Levels { left: ShownLevel, right: ShownLevel },
        /// the universe of a metavariable's solution, and the universe that it must lie in. `of`: the metavariable.
        Universe { of: Meta, level: ShownLevel },
        /// two terms at `ty`, or two types
        Values { left: Shown, right: Shown, ty: Option<Shown> },
    }

    /// Why the solver answered "different".
    enum Solvers {
        /// The kernel refuses the only candidate for `subject`.
        CandidateRefused { subject: Blank, said: Said },
        /// Two universe levels have no common solution.
        Levels { one: ShownLevel, other: ShownLevel },
        /// What was found for `subject` lies in no universe.
        NoUniverse { subject: Blank, family: bool, found: Sortless },
        /// The value of `subject` would have to contain itself.
        Occurs { subject: Blank },
        /// The only candidate for `subject`, a path, differs on a face from what the path's type states there.
        OffItsBoundary { subject: Blank },
        /// The value of `subject` would have to mention the variable of this level, which it cannot see.
        OutOfScope { subject: Blank, level: u32 },
        /// What was found for `subject` lies in another universe than the one that is wanted.
        Universe { subject: Blank, family: bool, wants: ShownLevel, has: ShownLevel },
    }

    /// What lies in no universe.
    copy enum Sortless {
        /// `𝔽`
        Cofibrations,
        /// `𝕀`
        Interval,
        /// a pretype
        Pretype,
        /// a proof sort `[φ]`
        Proofs,
    }

    /// In what a target's arguments differ from the declaration.
    enum TargetsFault {
        /// What stands after the parameters is not one plain term for each explicit index, with implicit ones by name among them.
        Indices { given: u32, named: bool },
        /// An explicit parameter is not written in its turn: nothing is left, or an argument given by a name stands there.
        Parameter { nth: u32 },
    }

    /// What takes no level arguments.
    copy enum Unleveled {
        /// a constructor: they are its data type's
        Constructor,
        /// a hole
        Hole,
        /// a variable
        Variable,
        /// a `where`-bound function: it is at the enclosing declaration's own levels
        WhereBoundFunction,
    }

    /// A binder that no text binds at the refusal's place.
    struct UnwrittenBinder {
        name: Thing,
        /// whether it is a dimension
        dimension: bool,
    }

    /// Why a definition at the head of a pattern is none.
    enum NoPattern {
        /// antt cannot read the type at which it stands
        CannotBeHeld,
        /// the explicit argument of this number, from 1, stands nowhere in it, or in implicit places alone
        Leaves { argument: u32 },
        /// written out, it matches this, which is no call of it
        MatchesMore { matched: Shown },
        /// it is abstract, or a member of a `mutual` block
        NoAbbrevByItself,
        /// it heads a case of `elim`, and comes to a tuple
        NoConstructorForACase,
        /// it stands at another type than it ends in
        OfAnotherType { its: Shown, matched: Shown },
        /// its call comes to this, which is no constructor or tuple, nor beneath one an argument
        Stops { at: Shown },
        /// its call comes to this literal of a native extension, or holds it
        StopsAtALiteral { at: Shown },
        /// the pattern gives it other arguments than its explicit ones, which are so many
        Takes { arguments: u32 },
        /// an argument stands in it again, and matching does not force that: written out, it matches this
        Twice { matched: Shown },
    }
}
