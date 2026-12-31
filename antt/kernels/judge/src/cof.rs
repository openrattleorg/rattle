// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Cofibrations. Nothing is ever assumed: a hypothesis is split into clauses, and the solution of each is substituted
//! into what is in hand. So a cofibration holds exactly when it is `TOP`.

use crate::globals::{ItemId, SymId};
use crate::hash::{Map, Set};
use crate::held::Held;
use crate::limit::{Limit, limit};
use crate::machine::Machine;
use crate::reads::Read;
use crate::value::*;

/// Dimensions for dimension variables, ⊤ for cofibration variables, and more symbols that hold.
/// The object is [symbols, (variable, image)…], in the order of the variables.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Subst {
    pub(crate) word: Val,
    /// the flags of the values that it may change
    pub(crate) dom: u64,
}

impl Subst {
    pub const ID: Subst = Subst {
        word: Val::NONE,
        dom: 0,
    };
}

/// How many atoms the clauses under way may hold; a quarter of it, how many clauses there may be.
const MOST: usize = 1 << 22;

enum Cof {
    Known(bool),
    Var(Atom),
    Sym(SymId),
    Eq(Val, Val),
    And(Val, Val),
    Or(Val, Val),
}

/// A conjunction of atoms, solved: each class of dimensions goes to its endpoint or to its least variable.
#[derive(Clone, Default)]
struct Clause {
    /// in the order of the variables
    map: Vec<(Atom, Val)>,
    /// some variable goes to a variable
    linked: bool,
    symbols: Vec<SymId>,
    seen: Set<Val>,
}

impl Clause {
    fn image(&self, x: Atom) -> Option<Val> {
        let at = self.map.binary_search_by_key(&x, |e| e.0);
        at.ok().map(|at| self.map[at].1)
    }

    fn send(&mut self, x: Atom, to: Val) {
        match self.map.binary_search_by_key(&x, |e| e.0) {
            Ok(at) => assert!(self.map[at].1 == to),
            Err(at) => self.map.insert(at, (x, to)),
        }
    }

    fn dim(&self, r: Val) -> Val {
        let image = r.atom().and_then(|x| self.image(x)).unwrap_or(r);
        assert!(image.tag() == Tag::Dim);
        image
    }

    /// False if the clause has become inconsistent.
    fn equate(&mut self, r: Val, s: Val) -> bool {
        let (r, s) = (self.dim(r), self.dim(s));
        let (to, from) = if r.payload() < s.payload() {
            (r, s)
        } else {
            (s, r)
        };
        let Some(x) = from.atom().filter(|_| r != s) else {
            return r == s;
        };
        if self.linked {
            let class = self.map.iter_mut().filter(|e| e.1 == from);
            class.for_each(|e| e.1 = to);
        }
        self.linked |= to.atom().is_some();
        self.send(x, to);
        true
    }
}

impl<'h> Machine<'h> {
    fn cof_view(&self, c: Val) -> Cof {
        match c.as_imm() {
            Some((Imm::CofVar, x)) => Cof::Var(x),
            Some((Imm::Symbol, p)) => Cof::Sym(SymId(p)),
            Some((Imm::Top | Imm::Bot, _)) => Cof::Known(c == Val::TOP),
            _ => match (self.kind(c), self.part(c, 0), self.part(c, 1)) {
                (Kind::CofEq, r, s) => Cof::Eq(r, s),
                (Kind::CofAnd, a, b) => Cof::And(a, b),
                (Kind::CofOr, a, b) => Cof::Or(a, b),
                _ => unreachable!("a cofibration"),
            },
        }
    }

    pub fn is_cof(&self, v: Val) -> bool {
        match v.as_imm() {
            Some((imm, _)) => matches!(imm, Imm::Top | Imm::Bot | Imm::CofVar | Imm::Symbol),
            None => matches!(
                self.kind_of(v),
                Some(Kind::CofEq | Kind::CofAnd | Kind::CofOr)
            ),
        }
    }

    pub fn cof_eq(&mut self, r: Val, s: Val) -> Val {
        match (r.atom(), s.atom()) {
            _ if r == s => Val::TOP,
            (None, None) => Val::BOT,
            _ if r.payload() < s.payload() => self.mk(Kind::CofEq, 0, [r, s]),
            _ => self.mk(Kind::CofEq, 0, [s, r]),
        }
    }

