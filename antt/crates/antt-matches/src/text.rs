// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The text as a type (4.1, 11.1, 19.1).
//!
//! What must be chosen is chosen from the text and the declarations (1.2, P4). This crate cannot
//! name the elaborator's syntax tree, so it defines its own small one. The elaborator translates
//! scoped clauses into these types; nothing here holds a value, a name or a string. A name is a
//! number that scope checking gave ([`PatVar`]), and a span ([`Types::At`]) stands for the words.

use std::ops::Deref;
use std::rc::Rc;

use crate::sem::Types;

/// The trees that stand directly under a tree, behind one counted pointer.
///
/// A pattern, a call's text, a declared target and an opened field nest as deep as a front end or a
/// declaration makes them: deeper, it may be, than the thread that copies or frees them has stack for.
/// The `Clone` and the `Drop` that the compiler writes for a tree call themselves at each level, and
/// neither can refuse. So a copy of such a tree copies these pointers and goes no deeper; and each of
/// the four types ([`Pat`], [`CallArg`], [`crate::sem::Place`], [`crate::state::FieldNow`]) has a
/// `Drop` written by hand that frees by a work list ([`Kids::let_go`]). A type with a `Drop` cannot be
/// taken apart by value; they are read by reference.
///
/// It reads as a slice. It is made from a `Vec`, by `.into()` or by `.collect()`.
pub struct Kids<X>(Rc<Vec<X>>);

impl<X> Kids<X> {
    /// An empty list of trees.
    pub fn none() -> Kids<X> {
        Kids(Rc::new(Vec::new()))
    }

    /// For a `Drop` by a work list: if nobody else holds these trees, they go onto the list, and none
    /// is left here for the compiler's own drop to go down into. If somebody does, they stay: the
    /// pointer's drop then only counts down.
    pub fn let_go(&mut self, todo: &mut Vec<X>) {
        if let Some(kids) = Rc::get_mut(&mut self.0) {
            todo.append(kids);
        }
    }
}

impl<X: Clone> Kids<X> {
    /// To change them: a copy of this one level is made first if somebody else holds them.
    pub fn make_mut(&mut self) -> &mut Vec<X> {
        Rc::make_mut(&mut self.0)
    }
}

impl<X> Clone for Kids<X> {
    fn clone(&self) -> Self {
        Kids(self.0.clone())
    }
}

impl<X> Deref for Kids<X> {
    type Target = [X];

    fn deref(&self) -> &[X] {
        &self.0
    }
}

impl<X> From<Vec<X>> for Kids<X> {
    fn from(kids: Vec<X>) -> Self {
        Kids(Rc::new(kids))
    }
}

impl<X> FromIterator<X> for Kids<X> {
    fn from_iter<I: IntoIterator<Item = X>>(kids: I) -> Self {
        Kids(Rc::new(kids.into_iter().collect()))
    }
}

