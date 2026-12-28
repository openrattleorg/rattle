// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Small readers of the scoped text alone. Of clause BODIES, before the compiler of matches builds its tree: the recursive calls,
//! syntactically (matches §11.5, §11). `matches_sem/text.rs` walks a body with [`Walk`], takes each call's arguments with the positions that they are
//! passed at ([`self_call_args`]), and has each SPELLED against the clause's own binders ([`spell_where`], [`ArgSpelling`]): that is the text of a call as
//! `antt-matches` is handed it. Beside them: whether a text holds a hole, the binders of a pattern, and words for messages.

use crate::ast::{
    Arg, ArgLabel, Ast, Binder, GlobalId, Head, ImplicitBinder, LamBinder, Tm, TmRef,
};
use crate::deep::{
    self,
    Piece::{Field, Text, Tree, Trees},
};
use crate::elab::shows::written_out::StandsFor;
use crate::scope::Clause;
use crate::token::TokIx;
use std::fmt;
use std::rc::Rc;

/// A visit: (arena, node).
pub(crate) type Visit<'f> = dyn FnMut(&Ast, TmRef) + 'f;

/// The walk over a clause body: `f` at every node under `t` that can hold a call (types of
/// binders included; cofibrations and patterns not). It keeps no count of the binders it passes:
/// a use of a local is its binder's id, which means the same at any depth.
pub(crate) struct Walk<'e> {
    pub ast: &'e Ast,
}

impl Walk<'_> {
    /// Calls `f` on `t` and on what is under it, except an application's function that is no section: each node before
    /// what is under it, in the order written. A loop over a list of what is still to visit, so
    /// that neither the depth nor the length of a term costs stack.
    pub(crate) fn go(&self, t: TmRef, f: &mut Visit<'_>) {
        let ast = self.ast;
        // (`under_only`: `f` is not to be called on the node, only on what is under it. It is the
        // head of a spine: as an application's function it is not visited, and as the term a
        // projection stands on it was visited with the projection)
        let mut todo: Vec<(TmRef, bool)> = vec![(t, false)];
        let mut under: Vec<TmRef> = Vec::new();
        while let Some((t, under_only)) = todo.pop() {
            if !under_only {
                f(ast, t);
            }
            match ast.get(t) {
                Tm::App(..) | Tm::Proj(..) | Tm::ProjN(..) | Tm::InS(_) | Tm::OutS(_) => {
                    // (a flat sequence of arguments and projections, `(h x₁).f x₂ …`: an application's function
                    // position is a prefix of its spine and is not visited; the term a projection stands on is.
                    // What is under the head `h` comes next, then the arguments in the order written)
                    let (mut h, mut applied) = (t, false);
                    loop {
                        match ast.get(h) {
                            Tm::App(g, arg) => {
                                match arg {
                                    Arg::Explicit(x) | Arg::Named(_, x) => todo.push((*x, false)),
                                    Arg::Levels(_) => {}
                                }
                                (h, applied) = (*g, true);
                            }
                            Tm::Proj(a, _) | Tm::ProjN(a, ..) | Tm::InS(a) | Tm::OutS(a) => {
                                (h, applied) = (*a, false);
                                f(ast, h);
                            }
                            _ => break,
                        }
                    }
                    // (a section is a term of its own, a λ, so it is visited)
                    todo.push((h, !(applied && ast.is_a_section(h))));
                }
                Tm::OpApp { args, .. } => under.extend(args.iter().flatten()),
                Tm::Ext(_, a, faces) | Tm::Sub(a, faces) => {
                    under.push(*a);
                    under.extend(faces.iter().map(|fc| fc.body));
                }
                Tm::Head(Head::Hole {
                    contents: Some(c), ..
                }) => under.push(*c),
                Tm::Head(_)
                | Tm::Type(_)
                | Tm::I
                | Tm::F
                | Tm::Prf(_)
                | Tm::Dim(_)
                | Tm::Numeral(_)
                | Tm::Text(_)
                | Tm::Cof(_)
                | Tm::Refused(_) => {}
                Tm::PatVar(_)
                | Tm::PatAnon(_)
                | Tm::PatHyp(..)
                | Tm::PatTuple(_)
                | Tm::PatNest(_) => {}
                Tm::Lam(bs, body) => {
                    // (a repeated binder shares its type node with the one before it)
                    under.extend(bs.iter().filter_map(LamBinder::written_type));
                    under.push(*body);
                }
                Tm::Pi(bs, cod) => {
                    under.extend(types_of(bs));
                    under.push(*cod);
                }
                Tm::Times(bs) | Tm::RecTy(bs, _) => under.extend(types_of(bs)),
                Tm::Sys(faces) => under.extend(faces.iter().map(|fc| fc.body)),
                Tm::RecordLit(fs) => under.extend(fs.iter().map(|(_, x)| *x)),
                Tm::RecordUpdate(of, fs) => {
                    under.push(*of);
                    under.extend(fs.iter().map(|(_, x)| *x));
                }
                Tm::Let { ty, val, body, .. } => {
                    under.extend(*ty);
                    under.extend([*val, *body]);
                }
                Tm::Unfold(_, body) => under.push(*body),
                Tm::Coe {
                    r, s, line, body, ..
                } => under.extend([*r, *s, *line, *body]),
                Tm::Hcom { r, s, cap, tubes } => {
                    under.extend([*r, *s, *cap]);
                    under.extend(tubes.iter().map(|tb| tb.body));
                }
                Tm::Com {
                    r,
                    s,
                    line,
                    cap,
                    tubes,
                    ..
                } => {
                    under.extend([*r, *s, *line, *cap]);
                    under.extend(tubes.iter().map(|tb| tb.body));
                }
                Tm::Tuple(xs) | Tm::Tactic { args: xs, .. } => under.extend(xs),
                Tm::Back(x) => under.push(*x),
                Tm::Brought { by, members } => {
                    under.push(*by);
                    under.extend(members);
                }
                Tm::V(xs) => under.extend(xs),
                Tm::Vin(xs) | Tm::Vproj(xs) => under.extend(xs),
                Tm::Elim {
                    scrut,
                    motives,
                    cases,
                } => {
                    under.extend(*scrut);
                    under.extend(motives);
                    under.extend(cases.iter().map(|c| c.body));
                }
            }
            // (in reverse, so that they come off the list in source order)
            todo.extend(under.drain(..).rev().map(|x| (x, false)));
        }
    }
}