    pub fn cof_and(&mut self, a: Val, b: Val) -> Val {
        match (a, b) {
            (Val::BOT, _) | (_, Val::TOP) => a,
            (_, Val::BOT) | (Val::TOP, _) => b,
            _ if a == b => a,
            _ => self.mk(Kind::CofAnd, 0, [a, b]),
        }
    }

    pub fn cof_or(&mut self, a: Val, b: Val) -> Val {
        match (a, b) {
            (Val::TOP, _) | (_, Val::BOT) => a,
            (_, Val::TOP) | (Val::BOT, _) => b,
            _ if a == b => a,
            _ => self.mk(Kind::CofOr, 0, [a, b]),
        }
    }

    pub fn cof_any(&mut self, cofs: impl IntoIterator<Item = Val>) -> Val {
        let all = cofs.into_iter().enumerate();
        all.fold(Val::BOT, |a, (k, b)| {
            self.meter.tick((k >= 16).into());
            self.cof_or(a, b)
        })
    }

    pub(crate) fn substitution(&mut self, map: &mut [(Atom, Val)], held: Held) -> Subst {
        map.sort_unstable_by_key(|e| e.0);
        let map = map.iter().filter(|&&(x, to)| to != Val::dim(x));
        let sym = if held == Held::NONE { 0 } else { SYM };
        let dom = map.clone().fold(sym, |dom, e| dom | atom_bit(e.0));
        if dom == 0 {
            return Subst::ID;
        }
        let pairs = map.flat_map(|&(x, to)| [Val::nat(x.into()), to]);
        let parts = [Val::nat(held.0.into())].into_iter().chain(pairs);
        let word = self.mk(Kind::Subst, (dom >> 6) as u32, parts);
        Subst { word, dom }
    }

    pub(crate) fn subst_of(&self, word: Val) -> Subst {
        match word {
            Val::NONE => Subst::ID,
            _ => Subst {
                word,
                dom: u64::from(self.aux(word)) << 6,
            },
        }
    }

