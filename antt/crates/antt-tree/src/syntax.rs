// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The tree of one declaration group, as the core reads it: names are resolved, operators are parsed, nothing is typed.
//! One [`Tree`] holds the whole group, its `where` blocks and `mutual` members included. Nodes stand in flat arrays and are read by handle:
//! `tree[id]` gives a node (Copy), `tree[list]` a slice. Pages: docs/elaborator/s2 to s6, and matches/.
//!
//! VARIABLES. Each binder that a text writes is a [`Var`], and a use is that `Var`. Its `slot` is the number of `Var`s in scope where it
//! is bound, so the written variables of a context are an array by slot: bind them in the order of their slots. What binds no `Var` (the
//! domain of `A → B`, `_` in a pattern, a binder that the core inserts) takes no slot.
//!
//! NODES. A term or a pattern is a part of one other at most, so a walk meets it once. Nothing is said by the order of their numbers.

use crate::bytes::{Bytes, Keyed, bytes_enum, bytes_struct};
use std::marker::PhantomData;
use std::num::NonZeroU32;
use std::ops::Index;

macro_rules! handles {
    ($($(#[$doc:meta])* $id:ident),* $(,)?) => {$(
        $(#[$doc])*
        #[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
        pub struct $id(NonZeroU32);
        impl $id {
            pub fn new(ix: usize) -> $id {
                $id(NonZeroU32::new(u32::try_from(ix + 1).expect("a handle")).expect("above zero"))
            }
            pub fn ix(self) -> usize {
                self.0.get() as usize - 1
            }
        }
        impl Bytes for $id {
            fn put(&self, w: &mut Vec<u8>) {
                self.0.get().put(w)
            }
            fn take(r: &mut &[u8]) -> Option<$id> {
                NonZeroU32::new(u32::take(r)?).map($id)
            }
        }
    )*};
}

handles! {
    /// a term
    TmId,
    /// a pattern
    PatId,
    /// a universe level as written
    LevelId,
    /// a cofibration as written
    CofId,
    /// a written binder (see the head of this file)
    Var,
    /// a declaration of this tree
    DeclId,
    /// a call of a tactic
    CallId,
    /// a string of this tree; whoever builds the tree gives equal strings one handle
    Name,
}

/// An item outside the group: the number of its row in the session's table, which the looks take.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct Item(pub u32);

/// Where a thing stands: bytes of the module's text, or a host's ticket. The core hands it back, and compares places only to choose what it
/// tells. A host may give many nodes one place.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Default)]
pub struct Place {
    pub start: u32,
    pub end: u32,
}

/// A run of `T`s in the tree's array of them.
pub struct List<T> {
    start: u32,
    len: u32,
    of: PhantomData<fn() -> T>,
}

impl<T> List<T> {
    pub const EMPTY: List<T> = List {
        start: 0,
        len: 0,
        of: PhantomData,
    };
    pub fn len(self) -> usize {
        self.len as usize
    }
    pub fn is_empty(self) -> bool {
        self.len == 0
    }
    /// All but the first `n`.
    pub fn skip(self, n: usize) -> List<T> {
        assert!(n <= self.len());
        List {
            start: self.start + n as u32,
            len: self.len - n as u32,
            of: PhantomData,
        }
    }
    /// The first `n`.
    pub fn take(self, n: usize) -> List<T> {
        assert!(n <= self.len());
        List {
            start: self.start,
            len: n as u32,
            of: PhantomData,
        }
    }
}

impl<T> Copy for List<T> {}
impl<T> Clone for List<T> {
    fn clone(&self) -> List<T> {
        *self
    }
}
impl<T> Default for List<T> {
    fn default() -> List<T> {
        List::EMPTY
    }
}
impl<T> std::fmt::Debug for List<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}+{}]", self.start, self.len)
    }
}
impl<T> Bytes for List<T> {
    fn put(&self, w: &mut Vec<u8>) {
        (self.start, self.len).put(w)
    }
    fn take(r: &mut &[u8]) -> Option<List<T>> {
        let (start, len) = Bytes::take(r)?;
        Some(List {
            start,
            len,
            of: PhantomData,
        })
    }
}

/// A name as written, with its place: a field, a label, a declaration's own name, a level parameter.
#[derive(Copy, Clone, Debug)]
pub struct Label {
    pub name: Name,
    pub at: Place,
}

/// Where a name comes from.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Origin {
    Written,
    /// `_`: a binder that nothing can use
    Blank,
    /// a host gave it: text can name it by its spelling
    Given,
    /// a host generated it: no text names it, and `name` is a hint
    Generated,
    /// antt named a `⦃x⦄` that a pattern passes over, so that a look-up finds it (s4 §4.11a): no text names it
    Inserted,
}

#[derive(Copy, Clone, Debug)]
pub struct VarInfo {
    pub name: Name,
    pub at: Place,
    pub slot: u32,
    pub origin: Origin,
    /// bound in `⦃ ⦄` or by `let instance`: a candidate for look-ups in its scope (s4 §4.11a)
    pub instance: bool,
}