/// A Π/Σ telescope's types: each non-repeated one (a repeated binder shares the node of the one
/// before it).
fn types_of(bs: &[Binder]) -> impl Iterator<Item = TmRef> + '_ {
    bs.iter().filter(|b| !b.repeats).map(|b| b.ty)
}

/// A self-application at node `t` (its head the function's own declaring token `self_tok`): its
/// arguments with the positions they are passed at — an operator's operands first, then the
/// ordinary arguments after them; implicit ones by the name `{x = e}` writes ([`MemoPos::implicits`]; `skeleton`: the function's).
/// `None` for any other node. A section of the function is a call that leaves its open places out.
pub(crate) fn self_call_args(
    ast: &Ast,
    text: &dyn Fn(TokIx) -> String,
    t: TmRef,
    self_tok: TokIx,
    skeleton: &[Option<ImplicitBinder>],
) -> Option<Vec<(MemoPos, TmRef)>> {
    let mut explicit = Vec::new();
    // (each with the number of explicit arguments applied after it)
    let mut named = Vec::new();
    let mut h = t;
    loop {
        match ast.get(h) {
            Tm::App(g, Arg::Explicit(a)) => {
                explicit.push(*a);
                h = *g;
            }
            Tm::App(g, Arg::Named(n, a)) => {
                named.push((explicit.len(), *n, *a));
                h = *g;
            }
            Tm::App(g, Arg::Levels(_)) => h = *g,
            _ => break,
        }
    }
    explicit.reverse();
    let holes: Vec<Option<TmRef>> = match ast.get(h) {
        Tm::Head(Head::Sibling(tok)) if *tok == self_tok => Vec::new(),
        Tm::OpApp {
            op: Head::Sibling(tok),
            args,
            ..
        } if *tok == self_tok && (h == t || !ast.is_a_section(h)) => args.clone(),
        _ => return None,
    };
    let mut out: Vec<(MemoPos, TmRef)> = Vec::new();
    for (i, a) in holes.iter().enumerate() {
        if let Some(a) = a {
            out.push((MemoPos::Explicit(i), *a));
        }
    }
    for (i, a) in explicit.iter().enumerate() {
        out.push((MemoPos::Explicit(holes.len() + i), *a));
    }
    let all = holes.len() + explicit.len();
    named.reverse();
    let written: Vec<(usize, ArgLabel, String)> = (named.iter())
        .map(|(after, label, _)| (all - after, *label, text(label.tok)))
        .collect();
    let places = MemoPos::implicits(skeleton, &written);
    out.extend(places.into_iter().zip(named.into_iter().map(|(_, _, a)| a)));
    Some(out)
}

