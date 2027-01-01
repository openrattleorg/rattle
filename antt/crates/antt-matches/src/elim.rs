// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The local `elim` (section 12).
//!
//! An `elim` expression is a match that stands inside a term. It has three forms of text, and each has
//! one way of being compiled. **Γ⁺** is all that is in scope where the expression stands; it is
//! taken as the state's Γ, so nothing in it is solved, split or bound again. The implementation starts
//! the match from inside a body, and answers for the outer match's binders as for Γ.
//!
//! An absurd clause, whose whole body is `elim y [ ]` on a variable of its own Δ, is no local form: it
//! is a split of the function's own tree (4.8).
//!
//! **A named hypothesis** `(r → h)` (12.4) is two things. With a written motive h is the kernel's
//! hypothesis, an entry of the case's state: [`hypotheses`] gives a leaf its value. In the other two
//! forms h is *the function that the form defines, at the field*: a call, `λ w̄. self {_ …} (r w̄)`, which
//! the elaborator lists among the case's calls ([`crate::text::Call`]). The search makes the form's
//! split an `ind` node on its account (11.3). The name is served once, at the
//! case's leaf, whether or not the body uses it: see [`names_that_are_calls`].
//!
//! No test runs a path constructor's case under a written motive (14.2).

use std::rc::Rc;

use crate::deriv::CaseStart;
use crate::faces::{self, CaseCube};
use crate::judge::{self, AllStay, Elements, Formed, Head};
use crate::rec::descent::{Written, field_of_a_pattern};
use crate::sem::{
    Ask, Asked, At, Bound, Client, Clo, ConDecl, Declared, Dom, ElimHead, Hint, LeafName, Premise,
    Rule, Sem, Sort, SortOf, Tele, TeleOf, Tm, TypeHead, Typed, Types, V,
};
use crate::state::{Entry, Label, NodeKind, NodeRecord, Nodes, Part, Role, State, Variable};

use crate::text::{
    Call, CallArg, Clause, Form, Function, Named, Pat, PatPlace, PatVar, Plicity, Unserved,
};
use crate::tree::{self, Alive};
use crate::why::{
    CallAt, EntryKind, FailedOf, Fault, HeadKind, Invariant, Made, NoArgument, Why, WhyEntry,
    as_asked,
};
use crate::{lower, rec, split, statement};

/// Which of the three forms of text a local `elim` is (12.1 to 12.3).
pub enum LocalForm<V> {
    /// `elim e as P [ … ]` (12.1): the scrutinee, and the motive with its type, which the elaborator has
    /// checked to be `(ȳ : I[ps]) → X ps ȳ → Type κ`.
    Motive {
        /// e.
        scrutinee: Typed<V>,
        /// P.
        motive: Typed<V>,
        /// At a `mutual` family, where a motive is written for each type of the signature: the OTHER types'
        /// motives, in the signature's order, each checked as P is, at the same κ. Empty where one motive is
        /// written: at the other types nothing is then computed.
        others: Vec<Typed<V>>,
    },
    /// `elim [ … ]` (12.2), checked against the expected type, if there is one.
    Lambda {
        /// G.
        expected: Option<V>,
    },
    /// `elim e [ … ]` (12.3).
    NoMotive {
        /// e.
        scrutinee: Typed<V>,
        /// G.
        expected: Option<V>,
    },
}

/// A local `elim`. The elaborator calls it where the expression stands.
///
/// `cases` has the form's cases as clauses of one explicit pattern, the case's constructor pattern.
/// Its `ty` is read at no form: the type is the form's. Its `binders` are read at
/// [`LocalForm::Lambda`] alone: the implicit binders z̄ that the form itself opens, which are usually
/// none, and then the explicit one.
pub fn local<S: Sem>(s: &mut S, form: LocalForm<V<S>>, cases: &Function<S::T>) -> Made<S, Tm<S>> {
    tree::held_to_the_grammar(s, Form::LocalElim, cases)?;
    let motive_written = matches!(form, LocalForm::Motive { .. });
    names_stand_on_the_cases_own_fields(s, cases, motive_written)?;
    match form {
        LocalForm::Motive {
            scrutinee,
            motive,
            others,
        } => with_a_motive(s, scrutinee, motive, &others, cases),
        LocalForm::Lambda { expected } => lambda(s, expected, &cases.binders, cases, None),
        LocalForm::NoMotive {
            scrutinee,
            expected,
        } => no_motive(s, scrutinee, expected, cases),
    }
}

const LOCAL: Rule = Rule::LocalElim;

/// An answer, or the refusal that its stop makes. The form has no left-hand side of its own to tell.
fn asked<S: Sem, R>(
    answer: Ask<R>,
    s: &mut S,
    at: At<S>,
    premise: Premise,
    values: &[Typed<V<S>>],
) -> Result<R, FailedOf<S>> {
    Label::empty(Form::LocalElim).asked(answer, s, Asked::new(LOCAL, premise), values, at)
}

fn refused<S: Sem>(s: &mut S, at: At<S>, why: Why<S::T>) -> FailedOf<S> {
    Label::empty(Form::LocalElim).refused(s, why, at)
}

/// The head form of a type at which the form splits, or whose binder it opens (2.2): at none, `at_none` refuses.
fn formed<S: Sem>(
    s: &mut S,
    ty: V<S>,
    at: At<S>,
    at_none: impl FnOnce(&mut S) -> FailedOf<S>,
) -> Result<Formed<S::T>, FailedOf<S>> {
    let by = Asked::new(LOCAL, Premise::TypeHead);
    judge::formed(s, &Label::empty(Form::LocalElim), ty, by, at, at_none).map(|(head, _)| head)
}

/// antt's own fault: a type is not of the form that it was declared or checked to have, the motives are not
/// one for each type of the signature, a name has no call listed for it, or its field's slot has no type.
fn broken<S: Sem>(s: &mut S, at: At<S>) -> FailedOf<S> {
    let fault = Fault::StateBroken {
        invariant: Invariant::Telescope,
        state: Vec::new(),
    };
    refused(s, at, Why::Internal(fault))
}

// ---------------------------------------------------------------------------------------------
// 12.4: where a name may stand
// ---------------------------------------------------------------------------------------------

/// The first `(r → h)` in a pattern, at any depth, left to right: h, and its span. `(r → _)` is read as r. A loop: a
/// pattern nests as deep as the text does.
fn first_name<T: Types>(p: &Pat<T>) -> Option<(PatVar, T::At)> {
    let mut to_read = vec![p];
    while let Some(p) = to_read.pop() {
        match p {
            Pat::WithHypothesis {
                hypothesis: Some(named),
                at,
                ..
            } => return Some((*named, *at)),
            Pat::WithHypothesis {
                field,
                hypothesis: None,
                ..
            } => to_read.push(field),
            Pat::Con {
                explicit, named, ..
            } => to_read.extend(explicit.iter().chain(named.iter().map(|n| &n.pat)).rev()),
            Pat::Tuple { parts, .. } => to_read.extend(parts.iter().rev()),
            Pat::Variable { .. } | Pat::Blank { .. } | Pat::Dimension { .. } => {}
        }
    }
    None
}

