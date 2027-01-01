// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Sorting the clauses into cases (4.6, 18.7); a case that no clause reaches (4.8); a clause that
//! reaches no leaf (4.9).
//!
//! [`crate::split::case`] makes a case's state and has its equations taken; what the clauses owe and
//! are owed there is said here. It calls, in this order: [`sort`], once the case's fields are bound;
//! [`calls_beneath`]; and, with the equations' outcome, [`beneath`].

use std::collections::HashSet;

use super::{Alive, clause, clause_at, is_con, is_labeled, node};
use crate::deriv::{Outcome, Step};
use crate::sem::{
    Asked, At, Bound, ConDecl, Declared, Premise, Rule, Sem, Sort, Tm, Typed, V, Var,
};
use crate::state::{Equation, Label, Parts, Slot, State};
use crate::text::{CallId, Function, Named, Pat, PatStep, Unserved};
use crate::why::{FailedOf, HeadKind, Made, Why};

/// The patterns that `c p̄` writes, one for each declared field of c and then one for each of its
/// dimensions (4.6): an explicit field's in the order written, "an implicit field by name, or a
/// blank". "A pattern that writes another number of explicit arguments than c has explicit fields, or
/// `{z = p}` for a name that no implicit field of c has, is refused." A name that is written twice
/// is refused too (`FieldNamedAgain`). `nth` is c's number among the pattern's candidates.
///
/// **The names stand in the type's order:** the explicit patterns take c's explicit fields in order, and `{z = p}` is an
/// implicit field that no pattern before it has reached, and that stands before c's next explicit field
/// (`NamedOutOfOrder`). It is a rule of the surface, the same as at an application's arguments; the names would bind
/// rightly without it.
pub fn spread<S: Sem>(
    s: &mut S,
    label: &Label<S::T>,
    decl: &ConDecl<S::T>,
    nth: usize,
    explicit: &[Pat<S::T>],
    named: &[Named<S::T>],
    at: At<S>,
) -> Result<Vec<Pat<S::T>>, FailedOf<S>> {
    let refuse = |s: &mut S, why| Err(label.refused(s, why, at));
    let constructor = decl.con;
    let fields = decl.fields.iter().filter(|f| !f.implicit).count();
    if explicit.len() != fields + decl.dims {
        return refuse(
            s,
            Why::ConstructorArity {
                constructor,
                found: explicit.len() as u32,
                fields: fields as u32,
                dimensions: decl.dims as u32,
                place: at,
            },
        );
    }
    let mut written = explicit.iter().cloned();
    let mut parts: Vec<Option<Pat<S::T>>> = decl
        .fields
        .iter()
        .map(|field| if field.implicit { None } else { written.next() })
        .collect();
    // `cursor`: the first field that no pattern written so far has reached; `taken`: how many explicit patterns stand before it.
    let (mut cursor, mut taken) = (0, 0);
    for name in named {
        if name.passed_over {
            if let Some(Some(k)) = name.positions.get(nth) {
                parts[*k].get_or_insert_with(|| name.pat.clone());
            }
            continue;
        }
        while taken < name.after {
            let next = (cursor..decl.fields.len()).find(|k| !decl.fields[*k].implicit);
            cursor = next.map_or(decl.fields.len(), |k| k + 1);
            taken += 1;
        }
        let position = name.positions.get(nth).copied().flatten();
        let Some((k, part @ None)) = position.and_then(|k| Some((k, parts.get_mut(k)?))) else {
            // (the constructor has the field, and an earlier pattern has taken it; or it has none of that name)
            let taken = position.filter(|k| parts.get(*k).is_some_and(Option::is_some));
            let (name, place) = (name.name_at, at);
            return refuse(
                s,
                match taken {
                    Some(field) => Why::FieldNamedAgain {
                        constructor,
                        field,
                        name,
                        place,
                    },
                    None => Why::NoSuchField {
                        constructor,
                        name,
                        place,
                    },
                },
            );
        };
        let too_late = k < cursor;
        if too_late || decl.fields[cursor..k].iter().any(|field| !field.implicit) {
            return refuse(
                s,
                Why::NamedOutOfOrder {
                    constructor,
                    name: name.name_at,
                    place: at,
                    too_late,
                },
            );
        }
        *part = Some(name.pat.clone());
        cursor = k + 1;
    }
    Ok(parts
        .into_iter()
        .map(|part| part.unwrap_or(Pat::blank(at)))
        .chain(written)
        .collect())
}

