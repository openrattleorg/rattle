// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Core terms — the kernel's input language (`docs/kernel/core.md`, "Raw syntax"): [`Tm`] lists the forms.
//!
//! Terms live in a *safe index arena*: one
//! session-owned [`Terms`] holds every node, and a node is named by a 4-byte `Copy` handle
//! [`TmId`]. Nodes are immutable and immortal for the session; nothing is reference-counted or
//! dropped; handle equality is a sound (if incomplete) shortcut for term equality. Variable-size
//! parts — binder names, levels, record field lists, level-argument lists — are interned in
//! side tables of the same arena so that [`Tm`] itself stays small and `Copy`.
//!
//! [`Terms::add`] accepts a node only if every handle inside it was issued earlier by the same
//! arena, and so does a [`Draft`], so terms are finite DAGs by construction: a walk goes over them
//! without a cycle check. A handle from a *different* arena is a caller bug this cannot see:
//! there is one arena per [`crate::Globals`], and a handle names no session. Out of range it is
//! a panic. In range it names whatever this arena holds at that index, in silence.
//!
//! Term variables are de Bruijn *indices* (`Ix`, counting binders outward from the use). Binder names
//! are kept only as printing hints.

use crate::level::Level;
use crate::store::FixedState;
use antt_appendvec::{AppendVec, AtomicIndex, IndexWriter, Reader, Writer};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::convert::Infallible;
use std::sync::atomic::AtomicU32;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The arena's own maps — the level interner, the memos of its rebuilding passes — keyed on its
/// ids and on level normal forms: hashed by the kernel's fixed hasher (`store::FixedHasher`), not
/// by `std`'s per-process seeded SipHash, whose resistance to adversarial keys nothing here needs
/// and whose rounds were measurable on every level interned and every node re-scoped.
type IdMap<K, V> = HashMap<K, V, FixedState>;

mod scratch;
pub use scratch::SCRATCH;
use scratch::Tab;

/// A de Bruijn index: `Ix(0)` is the nearest enclosing binder.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Ix(pub u32);

/// A handle to a term node in a [`Terms`] arena.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct TmId(u32);

impl TmId {
    /// The handle's position in the arena (for block arithmetic and diagnostics; not an
    /// invitation to fabricate handles — only [`Terms`] issues them).
    pub fn index(self) -> u32 {
        self.0
    }
    /// Whether the node was made in a scratch region or a task's arena (a final node cannot name it).
    pub fn is_scratch(self) -> bool {
        self.0 >= SCRATCH
    }
}

/// A handle to an interned [`Level`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LevelId(u32);

/// A handle to an interned [`Lit`] — a native extension's scalar literal.
/// Interned by content like a level: within one arena
/// and everything layered over its base, equal payloads of one extension are ONE id.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LitId(u32);

/// A scalar literal: the extension it belongs to and its payload — a byte string the kernel
/// treats as opaque except that it is CANONICAL (one byte string per abstract value; the
/// extension's single encoder guarantees it and [`crate::native`] states the law), so that byte
/// equality is the literal's equality and the bytes are what a content hash digests. Immutable
/// and shared (`Arc`); the shared arena holds its bytes in a payload table.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Lit {
    pub ext: crate::native::ExtIx,
    pub bytes: Arc<[u8]>,
}

/// The hasher of a task's maps that are keyed by a literal: std's SipHash. A text computes its payloads, so it could make many collide under the kernel's own
/// hasher. Nothing may be ordered or stored by this hash: std may change it.
pub(crate) type LitState = std::hash::BuildHasherDefault<std::hash::DefaultHasher>;

/// The hash of a literal in the arena's index, which places an entry by the low bits. Without the high ones, numbers that agree in their low bytes start at a few places.
/// (Payloads that are made to share the whole hash still do.)
pub(crate) fn lit_hash(l: &Lit) -> u64 {
    let fold = |h: u64| h ^ h >> 32;
    fold(hash_of(&fold(hash_of(l))))
}

/// An interned identifier: a binder name (a printing hint only) or a record field name
/// (significant: fields are projected by name).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Name(u32);

/// A definition in [`crate::Globals`], by position in admission order. A term can only be
/// admitted if the definitions that it names exist.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct DefId(pub u32);

/// A metavariable of an elaborator's, which shares this term type
/// (`docs/kernel/interface.md`). No door admits a term that contains one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct MetaId(pub u32);

// ---- data types ----

/// A data declaration in [`crate::Globals`], by position in admission order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct DataId(pub u32);

/// A record declaration in [`crate::Globals`], by position in admission order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct RecordId(pub u32);

/// One sort (type former) of a data declaration — declarations may be mutual families.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SortRef {
    pub data: DataId,
    pub sort: u32,
}

/// One constructor of a data declaration.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ConRef {
    pub data: DataId,
    pub con: u32,
}

/// A run of argument terms in the arena (a constructor's fields, in declaration order).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Args {
    start: u32,
    len: u32,
}

impl Args {
    /// The empty run, which every arena has.
    pub const NONE: Args = Args { start: 0, len: 0 };

    /// Whether the run was made in a scratch region or a task's arena (a final node cannot name it).
    pub fn is_scratch(self) -> bool {
        self.start >= SCRATCH
    }
    pub fn len(self) -> usize {
        self.len as usize
    }
    pub fn is_empty(self) -> bool {
        self.len == 0
    }
}

/// A run of `(field name, field type or value)` pairs in the arena: a record telescope or a
/// record literal's fields, in declaration order.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Fields {
    start: u32,
    len: u32,
}

/// A run of level arguments `{ℓ̄}` in the arena.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LevelArgs {
    start: u32,
    len: u32,
}

impl Fields {
    /// Whether the run was made in a scratch region or a task's arena (a final node cannot name it).
    pub fn is_scratch(self) -> bool {
        self.start >= SCRATCH
    }
    pub fn len(self) -> usize {
        self.len as usize
    }
    pub fn is_empty(self) -> bool {
        self.len == 0
    }
}

impl LevelArgs {
    /// Whether the run was made in a scratch region or a task's arena (a final node cannot name it).
    pub fn is_scratch(self) -> bool {
        self.start >= SCRATCH
    }
    pub fn len(self) -> usize {
        self.len as usize
    }
    pub fn is_empty(self) -> bool {
        self.len == 0
    }
}

/// One node of core syntax. In the notation of `core.md`:
///
/// ```text
/// t, u, A, B ::= x | c{ℓ̄} | let x : A = t in u | the A t | Type ℓ
///              | (x : A) → B | λx. t | t u
///              | {f₁ : A₁; …; fₙ : Aₙ} | record {f₁ = t₁; …} | t.f          (n ≥ 0)
///              | ?m                                                           (rejected)
///              | X{ℓ̄} | c t̄ | elim_X{ℓ̄, κ}
///              | n                          (a native literal of a bound sort)
///              | 𝕀 | 0 | 1 | 𝔽 | r = s | φ ∧ ψ | φ ∨ ψ | ⊤ | ⊥ | Υ c | [φ] | * | λ𝕀i. t | λ𝔽α. t | λ*:φ. t
///              | V r A B e | vin r A B e u v | vproj r A B e t | box r s A [φ ↦ (x.B) u] a | cap r s A [φ ↦ x.B] t
///              | Ext (ī). A [φ₁ ↦ u₁ | …] | ⟨ī⟩ t | e @ r̄ | A [φ ↦ u] | in_s t | out_s t
///              | [φ₁ ↦ t₁ | …] | coe r s (i.A) t | hcom r s A [φ ↦ i.t | …] b
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Tm {
    /// `x` — a bound variable.
    Var(Ix),
    /// `c{ℓ̄}` — a reference to an admitted definition, instantiating its level parameters.
    Def(DefId, LevelArgs),
    /// `let x : A = t in u`.
    Let(Name, TmId, TmId, TmId),
    /// `the A t` — ascription, the one switch from checking to inference.
    The(TmId, TmId),
    /// `Type ℓ`.
    Type(LevelId),
    /// `(x : A) → B`.
    Pi(Name, TmId, TmId),
    /// `λx. t` — checkable only; the domain comes from the type.
    Lam(Name, TmId),
    /// `t u`.
    App(TmId, TmId),
    /// `{f₁ : A₁; …; fₙ : Aₙ}` — a record type: a dependent telescope of named fields (possibly
    /// none: `{}` is a unit type with η), each type binding the previous fields as variables
    /// (`core.md`, "Π and records").
    RecTy(Fields),
    /// `record {f₁ = t₁; …}` — a record literal: checkable only, fields in the type's order.
    Rec(Fields),
    /// `t.f` — projection of a named field.
    Proj(TmId, Name),
    /// `?m` — reserved for the elaborator; never admitted (`ErrorKind::MetaInKernel`).
    Meta(MetaId),

    // ---- data types (`docs/kernel/signatures.md`, `eliminators.md`) ----
    /// `X{ℓ̄}` — a sort's type former, a constant of type `(ps : Γ_P) → (δ : Δ) → Type ℓ`, applied
    /// to its parameters and then its indices by ordinary application.
    DataTy(SortRef, LevelArgs),
    /// `c t̄` — a POINT constructor applied to exactly its fields. Checkable only: the parameters
    /// come from the type it is checked against and are written nowhere in the term (R3); the
    /// indices of that type must be the ones the constructor's fields determine. A path
    /// constructor is [`Tm::PathCon`].
    Con(ConRef, Args),
    /// A native extension's SCALAR literal: a closed
    /// canonical form of the data type the session has bound to that extension, abbreviating a
    /// constructor term of it (`5` for `suc (suc … zero)`) — the extension peels one
    /// constructor layer off it wherever a rule matches on a constructor. Infers its type (the
    /// bound sort, which has no parameters, indices or levels); interval-free and variable-free.
    Lit(LitId),
    /// `elim_X{ℓ̄, κ}` — a sort's eliminator, a constant of type
    /// `(ps : Γ_P) → (P̄ : motives) → (m̄ : methods) → (δ : Δ) → (x : X ps δ) → P_X δ x`; the extra
    /// level `κ` is the motives' universe (large elimination).
    Elim(SortRef, LevelArgs),
    /// `c{ℓ̄}` — a PATH constructor, a constant of type `(ps : Γ_P) → (x̄ : fields) → (i : 𝕀) →
    /// X ps ē` applied by ordinary application (`hits.md`, "This stage"): unlike a point
    /// constructor it carries the level arguments and takes the parameters, because its value
    /// must compute to a face that may mention them with no type in hand (R3).
    PathCon(ConRef, LevelArgs),
    /// `R{ℓ̄}` — a declared (nominal) record's type former, a constant of type
    /// `(ps : Γ_P) → Type ℓ` applied to its parameters; its literals are `record {…}` and its
    /// eliminators the projections `.f` (`signatures.md`, "record declarations").
    RecordTy(RecordId, LevelArgs),

    // ---- the cubical fragment (`docs/kernel/cubical.md`) ----
    /// `𝕀` — the interval pretype, usable only as a Π domain.
    IType,
    /// `0`, `1` : 𝕀 (interval *variables* are ordinary `Var`s bound by a Π/λ over `𝕀`).
    I0,
    I1,
    /// `𝔽` — the pretype of cofibrations, usable only as a Π domain.
    CofType,
    /// `r = s`, `φ ∧ ψ`, `φ ∨ ψ`, `⊤`, `⊥` : 𝔽.
    CofEq(TmId, TmId),
    CofAnd(TmId, TmId),
    CofOr(TmId, TmId),
    CofTop,
    CofBot,
    /// `Υ d` : 𝔽 — the proposition symbol that the entry `d` of the table declares: a cofibration
    /// variable that no binder binds (`docs/kernel/sealed.md`).
    CofSym(DefId),
    /// `[φ]` — the proof pretype of a cofibration, usable only as a Π domain.
    PrfType(TmId),
    /// `*` : `[φ]` when the context entails `φ`.
    Prf,
    /// `x. t` — a bare binder of an interval variable: the type line of `coe`, a tube of `hcom`.
    Bind(Name, TmId),
    /// `λi. t` over the interval and `λα. t` over `𝔽`: the binder's sort is part of the term
    /// (as cctt's `LLam`), because evaluation and read-back must instantiate the body with a
    /// variable of the right sort without a type at hand (conversion has the Π's domain).
    ILam(Name, TmId),
    CLam(Name, TmId),
    /// `λ*:φ. t` — abstraction over the proof sort `[φ]`; carries `φ` so that evaluation and
    /// read-back can assume it before going under the binder (conversion takes it from the
    /// type `[φ] → A`).
    LamP(TmId, TmId),
    /// `Ext (i₁ … iₙ). A [φ₁ ↦ u₁ | …]` — the n-ary extension type
    /// (`docs/kernel/extension-types.md`), one interval-binder layer per node: the child is the next
    /// `Ext` layer or the innermost [`Tm::ExtBody`], so the arity is the length of the chain
    /// (n ≥ 1). `PathP (i.A) a₀ a₁` is the unary instance with boundary `[i=0 ↦ a₀ | i=1 ↦ a₁]`
    /// ([`Terms::pathp`]).
    Ext(Name, TmId),
    /// `A [φ₁ ↦ u₁ | …]` under an extension type's binders: the family and the boundary — a `Sys`
    /// node whose cofibrations mention the BOUND dimensions only (no ambient dimension, no
    /// cofibration variable: the condition that makes the former Kan) and need not cover
    /// anything. The formation rule enforces that. Meaningful only as the innermost
    /// child of an `Ext` chain.
    ExtBody(TmId, TmId),
    /// `⟨i⟩ t` — dimension abstraction at an extension type (checkable only; nested for n > 1:
    /// the type it is checked against decides how many layers are one cube).
    ExtLam(Name, TmId),
    /// `e @ r₁ … rₙ` — application at n dimensions: the run is `e, r₁, …, rₙ` (n ≥ 1). Under a face of the boundary of
    /// `e`'s type that holds at `r̄` it is that face's component, on a stuck `e` too.
    ExtApp(Args),
    /// `A [φ ↦ u]` — the cubical subtype; `u` is checked under `φ` (typically a `Sys`).
    SubTy(TmId, TmId, TmId),
    /// `in_s t` (checkable); `out_s t`, which is `u` where the face `φ` of `t`'s type `A [φ ↦ u]` holds, on a stuck `t` too.
    InS(TmId),
    OutS(TmId),
    /// `[φ₁ ↦ t₁ | … | φₙ ↦ tₙ]` — the term-level split; the run is `φ₁, t₁, …, φₙ, tₙ`.
    Sys(Args),
    /// `coe r s (x.A) t`: `Coe(r, s, bind, t)` with `bind` a `Bind` node.
    Coe(TmId, TmId, TmId, TmId),
    /// `fcoe r s (z. X ps ē(z)) t` — formal coercion between the indices of an indexed sort, a
    /// VALUE when `r ≠ s` (`docs/kernel/kan-data.md` "Coercion"; CH Fig. 4): `FCoe(r, s, bind, t)`
    /// with `bind` a `Bind` node over a type line whose head is the sort and whose parameters do
    /// not vary. Refused at a sort with an empty index telescope.
    FCoe(TmId, TmId, TmId, TmId),
    /// `tcoe r s (z. X ps(z)) ⟨ē⟩ t` — total-space coercion along a PARAMETER line (CH Fig. 8),
    /// never a value: it computes on constructors, `fhcom` and `fcoe` values and is a stuck head
    /// on a neutral, which is the only way it reaches a term. The run is `r, s, bind, t, e₁…eₙ`:
    /// `bind` a `Bind` over a [`Tm::Spec`], `ē` the ARGUMENT's indices (at stage `r`; they do not
    /// vary — App. C (6.18)).
    TCoe(Args),
    /// `X{ℓ̄} ps` under the binder of a `tcoe`, and nowhere else: the run is the name of a sort, a
    /// [`Tm::DataTy`] node, and then its parameters. It is no term.
    Spec(Args),
    /// `hcom r s A [φ₁ ↦ x.t₁ | …] cap`: the run is `r, s, A, cap, φ₁, b₁, …` with `bᵢ` `Bind` nodes.
    /// At `A = Type ℓ` this is the formal composite type.
    HCom(Args),

    // ---- the universe (`docs/kernel/universe.md`) ----
    /// `V r A B e` — at `r = 0` it is `A`, at `r = 1` it is `B`; `e : Equiv A B` lives under `r = 0`.
    V(TmId, TmId, TmId, TmId),
    /// `vin r A B e u v` (checkable; at `r = 0` it is `u`, at `r = 1` it is `v`): the introduction
    /// of `V r A B e` CARRYING ITS TYPE'S DATA — the run is `r, A, B, e, u, v` — so that every
    /// premise of Angiuli App. B's rule (`r=0 ⊢ u : A`, `v : B`, `r=0 ⊢ e.0 u ≡ v : B`) is decided
    /// from the term under every restriction of the context, including where the V type it is
    /// checked against has already computed to `A` or `B`. A
    /// kernel forms `V r A B e`, checks the components against it, and compares it with the
    /// expected type. Conversion, type-directed, reads none of it; nor does any Kan rule.
    VIn(Args),
    /// `vproj r A B e t` (`e.0 t` at `r = 0`, `t` at `r = 1`): the projection out of `V r A B e`
    /// CARRYING THAT TYPE'S DATA — the run is `r, A, B, e, t` — so that its rule (the carried data
    /// form a type; that type is `t`'s; the result is `B`) is decided wherever the term stands, and
    /// so that it reduces on a neutral `t` when `r` becomes `0` (cooltt's `VProj` carries the same).
    VProj(Args),
    /// `box r s A [φ₁ ↦ (z.B₁) u₁ | …] a` (checkable; at `r = s` it is `a`, under a true `φₖ` it
    /// is `uₖ`): the introduction of the formal composite type `hcom r s (Type ℓ) [φₖ ↦ z.Bₖ] A`
    /// CARRYING THAT TYPE'S DATA — the run is `r, s, A, a, φ₁, b₁, u₁, …` with `bₖ` `Bind` nodes,
    /// the layout of `hcom`'s run with a side after each tube — so that every premise of App. B's
    /// rule (`a : A`; `φₖ ⊢ uₖ : Bₖ[s]`, `coe s⇝r (z.Bₖ) uₖ ≡ a : A`; sides agreeing on overlaps) is
    /// decided from the term under every restriction, including where the composite checked
    /// against has computed to `A` or a `Bₖ[s]`. A kernel forms the composite, checks the
    /// components against it, and compares it with the expected type.
    Box(Args),
    /// `cap r s A [φ₁ ↦ i.B₁ | …] t`: the projection out of the formal composite type
    /// `hcom r s (Type ℓ) [φₖ ↦ i.Bₖ] A` CARRYING THAT TYPE'S DATA — the run is `r, s, A, t, φ₁, b₁, …`
    /// with `bᵢ` `Bind` nodes, hcom's layout — so that its rule (the carried data form a type;
    /// that type is `t`'s; the result is `A`) is decided wherever the term stands, and so that it
    /// reduces on a neutral `t` under a face (cooltt's `Cap` carries the same).
    Cap(Args),
}

/// Binder and field names that are interned when a session's arena is created, so that they exist
/// before any task runs.
const FIXED_NAMES: &[&str] = &["_", "*", "0", "j", "w", "x", "y", "z"];

/// How much a session's shared arena reserves, per table (entries, not bytes). Address space
/// only — memory is committed as entries are written (`antt_appendvec`; the three interner indexes
/// commit a tier at a time, the first when the session opens) — so the large figures cost nothing resident, and on
/// Windows, which charges memory when it is committed, little commit charge; what they must stay under is the process's address-space limit and the
/// `u32` id space. `LARGE`, `SMALL` and `with_nodes` give each run table as many entries as the node table.
/// [`Terms::final_lengths`] tells how full those four are.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ArenaCapacity {
    pub nodes: usize,
    /// entries of each run table (`fields`, `level_args`, `args`)
    pub runs: usize,
    /// entries of the level and name tables; the literal table holds sixteen times as many;
    /// each payload arena holds sixteen atoms or bytes per entry of
    /// its table (but [`Self::literal_bytes`]); each index has four slots per entry of its table
    pub interned: usize,
}

impl ArenaCapacity {
    /// 2²⁹ nodes, ≈27 GiB of address space: what [`Self::for_this_process`] gives in a process
    /// with no address-space limit (sized from `docs/parallelism.md` "The session arena").
    pub const LARGE: ArenaCapacity = ArenaCapacity {
        nodes: 1 << 29,
        runs: 1 << 29,
        interned: 1 << 20,
    };
    /// A small arena, what [`Terms::new`] opens (the kernel's unit tests): 2²⁴ nodes, ≈0.6 GiB
    /// of address space.
    pub const SMALL: ArenaCapacity = ArenaCapacity {
        nodes: 1 << 24,
        runs: 1 << 24,
        interned: 1 << 16,
    };
    /// What a session should reserve when nobody sized it: [`Self::LARGE`] if the process has no
    /// address-space limit (`RLIMIT_AS`, `ulimit -v`); otherwise a capacity by
    /// [`Self::with_nodes`], within a sixty-fourth of the largest, whose reservation fits a quarter of the limit (the rest is left for
    /// other sessions — two or three more fit — the heap and thread stacks), never below
    /// [`Self::with_nodes`]'s 2¹⁶ floor. Address space only: nothing is resident until written.
    /// The `antt` binary additionally refuses to start when this falls below 2²⁰ nodes.
    pub fn for_this_process() -> ArenaCapacity {
        ArenaCapacity::for_address_space(crate::address_space_limit())
    }

    /// [`Self::for_this_process`]'s rule for a given address-space limit (`None`: unlimited).
    pub fn for_address_space(limit: Option<usize>) -> ArenaCapacity {
        let mut fit = ArenaCapacity::LARGE;
        while fit.nodes > 1 << 16 && limit.is_some_and(|limit| fit.reserved(true) > limit / 4) {
            fit = ArenaCapacity::with_nodes(fit.nodes - fit.nodes / 64);
        }
        fit
    }

    /// `LARGE` with the node count replaced (the `--arena-nodes` flag, or what fits an
    /// address-space limit), the other tables scaled to it in LARGE's proportions.
    pub fn with_nodes(nodes: usize) -> ArenaCapacity {
        let nodes = nodes.clamp(1 << 16, SCRATCH as usize - 1);
        ArenaCapacity {
            nodes,
            runs: nodes,
            interned: (nodes / 512).max(1 << 11),
        }
    }

    /// The room for the bytes of literals: 8 GiB in `LARGE`, and more in proportion. Where address space is short, in a smaller arena or
    /// under a limit, it is sixteen bytes a literal.
    fn literal_bytes(self, limited: bool) -> usize {
        let large = !limited && self.interned >= ArenaCapacity::LARGE.interned;
        (self.interned).saturating_mul(if large { 1 << 13 } else { 1 << 8 })
    }

    /// Address space a [`SharedTerms`] of this capacity reserves, in bytes: the sum over its ten
    /// tables (payload arenas included) and three indexes (whole pages each, so a slight
    /// underestimate).
    pub fn reserved_bytes(self) -> usize {
        self.reserved(crate::address_space_limit().is_some())
    }

    fn reserved(self, limited: bool) -> usize {
        use std::mem::size_of;
        let slots = |entries: usize| {
            let slots = entries.saturating_mul(4).max(16);
            (slots.checked_next_power_of_two()).map_or(usize::MAX, AtomicIndex::slots_for)
        };
        let (payload, lits) = (
            self.interned.saturating_mul(16),
            self.interned.saturating_mul(16),
        );
        [
            self.nodes.saturating_mul(size_of::<Tm>()),
            self.interned.saturating_mul(2 * size_of::<Span32>()),
            lits.saturating_mul(size_of::<LitRef>()),
            payload.saturating_mul(size_of::<u64>() + 1),
            self.literal_bytes(limited),
            self.runs.saturating_mul(
                size_of::<(Name, TmId)>() + size_of::<LevelId>() + size_of::<TmId>(),
            ),
            slots(self.interned).saturating_mul(2 * 8),
            slots(lits).saturating_mul(8),
        ]
        .iter()
        .fold(0usize, |a, &b| a.saturating_add(b))
    }
}