/// 12.4, as far as the text alone says it: `(r → h)` stands on a field of the case's own constructor,
/// not of a nested one. Where no motive is written h is a call of the form's own function at r, so
/// there r is a variable or a blank: a constructor's pattern or a tuple under the name is refused like a nested one.
/// **`(r → _)` is read as r,** wherever in a case it stands: a name that nobody can use binds nothing. (In a function's
/// clause the form itself is refused, with a name or with a blank: 4.1, [`tree::held_to_the_grammar`].)
fn names_stand_on_the_cases_own_fields<S: Sem>(
    s: &mut S,
    cases: &Function<S::T>,
    motive_written: bool,
) -> Result<(), FailedOf<S>> {
    let nested = |s: &mut S, (named, at): (PatVar, At<S>), pattern: At<S>| {
        refused(s, at, Why::HypothesisOnANestedPattern { named, pattern })
    };
    for pattern in cases.clauses.iter().flat_map(|c| &c.explicit) {
        let Pat::Con {
            explicit, named, ..
        } = pattern
        else {
            // The case's own pattern is no constructor's: a name in it stands on no field.
            if let Some(found) = first_name(pattern) {
                return Err(nested(s, found, pattern.at()));
            }
            continue;
        };
        for field in explicit.iter().chain(named.iter().map(|n| &n.pat)) {
            let inner = match field {
                Pat::WithHypothesis {
                    field,
                    hypothesis: Some(named),
                    at,
                } if !motive_written
                    && !matches!(**field, Pat::Variable { .. } | Pat::Blank { .. }) =>
                {
                    let why = Why::HypothesisOnANestedPattern {
                        named: *named,
                        pattern: field.at(),
                    };
                    return Err(refused(s, *at, why));
                }
                Pat::WithHypothesis { field, .. } => &**field,
                other => other,
            };
            if let Some(found) = first_name(inner) {
                return Err(nested(s, found, inner.at()));
            }
        }
    }
    Ok(())
}

/// The fields of the constructor `decl` on which a case's pattern writes a name, each with the index of the field and the name.
/// Its dimensions count as its last fields (11.1).
fn named_fields<T: Types>(
    decl: &ConDecl<T>,
    nth: usize,
    explicit: &[Pat<T>],
    named: &[Named<T>],
) -> Vec<(usize, PatVar)> {
    (0..decl.fields.len() + decl.dims)
        .filter_map(
            |k| match field_of_a_pattern(decl, nth, explicit, named, k) {
                Some(Written::Pat(Pat::WithHypothesis {
                    hypothesis: Some(h),
                    ..
                })) => Some((k, *h)),
                _ => None,
            },
        )
        .collect()
}

/// A path constructor's dimension, as a refusal tells it.
fn a_dimension<T: Types>(var: T::Var) -> WhyEntry<T> {
    WhyEntry {
        var,
        slot: None,
        ty: None,
        kind: EntryKind::Cube,
    }
}

/// What a leaf hands the elaborator for the hypotheses that its case names (9.7, 12.4).
///
/// With a written motive h is the kernel's hypothesis, at its present value: there the case's fields are
/// the columns (12.5), and the first record is the form's own. In the other two forms a name stands on
/// a field of x's constructor, which is no column: it is a call, and has no row here.
pub fn hypotheses<S: Sem>(
    s: &mut S,
    st: &State<S::T>,
    one: &Alive<S::T>,
) -> Ask<Vec<LeafName<S::T>>> {
    let Some(form) = st.nodes.first() else {
        return Ok(Vec::new());
    };
    let mut names = Vec::new();
    for &(name, slot) in &one.hypotheses {
        let column = st.label.columns.iter().position(|column| *column == slot);
        let row = column.and_then(|k| {
            let row = (form.telescope.iter()).find(|row| row.part == Part::Hypothesis(k))?;
            Some((k, row))
        });
        let Some((k, row)) = row else {
            continue;
        };
        // Its binder as it is bound now: a later step may have bound the hypothesis again.
        let is_it = |v: &&Variable<S::T>| matches!(v.role, Role::Hypothesis { node, field } if node.0 == 0 && field == k);
        let own = st.delta.iter().filter_map(Entry::as_variable).find(is_it);
        let (value, ty) = row.held.read(s, &st.label.trail)?;
        names.push(LeafName {
            name,
            value,
            ty,
            own: own.map(|v| v.bound.var),
            hypothesis: true,
            catches: None,
        });
    }
    Ok(names)
}

// ---------------------------------------------------------------------------------------------
// 12.1: a written motive
// ---------------------------------------------------------------------------------------------

/// The name or blank that a case has in a constructor's place (12.5).
fn takes_the_rest<T: Types>(case: &Clause<T>) -> Option<&Pat<T>> {
    (case.explicit.first()).filter(|p| matches!(p, Pat::Variable { .. } | Pat::Blank { .. }))
}

/// The cases of one constructor, as the clauses of a function whose columns are its fields (12.5).
fn cases_of<T: Types>(
    cases: &Function<T>,
    declared: &Declared<T>,
    position: usize,
    ty: T::V,
) -> Function<T> {
    let decl = &declared.cons[position];
    let clauses = cases
        .clauses
        .iter()
        .filter_map(|case| {
            if let Some(at) = takes_the_rest(case).map(Pat::at) {
                let fields = decl.fields.iter().filter(|f| !f.implicit);
                let dims = (0..decl.dims).map(|_| Pat::Dimension { name: None, at });
                let explicit = fields.map(|_| Pat::blank(at)).chain(dims).collect();
                return Some(Clause {
                    explicit,
                    ..case.clone()
                });
            }
            let Some(Pat::Con {
                cons,
                explicit,
                named,
                ..
            }) = case.explicit.first()
            else {
                return None;
            };
            let nth = declared.picks(position, cons)?;
            Some(Clause {
                id: case.id,
                at: case.at,
                explicit: explicit.to_vec(),
                // A clause's name has one position, among the function's binders.
                named: named
                    .iter()
                    .map(|n| Named {
                        positions: vec![n.positions.get(nth).copied().flatten()],
                        name_at: n.name_at,
                        after: n.after,
                        passed_over: n.passed_over,
                        pat: n.pat.clone(),
                    })
                    .collect(),
                body: case.body,
                calls: case.calls.clone(),
            })
        })
        .collect();
    let plicity = |implicit| {
        if implicit {
            Plicity::Implicit
        } else {
            Plicity::Explicit
        }
    };
    // A path constructor's dimensions are written last among its explicit arguments (11.1).
    let binders: Vec<Plicity> = (decl.fields.iter().map(|f| plicity(f.implicit)))
        .chain(std::iter::repeat_n(Plicity::Explicit, decl.dims))
        .collect();
    Function {
        id: cases.id,
        at: cases.at,
        ty,
        explicit: binders.iter().filter(|b| **b == Plicity::Explicit).count(),
        binders,
        clauses,
    }
}

/// 12.1's and 12.3's premise has said no: T has no head form at a data type.
fn not_data<S: Sem>(s: &mut S, scrutinee: Typed<V<S>>, at: At<S>, head: HeadKind) -> FailedOf<S> {
    let why = Why::NotData {
        x: None,
        scrutinee,
        pattern: at,
        head,
    };
    refused(s, at, why)
}