    pub(crate) fn entries(&self, s: Subst) -> impl DoubleEndedIterator<Item = (Atom, Val)> + 'h {
        let run = if s == Subst::ID {
            Run::EMPTY
        } else {
            self.parts(s.word).from(1)
        };
        (0..run.len() / 2).map(move |k| ((run.get(2 * k).0 >> 1) as Atom, run.get(2 * k + 1)))
    }

    pub(crate) fn held_by(&self, s: Subst) -> Held {
        match s.dom & SYM {
            0 => Held::NONE,
            _ => Held((self.part(s.word, 0).0 >> 1) as u32),
        }
    }

    /// A dimension, or a cofibration whose parts have nothing more to substitute into.
    pub(crate) fn subst_atom(&mut self, v: Val, s: Subst) -> Val {
        let x = match v.as_imm() {
            _ if s == Subst::ID => return v,
            Some((Imm::Symbol, p)) if self.symbol_holds(self.held_by(s), SymId(p)) => {
                return Val::TOP;
            }
            Some((Imm::CofVar, x)) => Some(x),
            Some(_) => None,
            None => v.atom(),
        };
        let pairs = self.parts(s.word).0[1..].as_chunks::<2>().0;
        let key = |x: Atom| Val::nat(x.into()).0;
        let at = x.and_then(|x| pairs.binary_search_by_key(&key(x), |e| e[0].get()).ok());
        let image = at.map_or(v, |at| Val(pairs[at][1].get()));
        assert!(image.tag() == v.tag(), "one number, one class");
        image
    }

    fn true_in(&mut self, c: Val, clause: &Clause, known: &mut Map<Val, bool>) -> bool {
        self.meter.probe();
        self.tick();
        match self.cof_view(c) {
            Cof::Known(it) => it,
            Cof::Var(x) => clause.image(x).is_some(),
            Cof::Sym(p) => {
                self.meter.tick(clause.symbols.len() as u64 / 16);
                clause.symbols.iter().any(|&q| self.g.entails(q, p))
            }
            Cof::Eq(r, s) => clause.dim(r) == clause.dim(s),
            _ if known.contains_key(&c) => known[&c],
            Cof::And(a, b) | Cof::Or(a, b) => {
                let first = self.true_in(a, clause, known);
                let decided = first == (self.kind(c) == Kind::CofOr);
                let it = if decided {
                    first
                } else {
                    self.true_in(b, clause, known)
                };
                known.insert(c, it);
                it
            }
        }
    }

    /// The solutions of `clause` ∧ ⋀ `work`. A disjunction that holds already is not split. `held`: what the
    /// choices before this one hold.
    fn split(&mut self, mut work: Vec<Val>, mut clause: Clause, held: usize, out: &mut Vec<Subst>) {
        self.meter.probe();
        let held = held + work.len() + clause.map.len() + clause.symbols.len() + clause.seen.len();
        if held > MOST || out.len() > MOST / 4 {
            limit(Limit::Rows)
        }
        let mut choices = Vec::new();
        while let Some(c) = work.pop() {
            // (with no variable sent to a variable the map is searched by halves and only moved)
            let by = if clause.linked { 1 } else { 64 };
            self.meter.tick(1 + clause.map.len() as u64 / by);
            match self.cof_view(c) {
                Cof::Known(true) => {}
                Cof::Eq(r, s) if clause.equate(r, s) => {}
                Cof::Known(false) | Cof::Eq(..) => return,
                _ if !clause.seen.insert(c) => {}
                Cof::Var(x) => clause.send(x, Val::TOP),
                Cof::Sym(p) => {
                    self.reads.note(Read::Bound, p.0);
                    clause.symbols.push(p);
                }
                Cof::And(a, b) => work.extend([b, a]),
                Cof::Or(..) => choices.push(c),
            }
        }
        while let Some(c) = choices.pop() {
            if self.true_in(c, &clause, &mut Map::default()) {
                continue;
            }
            let (mut open, mut met) = (vec![c], Set::default());
            while let Some(d) = open.pop() {
                match self.cof_view(d) {
                    _ if !met.insert(d) => {}
                    Cof::Or(a, b) => open.extend([b, a]),
                    _ => {
                        let mut chosen = clause.clone();
                        choices.iter().for_each(|c| _ = chosen.seen.remove(c));
                        self.meter.tick(chosen.seen.len() as u64);
                        self.split([&choices[..], &[d]].concat(), chosen, held, out);
                    }
                }
            }
            return;
        }
        self.meter.tick(64 * clause.symbols.len() as u64);
        let held = (self.g).assume_all(&mut self.terms.build(&mut self.pen), clause.symbols);
        out.push(self.substitution(&mut clause.map, held));
    }

    /// The most general solutions of the consistent clauses: a judgment holds under `c` when it holds under each.
    pub fn clauses(&mut self, c: Val) -> impl ExactSizeIterator<Item = Subst> + use<'h> {
        let known = self.conv.clauses.get(c, c).unwrap_or_else(|| {
            let (mut all, mut met) = (Vec::new(), Set::default());
            self.split(vec![c], Clause::default(), 0, &mut all);
            all.retain(|&s| met.insert((Vec::from_iter(self.entries(s)), self.held_by(s))));
            let all = self.mk_tuple(all.iter().flat_map(|s| [s.word, Val::nat(s.dom)]));
            self.conv.clauses.put(c, c, all);
            all
        });
        let all = self.parts(known);
        self.meter.many(all.len() / 2);
        (0..all.len() / 2).map(move |k| Subst {
            word: all.get(2 * k),
            dom: all.get(2 * k + 1).0 >> 1,
        })
    }

    /// The conjunction that a solution solves.
    pub(crate) fn clause(&mut self, s: Subst) -> Val {
        let mut all = Val::TOP;
        for (y, to) in self.entries(s) {
            let atom = match to {
                Val::TOP => Val::imm(Imm::CofVar, y),
                _ => self.cof_eq(Val::dim(y), to),
            };
            all = self.cof_and(all, atom);
        }
        // (in an order that does not turn on when they were declared)
        let mut symbols = Vec::from_iter(self.g.greatest(self.held_by(s)));
        self.meter.many(symbols.len());
        if symbols.len() > 1 {
            (symbols.iter()).for_each(|p| self.reads.note(Read::Rank, p.0));
        }
        symbols.sort_by_key(|&p| (self.g.symbol(p).rank, self.g.outer(ItemId(p.0))));
        (symbols.into_iter()).fold(all, |all, p| self.cof_and(all, Val::imm(Imm::Symbol, p.0)))
    }

    pub fn entails(&mut self, a: Val, b: Val) -> bool {
        a == b || self.clauses(a).all(|s| self.holds_under(b, s))
    }

    /// Whether `s` makes the cofibration ⊤. It is read as a tree, with nothing made; the first long reading, and all
    /// after one that took four times as many formers as there are, go by substitution, which remembers shared parts.
    pub(crate) fn holds_under(&mut self, c: Val, s: Subst) -> bool {
        let known = self.conv.clauses.get(c, Val::STAR);
        let mut left = known.map_or(256, |most| (most.0 >> 1) as u32);
        if let Some(holds) = self.read_under(c, s, &mut left) {
            return holds;
        }
        let most = if known.is_none() {
            4 * self.formers(c)
        } else {
            0
        };
        self.conv.clauses.put(c, Val::STAR, Val::nat(most));
        self.subst(c, s) == Val::TOP
    }

    fn formers(&mut self, c: Val) -> u64 {
        let (mut seen, mut work) = (Set::default(), vec![c]);
        while let Some(c) = work.pop() {
            self.tick();
            if let Cof::And(a, b) | Cof::Or(a, b) = self.cof_view(c)
                && seen.insert(c)
            {
                work.extend([a, b]);
            }
        }
        (seen.len() as u64).min(1 << 29)
    }

    fn read_under(&mut self, mut c: Val, s: Subst, left: &mut u32) -> Option<bool> {
        self.meter.probe();
        loop {
            self.tick();
            let (a, b) = match self.cof_view(c) {
                Cof::Eq(r, to) => return Some(self.subst_atom(r, s) == self.subst_atom(to, s)),
                Cof::And(a, b) | Cof::Or(a, b) => (a, b),
                _ => return Some(self.subst_atom(c, s) == Val::TOP),
            };
            *left = left.checked_sub(1)?;
            let kind = self.kind(c);
            let (near, far) = if self.kind_of(a) == Some(kind) {
                (b, a)
            } else {
                (a, b)
            };
            if self.read_under(near, s, left)? == (kind == Kind::CofOr) {
                return Some(kind == Kind::CofOr);
            }
            c = far;
        }
    }

    /// Whether two trees of one connective have the same set of operands; false also where the task's allowance for
    /// looking ends. Nothing is made, noted or metered, so that after a false the implications run as they would have.
    fn same_factors(&mut self, a: Val, b: Val, kind: Kind) -> bool {
        let mut sides = [Set::default(), Set::default()];
        for (root, operands) in [a, b].into_iter().zip(&mut sides) {
            let (mut work, mut seen) = (vec![root], Set::default());
            while let Some(c) = work.pop() {
                let Some(left) = self.conv.cof_factor_probe_left.checked_sub(1) else {
                    return false;
                };
                self.conv.cof_factor_probe_left = left;
                if !seen.insert(c) {
                    continue;
                }
                if self.kind_of(c) == Some(kind) {
                    work.extend([self.part(c, 0), self.part(c, 1)]);
                } else {
                    operands.insert(c);
                }
            }
        }
        sides[0] == sides[1]
    }

    /// Both implications. One connective over the same operands, in any order and grouping, is seen without them.
    pub fn equivalent(&mut self, a: Val, b: Val) -> bool {
        // (of a symbol the implications note a read, which goes out with the answer)
        if !cfg!(antt_plain_way)
            && (a.flags() | b.flags()) & SYM == 0
            && let Some(kind @ (Kind::CofAnd | Kind::CofOr)) = self.kind_of(a)
            && self.kind_of(b) == Some(kind)
        {
            let [a0, a1] = [0, 1].map(|k| self.part(a, k));
            let [b0, b1] = [0, 1].map(|k| self.part(b, k));
            if a0 == b1 && a1 == b0 {
                return true;
            }
            let nested = [a0, a1, b0, b1]
                .into_iter()
                .any(|c| self.kind_of(c) == Some(kind));
            if nested && self.same_factors(a, b, kind) {
                return true;
            }
        }
        self.entails(a, b) && self.entails(b, a)
    }

    /// ∀x.φ: the clauses in which x does not occur (theory-universe.md, 16.2).
    pub(crate) fn for_all(&mut self, x: Atom, c: Val) -> Val {
        let mut any = Val::BOT;
        for (k, s) in self.clauses(c).enumerate() {
            let atoms = self.entries(s).count();
            self.meter.many(if k < 16 { atoms } else { 16 + atoms });
            if self.entries(s).all(|(y, to)| y != x && to != Val::dim(x)) {
                let clause = self.clause(s);
                any = self.cof_or(any, clause);
            }
        }
        any
    }
}

