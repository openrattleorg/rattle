// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Native extensions — the kernel's side of `--allow-native-ext`.
//!
//! **What an extension owes stands in one place: `docs/native-extensions.md`.** Where a comment here and that page differ, the page
//! is meant, and the comment is to be mended.
//!
//! A native extension is a Rust value, compiled into the binary, that will give one data type
//! declared in an ordinary checked module (`Prim/Native/<Name>.antt`) a native representation of
//! its closed canonical forms and native computation of some of its operations on those forms —
//! naturals of any size (`nat`), lists with a native spine (`list`). The design: every extension satisfies a
//! `NativeExtension` interface, part of which is a name; a flag `--allow-native-ext ext1,ext2,...`
//! enables them, and its `--help` text shows all available extension names; the master map of
//! extensions makes sure the names don't collide, by inserting and unwrapping the optional old value.
//!
//! What exists of that design: the trait's IDENTITY (a name, the extensions it requires, one
//! line of description), the registry of everything compiled in ([`NativeRegistry`], built once
//! by the binary from the implementing crate's immutable list, which the binary names once, and
//! handed down from there — nothing reaches for a global), the set a session has enabled and the
//! sorts bound to it ([`NativeSet`], [`NativeBindings`], fields of the session's tables), and
//! SCALAR LITERALS ([`ScalarLiterals`]): an extension
//! that contributes them names the checked data type they inhabit and supplies peel / print /
//! parse / is_canonical over opaque canonical byte strings; the term arena interns the payloads, and
//! a kernel peels a literal into the constructor term it abbreviates wherever a rule
//! matches on a constructor; a constructor applied to literals folds back into one, and a
//! definition bound as one of the extension's OPERATIONS takes the extension's answer when its
//! arguments are literals. Still to come: sequence
//! literals for lists. Three shipped extensions bind a sort: `nat`, `char` and `string` (crates/antt-native).
//!
//! The trait lives here; its implementations live in `crates/antt-native`, where their dependencies go.

use crate::error::{Error, ErrorKind};
use std::collections::BTreeMap;
use std::fmt;

/// One native extension, as the kernel and the command line know it. Implementations are
/// stateless values (unit structs in `antt-native`): `Send + Sync`, shared by reference between
/// every task and thread of a session, never holding anything a task produced.
pub trait NativeExtension: Send + Sync + fmt::Debug + 'static {
    /// The name `--allow-native-ext` and the report spell it by: lowercase ASCII letters,
    /// digits and `-`, unique among the extensions of one registry ([`NativeRegistry::new`]
    /// checks both).
    fn name(&self) -> &'static str;
    /// The extensions that must be enabled together with this one, by name (`list` requires
    /// `nat`: a native list's length is a native natural). Enabling this one without them is
    /// refused when the flag is read ([`NativeSelectError::MissingRequirement`]); naming an
    /// extension no registry holds, or this one itself, is a bug [`NativeRegistry::new`] panics on.
    fn requires(&self) -> &'static [&'static str] {
        &[]
    }
    /// One line for `antt --help`: what the extension makes native.
    fn summary(&self) -> &'static str;
    /// The extension's SCALAR literals, if it contributes any: which data
    /// type they inhabit and how to peel, print, parse and validate a payload. `None` — the
    /// default — contributes nothing: enabling such an extension binds no type.
    fn scalar(&self) -> Option<&dyn ScalarLiterals> {
        None
    }
    /// The module the extension ships, if any: the declarations its literals and operations are
    /// to be bound to. The kernel reads nothing of it. A front end that enables the extension is
    /// to check it like any module and then bind what it declares.
    fn module(&self) -> Option<NativeModule> {
        None
    }
    /// The child modules of that module, each under its whole name (`Prim.Native.Nat.add`), in the order in which a front end is to
    /// check them: after the module, and before it binds. An entry `M.core` is core text for the child `M`. The kernel reads nothing of them.
    fn children(&self) -> &'static [NativeModule] {
        &[]
    }
    /// Whether it is one of `antt-native`'s. A host's extension keeps the default, so that a cache tells it apart by what it states and not by its name alone.
    fn comes_with_antt(&self) -> bool {
        false
    }
}

/// An extension's module ([`NativeExtension::module`]): the name a file imports it by
/// (`Prim.Native.Nat`) and its text. An operation's native answer must
/// agree with the body written HERE, which is why the text ships with the extension.
#[derive(Clone, Copy, Debug)]
pub struct NativeModule {
    pub name: &'static str,
    pub source: &'static str,
}