/// What 4.6 and 18.7 refuse at a split of the variable of `slot`, at `X ps ē`: asked "at once: before
/// any equation is made, any body read". Each pattern's constructor is one of X's
/// (`WrongConstructor`), and is written with its fields (`ConstructorArity`, `NoSuchField`). Where
/// 4.7's row 5 or 6 has sent a second constraint to the slot, "the clause goes to the case of c only
/// if both name c; otherwise it is alive in no case, and 4.9 refuses it". The clause's own pattern
/// there can be a tuple, which at a data type is `ExpectedRecord` (8.1's premise).
///
/// So, once this has said yes, every clause alive has at the slot one constructor pattern or more,
/// all of one constructor of X, and nothing else: it goes to exactly one case.
///
/// `ty`: the variable's type, whose head form the caller has just taken. It goes into `WrongConstructor`
/// for the refusal's words, and nothing here looks at it.
pub(crate) fn held_to_the_declaration<S: Sem>(
    s: &mut S,
    f: &Function<S::T>,
    st: &State<S::T>,
    slot: Slot,
    family: Sort<S>,
    ty: V<S>,
    declared: &Declared<S::T>,
    alive: &[Alive<S::T>],
) -> Result<(), FailedOf<S>> {
    let refuse = |s: &mut S, why, at| Err(st.refused(s, why, at));
    let row = st.label.row(slot);
    // (what the slot holds is for a refusal's words alone: it is read where one is made)
    let held = |s: &mut S, at| {
        let (value, ty) = st.carried(st.label.read(s, slot), s, at)?;
        Ok(Typed {
            value,
            ty: ty.unwrap_or(value),
        })
    };
    for a in alive {
        let mut first = None;
        for pat in a.open_at(slot) {
            let Pat::Con {
                cons,
                explicit,
                named,
                at,
            } = pat
            else {
                let why = Why::ExpectedRecord {
                    x: row
                        .own
                        .and_then(|x| st.position(x))
                        .map(|i| st.tell(&st.delta[i])),
                    slot: held(s, pat.at())?,
                    pattern: pat.at(),
                    head: HeadKind::Data,
                    labeled: is_labeled(pat),
                };
                return refuse(s, why, pat.at());
            };
            let Some((nth, _, decl)) = s.picked(declared, cons) else {
                let why = Why::WrongConstructor {
                    candidates: cons.clone(),
                    place: *at,
                    family,
                    ty,
                };
                return refuse(s, why, *at);
            };
            spread(s, &st.label, decl, nth, explicit, named, *at)?;
            if *first.get_or_insert(decl.con) != decl.con && !a.is_a_copy() {
                let why = Why::Unreachable {
                    clause: clause_at(f, a.clause),
                    case: Box::new(st.label_now(s, *at)?),
                    refuted_by: None,
                    step: None,
                    dropped_by: vec![held(s, *at)?],
                };
                return refuse(s, why, *at);
            }
        }
    }
    Ok(())
}

/// 4.6, for the case of c at a split of the variable whose own slot is `slot`. "A clause alive with
/// `x /? c p̄` goes to the case of c, its constraint replaced by `zⱼ /? pⱼ`, each at a new slot, for
/// c's fields z̄ … It goes to no other case." A clause with no pattern at the slot goes to every case.
///
/// It makes the new slots in `st`'s label, one for each declared field, whose own variable is that
/// field, and then one for each dimension; lists them as the parts of `slot`; and gives back the
/// clauses of this case. `fields` is Δc and `dims` c's dimensions, as the case has bound them. What
/// `slot` itself holds, `c Δc` at c's target, is the caller's to set (5.2).
///
/// 4.5, or at a block's root 11.9.2, has held every pattern at the slot to the declaration before the
/// split was made (`held_to_the_declaration`), so nothing is refused here that was not refused there, and a clause
/// that names c at the slot has nothing else there.
pub fn sort<S: Sem>(
    s: &mut S,
    st: &mut State<S::T>,
    slot: Slot,
    decl: &ConDecl<S::T>,
    fields: &[Bound<S::T>],
    dims: &[(Var<S>, V<S>)],
    alive: &[Alive<S::T>],
) -> Made<S, Vec<Alive<S::T>>> {
    let of_fields = (fields.iter().zip(&decl.fields))
        .map(|(field, d)| (field.value, Some(field.ty), field.var, d.implicit));
    let of_dims = dims.iter().map(|&(var, value)| (value, None, var, false));
    let parts: Vec<Slot> = of_fields
        .chain(of_dims)
        .map(|(value, ty, own, implicit)| st.label.add_whole(value, ty, Some(own), implicit))
        .collect();
    st.label.row_mut(slot).parts = Parts::Con(decl.con, parts.clone());

    let names_c =
        |pat: &Pat<S::T>| matches!(pat, Pat::Con { cons, .. } if cons.contains(&decl.con));
    let mut here = Vec::new();
    for a in alive {
        if !a.open_at(slot).all(names_c) {
            assert!(
                a.is_a_copy() || !a.open_at(slot).any(names_c),
                "a clause at a split has patterns of one constructor at the slot, and no other pattern"
            );
            continue;
        }
        s.holds(a.weight());
        let mut a = a.clone();
        if a.open_at(slot).next().is_none() {
            a.is_copied_at(slot);
        }
        for (pat, place) in a.take(slot, is_con) {
            let Pat::Con {
                cons,
                explicit,
                named,
                at,
            } = &pat
            else {
                continue;
            };
            let nth = cons.iter().position(|c| *c == decl.con).unwrap_or(0);
            let written = spread(s, &st.label, decl, nth, explicit, named, *at)?;
            for (k, (&part, pat)) in parts.iter().zip(written).enumerate() {
                a.constrain(part, pat, place.then(PatStep::Con(decl.con, k)));
            }
        }
        here.push(a);
    }
    Ok(here)
}