/// 12.1: `elim e as P [ c p̄ ↦ … ] ⇒ P ē e  ↝  elim_X {ℓ̄, κ} ps P m̄ ē e`.
fn with_a_motive<S: Sem>(
    s: &mut S,
    scrutinee: Typed<V<S>>,
    motive: Typed<V<S>>,
    others: &[Typed<V<S>>],
    cases: &Function<S::T>,
) -> Made<S, Tm<S>> {
    let at = cases.at;

    // T ↓ X ps ē.
    let head = formed(s, scrutinee.ty, at, |s| {
        not_data(s, scrutinee, at, HeadKind::Stuck)
    })?;
    let kind = HeadKind::from(&head);
    let Formed::Data {
        sort,
        levels,
        ps,
        indices,
    } = head
    else {
        return Err(not_data(s, scrutinee, at, kind).into());
    };
    let declared = s.declared(sort, at);
    let declared = asked(declared, s, at, Premise::Declared, &[scrutinee])?;
    // "At a `mutual` family it takes one motive, or one for each type of the signature." With one, the cases are
    // X's alone, and the implementation pads the other types (`Unit {κ}`, and its one value). With one for each,
    // there is a case for each constructor of each type. The types that compute, in the signature's order:
    let mut computing: Vec<(Sort<S>, Rc<Declared<S::T>>)> = Vec::new();
    if others.is_empty() {
        computing.push((sort, declared.clone()));
    } else {
        if others.len() + 1 != declared.signature.len() {
            return Err(broken(s, at).into());
        }
        for &member in &declared.signature {
            let its = s.declared(member, at);
            computing.push((member, asked(its, s, at, Premise::Declared, &[scrutinee])?));
        }
    }
    let all_cons = || {
        computing
            .iter()
            .flat_map(|(_, declared)| declared.cons.iter())
    };

    // Every constructor has a case. None can be left out: the scrutinee's indices state no equation, so
    // none refutes a case.
    let mut has_a_case = vec![false; all_cons().count()];
    for case in &cases.clauses {
        let Some(pattern) = case.explicit.first() else {
            continue;
        };
        if takes_the_rest(case).is_some() {
            has_a_case.fill(true);
            continue;
        }
        let (candidates, explicit, named) = match pattern {
            Pat::Con {
                cons,
                explicit,
                named,
                ..
            } => (&cons[..], &explicit[..], &named[..]),
            Pat::WithHypothesis { .. }
            | Pat::Tuple { .. }
            | Pat::Variable { .. }
            | Pat::Blank { .. }
            | Pat::Dimension { .. } => (&[][..], &[][..], &[][..]),
        };
        let (mut before, mut picked) = (0, None::<(_, _, &ConDecl<S::T>)>);
        for (_, declared) in &computing {
            if let Some((nth, position, decl)) = s.picked(declared, candidates) {
                // No type says which of the two is meant.
                if let Some((_, _, first)) = picked {
                    let (candidates, place) = ([first.con, decl.con], pattern.at());
                    let why = Why::ConstructorOfTwoTypes { candidates, place };
                    return Err(refused(s, place, why).into());
                }
                picked = Some((nth, before + position, decl));
            }
            before += declared.cons.len();
        }
        let Some((nth, position, decl)) = picked else {
            let why = Why::WrongConstructor {
                candidates: candidates.to_vec(),
                place: pattern.at(),
                family: sort,
                ty: scrutinee.ty,
            };
            return Err(refused(s, pattern.at(), why).into());
        };
        // 4.6: the case's constructor is the form's own split, which no split of the tree holds to its
        // declaration.
        let label = Label::empty(Form::LocalElim);
        tree::spread(s, &label, decl, nth, explicit, named, pattern.at())?;
        has_a_case[position] = true;
    }
    let left_out: Vec<_> = (all_cons().zip(&has_a_case))
        .filter(|(_, has)| !**has)
        .map(|(decl, _)| decl.con)
        .collect();
    if !left_out.is_empty() {
        let why = Why::CaseLeftOut {
            family: sort,
            left_out,
        };
        return Err(refused(s, at, why).into());
    }

    // κ: the sort of P's result, read at fresh ȳ and x', so that it is there with no constructor too.
    let values: Vec<V<S>> = ps.iter().map(|p| p.value).collect();
    let result = s.scope(|s| -> Ask<SortOf<_>> {
        let tele = Tele {
            of: TeleOf::Indices {
                sort,
                levels: levels.clone(),
                ps: values.clone(),
            },
            len: indices.len(),
        };
        let (mut at_them, mut fresh) = (motive.value, Vec::new());
        for k in 0..tele.len {
            let ty = s.tele_type(&tele, &fresh)?;
            let y = Bound::fresh(s, ty, Hint::Index(sort, k));
            at_them = s.apply(at_them, y.value)?;
            fresh.push(y.value);
        }
        let ty = s.data_type(sort, &levels, &values, &fresh);
        let x = Bound::fresh(s, ty, Hint::Nothing);
        let result = s.apply(at_them, x.value)?;
        s.sort(result)
    });
    let SortOf::Kan(motive_level) = asked(result, s, at, Premise::GoalSort, &[motive])? else {
        let why = Why::GoalIsAPretype {
            goal: motive.ty,
            node: Asked::new(LOCAL, Premise::GoalSort),
        };
        return Err(refused(s, at, why).into());
    };

    let mut quoted = Vec::new();
    for p in &values {
        let p = s.quote(*p);
        quoted.push(asked(p, s, at, Premise::Emission, &[])?);
    }
    let written = s.quote(motive.value);
    let written = asked(written, s, at, Premise::Emission, &[motive])?;
    let mut siblings = Vec::new();
    let other_sorts = declared.signature.iter().filter(|member| **member != sort);
    for (member, other) in other_sorts.zip(others) {
        let term = s.quote(other.value);
        siblings.push((*member, asked(term, s, at, Premise::Emission, &[*other])?));
    }
    let head = ElimHead {
        sort,
        levels,
        motive_level,
        ps: quoted,
        motive: written,
        siblings,
    };

    // The methods, in the signature's declared order, each with the earlier ones in hand (9.4).
    let mut methods = Vec::new();
    let in_each: Vec<Alive<S::T>> = (cases.clauses.iter())
        .filter(|case| takes_the_rest(case).is_some())
        .map(|case| Alive::new(case.id))
        .collect();
    for (member, declared) in &computing {
        for position in 0..declared.cons.len() {
            let (of, so_far) = (
                (*member, &**declared, position),
                (&values[..], &methods[..]),
            );
            let method = s.scope(|s| method(s, (cases, &in_each), of, &head, so_far))?;
            methods.push(method);
        }
    }
    tree::every_clause_has_its_leaf(s, Form::LocalElim, cases, &in_each)?;
    let mut at_indices = Vec::new();
    for e in &indices {
        let e = s.quote(e.value);
        at_indices.push(asked(e, s, at, Premise::Emission, &[])?);
    }
    let e = s.quote(scrutinee.value);
    let e = asked(e, s, at, Premise::Emission, &[scrutinee])?;
    Ok(s.elim(&head, methods, at_indices, e))
}