/// Where a shared level's atoms or a name's bytes lie in their payload arena.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Span32 {
    off: u32,
    len: u32,
}

/// A shared literal: its extension and where its bytes lie.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct LitRef {
    ext: crate::native::ExtIx,
    len: u32,
    off: usize,
}

/// The SHARED part of a session's term arena: ten fixed-capacity append-only tables
/// (`antt_appendvec`; `docs/parallelism.md` "The session arena") that every thread reads without a
/// lock behind their published lengths, and that ONE thread at a time appends to — whoever holds
/// the [`Writers`] (the session's driver `Terms`, or the hand whose turn it is). Levels, literals and names are
/// interned: their tables hold handles into the payload arenas (`level_atoms`, `lit_bytes`,
/// `name_bytes`) and the three indexes find an existing entry by value, lock-free. Readers see whatever
/// was published when they took their snapshot; nothing is ever copied or frozen for them.
// (apart from the count of those who hold it, which is written often)
#[repr(align(128))]
pub struct SharedTerms {
    /// what was reserved (reported when a table fills, so the message can say what to raise)
    cap: ArenaCapacity,
    nodes: Arc<AppendVec<Tm>>,
    levels: Arc<AppendVec<Span32>>,
    level_atoms: Arc<AppendVec<u64>>,
    lits: Arc<AppendVec<LitRef>>,
    lit_bytes: Arc<AppendVec<u8>>,
    names: Arc<AppendVec<Span32>>,
    name_bytes: Arc<AppendVec<u8>>,
    fields: Arc<AppendVec<(Name, TmId)>>,
    level_args: Arc<AppendVec<LevelId>>,
    args: Arc<AppendVec<TmId>>,
    level_ix: Arc<AtomicIndex>,
    lit_ix: Arc<AtomicIndex>,
    name_ix: Arc<AtomicIndex>,
    /// The next scratch id of each kind, for every arena over these tables but a hand's (`syntax/scratch.rs`).
    scratch_ids: Arc<ScratchIds>,
}

/// One counter for each of the seven kinds of id that an arena can issue in scratch.
#[derive(Debug)]
struct ScratchIds {
    nodes: AtomicU32,
    levels: AtomicU32,
    lits: AtomicU32,
    names: AtomicU32,
    fields: AtomicU32,
    level_args: AtomicU32,
    args: AtomicU32,
}

impl Default for ScratchIds {
    fn default() -> ScratchIds {
        let first = || AtomicU32::new(SCRATCH);
        ScratchIds {
            nodes: first(),
            levels: first(),
            lits: first(),
            names: first(),
            fields: first(),
            level_args: first(),
            args: first(),
        }
    }
}

/// The one set of writers of a [`SharedTerms`], made with it and moved into the session's
/// driver [`Terms`], which holds them until there are hands, which take them in turn ([`Terms::hand`]).
pub struct Writers {
    nodes: Writer<Tm>,
    levels: Writer<Span32>,
    level_atoms: Writer<u64>,
    lits: Writer<LitRef>,
    lit_bytes: Writer<u8>,
    names: Writer<Span32>,
    name_bytes: Writer<u8>,
    fields: Writer<(Name, TmId)>,
    level_args: Writer<LevelId>,
    args: Writer<TmId>,
    level_ix: IndexWriter,
    lit_ix: IndexWriter,
    name_ix: IndexWriter,
    /// The interned values again, as values, for the writer's own reads: the holder of the
    /// writers (the driver) reads a level, literal or name it can see without decoding it from
    /// the payload tables. Complete for every id below `used`, since whoever appends an entry appends here.
    level_values: Vec<Level>,
    lit_values: Vec<Lit>,
    name_values: Vec<Arc<str>>,
    /// Level to id, for every level in `level_values` (entered when [`Terms::level`] makes it): a
    /// repeat of [`Terms::level`] is answered here and skips `level_atoms` and the index probe.
    /// A cache: every entry is what the probe would find, since levels are never discarded
    /// and the driver's ids are final.
    level_ids: IdMap<Level, LevelId>,
    /// the arena these writers belong to (so a driver cannot be paired with another's)
    shared: Arc<SharedTerms>,
}

impl Writers {
    /// The arena these writers write.
    pub(crate) fn shared(&self) -> &Arc<SharedTerms> {
        &self.shared
    }
}

/// One thread's SNAPSHOT of the shared tables: readers whose lengths were taken together,
/// nodes FIRST (a node names runs, levels, literals and names published before it, so lengths
/// read after the node length cover everything a visible node mentions — `docs/parallelism.md`,
/// "ordering").
struct Readers {
    nodes: Reader<Tm>,
    levels: Reader<Span32>,
    level_atoms: Reader<u64>,
    lits: Reader<LitRef>,
    lit_bytes: Reader<u8>,
    names: Reader<Span32>,
    name_bytes: Reader<u8>,
    fields: Reader<(Name, TmId)>,
    level_args: Reader<LevelId>,
    args: Reader<TmId>,
}

impl Readers {
    fn of(s: &SharedTerms, live: bool) -> Readers {
        let nodes = s.nodes.reader().live(live); // first: see the struct's comment
        Readers {
            nodes,
            levels: s.levels.reader().live(live),
            level_atoms: s.level_atoms.reader().live(live),
            lits: s.lits.reader().live(live),
            lit_bytes: s.lit_bytes.reader().live(live),
            names: s.names.reader().live(live),
            name_bytes: s.name_bytes.reader().live(live),
            fields: s.fields.reader().live(live),
            level_args: s.level_args.reader().live(live),
            args: s.args.reader().live(live),
        }
    }

    /// Re-take every length (nodes first), keeping the handles: no reference count is written
    /// (`docs/parallelism.md`, stage two, on per-item handles).
    fn refresh(&mut self) {
        self.nodes.refresh();
        self.levels.refresh();
        self.level_atoms.refresh();
        self.lits.refresh();
        self.lit_bytes.refresh();
        self.names.refresh();
        self.name_bytes.refresh();
        self.fields.refresh();
        self.level_args.refresh();
        self.args.refresh();
    }
}

impl std::fmt::Debug for SharedTerms {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SharedTerms({} nodes)", self.nodes.len())
    }
}

impl SharedTerms {
    /// Reserve a session's arena, returning its one set of writers, which carry it
    /// ([`Writers::shared`]; [`Terms::driver`] takes them).
    ///
    /// # Errors
    /// If the operating system refuses the reservation (an address-space limit below what
    /// `cap` asks is the usual cause), refuses to commit the first tier of an index (a commit or memory limit), or
    /// a size passes the `u32` id space (`TooLarge`, which names no figure); the message says which.
    pub fn reserve(cap: ArenaCapacity) -> Result<Writers, antt_appendvec::ReserveError> {
        let too_large = antt_appendvec::ReserveError::TooLarge;
        let payload = cap.interned.checked_mul(16).ok_or(too_large)?;
        let slots = cap.interned.checked_mul(4).ok_or(too_large)?;
        // ids and payload offsets are u32, and the ids from `SCRATCH` up are for scratch
        let id_space = SCRATCH as usize - 1;
        if cap.nodes > id_space || cap.runs > id_space || payload > id_space {
            return Err(too_large);
        }
        let (nodes, w_nodes) = AppendVec::with_capacity(cap.nodes)?;
        let (levels, w_levels) = AppendVec::with_capacity(cap.interned)?;
        let (level_atoms, w_level_atoms) = AppendVec::with_capacity(payload)?;
        // (sized like a payload, sixteen times the other interned tables: `ArenaCapacity::interned`)
        let lits_cap = payload;
        let (lits, w_lits) = AppendVec::with_capacity(lits_cap)?;
        let room = cap.literal_bytes(crate::address_space_limit().is_some());
        let (lit_bytes, w_lit_bytes) = AppendVec::with_capacity(room)?;
        let (names, w_names) = AppendVec::with_capacity(cap.interned)?;
        let (name_bytes, w_name_bytes) = AppendVec::with_capacity(payload)?;
        let (fields, w_fields) = AppendVec::with_capacity(cap.runs)?;
        let (level_args, w_level_args) = AppendVec::with_capacity(cap.runs)?;
        let (args, w_args) = AppendVec::with_capacity(cap.runs)?;
        let (level_ix, w_level_ix) = AtomicIndex::with_capacity(slots)?;
        let (lit_ix, w_lit_ix) =
            AtomicIndex::with_capacity(lits_cap.checked_mul(4).ok_or(too_large)?)?;
        let (name_ix, w_name_ix) = AtomicIndex::with_capacity(slots)?;
        let shared = Arc::new(SharedTerms {
            cap,
            nodes,
            levels,
            level_atoms,
            lits,
            lit_bytes,
            names,
            name_bytes,
            fields,
            level_args,
            args,
            level_ix,
            lit_ix,
            name_ix,
            scratch_ids: Arc::default(),
        });
        // an index refuses at half its capacity; every table must refuse first, so that an
        // interned entry is never left without its slot (Terms::level's order relies on it)
        assert!(
            shared.level_ix.capacity() / 2 >= cap.interned
                && shared.name_ix.capacity() / 2 >= cap.interned
                && shared.lit_ix.capacity() / 2 >= lits_cap
        );
        let writers = Writers {
            nodes: w_nodes,
            levels: w_levels,
            level_atoms: w_level_atoms,
            lits: w_lits,
            lit_bytes: w_lit_bytes,
            names: w_names,
            name_bytes: w_name_bytes,
            fields: w_fields,
            level_args: w_level_args,
            args: w_args,
            level_ix: w_level_ix,
            lit_ix: w_lit_ix,
            name_ix: w_name_ix,
            level_values: Vec::new(),
            lit_values: Vec::new(),
            name_values: Vec::new(),
            level_ids: IdMap::default(),
            shared: Arc::clone(&shared),
        };
        Ok(writers)
    }

    /// Number of term nodes published.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// What this arena reserved.
    pub fn capacity(&self) -> ArenaCapacity {
        self.cap
    }
}

impl Writers {
    /// Make visible every interned entry, every run, and the nodes below
    /// `tail`, where the open segment starts: what lies above it — a
    /// candidate under construction — stays unpublished until its block is closed. Order:
    /// payload arenas and runs, then the interned tables, then nodes — the reverse of the order
    /// `Readers` takes its lengths in, so a reader that sees a node sees whatever it names.
    fn publish_below(&mut self, tail: usize) {
        self.level_atoms.publish();
        self.lit_bytes.publish();
        self.name_bytes.publish();
        self.fields.publish();
        self.level_args.publish();
        self.args.publish();
        self.levels.publish();
        self.lits.publish();
        self.names.publish();
        assert!(
            self.nodes.published() <= tail,
            "settle: the open segment starts below what is published"
        );
        self.nodes.publish_to(tail);
    }
}

/// An arena's own tables, numbered in scratch ids (`syntax/scratch.rs`) and dropped whole.
/// Interned SHARED-FIRST: a value the shared arena already holds, visibly to this
/// arena, keeps its shared id ([`Terms::level`]; a level asked for before is answered from
/// `level_ids`, which holds that same answer).
#[derive(Default, Debug)]
struct Scratch {
    nodes: Tab<Tm>,
    levels: Tab<Level>,
    /// Level to id, for every level this task has asked for: the ones in `levels`, and the
    /// shared ones [`Terms::level`] found for it (right for the snapshot's life, which ends at
    /// [`Terms::reset`], where this is cleared with the rest). A repeat is answered from here.
    level_ids: RefCell<IdMap<Level, LevelId>>,
    lits: Tab<Lit>,
    lit_ids: RefCell<std::collections::HashMap<Lit, LitId, LitState>>,
    names: Tab<Arc<str>>,
    name_ids: RefCell<BTreeMap<Arc<str>, Name>>,
    fields: Tab<(Name, TmId)>,
    level_args: Tab<LevelId>,
    args: Tab<TmId>,
}

/// Whether the DRIVER's scratch region is in use ([`Terms::scratch`]). (A task arena's scratch
/// always is.)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Region {
    /// Nothing is in it: what the driver adds is final.
    Closed,
    /// What the driver adds (nodes and runs) goes into it.
    Open,
    /// It can be read, and what the driver adds is final again ([`ScratchRegion::seal`]).
    Sealed,
}

/// What a [`Terms`] appends to: the shared arena itself (the session's DRIVER, through the
/// writers — ids final as issued, nothing ever renumbered; or, while its scratch region is open,
/// that region) or only its own scratch over a snapshot (a pool task).
// (an arena is made once per session or per worker thread and never moved in bulk, and a box would
// put a hop on the driver's every read)
#[allow(clippy::large_enum_variant)]
enum Backing {
    Driver(RefCell<Writers>),
    /// One of several that write in turn, and publish what they write at once ([`Terms::hand`]). The writers lie in the first place between turns, and in the second during this hand's.
    Hand(Arc<Mutex<Pen>>, RefCell<Pen>),
    Task,
}

/// The term arena as ONE THREAD sees it: the session's shared tables ([`SharedTerms`]) through a
/// snapshot, plus what this thread appends — for the session's driver, the shared tables' own
/// unpublished tail (through the [`Writers`] it holds: its ids are final, `close_block` is O(1),
/// nothing it holds is ever renumbered); for a pool task ([`Terms::over`]), scratch tables
/// numbered in scratch ids (`syntax/scratch.rs`), which die with the task. Append-only, and
/// appendable through a shared reference. Nothing hands out a borrow of the
/// interior except the payload views (`with_level`, `name_str`). A scratch node may name a final
/// one; nothing final names a scratch one ([`Terms::add`]).
/// Interning looks in the shared tables first, so a name or level the shared arena holds keeps
/// its shared id in every task: `Name` equality (fields project by name) and `LevelId` equality
/// (level equality) stay meaningful (`docs/parallelism.md`, "interning").
pub struct Terms {
    shared: Arc<SharedTerms>,
    readers: Readers,
    backing: Backing,
    /// This arena's own tables: a task's, always in use; the driver's, while `region` says so.
    scratch: Scratch,
    /// Where their ids come from: the session's counters, or a hand's own.
    ids: Arc<ScratchIds>,
    region: std::cell::Cell<Region>,
    /// First node of the current task's segment: everything below it is closed into some
    /// admitted item's [`Block`] (or is inter-task scratch, or published); everything at or
    /// above it belongs to the candidate being built (`docs/parallelism.md`, per-definition term
    /// blocks, stage one).
    tail_base: std::cell::Cell<u32>,
    /// The runs of levels that [`Terms::level_args_once`] has written outside a region. A driver's or a hand's are final; a task's arena asks for none.
    level_runs: RefCell<IdMap<Box<[LevelId]>, LevelArgs>>,
    /// Of a hand: a count of the final nodes, and one of the run entries, that only its own writes move.
    by_this_hand: std::cell::Cell<[usize; 2]>,
}

impl std::fmt::Debug for Terms {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // (not `len`, which draws ids to answer and can raise the arena's limit)
        f.debug_struct("Terms")
            .field("final_nodes", &self.final_len())
            .field("scratch_nodes", &self.scratch.nodes.len())
            .field("region", &self.region.get())
            .field("driver", &matches!(self.backing, Backing::Driver(_)))
            .finish()
    }
}

/// One table of a session's shared arena ([`SharedTerms`]), or the scratch table of the same kind,
/// named in a full arena's refusal ([`ArenaFull::Table`]). (No index fills: its table does first.)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ArenaTable {
    /// The term nodes ([`Tm`]).
    Nodes,
    /// The interned universe levels.
    Levels,
    /// The levels' payload, one entry a number: a level's constant, then a parameter and an
    /// offset for each of its `(parameter, offset)` pairs.
    LevelAtoms,
    /// The interned literals.
    Literals,
    /// The literals' payload bytes.
    LiteralBytes,
    /// The interned binder and field names.
    Names,
    /// The names' payload bytes.
    NameBytes,
    /// The runs of record fields ([`Fields`]).
    Fields,
    /// The runs of level arguments ([`LevelArgs`]).
    LevelArgs,
    /// The runs of argument terms ([`Args`]): a constructor's arguments, and the operands of
    /// systems, `hcom`, `tcoe`, `vin`/`vproj`, `box`/`cap` and extension-type applications.
    Args,
}

/// How a session's term arena ran out (`store::Resource::TermArena`'s payload).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ArenaFull {
    /// `table`, or the scratch table of its kind, has no room for the entry or run being added;
    /// `entries` is the capacity `table` reserved.
    Table { table: ArenaTable, entries: u64 },
    /// The operating system would not commit more of a table's reservation.
    Commit,
    /// A table met the `u32` space of ids and run offsets.
    IdSpace,
    /// The session's scratch ids of one kind are spent: 3 × 2³⁰, counted as they are drawn.
    ScratchIds,
}

/// The arena's ids and run offsets are `u32` and its tables have a reserved capacity: past
/// either nothing more can be interned. That is a resource limit of the session, raised like the
/// task limits (`store::Resource::TermArena`; the arena knows no task, so it raises the payload with
/// no bytes and no steps): inside a task the store's boundary puts the task's steps in and the front
/// door reports it on the declaration; outside one
/// (e.g. while a core file's text is loaded) it reaches the driver, which reports it and stops.
#[cold]
#[inline(never)]
fn arena_full_at(how: ArenaFull, limit: u64) -> ! {
    crate::store::raise_loudly(crate::store::Resource::TermArena(how), 0, limit)
}

/// A shared table answered with an index past the `u32` id space (its capacity is below that: not met).
#[cold]
#[inline(never)]
fn arena_full() -> ! {
    arena_full_at(ArenaFull::IdSpace, u64::from(u32::MAX))
}

/// The session's scratch ids of one kind are spent (`syntax/scratch.rs`): 3 × 2³⁰, counted as they are
/// drawn, whatever is kept.
#[cold]
#[inline(never)]
fn scratch_ids_spent() -> ! {
    arena_full_at(ArenaFull::ScratchIds, (1 << 32) - u64::from(SCRATCH))
}

/// The id a scratch table issued; a table that could issue none raises the arena's refusal.
#[inline]
fn issued(r: Result<u32, scratch::Spent>) -> u32 {
    r.unwrap_or_else(|scratch::Spent| scratch_ids_spent())
}

/// A door was given the scratch handle `r` as a root.
#[cold]
#[inline(never)]
fn scratch_root(r: TmId) -> ! {
    panic!(
        "a term given to this call ({r:?}) is a SCRATCH handle. A door takes final terms only: copy \
         what you submit into the final tables while its scratch region is still there \
         (`ScratchRegion::seal`, then `add` the copies). (No region is open now: its guard has \
         ended, or was leaked and this call has dropped the region.) Nothing was checked or \
         installed. If this was a `prepare_…` call, it keeps the id that it took until \
         `abandon_prepared`; if it was a one-shot `add_…` call, it used up the id that its candidate \
         was to get"
    )
}

/// Final nodes and runs that are laid out with no turn, and written in one ([`Terms::write_draft`]). Until then their handles are
/// numbered from 3 × 2³⁰ up, and name something in the draft alone; another draft, or this one once it is empty, issues the same numbers. Each entry names final things of one arena and earlier
/// entries, tested as it is drafted; so what is written names older nodes only, and it is written whole or not at all.
#[derive(Default)]
pub struct Draft {
    of: Option<Arc<SharedTerms>>,
    nodes: Vec<Tm>,
    args: Vec<TmId>,
    fields: Vec<(Name, TmId)>,
}

/// The first number of a draft's handles: far above the scratch ids that a session has issued, unless it has spent two thirds of them.
const DRAFT: u32 = 3 << 30;

const DRAFTED: &str = "a draft serves one arena, outside tasks and scratch regions, and takes well-made nodes over final things and its own earlier entries";

impl Draft {
    fn handle(k: usize) -> u32 {
        u32::try_from(k + DRAFT as usize).unwrap_or_else(|_| arena_full())
    }

    pub fn clear(&mut self) {
        self.nodes.clear();
        self.args.clear();
        self.fields.clear();
        self.nodes.shrink_to(1 << 14);
        self.args.shrink_to(1 << 14);
        self.fields.shrink_to(1 << 14);
    }
}

/// Where a draft was written: its handles as final ones.
#[derive(Clone, Copy)]
pub struct Written([u32; 3]);

impl Written {
    #[inline(always)]
    fn at(self, table: usize, handle: u32) -> u32 {
        handle
            .checked_sub(DRAFT)
            .map_or(handle, |k| self.0[table] + k)
    }

    #[inline(always)]
    pub fn tm(self, t: TmId) -> TmId {
        TmId(self.at(0, t.0))
    }

    #[inline(always)]
    pub fn args(self, Args { start, len }: Args) -> Args {
        let start = self.at(1, start);
        Args { start, len }
    }

    #[inline(always)]
    pub fn fields(self, Fields { start, len }: Fields) -> Fields {
        let start = self.at(2, start);
        Fields { start, len }
    }
}

/// `node`, with each term, run of terms, run of fields and run of levels that it holds put through one of these.
// (inlined: returning a node through memory is slow here)
#[inline(always)]
pub fn with_its_parts(
    node: Tm,
    tm: &impl Fn(TmId) -> TmId,
    (mut a, mut fs, mut ls): (
        impl FnMut(Args) -> Args,
        impl FnMut(Fields) -> Fields,
        impl FnMut(LevelArgs) -> LevelArgs,
    ),
) -> Tm {
    match node {
        t @ (Tm::Var(_)
        | Tm::Meta(_)
        | Tm::IType
        | Tm::I0
        | Tm::I1
        | Tm::CofType
        | Tm::CofTop
        | Tm::CofBot
        | Tm::CofSym(_)
        | Tm::Prf
        | Tm::Type(_)
        | Tm::Lit(_)) => t,
        Tm::Def(d, r) => Tm::Def(d, ls(r)),
        Tm::DataTy(d, r) => Tm::DataTy(d, ls(r)),
        Tm::Elim(d, r) => Tm::Elim(d, ls(r)),
        Tm::PathCon(c, r) => Tm::PathCon(c, ls(r)),
        Tm::RecordTy(x, r) => Tm::RecordTy(x, ls(r)),
        Tm::RecTy(r) => Tm::RecTy(fs(r)),
        Tm::Rec(r) => Tm::Rec(fs(r)),
        Tm::Con(c, r) => Tm::Con(c, a(r)),
        Tm::ExtApp(r) => Tm::ExtApp(a(r)),
        Tm::Sys(r) => Tm::Sys(a(r)),
        Tm::TCoe(r) => Tm::TCoe(a(r)),
        Tm::Spec(r) => Tm::Spec(a(r)),
        Tm::HCom(r) => Tm::HCom(a(r)),
        Tm::VIn(r) => Tm::VIn(a(r)),
        Tm::VProj(r) => Tm::VProj(a(r)),
        Tm::Box(r) => Tm::Box(a(r)),
        Tm::Cap(r) => Tm::Cap(a(r)),
        Tm::Let(x, t, u, v) => Tm::Let(x, tm(t), tm(u), tm(v)),
        Tm::The(t, u) => Tm::The(tm(t), tm(u)),
        Tm::Pi(x, t, u) => Tm::Pi(x, tm(t), tm(u)),
        Tm::Lam(x, t) => Tm::Lam(x, tm(t)),
        Tm::App(t, u) => Tm::App(tm(t), tm(u)),
        Tm::Proj(t, f) => Tm::Proj(tm(t), f),
        Tm::CofEq(t, u) => Tm::CofEq(tm(t), tm(u)),
        Tm::CofAnd(t, u) => Tm::CofAnd(tm(t), tm(u)),
        Tm::CofOr(t, u) => Tm::CofOr(tm(t), tm(u)),
        Tm::LamP(t, u) => Tm::LamP(tm(t), tm(u)),
        Tm::PrfType(t) => Tm::PrfType(tm(t)),
        Tm::InS(t) => Tm::InS(tm(t)),
        Tm::Bind(x, t) => Tm::Bind(x, tm(t)),
        Tm::Ext(x, t) => Tm::Ext(x, tm(t)),
        Tm::ExtLam(x, t) => Tm::ExtLam(x, tm(t)),
        Tm::ILam(x, t) => Tm::ILam(x, tm(t)),
        Tm::CLam(x, t) => Tm::CLam(x, tm(t)),
        Tm::ExtBody(t, u) => Tm::ExtBody(tm(t), tm(u)),
        Tm::SubTy(t, u, v) => Tm::SubTy(tm(t), tm(u), tm(v)),
        Tm::OutS(t) => Tm::OutS(tm(t)),
        Tm::Coe(t, u, v, w) => Tm::Coe(tm(t), tm(u), tm(v), tm(w)),
        Tm::FCoe(t, u, v, w) => Tm::FCoe(tm(t), tm(u), tm(v), tm(w)),
        Tm::V(t, u, v, w) => Tm::V(tm(t), tm(u), tm(v), tm(w)),
    }
}