impl<'a, X> IntoIterator for &'a Kids<X> {
    type Item = &'a X;
    type IntoIter = std::slice::Iter<'a, X>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

/// A clause of the function, or a case of a local `elim`: its position in the text, from 0.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ClauseId(pub u32);

/// A call of the function in some clause's body: its number in the whole declaration, from 0.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct CallId(pub u32);

/// A function of a `mutual` block: its position in the block, from 0 (11.9).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct FunctionId(pub u32);

/// A variable that a clause's left-hand side binds, as scope checking numbers it within that
/// clause. Two occurrences of one name on a left-hand side have one number: so is 4.1's `NonLinear`
/// found. "A name counts as a pattern's variable only where scope checking refers it to that
/// binder" (11.1).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct PatVar(pub u32);

/// A pattern (4.1). There is no absurd pattern and no dot pattern.
pub enum Pat<T: Types> {
    /// A variable.
    Variable {
        /// Which.
        name: PatVar,
        /// Where it is written.
        at: T::At,
    },
    /// A blank: a `_`, or an implicit that is not written (then `at` is the place where it would
    /// stand).
    Blank {
        /// Where.
        at: T::At,
        /// A `pattern abbrev` put it there, for what the rest of the pattern determines (11.2).
        determined: bool,
    },
    /// A constructor applied to patterns.
    Con {
        /// The constructors that scope checking found for the name: a constructor's name can be
        /// overloaded, and is resolved by the type at the split, by
        /// [`crate::sem::Declared::pick`] (4.6, 18.7).
        cons: Vec<T::Con>,
        /// The explicit arguments as written, a path constructor's dimensions last (11.1). Their
        /// number is held to the declaration at the split (4.6).
        explicit: Kids<Pat<T>>,
        /// The implicit arguments that are written, `{z}` or `{z = p}`.
        named: Kids<Named<T>>,
        /// The whole pattern's span.
        at: T::At,
    },
    /// A tuple of patterns, or a record's pattern (8.1).
    Tuple {
        /// The parts, as written.
        parts: Kids<Pat<T>>,
        /// The field at which each stands.
        labels: Labels<T>,
        /// The whole pattern's span.
        at: T::At,
    },
    /// A dimension's name or blank, where scope checking has bound it as a dimension: at a path
    /// constructor's dimensions, and at a column whose binder is written `(i : 𝕀)`.
    Dimension {
        /// The name; none at a blank.
        name: Option<PatVar>,
        /// Where.
        at: T::At,
    },
    /// `(r → h)`: a field's pattern with a name for its hypothesis (12.4). In a function's clause
    /// it is refused (4.1: "A clause names no hypothesis").
    WithHypothesis {
        /// r.
        field: Rc<Pat<T>>,
        /// h; none where the text writes a blank for it, which 12.4 reads as r alone.
        hypothesis: Option<PatVar>,
        /// h's span.
        at: T::At,
    },
}

impl<T: Types> Clone for Pat<T> {
    fn clone(&self) -> Self {
        match self {
            Pat::Variable { name, at } => Pat::Variable {
                name: *name,
                at: *at,
            },
            Pat::Blank { at, determined } => Pat::Blank {
                at: *at,
                determined: *determined,
            },
            Pat::Con {
                cons,
                explicit,
                named,
                at,
            } => Pat::Con {
                cons: cons.clone(),
                explicit: explicit.clone(),
                named: named.clone(),
                at: *at,
            },
            Pat::Tuple { parts, labels, at } => Pat::Tuple {
                parts: parts.clone(),
                labels: labels.clone(),
                at: *at,
            },
            Pat::Dimension { name, at } => Pat::Dimension {
                name: *name,
                at: *at,
            },
            Pat::WithHypothesis {
                field,
                hypothesis,
                at,
            } => Pat::WithHypothesis {
                field: field.clone(),
                hypothesis: *hypothesis,
                at: *at,
            },
        }
    }
}

impl<T: Types> Pat<T> {
    /// A blank that nothing is known to determine.
    pub fn blank(at: T::At) -> Self {
        Pat::Blank {
            at,
            determined: false,
        }
    }

    /// The pattern's span.
    pub fn at(&self) -> T::At {
        match self {
            Pat::Variable { at, .. }
            | Pat::Blank { at, .. }
            | Pat::Con { at, .. }
            | Pat::Tuple { at, .. }
            | Pat::Dimension { at, .. }
            | Pat::WithHypothesis { at, .. } => *at,
        }
    }

    /// Whether a constraint against it is *solved* (4.2): a variable, a blank, or a dimension; and
    /// `(r → h)` if r is.
    pub fn is_solved(&self) -> bool {
        let mut p = self;
        while let Pat::WithHypothesis { field, .. } = p {
            p = field;
        }
        matches!(
            p,
            Pat::Variable { .. } | Pat::Blank { .. } | Pat::Dimension { .. }
        )
    }

