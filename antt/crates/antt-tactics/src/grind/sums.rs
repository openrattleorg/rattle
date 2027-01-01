// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Numbers as sums over atoms, and the laws of `-`, `min` and `max` as closed terms. What a term adds up to does not depend on the case.

use super::Search;
use super::proof::{Of, P, Pf};
use super::terms::{Head, N};
use crate::int::Int;
use crate::linear::{Answer, Constraint, decide};
use crate::omega::kit::{K, Kit};
use crate::omega::write::{Asked, Ex, Exs, Node, Says, Written, refutation};
use crate::tc::Tc;
use antt_values::{Set, Tm};
use std::rc::Rc;

/// `c + Σ k·x`, sorted by atom, with no `k` that is 0.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Lin {
    pub c: Int,
    pub terms: Vec<(N, Int)>,
}

impl Lin {
    /// `self + k·other`
    pub fn plus(&self, k: &Int, other: &Lin) -> Lin {
        let mut terms = Vec::with_capacity(self.terms.len() + other.terms.len());
        let mut mine = self.terms.iter().peekable();
        for (x, j) in &other.terms {
            terms.extend(std::iter::from_fn(|| mine.next_if(|it| it.0 < *x)).cloned());
            let had = mine.next_if(|it| it.0 == *x);
            let sum = had.map_or(k * j, |it| &it.1 + &(k * j));
            terms.extend((!sum.is_zero()).then_some((*x, sum)));
        }
        terms.extend(mine.cloned());
        let c = &self.c + &(k * &other.c);
        Lin { c, terms }
    }

    /// The items of work, beside one for each atom, that long numbers take when it is multiplied by `k` and added.
    pub fn long_work(&self, k: &Int) -> u64 {
        let all = (self.terms.iter().map(|it| &it.1)).chain([&self.c]);
        let words = all.map(|it| u64::from(it.bits() / 64)).sum::<u64>();
        words * u64::from(k.bits() / 128) + words / 4
    }

    pub fn of(c: Int) -> Lin {
        let terms = Vec::new();
        Lin { c, terms }
    }
}

/// The terms that are the atoms of these numbers.
pub fn atoms_of(s: &mut Search, all: &[Ex]) -> Vec<N> {
    let (mut todo, mut seen, mut found) = (all.to_vec(), Set::default(), Vec::new());
    while let Some(e) = todo.pop() {
        match *s.of_numbers.exs.node(e) {
            _ if !seen.insert(e) => {}
            Node::Num(_) => {}
            Node::At(x) => found.push(N(x)),
            Node::Suc(a) => todo.push(a),
            Node::Add(a, b) | Node::Mul(a, b) => todo.extend([a, b]),
        }
    }
    s.toil(seen.len() as u64);
    found
}

/// Two orders that hold of `t`, which is `a - b`, `min a b` or `max a b`. Each side is a sum of some of `[a, b, t]`, by position.
pub fn bounds(op: K) -> [[Side; 2]; 2] {
    match op {
        K::Sub => [[&[2], &[0]], [&[0], &[2, 1]]],
        K::Min => [[&[2], &[0]], [&[2], &[1]]],
        _ => [[&[0], &[2]], [&[1], &[2]]],
    }
}

type Side = &'static [usize];

/// The theorem on the cases of the operation, and for each case the sides of its order and of its equation.
pub fn cases(op: K) -> (K, [[Side; 4]; 2]) {
    match op {
        K::Sub => (
            K::SubCases,
            [[&[1], &[0], &[2, 1], &[0]], [&[0], &[1], &[2], &[]]],
        ),
        K::Min => (
            K::MinCases,
            [[&[0], &[1], &[2], &[0]], [&[1], &[0], &[2], &[1]]],
        ),
        _ => (
            K::MaxCases,
            [[&[0], &[1], &[2], &[1]], [&[1], &[0], &[2], &[0]]],
        ),
    }
}