type Pen = Option<Box<Writers>>;

/// How often a hand reaches for the pen before it sleeps.
const TRIES: usize = 500;

/// [`Terms::one_turn`].
pub struct Turn<'t>(MutexGuard<'t, Pen>, &'t RefCell<Pen>);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        *self.0 = self.1.take();
        // (an entry that an unwinding left in an index, unpublished, would be written again by the next turn)
        if let Some(w) = self.0.as_mut().filter(|_| std::thread::panicking()) {
            w.publish_below(w.nodes.used());
        }
    }
}

/// Entry `k` of a final table as the driver has written it; refused in words if there is none. (The
/// table's own bounds test, which follows, folds into this one.)
#[inline(always)]
fn written<T: Copy>(w: &Writer<T>, k: usize, what: &str) -> T {
    if k >= w.used() {
        no_such_final(what, k as u32, w.used())
    }
    w.get(k)
}

/// Entry `k` of a final table as a task's snapshot sees it; refused in words if it does not.
#[inline(always)]
fn seen<T: Copy>(r: &Reader<T>, k: usize, what: &str) -> T {
    if !r.covers(k + 1) {
        no_such_final(what, k as u32, r.len())
    }
    r.get(k)
}

/// A read or a use of entry `k` of the final table of `what`, of which this arena sees `len` entries.
/// (For a term, a level, a literal or a name the entry's number is the handle. A list's handle is
/// where it starts and how long it is, and `k` one of the entries it spans.)
#[cold]
#[inline(never)]
fn no_such_final(what: &str, k: u32, len: usize) -> ! {
    panic!(
        "a handle names entry {k} of the session's final table of {what}s, of which this arena sees \
         {len}: either no arena of this session has issued that handle, or this is a task's arena \
         and the handle was issued after it took its snapshot of the session's tables"
    )
}

/// A read or a use of the scratch handle `id`, which this arena's scratch does not hold.
#[cold]
#[inline(never)]
fn no_such_scratch(what: &str, id: u32) -> ! {
    panic!(
        "this {what} handle ({id}) is a SCRATCH handle that names nothing in this arena now: either \
         the scratch region it was made in has been dropped (no handle outlives its region: what is \
         to be kept is copied first), or it was made in another arena. An arena issues each \
         scratch handle once, so here it names nothing but the entry that it was made for"
    )
}

/// `i + by`, for a de Bruijn index, a cutoff, a depth, a count of binders or a cursor. No context
/// is 2³² deep, so a sum past `u32::MAX` is a caller's mistake. It is refused in every build:
/// wrapped, it would name another variable or place.
#[inline]
pub fn raised(i: u32, by: u32) -> u32 {
    i.checked_add(by).unwrap_or_else(|| past_the_last(i, by))
}

#[cold]
#[inline(never)]
fn past_the_last(i: u32, by: u32) -> ! {
    panic!(
        "{i} raised by {by} passes {}, the largest index, depth or place there is, so what was \
         given to this call is not what was meant. {NOTHING_DONE}",
        u32::MAX
    )
}

/// `depth − 1 − l`: the index of the variable at level `l` of a context of `depth` binders, and
/// likewise the level of the one at index `l`. Where the context has no such variable, or is too
/// deep for an index, the caller's numbers are refused in every build: the difference would wrap,
/// and name another variable.
#[inline]
pub fn ix_at(depth: usize, l: usize) -> u32 {
    let ix = depth.checked_sub(l).and_then(|d| d.checked_sub(1));
    ix.and_then(|ix| u32::try_from(ix).ok())
        .unwrap_or_else(|| no_such_place(depth, l))
}

#[cold]
#[inline(never)]
fn no_such_place(depth: usize, l: usize) -> ! {
    panic!(
        "a context of {depth} variable(s) has none at place {l} that a de Bruijn index can name, \
         so what was given to this call is not what was meant. {NOTHING_DONE}"
    )
}

/// How a refusal of a caller's index, depth or level ends.
const NOTHING_DONE: &str = "Nothing was checked or installed. What the call had built \
     stays in the arena as dead nodes, and the session can be used as before";

/// A walk over terms met the node `t` naming `c`, which is not older than `t`. The doors' walks
/// raise it, and so does the public [`Terms::for_each_reachable`].
#[cold]
#[inline(never)]
fn names_no_older_term(t: TmId, c: TmId) -> ! {
    panic!(
        "the term {t:?} names {c:?}, which is not an OLDER term (a node may only name terms issued \
         before it). If a `prepare_…` or `add_…` call raised this: nothing was checked or installed \
         (a `prepare_…` call keeps the id that it took until `abandon_prepared`; a one-shot `add_…` call \
         used up the id that its candidate was to get); if the item's block was already \
         closed it stays closed as dead nodes. `Terms::add` never builds such a node and the \
         kernel never cuts a run under a node it keeps, so this is a KERNEL BUG: please report it \
         with this message"
    )
}

/// `table` of the shared arena, which reserved room for `entries`, has none for what was being
/// added; or the scratch table of its kind holds as many ([`scratch_room`]). The limit reported beside it is the arena's NODE capacity: `--arena-nodes N`
/// ([`ArenaCapacity::with_nodes`]) sizes every table from N, so for the command line that is the
/// figure to raise. A caller that set [`ArenaCapacity`]'s fields itself raises the field.
#[cold]
#[inline(never)]
fn table_full(table: ArenaTable, entries: usize, cap: &ArenaCapacity) -> ! {
    arena_full_at(
        ArenaFull::Table {
            table,
            entries: entries as u64,
        },
        cap.nodes as u64,
    )
}

/// A scratch table comes to hold `want` entries only if the shared table of its kind reserved
/// `room` for as many. So `--arena-nodes` stops a caller that writes nodes or runs without end.
/// (What a task's arena mints by value, names, levels and literals, has no bound.)
#[inline]
fn scratch_room(want: usize, table: ArenaTable, room: usize, cap: &ArenaCapacity) {
    if want > room {
        table_full(table, room, cap)
    }
}

/// The index a push to `table` of the shared arena returned, as a `u32`. A refused push raises
/// the arena's refusal and does not return: [`table_full`] when the table has no room for what
/// was pushed, the commit refusal (limit 0) when the OS would not commit more of the reservation.
#[inline]
fn pushed(r: Result<usize, antt_appendvec::Full>, table: ArenaTable, cap: &ArenaCapacity) -> u32 {
    u32::try_from(place(r, table, cap)).unwrap_or_else(|_| arena_full())
}

fn place(r: Result<usize, antt_appendvec::Full>, table: ArenaTable, cap: &ArenaCapacity) -> usize {
    match r {
        Ok(i) => i,
        Err(antt_appendvec::Full::Capacity { cap: entries }) => table_full(table, entries, cap),
        Err(antt_appendvec::Full::Commit { .. }) => arena_full_at(ArenaFull::Commit, 0),
    }
}

/// The driver's scratch region, open ([`Terms::scratch`]). Dropping it drops the region whole.
#[must_use = "dropping the guard drops the region at once"]
#[derive(Debug)]
pub struct ScratchRegion<'a> {
    ts: &'a Terms,
}

impl ScratchRegion<'_> {
    /// From now until the guard ends, what is added is FINAL again, and the region can still be read.
    /// This is how a caller keeps part of what it built: it seals the region, adds copies of what it
    /// wants (children first: a final node names final things only), and lets the rest go with the
    /// guard. The copying is the caller's, through `get` and `add`, and comes before anything is
    /// submitted: a door checks what it is then given.
    pub fn seal(&self) {
        self.ts.region.set(Region::Sealed);
        // (what other hands have written since this one last closed a block is no part of its next)
        if matches!(self.ts.backing, Backing::Hand(..)) {
            self.ts.tail_base.set(self.ts.final_len() as u32);
        }
    }
}

impl Drop for ScratchRegion<'_> {
    fn drop(&mut self) {
        self.ts.close_region();
    }
}

/// (So that an arena that is dropped gives back the scratch ids it drew and did not issue, as one
/// that is reset does.)
impl Drop for Terms {
    fn drop(&mut self) {
        self.drop_scratch();
    }
}

/// A level as its payload arena holds it: `constant`, then `(parameter, offset)` pairs.
fn level_atoms(l: &Level) -> crate::inline_buf::InlineBuf<u64, 3> {
    let (n, ps) = l.summands();
    let mut out = crate::inline_buf::InlineBuf::new(0);
    out.push(n);
    for &(p, k) in ps {
        out.push(u64::from(p.0));
        out.push(k);
    }
    out
}

/// The level whose payload atoms are `atoms` (written by [`level_atoms`]: a normal form).
fn level_of_atoms(atoms: &[u64]) -> Level {
    let pairs = atoms[1..].as_chunks::<2>().0.iter();
    let summands = pairs.map(|&[a, k]| (crate::level::LevelParam(a as u32), k));
    Level::from_normal_summands(atoms[0], summands)
}

const INDEX_FULL: &str =
    "an index of the term arena filled before its table: a KERNEL BUG, please report it";

/// What an index of the shared arena returned, from `make_room` or `insert`. An index that is full is
/// a kernel bug ([`INDEX_FULL`]); one that could not commit its next tier raises the arena's commit
/// refusal (limit 0), as a refused push does ([`place`]), and does not return. The three interners
/// call `make_room` BEFORE they push anything, so that a refusal leaves every table as it was; the
/// `insert` that follows an `Ok` cannot be refused, and goes through here only to unwrap.
#[inline]
fn indexed(r: Result<(), antt_appendvec::IndexFull>) {
    match r {
        Err(antt_appendvec::IndexFull::Commit { .. }) => arena_full_at(ArenaFull::Commit, 0),
        r => r.expect(INDEX_FULL),
    }
}

/// What `at` spans of a payload arena.
fn payload<T: Copy>(r: &Reader<T>, at: Span32) -> &[T] {
    r.slice(at.off as usize, (at.off + at.len) as usize)
}

fn hash_of<T: std::hash::Hash + ?Sized>(x: &T) -> u64 {
    use std::hash::BuildHasher;
    FixedState::default().hash_one(x)
}

impl Terms {
    /// A driver arena over a fresh shared arena of the SMALL capacity (the kernel's unit tests; a session sizes its arena through `Globals::with_limits`). The kernel's fixed
    /// names are pre-interned.
    ///
    /// # Panics
    /// If the reservation is refused (see [`SharedTerms::reserve`]).
    pub fn new() -> Terms {
        Terms::with_capacity(ArenaCapacity::SMALL).unwrap_or_else(|e| panic!("Terms::new: {e}"))
    }

    /// A driver arena over a fresh shared arena of the given capacity, fixed names interned.
    pub fn with_capacity(cap: ArenaCapacity) -> Result<Terms, antt_appendvec::ReserveError> {
        let ts = Terms::driver(SharedTerms::reserve(cap)?);
        for s in FIXED_NAMES {
            ts.name(s);
        }
        ts.settle();
        Ok(ts)
    }

    /// THE driver arena of a session: it holds the arena's one set of writers (which
    /// [`SharedTerms::reserve`] returned) and builds in place.
    pub(crate) fn driver(writers: Writers) -> Terms {
        let shared = Arc::clone(writers.shared());
        let shared = &shared;
        let readers = Readers::of(shared, false);
        let tail = u32::try_from(writers.nodes.used()).expect("fits u32");
        Terms {
            shared: Arc::clone(shared),
            readers,
            scratch: Scratch::default(),
            ids: Arc::clone(&shared.scratch_ids),
            region: std::cell::Cell::new(Region::Closed),
            tail_base: std::cell::Cell::new(tail),
            backing: Backing::Driver(RefCell::new(writers)),
            level_runs: Default::default(),
            by_this_hand: Default::default(),
        }
    }

    /// An empty scratch arena over the shared arena AS PUBLISHED NOW: reads see that snapshot,
    /// then the scratch; writes go to the scratch, under scratch ids, which no other arena over
    /// these tables but a hand's issues, now or later (`syntax/scratch.rs`). What a pool task builds in
    /// ([`crate::globals::Worker`]). It closes no blocks.
    /// Its tables of nodes and runs are bounded as a region's are ([`Terms::scratch`]).
    pub fn over(shared: &Arc<SharedTerms>) -> Terms {
        Terms {
            shared: Arc::clone(shared),
            readers: Readers::of(shared, false),
            scratch: Scratch::default(),
            ids: Arc::clone(&shared.scratch_ids),
            region: std::cell::Cell::new(Region::Open),
            tail_base: std::cell::Cell::new(SCRATCH),
            backing: Backing::Task,
            level_runs: Default::default(),
            by_this_hand: Default::default(),
        }
    }

    /// The session's shared arena (to open tasks over it, or to hand to another session's
    /// reader).
    pub fn shared(&self) -> &Arc<SharedTerms> {
        &self.shared
    }

