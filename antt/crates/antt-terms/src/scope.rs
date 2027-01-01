// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The walk that holds a term to the grammar of raw terms (`docs/kernel/raw-terms.md`): bound variables of the right class, items that
//! exist, levels in scope. It types nothing.

use crate::data::{ConDecl, DataDecl, PathCon};
use crate::error::{Error, ErrorKind};
use crate::eval::Ev;
use crate::level::Level;
use crate::store::Tables;
use crate::syntax::{ConRef, LevelId, SortRef, Terms, Tm, TmId};
use crate::value::Store;

mod met;
mod reads;
pub(crate) use met::Met;

type R<T> = Result<T, Error>;

/// The class of a variable, which its binder writes (`docs/kernel/raw-terms.md`, section 2).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Dim,
    Cof,
    Proof,
    Term,
}

impl Class {
    /// Of the variable that a Π over the domain `a` binds: what `a`'s text shows.
    fn of_domain(ts: &Terms, a: TmId) -> Class {
        match ts.get(a) {
            Tm::IType => Class::Dim,
            Tm::CofType => Class::Cof,
            Tm::PrfType(_) => Class::Proof,
            _ => Class::Term,
        }
    }
}

/// What a place in a raw term asks for (`docs/kernel/raw-terms.md`, section 2).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    /// r: `0`, `1` or a dimension variable.
    Dim,
    /// φ: a cofibration.
    Cof,
    /// φ, as a part of a cofibration that is an argument.
    CofInArg,
    /// t: a term. A Kan type is one.
    Term,
    /// K: a term, or a pretype by its shape.
    Classifier,
    /// D: those, and the binder sorts `𝕀`, `𝔽`, `[φ]`.
    Domain,
    /// N: a term, a dimension, a cofibration or `*`.
    Arg,
    /// S: a data sort's name and its parameters. No variable has this class.
    Spec,
}

impl Place {
    fn takes_terms(self) -> bool {
        !matches!(
            self,
            Place::Dim | Place::Cof | Place::CofInArg | Place::Spec
        )
    }

    fn takes_pretypes(self) -> bool {
        matches!(self, Place::Classifier | Place::Domain)
    }

    fn name(self) -> &'static str {
        match self {
            Place::Dim => "a dimension",
            Place::Cof | Place::CofInArg => "a cofibration",
            Place::Term => "a term",
            Place::Classifier => "a type or a pretype",
            Place::Domain => "the domain of a function type",
            Place::Arg => "an argument",
            Place::Spec => "the line of a `tcoe`, a data sort's name and its parameters,",
        }
    }
}

/// What [`scope_check`] knows of where it stands.
struct Scope<'a, 'v> {
    /// The class of the variable at an index of the context that the walked term stands in.
    /// `None` past that context's end.
    outer: &'a dyn Fn(&Store<'v>, u32) -> Option<Class>,
    /// The classes of the binders entered since the root, outermost first.
    entered: Vec<Class>,
    /// The places in `entered` of those that are no terms, and a bit for each of them among the nearest 64.
    others: Vec<u32>,
    near: u64,
    /// How many of the nearest variables are terms, and the numbers of the root and of the nearest binder ([`Met::binder`]).
    terms: u32,
    root: u32,
    binder: u32,
    /// How many level parameters are in scope.
    nlevels: u32,
    /// Level arguments of this walk that are in scope and small: a check reads every summand of its level.
    levels_seen: LevelsSeen,
}

