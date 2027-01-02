// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Products follow the order of their factors: `y * a ≤ y * b` is added from `a ≤ b`, where the values break it.

use super::products::Factors;
use super::proof::{Of, P};
use super::says::Says;
use super::search::Goal;
use super::splits::Split;
use super::terms::N;
use super::{Search, Stop, Try};
use crate::int::Int;
use crate::omega::kit::K;

/// The steps that a search has for this; a try takes at most one part in so many of those left to the call.
const SHARE: [u64; 2] = [100_000, 25];
/// How many choices of a factor are looked at, among monomials and among products as they are written.
const CHOICES: usize = 16;
/// Values and bounds of more bits are passed over.
const BITS: u32 = 4_096;
/// An upper bound is sought so far above the value.
const ABOVE: i128 = 15;
/// The greatest gap at which a quotient is compared with another factor.
const NEAR: i128 = 2;

/// A product as one of its factors times the rest.
#[derive(Clone)]
struct Choice {
    x: N,
    rest: Factors,
    /// the values of the factor, of the rest and of the whole
    at: [Int; 3],
    /// this means has brought it
    brought: bool,
}

impl Search<'_, '_, '_> {
    /// Takes in `y * a ≤ y * b`, from `by : a ≤ b`. Whether that is new.
    fn carried(&mut self, [a, b]: [N; 2], by: P, y: &[N]) -> bool {
        let y = self.product(y);
        if !self.products.carried.insert([a, b, y]) {
            return false;
        }
        let sides = [a, b].map(|it| self.operate(K::Mul, &[y, it]));
        for side in sides {
            for m in self.multiplied_out(side).keys().filter(|m| m.len() > 1) {
                let m = self.product(m);
                if !self.is_seen(m) {
                    self.products.brought.insert(m);
                }
            }
            if !self.is_seen(side) {
                self.products.brought.insert(side);
            }
        }
        let ([y, a, b], says) = (
            [y, a, b].map(|it| self.term(it)),
            self.order(sides[0], sides[1]),
        );
        let by = self.by(K::LeMul, &[y, a, b, by], Of::Type(self.ty(says)));
        self.know_an_order(sides[0], sides[1], by);
        true
    }

    /// A proof of `a ≤ b`. It is sought once in a case, until this means has added something.
    fn asks(&mut self, [a, b]: [N; 2], y: &[N]) -> Try<Option<P>> {
        let since = (self.products.carried.all().len() as u64) << 32 | self.way.depth.0;
        let key = (self.root(a), self.root(b), self.product(y), since);
        match self.products.tried.insert(key) {
            true => self.follows_le(a, b),
            false => Ok(None),
        }
    }

    fn carries(&mut self, both: [N; 2], y: &[N]) -> Try<bool> {
        let by = self.asks(both, y)?;
        Ok(by.is_some_and(|by| self.carried(both, by, y)))
    }

    /// The value of the product if it is in sight, else the product of its factors' values.
    fn worth(&mut self, factors: &[N]) -> Int {
        let whole = self.product(factors);
        match self.is_seen(whole) {
            true => self.value(whole),
            false => (factors.iter()).fold(Int::ONE, |all, &x| {
                let its = self.value(x);
                self.times(&all, &its)
            }),
        }
    }

    fn choice(&mut self, x: N, rest: Factors, whole: N) -> Choice {
        let at = [self.value(x), self.worth(&rest), self.value(whole)];
        // (for the sums and comparisons that are made with other choices)
        self.toil(at.iter().map(|it| u64::from(it.bits() / 16)).sum::<u64>() / 16 * 16);
        Choice {
            x,
            rest,
            at,
            brought: self.products.brought.contains(&whole),
        }
    }

    fn of_monomials(&mut self) -> Vec<Choice> {
        let mut all = Vec::new();
        for (m, factors) in self.monomials() {
            for k in (0..factors.len())
                .filter(|&k| factors.len() <= 3 && (k == 0 || factors[k - 1] != factors[k]))
            {
                let rest = [&factors[..k], &factors[k + 1..]].concat();
                all.push(self.choice(factors[k], rest.into(), m));
            }
        }
        first_of_the_text(all)
    }

    /// Products as they are written, by a factor that is no atom.
    fn as_written(&mut self) -> Vec<Choice> {
        let mut all = Vec::new();
        for n in self.products.written.all().to_vec() {
            for k in [0, 1] {
                let (x, y) = (self.kid(n, k), self.kid(n, 1 - k));
                let rest = self.multiplied_out(y);
                let monomial = rest
                    .first_key_value()
                    .filter(|it| rest.len() == 1 && it.1.is_one() && !it.0.is_empty());
                let rest = monomial.map_or([y].into(), |it| it.0.clone());
                if !self.products.brought.contains(&n)
                    && self.multiplied_out(x).keys().next() != Some(&[x].into())
                {
                    all.push(self.choice(x, rest, n));
                }
            }
        }
        first_of_the_text(all)
    }

    fn same_rest(&self, a: &Choice, b: &Choice) -> bool {
        a.rest.len() == b.rest.len() && self.roots(&a.rest) == self.roots(&b.rest)
    }

    /// The sides of `a + d ≤ b`; a negative `d` goes to the other side.
    fn with_a_gap(&mut self, [a, b]: [N; 2], d: i128) -> [N; 2] {
        let by = self.numeral_term(&Int::from(d.abs()));
        match d {
            0 => [a, b],
            1.. => [self.operate(K::Add, &[a, by]), b],
            _ => [a, self.operate(K::Add, &[b, by])],
        }
    }

    /// The gaps `d` from `least` to `most` at which `a.x + d ≤ b.x` holds at the values and what it means for the products does not.
    fn broken(a: &Choice, b: &Choice, [least, most]: [i128; 2]) -> impl Iterator<Item = i128> {
        (least..=most).filter(|&d| {
            let d = Int::from(d);
            &a.at[0] + &d <= b.at[0] && &a.at[2] + &(&d * &a.at[1]) > b.at[2]
        })
    }

    /// Carries an order of factors, with one of these gaps, to two products with one rest.
    fn monotonicity(&mut self, lower: &[Choice], upper: &[Choice], gaps: [i128; 2]) -> Try<bool> {
        for a in lower {
            for b in upper.iter().filter(|b| !(a.brought && b.brought)) {
                self.toil(1);
                if self.same(a.x, b.x) || !self.same_rest(a, b) {
                    continue;
                }
                for d in Vec::from_iter(Self::broken(a, b, gaps)).into_iter().rev() {
                    let both = self.with_a_gap([a.x, b.x], d);
                    if self.carries(both, &a.rest)? {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    /// The same where the two rests are written otherwise, and their equation follows.
    fn by_equal_rests(&mut self, all: &[Choice]) -> Try<bool> {
        let of_the_text = || all.iter().filter(|it| !it.brought);
        for a in of_the_text() {
            for b in of_the_text().filter(|b| a.at[1] == b.at[1] && a.rest.len() != b.rest.len()) {
                let Some(d) = Self::broken(a, b, [0, 1]).next() else {
                    continue;
                };
                let (both, [y, z]) = (
                    self.with_a_gap([a.x, b.x], d),
                    [a, b].map(|it| self.product(&it.rest)),
                );
                if let Some(by) = self.asks(both, &[y, z])?
                    && let Some(equal) = self.follows_eq(y, z)?
                    && self.carried(both, by, &a.rest)
                {
                    let [from, to] = [y, z].map(|it| self.operate(K::Mul, &[it, b.x]));
                    let path = self.along(from, &[(0, equal)], to);
                    self.see_and_join(path);
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Carries the best bound that follows for the factor, out of `all`, which go from the weakest to the best.
    fn best_bound(&mut self, it: &Choice, upper: bool, all: &[Int]) -> Try<bool> {
        let (mut best, mut from, mut to) = (None, 0, all.len());
        while from < to {
            let k = if best.is_none() { 0 } else { (from + to) / 2 };
            let c = self.numeral_term(&all[k]);
            let both = if upper { [it.x, c] } else { [c, it.x] };
            match self.asks(both, &it.rest)? {
                Some(by) => (best, from) = (Some((both, by, k)), k + 1),
                None => to = k,
            }
        }
        let best = best.filter(|best| {
            let whole = self.times(&all[best.2], &it.at[1]);
            (whole < it.at[2]) == upper && whole != it.at[2]
        });
        Ok(best.is_some_and(|(both, by, _)| self.carried(both, by, &it.rest)))
    }

    fn bounds(&mut self, all: &[Choice]) -> Try<bool> {
        let met = Vec::from_iter(
            self.equal
                .seen
                .iter()
                .filter_map(|&n| self.numeral(n).filter(|k| k.bits() <= BITS).cloned()),
        );
        self.toil(self.equal.seen.len() as u64);
        for upper in [true, false] {
            for it in all.iter().filter(|it| !it.brought) {
                let [x, rest, whole] = &it.at;
                let product = &self.times(x, rest);
                if (product < whole) != upper || product == whole {
                    continue;
                }
                let mut near = met.clone();
                if upper {
                    near.extend(met.iter().map(|c| c - &Int::ONE));
                    near.extend((0..=ABOVE).map(|d| x + &Int::from(d)));
                } else {
                    near.push(Int::ONE);
                }
                self.toil(near.iter().map(|c| 1 + u64::from(c.bits() / 256)).sum());
                near.retain(|c| if upper { c >= x } else { c <= x && c.is_pos() });
                near.sort_unstable();
                near.dedup();
                if upper {
                    near.reverse();
                }
                if self.best_bound(it, upper, &near)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// `a < b` if that follows, else `a ≤ b`.
    fn below_or_at(&mut self, both: [N; 2], y: &[N]) -> Try<Option<([N; 2], P)>> {
        for d in [1, 0] {
            let both = self.with_a_gap(both, d);
            if let Some(by) = self.asks(both, y)? {
                return Ok(Some((both, by)));
            }
        }
        Ok(None)
    }

    /// Orders `a * c` and `b * d`, by way of `b * c`.
    fn both_factors(&mut self, all: &[Choice]) -> Try<bool> {
        let pairs = || all.iter().filter(|it| !it.brought && it.rest.len() == 1);
        let gain = |a: &Int, b: &Int, by: &Int| if a < b { by.clone() } else { Int::ZERO };
        for a in pairs() {
            for b in pairs().filter(|b| a.at[0] <= b.at[0] && a.at[1] <= b.at[1]) {
                let (c, d) = (a.rest[0], b.rest[0]);
                let more = gain(&a.at[0], &b.at[0], &a.at[1]) + gain(&a.at[1], &b.at[1], &b.at[0]);
                if &a.at[2] + &more > b.at[2]
                    && !(self.same(a.x, b.x) || self.same(c, d))
                    && let Some(first) = self.below_or_at([a.x, b.x], &[c, d])?
                    && let Some(second) = self.below_or_at([c, d], &[a.x, b.x])?
                    && self.carried(first.0, first.1, &[c])
                        | self.carried(second.0, second.1, &[b.x])
                {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Carries an order at hand, each of whose unknowns is a factor with one rest.
    fn orders_at_hand(&mut self, all: &[Choice]) -> Try<bool> {
        for fact in self.facts.all.so_far() {
            let Says::Le(a, b) = self.says(fact.says) else {
                continue;
            };
            for it in all {
                let mut worth = |side| {
                    let sum = self.multiplied_out(side);
                    sum.iter().try_fold(Int::ZERO, |sum, (m, k)| {
                        let of = |c: &&Choice| self.same(c.x, m[0]) && self.same_rest(c, it);
                        let whole = match m.len() {
                            0 => &it.at[1],
                            1 => &all.iter().find(of)?.at[2],
                            _ => return None,
                        };
                        (k.bits() <= BITS).then(|| sum + k * whole)
                    })
                };
                let broken = worth(a).zip(worth(b)).is_some_and(|(a, b)| a > b);
                self.toil(all.len() as u64);
                if broken && self.carries([a, b], &it.rest)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Two products with one rest differ by their factors' difference times the rest, which is a product in its turn.
    fn by_the_difference(&mut self, all: &[Choice]) -> Try<bool> {
        for a in all {
            for b in (all.iter()).filter(|b| a.at[0] < b.at[0] && !(a.brought && b.brought)) {
                let (gap, more) = (&b.at[0] - &a.at[0], &b.at[2] - &a.at[2]);
                if !self.same_rest(a, b) || more == self.times(&gap, &a.at[1]) {
                    continue;
                }
                let above = self.suc(a.x);
                let less = self.operate(K::Sub, &[b.x, above]);
                let sum = self.operate(K::Add, &[above, less]);
                let rest = self.product(&a.rest);
                let [from, to] = [b.x, sum].map(|it| self.operate(K::Mul, &[it, rest]));
                if !self.is_seen(to)
                    && let Some(by) = self.follows_eq(b.x, sum)?
                {
                    let path = self.along(from, &[(0, by)], to);
                    self.see_and_join(path);
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Before a split, if the order of factors is followed: adds one new fact. Whether there was one.
    pub fn order_factors(&mut self) -> Try<bool> {
        if !self.products.ordered.0 {
            return Ok(false);
        }
        let all = self.of_monomials();
        Ok(self.monotonicity(&all, &all, [0, 1])?
            || self.bounds(&all)?
            || self.both_factors(&all)?
            || self.monotonicity(&all, &all, [-1, -1])?)
    }

    /// Compares a quotient with another factor, the sum of two or a small number, and a divisor with a small number; with `any`, each
    /// factor with 0.
    fn against_near_numbers(
        &mut self,
        all: &[Choice],
        any: bool,
    ) -> Try<Option<Result<(), Split>>> {
        let (zero, mut asked) = (self.numeral_term(&Int::ZERO), [None; 2]);
        for q in all.iter().filter(|it| !it.brought) {
            let divides = |it: &N| self.operation(*it) == Some(K::Div);
            let quotient = !any && self.class(q.x).iter().any(divides);
            let by_it = |it: &N| divides(it) && self.same(self.kid(*it, 1), q.x);
            if !(any || quotient || self.users(q.x).iter().any(by_it)) {
                continue;
            }
            let none = Choice {
                x: zero,
                at: [Int::ZERO, q.at[1].clone(), Int::ZERO],
                ..q.clone()
            };
            let other = |b: &&Choice| quotient && !self.same(q.x, b.x) && self.same_rest(q, b);
            let mut others = Vec::from_iter(all.iter().filter(other).cloned());
            let plain = Vec::from_iter(others.iter().filter(|it| !it.brought).cloned());
            if plain.len() >= 2 && plain.len() <= 4 {
                let mut sum_of = |group: &[Choice]| {
                    let mut x = group[0].x;
                    let mut at = group[0].at.clone();
                    for o in &group[1..] {
                        x = self.operate(K::Add, &[x, o.x]);
                        at[0] = &at[0] + &o.at[0];
                        at[2] = &at[2] + &o.at[2];
                    }
                    Choice { x, at, ..q.clone() }
                };
                if plain.len() == 3 {
                    for i in 0..plain.len() {
                        for j in (i + 1)..plain.len() {
                            let pair = [plain[i].clone(), plain[j].clone()];
                            others.insert(0, sum_of(&pair));
                        }
                    }
                }
                others.insert(0, sum_of(&plain));
            }
            for b in others.iter().chain([&none]) {
                for (lower, upper) in [(q, b), (b, q)] {
                    let gaps = match any {
                        true => [(lower.x == zero).into(); 2],
                        false => [-NEAR, NEAR],
                    };
                    let Some(d) = Self::broken(lower, upper, gaps).next() else {
                        continue;
                    };
                    let both = self.with_a_gap([lower.x, upper.x], d);
                    if self.carries(both, &q.rest)? {
                        return Ok(Some(Ok(())));
                    }
                    let which = usize::from(b.x == zero);
                    asked[which] = asked[which].or(Some(Err(Split::Order(both[0], both[1]))));
                }
            }
        }
        Ok(asked[0].or(asked[1]))
    }

    /// A late means: a new fact (`Ok`), or the split that it takes.
    pub fn order_quotients(&mut self) -> Try<Option<Result<(), Split>>> {
        if !self.products.ordered.0 {
            return Ok(None);
        }
        let all = self.of_monomials();
        if let found @ Some(_) = self.against_near_numbers(&all, false)? {
            return Ok(found);
        } else if self.call.for_search {
            return Ok(None);
        }
        let written = self.as_written();
        let both = [&written[..], &all[..]].concat();
        if self.monotonicity(&written, &both, [0, 1])?
            || self.monotonicity(&all, &written, [0, 1])?
            || self.bounds(&written)?
            || self.orders_at_hand(&all)?
            || self.by_equal_rests(&all)?
        {
            return Ok(Some(Ok(())));
        } else if self.met.wants.more && !self.how.means.more {
            return Ok(None);
        } else if self.by_the_difference(&all)? {
            return Ok(Some(Ok(())));
        }
        self.against_near_numbers(&all, true)
    }

    /// Makes the split. If its cases fail, large records are tried after the outermost split, and the order of factors after the first
    /// outside tries with a product in sight.
    pub fn split_or_order(&mut self, it: Split, goal: Goal) -> Try<P> {
        let first = self.tries == 0
            && !self.products.monomials.is_empty()
            && !std::mem::replace(&mut self.of_products.tried_at_a_split, true);
        let outermost = self.tries == 0 && self.way.path.is_empty();
        let done = match self.split(it, goal) {
            Err(stop) if outermost && !stop.is_final() => self.by_large_records(goal).ok_or(stop),
            done => done,
        };
        match done {
            Err(stop) if first && !stop.is_final() => {
                self.by_the_order_of_factors(goal).ok_or(stop)
            }
            _ => done,
        }
    }

    /// Searches the case again with the order of factors, if that brings something.
    pub fn by_the_order_of_factors(&mut self, goal: Goal) -> Option<P> {
        if self.ground || self.products.ordered.0 || self.products.monomials.is_empty() {
            return None;
        }
        let known = self.equal.seen.len() + self.equal.joined.len() + self.facts.all.len();
        let known = known as u64 + self.epoch();
        if std::mem::replace(&mut self.products.failed_at.0, known) == known {
            return None;
        }
        let began = self.steps();
        let left = SHARE[0].saturating_sub(self.of_products.spent);
        let room = self.ceiling.saturating_sub(began);
        // (one inside a short share leaves steps for those to come)
        let near = (self.tc.room() / SHARE[1]).max(left / 2);
        let done = self.a_try(left.min(near).min(room / SHARE[1]), |s| {
            s.products.ordered.0 = true;
            match s.order_factors()? {
                true => s.close(goal),
                false => match s.order_quotients()? {
                    Some(Ok(())) => s.close(goal),
                    Some(Err(it)) => s.split(it, goal),
                    None => Err(Stop::Open(None)),
                },
            }
        });
        self.of_products.spent += self.steps() - began;
        done.ok()
    }
}

/// Of those with short values, keeps the first `CHOICES` that this means has not brought, and all that it has.
fn first_of_the_text(mut all: Vec<Choice>) -> Vec<Choice> {
    let mut left = CHOICES;
    all.retain(|it| it.at.iter().all(|k| k.bits() <= BITS));
    all.retain(|it| it.brought || left.checked_sub(1).map(|less| left = less).is_some());
    all
}