    /// While the turn lives, no other hand adds to the final tables, so its holder must wait for no other hand. `None` if there are no hands, or it is this one's turn already.
    pub fn one_turn(&self) -> Option<Turn<'_>> {
        match &self.backing {
            Backing::Hand(rack, pen) if pen.borrow().is_none() => {
                // (most turns are over long before a thread that went to sleep is awake again)
                let soon = (0..TRIES).find_map(|_| {
                    let free = match rack.try_lock() {
                        Err(std::sync::TryLockError::Poisoned(it)) => Some(it.into_inner()),
                        it => it.ok(),
                    };
                    free.or_else(|| {
                        (0..4).find_map(|_| {
                            std::hint::spin_loop();
                            None
                        })
                    })
                });
                let mut rack =
                    soon.unwrap_or_else(|| rack.lock().unwrap_or_else(PoisonError::into_inner));
                pen.replace(rack.take());
                Some(Turn(rack, pen))
            }
            _ => None,
        }
    }

    /// A second arena that adds final terms to the same tables. From here on this one and it take turns. It counts its scratch ids by itself, as another session's arena does.
    pub(crate) fn hand(&mut self) -> Terms {
        let end = self.close_block(&[]).end;
        self.settle();
        (self.by_this_hand).set([self.nodes_written(), self.run_entries()]);
        let writers = match std::mem::replace(&mut self.backing, Backing::Task) {
            Backing::Driver(w) => Arc::new(Mutex::new(Some(Box::new(w.into_inner())))),
            Backing::Hand(w, _) => w,
            Backing::Task => panic!("Terms::hand: of a task's arena"),
        };
        self.backing = Backing::Hand(Arc::clone(&writers), None.into());
        self.readers = Readers::of(&self.shared, true);
        let mut other = Terms::over(&self.shared);
        other.readers = Readers::of(&self.shared, true);
        other.backing = Backing::Hand(writers, None.into());
        other.region.set(Region::Closed);
        other.ids = Arc::default();
        other.tail_base.set(end);
        other
    }

    /// Whether this is a task's scratch arena (not the driver's).
    pub fn is_scratch(&self) -> bool {
        matches!(self.backing, Backing::Task)
    }

    /// Whether the nodes and runs added now go to this arena's scratch: always in a task's arena;
    /// in the driver's, while its region is open.
    #[inline(always)]
    fn adds_to_scratch(&self) -> bool {
        self.region.get() == Region::Open
    }

    /// The driver's writers, for a write or a read of its own tail.
    ///
    /// # Panics
    /// On a scratch arena.
    #[inline(always)]
    fn write<R>(&self, add: impl FnOnce(&mut Writers) -> R) -> R {
        match &self.backing {
            Backing::Driver(w) => add(&mut w.borrow_mut()),
            Backing::Hand(_, pen) => self.write_in_turn(pen, add),
            Backing::Task => panic!("Terms: a driver operation on a task's arena"),
        }
    }

    #[inline(never)]
    fn write_in_turn<R>(&self, pen: &RefCell<Pen>, add: impl FnOnce(&mut Writers) -> R) -> R {
        let _turn = self.one_turn();
        let mut pen = pen.borrow_mut();
        let w = pen.as_mut().expect("this hand's turn");
        let runs = |w: &Writers| w.args.used() + w.fields.used() + w.level_args.used();
        let (had, own) = ([w.nodes.used(), runs(w)], self.by_this_hand.get());
        let (added, all) = (add(w), w.nodes.used());
        (self.by_this_hand).set([own[0] + all - had[0], own[1] + runs(w) - had[1]]);
        w.publish_below(all);
        added
    }

    /// The driver's writers for a READ (`None` on a scratch arena or a hand, whose reads of shared
    /// entries go through its readers).
    fn held(&self) -> Option<std::cell::Ref<'_, Writers>> {
        match &self.backing {
            Backing::Driver(w) => Some(w.borrow()),
            _ => None,
        }
    }

    /// PUBLISH what the driver has settled: every interned entry and run it wrote, and the nodes
    /// below the open segment (an item admitted, or a load's prepared items at
    /// `Globals::begin_checking` — `docs/parallelism.md`, "The session arena"). Readers that take
    /// or refresh a snapshot afterward see it. A no-op on a scratch arena or a hand.
    pub fn settle(&self) {
        if let Backing::Driver(w) = &self.backing {
            let published = self.tail_base.get();
            w.borrow_mut().publish_below(published as usize);
        }
    }

    /// Empty this TASK arena's scratch and re-take its snapshot of the shared arena: afterward
    /// it is the arena [`Terms::over`] would build now (the scratch vectors keep their capacity up
    /// to a bound, the readers their handles — no reference count is written). A worker thread of a
    /// two-phase load checks item after item in ONE such arena (`Checking::worker`;
    /// `docs/parallelism.md`, stage two). Every scratch id this arena issued before the reset names
    /// nothing afterward, here or in any other task's arena.
    pub(crate) fn reset(&mut self) {
        assert!(
            self.is_scratch(),
            "Terms::reset on the driver arena (it would discard published blocks, not scratch)"
        );
        self.readers.refresh();
        self.drop_scratch();
    }

    /// Drop everything in this arena's scratch. Its ids are never issued again.
    fn drop_scratch(&self) {
        // exhaustive, so that a table added to `Scratch` cannot be forgotten here
        let Scratch {
            nodes,
            levels,
            level_ids,
            lits,
            lit_ids,
            names,
            name_ids,
            fields,
            level_args,
            args,
        } = &self.scratch;
        let ids = &self.ids;
        nodes.clear(&ids.nodes);
        levels.clear(&ids.levels);
        level_ids.borrow_mut().clear();
        lits.clear(&ids.lits);
        lit_ids.borrow_mut().clear();
        names.clear(&ids.names);
        name_ids.borrow_mut().clear();
        fields.clear(&ids.fields);
        level_args.clear(&ids.level_args);
        args.clear(&ids.args);
    }

    /// Open the DRIVER's scratch region: until the guard is dropped, the nodes and runs this arena
    /// adds go into the region, under scratch handles. Dropping the guard drops the region WHOLE; a
    /// handle made in it names nothing from then on in this arena, and every use of one here is
    /// refused in words. To keep part of it, [`ScratchRegion::seal`] the region and add copies. Names,
    /// levels and literals are interned by value in the final tables as always.
    ///
    /// This is how a caller gives memory back: build what may be dropped in a region. What is
    /// added with no region open is final, and no public call takes it back. Each of the region's
    /// four tables holds as many entries as the final table of its kind has room for; past that, the
    /// arena's refusal ([`ArenaFull::Table`]).
    ///
    /// # Panics
    /// On a task's arena (all it adds is scratch already), or if the region is open or sealed.
    pub fn scratch(&self) -> ScratchRegion<'_> {
        assert!(
            !self.is_scratch() && self.region.get() == Region::Closed,
            "Terms::scratch: {}",
            if self.is_scratch() {
                "this is a task's arena, where everything added is scratch already"
            } else {
                "this arena's scratch region is open already, and there is one: drop the first \
                 guard before opening it again (if that guard was leaked, any call that takes the \
                 `Globals` exclusively drops the region)"
            }
        );
        self.region.set(Region::Open);
        ScratchRegion { ts: self }
    }

    /// [`Terms::scratch`], unless a caller further out has the region.
    pub fn scratch_unless_open(&self) -> Option<ScratchRegion<'_>> {
        (!self.is_scratch() && self.region.get() == Region::Closed).then(|| self.scratch())
    }

    /// What ends a [`ScratchRegion`]: the region dropped whole, and closed.
    pub(crate) fn close_region(&self) {
        self.drop_scratch();
        self.region.set(Region::Closed);
    }

    /// Whether nothing has been interned in this arena's scratch.
    #[cfg(test)]
    pub(crate) fn scratch_is_empty(&self) -> bool {
        let s = &self.scratch;
        // (`level_ids` is not asked: it also remembers SHARED levels the task only looked up, and
        // everything it minted is in `levels`)
        s.nodes.is_empty()
            && s.levels.is_empty()
            && s.lits.is_empty()
            && s.lit_ids.borrow().is_empty()
            && s.names.is_empty()
            && s.name_ids.borrow().is_empty()
            && s.fields.is_empty()
            && s.level_args.is_empty()
            && s.args.is_empty()
    }

    /// Where the numbering of what is added NOW stands: with no scratch in use, the number of final
    /// nodes; otherwise the next scratch id. Of the handles of that kind, every one this arena has
    /// issued or can see is below it, and every one it issues until the kind changes (a region is
    /// opened, sealed or dropped) is at or above it. It is a place in a numbering, not a count: to count
    /// what was added, take the difference of two [`Terms::nodes_written`]; to index a table by what
    /// was added, [`Terms::written_index`].
    ///
    /// # Panics
    /// With the arena's resource-limit payload if the session's scratch ids are spent (an arena that
    /// has drawn none yet draws its first to answer).
    #[inline]
    pub fn len(&self) -> usize {
        if self.adds_to_scratch() {
            issued((self.scratch.nodes).next_id(&self.ids.nodes)) as usize
        } else {
            self.final_len()
        }
    }

    /// How many nodes lie in the table that what is added NOW goes to; a hand leaves out the other hands'. For the difference of two
    /// readings with nothing opened, sealed or dropped between them, which is the number of nodes this
    /// arena added meanwhile, whatever other arenas over the session did. (A difference of
    /// [`Terms::len`] is not: a scratch numbering jumps over the ids that other arenas drew. What is
    /// charged as steps must be the same on every schedule.)
    pub fn nodes_written(&self) -> usize {
        if self.adds_to_scratch() {
            self.scratch.nodes.len()
        } else if let Backing::Hand(..) = self.backing {
            self.by_this_hand.get()[0]
        } else {
            self.final_len()
        }
    }

    /// The scratch term `t` as a DENSE index: it was the `k`-th node added to this arena's scratch since
    /// that was last empty, counting from 0. `None` for a final handle, and for a scratch handle this
    /// arena does not hold now. (For a table with an entry per node written. The handles' own numbers
    /// have gaps wherever another arena drew between two of this one's extents.)
    pub fn written_index(&self, t: TmId) -> Option<usize> {
        self.scratch.nodes.row(t.0)
    }

    /// Number of entries in the three run tables that what is added now goes to: constructors'
    /// arguments and cubical operations' operands, records' fields, level arguments. (For the
    /// difference of two readings with nothing opened or dropped between them, as [`Terms::nodes_written`].)
    pub(crate) fn run_entries(&self) -> usize {
        if self.adds_to_scratch() {
            let s = &self.scratch;
            s.args.len() + s.fields.len() + s.level_args.len()
        } else if let Backing::Hand(..) = self.backing {
            self.by_this_hand.get()[1]
        } else {
            self.args_len() + self.fields_len() + self.level_args_len()
        }
    }

    /// How many FINAL nodes, field entries, level-argument entries and argument entries this arena
    /// sees (to tell whether something was left behind in the session's tables).
    pub fn final_lengths(&self) -> [usize; 4] {
        [
            self.final_len(),
            self.fields_len(),
            self.level_args_len(),
            self.args_len(),
        ]
    }

    /// How many FINAL nodes this arena sees: the driver everything it has written, a task its snapshot.
    #[inline]
    fn final_len(&self) -> usize {
        match &self.backing {
            Backing::Driver(w) => w.borrow().nodes.used(),
            _ => self.readers.nodes.now(),
        }
    }

    /// The handle of the `k`-th final node.
    #[cfg(test)]
    pub(crate) fn nth(&self, k: u32) -> TmId {
        assert!((k as usize) < self.final_len());
        TmId(k)
    }

    /// How many FINAL levels, literals, names, and entries of the three run tables this arena sees.
    fn levels_len(&self) -> usize {
        match &self.backing {
            Backing::Driver(w) => w.borrow().levels.used(),
            _ => self.readers.levels.now(),
        }
    }

    pub(crate) fn lits_len(&self) -> usize {
        match &self.backing {
            Backing::Driver(w) => w.borrow().lits.used(),
            _ => self.readers.lits.now(),
        }
    }

    fn names_len(&self) -> usize {
        match &self.backing {
            Backing::Driver(w) => w.borrow().names.used(),
            _ => self.readers.names.now(),
        }
    }

    fn fields_len(&self) -> usize {
        match &self.backing {
            Backing::Driver(w) => w.borrow().fields.used(),
            _ => self.readers.fields.now(),
        }
    }

    fn level_args_len(&self) -> usize {
        match &self.backing {
            Backing::Driver(w) => w.borrow().level_args.used(),
            _ => self.readers.level_args.now(),
        }
    }

    fn args_len(&self) -> usize {
        match &self.backing {
            Backing::Driver(w) => w.borrow().args.used(),
            _ => self.readers.args.now(),
        }
    }

    /// The node behind a handle.
    ///
    /// # Panics
    /// In words, if the handle names nothing here: a final handle this arena cannot see (past what
    /// the driver has written, or past a task's snapshot), or a scratch handle that is not of this
    /// arena's scratch as it stands (its region was dropped, or it is another arena's).
    // (every read is inlined: a node is 20 bytes, which a call returns through a slot on its caller's
    // stack. With no read a call the compiler can load just the fields the caller uses)
    #[inline(always)]
    pub fn get(&self, id: TmId) -> Tm {
        if id.0 < SCRATCH {
            let k = id.0 as usize;
            match &self.backing {
                Backing::Driver(w) => written(&w.borrow().nodes, k, "term"),
                _ => seen(&self.readers.nodes, k, "term"),
            }
        } else {
            match self.scratch.nodes.get(id.0) {
                Some(t) => t,
                None => no_such_scratch("term", id.0),
            }
        }
    }

    /// Whether a run or a node made now may name `t`, in an arena that sees `finals` final nodes: a
    /// scratch one whatever this arena holds, a final one final nodes only.
    #[inline]
    fn run_entry_ok(&self, t: TmId, scratch: bool, finals: u32) -> bool {
        t.0 < finals || (scratch && t.0 >= SCRATCH && self.scratch.nodes.row(t.0).is_some())
    }

    /// Appends a node and returns its handle.
    ///
    /// # Panics
    /// If the node mentions a `TmId`, `LevelId`, `LitId`, `Name`, `Fields`, `Args` or `LevelArgs` this
    /// arena has not issued. What a run names was tested when the run was made. A node is therefore
    /// built naming only older nodes, and no cycle can be built. This is an API-misuse check on the
    /// caller (an elaborator or parser building terms bottom-up satisfies it automatically), not a
    /// typing rule.
    ///
    /// Sharing is visible to a cache's hashes (`antt_text::digest::hash_term` writes a node reached twice as
    /// a back-reference): a producer should make the node sharing within one item's term a
    /// function of that item's source alone — reusing a handle at two occurrences is fine when
    /// the source dictates it, not when it depends on what else was elaborated — or accept that
    /// the item's digest, and its dependents' cached verdicts, move when the sharing does.
    /// Handles read back from two installed items can share nodes too.
    pub fn add(&self, t: Tm) -> TmId {
        let scratch = self.adds_to_scratch();
        // (a final node names final things only. A scratch node names whatever this arena holds, all
        // of it issued before the node is)
        let finals = self.final_len() as u32;
        let tm_ok = |id: TmId| self.run_entry_ok(id, scratch, finals);
        let runs = (
            |it| self.args_ok(it, scratch),
            |it| self.fields_ok(it, scratch),
        );
        let ok = self.is_well_made(t, scratch, tm_ok, runs);
        assert!(
            ok,
            "Terms::add: {t:?} refers to a handle that names nothing in this arena{}, or its run has \
             not the length this form takes",
            if scratch {
                " (one it has not issued, another arena's, or one of a scratch region that has been dropped)"
            } else {
                ", or to a scratch handle, which a final node cannot name (copy what it names first)"
            }
        );
        if scratch {
            let (want, cap) = (self.scratch.nodes.len() + 1, &self.shared.cap);
            scratch_room(want, ArenaTable::Nodes, cap.nodes, cap);
            return TmId(issued(self.scratch.nodes.push(t, &self.ids.nodes)));
        }
        let at = pushed(
            self.write(|w| w.nodes.push(t)),
            ArenaTable::Nodes,
            &self.shared.cap,
        );
        assert!(
            at >= finals,
            "Terms::add: a KERNEL BUG, please report it with this message"
        );
        TmId(at)
    }

    /// Whether all its handles name something, and its run has the length that its form takes.
    #[inline(always)]
    fn is_well_made(
        &self,
        t: Tm,
        scratch: bool,
        tm_ok: impl Fn(TmId) -> bool,
        (args_ok, fields_ok): (impl Fn(Args) -> bool, impl Fn(Fields) -> bool),
    ) -> bool {
        match t {
            Tm::Var(_) | Tm::Meta(_) => true,
            Tm::Def(_, args) => self.level_args_ok(args, scratch),
            Tm::Let(x, a, t, u) => self.name_ok(x) && tm_ok(a) && tm_ok(t) && tm_ok(u),
            Tm::The(a, t) => tm_ok(a) && tm_ok(t),
            Tm::Type(l) => self.level_ok(l),
            Tm::Pi(x, a, b) => self.name_ok(x) && tm_ok(a) && tm_ok(b),
            Tm::Lam(x, b) => self.name_ok(x) && tm_ok(b),
            Tm::App(f, u) => tm_ok(f) && tm_ok(u),
            Tm::RecTy(fs) | Tm::Rec(fs) => fields_ok(fs),
            Tm::Proj(t, f) => tm_ok(t) && self.name_ok(f),
            Tm::DataTy(_, ls) | Tm::Elim(_, ls) | Tm::RecordTy(_, ls) | Tm::PathCon(_, ls) => {
                self.level_args_ok(ls, scratch)
            }
            Tm::Con(_, args) => args_ok(args),
            Tm::IType | Tm::I0 | Tm::I1 | Tm::CofType | Tm::CofTop | Tm::CofBot | Tm::Prf => true,
            Tm::CofSym(_) => true,
            Tm::Lit(l) => self.lit_ok(l),
            Tm::CofEq(a, b) | Tm::CofAnd(a, b) | Tm::CofOr(a, b) | Tm::LamP(a, b) => {
                tm_ok(a) && tm_ok(b)
            }
            Tm::PrfType(a) | Tm::InS(a) | Tm::OutS(a) => tm_ok(a),
            Tm::Bind(x, a) | Tm::Ext(x, a) | Tm::ExtLam(x, a) | Tm::ILam(x, a) | Tm::CLam(x, a) => {
                self.name_ok(x) && tm_ok(a)
            }
            Tm::ExtBody(a, b) => tm_ok(a) && tm_ok(b),
            Tm::SubTy(a, b, c) => tm_ok(a) && tm_ok(b) && tm_ok(c),
            Tm::Coe(a, b, c, d) | Tm::FCoe(a, b, c, d) => {
                tm_ok(a) && tm_ok(b) && tm_ok(c) && tm_ok(d)
            }
            // an extension application's run is e, then n ≥ 1 dimensions
            Tm::ExtApp(r) => args_ok(r) && r.len >= 2,
            // a tcoe's run is r, s, line, t, then the index tuple
            Tm::TCoe(r) => args_ok(r) && r.len >= 4,
            Tm::Spec(r) => args_ok(r) && r.len >= 1,
            // a system's run is (φ, t) pairs; an hcom's is r, s, A, cap then (φ, tube) pairs
            Tm::Sys(r) => args_ok(r) && r.len % 2 == 0,
            Tm::HCom(r) => args_ok(r) && r.len >= 4 && r.len % 2 == 0,
            // a box's run is r, s, A, a then (φ, bind, u) triples; a cap's r, s, A, t then
            // (φ, bind) pairs; a vin's is r, A, B, e, u, v; a vproj's r, A, B, e, t
            Tm::Box(r) => args_ok(r) && r.len >= 4 && (r.len - 4).is_multiple_of(3),
            Tm::VIn(r) => args_ok(r) && r.len == 6,
            Tm::VProj(r) => args_ok(r) && r.len == 5,
            Tm::Cap(r) => args_ok(r) && r.len >= 4 && r.len % 2 == 0,
            Tm::V(a, b, c, d) => tm_ok(a) && tm_ok(b) && tm_ok(c) && tm_ok(d),
        }
    }

    /// [`Terms::add`], into a draft.
    ///
    /// # Panics
    /// Where that would, on a scratch handle, and if the draft is another arena's or this is a task's arena. So do the next two.
    pub fn draft(&self, to: &mut Draft, t: Tm) -> TmId {
        let held = self.in_draft(to);
        let drafted = |start: u32, len: u32, of: usize| {
            (start.checked_sub(DRAFT)).is_some_and(|k| k as usize + len as usize <= of)
        };
        let runs = (
            |it: Args| match it.is_scratch() {
                true => drafted(it.start, it.len, to.args.len()),
                false => self.args_ok(it, false),
            },
            |it: Fields| match it.is_scratch() {
                true => drafted(it.start, it.len, to.fields.len()),
                false => self.fields_ok(it, false),
            },
        );
        assert!(self.is_well_made(t, false, held, runs), "{DRAFTED}");
        to.nodes.push(t);
        TmId(Draft::handle(to.nodes.len() - 1))
    }

    pub fn draft_args(&self, to: &mut Draft, ts: &[TmId]) -> Args {
        assert!(ts.iter().copied().all(self.in_draft(to)), "{DRAFTED}");
        let (start, len) = (Draft::handle(to.args.len()), ts.len() as u32);
        to.args.extend(ts);
        Args { start, len }
    }

    pub fn draft_fields(&self, to: &mut Draft, fs: &[(Name, TmId)]) -> Fields {
        let held = self.in_draft(to);
        assert!(
            fs.iter().all(|&(f, t)| self.name_ok(f) && held(t)),
            "{DRAFTED}"
        );
        let (start, len) = (Draft::handle(to.fields.len()), fs.len() as u32);
        to.fields.extend(fs);
        Fields { start, len }
    }

    fn in_draft(&self, it: &mut Draft) -> impl Fn(TmId) -> bool + use<'_> {
        assert!(self.owns(it), "{DRAFTED}");
        let end = Draft::handle(it.nodes.len());
        let is_final = |t: TmId| self.has(t.0 as usize + 1, |w| &w.nodes, |r| &r.nodes);
        move |t| (DRAFT..end).contains(&t.0) || is_final(t)
    }

    /// Whether this arena sees `n` entries of a final table. A hand looks at what others have published only if it must.
    #[inline(always)]
    fn has<T: Copy>(
        &self,
        n: usize,
        written: impl FnOnce(&Writers) -> &Writer<T>,
        read: impl FnOnce(&Readers) -> &Reader<T>,
    ) -> bool {
        match &self.backing {
            Backing::Driver(w) => n <= written(&w.borrow()).used(),
            _ => read(&self.readers).covers(n),
        }
    }

    fn owns(&self, it: &mut Draft) -> bool {
        let of = it.of.get_or_insert_with(|| Arc::clone(&self.shared));
        Arc::ptr_eq(of, &self.shared) && !self.is_scratch()
    }

    /// All of it becomes final, in one turn, and it is empty again.
    ///
    /// # Panics
    /// If the draft is another arena's, or a scratch region is open. A full arena unwinds with its limit, and takes nothing.
    pub fn write_draft(&self, it: &mut Draft) -> Written {
        assert!(!self.adds_to_scratch() && self.owns(it), "{DRAFTED}");
        self.write(|w| {
            let at = Written([w.nodes.used(), w.args.used(), w.fields.used()].map(|n| n as u32));
            it.args.iter_mut().for_each(|t| *t = at.tm(*t));
            it.fields.iter_mut().for_each(|f| f.1 = at.tm(f.1));
            let runs = (|r| at.args(r), |r| at.fields(r), |r| r);
            (it.nodes.iter_mut()).for_each(|t| *t = with_its_parts(*t, &|t| at.tm(t), runs));
            let written = [
                (w.args.extend_from_slice(&it.args), ArenaTable::Args),
                (w.fields.extend_from_slice(&it.fields), ArenaTable::Fields),
                (w.nodes.extend_from_slice(&it.nodes), ArenaTable::Nodes),
            ];
            it.clear();
            if written.iter().any(|it| it.0.is_err()) {
                w.nodes.truncate(at.0[0] as usize);
                w.args.truncate(at.0[1] as usize);
                w.fields.truncate(at.0[2] as usize);
            }
            (written.into_iter()).for_each(|(it, table)| _ = pushed(it, table, &self.shared.cap));
            at
        })
    }

    fn name_ok(&self, x: Name) -> bool {
        if x.0 < SCRATCH {
            self.has(x.0 as usize + 1, |w| &w.names, |r| &r.names)
        } else {
            self.scratch.names.row(x.0).is_some()
        }
    }

    fn level_ok(&self, l: LevelId) -> bool {
        if l.0 < SCRATCH {
            self.has(l.0 as usize + 1, |w| &w.levels, |r| &r.levels)
        } else {
            self.scratch.levels.row(l.0).is_some()
        }
    }

    fn lit_ok(&self, l: LitId) -> bool {
        if l.0 < SCRATCH {
            self.has(l.0 as usize + 1, |w| &w.lits, |r| &r.lits)
        } else {
            self.scratch.lits.row(l.0).is_some()
        }
    }

    /// Whether the run `ls` lies within a table this arena holds, for a node that goes to the scratch
    /// (`scratch`) or to the final tables, whose nodes name final runs only.
    fn level_args_ok(&self, ls: LevelArgs, scratch: bool) -> bool {
        if ls.start < SCRATCH {
            let end = ls.start as usize + ls.len();
            self.has(end, |w| &w.level_args, |r| &r.level_args)
        } else {
            scratch && self.scratch.level_args.holds_run(ls.start, ls.len)
        }
    }

    /// The same for an argument run. (What a run names was tested when the run was made, and is older
    /// than any node that comes to name the run: nothing is cut from under a run that stays.)
    fn args_ok(&self, a: Args, scratch: bool) -> bool {
        if a.start < SCRATCH {
            self.has(a.start as usize + a.len(), |w| &w.args, |r| &r.args)
        } else {
            scratch && self.scratch.args.holds_run(a.start, a.len)
        }
    }

    /// The same for a field run.
    fn fields_ok(&self, fs: Fields, scratch: bool) -> bool {
        if fs.start < SCRATCH {
            self.has(fs.start as usize + fs.len(), |w| &w.fields, |r| &r.fields)
        } else {
            scratch && self.scratch.fields.holds_run(fs.start, fs.len)
        }
    }

    // ------------------------------------------------------------------ shared payloads

    /// The atoms of the SHARED level `id`, as a task or a hand reads them. (The driver reads its value mirror.)
    fn shared_atoms(&self, id: LevelId) -> &[u64] {
        payload(
            &self.readers.level_atoms,
            self.readers.levels.get(id.0 as usize),
        )
    }

    /// The same of a shared literal: its extension and its bytes.
    fn shared_lit(&self, id: LitId) -> (crate::native::ExtIx, &[u8]) {
        let r = self.readers.lits.get(id.0 as usize);
        let bytes = (self.readers.lit_bytes).slice(r.off, r.off + r.len as usize);
        (r.ext, bytes)
    }

    /// The same of a shared name: its bytes.
    fn shared_bytes(&self, n: Name) -> &[u8] {
        payload(
            &self.readers.name_bytes,
            self.readers.names.get(n.0 as usize),
        )
    }

    /// The shared name `n` as a string: the driver's from its value mirror (a clone of the
    /// `Arc`), a task's built from the payload bytes.
    fn shared_name(&self, n: Name) -> Arc<str> {
        match self.held() {
            Some(w) => w.name_values[n.0 as usize].clone(),
            None => (std::str::from_utf8(self.shared_bytes(n)).expect("a published name is UTF-8"))
                .into(),
        }
    }

    /// Whether the shared name `n` spells `s` — compared in place, nothing built.
    fn shared_name_is(&self, n: Name, s: &str) -> bool {
        match self.held() {
            Some(w) => *w.name_values[n.0 as usize] == *s,
            None => self.shared_bytes(n) == s.as_bytes(),
        }
    }

    /// Whether the shared literal `id` is `l` — compared in place.
    fn shared_lit_is(&self, id: LitId, l: &Lit) -> bool {
        match self.held() {
            Some(w) => w.lit_values[id.0 as usize] == *l,
            None => self.shared_lit(id) == (l.ext, &*l.bytes),
        }
    }

    /// Interns a level expression (already in normal form — see [`Level`]); equal levels get
    /// equal `LevelId`s — a level the shared arena already holds (as this arena sees it) keeps
    /// its shared id.
    pub fn level(&self, l: Level) -> LevelId {
        // a level this arena has been asked for before: its own map answers (the driver's in its
        // writers, a task's in its scratch)
        let known = match &self.backing {
            Backing::Driver(w) => w.borrow().level_ids.get(&l).copied(),
            _ => self.scratch.level_ids.borrow().get(&l).copied(),
        };
        if let Some(id) = known {
            assert!(
                self.with_level(id, |held| *held == l),
                "Terms::level: this arena remembers {l:?} as {id:?}, which no longer denotes it: \
                 a bug in the term arena (a task's snapshot or scratch changed without \
                 Terms::reset, or the driver's tables lost a level)"
            );
            return id;
        }
        let h = hash_of(&l);
        let atoms = level_atoms(&l);
        // Here as in `lit` and `name` the index is asked among the ids that this arena SEES: one beyond those is another writer's, which this
        // arena could never have been handed (`docs/parallelism.md`, "interning"). The driver's map holds every level that its
        // tables do, so it has nothing to ask.
        let is_it = |id| self.shared_atoms(LevelId(id)) == &*atoms;
        if self.held().is_none()
            && let Some(id) = (self.shared.level_ix).find(h, self.levels_len() as u32, is_it)
        {
            self.scratch.level_ids.borrow_mut().insert(l, LevelId(id));
            return LevelId(id);
        }
        match &self.backing {
            Backing::Driver(_) | Backing::Hand(..) => self.write(|w| {
                // (another hand may have come first)
                if let Some(&id) = w.level_ids.get(&l) {
                    return id;
                }
                // (before any push: see `indexed`)
                indexed(w.level_ix.make_room());
                let off = pushed(
                    w.level_atoms.extend_from_slice(&atoms),
                    ArenaTable::LevelAtoms,
                    &self.shared.cap,
                );
                let id = pushed(
                    w.levels.push(Span32 {
                        off,
                        len: atoms.len() as u32,
                    }),
                    ArenaTable::Levels,
                    &self.shared.cap,
                );
                assert_eq!(w.level_values.len(), id as usize);
                w.level_values.push(l.clone());
                indexed(w.level_ix.insert(h, id));
                w.level_ids.insert(l, LevelId(id));
                LevelId(id)
            }),
            Backing::Task => {
                let ids = &self.ids.levels;
                let id = LevelId(issued(self.scratch.levels.push(l.clone(), ids)));
                self.scratch.level_ids.borrow_mut().insert(l, id);
                id
            }
        }
    }

    /// Read the level behind `id`. `f` must not intern into this arena (`level`, `name`, `add` …):
    /// the level is borrowed in place while it runs — the driver's from its value mirror (the
    /// writers borrowed), a task's own from its scratch; only a task's SHARED level is decoded
    /// from its atoms into a local first.
    #[inline]
    pub fn with_level<R>(&self, id: LevelId, f: impl FnOnce(&Level) -> R) -> R {
        if id.0 >= SCRATCH {
            return (self.scratch.levels.with(id.0, f))
                .unwrap_or_else(|| no_such_scratch("level", id.0));
        }
        match &self.backing {
            Backing::Driver(w) => {
                let w = w.borrow();
                match w.level_values.get(id.0 as usize) {
                    Some(l) => f(l),
                    None => no_such_final("level", id.0, w.level_values.len()),
                }
            }
            _ => {
                if !self.readers.levels.covers(id.0 as usize + 1) {
                    no_such_final("level", id.0, self.readers.levels.len())
                }
                f(&level_of_atoms(self.shared_atoms(id)))
            }
        }
    }

    /// The level behind `id`, copied out.
    pub fn get_level(&self, id: LevelId) -> Level {
        self.with_level(id, Level::clone)
    }

    /// Interns a literal (its bytes already canonical — the extension's encoder made them);
    /// equal literals get equal `LitId`s — one the shared arena already holds gets its shared id.
    /// Also says whether this call added it (a fact about this arena's history, which a shared
    /// arena makes other tasks' business).
    pub fn lit(&self, l: Lit) -> (LitId, bool) {
        let h = lit_hash(&l);
        let (is_it, in_turn) = (
            |id| self.shared_lit_is(LitId(id), &l),
            self.held().is_none(),
        );
        let find = || (self.shared.lit_ix).find(h, self.lits_len() as u32, is_it);
        if let Some(id) = find() {
            return (LitId(id), false);
        }
        match &self.backing {
            Backing::Driver(_) | Backing::Hand(..) => self.write(|w| {
                if let Some(id) = in_turn.then(find).flatten() {
                    return (LitId(id), false);
                }
                // (before any push: see `indexed`)
                indexed(w.lit_ix.make_room());
                let len = u32::try_from(l.bytes.len()).unwrap_or_else(|_| arena_full());
                let off = place(
                    w.lit_bytes.extend_from_slice(&l.bytes),
                    ArenaTable::LiteralBytes,
                    &self.shared.cap,
                );
                let id = pushed(
                    w.lits.push(LitRef {
                        ext: l.ext,
                        len,
                        off,
                    }),
                    ArenaTable::Literals,
                    &self.shared.cap,
                );
                assert_eq!(w.lit_values.len(), id as usize);
                w.lit_values.push(l.clone());
                indexed(w.lit_ix.insert(h, id));
                (LitId(id), true)
            }),
            Backing::Task => {
                if let Some(&id) = self.scratch.lit_ids.borrow().get(&l) {
                    return (id, false);
                }
                let ids = &self.ids.lits;
                let id = LitId(issued(self.scratch.lits.push(l.clone(), ids)));
                self.scratch.lit_ids.borrow_mut().insert(l, id);
                (id, true)
            }
        }
    }

    /// Read the literal behind `id`. `f` must not intern into this arena (borrowed in place as
    /// [`Terms::with_level`] borrows a level).
    pub fn with_lit<R>(&self, id: LitId, f: impl FnOnce(&Lit) -> R) -> R {
        if id.0 >= SCRATCH {
            return (self.scratch.lits.with(id.0, f))
                .unwrap_or_else(|| no_such_scratch("literal", id.0));
        }
        match &self.backing {
            Backing::Driver(w) => {
                let w = w.borrow();
                match w.lit_values.get(id.0 as usize) {
                    Some(l) => f(l),
                    None => no_such_final("literal", id.0, w.lit_values.len()),
                }
            }
            _ => {
                if !self.readers.lits.covers(id.0 as usize + 1) {
                    no_such_final("literal", id.0, self.readers.lits.len())
                }
                let (ext, bytes) = self.shared_lit(id);
                let bytes = bytes.into();
                f(&Lit { ext, bytes })
            }
        }
    }

    /// The literal behind `id`, its payload shared not copied.
    pub fn get_lit(&self, id: LitId) -> Lit {
        self.with_lit(id, Lit::clone)
    }

    /// Interns an identifier; equal strings get equal `Name`s — a name the shared arena already
    /// holds gets its shared id.
    pub fn name(&self, s: &str) -> Name {
        let h = hash_of(s);
        let (is_it, in_turn) = (|id| self.shared_name_is(Name(id), s), self.held().is_none());
        let find = || (self.shared.name_ix).find(h, self.names_len() as u32, is_it);
        if let Some(id) = find() {
            return Name(id);
        }
        match &self.backing {
            Backing::Driver(_) | Backing::Hand(..) => self.write(|w| {
                if let Some(id) = in_turn.then(find).flatten() {
                    return Name(id);
                }
                // (before any push: see `indexed`)
                indexed(w.name_ix.make_room());
                let off = pushed(
                    w.name_bytes.extend_from_slice(s.as_bytes()),
                    ArenaTable::NameBytes,
                    &self.shared.cap,
                );
                let id = pushed(
                    w.names.push(Span32 {
                        off,
                        len: s.len() as u32,
                    }),
                    ArenaTable::Names,
                    &self.shared.cap,
                );
                assert_eq!(w.name_values.len(), id as usize);
                w.name_values.push(s.into());
                indexed(w.name_ix.insert(h, id));
                Name(id)
            }),
            Backing::Task => {
                if let Some(&n) = self.scratch.name_ids.borrow().get(s) {
                    return n;
                }
                let s: Arc<str> = s.into();
                let ids = &self.ids.names;
                let n = Name(issued(self.scratch.names.push(s.clone(), ids)));
                self.scratch.name_ids.borrow_mut().insert(s, n);
                n
            }
        }
    }

    pub fn name_str(&self, n: Name) -> Arc<str> {
        if n.0 >= SCRATCH {
            return (self.scratch.names.with(n.0, Arc::clone))
                .unwrap_or_else(|| no_such_scratch("name", n.0));
        }
        if n.0 as usize >= self.names_len() {
            no_such_final("name", n.0, self.names_len())
        }
        self.shared_name(n)
    }

    /// Interns a field list (a record telescope or a literal's fields). Every `TmId` in it must
    /// already exist, as for [`Terms::add`].
    pub fn fields(&self, fs: &[(Name, TmId)]) -> Fields {
        let (scratch, finals) = (self.adds_to_scratch(), self.final_len() as u32);
        assert!(
            (fs.iter()).all(|&(f, t)| self.name_ok(f) && self.run_entry_ok(t, scratch, finals)),
            "Terms::fields: a field refers to a handle that names nothing in this arena (or, in a \
             final run, to a scratch handle)"
        );
        let start = if scratch {
            let (want, cap) = (self.scratch.fields.len() + fs.len(), &self.shared.cap);
            scratch_room(want, ArenaTable::Fields, cap.runs, cap);
            issued((self.scratch.fields).extend(fs, &self.ids.fields))
        } else {
            pushed(
                self.write(|w| w.fields.extend_from_slice(fs)),
                ArenaTable::Fields,
                &self.shared.cap,
            )
        };
        Fields {
            start,
            len: fs.len() as u32,
        }
    }

    /// The `i`-th `(name, term)` of a field list. (A run lies wholly in the final table or wholly
    /// in the scratch — each is interned by one append to one table — so its start decides.)
    #[inline]
    pub fn field(&self, fs: Fields, i: usize) -> (Name, TmId) {
        assert!(i < fs.len());
        if fs.start >= SCRATCH {
            return (self.scratch.fields.get(fs.start + i as u32))
                .unwrap_or_else(|| no_such_scratch("field list", fs.start));
        }
        let k = fs.start as usize + i;
        match &self.backing {
            Backing::Driver(w) => written(&w.borrow().fields, k, "field"),
            _ => seen(&self.readers.fields, k, "field"),
        }
    }

    /// Interns a level-argument list `{ℓ̄}`.
    pub fn level_args(&self, ls: &[LevelId]) -> LevelArgs {
        assert!(
            ls.iter().all(|&l| self.level_ok(l)),
            "Terms::level_args: a level this arena has not issued"
        );
        let start = if self.adds_to_scratch() {
            let (want, cap) = (self.scratch.level_args.len() + ls.len(), &self.shared.cap);
            scratch_room(want, ArenaTable::LevelArgs, cap.runs, cap);
            issued((self.scratch.level_args).extend(ls, &self.ids.level_args))
        } else {
            // (only the driver comes here, and it holds no scratch level: `level_ok` has refused one)
            pushed(
                self.write(|w| w.level_args.extend_from_slice(ls)),
                ArenaTable::LevelArgs,
                &self.shared.cap,
            )
        };
        LevelArgs {
            start,
            len: ls.len() as u32,
        }
    }

    /// [`Terms::level_args`], which outside a scratch region gives the run again that it gave for the same levels.
    pub fn level_args_once(&self, ls: &[LevelId]) -> LevelArgs {
        if self.adds_to_scratch() {
            return self.level_args(ls);
        }
        if let Some(run) = self.level_runs.borrow().get(ls) {
            return *run;
        }
        let run = self.level_args(ls);
        self.level_runs.borrow_mut().insert(ls.into(), run);
        run
    }

    /// The id of the `i`-th level of a level-argument list.
    #[inline]
    pub fn level_arg_id(&self, ls: LevelArgs, i: usize) -> LevelId {
        assert!(i < ls.len());
        if ls.start >= SCRATCH {
            return (self.scratch.level_args.get(ls.start + i as u32))
                .unwrap_or_else(|| no_such_scratch("level-argument list", ls.start));
        }
        let k = ls.start as usize + i;
        match &self.backing {
            Backing::Driver(w) => written(&w.borrow().level_args, k, "level argument"),
            _ => seen(&self.readers.level_args, k, "level argument"),
        }
    }

    /// The `i`-th level of a level-argument list, copied out (`with_level(level_arg_id(…))`
    /// borrows a scratch one instead).
    pub fn level_arg(&self, ls: LevelArgs, i: usize) -> Level {
        self.get_level(self.level_arg_id(ls, i))
    }

    /// Interns an argument list (a constructor's fields). Every `TmId` must already exist.
    pub fn args(&self, ts: &[TmId]) -> Args {
        let (scratch, finals) = (self.adds_to_scratch(), self.final_len() as u32);
        assert!(
            ts.iter().all(|&t| self.run_entry_ok(t, scratch, finals)),
            "Terms::args: an argument refers to a handle that names nothing in this arena (or, in a \
             final run, to a scratch handle)"
        );
        let start = if scratch {
            let (want, cap) = (self.scratch.args.len() + ts.len(), &self.shared.cap);
            scratch_room(want, ArenaTable::Args, cap.runs, cap);
            issued((self.scratch.args).extend(ts, &self.ids.args))
        } else {
            pushed(
                self.write(|w| w.args.extend_from_slice(ts)),
                ArenaTable::Args,
                &self.shared.cap,
            )
        };
        Args {
            start,
            len: ts.len() as u32,
        }
    }

    /// The whole argument list.
    pub fn arg_vec(&self, a: Args) -> Vec<TmId> {
        if a.start >= SCRATCH {
            return (self.scratch.args.run(a.start, a.len))
                .unwrap_or_else(|| no_such_scratch("argument list", a.start));
        }
        let (lo, hi) = (a.start as usize, a.start as usize + a.len());
        if hi > self.args_len() {
            no_such_final("argument", hi as u32 - 1, self.args_len())
        }
        match &self.backing {
            Backing::Driver(w) => w.borrow().args.slice(lo, hi).to_vec(),
            _ => self.readers.args.slice(lo, hi).to_vec(),
        }
    }

    /// The `i`-th term of an argument list.
    #[inline]
    pub fn arg(&self, a: Args, i: usize) -> TmId {
        assert!(i < a.len());
        if a.start >= SCRATCH {
            return (self.scratch.args.get(a.start + i as u32))
                .unwrap_or_else(|| no_such_scratch("argument list", a.start));
        }
        let k = a.start as usize + i;
        match &self.backing {
            Backing::Driver(w) => written(&w.borrow().args, k, "argument"),
            _ => seen(&self.readers.args, k, "argument"),
        }
    }

    /// `PathP (x. A) a₀ a₁` — the unary extension type `Ext (x). A [x=0 ↦ a₀ | x=1 ↦ a₁]`
    /// (`docs/kernel/extension-types.md` §6). `body` is scoped under the binder `x`; `a0`, `a1` are
    /// scoped OUTSIDE it (as the endpoints of a path type are written) and are weakened under it.
    ///
    /// # Panics
    /// As [`Terms::shift`], if an endpoint holds the index `u32::MAX`.
    pub fn pathp(&self, x: Name, body: TmId, a0: TmId, a1: TmId) -> TmId {
        let bdry = self.path_boundary(a0, a1);
        let body = self.add(Tm::ExtBody(body, bdry));
        self.add(Tm::Ext(x, body))
    }

    /// `p @ r` — the unary extension application.
    pub fn papp(&self, p: TmId, r: TmId) -> TmId {
        self.add(Tm::ExtApp(self.args(&[p, r])))
    }

    /// `[x=0 ↦ a₀↑ | x=1 ↦ a₁↑]` under one binder `x` (index 0), the endpoints weakened under it.
    fn path_boundary(&self, a0: TmId, a1: TmId) -> TmId {
        let (a0, a1) = (self.shift(a0, 0, 1), self.shift(a1, 0, 1));
        let i = self.add(Tm::Var(Ix(0)));
        let (e0, e1) = (self.add(Tm::I0), self.add(Tm::I1));
        let (c0, c1) = (self.add(Tm::CofEq(i, e0)), self.add(Tm::CofEq(i, e1)));
        self.add(Tm::Sys(self.args(&[c0, a0, c1, a1])))
    }

    /// The parts of an extension-type term: its binder names (outermost first), the family and
    /// the boundary system (both scoped under all the binders), or `None` if `t` is not an `Ext`
    /// chain of length ≥ 1 ending in an `ExtBody` whose boundary is a `Sys` node.
    pub fn ext_parts(&self, t: TmId) -> Option<(Vec<Name>, TmId, TmId)> {
        let mut names = Vec::new();
        let mut cur = t;
        loop {
            match self.get(cur) {
                Tm::Ext(x, b) => {
                    names.push(x);
                    cur = b;
                }
                Tm::ExtBody(a, s) if !names.is_empty() && matches!(self.get(s), Tm::Sys(_)) => {
                    return Some((names, a, s));
                }
                _ => return None,
            }
        }
    }

    /// An extension application's parts: the head and the dimensions, of which there is at least one.
    pub fn ext_app_parts(&self, a: Args) -> (TmId, Vec<TmId>) {
        let v = self.arg_vec(a);
        (v[0], v[1..].to_vec())
    }

    /// If the system `s`, under ONE dimension binder (index 0), is `[i=0 ↦ a₀ | i=1 ↦ a₁]` in just
    /// the order and spelling that `Terms::path_boundary` writes, return `(a₀, a₁)`, still scoped
    /// under the binder (the caller decides whether they mention it). The printer's test for
    /// `PathP`: were any other spelling taken, a print would read back as another term.
    pub fn as_path_boundary(&self, s: TmId) -> Option<(TmId, TmId)> {
        let Tm::Sys(_) = self.get(s) else { return None };
        let [(c0, a0), (c1, a1)] = self.sys_parts(s)[..] else {
            return None;
        };
        let pins = |phi, end| {
            matches!(self.get(phi), Tm::CofEq(i, e)
                if self.get(i) == Tm::Var(Ix(0)) && self.get(e) == end)
        };
        (pins(c0, Tm::I0) && pins(c1, Tm::I1)).then_some((a0, a1))
    }

    /// A boundary family's binder names and its `Sys`: `tm` is either an `Ext` chain (the type's own
    /// boundary — the family is skipped) or a `Bind` chain around the system (a boundary read back by itself).
    pub fn bdry_parts(&self, tm: TmId) -> (Vec<Name>, TmId) {
        if let Some((names, _, sys)) = self.ext_parts(tm) {
            return (names, sys);
        }
        let (mut names, mut cur) = (Vec::new(), tm);
        while let Tm::Bind(x, b) = self.get(cur) {
            names.push(x);
            cur = b;
        }
        assert!(
            matches!(self.get(cur), Tm::Sys(_)),
            "bdry_parts: not a boundary family"
        );
        (names, cur)
    }

    /// Whether the cofibration TERM `phi`, scoped under an extension type's `n` binders (indices
    /// `0..n`), is built from those binders and `0`, `1` alone — the side condition that makes
    /// the former Kan (`docs/kernel/extension-types.md` §1). Syntactic, before evaluation, like
    /// cooltt's elaboration of the cofibration in the empty local environment.
    #[inline(never)] // (kept out of its callers' frames, which recurse: `stack.rs`)
    pub fn ext_cof_closed(&self, phi: TmId, n: u32) -> bool {
        let dim = |r: TmId| match self.get(r) {
            Tm::I0 | Tm::I1 => true,
            Tm::Var(Ix(i)) => i < n,
            _ => false,
        };
        // (each node once, as in [`Terms::symbols_alone`])
        let mut todo = vec![phi];
        let mut met = std::collections::HashSet::<TmId, crate::store::FixedState>::default();
        while let Some(t) = todo.pop() {
            if !met.insert(t) {
                continue;
            }
            match self.get(t) {
                Tm::CofAnd(a, b) | Tm::CofOr(a, b) => todo.extend([b, a]),
                Tm::CofTop | Tm::CofBot => {}
                Tm::CofEq(a, b) if dim(a) && dim(b) => {}
                _ => return false,
            }
        }
        true
    }

    /// The proposition symbols in the cofibration term `psi`, in the order written, if it is built
    /// from symbols, `⊤` and `∧` alone.
    pub fn symbols_alone(&self, psi: TmId) -> Option<Vec<DefId>> {
        // (each node once: a chain of `∧` whose two sides are the node before would be walked twice as often at each step)
        let (mut out, mut todo) = (Vec::new(), vec![psi]);
        let mut met = std::collections::HashSet::<TmId, crate::store::FixedState>::default();
        while let Some(t) = todo.pop() {
            if !met.insert(t) {
                continue;
            }
            match self.get(t) {
                Tm::CofSym(d) => out.push(d),
                Tm::CofTop => {}
                Tm::CofAnd(a, b) => todo.extend([b, a]),
                _ => return None,
            }
        }
        Some(out)
    }

    /// Computes a result for the cofibration TERM `phi` bottom-up over its `∧` and `∨`, in stack that
    /// does not grow with their nesting (why: `stack.rs`). The calls come in the order a plain
    /// recursion would make them: `atom` for each subterm that is neither, the first `Err` ending
    /// it, and `join` for a connective (`true`: `∧`) from its operands' results.
    pub fn fold_cof<T, E>(
        &self,
        phi: TmId,
        mut atom: impl FnMut(TmId) -> Result<T, E>,
        mut join: impl FnMut(bool, T, T) -> T,
    ) -> Result<T, E> {
        self.fold_cof_levels(phi, crate::interval::SHALLOW, &mut atom, &mut join)
    }

    /// [`Terms::fold_cof`]: a recursion for the first `levels` levels, the loop for what is below.
    fn fold_cof_levels<T, E>(
        &self,
        phi: TmId,
        levels: u32,
        atom: &mut impl FnMut(TmId) -> Result<T, E>,
        join: &mut impl FnMut(bool, T, T) -> T,
    ) -> Result<T, E> {
        let tm = self.get(phi);
        let (Tm::CofAnd(a, b) | Tm::CofOr(a, b)) = tm else {
            return atom(phi);
        };
        if levels == 0 {
            return self.fold_cof_by_loop(phi, atom, join);
        }
        let a = self.fold_cof_levels(a, levels - 1, atom, join)?;
        let b = self.fold_cof_levels(b, levels - 1, atom, join)?;
        Ok(join(matches!(tm, Tm::CofAnd(..)), a, b))
    }

    /// [`Terms::fold_cof`] with its work on the heap. Out of line, so that its lists are in no
    /// caller's frame.
    #[inline(never)]
    fn fold_cof_by_loop<T, E>(
        &self,
        phi: TmId,
        atom: &mut impl FnMut(TmId) -> Result<T, E>,
        join: &mut impl FnMut(bool, T, T) -> T,
    ) -> Result<T, E> {
        // a term to compute, or a connective whose operands' results are the top two of `done`
        enum Next {
            Term(TmId),
            Join(bool),
        }
        let mut work = vec![Next::Term(phi)];
        let mut done: Vec<T> = Vec::new();
        while let Some(next) = work.pop() {
            match next {
                Next::Term(t) => match self.get(t) {
                    Tm::CofAnd(a, b) => {
                        work.extend([Next::Join(true), Next::Term(b), Next::Term(a)]);
                    }
                    Tm::CofOr(a, b) => {
                        work.extend([Next::Join(false), Next::Term(b), Next::Term(a)]);
                    }
                    _ => done.push(atom(t)?),
                },
                Next::Join(and) => {
                    let b = done.pop().expect("the right operand's result");
                    let a = done.pop().expect("the left operand's result");
                    done.push(join(and, a, b));
                }
            }
        }
        Ok(done.pop().expect("the term's result"))
    }

    /// The components `(φₖ, uₖ)` of a `Sys` node.
    pub fn sys_parts(&self, s: TmId) -> Vec<(TmId, TmId)> {
        let Tm::Sys(a) = self.get(s) else {
            panic!("sys_parts of a non-system")
        };
        let v = self.arg_vec(a);
        v.chunks(2).map(|c| (c[0], c[1])).collect()
    }

    /// `t` with its free variables of index `≥ cutoff` shifted up by `by` (weakening under `by`
    /// binders inserted at `cutoff`). Variables below the cutoff and constants are shared; other nodes
    /// are rebuilt, a subterm that `t` shares once per use. The stack it uses does not grow with `t`'s
    /// nesting, so it is safe on a term that nothing has yet refused for its depth (`stack.rs`).
    ///
    /// # Panics
    /// If an index, or the cutoff under `t`'s binders, would pass `u32::MAX`.
    pub fn shift(&self, t: TmId, cutoff: u32, by: u32) -> TmId {
        if by == 0 {
            return t;
        }
        // (`i + under` is the variable's own index)
        let mut var = |ts: &Terms, _, i: u32, under: u32| {
            Ok::<_, Infallible>(ts.add(Tm::Var(Ix(raised(i + under, by)))))
        };
        let Ok(shifted) = self.rebuild_free_vars_each(t, Some(cutoff), &mut var, |_| Ok(()));
        shifted
    }
}