impl<'a, 'v> Scope<'a, 'v> {
    fn new(
        st: &mut Store<'v>,
        outer: &'a dyn Fn(&Store<'v>, u32) -> Option<Class>,
        nlevels: u32,
    ) -> Self {
        // (to count too few only makes a node go by [`Scope::seen`])
        let terms = (0..64).take_while(|&i| outer(st, i) == Some(Class::Term));
        let (terms, root) = (terms.count(), st.met.binder());
        Scope {
            outer,
            entered: Vec::new(),
            others: Vec::new(),
            near: 0,
            terms: terms as u32,
            root,
            binder: root,
            nlevels,
            levels_seen: Default::default(),
        }
    }

    fn enter(&mut self, st: &mut Store<'v>, class: Class) {
        let place = self.entered.len() as u32;
        self.others.extend((class != Class::Term).then_some(place));
        self.near = self.near << 1 | u64::from(class != Class::Term);
        self.entered.push(class);
        self.terms = (self.terms + 1) * u32::from(class == Class::Term);
        self.binder = st.met.binder();
    }

    /// What a node sees of this context. Two contexts that give the same have the same class at each index that it may name.
    fn seen(&self, reach: Reach) -> Seen {
        let (depth, mut left) = (self.entered.len() as u32, self.near & reach.named);
        let near = std::iter::from_fn(|| {
            let index = (left != 0).then(|| left.trailing_zeros());
            left &= left.wrapping_sub(1);
            index
        });
        let far = &self.others[..self.others.len() - self.near.count_ones() as usize];
        let named = near.chain(far.iter().rev().map(|at| depth - 1 - at));
        let (mut named, mut word) = (named.take_while(|it| *it < reach.bound), 0);
        for index in named.by_ref().take(4) {
            let class = self.entered[(depth - 1 - index) as usize];
            word = word << 16 | u64::from(index.min(FAR) << 2 | (class as u32 + 1));
        }
        // (the indices rise, so the last is the largest)
        match named.next().is_some() || word >> 2 & u64::from(FAR) == u64::from(FAR) {
            true => Seen::Under(self.binder),
            false => Seen::Others(self.root, depth.min(reach.bound), word),
        }
    }

    /// To hand to [`Scope::leave`].
    fn here(&self) -> (usize, u64, u32, u32) {
        (self.entered.len(), self.near, self.terms, self.binder)
    }

    fn leave(&mut self, (depth, near, terms, binder): (usize, u64, u32, u32)) {
        self.entered.truncate(depth);
        while self.others.pop_if(|at| *at as usize >= depth).is_some() {}
        (self.near, self.terms, self.binder) = (near, terms, binder);
    }
}

type LevelsSeen = std::collections::HashSet<LevelId, crate::store::FixedState>;

/// Level arguments of one reference that cost no step of their own.
const FREE_LEVEL_ARGS: usize = 16;

/// An index has fourteen bits in [`Seen::Others`], and a class two: `Class::Term`, the last, is never listed.
const FAR: u32 = (1 << 14) - 1;

/// [`Scope::seen`]
enum Seen {
    /// the root, how many of the binders since then are in reach, and the index and class of each of those that is no term and may be named
    Others(u32, u32, u64),
    /// they are too many or too far to list: the number of the nearest binder
    Under(u32),
}

/// The free indices that a term may name.
#[derive(Clone, Copy)]
struct Reach {
    /// All are below this. (`u32::MAX`: no bound is known.)
    bound: u32,
    /// a bit for each of the first 64; those beyond count as named
    named: u64,
}

impl Reach {
    const NONE: Reach = Reach { bound: 0, named: 0 };

    fn of(index: u32) -> Reach {
        let (bound, named) = (index.saturating_add(1), 1u64.checked_shl(index));
        let named = named.unwrap_or(0);
        Reach { bound, named }
    }

    fn max(self, other: Reach) -> Reach {
        let (bound, named) = (self.bound.max(other.bound), self.named | other.named);
        Reach { bound, named }
    }

    /// The same from outside so many binders.
    fn outside(self, binders: usize) -> Reach {
        let by = binders.min(64) as u32;
        let unknown = if self.bound > 64 {
            !u64::MAX.checked_shr(by).unwrap_or(0)
        } else {
            0
        };
        let named = self.named.checked_shr(by).unwrap_or(0) | unknown;
        let bound = match self.bound {
            u32::MAX => u32::MAX,
            bound => bound.saturating_sub(binders as u32),
        };
        Reach { bound, named }
    }
}

/// A context of a declaration, by its size: `all` variables, of which the innermost `dims` are
/// dimensions (a constructor's, in its faces) and the others terms.
#[derive(Clone, Copy)]
pub(crate) struct Vars {
    pub(crate) all: u32,
    pub(crate) dims: u32,
}

