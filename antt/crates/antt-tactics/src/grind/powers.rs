// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Powers, opened to products by the form of their exponents.

use super::proof::{Of, P};
use super::splits::Split;
use super::terms::{Head, N};
use super::{Search, Try};
use crate::int::Int;
use crate::omega::kit::K;

/// `c ^ (a + b)` with a numeral `a` is opened only if `c ^ a` has no more bits than about this.
const BITS: i128 = 4_096;
/// How many factors are taken out of a power at a time.
const FACTORS: usize = 3;
/// Powers of one base are related if their exponents differ by no more; a number up to this has few values.
const APART: i128 = 8;

impl Search<'_, '_, '_> {
    fn base_and_exponent(&self, n: N) -> (N, N) {
        (self.kid(n, 0), self.kid(n, 1))
    }

    fn small(&self, n: N) -> Option<i128> {
        self.numeral(n)?.to_i128()
    }

    /// Whether anything was added.
    pub fn take_in_a_power(&mut self, n: N) -> bool {
        self.products.powers.push(n);
        self.by_its_own_form(n)
    }

    /// A numeral's power at a successor is opened at once; all else waits for its means.
    fn by_its_own_form(&mut self, n: N) -> bool {
        let (c, e) = self.base_and_exponent(n);
        let less = (self.numeral(c).filter(|it| it.is_pos())).map(|it| it - &Int::ONE);
        let (step, means) = (self.head(e) == Head::Suc, self.how.means);
        let open = self.numeral(e).is_none();
        let plain = open && self.operation(e) != Some(K::Add);
        if !self.call.for_search {
            let wants = &mut self.met.wants;
            wants.more |= step && less.is_none() && !self.ground;
            wants.exponents |=
                less.is_some() || !plain || step && self.ground || self.products.powers.len() > 1;
            wants.widest |= open;
        }
        let due = means.exponents || step && (means.more || self.numeral(c).is_some());
        let added = due && self.opened(n, e);
        let Some(less) = less.filter(|_| means.exponents && self.products.of_powers.insert((n, n)))
        else {
            return added;
        };
        let (less, one) = (self.numeral_term(&less), self.numeral_term(&Int::ONE));
        let (at, says) = ([less, e].map(|it| self.term(it)), self.order(one, n));
        let ty = self.ty(says);
        let by = self.by(K::PowPos, &at, Of::Type(ty));
        self.know_an_order(one, n, by);
        true
    }

    /// A theorem of `arith` at these numbers, as a path.
    fn by_path(&mut self, k: K, at: &[N], [a, b]: [N; 2]) -> P {
        let at = Vec::from_iter(at.iter().map(|&it| self.term(it)));
        self.by(k, &at, Of::Path(a, b))
    }

    /// The path from `c ^ e` to what it is by the form of `e`.
    fn by_its_exponent(&mut self, c: N, e: N) -> Option<P> {
        let power = |s: &mut Self, k| s.operate(K::Pow, &[c, k]);
        if self.operation(e) == Some(K::Add) {
            let (a, b) = (self.kid(e, 0), self.kid(e, 1));
            let bits = (self.numeral(c)).map_or(0, |it| i128::from(it.bits().div_ceil(8) * 8));
            let cheap = |it| {
                self.small(it)
                    .is_some_and(|k| k <= BITS && bits * k <= BITS)
            };
            ([a, b]
                .iter()
                .all(|&it| self.numeral(it).is_none() || cheap(it)))
            .then_some(())?;
            let (whole, both) = (power(self, e), [power(self, a), power(self, b)]);
            let to = self.operate(K::Mul, &both);
            return Some(self.by_path(K::PowSum, &[c, a, b], [whole, to]));
        }
        // (the exponent and those below it, as far as successors show)
        let mut down = vec![e];
        while let Some(&k) = down.last().filter(|_| down.len() <= FACTORS) {
            down.push(match self.small(k) {
                Some(k @ 1..) if k <= FACTORS as i128 => self.numeral_term(&Int::from(k - 1)),
                None if self.head(k) == Head::Suc => self.kid(k, 0),
                _ => break,
            });
        }
        let last = down.pop()?;
        let (least, one) = (power(self, last), self.numeral_term(&Int::ONE));
        let first = match self.small(last) {
            Some(0) => self.by_path(K::PowNone, &[c], [least, one]),
            _ if down.is_empty() => return None,
            _ => self.refl(least),
        };
        let step = |(less, j): (P, N), &k: &N| {
            let (whole, (power, product)) = (power(self, k), self.ends_of(less));
            let [from, to] = [power, product].map(|it| self.operate(K::Mul, &[c, it]));
            let first = self.by_path(K::PowStep, &[c, j], [whole, from]);
            if from == to {
                return (first, k);
            }
            let then = self.along(from, &[(1, less)], to);
            (self.trans(&[first, then]), k)
        };
        Some(down.iter().rev().fold((first, last), step).0)
    }

    /// Opens the power, once, by the form of `e`, which is the same as its exponent.
    fn opened(&mut self, n: N, e: N) -> bool {
        let (c, own) = self.base_and_exponent(n);
        if self.products.opened_to.get(&n).is_some() || !self.products.of_powers.insert((n, e)) {
            return false;
        }
        let Some(mut path) = self.by_its_exponent(c, e) else {
            return false;
        };
        if own != e {
            let by = self.explain(own, e);
            path = self.at_the_exponent(n, by, path);
        }
        self.open_by(n, path);
        true
    }

    fn open_by(&mut self, n: N, path: P) {
        self.see_and_join(path);
        self.products.opened_to.insert(n, path);
        for (m, factors) in self.monomials() {
            self.without_powers(m, &factors);
        }
    }

    /// The path from the power along `by`, which begins at its exponent, and on along `then`.
    fn at_the_exponent(&mut self, n: N, by: P, then: P) -> P {
        let to = self.ends_of(then).0;
        let first = self.along(n, &[(1, by)], to);
        self.trans(&[first, then])
    }

    /// A late means. Whether anything was added.
    pub fn late_powers(&mut self) -> Try<bool> {
        let all = self.products.powers.so_far();
        let added = all.iter().filter(|&&n| self.by_its_own_form(n)).count() > 0;
        if added {
            return Ok(true);
        }
        if self.how.means.exponents && self.exponents_apart(&all, true)? {
            return Ok(true);
        }
        if !self.how.means.widest {
            return Ok(false);
        }
        let by_the_class = |&n: &N| {
            let form = (self.form(self.kid(n, 1))).filter(|&it| self.head(it) == Head::Suc);
            form.is_some_and(|it| self.opened(n, it))
        };
        Ok(all.iter().any(by_the_class) || self.exponents_apart(&all, false)?)
    }

    fn mark_pow_brought(&mut self, p: N) {
        if !self.products.powers.so_far().contains(&p) {
            self.products.pow_brought.insert(p);
        }
    }

    /// Proves `1 ≤ c ^ d` when `1 ≤ c`, returning `(pow_d, proof)` where `pow_d` is joined with `c ^ d`.
    fn pow_pos_of(&mut self, c: N, d: N) -> Try<Option<(N, P)>> {
        let one = self.numeral_term(&Int::ONE);
        if let Some(less) = self
            .numeral(c)
            .filter(|it| it.is_pos())
            .map(|it| it - &Int::ONE)
        {
            let (less, pow_d) = (self.numeral_term(&less), self.operate(K::Pow, &[c, d]));
            self.mark_pow_brought(pow_d);
            let (at, says) = ([less, d].map(|it| self.term(it)), self.order(one, pow_d));
            let by = self.by(K::PowPos, &at, Of::Type(self.ty(says)));
            self.know_an_order(one, pow_d, by);
            return Ok(Some((pow_d, by)));
        }
        if self.follows_le(one, c)?.is_none() {
            return Ok(None);
        }
        let c_less = self.operate(K::Sub, &[c, one]);
        let sc = self.suc(c_less);
        let Some(p_c) = self.follows_eq(sc, c)? else {
            return Ok(None);
        };
        let sc_pow_d = self.operate(K::Pow, &[sc, d]);
        let c_pow_d = self.operate(K::Pow, &[c, d]);
        self.mark_pow_brought(sc_pow_d);
        self.mark_pow_brought(c_pow_d);
        let (at, says) = (
            [c_less, d].map(|it| self.term(it)),
            self.order(one, sc_pow_d),
        );
        let by = self.by(K::PowPos, &at, Of::Type(self.ty(says)));
        self.know_an_order(one, sc_pow_d, by);
        let p_pow = self.along(sc_pow_d, &[(0, p_c)], c_pow_d);
        self.see_and_join(p_pow);
        Ok(Some((sc_pow_d, by)))
    }

    /// Joins `target` (which converts with `c ^ k`) with `c ^ a * c ^ (k - a)` and asserts `c ^ a ≤ target`
    /// (or `c * c ^ j ≤ target` when `strict` and `a = suc j`).
    fn prove_pow_le(&mut self, c: N, j: N, target: N, k: N, strict: bool) -> Try<bool> {
        let one = self.numeral_term(&Int::ONE);
        let a = if strict { self.suc(j) } else { j };
        if self.follows_le(a, k)?.is_none() {
            return Ok(false);
        }
        let d = self.operate(K::Sub, &[k, a]);
        let sum = self.operate(K::Add, &[a, d]);
        let Some(by_exp) = self.follows_eq(sum, k)? else {
            return Ok(false);
        };
        let pow_sum = self.operate(K::Pow, &[c, sum]);
        if self.operation(pow_sum) != Some(K::Pow) {
            return Ok(false);
        }
        self.mark_pow_brought(pow_sum);
        let Some((pow_d, by_pos)) = self.pow_pos_of(c, d)? else {
            return Ok(false);
        };
        let pow_a = self.operate(K::Pow, &[c, a]);
        let c_pow_d = self.operate(K::Pow, &[c, d]);
        self.mark_pow_brought(pow_a);
        self.mark_pow_brought(c_pow_d);
        let prod = self.operate(K::Mul, &[pow_a, c_pow_d]);
        let p_to_target = self.along(pow_sum, &[(1, by_exp)], target);
        let p_sum = self.by_path(K::PowSum, &[c, a, d], [pow_sum, prod]);
        let p_from_target = self.sym(p_to_target);
        let p_target_prod = self.trans(&[p_from_target, p_sum]);
        self.see_and_join(p_target_prod);
        if strict {
            let _ = self.pow_pos_of(c, j)?;
            let pow_j = self.operate(K::Pow, &[c, j]);
            let stepped = self.operate(K::Mul, &[c, pow_j]);
            let p_step = self.by_path(K::PowStep, &[c, j], [pow_a, stepped]);
            self.see_and_join(p_step);
            if self.numeral(c).is_none() {
                let two = self.numeral_term(&Int::from(2));
                if let Some(ge2) = self.follows_le(two, c)? {
                    let l2 = self.operate(K::Mul, &[pow_j, two]);
                    let r2 = self.operate(K::Mul, &[pow_j, c]);
                    let comm = self.alike_multiplied_out(r2, stepped);
                    self.see_and_join(comm);
                    let says = self.order(l2, r2);
                    let args = [self.term(pow_j), self.term(two), self.term(c), ge2];
                    let le2 = self.by(K::LeMul, &args, Of::Type(self.ty(says)));
                    self.know_an_order(l2, r2, le2);
                }
            }
        }
        let lhs = self.operate(K::Mul, &[pow_a, one]);
        let rhs = self.operate(K::Mul, &[pow_a, pow_d]);
        let says = self.order(lhs, rhs);
        let args = [self.term(pow_a), self.term(one), self.term(pow_d), by_pos];
        let le_mul = self.by(K::LeMul, &args, Of::Type(self.ty(says)));
        self.know_an_order(lhs, rhs, le_mul);
        Ok(true)
    }

    /// Proves power monotonicity `j ≤ k → c ^ j ≤ c ^ k` (and `j < k → c * c ^ j ≤ c ^ k`) when the model violates it,
    /// both between two powers of one base and between a numeral-base power and a seen numeral upper bound.
    pub fn monotone_powers(&mut self) -> Try<bool> {
        let all = self.products.powers.so_far();
        let two = Int::from(2);
        for &m in &all {
            if self.products.pow_brought.contains(&m) {
                continue;
            }
            let (base, j) = self.base_and_exponent(m);
            if self.numeral(base).is_none()
                && self.value(m).is_zero()
                && self.value(base).is_pos()
                && self.products.of_powers.insert((m, m))
                && self.pow_pos_of(base, j)?.is_some()
            {
                return Ok(true);
            }
            for &n in &all {
                if n == m
                    || self.products.pow_brought.contains(&n)
                    || self.products.opened_to.get(&n).is_some()
                {
                    continue;
                }
                self.toil(1);
                let (c, k) = self.base_and_exponent(n);
                if !self.same(c, base) {
                    continue;
                }
                let vj = self.value(j);
                let vk = self.value(k);
                if vj > vk {
                    continue;
                }
                let vm = self.value(m);
                let vn = self.value(n);
                let vc = self.value(c);
                let strict = vj < vk && vc >= two && &vc * &vm > vn;
                let non_strict = vm > vn;
                if !(strict || non_strict) {
                    continue;
                }
                let tag = u64::MAX ^ (self.way.depth.0 << 2 | u64::from(strict) << 1 | 1);
                if !self.products.held_apart.insert((n, m, tag)) {
                    continue;
                }
                if strict && self.prove_pow_le(c, j, n, k, true)? {
                    return Ok(true);
                }
                if non_strict && self.prove_pow_le(c, j, n, k, false)? {
                    return Ok(true);
                }
            }
            // Also compare a numeral-base power `c ^ j` against seen numeral bounds (e.g. `2 ^ place ≤ 2 ^ 63` folded to a numeral).
            let Some(cb) = self
                .numeral(base)
                .filter(|it| *it >= &two && it.bits() <= 64)
                .cloned()
            else {
                continue;
            };
            if self.numeral(j).is_some() {
                continue;
            }
            let vm = self.value(m);
            let vm_plus = &vm + &Int::ONE;
            let seen_nums: Vec<(N, Int)> = self
                .equal
                .seen
                .iter()
                .filter_map(|&u| {
                    let v = self.numeral(u)?;
                    (v.is_pos() && v.bits() <= BITS as u32 && v <= &vm_plus).then(|| (u, v.clone()))
                })
                .collect();
            for (u, bound) in seen_nums {
                let target_bound = if bound < vm {
                    bound.clone()
                } else {
                    &vm - &Int::ONE
                };
                if !target_bound.is_pos() {
                    continue;
                }
                let tried = (u, m, u64::MAX ^ (self.way.depth.0 << 2 | 3));
                if self.products.held_apart.contains(&tried) {
                    continue;
                }
                let (exp, pow_val) = self.floor_log(&cb, &target_bound);
                if self.value(j) > Int::from(exp) {
                    continue;
                }
                self.products.held_apart.insert(tried);
                let k_term = self.numeral_term(&Int::from(exp));
                let target = self.numeral_term(&pow_val);
                if self.prove_pow_le(base, j, target, k_term, false)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// The next case for which `exponents_apart` asks. Else, for a numeral's power with a wrong value: its exponent is proved to be a
    /// numeral (`Ok`), or a split is asked for on a number that it names, which has few values or, under `Means::widest`, the value 0.
    pub fn a_small_exponent(&mut self) -> Try<Option<Result<(), Split>>> {
        if let Some(&(k, sum)) = self.products.apart.get(self.products.apart_asked.at()) {
            self.products.apart_asked.0 += 1;
            return Ok(Some(Err(Split::Equal(k, sum))));
        } else if !self.how.means.exponents {
            return Ok(None);
        }
        for n in self.products.powers.so_far() {
            let (c, e) = self.base_and_exponent(n);
            if self.numeral(c).is_none() || self.operated(n) == Some(self.value(n)) {
                continue;
            }
            let (most, sum) = (self.numeral_term(&Int::from(APART)), self.lin(e));
            let open = (sum.terms.iter().map(|it| it.0)).find(|&x| self.form(x).is_none());
            let value = self.value(open.unwrap_or(e));
            let (zero, value) = (value.is_zero(), self.numeral_term(&value));
            match open {
                Some(x) if zero && self.how.means.widest || self.follows_le(x, most)?.is_some() => {
                    return Ok(Some(Err(Split::Equal(x, value))));
                }
                None if !self.same(e, value)
                    && let Some(p) = self.follows_eq(e, value)? =>
                {
                    self.see_and_join(p);
                    return Ok(Some(Ok(())));
                }
                _ => {}
            }
        }
        Ok(None)
    }

    /// Relates two powers of one base whose exponents differ by a small number (or, for numerals, by any exponent of a power already in
    /// sight). If they only may, a case is asked for, once for each exponent.
    fn exponents_apart(&mut self, all: &[N], numerals_only: bool) -> Try<bool> {
        for &n in all {
            for &m in all {
                if self.products.opened_to.get(&n).is_some() {
                    break;
                }
                self.toil(1);
                let ((c, k), (base, j)) = (self.base_and_exponent(n), self.base_and_exponent(m));
                if numerals_only && (self.numeral(k).is_none() || self.numeral(j).is_none()) {
                    continue;
                }
                let key = (n, m, self.way.depth.0);
                if n == m || !self.same(c, base) || self.products.held_apart.contains(&key) {
                    continue;
                }
                let apart = &self.value(k) - &self.value(j);
                let in_sight = numerals_only
                    && apart.is_pos()
                    && all.iter().any(|&p| {
                        let (b, e) = self.base_and_exponent(p);
                        self.same(c, b) && self.numeral(e) == Some(&apart)
                    });
                if !in_sight && !matches!(apart.to_i128(), Some(1..=APART)) {
                    continue;
                }
                self.products.held_apart.insert(key);
                let apart = self.numeral_term(&apart);
                let sum = self.operate(K::Add, &[j, apart]);
                if let Some(by) = self.follows_eq(k, sum)? {
                    let then = if self.operation(sum) == Some(K::Add) {
                        self.by_its_exponent(c, sum)
                    } else {
                        // `j + apart` computed to a numeral (`sum`); apply `PowSum` directly at `(c, j, apart)`.
                        let power = |s: &mut Self, e| s.operate(K::Pow, &[c, e]);
                        let (whole, both) =
                            (power(self, sum), [power(self, j), power(self, apart)]);
                        let to = self.operate(K::Mul, &both);
                        Some(self.by_path(K::PowSum, &[c, j, apart], [whole, to]))
                    };
                    if let Some(then) = then {
                        let path = if self.same(k, sum) && k == sum {
                            then
                        } else {
                            self.at_the_exponent(n, by, then)
                        };
                        self.open_by(n, path);
                        return Ok(true);
                    }
                } else if !numerals_only && self.products.apart.iter().all(|it| it.0 != k) {
                    self.products.apart.push((k, sum));
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Largest `(k, base ^ k)` such that `base ^ k ≤ bound`, for `base ≥ 2` and `bound ≥ 1`. Each step is paid for.
    fn floor_log(&mut self, base: &Int, bound: &Int) -> (i128, Int) {
        let mut k = 0i128;
        let mut cur = Int::ONE;
        loop {
            self.toil(1);
            let next = self.times(&cur, base);
            if &next > bound || next.bits() > BITS as u32 {
                return (k, cur);
            }
            cur = next;
            k += 1;
        }
    }
}
