// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Universe levels: prenex level parameters on
//! definitions, level expressions `n | α + n | ℓ ⊔ ℓ`, no `Level` type, no `ω` in user hands
//! (`docs/kernel/core.md`, "Universes").
//!
//! A level is kept in *saturated max-plus normal form*
//!
//! ```text
//!     max(n, α₁ + n₁, …, αₖ + nₖ)        n ≥ nᵢ for every i;  α₁ < … < αₖ
//! ```
//!
//! — the representation of Kovács's `simple-univ-poly` experiment (elaboration-zoo,
//! `experiments/simple-univ-poly/Main.hs`, `VFinLevel`), with the constant additionally saturated
//! upward so that it dominates every offset. Saturation is what makes *structural* equality
//! complete for the intended semantics (levels are natural numbers, a parameter ranges over
//! all of them, `⊔` is `max`): evaluating two equal levels at ᾱ = 0 shows their constants
//! agree, and letting one αᵢ alone grow shows it occurs on both sides with the same offset.
//! Hence `1 ⊔ (α+1)` and `α+1` are the same `Level` value and `Type (1 ⊔ (α+1)) ≡ Type (α+1)`
//! holds by `==`.
//!
//! Arithmetic is bounded, and the bounds are arranged so that no honest input meets them and
//! no input at all can wrap around (a wrapped level would be a universe cycle). Every level
//! occurring in a term must be *small* — constant at most [`Level::INPUT_MAX`] = 2²⁴, checked
//! at every `Type ℓ` and `c{ℓ̄}` ([`Level::is_small`]; `ErrorKind::LevelTooLarge`).
//! Storage is `u64`, and every operation that raises a level is checked against [`Level::LIMIT`] = 2⁶².
//!
//! This module is the only place that knows the representation.

use crate::inline_buf::InlineBuf;
use std::fmt;

/// A prenex level parameter of the enclosing definition, by position: in
/// `def f {α β} : …`, `α` is `LevelParam(0)` and `β` is `LevelParam(1)`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct LevelParam(pub u32);

/// A universe level in saturated max-plus normal form (module documentation).
///
/// Equality, hashing and `Debug` are those of `(constant, summands)` — the normal form — however
/// the summands happen to be stored (inline while short, and not canonically: see `Params` below).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Level {
    /// `n`; invariant: `constant >= offset` for every entry of `params`.
    constant: u64,
    /// `(αᵢ, nᵢ)`, strictly increasing in `αᵢ`.
    params: Params,
}

/// Summands a [`Level`] holds inline; a longer list is heap-allocated. One covers the commonest
/// levels — a constant, a single parameter — at one word over a bare vector.
const INLINE_PARAMS: usize = 1;

/// The summand list of a [`Level`].
type Params = InlineBuf<(LevelParam, u64), INLINE_PARAMS>;

/// The filler for a summand buffer's unused inline slots (never read).
const NO_PARAM: (LevelParam, u64) = (LevelParam(0), 0);

impl Level {
    /// The normal form's summands: the constant `n` and the `(αᵢ, nᵢ)`, increasing in `αᵢ`, each
    /// `nᵢ ≤ n` (module documentation). Read-only; for a solver of level equations outside the
    /// kernel (the elaborator's level metavariables are parameters past the declaration's own).
    pub fn summands(&self) -> (u64, &[(LevelParam, u64)]) {
        (self.constant, &*self.params)
    }

    /// `max(n, αᵢ + nᵢ, …)` from its summands, saturating the constant upward so the result is in
    /// normal form whatever the input (`n` is raised to dominate every offset; duplicate or
    /// unordered parameters are merged by `⊔`). `None` past [`Level::LIMIT`]. The inverse of
    /// [`Level::summands`] on normal forms.
    pub fn from_summands(n: u64, params: &[(LevelParam, u64)]) -> Option<Level> {
        if n > Level::LIMIT || params.iter().any(|&(_, k)| k > Level::LIMIT) {
            return None;
        }
        // (sorted once: joined one at a time, a list in falling order is built again at each summand)
        let mut all: Vec<(LevelParam, u64)> = params.to_vec();
        all.sort_unstable();
        let (mut constant, mut kept) = (n, Params::new(NO_PARAM));
        for (at, &(a, k)) in all.iter().enumerate() {
            constant = constant.max(k);
            // (of one parameter's offsets the last is the greatest)
            if all.get(at + 1).is_none_or(|next| next.0 != a) {
                kept.push((a, k));
            }
        }
        Some(Level {
            constant,
            params: kept,
        })
    }