/// `equivalent` against the two implications, which it was before it looked at operands.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::globals::{Decl, Globals, Item, Mentions, Symbol};
    use crate::held::install_symbol;
    use crate::limit::Meter;
    use crate::machine::Memory;
    use crate::reads::Noted;
    use crate::term::{Node, Pen};
    use std::sync::atomic::AtomicU32;

    /// SplitMix64, below `n`.
    fn below(seed: &mut u64, n: usize) -> usize {
        *seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (*seed ^ (*seed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }

    #[derive(Clone, PartialEq)]
    enum Form {
        /// ⊤, ⊥, a variable or a symbol
        Imm(Val),
        Eq(Val, Val),
        /// a conjunction, or else a disjunction
        Of(bool, Box<Form>, Box<Form>),
    }

    fn of(and: bool, a: Form, b: Form) -> Form {
        Form::Of(and, a.into(), b.into())
    }

    fn leaf(seed: &mut u64, symbols: &[Val]) -> Form {
        // (atoms with a bit of their own and atoms that share one; of 𝔽 from `EXACT` on the odd, of 𝕀 the even)
        let dims = [0, 1, 2, EXACT, EXACT + 2].map(Val::dim);
        let ends = [Val::ZERO, Val::ONE];
        let vars = [3, EXACT + 1].map(|x| Val::imm(Imm::CofVar, x));
        match below(seed, 16) {
            0 => Form::Imm([Val::TOP, Val::BOT][below(seed, 2)]),
            1 | 2 => Form::Imm(vars[below(seed, 2)]),
            3 | 4 if !symbols.is_empty() => Form::Imm(symbols[below(seed, symbols.len())]),
            5 => Form::Eq(dims[below(seed, 5)], dims[below(seed, 5)]),
            _ => Form::Eq(dims[below(seed, 5)], ends[below(seed, 2)]),
        }
    }

    fn form(seed: &mut u64, depth: usize, symbols: &[Val]) -> Form {
        if depth == 0 || below(seed, 4) == 0 {
            return leaf(seed, symbols);
        }
        let a = form(seed, depth - 1, symbols);
        let b = form(seed, depth - 1, symbols);
        of(below(seed, 2) == 0, a, b)
    }

    fn operands(f: &Form, and: bool, all: &mut Vec<Form>) {
        match f {
            Form::Of(it, a, b) if *it == and => {
                operands(a, and, all);
                operands(b, and, all);
            }
            _ => all.push(f.clone()),
        }
    }

    /// A tree of one connective over these, in this order, grouped at random.
    fn grouped(seed: &mut u64, and: bool, all: &[Form]) -> Form {
        if let [one] = all {
            return one.clone();
        }
        let at = 1 + below(seed, all.len() - 1);
        let a = grouped(seed, and, &all[..at]);
        let b = grouped(seed, and, &all[at..]);
        of(and, a, b)
    }

    /// The operands in another order and grouping, some twice. `deep`: those inside them too.
    fn reordered(seed: &mut u64, and: bool, mut all: Vec<Form>, deep: bool) -> Form {
        for f in &mut all {
            if let Form::Of(it, ..) = *f
                && deep
            {
                let mut inner = Vec::new();
                operands(f, it, &mut inner);
                *f = reordered(seed, it, inner, deep);
            }
        }
        for _ in 0..below(seed, 3) {
            all.push(all[below(seed, all.len())].clone());
        }
        for k in (1..all.len()).rev() {
            all.swap(k, below(seed, k + 1));
        }
        grouped(seed, and, &all)
    }

    fn made(m: &mut Machine, f: &Form) -> Val {
        match *f {
            Form::Imm(v) => v,
            Form::Eq(r, s) => m.cof_eq(r, s),
            Form::Of(and, ref a, ref b) => {
                let [a, b] = [a, b].map(|f| made(m, f));
                if and { m.cof_and(a, b) } else { m.cof_or(a, b) }
            }
        }
    }

    struct Said {
        holds: bool,
        work: u64,
        reads: Noted,
    }

    /// In a task of its own, so that neither way finds what the other kept.
    fn said(m: &mut Machine, [a, b]: [&Form; 2], allowance: Option<u32>, old: bool) -> Said {
        m.begin(u64::MAX, u64::MAX, 0);
        let [a, b] = [a, b].map(|f| made(m, f));
        if let Some(left) = allowance {
            m.conv.cof_factor_probe_left = left;
        }
        let before = m.meter.spent();
        let holds = match old {
            true => m.entails(a, b) && m.entails(b, a),
            false => m.equivalent(a, b),
        };
        Said {
            holds,
            work: m.meter.spent() - before,
            reads: m.reads.noted(),
        }
    }

    /// The same answer and reads; and the same work, or a yes for none. Whether it was such a yes.
    fn agree(m: &mut Machine, pair: [&Form; 2], allowance: Option<u32>) -> (bool, bool) {
        let new = said(m, pair, allowance, false);
        let old = said(m, pair, None, true);
        assert_eq!(new.holds, old.holds);
        assert_eq!(new.reads, old.reads);
        let spared = new.holds && new.work == 0 && old.work > 0;
        assert!(spared || new.work == old.work);
        (new.holds, spared)
    }

    fn symbols(g: &Globals) -> [Val; 2] {
        [0, 1].map(|outer| {
            let id = g.new_id();
            let bound = g.terms.build(&mut Pen::default()).mk(Node::Top);
            let (rank, derived) = Default::default();
            let symbol = Symbol {
                bound,
                rank,
                derived,
            };
            install_symbol(g, &mut Meter::default(), &symbol).expect("a symbol");
            g.put(
                id,
                Item {
                    outer: AtomicU32::new(outer),
                    mentions: Mentions::new(&[], &[], false),
                    flags: crate::term::SYM,
                    decl: Decl::Symbol(symbol),
                },
            );
            Val::imm(Imm::Symbol, id.0)
        })
    }

    /// Pairs that are reordered, reordered and then changed, or drawn apart. With how many held, did not, and were spared.
    fn compare(seed: u64, cases: usize, with_symbols: bool) -> [usize; 3] {
        let (g, memory) = (Globals::new(1 << 20), Memory::new(1 << 22).expect("room"));
        let symbols = symbols(&g);
        let symbols = if with_symbols { &symbols[..] } else { &[] };
        let (mut m, mut seed) = (Machine::new(&g, &memory), seed);
        let mut counts = [0; 3];
        for case in 0..cases {
            let and = below(&mut seed, 2) == 0;
            let many = 2 + below(&mut seed, 5);
            let mut all = Vec::from_iter((0..many).map(|_| form(&mut seed, 2, symbols)));
            let a = grouped(&mut seed, and, &all);
            let mut other = and;
            match case % 8 {
                0..=2 => {}
                3 => _ = all.remove(below(&mut seed, all.len())),
                4 => all.push(leaf(&mut seed, symbols)),
                5 => {
                    let at = below(&mut seed, all.len());
                    all[at] = form(&mut seed, 2, symbols);
                }
                6 => other = !and,
                _ => all = vec![form(&mut seed, 4, symbols)],
            }
            let b = reordered(&mut seed, other, all, case % 8 == 2);
            for pair in [[&a, &b], [&b, &a]] {
                let (holds, spared) = agree(&mut m, pair, None);
                counts[usize::from(!holds)] += 1;
                counts[2] += usize::from(spared);
                let few = below(&mut seed, 24) as u32;
                assert_eq!(agree(&mut m, pair, Some(few)).0, holds);
            }
        }
        counts
    }

    #[test]
    fn equivalence_is_the_two_implications() {
        let [yes, no, spared] = compare(1, 6000, false);
        assert!(yes > 3000 && no > 1000, "{yes} {no}");
        assert!(cfg!(antt_plain_way) || spared > 2000, "{spared}");
    }

    #[test]
    fn with_symbols_the_reads_are_those_of_the_two_implications() {
        let [yes, no, spared] = compare(2, 3000, true);
        assert!(yes > 1500 && no > 500, "{yes} {no}");
        // (some pairs name no symbol)
        assert!(cfg!(antt_plain_way) || spared > 0);
    }

    /// Forty two-way disjunctions have 2⁴⁰ clauses, more than the implications may make.
    #[test]
    #[cfg(not(antt_plain_way))]
    fn many_reordered_factors_are_not_multiplied_out() {
        let (g, memory) = (Globals::new(1 << 16), Memory::new(1 << 22).expect("room"));
        let mut m = Machine::new(&g, &memory);
        let dim = |x, end| Form::Eq(Val::dim(x), end);
        let mut all =
            Vec::from_iter((0..40).map(|x| of(false, dim(2 * x, Val::ZERO), dim(2 * x, Val::ONE))));
        let mut seed = 3;
        let a = grouped(&mut seed, true, &all);
        all.reverse();
        let b = grouped(&mut seed, true, &all);
        let new = said(&mut m, [&a, &b], None, false);
        assert!(new.holds && new.work == 0);
    }
}
