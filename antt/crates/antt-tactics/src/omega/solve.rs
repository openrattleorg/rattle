// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! One attempt at one statement: what is at hand is read within the counts, sorted into groups and decided, with splits on demand.
//! A split is dropped if the proof of a case does not rest on it (Gaschnig's backjumping).

use super::Call;
use super::atoms::Is;
use super::forms::{Form, eq, le};
use super::kit::{K, Numerals};
use super::proof::{End, Node as P, Own, Pf, Refuted};
use super::read::{Atom, Stated};
use super::write::{Ex, Node, Says};
use crate::int::Int;
use crate::linear::{Answer, Constraint, decide};
use antt_values::{Cx, Map, Set, Val};
use std::rc::Rc;

/// The first counts of atoms, facts and splits: for each group, and for all that is sorted into groups.
pub const FIRST: [usize; 3] = [64, 128, 24];
const SORTED: [usize; 3] = [512, 1_024, 256];
/// The cases that are not proved at once; the groups apart from the goal's that have splits.
const CASES: usize = 128;
const GROUPS: usize = 16;
/// Two sides that multiply out alike are compared as trees up to so many nodes; a refutation names what is shared.
const AS_A_TREE: u64 = 1_000;
/// The level of the goal's denial; those of cases come after it.
const DENIED: u32 = 1;
/// After so many questions that were left open a split is still tried.
const STOPS: usize = 8;
/// The steps of one question to the solver.
pub const QUESTION: u64 = 200_000;

/// What a hypothesis gives.
#[derive(Clone)]
pub enum Gives {
    Fact(Stated, Pf),
    Sum(Rc<Sum>),
}

/// A term of a sum's type, in head form, and what each side gives under the name of its field.
pub struct Sum {
    pub on: Pf,
    pub ty: Val,
    pub sides: [(Own, Vec<Gives>); 2],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum From {
    /// the list, the goal's binders, the context
    AtHand,
    Field,
    /// of a lemma
    Instance,
}

/// It is taken or left out whole, and counts once.
#[derive(Clone)]
pub struct Hyp {
    pub gives: Gives,
    pub from: From,
}

/// The means of an attempt that concern reading and solving.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct How {
    pub products: bool,
    /// division by an unknown is read; it comes with the sums, which are taken apart whenever they are handed in
    pub sums: bool,
    /// which of the wider readings are on, 0 to 3
    pub wide: u8,
    pub past_the_counts: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stop {
    Atoms(usize),
    Facts(usize),
    /// that the goal brings
    Splits(usize),
    Cases(usize),
    /// of one question to the solver
    Steps(u64),
}

/// What an attempt has read, for a refusal and for the choice of the next means.
#[derive(Clone, Default)]
pub struct Seen {
    pub read: usize,
    pub from_fields: usize,
    pub instances: usize,
    pub splits: usize,
    pub apart: usize,
    pub untried: usize,
    pub beyond: usize,
    pub a_product_was_left: bool,
    /// all atoms that were read, the goal's first, in the order met
    pub atoms: Vec<Atom>,
    /// what a further means could serve: a product or a numeral's power at a successor; a division by an unknown
    pub met_a_product: bool,
    pub met_a_division: bool,
}

pub enum Came {
    Proof(Pf),
    /// the atoms of the goal's group that a text has written, in the order met, with values
    Fails(Vec<(Atom, Int)>, Box<Seen>),
    Stopped(Stop, Box<Seen>),
}

/// A hypothesis as it is read.
struct Read<'x> {
    hyp: &'x Hyp,
    atoms: Rc<[Atom]>,
    /// its own facts and splits
    own: [usize; 2],
}

/// What has been let in under some counts.
#[derive(Default)]
struct Room {
    atoms: Set<Atom>,
    taken: [usize; 3],
}

#[derive(Clone)]
enum Split {
    Op(Atom),
    Apart([Val; 2], [Ex; 2], Pf),
    Sum(Rc<Sum>),
}

/// The question about one group, in the case at hand. A *level* counts the binders on the way to the case; what rests on none has level 0.
struct Run {
    cx: Cx,
    how: How,
    rows: Vec<Constraint>,
    facts: Vec<(Says, Pf, u32)>,
    unknown_of: Map<Atom, usize>,
    unknowns: Rc<Vec<Ex>>,
    /// the atoms whose facts and splits have been taken
    active: Vec<Atom>,
    is_active: Set<Atom>,
    brought: Set<Says>,
    /// with its level, and whether it has been made on the way here
    splits: Vec<(Split, u32, bool)>,
    /// a proof of ⊥ among the facts
    absurd: Option<(Pf, u32)>,
    made: usize,
    /// the questions that the solver has left open
    stops: usize,
    /// the goal, if it is an equation: it fails either way
    equation: Option<Says>,
}

/// The values of a run's unknowns, and of atoms that follow from them.
struct Values(Vec<Int>, Map<Atom, Int>);

