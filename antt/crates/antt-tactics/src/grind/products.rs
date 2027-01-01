// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Products. To the arithmetic a product of unknowns is one more unknown; here it is multiplied out, to a sum of *monomials*
//! whose factors are sorted by their numbers as terms.

use super::proof::{Of, P, Pf};
use super::splits::Split;
use super::terms::{Head, N};
use super::trail::{Flag, Number, Once, Stack, Table, undone};
use super::{Search, Try};
use crate::int::Int;
use crate::omega::kit::K;
use crate::omega::write::{Ex, Node};
use antt_values::Map;
use std::collections::BTreeMap;
use std::rc::Rc;

/// A product is multiplied out when it is met if it has at most so many monomials, before like ones are collected, and parts as a tree.
const AT_ONCE: [u64; 2] = [64, 4_096];
/// A term that is put for a factor has at most so many parts, and that is done at most so often on the way to a case.
const WRITTEN_OUT: [u64; 2] = [16, 64];

pub type Factors = Rc<[N]>;

undone! {
    pub struct Products {
        /// how far the terms in sight have been gone through
        looked: Number,
        /// each with its factors, two or more
        pub monomials: Stack<(N, Factors)>,
        /// products that are no monomials
        pub written: Once<N>,
        /// products too large to be multiplied out at once, and how many of them have been taken up
        large: Stack<N>,
        opened: Number,
        /// a monomial, and the term that was put for one of its factors
        written_out: Once<(N, N)>,
        /// what came of that, which is put for no factor in its turn
        rewritten: Once<N>,
        pub powers: Stack<N>,
        pub of_powers: Once<(N, N)>,
        /// powers synthesized by power monotonicity, which do not trigger monotonicity in turn
        pub pow_brought: Once<N>,
        /// two powers whose exponents were compared, with the depth
        pub held_apart: Once<(N, N, u64)>,
        /// an exponent and the sum that it may be, and how many of these were made cases
        pub apart: Stack<(N, N)>,
        pub apart_asked: Number,
        /// for a power, the path to the product that is put for it; and the monomials in which that was done
        pub opened_to: Table<N, P>,
        replaced: Once<N>,
        /// the order of factors is followed (factors.rs)
        pub ordered: Flag,
        /// the products that it has brought
        pub brought: Once<N>,
        pub tried: Once<(N, N, N, u64)>,
        /// the orders that were carried to products, each with the rest
        pub carried: Once<[N; 3]>,
        /// how much the case knew when it was last tried
        pub failed_at: Number,
    }
}

/// What lasts for the search.
#[derive(Default)]
pub struct Kept {
    extents: Map<N, [u64; 2]>,
    sums: Map<N, Rc<BTreeMap<Factors, Int>>>,
    exs: Map<N, Ex>,
    /// the steps that the order of factors has taken
    pub spent: u64,
    pub tried_at_a_split: bool,
}