/// The nodes written since the last block was closed, when a definition or declaration is prepared:
/// a contiguous range of the arena, FINAL once closed. What the item's terms reach lies below the
/// block's end, in it or in an older block (a node names only older nodes). It may hold unreachable
/// scratch, and it may be empty (`docs/parallelism.md`, "per-definition term blocks").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Block {
    pub start: u32,
    pub end: u32,
}

impl Block {
    pub fn contains(self, t: TmId) -> bool {
        self.start <= t.0 && t.0 < self.end
    }
    pub fn len(self) -> usize {
        self.end.saturating_sub(self.start) as usize
    }
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }
}

impl Terms {
    /// Call `f` once on every node reachable from `roots` (the roots included), in no
    /// particular order.
    ///
    /// # Panics
    /// If a reachable node names a term that is not older than itself, or a handle names nothing in
    /// this arena. So the walk ends.
    pub fn for_each_reachable(&self, roots: &[TmId], f: impl FnMut(TmId, Tm)) {
        self.for_each_reachable_mostly_from(u32::MAX, roots, f)
    }

    /// [`Terms::for_each_reachable`], for a caller who knows that most of what is reachable has an id of `low` or more
    /// (an item's own block). Those nodes are marked in a bit set and the older ones in a hash set: `low` decides that, and
    /// neither which nodes `f` is called on nor in what order. The bit set takes one bit for each id from `low` to the
    /// youngest root's, reached or not, and no meter counts it.
    pub(crate) fn for_each_reachable_mostly_from(
        &self,
        low: u32,
        roots: &[TmId],
        mut f: impl FnMut(TmId, Tm),
    ) {
        // (a child is older than its parent, so no id is above the youngest root's)
        let top = roots.iter().map(|t| t.0).max().unwrap_or(0);
        let mut near = vec![0u64; top.checked_sub(low).map_or(0, |n| n as usize / 64 + 1)];
        let mut far: std::collections::HashSet<TmId, FixedState> = Default::default();
        let mut stack: Vec<TmId> = roots.to_vec();
        while let Some(t) = stack.pop() {
            let first = match t.0.checked_sub(low) {
                Some(k) => {
                    let (word, bit) = (&mut near[k as usize / 64], 1u64 << (k % 64));
                    let first = (*word & bit) == 0;
                    *word |= bit;
                    first
                }
                None => {
                    crate::store::table::room_in_set(&mut far);
                    far.insert(t)
                }
            };
            if first {
                self.each_child(t, &mut |c| {
                    if c.0 >= t.0 {
                        names_no_older_term(t, c);
                    }
                    stack.push(c)
                });
                f(t, self.get(t));
            }
        }
    }

    /// Test helper: truncate the driver's argument table to where `run` starts, leaving in place
    /// every node that names `run` or a later run (what nothing else does: the final tables only grow).
    #[cfg(test)]
    pub(crate) fn cut_argument_runs_from(&self, run: Args) {
        self.write(|w| w.args.truncate(run.start as usize));
    }

