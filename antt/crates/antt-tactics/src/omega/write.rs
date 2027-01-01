// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! From a refutation to a term, by reflection (Boutin): the kernel adds up the facts, each with its factor, and sees that the sum is absurd.
//!
//! The term is a closed function of the atoms and of the facts, so its check never computes inside an atom; atoms in which there is
//! nothing to compute may do without that ([`Shared`]). A sum that is shared or deep is *cut*: a `let` names it, it counts as one more
//! unknown, and the equation that it is joins a sum only where it does not cancel.

use super::kit::{K, Kit, Numerals};
use crate::int::Int;
use crate::linear::{Block, Constraint, Refutation};
use crate::tc::Tc;
use antt_values::{Binder, ConId, Map, Node as Tn, Set, Tm};
use std::collections::BTreeMap;

/// A sum that is named twice is cut from so many summands on, and any sum at this height.
const SHARED: u64 = 4;
const HIGH: u32 = 200;
/// So many facts stand in one nest of constructors.
const NEST: usize = 100;
/// How many products of machine words count as a unit of the meter.
const PRODUCTS: u64 = 8;

/// A number as the module's `Ex` has it, by its place in [`Exs`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Ex(pub u32);

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Node {
    Num(Int),
    /// an atom, by the caller's number for it
    At(u32),
    Suc(Ex),
    Add(Ex, Ex),
    Mul(Ex, Ex),
}

/// Each node once; its parts stand before it.
#[derive(Clone, Default)]
pub struct Exs {
    nodes: Vec<Node>,
    known: Map<Node, Ex>,
}

impl Exs {
    pub fn mk(&mut self, node: Node) -> Ex {
        let next = Ex(self.nodes.len() as u32);
        *self.known.entry(node.clone()).or_insert_with(|| {
            self.nodes.push(node);
            next
        })
    }

    pub fn node(&self, e: Ex) -> &Node {
        &self.nodes[e.0 as usize]
    }
}

/// `a ≡ b` if `eq`, else `a ≤ b`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Says {
    pub eq: bool,
    pub a: Ex,
    pub b: Ex,
}

/// What the solver was asked, in the caller's terms.
pub struct Asked<'a> {
    pub exs: &'a Exs,
    /// the statements of which the caller has proofs
    pub facts: &'a [Says],
    /// Of each constraint that the refutation uses: it is the sum of `k·(b - a)` over these facts, multiplied out. The first is the
    /// fact that it stands for, with `k` = 1; the others are equations.
    pub rows: &'a dyn Fn(usize) -> Vec<(usize, Int)>,
    /// what each variable stands for: an atom, or a product of atoms
    pub vars: &'a [Ex],
    /// An order, and the fact that denies it. Where [`Plan::follows`], the term proves the order and takes no proof of that fact.
    pub goal: Option<(Says, usize)>,
}

/// `term` is closed, and states its type: a function of these atoms and then of proofs of these facts, to ⊥ or to the goal.
pub struct Written {
    pub term: Tm,
    pub atoms: Vec<u32>,
    pub facts: Vec<usize>,
}

/// The nodes that it makes and its loops are paid for from the meter of `tc`, here and below.
pub fn refutation(tc: &mut Tc, kit: &mut Kit, asked: &Asked, it: &Refutation) -> Written {
    Plan::of(tc, asked, it).closed(tc, kit, asked, it)
}

/// A function of atoms to a proof of `a ≡ b`, which are equal once both are multiplied out; `facts` is empty.
pub fn equal(tc: &mut Tc, kit: &mut Kit, exs: &Exs, a: Ex, b: Ex) -> Written {
    let names = &mut Names::met(tc, exs, &[], [b, a]);
    let mut w = Writer::new(tc, kit, exs, names);
    let says = w.types(&[Says { eq: true, a, b }])[0];
    let proof = w.same([a, b], 0, 1);
    w.written(Vec::new(), &[], says, proof)
}

/// A proof of ⊥ from facts (whether an equation, the sides, a factor) whose sum with these factors is absurd.
pub fn added_up(tc: &mut Tc, kit: &mut Kit, exs: &Exs, all: &[(bool, Ex, Ex, i128)]) -> Written {
    let facts = &Vec::from_iter(all.iter().map(|&(eq, a, b, _)| Says { eq, a, b }));
    let clash = Vec::from_iter(all.iter().map(|it| Int::from(it.3)).enumerate());
    let (given, claims, rows) = (all.len(), Vec::new(), &|k| vec![(k, Int::ONE)]);
    let (vars, goal, blocks) = (&[][..], None, vec![Block { claims, clash }]);
    let asked = Asked {
        exs,
        facts,
        rows,
        vars,
        goal,
    };
    refutation(tc, kit, &asked, &Refutation { given, blocks })
}

