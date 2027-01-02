// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Functions declared together (11.9).
//!
//! The data type's parameters that the members bind as arguments are bound once for the block; each member
//! generalizes ALL its other arguments. So the methods, or the step, name nothing of any member's own
//! telescope, every member's term can carry them, and a sibling's call wants nothing of the sibling's
//! telescope but its shape.

use std::collections::{BTreeSet, HashMap, hash_map};
use std::convert::Infallible;
use std::rc::Rc;

use super::descent::{self, InClause, Reads};
use super::{AtData, at_data, reach};
use crate::deriv::{NodeAt, Split};
use crate::judge::{Head, LivesBefore};
use crate::sem::{
    Ask, Asked, Bound, Client, Declared, ElimHead, Hint, Lv, Open, Premise, Rule, SegEntry, Sem,
    Sort, Subject, Tele, TeleOf, Tm, TypeHead, Typed, Types, V, Var,
};
use crate::split::{self, Case};
use crate::state::{
    Cube, CubeOrigin, Down, Entry, Label, Member, Present, Standing, State, Variable,
};
use crate::stop::{Asking, finish};
use crate::text::{
    Call, CallId, Clause, Form, Function, FunctionId, Pat, PatPlace, Pool, Unserved,
};
use crate::tree::{self, Alive};
use crate::why::{
    Across, Bar, Barred, CallAt, Column, Descent, Ended, Made, MutualWhy, Pulls, Why,
};
use crate::{depend, faces, judge, lower};

/// The functions of a `mutual` block, compiled together: one term for each, in the block's order.
/// [`crate::tree::compile_block`] calls it. One function alone goes by 11.3.
///
/// The block is cut into the connected components of its calls read undirectionally (11.9): each
/// component is compiled on its own, and only a part that is a true cycle of calls meets the
/// block's conditions. A call connects its two members whichever way it runs, so no call ever
/// crosses between the components. A block no cut parts goes whole, as before — one component
/// ([`the_parts_of_the_calls`]).
pub fn together<S: Sem>(s: &mut S, block: &[Function<S::T>]) -> Made<S, Vec<Tm<S>>> {
    let first = match block {
        [] => return Ok(Vec::new()),
        [alone] => return Ok(vec![tree::compile(s, alone)?]),
        [first, ..] => first,
    };
    for f in block {
        tree::held_to_the_grammar(s, Form::Clauses, f)?;
    }
    let made = match the_parts_of_the_calls(block) {
        None => with_every_root(s, block, Vec::new()),
        Some(parts) => each_part_on_its_own(s, block, &parts),
    };
    made.map_err(|ended| match ended {
        // A stop that no rule beneath has settled is settled here, with the root for its rule (19.7).
        Ended::Stopped(stop) => {
            let asking = Asking::of(Asked::new(Rule::Root, Premise::Guard), Vec::new());
            finish(s, stop, asking, Label::empty(Form::Clauses), first.at).into()
        }
        refusal @ Ended::Refused(_) => refusal,
    })
}

/// The block's members cut into the connected components of its calls read undirectionally, each
/// component the positions of its members in the block. `None` when there is one component and the
/// block goes whole. A call connects its caller and its callee whichever way the call runs, so no
/// call can cross between the components: each part holds every call of its members.
fn the_parts_of_the_calls<T: Types>(block: &[Function<T>]) -> Option<Vec<Vec<usize>>> {
    let parts = the_connected_components(block);
    (parts.len() > 1).then_some(parts)
}

/// The connected components of the block's call graph read undirectionally: each component is
/// reached from its first member through the calls of its members, whichever way they run, so a
/// call can never cross between the components. Each component is its members' positions, in
/// order. A member that calls itself joins no one by it alone.
fn the_connected_components<T: Types>(block: &[Function<T>]) -> Vec<Vec<usize>> {
    let n = block.len();
    // The graph read undirectionally: each call joins its caller and its callee, so each of them
    // lists the other.
    let mut joins: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, f) in block.iter().enumerate() {
        for c in f.clauses.iter() {
            for call in c.calls.iter() {
                let j = call.of.0 as usize;
                if j < n {
                    joins[i].push(j);
                    joins[j].push(i);
                }
            }
        }
    }
    let mut seen = vec![false; n];
    let mut parts: Vec<Vec<usize>> = Vec::new();
    for root in 0..n {
        if seen[root] {
            continue;
        }
        // Breadth-first from the root, over each reached member's joins.
        seen[root] = true;
        let mut part = vec![root];
        let mut queue = vec![root];
        while let Some(v) = queue.pop() {
            for &w in joins[v].iter() {
                if !seen[w] {
                    seen[w] = true;
                    part.push(w);
                    queue.push(w);
                }
            }
        }
        part.sort_unstable();
        parts.push(part);
    }
    parts
}

/// Each part of a cut block on its own: one term for every member, at its place in the block.
fn each_part_on_its_own<S: Sem>(
    s: &mut S,
    block: &[Function<S::T>],
    parts: &[Vec<usize>],
) -> Made<S, Vec<Tm<S>>> {
    let mut terms: Vec<Option<Tm<S>>> = vec![None; block.len()];
    for part in parts {
        let made = s.scope(|s| one_part(s, block, part))?;
        for (k, tm) in part.iter().zip(made) {
            terms[*k] = Some(tm);
        }
    }
    Ok(terms
        .into_iter()
        .map(|tm| tm.expect("every member of a cut block is compiled"))
        .collect())
}

/// One part of a cut block: a lone function goes by 11.3 and keeps its own number; a true cycle of
/// two or more is renumbered within itself, compiled together, and its terms put back at the
/// block's places. A call of a part runs to a member of the same part — the components are the
/// connected components of the calls read undirectionally — so every call of the part's text is
/// kept and renumbered within the part.
fn one_part<S: Sem>(s: &mut S, block: &[Function<S::T>], part: &[usize]) -> Made<S, Vec<Tm<S>>> {
    let [k] = part else {
        // A true cycle: renumber it within itself, that the parts' indexing of a call's callee holds.
        let place: HashMap<FunctionId, usize> = part
            .iter()
            .enumerate()
            .map(|(j, &k)| (block[k].id, j))
            .collect();
        let own = |call: &Call<S::T>| place.get(&call.of).copied();
        let members: Vec<Function<S::T>> = part
            .iter()
            .enumerate()
            .map(|(j, &k)| {
                let f = &block[k];
                Function {
                    id: FunctionId(j as u32),
                    at: f.at,
                    ty: f.ty,
                    binders: f.binders.clone(),
                    explicit: f.explicit,
                    clauses: f
                        .clauses
                        .iter()
                        .map(|c| Clause {
                            calls: c
                                .calls
                                .iter()
                                .filter_map(|call| {
                                    let j = own(call)?;
                                    Some(Call {
                                        of: FunctionId(j as u32),
                                        ..call.clone()
                                    })
                                })
                                .collect(),
                            ..c.clone()
                        })
                        .collect(),
                }
            })
            .collect();
        let made = together(s, &members).map_err(|ended| match ended {
            Ended::Stopped(stop) => Ended::Stopped(stop),
            Ended::Refused(failed) => {
                // The refusal names members by their place in the part; tell it by their place in
                // the block, which is what the error tells read through `judge.members`.
                let back: Vec<FunctionId> = part.iter().map(|&k| block[k].id).collect();
                Ended::Refused(failed.remap_members(&back))
            }
        })?;
        return Ok(made);
    };
    // A lone function: 11.3. It keeps its own number, and the calls to other parts are dropped.
    let f = &block[*k];
    let alone = Function {
        id: f.id,
        at: f.at,
        ty: f.ty,
        binders: f.binders.clone(),
        explicit: f.explicit,
        clauses: f
            .clauses
            .iter()
            .map(|c| Clause {
                calls: c
                    .calls
                    .iter()
                    .filter(|call| call.of == f.id)
                    .cloned()
                    .collect(),
                ..c.clone()
            })
            .collect(),
    };
    Ok(vec![tree::compile(s, &alone)?])
}

/// A member at its root (3.8).
struct Root<'f, T: Types> {
    f: &'f Function<T>,
    st: State<T>,
    /// Δᵢ as 3.8 made it: what the member's term binds.
    telescope: Vec<Entry<T>>,
    alive: Vec<Alive<T>>,
}

/// Every member's root is made, each in a scope within the last one's: the motives are wanted before any
/// case is compiled, and each is stated over its own member's binders. To a member's term the other members'
/// binders are a dead surplus of the context: it names none of them.
fn with_every_root<'f, S: Sem>(
    s: &mut S,
    block: &'f [Function<S::T>],
    mut roots: Vec<Root<'f, S::T>>,
) -> Made<S, Vec<Tm<S>>> {
    // The recursion goes as deep as the block has members.
    s.probe_stack();
    let Some(f) = block.get(roots.len()) else {
        return at_the_roots(s, roots);
    };
    s.scope(|s| {
        let st = State::initial(s, Form::Clauses, f)?;
        roots.push(Root {
            f,
            telescope: st.delta.clone(),
            alive: tree::at_the_root(&st, f),
            st,
        });
        with_every_root(s, block, roots)
    })
}

/// The rule and premise under which the text and the declarations are read (11.9.1, 11.9.2).
const TEXT: Asked = Asked {
    rule: Rule::Search,
    premise: Premise::Declared,
};

/// A column that may be a member's recursion variable (11.9.2, 1).
struct Eligible<T: Types> {
    /// Its position in Δᵢ.
    position: usize,
    place: PatPlace<T>,
    data: AtData<T>,
    /// It is the first at which every clause writes a constructor.
    splits: bool,
}

/// A column at which some clause of a member writes a constructor, and which 11.9.2, 1 leaves out. It is kept for the refusal's
/// sake alone (11.9.2, 3).
struct LeftOut<T: Types> {
    /// Its position in Δᵢ.
    position: usize,
    place: PatPlace<T>,
    /// X's declaration, where the type was asked and is a data type.
    declared: Option<Rc<Declared<T>>>,
    /// What bars it, whatever the calls do. None: a call in the member's own clauses cannot descend from it, and its type was
    /// not asked.
    bar: Option<Bar>,
}

