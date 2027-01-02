// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Scope checking: named syntax ([`crate::ast`]) to kernel terms ([`antt_terms::syntax`]).
//! Resolves local binders and record-telescope fields to de Bruijn indices, level parameter
//! names to positions, and remaining names to the items declared earlier in the file
//! ([`Declared`]: prepared, not yet checked) or already published in [`Globals`]; anything else
//! is [`FrontErrorKind::UnboundName`]. This is where "a definition mentioning itself or a later
//! name" fails: neither is declared yet.
//!
//! Nothing here is trusted: the kernel re-checks scoping (indices, `DefId`s, level arity) on
//! the terms this produces.

use crate::ast::{BinderSort, Raw, RawLevel, Span};
use crate::hashed::TextMap;
use crate::lexer::line_col;
use crate::{FrontError, FrontErrorKind};
use antt_terms::Globals;
use antt_terms::globals::DataName;
use antt_terms::level::{Level, LevelParam};
use antt_terms::syntax::{ConRef, DefId, Ix, Lit, MetaId, RecordId, SortRef, Terms, Tm, TmId};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::rc::Rc;

/// The names bound around the term being resolved, innermost last, with an index from each
/// name to the depths of its bindings — so that resolving a name, with a mark or without, is one hash
/// lookup rather than a scan of every enclosing binder (a record type or Σ with n components resolves
/// its later component types under n binders, and a scan made that quadratic).
#[derive(Default)]
struct Locals {
    /// `None`: an anonymous binder, `_`, to which nothing refers
    names: Vec<Option<Rc<str>>>,
    /// The depths at which each bound name is bound, innermost last. Anonymous binders are on the
    /// stack but never here.
    index: TextMap<Rc<str>, Vec<u32>>,
}

impl Locals {
    fn from_names(names: Vec<String>) -> Locals {
        let mut l = Locals::default();
        for x in names {
            l.push(&x);
        }
        l
    }

    fn len(&self) -> usize {
        self.names.len()
    }

    fn push(&mut self, x: &str) {
        match x {
            "_" => self.names.push(None),
            _ => self.push_label(x),
        }
    }

    /// A label of a record type, a declared record's field, or a sort of the declaration that is being read: it binds whatever its spelling, `_` too
    /// (docs/listing.md, "What a name means in core text").
    fn push_label(&mut self, x: &str) {
        let x: Rc<str> = Rc::from(x);
        let depth = self.names.len() as u32;
        self.index.entry(x.clone()).or_default().push(depth);
        self.names.push(Some(x));
    }

    fn pop(&mut self) {
        if let Some(Some(x)) = self.names.pop()
            && let Some(depths) = self.index.get_mut(&x)
            && (depths.pop(), depths.is_empty()).1
        {
            self.index.remove(&x);
        }
    }

    fn truncate(&mut self, depth: usize) {
        while self.names.len() > depth {
            self.pop();
        }
    }

    /// The binding of `x` after `past` nearer ones, as a de Bruijn index. `Err(n)`: the locals have
    /// fewer, and `n` more are to be passed over outside them.
    fn index_of(&self, x: &str, past: u32) -> Result<u32, u32> {
        let depths = self.index.get(x).map_or(&[][..], Vec::as_slice);
        match depths.len().checked_sub(1 + past as usize) {
            Some(k) => Ok((self.names.len() - 1 - depths[k] as usize) as u32),
            None => Err(past - depths.len() as u32),
        }
    }
}

/// A point constructor at the head of an application, its spelling, its place and the level arguments written on it.
type WrittenCon = (KnownCon, String, Span, Vec<Level>);

/// A name as a message states it, with its mark if it has one.
fn stated(x: &str, past: u32) -> Cow<'_, str> {
    match past {
        0 => x.into(),
        _ => format!("{x}@{past}").into(),
    }
}

/// One resolved identifier occurrence, for the editor (`crate::ide`): where it is, what kind of
/// thing it names, and the name of the top-level item it refers to when it has one (locals and
/// projections carry none yet — their binding sites come with the elaborator's tables).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ref {
    pub span: Span,
    pub kind: RefKind,
    pub target: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefKind {
    Local,
    Def,
    Con,
    Sort,
    Record,
    Proj,
    LevelParam,
    Hole,
}

/// Where resolved occurrences are collected; shared by every scope a session creates.
pub type RefSink = std::rc::Rc<std::cell::RefCell<Vec<Ref>>>;

/// One constructor as name resolution knows it: its reference; for a POINT constructor its
/// written arity — the number of fields `c t̄` applies it to (`None` for a path constructor, a
/// constant applied by ordinary application); and its sort, by reference and by name, for
/// `X.c` — the constructor written by its sort, as it must be where constructors of several
/// sorts bear one name (`docs/kernel/signatures.md`, "Names") — and for saying which sorts those
/// are when a bare name is ambiguous.
#[derive(Clone, Debug)]
pub struct KnownCon {
    pub name: std::sync::Arc<str>,
    pub cref: ConRef,
    pub arity: Option<usize>,
    pub sort: SortRef,
    pub sort_name: std::sync::Arc<str>,
    /// The declaration's first sort — how a duplicate error names the declaration.
    pub decl_name: std::sync::Arc<str>,
}

impl KnownCon {
    /// The constructor written by its sort: `X.c`.
    pub fn qualified(&self) -> String {
        format!("{}.{}", self.sort_name, self.name)
    }
}

/// Constructors of a data declaration still being read (not yet installed), by name — so that
/// a later constructor's boundary can apply an earlier one (`loop`'s faces are `base`). A map,
/// not a list: every constructor's type is resolved against all the earlier ones, and a scan per
/// name made reading a wide declaration quadratic. One per name: a declaration's constructors
/// take distinct names, which the session checks on the raw names before reading any type.
#[derive(Default, Debug)]
pub struct ProvisionalCons {
    by_name: TextMap<String, KnownCon>,
}

impl ProvisionalCons {
    pub fn insert(&mut self, name: &str, con: KnownCon) {
        let was = self.by_name.insert(name.to_owned(), con);
        debug_assert!(
            was.is_none(),
            "ProvisionalCons::insert: `{name}` twice in one declaration"
        );
    }

    pub fn named(&self, name: &str) -> Option<&KnownCon> {
        self.by_name.get(name)
    }
}

/// What a top-level TYPE or definition name of the file being loaded denotes once its item is
/// PREPARED — its terms built and frozen and its kernel id fixed — though not yet checked
/// (`Session::load` builds the whole file before checking any of it: `docs/parallelism.md`, stage
/// two, Phase A). Exactly what resolving a later item's reference needs, and what it read from the
/// published tables before. Constructors are declared beside these ([`Declared::insert_con`]).
#[derive(Clone, Copy, Debug)]
pub enum DeclaredName {
    Def(DefId),
    Sort(SortRef),
    Record(RecordId),
}

/// The names this load has declared so far, in file order (see [`DeclaredName`], [`KnownCon`]).
/// Registered as each item finishes being prepared — not by a separate syntactic pass, because a
/// constructor's written arity is only known once its type has been built and split, and building
/// needs the earlier names. (A parallel Phase A would have to take the arity from the raw syntax
/// instead.)
#[derive(Default, Debug)]
pub struct Declared {
    names: TextMap<String, DeclaredName>,
    /// Constructors by name: several when constructors of different declarations share one.
    cons: TextMap<String, Vec<KnownCon>>,
}

impl Declared {
    pub fn get(&self, x: &str) -> Option<DeclaredName> {
        self.names.get(x).copied()
    }

    /// Whether a definition, sort, record OR constructor of this load is named `x`.
    pub fn contains(&self, x: &str) -> bool {
        self.names.contains_key(x) || self.cons.contains_key(x)
    }