/// The case of c under a written motive (12.1):
/// `Γ⁺ ; Δc with each hypothesis after its field ⊢ tree_c : P ū (c Δc)`. The method's type is read, one Π
/// at a time, and not built (14.2): so the hypotheses are the kernel's, and the goal is what is left.
/// `in_each`: the cases that write no constructor, which are alive in every method.
fn method<S: Sem>(
    s: &mut S,
    (cases, in_each): (&Function<S::T>, &[Alive<S::T>]),
    (member, declared, position): (Sort<S>, &Declared<S::T>, usize),
    head: &ElimHead<S::T>,
    (ps, earlier): (&[V<S>], &[Tm<S>]),
) -> Made<S, Tm<S>> {
    let (at, decl) = (cases.at, &declared.cons[position]);
    s.turns_to_the_cases_of(decl.con);
    let ty = s.method_type(decl.con, head, earlier);
    let method_type = asked(ty, s, at, Premise::Carrying, &[])?;
    let mut rest = method_type;
    let mut st = State::empty(Form::LocalElim, rest);
    let record = NodeRecord {
        kind: NodeKind::Split,
        at,
        telescope: Vec::new(),
        columns: Vec::new(),
    };
    let node = st.record_node(record);
    let mut next = |s: &mut S, hint| -> Made<S, (Bound<S::T>, SortOf<_>)> {
        let about = [Typed::a_type(rest)];
        let Formed::Pi {
            dom: Dom::Term(dom),
            cod,
        } = formed(s, rest, at, |s| broken(s, at))?
        else {
            return Err(broken(s, at).into());
        };
        let sort = s.sort(dom);
        let sort = asked(sort, s, at, Premise::EntrySort, &about)?;
        let bound = Bound::fresh(s, dom, hint);
        let codomain = s.inst(cod, bound.value);
        rest = asked(codomain, s, at, Premise::Carrying, &about)?;
        Ok((bound, sort))
    };
    let (mut fields, mut hypotheses) = (Vec::new(), Vec::new());
    for (k, field) in decl.fields.iter().enumerate() {
        let (bound, sort) = next(s, Hint::Field(decl.con, k))?;
        let entry = Entry::Variable(Variable {
            bound,
            sort,
            role: Role::Argument,
            place: Some(PatPlace::column(k)),
        });
        let rows = split::present(&st.label, &entry, Part::Field(k));
        st.node_mut(node).telescope.extend(rows);
        st.delta.push(entry);
        let slot =
            (st.label).add_whole(bound.value, Some(bound.ty), Some(bound.var), field.implicit);
        st.label.columns.push(slot);
        fields.push(bound);
        if field.recursive.is_some() {
            let (bound, sort) = next(s, Hint::Hypothesis(bound.var))?;
            let entry = Entry::Variable(Variable {
                bound,
                sort,
                role: Role::Hypothesis { node, field: k },
                place: None,
            });
            let rows = split::present(&st.label, &entry, Part::Hypothesis(k));
            st.node_mut(node).telescope.extend(rows);
            st.delta.push(entry);
            hypotheses.push((k, bound));
        }
    }
    // [c's cube] (14.2): what is left of the method's type is an extension type, whose faces are read and
    // not built. Nothing is bound after the cube, so its values stand applied as they are. A path
    // constructor's dimensions count as its last fields (11.1): here, as the last columns.
    let mut cube = None;
    if decl.dims > 0 {
        let hints = vec![Hint::Nothing; decl.dims];
        let CaseCube {
            cube: mut read,
            family,
        } = faces::case_cube(s, &st, decl, rest, &hints, LOCAL, at)?;
        for (j, dim) in read.dims.iter().enumerate() {
            read.places[j] = Some(PatPlace::column(decl.fields.len() + j));
            let slot = st.label.add_whole(dim.1, None, Some(dim.0), false);
            st.label.columns.push(slot);
        }
        st.delta.push(Entry::Cube(read.clone()));
        rest = family;
        cube = Some(read);
    }
    st.goal = rest;

    // 12.4: a name stands on a recursive field, of a sort that has a written motive. With ONE motive at a `mutual` family
    // nothing is computed at the other sorts: the kernel's hypothesis there is at `Unit`, which no writer can mean.
    let f = cases_of(cases, declared, position, rest);
    for clause in &f.clauses {
        for (k, named) in named_fields(decl, 0, &clause.explicit, &clause.named) {
            let field = || match (fields.get(k), &cube) {
                (None, Some(cube)) => a_dimension(cube.dims[k - fields.len()].0),
                _ => {
                    let entry = st.position(fields[k].var).map(|i| st.tell(&st.delta[i]));
                    entry.expect("the case's fields are live at its start")
                }
            };
            let why = match decl.fields.get(k).and_then(|field| field.recursive) {
                None => Why::HypothesisOfNoRecursiveField {
                    named,
                    field: field(),
                },
                Some(recursive)
                    if head.siblings.is_empty()
                        && declared.signature.get(recursive.member) != Some(&head.sort) =>
                {
                    Why::HypothesisWhereNoMotiveIsWritten {
                        named,
                        field: field(),
                    }
                }
                Some(_) => continue,
            };
            return Err(st.refused(s, why, clause.at).into());
        }
    }

    // 12.5: the tree is section 4's. A flat case is a leaf at once, and the term is the kernel's method.
    let mut alive = tree::at_the_root(&st, &f);
    let orders = tree::Orders::default();
    for a in &mut alive {
        let whole = in_each.iter().find(|whole| whole.clause == a.clause);
        (a.under_a_motive, a.case_of) = (Some(orders.clone()), Some((decl.con, None)));
        let Some(whole) = whole else {
            continue;
        };
        // Its name stands for `c Δc`, at a slot that is no column.
        let values: Vec<V<S>> = fields.iter().map(|z| z.value).collect();
        let tele = s.con_tele(decl.con, &head.levels, ps);
        let tele = asked(tele, s, at, Premise::Carrying, &[])?;
        let targets = asked(s.con_target(&tele, &values), s, at, Premise::Carrying, &[])?;
        let dims = cube.iter().flat_map(|cube| cube.dims.iter().map(|i| i.1));
        let with_dims: Vec<V<S>> = values.iter().copied().chain(dims).collect();
        let value = s.con(decl.con, &head.levels, ps, &with_dims);
        let targets: Vec<V<S>> = targets.iter().map(|u| u.value).collect();
        let ty = s.data_type(member, &head.levels, ps, &targets);
        let slot = st.label.add_whole(value, Some(ty), None, false);
        a.counts_with(whole);
        a.is_copied_at(slot);
        a.case_of = Some((decl.con, Some(slot)));
        if let Some(Pat::Variable { name, .. }) = takes_the_rest(tree::clause(cases, a.clause)) {
            a.names.push((*name, slot));
        }
    }
    let root: Vec<Alive<S::T>> = alive.iter().filter(|a| !a.is_a_copy()).cloned().collect();
    let began = cube.as_ref().map(|cube| (st.copied(s), cube));
    let body = tree::node(s, &f, st, alive, Unserved::default())?;
    tree::every_clause_has_its_leaf(s, Form::LocalElim, &f, &root)?;
    // 14.5: the case has at each face the value that the method's type demands there.
    let body = match began {
        Some((began, cube)) => faces::check(s, &began, cube, body, at)?,
        None => body,
    };
    let start = CaseStart {
        kept: Vec::new(),
        con: decl.con,
        fields,
        hypotheses,
        cube,
        copies: Vec::new(),
        equations: Vec::new(),
        after: Vec::new(),
    };
    let method = lower::method(s, &start, body);
    let method = asked(method, s, at, Premise::Emission, &[])?;
    // 13.11: of a case with a nested pattern the method is stated, now that it is made.
    statement::of_a_method(s, &f, decl, method_type, &method, &orders.borrow());
    Ok(method)
}