/// [`scope_check`] of `t`, at a place for `place`, under `vars` and `nlevels` level parameters: the one pass
/// that an item gets which is admitted on trust (`globals.rs`).
pub(crate) fn scope_ok_at<'v>(
    ev: &Ev<'_, 'v>,
    st: &mut Store<'v>,
    t: TmId,
    place: Place,
    vars: Vars,
    nlevels: u32,
) -> Result<(), Error> {
    let class = |i| {
        if i < vars.dims {
            Class::Dim
        } else {
            Class::Term
        }
    };
    let outer = |_: &Store<'v>, i| (i < vars.all).then(|| class(i));
    let mut sc = Scope::new(st, &outer, nlevels);
    scope_check(ev, st, &mut sc, t, place).map(drop)
}

/// `Err` of [`Error::new`] at `t`, its words formatted here, out of line. [`scope_check`] recurses as
/// deep as the term: built in place, each of its refusals took stack space of its own in every
/// frame of that recursion.
#[cold]
#[inline(never)]
fn refused_at<T>(t: TmId, kind: ErrorKind, words: std::fmt::Arguments<'_>) -> Result<T, Error> {
    Err(Error::new(kind, words.to_string()).at(t))
}

/// The refusal of `t`, which is `what`, at a place for `place`.
#[cold]
#[inline(never)]
fn ill_sorted<T>(t: TmId, what: &str, place: Place) -> Result<T, Error> {
    refused_at(
        t,
        ErrorKind::IllSorted,
        format_args!("{} is wanted here, and this is {what}", place.name()),
    )
}

/// A level occurring in the term `t`: it mentions none but the `nlevels` parameters in scope, and is small
/// ([`Level::is_small`] — which is what keeps level arithmetic away from its bound everywhere else, `level.rs` module doc).
#[inline(never)]
pub(crate) fn level_scoped(t: TmId, l: &Level, nlevels: u32) -> R<()> {
    if !l.params_below(nlevels) {
        refused_at(
            t,
            ErrorKind::LevelScope,
            format_args!(
                "the level `{l}` mentions a parameter the definition does not have (it has {nlevels})"
            ),
        )
    } else if !l.is_small() {
        let why = format_args!("the level `{l}` is too large");
        refused_at(t, ErrorKind::LevelTooLarge, why)
    } else {
        Ok(())
    }
}

/// A level given outside a term (a declared universe): scoped and small.
pub(crate) fn declared_level_ok(ts: &Terms, l: &Level, nlevels: u32) -> R<()> {
    // a throwaway `Type ℓ` node gives the error something to point at
    let t = ts.add(Tm::Type(ts.level(l.clone())));
    level_scoped(t, l, nlevels).or_else(|e| match e.kind {
        ErrorKind::LevelTooLarge => refused_at(
            t,
            e.kind,
            format_args!(
                "a universe level beyond the kernel's bound of {} for written levels",
                Level::INPUT_MAX
            ),
        ),
        _ => Err(e),
    })
}

/// The refusal of `t`, a reference to what is named `name` and takes `want` level arguments, which is given `given`.
#[cold]
#[inline(never)]
fn level_arity<T>(ts: &Terms, t: TmId, name: &str, want: u32, given: usize) -> R<T> {
    let (who, which) = match ts.get(t) {
        Tm::PathCon(..) => (format!("the path constructor `{name}`"), String::new()),
        Tm::Elim(..) => (
            format!("`elim {name}`"),
            format!(
                " (the declaration's {}, then the motive's universe)",
                want - 1
            ),
        ),
        _ => (format!("`{name}`"), String::new()),
    };
    let why = format_args!("{who} takes {want} level argument(s){which} but is given {given}");
    refused_at(t, ErrorKind::LevelArity, why)
}