    /// Whether the two are one term, but for the names of variables and for what is shared.
    pub(crate) fn alike(&self, a: TmId, b: TmId) -> bool {
        use Tm::*;
        let levels = |l: LevelArgs, m: LevelArgs| {
            l.len() == m.len()
                && (0..l.len()).all(|k| self.level_arg_id(l, k) == self.level_arg_id(m, k))
        };
        let labels = |f: Fields| (0..f.len()).map(move |k| self.field(f, k).0);
        // classes of nodes that are alike if all goes well: each node leads to another of its class, and the last stands for all
        let mut next = std::collections::HashMap::with_hasher(FixedState::default());
        let mut work = vec![(a, b)];
        while let Some(both) = work.pop() {
            let [a, b] = <[_; 2]>::from(both).map(|mut t| {
                while let Some(&on) = next.get(&t) {
                    let past = next.get(&on).copied().unwrap_or(on);
                    next.insert(t, past);
                    t = past;
                }
                t
            });
            if a == b {
                continue;
            }
            next.insert(a, b);
            let (these, those) = (self.children(a), self.children(b));
            let like = match (self.get(a), self.get(b)) {
                (Def(d, l), Def(e, m)) => d == e && levels(l, m),
                (RecordTy(r, l), RecordTy(s, m)) => r == s && levels(l, m),
                (DataTy(s, l), DataTy(t, m)) | (Elim(s, l), Elim(t, m)) => s == t && levels(l, m),
                (PathCon(c, l), PathCon(d, m)) => c == d && levels(l, m),
                (Con(c, _), Con(d, _)) => c == d,
                (Proj(_, x), Proj(_, y)) => x == y,
                (RecTy(f), RecTy(g)) | (Rec(f), Rec(g)) => labels(f).eq(labels(g)),
                (x @ (Var(_) | Type(_) | Lit(_) | CofSym(_) | Meta(_)), y) => x == y,
                (Def(..) | RecordTy(..) | DataTy(..) | Elim(..) | PathCon(..) | Con(..), _)
                | (Proj(..) | RecTy(_) | Rec(_), _) => false,
                // (these hold their children alone, and the names of variables)
                (
                    x @ (Let(..) | The(..) | Pi(..) | Lam(..) | App(..) | IType | I0 | I1 | CofType
                    | CofEq(..) | CofAnd(..) | CofOr(..) | CofTop | CofBot | PrfType(_) | Prf
                    | Bind(..) | ILam(..) | CLam(..) | LamP(..) | Ext(..) | ExtBody(..)
                    | ExtLam(..) | ExtApp(_) | SubTy(..) | InS(_) | OutS(_) | Sys(_) | Coe(..)
                    | FCoe(..) | TCoe(_) | Spec(_) | HCom(_) | V(..) | VIn(_) | VProj(_)
                    | Box(_) | Cap(_)),
                    y,
                ) => std::mem::discriminant(&x) == std::mem::discriminant(&y),
            };
            if !like || these.len() != those.len() {
                return false;
            }
            work.extend(these.into_iter().zip(those));
        }
        true
    }

    /// Every direct child (term handle) of node `t`, including those inside its field or
    /// argument runs.
    pub fn children(&self, t: TmId) -> Vec<TmId> {
        let mut out = Vec::new();
        self.each_child(t, &mut |c| out.push(c));
        out
    }

    /// [`Terms::children`] without the allocation: `f` on every direct child of `t`, in order.
    pub fn each_child(&self, t: TmId, f: &mut impl FnMut(TmId)) {
        match self.get(t) {
            Tm::Var(_)
            | Tm::Def(..)
            | Tm::Type(_)
            | Tm::Meta(_)
            | Tm::DataTy(..)
            | Tm::Elim(..)
            | Tm::PathCon(..)
            | Tm::RecordTy(..)
            | Tm::IType
            | Tm::I0
            | Tm::I1
            | Tm::CofType
            | Tm::CofTop
            | Tm::CofBot
            | Tm::CofSym(_)
            | Tm::Prf
            | Tm::Lit(_) => {}
            // (a `Bind` node is itself the child; nothing is looked through)
            Tm::Lam(_, a)
            | Tm::Proj(a, _)
            | Tm::PrfType(a)
            | Tm::Bind(_, a)
            | Tm::ILam(_, a)
            | Tm::CLam(_, a)
            | Tm::Ext(_, a)
            | Tm::ExtLam(_, a)
            | Tm::InS(a)
            | Tm::OutS(a) => f(a),
            Tm::The(a, b)
            | Tm::App(a, b)
            | Tm::Pi(_, a, b)
            | Tm::CofEq(a, b)
            | Tm::CofAnd(a, b)
            | Tm::CofOr(a, b)
            | Tm::LamP(a, b)
            | Tm::ExtBody(a, b) => {
                f(a);
                f(b);
            }
            Tm::Let(_, a, b, c) | Tm::SubTy(a, b, c) => {
                f(a);
                f(b);
                f(c);
            }
            Tm::V(a, b, c, d) | Tm::Coe(a, b, c, d) | Tm::FCoe(a, b, c, d) => {
                f(a);
                f(b);
                f(c);
                f(d);
            }
            Tm::RecTy(fs) | Tm::Rec(fs) => {
                for k in 0..fs.len() {
                    f(self.field(fs, k).1);
                }
            }
            Tm::Con(_, args)
            | Tm::Sys(args)
            | Tm::HCom(args)
            | Tm::Box(args)
            | Tm::Cap(args)
            | Tm::VIn(args)
            | Tm::VProj(args)
            | Tm::TCoe(args)
            | Tm::Spec(args)
            | Tm::ExtApp(args) => {
                for k in 0..args.len() {
                    f(self.arg(args, k));
                }
            }
        }
    }

    /// Close the current task's segment as a block, and start a new segment.
    /// `roots` are the item's: a scratch handle among them is refused here, and one past the arena's
    /// end by the door's walk. What they reach then lies below the block's end: a node names only
    /// older nodes.
    pub(crate) fn close_block(&self, roots: &[TmId]) -> Block {
        assert!(
            !self.adds_to_scratch(),
            "close_block: blocks are of the driver's final tables, and its scratch region is open: a \
             KERNEL BUG, please report it with this message"
        );
        if let Some(r) = roots.iter().find(|r| r.0 >= SCRATCH) {
            scratch_root(*r)
        }
        let (start, end) = (self.tail_base.get(), self.final_len() as u32);
        self.tail_base.set(end);
        Block { start, end }
    }

    /// Every direct child of node `t` with the number of variables `t` binds around it, in
    /// [`Terms::children`] order: `let`'s body, a Π's codomain and a λ's body are under one
    /// binder, a record TYPE's k-th field under the k earlier fields, a cubical form's bound
    /// positions (looked through their `Bind` node, as [`Terms::shape`] does) under one; every
    /// other child under none. Item references and level-carrying leaves have no children.
    pub fn children_under(&self, t: TmId) -> Vec<(TmId, u32)> {
        let mut children = Vec::new();
        self.push_children_under(t, 0, &mut children);
        children
    }

    /// Appends `t`'s direct children to `work`, each with `under` plus the number of variables `t`
    /// binds around it ([`Terms::children_under`] says which). For a walk that keeps a work list, so
    /// that no vector is made per node.
    pub fn push_children_under(&self, t: TmId, under: u32, work: &mut Vec<(TmId, u32)>) {
        match self.get(t) {
            Tm::Var(_)
            | Tm::Def(..)
            | Tm::Type(_)
            | Tm::Meta(_)
            | Tm::DataTy(..)
            | Tm::Elim(..)
            | Tm::PathCon(..)
            | Tm::RecordTy(..)
            | Tm::Lit(_) => {}
            Tm::Let(_, a, d, u) => work.extend([(a, under), (d, under), (u, raised(under, 1))]),
            Tm::The(a, u) | Tm::App(a, u) => work.extend([(a, under), (u, under)]),
            Tm::Pi(_, a, b) => work.extend([(a, under), (b, raised(under, 1))]),
            Tm::Lam(_, b) => work.push((b, raised(under, 1))),
            Tm::RecTy(fs) => {
                work.extend((0..fs.len()).map(|k| (self.field(fs, k).1, raised(under, k as u32))));
            }
            Tm::Rec(fs) => work.extend((0..fs.len()).map(|k| (self.field(fs, k).1, under))),
            Tm::Proj(u, _) => work.push((u, under)),
            Tm::Con(_, args) => work.extend((0..args.len()).map(|k| (self.arg(args, k), under))),
            // the cubical fragment: uniform shape
            _ => work.extend(
                (self
                    .shape(t)
                    .expect("every remaining form is a stage-2 form")
                    .1
                    .iter())
                .map(|ch| (ch.tm, raised(under, u32::from(ch.binder.is_some())))),
            ),
        }
    }

    /// `t` rebuilt bottom-up with every FREE variable occurrence replaced: a `Var` node with
    /// index `i` standing under `under` of `t`'s own binders, `i ≥ under`, becomes
    /// `var(self, node, i - under, under)` — a term scoped at that node (the callee weakens what
    /// it brings in by `under`), or an `Err` that aborts the whole rebuild; bound variables
    /// (`i < under`), item references and level-carrying leaves are kept as they are, and every
    /// other node with children is re-added around its rebuilt children (not shared with the
    /// input even when nothing under it changed; the cubical fragment's childless leaves, `𝕀 0 1 𝔽 ⊤ ⊥ *`, are shared).
    /// A node the input SHARES is rebuilt once per number of binders it is met under, and the
    /// output shares the result — so `var` is called once per (variable node, `under`), and the
    /// walk is linear in the input's GRAPH (times the distinct binder depths a shared node is met
    /// at), not in its tree: an elaborator's zonked type shares a
    /// β-reduct's argument among the bound variable's occurrences, and as a tree such a term can
    /// be exponentially larger than its node count (a data declaration's field type
    /// `let w = K arg in T`, forty redexes deep, never came back from being re-scoped).
    /// This is the one traversal behind re-scoping
    /// (`data::rescope`, `derive`'s copies, [`Terms::shift`]) and the front ends' marker passes; it is an
    /// explicit stack, not a recursion, because the terms it meets — a data declaration's index,
    /// field and boundary terms at PREPARE time, before any stack-probed check has seen them —
    /// are as deep as flat source makes them (an application spine is one `App` per argument;
    /// `stack.rs`). Children are finished left to right before their parent.
    pub fn rebuild_free_vars<E>(&self, t: TmId, var: &mut FreeVar<'_, E>) -> Result<TmId, E> {
        self.rebuild_free_vars_each(t, None, var, |_| Ok(()))
    }

    /// [`Terms::rebuild_free_vars`], calling `each` before each node it rebuilds.
    /// An `Err` from it aborts the rebuild. A caller that holds what it builds to a limit tests the
    /// limit there: `var` alone never runs on a closed term, however large. With `unshared_under`, `t` is read as standing under that
    /// many binders of its own, and a node that it shares is rebuilt once per use, as [`Terms::shift`] must: an output that shares
    /// what the input shares has another content hash.
    pub(crate) fn rebuild_free_vars_each<E>(
        &self,
        t: TmId,
        unshared_under: Option<u32>,
        var: &mut FreeVar<'_, E>,
        mut each: impl FnMut(&Terms) -> Result<(), E>,
    ) -> Result<TmId, E> {
        // work entries: a node to visit (`kids` = None), or a node whose `kids` children's
        // results are the top of `done` and which is now to be rebuilt
        let mut work: Vec<(TmId, u32, Option<usize>)> =
            vec![(t, unshared_under.unwrap_or(0), None)];
        let (mut done, mut kids): (Vec<TmId>, _) = (Vec::new(), Vec::new());
        // (node, binders it is met under) → its rebuilt form, for nodes met again
        let mut rebuilt: IdMap<(TmId, u32), TmId> = IdMap::default();
        while let Some((n, under, expanded)) = work.pop() {
            if let Some(kids) = expanded {
                each(self)?;
                let first = done.len() - kids;
                let out = self.rebuild(n, &done[first..]);
                done.truncate(first);
                if unshared_under.is_none() {
                    crate::store::table::room_in_map(&mut rebuilt);
                    rebuilt.insert((n, under), out);
                }
                done.push(out);
                continue;
            }
            if let Some(&out) = rebuilt.get(&(n, under)) {
                done.push(out);
                continue;
            }
            match self.get(n) {
                Tm::Var(Ix(i)) => {
                    let out = if i < under {
                        n
                    } else {
                        var(self, n, i - under, under)?
                    };
                    if unshared_under.is_none() {
                        rebuilt.insert((n, under), out);
                    }
                    done.push(out);
                }
                Tm::Def(..)
                | Tm::Type(_)
                | Tm::Meta(_)
                | Tm::DataTy(..)
                | Tm::Elim(..)
                | Tm::PathCon(..)
                | Tm::RecordTy(..)
                | Tm::Lit(_) => done.push(n),
                _ => {
                    self.push_children_under(n, under, &mut kids);
                    work.push((n, under, Some(kids.len())));
                    // leftmost child on top, so children finish in order
                    work.extend(kids.drain(..).rev().map(|(c, under)| (c, under, None)));
                }
            }
        }
        assert_eq!(done.len(), 1);
        Ok(done.pop().expect("the root's result"))
    }

    /// Node `t` rebuilt with `kids` (in [`Terms::children_under`] order) as a fresh node. A cubical form goes through
    /// [`Terms::map_shape`], which adds the `Bind` nodes round its bound positions again and shares its childless leaves.
    ///
    /// # Panics
    /// On a variable, a reference, a universe or a metavariable, which have no children, and if `kids` are fewer than a node of fixed size has.
    pub fn rebuild(&self, t: TmId, kids: &[TmId]) -> TmId {
        let mut it = kids.iter().copied();
        let mut next = || it.next().expect("child count matches");
        let fields = |fs: Fields| {
            let named: Vec<_> = (0..fs.len())
                .map(|k| (self.field(fs, k).0, kids[k]))
                .collect();
            self.fields(&named)
        };
        let node = match self.get(t) {
            Tm::Let(x, ..) => Tm::Let(x, next(), next(), next()),
            Tm::The(..) => Tm::The(next(), next()),
            Tm::App(..) => Tm::App(next(), next()),
            Tm::Pi(x, ..) => Tm::Pi(x, next(), next()),
            Tm::Lam(x, _) => Tm::Lam(x, next()),
            Tm::RecTy(fs) => Tm::RecTy(fields(fs)),
            Tm::Rec(fs) => Tm::Rec(fields(fs)),
            Tm::Proj(_, f) => Tm::Proj(next(), f),
            Tm::Con(c, _) => Tm::Con(c, self.args(kids)),
            _ => {
                return (self.map_shape(t, &mut |_, _| next()))
                    .expect("Terms::rebuild: this node has no children");
            }
        };
        self.add(node)
    }
}

/// A child of a cubical-fragment node for generic traversals: the
/// subterm and, if it is under a binder of this node, the binder's name.
#[derive(Clone, Copy, Debug)]
pub struct Child {
    pub tm: TmId,
    pub binder: Option<Name>,
}

/// The free-variable case of [`Terms::rebuild_free_vars`]: `(terms, the Var node, its index past
/// the binders entered, how many were entered) → its replacement, scoped there`.
pub(crate) type FreeVar<'a, E> = dyn FnMut(&Terms, TmId, u32, u32) -> Result<TmId, E> + 'a;

impl Terms {
    /// For the cubical fragment, with the universe's forms: a keyword and the children
    /// in print order, binders marked. `None` for the other forms.
    pub fn shape(&self, t: TmId) -> Option<(&'static str, Vec<Child>)> {
        let c = |tm| Child { tm, binder: None };
        let under = |x, tm| Child {
            tm,
            binder: Some(x),
        };
        let bind = |b: TmId| match self.get(b) {
            Tm::Bind(x, body) => under(x, body),
            _ => c(b),
        };
        let run = |node: Tm, a: Args| -> Vec<Child> {
            (self.arg_vec(a).into_iter().enumerate())
                .map(|(k, t)| if binds_at(node, k) { bind(t) } else { c(t) })
                .collect()
        };
        let node = self.get(t);
        Some(match node {
            Tm::IType => ("𝕀", vec![]),
            Tm::I0 => ("0", vec![]),
            Tm::I1 => ("1", vec![]),
            Tm::CofType => ("𝔽", vec![]),
            Tm::CofEq(a, b) => ("=", vec![c(a), c(b)]),
            Tm::CofAnd(a, b) => ("∧", vec![c(a), c(b)]),
            Tm::CofOr(a, b) => ("∨", vec![c(a), c(b)]),
            Tm::CofTop => ("⊤", vec![]),
            Tm::CofBot => ("⊥", vec![]),
            Tm::CofSym(_) => ("Υ", vec![]),
            Tm::PrfType(a) => ("Prf", vec![c(a)]),
            Tm::Prf => ("*", vec![]),
            Tm::Lit(_) => ("lit", vec![]),
            Tm::Bind(x, b) => ("bind", vec![under(x, b)]),
            Tm::ILam(x, b) => ("λ𝕀", vec![under(x, b)]),
            Tm::CLam(x, b) => ("λ𝔽", vec![under(x, b)]),
            Tm::LamP(phi, b) => ("λ*", vec![c(phi), under(self.name("*"), b)]),
            Tm::Ext(x, b) => ("Ext", vec![under(x, b)]),
            Tm::ExtBody(a, s) => ("ExtBody", vec![c(a), c(s)]),
            Tm::ExtLam(x, b) => ("λp", vec![under(x, b)]),
            Tm::ExtApp(a) => ("@", run(node, a)),
            Tm::SubTy(a, phi, u) => ("Sub", vec![c(a), c(phi), c(u)]),
            Tm::InS(a) => ("in_s", vec![c(a)]),
            Tm::OutS(a) => ("out_s", vec![c(a)]),
            Tm::Sys(a) => ("sys", run(node, a)),
            Tm::Coe(r, s, l, u) => ("coe", vec![c(r), c(s), bind(l), c(u)]),
            Tm::FCoe(r, s, l, u) => ("fcoe", vec![c(r), c(s), bind(l), c(u)]),
            Tm::TCoe(a) => ("tcoe", run(node, a)),
            Tm::Spec(a) => ("spec", run(node, a)),
            Tm::HCom(a) => ("hcom", run(node, a)),
            Tm::V(r, a, b2, e) => ("V", vec![c(r), c(a), c(b2), c(e)]),
            Tm::VIn(a) => ("vin", run(node, a)),
            Tm::VProj(a) => ("vproj", run(node, a)),
            Tm::Box(a) => ("box", run(node, a)),
            Tm::Cap(a) => ("cap", run(node, a)),
            _ => return None,
        })
    }

    /// For the cubical fragment (as [`Terms::shape`]): rebuild node `t` with each child
    /// transformed by `f(child, binders)`, where `binders` is how many variables the node binds
    /// around that child (0 or 1). `None` for the other forms. The companion of `shape` for
    /// traversals that produce terms (re-scoping).
    pub fn map_shape(&self, t: TmId, f: &mut dyn FnMut(TmId, u32) -> TmId) -> Option<TmId> {
        let bind = |b: TmId, f: &mut dyn FnMut(TmId, u32) -> TmId| match self.get(b) {
            Tm::Bind(x, body) => {
                let body = f(body, 1);
                self.add(Tm::Bind(x, body))
            }
            _ => f(b, 0),
        };
        let node = self.get(t);
        let run = |a: Args, f: &mut dyn FnMut(TmId, u32) -> TmId| {
            let parts: Vec<TmId> = (self.arg_vec(a).into_iter().enumerate())
                .map(|(k, t)| {
                    if binds_at(node, k) {
                        bind(t, f)
                    } else {
                        f(t, 0)
                    }
                })
                .collect();
            self.args(&parts)
        };
        Some(self.add(match node {
            Tm::IType
            | Tm::I0
            | Tm::I1
            | Tm::CofType
            | Tm::CofTop
            | Tm::CofBot
            | Tm::CofSym(_)
            | Tm::Prf
            | Tm::Lit(_) => return Some(t),
            Tm::CofEq(a, b) => Tm::CofEq(f(a, 0), f(b, 0)),
            Tm::CofAnd(a, b) => Tm::CofAnd(f(a, 0), f(b, 0)),
            Tm::CofOr(a, b) => Tm::CofOr(f(a, 0), f(b, 0)),
            Tm::PrfType(a) => Tm::PrfType(f(a, 0)),
            Tm::Bind(x, b) => Tm::Bind(x, f(b, 1)),
            Tm::ILam(x, b) => Tm::ILam(x, f(b, 1)),
            Tm::CLam(x, b) => Tm::CLam(x, f(b, 1)),
            Tm::LamP(phi, b) => Tm::LamP(f(phi, 0), f(b, 1)),
            Tm::Ext(x, b) => Tm::Ext(x, f(b, 1)),
            Tm::ExtBody(a, s) => Tm::ExtBody(f(a, 0), f(s, 0)),
            Tm::ExtLam(x, b) => Tm::ExtLam(x, f(b, 1)),
            Tm::ExtApp(a) => Tm::ExtApp(run(a, f)),
            Tm::SubTy(a, phi, u) => Tm::SubTy(f(a, 0), f(phi, 0), f(u, 0)),
            Tm::InS(a) => Tm::InS(f(a, 0)),
            Tm::OutS(a) => Tm::OutS(f(a, 0)),
            Tm::Sys(a) => Tm::Sys(run(a, f)),
            Tm::Coe(r, s, l, u) => Tm::Coe(f(r, 0), f(s, 0), bind(l, f), f(u, 0)),
            Tm::FCoe(r, s, l, u) => Tm::FCoe(f(r, 0), f(s, 0), bind(l, f), f(u, 0)),
            Tm::TCoe(a) => Tm::TCoe(run(a, f)),
            Tm::Spec(a) => Tm::Spec(run(a, f)),
            Tm::HCom(a) => Tm::HCom(run(a, f)),
            Tm::V(r, a, b2, e) => Tm::V(f(r, 0), f(a, 0), f(b2, 0), f(e, 0)),
            Tm::VIn(a) => Tm::VIn(run(a, f)),
            Tm::VProj(a) => Tm::VProj(run(a, f)),
            Tm::Box(a) => Tm::Box(run(a, f)),
            Tm::Cap(a) => Tm::Cap(run(a, f)),
            _ => return None,
        }))
    }
}