    /// For the `Drop`: the patterns directly under this one go onto the list, where nobody else holds
    /// them.
    fn let_go(&mut self, todo: &mut Vec<Pat<T>>) {
        match self {
            Pat::Variable { .. } | Pat::Blank { .. } | Pat::Dimension { .. } => {}
            Pat::Con {
                explicit, named, ..
            } => {
                explicit.let_go(todo);
                let mut by_name = Vec::new();
                named.let_go(&mut by_name);
                todo.extend(by_name.into_iter().map(|n| n.pat));
            }
            Pat::Tuple { parts, .. } => parts.let_go(todo),
            Pat::WithHypothesis { field, at, .. } => {
                if let Some(field) = Rc::get_mut(field) {
                    todo.push(std::mem::replace(field, Pat::blank(*at)));
                }
            }
        }
    }
}

/// Freed by a loop ([`Kids`]).
impl<T: Types> Drop for Pat<T> {
    fn drop(&mut self) {
        // (a leaf allocates nothing)
        if matches!(
            self,
            Pat::Variable { .. } | Pat::Blank { .. } | Pat::Dimension { .. }
        ) {
            return;
        }
        let mut todo = Vec::new();
        self.let_go(&mut todo);
        while let Some(mut p) = todo.pop() {
            p.let_go(&mut todo);
        }
    }
}

/// An implicit argument that the text writes by name: `{z}` or `{z = p}` (4.1, 4.6).
pub struct Named<T: Types> {
    /// Which binder the name is, from 0. The translation looks the name up. **In a clause:** one
    /// entry, a position in [`Function::binders`]; the translation has refused a name that is not
    /// there. **In a constructor pattern or a call's constructor:** one entry for each candidate, in
    /// the candidates' order: a position among all that constructor's fields, or `None` if it has no
    /// implicit field of that name, which 4.6 refuses once the candidate is picked.
    pub positions: Vec<Option<usize>>,
    /// The name's span.
    pub name_at: T::At,
    /// p; for `{z}`, the variable z.
    pub pat: Pat<T>,
    /// How many EXPLICIT patterns are written before it in the pattern, or the clause, that writes it. The explicit and
    /// the named patterns are kept apart, so this is all that is left of the order between them: 4.6 holds it to the
    /// type's order ("`{x = p}` takes the next implicit binder named x before the next explicit one").
    pub after: usize,
    /// The text does not write it: the translation names a field that a constructor pattern passes over. It stands behind
    /// what the text writes, is held to no order, and is dropped at a candidate that has no such field.
    pub passed_over: bool,
}
clone_struct!(Named {
    positions,
    name_at,
    pat,
    after,
    passed_over
});

/// What a clause's body is, as far as the tree may read it (2.8).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Body {
    /// The WHOLE body is `elim y [ ]`, y a pattern variable of the clause (4.8).
    ElimOfNoCase(PatVar),
    /// Anything else.
    Term,
}

/// A clause `f p̄ = e`, or a case `c p̄ ↦ e` of a local `elim` (4.1, section 12).
pub struct Clause<T: Types> {
    /// Its position in the text.
    pub id: ClauseId,
    /// Its span.
    pub at: T::At,
    /// The explicit patterns, in order.
    pub explicit: Vec<Pat<T>>,
    /// The implicit binders that it writes.
    pub named: Vec<Named<T>>,
    /// What its body is.
    pub body: Body,
    /// The calls of the function, or of the block's functions, in its body and its `where` block.
    pub calls: Vec<Call<T>>,
}
clone_struct!(Clause {
    id,
    at,
    explicit,
    named,
    body,
    calls
});

/// A call as text (11.1): an occurrence of the function's name with the arguments that the text
/// gives it. A named hypothesis is one too: `λ w̄. self {_ …} (r w̄)` (12.4).
pub struct Call<T: Types> {
    /// Which call.
    pub id: CallId,
    /// Its span.
    pub at: T::At,
    /// Of which function of the block.
    pub of: FunctionId,
    /// One for each column, implicit positions included; a column that the call leaves out, being
    /// read as its η-expansion, is [`CallArg::Other`]. Arguments beyond the columns are not here.
    pub args: Vec<CallArg<T>>,
}
clone_struct!(Call { id, at, of, args });