/// What the kernel asks of an extension whose literals are SCALARS — opaque canonical byte
/// strings. The type they
/// inhabit is an ordinary checked data declaration; binding it ([`crate::Globals::bind_native_literals`])
/// requires it to be a single sort with no parameters, indices, level parameters or higher
/// constructors, whose every constructor field is the sort itself, a sort bound earlier or a proof
/// field ([`Field::Proof`]), whose constructors' fields are exactly [`ScalarLiterals::shape`]
/// (ℕ: `zero`, `suc : ℕ → ℕ`; shape `[[], [Own]]`), and at which [`ScalarLiterals::witness`] opens
/// all the way down to constructors, so that a literal's
/// one-layer expansion is a constructor of THAT declaration applied to literals of its fields'
/// sorts, and the sort is inhabited without literals. `peel` must
/// answer within `shape` (the kernel checks each answer against it and fails the task otherwise).
///
/// The LAW conversion on literals rests on: every payload has a finite `peel`-expansion, and two
/// payloads are equal iff their complete expansions are the same constructor term (so byte
/// equality is the value's equality): by induction over the sorts in the order in which they were
/// bound, which has no cycle. Given that, conversion on literals is the inductive
/// type's own judgmental equality decided faster, and an equivalence, stable under
/// substitution (a literal is closed), with subject reduction (a peeled layer is a well-typed
/// constructor term: by the binding rule, and at a proof field by the test that each peel makes).
///
/// The kernel CHECKS, at every peel and fold, only that `peel` and `construct` undo each other on
/// the payloads in hand, and at every peel that each proof field's type computes as
/// [`Field::Proof`] says, and panics if not. `--allow-native-ext` TRUSTS the rest: the law above,
/// that these are pure functions, that `print` and `parse` are
/// mutually inverse on canonical payloads, that each operation's
/// [`ScalarLiterals::reduce`] agrees with its checked body, and, of a literal that nothing has
/// opened, what [`Field::Proof`] says. A verdict can rest on such a literal.
///
/// The last two are no statements about the extension's Rust alone. They say that the Rust AGREES
/// WITH THE DECLARATIONS THAT IT IS BOUND TO: the operations' bodies, and the proof fields' types.
/// The kernel does not know whether those are the ones that the extension was written for
/// ([`NativeModule`]): it tests their names, their types and their shape. So whoever
/// binds answers for that. Bound to a definition of the right name and type with another body, an
/// extension whose Rust keeps every other law above gives a closed element of an empty type. Bound
/// to a data type whose proof field is stricter than the extension's test of canonicity, it has
/// literals that the data type has no element for; and with an operation that answers at them,
/// again a closed element of an empty type.
pub trait ScalarLiterals: Send + Sync {
    /// The data type the literals inhabit, by the name it is admitted under in the session
    /// (`Prim.Native.Nat.ℕ`).
    fn sort(&self) -> &'static str;
    /// The constructor shape `peel` speaks in: the fields of each constructor of the sort, in
    /// declaration order (`[[], [Own]]` for ℕ's `zero | suc n`). Binding refuses a declaration
    /// whose constructors do not have exactly these fields; so every
    /// `peel` that answers within this shape yields a constructor of the bound sort applied to
    /// well-typed literals, whatever declaration the name resolved to. (A proof field is not the
    /// binding's to vouch for: each peel tests it.)
    fn shape(&self) -> &'static [&'static [Field]];
    /// One canonical payload. Binding opens it all the way down to constructors, and refuses a
    /// declaration at which it does not open: the sort might be empty, and a literal
    /// would be a NEW inhabitant rather than an abbreviation (soundness-ledger I12).
    fn witness(&self) -> Vec<u8>;
    /// One constructor layer of the literal: `0 ↦ (zero, [])`, `n+1 ↦ (suc, [n])`, with a payload
    /// for each field that is no proof field. The kernel
    /// checks their number against the constructor's declaration, and each field's payload by
    /// the test of the extension whose literal it is.
    fn peel(&self, bytes: &[u8]) -> Peeled;
    /// The inverse of [`ScalarLiterals::peel`]: the payload of constructor `con` (an index into
    /// [`ScalarLiterals::shape`]) applied to literal fields. `(zero, []) ↦ 0`, `(suc, [n]) ↦ n+1`.
    fn construct(&self, con: u32, fields: &[&[u8]]) -> Vec<u8>;
    /// Whether `bytes` is a canonical payload (what the single encoder would produce). It is
    /// tested of each payload that comes from outside the extension.
    fn is_canonical(&self, bytes: &[u8]) -> bool;
    /// The literal as the core format and error messages write it (decimal, for ℕ).
    fn print(&self, bytes: &[u8]) -> String;
    /// The canonical payload that `text` denotes, or `None` if `text` is not a literal of this extension. A front end hands over a
    /// numeral's digits, or a quoted text with its quotes. `parse(print(b)) == Some(b)` for canonical `b`.
    fn parse(&self, text: &str) -> Option<Vec<u8>>;
    /// The definitions this extension computes natively on literal arguments, by the names they
    /// are admitted under (`Prim.Native.Nat.◌+◌`). An operation is named elsewhere by its index here.
    /// Each is bound to its definition by [`crate::Globals::bind_native_op`]. Every operation
    /// listed here must be handled by [`ScalarLiterals::reduce`]; the default `reduce` refuses
    /// with an error.
    fn ops(&self) -> &'static [&'static str] {
        &[]
    }
    /// Operation `op` on literal arguments, one payload per argument of the bound definition.
    /// The answer must be what the definition's checked body evaluates to on the same
    /// arguments; for a sealed definition, what its term evaluates to under its own face alone. The kernel cannot check
    /// that: it is what the flag trusts. It does check that the answer has the definition's result type.
    ///
    /// An error is a clean refusal rather than an answer: [`ErrorKind::Internal`] when `op` is not
    /// an operation that this extension lists or the number of arguments does not match what the
    /// extension expects; [`ErrorKind::InvalidLiteral`] when an argument is not a canonical
    /// payload; or [`ErrorKind::ResourceLimit`] when a canonical argument is past a bound that
    /// [`ScalarLiterals::cost`] charges past every step limit (the kernel charges `cost` before
    /// calling `reduce`, so it refuses such a call before `reduce` runs; a direct call returns this
    /// error). An extension that lists operations in [`ScalarLiterals::ops`] must define this
    /// method; the default returns an [`ErrorKind::Internal`] error rather than panicking when an
    /// operation is evaluated.
    fn reduce(&self, op: usize, _args: &[&[u8]]) -> Result<Produced, Error> {
        Err(Error::new(
            ErrorKind::Internal,
            format!("the extension lists operation #{op} in `ops` but does not define `reduce`"),
        ))
    }
    /// The steps to charge for [`ScalarLiterals::reduce`] on these arguments, before it runs: a
    /// function of the arguments alone, in proportion to the work, so that a task's step count
    /// stays a function of the program and still bounds its time.
    fn cost(&self, _op: usize, _args: &[&[u8]]) -> u64 {
        1
    }
}