// ---------------------------------------------------------------------------------------------
// 12.2: the λ form
// ---------------------------------------------------------------------------------------------

/// 12.2: `elim [ c p̄ ↦ … ] ⇐ G  ↝  λ {z̄} x. ‹the split's term›`. It is compiled alike wherever it stands.
fn lambda<S: Sem>(
    s: &mut S,
    expected: Option<V<S>>,
    binders: &[Plicity],
    cases: &Function<S::T>,
    first: Option<(Tm<S>, Tm<S>)>,
) -> Made<S, Tm<S>> {
    let Some(goal) = expected else {
        return Err(refused(s, cases.at, Why::NoExpectedType).into());
    };
    let declared = s.scope(|s| a_function_over_a_data_type(s, goal, binders, cases))?;
    // x's column is the last: z̄ stand before it. A form with no binder at all is not what the elaborator owes.
    let columns = binders.iter().filter(|b| **b != Plicity::Constraint);
    let Some(x) = columns.count().checked_sub(1) else {
        return Err(broken(s, cases.at).into());
    };
    let f = Function {
        id: cases.id,
        at: cases.at,
        ty: goal,
        binders: binders.to_vec(),
        explicit: 1,
        clauses: (cases.clauses.iter())
            .map(|case| with_each_name_applied(case, &declared, x))
            .collect(),
    };
    tree::whole_at(s, Form::LocalElim, &f, first)
}

/// 12.4: the name on a field r is the call `λ w̄. self {_ …} (r w̄)`, w̄ being the binders of r's own type: none
/// but at an infinitary field. How many they are is a fact of X's declaration, which the elaborator need
/// not know: it lists the call with r bare at x's column, and the number is put in here. `x` is that column.
fn with_each_name_applied<T: Types>(
    case: &Clause<T>,
    declared: &Declared<T>,
    x: usize,
) -> Clause<T> {
    let mut case = case.clone();
    let Some(Pat::Con {
        cons,
        explicit,
        named,
        ..
    }) = case.explicit.first()
    else {
        return case;
    };
    let Some((nth, _, decl)) = declared.pick(cons) else {
        return case;
    };
    for (k, field) in decl.fields.iter().enumerate() {
        let (
            Some(recursive),
            Some(Written::Pat(Pat::WithHypothesis {
                field: pattern,
                hypothesis: Some(_),
                ..
            })),
        ) = (
            field.recursive,
            field_of_a_pattern(decl, nth, explicit, named, k),
        )
        else {
            continue;
        };
        let Pat::Variable { name: r, .. } = **pattern else {
            continue;
        };
        for call in &mut case.calls {
            if let Some(CallArg::Variable(written, applied @ 0)) = call.args.get_mut(x)
                && *written == r
            {
                *applied = recursive.binders;
            }
        }
    }
    case
}

/// What a leaf hands the elaborator for the names of a case where no motive is written (9.7, 12.4; asked at an absurd split too): each with
/// its value, `λ w̄. h_r w̄ s̄ refl̄`, and its type, `(w̄ : B̄) → B[z̄ ≔ s̄ , x ≔ r w̄]`. A name that cannot be served is refused
/// here, used or not. `f` is the form's function, `{z̄ : Z} → (x : T) → B`.
pub fn names_that_are_calls<S: Sem>(
    s: &mut S,
    f: &Function<S::T>,
    st: &State<S::T>,
    one: &Alive<S::T>,
) -> Made<S, Vec<LeafName<S::T>>> {
    let form = TheForm {
        goal: f.ty,
        // 12.2: z̄, and then x.
        opens: f.binders.len().saturating_sub(1),
        st,
        nodes: &st.handle(s),
    };
    let mut names = Vec::new();
    for (name, call, field) in the_names_calls(s, f, st, one)? {
        let served = as_asked(with_its_type(s, &form, call, field, None));
        let (term, ty) = asked(served, s, call.at, Premise::Conversion, &[field])??;
        let value = s.eval(&term);
        names.push(LeafName {
            name,
            value: asked(value, s, call.at, Premise::Emission, &[field])?,
            ty: Some(ty),
            // A served call's value: it has no binder.
            own: None,
            hypothesis: true,
            catches: None,
        });
    }
    Ok(names)
}

/// 13.11: the names of such a case in the case's STATEMENT. There "a named hypothesis `(r → h)` reads as the call that
/// 12.4 says it is": `h ≔ λ w̄. N {s̄} (r w̄)`, N being the form's function as 13.6's opaque variable, and s̄ decided as at
/// the leaf. `lambda` is the statement's state, `one` the case over it.
pub(crate) fn names_in_a_statement<S: Sem>(
    s: &mut S,
    f: &Function<S::T>,
    lambda: &State<S::T>,
    one: &Alive<S::T>,
) -> Made<S, Vec<LeafName<S::T>>> {
    let form = TheForm {
        goal: f.ty,
        opens: f.binders.len().saturating_sub(1),
        st: lambda,
        nodes: &lambda.handle(s),
    };
    let mut names = Vec::new();
    for (name, call, field) in the_names_calls(s, f, lambda, one)? {
        let opaque = s.the_function(f.id);
        let made = as_asked(with_its_type(s, &form, call, field, Some(opaque)));
        let (term, ty) = asked(made, s, call.at, Premise::Conversion, &[field])??;
        let value = s.eval(&term);
        names.push(LeafName {
            name,
            value: asked(value, s, call.at, Premise::Emission, &[field])?,
            ty: Some(ty),
            own: None,
            hypothesis: true,
            catches: None,
        });
    }
    Ok(names)
}

/// Each name `(r → h)` of a case where no motive is written: h; the call that the text lists for it, which has r at
/// x's column, the last; and r at its slot's value. None at a function's clauses, which name no hypothesis (4.1).
fn the_names_calls<'f, S: Sem>(
    s: &mut S,
    f: &'f Function<S::T>,
    st: &State<S::T>,
    one: &Alive<S::T>,
) -> Made<S, Vec<(PatVar, &'f Call<S::T>, Typed<V<S>>)>> {
    let case = f.clauses.iter().find(|clause| clause.id == one.clause);
    let (Form::LocalElim | Form::Statement, Some(case)) = (st.label.form, case) else {
        return Ok(Vec::new());
    };
    let is_a_column = |slot| st.label.columns.contains(&slot);
    let mut names = Vec::new();
    for &(name, slot) in one.hypotheses.iter().filter(|h| !is_a_column(h.1)) {
        // r, by the name that the case gives the field.
        let r = (one.names.iter())
            .find(|field| field.1 == slot)
            .map(|field| field.0);
        let call = (case.calls.iter()).find(
            |call| matches!(call.args.last(), Some(CallArg::Variable(x, _)) if Some(*x) == r),
        );
        let held = st.label.read(s, slot);
        let (value, ty) = asked(held, s, case.at, Premise::Carrying, &[])?;
        let (Some(ty), Some(call)) = (ty, call) else {
            return Err(broken(s, case.at).into());
        };
        names.push((name, call, Typed { value, ty }));
    }
    Ok(names)
}

/// The form at a leaf, as the serving of a name reads it.
struct TheForm<'a, T: Types> {
    /// G: `{z̄ : Z} → (x : T) → B`.
    goal: T::V,
    /// How many z̄ are.
    opens: usize,
    /// The leaf's state, among whose live binders a refusal is told.
    st: &'a State<T>,
    nodes: &'a Nodes<T>,
}