#[derive(Copy, Clone, Debug)]
pub enum Tm {
    /// a bound variable: of terms, of the interval or of cofibrations
    Var(Var),
    /// A definition, data type, record, field's projection function, tactic or set. An item of a `module _` block around this place is
    /// meant at the block's own variables (s4 §4.12). The steps are what its `use` line passes.
    Global(Item, Passes),
    /// an item of a block around this place, written by its module's whole path: it takes the blocks' levels and parameters as arguments
    FromOutside(Item),
    /// a constructor's name: every constructor so named in scope; the expected type picks (s4 §4.5)
    Con(List<Item>),
    /// a member of the group that is not admitted yet: the function in its own clauses, an enclosing one, one of its `mutual` block, a
    /// data type in its constructors (s4 §4.9, §4.12; matches §11)
    Sibling(DeclId),
    /// an earlier constructor of a data type of the group, by its number among that type's constructors (s4 §4.9)
    OwnCon(DeclId, u32),
    /// a function of a `where` block around this place: it is lifted over the clause's variables and applied to them (s4 §4.12)
    Where(DeclId),
    /// `Y.no_confusion` and the like (s6-derived-definitions). `from_outside`: as [`Tm::FromOutside`]; the steps are the data type's
    Derived {
        sort: Item,
        which: Derived,
        from_outside: bool,
        passes: Passes,
    },
    /// `?`, `?name`, or the probe `{! e !}` (s4 §4.7)
    Hole {
        name: Option<Name>,
        contents: Option<TmId>,
    },
    /// `_`; a printed blank `?0` too, which may be applied and projected (s4 §4.7)
    Blank,
    /// text that the scope pass refused: to elaborate it is to refuse with that refusal, whose number among the group's this is (s4 §4.7)
    Refused(u32),

    /// A head with all its arguments, at least one; the head is no `App`. An operator with every place filled is one: its operands come
    /// first.
    App(TmId, List<Arg>),
    /// an operator with a place left open, `(x ∷◌)`: a λ over the open places, left to right (s2 §2.4, s4 §4.4)
    Section(TmId, List<Option<TmId>>),
    /// `e.f`, and the use of a field that an `open` line brought; the type of `e` says what `f` is (s4 §4.5)
    Proj(TmId, Label),
    /// `e.k`; the place is the label's
    ProjN(TmId, u32, Place),

    /// `λ` with all the binders written after it; a λ written again in the body is another node
    Lam(List<LamBinder>, TmId),
    /// A telescope as written, and its codomain. A domain may be `𝕀`, `𝔽` or `[φ]`.
    Pi(List<Binder>, TmId),
    /// `(ī : 𝕀) → A [ φ ↦ u | … ]`: the extension type
    Ext(List<Var>, TmId, List<Face>),
    /// `A [ φ ↦ u | … ]` elsewhere: the cubical subtype
    Sub(TmId, List<Face>),
    /// `(a : A) × B × …`: flat, two components or more; `(B × C)` in brackets stays nested
    Times(List<Binder>),
    /// `record { f : A; g as x : B f }`: a record type with no name; each field's variable is bound in the later types
    RecTy(List<Field>),
    /// The pattern is a variable, a tuple's or a record's (s4 §4.2); `let instance x` is told by the variable.
    Let {
        pat: PatId,
        ty: Option<TmId>,
        val: TmId,
        body: TmId,
    },
    /// `unfold ḡ in e` (s4 §4.15)
    Unfold(List<Named>, TmId),

    Tuple(List<TmId>),
    RecordLit(List<(Label, TmId)>),
    /// `record r { f = e; … }`; a label may be a path, `f.0.g`, with its numbers in plain decimal
    RecordUpdate(TmId, List<(Label, TmId)>),

    Type(LevelId),
    /// `𝕀`
    I,
    /// `𝔽`
    F,
    /// `[φ]` as a type
    Prf(CofId),
    /// `0` (false) or `1`: an end of the interval or the number, by what is expected
    End(bool),
    /// always a number: its decimal digits, with no leading zero
    Numeral(Name),
    /// a quoted text in its one spelling, quotes included
    Text(Name),

    /// `(φ)` where a term stands
    Cof(CofId),
    /// a system by itself: a partial element
    Sys(List<Face>),
    /// `coe r s (i. A) a`, `fcoe`, `tcoe`; `dim` is bound in `line`
    Coe {
        kind: Coercion,
        r: TmId,
        s: TmId,
        dim: Var,
        line: TmId,
        body: TmId,
    },
    Hcom {
        r: TmId,
        s: TmId,
        cap: TmId,
        tubes: List<Tube>,
    },
    /// `dim` is bound in `line`
    Com {
        r: TmId,
        s: TmId,
        dim: Var,
        line: TmId,
        cap: TmId,
        tubes: List<Tube>,
    },
    V([TmId; 4]),
    Vin([TmId; 3]),
    Vproj([TmId; 3]),
    InS(TmId),
    OutS(TmId),

    Call(CallId),
    /// `← e`: an entry of a tactic's list
    Back(TmId),
    /// a set's name in a tactic's list, with the members that stand in its place, each perhaps under [`Tm::Back`]
    Brought(TmId, List<TmId>),

    /// `elim e as m̄ [ c p̄ ↦ b | … ]`; with no subject it is a function (s4 §4.10)
    Elim {
        subject: Option<TmId>,
        motives: List<TmId>,
        cases: List<Case>,
    },
}