/// A call's text at a place, as far as 11.1 and 11.2 read it: down through constructors and tuples
/// as the call writes them.
pub enum CallArg<T: Types> {
    /// A blank: a `_`, an implicit left out, or a hole (16.6 (c)). It reads as the pattern again.
    Blank,
    /// A pattern's variable, by its binder, applied to this many arguments: more than none for a
    /// part `z t̄` of an infinitary field (11.2).
    Variable(PatVar, usize),
    /// A constructor applied, as the call writes it: shaped as [`Pat::Con`] is. 11.2's "constructor for
    /// constructor" reads: the pattern's constructor is among the candidates.
    Con {
        /// The candidates.
        cons: Vec<T::Con>,
        /// The explicit arguments.
        explicit: Kids<CallArg<T>>,
        /// The implicit arguments that are written: for each, its position among each candidate's
        /// fields (as [`Named::positions`]), and the argument. One that is left out is a blank.
        named: Kids<(Vec<Option<usize>>, CallArg<T>)>,
    },
    /// A tuple, or a record's value.
    Tuple(Kids<CallArg<T>>, Labels<T>),
    /// An argument of a `pattern abbrev` where it stands again: one text, which the rest of the call determines (11.2).
    Again(Kids<CallArg<T>>),
    /// A variable that a case of a local `elim` binds, on a variable of the clause or on another such variable. It reads as [`CallArg::Other`]
    /// everywhere; a refusal says it (12.6; `NotStructural`'s `bound_by_a_local_elim`).
    Local,
    /// Anything else: `r|π` is undefined from here down.
    Other,
}

impl<T: Types> Clone for CallArg<T> {
    fn clone(&self) -> Self {
        match self {
            CallArg::Blank => CallArg::Blank,
            CallArg::Variable(x, n) => CallArg::Variable(*x, *n),
            CallArg::Con {
                cons,
                explicit,
                named,
            } => CallArg::Con {
                cons: cons.clone(),
                explicit: explicit.clone(),
                named: named.clone(),
            },
            CallArg::Tuple(args, labels) => CallArg::Tuple(args.clone(), labels.clone()),
            CallArg::Again(it) => CallArg::Again(it.clone()),
            CallArg::Local => CallArg::Local,
            CallArg::Other => CallArg::Other,
        }
    }
}

impl<T: Types> CallArg<T> {
    fn let_go(&mut self, todo: &mut Vec<CallArg<T>>) {
        match self {
            CallArg::Blank | CallArg::Variable(..) | CallArg::Local | CallArg::Other => {}
            CallArg::Con {
                explicit, named, ..
            } => {
                explicit.let_go(todo);
                let mut by_name = Vec::new();
                named.let_go(&mut by_name);
                todo.extend(by_name.into_iter().map(|n| n.1));
            }
            CallArg::Tuple(parts, _) | CallArg::Again(parts) => parts.let_go(todo),
        }
    }
}

/// Freed by a loop ([`Kids`]).
impl<T: Types> Drop for CallArg<T> {
    fn drop(&mut self) {
        if !matches!(
            self,
            CallArg::Con { .. } | CallArg::Tuple(..) | CallArg::Again(_)
        ) {
            return;
        }
        let mut todo = Vec::new();
        self.let_go(&mut todo);
        while let Some(mut a) = todo.pop() {
            a.let_go(&mut todo);
        }
    }
}