/// `(x : A) → B`, x a term variable: A, and B. Of a type that the form's premises have held to be one (12.2), or that
/// a declaration says is one: anything else is antt's own fault.
fn a_binder<S: Sem>(s: &mut S, ty: V<S>, at: At<S>) -> Made<S, (V<S>, Clo<S>)> {
    match judge::formed_unsettled(s, ty, |s| broken(s, at))??.0 {
        Formed::Pi {
            dom: Dom::Term(dom),
            cod,
        } => Ok((dom, cod)),
        _ => Err(broken(s, at).into()),
    }
}

/// A name's term, `λ w̄. ‹the call self {s̄} (r w̄), served›`, and its type, `(w̄ : B̄) → B[z̄ ≔ s̄ , x ≔ r w̄]` (12.4). w̄ are bound
/// off the field's own type. As [`crate::rec::serve`], it settles nothing. With `opaque`, the form's function as a
/// variable, the call is not served: it is that variable applied (13.11).
fn with_its_type<S: Sem>(
    s: &mut S,
    form: &TheForm<'_, S::T>,
    call: &Call<S::T>,
    field: Typed<V<S>>,
    opaque: Option<Tm<S>>,
) -> Made<S, (Tm<S>, V<S>)> {
    let binders = match (&opaque, call.args.last()) {
        // (a statement has no node: the number stands in the call's text: `with_each_name_applied`)
        (Some(_), Some(CallArg::Variable(_, applied))) => *applied,
        (Some(_), _) => 0,
        (None, _) => rec::descends_at(form.nodes, call.id).map_or(0, |(_, _, applied)| applied),
    };
    let (term, ty) = s.scope(|s| -> Made<S, (Tm<S>, Tm<S>)> {
        let (mut part, mut bound) = (field, Vec::new());
        for _ in 0..binders {
            let (dom, cod) = a_binder(s, part.ty, call.at)?;
            let w = Bound::fresh(s, dom, Hint::Binder(cod));
            part = Typed {
                value: s.apply(part.value, w.value)?,
                ty: s.inst(cod, w.value)?,
            };
            bound.push(w);
        }
        let (mut args, result) = the_blanks(s, form, call, part)?;
        args.push(part);
        let applied: Vec<Typed<V<S>>> = bound.iter().map(Bound::typed).collect();
        let served = match opaque {
            Some(function) => {
                let args = lower::quote_all(s, args.iter().map(|arg| arg.value))?;
                lower::apply(s, function, args)
            }
            None => rec::serve(s, form.nodes, call, &args, &applied)??,
        };
        let result = s.inst(result, part.value)?;
        let result = s.quote(result)?;
        let ty = lower::pi_all(s, &bound, result)?;
        Ok((lower::lam_all(s, bound.iter().map(|w| w.var), served), ty))
    })?;
    Ok((term, s.eval(&ty)?))
}

// ---------------------------------------------------------------------------------------------
// 12.4: the blanks of a name's call
// ---------------------------------------------------------------------------------------------

/// **12.4: what stands for each of z̄ in the call `self {_ …} (r w̄)`,** each with its type; and B, of `(x : T[s̄]) → B`.
///
/// No metavariable and no unifier decides a blank. T, at fresh variables for z̄, is matched against the type of
/// `r w̄` ([`matched`]). A z that the match gives no value, and whose own type has one element, stands by that
/// element. Any other z with no value refuses the name. Then one conversion: T at those values is the type of `r w̄`.
fn the_blanks<S: Sem>(
    s: &mut S,
    form: &TheForm<'_, S::T>,
    call: &Call<S::T>,
    part: Typed<V<S>>,
) -> Made<S, (Vec<Typed<V<S>>>, Clo<S>)> {
    let at = call.at;
    if form.opens == 0 {
        // No blank: whether the part is an instance of T is 11.8's to ask, equation by equation.
        return Ok((Vec::new(), a_binder(s, form.goal, at)?.1));
    }
    s.scope(|s| {
        let (mut rest, mut blanks) = (form.goal, Vec::new());
        for _ in 0..form.opens {
            let (dom, cod) = a_binder(s, rest, at)?;
            let z = Bound::fresh(s, dom, Hint::Binder(cod));
            rest = s.inst(cod, z.value)?;
            blanks.push(z);
        }
        let (pattern, _) = a_binder(s, rest, at)?;
        // z̄ as a telescope of their own: "this names nothing of z̄" is "it lives before the first of them".
        let mut over = State::empty(Form::LocalElim, pattern);
        for z in &blanks {
            over.delta.push(Entry::Variable(Variable {
                bound: *z,
                sort: s.sort(z.ty)?,
                role: Role::Argument,
                place: None,
            }));
        }
        let all = judge::whole_from(&over, blanks[0].var);
        let found = matched(s, &blanks, &all, pattern, part.ty)?;
        // A refusal is told among the leaf's live binders, and z̄, which `pattern` names.
        let refused = |s: &mut S, why| {
            let live = form.st.live().into_iter();
            let failed = form.nodes.label.refused(s, why, at);
            failed
                .among(live.chain(blanks.iter().map(|z| z.var)).collect())
                .placed(form.st.places())
        };
        let fails = |differs| Why::CallsEquationFails {
            call: CallAt::of(call),
            position: 0,
            type_at: None,
            differs,
            to_write_out: Vec::new(),
        };
        // G again, at what was found.
        let (mut rest, mut values) = (form.goal, Vec::new());
        for (column, found) in found.into_iter().enumerate() {
            let (dom, cod) = a_binder(s, rest, at)?;
            let value = match found {
                // What the match found stands at the other side's type: that this is z's is asked before it is put
                // for z, so that nothing ill typed is made.
                Some(found) => match judge::types_convert(s, found.ty, dom)? {
                    Ok(_) => found.value,
                    Err(differs) => return Err(refused(s, fails(differs)).into()),
                },
                None => match judge::elements(s, dom)? {
                    Ok(_) => the_one_element(s, dom, at)?,
                    Err(_) => {
                        let why = Why::HypothesisBlank {
                            call: CallAt::of(call),
                            column: column as u32,
                            field: part,
                            wanted: pattern,
                        };
                        return Err(refused(s, why).into());
                    }
                },
            };
            values.push(Typed { value, ty: dom });
            rest = s.inst(cod, value)?;
        }
        let (wanted, result) = a_binder(s, rest, at)?;
        if let Err(differs) = judge::types_convert(s, part.ty, wanted)? {
            return Err(refused(s, fails(differs)).into());
        }
        Ok((values, result))
    })
}

/// The element of a type that has one (2.6), as a value that names no binder of this function's: a fresh variable of
/// the type lives before itself, since it converts with its copy, and its WITNESS is that element, written from the type
/// (17.4, rules 2 and 3).
fn the_one_element<S: Sem>(s: &mut S, ty: V<S>, at: At<S>) -> Made<S, V<S>> {
    s.scope(|s| {
        let z = Bound::fresh(s, ty, Hint::Nothing);
        let mut alone = State::empty(Form::LocalElim, ty);
        alone.delta.push(Entry::Variable(Variable {
            bound: z,
            sort: s.sort(ty)?,
            role: Role::Argument,
            place: None,
        }));
        let whole = judge::whole_from(&alone, z.var);
        let Some(yes) = judge::holds_before(s, z.typed(), z.var, &whole)? else {
            return Err(broken(s, at).into());
        };
        match judge::witness(s, yes, Client::Solution)? {
            Ok(witnessed) => Ok(witnessed.witness()),
            Err(fault) => Err(refused(s, at, Why::Internal(fault)).into()),
        }
    })
}