/// The declaration of the sort `s`, which `t` names: a recorded read.
#[inline(never)]
fn sort_of<'g, 'v>(ev: &Ev<'g, 'v>, st: &mut Store<'v>, t: TmId, s: SortRef) -> R<&'g DataDecl> {
    match ev.has_data(s.data).then(|| ev.data_iface(st, s.data)) {
        Some(decl) if (s.sort as usize) < decl.sorts.len() => Ok(decl),
        Some(decl) => refused_at(
            t,
            ErrorKind::UnknownData,
            format_args!(
                "data declaration `{}` (#{}) has no sort #{}",
                decl.sorts.first().map_or("?", |x| &x.name),
                s.data.0,
                s.sort
            ),
        ),
        None => refused_at(
            t,
            ErrorKind::UnknownData,
            format_args!("data declaration #{} does not exist", s.data.0),
        ),
    }
}

/// The constructor `c`, which `t` names, with its declaration: a recorded read.
#[inline(never)]
fn con_of<'g, 'v>(
    ev: &Ev<'g, 'v>,
    st: &mut Store<'v>,
    t: TmId,
    c: ConRef,
) -> R<(&'g DataDecl, &'g ConDecl)> {
    let decl = ev.has_data(c.data).then(|| ev.data_iface(st, c.data));
    match decl.and_then(|d| Some((d, d.cons.get(c.con as usize)?))) {
        Some(found) => Ok(found),
        None => refused_at(
            t,
            ErrorKind::UnknownData,
            format_args!(
                "data declaration #{} does not exist or has no constructor #{}",
                c.data.0, c.con
            ),
        ),
    }
}

/// `t` is `c t̄` with `given` arguments: the form of a POINT constructor, applied to exactly its fields.
#[inline(never)]
fn point_form(t: TmId, con: &ConDecl, given: usize) -> R<()> {
    if con.path.is_some() {
        refused_at(
            t,
            ErrorKind::ConstructorArity,
            format_args!(
                "`{0}` takes dimensions: it is written as the constant `{0}{{ℓ̄}}` applied to the parameters, its fields and its dimensions",
                con.name
            ),
        )
    } else if given != con.fields.len() {
        let (name, fields) = (&con.name, con.fields.len());
        let why = format_args!("`{name}` takes {fields} field(s) but is given {given}");
        refused_at(t, ErrorKind::ConstructorArity, why)
    } else {
        Ok(())
    }
}

/// `t` is `c{ℓ̄}`: the form of a constructor with dimensions.
#[inline(never)]
fn path_form(t: TmId, con: &ConDecl) -> R<&PathCon> {
    match &con.path {
        Some(path) => Ok(path),
        None => refused_at(
            t,
            ErrorKind::ConstructorArity,
            format_args!(
                "`{}` is a point constructor: it is written applied to exactly its fields, with no level arguments or parameters",
                con.name
            ),
        ),
    }
}

/// [`scope_check`] of `t` under one more binder, of a variable of `class`.
fn scope_check_under<'v>(
    ev: &Ev<'_, 'v>,
    st: &mut Store<'v>,
    sc: &mut Scope<'_, 'v>,
    class: Class,
    t: TmId,
    place: Place,
) -> R<Reach> {
    let here = sc.here();
    sc.enter(st, class);
    let reach = scope_check(ev, st, sc, t, place)?;
    sc.leave(here);
    Ok(reach.outside(1))
}

/// What a part of a cubical form asks for.
#[derive(Clone, Copy)]
enum Part {
    At(Place),
    /// A line or a tube, `z. t`: a bare binder of a dimension around text of this class.
    Line(Place),
}