impl Tm {
    /// A name, an application or a projection.
    pub fn is_spine(&self) -> bool {
        use Tm::*;
        matches!(
            self,
            App(..) | Proj(..) | ProjN(..) | Var(_) | Global(..) | FromOutside(_)
        ) || matches!(
            self,
            Con(_) | OwnCon(..) | Sibling(_) | Where(_) | Derived { .. }
        )
    }
}

/// What `use` lines pass to an item for the parameters of its `module` line (s4 §4.12). Most names pass nothing.
#[derive(Copy, Clone, Debug, Default)]
pub struct Passes {
    /// one for each line on the way, the nearest first
    pub steps: List<Step>,
    /// as many steps or fewer that come to the same; the core computes by these
    pub fewest: List<Step>,
}

#[derive(Copy, Clone, Debug)]
pub enum Step {
    /// over the level parameters in scope; `None`: nothing was given for it
    Levels(List<Option<LevelId>>),
    /// levels and terms: the definition that lists them
    Terms(Item),
    /// what the module at hand is given
    Same,
    /// levels and terms: a variable, whose value applies this definition to them
    Let(TmId, Item),
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Derived {
    NoConfusion,
    NoConfusionFn,
    Diag,
    BelowTy,
    Below,
    RecBelow,
    /// `set_by_fields`
    IsSet,
    /// `discrete_by_fields`
    Discrete,
    /// `ap_c`, for this constructor
    Ap(Item),
    /// `tail_c_d`
    Tail(Item, u32),
}

#[derive(Copy, Clone, Debug)]
pub struct Arg {
    pub kind: ArgKind,
    /// the place of the application up to this argument
    pub upto: Place,
}

#[derive(Copy, Clone, Debug)]
pub enum ArgKind {
    Explicit(TmId),
    /// `{x = e}` or `⦃x = e⦄`
    Named(ArgLabel, TmId),
    /// `{ℓ, …}`
    Levels(List<LevelId>),
}

/// `{x …}` or `⦃x …⦄`: it is for the implicit binder of that name in those brackets (s4 §4.11)
#[derive(Copy, Clone, Debug)]
pub struct ArgLabel {
    pub label: Label,
    pub instance: bool,
}

/// an item with the place of its name
#[derive(Copy, Clone, Debug)]
pub struct Named {
    pub item: Item,
    pub at: Place,
}

/// s4 §4.2, §4.11
#[derive(Copy, Clone, Debug)]
pub enum Level {
    Num(u32),
    /// the k-th of the declaration's [`Decl::levels`]
    Param(u32),
    Plus(LevelId, u64),
    Max(LevelId, LevelId),
    /// `_`: left to inference
    Blank,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Dim {
    Zero,
    One,
    Var(Var),
}

/// s4 §4.8
#[derive(Copy, Clone, Debug)]
pub enum Cof {
    Eq(Dim, Dim),
    And(CofId, CofId),
    Or(CofId, CofId),
    /// `∀ i. φ`
    Forall(Var, CofId),
    Var(Var),
}

/// `φ ↦ u`; the place is the cofibration's
#[derive(Copy, Clone, Debug)]
pub struct Face {
    pub cof: CofId,
    pub at: Place,
    pub body: TmId,
}

/// `φ ↦ j. u`; `dim` is bound in `body`
#[derive(Copy, Clone, Debug)]
pub struct Tube {
    pub cof: CofId,
    pub at: Place,
    pub dim: Var,
    pub body: TmId,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Coercion {
    Coe,
    /// `fcoe`: between the indices of a data type
    Formal,
    /// `tcoe`: along the parameters of an indexed data type; the line is a family
    Total,
}

/// `(x y : A)`: one position for each variable, and `A` is in the scope of none of them. With no variable it is ONE position that nothing
/// names: the domain of `A → B`, a component of `×`, `[φ]` (s4 §4.3).
#[derive(Copy, Clone, Debug)]
pub struct Binder {
    pub kind: BinderKind,
    pub vars: List<Var>,
    pub ty: TmId,
}

impl Binder {
    /// How many positions of a telescope it is.
    pub fn positions(&self) -> usize {
        self.vars.len().max(1)
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum BinderKind {
    Explicit,
    Implicit,
    /// `⦃x : A⦄`
    Instance,
    /// `[φ]` as a domain: the type is a [`Tm::Prf`]
    Cof,
}

/// s4 §4.4
#[derive(Copy, Clone, Debug)]
pub enum LamBinder {
    /// `x` or `_`
    Var(Var),
    /// `{x}`, `{x = y}`, or either in `⦃ ⦄`
    Implicit(ArgLabel, Var),
    /// `(x y : A)`; `A` is in the scope of none of them
    Typed(List<Var>, TmId),
    /// a tuple's or a record's pattern of variables, `_` and such patterns, perhaps with its type
    Pattern(PatId, Option<TmId>),
}

/// A field of a record type: its label (a name or a numeral), the variable that stands for it in the later fields' types, its type.
#[derive(Copy, Clone, Debug)]
pub struct Field {
    pub label: Label,
    pub var: Var,
    pub ty: TmId,
}

/// s2 §2.3, matches §8. Variables are bound left to right as written.
#[derive(Copy, Clone, Debug)]
pub enum Pat {
    Var(Var),
    /// `_`
    Blank,
    /// `(x → h)`: a recursive field and its hypothesis
    Hyp(Var, Var),
    Tuple(List<PatId>),
    /// `record { x = p; y = q }`; `rest`: it ends in `..` and may leave fields out
    Record {
        parts: List<(Label, PatId)>,
        rest: bool,
    },
    Con(PatHead, List<ArgPat>),
}

#[derive(Copy, Clone, Debug)]
pub enum PatHead {
    /// every constructor of that name in scope
    Con(List<Item>),
    /// a constructor of a data type of the group
    Own(DeclId, u32),
    /// a definition marked `pattern`: the pattern is what its call computes to
    Def(Item),
}

#[derive(Copy, Clone, Debug)]
pub enum ArgPat {
    Explicit(PatId),
    /// `{x}`, `{x = p}`, or in `⦃ ⦄`
    Named(ArgLabel, PatId),
    /// No text writes it: if the pattern's constructor is `con`, the variable names its instance field number `field`, which the text
    /// passes over; else the variable is bound to nothing and unused. It stands where the field would be written, and is no argument (s4
    /// §4.11a).
    PassedOver {
        con: Item,
        field: u32,
        var: Var,
    },
}

/// `c p̄ ↦ b` (a [`Pat::Con`]), or `x ↦ b` and `_ ↦ b` for the constructors that are left
#[derive(Copy, Clone, Debug)]
pub struct Case {
    pub pat: PatId,
    pub body: TmId,
}

#[derive(Copy, Clone, Debug)]
pub struct Call {
    pub tactic: Item,
    /// which of the tactic's shapes the call was read by
    pub shape: u32,
    pub name_at: Place,
    /// one for each place of the shape that is no word; at a list's place a tuple is the list
    pub args: List<TmId>,
    /// which of the tactic's options, and its number
    pub options: List<(u32, u64)>,
    /// the set that the tactic names for itself
    pub own: Option<TmId>,
    /// how many variables are in scope
    pub slots: u32,
}

/// What is known of a term beside its form.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub struct Marks(pub u8);

impl Marks {
    /// its place shows other text: antt, a plug-in or a set made it
    pub const UNWRITTEN: u8 = 1;
    /// a member of a set ([`Tm::Brought`])
    pub const BROUGHT: u8 = 2;
    /// an application or a section that is written as an operator
    pub const OPERATOR: u8 = 4;
    /// a projection that is the use of an opened field
    pub const OPENED: u8 = 8;
    /// a `let` that lists the arguments for a module ([`Step::Let`])
    pub const ARGUMENTS: u8 = Marks::OPENED;
    /// text that antt read for a host
    pub const GUEST: u8 = 16;
    /// a blank that is written as antt prints one, `?0`: only such a blank may be applied or projected (s4 §4.7)
    pub const PRINTED: u8 = 32;
    /// a variable that a host gives as a dimension
    pub const DIMENSION: u8 = 64;
    /// a constructor that is written as from outside its blocks, as [`Tm::FromOutside`] is
    pub const WHOLE_PATH: u8 = 128;
    pub fn has(self, bit: u8) -> bool {
        self.0 & bit != 0
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Decl {
    /// The declared name. Of a `mutual` block its first member's; of an `open` line the name that it defines, or else the first of its
    /// list.
    pub name: Label,
    pub origin: Origin,
    pub kind: DeclKind,
    /// not marked `pub`
    pub private: bool,
    /// The marks of a function's signature. A `mutual` block has them for all its members, but for `instance`.
    pub sealing: Sealing,
    /// the level parameters in scope: those of the blocks around first
    pub levels: List<Label>,
    /// `h ≥ ℓ`: the parameter's number and its bound, in rising order
    pub bounds: List<(u32, LevelId)>,
    /// how many variables are in scope where it begins: the blocks' parameters, and for a `where`-bound one the variables of the clauses
    /// around
    pub slots: u32,
}

/// s4 §4.14
#[derive(Copy, Clone, Debug, Default)]
pub struct Sealing {
    /// it equals its body only where a declaration unfolds it; false for an `abbrev`
    pub opaque: bool,
    pub unfoldable: bool,
    /// its own line's names, then those of the blocks' lines: unfolded in the body, not in the type
    pub unfolding: List<Named>,
    /// a signature with no clause
    pub axiom: bool,
    pub pattern: bool,
    pub instance: bool,
    /// `unfolding K = (f, g)`, which declares its symbol alone
    pub bundle: bool,
    /// of data types, by a host's word (s6 §6.7)
    pub derives_nothing: bool,
}

#[derive(Copy, Clone, Debug)]
pub enum DeclKind {
    /// A signature and its clauses (s4 §4.9, matches). In a `where` block, one under a generated name whose type is `_` is the value of
    /// an `open` line.
    Function {
        ty: TmId,
        clauses: List<Clause>,
    },
    /// `ty` (indices, then a universe) and the constructors are in the scope of `params`
    Data {
        params: List<Binder>,
        ty: TmId,
        cons: List<Con>,
    },
    /// `lines`: one for each field
    Record {
        params: List<Binder>,
        ty: TmId,
        fields: List<Field>,
        lines: List<FieldLine>,
    },
    Mutual(List<DeclId>),
    /// `open t use {…}` (s4 §4.12)
    Open {
        /// the record that a host says it is of
        record: Option<Item>,
        /// of a record type that has the fields
        value: TmId,
        /// empty: `value` lists the parameters of a `module` line or the arguments of a `use` line
        names: List<Opened>,
        /// the value is admitted under the declaration's name, at the type that it synthesizes, and unfolds everywhere
        defines: bool,
    },
    /// `ruleset S = L`: nothing for the kernel (s4 §4.13)
    Ruleset(TmId),
}

/// A constructor; those that were declared together share their type's node.
#[derive(Copy, Clone, Debug)]
pub struct Con {
    pub name: Label,
    pub ty: TmId,
}

#[derive(Copy, Clone, Debug)]
pub struct FieldLine {
    pub public: bool,
    /// the `open` line under the field: whether it is `pub`, and its list, which is empty for `*`
    pub opened: Option<(bool, List<Opened>)>,
    /// Of a `*`: its place, and the first field that this module sees of the record that an earlier run found ([`Opened::ahead`]).
    pub star: Option<(Place, Option<Item>)>,
}

/// `f` or `f as h` in an `open` line's list
#[derive(Copy, Clone, Debug)]
pub struct Opened {
    /// the fields of the groups that it stands in, outermost first
    pub under: List<Label>,
    pub field: Label,
    pub name: Label,
    /// The text below was parsed on the word of an earlier run (`Ask::UpToTheOpen`) that the name is this field, with this fixity. A run
    /// that finds another refuses.
    pub ahead: Option<(Option<Item>, Option<crate::rows::Fixity>)>,
}

#[derive(Copy, Clone, Debug)]
pub struct Clause {
    pub at: Place,
    /// one for each argument, left to right; `None` for `f = e`
    pub pats: Option<List<ArgPat>>,
    /// Functions and `open` lines, in the scope of the patterns' variables; each is seen by the later ones and by the body (s4 §4.12).
    pub wheres: List<DeclId>,
    pub body: TmId,
}

/// A `module _` block, or the `module` line's, around the group (s4 §4.12). Items share the parameters of the blocks that they have in
/// common.
#[derive(Copy, Clone, Debug)]
pub struct Block {
    /// its number in the module; `u32::MAX` for the `module` line
    pub id: u32,
    pub params: List<Binder>,
    /// how many level parameters it declares
    pub levels: u32,
}

/// The definitions marked `instance` at one place (s4 §4.11a).
#[derive(Copy, Clone, Debug, Default)]
pub struct InScope {
    /// A name for each: the admitted ones, then ALL the group's `where`-bound ones, of which those count that are in scope at the look-up.
    pub names: List<TmId>,
    pub not_admitted: List<TmId>,
}

#[derive(Copy, Clone, Debug)]
pub struct Instances {
    /// in the parameters of each block, outermost first
    pub above_blocks: List<InScope>,
    /// everywhere else
    pub here: InScope,
    /// the group declares something `pub`
    pub public: bool,
}

macro_rules! tree {
    (nodes { $($id:ident => $node:ty, $nodes:ident;)* } lists { $($item:ty, $items:ident;)* }) => {
        #[derive(Clone, Debug, Default)]
        struct Arrays {
            $($nodes: Vec<$node>,)*
            $($items: Vec<$item>,)*
        }
        bytes_struct!(Arrays { $($nodes,)* $($items,)* });
        #[derive(Copy, Clone, Debug, Default)]
        struct Lengths {
            $($nodes: u32,)*
            $($items: u32,)*
        }
        impl Arrays {
            fn lengths(&self) -> Lengths {
                Lengths { $($nodes: self.$nodes.len() as u32,)* $($items: self.$items.len() as u32,)* }
            }
            fn truncate(&mut self, to: &Lengths) {
                $(self.$nodes.truncate(to.$nodes as usize);)*
                $(self.$items.truncate(to.$items as usize);)*
            }
        }
        impl Arrays {
            fn clear(&mut self) {
                $(self.$nodes.clear();)*
                $(self.$items.clear();)*
            }
        }
        $(impl Index<$id> for Tree {
            type Output = $node;
            fn index(&self, id: $id) -> &$node {
                &self.arrays.$nodes[id.ix()]
            }
        })*
        $(impl Index<List<$item>> for Tree {
            type Output = [$item];
            fn index(&self, list: List<$item>) -> &[$item] {
                &self.arrays.$items[list.start as usize..][..list.len as usize]
            }
        }
        impl Listed for $item {
            fn array(tree: &mut Tree) -> &mut Vec<$item> {
                &mut tree.arrays.$items
            }
        })*
    };
}

tree! {
    nodes {
        TmId => Tm, tms;
        PatId => Pat, pats;
        LevelId => Level, levels;
        CofId => Cof, cofs;
        Var => VarInfo, vars;
        DeclId => Decl, decls;
        CallId => Call, calls;
    }
    lists {
        TmId, of_tms;
        Option<TmId>, of_places;
        PatId, of_pats;
        LevelId, of_levels;
        Option<LevelId>, of_passed_levels;
        Var, of_vars;
        DeclId, of_decls;
        Item, of_items;
        Label, of_labels;
        Named, of_named;
        Step, of_steps;
        Arg, of_args;
        Binder, of_binders;
        LamBinder, of_lam_binders;
        Field, of_fields;
        Face, of_faces;
        Tube, of_tubes;
        ArgPat, of_arg_pats;
        Case, of_cases;
        Clause, of_clauses;
        Con, of_cons;
        FieldLine, of_field_lines;
        Opened, of_opened;
        Block, of_blocks;
        InScope, of_in_scope;
        (Label, TmId), of_labeled_tms;
        (Label, PatId), of_labeled_pats;
        (u32, u64), of_options;
        (u32, LevelId), of_bounds;
    }
}

/// What a tree keeps lists of.
pub trait Listed: Sized {
    fn array(tree: &mut Tree) -> &mut Vec<Self>;
}

#[derive(Clone, Debug, Default)]
pub struct Tree {
    /// outermost first; their parameters are the first variables of every declaration
    pub blocks: List<Block>,
    /// `None`: no instance is in scope, and the group marks and binds none
    pub instances: Option<Instances>,
    arrays: Arrays,
    tm_places: Vec<Place>,
    tm_marks: Vec<Marks>,
    pat_places: Vec<Place>,
    text: String,
    name_ends: Vec<u32>,
}

/// How far a tree was built.
#[derive(Copy, Clone, Debug, Default)]
pub struct Built {
    blocks: List<Block>,
    instances: Option<Instances>,
    arrays: Lengths,
    names: usize,
}

impl Tree {
    pub fn built(&self) -> Built {
        Built {
            blocks: self.blocks,
            instances: self.instances,
            arrays: self.arrays.lengths(),
            names: self.names(),
        }
    }
    /// Drops what was added since.
    pub fn back_to(&mut self, to: &Built) {
        self.arrays.truncate(&to.arrays);
        self.tm_places.truncate(self.tms());
        self.tm_marks.truncate(self.tms());
        self.pat_places.truncate(self.pats());
        self.name_ends.truncate(to.names);
        self.text
            .truncate(self.name_ends.last().map_or(0, |it| *it as usize));
        (self.blocks, self.instances) = (to.blocks, to.instances);
    }
    /// The group itself: the first declaration.
    pub fn root(&self) -> DeclId {
        DeclId::new(0)
    }
    pub fn at(&self, t: TmId) -> Place {
        self.tm_places[t.ix()]
    }
    pub fn marks(&self, t: TmId) -> Marks {
        self.tm_marks[t.ix()]
    }
    /// A constructor pattern's is its head's.
    pub fn pat_at(&self, p: PatId) -> Place {
        self.pat_places[p.ix()]
    }
    pub fn name(&self, n: Name) -> &str {
        let from = n.ix().checked_sub(1).map_or(0, |k| self.name_ends[k]);
        &self.text[from as usize..self.name_ends[n.ix()] as usize]
    }
    /// What its `unfolding` lines and `unfold … in` name.
    pub fn unfolded(&self) -> impl Iterator<Item = Item> {
        self.arrays.of_named.iter().map(|it| it.item)
    }
    /// How many terms, variables, declarations and names it has, for tables beside it.
    pub fn tms(&self) -> usize {
        self.arrays.tms.len()
    }
    pub fn vars(&self) -> usize {
        self.arrays.vars.len()
    }
    pub fn decls(&self) -> usize {
        self.arrays.decls.len()
    }
    pub fn names(&self) -> usize {
        self.name_ends.len()
    }
    pub fn calls(&self) -> usize {
        self.arrays.calls.len()
    }

    pub fn add_tm(&mut self, tm: Tm, at: Place, marks: Marks) -> TmId {
        self.arrays.tms.push(tm);
        self.tm_places.push(at);
        self.tm_marks.push(marks);
        TmId::new(self.arrays.tms.len() - 1)
    }
    pub fn add_pat(&mut self, pat: Pat, at: Place) -> PatId {
        self.arrays.pats.push(pat);
        self.pat_places.push(at);
        PatId::new(self.arrays.pats.len() - 1)
    }
    pub fn add_level(&mut self, level: Level) -> LevelId {
        self.arrays.levels.push(level);
        LevelId::new(self.arrays.levels.len() - 1)
    }
    pub fn add_cof(&mut self, cof: Cof) -> CofId {
        self.arrays.cofs.push(cof);
        CofId::new(self.arrays.cofs.len() - 1)
    }
    pub fn add_var(&mut self, var: VarInfo) -> Var {
        self.arrays.vars.push(var);
        Var::new(self.arrays.vars.len() - 1)
    }
    pub fn add_call(&mut self, call: Call) -> CallId {
        self.arrays.calls.push(call);
        CallId::new(self.arrays.calls.len() - 1)
    }
    pub fn add_decl(&mut self, decl: Decl) -> DeclId {
        self.arrays.decls.push(decl);
        DeclId::new(self.arrays.decls.len() - 1)
    }
    /// A declaration is added before its terms, which name it, and is completed after them.
    pub fn decl_mut(&mut self, d: DeclId) -> &mut Decl {
        &mut self.arrays.decls[d.ix()]
    }
    /// For whoever completes a tree before the core reads it.
    pub fn set_tm(&mut self, t: TmId, tm: Tm, at: Place, marks: Marks) {
        (
            self.arrays.tms[t.ix()],
            self.tm_places[t.ix()],
            self.tm_marks[t.ix()],
        ) = (tm, at, marks);
    }
    pub fn pats(&self) -> usize {
        self.arrays.pats.len()
    }
    pub fn call_mut(&mut self, c: CallId) -> &mut Call {
        &mut self.arrays.calls[c.ix()]
    }
    /// The caller gives each string once.
    pub fn add_name(&mut self, name: &str) -> Name {
        self.text.push_str(name);
        self.name_ends
            .push(u32::try_from(self.text.len()).expect("a short text"));
        Name::new(self.name_ends.len() - 1)
    }
    /// A list of `len` copies of `first`, to be written by [`Tree::set`].
    pub fn add_room<T: Listed + Copy>(&mut self, len: usize, first: T) -> List<T> {
        self.add_list(std::iter::repeat_n(first, len))
    }
    pub fn set<T: Listed>(&mut self, list: List<T>, k: usize, it: T) {
        assert!(k < list.len());
        T::array(self)[list.start as usize + k] = it;
    }
    /// Empty again; the room stays.
    pub fn clear(&mut self) {
        (self.blocks, self.instances) = (List::EMPTY, None);
        self.arrays.clear();
        self.tm_places.clear();
        self.tm_marks.clear();
        self.pat_places.clear();
        self.text.clear();
        self.name_ends.clear();
    }
    pub fn add_list<T: Listed>(&mut self, items: impl IntoIterator<Item = T>) -> List<T> {
        let array = T::array(self);
        let start = array.len();
        array.extend(items);
        let end = u32::try_from(array.len()).expect("a short list");
        List {
            start: start as u32,
            len: end - start as u32,
            of: PhantomData,
        }
    }
}

impl Bytes for Tree {
    fn put(&self, w: &mut Vec<u8>) {
        (self.blocks, self.instances).put(w);
        self.arrays.put(w);
        self.tm_places.put(w);
        self.tm_marks.put(w);
        self.pat_places.put(w);
        self.text.put(w);
        self.name_ends.put(w);
        Vec::from_iter(self.arrays.of_opened.iter().map(|it| it.ahead)).put(w);
        Vec::from_iter(self.arrays.of_field_lines.iter().map(|it| it.star)).put(w);
    }
    fn key(&self, w: &mut Keyed) {
        (self.blocks, self.instances).key(w);
        self.arrays.key(w);
        if w.from.is_some() {
            self.tm_places.key(w);
            self.pat_places.key(w);
        }
        self.tm_marks.key(w);
        self.text.key(w);
        self.name_ends.key(w);
    }
    fn take(r: &mut &[u8]) -> Option<Tree> {
        let (blocks, instances) = Bytes::take(r)?;
        let mut tree = Tree {
            blocks,
            instances,
            arrays: Bytes::take(r)?,
            tm_places: Bytes::take(r)?,
            tm_marks: Bytes::take(r)?,
            pat_places: Bytes::take(r)?,
            text: Bytes::take(r)?,
            name_ends: Bytes::take(r)?,
        };
        let (ahead, stars): (Vec<_>, Vec<_>) = Bytes::take(r)?;
        let lengths = (
            tree.arrays.of_opened.len(),
            tree.arrays.of_field_lines.len(),
        );
        (lengths == (ahead.len(), stars.len())).then_some(())?;
        (tree.arrays.of_opened.iter_mut().zip(ahead)).for_each(|(it, told)| it.ahead = told);
        (tree.arrays.of_field_lines.iter_mut().zip(stars)).for_each(|(it, told)| it.star = told);
        Some(tree)
    }
}

impl Bytes for FieldLine {
    fn put(&self, w: &mut Vec<u8>) {
        (self.public, self.opened).put(w)
    }
    fn key(&self, w: &mut Keyed) {
        (self.public, self.opened, self.star).key(w)
    }
    fn take(r: &mut &[u8]) -> Option<FieldLine> {
        let ((public, opened), star) = (Bytes::take(r)?, None);
        Some(FieldLine {
            public,
            opened,
            star,
        })
    }
}

impl Bytes for Opened {
    fn put(&self, w: &mut Vec<u8>) {
        (self.under, self.field, self.name).put(w)
    }
    fn key(&self, w: &mut Keyed) {
        ((self.under, self.field, self.name), self.ahead).key(w)
    }
    fn take(r: &mut &[u8]) -> Option<Opened> {
        let ((under, field, name), ahead) = (Bytes::take(r)?, None);
        Some(Opened {
            under,
            field,
            name,
            ahead,
        })
    }
}

impl Bytes for Item {
    fn put(&self, w: &mut Vec<u8>) {
        self.0.put(w)
    }
    fn key(&self, w: &mut Keyed) {
        let number = *w.numbers.entry(*self).or_insert(w.cited.len() as u32);
        if number as usize == w.cited.len() {
            w.cited.push(*self);
        }
        number.key(w)
    }
    fn take(r: &mut &[u8]) -> Option<Item> {
        u32::take(r).map(Item)
    }
}

impl Bytes for Place {
    fn put(&self, w: &mut Vec<u8>) {
        (self.start, self.end).put(w)
    }
    fn key(&self, w: &mut Keyed) {
        if let Some(from) = w.from {
            (self.start.wrapping_sub(from), self.end.wrapping_sub(from)).key(w)
        }
    }
    fn take(r: &mut &[u8]) -> Option<Place> {
        let (start, end) = Bytes::take(r)?;
        Some(Place { start, end })
    }
}

bytes_struct!(Marks(a));
bytes_struct!(Label { name, at });
bytes_struct!(VarInfo {
    name,
    at,
    slot,
    origin,
    instance
});
bytes_struct!(Passes { steps, fewest });
bytes_struct!(Arg { kind, upto });
bytes_struct!(ArgLabel { label, instance });
bytes_struct!(Named { item, at });
bytes_struct!(Face { cof, at, body });
bytes_struct!(Tube { cof, at, dim, body });
bytes_struct!(Binder { kind, vars, ty });
bytes_struct!(Field { label, var, ty });
bytes_struct!(Case { pat, body });
bytes_struct!(Call {
    tactic,
    shape,
    name_at,
    args,
    options,
    own,
    slots
});
bytes_struct!(Decl {
    name,
    origin,
    kind,
    private,
    sealing,
    levels,
    bounds,
    slots
});
bytes_struct!(Sealing {
    opaque,
    unfoldable,
    unfolding,
    axiom,
    pattern,
    instance,
    bundle,
    derives_nothing
});
bytes_struct!(Con { name, ty });
bytes_struct!(Clause {
    at,
    pats,
    wheres,
    body
});
bytes_struct!(Block { id, params, levels });
bytes_struct!(InScope {
    names,
    not_admitted
});
bytes_struct!(Instances {
    above_blocks,
    here,
    public
});
bytes_enum!(Origin { 0 Written, 1 Blank, 2 Given, 3 Generated, 4 Inserted });
bytes_enum!(Tm {
    0 Var(a), 1 Global(a, b), 2 FromOutside(a), 3 Con(a), 4 Sibling(a), 5 OwnCon(a, b), 6 Where(a), 7 Derived { sort, which, from_outside, passes },
    8 Hole { name, contents }, 9 Blank, 10 Refused(a), 11 App(a, b), 12 Section(a, b), 13 Proj(a, b), 14 ProjN(a, b, c), 15 Lam(a, b), 16 Pi(a, b),
    17 Ext(a, b, c), 18 Sub(a, b), 19 Times(a), 20 RecTy(a), 21 Let { pat, ty, val, body }, 22 Unfold(a, b), 23 Tuple(a), 24 RecordLit(a),
    25 RecordUpdate(a, b), 26 Type(a), 27 I, 28 F, 29 Prf(a), 30 End(a), 31 Numeral(a), 32 Text(a), 33 Cof(a), 34 Sys(a),
    35 Coe { kind, r, s, dim, line, body }, 36 Hcom { r, s, cap, tubes }, 37 Com { r, s, dim, line, cap, tubes }, 38 V(a), 39 Vin(a), 40 Vproj(a),
    41 InS(a), 42 OutS(a), 43 Call(a), 44 Back(a), 45 Brought(a, b), 46 Elim { subject, motives, cases }
});
bytes_enum!(Step { 0 Levels(a), 1 Terms(a), 2 Same, 3 Let(a, b) });
bytes_enum!(Derived { 0 NoConfusion, 1 NoConfusionFn, 2 Diag, 3 BelowTy, 4 Below, 5 RecBelow, 6 IsSet, 7 Discrete, 8 Ap(a), 9 Tail(a, b) });
bytes_enum!(ArgKind { 0 Explicit(a), 1 Named(a, b), 2 Levels(a) });
bytes_enum!(Level { 0 Num(a), 1 Param(a), 2 Plus(a, b), 3 Max(a, b), 4 Blank });
bytes_enum!(Dim { 0 Zero, 1 One, 2 Var(a) });
bytes_enum!(Cof { 0 Eq(a, b), 1 And(a, b), 2 Or(a, b), 3 Forall(a, b), 4 Var(a) });
bytes_enum!(Coercion { 0 Coe, 1 Formal, 2 Total });
bytes_enum!(BinderKind { 0 Explicit, 1 Implicit, 2 Instance, 3 Cof });
bytes_enum!(LamBinder { 0 Var(a), 1 Implicit(a, b), 2 Typed(a, b), 3 Pattern(a, b) });
bytes_enum!(Pat { 0 Var(a), 1 Blank, 2 Hyp(a, b), 3 Tuple(a), 4 Record { parts, rest }, 5 Con(a, b) });
bytes_enum!(PatHead { 0 Con(a), 1 Own(a, b), 2 Def(a) });
bytes_enum!(ArgPat { 0 Explicit(a), 1 Named(a, b), 2 PassedOver { con, field, var } });
bytes_enum!(DeclKind {
    0 Function { ty, clauses }, 1 Data { params, ty, cons }, 2 Record { params, ty, fields, lines }, 3 Mutual(a), 4 Open { record, value, names, defines },
    5 Ruleset(a)
});
