// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Proofs with named binders, written out at the end: a split that is not needed is dropped, and no index has to move.

use super::Call;
use super::atoms::Atom;
use super::compare::CompareInfo;
use super::kit::{K, Numerals};
use super::write::{self, Asked, Ex, Plan, Says, Shared};
use crate::int::Int;
use crate::linear::Refutation;
use antt_values::{Binder, ConId, Cx, Map, Name, Node as Tn, Set, Tm, Val, View};
use std::rc::Rc;

/// A proof or another term, by its place in [`Proofs`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Pf(pub u32);

/// A name of ours, for a variable that [`Node::Lam`] or [`Node::Let`] binds.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Own(pub u32);

#[derive(Clone)]
pub enum Node {
    /// a term under so many variables: of the call's context, or of one under the goal's binders
    Tm(Tm, u32),
    /// a value of the context in which the proof is written, read back with its calls folded
    Val(Val),
    /// a number: so, or over its atoms as they are shown
    Number(Val),
    Ex(Ex),
    Own(Own),
    App(Pf, Vec<Pf>),
    Proj(Pf, Name),
    /// a constructor with one field
    Con(ConId, Pf),
    Rec(Vec<(Name, Pf)>),
    Lam(Own, Pf),
    /// the name, its type, what it stands for, and the body
    Let(Own, Pf, Pf, Pf),
    /// The type of a sum, in head form; the goal, which names no binder; the cases; the term that is taken apart.
    Cases(Val, Pf, [(Own, Pf); 2], Pf),
    /// the type of an equation of numbers
    Equal([Pf; 2]),
    /// that a number equals itself
    Refl(Pf),
    /// an equation of numbers, times a number
    Times(Pf, Pf),
    /// that two numbers multiply out alike
    Same(Ex, Ex),
    /// ⊥; it is written only if the proof stands
    Refuted(Rc<Refuted>),
    /// Splits whose cases end in this order, or else in ⊥; the type in which they end; a case, closed by a proof of ⊥.
    /// The order is denied case by case, so that what a case uses stands under no function into ⊥ where that can be helped:
    /// conversion compares no such functions, and would solve no blank in them.
    Ends(Option<End>, Pf),
    End,
    Closes(Pf),
    /// Turns a `compare`/Boolean comparison hypothesis into an arithmetic fact, or proves a comparison goal from one.
    CompareForward(Rc<CompareInfo>, Pf),
    CompareBackward(Rc<CompareInfo>),
}

/// An order, the name of its denial, and what it says if the denial is used.
#[derive(Clone, Copy)]
pub struct End {
    pub sides: [Pf; 2],
    pub denied: Own,
    pub says: Option<Says>,
}

/// A refutation, with the facts that it uses by their places among the solver's constraints, and what the unknowns stand for.
pub struct Refuted {
    pub by: Refutation,
    pub facts: Vec<(usize, Says, Pf)>,
    pub unknowns: Rc<Vec<Ex>>,
}

#[derive(Default)]
pub struct Proofs {
    nodes: Vec<Node>,
    owns: u32,
    /// What is proved once and used often: its name, type and proof. [`Call::written`] binds those that the term uses, in this order.
    shared: Vec<(Own, Pf, Pf)>,
    numbers: Map<Val, Pf>,
}

impl Proofs {
    pub fn is_compare_backward(&self, p: Pf) -> bool {
        matches!(self.nodes[p.0 as usize], Node::CompareBackward(_))
    }
}

/// The writing of one proof: its context, the level of each name, and the terms of what names none, by depth.
struct Writing {
    cx: Cx,
    levels: Map<Own, u32>,
    values: Map<Val, Tm>,
    numbers: Map<Ex, Tm>,
    /// What the refutations use. Those that are marked stand in the shared environment, which has the level `rho`.
    plans: Map<Pf, (Option<Plan>, bool)>,
    shared: Shared,
    rho: u32,
    end: Option<End>,
    /// The numbers that stand under a binder of the proof. They are bound next to the context, before the environment, so that no closure
    /// of the proof names more of the context than numbers and facts: proofs at equal numbers are congruent.
    named: Vec<Result<Val, Ex>>,
    level_of: Map<Result<Val, Ex>, u32>,
}

impl Refuted {
    fn asked<T>(
        &self,
        (exs, goal): (&write::Exs, Option<(Says, usize)>),
        work: impl FnOnce(&Asked) -> T,
    ) -> T {
        let place = |row| self.facts.binary_search_by_key(&row, |it| it.0);
        work(&Asked {
            exs,
            facts: &Vec::from_iter(self.facts.iter().map(|it| it.1)),
            rows: &|row| vec![(place(row).expect("a row that is used"), Int::ONE)],
            vars: &self.unknowns,
            goal,
        })
    }
}