/// A Kan type as a value, at `Type ℓ`. None at a pretype, which stands in no universe.
fn at_its_universe<S: Sem>(s: &mut S, ty: V<S>) -> Ask<Option<Typed<V<S>>>> {
    let SortOf::Kan(level) = s.sort(ty)? else {
        return Ok(None);
    };
    let universe = s.universe(level);
    Ok(Some(Typed {
        value: ty,
        ty: s.eval(&universe)?,
    }))
}

/// What is still to be matched: the first of each pair is the pattern's side, over z̄.
enum ToMatch<T: Types> {
    Types(T::V, T::V),
    Values(Typed<T::V>, Typed<T::V>),
}

/// **12.4's match:** what `against` says of each of `blanks`, which stand in `pattern`: a value, at the type at which it
/// stood on `against`'s side. It is first-order, and goes
/// **through positions that a substitution for Γ keeps rigid alone,** each read by a judgment:
/// - two types with one data type for their head form: the parameters and the indices, pair by pair; with one declared
///   record type: the parameters; two Πs: the domains, each as a value at its universe;
/// - a value that names nothing of z̄ (it lives before them): nothing can be learned beneath it;
/// - a value at a type with ONE ELEMENT: nothing is learned, and nothing is wanted there;
/// - a value that IS one of z̄ (2.3: up to η): the other side is its value; met again, it keeps the first;
/// - a value with a head constructor, a literal's among them, where the other side has the same: the fields, pair by pair;
/// - a value at a universe: as a type; at a record type: field by field.
///
/// At anything else, a type with no head form and a neutral of Γ's among them, it goes no further and learns nothing:
/// `k ?z ≡ k n` decides nothing, since at `k := λ _. zero` it would not. Nothing is split, opened or recursed on at a type
/// that is looked at here, and a z of which less is learned can only be refused: so a head form is asked with *none*
/// among the answers. Whether the whole then fits is the caller's one conversion. A loop: a type is as deep as the text
/// makes it.
fn matched<S: Sem>(
    s: &mut S,
    blanks: &[Bound<S::T>],
    all: &AllStay<S::T>,
    pattern: V<S>,
    against: V<S>,
) -> Ask<Vec<Option<Typed<V<S>>>>> {
    use ToMatch::{Types, Values};
    let mut found = vec![None; blanks.len()];
    // The next to be matched is last.
    let mut to_do: Vec<ToMatch<S::T>> = vec![Types(pattern, against)];
    while let Some(next) = to_do.pop() {
        let mut parts = Vec::new();
        match next {
            Types(p, a) => match (
                judge::type_head_or_none(s, p)?.0,
                judge::type_head_or_none(s, a)?.0,
            ) {
                (
                    TypeHead::Data {
                        sort: x,
                        ps,
                        indices,
                        ..
                    },
                    TypeHead::Data {
                        sort: y,
                        ps: its_ps,
                        indices: its_indices,
                        ..
                    },
                ) if x == y && ps.len() == its_ps.len() && indices.len() == its_indices.len() => {
                    let ours = ps.into_iter().chain(indices);
                    parts.extend(
                        ours.zip(its_ps.into_iter().chain(its_indices))
                            .map(|(p, a)| Values(p, a)),
                    );
                }
                // A declared record type is nominal, as a data type is.
                (
                    TypeHead::Record {
                        declared: Some((x, ps)),
                        ..
                    },
                    TypeHead::Record {
                        declared: Some((y, its_ps)),
                        ..
                    },
                ) if x == y && ps.len() == its_ps.len() => {
                    parts.extend(ps.into_iter().zip(its_ps).map(|(p, a)| Values(p, a)));
                }
                (
                    TypeHead::Pi {
                        dom: Dom::Term(p), ..
                    },
                    TypeHead::Pi {
                        dom: Dom::Term(a), ..
                    },
                ) => parts.push(match (at_its_universe(s, p)?, at_its_universe(s, a)?) {
                    // (A domain can itself BE one of z̄: so it goes as a value.)
                    (Some(p), Some(a)) => Values(p, a),
                    _ => Types(p, a),
                }),
                _ => {}
            },
            Values(p, a) => {
                // Asked first, so that a literal is not walked to its end against itself. It changes no answer.
                if judge::holds_before(s, p, blanks[0].var, all)?.is_some() {
                    continue;
                }
                let (head, elements) = judge::type_head_or_none(s, p.ty)?;
                let more_than_one = match elements {
                    Elements::MoreThanOne(more) => more,
                    Elements::NotAsked(of) => match judge::one_element(s, of)? {
                        Ok(_) => continue,
                        Err(more) => more,
                    },
                };
                match (judge::value_head(s, p.value, &more_than_one)?, head) {
                    (Head::Variable(x), _) => {
                        if let Some(k) = blanks.iter().position(|z| z.var == x) {
                            found[k].get_or_insert(a);
                        }
                    }
                    (Head::Con { con, fields }, _) => {
                        // The other side's head form, by the same judgment, at its own type.
                        if let Err(its) = judge::elements(s, a.ty)?
                            && let Head::Con {
                                con: other,
                                fields: its_fields,
                            } = judge::value_head(s, a.value, &its)?
                            && con == other
                            && fields.len() == its_fields.len()
                        {
                            parts.extend(
                                fields
                                    .into_iter()
                                    .zip(its_fields)
                                    .map(|(p, a)| Values(p, a)),
                            );
                        }
                    }
                    (Head::Other, TypeHead::Universe) => parts.push(Types(p.value, a.value)),
                    (Head::Other, TypeHead::Record { fields, tele, .. }) => {
                        let TypeHead::Record {
                            fields: its_fields,
                            tele: its_tele,
                            ..
                        } = judge::type_head_or_none(s, a.ty)?.0
                        else {
                            continue;
                        };
                        if fields != its_fields {
                            continue;
                        }
                        let (mut earlier, mut its_earlier) = (Vec::new(), Vec::new());
                        for f in fields {
                            let ours = Typed {
                                value: s.project(p.value, f)?,
                                ty: s.tele_type(&tele, &earlier)?,
                            };
                            let its = Typed {
                                value: s.project(a.value, f)?,
                                ty: s.tele_type(&its_tele, &its_earlier)?,
                            };
                            earlier.push(ours.value);
                            its_earlier.push(its.value);
                            parts.push(Values(ours, its));
                        }
                    }
                    (Head::Component { .. } | Head::Other, _) => {}
                }
            }
        }
        to_do.extend(parts.into_iter().rev());
    }
    Ok(found)
}