/// What one field of a constructor is, at a sort that carries literals ([`ScalarLiterals::shape`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// The sort itself.
    Own,
    /// The sort that the literals of the extension of this name inhabit, bound earlier.
    Of(&'static str),
    /// A PROOF FIELD: a field of another type, which at every literal of the sort, read at the
    /// fields before it, computes, in every file, to a record type with no fields. It has no payload: where a
    /// literal is opened the kernel fills in that type's one element. A type that reaches a sealed or an
    /// assumed definition computes only where that is unsealed: such a constructor folds in one file, and a
    /// peel stops the task in another (the binding refuses such a type: [`crate::Globals::bind_native_literals`]).
    Proof,
}

/// What a native operation answers ([`ScalarLiterals::reduce`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Produced {
    /// A literal of the operation's result sort, by its canonical payload.
    Lit(Vec<u8>),
    /// A constructor without fields, by its index in the result type's declaration.
    Con(u32),
}

/// One constructor layer peeled off a scalar literal ([`ScalarLiterals::peel`]): the
/// constructor, by its index in the sort's declaration order, and its fields but for the proof
/// fields, which have no payload — each the canonical payload of a literal of the field's sort
/// (the binding rule makes each of them a sort that carries literals).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peeled {
    pub con: u32,
    pub fields: Vec<Vec<u8>>,
}

/// How the kernel holds an extension: a reference to the implementing crate's constant.
pub type ExtensionRef = &'static dyn NativeExtension;