/// 11.9.2, 1: first the leftmost column at which every clause of fᵢ writes a constructor and whose type
/// has a head form at a data type; then, in Δᵢ's order, each other column at which some clause writes a
/// constructor, whose type has such a head form, and whose X has a `Below`. Any other is passed over, as in
/// 11.3, 3. A column of tuples is passed over too, and is opened beneath the node.
///
/// The text is read before the type is asked: a column from which some call in fᵢ's clauses descends at no X (and,
/// a call of fᵢ itself, does not repeat) can be in no tuple (11.9.2, 2), and its type is not asked.
///
/// Where the type is a data type, the patterns at the column are held to its declaration at once ([`held_to_its_type`]).
///
/// With them: the other columns at which some clause writes a constructor, each with why it is left out.
fn eligible<S: Sem>(
    s: &mut S,
    root: &Root<'_, S::T>,
) -> Made<S, (Vec<Eligible<S::T>>, Vec<LeftOut<S::T>>)> {
    let (f, st) = (root.f, &root.st);
    let (mut first, mut others, mut left) = (None, Vec::new(), Vec::new());
    for (position, entry) in st.delta.iter().enumerate() {
        let Some((y, place)) = entry
            .as_variable()
            .and_then(|y| Some((y, y.place.clone()?)))
        else {
            continue;
        };
        let mut writing = 0;
        for clause in &f.clauses {
            let pattern = descent::pattern_at(s, f, clause, &place, clause.at);
            if let Some(descent::Written::Pat(p)) = st.asked(pattern, s, TEXT, &[], clause.at)?
                && descent::is_a_constructors(p)
            {
                writing += 1;
            }
        }
        if writing == 0 {
            continue;
        }
        let mut leave_out = |place, declared, bar| {
            left.push(LeftOut {
                position,
                place,
                declared,
                bar,
            })
        };
        if !every_call_may_descend_from(s, root, &place)? {
            leave_out(place, None, None);
            continue;
        }
        let Some(data) = at_data(s, st, y, f.at)? else {
            leave_out(place, None, Some(Bar::NoDataType));
            continue;
        };
        held_to_its_type(s, root, y, data.sort, &data.declared)?;
        let in_every_clause = writing == f.clauses.len();
        match data.declared.below {
            Open::ClosedByShape(closed_by) if first.is_some() || !in_every_clause => {
                let bar = Bar::NoBelow {
                    closed_by,
                    in_every_clause,
                };
                leave_out(place, Some(data.declared), Some(bar));
            }
            Open::Open | Open::ClosedByShape(_) => {
                let splits = first.is_none() && in_every_clause;
                let column = Eligible {
                    position,
                    place,
                    data,
                    splits,
                };
                match splits {
                    true => first = Some(column),
                    false => others.push(column),
                }
            }
        }
    }
    Ok((first.into_iter().chain(others).collect(), left))
}

/// 4.6 and 18.7 at the column `y`, whose type is the data type `sort`. A lone function's column is held to them where 4.5 takes it. A block
/// chooses its columns itself, and in the form `ind` it splits them itself (11.9.6).
fn held_to_its_type<S: Sem>(
    s: &mut S,
    root: &Root<'_, S::T>,
    y: &Variable<S::T>,
    sort: Sort<S>,
    declared: &Declared<S::T>,
) -> Made<S, ()> {
    let (f, st, y) = (root.f, &root.st, y.bound);
    let slot = (st.label.slot_of(y.var)).expect("at a root each column is its own variable");
    // (a tuple there is refused beneath the node, as a lone function's is)
    for one in (root.alive.iter()).filter(|one| one.open_at(slot).all(tree::is_con)) {
        let one = std::slice::from_ref(one);
        tree::held_to_the_declaration(s, f, st, slot, sort, y.ty, declared, one)?;
    }
    Ok(())
}

/// By the text and the declarations alone: whether each call in fᵢ's clauses descends from `place`, to some column of
/// its callee's, at the data type of some candidate of the pattern there; or, a call of fᵢ itself, repeats at it.
fn every_call_may_descend_from<S: Sem>(
    s: &mut S,
    root: &Root<'_, S::T>,
    place: &PatPlace<S::T>,
) -> Made<S, bool> {
    let (f, st) = (root.f, &root.st);
    for c in descent::all_calls(f) {
        let at = c.call.at;
        let to: Vec<Reads<'_, S::T>> = if c.call.of == f.id {
            vec![st.asked(descent::reads(s, f, c, place), s, TEXT, &[], at)?]
        } else {
            let mut across = Vec::new();
            for column in 0..c.call.args.len() {
                let reads = descent::reads_across(s, f, c, place, column);
                across.push(st.asked(reads, s, TEXT, &[], at)?);
            }
            across
        };
        let mut may = false;
        for reads in to {
            may |= match reads {
                Reads::Repeats => true,
                Reads::Neither => false,
                Reads::Other { r, p } => {
                    let part = descent::a_part_by_some_candidate(s, r, p, at);
                    st.asked(part, s, TEXT, &[], at)?
                }
            };
        }
        if !may {
            return Ok(false);
        }
    }
    Ok(true)
}

/// What a call of the block does with respect to a pair of recursion variables (11.9.1).
enum Does<T: Types> {
    /// It descends from yᵢ to yₖ: by these steps, the part applied to so many arguments.
    Descends(Vec<Down<T>>, usize),
    /// A member's call of itself repeats at yᵢ.
    Repeats,
    Neither,
}

/// A call of fₖ in a clause of fᵢ, held to yᵢ and yₖ. With k = i it is 11.2's "descends" and "repeats".
fn does<S: Sem>(
    s: &mut S,
    caller: &Root<'_, S::T>,
    c: InClause<'_, S::T>,
    from: &Eligible<S::T>,
    to: &Eligible<S::T>,
    own: bool,
) -> Made<S, Does<S::T>> {
    let (st, at) = (&caller.st, c.call.at);
    let reads = if own {
        descent::reads(s, caller.f, c, &from.place)
    } else {
        descent::reads_across(s, caller.f, c, &from.place, to.place.column)
    };
    Ok(match st.asked(reads, s, TEXT, &[], at)? {
        Reads::Repeats => Does::Repeats,
        Reads::Neither => Does::Neither,
        Reads::Other { r, p } => {
            let part = descent::proper_part(s, &from.data.declared, r, p, at);
            match st.asked(part, s, TEXT, &[], at)? {
                Some((steps, applied)) => Does::Descends(steps, applied),
                None => Does::Neither,
            }
        }
    })
}

/// The first choice of one number below `sizes[m]` for each member m, lexically, member 1 slowest, no beginning of which has a
/// clash. A beginning is asked once the shorter ones have none, so `clash` has its last number to judge: it gives the earlier
/// member whose number rules the last one out, or the last itself if it fails alone. It is told whether the search has gone back
/// yet: from then on the text's size does not bound the search, and `clash` is to count its steps.
fn first_choice<E>(
    sizes: &[usize],
    mut clash: impl FnMut(&[usize], bool) -> Result<Option<usize>, E>,
) -> Result<Option<Vec<usize>>, E> {
    // A member with nothing to choose from: there is no choice, and nothing is asked.
    if sizes.contains(&0) {
        return Ok(None);
    }
    let mut chosen: Vec<usize> = Vec::new();
    // For each member: the earlier ones whose present numbers have ruled out a number of its own.
    let mut blamed = vec![BTreeSet::new(); sizes.len()];
    // The number to try next for the member after those chosen.
    let mut next = 0;
    let mut gone_back = false;
    while chosen.len() < sizes.len() {
        let member = chosen.len();
        if next < sizes[member] {
            chosen.push(next);
            match clash(&chosen, gone_back)? {
                None => next = 0,
                Some(with) => {
                    blamed[member].extend((with < member).then_some(with));
                    chosen.pop();
                    next += 1;
                }
            }
            continue;
        }
        // This member's numbers have run out, and will again until one of those that it blames has another. So back to the last
        // of them, which takes over the blame on the others.
        let mut others = std::mem::take(&mut blamed[member]);
        let Some(back) = others.pop_last() else {
            return Ok(None);
        };
        blamed[back].append(&mut others);
        blamed[back + 1..member].fill(BTreeSet::new());
        next = chosen[back] + 1;
        chosen.truncate(back);
        gone_back = true;
    }
    Ok(Some(chosen))
}

/// 11.9.2, 2: the first tuple, lexically in the members' orders of columns, member 1 slowest, under which each call of a sibling
/// descends and a member's own descends or repeats. It reads text, declarations, and head forms that hold; no "no" of a
/// judgment moves it on.
fn first_tuple<S: Sem>(
    s: &mut S,
    roots: &[Root<'_, S::T>],
    columns: &[Vec<Eligible<S::T>>],
) -> Made<S, Option<Vec<usize>>> {
    // (each call, with its caller, at the later of its two members)
    let mut calls = vec![Vec::new(); roots.len()];
    for (i, root) in roots.iter().enumerate() {
        for c in descent::all_calls(root.f) {
            calls[i.max(c.call.of.0 as usize)].push((i, c));
        }
    }
    let sizes: Vec<usize> = columns.iter().map(Vec::len).collect();
    let mut served = HashMap::new();
    first_choice(&sizes, |chosen, gone_back| {
        let calls = &calls[chosen.len() - 1];
        if gone_back {
            s.takes_steps(1 + calls.len());
        }
        for &(i, c) in calls {
            let k = c.call.of.0 as usize;
            let asked = (c.call.id, chosen[i], chosen[k]);
            if let hash_map::Entry::Vacant(answer) = served.entry(asked) {
                let (from, to) = (&columns[i][chosen[i]], &columns[k][chosen[k]]);
                answer.insert(match does(s, &roots[i], c, from, to, i == k)? {
                    Does::Descends(..) => true,
                    Does::Repeats => i == k,
                    Does::Neither => false,
                });
            }
            if !served[&asked] {
                return Ok(Some(i.min(k)));
            }
        }
        Ok(None)
    })
}

/// A column at which some clause of a member writes a constructor, as 11.9.2, 3's refusal reads it: an eligible one, or one
/// that was left out.
struct Candidate<'a, T: Types> {
    place: &'a PatPlace<T>,
    /// X's declaration, where it is in hand: "a proper part" is read at X there, and else at the data type of some candidate of
    /// the pattern's name.
    declared: Option<&'a Rc<Declared<T>>>,
    /// What bars it, whatever the calls do. None: it is **free**. (A column whose type was not asked is free. So there are no
    /// fewer choices of free columns than there are tuples, and what no such choice serves, no tuple serves.)
    bar: Option<Bar>,
}