    /// The level whose NORMAL-FORM summands are `(n, params)` — the inverse of
    /// [`Level::summands`] with nothing re-normalized: for the term arena reading back a level it
    /// stored itself (`syntax.rs`, the shared level payloads). The invariant is asserted.
    pub(crate) fn from_normal_summands(
        n: u64,
        summands: impl ExactSizeIterator<Item = (LevelParam, u64)>,
    ) -> Level {
        let mut params = Params::with_capacity(summands.len(), NO_PARAM);
        summands.for_each(|p| params.push(p));
        assert!(
            params.windows(2).all(|w| w[0].0 < w[1].0) && params.iter().all(|&(_, k)| k <= n),
            "from_normal_summands: not a normal form: {n} {params:?}"
        );
        Level {
            constant: n,
            params,
        }
    }

    /// The literal level `n`.
    pub fn constant(n: u32) -> Level {
        Level {
            constant: u64::from(n),
            params: Params::new(NO_PARAM),
        }
    }

    /// `α + n` — in normal form `max(n, α + n)`, which is the same function of `α ∈ ℕ`.
    pub fn param(alpha: LevelParam, n: u32) -> Level {
        Level {
            constant: u64::from(n),
            params: Params::with_first((alpha, u64::from(n))),
        }
    }

    /// `ℓ₁ ⊔ ℓ₂`: pointwise maximum. Saturation is preserved because each side's constant already
    /// dominates that side's offsets.
    pub fn max(&self, other: &Level) -> Level {
        let (ps, qs) = (&*self.params, &*other.params);
        // at most as long as both lists together and usually no longer than the longer one:
        // start inline and let `push` spill, rather than reserve for the bound
        let mut params = Params::new(NO_PARAM);
        let (mut i, mut j) = (0, 0);
        while i < ps.len() || j < qs.len() {
            match (ps.get(i), qs.get(j)) {
                (Some(&(a, m)), Some(&(b, n))) if a == b => {
                    params.push((a, m.max(n)));
                    i += 1;
                    j += 1;
                }
                (Some(&(a, m)), Some(&(b, _))) if a < b => {
                    params.push((a, m));
                    i += 1;
                }
                (Some(_), Some(&(b, n))) | (None, Some(&(b, n))) => {
                    params.push((b, n));
                    j += 1;
                }
                (Some(&(a, m)), None) => {
                    params.push((a, m));
                    i += 1;
                }
                (None, None) => unreachable!(),
            }
        }
        Level {
            constant: self.constant.max(other.constant),
            params,
        }
    }

    /// `self := self ⊔ other`. Where `other`'s parameters all come after `self`'s they are appended, so a join in increasing order costs its length.
    pub fn raise_to(&mut self, other: &Level) {
        match (self.params.last(), other.params.first()) {
            (Some(last), Some(first)) if last.0 >= first.0 => *self = self.max(other),
            _ => {
                other.params.iter().for_each(|&p| self.params.push(p));
                self.constant = self.constant.max(other.constant);
            }
        }
    }

    /// `ℓ + n`. `None` past [`Level::LIMIT`].
    pub fn plus(&self, n: u32) -> Option<Level> {
        self.shift(u64::from(n))
    }

    /// The arithmetic bound: every constant and offset stays at or below this (module doc).
    pub const LIMIT: u64 = 1 << 62;

    /// The input bound: a level written in a term must have constant (hence, by saturation,
    /// every offset) at most this. 2²⁴ universes are more than anyone writes, and small enough
    /// that compounding through any chain of definitions stays far below [`Level::LIMIT`].
    pub const INPUT_MAX: u64 = 1 << 24;

    /// Whether this level is small enough to appear in a term ([`Level::INPUT_MAX`]).
    pub fn is_small(&self) -> bool {
        self.constant <= Level::INPUT_MAX
    }

    fn shift(&self, k: u64) -> Option<Level> {
        let add = |n: u64| n.checked_add(k).filter(|&m| m <= Level::LIMIT);
        let constant = add(self.constant)?;
        let ps = &*self.params;
        let mut params = Params::with_capacity(ps.len(), NO_PARAM);
        for &(a, n) in ps {
            params.push((a, add(n)?));
        }
        Some(Level { constant, params })
    }

    /// Whether every parameter mentioned is among the first `count` — i.e. the level is well-scoped
    /// in a definition with `count` prenex parameters.
    pub fn params_below(&self, count: u32) -> bool {
        self.params.iter().all(|&(LevelParam(a), _)| a < count)
    }
}

#[cfg(test)]
impl Level {
    /// The normal-form invariant: saturated constant, parameters strictly increasing.
    pub(crate) fn invariant_ok(&self) -> bool {
        let ps = &*self.params;
        ps.iter().all(|&(_, n)| n <= self.constant) && ps.windows(2).all(|w| w[0].0 < w[1].0)
    }
}