/// The most extensions one registry holds: [`NativeSet`] is a [`Mask`] over the registry's list.
pub const MAX_EXTENSIONS: usize = Mask::BITS as usize;

/// The enabled-set representation [`MAX_EXTENSIONS`] derives from.
type Mask = u32;

/// Every extension compiled into this binary, in the implementing crate's order, names checked
/// unique. Built once by the host (`antt`'s `main`, from `antt_native::ALL`) and passed to
/// whatever reads the flag; `Copy`.
#[derive(Clone, Copy, Debug)]
pub struct NativeRegistry {
    all: &'static [ExtensionRef],
}

/// An extension's place in its registry's list: how an enabled extension will be named inside
/// values and terms (one byte). Stable for a given binary only — inserting into the list
/// renumbers — so anything written out (a literal in a `.core.antt` file, a report, a cache
/// key) spells the extension by NAME, never by index.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ExtIx(u8);

impl ExtIx {
    /// The position in the registry's list.
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

impl NativeRegistry {
    /// The registry over `all`.
    ///
    /// # Panics
    /// On what can only be a mistake in the implementing crate, so that it fails the first test
    /// run rather than some user's: two extensions with one name (each name is inserted into a map and the displaced entry must be `None`), a
    /// name not spelled as [`NativeExtension::name`] says, a requirement that names no extension
    /// of `all` or the extension itself, two extensions of which one's module is the other's or lies below it, a sort or an operation outside the extension's own module, or more than [`MAX_EXTENSIONS`] entries.
    pub fn new(all: &'static [ExtensionRef]) -> NativeRegistry {
        assert!(
            all.len() <= MAX_EXTENSIONS,
            "{} native extensions registered; NativeSet holds at most {MAX_EXTENSIONS}",
            all.len()
        );
        let mut by_name: BTreeMap<&'static str, ExtensionRef> = BTreeMap::new();
        for &ext in all {
            let name = ext.name();
            assert!(
                well_spelled(name),
                "native extension name {name:?} is not lowercase ASCII letters, digits and '-'"
            );
            let displaced = by_name.insert(name, ext);
            assert!(
                displaced.is_none(),
                "duplicate native extension name {name:?}: {ext:?} and {:?}",
                displaced.unwrap()
            );
        }
        let modules = Vec::from_iter(all.iter().filter_map(|it| Some(it.module()?.name)));
        for (k, a) in modules.iter().enumerate() {
            let holds =
                |(j, b): (usize, &&str)| j != k && format!("{b}.").starts_with(&format!("{a}."));
            assert!(
                !modules.iter().enumerate().any(holds),
                "two native extensions ship a module at or below {a}"
            );
        }
        for &ext in all {
            let bound = (ext.scalar().into_iter())
                .flat_map(|it| [it.sort()].into_iter().chain(it.ops().iter().copied()));
            let own = ext.module().map(|it| format!("{}.", it.name));
            for name in bound {
                assert!(
                    own.as_ref().is_none_or(|own| name.starts_with(own)),
                    "native extension {:?} binds {name}, which is not of its module",
                    ext.name()
                );
            }
            for &req in ext.requires() {
                assert!(
                    req != ext.name(),
                    "native extension {:?} lists itself as a requirement",
                    ext.name()
                );
                assert!(
                    by_name.contains_key(req),
                    "native extension {:?} requires {req:?}, which is not registered (registered: {})",
                    ext.name(),
                    comma_list(all.iter().map(|e| e.name()))
                );
            }
        }
        NativeRegistry { all }
    }

    /// A registry holding nothing: what a host with no extensions compiled in passes, and what
    /// [`NativeSet::default`] is a selection from.
    pub const EMPTY: NativeRegistry = NativeRegistry { all: &[] };

    /// The registered extension named `name`, with its index.
    pub fn get(&self, name: &str) -> Option<(ExtIx, ExtensionRef)> {
        self.all
            .iter()
            .position(|e| e.name() == name)
            .map(|k| (ExtIx(k as u8), self.all[k]))
    }