/// A law of the operation, as a closed function of `a` and `b` with its type ascribed. `which` below 2: that one of its [`bounds`];
/// from 2 on: that the order of case `which - 2` gives the equation of the case.
pub fn a_law(tc: &mut Tc, kit: &mut Kit, op: K, which: usize) -> Tm {
    let ((by, cases), case) = (cases(op), which.checked_sub(2));
    let [low, high] = case.map_or_else(|| bounds(op)[which], |k| [cases[k][2], cases[k][3]]);
    let given = case.map(|k| [cases[k][0], cases[k][1]]);
    // (a side as a term under so many variables beside a and b)
    let side = |tc: &mut Tc, kit: &mut Kit, it: Side, under: u32| {
        let [a, b] = [1, 0].map(|x| tc.m.out().var(x + under));
        let all = [a, b, kit.call(tc, op, &[a, b])];
        match *it {
            [] => tc.m.nat_node(0),
            [x] => all[x],
            [x, y, ..] => kit.call(tc, K::Add, &[all[x], all[y]]),
        }
    };
    let under = u32::from(case.is_some());
    let both = [0, 1].map(|k| {
        let [p, q, r, s] = cases[k];
        let facts = [(false, [p, q]), (true, [r, s])]
            .into_iter()
            .chain(given.map(|it| (false, it)));
        let facts = Vec::from_iter(facts);
        let order = |tc: &mut Tc, kit: &mut Kit, goal| {
            let it = an_order(tc, kit, &facts, goal);
            let atoms = Vec::from_iter(
                it.atoms
                    .iter()
                    .map(|&x| side(tc, kit, [&[0], &[1], &[2]][x as usize], under + 2)),
            );
            let proofs = Vec::from_iter(it.facts.iter().map(|&k| tc.m.out().var([1, 0, 2][k])));
            tc.app(it.term, &[atoms, proofs].concat())
        };
        let body = match case {
            None => order(tc, kit, [low, high]),
            Some(it) if it == k => tc.m.out().var(0),
            Some(_) => {
                let [x, y] = [low, high].map(|it| side(tc, kit, it, under + 2));
                let [up, down] = [[low, high], [high, low]].map(|it| order(tc, kit, it));
                kit.call(tc, K::BothWays, &[x, y, up, down])
            }
        };
        tc.m.out().lams(2, body)
    });
    let [a, b, x, y] = [&[0], &[1], low, high].map(|it| side(tc, kit, it, under));
    let says = match case {
        None => tc.app(kit.le.1, &[x, y]),
        Some(_) => kit.path(tc, x, y),
    };
    let given = given.map(|it| it.map(|it| side(tc, kit, it, 0)));
    let given = given.map(|it| tc.app(kit.le.1, &it));
    let body = kit.call(tc, by, &[a, b, says, both[0], both[1]]);
    let doms = Vec::from_iter([kit.nat.1; 2].into_iter().chain(given));
    let ty = tc.m.out().pis(&doms, says);
    let body = tc.m.out().lams(2 + under, body);
    tc.mk(antt_values::Node::The(ty, body))
}

/// A proof of the order `goal` from these equations and orders over three atoms.
fn an_order(tc: &mut Tc, kit: &mut Kit, given: &[(bool, [Side; 2])], goal: [Side; 2]) -> Written {
    let mut exs = Exs::default();
    let vars = [0, 1, 2].map(|x| exs.mk(Node::At(x)));
    let mut says = |eq, both: [Side; 2]| {
        let [a, b] = both.map(|it| match *it {
            [] => exs.mk(Node::Num(Int::ZERO)),
            [x] => vars[x],
            [x, y, ..] => exs.mk(Node::Add(vars[x], vars[y])),
        });
        Says { eq, a, b }
    };
    let row = |eq, [a, b]: [Side; 2], c: i128| {
        let weight = |x| i128::from(b.contains(&x)) - i128::from(a.contains(&x));
        let a = (0..3)
            .filter(|&x| weight(x) != 0)
            .map(|x| (x, Int::from(weight(x))));
        Constraint {
            c: c.into(),
            a: a.collect(),
            eq,
        }
    };
    let mut facts = Vec::from_iter(given.iter().map(|it| says(it.0, it.1)));
    let mut rows = Vec::from_iter(given.iter().map(|it| row(it.0, it.1, 0)));
    let wanted = says(false, goal);
    let a = exs.mk(Node::Suc(wanted.b));
    facts.push(Says {
        eq: false,
        a,
        b: wanted.a,
    });
    rows.push(row(false, [goal[1], goal[0]], -1));
    let (Answer::Refuted(it), _) = decide(&rows, 3, 1_000) else {
        unreachable!("it holds")
    };
    let (rows, goal) = (&|k| vec![(k, Int::ONE)], Some((wanted, given.len())));
    let asked = Asked {
        exs: &exs,
        facts: &facts,
        rows,
        vars: &vars,
        goal,
    };
    refutation(tc, kit, &asked, &it)
}