/// A step of a pattern place (11.1).
pub enum PatStep<T: Types> {
    /// `c.k`: field k of constructor c, a path constructor's dimensions counting as its last
    /// fields.
    Con(T::Con, usize),
    /// `.f`: a field of a record, by its position in the type and by its label. A text is read by the label, and two steps
    /// are one if their labels are. The position holds in the pattern's type alone, and, if the step is made from a text alone, in that text.
    Tuple(usize, FieldLabel<T>),
}
copy_type!(PatStep);

impl<T: Types> PatStep<T> {
    /// The position to which it leads; at a record, among `n` fields of which the k-th has `label(k)`.
    pub fn position(self, n: usize, label: impl Fn(usize) -> FieldLabel<T>) -> Option<usize> {
        match self {
            PatStep::Con(_, k) => Some(k),
            // (as a rule the fields stand in the order in which the step was made)
            PatStep::Tuple(k, its) => (k..n.min(k + 1)).chain(0..n).find(|j| label(*j) == its),
        }
    }
}

impl<T: Types> PartialEq for PatStep<T> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (PatStep::Con(c, i), PatStep::Con(d, j)) => c == d && i == j,
            (PatStep::Tuple(_, f), PatStep::Tuple(_, g)) => f == g,
            _ => false,
        }
    }
}

/// The label of a record's field (8.1).
pub enum FieldLabel<T: Types> {
    /// A numeral.
    Place(usize),
    /// Any other.
    Word(T::Field),
}
copy_type!(FieldLabel);

impl<T: Types> PartialEq for FieldLabel<T> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (FieldLabel::Place(i), FieldLabel::Place(j)) => i == j,
            (FieldLabel::Word(f), FieldLabel::Word(g)) => f == g,
            _ => false,
        }
    }
}

/// The labels of a record's parts, in the parts' order, each with the text that it comes from. A tuple has none: its
/// parts stand at `0`, `1`, … (8.1).
pub struct Labels<T: Types> {
    written: Option<Rc<[(FieldLabel<T>, T::At)]>>,
    rest: bool,
}

impl<T: Types> Clone for Labels<T> {
    fn clone(&self) -> Self {
        Labels {
            written: self.written.clone(),
            rest: self.rest,
        }
    }
}

impl<T: Types> FromIterator<(FieldLabel<T>, T::At)> for Labels<T> {
    fn from_iter<I: IntoIterator<Item = (FieldLabel<T>, T::At)>>(labels: I) -> Self {
        Labels {
            written: Some(labels.into_iter().collect()),
            rest: false,
        }
    }
}

impl<T: Types> Labels<T> {
    /// A tuple's.
    pub fn places() -> Self {
        Labels {
            written: None,
            rest: false,
        }
    }

    /// The same labels, with `..` behind them if `rest`.
    pub fn with_a_rest(self, rest: bool) -> Self {
        Labels { rest, ..self }
    }

    /// None of a tuple.
    pub fn written(&self) -> Option<&[(FieldLabel<T>, T::At)]> {
        self.written.as_deref()
    }

    /// Whether they end in `..`, which is a blank at each field that has no label here.
    pub fn rest(&self) -> bool {
        self.rest
    }

    /// The label of part k.
    pub fn nth(&self, k: usize) -> FieldLabel<T> {
        (self.written()).map_or(FieldLabel::Place(k), |labels| labels[k].0)
    }

    /// The step to part k.
    pub fn step(&self, k: usize) -> PatStep<T> {
        PatStep::Tuple(k, self.nth(k))
    }

    /// The one of `parts`, which have these labels, to which `step` leads.
    pub fn part<'a, X>(&self, parts: &'a [X], step: PatStep<T>) -> Option<&'a X> {
        match step {
            PatStep::Con(..) => None,
            _ => parts.get(step.position(parts.len(), |k| self.nth(k))?),
        }
    }

    /// [`Self::part`], or `Some(None)` if `..` stands for it.
    pub fn part_or_rest<'a, X>(&self, parts: &'a [X], step: PatStep<T>) -> Option<Option<&'a X>> {
        let left_out = self.rest && matches!(step, PatStep::Tuple(..));
        (self.part(parts, step).map(Some)).or(left_out.then_some(None))
    }
}