/// What a refutation uses.
pub struct Plan {
    /// the caller's facts
    pub facts: Vec<usize>,
    /// of each block: places in `facts`, with their factors
    sums: Vec<Vec<(usize, Int)>>,
    names: Names,
    /// its denial has the place after the facts
    goal: Option<(Says, usize)>,
}

impl Plan {
    pub fn of(tc: &mut Tc, asked: &Asked, it: &Refutation) -> Plan {
        let (mut facts, mut place) = (Vec::new(), Map::default());
        let mut sums = Vec::from_iter(
            it.blocks
                .iter()
                .map(|b| summed(tc, asked, it.given, &b.clash)),
        );
        let has = |sum: &Vec<(usize, Int)>, f| sum.iter().any(|it| it.0 == f);
        let last =
            |it: &(Says, usize)| has(&sums[0], it.1) && !sums[1..].iter().any(|s| has(s, it.1));
        let goal = asked.goal.filter(last);
        let others = sums.iter().flatten().map(|it| it.0);
        let others = others.filter(|&f| goal.is_none_or(|it| it.1 != f));
        for f in others.chain(goal.map(|it| it.1)) {
            place.entry(f).or_insert_with(|| {
                facts.push(f);
                facts.len() - 1
            });
        }
        sums.iter_mut().flatten().for_each(|it| it.0 = place[&it.0]);
        let says = Vec::from_iter(facts.iter().map(|&f| asked.facts[f]));
        let claimed = (it.blocks.iter().flat_map(|b| &b.claims)).flat_map(|c| &c.0.a);
        let names = Names::met(tc, asked.exs, &says, claimed.map(|x| asked.vars[x.0]));
        let whole = |e| names.summands.get(&e).is_none_or(|it| it.cut == 0);
        let goal = goal.filter(|it| whole(asked.facts[it.1].a));
        facts.truncate(facts.len() - usize::from(goal.is_some()));
        Plan {
            facts,
            sums,
            names,
            goal,
        }
    }

    /// The denial of the goal is used in the last clash alone.
    pub fn follows(&self) -> bool {
        self.goal.is_some()
    }

    fn says(&self, asked: &Asked) -> Vec<Says> {
        let all = self.facts.iter().copied().chain(self.goal.map(|it| it.1));
        all.map(|f| asked.facts[f]).collect()
    }

    pub fn atoms(&self) -> &[u32] {
        &self.names.atoms
    }

    /// Whether it may stand in a [`Shared`] environment.
    pub fn may_share(&self) -> bool {
        self.names.cuts.is_empty()
    }

    pub fn closed(mut self, tc: &mut Tc, kit: &mut Kit, asked: &Asked, it: &Refutation) -> Written {
        let (says, n, goal) = (self.says(asked), self.facts.len(), self.goal.map(|it| it.0));
        let mut w = Writer::new(tc, kit, asked.exs, &mut self.names);
        let mut types = w.types(&Vec::from_iter(says[..n].iter().copied().chain(goal)));
        let end = goal.and_then(|_| types.pop()).unwrap_or(w.kit.bottom.1);
        let rho = w.unknowns() + n as u32;
        let mut given = Vec::from_iter((w.unknowns()..rho).map(By::Var));
        given.extend(goal.map(|it| By::Denies(w.side(it.b))));
        let no = w.blocks((asked, it), (&says, &given, &self.sums), rho, rho + 1);
        w.written(self.facts, &types, end, no)
    }
}

/// One environment for many proofs, which then restate nothing. It serves atoms that the kernel does not unfold when it holds them against a
/// call of `ev`: variables, what is stuck, and calls of the operations. All atoms are taken in before anything is written.
#[derive(Default)]
pub struct Shared(Names);

impl Shared {
    pub fn takes(&mut self, atoms: &[u32]) {
        atoms.iter().for_each(|&x| self.0.meets(x));
    }

    pub fn atoms(&self) -> &[u32] {
        &self.0.atoms
    }