/// What each part of a cubical form that binds only in a line or a tube asks for, in the order of
/// [`Terms::shape`]: its first parts, and then those of each component, tube, side or index, as
/// often as there is one. It is the table of `docs/kernel/raw-terms.md`, section 3, in that table's
/// letters. A system's components may be pretypes where `pretypes` says so.
fn parts_of(node: Tm, pretypes: bool) -> (&'static [Part], &'static [Part]) {
    const L: Part = Part::Line(Place::Term);
    const R: Part = Part::At(Place::Dim);
    const F: Part = Part::At(Place::Cof);
    const T: Part = Part::At(Place::Term);
    const K: Part = Part::At(Place::Classifier);
    match node {
        Tm::CofEq(..) => (&[R, R], &[]),
        Tm::CofAnd(..) | Tm::CofOr(..) => (&[F, F], &[]),
        Tm::PrfType(_) => (&[F], &[]),
        Tm::Sys(_) if pretypes => (&[], &[F, K]),
        Tm::Sys(_) => (&[], &[F, T]),
        Tm::SubTy(..) => (&[K, F, T], &[]),
        Tm::InS(_) | Tm::OutS(_) => (&[T], &[]),
        Tm::Coe(..) | Tm::FCoe(..) => (&[R, R, L, T], &[]),
        Tm::TCoe(_) => (&[R, R, Part::Line(Place::Spec), T], &[T]),
        Tm::Spec(_) => (&[], &[T]),
        Tm::HCom(_) | Tm::Cap(_) => (&[R, R, T, T], &[F, L]),
        Tm::Box(_) => (&[R, R, T, T], &[F, L, T]),
        Tm::V(..) => (&[R, T, T, T], &[]),
        Tm::VIn(_) | Tm::VProj(_) => (&[R], &[T]),
        _ => unreachable!("every other form has an arm of its own in `scope_check`"),
    }
}