    /// The set `--allow-native-ext SPEC` names: `SPEC` is extension names separated by commas
    /// (blanks around a name ignored). Every name must be registered and named once, and every
    /// requirement of a named extension must be named too — nothing is enabled implicitly, so
    /// the flag as written is the whole list of what the run trusts.
    pub fn select(&self, spec: &str) -> Result<NativeSet, NativeSelectError> {
        let mut set = NativeSet::none_of(*self);
        for raw in spec.split(',') {
            let name = raw.trim();
            if name.is_empty() {
                return Err(NativeSelectError::EmptyName {
                    spec: spec.to_string(),
                });
            }
            let Some((ix, _)) = self.get(name) else {
                return Err(NativeSelectError::Unknown {
                    name: name.to_string(),
                    known: self.names(),
                });
            };
            if set.contains_ix(ix) {
                return Err(NativeSelectError::NamedTwice {
                    name: name.to_string(),
                });
            }
            set.mask |= 1 << ix.0;
        }
        for (_, ext) in set.iter() {
            for &req in ext.requires() {
                if !set.contains(req) {
                    return Err(NativeSelectError::MissingRequirement {
                        name: ext.name(),
                        requires: req,
                    });
                }
            }
        }
        Ok(set)
    }

    /// The registered names, in registration order.
    pub fn names(&self) -> Vec<&'static str> {
        self.all.iter().map(|e| e.name()).collect()
    }
}

/// Why a `--allow-native-ext` argument was refused. An unknown name comes with the known ones.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NativeSelectError {
    /// No name, or an empty one (`""`, `"nat,"`, `",list"`).
    EmptyName { spec: String },
    /// A name no registered extension has.
    Unknown {
        name: String,
        known: Vec<&'static str>,
    },
    /// One extension named twice.
    NamedTwice { name: String },
    /// `name` was named but `requires`, which it needs, was not.
    MissingRequirement {
        name: &'static str,
        requires: &'static str,
    },
}

/// The extensions a session has enabled: a subset of one registry, iterated in registration
/// order whatever order the flag named them in (the set, not its spelling, is the session's
/// property). `Copy`; the default is the empty set over the EMPTY registry — a session with no
/// flag, which is the kernel exactly as it is without this module; a host that has a registry
/// in reach says [`NativeSet::none_of`] instead, so that the set can still name what was
/// available.
#[derive(Clone, Copy)]
pub struct NativeSet {
    registry: NativeRegistry,
    mask: Mask,
}

impl NativeSet {
    /// Nothing enabled, out of `registry`.
    pub const fn none_of(registry: NativeRegistry) -> NativeSet {
        NativeSet { registry, mask: 0 }
    }

    pub fn is_empty(&self) -> bool {
        self.mask == 0
    }

    /// Whether the extension named `name` is enabled.
    pub fn contains(&self, name: &str) -> bool {
        self.registry
            .get(name)
            .is_some_and(|(ix, _)| self.contains_ix(ix))
    }

    /// Whether the registry's extension `ix` is enabled.
    pub fn contains_ix(&self, ix: ExtIx) -> bool {
        (ix.0 as usize) < MAX_EXTENSIONS && self.mask & (1 << ix.0) != 0
    }

    /// The enabled extension at `ix`, if that one is enabled.
    pub(crate) fn get(&self, ix: ExtIx) -> Option<ExtensionRef> {
        self.contains_ix(ix)
            .then(|| self.registry.all[ix.0 as usize])
    }

    /// The enabled extensions with their indices, in registration order.
    pub fn iter(&self) -> impl Iterator<Item = (ExtIx, ExtensionRef)> + '_ {
        self.registry
            .all
            .iter()
            .enumerate()
            .filter(|(k, _)| self.mask & (1 << k) != 0)
            .map(|(k, &e)| (ExtIx(k as u8), e))
    }

    /// The enabled names, in registration order: what the flag would say to enable exactly this
    /// set (and what the report prints).
    pub fn names(&self) -> Vec<&'static str> {
        self.iter().map(|(_, e)| e.name()).collect()
    }

    /// The registry this is a selection from.
    pub fn registry(&self) -> NativeRegistry {
        self.registry
    }
}

impl Default for NativeSet {
    fn default() -> NativeSet {
        NativeSet::none_of(NativeRegistry::EMPTY)
    }
}

/// Two sets are equal when they enable the same names in the same order (registries are
/// compared by what is selected from them, not by address: two empty selections are equal
/// whatever they select from; one binary has one registry, so "same order" costs nothing). A
/// `Hash` for a cache key, when one is wanted, must hash the names likewise.
impl PartialEq for NativeSet {
    fn eq(&self, other: &NativeSet) -> bool {
        self.iter()
            .map(|(_, e)| e.name())
            .eq(other.iter().map(|(_, e)| e.name()))
    }
}
impl Eq for NativeSet {}