/// A pattern place π (11.1): a column followed by a path of steps, as the patterns write them.
/// Section 3's target place, a position in a constructor's declared target, is another thing:
/// [`crate::state::TargetPlace`].
pub struct PatPlace<T: Types> {
    /// The column, from 0.
    pub column: usize,
    /// The path. It is shared by all the copies of the place: every entry of Δ, every row of a record and every pattern
    /// that is still open holds its place, a state is copied at every case, and a path is as long as the patterns are
    /// deep.
    pub path: Rc<[PatStep<T>]>,
}
clone_struct!(PatPlace { column, path });

impl<T: Types> PatPlace<T> {
    /// The place in the matched value, where the columns are the fields of its constructor `c` (12.1).
    pub fn beneath(&self, c: T::Con) -> PatPlace<T> {
        let field = PatStep::Con(c, self.column);
        PatPlace {
            column: 0,
            path: std::iter::once(field)
                .chain(self.path.iter().copied())
                .collect(),
        }
    }

    /// A bare column.
    pub fn column(column: usize) -> PatPlace<T> {
        PatPlace {
            column,
            path: Rc::new([]),
        }
    }

    /// This place followed by a step.
    pub fn then(&self, step: PatStep<T>) -> PatPlace<T> {
        PatPlace {
            column: self.column,
            path: self.path.iter().copied().chain([step]).collect(),
        }
    }
}

/// Which form of text a match is (18.2, `Of.form`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    /// A function's clauses (section 4).
    Clauses,
    /// A local `elim` (section 12).
    LocalElim,
    /// The statement of a clause (section 13).
    Statement,
}

/// How a binder of the declared telescope is written (3.8). A Π's value says nothing of it, and two
/// types that convert can be written otherwise: it is a fact of the signature's text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plicity {
    /// `(x : A) →`: a clause has a pattern for it.
    Explicit,
    /// `{x : A} →`: a clause writes it by name, or not at all.
    Implicit,
    /// `[φ] →`: never written in a pattern; brought in silently.
    Constraint,
}

/// 11.3's S: the calls not yet served, as a node's search sees them.
#[derive(Clone, Debug, Default)]
pub struct Unserved {
    /// Those that stand in clauses beneath this node.
    pub own: Vec<CallId>,
    /// "One pool beneath a higher inductive type" (11.3): one for each split above on a variable
    /// whose data type has a path constructor, outermost first.
    pub pools: Vec<Pool>,
}

/// What is left in ALL the cases of a split at a higher inductive type (11.3): S, for every candidate
/// that stands after the split variable's place in Δ.
#[derive(Clone, Debug)]
pub struct Pool {
    /// The split, by its number in the state's records ([`crate::state::NodeId`]'s number).
    pub node: u32,
    /// The union of what is left in its cases.
    pub calls: Vec<CallId>,
}

/// The input (4.1): a function `f {ℓ̄} : Π Θ. C` with its clauses. The functions of a `mutual` block
/// go together to `tree::compile_block` (11.9).
pub struct Function<T: Types> {
    /// Which function of its block; 0 where it is declared alone.
    pub id: FunctionId,
    /// The declaration's span.
    pub at: T::At,
    /// The declared type `Π Θ. C`, read by head forms, one Π at a time (3.8).
    pub ty: T::V,
    /// The leading binders of the declared telescope AS WRITTEN, one for each. A binder beyond the
    /// list's end, a Π that only evaluation shows, is explicit.
    pub binders: Vec<Plicity>,
    /// How many explicit patterns a clause is to have. The translation fills it: from the clauses;
    /// for a local `elim`, which may have no case at all (`elim e [ ]`), it is 1.
    pub explicit: usize,
    /// The clauses. A function has at least one (4.1); a local `elim` may have none.
    pub clauses: Vec<Clause<T>>,
}