pub use crate::omega::write::added_up;

impl Search<'_, '_, '_> {
    pub fn ex(&mut self, node: Node) -> Ex {
        self.of_numbers.exs.mk(node)
    }

    /// The parts of a numeral, a successor, a sum or a multiple by a numeral, which the arithmetic sees through. None for an atom.
    pub fn summands(&self, n: N) -> Option<&[N]> {
        let written = |k| self.numeral(self.kid(n, k)).is_some();
        let seen = match self.head(n) {
            Head::Num(_) | Head::Suc => true,
            _ => match self.operation(n) {
                Some(K::Add) => true,
                Some(K::Mul) => written(0) || written(1),
                _ => false,
            },
        };
        seen.then(|| self.kids(n))
    }

    /// The number as the writer of refutations has it, and as a sum.
    pub fn summed(&mut self, top: N) -> (Ex, Rc<Lin>) {
        let mut todo = vec![top];
        while let Some(&n) = todo.last() {
            if self.of_numbers.sums.contains_key(&n) {
                todo.pop();
                continue;
            }
            let parts = self.summands(n).unwrap_or_default();
            let unread = |it: &&N| !self.of_numbers.sums.contains_key(it);
            if let Some(&first) = parts.iter().find(unread) {
                todo.push(first);
                continue;
            }
            let parts = Vec::from_iter(parts.iter().map(|it| self.of_numbers.sums[it].clone()));
            let (node, lin) = match (self.numeral(n), &parts[..]) {
                (Some(k), _) => (Node::Num(k.clone()), Lin::of(k.clone())),
                (_, []) => {
                    let (c, terms) = (Int::ZERO, vec![(n, Int::ONE)]);
                    (Node::At(n.0), Lin { c, terms })
                }
                (_, [a]) => (Node::Suc(a.0), Lin::of(Int::ONE).plus(&Int::ONE, &a.1)),
                (_, [a, b, ..]) if self.operation(n) == Some(K::Add) => {
                    (Node::Add(a.0, b.0), a.1.plus(&Int::ONE, &b.1))
                }
                (_, [a, b, ..]) => {
                    let (k, x) = if a.1.terms.is_empty() { (a, b) } else { (b, a) };
                    self.toil(x.1.long_work(&k.1.c));
                    (Node::Mul(a.0, b.0), Lin::of(Int::ZERO).plus(&k.1.c, &x.1))
                }
            };
            let long = (lin.terms.iter()).map(|it| 1 + u64::from(it.1.bits() / 64));
            self.toil(1 + long.sum::<u64>() + u64::from(lin.c.bits() / 64));
            let it = (self.ex(node), Rc::new(lin));
            self.of_numbers.sums.insert(n, it);
        }
        self.of_numbers.sums[&top].clone()
    }

    pub fn lin(&mut self, n: N) -> Rc<Lin> {
        self.summed(n).1
    }

    /// Their equation, if they are one sum.
    pub fn same_sum(&mut self, a: N, b: N) -> Option<P> {
        let [x, y] = [a, b].map(|n| self.summed(n));
        (x.1 == y.1).then(|| {
            let p = self.pf(Pf::Same(x.0, y.0), Of::Untold);
            self.as_path(p, a, b)
        })
    }
}