    /// The atoms of two numbers for [`Shared::equal`].
    pub fn atoms_of(tc: &mut Tc, exs: &Exs, a: Ex, b: Ex) -> Vec<u32> {
        Names::met(tc, exs, &[], [b, a]).atoms
    }

    /// The type and the term of the environment, from a term for each atom.
    pub fn environment(&mut self, tc: &mut Tc, kit: &mut Kit, atoms: &[Tm]) -> [Tm; 2] {
        let exs = Exs::default();
        let mut w = Writer::new(tc, kit, &exs, &mut self.0);
        w.environment(&|_, level| atoms[level as usize])
    }

    /// ⊥ or the goal under `depth` variables, of which that of the level `rho` is the environment, from a term for each of the plan's facts.
    pub fn refutation(
        &mut self,
        (tc, kit): (&mut Tc, &mut Kit),
        (asked, it, plan): (&Asked, &Refutation, &Plan),
        (rho, depth): (u32, u32),
        proofs: &[Tm],
    ) -> Tm {
        let mut w = Writer::new(tc, kit, asked.exs, &mut self.0);
        let says = plan.says(asked);
        let mut uses = vec![0; says.len()];
        plan.sums.iter().flatten().for_each(|it| uses[it.0] += 1);
        let (mut lets, mut given) = (Vec::new(), Vec::new());
        for (j, &t) in proofs.iter().enumerate() {
            let under = depth + lets.len() as u32;
            given.push(match w.tc.m.terms.var(t) {
                Some(x) => By::Var(depth - 1 - x),
                None if uses[j] == 1 => By::Term(t, depth),
                None => {
                    let ty = w.stating(says[j], &|w, e| {
                        let e = w.reified(e, true);
                        w.ev(e, rho, under)
                    });
                    lets.push([ty, w.tc.m.shift(t, under - depth)]);
                    By::Var(under)
                }
            });
        }
        given.extend(plan.goal.map(|it| By::Denies(w.side(it.0.b))));
        let under = depth + lets.len() as u32;
        let no = w.blocks((asked, it), (&says, &given, &plan.sums), rho, under);
        w.under_lets(&lets, no)
    }

    /// That `a ≡ b`, likewise.
    pub fn equal(
        &mut self,
        (tc, kit): (&mut Tc, &mut Kit),
        (exs, a, b): (&Exs, Ex, Ex),
        (rho, depth): (u32, u32),
    ) -> Tm {
        Writer::new(tc, kit, exs, &mut self.0).same([a, b], rho, depth)
    }
}

const NUM: u32 = 0;
const AT: u32 = 1;
const UP: u32 = 2;
const ADD: u32 = 3;
const MUL: u32 = 4;
const START: u32 = 0;
const LE: u32 = 1;
const EQ: u32 = 2;

/// How a fact is added: an order, or an equation forward or back.
#[derive(Clone, Copy)]
enum Way {
    Le,
    Forth,
    Back,
}

/// The proof of a fact: the variable of this level, the path that stays at it, a term under so many variables, or none:
/// it denies the order that is to follow, which has this right side.
#[derive(Clone, Copy)]
enum By {
    Var(u32),
    Stays(u32),
    Term(Tm, u32),
    Denies(Tm),
}

/// With the factor, its sides and its proof.
type Added = (Way, Tm, [Tm; 2], By);

/// Of a node that stands under sums, successors and multiples alone.
#[derive(Clone, Copy, Default)]
struct Summand {
    named: u32,
    /// its place among the cuts, from 1
    cut: u32,
    holds_a_cut: bool,
}

/// The unknowns of an environment: the atoms, in the order in which the kernel meets them, and then the cuts, parts first.
#[derive(Default)]
struct Names {
    atoms: Vec<u32>,
    place: Map<u32, u32>,
    summands: Map<Ex, Summand>,
    cuts: Vec<Ex>,
    reified: [Map<Ex, Tm>; 2],
}

/// In units of the meter; nothing for short numbers.
pub fn price_of_a_product(a: &Int, b: &Int) -> u64 {
    let [m, n] = [a, b].map(|it| u64::from(it.bits() / 64));
    (m * n + m + n) / PRODUCTS
}

fn times(tc: &mut Tc, a: &Int, b: &Int) -> Int {
    tc.m.meter.tick(1 + price_of_a_product(a, b));
    a * b
}