    /// Register the definition, sort or record `x`. The caller has checked it is free
    /// ([`NameEnv::taken`]).
    pub fn insert(&mut self, x: &str, d: DeclaredName) {
        debug_assert!(
            !self.cons.contains_key(x),
            "Declared::insert: `{x}` is a constructor"
        );
        let was = self.names.insert(x.to_owned(), d);
        debug_assert!(was.is_none(), "Declared::insert: `{x}` registered twice");
    }

    /// Register the constructor `x`. The caller has checked it is free
    /// ([`NameEnv::taken_for_con`], and not another name of its declaration).
    pub fn insert_con(&mut self, x: &str, con: KnownCon) {
        debug_assert!(
            !self.names.contains_key(x),
            "Declared::insert_con: `{x}` is a definition, sort or record"
        );
        self.cons.entry(x.to_owned()).or_default().push(con);
    }

    pub fn cons_named(&self, x: &str) -> &[KnownCon] {
        self.cons.get(x).map_or(&[], Vec::as_slice)
    }
}

/// What names resolve against: this load's declared items first, then what the kernel's table has
/// published (the built-in prelude's three under `Prim`; the items of an earlier load on the same session).
/// A definition, sort or record name is in at most one of the two — duplicates are refused at
/// registration; a constructor name may be in both (constructors of different declarations may
/// share a name).
#[derive(Clone, Copy)]
pub struct NameEnv<'g> {
    pub globals: &'g Globals,
    pub declared: &'g Declared,
}

impl<'g> NameEnv<'g> {
    pub fn lookup_def(&self, x: &str) -> Option<DefId> {
        match self.declared.get(x) {
            Some(DeclaredName::Def(d)) => Some(d),
            Some(_) => None,
            // (of the kernel's own definitions a text can mean the three under `Prim`. The Kan
            // rules' four, `hcom:V` and its like, are taken names and no more: docs/listing.md)
            None => (self.globals.lookup(x))
                .filter(|&d| x.starts_with("Prim.") || !self.globals.is_prelude(d)),
        }
    }

    /// The kernel's built-in definition `Prim.x` (`Fiber`, `IsContr`, `Equiv`:
    /// `docs/kernel/universe.md`) — the outermost scope of every file, as if it began by opening
    /// the built-in module `Prim`: a bare `x` reaches it only when nothing nearer bears the name,
    /// `Prim.x` wherever `Prim` itself is not bound nearer (builtins live in
    /// `Prim`, open by default, shadowable).
    pub fn lookup_builtin(&self, x: &str) -> Option<DefId> {
        let g = self.globals;
        g.lookup(&format!("Prim.{x}")).filter(|&d| g.is_prelude(d))
    }

    /// A sort or record by name, as the kernel's table answers it.
    pub fn lookup_data(&self, x: &str) -> Option<DataName> {
        match self.declared.get(x) {
            Some(DeclaredName::Sort(s)) => Some(DataName::Sort(s)),
            Some(DeclaredName::Record(r)) => Some(DataName::Record(r)),
            Some(DeclaredName::Def(_)) => None,
            None => self.globals.lookup_data(x),
        }
    }

    /// How many constructors are named `x` — this load's plus the published ones — without
    /// building them (name resolution asks this of every name that is not a local or a
    /// definition; the answer is nearly always 0 or 1).
    pub fn con_count(&self, x: &str) -> usize {
        self.declared.cons_named(x).len() + self.globals.cons_named(x).len()
    }

    /// Every constructor named `x` — this load's, then the published ones.
    pub fn cons_named(&self, x: &str) -> Vec<KnownCon> {
        let mut out = self.declared.cons_named(x).to_vec();
        out.extend(self.globals.cons_named(x).iter().map(|&c| {
            let d = self
                .globals
                .data(c.data)
                .expect("a registered constructor's declaration exists");
            let cd = &d.cons[c.con as usize];
            KnownCon {
                name: cd.name.clone(),
                cref: c,
                arity: (cd.dims == 0).then_some(cd.fields.len()),
                sort: SortRef {
                    data: c.data,
                    sort: cd.sort,
                },
                sort_name: d.sorts[cd.sort as usize].name.clone(),
                decl_name: d.sorts[0].name.clone(),
            }
        }));
        out
    }

    /// Sort `s`'s constructor named `x` — what `X.x` denotes for `X` the sort's name.
    pub fn con_of_sort(&self, s: SortRef, x: &str) -> Option<KnownCon> {
        self.cons_named(x).into_iter().find(|k| k.sort == s)
    }

    /// The kernel's duplicate error for `x`, naming what holds it — an item of this load
    /// (which the kernel's own tables cannot describe yet) or an installed one — in the same
    /// words the kernel's doors use (`Globals::duplicate`).
    pub fn duplicate(&self, x: &str) -> antt_terms::Error {
        let held = match self.declared.get(x) {
            Some(DeclaredName::Def(_)) => Some("a definition".to_owned()),
            Some(DeclaredName::Sort(_)) => Some("a data type".to_owned()),
            Some(DeclaredName::Record(_)) => Some("a record".to_owned()),
            None => self
                .declared
                .cons_named(x)
                .first()
                .map(|k| format!("a constructor of `{}`", k.decl_name)),
        };
        match held {
            Some(held) => self.globals.duplicate_held_by(x, &held),
            None => self.globals.duplicate(x),
        }
    }

    /// Whether `x` already denotes something — constructors included: what a new definition,
    /// sort or record may not be named.
    pub fn taken(&self, x: &str) -> bool {
        self.declared.contains(x) || self.globals.name_taken(x)
    }

    /// Whether a definition, sort or record is named `x`: what a new CONSTRUCTOR may not be named
    /// (another sort's constructor may bear the name; the kernel's rule,
    /// [`antt_terms::data::DataSig::first_unavailable_name`]).
    pub fn taken_for_con(&self, x: &str) -> bool {
        self.declared.get(x).is_some() || self.globals.name_taken_for_con(x)
    }
}

pub struct Scope<'g> {
    refs: Option<RefSink>,
    src: &'g str,
    env: NameEnv<'g>,
    level_params: Vec<String>,
    locals: Locals,
    next_meta: u32,
    /// Where each produced term came from, for positioning kernel errors.
    spans: BTreeMap<TmId, Span>,
    sort_markers: Vec<String>,
    /// The earlier constructors of a data declaration being read ([`ProvisionalCons`]).
    provisional_cons: Option<&'g ProvisionalCons>,
    /// How many terms the finished second and later readings of groups' types have resolved ([`Self::group_domains`]).
    read_again: usize,
    /// Nodes that a loop over a list of binders made, which `spans` does not count.
    listed: usize,
    /// The outermost such reading in progress: how many terms were resolved before it, and the place of the type that it reads.
    again_from: Option<(usize, Span)>,
}