/// 11.3's S in a case of a split: "those of S that stand in clauses beneath that case". `alive` are
/// the case's clauses. The pools go down as they are; a split at a type with a path constructor adds
/// its own, which is the caller's to do.
pub fn calls_beneath<T: crate::sem::Types>(
    f: &Function<T>,
    alive: &[Alive<T>],
    unserved: &Unserved,
) -> Unserved {
    let beneath: HashSet<CallId> = (alive.iter())
        .flat_map(|a| clause(f, a.clause).calls.iter().map(|c| c.id))
        .collect();
    let stands_beneath = |call: &CallId| beneath.contains(call);
    Unserved {
        own: unserved
            .own
            .iter()
            .copied()
            .filter(stands_beneath)
            .collect(),
        pools: unserved.pools.clone(),
    }
}

/// What stands beneath a case once its equations are taken (5.3), with what the clauses owe there.
///
/// *Yes*, and a clause is alive: the subtree, by [`node`]. *Yes*, and none is: "refused (*a missing
/// case*), with the label as the clause skeleton" (4.8). *Refuted*, and none is alive: the case is
/// closed. *Refuted*, and a clause is alive that is no copy: that clause is *unreachable* (4.9).
///
/// `alive` are the case's clauses and `unserved` its calls; `at` is the split's span; `label` is the
/// label at the case's start, for 4.9's refusal; `absurd` says that the split is an absurd one
/// (4.8), which has no clause in any case. It gives back the steps with *rest*, which is none where
/// the case is refuted: what [`crate::lower::steps()`] takes.
pub fn beneath<S: Sem>(
    s: &mut S,
    f: &Function<S::T>,
    outcome: Outcome<S::T>,
    at: At<S>,
    label: &Label<S::T>,
    alive: Vec<Alive<S::T>>,
    unserved: Unserved,
    absurd: bool,
) -> Made<S, (Vec<Step<S::T>>, Option<Tm<S>>)> {
    match (outcome, alive.iter().find(|a| !a.is_a_copy())) {
        (Outcome::Yes { state, .. }, _) if alive.is_empty() => {
            Err(super::missing(s, f, &state, at, absurd).into())
        }
        (Outcome::Yes { state, steps }, _) => {
            let rest = node(s, f, *state, alive, unserved)?;
            Ok((steps, Some(rest)))
        }
        (Outcome::Refuted { steps }, None) => Ok((steps, None)),
        (Outcome::Refuted { steps }, Some(first)) => {
            let clause = clause_at(f, first.clause);
            let carrying = Asked::new(Rule::Refute, Premise::Carrying);
            let case = label.asked(label.settled(s), s, carrying, &[], clause.at)?;
            let why = Why::Unreachable {
                clause,
                case: Box::new(case),
                refuted_by: refuting(&steps).map(Box::new),
                step: Some(Asked::new(Rule::Refute, Premise::Guard)),
                dropped_by: Vec::new(),
            };
            Err(label.refused(s, why, clause.at).into())
        }
    }
}

/// The equation that the last step refuted.
fn refuting<T: crate::sem::Types>(steps: &[Step<T>]) -> Option<Equation<T>> {
    match steps.last()? {
        Step::Conflict(step) => Some(step.parts().q.equation.clone()),
        Step::Cycle(step) => Some(step.parts().q.equation.clone()),
        _ => None,
    }
}