impl fmt::Debug for NativeSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set()
            .entries(self.iter().map(|(_, e)| e.name()))
            .finish()
    }
}

/// A bound native sort: the enabled extension whose scalar literals inhabit it, the sort, and for
/// each field of each of its constructors the extension whose literals inhabit the field's sort,
/// or `None` for a proof field ([`crate::Globals::bind_native_literals`]).
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct NativeSort {
    pub(crate) ext: ExtIx,
    pub(crate) sort: crate::syntax::SortRef,
    pub(crate) fields: Vec<Vec<Option<ExtIx>>>,
}

/// A bound native operation ([`crate::Globals::bind_native_op`]): the definition, which
/// operation of which extension answers for it, how many arguments it takes (each of a bound
/// sort) and the sort of its result.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct NativeOp {
    pub(crate) def: crate::syntax::DefId,
    pub(crate) ext: ExtIx,
    pub(crate) op: usize,
    pub(crate) arity: u32,
    pub(crate) result: crate::syntax::SortRef,
}

/// What a session knows of its native extensions: the enabled set, and the sort and definitions
/// each one's literals and operations are bound to so far. A field of the session's tables. A session
/// with no flag holds the empty set and no binding, and then admits no term that holds a literal.
#[derive(Clone, Debug)]
pub struct NativeBindings {
    set: NativeSet,
    sorts: Vec<NativeSort>,
    ops: Vec<NativeOp>,
    /// the greatest number of a definition that an operation is bound to: most definitions have a greater one
    last_op: u32,
}

impl NativeBindings {
    /// `set` enabled, nothing bound yet.
    pub(crate) fn unbound(set: NativeSet) -> NativeBindings {
        NativeBindings {
            set,
            sorts: Vec::new(),
            ops: Vec::new(),
            last_op: 0,
        }
    }

    pub fn set(&self) -> NativeSet {
        self.set
    }

    /// Record a bound sort (validated by the caller, [`crate::Globals::bind_native_literals`]).
    pub(crate) fn bind(&mut self, b: NativeSort) {
        assert!(self.sort_of(b.ext).is_none() && self.ext_of(b.sort).is_none());
        self.sorts.push(b);
    }

    /// Record a bound operation (validated by the caller, [`crate::Globals::bind_native_op`]).
    pub(crate) fn bind_op(&mut self, op: NativeOp) {
        self.last_op = self.last_op.max(op.def.0);
        self.ops.push(op);
    }

    /// The operations bound so far, in binding order.
    pub(crate) fn ops(&self) -> &[NativeOp] {
        &self.ops
    }

    /// The operation bound to definition `def`, if any.
    #[inline]
    pub(crate) fn op_of(&self, def: crate::syntax::DefId) -> Option<NativeOp> {
        if def.0 > self.last_op {
            return None;
        }
        self.ops.iter().find(|o| o.def == def).copied()
    }

    /// The sort `ext`'s literals inhabit, once bound.
    pub(crate) fn sort_of(&self, ext: ExtIx) -> Option<crate::syntax::SortRef> {
        self.sorts.iter().find(|b| b.ext == ext).map(|b| b.sort)
    }

    /// The extension whose literals inhabit `sort`, if it is a bound native sort.
    pub fn ext_of(&self, sort: crate::syntax::SortRef) -> Option<ExtIx> {
        self.sorts.iter().find(|b| b.sort == sort).map(|b| b.ext)
    }

    /// The extension whose literals inhabit declaration `data`'s one sort, if it is bound.
    pub fn ext_of_data(&self, data: crate::syntax::DataId) -> Option<ExtIx> {
        self.sorts
            .iter()
            .find(|b| b.sort.data == data)
            .map(|b| b.ext)
    }

    /// The scalar-literal interface of the enabled extension `ext` (`None` if it is not enabled
    /// or contributes no scalar literals).
    pub fn scalar(&self, ext: ExtIx) -> Option<&'static dyn ScalarLiterals> {
        self.set.get(ext).and_then(|e| e.scalar())
    }

    /// The enabled extension `ext`'s name (for messages and content hashes, which spell an
    /// extension by name, never by index).
    pub fn name(&self, ext: ExtIx) -> Option<&'static str> {
        self.set.get(ext).map(|e| e.name())
    }
}