impl<'g> Scope<'g> {
    pub fn new(src: &'g str, env: NameEnv<'g>, level_params: Vec<String>) -> Scope<'g> {
        Scope {
            src,
            env,
            level_params,
            locals: Locals::default(),
            next_meta: 0,
            spans: BTreeMap::new(),
            sort_markers: Vec::new(),
            provisional_cons: None,
            read_again: 0,
            listed: 0,
            again_from: None,
            refs: None,
        }
    }

    /// The source span of every term produced so far.
    pub fn into_spans(self) -> BTreeMap<TmId, Span> {
        self.spans
    }

    /// A scope with the given locals already bound (outermost first) — for resolving the pieces
    /// of a data signature, each in exactly the context `signatures.md` R1 allows it.
    pub fn with_locals(
        src: &'g str,
        env: NameEnv<'g>,
        level_params: Vec<String>,
        locals: Vec<String>,
    ) -> Scope<'g> {
        Scope {
            src,
            env,
            level_params,
            locals: Locals::from_names(locals),
            next_meta: 0,
            spans: BTreeMap::new(),
            sort_markers: Vec::new(),
            provisional_cons: None,
            read_again: 0,
            listed: 0,
            again_from: None,
            refs: None,
        }
    }

    /// With the earlier fields of a declared record bound inside those, outermost first. A field binds whatever its spelling.
    #[must_use]
    pub fn with_fields(mut self, fields: &[String]) -> Scope<'g> {
        for f in fields {
            self.locals.push_label(f);
        }
        self
    }

    /// Inside a data declaration the sorts being declared are bound as local placeholders (so
    /// that shadowing and scoping are the ordinary ones); `X {ℓ̄}` with each level equal to the
    /// declaration's own parameter at that place is then the same as `X` (the printer writes
    /// `X {ᾱ}`), and at any other levels the signature is invalid.
    ///
    /// It binds the sorts `names`, and inside them the declaration's `parameters`, in a scope that has no locals yet. A sort binds whatever its
    /// spelling, `_` too; a parameter `_` binds nothing (docs/listing.md, "What a name means in core text").
    pub fn with_sort_markers(mut self, names: &[String], parameters: &[String]) -> Scope<'g> {
        assert_eq!(
            self.locals.len(),
            0,
            "with_sort_markers needs a scope with no locals: the sorts of a declaration are bound outside everything else"
        );
        for sort in names {
            self.locals.push_label(sort);
        }
        for x in parameters {
            self.locals.push(x);
        }
        self.sort_markers = names.to_vec();
        self
    }

    /// Collect every identifier occurrence this scope resolves into `sink` (for the editor).
    pub fn with_refs(mut self, sink: Option<&RefSink>) -> Scope<'g> {
        self.refs = sink.cloned();
        self
    }

    /// Record an occurrence at exactly `span` (no narrowing).
    fn note_exact(&self, span: Span, kind: RefKind, target: Option<&str>) {
        if let Some(sink) = &self.refs {
            sink.borrow_mut().push(Ref {
                span,
                kind,
                target: target.map(str::to_owned),
            });
        }
    }

    fn note(&self, span: Span, kind: RefKind, target: Option<&str>) {
        self.note_as(span, kind, target, target);
    }

    /// Record an occurrence whose target (the key the editor knows it by) differs from the name
    /// as `written` — a constructor, keyed `X.c`, written `c`.
    fn note_as(&self, span: Span, kind: RefKind, written: Option<&str>, target: Option<&str>) {
        if let Some(sink) = &self.refs {
            // a node wider than the name (`f {ℓ}`, `elim X {ℓ}`) is narrowed to the name itself,
            // its first occurrence in the node's text
            let span = match written {
                Some(x) if span.end - span.start > x.len() => self
                    .src
                    .get(span.start..span.end)
                    .and_then(|s| {
                        // past the keyword of `elim X {…}`, whose letters a sort name may share
                        let from = if s.starts_with("elim") { 4 } else { 0 };
                        s[from..].find(x).map(|k| from + k)
                    })
                    .map_or(span, |k| Span {
                        start: span.start + k,
                        end: span.start + k + x.len(),
                    }),
                _ => span,
            };
            sink.borrow_mut().push(Ref {
                span,
                kind,
                target: target.map(str::to_owned),
            });
        }
    }

    /// Earlier constructors of the declaration being read, usable in boundary terms.
    pub fn with_provisional_cons(mut self, cons: &'g ProvisionalCons) -> Scope<'g> {
        self.provisional_cons = Some(cons);
        self
    }

    /// The constructor a BARE name denotes — among those of the declaration being read, this
    /// load's and the installed ones: `None` if none bears the name, the one that does, or, when
    /// constructors of several sorts bear it, the error saying to write it by its sort
    /// ([`FrontErrorKind::AmbiguousName`]; `docs/kernel/signatures.md`, "Names" — the core format
    /// resolves nothing by type).
    fn con_ref(&self, x: &str, span: Span) -> Result<Option<KnownCon>, FrontError> {
        let provisional = self.provisional_cons.and_then(|p| p.named(x));
        match usize::from(provisional.is_some()) + self.env.con_count(x) {
            0 => Ok(None),
            1 => Ok(provisional
                .cloned()
                .or_else(|| self.env.cons_named(x).pop())),
            _ => {
                // (a candidate whose sort's name ordinary locals hide here is written past them)
                let ordinary =
                    |i: u32| self.locals.len() - 1 - i as usize >= self.sort_markers.len();
                let spellings: Vec<String> = (self.con_candidates(x).iter())
                    .map(|k| {
                        let hidden =
                            |&p: &u32| self.locals.index_of(&k.sort_name, p).is_ok_and(ordinary);
                        match (0..).take_while(hidden).count() {
                            0 => format!("`{}`", k.qualified()),
                            n => format!("`{}@{n}.{x}`", k.sort_name),
                        }
                    })
                    .collect();
                Err(self.err(
                    FrontErrorKind::AmbiguousName,
                    span,
                    format!(
                        "`{x}` names constructors of several data types here — write it by its sort: {}",
                        spellings.join(" or ")
                    ),
                ))
            }
        }
    }

    /// Every constructor named `x` in view, innermost first: the declaration being read's, this
    /// load's, the installed ones.
    fn con_candidates(&self, x: &str) -> Vec<KnownCon> {
        let mut found: Vec<KnownCon> = self
            .provisional_cons
            .and_then(|p| p.named(x))
            .cloned()
            .into_iter()
            .collect();
        found.extend(self.env.cons_named(x));
        found
    }

    /// `x.c` read as a constructor written by its sort (`X.c`): `None` when `x` does not name a
    /// sort here — an ordinary local (which shadows any sort), a definition, a record, nothing —
    /// and the text is a projection after all; otherwise sort `x`'s constructor `c`, or the error
    /// that it has none. A sort of the declaration being read is in scope as a placeholder local
    /// (`sort_markers`); its constructors are the provisional ones read so far.
    fn qualified_con(
        &self,
        x: &str,
        past: u32,
        c: &str,
        span: Span,
    ) -> Option<Result<KnownCon, FrontError>> {
        let no_such = |what: String| Some(Err(self.err(FrontErrorKind::UnboundName, span, what)));
        let head = || stated(x, past);
        let found = self.locals.index_of(x, past);
        if let Ok(i) = found {
            let level = self.locals.len() - 1 - i as usize;
            if level >= self.sort_markers.len() {
                return None;
            }
            return match self.provisional_cons.and_then(|p| p.named(c)) {
                Some(k) if k.sort.sort as usize == level => Some(Ok(k.clone())),
                // a mutual signature's constructor, written by the wrong sort
                Some(k) => no_such(format!(
                    "`{0}.{c}`: `{c}` constructs `{1}`, not `{0}` — it is written `{2}`",
                    head(),
                    k.sort_name,
                    k.qualified()
                )),
                None => no_such(format!(
                    "`{0}.{c}`: no constructor `{c}` of sort `{0}` is declared before this point",
                    head()
                )),
            };
        }
        // (past the top-level item stands no sort: the text is a projection, from whatever that is)
        if found != Err(0) || self.env.lookup_def(x).is_some() {
            return None;
        }
        match self.env.lookup_data(x) {
            Some(DataName::Sort(s)) => match self.env.con_of_sort(s, c) {
                Some(k) => Some(Ok(k)),
                // a mutual signature's constructor written by the wrong sort is said so
                None => match self
                    .env
                    .cons_named(c)
                    .into_iter()
                    .find(|k| k.sort.data == s.data)
                {
                    Some(k) => no_such(format!(
                        "`{0}.{c}`: `{c}` constructs `{1}`, not `{0}` — it is written `{2}`",
                        head(),
                        k.sort_name,
                        k.qualified()
                    )),
                    None => no_such(format!(
                        "`{0}.{c}`: sort `{0}` has no constructor `{c}`",
                        head()
                    )),
                },
            },
            Some(DataName::Record(_)) | None => None,
        }
    }

    /// The term for a resolved constructor reference written `written` (bare or `X.c`) with
    /// level arguments `levels` and, packed by the application arm, fields `args`: a point
    /// constructor applied to exactly its fields (no level arguments — the type supplies them,
    /// R3), or a path constructor, the constant `c{ℓ̄}` (no packed fields: it is applied by
    /// ordinary application).
    fn con_term(
        &mut self,
        k: &KnownCon,
        written: &str,
        span: Span,
        levels: &[Level],
        args: &[TmId],
    ) -> Result<TmId, FrontError> {
        match k.arity {
            Some(n) => self.con((k.cref, n), written, span, levels, args),
            None => {
                assert!(
                    args.is_empty(),
                    "a path constructor's arguments are not packed"
                );
                let ts = self.terms();
                let ls: Vec<_> = levels.iter().map(|l| ts.level(l.clone())).collect();
                let args = ts.level_args(&ls);
                Ok(ts.add(Tm::PathCon(k.cref, args)))
            }
        }
    }

    /// Resolve a list of written level arguments.
    fn levels(&self, ls: &[RawLevel]) -> Result<Vec<Level>, FrontError> {
        ls.iter().map(|l| self.level(l)).collect()
    }

    /// Record `X.c` (the node at `span`, its head `X` at `xspan`) for the editor: the sort at
    /// `X`, the constructor at the `.c` token — whole, dot included, as the editor's lexer sees
    /// it, found after the head.
    fn note_qualified_con(&self, x: &str, xspan: Span, c: &str, span: Span, k: &KnownCon) {
        if self.refs.is_some() {
            self.note_exact(xspan, RefKind::Sort, Some(x));
            let dotted = format!(".{c}");
            if let Some(off) = self
                .src
                .get(xspan.end..span.end)
                .and_then(|s| s.find(&dotted))
            {
                let start = xspan.end + off;
                let dot = Span {
                    start,
                    end: start + dotted.len(),
                };
                self.note_exact(dot, RefKind::Con, Some(&k.qualified()));
            }
        }
    }

    /// Record a constructor occurrence for the editor: the span of the name as WRITTEN (bare `c`,
    /// narrowed out of `c {ℓ̄}`; or the `.c` of `X.c`), its target the constructor by its sort,
    /// `X.c` — the key the editor's tables know it by, unique where the bare name is not.
    fn note_con(&self, span: Span, k: &KnownCon, c: &str) {
        if self.refs.is_some() {
            self.note_as(span, RefKind::Con, Some(c), Some(&k.qualified()));
        }
    }

    fn terms(&self) -> &'g Terms {
        self.env.globals.terms()
    }

    fn err(&self, kind: FrontErrorKind, span: Span, message: String) -> FrontError {
        FrontError {
            kind,
            message,
            pos: Some(line_col(self.src, span.start)),
            span: Some((span.start, span.end)),
            definition: None,
            limit: None,
        }
    }

    /// Resolve a term in the current scope. The descent is as deep as the term's nesting, so it
    /// probes the session's stack budget (`Globals::limits`) once per term and refuses, with a
    /// located [`FrontErrorKind::ResourceLimit`] error, a term nested deeper than the thread can
    /// follow — the parser ahead of it probes too, but reads some shapes in less stack per level
    /// than this pass lowers them in (a nest of projections, `((x).a).a`, measured), so its passing a
    /// term is no guarantee this pass could (`antt_terms::stack`).
    pub fn term(&mut self, r: &Raw) -> Result<TmId, FrontError> {
        if self.env.globals.limits().stack.exhausted() {
            return Err(self.too_deep(r.span()));
        }
        let t = match r {
            Raw::App(..) => self.app(r)?,
            _ => self.term_inner(r)?,
        };
        self.spans.insert(t, r.span());
        Ok(t)
    }

    #[cold]
    #[inline(never)]
    fn too_deep(&self, span: Span) -> FrontError {
        let limit = Some(antt_terms::store::Resource::Stack);
        let refusal = self.err(
            FrontErrorKind::ResourceLimit,
            span,
            format!(
                "deep nesting: resolving the names in this term needs more than the {} MiB of \
                 stack the checker runs with — it is nested deeper than the reader can follow (a \
                 limit of this build of the checker, not a judgment about the input; inputs close \
                 to it may pass on one build and not another)",
                self.env.globals.limits().stack.bytes() >> 20
            ),
        );
        FrontError { limit, ..refusal }
    }

    fn term_inner(&mut self, r: &Raw) -> Result<TmId, FrontError> {
        let ts = self.terms();
        Ok(match r {
            Raw::Var(x, past, span) => self.resolve(x, *past, *span, &[])?,
            Raw::Inst(x, past, levels, span) => self.inst(x, *past, levels, *span)?,
            Raw::Type(l, _) => {
                let l = self.level(l)?;
                let l = ts.level(l);
                ts.add(Tm::Type(l))
            }
            Raw::Pi(x, a, b, _) => {
                let a = self.term(a)?;
                let b = self.under(x, |s| s.term(b))?;
                ts.add(Tm::Pi(ts.name(x), a, b))
            }
            Raw::Pis(xs, a, b, _) => {
                let doms = self.group_domains(xs.len(), a)?;
                let mut t = self.under_all(xs.iter().map(|(x, _)| x), |s| s.term(b))?;
                self.listed += xs.len();
                for ((x, _), dom) in xs.iter().zip(doms).rev() {
                    t = ts.add(Tm::Pi(ts.name(x), dom, t));
                }
                t
            }
            Raw::Lam(sort, x, b, _) => {
                let b = self.under(x, |s| s.term(b))?;
                match sort {
                    BinderSort::Term => ts.add(Tm::Lam(ts.name(x), b)),
                    BinderSort::Interval => ts.add(Tm::ILam(ts.name(x), b)),
                    BinderSort::Cof => ts.add(Tm::CLam(ts.name(x), b)),
                }
            }

            // ---- the cubical forms ----
            Raw::I(_) => ts.add(Tm::IType),
            Raw::I0(_) => ts.add(Tm::I0),
            Raw::I1(_) => ts.add(Tm::I1),
            Raw::CofTy(_) => ts.add(Tm::CofType),
            Raw::CofTop(_) => ts.add(Tm::CofTop),
            Raw::CofBot(_) => ts.add(Tm::CofBot),
            Raw::CofSym(c, at, _) => match self.env.lookup_def(c) {
                Some(d) => {
                    self.note(*at, RefKind::Def, Some(c));
                    ts.add(Tm::CofSym(d))
                }
                None => {
                    return Err(self.err(
                        FrontErrorKind::UnboundName,
                        *at,
                        format!("`Υ {c}`: no definition named `{c}` comes before this point. A proposition symbol names a definition, not a data type or a variable, and a built-in is written with its module, in quotes: `Υ \"Prim.Fiber\"`"),
                    ));
                }
            },
            Raw::Star(_) => ts.add(Tm::Prf),
            Raw::CofEq(a, b, _) => {
                let (a, b) = (self.term(a)?, self.term(b)?);
                ts.add(Tm::CofEq(a, b))
            }
            Raw::CofAnd(a, b, _) => {
                let (a, b) = (self.term(a)?, self.term(b)?);
                ts.add(Tm::CofAnd(a, b))
            }
            Raw::CofOr(a, b, _) => {
                let (a, b) = (self.term(a)?, self.term(b)?);
                ts.add(Tm::CofOr(a, b))
            }
            Raw::PrfTy(phi, _) => {
                let phi = self.term(phi)?;
                ts.add(Tm::PrfType(phi))
            }
            // λ [φ]. t binds the proof; `*` denotes it, and as a variable it is spelled `"*"`, which is
            // how the printer writes one that means it
            Raw::LamP(phi, b, _) => {
                let phi = self.term(phi)?;
                let b = self.under("*", |s| s.term(b))?;
                ts.add(Tm::LamP(phi, b))
            }
            // Ext (ī. A) [faces]: A and the faces under the binders
            Raw::Ext(xs, a, faces, _) => {
                let (a, sys) = self.under_all(xs, |s| {
                    let a = s.term(a)?;
                    let sys = s.sys(faces)?;
                    Ok((a, sys))
                })?;
                let body = ts.add(Tm::ExtBody(a, sys));
                self.listed += xs.len();
                xs.iter()
                    .rev()
                    .fold(body, |b, x| ts.add(Tm::Ext(ts.name(x), b)))
            }
            // the path spelling: the endpoints are written OUTSIDE the binder (the kernel helper
            // weakens them under it)
            Raw::PathP(x, a, a0, a1, _) => {
                let body = self.under(x, |s| s.term(a))?;
                let (a0, a1) = (self.term(a0)?, self.term(a1)?);
                ts.pathp(ts.name(x), body, a0, a1)
            }
            Raw::PLam(x, b, _) => {
                let b = self.under(x, |s| s.term(b))?;
                ts.add(Tm::ExtLam(ts.name(x), b))
            }
            Raw::ExtApp(e, dims, _) => {
                let mut run = vec![self.term(e)?];
                for r in dims {
                    run.push(self.term(r)?);
                }
                ts.add(Tm::ExtApp(ts.args(&run)))
            }
            Raw::SubTy(a, phi, u, _) => {
                let (a, phi, u) = (self.term(a)?, self.term(phi)?, self.term(u)?);
                ts.add(Tm::SubTy(a, phi, u))
            }
            Raw::InS(t, _) => {
                let t = self.term(t)?;
                ts.add(Tm::InS(t))
            }
            Raw::OutS(t, _) => {
                let t = self.term(t)?;
                ts.add(Tm::OutS(t))
            }
            Raw::Sys(comps, _) => self.sys(comps)?,
            Raw::Coe(r, s, x, a, t, _) => {
                let (r, s) = (self.term(r)?, self.term(s)?);
                let line = self.bind(x, a)?;
                let t = self.term(t)?;
                ts.add(Tm::Coe(r, s, line, t))
            }
            Raw::FCoe(r, s, x, a, t, _) => {
                let (r, s) = (self.term(r)?, self.term(s)?);
                let line = self.bind(x, a)?;
                let t = self.term(t)?;
                ts.add(Tm::FCoe(r, s, line, t))
            }
            Raw::TCoe(r, s, x, a, es, t, _) => {
                let (r, s) = (self.term(r)?, self.term(s)?);
                let applied = self.under(x, |s| s.term(a))?;
                // (the kernel refuses any other line)
                let spec = crate::readback::spec_of(ts, applied).unwrap_or(applied);
                self.spans.insert(spec, a.span());
                let mut parts = vec![r, s, ts.add(Tm::Bind(ts.name(x), spec)), self.term(t)?];
                for e in es {
                    parts.push(self.term(e)?);
                }
                let args = ts.args(&parts);
                ts.add(Tm::TCoe(args))
            }
            Raw::HCom(r, s, a, tubes, cap, _) => {
                let mut parts = vec![self.term(r)?, self.term(s)?, self.term(a)?, self.term(cap)?];
                for (phi, x, t) in tubes {
                    parts.push(self.term(phi)?);
                    parts.push(self.bind(x, t)?);
                }
                let args = ts.args(&parts);
                ts.add(Tm::HCom(args))
            }
            Raw::V(r, a, b, e, _) => {
                let (r, a, b, e) = (self.term(r)?, self.term(a)?, self.term(b)?, self.term(e)?);
                ts.add(Tm::V(r, a, b, e))
            }
            Raw::VIn(parts, _) => {
                let mut out = Vec::with_capacity(parts.len());
                for p in parts {
                    out.push(self.term(p)?);
                }
                ts.add(Tm::VIn(ts.args(&out)))
            }
            Raw::VProj(parts, _) => {
                let mut out = Vec::with_capacity(parts.len());
                for p in parts {
                    out.push(self.term(p)?);
                }
                ts.add(Tm::VProj(ts.args(&out)))
            }
            Raw::Box(r, s, cap_ty, sides, a, _) => {
                let mut parts = vec![
                    self.term(r)?,
                    self.term(s)?,
                    self.term(cap_ty)?,
                    self.term(a)?,
                ];
                for (phi, x, b, u) in sides {
                    parts.push(self.term(phi)?);
                    parts.push(self.bind(x, b)?);
                    parts.push(self.term(u)?);
                }
                let args = ts.args(&parts);
                ts.add(Tm::Box(args))
            }
            Raw::Cap(r, s, cap_ty, tubes, t, _) => {
                let mut parts = vec![
                    self.term(r)?,
                    self.term(s)?,
                    self.term(cap_ty)?,
                    self.term(t)?,
                ];
                for (phi, x, b) in tubes {
                    parts.push(self.term(phi)?);
                    parts.push(self.bind(x, b)?);
                }
                let args = ts.args(&parts);
                ts.add(Tm::Cap(args))
            }
            // (not reached: `term` has sent it there already)
            Raw::App(..) => self.app(r)?,
            Raw::Elim(x, levels, span) => match self.env.lookup_data(x) {
                Some(DataName::Sort(s)) => {
                    self.note(*span, RefKind::Sort, Some(x));
                    let ls = levels
                        .iter()
                        .map(|l| self.level(l))
                        .collect::<Result<Vec<_>, _>>()?;
                    let ls: Vec<_> = ls.iter().map(|l| ts.level(l.clone())).collect();
                    let args = ts.level_args(&ls);
                    ts.add(Tm::Elim(s, args))
                }
                _ => {
                    return Err(self.err(
                        FrontErrorKind::UnboundName,
                        *span,
                        format!("`elim {x}`: `{x}` is not a data type's sort"),
                    ));
                }
            },
            Raw::Let(x, a, t, u, _) => {
                let a = self.term(a)?;
                let t = self.term(t)?;
                let u = self.under(x, |s| s.term(u))?;
                ts.add(Tm::Let(ts.name(x), a, t, u))
            }
            Raw::The(a, t, _) => {
                let a = self.term(a)?;
                let t = self.term(t)?;
                ts.add(Tm::The(a, t))
            }
            // each field is in scope, by its name, in the later field types
            Raw::RecTy(fields, _) => {
                let fields = fields.iter().map(|(f, a)| (Cow::from(&**f), &**f, a));
                self.rec_ty(fields, true)?
            }
            // the fields are named 0, 1, …; a component is in scope in the later ones by the
            // binder it was written with (`_` binds nothing nameable)
            Raw::Sigma(comps, _) => {
                let places = comps.iter().enumerate();
                let places = places.map(|(k, (x, a))| (Cow::from(k.to_string()), &**x, a));
                self.rec_ty(places, false)?
            }
            Raw::Rec(fields, _) => {
                let mut out = Vec::with_capacity(fields.len());
                for (f, t) in fields {
                    out.push((ts.name(f), self.term(t)?));
                }
                let fs = ts.fields(&out);
                ts.add(Tm::Rec(fs))
            }
            Raw::Proj(t, f, levels, span) => match self.dotted_name(t, f, levels, *span)? {
                Some(named) => named,
                None => ts.add(Tm::Proj(self.term(t)?, ts.name(f))),
            },
            // (a `Paren` is no name, so the arms that look for one at a spine's head or under a dot do not match)
            Raw::Paren(t, _) => self.term(t)?,
            Raw::Hole(span) => {
                self.note(*span, RefKind::Hole, None);
                let m = MetaId(self.next_meta);
                self.next_meta += 1;
                ts.add(Tm::Meta(m))
            }
            Raw::Lit(it, span) => self.literal(it, *span)?,
        })
    }

    /// A native literal, in the one spelling that its extension prints.
    #[inline(never)]
    fn literal(&self, written: &str, span: Span) -> Result<TmId, FrontError> {
        let (name, text) = written.split_once(' ').expect("the lexer found a space");
        let g = self.env.globals;
        let bound = g.natives().iter().find_map(|(ext, it)| {
            let scalar = it.scalar().filter(|_| it.name() == name)?;
            let DataName::Sort(sort) = g.lookup_data(scalar.sort())? else {
                return None;
            };
            (g.native_bindings().ext_of(sort) == Some(ext)).then_some((ext, scalar))
        });
        let Some((ext, scalar)) = bound else {
            let why = format!(
                "no literals of `{name}` are read here: in core text `antt check` reads none, and `antt-core` those of the extensions after --allow-native-ext"
            );
            return Err(self.err(FrontErrorKind::UnboundName, span, why));
        };
        let parsed = scalar.parse(text).filter(|it| scalar.is_canonical(it));
        let why = match parsed.map(|it| (scalar.print(&it), it)) {
            Some((printed, bytes)) if printed == text => {
                let (ts, bytes) = (self.terms(), bytes.into());
                return Ok(ts.add(Tm::Lit(ts.lit(Lit { ext, bytes }).0)));
            }
            Some((it, _)) if it.len() <= 80 => format!("write this literal `\\{name} {it}`"),
            Some(_) => {
                "write this literal as antt prints it: no leading zero, no needless or upper-case escape"
                    .into()
            }
            None => {
                let sample = scalar.print(&scalar.witness());
                format!("this is no literal of `{name}`; one is `\\{name} {sample}`")
            }
        };
        Err(self.err(FrontErrorKind::Parse, span, why))
    }

    /// An application. `term` calls it directly, so that a nest of applications does not pay `term_inner`'s frame.
    #[inline(never)]
    fn app(&mut self, r: &Raw) -> Result<TmId, FrontError> {
        // flatten the spine so that `c t₁ … tₙ` with c a constructor becomes one node
        let mut spine = Vec::new();
        let mut head = r;
        while let Raw::App(f, u, _) = head {
            spine.push(&**u);
            head = f;
        }
        spine.reverse();
        if let Some(con) = self.point_constructor(head)? {
            let mut args = Vec::with_capacity(spine.len());
            for u in spine {
                args.push(self.term(u)?);
            }
            let (k, written, span, ls) = &*con;
            return self.con_term(k, written, *span, ls, &args);
        }
        let mut f = self.term(head)?;
        for u in spine {
            let u = self.term(u)?;
            f = self.terms().add(Tm::App(f, u));
        }
        Ok(f)
    }

    /// The POINT constructor that `head` names: bare, with (refused) level arguments, or by its sort, `X.c`. Its
    /// fields are the spine. (Boxed and out of line for [`Self::app`]'s frame.)
    #[inline(never)]
    fn point_constructor(&self, head: &Raw) -> Result<Option<Box<WrittenCon>>, FrontError> {
        let con = match head {
            Raw::Var(x, past, span)
                if self.past_the_locals(x, *past) && self.env.lookup_def(x).is_none() =>
            {
                match self.con_ref(x, *span)? {
                    Some(k) if k.arity.is_some() => {
                        self.note_con(*span, &k, x);
                        Some((k, stated(x, *past).into_owned(), *span, Vec::new()))
                    }
                    _ => None,
                }
            }
            Raw::Inst(x, past, ls, span)
                if self.past_the_locals(x, *past) && self.env.lookup_def(x).is_none() =>
            {
                match self.con_ref(x, *span)? {
                    Some(k) if k.arity.is_some() => {
                        self.note_con(*span, &k, x);
                        let ls = self.levels(ls)?;
                        Some((k, stated(x, *past).into_owned(), *span, ls))
                    }
                    _ => None,
                }
            }
            Raw::Proj(inner, c, ls, span) => match &**inner {
                Raw::Var(x, past, xspan) => match self.qualified_con(x, *past, c, *span) {
                    Some(k) => {
                        let k = k?;
                        if k.arity.is_some() {
                            self.note_qualified_con(x, *xspan, c, *span, &k);
                            let ls = self.levels(ls)?;
                            Some((k, format!("{}.{c}", stated(x, *past)), *span, ls))
                        } else {
                            None
                        }
                    }
                    None => None,
                },
                _ => None,
            },
            _ => None,
        };
        Ok(con.map(Box::new))
    }

    /// `c t̄`: a constructor applied to exactly its fields (no level arguments — the type supplies
    /// parameters and levels, R3).
    fn con(
        &mut self,
        (c, want): (ConRef, usize),
        x: &str,
        span: Span,
        levels: &[Level],
        args: &[TmId],
    ) -> Result<TmId, FrontError> {
        let ts = self.terms();
        if !levels.is_empty() {
            return Err(self.err(
                FrontErrorKind::Parse,
                span,
                format!("the constructor `{x}` takes no level arguments (its type supplies them)"),
            ));
        }
        if args.len() != want {
            return Err(self.err(
                FrontErrorKind::Parse,
                span,
                format!("the constructor `{x}` must be applied to exactly its {want} field(s), found {}; write `λ`s for a partial application", args.len()),
            ));
        }
        let a = ts.args(args);
        Ok(ts.add(Tm::Con(c, a)))
    }

    /// `x. t`: a kernel `Bind` node.
    fn bind(&mut self, x: &str, t: &Raw) -> Result<TmId, FrontError> {
        let body = self.under(x, |s| s.term(t))?;
        let ts = self.terms();
        Ok(ts.add(Tm::Bind(ts.name(x), body)))
    }

    /// `[φ₁ ↦ t₁ | …]` as a kernel `Sys` node.
    fn sys(&mut self, comps: &[(Raw, Raw)]) -> Result<TmId, FrontError> {
        let mut parts = Vec::with_capacity(2 * comps.len());
        for (phi, t) in comps {
            parts.push(self.term(phi)?);
            parts.push(self.term(t)?);
        }
        let ts = self.terms();
        let args = ts.args(&parts);
        Ok(ts.add(Tm::Sys(args)))
    }

    /// `x {ℓ̄}`, with x's mark. (Out of line for `term_inner`'s frame: see [`Self::group_domains`].)
    #[inline(never)]
    fn inst(
        &mut self,
        x: &str,
        past: u32,
        levels: &[RawLevel],
        span: Span,
    ) -> Result<TmId, FrontError> {
        let ts = self.terms();
        if self.sort_markers.iter().any(|m| m == x)
            && let Ok(i) = self.locals.index_of(x, past)
            // the binding that is meant must BE the marker (one of the outermost
            // `sort_markers.len()` locals), not a binder that shadows it
            && (i as usize) >= self.locals.len() - self.sort_markers.len()
        {
            // levels are compared as levels are everywhere, by value: `ℓ ⊔ 0` is `ℓ`
            let mut own = levels.len() == self.level_params.len();
            for (k, l) in levels.iter().enumerate() {
                own &= self.level(l)? == Level::param(LevelParam(k as u32), 0);
            }
            if own {
                return Ok(ts.add(Tm::Var(Ix(i))));
            }
            return Err(self.err(
                FrontErrorKind::Kernel(antt_terms::ErrorKind::InvalidSignature),
                span,
                format!(
                    "inside its own declaration `{0}` can be used only at the declaration's own level parameters: write `{0}`, without level arguments",
                    stated(x, past)
                ),
            ));
        }
        if self.locals.index_of(x, past).is_ok() {
            return Err(self.err(
                FrontErrorKind::Parse,
                span,
                format!(
                    "`{}` is a local variable and takes no level arguments",
                    stated(x, past)
                ),
            ));
        }
        let levels = levels
            .iter()
            .map(|l| self.level(l))
            .collect::<Result<Vec<_>, _>>()?;
        self.resolve(x, past, span, &levels)
    }

    /// What `t.f` is if it is no projection: `Prim.X`, or `X.c`, which alone take level arguments. (Out of
    /// line, likewise. It does not recurse: a projection's own recursion starts from `term_inner`.)
    #[inline(never)]
    fn dotted_name(
        &mut self,
        t: &Raw,
        f: &str,
        levels: &[RawLevel],
        span: Span,
    ) -> Result<Option<TmId>, FrontError> {
        let ts = self.terms();
        // `Prim.X`: a built-in definition by its module, whatever a nearer `X` denotes —
        // unless `Prim` itself is a local or any declaration here (a definition, a sort,
        // a record, a constructor), which hides the module as in the surface language
        if let Raw::Var(p, 0, pspan) = t
            && p == "Prim"
            && self.local_index(p).is_none()
            && self.env.lookup_def(p).is_none()
            && self.env.lookup_data(p).is_none()
            && self.con_candidates(p).is_empty()
        {
            let Some(d) = self.env.lookup_builtin(f) else {
                let has: Vec<&str> = antt_terms::prelude::NAMES
                    .iter()
                    .filter_map(|n| n.strip_prefix("Prim."))
                    .collect();
                return Err(self.err(
                    FrontErrorKind::UnboundName,
                    span,
                    format!(
                        "`Prim.{f}`: the built-in module `Prim` has no `{f}` (it has {})",
                        has.join(", ")
                    ),
                ));
            };
            // the editor: the `.X` token, dot included, is the reference (found after the
            // head, as for `X.c`); `Prim` itself denotes nothing on its own
            if self.refs.is_some() {
                let dotted = format!(".{f}");
                if let Some(off) = self
                    .src
                    .get(pspan.end..span.end)
                    .and_then(|s| s.find(&dotted))
                {
                    let start = pspan.end + off;
                    let dot = Span {
                        start,
                        end: start + dotted.len(),
                    };
                    self.note_exact(dot, RefKind::Def, Some(&format!("Prim.{f}")));
                }
            }
            let ls: Vec<_> = self
                .levels(levels)?
                .into_iter()
                .map(|l| ts.level(l))
                .collect();
            let args = ts.level_args(&ls);
            return Ok(Some(ts.add(Tm::Def(d, args))));
        }
        // `X.c`: a constructor written by its sort (`docs/kernel/signatures.md`, "Names")
        if let Raw::Var(x, past, xspan) = t
            && let Some(k) = self.qualified_con(x, *past, f, span)
        {
            let k = k?;
            self.note_qualified_con(x, *xspan, f, span, &k);
            let ls = self.levels(levels)?;
            return self
                .con_term(&k, &format!("{}.{f}", stated(x, *past)), span, &ls, &[])
                .map(Some);
        }
        if !levels.is_empty() {
            // `Prim.X {ℓ}` meant the builtin, but `Prim` is bound nearer here: say so
            let why = match t {
                Raw::Var(p, 0, _) if p == "Prim" && self.env.lookup_builtin(f).is_some() => {
                    " — here `Prim` is a local or one of this file's declarations, which hides the built-in module `Prim`, so this is read as a projection from it"
                }
                _ => "",
            };
            return Err(self.err(
                FrontErrorKind::Parse,
                span,
                format!("`.{f} {{…}}`: a projection takes no level arguments (only a name does: a definition, a sort, a constructor `X.c`, a builtin `Prim.X`){why}"),
            ));
        }
        // the field name is the span's tail: `t.f`
        let start = span.end.saturating_sub(f.len());
        self.note(
            Span {
                start,
                end: span.end,
            },
            RefKind::Proj,
            None,
        );
        Ok(None)
    }

    /// The domains of (x₁ … xₙ : A) → B: binder k's is A under x₁…xₖ₋₁, none of which it may mention — so it
    /// is resolved with k−1 ANONYMOUS placeholders in scope (weakening), never with the xᵢ visible.
    /// Nested groups multiply these readings and no task of the kernel counts them. So the terms of the second and later readings count against the step limit, for each `Scope`.
    /// Out of line, like [`Self::rec_ty`]: the results they hold while they unbind their names would
    /// widen the frame of `term_inner`, which every level of every term pays for.
    #[inline(never)]
    fn group_domains(&mut self, n: usize, a: &Raw) -> Result<Vec<TmId>, FrontError> {
        let (depth, outermost) = (self.locals.len(), self.again_from.is_none());
        let mut doms = Vec::with_capacity(n);
        let resolved = (|| {
            for k in 0..n {
                if outermost && k == 1 {
                    self.again_from = Some((self.spans.len() + self.listed, a.span()));
                }
                doms.push(self.term(a)?);
                self.locals.push("_"); // anonymous: matches no name
                if let Some((from, at)) = self.again_from
                    && (self.read_again + self.spans.len() + self.listed - from) as u64
                        > self.env.globals.limits().max_steps
                {
                    return Err(self.read_too_often(at));
                }
            }
            Ok(())
        })();
        if outermost && let Some((from, _)) = self.again_from.take() {
            self.read_again += self.spans.len() + self.listed - from;
        }
        self.locals.truncate(depth);
        resolved.map(|()| doms)
    }

    #[cold]
    fn read_too_often(&self, span: Span) -> FrontError {
        use antt_terms::store::{Resource::Steps, ResourceLimitExceeded};
        let limit = self.env.globals.limits().max_steps;
        let stopped = crate::words::for_the_command(&ResourceLimitExceeded {
            resource: Steps,
            bytes: 0,
            limit,
            steps: limit,
        });
        let message = format!(
            "the type in a group `(x y : A)` is read once for each name, which multiplies where groups nest: give each nested type a definition of its own, and write its name in the group. Reading {stopped}"
        );
        FrontError {
            limit: Some(Steps),
            ..self.err(FrontErrorKind::ResourceLimit, span, message)
        }
    }

    /// The record type of these fields: (label, the name under which the later fields' types mean it, type). `by_their_labels`: that name is the label, which binds
    /// whatever its spelling.
    #[inline(never)]
    fn rec_ty<'r>(
        &mut self,
        fields: impl Iterator<Item = (Cow<'r, str>, &'r str, &'r Raw)>,
        by_their_labels: bool,
    ) -> Result<TmId, FrontError> {
        let (ts, depth) = (self.terms(), self.locals.len());
        let mut out = Vec::new();
        let result = (|| {
            for (label, x, a) in fields {
                let a = self.term(a)?;
                out.push((ts.name(&label), a));
                match by_their_labels {
                    true => self.locals.push_label(x),
                    false => self.locals.push(x),
                }
            }
            Ok(())
        })();
        self.locals.truncate(depth);
        result?;
        Ok(ts.add(Tm::RecTy(ts.fields(&out))))
    }

    /// Run `f` with the binders `xs` bound (outermost first).
    fn under_all<'x, T>(
        &mut self,
        xs: impl IntoIterator<Item = &'x String>,
        f: impl FnOnce(&mut Self) -> Result<T, FrontError>,
    ) -> Result<T, FrontError> {
        let depth = self.locals.len();
        for x in xs {
            self.locals.push(x);
        }
        let r = f(self);
        self.locals.truncate(depth);
        r
    }

    /// Run `f` with `x` bound innermost.
    fn under<T>(
        &mut self,
        x: &str,
        f: impl FnOnce(&mut Self) -> Result<T, FrontError>,
    ) -> Result<T, FrontError> {
        self.locals.push(x);
        let r = f(self);
        self.locals.pop();
        r
    }

    /// Innermost local named `x`, as a de Bruijn index. A `_` that is no label is anonymous: nothing refers to it.
    fn local_index(&self, x: &str) -> Option<u32> {
        self.locals.index_of(x, 0).ok()
    }

    /// Whether `x@past` means what a bare `x` would mean with no local of that spelling in scope: the mark
    /// passes over exactly the locals.
    fn past_the_locals(&self, x: &str, past: u32) -> bool {
        self.locals.index_of(x, past) == Err(0)
    }

    /// What `x` means after `past` nearer bindings of its spelling are passed over (docs/listing.md, "What a
    /// name means in core text"): the locals, innermost first; then the top-level item of the name, one
    /// binding whatever it is; then the built-in `Prim.x`.
    fn resolve(
        &mut self,
        x: &str,
        past: u32,
        span: Span,
        levels: &[Level],
    ) -> Result<TmId, FrontError> {
        let ts = self.terms();
        let found = self.locals.index_of(x, past);
        if levels.is_empty()
            && let Ok(i) = found
        {
            // a sort placeholder of the declaration being read counts as the sort
            let level = self.locals.len() - 1 - i as usize;
            if level < self.sort_markers.len() {
                self.note(span, RefKind::Sort, Some(x));
            } else {
                self.note(span, RefKind::Local, None);
            }
            return Ok(ts.add(Tm::Var(Ix(i))));
        }
        let left = found.err().unwrap_or(0);
        let ls: Vec<_> = levels.iter().map(|l| ts.level(l.clone())).collect();
        let args = ts.level_args(&ls);
        if left == 0 {
            if let Some(d) = self.env.lookup_def(x) {
                self.note(span, RefKind::Def, Some(x));
                return Ok(ts.add(Tm::Def(d, args)));
            }
            // a constructor — installed, of this load, or an earlier one of the declaration being
            // read: a point constructor is written applied to exactly its fields, a bare name being
            // the zero-field case (packing of `c t̄` happens in the App arm); a path constructor is a
            // constant with the declaration's level arguments, applied by ordinary application (to
            // the parameters, its fields, its dimension)
            if let Some(k) = self.con_ref(x, span)? {
                self.note_con(span, &k, x);
                return self.con_term(&k, &stated(x, past), span, levels, &[]);
            }
            match self.env.lookup_data(x) {
                Some(DataName::Sort(s)) => {
                    self.note(span, RefKind::Sort, Some(x));
                    return Ok(ts.add(Tm::DataTy(s, args)));
                }
                Some(DataName::Record(r)) => {
                    self.note(span, RefKind::Record, Some(x));
                    return Ok(ts.add(Tm::RecordTy(r, args)));
                }
                None => {}
            }
        }
        // outermost: the kernel's built-in prelude, the implicitly open module `Prim`
        let item = || {
            let env = self.env;
            env.lookup_def(x).is_some()
                || env.lookup_data(x).is_some()
                || !self.con_candidates(x).is_empty()
        };
        if (left == 0 || (left == 1 && item()))
            && let Some(d) = self.env.lookup_builtin(x)
        {
            self.note_as(span, RefKind::Def, Some(x), Some(&format!("Prim.{x}")));
            return Ok(ts.add(Tm::Def(d, args)));
        }
        let hint = if self.level_params.iter().any(|p| p == x) {
            " (it is a level parameter, usable only inside `Type …` or `{…}` level arguments)"
        } else {
            ""
        };
        let message = match past {
            0 => format!(
                "`{x}` is not in scope: not a local variable, nor a definition admitted earlier{hint}"
            ),
            _ => format!(
                "`{x}@{past}` is not in scope: the mark passes over more bindings of `{x}` than there are here"
            ),
        };
        Err(self.err(FrontErrorKind::UnboundName, span, message))
    }

    /// Probed like [`Scope::term`]: a `⊔` chain is read by the parser one probed frame per level
    /// and this recursion's frame is as large, so it would reach the end of the stack a breath
    /// after the parser stopped refusing.
    fn level(&self, l: &RawLevel) -> Result<Level, FrontError> {
        if self.env.globals.limits().stack.exhausted() {
            return Err(self.too_deep(level_span(l)));
        }
        Ok(match l {
            RawLevel::Num(n) => Level::constant(*n),
            RawLevel::Var(a, span) => match self.level_params.iter().position(|p| p == a) {
                Some(i) => {
                    self.note(*span, RefKind::LevelParam, None);
                    Level::param(LevelParam(i as u32), 0)
                }
                None => {
                    return Err(self.err(
                        FrontErrorKind::UnboundName,
                        *span,
                        format!("`{a}` is not a level parameter of this definition"),
                    ));
                }
            },
            RawLevel::Plus(inner, n) => match self.level(inner)?.plus(*n) {
                Some(l) => l,
                None => {
                    return Err(self.err(
                        FrontErrorKind::Parse,
                        level_span(l),
                        "a universe level this large is not supported".into(),
                    ));
                }
            },
            RawLevel::Max(l, r) => self.level(l)?.max(&self.level(r)?),
        })
    }
}