/// How the argument `t` of a call is spelled ([`ArgSpelling`]); `marked`: what a head stands for, if it is a `pattern abbrev`. A hole is spelled as a `_` is, wherever it stands in the argument (the matches specification, 16.6 (c)).
pub(crate) fn spell_where(
    ast: &Ast,
    t: TmRef,
    binder: &dyn Fn(crate::ast::BinderId) -> Option<TokIx>,
    marked: &mut dyn FnMut(&Head) -> Option<Rc<StandsFor>>,
) -> ArgSpelling {
    /// What the parts are parts of.
    enum Of {
        /// a marked definition, whose arguments they are
        Marked(Rc<StandsFor>),
        /// a constructor's candidates, how many of the parts are its explicit arguments, and the
        /// labels of the others
        Con(Vec<crate::ast::GlobalId>, usize, Vec<ArgLabel>),
        /// a tuple, or a record's value with its labels
        Tuple(Option<Vec<TokIx>>),
    }
    /// What is being spelled.
    struct Open {
        of: Of,
        parts: std::vec::IntoIter<TmRef>,
        spelled: Vec<ArgSpelling>,
    }
    // `t`'s spelling, or `t` opened if it has parts to spell first
    let mut read = |t: TmRef| -> Result<ArgSpelling, Open> {
        let open = |of, parts: Vec<TmRef>| Open {
            of,
            spelled: Vec::with_capacity(parts.len()),
            parts: parts.into_iter(),
        };
        Ok(match ast.get(t) {
            Tm::Head(Head::Placeholder | Head::Hole { .. }) => ArgSpelling::Blank,
            Tm::Head(Head::Local(ix)) => match binder(*ix) {
                Some(tok) => ArgSpelling::Binder(tok, 0),
                None => ArgSpelling::Other,
            },
            Tm::Tuple(ts) => return Err(open(Of::Tuple(None), ts.clone())),
            Tm::RecordLit(fields) => {
                let (labels, parts) = fields.iter().copied().unzip();
                return Err(open(Of::Tuple(Some(labels)), parts));
            }
            Tm::App(..) | Tm::OpApp { .. } | Tm::Head(_) => {
                let mut explicit: Vec<TmRef> = Vec::new();
                let mut named: Vec<(ArgLabel, TmRef)> = Vec::new();
                let mut cur = t;
                let head = loop {
                    match ast.get(cur) {
                        Tm::App(f, Arg::Explicit(a)) => {
                            explicit.push(*a);
                            cur = *f;
                        }
                        Tm::App(f, Arg::Named(n, a)) => {
                            named.push((*n, *a));
                            cur = *f;
                        }
                        Tm::App(_, Arg::Levels(_)) => return Ok(ArgSpelling::Other),
                        Tm::OpApp { op, args, .. } => {
                            if args.iter().any(|a| a.is_none()) {
                                return Ok(ArgSpelling::Other);
                            }
                            explicit.extend(args.iter().rev().flatten());
                            break op;
                        }
                        Tm::Head(h) => break h,
                        _ => return Ok(ArgSpelling::Other),
                    }
                };
                explicit.reverse();
                // (before the arguments that a pattern gives stand the parameters of its blocks, where they are written)
                if let Some(it) = marked(head)
                    && let Some(before) = explicit.len().checked_sub(it.takes())
                {
                    return Err(open(Of::Marked(it), explicit.split_off(before)));
                }
                match head {
                    Head::Local(ix) if named.is_empty() => match binder(*ix) {
                        Some(tok) => ArgSpelling::Binder(tok, explicit.len() as u32),
                        None => ArgSpelling::Other,
                    },
                    Head::Con(cands) => {
                        let (names, named): (Vec<_>, Vec<_>) = named.into_iter().unzip();
                        let con = Of::Con(cands.clone(), explicit.len(), names);
                        explicit.extend(named);
                        return Err(open(con, explicit));
                    }
                    _ => ArgSpelling::Other,
                }
            }
            _ => ArgSpelling::Other,
        })
    };
    let mut above: Vec<Open> = Vec::new();
    let mut next = t;
    loop {
        let mut done = match read(next) {
            Ok(spelled) => Some(spelled),
            Err(open) => {
                above.push(open);
                None
            }
        };
        // up to the nearest one with a part still to spell
        next = loop {
            let Some(top) = above.last_mut() else {
                return done.expect("nothing is open, so the whole is spelled");
            };
            top.spelled.extend(done.take());
            if let Some(part) = top.parts.next() {
                break part;
            }
            let Open {
                of, mut spelled, ..
            } = above.pop().expect("seen just above");
            done = Some(match of {
                Of::Marked(it) => ArgSpelling::Marked(it, spelled),
                Of::Tuple(labels) => ArgSpelling::Tuple(spelled, labels),
                Of::Con(cands, explicit, names) => {
                    let named = spelled.split_off(explicit);
                    ArgSpelling::Con {
                        cands,
                        explicit: spelled,
                        named: names.into_iter().zip(named).collect(),
                    }
                }
            });
        };
    }
}