impl Node {
    fn parts(&self) -> Vec<Pf> {
        match self {
            Node::Tm(..) | Node::Val(_) | Node::Ex(_) | Node::Own(_) | Node::Same(..) => Vec::new(),
            Node::End | Node::Number(_) => Vec::new(),
            Node::Ends(_, it) => vec![*it],
            Node::App(f, args) => [&[*f], &args[..]].concat(),
            Node::Proj(it, _) | Node::Con(_, it) | Node::Lam(_, it) => vec![*it],
            Node::Refl(it) | Node::Closes(it) => vec![*it],
            Node::Rec(all) => all.iter().map(|it| it.1).collect(),
            Node::Let(_, ty, it, body) => vec![*ty, *it, *body],
            Node::Cases(_, goal, [a, b], on) => vec![*goal, a.1, b.1, *on],
            Node::Times(a, b) | Node::Equal([a, b]) => vec![*a, *b],
            Node::Refuted(it) => it.facts.iter().map(|it| it.2).collect(),
            Node::CompareForward(_, it) => vec![*it],
            Node::CompareBackward(_) => Vec::new(),
        }
    }
}

impl Call<'_, '_, '_> {
    pub fn pf(&mut self, node: Node) -> Pf {
        self.proofs.nodes.push(node);
        Pf(self.proofs.nodes.len() as u32 - 1)
    }

    /// A new name, and the variable.
    pub fn own(&mut self) -> (Own, Pf) {
        self.proofs.owns += 1;
        let it = Own(self.proofs.owns);
        (it, self.pf(Node::Own(it)))
    }

    /// The member of the kit, applied.
    pub fn by(&mut self, k: K, args: &[Pf]) -> Pf {
        let head = self.kit.call(self.tc, k, &[]);
        let head = self.pf(Node::Tm(head, 0));
        self.pf(Node::App(head, args.to_vec()))
    }

    /// A name for the proof, of the type `ty`, which uses no name but those of earlier shared proofs.
    pub fn shared(&mut self, ty: Val, proof: Pf) -> Pf {
        let ((name, it), ty) = (self.own(), self.pf(Node::Val(ty)));
        self.proofs.shared.push((name, ty, proof));
        it
    }

    /// The number as a term: as it is written, unless that is long.
    pub fn written_number(&mut self, cx: Cx, v: Val) -> Pf {
        if let Some(&known) = self.proofs.numbers.get(&v) {
            return known;
        }
        let node = match self.is_short(v) {
            true => Node::Number(v),
            false => Node::Ex(self.number(cx, v, false)),
        };
        let it = self.pf(node);
        self.proofs.numbers.insert(v, it);
        it
    }

    /// The names that occur in the proof.
    fn names_in(&mut self, proof: Pf, seen: &mut Set<Pf>, names: &mut Set<Own>) {
        let mut todo = vec![proof];
        while let Some(it) = todo.pop() {
            if seen.insert(it) {
                let node = &self.proofs.nodes[it.0 as usize];
                if let Node::Own(name) = node {
                    names.insert(*name);
                }
                todo.extend(node.parts());
                self.toil(1);
            }
        }
    }

    /// The proof as a term of `cx`. It uses no name but those of shared proofs.
    pub fn written(&mut self, cx: Cx, mut proof: Pf) -> Tm {
        self.enters(cx);
        if !self.proofs.shared.is_empty() {
            let (mut seen, mut names) = (Set::default(), Set::default());
            self.names_in(proof, &mut seen, &mut names);
            for k in (0..self.proofs.shared.len()).rev() {
                let (name, ty, it) = self.proofs.shared[k];
                if names.contains(&name) {
                    self.names_in(it, &mut seen, &mut names);
                    proof = self.pf(Node::Let(name, ty, it, proof));
                }
            }
        }
        let mut w = Writing {
            cx,
            levels: Map::default(),
            values: Map::default(),
            numbers: Map::default(),
            plans: Map::default(),
            shared: Shared::default(),
            rho: 0,
            end: None,
            named: Vec::new(),
            level_of: Map::default(),
        };
        let (shares, mut lets) = (self.planned(&mut w, proof), Vec::new());
        for (it, level) in std::mem::take(&mut w.named).into_iter().zip(cx.depth..) {
            lets.push([self.kit.nat.1, self.named_or_written(&mut w, it, level)]);
            w.level_of.insert(it, level);
        }
        w.rho = cx.depth + lets.len() as u32;
        if shares {
            let (atoms, rho) = (w.shared.atoms().to_vec().into_iter(), w.rho);
            let atoms = Vec::from_iter(atoms.map(|x| self.atom_term(&mut w, x, rho)));
            lets.push(w.shared.environment(self.tc, &mut self.kit, &atoms));
        }
        let body = self.term(&mut w, proof, cx.depth + lets.len() as u32);
        (lets.into_iter()).rfold(body, |body, [ty, it]| self.tc.mk(Tn::Let(ty, it, body)))
    }

    /// Whether some refutation in the proof stands in the shared environment.
    fn planned(&mut self, w: &mut Writing, proof: Pf) -> bool {
        let (mut todo, mut seen, mut any) = (vec![(proof, None, false)], Set::default(), false);
        let mut named = Set::default();
        while let Some((at, end, mut bound)) = todo.pop() {
            if !seen.insert((at, bound)) {
                continue;
            }
            self.toil(1);
            let (node, exs) = (&self.proofs.nodes[at.0 as usize], &self.known.exs);
            let inner = if let Node::Ends(it, _) = node {
                *it
            } else {
                end
            };
            let binds = bound || matches!(node, Node::Lam(..) | Node::Cases(..));
            todo.extend(node.parts().into_iter().rev().map(|it| (it, inner, binds)));
            let sides = end.into_iter().flat_map(|it: End| it.sides);
            let (plan, all) = match node {
                &Node::Number(v) => {
                    let wanted = bound && !self.is_a_name(v) && named.insert(Ok(v));
                    w.named.extend(wanted.then_some(Ok(v)));
                    continue;
                }
                Node::Ex(e) => {
                    (w.named).extend((bound && named.insert(Err(*e))).then_some(Err(*e)));
                    continue;
                }
                Node::End => {
                    todo.extend(sides.map(|it| (it, None, bound)));
                    continue;
                }
                Node::Closes(no)
                    if !matches!(self.proofs.nodes[no.0 as usize], Node::Refuted(_)) =>
                {
                    todo.extend(sides.map(|it| (it, None, bound)));
                    continue;
                }
                Node::Same(a, b) => (None, Shared::atoms_of(self.tc, exs, *a, *b)),
                Node::Refuted(it) => {
                    let denies = |end: End, it: &(_, _, Pf)| matches!(self.proofs.nodes[it.2.0 as usize], Node::Own(it) if it == end.denied);
                    let at = |end: End| it.facts.iter().position(|it| denies(end, it));
                    let goal = end.and_then(|end| end.says.zip(at(end)));
                    let plan = it.asked((exs, goal), |asked| Plan::of(self.tc, asked, &it.by));
                    if end.is_some() && !plan.follows() {
                        todo.extend(sides.map(|it| (it, None, bound)));
                        todo.extend(it.facts.iter().map(|it| (it.2, None, true)));
                        bound = true;
                    }
                    let all = plan.atoms().to_vec();
                    (Some(plan), all)
                }
                _ => continue,
            };
            let shares = plan.as_ref().is_none_or(Plan::may_share)
                && all.iter().all(|&x| self.stays_folded(Atom(x)));
            if shares {
                w.shared.takes(&all);
            } else if bound {
                for x in all {
                    let v = self.shown(Atom(x));
                    (w.named).extend((!self.is_a_name(v) && named.insert(Ok(v))).then_some(Ok(v)));
                }
            }
            any |= shares;
            w.plans.insert(at, (plan, shares));
        }
        any
    }

    /// A numeral, a variable or a field of one.
    fn is_a_name(&mut self, mut v: Val) -> bool {
        loop {
            v = self.tc.m.open(v);
            match self.tc.m.view(v) {
                View::Proj(of, _) => v = of,
                it => return matches!(it, View::Var(_) | View::Nat(_)),
            }
        }
    }

    fn named_or_written(&mut self, w: &mut Writing, it: Result<Val, Ex>, depth: u32) -> Tm {
        if let Some(level) = w.level_of.get(&it) {
            return self.tc.m.out().var(depth - 1 - level);
        }
        let t = match it {
            Ok(v) => *(w.values.entry(v)).or_insert_with(|| self.tc.m.quote(w.cx, v)),
            Err(e) => self.number_term(w, e),
        };
        self.tc.m.shift(t, depth - w.cx.depth)
    }

    /// The kernel has nothing to unfold in it before it unfolds the theorems' own calls.
    fn stays_folded(&mut self, it: Atom) -> bool {
        let v = self.shown(it);
        let v = self.tc.m.open(v);
        !v.waits()
            || matches!(self.tc.m.view(v), View::Call(d, ..) if self.kit.operation(d).is_some())
    }

    fn value(&mut self, w: &mut Writing, v: Val, depth: u32) -> Tm {
        self.named_or_written(w, Ok(v), depth)
    }

    fn atom_term(&mut self, w: &mut Writing, it: u32, depth: u32) -> Tm {
        let v = self.shown(Atom(it));
        self.value(w, v, depth)
    }

    /// At the depth of the context.
    fn number_term(&mut self, w: &mut Writing, e: Ex) -> Tm {
        self.tc.m.deeper();
        if let Some(&known) = w.numbers.get(&e) {
            return known;
        }
        let t = match self.known.exs.node(e).clone() {
            write::Node::Num(n) => self.tc.numeral(&n),
            write::Node::At(it) => {
                let v = self.shown(Atom(it));
                *(w.values.entry(v)).or_insert_with(|| self.tc.m.quote(w.cx, v))
            }
            write::Node::Suc(a) => {
                let a = self.number_term(w, a);
                self.tc.mk(Tn::Con(self.kit.suc, &[a]))
            }
            write::Node::Add(a, b) => {
                let both = [a, b].map(|it| self.number_term(w, it));
                self.kit.call(self.tc, K::Add, &both)
            }
            write::Node::Mul(a, b) => {
                let both = [a, b].map(|it| self.number_term(w, it));
                self.kit.call(self.tc, K::Mul, &both)
            }
        };
        w.numbers.insert(e, t);
        t
    }

    fn term_under(&mut self, w: &mut Writing, (name, body): (Own, Pf), depth: u32) -> Tm {
        w.levels.insert(name, depth);
        self.term(w, body, depth + 1)
    }

    fn put_to(&mut self, w: &mut Writing, it: write::Written, facts: &[Pf], depth: u32) -> Tm {
        let mut args = Vec::from_iter(it.atoms.iter().map(|&x| self.atom_term(w, x, depth)));
        args.extend(it.facts.iter().map(|&k| self.term(w, facts[k], depth)));
        self.tc.app(it.term, &args)
    }

    fn term(&mut self, w: &mut Writing, proof: Pf, depth: u32) -> Tm {
        self.tc.m.meter.probe();
        let h = self.tc.m.name("h");
        match self.proofs.nodes[proof.0 as usize].clone() {
            Node::Tm(t, at) => match self.tc.m.terms.loose(t) {
                0 => t,
                _ => self.tc.m.shift(t, depth - at),
            },
            Node::Val(v) | Node::Number(v) => self.value(w, v, depth),
            Node::Ex(e) => self.named_or_written(w, Err(e), depth),
            Node::Own(name) => self.tc.m.out().var(depth - 1 - w.levels[&name]),
            Node::App(f, args) => {
                let f = self.term(w, f, depth);
                let args = Vec::from_iter(args.into_iter().map(|it| self.term(w, it, depth)));
                let t = self.tc.app(f, &args);
                self.tc.m.reduced(t)
            }
            Node::Proj(it, label) => {
                let it = self.term(w, it, depth);
                let t = self.tc.mk(Tn::Proj(it, label));
                self.tc.m.reduced(t)
            }
            Node::Con(c, it) => {
                let it = self.term(w, it, depth);
                self.tc.mk(Tn::Con(c, &[it]))
            }
            Node::Rec(all) => {
                let fields = Vec::from_iter(all.iter().map(|it| self.term(w, it.1, depth)));
                let labels = Vec::from_iter(all.iter().map(|it| it.0));
                let labels = self.tc.m.out().labels(&labels);
                self.tc.mk(Tn::Rec(labels, &fields))
            }
            Node::Lam(name, body) => {
                let body = self.term_under(w, (name, body), depth);
                self.tc.m.out().lam(h, Binder::Term, body)
            }
            Node::Let(..) => {
                let (mut lets, mut body, mut depth) = (Vec::new(), proof, depth);
                while let Node::Let(name, ty, it, rest) = self.proofs.nodes[body.0 as usize] {
                    lets.push([ty, it].map(|it| self.term(w, it, depth)));
                    w.levels.insert(name, depth);
                    (body, depth) = (rest, depth + 1);
                }
                let body = self.term(w, body, depth);
                let bound = |body, [ty, it]: [Tm; 2]| self.tc.m.out().let_in(h, ty, it, body);
                lets.into_iter().rev().fold(body, bound)
            }
            Node::Cases(ty, goal, cases, on) => {
                let View::Data(d, sort, lv, params) = self.tc.m.view(ty) else {
                    unreachable!("a sum")
                };
                let mut args = Vec::from_iter(params.iter().map(|v| self.value(w, v, depth)));
                let goal = self.term(w, goal, depth + 1);
                args.push(self.tc.m.out().lam(Name(0), Binder::Term, goal));
                for case in cases {
                    let body = self.term_under(w, case, depth);
                    args.push(self.tc.m.out().lam(h, Binder::Term, body));
                }
                args.push(self.term(w, on, depth));
                let m = &mut *self.tc.m;
                let levels = [m.terms.levels(lv.levels()), &[m.level_nat(0)]].concat();
                let levels = m.levels(&levels);
                let elim = m.elim_node(d, sort, levels);
                self.tc.app(elim, &args)
            }
            Node::Equal(sides) => {
                let [a, b] = sides.map(|it| self.term(w, it, depth));
                self.kit.path(self.tc, a, b)
            }
            Node::Refl(it) => {
                let it = self.term(w, it, depth + 1);
                self.tc.path(it)
            }
            Node::Times(path, by) => {
                let [path, by] = [path, by].map(|it| self.term(w, it, depth + 1));
                let i = self.tc.m.out().var(0);
                let along = self.tc.mk(Tn::ExtApp(path, &[i]));
                let both = self.kit.call(self.tc, K::Mul, &[along, by]);
                self.tc.path(both)
            }
            Node::Same(a, b) if w.plans[&proof].1 => {
                let (both, at) = ((&self.known.exs, a, b), (w.rho, depth));
                w.shared.equal((self.tc, &mut self.kit), both, at)
            }
            Node::Same(a, b) => {
                let it = write::equal(self.tc, &mut self.kit, &self.known.exs, a, b);
                self.put_to(w, it, &[], depth)
            }
            Node::Ends(end, it) => {
                let outer = std::mem::replace(&mut w.end, end);
                let t = self.term(w, it, depth);
                w.end = outer;
                t
            }
            Node::End => match w.end {
                Some(end) => {
                    let sides = end.sides.map(|it| self.term(w, it, depth));
                    self.tc.app(self.kit.le.1, &sides)
                }
                None => self.kit.bottom.1,
            },
            Node::Closes(no) => {
                let plan = w.plans.get(&no).and_then(|it| it.0.as_ref());
                let Some(end) = w.end.filter(|_| !plan.is_some_and(Plan::follows)) else {
                    return self.term(w, no, depth);
                };
                let [a, b] = end.sides.map(|it| self.term(w, it, depth));
                let no = self.term_under(w, (end.denied, no), depth);
                let no = self.tc.m.out().lam(h, Binder::Term, no);
                self.kit.call(self.tc, K::ByContra, &[a, b, no])
            }
            Node::Refuted(it) => {
                let (plan, shared) = w.plans.remove(&proof).unwrap_or_default();
                let plan = plan.unwrap_or_else(|| {
                    it.asked((&self.known.exs, None), |asked| {
                        Plan::of(self.tc, asked, &it.by)
                    })
                });
                let facts = Vec::from_iter(it.facts.iter().map(|it| it.2));
                if !shared {
                    let written = it.asked((&self.known.exs, None), |asked| {
                        plan.closed(self.tc, &mut self.kit, asked, &it.by)
                    });
                    return self.put_to(w, written, &facts, depth);
                }
                let proof_of = |&f: &usize| self.term(w, facts[f], depth);
                let proofs = Vec::from_iter(plan.facts.iter().map(proof_of));
                let (by, at) = ((&mut *self.tc, &mut self.kit), (w.rho, depth));
                let no = it.asked((&self.known.exs, None), |asked| {
                    (w.shared).refutation(by, (asked, &it.by, &plan), at, &proofs)
                });
                w.plans.insert(proof, (Some(plan), true));
                no
            }
            Node::CompareForward(info, it) => {
                let a = self.value(w, info.a, depth);
                let b = self.value(w, info.b, depth);
                let h_tm = self.term(w, it, depth);
                self.write_compare_forward(&info, a, b, h_tm)
            }
            Node::CompareBackward(info) => {
                let a = self.value(w, info.a, depth);
                let b = self.value(w, info.b, depth);
                self.write_compare_backward(&info, a, b)
            }
        }
    }
}