enum Found {
    /// with the levels on which it rests, sorted
    Proof(Pf, Vec<u32>),
    Values(Values),
    Stopped(Stop),
}

impl Run {
    fn new(cx: Cx, how: How) -> Run {
        Run {
            cx,
            how,
            rows: Vec::new(),
            facts: Vec::new(),
            unknown_of: Map::default(),
            unknowns: Rc::default(),
            active: Vec::new(),
            is_active: Set::default(),
            brought: Set::default(),
            splits: Vec::new(),
            absurd: None,
            made: 0,
            stops: 0,
            equation: None,
        }
    }

    fn mark(&self) -> [usize; 3] {
        [self.rows.len(), self.active.len(), self.splits.len()]
    }

    fn back_to(&mut self, [rows, active, splits]: [usize; 3]) {
        self.rows.truncate(rows);
        (self.facts.drain(rows..)).for_each(|it| _ = self.brought.remove(&it.0));
        (self.active.drain(active..)).for_each(|it| _ = self.is_active.remove(&it));
        self.splits.truncate(splits);
        self.absurd = None;
    }
}

fn root(of: &mut [usize], mut k: usize) -> usize {
    while of[k] != k {
        of[k] = of[of[k]];
        k = of[k];
    }
    k
}

impl Call<'_, '_, '_> {
    fn both_numbers(&mut self, cx: Cx, [a, b]: [Val; 2], how: How) -> [Ex; 2] {
        [a, b].map(|v| self.number(cx, v, how.products))
    }

    /// What the statement says of its sides; of a denied equation, the equation.
    fn as_said(&mut self, cx: Cx, it: Stated, how: How) -> Option<Says> {
        let (Stated::Le(a, b) | Stated::Eq(a, b) | Stated::NotLe(a, b) | Stated::NotEq(a, b)) = it
        else {
            return None;
        };
        let [a, b] = self.both_numbers(cx, [a, b], how);
        Some(match it {
            Stated::Le(..) | Stated::NotLe(..) => le(a, b),
            _ => eq(a, b),
        })
    }

    /// `b < a`
    pub fn above(&mut self, a: Ex, b: Ex) -> Says {
        let next = self.numeral(b).map(|n| Node::Num(n + &Int::ONE));
        le(self.ex(next.unwrap_or(Node::Suc(b))), a)
    }

    /// Its atoms, those of all sides of a sum too, and its own facts and splits.
    fn read<'x>(&mut self, cx: Cx, hyp: &'x Hyp, how: How) -> Read<'x> {
        let (mut todo, mut own, mut all) = (vec![&hyp.gives], [0; 2], Vec::new());
        while let Some(next) = todo.pop() {
            match next {
                Gives::Fact(it, _) => {
                    own[usize::from(matches!(it, Stated::NotEq(..)))] += 1;
                    let says = self.as_said(cx, *it, how);
                    all.extend(says.map(|it| self.closure(cx, it, how)));
                }
                Gives::Sum(sum) => {
                    own[1] += 1;
                    todo.extend(sum.sides.iter().flat_map(|it| &it.1).rev());
                }
            }
        }
        let atoms = match all.len() {
            1 => all.swap_remove(0),
            _ => Rc::from(all.concat()),
        };
        self.toil(1 + atoms.len() as u64 / 2);
        Read { hyp, atoms, own }
    }

    /// Lets it in, unless it passes one of the counts: that one's place.
    fn let_in(
        &mut self,
        (cx, how): (Cx, How),
        room: &mut Room,
        (atoms, own): (&[Atom], [usize; 2]),
        most: [usize; 3],
    ) -> Result<(), usize> {
        let (mut taken, mut new) = (room.taken, Vec::new());
        (taken[1], taken[2]) = (taken[1] + own[0], taken[2] + own[1]);
        for &x in atoms {
            if room.atoms.insert(x) {
                new.push(x);
                let brings = self.brought_by(cx, x, how);
                // (a product that is multiplied out counts by its monomials, and a remainder's facts are its quotient's)
                let (whole, twice) = match self.class(x).is {
                    Is::Op(K::Mul, ..) => (how.products, false),
                    Is::Op(K::Mod, ..) => (false, true),
                    _ => (false, false),
                };
                taken[0] += usize::from(!whole);
                taken[1] += if twice { 0 } else { brings.facts.len() };
                taken[2] += usize::from(brings.cases.is_some());
            }
        }
        let passed = (0..3).find(|&k| taken[k] > most[k]);
        match passed.filter(|_| !how.past_the_counts) {
            Some(k) => {
                new.iter().for_each(|it| _ = room.atoms.remove(it));
                Err(k)
            }
            None => {
                room.taken = taken;
                Ok(())
            }
        }
    }

    /// A proof that needs no hypothesis, no split and no solver.
    pub fn at_sight(&mut self, cx: Cx, it: Stated) -> Option<Pf> {
        let how = How::default();
        let says = self.as_said(cx, it, how)?;
        let form = self.form(says);
        let signs = |sign: i32| form.a.iter().all(|it| it.1.signum() == sign);
        let holds = match it {
            Stated::Le(..) => signs(1) && !form.c.is_neg(),
            Stated::Eq(..) => form.a.is_empty() && form.c.is_zero(),
            Stated::NotLe(..) => signs(-1) && form.c.is_neg(),
            _ => false,
        };
        match holds.then(|| self.attempt(cx, it, &[], how))? {
            Came::Proof(it) => Some(it),
            _ => None,
        }
    }

    /// A proof of the statement. `hyps` stand in the order in which they are to be read.
    pub fn attempt(&mut self, cx: Cx, it: Stated, hyps: &[Hyp], how: How) -> Came {
        self.known.atoms.writes = false;
        let (goal, mut seen) = (self.as_said(cx, it, how), Box::<Seen>::default());
        if let (Stated::Eq(a, _), Some(says)) = (it, goal) {
            let form = self.form(says);
            if says.a == says.b {
                let a = self.written_number(cx, a);
                return Came::Proof(self.pf(P::Refl(a)));
            } else if form.a.is_empty()
                && form.c.is_zero()
                && [says.a, says.b]
                    .iter()
                    .all(|&e| self.extent(e)[0] <= AS_A_TREE)
            {
                return Came::Proof(self.pf(P::Same(says.a, says.b)));
            }
        }
        if let (Stated::Le(_, b), Some(says)) = (it, goal)
            && let Some(proof) = self.above_a_numeral(cx, says, b)
        {
            return Came::Proof(proof);
        }
        let of_the_goal = goal.map_or(Rc::from([]), |it| self.closure(cx, it, how));
        let (mut first, mut sorted) = (Room::default(), Room::default());
        let own = (&*of_the_goal, [usize::from(goal.is_some()), 0]);
        if let Err(k) = self.let_in((cx, how), &mut first, own, FIRST) {
            seen.atoms = of_the_goal.to_vec();
            let stop = [Stop::Atoms, Stop::Facts, Stop::Splits][k](FIRST[k]);
            return Came::Stopped(stop, self.seen(cx, seen, how));
        }
        _ = self.let_in((cx, how), &mut sorted, own, SORTED);
        let mut read = Vec::new();
        for hyp in hyps {
            if let Gives::Fact(its, proof) = hyp.gives
                && std::mem::discriminant(&its) == std::mem::discriminant(&it)
                && self.as_said(cx, its, how) == goal
            {
                return Came::Proof(proof);
            }
            let it = self.read(cx, hyp, how);
            match self.let_in((cx, how), &mut sorted, (&it.atoms, it.own), SORTED) {
                Ok(()) => read.push(it),
                Err(_) => seen.beyond += 1,
            }
        }
        let groups = self.groups(&of_the_goal, &read);
        let (mut rooms, mut taken) = (vec![first], vec![Vec::new()]);
        let mut met = Set::from_iter(of_the_goal.iter().copied());
        seen.atoms = of_the_goal.to_vec();
        for (it, group) in read.iter().zip(groups) {
            if group == rooms.len() {
                rooms.push(Room::default());
                taken.push(Vec::new());
            }
            let its = (&*it.atoms, it.own);
            if (self.let_in((cx, how), &mut rooms[group], its, FIRST)).is_err() {
                seen.beyond += 1;
                continue;
            }
            taken[group].push(it);
            seen.read += 1;
            seen.from_fields += usize::from(it.hyp.from == From::Field);
            seen.instances += usize::from(it.hyp.from == From::Instance);
            seen.apart += usize::from(group > 0);
            seen.atoms
                .extend(it.atoms.iter().filter(|x| met.insert(**x)));
        }
        // (what is false with no atom needs no case; a group may have lost all that it had)
        for one in (taken.iter().skip(1).flatten()).filter(|it| it.atoms.is_empty()) {
            let mut alone = Run::new(cx, how);
            self.take_in(&mut alone, &one.hyp.gives, 0);
            if let Found::Proof(no, _) = self.refute(&mut alone, DENIED + 1) {
                return Came::Proof(self.by_absurdity(cx, it, no));
            }
        }
        let mut run = Run::new(cx, how);
        self.numbered(&mut run, &of_the_goal, &taken[0]);
        let failed = match self.of_the_goal(&mut run, (it, goal), &taken[0]) {
            Found::Proof(it, _) => return Came::Proof(it),
            failed => failed,
        };
        seen.splits = run.made;
        let mut with_splits = 0;
        let apart = rooms.iter().zip(&taken).skip(1);
        for (room, hyps) in apart.filter(|it| !it.0.atoms.is_empty()) {
            with_splits += usize::from(room.taken[2] > 0);
            if room.taken[2] > 0 && with_splits > GROUPS && !how.past_the_counts {
                seen.untried += 1;
                continue;
            }
            let mut apart = Run::new(cx, how);
            self.numbered(&mut apart, &[], hyps);
            hyps.iter()
                .for_each(|it| self.take_in(&mut apart, &it.hyp.gives, 0));
            match self.refute(&mut apart, DENIED + 1) {
                Found::Proof(no, _) => return Came::Proof(self.by_absurdity(cx, it, no)),
                Found::Values(_) => {}
                Found::Stopped(_) => seen.untried += 1,
            }
        }
        match failed {
            Found::Values(mut values) => {
                let ours = |x: &&Atom| rooms[0].atoms.contains(x) && !self.class(**x).own;
                let shown = Vec::from_iter(seen.atoms.iter().filter(ours).copied());
                let value = |x| (x, self.value_shown(&run, &mut values, x));
                let shown = shown.into_iter().map(value).collect();
                Came::Fails(shown, self.seen(cx, seen, how))
            }
            Found::Stopped(stop) => Came::Stopped(stop, self.seen(cx, seen, how)),
            Found::Proof(..) => unreachable!("it was returned"),
        }
    }

    /// An order from 0 up, or between two numerals, by the native comparison.
    fn above_a_numeral(&mut self, cx: Cx, it: Says, above: Val) -> Option<Pf> {
        let a = self.numeral(it.a)?.clone();
        if a.is_zero() {
            let (zero_le, b) = (
                self.tc.m.data(self.kit.le.0).first_con,
                self.written_number(cx, above),
            );
            return Some(self.pf(P::Con(zero_le, b)));
        }
        let b = self.numeral(it.b).filter(|b| a <= **b)?.clone();
        let [a, b] = [&a - &Int::ONE, b].map(|n| self.tc.numeral(&n));
        let proof = self.kit.below(self.tc, a, b);
        Some(self.pf(P::Tm(proof, 0)))
    }

    /// The group of each hypothesis, numbered as they are met; the goal's is 0. A goal with no atom joins the nearest hypothesis that has one.
    fn groups(&mut self, goal: &[Atom], read: &[Read]) -> Vec<usize> {
        let (mut of, mut first) = (Vec::from_iter(0..=read.len()), Map::default());
        let all = [goal].into_iter().chain(read.iter().map(|it| &*it.atoms));
        for (k, atoms) in all.enumerate() {
            for &x in atoms {
                let other = *first.entry(x).or_insert(k);
                let (a, b) = (root(&mut of, k), root(&mut of, other));
                of[a.max(b)] = a.min(b);
            }
        }
        if let Some(k) =
            (read.iter().position(|it| !it.atoms.is_empty())).filter(|_| goal.is_empty())
        {
            of[k + 1] = 0;
        }
        let mut numbers = Map::from_iter([(0, 0)]);
        let number = |k| {
            let next = numbers.len();
            *numbers.entry(root(&mut of, k)).or_insert(next)
        };
        (1..=read.len()).map(number).collect()
    }

    /// Notes what a further means could serve.
    fn seen(&mut self, cx: Cx, mut seen: Box<Seen>, how: How) -> Box<Seen> {
        for x in seen.atoms.clone() {
            let wants = self.wants_a_reading(cx, x);
            seen.met_a_product |= wants[0];
            (0..3).for_each(|k| self.later.met_for_wide[k] |= wants[k + 1]);
            match self.class(x).is {
                Is::Op(K::Div | K::Mod, _, b) => {
                    let by = self.number(cx, b, false);
                    seen.met_a_division |= self.numeral(by).is_none_or(Int::is_zero);
                }
                Is::Op(K::Mul, ..) if how.products => {
                    seen.a_product_was_left |= self.multiplied(cx, x).is_none();
                }
                _ => {}
            }
        }
        (seen.atoms).retain(|&x| !matches!(self.class(x).is, Is::Monomial(_)));
        seen
    }

    /// What a product multiplies out to, if it is not left whole.
    fn multiplied(&mut self, cx: Cx, x: Atom) -> Option<Ex> {
        let e = self.number(cx, self.writings(x)[0], true);
        (*self.known.exs.node(e) != Node::At(x.0)).then_some(e)
    }

    fn by_absurdity(&mut self, cx: Cx, goal: Stated, no: Pf) -> Pf {
        match goal {
            Stated::Absurd => self.pf(P::Ends(None, no)),
            Stated::Le(a, b) => self.by_contradiction(cx, [a, b], None, no),
            Stated::Eq(a, b) => {
                let sides = [a, b].map(|v| self.written_number(cx, v));
                let both = [self.pf(P::Equal(sides)), self.pf(P::Ends(None, no))];
                self.by(K::FromFalse, &both)
            }
            Stated::NotLe(..) | Stated::NotEq(..) => {
                let (name, no) = (self.own().0, self.pf(P::Ends(None, no)));
                self.pf(P::Lam(name, no))
            }
        }
    }

    fn by_contradiction(&mut self, cx: Cx, to: [Val; 2], by: Option<(Own, Says)>, no: Pf) -> Pf {
        let end = End {
            sides: to.map(|v| self.written_number(cx, v)),
            denied: by.map_or_else(|| self.own().0, |it| it.0),
            says: by.map(|it| it.1),
        };
        self.pf(P::Ends(Some(end), no))
    }

    /// The goal is denied at level 1.
    fn of_the_goal(
        &mut self,
        run: &mut Run,
        goal: (Stated, Option<Says>),
        hyps: &[&Read],
    ) -> Found {
        let (cx, mut ways) = (run.cx, Vec::new());
        let denials = match goal {
            (Stated::Le(..), Some(it)) => vec![self.above(it.a, it.b)],
            (Stated::Eq(..), Some(it)) => vec![self.above(it.a, it.b), self.above(it.b, it.a)],
            (_, it) => Vec::from_iter(it),
        };
        run.equation = goal.1.filter(|_| denials.len() == 2);
        let names = Vec::from_iter(denials.iter().map(|_| self.own()));
        if let (Some(&first), Some(name)) = (denials.first(), names.first()) {
            self.take_fact(run, first, name.1, DENIED);
        }
        hyps.iter()
            .for_each(|it| self.take_in(run, &it.hyp.gives, 0));
        let deny = |it: &mut Self, run: &mut Run, k: usize| {
            let form = it.form(denials[k]);
            run.rows[0] = it.row(run, &form, false);
            run.facts[0] = (denials[k], names[k].1, DENIED);
        };
        let mut asked = vec![self.ask(run)];
        // (an equation may fail the other way at once)
        if denials.len() == 2 && asked[0].is_err() {
            deny(self, run, 1);
            match self.ask(run) {
                Ok(failed @ Found::Values(_)) => return failed,
                other => asked.push(other),
            }
        }
        let mut asked = asked.into_iter();
        for k in 0..denials.len().max(1) {
            if denials.len() == 2 {
                deny(self, run, k);
            }
            let next = asked.next().unwrap_or_else(|| self.ask(run));
            match next.unwrap_or_else(|split| self.split(run, split, DENIED + 1)) {
                Found::Proof(no, on) if !on.contains(&DENIED) => {
                    return Found::Proof(self.by_absurdity(cx, goal.0, no), on);
                }
                Found::Proof(no, _) => ways.push(no),
                failed => return failed,
            }
        }
        let proof = match goal.0 {
            Stated::Le(a, b) => {
                self.by_contradiction(cx, [a, b], goal.1.map(|it| (names[0].0, it)), ways[0])
            }
            Stated::Eq(a, b) => {
                let there = goal.1.map(|it| (names[0].0, le(it.a, it.b)));
                let there = self.by_contradiction(cx, [a, b], there, ways[0]);
                let back = goal.1.map(|it| (names[1].0, le(it.b, it.a)));
                let back = self.by_contradiction(cx, [b, a], back, ways[1]);
                let [a, b] = [a, b].map(|v| self.written_number(cx, v));
                self.by(K::BothWays, &[a, b, there, back])
            }
            _ => {
                let no = self.pf(P::Ends(None, ways[0]));
                self.pf(P::Lam(names[0].0, no))
            }
        };
        Found::Proof(proof, Vec::new())
    }

    /// The solver makes the last unknowns least, so what follows from other atoms goes first.
    fn numbered(&mut self, run: &mut Run, goal: &[Atom], hyps: &[&Read]) {
        for plain in [false, true] {
            for &x in goal.iter().chain(hyps.iter().flat_map(|it| &*it.atoms)) {
                if matches!(self.class(x).is, Is::Plain) == plain {
                    self.unknown_of(run, x);
                }
            }
        }
    }

    fn unknown_of(&mut self, run: &mut Run, x: Atom) -> usize {
        if let Some(&known) = run.unknown_of.get(&x) {
            return known;
        }
        Rc::make_mut(&mut run.unknowns).push(self.unknown(x));
        run.unknown_of.insert(x, run.unknowns.len() - 1);
        run.unknowns.len() - 1
    }

    fn row(&mut self, run: &mut Run, form: &Form, eq: bool) -> Constraint {
        self.toil(1 + form.a.len() as u64 / 2);
        let at = |(x, k): &(Atom, Int)| (self.unknown_of(run, *x), k.clone());
        let mut a = Vec::from_iter(form.a.iter().map(at));
        a.sort_unstable_by_key(|it| it.0);
        let c = form.c.clone();
        Constraint { c, a, eq }
    }

    fn push(&mut self, run: &mut Run, says: Says, proof: Pf, level: u32) {
        let form = self.form(says);
        let row = self.row(run, &form, says.eq);
        run.rows.push(row);
        run.facts.push((says, proof, level));
    }

    fn take_fact(&mut self, run: &mut Run, says: Says, proof: Pf, level: u32) {
        let atoms = self.closure(run.cx, says, run.how);
        self.push(run, says, proof, level);
        self.take_atoms(run, &atoms);
    }

    /// What they bring rests on no binder.
    fn take_atoms(&mut self, run: &mut Run, atoms: &[Atom]) {
        for &x in atoms {
            if run.is_active.insert(x) {
                self.unknown_of(run, x);
                run.active.push(x);
                let brings = self.brought_by(run.cx, x, run.how);
                for &(says, proof) in &brings.facts {
                    if run.brought.insert(says) {
                        self.push(run, says, proof, 0);
                    }
                }
                if brings.cases.is_some() {
                    run.splits.push((Split::Op(x), 0, false));
                }
            }
        }
    }

    fn take_in(&mut self, run: &mut Run, it: &Gives, level: u32) {
        let (cx, how) = (run.cx, run.how);
        let (stated, proof) = match it {
            Gives::Sum(sum) => return run.splits.push((Split::Sum(sum.clone()), level, false)),
            Gives::Fact(stated, proof) => (*stated, *proof),
        };
        let Some(says) = self.as_said(cx, stated, how) else {
            run.absurd = run.absurd.or(Some((proof, level)));
            return;
        };
        match stated {
            Stated::NotLe(a, b) => {
                let [a, b] = [a, b].map(|v| self.written_number(cx, v));
                let (says, proof) = (
                    self.above(says.a, says.b),
                    self.by(K::NotLe, &[a, b, proof]),
                );
                self.take_fact(run, says, proof, level);
            }
            Stated::NotEq(a, b) => {
                let atoms = self.closure(cx, says, how);
                self.take_atoms(run, &atoms);
                let split = Split::Apart([a, b], [says.a, says.b], proof);
                run.splits.push((split, level, false));
            }
            _ => self.take_fact(run, says, proof, level),
        }
    }

    /// A proof of ⊥ in the case at hand, whose binders get levels from `level` on.
    fn refute(&mut self, run: &mut Run, level: u32) -> Found {
        self.tc.m.deeper();
        (self.ask(run)).unwrap_or_else(|split| self.split(run, split, level))
    }

    /// What the solver says of the case at hand. `Err`: the split to make, and whether its second case goes first.
    fn ask(&mut self, run: &mut Run) -> Result<Found, (usize, bool)> {
        if let Some((no, on)) = run.absurd {
            return Ok(Found::Proof(self.pf(P::Closes(no)), vec![on]));
        }
        let holds =
            |it: &Constraint| it.a.is_empty() && (it.c.is_zero() || !it.eq && it.c.is_pos());
        if run.splits.is_empty() && run.rows.iter().all(holds) {
            let zeros = vec![Int::ZERO; run.unknowns.len()];
            return Ok(Found::Values(Values(zeros, Map::default())));
        }
        self.toil(run.rows.len() as u64);
        let room = self.tc.more(self.tc.room());
        let most = match run.how.past_the_counts {
            true => self.tc.more(QUESTION).max(room / 2),
            false => self.tc.more(QUESTION),
        };
        let (answer, spent) = decide(&run.rows, run.unknowns.len(), most.min(room + 1));
        self.tc.spend(spent.steps);
        match answer {
            Answer::Refuted(by) => {
                let fact = |k: usize| (k, run.facts[k].0, run.facts[k].1);
                let facts = Vec::from_iter(by.rows_used().into_iter().map(fact));
                let mut on = Vec::from_iter(facts.iter().map(|it| run.facts[it.0].2));
                on.sort_unstable();
                on.dedup();
                let unknowns = run.unknowns.clone();
                let it = Refuted {
                    by,
                    facts,
                    unknowns,
                };
                let no = self.pf(P::Refuted(Rc::new(it)));
                Ok(Found::Proof(self.pf(P::Closes(no)), on))
            }
            Answer::Values(values) => {
                let mut values = Values(values, Map::default());
                if let Some(it) = self.broken(run, &mut values)
                    && !self.hold_anew(run, &mut values)
                {
                    return Err(it);
                }
                for x in &run.active {
                    values.1.insert(*x, values.0[run.unknown_of[x]].clone());
                }
                Ok(Found::Values(values))
            }
            Answer::Stopped => {
                run.stops += 1;
                let is_a_sum = |it: &(Split, u32, bool)| !it.2 && matches!(it.0, Split::Sum(_));
                let first = run.splits.iter().position(is_a_sum);
                let first = first.or_else(|| run.splits.iter().position(|it| !it.2));
                match first.filter(|_| run.stops <= STOPS) {
                    Some(k) => Err((k, false)),
                    None => Ok(Found::Stopped(Stop::Steps(most))),
                }
            }
        }
    }

    fn split(&mut self, run: &mut Run, (k, second_first): (usize, bool), level: u32) -> Found {
        self.tc.m.meter.probe();
        if run.made >= CASES && !run.how.past_the_counts {
            return Found::Stopped(Stop::Cases(CASES));
        }
        run.made += 1;
        let (cx, (split, from, _)) = (run.cx, run.splits[k].clone());
        let (mut cases, mut on) = ([None; 2], vec![from]);
        for j in if second_first { [1, 0] } else { [0, 1] } {
            let (mark, mut names) = (run.mark(), Vec::new());
            let handed = match &split {
                Split::Op(x) => (self.brought_by(cx, *x, run.how).cases.as_ref())
                    .map_or(Vec::new(), |it| it.2[j].clone()),
                Split::Apart(_, sides, _) => vec![self.above(sides[1 - j], sides[j])],
                Split::Sum(sum) => {
                    (sum.sides[j].1.iter()).for_each(|it| self.take_in(run, it, level));
                    Vec::new()
                }
            };
            for says in handed {
                let (name, proof) = self.own();
                names.push(name);
                self.take_fact(run, says, proof, level);
            }
            run.splits[k].2 = true;
            let found = self.refute(run, level + 1);
            run.splits[k].2 = false;
            run.back_to(mark);
            match found {
                Found::Proof(no, its) if its.contains(&level) => {
                    on.extend(its.into_iter().filter(|&it| it != level));
                    let bound = |body, name| self.pf(P::Lam(name, body));
                    cases[j] = Some(names.into_iter().rev().fold(no, bound));
                }
                found => return found,
            }
        }
        on.sort_unstable();
        on.dedup();
        let [a, b] = cases.map(|it| it.expect("each case is closed"));
        let goal = self.pf(P::End);
        let (k, numbers, denied) = match split {
            Split::Sum(sum) => {
                let cases = [(sum.sides[0].0, a), (sum.sides[1].0, b)];
                return Found::Proof(self.pf(P::Cases(sum.ty, goal, cases, sum.on)), on);
            }
            Split::Apart(sides, _, denied) => (K::NeCases, sides.to_vec(), Some(denied)),
            Split::Op(x) => {
                let brings = self.brought_by(cx, x, run.how);
                let (k, numbers, _) = brings.cases.as_ref().expect("an operation with cases");
                (*k, numbers.clone(), None)
            }
        };
        let mut args = Vec::from_iter(numbers.into_iter().map(|v| self.written_number(cx, v)));
        args.extend([goal].into_iter().chain(denied).chain([a, b]));
        Found::Proof(self.by(k, &args), on)
    }

    fn value_of(&self, run: &Run, values: &Values, x: Atom) -> Int {
        match run.is_active.contains(&x) {
            true => values.0[run.unknown_of[&x]].clone(),
            false => values.1.get(&x).cloned().unwrap_or(Int::ZERO),
        }
    }

    fn at_the_values(&mut self, run: &Run, values: &Values, it: Says) -> Int {
        let form = self.form(it);
        self.toil(1 + form.a.len() as u64 / 4);
        let add = |sum: Int, (x, k): &(Atom, Int)| {
            let value = self.value_of(run, values, *x);
            if value.is_zero() {
                return sum;
            }
            self.pays_for(k, &value);
            &sum + &(k * &value)
        };
        form.a.iter().fold(form.c.clone(), add)
    }

    fn holds(&mut self, run: &Run, values: &Values, it: Says) -> bool {
        let sum = self.at_the_values(run, values, it);
        sum.is_zero() || !it.eq && sum.is_pos()
    }

    /// What an operation comes to at the values of its operands.
    fn comes_to(&mut self, run: &Run, values: &Values, x: Atom) -> Option<Int> {
        let (cx, how, zero) = (run.cx, run.how, self.ex(Node::Num(Int::ZERO)));
        let of = |it: &mut Self, v| {
            let e = it.number(cx, v, how.products);
            it.at_the_values(run, values, le(zero, e))
        };
        match self.class(x).is {
            Is::Op(K::Mul | K::Pow, ..) | Is::Monomial(_) => None,
            Is::Op(op, a, b) => {
                let brings = self.brought_by(cx, x, how);
                (brings.cases.is_some() || !brings.facts.is_empty()).then_some(())?;
                let (a, b) = (of(self, a), of(self, b));
                Some(self.worked_out(op, &a, &b))
            }
            Is::Plain | Is::Pred(_) => {
                let a = self.brought_by(cx, x, how).cases.as_ref()?.1[0];
                Some((&of(self, a) - &Int::ONE).max(Int::ZERO))
            }
        }
    }

    /// Whether all rows hold with this value for the unknown; if so, it is put in.
    fn moves(&mut self, run: &Run, values: &mut Values, x: usize, to: Int) -> bool {
        let was = std::mem::replace(&mut values.0[x], to);
        let names = |row: &&Constraint| row.a.binary_search_by_key(&x, |it| it.0).is_ok();
        self.toil(run.rows.len() as u64 / 4);
        for (k, _) in run.rows.iter().enumerate().filter(|it| names(&it.1)) {
            if !self.holds(run, values, run.facts[k].0) {
                values.0[x] = was;
                return false;
            }
        }
        true
    }

    /// The first split whose cases all fail at the values, and whether its second case goes first. An operation's value is mended where
    /// nothing stands against it.
    fn broken(&mut self, run: &Run, values: &mut Values) -> Option<(usize, bool)> {
        let open = |it: &(usize, &(Split, u32, bool))| !it.1.2;
        let (mut broken, mut beneath) = (None, Map::default());
        for (k, it) in run.splits.iter().enumerate().filter(open) {
            let Split::Op(x) = it.0 else { continue };
            let brings = self.brought_by(run.cx, x, run.how);
            let (by, _, cases) = brings.cases.as_ref().expect("an operation with cases");
            let holds =
                |it: &mut Self, case: &[Says]| case.iter().all(|s| it.holds(run, values, *s));
            if cases.iter().any(|case| holds(self, case)) {
                continue;
            }
            let second_first = !holds(self, &cases[0][..1]);
            let mended = *by != K::ModCases && {
                let to = self.comes_to(run, values, x).expect("an operation");
                self.moves(run, values, run.unknown_of[&x], to)
            };
            if mended {
                beneath.insert(x, (k, second_first));
            } else if broken.is_none() {
                // (of a nest the innermost goes first, so that one of its cases is short)
                let me = self.ex(Node::At(x.0));
                let nest = self.closure(run.cx, le(me, me), run.how);
                let inner = nest.iter().find_map(|it| beneath.get(it));
                broken = Some(inner.copied().unwrap_or((k, second_first)));
            }
        }
        broken.or_else(|| {
            let mut others = run.splits.iter().enumerate().filter(open);
            let it = others.find(|it| match &it.1.0 {
                Split::Op(_) => false,
                Split::Apart(_, [a, b], _) => self.holds(run, values, eq(*a, *b)),
                Split::Sum(sum) => !self.a_side_holds(run, values, sum),
            });
            it.map(|it| (it.0, false))
        })
    }

    /// Whether all that rests on no case holds once each operation has the value that it comes to.
    fn hold_anew(&mut self, run: &Run, values: &mut Values) -> bool {
        for &x in &run.active {
            if let Some(value) = self.comes_to(run, values, x) {
                values.0[run.unknown_of[&x]] = value;
            }
        }
        values.1.clear();
        let fact = |it: &(Says, Pf, u32)| match run.equation.filter(|_| it.2 == DENIED) {
            Some(goal) => !self.holds(run, values, goal),
            None => it.2 > DENIED || self.holds(run, values, it.0),
        };
        run.facts.iter().all(fact)
            && (run.splits.iter().filter(|it| it.1 <= DENIED)).all(|it| match &it.0 {
                Split::Op(_) => true,
                Split::Apart(_, [a, b], _) => !self.holds(run, values, eq(*a, *b)),
                Split::Sum(sum) => self.a_side_holds(run, values, sum),
            })
    }

    /// An atom that only the sides name gets the value that it comes to.
    fn a_side_holds(&mut self, run: &Run, values: &mut Values, sum: &Sum) -> bool {
        self.tc.m.meter.probe();
        sum.sides.iter().any(|side| {
            side.1.iter().all(|it| match it {
                Gives::Sum(sum) => self.a_side_holds(run, values, sum),
                Gives::Fact(stated, _) => {
                    let Some(says) = self.as_said(run.cx, *stated, run.how) else {
                        return false;
                    };
                    let atoms = self.closure(run.cx, says, run.how);
                    let idle = atoms.iter().filter(|x| !run.is_active.contains(x));
                    let mut brought = Vec::new();
                    for &x in idle {
                        let value = self.comes_to(run, values, x).unwrap_or(Int::ZERO);
                        values.1.insert(x, value);
                        let brings = self.brought_by(run.cx, x, run.how);
                        brought.extend(brings.facts.iter().map(|it| it.0));
                    }
                    let denied = matches!(stated, Stated::NotLe(..) | Stated::NotEq(..));
                    self.holds(run, values, says) != denied
                        && brought.into_iter().all(|it| self.holds(run, values, it))
                }
            })
        })
    }

    fn value_shown(&mut self, run: &Run, values: &mut Values, x: Atom) -> Int {
        let whole = run.how.products && matches!(self.class(x).is, Is::Op(K::Mul, ..));
        match whole.then(|| self.multiplied(run.cx, x)).flatten() {
            Some(e) => {
                let zero = self.ex(Node::Num(Int::ZERO));
                self.at_the_values(run, values, le(zero, e))
            }
            None if values.1.contains_key(&x) => self.value_of(run, values, x),
            None => {
                let value = self.comes_to(run, values, x).unwrap_or(Int::ZERO);
                values.1.entry(x).or_insert(value).clone()
            }
        }
    }
}