fn level_span(mut l: &RawLevel) -> Span {
    // down the left spine by a loop: asked for on the error path, where no stack may be left
    loop {
        match l {
            RawLevel::Var(_, s) => return *s,
            RawLevel::Plus(a, _) | RawLevel::Max(a, _) => l = a,
            RawLevel::Num(_) => return Span { start: 0, end: 0 },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Locals;

    /// The index agrees with the innermost-first scan it replaces: shadowing, anonymous binders,
    /// unbinding by `pop`/`truncate`, and a mark that passes over so many.
    #[test]
    fn locals_index_matches_a_scan() {
        let scan = |names: &[&str], x: &str, past: u32| -> Result<u32, u32> {
            let mut found = (names.iter().rev().enumerate()).filter(|(_, y)| **y == x && x != "_");
            let there = found.clone().count() as u32;
            let at = found.nth(past as usize);
            at.map(|(i, _)| i as u32).ok_or(past.saturating_sub(there))
        };
        let script = ["x", "y", "_", "x", "", "z", "y"];
        let mut l = Locals::default();
        let mut names: Vec<&str> = Vec::new();
        for (k, x) in script.iter().enumerate() {
            l.push(x);
            names.push(x);
            for (q, past) in ["x", "y", "z", "_", "", "w"]
                .iter()
                .flat_map(|q| (0..4).map(move |p| (q, p)))
            {
                assert_eq!(
                    l.index_of(q, past),
                    scan(&names, q, past),
                    "after {k} pushes, {q}@{past}"
                );
            }
        }
        l.truncate(4);
        names.truncate(4);
        for q in ["x", "y", "z", "_", "w"] {
            assert_eq!(l.index_of(q, 0), scan(&names, q, 0), "after truncate, {q}");
            assert_eq!(
                l.index_of(q, 1),
                scan(&names, q, 1),
                "after truncate, {q}@1"
            );
        }
        l.pop();
        names.pop();
        assert_eq!(l.index_of("x", 0), scan(&names, "x", 0));
        assert_eq!(l.len(), 3);
        // (a sort or a label `_` is found, past a binder `_`, which is not counted)
        let mut named = Locals::default();
        named.push_label("_");
        named.push("_");
        assert_eq!(
            (named.index_of("_", 0), named.index_of("_", 1)),
            (Ok(1), Err(0))
        );
        named.pop();
        named.pop();
        assert_eq!(named.index_of("_", 0), Err(0));
        let from = Locals::from_names(vec!["a".into(), "_".into(), "a".into()]);
        assert_eq!(
            (
                from.index_of("a", 0),
                from.index_of("a", 1),
                from.index_of("_", 0),
                from.len()
            ),
            (Ok(0), Ok(2), Err(0), 3)
        );
    }
}