/// The caller's facts in a clash, each once, with its factor.
fn summed(tc: &mut Tc, asked: &Asked, given: usize, of: &[(usize, Int)]) -> Vec<(usize, Int)> {
    let (mut all, mut place) = (Vec::<(usize, Int)>::new(), Map::default());
    for (row, k) in of.iter().filter(|it| it.0 < given) {
        for (f, j) in (asked.rows)(*row) {
            let more = times(tc, k, &j);
            let at = *place.entry(f).or_insert(all.len());
            match all.get_mut(at) {
                Some(had) => had.1 = &had.1 + &more,
                None => all.push((f, more)),
            }
        }
    }
    all.retain(|it| !it.1.is_zero());
    all
}

/// Of each block: whether a block further in uses the denial that it refutes.
fn denied_further_in(tc: &mut Tc, it: &Refutation) -> Vec<bool> {
    let (mut is, mut way, mut denied) = (vec![false; it.blocks.len()], vec![(0, 0)], Vec::new());
    while let Some((b, next)) = way.last_mut() {
        tc.m.meter.tick(1);
        if let Some(claim) = it.blocks[*b].claims.get(*next) {
            *next += 1;
            denied.push(Some(claim.1));
            way.push((claim.1, 0));
            continue;
        }
        let used = it.blocks[*b].clash.iter().filter(|c| c.0 >= it.given);
        (used.filter_map(|c| denied[c.0 - it.given])).for_each(|of| is[of] |= of != *b);
        denied.truncate(denied.len() - *next);
        denied.last_mut().map(Option::take);
        way.pop();
    }
    is
}

impl Exs {
    /// The parts of a node, and whether they are summands if it is one; of a multiple, the factor.
    fn parts(&self, e: Ex) -> ([Option<Ex>; 2], bool, Option<&Int>) {
        let number = |e| match self.node(e) {
            Node::Num(k) => Some(k),
            _ => None,
        };
        match *self.node(e) {
            Node::Num(_) | Node::At(_) => ([None; 2], false, None),
            Node::Suc(a) => ([Some(a), None], true, None),
            Node::Add(a, b) => ([Some(a), Some(b)], true, None),
            Node::Mul(a, b) => {
                let k = number(a).or(number(b));
                ([Some(a), Some(b)], k.is_some(), k)
            }
        }
    }
}

impl Names {
    fn meets(&mut self, atom: u32) {
        self.place.entry(atom).or_insert_with(|| {
            self.atoms.push(atom);
            self.atoms.len() as u32 - 1
        });
    }

    /// The atoms of the facts and of the `others`, and the cuts among the facts' summands.
    fn met(tc: &mut Tc, exs: &Exs, facts: &[Says], others: impl IntoIterator<Item = Ex>) -> Names {
        let sides = facts.iter().flat_map(|it| [(it.b, true), (it.a, true)]);
        let mut work = Vec::from_iter(sides.chain(others.into_iter().map(|e| (e, false))));
        let (mut all, mut seen) = (Names::default(), Set::default());
        work.reverse();
        while let Some((e, summand)) = work.pop() {
            tc.m.meter.tick(1);
            if let Node::At(x) = *exs.node(e) {
                all.meets(x);
                continue;
            }
            let again = if summand {
                let it = all.summands.entry(e).or_default();
                it.named += 1;
                it.named > 1
            } else {
                !seen.insert(e)
            };
            let (parts, summed, _) = exs.parts(e);
            let parts = parts.into_iter().flatten().filter(|_| !again);
            work.extend(parts.map(|p| (p, summand && summed)));
        }
        // (how many summands it has, and its height, up to the cuts)
        let mut sizes = Map::<Ex, (u64, u32)>::default();
        for e in Vec::from_iter(all.summands.sorted().into_iter().map(|it| *it.0)) {
            let (parts, summed, factor) = exs.parts(e);
            let (mut size, mut height, mut holds) = (0, 0, false);
            for p in parts.into_iter().flatten().filter(|_| summed) {
                let below = sizes.get(&p).copied().unwrap_or((1, 0));
                (size, height) = (size + below.0, height.max(below.1 + 1));
                holds |= all.holds_a_cut(p);
            }
            let own = matches!(exs.node(e), Node::Suc(_)) || !summed;
            size = size + u64::from(own) - u64::from(factor.is_some());
            let it = all.summands.get_mut(&e).expect("met");
            it.holds_a_cut = holds;
            if it.named > 1 && size >= SHARED || height >= HIGH {
                all.cuts.push(e);
                (it.cut, size, height) = (all.cuts.len() as u32, 1, 0);
            }
            sizes.insert(e, (size, height));
        }
        all
    }