/// Whether place `k` of `node`'s run is a line or a tube, `z. t` (`enum Tm` says how each run is laid out).
fn binds_at(node: Tm, k: usize) -> bool {
    match node {
        Tm::TCoe(_) => k == 2,
        Tm::HCom(_) | Tm::Cap(_) => k >= 4 && k % 2 == 1,
        Tm::Box(_) => k >= 4 && (k - 4) % 3 == 1,
        _ => false, // (`@`, a system, `vin` and `vproj` bind nothing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tm_is_small_and_copy() {
        assert!(
            std::mem::size_of::<Tm>() <= 20,
            "Tm is {} bytes",
            std::mem::size_of::<Tm>()
        );
    }

    /// [`Terms::fold_cof`] makes the calls a plain recursion makes, in its order, and after the
    /// first `Err` it makes none.
    #[test]
    fn fold_cof_makes_a_recursions_calls_in_its_order() {
        fn random(ts: &Terms, seed: &mut u64, depth: u32) -> TmId {
            *seed ^= *seed << 13;
            *seed ^= *seed >> 7;
            *seed ^= *seed << 17;
            let operands =
                |seed: &mut u64| (random(ts, seed, depth - 1), random(ts, seed, depth - 1));
            match *seed % if depth == 0 { 4 } else { 8 } {
                0 => ts.add(Tm::CofTop),
                1 => ts.add(Tm::CofBot),
                2 => ts.add(Tm::CofEq(ts.add(Tm::I0), ts.add(Tm::I1))),
                3 => ts.add(Tm::Var(Ix(0))),
                4 | 5 => {
                    let (a, b) = operands(seed);
                    ts.add(Tm::CofAnd(a, b))
                }
                _ => {
                    let (a, b) = operands(seed);
                    ts.add(Tm::CofOr(a, b))
                }
            }
        }
        type Log = std::cell::RefCell<Vec<String>>;
        // `⊥` is an error when `strict`
        fn atom(ts: &Terms, t: TmId, strict: bool, log: &Log) -> Result<String, TmId> {
            log.borrow_mut().push(format!("atom {t:?}"));
            match ts.get(t) {
                Tm::CofBot if strict => Err(t),
                tm => Ok(format!("{tm:?}")),
            }
        }
        fn join(and: bool, a: String, b: String, log: &Log) -> String {
            let joined = format!("{}({a}, {b})", if and { "and" } else { "or" });
            log.borrow_mut().push(format!("join {joined}"));
            joined
        }
        fn by_recursion(ts: &Terms, t: TmId, strict: bool, log: &Log) -> Result<String, TmId> {
            match ts.get(t) {
                Tm::CofAnd(a, b) | Tm::CofOr(a, b) => {
                    let a = by_recursion(ts, a, strict, log)?;
                    let b = by_recursion(ts, b, strict, log)?;
                    Ok(join(matches!(ts.get(t), Tm::CofAnd(..)), a, b, log))
                }
                _ => atom(ts, t, strict, log),
            }
        }
        let ts = Terms::new();
        let mut seed = 0x9e37_79b9_7f4a_7c15;
        let (mut finished, mut stopped) = (0, 0);
        for round in 0..3_000 {
            let mut t = random(&ts, &mut seed, 5);
            // two rounds in three, at the bottom of fewer than fifty links: the first levels are read
            // by recursion and the rest by the loop, so `t` is met by either
            for k in 0..(if round % 3 == 0 { 0 } else { seed % 50 }) {
                let top = ts.add(Tm::CofTop);
                t = ts.add(match (seed >> (k % 60)) % 4 {
                    0 => Tm::CofAnd(top, t),
                    1 => Tm::CofAnd(t, top),
                    2 => Tm::CofOr(top, t),
                    _ => Tm::CofOr(t, top),
                });
            }
            for strict in [false, true] {
                let (made, expected) = (Log::default(), Log::default());
                let folded = ts.fold_cof(
                    t,
                    |t| atom(&ts, t, strict, &made),
                    |and, a, b| join(and, a, b, &made),
                );
                assert_eq!(
                    folded,
                    by_recursion(&ts, t, strict, &expected),
                    "round {round}"
                );
                assert_eq!(made, expected, "round {round}");
                *if folded.is_ok() {
                    &mut finished
                } else {
                    &mut stopped
                } += 1;
            }
        }
        assert!(finished > 1_000 && stopped > 1_000, "{finished} {stopped}");
    }

    /// Names for the items the terms below mention, so that they can be hashed.
    struct AnyNames;
    impl crate::digest::RefNames for AnyNames {
        fn def_name(&self, d: DefId) -> std::sync::Arc<str> {
            format!("d{}", d.0).into()
        }
        fn sort_name(&self, s: SortRef) -> std::sync::Arc<str> {
            format!("s{}.{}", s.data.0, s.sort).into()
        }
        fn con_key(&self, c: ConRef) -> (std::sync::Arc<str>, std::sync::Arc<str>) {
            (
                format!("s{}", c.data.0).into(),
                format!("c{}", c.con).into(),
            )
        }
        fn record_name(&self, r: RecordId) -> std::sync::Arc<str> {
            format!("r{}", r.0).into()
        }
        fn ext_name(&self, _: crate::native::ExtIx) -> &'static str {
            "x"
        }
    }

    const FORMS: u64 = 35;

    /// Every form that has children: how many binders each child stands under.
    fn binders_of(form: u64) -> &'static [u32] {
        match form {
            0 => &[0, 1],                    // Pi
            1 => &[1],                       // Lam
            2 => &[0, 0],                    // App
            3 => &[0, 0, 1],                 // Let
            4 => &[0, 0],                    // The
            5 => &[0, 1, 2],                 // RecTy
            6 => &[0, 0, 0],                 // Rec
            7 => &[0],                       // Proj
            8 => &[0, 0, 0],                 // Con
            9..=11 => &[0, 0],               // CofEq CofAnd CofOr
            12 => &[0],                      // PrfType
            13..=15 => &[1],                 // Bind ILam CLam
            16 => &[0, 1],                   // LamP
            17 => &[1],                      // Ext
            18 => &[0, 0],                   // ExtBody
            19 => &[1],                      // ExtLam
            20 => &[0, 0],                   // ExtApp e r
            21 => &[0, 0, 0],                // SubTy
            22 => &[0],                      // InS
            23 => &[0],                      // OutS
            24 => &[0, 0, 0, 0],             // Sys
            25 | 26 => &[0, 0, 1, 0],        // Coe FCoe
            27 => &[0, 0, 1, 0, 0],          // TCoe
            28 => &[0, 0, 0, 0, 0, 1, 0, 1], // HCom, two tubes
            29 => &[0, 0, 0, 0],             // V
            30 => &[0, 0, 0, 0, 0, 0],       // VIn
            31 => &[0, 0, 0, 0, 0],          // VProj
            32 => &[0, 0, 0, 0, 0, 1, 0],    // Box, one side
            33 => &[0, 0, 0, 0, 0, 1],       // Cap, one tube
            _ => &[0, 0, 0, 0],              // Coe whose line is not written as a Bind node
        }
    }

    fn build(ts: &Terms, form: u64, k: &[TmId]) -> TmId {
        let (x, y, z) = (ts.name("x"), ts.name("y"), ts.name("z"));
        let bind = |b: TmId| ts.add(Tm::Bind(x, b));
        let c = ConRef {
            data: DataId(0),
            con: 0,
        };
        match form {
            0 => ts.add(Tm::Pi(x, k[0], k[1])),
            1 => ts.add(Tm::Lam(x, k[0])),
            2 => ts.add(Tm::App(k[0], k[1])),
            3 => ts.add(Tm::Let(x, k[0], k[1], k[2])),
            4 => ts.add(Tm::The(k[0], k[1])),
            5 => ts.add(Tm::RecTy(ts.fields(&[(x, k[0]), (y, k[1]), (z, k[2])]))),
            6 => ts.add(Tm::Rec(ts.fields(&[(x, k[0]), (y, k[1]), (z, k[2])]))),
            7 => ts.add(Tm::Proj(k[0], y)),
            8 => ts.add(Tm::Con(c, ts.args(k))),
            9 => ts.add(Tm::CofEq(k[0], k[1])),
            10 => ts.add(Tm::CofAnd(k[0], k[1])),
            11 => ts.add(Tm::CofOr(k[0], k[1])),
            12 => ts.add(Tm::PrfType(k[0])),
            13 => ts.add(Tm::Bind(x, k[0])),
            14 => ts.add(Tm::ILam(x, k[0])),
            15 => ts.add(Tm::CLam(x, k[0])),
            16 => ts.add(Tm::LamP(k[0], k[1])),
            17 => ts.add(Tm::Ext(x, k[0])),
            18 => ts.add(Tm::ExtBody(k[0], k[1])),
            19 => ts.add(Tm::ExtLam(x, k[0])),
            20 => ts.add(Tm::ExtApp(ts.args(&[k[0], k[1]]))),
            21 => ts.add(Tm::SubTy(k[0], k[1], k[2])),
            22 => ts.add(Tm::InS(k[0])),
            23 => ts.add(Tm::OutS(k[0])),
            24 => ts.add(Tm::Sys(ts.args(k))),
            25 => {
                let l = bind(k[2]);
                ts.add(Tm::Coe(k[0], k[1], l, k[3]))
            }
            26 => {
                let l = bind(k[2]);
                ts.add(Tm::FCoe(k[0], k[1], l, k[3]))
            }
            27 => {
                let l = bind(k[2]);
                ts.add(Tm::TCoe(ts.args(&[k[0], k[1], l, k[3], k[4]])))
            }
            28 => {
                let (a, b) = (bind(k[5]), bind(k[7]));
                ts.add(Tm::HCom(
                    ts.args(&[k[0], k[1], k[2], k[3], k[4], a, k[6], b]),
                ))
            }
            29 => ts.add(Tm::V(k[0], k[1], k[2], k[3])),
            30 => ts.add(Tm::VIn(ts.args(k))),
            31 => ts.add(Tm::VProj(ts.args(k))),
            32 => {
                let l = bind(k[5]);
                ts.add(Tm::Box(ts.args(&[k[0], k[1], k[2], k[3], k[4], l, k[6]])))
            }
            33 => {
                let l = bind(k[5]);
                ts.add(Tm::Cap(ts.args(&[k[0], k[1], k[2], k[3], k[4], l])))
            }
            _ => ts.add(Tm::Coe(k[0], k[1], k[2], k[3])),
        }
    }

    /// A random tree over every form that has children, nothing shared, of a few times `size` nodes.
    /// One child takes most of the size, so the trees are deep. A variable is bound in the tree or one
    /// of four free ones, and is written with the index `var` gives for (its index, the binders it
    /// stands under by [`binders_of`]).
    fn random_tree(
        ts: &Terms,
        seed: &mut u64,
        size: u32,
        under: u32,
        var: &dyn Fn(u32, u32) -> u32,
    ) -> TmId {
        let mut next = |n: u64| {
            *seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (*seed >> 33) % n
        };
        if size <= 1 {
            return match next(14) {
                0 => ts.add(Tm::Type(ts.level(Level::constant(0)))),
                1 => ts.add(Tm::I0),
                2 => ts.add(Tm::I1),
                3 => ts.add(Tm::IType),
                4 => ts.add(Tm::CofType),
                5 => ts.add(Tm::CofTop),
                6 => ts.add(Tm::CofBot),
                7 => ts.add(Tm::Prf),
                8 => ts.add(Tm::Meta(MetaId(0))),
                _ => ts.add(Tm::Var(Ix(var(next(u64::from(under) + 4) as u32, under)))),
            };
        }
        let form = next(FORMS);
        let binders = binders_of(form);
        let n = binders.len() as u32;
        let big = next(u64::from(n)) as usize;
        let sizes: Vec<u32> = (0..binders.len())
            .map(|k| match k == big {
                true => size.saturating_sub(n).max(1),
                false => 1 + next(u64::from((size - 1).min(3))) as u32,
            })
            .collect();
        let kids: Vec<TmId> = (binders.iter().zip(sizes))
            .map(|(&b, s)| random_tree(ts, seed, s, under + b, var))
            .collect();
        build(ts, form, &kids)
    }

    fn hash(ts: &Terms, t: TmId) -> crate::hash::Digest {
        crate::digest::hash_term(ts, &AnyNames, t)
    }

    /// A tree shifted has the content hash of the same tree built with its variables already
    /// raised, by the test's own count of the binders each stands under. Shifting adds a node for
    /// each of the tree's but the leaves it keeps.
    #[test]
    fn shifting_a_tree_gives_the_tree_with_its_free_variables_raised() {
        let ts = Terms::new();
        for round in 0..1_600u32 {
            let (size, cutoff, by) = (1 + round % 70, round % 4, 1 + round % 3);
            let t = random_tree(&ts, &mut u64::from(round), size, 0, &|i, _| i);
            let raised = std::cell::Cell::new(0);
            let first = ts.len();
            let expected = random_tree(&ts, &mut u64::from(round), size, 0, &|i, under| {
                if i < under + cutoff {
                    return i;
                }
                raised.set(raised.get() + 1);
                i + by
            });
            let inner = (first..ts.len())
                .filter(|&n| !ts.children(TmId(n as u32)).is_empty())
                .count();
            let before = ts.len();
            let shifted = ts.shift(t, cutoff, by);
            assert_eq!(hash(&ts, shifted), hash(&ts, expected), "round {round}");
            assert_eq!(ts.len() - before, inner + raised.get(), "round {round}");
        }
    }

    /// What `shift` keeps is the same node, at the root or under one: every leaf (a literal aside,
    /// which needs a registry) but a variable at or above the cutoff, and anything at all when `by`
    /// is 0. A node that could have children and has none is rebuilt.
    #[test]
    fn what_shifting_keeps_is_the_same_node() {
        let ts = Terms::new();
        let ls = ts.level_args(&[]);
        let (data, con) = (DataId(0), 0);
        let (s, c) = (SortRef { data, sort: 0 }, ConRef { data, con });
        let kept = [
            ts.add(Tm::Var(Ix(0))),
            ts.add(Tm::Def(DefId(0), ls)),
            ts.add(Tm::Type(ts.level(Level::constant(0)))),
            ts.add(Tm::Meta(MetaId(0))),
            ts.add(Tm::DataTy(s, ls)),
            ts.add(Tm::Elim(s, ls)),
            ts.add(Tm::PathCon(c, ls)),
            ts.add(Tm::RecordTy(RecordId(0), ls)),
            ts.add(Tm::IType),
            ts.add(Tm::I0),
            ts.add(Tm::I1),
            ts.add(Tm::CofType),
            ts.add(Tm::CofTop),
            ts.add(Tm::CofBot),
            ts.add(Tm::Prf),
        ];
        for &leaf in &kept {
            assert_eq!(ts.shift(leaf, 1, 2), leaf, "{:?}", ts.get(leaf));
        }
        let over_them = ts.add(Tm::Con(c, ts.args(&kept)));
        assert_eq!(ts.children(ts.shift(over_them, 1, 2)), kept);
        assert_eq!(ts.shift(over_them, 0, 0), over_them);
        // a variable as the root: below, at and above the cutoff
        for (i, raised) in [(1, 1), (2, 5), (3, 6)] {
            let v = ts.add(Tm::Var(Ix(i)));
            assert_eq!(ts.get(ts.shift(v, 2, 3)), Tm::Var(Ix(raised)));
        }
        for childless in [
            Tm::Con(c, ts.args(&[])),
            Tm::RecTy(ts.fields(&[])),
            Tm::Rec(ts.fields(&[])),
            Tm::Sys(ts.args(&[])),
        ] {
            let t = ts.add(childless);
            let shifted = ts.shift(t, 0, 1);
            assert_ne!(shifted, t, "{childless:?}");
            assert_eq!(hash(&ts, shifted), hash(&ts, t), "{childless:?}");
        }
    }

    /// A cache's hash tells a term that shares a subterm from one that repeats it, and `shift`
    /// repeats: a shared subterm is rebuilt once per use.
    #[test]
    fn a_shared_subterm_is_shifted_once_per_use() {
        let ts = Terms::new();
        // v0 v1 v2 v0 …: every leaf is raised, so nothing of the input is left in the output to share
        let copy = || {
            (1..20).fold(ts.add(Tm::Var(Ix(0))), |f, k| {
                ts.add(Tm::App(f, ts.add(Tm::Var(Ix(k % 3)))))
            })
        };
        let (shared, one, other) = (copy(), copy(), copy());
        let sharing = ts.shift(ts.add(Tm::App(shared, shared)), 0, 1);
        let repeating = ts.shift(ts.add(Tm::App(one, other)), 0, 1);
        let as_stored =
            |t| crate::digest::hash_term(&ts, &crate::digest::BoundNamesToo(&AnyNames), t);
        assert_eq!(as_stored(sharing), as_stored(repeating));
    }

    /// Flat source makes a binder group a nest as deep as it is long, and an application a spine
    /// likewise, and a front end hands either to `pathp` as an endpoint before anything has refused
    /// it for its depth.
    #[test]
    fn a_term_nested_a_million_deep_is_shifted_on_a_small_stack() {
        const DEEP: u32 = 1_000_000;
        std::thread::Builder::new()
            .stack_size(256 << 10)
            .spawn(|| {
                let ts = Terms::new();
                let (x, type0) = (ts.name("x"), ts.add(Tm::Type(ts.level(Level::constant(0)))));
                // (x … : Type 0) → v, v the nearest variable free in the whole
                let group = (0..DEEP).fold(ts.add(Tm::Var(Ix(DEEP))), |b, _| {
                    ts.add(Tm::Pi(x, type0, b))
                });
                let mut at = ts.shift(group, 0, 1);
                while let Tm::Pi(_, _, b) = ts.get(at) {
                    at = b;
                }
                assert_eq!(ts.get(at), Tm::Var(Ix(DEEP + 1)));
                // v Type 0 … Type 0
                let spine =
                    (0..DEEP).fold(ts.add(Tm::Var(Ix(0))), |f, _| ts.add(Tm::App(f, type0)));
                let mut at = ts.shift(spine, 0, 1);
                while let Tm::App(f, _) = ts.get(at) {
                    at = f;
                }
                assert_eq!(ts.get(at), Tm::Var(Ix(1)));
                ts.pathp(x, type0, group, spine);
            })
            .expect("a thread")
            .join()
            .expect("the thread's assertions hold");
    }

    #[test]
    fn names_are_interned() {
        let ts = Terms::new();
        let a = ts.name("x");
        let b = ts.name("y");
        assert_ne!(a, b);
        assert_eq!(ts.name("x"), a);
        assert_eq!(&*ts.name_str(b), "y");
    }

    #[test]
    #[should_panic(expected = "names nothing in this arena")]
    fn forward_references_are_refused() {
        let ts = Terms::new();
        let x = ts.add(Tm::Var(Ix(0)));
        // TmId(1) does not exist yet: an App mentioning it cannot be built, so no cycle can.
        let bogus = TmId(x.0 + 1);
        ts.add(Tm::App(x, bogus));
    }

    /// The name and the level that another arena issued next are one past this arena's end.
    #[test]
    fn a_name_or_level_one_past_the_end_is_refused() {
        use std::panic::{AssertUnwindSafe, catch_unwind};
        let (ours, theirs) = (Terms::new(), Terms::new());
        let (x, l) = (theirs.name("next"), theirs.level(Level::constant(9)));
        let body = ours.add(Tm::I0);
        assert!(catch_unwind(AssertUnwindSafe(|| ours.add(Tm::Lam(x, body)))).is_err());
        assert!(catch_unwind(AssertUnwindSafe(|| ours.add(Tm::Type(l)))).is_err());
        assert!(catch_unwind(AssertUnwindSafe(|| ours.level_args(&[l]))).is_err());
    }

    /// `settle` publishes a run whole, the node it names only once its segment is closed: a task's
    /// arena then sees the run and not the node, and the first read of that node is refused in words.
    #[test]
    #[should_panic(expected = "of which this arena sees")]
    fn a_node_that_a_published_run_names_and_the_task_arena_does_not_hold_is_not_read() {
        let driver = Terms::new();
        let unpublished = driver.add(Tm::I0);
        let run = driver.args(&[unpublished, unpublished]);
        driver.settle();
        let task = Terms::over(driver.shared());
        assert_eq!(
            task.final_lengths()[0] as u32,
            unpublished.0,
            "the node is not the task's to see"
        );
        let sys = task.add(Tm::Sys(run));
        task.get(task.children(sys)[0]);
    }

    /// An honest node whose run is then cut away under it and filled again, naming a later node
    /// (done on the table itself: no public call cuts a run under a node it keeps).
    fn a_node_made_to_name_a_later_term(ts: &Terms) -> (TmId, TmId) {
        let older = ts.add(Tm::I0);
        let run = ts.args(&[older, older]);
        let node = ts.add(Tm::Sys(run));
        let later = ts.add(Tm::I1);
        ts.cut_argument_runs_from(run);
        assert_eq!(
            ts.args(&[older, later]),
            run,
            "the same run is issued again with other contents"
        );
        assert_eq!(ts.children(node), vec![older, later]);
        (node, later)
    }

    #[test]
    #[should_panic(expected = "which is not an OLDER term")]
    fn a_walk_refuses_a_node_that_names_a_later_term() {
        let ts = Terms::new();
        let (node, _) = a_node_made_to_name_a_later_term(&ts);
        ts.for_each_reachable(&[node], |_, _| {});
    }

    #[test]
    fn children_before_parents_is_accepted() {
        let ts = Terms::new();
        let l0 = ts.level(Level::constant(0));
        let ty = ts.add(Tm::Type(l0));
        let x = ts.name("x");
        let v = ts.add(Tm::Var(Ix(0)));
        let lam = ts.add(Tm::Lam(x, v));
        let pi = ts.add(Tm::Pi(x, ty, ty));
        let the = ts.add(Tm::The(pi, lam));
        assert_eq!(ts.get(the), Tm::The(pi, lam));
        assert_eq!(ts.len(), 5);
    }

    /// References hash by name; these terms mention no admitted item.
    struct NoRefs;
    impl crate::digest::RefNames for NoRefs {
        fn ext_name(&self, _: crate::native::ExtIx) -> &'static str {
            unreachable!()
        }
        fn def_name(&self, _: DefId) -> Arc<str> {
            unreachable!()
        }
        fn sort_name(&self, _: SortRef) -> Arc<str> {
            unreachable!()
        }
        fn con_key(&self, _: ConRef) -> (Arc<str>, Arc<str>) {
            unreachable!()
        }
        fn record_name(&self, _: RecordId) -> Arc<str> {
            unreachable!()
        }
    }

    /// `Π (x : Type ℓ). record { f : x; g : Con-free system }` — a term touching every side
    /// table (a level, names, a field run, an argument run), built the same way in any arena.
    fn sample(ts: &Terms, l: Level) -> TmId {
        let ty = ts.add(Tm::Type(ts.level(l)));
        let x = ts.add(Tm::Var(Ix(0)));
        let sys = ts.add(Tm::Sys(ts.args(&[ts.add(Tm::CofTop), x])));
        let rec = ts.add(Tm::RecTy(
            ts.fields(&[(ts.name("f"), x), (ts.name("g"), sys)]),
        ));
        ts.add(Tm::Pi(ts.name("x"), ty, rec))
    }

    /// A scratch arena over the shared arena reads what the driver published, numbers its own
    /// entries in scratch ids, may name what is published, resolves interned names and levels
    /// shared-first, and leaves hashes and printing of a term unchanged by which side of the
    /// boundary it is on.
    #[test]
    fn scratch_over_the_shared_arena() {
        use crate::digest::hash_term;
        use crate::print::Printer;
        // the driver builds, closes and settles (publishes)
        let root = Terms::new();
        assert!(!root.is_scratch());
        let in_base = sample(&root, Level::constant(0));
        let base_len = root.len();
        let hash_before = hash_term(&root, &NoRefs, in_base);
        // (a session of its own, which is dropped with the test: leaked, each of three kept its whole arena)
        let globals = crate::Globals::on(crate::StackBudget::UNLIMITED);
        let text_before =
            Printer::new(&root, globals.items(), crate::StackBudget::UNLIMITED).term(&[], in_base);
        let f_name = root.name("f");
        let l0 = root.level(Level::constant(0));
        root.close_block(&[in_base]);
        root.settle();
        assert_eq!(root.shared().len(), base_len);

        // an empty scratch over it: everything published is there, unchanged
        let ts = Terms::over(root.shared());
        assert!(ts.is_scratch());
        assert_eq!(ts.final_lengths()[0], base_len);
        assert_eq!(hash_term(&ts, &NoRefs, in_base), hash_before);
        assert_eq!(
            Printer::new(&ts, globals.items(), crate::StackBudget::UNLIMITED).term(&[], in_base),
            text_before
        );
        // interning is shared-first: an existing name or level keeps its shared id
        assert_eq!(ts.name("f"), f_name);
        assert_eq!(ts.level(Level::constant(0)), l0);
        for s in FIXED_NAMES {
            assert!(ts.name(s).0 < f_name.0, "fixed names are pre-interned");
        }
        // new entries get scratch ids, in every table
        let l7 = ts.level(Level::constant(7));
        assert!(l7.0 >= SCRATCH);
        assert_eq!(ts.get_level(l7), Level::constant(7));
        let fresh = ts.name("fresh");
        assert!(fresh.0 >= SCRATCH);
        assert_eq!(&*ts.name_str(fresh), "fresh");
        // a scratch copy of the same term hashes and prints as the published one does
        let in_scratch = sample(&ts, Level::constant(0));
        assert!(in_scratch.0 >= SCRATCH);
        assert_eq!(hash_term(&ts, &NoRefs, in_scratch), hash_before);
        assert_eq!(
            Printer::new(&ts, globals.items(), crate::StackBudget::UNLIMITED).term(&[], in_scratch),
            text_before
        );
        // a scratch node may name a published one (never the reverse), through a plain child and
        // through a run
        let app = ts.add(Tm::App(in_base, in_scratch));
        assert_eq!(ts.get(app), Tm::App(in_base, in_scratch));
        let mixed = ts.add(Tm::Sys(ts.args(&[in_base, in_scratch])));
        assert_eq!(
            ts.arg_vec(match ts.get(mixed) {
                Tm::Sys(a) => a,
                _ => unreachable!(),
            }),
            vec![in_base, in_scratch]
        );
        assert_eq!(ts.children(app), vec![in_base, in_scratch]);
        // the shared arena is untouched by all of this, and a second scratch over it has ids of its own
        assert_eq!(root.shared().len(), base_len);
        let other = Terms::over(root.shared());
        assert_eq!(other.final_lengths()[0], base_len);
        assert_ne!(
            other.level(Level::constant(7)),
            l7,
            "a scratch id is issued once"
        );
        // and the driver, holding its writers throughout, still reads and builds
        assert_eq!(root.get(in_base), ts.get(in_base));
        let more = root.add(Tm::App(in_base, in_base));
        assert_eq!(
            more.0 as usize, base_len,
            "the driver numbers on from what it wrote"
        );
    }

    /// The driver builds and settles (as around a load), a task reads meanwhile, the driver builds
    /// on: every id denotes what it did throughout, and numbering continues.
    #[test]
    fn settle_then_build_on_keeps_every_id() {
        let root = Terms::new();
        let x = root.name("x");
        let l0 = root.level(Level::constant(0));
        let ty = root.add(Tm::Type(l0));
        let v = root.add(Tm::Var(Ix(0)));
        let l1 = root.level(Level::constant(1));
        let y = root.name("y");
        let ty1 = root.add(Tm::Type(l1));
        let la = root.level_args(&[l1, l0]);
        let ar = root.args(&[ty, ty1, v]);
        let fs = root.fields(&[(x, ty), (y, ty1)]);
        let cof = root.add(Tm::CofTop);
        let sargs = root.args(&[cof, v]);
        let sys = root.add(Tm::Sys(sargs));
        let rec = root.add(Tm::RecTy(fs));
        let pi = root.add(Tm::Pi(y, ty, rec));
        let check = |t: &Terms, tag: &str| {
            assert_eq!(t.get(ty), Tm::Type(l0), "{tag}");
            assert_eq!(t.get(v), Tm::Var(Ix(0)), "{tag}");
            assert_eq!(t.get(ty1), Tm::Type(l1), "{tag}");
            assert_eq!(t.get(sys), Tm::Sys(sargs), "{tag}");
            assert_eq!(t.get(rec), Tm::RecTy(fs), "{tag}");
            assert_eq!(t.get(pi), Tm::Pi(y, ty, rec), "{tag}");
            assert_eq!(t.get_level(l0), Level::constant(0), "{tag}");
            assert_eq!(t.get_level(l1), Level::constant(1), "{tag}");
            assert_eq!(t.level(Level::constant(1)), l1, "{tag}");
            assert_eq!(t.level(Level::constant(0)), l0, "{tag}");
            assert_eq!(&*t.name_str(x), "x", "{tag}");
            assert_eq!(&*t.name_str(y), "y", "{tag}");
            assert_eq!(t.name("y"), y, "{tag}");
            assert_eq!(t.name("x"), x, "{tag}");
            for (i, s) in FIXED_NAMES.iter().enumerate() {
                assert_eq!(t.name(s).0 as usize, i, "{tag}");
            }
            assert_eq!(t.level_arg_id(la, 0), l1, "{tag}");
            assert_eq!(t.level_arg_id(la, 1), l0, "{tag}");
            assert_eq!(t.arg_vec(ar), vec![ty, ty1, v], "{tag}");
            assert_eq!(t.arg_vec(sargs), vec![cof, v], "{tag}");
            assert_eq!(t.field(fs, 0), (x, ty), "{tag}");
            assert_eq!(t.field(fs, 1), (y, ty1), "{tag}");
            assert_eq!(t.final_lengths()[0], 7, "{tag}");
        };
        check(&root, "driver, before");
        root.close_block(&[pi, sys]);
        root.settle();
        check(&root, "driver, settled");
        // a task's scratch over the shared arena sees exactly that
        let task = Terms::over(root.shared());
        check(&task, "task");
        drop(task);
        // the driver appends on: next ids continue
        let z = root.name("z");
        assert_eq!(z.0, y.0 + 1);
        let l2 = root.level(Level::constant(2));
        assert_eq!(l2.0, 2);
        let ty2 = root.add(Tm::Type(l2));
        assert_eq!(ty2.0, 7);
        root.close_block(&[ty2]);
        root.settle();
        let later = Terms::over(root.shared());
        assert_eq!(later.get(ty2), Tm::Type(l2));
        assert_eq!(later.name("z"), z);
        assert_eq!(later.level(Level::constant(2)), l2);
        assert_eq!(later.get(pi), Tm::Pi(y, ty, rec));
        assert_eq!(later.arg_vec(ar), vec![ty, ty1, v]);
        assert_eq!(later.field(fs, 1), (y, ty1));
        assert_eq!(later.level_arg_id(la, 0), l1);
    }

    /// A value the driver has interned but NOT yet settled is invisible to a task that starts
    /// meanwhile: the shared index names it, but at an id beyond the task's snapshot, so the task
    /// mints its own scratch id (it can never be handed the driver's) instead of reading an
    /// unpublished slot. After the driver settles, a new task finds the shared id.
    #[test]
    fn unsettled_interned_entries_are_invisible_to_tasks() {
        let root = Terms::new();
        let ln = root.level(Level::constant(41));
        let nm = root.name("unsettled");
        let early = Terms::over(root.shared());
        let ls = early.level(Level::constant(41));
        let ns = early.name("unsettled");
        assert!(ls.0 >= SCRATCH && ns.0 >= SCRATCH, "minted in scratch");
        assert_eq!(early.get_level(ls), Level::constant(41));
        assert_eq!(&*early.name_str(ns), "unsettled");
        root.settle();
        let late = Terms::over(root.shared());
        assert_eq!(
            (late.level(Level::constant(41)), late.name("unsettled")),
            (ln, nm)
        );
    }

    /// A level an arena has been asked for before gets the same id again: on the driver and on a
    /// task's arena, for a shared level and for one the task mints, with and without parameters.
    /// The arena's map holds one entry per level however often it is asked, nothing is minted
    /// twice. Another arena over the same snapshot gives a shared level the same id, and one it mints
    /// an id of its own.
    #[test]
    fn a_repeated_level_gets_the_same_id_from_the_arenas_own_map() {
        let root = Terms::new();
        let l3 = root.level(Level::constant(3));
        for _ in 0..4 {
            assert_eq!(root.level(Level::constant(3)), l3);
        }
        assert_eq!(root.write(|w| w.level_ids.len()), 1);
        assert_eq!(root.get_level(l3), Level::constant(3));
        root.settle();
        let ts = Terms::over(root.shared());
        assert!(ts.scratch.level_ids.borrow().is_empty());
        // a shared level, and one the task mints
        let shared = ts.level(Level::constant(3));
        assert_eq!(shared, l3);
        assert!(
            ts.scratch_is_empty(),
            "looking a shared level up mints nothing"
        );
        let minted = ts.level(Level::constant(9));
        assert!(minted.0 >= SCRATCH, "minted in scratch");
        for _ in 0..4 {
            assert_eq!(ts.level(Level::constant(3)), shared);
            assert_eq!(ts.level(Level::constant(9)), minted);
        }
        assert_eq!(ts.scratch.level_ids.borrow().len(), 2);
        assert_eq!(ts.scratch.levels.len(), 1, "and nothing is minted twice");
        assert_eq!(ts.get_level(minted), Level::constant(9));
        let other = Terms::over(root.shared());
        assert_ne!(
            other.level(Level::constant(9)),
            minted,
            "a scratch id is issued once"
        );
        assert_eq!(other.level(Level::constant(3)), shared);
        // the driver goes on finding its own levels after it has settled
        assert_eq!(root.level(Level::constant(3)), l3);
        // levels with parameters, one that fits inline and one that spills: built two ways, equal
        // as levels, one id each, on the driver and (after it settles) on a task
        use crate::level::LevelParam;
        let one = Level::param(LevelParam(0), 1);
        let two = one.max(&Level::param(LevelParam(1), 0));
        let two_again = Level::param(LevelParam(1), 0).max(&Level::param(LevelParam(0), 1));
        assert_eq!(two, two_again, "the premise: a normal form");
        let (i1, i2) = (root.level(one.clone()), root.level(two.clone()));
        assert_ne!(i1, i2);
        assert_eq!(
            (root.level(one.clone()), root.level(two_again.clone())),
            (i1, i2)
        );
        assert_eq!(root.get_level(i2), two);
        root.settle();
        let late = Terms::over(root.shared());
        assert_eq!((late.level(two_again), late.level(one)), (i2, i1));
        assert_eq!(late.level(two.clone()), i2);
        assert_eq!(late.get_level(i2), two);
    }

    /// `reset` forgets what a task's arena remembered. The driver holds levels 40 and 41
    /// unpublished, so a task mints 41 at a scratch id. After the driver publishes and the task is
    /// reset, that scratch id names nothing; the task must now answer 41 with the published id, as a
    /// fresh arena would.
    #[test]
    fn reset_forgets_the_levels_a_task_arena_remembered() {
        let root = Terms::new();
        let other = root.level(Level::constant(40));
        let published = root.level(Level::constant(41));
        let mut task = Terms::over(root.shared());
        let in_scratch = task.level(Level::constant(41));
        assert_eq!(task.level(Level::constant(41)), in_scratch, "remembered");
        assert_ne!(
            in_scratch, published,
            "the premise: a scratch id, not the driver's"
        );
        assert!(in_scratch.0 >= SCRATCH && other.0 < SCRATCH);
        root.settle();
        task.reset();
        let again = task.level(Level::constant(41));
        assert_eq!(
            again, published,
            "the published id, not the dead scratch id"
        );
        assert_eq!(task.get_level(again), Level::constant(41));
        assert_eq!(
            again,
            Terms::over(root.shared()).level(Level::constant(41)),
            "as a fresh arena over the same snapshot"
        );
    }

    /// After a reset a task mints under new ids and remembers nothing of the old ones, and a shared
    /// level keeps its shared id.
    #[test]
    fn after_a_reset_a_level_is_minted_again_under_a_new_id() {
        let root = Terms::new();
        let shared = root.level(Level::constant(1));
        root.settle();
        let mut task = Terms::over(root.shared());
        task.reset();
        let a = task.level(Level::constant(7));
        assert_eq!(task.level(Level::constant(7)), a);
        assert_eq!(task.level(Level::constant(1)), shared);
        assert!(a.0 >= SCRATCH);
        task.reset();
        let b = task.level(Level::constant(7));
        assert!(
            b.0 >= SCRATCH && b != a,
            "minted again, under an id never used before"
        );
        assert_eq!(task.level(Level::constant(7)), b);
        assert_eq!(task.level(Level::constant(1)), shared);
        assert_eq!(task.get_level(b), Level::constant(7));
    }

    /// Under an address-space limit the arena fits a quarter of it, and one that is larger by a sixtieth does not (the loop's step is a sixty-fourth).
    #[test]
    fn a_capacity_fits_a_quarter_of_the_limit_and_wastes_little() {
        for quarter in [2usize << 30, 3 << 30, 18 << 30] {
            let cap = ArenaCapacity::for_address_space(Some(4 * quarter));
            let larger = ArenaCapacity::with_nodes(cap.nodes + cap.nodes / 60);
            assert!(cap.reserved_bytes() <= quarter, "{quarter}: {cap:?}");
            assert!(larger.reserved_bytes() > quarter, "{quarter}: {cap:?}");
        }
        assert_eq!(ArenaCapacity::for_address_space(Some(0)).nodes, 1 << 16);
    }

    /// The default arena: LARGE with no address-space limit, what fits a quarter of one
    /// otherwise, never above LARGE. A session opened under `Limits::on`'s limits reserves it, and one
    /// that was given a size reserves that.
    #[test]
    fn the_default_arena_follows_the_process_address_space() {
        assert_eq!(ArenaCapacity::for_address_space(None), ArenaCapacity::LARGE);
        let eight_gb = ArenaCapacity::for_address_space(Some(8_000_000usize * 1024));
        // (far more than the largest of the five projects that the gate checks: 12.8 M)
        assert!(eight_gb.nodes < ArenaCapacity::LARGE.nodes && eight_gb.nodes > 50_000_000);
        assert_eq!(
            ArenaCapacity::for_address_space(Some(1usize << 46)),
            ArenaCapacity::LARGE
        );
        assert_eq!(
            ArenaCapacity::for_this_process(),
            ArenaCapacity::for_address_space(crate::address_space_limit())
        );
        let reserved = |g: crate::Globals| g.terms().shared().capacity();
        assert_eq!(
            reserved(crate::Globals::on(crate::StackBudget::UNLIMITED)),
            ArenaCapacity::for_this_process()
        );
        let small = crate::store::Limits::on(crate::StackBudget::UNLIMITED)
            .with_arena(ArenaCapacity::SMALL);
        assert_eq!(
            reserved(crate::Globals::with_limits(small)),
            ArenaCapacity::SMALL
        );
    }

    #[test]
    fn a_name_that_an_unwinding_left_in_the_index_keeps_one_id() {
        let mut one = Terms::new();
        let other = one.hand();
        let left = one.names_len() as u32;
        let unwinds = || {
            one.write(|w| {
                let off = w.name_bytes.extend_from_slice(b"new").expect("room") as u32;
                w.names.push(Span32 { off, len: 3 }).expect("room");
                w.name_values.push("new".into());
                assert!(w.name_ix.insert(hash_of("new"), left).is_ok());
                std::panic::resume_unwind(Box::new(()))
            })
        };
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(unwinds)).is_err());
        assert_eq!([other.name("new"), one.name("new")], [Name(left); 2]);
    }

    /// What is charged as steps goes by these counts, so another hand's writes must not move them.
    #[test]
    fn a_hand_counts_only_what_it_wrote() {
        let mut one = Terms::new();
        let a = sample(&one, Level::constant(0));
        let before = (one.nodes_written(), one.run_entries());
        let other = one.hand();
        assert_eq!((one.nodes_written(), one.run_entries()), before);
        let theirs = (other.nodes_written(), other.run_entries());
        other.add(Tm::Sys(other.args(&[a, a, a, a])));
        one.add(Tm::Sys(one.args(&[a, a])));
        other.add(Tm::App(a, a));
        let added = |ts: &Terms, from: (usize, usize)| {
            (ts.nodes_written() - from.0, ts.run_entries() - from.1)
        };
        assert_eq!(
            (added(&one, before), added(&other, theirs)),
            ((1, 2), (2, 4))
        );
    }

    /// A hand draws from counters of its own, so what it writes spends none of the session's ids. It issues none of its own twice.
    #[test]
    fn a_hand_counts_its_scratch_ids_by_itself() {
        let mut one = Terms::new();
        let other = one.hand();
        let in_a_region = |ts: &Terms| {
            let _region = ts.scratch();
            ts.add(Tm::I0).0
        };
        let theirs = [0; 3].map(|_| in_a_region(&other));
        assert_eq!(theirs, [SCRATCH, SCRATCH + 1, SCRATCH + 2]);
        assert_eq!(in_a_region(&one), SCRATCH);
    }

    /// What is published is what was SETTLED: a task's snapshot taken while the driver holds an
    /// open segment above its last closed block sees the block, not the segment, which is published
    /// once it is closed in its turn.
    #[test]
    fn settle_publishes_closed_blocks_not_the_open_segment() {
        let root = Terms::new();
        let a = sample(&root, Level::constant(0));
        root.close_block(&[a]);
        root.settle();
        let published = root.shared().len();
        // an open segment (a candidate under construction)
        let b = root.add(Tm::App(a, a));
        root.settle();
        assert_eq!(
            root.shared().len(),
            published,
            "the open segment stays unpublished"
        );
        let task = Terms::over(root.shared());
        assert_eq!(task.final_lengths()[0], published);
        drop(task);
        root.close_block(&[b]);
        root.settle();
        let task = Terms::over(root.shared());
        assert_eq!(task.get(b), Tm::App(a, a));
    }

    /// What a driver over a shared arena of capacity `cap` raises while `fill` builds in it.
    fn refusal_of(
        cap: ArenaCapacity,
        fill: impl FnOnce(&Terms),
    ) -> crate::store::ResourceLimitExceeded {
        let ts = Terms::with_capacity(cap).expect("a small arena is reserved");
        crate::store::catch_resource_limit(|| fill(&ts)).expect_err("the arena fills")
    }

    /// Each run table has the node table's room. With less, a session whose
    /// terms are trees of constructors, where nearly every node is some constructor's argument, meets the table of arguments with
    /// nodes to spare. Here each new node is the one argument of the next, as in such a tree: it is the nodes that fill.
    #[test]
    fn in_a_tree_of_constructors_the_nodes_fill_before_the_arguments() {
        for cap in [
            ArenaCapacity::LARGE,
            ArenaCapacity::SMALL,
            ArenaCapacity::with_nodes(1 << 16),
        ] {
            assert_eq!(cap.runs, cap.nodes, "{cap:?}");
        }
        let full = refusal_of(ArenaCapacity::with_nodes(1 << 16), |ts| {
            let suc = ConRef {
                data: DataId(0),
                con: 1,
            };
            let mut t = ts.add(Tm::Type(ts.level(Level::constant(0))));
            loop {
                t = ts.add(Tm::Con(suc, ts.args(&[t])));
            }
        });
        assert_eq!(
            full.resource,
            crate::store::Resource::TermArena(ArenaFull::Table {
                table: ArenaTable::Nodes,
                entries: 1 << 16,
            })
        );
    }

    /// A run table that fills before the node table is the one the refusal names, with its own
    /// capacity: here the argument table has room for eight entries and the node table for 2¹⁶,
    /// one of them used. The whole message is pinned: it is all that a user whose session stops
    /// this way sees.
    #[test]
    fn a_full_run_table_is_named_with_its_own_capacity() {
        let cap = ArenaCapacity {
            nodes: 1 << 16,
            runs: 8,
            interned: 1 << 10,
        };
        let full = refusal_of(cap, |ts| {
            let ty = ts.add(Tm::Type(ts.level(Level::constant(0))));
            // two runs of three fit; the third would pass eight entries
            for _ in 0..3 {
                ts.args(&[ty, ty, ty]);
            }
        });
        assert_eq!(
            full,
            crate::store::ResourceLimitExceeded {
                resource: crate::store::Resource::TermArena(ArenaFull::Table {
                    table: ArenaTable::Args,
                    entries: 8,
                }),
                bytes: 0,
                limit: 1 << 16,
                steps: 0,
            }
        );
        assert_eq!(
            crate::words::in_words(&full).to_string(),
            "the session's term arena is full: its table of arguments (constructors' arguments \
             and the operands of cubical operations) has no room for more in the 8 entries \
             reserved for it, so what was being elaborated or checked is refused — \
             re-run with the `antt` command's `--arena-nodes N` set well above this session's \
             N, 65536: the command sizes every table of the arena from N (N reserves address \
             space, not memory). A library caller: a larger \
             `ArenaCapacity` in `Limits::arena`, by `with_nodes(N)` or by the field that sizes \
             this table"
        );
    }

    /// Each table a term can fill, other than the argument table, which the test above pins, is
    /// named when it is the one that fills (the two literal tables aside).
    #[test]
    fn each_full_table_is_the_one_named() {
        use crate::level::LevelParam;
        let roomy = ArenaCapacity {
            nodes: 1 << 16,
            runs: 1 << 12,
            interned: 1 << 10,
        };
        let named = |cap: ArenaCapacity, fill: &dyn Fn(&Terms)| {
            let full = refusal_of(cap, fill);
            assert_eq!((full.bytes, full.steps), (0, 0));
            assert_eq!(
                full.limit, cap.nodes as u64,
                "the node figure, whichever filled"
            );
            match full.resource {
                crate::store::Resource::TermArena(ArenaFull::Table { table, entries }) => {
                    let said = crate::words::in_words(&full).to_string();
                    let part = format!(
                        "arena is full: its {} has no room for more in the {entries} entries reserved",
                        crate::words::plain(table)
                    );
                    assert!(said.contains(&part), "{said}");
                    (table, entries)
                }
                other => panic!("{other:?}"),
            }
        };
        let ty = |ts: &Terms| ts.add(Tm::Type(ts.level(Level::constant(0))));
        // the node table: four nodes fit
        let four_nodes = ArenaCapacity { nodes: 4, ..roomy };
        let fill = |ts: &Terms| {
            let t = ty(ts);
            for _ in 0..4 {
                ts.add(Tm::App(t, t));
            }
        };
        assert_eq!(named(four_nodes, &fill), (ArenaTable::Nodes, 4));
        // the other two run tables: eight entries each, filled by runs of three
        let eight_runs = ArenaCapacity { runs: 8, ..roomy };
        let fill = |ts: &Terms| {
            let (f, t) = (ts.name("x"), ty(ts));
            for _ in 0..3 {
                ts.fields(&[(f, t), (f, t), (f, t)]);
            }
        };
        assert_eq!(named(eight_runs, &fill), (ArenaTable::Fields, 8));
        let fill = |ts: &Terms| {
            let l = ts.level(Level::constant(0));
            for _ in 0..3 {
                ts.level_args(&[l, l, l]);
            }
        };
        assert_eq!(named(eight_runs, &fill), (ArenaTable::LevelArgs, 8));
        // the interned tables: sixteen levels and sixteen names (some taken by the kernel's
        // fixed names), with payload tables of 256 numbers and of 256 bytes
        let sixteen_interned = ArenaCapacity {
            interned: 16,
            ..roomy
        };
        let fill = |ts: &Terms| {
            for n in 0..17 {
                ts.level(Level::constant(n));
            }
        };
        assert_eq!(named(sixteen_interned, &fill), (ArenaTable::Levels, 16));
        // (a level over nine parameters is nineteen numbers: the fourteenth passes 256)
        let fill = |ts: &Terms| {
            for n in 0..14 {
                let wide = (0..9).fold(Level::constant(n), |l, p| {
                    l.max(&Level::param(LevelParam(p), n))
                });
                ts.level(wide);
            }
        };
        assert_eq!(
            named(sixteen_interned, &fill),
            (ArenaTable::LevelAtoms, 256)
        );
        let fill = |ts: &Terms| {
            for n in 0..17 {
                ts.name(&format!("n{n}"));
            }
        };
        assert_eq!(named(sixteen_interned, &fill), (ArenaTable::Names, 16));
        // (the third name of a hundred bytes passes 256)
        let fill = |ts: &Terms| {
            for c in ["a", "b", "c"] {
                ts.name(&c.repeat(100));
            }
        };
        assert_eq!(named(sixteen_interned, &fill), (ArenaTable::NameBytes, 256));
    }

    #[test]
    fn more_nodes_bring_no_less_room_for_literals() {
        let room = |nodes| ArenaCapacity::with_nodes(nodes).literal_bytes(false);
        let large = ArenaCapacity::LARGE;
        assert_eq!(room(large.nodes), large.literal_bytes(false));
        assert_eq!(ArenaCapacity::for_address_space(Some(80 << 30)), large);
        assert_eq!(
            [large.nodes / 2, large.nodes, large.nodes / 2 * 3].map(room),
            [1 << 27, 1 << 33, 3 << 32]
        );
    }

    /// A refused commit and the id space have their own words and name no table.
    #[test]
    fn two_refusals_name_no_table() {
        use crate::store::{Resource, ResourceLimitExceeded};
        let says = |how: ArenaFull, limit: u64| {
            crate::words::in_words(&ResourceLimitExceeded {
                resource: Resource::TermArena(how),
                bytes: 0,
                limit,
                steps: 0,
            })
            .to_string()
        };
        assert!(says(ArenaFull::Commit, 0).starts_with(
            "the operating system would not commit more memory to the session's term arena"
        ));
        assert!(says(ArenaFull::IdSpace, u64::from(u32::MAX)).starts_with(
            "this session has built as many terms as the checker can address (4294967295 \
                 entries in one of its term tables)"
        ));
    }
}