/// The walk: `t` is a raw term of the grammar, of the class that `place` asks for
/// (`docs/kernel/raw-terms.md`). Every variable index is bound and stands at a place for its
/// binder's class. Every former stands where the grammar lets it, and has text of the right class
/// at each of its own places. A point constructor has as many arguments as fields. Every definition
/// and data declaration that is mentioned exists, with the right number of level arguments. Every
/// level is well-scoped and small. There is no metavariable.
///
/// The walk does not ask whether a face can hold: under a face that cannot, and in an item admitted
/// on trust, it is the one test that text gets (beside the grammar of boundary terms, in a
/// constructor's face). After a refusal `sc` is not put back as it was. Items
/// are read through the recording accessors (`def_iface`, `data_iface`, `record_iface`). It gives
/// what `t` may name of its context.
fn scope_check<'v>(
    ev: &Ev<'_, 'v>,
    st: &mut Store<'v>,
    sc: &mut Scope<'_, 'v>,
    t: TmId,
    place: Place,
) -> R<Reach> {
    use Place::{Arg, Classifier, Cof, CofInArg, Dim, Domain, Spec, Term};
    st.step();
    st.probe_stack();
    let ts = ev.terms();
    let nlevels = sc.nlevels;
    let level_ok = |l: &Level| level_scoped(t, l, nlevels);
    // as many level arguments as `name` takes, each in scope and small
    let levels_ok = |st: &mut Store<'v>,
                     seen: &mut LevelsSeen,
                     name: &str,
                     want: u32,
                     ls: crate::syntax::LevelArgs| {
        if ls.len() != want as usize {
            return level_arity(ts, t, name, want, ls.len());
        }
        for k in 0..ls.len() {
            // (a step for each argument past the few that any definition written by hand takes)
            if k >= FREE_LEVEL_ARGS {
                st.step();
            }
            let id = ts.level_arg_id(ls, k);
            if !seen.contains(&id) {
                ts.with_level(id, level_ok)?;
                seen.insert(id);
            }
        }
        Ok(Reach::NONE)
    };
    // may this stand here?
    let (what, fits) = match ts.get(t) {
        Tm::Var(i) => {
            let past = (i.0 as usize).checked_sub(sc.entered.len());
            let class = match past {
                None => Some(sc.entered[sc.entered.len() - 1 - i.0 as usize]),
                Some(i) => (sc.outer)(st, i as u32),
            };
            match class {
                Some(Class::Dim) => (
                    "a variable bound as a dimension",
                    matches!(place, Dim | Arg),
                ),
                Some(Class::Cof) => (
                    "a variable bound as a cofibration",
                    matches!(place, Cof | CofInArg | Arg),
                ),
                Some(Class::Term) => ("a variable bound as a term", place.takes_terms()),
                Some(Class::Proof) => (
                    "a proof variable, which may stand nowhere: a proof is written `*`",
                    false,
                ),
                None => {
                    return refused_at(
                        t,
                        ErrorKind::UnboundVariable,
                        format_args!(
                            "variable index {} is bound by none of the binders in scope",
                            i.0
                        ),
                    );
                }
            }
        }
        Tm::I0 | Tm::I1 => ("a dimension", matches!(place, Dim | Arg)),
        Tm::CofEq(..)
        | Tm::CofAnd(..)
        | Tm::CofOr(..)
        | Tm::CofTop
        | Tm::CofBot
        | Tm::CofSym(_) => ("a cofibration", matches!(place, Cof | CofInArg | Arg)),
        Tm::Prf => (
            "the proof `*`, which stands only as an argument",
            place == Arg,
        ),
        Tm::IType | Tm::CofType | Tm::PrfType(_) => (
            "a binder's sort, which stands only as the domain of a function type",
            place == Domain,
        ),
        Tm::SubTy(..) => ("the pretype `A [φ ↦ u]`", place.takes_pretypes()),
        Tm::Pi(_, a, _) if Class::of_domain(ts, a) != Class::Term => (
            "a pretype: a function type over `𝕀`, `𝔽` or `[φ]`",
            place.takes_pretypes(),
        ),
        // (a metavariable and a symbol's bare name are refused below, wherever they stand, in words
        // of their own)
        Tm::Meta(_) | Tm::Def(..) => ("a term", true),
        Tm::Spec(_) => ("the line of a `tcoe`", place == Spec),
        Tm::Bind(..) => ("a bare binder `z. t`", false),
        Tm::ExtBody(..) => ("the body of an extension type", false),
        _ => ("a term", place.takes_terms()),
    };
    if !fits {
        return ill_sorted(t, what, place);
    }
    // A pretype is told by its shape: a system's components, a `let`'s body and a Π's codomain
    // may be pretypes where the whole may.
    let part = if place.takes_pretypes() {
        Classifier
    } else {
        Term
    };
    // (A face is walked at each meeting: those who read it go by the tree, and this counts for them. Those who read an argument so count for themselves.)
    let formula = matches!(
        ts.get(t),
        Tm::CofEq(..) | Tm::CofAnd(..) | Tm::CofOr(..) | Tm::PrfType(_)
    );
    let in_arg = formula && matches!(place, Arg | CofInArg);
    let (kept, lax) = (
        place.takes_terms() && !formula || in_arg,
        part == Classifier,
    );
    // its own places
    let reach = match ts.get(t) {
        Tm::Var(i) => return Ok(Reach::of(i.0)),
        Tm::I0 | Tm::I1 | Tm::CofTop | Tm::CofBot | Tm::IType | Tm::CofType | Tm::Prf => {
            return Ok(Reach::NONE);
        }
        _ if kept && let Some(reach) = st.met.meet(t, sc, lax) => return Ok(reach),
        Tm::Bind(..) | Tm::ExtBody(..) => unreachable!("refused above"),
        Tm::Def(d, args) => match ev.has_def(d).then(|| ev.def_iface(st, d)) {
            Some(def) if def.bound.is_some() => refused_at(
                t,
                ErrorKind::ExpectedCofibration,
                format_args!(
                    "`{0}` is a proposition symbol, not a term: as a cofibration it is written `Υ {0}`",
                    def.name
                ),
            ),
            Some(_) if !place.takes_terms() => ill_sorted(t, what, place),
            Some(def) => levels_ok(st, &mut sc.levels_seen, def.name, def.level_params, args),
            None => refused_at(
                t,
                ErrorKind::UnknownDefinition,
                format_args!("definition #{} does not exist", d.0),
            ),
        },
        // (its interface is read as a reference's is, so that the trace holds the name)
        Tm::CofSym(d) => match ev.has_def(d).then(|| ev.def_iface(st, d)) {
            Some(def) if def.bound.is_some() => Ok(Reach::NONE),
            Some(def) => refused_at(
                t,
                ErrorKind::ExpectedCofibration,
                format_args!(
                    "`Υ {0}`: `{0}` is not a proposition symbol; only a name declared with `symbol` may follow `Υ`",
                    def.name
                ),
            ),
            None => refused_at(
                t,
                ErrorKind::UnknownDefinition,
                format_args!("proposition symbol #{} does not exist", d.0),
            ),
        },
        // a metavariable is never admitted, not even in a dead branch
        Tm::Meta(_) => refused_at(
            t,
            ErrorKind::MetaInKernel,
            format_args!(
                "a metavariable (hole) reached the kernel; the kernel admits no term containing one"
            ),
        ),
        // through the recording accessor, like every other reference to an admitted item
        Tm::PathCon(c, ls) => {
            let (decl, con) = con_of(ev, st, t, c)?;
            path_form(t, con)?;
            levels_ok(st, &mut sc.levels_seen, &con.name, decl.level_params, ls)
        }
        Tm::DataTy(s, ls) | Tm::Elim(s, ls) => {
            let (decl, is_elim) = (sort_of(ev, st, t, s)?, matches!(ts.get(t), Tm::Elim(..)));
            let want = decl.level_params + u32::from(is_elim);
            levels_ok(st, &mut sc.levels_seen, &decl.sort(s).name, want, ls)
        }
        Tm::Type(l) => ts.with_level(l, level_ok).and(Ok(Reach::NONE)),
        Tm::RecordTy(r, ls) => match ev.has_record(r).then(|| ev.record_iface(st, r)) {
            Some(decl) => levels_ok(st, &mut sc.levels_seen, &decl.name, decl.level_params, ls),
            None => refused_at(
                t,
                ErrorKind::UnknownData,
                format_args!("record declaration #{} does not exist", r.0),
            ),
        },
        Tm::Let(_, a, d, u) => {
            let a = scope_check(ev, st, sc, a, Classifier)?;
            let a = a.max(scope_check(ev, st, sc, d, Term)?);
            Ok(a.max(scope_check_under(ev, st, sc, Class::Term, u, part)?))
        }
        Tm::The(a, u) => {
            let a = scope_check(ev, st, sc, a, Classifier)?;
            Ok(a.max(scope_check(ev, st, sc, u, Term)?))
        }
        Tm::App(f, u) => {
            let f = scope_check(ev, st, sc, f, Term)?;
            Ok(f.max(scope_check(ev, st, sc, u, Arg)?))
        }
        Tm::Pi(_, a, b) => {
            let domain = if part == Classifier { Domain } else { Term };
            let (class, a) = (Class::of_domain(ts, a), scope_check(ev, st, sc, a, domain)?);
            Ok(a.max(scope_check_under(ev, st, sc, class, b, part)?))
        }
        Tm::Lam(_, b) => scope_check_under(ev, st, sc, Class::Term, b, Term),
        Tm::ILam(_, b) | Tm::ExtLam(_, b) => scope_check_under(ev, st, sc, Class::Dim, b, Term),
        Tm::CLam(_, b) => scope_check_under(ev, st, sc, Class::Cof, b, Term),
        Tm::LamP(phi, b) => {
            let phi = scope_check(ev, st, sc, phi, Cof)?;
            Ok(phi.max(scope_check_under(ev, st, sc, Class::Proof, b, Term)?))
        }
        Tm::RecTy(fs) => {
            let (here, mut reach) = (sc.here(), Reach::NONE);
            for k in 0..fs.len() {
                let field = scope_check(ev, st, sc, ts.field(fs, k).1, Term)?;
                reach = reach.max(field.outside(k));
                sc.enter(st, Class::Term);
            }
            sc.leave(here);
            Ok(reach)
        }
        Tm::Rec(fs) => {
            let mut reach = Reach::NONE;
            for k in 0..fs.len() {
                reach = reach.max(scope_check(ev, st, sc, ts.field(fs, k).1, Term)?);
            }
            Ok(reach)
        }
        Tm::Proj(u, _) => scope_check(ev, st, sc, u, Term),
        Tm::Con(c, args) => {
            point_form(t, con_of(ev, st, t, c)?.1, args.len())?;
            let mut reach = Reach::NONE;
            for k in 0..args.len() {
                reach = reach.max(scope_check(ev, st, sc, ts.arg(args, k), Term)?);
            }
            Ok(reach)
        }
        // a native literal: its extension enabled AND bound to an admitted sort in this session,
        // its payload canonical (the extension's test — the one door a payload from outside the
        // extension, e.g. the core format's parser, comes through)
        Tm::Lit(l) => {
            let lit = ts.get_lit(l);
            let natives = ev.items().natives();
            let bound = natives.sort_of(lit.ext).filter(|s| ev.has_data(s.data));
            let (Some(sort), Some(scalar)) = (bound, natives.scalar(lit.ext)) else {
                return refused_at(
                    t,
                    ErrorKind::InvalidLiteral,
                    format_args!(
                        "a literal of native extension {} has no sort in this session (the extension is not enabled, or its module was not loaded)",
                        natives
                            .name(lit.ext)
                            .map_or_else(|| format!("#{}", lit.ext.index()), |n| format!("`{n}`"))
                    ),
                );
            };
            if !scalar.is_canonical(&lit.bytes) {
                return refused_at(
                    t,
                    ErrorKind::InvalidLiteral,
                    format_args!(
                        "a literal of native extension `{}` whose payload is not in canonical form",
                        natives.name(lit.ext).unwrap_or("?")
                    ),
                );
            }
            // (every written literal passes here, one in a dead branch too)
            ev.literal_iface(st, sort.data);
            Ok(Reach::NONE)
        }
        // binders, one or more, around `A [φ₁ ↦ u₁ | …]`
        Tm::Ext(..) => {
            let Some((names, a, sys)) = ts.ext_parts(t) else {
                return refused_at(
                    t,
                    ErrorKind::IllSorted,
                    format_args!("an extension type is n ≥ 1 binders over a body `A [φ ↦ u | …]`"),
                );
            };
            // (a step for each node passed: the further binders, and the body)
            st.step_by(names.len() as u64);
            let here = sc.here();
            names.iter().for_each(|_| sc.enter(st, Class::Dim));
            let a = scope_check(ev, st, sc, a, Term)?;
            let reach = a.max(scope_check(ev, st, sc, sys, Term)?);
            sc.leave(here);
            Ok(reach.outside(names.len()))
        }
        // e, r₁, …
        Tm::ExtApp(run) => {
            let (e, dims) = ts.ext_app_parts(run);
            let mut reach = scope_check(ev, st, sc, e, Term)?;
            for r in dims {
                reach = reach.max(scope_check(ev, st, sc, r, Dim)?);
            }
            Ok(reach)
        }
        Tm::Spec(run) if !matches!(ts.get(ts.arg(run, 0)), Tm::DataTy(..)) => {
            let why = format_args!("the line of a `tcoe` must begin with the name of a data sort");
            refused_at(t, ErrorKind::IllSorted, why)
        }
        // every other cubical form binds nothing but in a line or a tube: each part at its place
        node => {
            let (first, then) = parts_of(node, place.takes_pretypes());
            let mut reach = Reach::NONE;
            for (k, ch) in (ts.shape(t).expect("a cubical form").1.into_iter()).enumerate() {
                let asked = match first.get(k) {
                    Some(asked) => *asked,
                    None => then[(k - first.len()) % then.len()],
                };
                reach = reach.max(match asked {
                    Part::At(Cof) if in_arg => scope_check(ev, st, sc, ch.tm, CofInArg)?,
                    Part::At(place) => scope_check(ev, st, sc, ch.tm, place)?,
                    Part::Line(under) if ch.binder.is_some() => {
                        scope_check_under(ev, st, sc, Class::Dim, ch.tm, under)?
                    }
                    Part::Line(_) => {
                        return refused_at(
                            ch.tm,
                            ErrorKind::IllSorted,
                            format_args!(
                                "a line or a tube binds a dimension: it is written `z. t`"
                            ),
                        );
                    }
                });
            }
            Ok(reach)
        }
    }?;
    if kept {
        let bytes = st.met.pass(t, sc, lax, reach);
        st.holds_outside(bytes);
    }
    Ok(reach)
}