    /// It is a cut, or holds one.
    fn holds_a_cut(&self, e: Ex) -> bool {
        (self.summands.get(&e)).is_some_and(|it| it.cut > 0 || it.holds_a_cut)
    }
}

struct Writer<'w, 'a, 'h> {
    tc: &'w mut Tc<'a, 'h>,
    kit: &'w mut Kit,
    exs: &'w Exs,
    names: &'w mut Names,
    first: ConId,
}

impl<'w, 'a, 'h> Writer<'w, 'a, 'h> {
    fn new(tc: &'w mut Tc<'a, 'h>, kit: &'w mut Kit, exs: &'w Exs, names: &'w mut Names) -> Self {
        let first = kit.data_of(tc, K::Ev, true).1;
        Writer {
            tc,
            kit,
            exs,
            names,
            first,
        }
    }

    /// ⊥ or the goal under `base` variables, of which that of the level `rho` is the environment.
    fn blocks(
        &mut self,
        (asked, it): (&Asked, &Refutation),
        (says, given, sums): (&[Says], &[By], &[Vec<(usize, Int)>]),
        rho: u32,
        base: u32,
    ) -> Tm {
        // Of each block on the way down: its place, and its claims that have been written. Of each claim's number: what it says, and its proof.
        let (mut way, mut numbered, mut done) = (vec![(0, Vec::new())], Vec::new(), None);
        let (bound, mut depth) = (denied_further_in(self.tc, it), base);
        while let Some((b, lets)) = way.last_mut() {
            if let Some(mut no) = done.take() {
                // (the block that refuted the denial has ended: its number now stands for the claim)
                let ([up, a], by) = numbered.pop().expect("a denial");
                let sides = [a, self.tc.m.terms.children(up)[0]];
                depth -= u32::from(matches!(by, By::Var(_)));
                let [x, y] = sides.map(|e| self.ev(e, rho, depth));
                if let By::Var(_) = by {
                    no = self.tc.mk(Tn::Lam(Binder::Term, no));
                    no = self.call(K::ByContra, &[x, y, no]);
                }
                lets.push([self.order(x, y), no]);
                numbered.push((sides, By::Var(depth)));
                depth += 1;
            } else if let Some((claim, under)) = it.blocks[*b].claims.get(lets.len()) {
                let [a, b] = self.sides(claim, asked.vars);
                let by = if bound[*under] {
                    By::Var(depth)
                } else {
                    By::Denies(b)
                };
                numbered.push(([self.con(UP, &[b]), a], by));
                depth += u32::from(bound[*under]);
                way.push((*under, Vec::new()));
            } else {
                let mut all = self.added(says, given, &sums[*b]);
                let claims = it.blocks[*b].clash.iter().filter(|c| c.0 >= it.given);
                let mut claims = Vec::from_iter(claims.map(|(f, k)| (f - it.given, k)));
                let own = (numbered.len() - lets.len()).checked_sub(1);
                let unused = |at: &usize| !bound[*b] && claims.iter().all(|it| it.0 != *at);
                claims.extend(own.filter(unused).map(|at| (at, &Int::ZERO)));
                for (at, k) in claims {
                    all.push((Way::Le, self.tc.numeral(k), numbered[at].0, numbered[at].1));
                }
                let no = self.clash(&all, rho, depth);
                let (_, lets) = way.pop().expect("a block");
                numbered.truncate(numbered.len() - lets.len());
                depth -= lets.len() as u32;
                done = Some(self.under_lets(&lets, no));
            }
        }
        done.expect("the first block")
    }

    fn same(&mut self, both: [Ex; 2], rho: u32, depth: u32) -> Tm {
        let [a, b] = both.map(|e| self.reified(e, false));
        let (rho, zero) = (self.var(rho, depth), self.zero_le());
        self.call(K::Same, &[rho, a, b, zero])
    }

    fn unknowns(&self) -> u32 {
        (self.names.atoms.len() + self.names.cuts.len()) as u32
    }