/// 12.2's premise: `G ↓ {z̄ : Z} → (x : T) → B` and `T ↓ X ps ē`; and 12.4's, that a name stands on a
/// recursive field, which wants X. What is bound here serves only these premises: the case tree binds its own.
fn a_function_over_a_data_type<S: Sem>(
    s: &mut S,
    goal: V<S>,
    binders: &[Plicity],
    cases: &Function<S::T>,
) -> Made<S, Rc<Declared<S::T>>> {
    let at = cases.at;
    let no_function = |s: &mut S, head| {
        let why = Why::GoalIsNoFunction { goal, head };
        refused(s, at, why)
    };
    let no_argument = |s: &mut S, lacks| {
        let why = Why::GoalHasNoArgument { goal, lacks };
        refused(s, at, why)
    };
    let mut rest = goal;
    // (whether it is G itself that is read: G is no function; or what is left of it further along: G is one, and lacks the argument)
    let mut at_the_goal = true;
    let opened = binders.iter().filter(|b| **b != Plicity::Explicit).count();
    let mut a_pi = |s: &mut S, ty: V<S>| -> Result<_, FailedOf<S>> {
        let whole = std::mem::replace(&mut at_the_goal, false);
        let no_pi = |s: &mut S, head| match whole {
            true => no_function(s, head),
            false => no_argument(s, NoArgument::None { rest: ty, head }),
        };
        let (label, by) = (
            Label::empty(Form::LocalElim),
            Asked::new(LOCAL, Premise::GoalHead),
        );
        let (head, _) = judge::formed(s, &label, ty, by, at, |s| no_pi(s, HeadKind::Stuck))?;
        let kind = HeadKind::from(&head);
        match head {
            Formed::Pi {
                dom: Dom::Term(dom),
                cod,
            } => Ok((dom, cod)),
            Formed::Pi { dom, .. } => Err(no_argument(
                s,
                match dom {
                    Dom::Dimension => NoArgument::Dimension,
                    Dom::Cofibration(_) => NoArgument::Cofibration,
                    Dom::Proof(..) => NoArgument::Proof,
                    Dom::Term(_) => unreachable!("the arm above"),
                },
            )),
            _ => Err(no_pi(s, kind)),
        }
    };
    for _ in 0..opened {
        let (dom, cod) = a_pi(s, rest)?;
        let z = Bound::fresh(s, dom, Hint::Binder(cod));
        let codomain = s.inst(cod, z.value);
        rest = asked(codomain, s, at, Premise::Carrying, &[Typed::a_type(rest)])?;
    }
    let (dom, _) = a_pi(s, rest)?;
    let no_data = |s: &mut S, head| no_argument(s, NoArgument::AtNoDataType { ty: dom, head });
    let of_the_argument = formed(s, dom, at, |s| no_data(s, HeadKind::Stuck))?;
    let kind = HeadKind::from(&of_the_argument);
    let Formed::Data {
        sort, levels, ps, ..
    } = of_the_argument
    else {
        return Err(no_data(s, kind).into());
    };
    let declared = s.declared(sort, at);
    let declared = asked(declared, s, at, Premise::Declared, &[Typed::a_type(dom)])?;
    let ps: Vec<V<S>> = ps.iter().map(|p| p.value).collect();
    names_stand_on_recursive_fields(s, cases, sort, &declared, &levels, &ps)?;
    Ok(declared)
}

/// 12.4: `(r → h)` stands on a recursive field, and one of X's own sort: where no motive is written h is the form's own
/// function at r, and at another sort of a `mutual` family that function is not defined. The refusal tells the field
/// with its type, so c's fields are bound up to it, for the refusal's sake alone.
fn names_stand_on_recursive_fields<S: Sem>(
    s: &mut S,
    cases: &Function<S::T>,
    sort: Sort<S>,
    declared: &Declared<S::T>,
    levels: &[<S::T as Types>::Lv],
    ps: &[V<S>],
) -> Made<S, ()> {
    for case in &cases.clauses {
        let Some(Pat::Con {
            cons,
            explicit,
            named,
            ..
        }) = case.explicit.first()
        else {
            continue;
        };
        // A constructor that is none of X's is the split's to refuse (18.7).
        let Some((nth, _, decl)) = s.picked(declared, cons) else {
            continue;
        };
        let of_xs_own_sort = |k: usize| {
            let recursive = decl.fields.get(k)?.recursive?;
            Some(declared.signature.get(recursive.member) == Some(&sort))
        };
        let on_no_such_field = named_fields(decl, nth, explicit, named)
            .into_iter()
            .find(|(k, _)| of_xs_own_sort(*k) != Some(true));
        let Some((k, named)) = on_no_such_field else {
            continue;
        };
        if k >= decl.fields.len() {
            let field = a_dimension(s.fresh_dims(&[Hint::Nothing])[0].0);
            let why = Why::HypothesisOfNoRecursiveField { named, field };
            return Err(refused(s, case.at, why).into());
        }
        let tele = s.con_tele(decl.con, levels, ps);
        let tele = asked(tele, s, case.at, Premise::Carrying, &[])?;
        let mut values = Vec::new();
        let mut bind = |s: &mut S, i| -> Result<Bound<S::T>, FailedOf<S>> {
            let ty = s.tele_type(&tele.fields, &values);
            let ty = asked(ty, s, case.at, Premise::Carrying, &[])?;
            let bound = Bound::fresh(s, ty, Hint::Field(decl.con, i));
            values.push(bound.value);
            Ok(bound)
        };
        for i in 0..k {
            bind(s, i)?;
        }
        let field = bind(s, k)?;
        let field = WhyEntry {
            var: field.var,
            slot: None,
            ty: Some(field.ty),
            kind: EntryKind::Variable,
        };
        let why = match of_xs_own_sort(k) {
            None => Why::HypothesisOfNoRecursiveField { named, field },
            Some(_) => Why::HypothesisWhereNoMotiveIsWritten { named, field },
        };
        return Err(refused(s, case.at, why).into());
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// 12.3: no motive
// ---------------------------------------------------------------------------------------------

/// 12.3: `elim e [ c p̄ ↦ … ] ⇐ G` has no rule of its own: it is 12.2's form at `T → G`, at e. The goal is
/// not refined: G stands in every case as it stands outside, whether or not it names e.
///
/// **The term** is `let x : T = e in N[x]`, which converts with the rule's `N[e]` by ζ: an emitted term has no
/// observer (19.6), so e cannot be put for x in it.
fn no_motive<S: Sem>(
    s: &mut S,
    scrutinee: Typed<V<S>>,
    expected: Option<V<S>>,
    cases: &Function<S::T>,
) -> Made<S, Tm<S>> {
    let at = cases.at;
    let Some(goal) = expected else {
        return Err(refused(s, at, Why::NoExpectedType).into());
    };
    // 12.2's premise on T, told of the scrutinee that the text has and not of an arrow that it has not.
    let head = formed(s, scrutinee.ty, at, |s| {
        not_data(s, scrutinee, at, HeadKind::Stuck)
    })?;
    if !matches!(head, Formed::Data { .. }) {
        return Err(not_data(s, scrutinee, at, HeadKind::from(&head)).into());
    }
    let arrow = s.scope(|s| -> Ask<(Tm<S>, V<S>)> {
        let x = Bound::fresh(s, scrutinee.ty, Hint::Nothing);
        let (dom, cod) = (s.quote_type(scrutinee.ty)?, s.quote_type(goal)?);
        let arrow = s.pi(x.var, dom.clone(), cod);
        Ok((dom, s.eval(&arrow)?))
    });
    let (ty, arrow) = asked(arrow, s, at, Premise::Emission, &[scrutinee])?;
    let e = s.quote(scrutinee.value);
    let e = asked(e, s, at, Premise::Emission, &[scrutinee])?;
    lambda(s, Some(arrow), &[Plicity::Explicit], cases, Some((ty, e)))
}

#[cfg(test)]
mod tests;