/// Whether an `elim` stands there. Unless it is flat, the clause that holds it is read again (13.11).
pub(crate) fn holds_an_elim(ast: &Ast, ty: TmRef, clauses: &[Clause]) -> bool {
    crate::elab::scan::holds(ast, ty, clauses, |t| matches!(t, Tm::Elim { .. }))
}

/// Every binder token of a pattern, in source order: the order in which the scope checker brings them into scope.
pub(crate) fn binders_of(p: &crate::ast::Pat, out: &mut Vec<TokIx>) {
    use crate::ast::Pat;
    for p in pat_walk(p) {
        match p {
            Pat::Var(t) | Pat::Anon(t) => out.push(*t),
            Pat::Hyp(y, h) => out.extend([*y, *h]),
            Pat::Tuple(_) | Pat::Record(..) | Pat::Con { .. } => {}
        }
    }
}

/// Every pattern in `p`: itself, then what it holds, each before what stands to its right
/// (pre-order, in source order). A loop over a work list, so stack use does not grow with the
/// nesting depth.
pub(crate) fn pat_walk(p: &crate::ast::Pat) -> PatWalk<'_> {
    PatWalk {
        next: Some(p),
        later: Vec::new(),
    }
}

/// [`pat_walk`]'s iterator.
pub(crate) struct PatWalk<'a> {
    /// (the root, then the first child of the pattern yielded last: kept out of `later`, so nested
    /// one-argument patterns allocate nothing)
    next: Option<&'a crate::ast::Pat>,
    later: Vec<&'a crate::ast::Pat>,
}

impl<'a> Iterator for PatWalk<'a> {
    type Item = &'a crate::ast::Pat;

    fn next(&mut self) -> Option<&'a crate::ast::Pat> {
        use crate::ast::{ArgPat, Pat};
        let p = self.next.take().or_else(|| self.later.pop())?;
        match p {
            Pat::Var(_) | Pat::Anon(_) | Pat::Hyp(..) => {}
            Pat::Tuple(ps) | Pat::Record(.., ps) => {
                let mut ps = ps.iter();
                self.next = ps.next();
                self.later.extend(ps.rev());
            }
            Pat::Con { pats, .. } => {
                let mut ps = pats.iter().map(|a| match a {
                    ArgPat::Explicit(p) | ArgPat::Named(_, p) => p,
                });
                self.next = ps.next();
                self.later.extend(ps.rev());
            }
        }
        Some(p)
    }
}