    /// The level of the variable that stands for the node, where it is a summand.
    fn cut(&self, e: Ex) -> Option<u32> {
        let cut = self.names.summands.get(&e)?.cut.checked_sub(1)?;
        Some(self.names.atoms.len() as u32 + cut)
    }

    /// The key of an unknown: its number with the bits reversed (van der Corput), so that keys which are met in order make a shallow tree.
    fn key(&self, level: u32) -> u64 {
        let bits = u32::BITS - self.unknowns().leading_zeros();
        u64::from((level + 1).reverse_bits() >> (u32::BITS - bits))
    }

    fn call(&mut self, k: K, args: &[Tm]) -> Tm {
        self.kit.call(self.tc, k, args)
    }

    fn con(&mut self, k: u32, fields: &[Tm]) -> Tm {
        self.tc.mk(Tn::Con(ConId(self.first.0 + k), fields))
    }

    fn at(&mut self, level: u32) -> Tm {
        let key = self.tc.m.nat_node(self.key(level));
        self.con(AT, &[key])
    }

    fn var(&mut self, level: u32, depth: u32) -> Tm {
        self.tc.m.out().var(depth - 1 - level)
    }

    fn order(&mut self, a: Tm, b: Tm) -> Tm {
        self.tc.app(self.kit.le.1, &[a, b])
    }

    fn ev(&mut self, e: Tm, rho: u32, depth: u32) -> Tm {
        let rho = self.var(rho, depth);
        self.call(K::Ev, &[rho, e])
    }

    fn zero_le(&mut self) -> Tm {
        let (c, zero) = (
            self.tc.m.data(self.kit.le.0).first_con,
            self.tc.m.nat_node(0),
        );
        self.tc.mk(Tn::Con(c, &[zero]))
    }

    /// A term for the node, from `unknown` at a level and `make` at a node and the terms for its parts. A cut that it holds as a summand is an unknown.
    fn built(
        &mut self,
        (top, summand): (Ex, bool),
        known: &mut [Map<Ex, Tm>; 2],
        unknown: &dyn Fn(&mut Self, u32) -> Tm,
        make: &dyn Fn(&mut Self, &Node, &[Tm]) -> Tm,
    ) -> Tm {
        let (mut work, mut made) = (vec![(top, summand, false)], Vec::new());
        while let Some((e, summand, ready)) = work.pop() {
            let (parts, summed, _) = self.exs.parts(e);
            let cut = self.cut(e).filter(|_| summand && e != top);
            let t = if ready {
                let from = made.len() - parts.iter().flatten().count();
                let t = make(self, self.exs.node(e), &made[from..]);
                made.truncate(from);
                known[usize::from(summand)].insert(e, t);
                if known[usize::from(summand)].len().is_multiple_of(16) {
                    self.tc.m.deeper();
                }
                t
            } else if let Some(level) = cut {
                unknown(self, level)
            } else if let Some(&t) = known[usize::from(summand)].get(&e) {
                t
            } else if let Node::At(x) = self.exs.node(e) {
                let t = unknown(self, self.names.place[x]);
                known.iter_mut().for_each(|it| _ = it.insert(e, t));
                t
            } else {
                work.push((e, summand, true));
                let parts = parts.into_iter().flatten().rev();
                work.extend(parts.map(|p| (p, summand && summed, false)));
                continue;
            };
            made.push(t);
        }
        made[0]
    }

    /// As a closed term of the type `Ex`; of a cut, what it stands for.
    fn reified(&mut self, e: Ex, summand: bool) -> Tm {
        let make = |w: &mut Self, node: &Node, parts: &[Tm]| match node {
            Node::Num(k) => {
                let k = w.tc.numeral(k);
                w.con(NUM, &[k])
            }
            Node::Suc(_) => w.con(UP, parts),
            Node::Add(..) => w.con(ADD, parts),
            _ => w.con(MUL, parts),
        };
        let mut known = std::mem::take(&mut self.names.reified);
        let t = self.built((e, summand), &mut known, &Self::at, &make);
        self.names.reified = known;
        t
    }

    fn side(&mut self, e: Ex) -> Tm {
        (self.cut(e).map(|level| self.at(level))).unwrap_or_else(|| self.reified(e, true))
    }