impl Search<'_, '_, '_> {
    /// The parts of a sum, a product or a successor.
    fn operands(&self, n: N) -> &[N] {
        match (self.head(n), self.operation(n)) {
            (Head::Suc, _) | (_, Some(K::Add | K::Mul)) => self.kids(n),
            _ => &[],
        }
    }

    /// What `make` gives at the term, from what it gave at the operands.
    fn folded<T: Clone>(
        &mut self,
        top: N,
        known: fn(&mut Kept) -> &mut Map<N, T>,
        make: impl Fn(&mut Self, N, &[T]) -> T,
    ) -> T {
        let mut todo = vec![top];
        while let Some(&n) = todo.last() {
            if known(&mut self.of_products).contains_key(&n) {
                todo.pop();
                continue;
            }
            // (what stands too far down counts as what it is read as)
            let further = self.read_on(n);
            if further != n {
                match known(&mut self.of_products).get(&further).cloned() {
                    Some(it) => _ = known(&mut self.of_products).insert(n, it),
                    None => todo.push(further),
                }
                continue;
            }
            let parts = self.operands(n).to_vec();
            let had = known(&mut self.of_products);
            let made = Vec::from_iter(parts.iter().filter_map(|it| had.get(it).cloned()));
            if made.len() < parts.len() {
                todo.extend(parts);
                continue;
            }
            self.toil(1);
            let it = make(self, n, &made);
            known(&mut self.of_products).insert(n, it);
        }
        known(&mut self.of_products)[&top].clone()
    }

    /// Its monomials before like ones are collected, and its parts as a tree.
    fn extent(&mut self, n: N) -> [u64; 2] {
        let make = |s: &mut Self, n, of: &[[u64; 2]]| match (s.operation(n), of) {
            (op, [a, b]) => {
                let joined = match op == Some(K::Mul) {
                    true => u64::saturating_mul,
                    false => u64::saturating_add,
                };
                [
                    joined(a[0], b[0]),
                    a[1].saturating_add(b[1]).saturating_add(1),
                ]
            }
            (_, [a]) => a.map(|it| it.saturating_add(1)),
            _ => [1, 1],
        };
        self.folded(n, |it| &mut it.extents, make)
    }

    /// The number multiplied out: a coefficient for each monomial, the empty one too.
    pub fn multiplied_out(&mut self, n: N) -> Rc<BTreeMap<Factors, Int>> {
        let make = |s: &mut Self, n, of: &[Rc<BTreeMap<Factors, Int>>]| {
            let mut all = BTreeMap::new();
            let mut add = |m: Factors, k: Int| {
                let sum = all.entry(m).or_insert(Int::ZERO);
                *sum = &*sum + &k;
            };
            match (s.operation(n), of) {
                (Some(K::Mul), [a, b]) => {
                    for (m, k) in a.iter() {
                        let long = (b.values())
                            .map(|j| u64::from(j.bits() / 64) * u64::from(k.bits() / 64));
                        s.toil(long.sum::<u64>() + (b.len() * (4 + m.len())) as u64);
                        for (l, j) in b.iter() {
                            let mut both = [&m[..], &l[..]].concat();
                            both.sort_unstable();
                            add(both.into(), k * j);
                        }
                    }
                }
                (_, []) => match s.numeral(n) {
                    Some(k) => add([].into(), k.clone()),
                    None => add([n].into(), Int::ONE),
                },
                _ => {
                    s.toil(of.iter().map(|it| it.len() as u64).sum());
                    (of.iter().flat_map(|it| it.iter()))
                        .for_each(|(m, k)| add(m.clone(), k.clone()));
                    add([].into(), Int::from(2 - of.len() as i128));
                }
            }
            all.retain(|_, k| !k.is_zero());
            Rc::new(all)
        };
        self.folded(n, |it| &mut it.sums, make)
    }

    /// The number over the terms that are no sums, products, successors or numerals.
    fn over_atoms(&mut self, n: N) -> Ex {
        let make = |s: &mut Self, n: N, of: &[Ex]| {
            let node = match (s.operation(n), of) {
                (Some(K::Mul), &[a, b]) => Node::Mul(a, b),
                (_, &[a, b]) => Node::Add(a, b),
                (_, &[a]) => Node::Suc(a),
                _ => s.numeral(n).cloned().map_or(Node::At(n.0), Node::Num),
            };
            s.of_numbers.exs.mk(node)
        };
        self.folded(n, |it| &mut it.exs, make)
    }

    /// The equation of two numbers that multiply out alike.
    pub fn alike_multiplied_out(&mut self, a: N, b: N) -> P {
        if a == b {
            return self.refl(a);
        }
        let [x, y] = [a, b].map(|it| self.over_atoms(it));
        let it = self.pf(Pf::Same(x, y), Of::Path(a, b));
        self.as_path(it, a, b)
    }

    /// The product of these, in this order; there is one at least.
    pub fn product(&mut self, factors: &[N]) -> N {
        (factors[1..].iter()).fold(factors[0], |all, &x| self.operate(K::Mul, &[all, x]))
    }

    /// Joins the ends of the path, which come into sight; not if the terms that were made for it may have been left unread.
    pub fn see_and_join(&mut self, path: P) {
        if self.reads_no_more() {
            return;
        }
        let (a, b) = self.ends_of(path);
        self.see(a);
        self.see(b);
        self.join(path);
    }

    fn multiply_out(&mut self, n: N) {
        let all = self.multiplied_out(n);
        // (a factor that was not read may be read otherwise where the monomial stands)
        let unread = |&x: &N| matches!(self.head(x), Head::Unread(_));
        if all.keys().flat_map(|m| m.iter()).any(unread) {
            return;
        }
        let mut sum = None;
        for (m, k) in all.iter().rev() {
            let mut it = (!k.is_one() || m.is_empty()).then(|| self.numeral_term(k));
            if !m.is_empty() {
                let m = self.product(m);
                it = Some(it.map_or(m, |k| self.operate(K::Mul, &[k, m])));
            }
            let it = it.expect("a summand");
            sum = Some(sum.map_or(it, |sum| self.operate(K::Add, &[sum, it])));
        }
        let sum = sum.unwrap_or_else(|| self.numeral_term(&Int::ZERO));
        if sum == n {
            let factors = all.keys().next().expect("a monomial").clone();
            self.products.monomials.push((n, factors.clone()));
            self.without_powers(n, &factors);
            return;
        }
        self.products.written.insert(n);
        if self.products.rewritten.contains(&n) {
            self.products.rewritten.insert(sum);
        }
        let path = self.alike_multiplied_out(n, sum);
        self.see_and_join(path);
    }

    /// The monomials that have not been replaced.
    pub fn monomials(&self) -> Vec<(N, Factors)> {
        let all = self.products.monomials.iter();
        all.filter(|it| !self.products.replaced.contains(&it.0))
            .cloned()
            .collect()
    }

    /// Rewrites the monomial `m` along `by`, which begins at factor `k`. Gives the new product.
    fn put_for_a_factor(&mut self, m: N, (factors, k): (&[N], usize), by: P) -> N {
        let rest = self.product(&[&factors[..k], &factors[k + 1..]].concat());
        let (x, t) = self.ends_of(by);
        let [from, to] = [x, t].map(|it| self.operate(K::Mul, &[it, rest]));
        let first = self.alike_multiplied_out(m, from);
        let then = self.along(from, &[(0, by)], to);
        let path = self.trans(&[first, then]);
        self.see_and_join(path);
        to
    }

    /// Puts into the monomial the product of an opened power, or a numeral, for one of its factors. Whether there was one.
    pub fn without_powers(&mut self, m: N, factors: &[N]) -> bool {
        let known = factors.iter().enumerate().find_map(|(k, &x)| {
            let numeral = self
                .form(x)
                .filter(|&it| factors.len() > 2 && self.numeral(it).is_some());
            let opened = self.products.opened_to.get(&x).copied();
            Some((k, opened.or_else(|| Some(self.explain(x, numeral?)))?))
        });
        let put = |(k, by)| {
            self.products.replaced.insert(m);
            self.put_for_a_factor(m, (factors, k), by);
        };
        known.map(put).is_some()
    }

    /// Takes in the products, powers and divisions that have come into sight. Whether anything was added.
    pub fn take_in_products(&mut self) -> bool {
        let mut added = false;
        while let Some(&n) = self.equal.seen.get(self.products.looked.at()) {
            self.products.looked.0 += 1;
            match self.operation(n) {
                Some(K::Mul) if self.kids(n).iter().all(|&it| self.numeral(it).is_none()) => {
                    let [monomials, parts] = self.extent(n);
                    if monomials <= AT_ONCE[0] && parts <= AT_ONCE[1] {
                        let before =
                            self.products.written.all().len() + self.products.replaced.all().len();
                        self.multiply_out(n);
                        added |= before
                            < self.products.written.all().len()
                                + self.products.replaced.all().len();
                    } else {
                        self.products.large.push(n);
                    }
                }
                Some(K::Pow) => added |= self.take_in_a_power(n),
                Some(K::Div | K::Mod) if self.numeral(self.kid(n, 1)).is_none() => {
                    let (a, b) = (self.kid(n, 0), self.kid(n, 1));
                    let q = self.operate(K::Div, &[a, b]);
                    let whole = self.operate(K::Mul, &[b, q]);
                    self.see(whole);
                }
                _ => {}
            }
        }
        added
    }

    /// A late means. Whether anything was added.
    pub fn late_products(&mut self) -> Try<bool> {
        let all = self.monomials().into_iter();
        let put = all.fold(false, |put, (m, factors)| {
            self.without_powers(m, &factors) || put
        });
        Ok(put || self.a_large_product() || self.late_powers()?)
    }

    pub fn roots(&self, of: &[N]) -> Vec<N> {
        let mut all = Vec::from_iter(of.iter().map(|&x| self.root(x)));
        all.sort_unstable();
        all
    }

    /// The monomials, then the other products by their two factors.
    fn all_products(&self) -> Vec<(N, Factors)> {
        let written = (self.products.written.all().iter()).map(|&n| (n, self.kids(n).into()));
        self.monomials().into_iter().chain(written).collect()
    }

    /// Joins products whose factors are the same, in any order.
    fn equal_factors(&mut self) -> bool {
        let (mut first, mut added) = (Map::default(), false);
        for (m, factors) in self.all_products() {
            self.toil(factors.len() as u64);
            let (other, its) = (first
                .entry(self.roots(&factors))
                .or_insert((m, factors.clone())))
            .clone();
            if !self.same(m, other) {
                let mut left = factors.to_vec();
                let place = |x: &N| {
                    left.remove(
                        left.iter()
                            .position(|&it| self.same(it, *x))
                            .expect("a factor"),
                    )
                };
                let turned = Vec::from_iter(its.iter().map(place));
                let turned = self.product(&turned);
                if self.reads_no_more() {
                    break;
                }
                let path = self.alike_multiplied_out(m, turned);
                self.add(turned);
                self.join(path);
                added = true;
            }
        }
        added
    }

    /// For products that differ at the values while their factors do not: two factors are proved equal (`Ok`), or with `asks` that is
    /// asked for as a split.
    pub fn factors_to_equate(&mut self, asks: bool) -> Try<Option<Result<(), Split>>> {
        if self.equal_factors() {
            return Ok(Some(Ok(())));
        }
        let (mut first, monomials) = (Map::default(), self.monomials().len());
        for (k, (m, factors)) in self.all_products().into_iter().enumerate() {
            let mut valued = Vec::from_iter(factors.iter().map(|&x| (self.value(x), self.root(x))));
            valued.sort_unstable();
            let (values, factors): (Vec<_>, Vec<_>) = valued.into_iter().unzip();
            let (other, its) = (first.entry(values).or_insert((m, factors.clone()))).clone();
            let differ = its.into_iter().zip(factors).find(|it| it.0 != it.1);
            if let Some((a, b)) = differ.filter(|_| self.value(m) != self.value(other)) {
                match self.follows_eq(a, b)? {
                    Some(p) => {
                        self.join(p);
                        return Ok(Some(Ok(())));
                    }
                    None if asks && k < monomials => return Ok(Some(Err(Split::Equal(a, b)))),
                    None => {}
                }
            }
        }
        Ok(None)
    }

    /// `grind_qf` multiplies out whatever its steps pay for.
    fn a_large_product(&mut self) -> bool {
        while let Some(&n) = self.products.large.get(self.products.opened.at()) {
            self.products.opened.0 += 1;
            let left = self.until.saturating_sub(self.steps());
            if self.ground && self.extent(n).iter().all(|&it| it <= left / 32) {
                self.multiply_out(n);
                return true;
            }
        }
        false
    }

    /// Joins `b * (a / b) + a % b` with `a`, for the quotient `q`.
    fn as_divided(&mut self, q: N) {
        let (a, b) = (self.kid(q, 0), self.kid(q, 1));
        let parts = [self.operate(K::Mul, &[b, q]), self.operate(K::Mod, &[a, b])];
        let (whole, args) = (self.operate(K::Add, &parts), [self.term(a), self.term(b)]);
        let path = self.by(K::DivAny, &args, Of::Path(whole, a));
        self.see_and_join(path);
    }

    /// Puts for a factor of a monomial a small sum, product or numeral that equals it.
    pub fn write_out_factors(&mut self) -> bool {
        let (means, mut added) = (self.how.means, false);
        let on = means.exponents || means.more && !self.ground;
        for (m, factors) in self.monomials().into_iter().filter(|it| it.1.len() <= 3) {
            for (k, &x) in factors.iter().enumerate() {
                // (`grind_qf` writes out powers alone)
                let a_power = |it: &N| self.operation(*it) == Some(K::Pow);
                if self.ground && !self.class(x).iter().any(a_power) {
                    continue;
                }
                let divides = |&q: &N| {
                    self.operation(q) == Some(K::Div)
                        && self.is_seen(q)
                        && self.same(self.kid(q, 0), x)
                };
                let quotients = Vec::from_iter(self.users(x).into_iter().filter(divides));
                for t in quotients.iter().copied().chain(self.class(x)) {
                    self.toil(1);
                    let divided = quotients.contains(&t);
                    let says = divided || self.numeral(t).is_some() || !self.operands(t).is_empty();
                    let key = (if divided { t } else { m }, t);
                    if !says
                        || self.products.rewritten.contains(&t)
                        || self.products.written.contains(&t)
                        || self.products.written_out.contains(&key)
                        || self.extent(t)[1] > WRITTEN_OUT[0]
                        || self.products.written_out.all().len() as u64 >= WRITTEN_OUT[1]
                        || (self.multiplied_out(t).keys().flat_map(|m| m.iter()))
                            .any(|&it| !divided && self.same(it, x))
                    {
                        continue;
                    } else if !on {
                        self.met.wants.more |= !(self.ground || self.call.for_search);
                        return false;
                    }
                    self.products.written_out.insert(key);
                    self.met.written_late |= self.used.splits > 0;
                    added = true;
                    if divided {
                        self.as_divided(t);
                        continue;
                    }
                    let by = self.explain(x, t);
                    let to = self.put_for_a_factor(m, (&factors, k), by);
                    self.products.rewritten.insert(to);
                }
            }
        }
        added
    }

    /// The value of a product from those of its monomials, if it is small and no monomial itself.
    pub fn by_its_monomials(&mut self, n: N) -> Option<Int> {
        (self.extent(n)[0] <= AT_ONCE[0] && self.extent(n)[1] <= AT_ONCE[1]).then_some(())?;
        let all = self.multiplied_out(n);
        let mut sum = Int::ZERO;
        for (m, k) in all.iter() {
            let it = match m.is_empty() {
                true => None,
                false => Some(self.product(m)),
            };
            (it != Some(n)).then_some(())?;
            let its = it.map_or(Int::ONE, |it| self.valued(it));
            sum = sum + self.times(k, &its);
        }
        Some(sum)
    }
}