/// A member's candidates, in Δᵢ's order.
fn candidates<'a, T: Types>(
    eligible: &'a [Eligible<T>],
    left: &'a [LeftOut<T>],
) -> Vec<Candidate<'a, T>> {
    let eligible = eligible.iter().map(|column| Candidate {
        place: &column.place,
        declared: Some(&column.data.declared),
        bar: None,
    });
    let left = left.iter().map(|column| Candidate {
        place: &column.place,
        declared: column.declared.as_ref(),
        bar: column.bar,
    });
    let mut all: Vec<Candidate<'a, T>> = eligible.chain(left).collect();
    all.sort_by_key(|column| column.place.column);
    all
}

/// A call of the block, with what it does at each candidate of its caller's (11.9.1).
struct Read<'f, T: Types> {
    /// The member in whose clause it stands, by its number in the block.
    caller: usize,
    c: InClause<'f, T>,
    /// It descends from this candidate of the caller's, by its number among them, to this column of the callee's.
    descends: Vec<(usize, usize)>,
    /// A member's call of itself repeats at these candidates.
    repeats: Vec<usize>,
}

impl<'f, T: Types> Read<'f, T> {
    fn callee(&self) -> usize {
        self.c.call.of.0 as usize
    }

    /// By the text and the declarations, as [`does`] and [`every_call_may_descend_from`] read them.
    fn of<S: Sem<T = T>>(
        s: &mut S,
        root: &Root<'_, T>,
        candidates: &[Candidate<'_, T>],
        caller: usize,
        c: InClause<'f, T>,
    ) -> Made<S, Read<'f, T>> {
        let (f, st, at) = (root.f, &root.st, c.call.at);
        let own = c.call.of == f.id;
        let (mut descends, mut repeats) = (Vec::new(), Vec::new());
        for (n, from) in candidates.iter().enumerate() {
            let columns = match own {
                true => from.place.column..from.place.column + 1,
                false => 0..c.call.args.len(),
            };
            for to in columns {
                let reads = match own {
                    true => descent::reads(s, f, c, from.place),
                    false => descent::reads_across(s, f, c, from.place, to),
                };
                let (r, p) = match st.asked(reads, s, TEXT, &[], at)? {
                    Reads::Repeats => {
                        repeats.push(n);
                        continue;
                    }
                    Reads::Neither => continue,
                    Reads::Other { r, p } => (r, p),
                };
                let part = match from.declared {
                    Some(x) => descent::proper_part(s, x, r, p, at).map(|part| part.is_some()),
                    None => descent::a_part_by_some_candidate(s, r, p, at),
                };
                if st.asked(part, s, TEXT, &[], at)? {
                    descends.push((n, to));
                }
            }
        }
        Ok(Read {
            caller,
            c,
            descends,
            repeats,
        })
    }