/// A call argument as much as the syntactic rules read of it, spelled against the CLAUSE's binders rather than the tree's
/// variables, which do not exist yet when it is taken.
///
/// It has no `Clone`. The one that the compiler derives recurses, and nothing copies a spelling.
pub enum ArgSpelling {
    /// `_`, or an implicit field or argument left unwritten: a metavariable when the call is
    /// elaborated — solved to what stands there unless something else the call writes pins it
    /// first
    Blank,
    /// one of the clause's own pattern binders, or one that a case of an `elim` on such a binder binds, by token, applied to this many arguments (an
    /// infinitary field's variable stands applied where its hypothesis is meant)
    Binder(TokIx, u32),
    /// a constructor applied, as written: the overloaded name's candidates, its explicit arguments
    /// in order (an operator's holes first; a path constructor's dimensions last) and its implicit
    /// ones by field name
    Con {
        cands: Vec<GlobalId>,
        explicit: Vec<ArgSpelling>,
        named: Vec<(ArgLabel, ArgSpelling)>,
    },
    /// a tuple literal, flat as written; or a record's value, with its labels
    Tuple(Vec<ArgSpelling>, Option<Vec<TokIx>>),
    /// a `pattern abbrev`, at the arguments that a pattern gives
    Marked(Rc<StandsFor>, Vec<ArgSpelling>),
    /// anything else — a body-bound local, another function applied, a projection, …: no rule
    /// reads its SPELLING (its value may still be read off where it stands, which may put
    /// anything at the pattern's variables there)
    Other,
}

/// Compared by a loop, as it is freed by one: the derived `==` recurses.
impl PartialEq for ArgSpelling {
    fn eq(&self, other: &ArgSpelling) -> bool {
        use ArgSpelling::{Binder, Blank, Con, Marked, Other, Tuple};
        deep::equal((self, other), |pair, todo| match pair {
            (Blank, Blank) | (Other, Other) => true,
            (Binder(t, n), Binder(u, m)) => (t, n) == (u, m),
            (
                Con {
                    cands,
                    explicit,
                    named,
                },
                Con {
                    cands: cands2,
                    explicit: explicit2,
                    named: named2,
                },
            ) => {
                todo.extend(explicit.iter().zip(explicit2));
                todo.extend(named.iter().zip(named2).map(|((_, a), (_, b))| (a, b)));
                (cands, explicit.len(), named.len()) == (cands2, explicit2.len(), named2.len())
                    && named.iter().zip(named2).all(|((x, _), (y, _))| x == y)
            }
            (Tuple(ps, ls), Tuple(qs, ms)) => {
                todo.extend(ps.iter().zip(qs));
                (ps.len(), ls) == (qs.len(), ms)
            }
            (Marked(it, ps), Marked(other, qs)) => {
                todo.extend(ps.iter().zip(qs));
                Rc::ptr_eq(it, other)
            }
            (Blank | Binder(..) | Con { .. } | Tuple(..) | Marked(..) | Other, _) => false,
        })
    }
}

impl Eq for ArgSpelling {}

/// Printed by a loop, for the same reason ([`deep`]).
impl fmt::Debug for ArgSpelling {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        enum Part<'a> {
            Arg(&'a ArgSpelling),
            Named(&'a (ArgLabel, ArgSpelling)),
        }
        deep::write(f, Part::Arg(self), |part, out| match part {
            Part::Arg(ArgSpelling::Blank) => out.push(Text("Blank")),
            Part::Arg(ArgSpelling::Binder(t, n)) => {
                deep::tuple(out, "Binder", [Field(t), Field(n)])
            }
            Part::Arg(ArgSpelling::Con {
                cands,
                explicit,
                named,
            }) => {
                let explicit = Trees(explicit.iter().map(Part::Arg).collect());
                let named = Trees(named.iter().map(Part::Named).collect());
                let fields = [
                    ("cands", Field(cands)),
                    ("explicit", explicit),
                    ("named", named),
                ];
                deep::record(out, "Con", fields);
            }
            Part::Arg(ArgSpelling::Tuple(parts, labels)) => {
                let parts = Trees(parts.iter().map(Part::Arg).collect());
                deep::tuple(out, "Tuple", [parts, Field(labels)]);
            }
            Part::Arg(ArgSpelling::Marked(it, args)) => {
                let args = Trees(args.iter().map(Part::Arg).collect());
                deep::tuple(out, "Marked", [Field(it), args]);
            }
            Part::Arg(ArgSpelling::Other) => out.push(Text("Other")),
            Part::Named((x, a)) => deep::tuple(out, "", [Field(x), Tree(Part::Arg(a))]),
        })
    }
}