/// The spelling [`NativeExtension::name`] promises.
fn well_spelled(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn comma_list<'a>(names: impl Iterator<Item = &'a str>) -> String {
    names.collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct Ext(&'static str, &'static [&'static str]);
    impl NativeExtension for Ext {
        fn name(&self) -> &'static str {
            self.0
        }
        fn requires(&self) -> &'static [&'static str] {
            self.1
        }
        fn summary(&self) -> &'static str {
            "a test extension"
        }
    }

    static NAT: Ext = Ext("nat", &[]);
    static LIST: Ext = Ext("list", &["nat"]);
    static STR: Ext = Ext("str", &[]);
    static ALL: [ExtensionRef; 3] = [&NAT, &LIST, &STR];

    fn registry() -> NativeRegistry {
        NativeRegistry::new(&ALL)
    }

    #[test]
    fn select_names_in_any_order_yields_the_set_in_registration_order() {
        let r = registry();
        let s = r.select("list, nat").unwrap();
        assert_eq!(s.names(), ["nat", "list"]);
        assert!(s.contains("nat") && s.contains("list") && !s.contains("str"));
        assert_eq!(s, r.select("nat,list").unwrap());
        assert_ne!(s, r.select("nat").unwrap());
        let (ix, e) = r.get("list").unwrap();
        assert_eq!((ix, e.name()), (ExtIx(1), "list"));
        assert_eq!(s.get(ix).map(|e| e.name()), Some("list"));
        assert!(s.get(ExtIx(2)).is_none());
        assert_eq!(format!("{s:?}"), r#"{"nat", "list"}"#);
    }

    #[test]
    fn the_default_set_is_empty_and_equal_to_an_empty_selection() {
        let d = NativeSet::default();
        assert!(d.is_empty());
        assert_eq!(d.names(), Vec::<&str>::new());
        assert_eq!(d, NativeSet::none_of(registry()));
    }

    #[test]
    fn an_unknown_name_is_refused_and_the_known_ones_listed() {
        let e = registry().select("nat,int").unwrap_err();
        assert_eq!(
            e,
            NativeSelectError::Unknown {
                name: "int".into(),
                known: vec!["nat", "list", "str"]
            }
        );
        assert_eq!(
            crate::words::in_words(&e).to_string(),
            r#"--allow-native-ext: no native extension is named "int"; the available ones are nat, list, str"#
        );
        assert!(
            crate::words::in_words(&NativeRegistry::EMPTY.select("nat").unwrap_err())
                .to_string()
                .contains("this build has none")
        );
    }

    #[test]
    fn a_requirement_must_be_named_explicitly() {
        let e = registry().select("list").unwrap_err();
        assert_eq!(
            e,
            NativeSelectError::MissingRequirement {
                name: "list",
                requires: "nat"
            }
        );
        let said = crate::words::in_words(&e).to_string();
        assert!(said.contains("name it too (nat,list)"), "{said}");
        assert!(registry().select("str,list,nat").is_ok());
    }

    #[test]
    fn empty_and_repeated_names_are_refused() {
        let r = registry();
        for spec in ["", " ", "nat,", ",nat", "nat,,list"] {
            assert!(
                matches!(r.select(spec), Err(NativeSelectError::EmptyName { .. })),
                "{spec:?}"
            );
        }
        assert_eq!(
            r.select("nat,list,nat"),
            Err(NativeSelectError::NamedTwice { name: "nat".into() })
        );
    }

    #[test]
    fn a_session_carries_the_set_it_was_opened_with_and_refuses_a_late_change() {
        let set = registry().select("nat,list").unwrap();
        let g = crate::Globals::on(crate::StackBudget::UNLIMITED);
        assert!(g.natives().is_empty() && g.holds_only_prelude());
        let g = g.with_natives(set);
        assert_eq!(g.natives(), set);
        assert_eq!(g.natives().registry().names(), ["nat", "list", "str"]);
        // once a client's item is in, the set is fixed
        let mut g = g;
        let level = |n| g.terms().level(crate::level::Level::constant(n));
        let ty0 = g.terms().add(crate::syntax::Tm::Type(level(0)));
        let ty1 = g.terms().add(crate::syntax::Tm::Type(level(1)));
        g.add_built_in("T", &[], ty1, ty0);
        assert!(!g.holds_only_prelude());
        let late = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| g.with_natives(set)));
        assert!(late.is_err(), "with_natives after an admission must panic");
    }

    #[test]
    #[should_panic(expected = "duplicate native extension name \"nat\"")]
    fn a_duplicate_name_panics_at_construction() {
        static NAT2: Ext = Ext("nat", &[]);
        static DUP: [ExtensionRef; 2] = [&NAT, &NAT2];
        NativeRegistry::new(&DUP);
    }

    #[test]
    #[should_panic(expected = "ship a module at or below Prim.Native.Q")]
    fn one_module_in_two_extensions_panics_at_construction() {
        #[derive(Debug)]
        struct Ships(&'static str);
        impl NativeExtension for Ships {
            fn name(&self) -> &'static str {
                self.0
            }
            fn summary(&self) -> &'static str {
                "a test extension"
            }
            fn module(&self) -> Option<NativeModule> {
                let (name, source) = ("Prim.Native.Q", "");
                Some(NativeModule { name, source })
            }
        }
        static BOTH: [ExtensionRef; 2] = [&Ships("a"), &Ships("b")];
        NativeRegistry::new(&BOTH);
    }

    #[test]
    #[should_panic(expected = "requires \"nat\", which is not registered")]
    fn a_dangling_requirement_panics_at_construction() {
        static ONLY: [ExtensionRef; 1] = [&LIST];
        NativeRegistry::new(&ONLY);
    }

    #[test]
    #[should_panic(expected = "lists itself as a requirement")]
    fn a_self_requirement_panics_at_construction() {
        static LOOP: Ext = Ext("loop", &["loop"]);
        static ONLY: [ExtensionRef; 1] = [&LOOP];
        NativeRegistry::new(&ONLY);
    }

    /// Numbers that agree in their low bytes start at many places of a table.
    #[test]
    fn literals_that_agree_in_their_low_bytes_hash_apart() {
        use crate::syntax::{Lit, LitState, lit_hash};
        use std::hash::BuildHasher;
        let in_a_task = |l: &Lit| LitState::default().hash_one(l);
        for hash in [&lit_hash as &dyn Fn(&Lit) -> u64, &in_a_task] {
            let place = |k: u64| {
                let (ext, bytes) = (ExtIx(0), (k << 42).to_le_bytes().into());
                hash(&Lit { ext, bytes }) & 0xffff
            };
            let places: std::collections::HashSet<u64> = (1..=1_000).map(place).collect();
            assert!(places.len() > 900, "{} places", places.len());
        }
    }

    #[test]
    #[should_panic(expected = "is not lowercase ASCII")]
    fn a_badly_spelled_name_panics_at_construction() {
        static BAD: Ext = Ext("Nat", &[]);
        static ONLY: [ExtensionRef; 1] = [&BAD];
        NativeRegistry::new(&ONLY);
    }

    /// An extension that lists an operation in `ops` but does not define `reduce`.
    #[derive(Debug)]
    struct NoReduce;

    impl NativeExtension for NoReduce {
        fn name(&self) -> &'static str {
            "noreduce"
        }
        fn summary(&self) -> &'static str {
            "lists an operation without defining reduce"
        }
        fn scalar(&self) -> Option<&dyn ScalarLiterals> {
            Some(self)
        }
    }

    impl ScalarLiterals for NoReduce {
        fn sort(&self) -> &'static str {
            "Prim.Native.NoReduce.T"
        }
        fn shape(&self) -> &'static [&'static [Field]] {
            &[&[]]
        }
        fn witness(&self) -> Vec<u8> {
            Vec::new()
        }
        fn peel(&self, _: &[u8]) -> Peeled {
            Peeled {
                con: 0,
                fields: Vec::new(),
            }
        }
        fn construct(&self, _: u32, _: &[&[u8]]) -> Vec<u8> {
            Vec::new()
        }
        fn is_canonical(&self, bytes: &[u8]) -> bool {
            bytes.is_empty()
        }
        fn print(&self, _: &[u8]) -> String {
            String::new()
        }
        fn parse(&self, text: &str) -> Option<Vec<u8>> {
            text.is_empty().then(Vec::new)
        }
        fn ops(&self) -> &'static [&'static str] {
            &["Prim.Native.NoReduce.op"]
        }
    }

    #[test]
    fn an_extension_with_ops_but_no_reduce_returns_an_error_instead_of_panicking() {
        let err = NoReduce.reduce(0, &[]).unwrap_err();
        assert_eq!(err.kind, ErrorKind::Internal);
        assert!(
            err.to_string().contains("does not define `reduce`"),
            "{err}"
        );
    }
}