    /// As a number under so many variables; of a cut, what it stands for.
    fn stated(&mut self, e: Ex, depth: u32) -> Tm {
        let make = |w: &mut Self, node: &Node, parts: &[Tm]| match node {
            Node::Num(k) => w.tc.numeral(k),
            Node::Suc(_) => w.tc.mk(Tn::Con(w.kit.suc, parts)),
            Node::Add(..) => w.call(K::Add, parts),
            _ => w.call(K::Mul, parts),
        };
        let var = |w: &mut Self, level| w.var(level, depth);
        self.built((e, true), &mut Default::default(), &var, &make)
    }

    /// The type that says it of these terms for its sides.
    fn stating(&mut self, it: Says, side: &dyn Fn(&mut Self, Ex) -> Tm) -> Tm {
        let [a, b] = [it.a, it.b].map(|e| side(self, e));
        match it.eq {
            true => self.kit.path(self.tc, a, b),
            false => self.order(a, b),
        }
    }

    /// The statements as types, each under the unknowns and those before it.
    fn types(&mut self, all: &[Says]) -> Vec<Tm> {
        let first = self.unknowns();
        let ty = |(&it, depth)| {
            self.stating(it, &|w, e| match w.cut(e) {
                Some(level) => w.var(level, depth),
                None => w.stated(e, depth),
            })
        };
        all.iter().zip(first..).map(ty).collect()
    }

    /// The claim as `a ≤ b`.
    fn sides(&mut self, claim: &Constraint, vars: &[Ex]) -> [Tm; 2] {
        let mut both = [Vec::new(), Vec::new()];
        let terms = claim.a.iter().map(|(x, k)| (Some(vars[*x]), k));
        for (x, k) in terms.chain([(None, &claim.c)]).filter(|it| !it.1.is_zero()) {
            let x = x.map(|x| self.reified(x, false));
            let t = match x.filter(|_| k.abs().is_one()) {
                Some(x) => x,
                None => {
                    let k = self.tc.numeral(&k.abs());
                    let k = self.con(NUM, &[k]);
                    x.map_or(k, |x| self.con(MUL, &[k, x]))
                }
            };
            both[usize::from(k.is_pos())].push(t);
        }
        both.map(|mut all| {
            self.tc.m.deeper();
            while all.len() > 1 {
                let pair = |it: &[Tm]| {
                    if it.len() == 2 {
                        self.con(ADD, it)
                    } else {
                        it[0]
                    }
                };
                all = all.chunks(2).map(pair).collect();
            }
            all.pop().unwrap_or_else(|| {
                let zero = self.tc.m.nat_node(0);
                self.con(NUM, &[zero])
            })
        })
    }

    /// The facts at these places with these factors, and the equations of the cuts that do not cancel.
    fn added(&mut self, says: &[Says], given: &[By], all: &[(usize, Int)]) -> Vec<Added> {
        let (mut out, mut weights) = (Vec::new(), BTreeMap::new());
        let weigh = |w: &Self, to: &mut BTreeMap<Ex, Int>, e, k: Int| {
            if w.names.holds_a_cut(e) {
                let sum = to.entry(e).or_insert(Int::ZERO);
                *sum = &*sum + &k;
            }
        };
        let way = |k: &Int| if k.is_pos() { Way::Forth } else { Way::Back };
        for (at, k) in all {
            let Says { eq, a, b } = says[*at];
            let sides = [a, b].map(|e| self.side(e));
            let (name, factor) = (if eq { way(k) } else { Way::Le }, self.tc.numeral(&k.abs()));
            out.push((name, factor, sides, given[*at]));
            weigh(self, &mut weights, a, -k);
            weigh(self, &mut weights, b, k.clone());
        }
        while let Some((e, k)) = weights.pop_last() {
            if k.is_zero() {
                continue;
            } else if let Some(level) = self.cut(e) {
                let sides = [self.at(level), self.reified(e, true)];
                out.push((way(&k), self.tc.numeral(&k.abs()), sides, By::Stays(level)));
            }
            let (parts, _, factor) = self.exs.parts(e);
            let k = times(self.tc, &k, factor.unwrap_or(&Int::ONE));
            (parts.into_iter().flatten()).for_each(|p| weigh(self, &mut weights, p, k.clone()));
        }
        out
    }