/// Printed minimally: the constant is omitted when some parameter's offset equals it (it is then
/// implied), `α + 0` prints as `α`, `⊔` joins the summands, and a sum under a `⊔` is
/// parenthesized (`2 ⊔ (α + 1)`). Parameters print as `α0, α1, …` unless the caller supplies
/// names ([`Level::show_with`]).
impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.show_with(&|a| format!("α{}", a.0)))
    }
}

impl Level {
    /// Print with the caller's names for the parameters (the front end knows what the user
    /// called them).
    pub fn show_with(&self, name: &dyn Fn(LevelParam) -> String) -> String {
        let show_constant = self.params.iter().all(|&(_, n)| n < self.constant);
        let several = usize::from(show_constant) + self.params.len() > 1;
        let mut summands = Vec::new();
        if show_constant {
            summands.push(self.constant.to_string());
        }
        for &(a, n) in self.params.iter() {
            let a = name(a);
            summands.push(match (n, several) {
                (0, _) => a,
                (n, false) => format!("{a} + {n}"),
                (n, true) => format!("({a} + {n})"),
            });
        }
        summands.join(" ⊔ ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(i: u32, n: u32) -> Level {
        Level::param(LevelParam(i), n)
    }
    fn c(n: u32) -> Level {
        Level::constant(n)
    }

    /// A `Level` is held by value in the interners' rows, so widening it is a cost to weigh.
    #[test]
    fn a_level_is_five_words() {
        assert_eq!(std::mem::size_of::<Level>(), 40);
        assert_eq!(std::mem::size_of::<Option<Level>>(), 40);
    }

    /// Storage (inline or spilled) never affects equality, hashing, `Debug` or the encoding, and
    /// all four agree with what the derived implementations over a plain vector gave — the
    /// interner (`Terms::level`) relies on exactly this.
    #[test]
    fn storage_is_invisible() {
        use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher, Hash, Hasher};
        // one summand inline, and the same summand in a spilled buffer built by hand (no operation
        // makes that today, and nothing may come to depend on it)
        let p = a(1, 0);
        assert!(matches!(p.params, InlineBuf::Inline { len: 1, .. }));
        let p_heap = Level {
            constant: 0,
            params: InlineBuf::Spilled(vec![(LevelParam(1), 0)]),
        };
        assert_eq!(p, p_heap);
        assert_eq!(format!("{p:?}"), format!("{p_heap:?}"));
        // two summands: `max` spills them (in order); by hand, the same content
        let ab = a(0, 0).max(&a(1, 0));
        assert!(matches!(ab.params, InlineBuf::Spilled(_)));
        let ab_heap = Level {
            constant: 0,
            params: InlineBuf::Spilled(vec![(LevelParam(0), 0), (LevelParam(1), 0)]),
        };
        assert_eq!(ab, ab_heap);
        let h = BuildHasherDefault::<DefaultHasher>::default();
        assert_eq!(h.hash_one(&ab), h.hash_one(&ab_heap));
        assert_eq!(h.hash_one(&p), h.hash_one(&p_heap));
        let mut old = DefaultHasher::new();
        0u64.hash(&mut old);
        vec![(LevelParam(0), 0u64), (LevelParam(1), 0u64)].hash(&mut old);
        assert_eq!(old.finish(), h.hash_one(&ab), "the derived hash over a Vec");
        assert_eq!(format!("{ab:?}"), format!("{ab_heap:?}"));
        assert_eq!(
            format!("{ab:?}"),
            "Level { constant: 0, params: [(LevelParam(0), 0), (LevelParam(1), 0)] }"
        );
        let enc = |l: &Level| {
            let mut v = Vec::new();
            crate::digest::encode_level(l, &mut |b| v.extend_from_slice(b));
            v
        };
        assert_eq!(enc(&ab), enc(&ab_heap));
        // equal content reached by different routes (a join that collapses to one summand)
        let x = a(3, 2).max(&a(3, 1));
        assert_eq!((x.clone(), h.hash_one(&x)), (a(3, 2), h.hash_one(a(3, 2))));
        assert_eq!(c(7).params.len(), 0);
        // three and more summands spill, in order, and stay normal
        let abc = ab.max(&a(2, 1)).max(&a(5, 0)).plus(1).unwrap();
        assert!(matches!(abc.params, InlineBuf::Spilled(_)));
        assert!(abc.invariant_ok());
        assert_eq!(
            abc,
            Level::from_summands(
                2,
                &[
                    (LevelParam(5), 1),
                    (LevelParam(2), 2),
                    (LevelParam(1), 1),
                    (LevelParam(0), 1)
                ]
            )
            .unwrap()
        );
        // instantiating under spilled and inline arguments of equal content agrees
    }