/// Freed by a loop: the drop glue that rustc writes recurses, a stack frame or more for each level of
/// nesting.
impl Drop for ArgSpelling {
    fn drop(&mut self) {
        // (only what nests goes on the list, so `suc n` and `suc zero` allocate nothing)
        fn take(a: &mut ArgSpelling, todo: &mut Vec<ArgSpelling>) {
            let nests = |a: &ArgSpelling| match a {
                ArgSpelling::Blank | ArgSpelling::Binder(..) | ArgSpelling::Other => false,
                ArgSpelling::Con {
                    explicit, named, ..
                } => !explicit.is_empty() || !named.is_empty(),
                ArgSpelling::Tuple(parts, _) | ArgSpelling::Marked(_, parts) => !parts.is_empty(),
            };
            match a {
                ArgSpelling::Blank | ArgSpelling::Binder(..) | ArgSpelling::Other => {}
                ArgSpelling::Con {
                    explicit, named, ..
                } => {
                    todo.extend(explicit.drain(..).filter(nests));
                    todo.extend(named.drain(..).map(|(_, a)| a).filter(nests));
                }
                ArgSpelling::Tuple(parts, _) | ArgSpelling::Marked(_, parts) => {
                    todo.extend(parts.drain(..).filter(nests))
                }
            }
        }
        let mut todo = Vec::new();
        take(self, &mut todo);
        while let Some(mut a) = todo.pop() {
            take(&mut a, &mut todo);
        }
    }
}

/// The position at which a call passes an argument ([`self_call_args`]): an explicit argument by its
/// index among the explicit ones, or an implicit argument by the name `{x = …}` writes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum MemoPos {
    Explicit(usize),
    Named(String),
    /// An implicit argument whose name another implicit argument of the function has too: by its place in the function's skeleton.
    Shared(usize),
}

impl MemoPos {
    /// The implicit arguments that are written by name, in a pattern or in a call, of the function whose implicit skeleton is `skeleton`:
    /// `written` has the number of explicit arguments written before each one, its label and its name, in the order of the text. `{x = …}` means
    /// the next implicit argument named `x`, and none beyond the next explicit one (spec §4.11).
    pub(crate) fn implicits(
        skeleton: &[Option<ImplicitBinder>],
        written: &[(usize, ArgLabel, String)],
    ) -> Vec<MemoPos> {
        let shared = |x: &String| skeleton.iter().flatten().filter(|y| y.name == *x).count() > 1;
        // where the explicit arguments stand, so that the run of implicit ones after `before` of them begins at `run(before)`
        let explicit: Vec<usize> = (0..skeleton.len())
            .filter(|k| skeleton[*k].is_none())
            .collect();
        let run = |before: usize| match before {
            0 => Some(0),
            _ => explicit.get(before - 1).map(|k| k + 1),
        };
        let (mut cursor, mut out) = (0, Vec::with_capacity(written.len()));
        for (before, label, x) in written {
            cursor = run(*before).map_or(cursor, |from| cursor.max(from));
            let found = (cursor..skeleton.len())
                .take_while(|k| skeleton[*k].is_some())
                .find(|k| skeleton[*k].as_ref().is_some_and(|y| y.takes(*label, x)));
            cursor = found.map_or(cursor, |k| k + 1);
            // (a name that is not expected there is refused where the call or the pattern is elaborated)
            out.push(match found.filter(|_| shared(x)) {
                Some(k) => MemoPos::Shared(k),
                None => MemoPos::Named(x.clone()),
            });
        }
        out
    }
}

/// Whether a `{x = p}` that found no implicit `{x}` to take repeats an earlier pattern: the positions `passed`, which the patterns `before` it reach, have implicits `{x}`, and those
/// patterns name `x` once for each.
pub(crate) fn names_again(
    el: &crate::elab::shows::Elab<'_>,
    before: &[crate::ast::ArgPat],
    x: ArgLabel,
    passed: &[Option<ImplicitBinder>],
) -> bool {
    use crate::ast::ArgPat;
    let mut takers = passed.iter().flatten().filter(|b| el.fits(x, b));
    takers.next().is_some_and(|b| {
        let names_x = |a: &&ArgPat| matches!(a, ArgPat::Named(y, _) if el.fits(*y, b));
        before.iter().filter(names_x).count() == 1 + takers.count()
    })
}