    /// ⊥, or the goal if its denial is among the facts, under so many variables. The first fact is added first.
    fn clash(&mut self, all: &[Added], rho: u32, mut depth: u32) -> Tm {
        let (former, first) = self.kit.data_of(self.tc, K::Clash, true);
        let (mut lets, mut at, mut goal) = (Vec::new(), self.var(rho, depth), None);
        let mut sum = self.tc.mk(Tn::Con(ConId(first.0 + START), &[]));
        let none = self.tc.m.nat_node(0);
        for (j, &(way, k, [a, b], by)) in all.iter().enumerate() {
            if j > 0 && j % NEST == 0 {
                lets.push([self.tc.app(former, &[at]), sum]);
                depth += 1;
                (sum, at) = (self.var(depth - 1, depth), self.var(rho, depth));
            }
            let by = match by {
                By::Var(level) => self.var(level, depth),
                By::Stays(level) => {
                    let it = self.var(level, depth + 1);
                    self.tc.mk(Tn::ExtLam(it))
                }
                By::Term(t, at) => self.tc.m.shift(t, depth - at),
                By::Denies(right) => {
                    goal = Some([k, b, right]);
                    continue;
                }
            };
            let (c, fields) = match way {
                Way::Le => (LE, &[k, a, b, by, sum][..]),
                Way::Forth => (EQ, &[k, none, a, b, by, sum][..]),
                Way::Back => (EQ, &[none, k, a, b, by, sum][..]),
            };
            sum = self.tc.mk(Tn::Con(ConId(first.0 + c), fields));
            self.tc.m.deeper();
        }
        let zero = self.zero_le();
        let no = match goal {
            Some([k, a, b]) => self.call(K::Follows, &[at, k, a, b, sum, zero]),
            None => self.call(K::Clash, &[at, sum, zero]),
        };
        self.under_lets(&lets, no)
    }

    fn under_lets(&mut self, lets: &[[Tm; 2]], body: Tm) -> Tm {
        (lets.iter().rev()).fold(body, |body, &[ty, it]| self.tc.mk(Tn::Let(ty, it, body)))
    }

    /// The unknowns by their keys, with its type: a search tree, built from its lowest level up. `unknown` gives the term for a level.
    fn environment(&mut self, unknown: &dyn Fn(&mut Self, u32) -> Tm) -> [Tm; 2] {
        let mut keys = Vec::from_iter((0..self.unknowns()).map(|l| (self.key(l), l)));
        keys.sort_unstable_by_key(|it| (it.0.trailing_zeros(), it.0));
        let (ty, leaf) = self.kit.data_of(self.tc, K::Ev, false);
        let zero = self.tc.m.nat_node(0);
        let none = self.tc.mk(Tn::Con(leaf, &[zero]));
        let (mut trees, mut last) = (Map::default(), none);
        for (key, level) in keys {
            let half = (1 << key.trailing_zeros()) / 2;
            let [l, r] = [key - half, key + half].map(|it| trees.remove(&it));
            let x = unknown(self, level);
            last = match l.or(r) {
                Some(_) => {
                    let key = self.tc.m.nat_node(key);
                    let fields = [key, x, l.unwrap_or(none), r.unwrap_or(none)];
                    self.tc.mk(Tn::Con(ConId(leaf.0 + 1), &fields))
                }
                None => self.tc.mk(Tn::Con(leaf, &[x])),
            };
            trees.insert(key, last);
        }
        [ty, last]
    }

    /// `body` stands under the unknowns, the facts and their environment; `end`, its type, under the first two.
    fn written(mut self, facts: Vec<usize>, types: &[Tm], end: Tm, body: Tm) -> Written {
        let (nat, atoms) = (self.kit.nat.1, self.names.atoms.len());
        let depth = self.unknowns() + types.len() as u32;
        let rho = self.environment(&|w, level| w.var(level, depth));
        let cuts = self.names.cuts.clone().into_iter().zip(atoms as u32..);
        let cuts = Vec::from_iter(cuts.map(|(e, depth)| [nat, self.stated(e, depth)]));
        let body = self.under_lets(&[rho], body);
        let ty = self.tc.m.out().pis(types, end);
        let body = self.tc.m.out().lams(types.len() as u32, body);
        let [ty, body] = [ty, body].map(|t| self.under_lets(&cuts, t));
        let ty = self.tc.m.out().pis(&vec![nat; atoms], ty);
        let body = self.tc.m.out().lams(atoms as u32, body);
        let term = self.tc.mk(Tn::The(ty, body));
        self.tc.m.deeper();
        let atoms = std::mem::take(&mut self.names.atoms);
        Written { term, atoms, facts }
    }
}