    /// 11.9.2, 2, of this call, under a choice of one candidate for each of the first members. While its caller or its callee has
    /// none yet: whether some candidate there could still serve it, so that a choice that cannot is given up at once.
    fn may_be_served(&self, candidates: &[Vec<Candidate<'_, T>>], chosen: &[usize]) -> bool {
        let from = chosen.get(self.caller);
        let to = chosen.get(self.callee());
        let to = to.map(|&to| candidates[self.callee()][to].place.column);
        let is_from = |n: &usize| from.is_none_or(|from| from == n);
        let descends =
            |(n, column): &(usize, usize)| is_from(n) && to.is_none_or(|to| to == *column);
        self.descends.iter().any(descends) || self.repeats.iter().any(is_from)
    }

    /// The call as [`Why::NoChoiceServes`] tells it.
    fn told(&self, roots: &[Root<'_, T>], candidates: &[Vec<Candidate<'_, T>>]) -> Pulls<T> {
        let bar_of_the_callees = |column: usize| {
            let candidate = (candidates[self.callee()].iter()).find(|c| c.place.column == column);
            candidate.map_or(Some(Bar::NoConstructor), |c| c.bar)
        };
        let across = |&(from, to): &(usize, usize)| {
            let from = &candidates[self.caller][from];
            Across {
                from: from.place.clone(),
                from_barred: from.bar,
                to: to as u32,
                to_barred: bar_of_the_callees(to),
            }
        };
        Pulls {
            call: CallAt::of(self.c.call),
            caller: roots[self.caller].f.id,
            descends: self.descends.iter().map(across).collect(),
        }
    }
}

/// Whether some choice of one free candidate for each member serves all of `calls`.
fn some_choice_serves<S: Sem>(
    s: &mut S,
    candidates: &[Vec<Candidate<'_, S::T>>],
    calls: &[&Read<'_, S::T>],
) -> bool {
    // (asked once for each call, of what is kept and of what is left: the steps go by the square of the calls)
    s.takes_steps(4 * (candidates.len() + calls.len()));
    // (each call at both of its members)
    let mut at = vec![Vec::new(); candidates.len()];
    for call in calls {
        at[call.caller].push(call);
        at[call.callee()].push(call);
    }
    let sizes: Vec<usize> = candidates.iter().map(Vec::len).collect();
    let Ok(choice) = first_choice::<Infallible>(&sizes, |chosen, gone_back| {
        let last = chosen.len() - 1;
        if gone_back {
            s.takes_steps(1 + at[last].len());
        }
        if candidates[last][chosen[last]].bar.is_some() {
            return Ok(Some(last));
        }
        let unserved = (at[last].iter()).find(|call| !call.may_be_served(candidates, chosen));
        Ok(unserved.map(|call| call.caller.min(call.callee())))
    });
    choice.is_some()
}

/// A smallest set of the block's calls that no choice serves: no choice serves them all, and some choice serves them without any
/// one of them. It is the first call in the text that none serves alone. Where each call is served alone, it is what is left
/// when, from the text's end, each call is dropped without which the rest is still served by none.
fn a_smallest_set_that_none_serves<'r, 'f, S: Sem>(
    s: &mut S,
    candidates: &[Vec<Candidate<'_, S::T>>],
    calls: &'r [Read<'f, S::T>],
) -> Vec<&'r Read<'f, S::T>> {
    let mut alone = calls.iter();
    if let Some(call) = alone.find(|call| !some_choice_serves(s, candidates, &[call])) {
        return vec![call];
    }
    let mut kept: Vec<&Read<'f, S::T>> = calls.iter().collect();
    for n in (0..kept.len()).rev() {
        let mut without = kept.clone();
        without.remove(n);
        if !some_choice_serves(s, candidates, &without) {
            kept = without;
        }
    }
    kept
}

/// 11.9.2, 3's refusal. It tells the reason that holds, and stands where that reason is. It reads the text, the declarations, and what
/// [`eligible`] found: no type is asked that 11.9.2, 1 has not asked.
/// - A member with no free candidate has no recursion variable, whatever the calls do: [`Why::NoRecursionVariable`], at the
///   first such member.
/// - Else no choice of free candidates serves all the calls: a column that a call of its own member's cannot descend from is in
///   no such choice, and a choice of eligible columns is a tuple. So there is a smallest set of calls that none serves. One call
///   that descends nowhere: [`Why::NotStructural`]. Any other set: [`Why::NoChoiceServes`]. Both stand at the set's first call.
fn no_tuple<S: Sem>(
    s: &mut S,
    roots: &[Root<'_, S::T>],
    columns: &[Vec<Eligible<S::T>>],
    left: &[Vec<LeftOut<S::T>>],
) -> Made<S, Ended<S::T, S::Here>> {
    let candidates: Vec<Vec<Candidate<'_, S::T>>> = (columns.iter().zip(left))
        .map(|(eligible, left)| candidates(eligible, left))
        .collect();
    let barred = |of: &Vec<Candidate<'_, S::T>>| of.iter().all(|column| column.bar.is_some());
    if let Some(i) = candidates.iter().position(barred) {
        let (root, member) = (&roots[i], roots[i].f.id);
        let others = || roots.iter().filter(|other| other.f.id != member);
        let why = Why::NoRecursionVariable {
            member,
            barred: (candidates[i].iter())
                .filter_map(|column| {
                    Some(Barred {
                        place: column.place.clone(),
                        bar: column.bar?,
                    })
                })
                .collect(),
            calls: descent::all_calls(root.f).any(|c| c.call.of != member),
            called: others().any(|other| descent::all_calls(other.f).any(|c| c.call.of == member)),
        };
        return Ok(root.st.refused(s, why, root.f.at).into());
    }
    let mut calls = Vec::new();
    for (caller, root) in roots.iter().enumerate() {
        for c in descent::all_calls(root.f) {
            calls.push(Read::of(s, root, &candidates[caller], caller, c)?);
        }
    }
    let set = a_smallest_set_that_none_serves(s, &candidates, &calls);
    let first = *set.first().expect("no choice serves all the calls");
    let why = match set[..] {
        [alone] if alone.descends.is_empty() => Why::NotStructural {
            call: CallAt::of(alone.c.call),
            columns: (candidates[alone.caller].iter().enumerate())
                .map(|(n, column)| Column {
                    place: column.place.clone(),
                    does: match alone.repeats.contains(&n) {
                        true => Descent::Repeats,
                        false => Descent::Neither,
                    },
                    barred_by: None,
                })
                .collect(),
            passed: Vec::new(),
            bound_by_a_local_elim: alone.c.call.args.iter().any(descent::names_a_local),
        },
        _ => Why::NoChoiceServes {
            calls: set
                .iter()
                .map(|call| call.told(roots, &candidates))
                .collect(),
        },
    };
    Ok(roots[first.caller]
        .st
        .refused(s, why, first.c.call.at)
        .into())
}

/// A member with its recursion variable.
struct Chosen<'f, T: Types> {
    root: Root<'f, T>,
    y: Eligible<T>,
    /// What the member's own term hands to the shared term, where the block has a parameter column (11.9.6).
    outer: Outer<T>,
}

/// What a member's own term is written over, where the block has a parameter column: the member's binders as 3.8 made
/// them. The shared term is compiled over p̄ and over new binders for all the rest (11.9.4).
struct Outer<T: Types> {
    /// The member's own parameter columns, in p̄'s order.
    columns: Vec<T::Var>,
    /// ēᵢ as it stood over the member's own binders.
    indices: Vec<Typed<T::V>>,
    /// The root's state as it stood before the columns were moved. None: the block has no column, and nothing moved.
    root: Option<State<T>>,
    /// Each entry that the move bound again: its new key, and the entry as it stood.
    stood: Vec<(T::Var, Entry<T>)>,
}

impl<T: Types> Outer<T> {
    /// An entry of the member's state, as the member's own term names it.
    fn as_it_stood(&self, entry: &Entry<T>) -> Entry<T> {
        let stood = self.stood.iter().find(|(new, _)| *new == entry.key());
        stood.map_or_else(|| entry.clone(), |(_, old)| old.clone())
    }
}

/// A refusal of the whole block (11.9.3), told with the members and each yᵢ, at the first member's span.
fn refused_as_a_block<S: Sem>(
    s: &mut S,
    members: &[Chosen<'_, S::T>],
    which: MutualWhy<S::T>,
) -> Ended<S::T, S::Here> {
    refused_at_a_member(s, members, which, 0)
}

/// [`refused_as_a_block`], at the span of the member `stands_at`.
fn refused_at_a_member<S: Sem>(
    s: &mut S,
    members: &[Chosen<'_, S::T>],
    which: MutualWhy<S::T>,
    stands_at: usize,
) -> Ended<S::T, S::Here> {
    let why = Why::MutualBlock {
        members: members.iter().map(|m| m.root.f.id).collect(),
        variables: (members.iter())
            .map(|m| m.root.st.tell(&m.root.st.delta[m.y.position]))
            .collect(),
        which,
    };
    let member = &members[stands_at].root;
    member.st.refused(s, why, member.f.at).into()
}

/// How a parameter position is read in a member (11.9.3, 3).
enum Kind<T: Types> {
    /// (a) It lives before Δᵢ's first entry. With its WITNESS (17.3, 4), which names nothing of Δᵢ: the value as
    /// spelled may (`u : ⊤` lives before u), and the shared term stands outside every member's binders.
    Fixed(T::V),
    /// (b) It IS, up to η, this bare live variable of Δᵢ before yᵢ: a parameter column.
    Column(T::Var),
    /// (c) It is a term over parameter columns. With those that it adds, in the order in which they were found, each with the witness of its type; and
    /// with its own witness. The witnesses name columns alone.
    Over(Vec<(T::Var, T::V)>, T::V),
}

/// The witness of a yes (17.3, 4), which was said of p or of a type on which it hangs.
fn witness_in<S: Sem>(
    s: &mut S,
    root: &Root<'_, S::T>,
    yes: LivesBefore<S::T>,
    p: Typed<V<S>>,
) -> Made<S, V<S>> {
    let (st, span) = (&root.st, root.f.at);
    let witness = judge::witness(s, yes, Client::Parameters);
    let by = Asked::new(Rule::Search, Premise::Witness);
    match st.asked(witness, s, by, &[p], span)? {
        Ok(witnessed) => Ok(witnessed.witness()),
        Err(fault) => Err(st.refused(s, Why::Internal(fault), span).into()),
    }
}

/// 11.9.3, 3, in one member. `Err`: the position that is of no kind.
/// `columns`: the dimensions that the block shares.
fn kinds<S: Sem>(
    s: &mut S,
    m: &Chosen<'_, S::T>,
    mut columns: Vec<Var<S>>,
) -> Made<S, Result<Vec<Kind<S::T>>, u32>> {
    let (st, span) = (&m.root.st, m.root.f.at);
    let first = st.delta[0].key();
    let whole = judge::whole_from(st, first);
    let parameters = Asked::new(Rule::Search, Premise::Parameters);
    let witness_of = |s: &mut S, yes, p| witness_in(s, &m.root, yes, p);
    let mut kinds = Vec::new();
    for (position, p) in m.y.data.ps.iter().enumerate() {
        let of_no_kind = Ok(Err(position as u32));
        // (a)
        let fixed = judge::holds_before(s, *p, first, &whole);
        if let Some(yes) = st.asked(fixed, s, parameters, &[*p], span)? {
            kinds.push(Kind::Fixed(witness_of(s, yes, *p)?));
            continue;
        }
        let before_y = st.delta[..m.y.position].iter();
        let free: Vec<Var<S>> = (before_y.filter_map(|e| Some(e.as_variable()?.bound.var)))
            .filter(|x| !columns.contains(x))
            .collect();
        // (At a type with one element the value is not read, and adds no column.)
        let elements = judge::elements(s, p.ty);
        let mut found = Vec::new();
        if let Err(more_than_one) = st.asked(elements, s, parameters, &[*p], span)? {
            // (b)
            let head = judge::value_head(s, p.value, &more_than_one);
            let by = Asked::new(Rule::Search, Premise::ValueHead);
            if let Head::Variable(x) = st.asked(head, s, by, &[*p], span)?
                && free.contains(&x)
            {
                kinds.push(Kind::Column(x));
                columns.push(x);
                continue;
            }
            let hangs_on =
                depend::those_it_hangs_on(s, st, Subject::Value(*p), free.clone(), &columns);
            found = st.asked(hangs_on, s, parameters, &[*p], span)?;
        }
        // (c). Each new column's type names columns alone, those before it in Δᵢ; then so does the value.
        let mut types = Vec::new();
        for x in free.into_iter().filter(|x| found.contains(x)) {
            let ty = st.variable(x).expect("a live variable").bound.ty;
            let under = judge::all_but(st, &columns);
            let lives = judge::type_lives_before(s, ty, first, parameters, &under);
            let Ok(yes) = st.asked(lives, s, parameters, &[*p], span)? else {
                return of_no_kind;
            };
            types.push((x, witness_of(s, yes, *p)?));
            columns.push(x);
        }
        types.sort_by_key(|(x, _)| found.iter().position(|y| x == y));
        let under = judge::all_but(st, &columns);
        let lives = judge::holds_before(s, *p, first, &under);
        let Some(yes) = st.asked(lives, s, parameters, &[*p], span)? else {
            return of_no_kind;
        };
        kinds.push(Kind::Over(types, witness_of(s, yes, *p)?));
    }
    Ok(Ok(kinds))
}

/// 11.9.4: a member's parameter columns are moved to the front of its Δ, each under the block's one binder for
/// its position. They stay live, and each slot stays direct: the state is a lone function's, with p̄ for the
/// entries before its reach. **All the rest of Δᵢ is bound again,** each entry at its type over p̄ and the new binders
/// so far: an entry that is typed over a column would else keep a binder that was made at the old type, and the state
/// would be no telescope (3.9). The member's own term is written over the binders as they stood ([`Outer`]).
fn under_the_shared_binders<S: Sem>(
    s: &mut S,
    m: &mut Chosen<'_, S::T>,
    shared: &[SegEntry<S::T>],
) -> Made<S, ()> {
    let span = m.root.f.at;
    let y = m.root.st.delta[m.y.position].key();
    m.outer.root = Some(m.root.st.clone());
    m.root.st.leaves_before(y, &[]);
    m.root.st.label.reached = true;
    let (mut puts, mut front) = (Vec::new(), Vec::new());
    for (column, p) in m.outer.columns.iter().zip(shared) {
        let (var, value) = match p {
            SegEntry::Variable(p) => (p.var, p.value),
            SegEntry::Cube(dims) => dims[0],
        };
        let was = m.root.st.take_out_to(*column, var);
        front.push(match (was.expect("a column is live"), p) {
            (Entry::Variable(was), SegEntry::Variable(p)) => {
                Entry::Variable(Variable { bound: *p, ..was })
            }
            (Entry::Cube(was), SegEntry::Cube(dims)) => Entry::Cube(Cube {
                dims: dims.clone(),
                ..was
            }),
            _ => unreachable!("a binder is of its column's kind"),
        });
        puts.push((*column, value));
    }
    let rest: Vec<Var<S>> = m.root.st.delta.iter().map(Entry::key).collect();
    let by = Asked::new(Rule::Search, Premise::Carrying);
    let again = m.root.st.bind_again(s, puts, &[], &rest, by);
    let again = m.root.st.asked(again, s, by, &[], span)?;
    m.root.st.insert(0, front);
    let new_keys = again.new.iter().map(Entry::key);
    m.outer.stood = new_keys.zip(again.old).collect();
    let (y, _) = (m.outer.stood.iter())
        .find(|(_, old)| old.key() == y)
        .expect("yᵢ is no parameter column");
    let y = *y;
    m.y.position = m.root.st.position(y).expect("it was bound again just now");
    let variable = (m.root.st.variable(y)).expect("yᵢ is a variable").clone();
    m.y.data =
        at_data(s, &m.root.st, &variable, span)?.expect("a head form is kept by a substitution");
    Ok(())
}

/// The block with every member's root in scope: the recursion variables are chosen (11.9.2), the block's premises
/// are asked (11.9.3), the parameter columns are bound once (11.9.4), each member's node and motive are made (11.9.5),
/// and the terms are emitted (11.9.6).
fn at_the_roots<S: Sem>(s: &mut S, roots: Vec<Root<'_, S::T>>) -> Made<S, Vec<Tm<S>>> {
    let mut members = choose(s, roots)?;
    let (shared, columns) = premises_on_the_variables(s, &members)?;
    for (m, columns) in members
        .iter_mut()
        .zip(columns)
        .filter(|_| !shared.is_empty())
    {
        m.outer.columns = columns;
        under_the_shared_binders(s, m, &shared)?;
    }
    // 11.9.6: by `rec_below`, unless there is none, or every call goes one constructor down from what its member matches first: (i) at one data type, (ii) at the sorts of a `mutual` signature.
    let declared = &members[0].y.data.declared;
    let signature = declared.signature.clone();
    let by_hypotheses = declared.below != Open::Open
        || match declared.mutual() {
            true => members.iter().all(|m| m.y.splits) && every_call_is_one_deep(s, &members)?,
            false => one_deep_at_the_first_match(s, &members)?,
        };
    let form = match by_hypotheses {
        true => reach::Form::Ind,
        false => reach::Form::Rec,
    };
    let nodes = nodes_of(s, &members, form, shared.len())?;
    let made = at_their_nodes(s, members, nodes, form)?;
    match form {
        reach::Form::Rec => by_one_recursion(s, made, &signature, &shared),
        reach::Form::Ind => by_the_eliminators(s, made, &signature, &shared),
    }
}

/// 11.9.6 (i): whether a block at one data type can do without `rec_below`. The type has no index; every call descends one constructor deep; and yᵢ is what
/// each member matches first: every clause writes a constructor there, and a variable or a blank at each column before it.
/// It reads the text and the declarations alone.
fn one_deep_at_the_first_match<S: Sem>(s: &mut S, members: &[Chosen<'_, S::T>]) -> Made<S, bool> {
    for (i, m) in members.iter().enumerate() {
        let (f, st) = (m.root.f, &m.root.st);
        if !m.y.data.indices.is_empty() {
            return Ok(false);
        }
        let columns = st.delta[..m.y.position]
            .iter()
            .filter_map(|p| p.as_variable()?.place.clone());
        let columns: Vec<PatPlace<S::T>> = columns.collect();
        for clause in &f.clauses {
            let mut written = |place| {
                let pattern = descent::pattern_at(s, f, clause, place, clause.at);
                st.asked(pattern, s, TEXT, &[], clause.at)
            };
            if !matches!(written(&m.y.place)?, Some(descent::Written::Pat(p)) if descent::is_a_constructors(p))
            {
                return Ok(false);
            }
            for place in &columns {
                if let Some(descent::Written::Pat(p)) = written(place)?
                    && !matches!(p, Pat::Variable { .. } | Pat::Blank { .. })
                {
                    return Ok(false);
                }
            }
        }
        for c in descent::all_calls(f) {
            let k = c.call.of.0 as usize;
            match does(s, &m.root, c, &m.y, &members[k].y, i == k)? {
                Does::Descends(steps, _) if steps.len() == 1 => {}
                _ => return Ok(false),
            }
        }
    }
    Ok(true)
}

/// Whether no call descends more than one constructor deep.
fn every_call_is_one_deep<S: Sem>(s: &mut S, members: &[Chosen<'_, S::T>]) -> Made<S, bool> {
    for (i, m) in members.iter().enumerate() {
        for c in descent::all_calls(m.root.f) {
            let k = c.call.of.0 as usize;
            let does = does(s, &m.root, c, &m.y, &members[k].y, i == k)?;
            if matches!(does, Does::Descends(steps, _) if steps.len() > 1) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// 11.9.2: each member with its recursion variable.
fn choose<'f, S: Sem>(s: &mut S, roots: Vec<Root<'f, S::T>>) -> Made<S, Vec<Chosen<'f, S::T>>> {
    let (mut columns, mut left) = (Vec::new(), Vec::new());
    for root in &roots {
        let (eligible, left_out) = eligible(s, root)?;
        columns.push(eligible);
        left.push(left_out);
    }
    let Some(chosen) = first_tuple(s, &roots, &columns)? else {
        for (root, left) in roots.iter().zip(&left) {
            no_pattern_is_to_blame(s, root, left)?;
        }
        return Err(no_tuple(s, &roots, &columns, &left)?);
    };
    Ok((roots.into_iter().zip(columns).zip(chosen))
        .map(|((root, mut columns), nth)| {
            let y = columns.swap_remove(nth);
            Chosen {
                root,
                outer: Outer {
                    columns: Vec::new(),
                    indices: y.data.indices.clone(),
                    root: None,
                    stood: Vec::new(),
                },
                y,
            }
        })
        .collect())
}

/// Before 11.9.2, 3's refusal: a call may descend nowhere because a pattern writes another type's constructor. So the columns whose types
/// [`eligible`] has not asked are held to them now. Such a pattern refuses the block whatever the calls do.
fn no_pattern_is_to_blame<S: Sem>(
    s: &mut S,
    root: &Root<'_, S::T>,
    left: &[LeftOut<S::T>],
) -> Made<S, ()> {
    let (st, at) = (&root.st, root.f.at);
    for column in left.iter().filter(|column| column.bar.is_none()) {
        let y = (st.delta[column.position].as_variable()).expect("a column is a variable");
        let about = [y.bound.typed()];
        // (For the words of a refusal that is certain: nothing is split, opened or recursed on at this type.)
        let head = judge::type_head_or_none(s, y.bound.ty);
        let by = Asked::new(Rule::Search, Premise::TypeHead);
        if let (TypeHead::Data { sort, .. }, _) = st.asked(head, s, by, &about, at)? {
            let declared = s.declared(sort, at);
            let declared = st.asked(declared, s, TEXT, &about, at)?;
            held_to_its_type(s, root, y, sort, &declared)?;
        }
    }
    Ok(())
}

/// 11.9.3's premises 1 to 4, in that order. (5 speaks of the motives, and is asked when they are made:
/// [`at_their_nodes`].) It gives what the members share.
fn premises_on_the_variables<S: Sem>(
    s: &mut S,
    members: &[Chosen<'_, S::T>],
) -> Made<S, Shared<S::T>> {
    let block_at = members[0].root.f.at;
    let signature = &members[0].y.data.declared.signature;
    // 1: one data type, or sorts of one signature.
    // (told at the first member that recurses on another signature than the first member's)
    if let Some(differs) = (members.iter()).position(|m| m.y.data.declared.signature != *signature)
    {
        let which = MutualWhy::Signature;
        return Err(refused_at_a_member(s, members, which, differs));
    }
    // 2: the Xᵢ stand at one list of level arguments. (Its other half, that the members DECLARE one list of level
    // parameters, is a fact of their signatures' text, which this crate does not see: the elaborator holds it.)
    for m in &members[1..] {
        let same = one_list(s, &members[0].y.data.levels, &m.y.data.levels);
        let by = Asked::new(Rule::Search, Premise::Parameters);
        if !m.root.st.asked(same, s, by, &[], block_at)? {
            return Err(refused_as_a_block(s, members, MutualWhy::LevelArguments));
        }
    }
    // 3: each parameter position is read alike in every member.
    let read = parameters_read_alike(s, members)?;
    // 4: what else stays.
    for (m, columns) in members.iter().zip(&read.1) {
        let st = &m.root.st;
        let unshared = |&i: &usize| !columns.contains(&st.delta[i].key());
        let mut stays = (0..st.delta.len()).filter(|&i| st.standing(i) == Standing::Stays);
        if let Some(i) = stays.find(unshared) {
            let stays = st.tell(&st.delta[i]);
            return Err(refused_as_a_block(s, members, MutualWhy::Stays(stays)));
        }
    }
    Ok(read)
}

/// p̄, and for each member its parameter columns, in p̄'s order.
type Shared<T> = (Vec<SegEntry<T>>, Vec<Vec<<T as Types>::Var>>);

/// For each member the columns that stay, its dimensions or its variables, in Δᵢ's order. The lists are empty unless all have one length.
fn columns_that_stay<T: Types>(members: &[Chosen<'_, T>], dimensions: bool) -> Vec<Vec<T::Var>> {
    let of = |st: &State<T>| -> Vec<T::Var> {
        let stays = (0..st.delta.len()).filter(|&i| st.standing(i) == Standing::Stays);
        (stays.map(|i| &st.delta[i]))
            .filter(|entry| match entry {
                Entry::Variable(_) => !dimensions,
                Entry::Cube(c) => dimensions && matches!(c.origin, CubeOrigin::Argument),
            })
            .filter(|entry| !split::brought_in(entry))
            .map(Entry::key)
            .collect()
    };
    let all: Vec<Vec<T::Var>> = members.iter().map(|m| of(&m.root.st)).collect();
    match all.iter().all(|its| its.len() == all[0].len()) {
        true => all,
        false => vec![Vec::new(); members.len()],
    }
}

/// 11.9.3, 3, and 11.9.4's p̄: each parameter position is read alike in every member, each parameter column gets the block's one binder, and
/// over those binders the members' values convert.
fn parameters_read_alike<S: Sem>(s: &mut S, members: &[Chosen<'_, S::T>]) -> Made<S, Shared<S::T>> {
    let dimensions = columns_that_stay(members, true);
    let mut read = Vec::new();
    for (m, dimensions) in members.iter().zip(&dimensions) {
        match kinds(s, m, dimensions.clone())? {
            Ok(kinds) => read.push(kinds),
            Err(position) => {
                let cannot_be_shared = true;
                let which = MutualWhy::ParameterKinds {
                    position,
                    cannot_be_shared,
                };
                return Err(refused_as_a_block(s, members, which));
            }
        }
    }
    let (first, data) = (&members[0].root, &members[0].y.data);
    let (st, at) = (&first.st, first.f.at);
    let tele = Tele {
        of: TeleOf::Parameters {
            sort: data.sort,
            levels: data.levels.clone(),
        },
        len: data.ps.len(),
    };
    let carrying = Asked::new(Rule::Search, Premise::Carrying);
    let by = Asked::new(Rule::Search, Premise::Parameters);
    // For each member its columns so far, each with the block's binder for it; and ps so far, over those binders.
    let mut puts: Vec<Vec<(Var<S>, V<S>)>> = vec![Vec::new(); members.len()];
    let (mut shared, mut earlier) = (Vec::new(), Vec::new());
    for (k, i) in dimensions[0].iter().enumerate() {
        let dims = s.fresh_dims(&[Hint::Like(*i)]);
        for (puts, its) in puts.iter_mut().zip(&dimensions) {
            puts.push((its[k], dims[0].1));
        }
        shared.push(SegEntry::Cube(dims));
    }
    for position in 0..data.ps.len() {
        let here: Vec<&Kind<S::T>> = read.iter().map(|kinds| &kinds[position]).collect();
        let adds = |kind: &Kind<S::T>| match kind {
            Kind::Fixed(_) => Some(0),
            Kind::Column(_) => None,
            Kind::Over(new, _) => Some(new.len()),
        };
        let not_alike = |s: &mut S| {
            let (position, cannot_be_shared) = (position as u32, false);
            let which = MutualWhy::ParameterKinds {
                position,
                cannot_be_shared,
            };
            Err(refused_as_a_block(s, members, which))
        };
        if here.iter().any(|kind| adds(kind) != adds(here[0])) {
            return not_alike(s);
        }
        let declared = |s: &mut S| st.asked(s.tele_type(&tele, &earlier), s, carrying, &[], at);
        let new = match here[0] {
            // (b): the binder stands at X's declared type, and no type of the match is looked into.
            Kind::Column(column) => {
                let ty = declared(s)?;
                let p = Bound::fresh(s, ty, Hint::Like(*column));
                for (puts, kind) in puts.iter_mut().zip(&here) {
                    if let Kind::Column(column) = kind {
                        puts.push((*column, p.value));
                    }
                }
                earlier.push(p.value);
                shared.push(SegEntry::Variable(p));
                continue;
            }
            Kind::Fixed(_) => &[][..],
            Kind::Over(new, _) => new,
        };
        // (c): the members' new columns answer to each other in the order in which they were found, and are bound in Δ₀'s.
        let mut in_order: Vec<usize> = (0..new.len()).collect();
        in_order.sort_by_key(|k| st.position(new[*k].0));
        for k in in_order {
            let mut binder: Option<Bound<S::T>> = None;
            for (puts, kind) in puts.iter_mut().zip(&here) {
                let Kind::Over(new, _) = kind else {
                    unreachable!("each member adds as many columns here")
                };
                let rho = s.bind(puts);
                let ty = st.asked(s.under_type(new[k].1, &rho), s, carrying, &[], at)?;
                let p = *binder.get_or_insert_with(|| Bound::fresh(s, ty, Hint::Like(new[k].0)));
                let same = judge::types_convert(s, p.ty, ty);
                if st.asked(same, s, by, &[], at)?.is_err() {
                    return not_alike(s);
                }
                puts.push((new[k].0, p.value));
            }
            shared.extend(binder.map(SegEntry::Variable));
        }
        let mut values = Vec::new();
        for (puts, kind) in puts.iter().zip(&here) {
            values.push(match kind {
                Kind::Over(_, witness) => {
                    let rho = s.bind(puts);
                    st.asked(s.under(*witness, &rho), s, carrying, &[], at)?
                }
                Kind::Fixed(witness) => *witness,
                Kind::Column(_) => unreachable!("no member has a column here"),
            });
        }
        let ty = declared(s)?;
        for (value, m) in values.iter().zip(members).skip(1) {
            s.compares_with_a_copy(true);
            let same = judge::converts(s, values[0], *value, ty);
            s.compares_with_a_copy(false);
            if let Err(differs) = st.asked(same, s, by, &[], at)? {
                // (over the block's binders the two values cannot be shown)
                if here.iter().any(|kind| matches!(kind, Kind::Over(..))) {
                    return not_alike(s);
                }
                let which = MutualWhy::Parameters(differs, m.root.f.id);
                return Err(refused_as_a_block(s, members, which));
            }
        }
        earlier.push(values[0]);
    }
    // 4: a variable at a pretype is shared if its type names what is shared alone, and is the same in all the members.
    let mut at_pretypes = columns_that_stay(members, false);
    for (its, puts) in at_pretypes.iter_mut().zip(&puts) {
        its.retain(|x| puts.iter().all(|put| put.0 != *x));
    }
    'entries: for k in 0..at_pretypes.iter().map(Vec::len).min().unwrap_or(0) {
        let mut types = Vec::new();
        for ((m, its), puts) in members.iter().zip(&at_pretypes).zip(&puts) {
            let x = m.root.st.variable(its[k]).expect("a live variable").bound;
            let columns: Vec<Var<S>> = puts.iter().map(|put| put.0).collect();
            let under = judge::all_but(&m.root.st, &columns);
            let lives = judge::type_lives_before(s, x.ty, under.before(), by, &under);
            let Ok(yes) = st.asked(lives, s, by, &[], at)? else {
                break 'entries;
            };
            let (ty, rho) = (witness_in(s, &m.root, yes, x.typed())?, s.bind(puts));
            types.push(st.asked(s.under_type(ty, &rho), s, carrying, &[], at)?);
        }
        for ty in &types[1..] {
            let same = judge::types_convert(s, types[0], *ty);
            if st.asked(same, s, by, &[], at)?.is_err() {
                break 'entries;
            }
        }
        let p = Bound::fresh(s, types[0], Hint::Like(at_pretypes[0][k]));
        for (puts, its) in puts.iter_mut().zip(&at_pretypes) {
            puts.push((its[k], p.value));
        }
        shared.push(SegEntry::Variable(p));
    }
    let columns = |puts: Vec<(Var<S>, V<S>)>| puts.into_iter().map(|(x, _)| x).collect();
    Ok((shared, puts.into_iter().map(columns).collect()))
}

/// Each member's node, by 11.5 at a reach that is all that is left of Δ₁ᵢ after the `shared` parameter columns,
/// with the calls that it leaves in S (11.9.2, 4).
fn nodes_of<S: Sem>(
    s: &mut S,
    members: &[Chosen<'_, S::T>],
    form: reach::Form,
    shared: usize,
) -> Made<S, Vec<(NodeAt<S::T>, Vec<CallId>)>> {
    // Member i's index among the members at its sort, in declared order; where the sort has one member there is no tuple.
    let component = |i: usize| {
        let at_its_sort = |m: &&Chosen<'_, S::T>| m.y.data.sort == members[i].y.data.sort;
        (members.iter().filter(at_its_sort).count() > 1)
            .then(|| members[..i].iter().filter(at_its_sort).count())
    };
    let shapes: Rc<Vec<Member<S::T>>> = Rc::new(
        (members.iter().enumerate())
            .map(|(i, m)| {
                let st = &m.root.st;
                let reach = &st.delta[shared..m.y.position];
                let reach: Vec<Var<S>> = reach.iter().map(Entry::key).collect();
                Member {
                    sort: m.y.data.sort,
                    place: m.y.place.clone(),
                    // (a member's rows are read at another member's leaf, whose steps are nothing to them)
                    telescope: split::telescope(st, m.y.position, &reach)
                        .into_iter()
                        .map(|row| Present {
                            held: row.held.kept_as_it_stands(),
                            ..row
                        })
                        .collect(),
                    columns: st.columns_now(),
                    indices: m.y.data.indices.clone(),
                    goal: st.goal,
                    component: component(i),
                }
            })
            .collect(),
    );
    let mut nodes = Vec::new();
    for (i, m) in members.iter().enumerate() {
        let (mut served, mut left) = (Vec::new(), Vec::new());
        for c in descent::all_calls(m.root.f) {
            let k = c.call.of.0 as usize;
            let callee = members
                .get(k)
                .expect("a listed call is of a member of the block");
            match does(s, &m.root, c, &m.y, &callee.y, i == k)? {
                Does::Descends(steps, applied) => served.push((c, steps, applied)),
                Does::Repeats | Does::Neither => left.push(c),
            }
        }
        if let Some((c, steps, _)) = served.iter().find(|(_, steps, _)| steps.len() > 1)
            && let Open::ClosedByShape(closed_by) = m.y.data.declared.below
        {
            let why = Why::NoBelow {
                call: CallAt::of(c.call),
                pattern: c.clause.at,
                depth: steps.len() as u32,
                family: m.y.data.sort,
                closed_by,
            };
            return Err(m.root.st.refused(s, why, c.call.at).into());
        }
        let calls_left: Vec<_> = left.iter().map(|c| c.call.id).collect();
        let node = reach::Node {
            y: m.y.position,
            form,
            declared: &m.y.data.declared,
            ps: &m.y.data.ps,
            indices: &m.y.data.indices,
            served,
            left,
            beneath: Vec::new(),
            whole: Some(shared),
            at: m.root.f.at,
        };
        let mut node = reach::find(s, m.root.f, &m.root.st, &m.root.alive, node)?;
        node.block = Some(shapes.clone());
        nodes.push((node, calls_left));
    }
    Ok(nodes)
}

/// 11.9.5: each member at its node, with its motive; and 11.9.3, 5: the motives land in one `Type κ`.
fn at_their_nodes<'f, S: Sem>(
    s: &mut S,
    members: Vec<Chosen<'f, S::T>>,
    nodes: Vec<(NodeAt<S::T>, Vec<CallId>)>,
    form: reach::Form,
) -> Made<S, Vec<AtItsNode<'f, S::T>>> {
    let mut made: Vec<AtItsNode<'_, S::T>> = Vec::new();
    for (m, (node, left)) in members.into_iter().zip(nodes) {
        let Chosen { mut root, y, outer } = m;
        let variable = root.st.delta[y.position].key();
        let span = root.f.at;
        let split = match form {
            reach::Form::Ind => {
                split::premises(s, &mut root.st, variable, span, Some(node), Rule::Ind)?.0
            }
            reach::Form::Rec => super::premises(s, &mut root.st, variable, span, node)?,
        };
        let head = lower::motive(s, &split);
        let head = root.st.asked(head, s, super::EMISSION, &[], span)?;
        made.push(AtItsNode {
            root,
            sort: y.data.sort,
            split,
            declared: y.data.declared,
            head,
            left,
            outer,
        });
    }
    let first = &made[0];
    for m in &made[1..] {
        let same = one_list(s, &[first.head.motive_level], &[m.head.motive_level]);
        let by = Asked::new(Rule::Search, Premise::GoalSort);
        if !m.root.st.asked(same, s, by, &[], first.root.f.at)? {
            let why = Why::MutualBlock {
                members: made.iter().map(|m| m.root.f.id).collect(),
                variables: Vec::new(),
                which: MutualWhy::Universes {
                    differs: m.root.f.id,
                    first: first.root.f.id,
                },
            };
            return Err(m.root.st.refused(s, why, m.root.f.at).into());
        }
    }
    Ok(made)
}

/// 11.9.5: `P_X = λ ȳ y'. P₀ ȳ y' × … × P_{r−1} ȳ y'`, flat, in declared order; P₀ itself for one member.
fn motive_of_a_sort<S: Sem>(s: &mut S, here: &[&AtItsNode<'_, S::T>]) -> Made<S, Tm<S>> {
    let first = here[0];
    if here.len() == 1 {
        return Ok(first.head.motive.clone());
    }
    let (st, span) = (&first.root.st, first.root.f.at);
    s.scope(|s| {
        let made = lower::indices_and_scrutinee(s, &first.split);
        let (ys, scrutinee) =
            st.asked(made, s, Asked::new(Rule::Rec, Premise::Carrying), &[], span)?;
        let binders: Vec<Bound<S::T>> = ys.into_iter().chain([scrutinee]).collect();
        let mut parts = Vec::new();
        for m in here {
            let part = split::motive_at(s, &m.head.motive, &binders);
            parts.push(st.asked(part, s, super::EMISSION, &[], span)?);
        }
        let product = s.product(parts);
        Ok(lower::lam_all(s, binders.iter().map(|x| x.var), product))
    })
}

/// A member's case of its sort's constructor number `con`, with the methods already emitted.
fn case_of<'a, T: Types>(m: &'a AtItsNode<'_, T>, con: usize, earlier: &'a [T::Tm]) -> Case<'a, T> {
    Case {
        split: &m.split,
        head: &m.head,
        declared: &m.declared,
        con,
        earlier,
        rule: Rule::Ind,
        at: m.root.f.at,
    }
}

/// Each member's head gets its SORT's motive P_X, admitted once, and the other sorts' beside it.
fn with_the_motives_of_their_sorts<S: Sem>(
    s: &mut S,
    made: &mut [AtItsNode<'_, S::T>],
    signature: &[Sort<S>],
    shared: &[SegEntry<S::T>],
) -> Made<S, ()> {
    let mut motives: Vec<(Sort<S>, Tm<S>)> = Vec::new();
    for &sort in signature {
        let here: Vec<&AtItsNode<'_, S::T>> = made.iter().filter(|m| m.sort == sort).collect();
        if let Some(first) = here.first() {
            // P_X, which every method's type and every B names.
            let head = ElimHead {
                motive: motive_of_a_sort(s, &here)?,
                ..first.head.clone()
            };
            let (st, span) = (&first.root.st, first.root.f.at);
            let motive =
                split::motive_admitted_once(s, &st.label, &first.split, &head, shared, span)?;
            motives.push((sort, motive));
        }
    }
    for m in made {
        for (sort, motive) in &motives {
            if *sort == m.sort {
                m.head.motive = motive.clone();
            }
        }
        let others = motives.iter().filter(|(sort, _)| *sort != m.sort);
        m.head.siblings = others.cloned().collect();
    }
    Ok(())
}

/// Where no call goes deeper than one constructor (11.9.6): `B_X = elim_X {ℓ̄ κ} ps P̄ m̄`, and `fᵢ = λ Δᵢ. (B_{Xᵢ} ēᵢ yᵢ).j Σᵢ refl̄ Δ₂ᵢ`.
fn by_the_eliminators<S: Sem>(
    s: &mut S,
    mut made: Vec<AtItsNode<'_, S::T>>,
    signature: &[Sort<S>],
    shared: &[SegEntry<S::T>],
) -> Made<S, Vec<Tm<S>>> {
    with_the_motives_of_their_sorts(s, &mut made, signature, shared)?;

    // The cases, in the SIGNATURE's declared order across the members, each with the methods already emitted in
    // hand (9.4, 14.2): an earlier one may be a sibling's.
    let mut methods = Vec::new();
    for &sort in signature {
        let here: Vec<&AtItsNode<'_, S::T>> = made.iter().filter(|m| m.sort == sort).collect();
        let Some(first) = here.first() else {
            continue;
        };
        for con in 0..first.declared.cons.len() {
            let unserved_of = |m: &AtItsNode<'_, S::T>| {
                let own = m.left.clone();
                // As at any split at a type with a path constructor (11.3).
                let pools = (m.declared.path_constructors).then(|| Pool {
                    node: m.split.parts().node.0,
                    calls: own.clone(),
                });
                Unserved {
                    own,
                    pools: pools.into_iter().collect(),
                }
            };
            let mut at_work = *first;
            let method = if let [m] = here[..] {
                let (f, st) = (m.root.f, m.root.st.clone());
                let case = case_of(m, con, &methods);
                split::case(s, f, st, case, &m.root.alive, &unserved_of(m))
            } else {
                // λ Δc⁺. (rest₀ , …): Δc⁺ is bound once, and each member's part is compiled alone beneath it.
                s.scope(|s| -> Made<S, Tm<S>> {
                    let case = case_of(first, con, &methods);
                    let front = split::front(s, &first.root.st, &case, &first.root.alive)?;
                    let mut rests = Vec::new();
                    for (j, m) in here.iter().enumerate() {
                        at_work = m;
                        let (f, st) = (m.root.f, m.root.st.clone());
                        let (case, alive) = (case_of(m, con, &methods), &m.root.alive);
                        let unserved = unserved_of(m);
                        rests.push(split::case_beneath(
                            s,
                            f,
                            st,
                            case,
                            (&front, j),
                            alive,
                            &unserved,
                        )?);
                    }
                    let tuple = s.tuple_tm(rests);
                    Ok(split::over_the_front(s, &front, tuple))
                })
            };
            let method = match method {
                // Only to word the refusal, as at any split: it lists every clause that this member wants.
                Err(Ended::Refused(failed))
                    if failed.is_a_missing_case()
                        && !first.declared.path_constructors
                        && s.seeking() =>
                {
                    let unserved = unserved_of(at_work);
                    s.apart(|s| {
                        s.reading_no_body(|s| {
                            s.scope(|s| its_later_cases(s, at_work, con, &methods, &unserved));
                        });
                    });
                    return Err(failed.into());
                }
                method => method?,
            };
            // Every B_X names every method: each is admitted once, at the kernel's own type for it.
            let (st, span) = (&first.root.st, first.root.f.at);
            let ty = s.method_type(first.declared.cons[con].con, &first.head, &methods);
            let ty = st.asked(ty, s, super::EMISSION, &[], span)?;
            let ty = st.asked(s.quote(ty), s, super::EMISSION, &[], span)?;
            let method = split::admitted_once(s, &st.label, shared, method, ty, span)?;
            methods.push(split::at_its_binders(s, method, shared));
        }
    }

    // B_X, once for each sort that has a member: the elimination over ȳ , y'.
    let mut eliminations: Vec<(Sort<S>, (Tm<S>, Tm<S>))> = Vec::new();
    for m in &made {
        if eliminations.iter().any(|(sort, _)| *sort == m.sort) {
            continue;
        }
        let (st, span) = (&m.root.st, m.root.f.at);
        let ty = type_of_what_is_shared(s, m, &m.head.motive)?;
        // (applied to nothing, so that it is one value for all the calls at one p̄: 9.8a)
        let b = s.scope(|s| -> Ask<Tm<S>> {
            let at = s.eval(&ty)?;
            let e = Bound::fresh(s, at, Hint::Eliminator).var;
            let itself = s.var(e);
            Ok(s.let_eliminator(e, ty.clone(), &m.head, methods.clone(), itself))
        });
        let b = st.asked(b, s, super::EMISSION, &[], span)?;
        let b = split::admitted_once(s, &st.label, shared, b, ty.clone(), span)?;
        eliminations.push((m.sort, (b, ty)));
    }
    the_members_terms(s, &made, &eliminations, shared)
}

/// For a refusal's words alone: m's case of constructor number `failed` was refused as missing. Its cases after that one are compiled, and each
/// that is missing is noted ([`Sem::is_missing`]). For each method a variable of its type stands in: the data type has no path constructor, so no later type looks into it.
fn its_later_cases<S: Sem>(
    s: &mut S,
    m: &AtItsNode<'_, S::T>,
    failed: usize,
    earlier: &[Tm<S>],
    unserved: &Unserved,
) {
    let mut methods = earlier.to_vec();
    for con in failed..m.declared.cons.len() {
        if con > failed {
            let gone_through = s.scope(|s| {
                let (case, alive) = (case_of(m, con, &methods), &m.root.alive);
                let front = split::front(s, &m.root.st, &case, alive)?;
                let st = m.root.st.clone();
                // (the component is read at a path constructor alone)
                split::case_beneath(s, m.root.f, st, case, (&front, 0), alive, unserved)
            });
            if let Err(Ended::Stopped(_)) = gone_through {
                return;
            }
        }
        let Ok(ty) = s.method_type(m.declared.cons[con].con, &m.head, &methods) else {
            return;
        };
        let stands_in = Bound::fresh(s, ty, Hint::Nothing);
        methods.push(s.var(stands_in.var));
    }
}

/// `Π ȳ (y' : X ps ȳ). P ȳ y'`, over p̄: the type of the term that the members share (11.9.6). That term names nothing of any member's own telescope (11.9, "In one sentence").
/// `m` is a member at its sort: the type is stated in its state.
fn type_of_what_is_shared<S: Sem>(
    s: &mut S,
    m: &AtItsNode<'_, S::T>,
    motive: &Tm<S>,
) -> Made<S, Tm<S>> {
    let (st, span) = (&m.root.st, m.root.f.at);
    s.scope(|s| -> Made<S, Tm<S>> {
        let made = lower::indices_and_scrutinee(s, &m.split);
        let (ys, scrutinee) =
            st.asked(made, s, Asked::new(Rule::Rec, Premise::Carrying), &[], span)?;
        let binders: Vec<Bound<S::T>> = ys.into_iter().chain([scrutinee]).collect();
        let result = split::motive_at(s, motive, &binders);
        let result = st.asked(result, s, super::EMISSION, &[], span)?;
        let ty = lower::pi_all(s, &binders, result);
        Ok(st.asked(ty, s, super::EMISSION, &[], span)?)
    })
}

/// `fᵢ = λ Δᵢ. (b psᵢ ēᵢ yᵢ).j Σᵢ refl̄ Δ₂ᵢ` (11.9.6): the shared term at the member's own parameter columns, indices and
/// recursion variable. `ty` is b's type over `shared`, p̄. Where there is a p̄, `b psᵢ` is bound by a `let`: so it is a call of its own, which the evaluator remembers (9.8a).
fn the_members_term<S: Sem>(
    s: &mut S,
    m: &AtItsNode<'_, S::T>,
    (b, ty): (Tm<S>, Tm<S>),
    shared: &[SegEntry<S::T>],
    component: Option<usize>,
) -> Made<S, Tm<S>> {
    let columns = m.outer.columns.iter().map(|x| s.var(*x)).collect();
    let b = lower::apply(s, b, columns);
    let p = m.split.parts();
    let as_they_stood =
        |entries: &[Entry<S::T>]| entries.iter().map(|e| m.outer.as_it_stood(e)).collect();
    let (reach, after): (Vec<_>, Vec<_>) = (as_they_stood(&p.reach), as_they_stood(&p.frame.xi));
    let y = (m.outer.stood.iter()).find(|(new, _)| *new == p.x.var);
    let own = lower::OwnArguments {
        indices: &m.outer.indices,
        y: y.map_or(p.x.var, |(_, old)| old.key()),
        reach: &reach,
        after: &after,
    };
    let term = s.scope(|s| -> Ask<Tm<S>> {
        if shared.is_empty() {
            return lower::member(s, &m.split, b, component, Some(&own));
        }
        let mut puts = Vec::new();
        for (p, column) in split::binders_of(shared).into_iter().zip(&m.outer.columns) {
            let column = s.var(*column);
            puts.push((p, s.eval(&column)?));
        }
        let (over_p, rho) = (s.eval(&ty)?, s.bind(&puts));
        let at = s.under_type(over_p, &rho)?;
        let (ty, e) = (s.quote_type(at)?, Bound::fresh(s, at, Hint::Eliminator).var);
        let named = s.var(e);
        let term = lower::member(s, &m.split, named, component, Some(&own))?;
        Ok(s.let_in(e, ty, b, term))
    });
    let term = (m.root.st).asked(term, s, super::EMISSION, &[], m.root.f.at)?;
    closed(s, m, term)
}

/// `λ Δᵢ. term`, once the member's clauses have each come to a leaf and its goal's own boundary is met (14.5).
fn closed<S: Sem>(s: &mut S, m: &AtItsNode<'_, S::T>, term: Tm<S>) -> Made<S, Tm<S>> {
    tree::every_clause_has_its_leaf(s, Form::Clauses, m.root.f, &m.root.alive)?;
    // (The term is written over the root's binders as they stood, so the check goes by the root's state as it stood.)
    let root = m.outer.root.as_ref().unwrap_or(&m.root.st);
    let term = faces::check_each(s, root, &root.delta, term, m.root.f.at)?;
    Ok(tree::over_the_root(s, &m.root.telescope, term))
}

/// 11.9.6, at any depth: `B_X = X.rec_below {ℓ̄ κ} ps P̄ step̄`, with `step_X = λ ȳ y' H. (rest₀ , … , rest_{r−1})` for X's members, and
/// `fᵢ = λ Δᵢ. (B_{Xᵢ} ēᵢ yᵢ).j Σᵢ refl̄ Δ₂ᵢ`. Each restⱼ is compiled alone, from 11.7's state, with its sort's H.
fn by_one_recursion<S: Sem>(
    s: &mut S,
    mut made: Vec<AtItsNode<'_, S::T>>,
    signature: &[Sort<S>],
    shared: &[SegEntry<S::T>],
) -> Made<S, Vec<Tm<S>>> {
    if let [_] = signature {
        let motive = motive_of_a_sort(s, &made.iter().collect::<Vec<_>>())?;
        made[0].head.motive = motive;
    } else {
        with_the_motives_of_their_sorts(s, &mut made, signature, shared)?;
    }
    let (mut firsts, mut steps) = (Vec::new(), Vec::new());
    for &sort in signature {
        let here: Vec<&AtItsNode<'_, S::T>> = made.iter().filter(|m| m.sort == sort).collect();
        let Some(&first) = here.first() else {
            continue;
        };
        let (st, span) = (&first.root.st, first.root.f.at);
        let step = s.scope(|s| -> Made<S, Tm<S>> {
            let front = super::front(s, st, &first.split, &first.head, span)?;
            let (mut rests, mut eliminators) = (Vec::new(), Vec::new());
            for m in &here {
                let unserved = Unserved {
                    own: m.left.clone(),
                    pools: Vec::new(),
                };
                let (f, state, alive) = (m.root.f, m.root.st.clone(), m.root.alive.clone());
                let super::Beneath { begun, rest, named } =
                    super::beneath(s, f, state, &m.split, &front, (f.at, true), alive, unserved)?;
                eliminators.extend(named);
                let (copies, equations, after) = (&begun.copies, &begun.equations, &begun.after);
                rests.push(lower::beneath_the_front(s, copies, equations, after, rest));
            }
            let body = match rests.len() {
                1 => rests.remove(0),
                _ => s.tuple_tm(rests),
            };
            let binders = front.index_variables.iter().map(|y| y.var);
            let binders = binders.chain([front.scrutinee.var, front.below.var]);
            let step = lower::lam_all(s, binders, body);
            let step = lower::named_above(s, eliminators, step);
            let binders = (&front.index_variables[..], front.scrutinee, front.below);
            super::step_admitted_once(s, &st.label, binders, &first.head, step, shared, span)
        })?;
        firsts.push(first);
        steps.push((sort, step));
    }
    let mut recursions = Vec::new();
    for (first, (_, step)) in firsts.iter().zip(&steps) {
        let (st, span) = (&first.root.st, first.root.f.at);
        let b = lower::rec_below(s, &first.head, (step.clone(), &steps), span);
        let b = st.asked(b, s, super::EMISSION, &[], span)?;
        let ty = type_of_what_is_shared(s, first, &first.head.motive)?;
        let b = split::admitted_once(s, &st.label, shared, b, ty.clone(), span)?;
        recursions.push((first.sort, (b, ty)));
    }
    the_members_terms(s, &made, &recursions, shared)
}

/// Each member's term, from what its sort's members share.
#[allow(clippy::type_complexity)]
fn the_members_terms<S: Sem>(
    s: &mut S,
    made: &[AtItsNode<'_, S::T>],
    of_the_sorts: &[(Sort<S>, (Tm<S>, Tm<S>))],
    shared: &[SegEntry<S::T>],
) -> Made<S, Vec<Tm<S>>> {
    let mut terms = Vec::new();
    for (i, m) in made.iter().enumerate() {
        let at_its_sort = |other: &&AtItsNode<'_, S::T>| other.sort == m.sort;
        let component = (made.iter().filter(at_its_sort).count() > 1)
            .then(|| made[..i].iter().filter(at_its_sort).count());
        let (_, b) = (of_the_sorts.iter().find(|(sort, _)| *sort == m.sort))
            .expect("made above for each member's sort");
        terms.push(the_members_term(s, m, b.clone(), shared, component)?);
    }
    Ok(terms)
}

/// A member with its node made.
struct AtItsNode<'f, T: Types> {
    root: Root<'f, T>,
    sort: T::Sort,
    split: Split<T>,
    declared: Rc<Declared<T>>,
    head: ElimHead<T>,
    /// What is left of its own calls: S beneath its root (11.9.8).
    left: Vec<CallId>,
    outer: Outer<T>,
}

/// Two lists of levels are one: of one length, and each level absorbs the other (2.5).
fn one_list<S: Sem>(s: &mut S, a: &[Lv<S>], b: &[Lv<S>]) -> Ask<bool> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (&a, &b) in a.iter().zip(b) {
        if !(s.lv_absorbs(a, b)? && s.lv_absorbs(b, a)?) {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Random clashes between pairs of members: the search finds what going through all the choices in order finds.
    #[test]
    fn the_first_choice_is_the_first_of_all_that_have_no_clash() {
        let mut seed = 1u64;
        let mut below = |n: u64| {
            seed = (seed.wrapping_mul(6364136223846793005)).wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        let mut found = [0, 0];
        for _ in 0..3000 {
            let sizes: Vec<usize> = (0..1 + below(6)).map(|_| 1 + below(3) as usize).collect();
            let (members, density) = (sizes.len() as u64, 1 + below(24));
            // (member, its number, an earlier member or the same, that one's number)
            let clashes: Vec<[usize; 4]> = (0..density)
                .map(|_| [below(members), below(3), below(members), below(3)].map(|n| n as usize))
                .filter(|[m, a, k, b]| k < m || (k == m && a == b))
                .collect();
            let clash = |chosen: &[usize]| {
                let last = chosen.len() - 1;
                (clashes.iter())
                    .find(|&&[m, a, k, b]| m == last && chosen[m] == a && chosen[k] == b)
                    .map(|it| it[2])
            };
            let wanted = (0..sizes.iter().product::<usize>())
                .map(|mut n| {
                    let mut chosen = vec![0; sizes.len()];
                    for m in (0..sizes.len()).rev() {
                        (chosen[m], n) = (n % sizes[m], n / sizes[m]);
                    }
                    chosen
                })
                .find(|chosen| (1..=chosen.len()).all(|upto| clash(&chosen[..upto]).is_none()));
            let Ok(got) = first_choice::<Infallible>(&sizes, |chosen, _| Ok(clash(chosen)));
            assert_eq!(got, wanted, "{sizes:?} {clashes:?}");
            found[usize::from(got.is_some())] += 1;
        }
        assert!(found.iter().all(|&n| n > 500), "{found:?}");
    }
}