    /// `Type (1 ⊔ (α+1)) ≡ Type (α+1)` at the level of this module.
    #[test]
    fn saturation_identifies_redundant_constants() {
        assert_eq!(c(1).max(&a(0, 1)), a(0, 1));
        assert_eq!(c(0).max(&a(0, 3)), a(0, 3));
        assert_ne!(c(2).max(&a(0, 1)), a(0, 1)); // max(2, α+1) ≠ α+1 at α = 0
    }

    /// Kovács's example: `suc (max x (max y z)) ≡ max (suc y) (max (suc z) (suc x))`.
    #[test]
    fn normal_form_is_insensitive_to_association_order_and_distribution_of_succ() {
        let s = |l: Level| l.plus(1).unwrap();
        let lhs = s(a(0, 0).max(&a(1, 0).max(&a(2, 0))));
        let rhs = s(a(1, 0)).max(&s(a(2, 0)).max(&s(a(0, 0))));
        assert_eq!(lhs, rhs);
        assert_eq!(a(0, 0).max(&a(0, 0)), a(0, 0));
        assert_eq!(a(1, 2).max(&a(0, 1)), a(0, 1).max(&a(1, 2)));
    }

    #[test]
    fn succ_moves_every_summand() {
        assert_eq!(c(0).plus(1).unwrap(), c(1));
        assert_eq!(a(0, 0).plus(1).unwrap(), a(0, 1));
        assert_eq!(c(3).max(&a(0, 1)).plus(1).unwrap(), c(4).max(&a(0, 2)));
    }

    #[test]
    fn arithmetic_is_bounded_not_wrapping() {
        let near = Level::from_summands(Level::LIMIT - 1, &[]);
        assert!(near.is_none_or(|l| l.plus(u32::MAX).is_none()));
        assert!(
            c(u32::MAX).plus(u32::MAX).is_some(),
            "ordinary large levels are fine"
        );
    }

    /// `from_summands` inverts `summands` on normal forms and normalizes anything else (an
    /// outside solver can never hand the kernel a level that is equal but compares unequal).
    #[test]
    fn summands_round_trip_and_normalize() {
        for l in [
            c(0),
            c(3),
            a(0, 0),
            a(1, 2),
            c(2).max(&a(0, 1)).max(&a(3, 2)),
        ] {
            let (n, ps) = l.summands();
            assert_eq!(Level::from_summands(n, ps).unwrap(), l);
        }
        // an unsaturated constant is raised; unordered or repeated parameters are merged
        let l = Level::from_summands(
            0,
            &[(LevelParam(1), 2), (LevelParam(0), 1), (LevelParam(1), 0)],
        )
        .unwrap();
        assert!(l.invariant_ok());
        assert_eq!(l, a(0, 1).max(&a(1, 2)));
        assert_eq!(l.summands().0, 2);
        assert!(Level::from_summands(Level::LIMIT + 1, &[]).is_none());
    }

    /// A long list in falling order costs a sort, not a rebuild at each summand (which would take minutes here).
    #[test]
    fn many_summands_in_falling_order_are_quick() {
        let n = 1_000_000u32;
        let falling: Vec<_> = (0..n).rev().map(|i| (LevelParam(i), 1)).collect();
        let twice = [falling.clone(), falling].concat();
        let l = Level::from_summands(0, &twice).unwrap();
        assert_eq!(l.summands().0, 1);
        assert_eq!(l.summands().1.len(), n as usize);
        assert!(l.invariant_ok());
    }

    #[test]
    fn scoping() {
        assert!(c(5).params_below(0));
        assert!(a(1, 0).params_below(2));
        assert!(!a(1, 0).params_below(1));
    }

    #[test]
    fn display_is_minimal() {
        assert_eq!(c(0).to_string(), "0");
        assert_eq!(a(0, 0).to_string(), "α0");
        assert_eq!(a(0, 1).to_string(), "α0 + 1");
        assert_eq!(c(1).max(&a(0, 1)).to_string(), "α0 + 1");
        assert_eq!(c(2).max(&a(0, 1)).to_string(), "2 ⊔ (α0 + 1)");
        assert_eq!(a(0, 1).max(&a(1, 0)).to_string(), "(α0 + 1) ⊔ α1");
        assert_eq!(a(0, 0).max(&a(1, 0)).to_string(), "α0 ⊔ α1");
    }
}
