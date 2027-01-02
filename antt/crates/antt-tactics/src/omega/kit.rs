// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The set `arith` in a call's hands: which entry is which member, and terms that apply them. Also numerals.

use crate::int::Int;
use crate::list::{Entry, Is};
use crate::tc::Tc;
use antt_tree::rows::Kernel;
use antt_values::{ConId, DataId, DefId, Lenv, Node, Tm, Val, View};
use num_bigint::BigUint;

macro_rules! members {
    ($($k:ident $module:literal $name:literal)*) => {
        /// The members, in the order of the set.
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
        pub enum K { $($k),* }

        /// Each with its name, bare and whole.
        const ALL: &[(K, &str, &str)] = &[$((K::$k, $name, concat!("Prim.Native.Nat.", $module, $name))),*];
    };
}

members! {
    Add "" "◌+◌" Mul "" "◌*◌" Sub "" "◌-◌" Div "" "◌/◌" Mod "" "◌%◌" Min "" "min" Max "" "max" Pred "" "pred" Pow "" "◌^◌"
    BothWays "Arith." "both_ways" ByContra "Arith." "by_contra" NotLe "Arith." "not-le" FromFalse "Arith." "from_false"
    LeCases "Arith." "le_cases" NeCases "Arith." "ne_cases" SubCases "Arith." "sub_cases" PredCases "Arith." "pred_cases"
    MinCases "Arith." "min_cases" MaxCases "Arith." "max_cases" ModCases "Arith." "mod_cases"
    SubSplit "Arith." "sub_split" MinSplit "Arith." "min_split" MaxSplit "Arith." "max_split"
    DivFact "Arith." "div_fact" ModFact "Arith." "mod_fact" DivAny "Arith." "div_any"
    PowNone "Arith." "pow_none" PowStep "Arith." "pow_step" PowSum "Arith." "pow_sum" PowPos "Arith." "pow_pos"
    LeMul "Arith." "le_mul"
    CompareLt "Arith." "compare-lt" CompareEq "Arith." "compare-eq" CompareGt "Arith." "compare-gt"
    Ev "Arith." "ev" Clash "Arith." "clash" Follows "Arith." "follows" Same "Arith." "same"
}

/// The size of the set.
pub const KIT: usize = ALL.len();
/// The operations stand first.
const OPERATIONS: usize = K::Pow as usize + 1;

/// Which member it is, and the item.
pub type Piece = (K, DefId);

#[derive(Clone)]
pub struct Kit {
    /// the three data types of which statements are made, as items and as terms
    pub nat: (DataId, Tm),
    pub le: (DataId, Tm),
    pub bottom: (DataId, Tm),
    pub suc: ConId,
    /// the values of `nat` and `bottom`
    pub numbers: Val,
    pub absurd: Val,
    defs: [DefId; KIT],
    /// the references that have been written
    heads: [Option<Tm>; KIT],
}

/// `None`: the entry is no bare name of a member. The place `likely` in `K` is tried first, since a set comes in its order.
pub fn piece(tc: &mut Tc, entry: &Entry, likely: usize) -> Option<Piece> {
    let Is::Name(heads) = &entry.is else {
        return None;
    };
    let ([head], false) = (&heads[..], entry.back) else {
        return None;
    };
    let row = tc.row(head);
    let (Kernel::Def(d) | Kernel::Sealed(d)) = row.kernel else {
        return None;
    };
    let named = |it: &&(K, &str, &str)| it.1 == row.name;
    let it = (ALL.get(likely).filter(named)).or_else(|| ALL.iter().find(named))?;
    (tc.looks.built_in(it.2) == Some(d)).then(|| (it.0, tc.m.def_id(d)))
}

/// Sorts the members out.
pub fn apart(tc: &mut Tc, all: impl IntoIterator<Item = Entry>) -> (Vec<Piece>, Vec<Entry>) {
    let mut likely = 0;
    let all = Vec::from_iter(all.into_iter().map(|entry| {
        let it = piece(tc, &entry, likely);
        likely = it.map_or(likely, |it| it.0 as usize + 1);
        (it, entry)
    }));
    let pieces = Vec::from_iter(all.iter().filter_map(|it| it.0));
    let others = all.into_iter().filter(|it| it.0.is_none());
    (pieces, others.map(|it| it.1).collect())
}

/// None is missing.
pub fn is_whole(pieces: &[Piece]) -> bool {
    let had = pieces.iter().fold(0u64, |had, it| had | 1 << it.0 as u32);
    had.count_ones() as usize == KIT
}

impl Kit {
    /// `None`: a member is missing, or the theorems' ℕ is not the type of the native numerals.
    pub fn of(tc: &mut Tc, pieces: &[Piece]) -> Option<Kit> {
        is_whole(pieces).then_some(())?;
        let mut defs = [pieces[0].1; KIT];
        pieces.iter().for_each(|it| defs[it.0 as usize] = it.1);
        // (a b : ℕ) → (b < a → ⊥) → a ≤ b
        let ty = tc.m.type_text(defs[K::ByContra as usize]);
        let (nat, ty) = pi(tc, ty)?;
        let (denial, order) = pi(tc, pi(tc, ty)?.1)?;
        let (bottom, le) = (pi(tc, denial)?.1, tc.m.terms.head_of(order));
        let [nat, le, bottom] = [nat, le, bottom].map(|t| Some((data(tc, t)?, t)));
        let (nat, le, bottom) = (nat?, le?, bottom?);
        let bound = tc.looks.literals("nat")?;
        (tc.sort_id(bound).0 == nat.0).then_some(())?;
        Some(Kit {
            suc: ConId(tc.m.data(nat.0).first_con.0 + 1),
            numbers: tc.m.closed(Lenv::NONE, nat.1),
            absurd: tc.m.closed(Lenv::NONE, bottom.1),
            nat,
            le,
            bottom,
            defs,
            heads: [None; KIT],
        })
    }

    pub fn def(&self, k: K) -> DefId {
        self.defs[k as usize]
    }

    /// Which of the set's operations this is.
    pub fn operation(&self, d: DefId) -> Option<K> {
        let k = self.defs[..OPERATIONS].iter().position(|&it| it == d)?;
        Some(ALL[k].0)
    }

    /// A call of the member.
    pub fn call(&mut self, tc: &mut Tc, k: K, args: &[Tm]) -> Tm {
        let d = self.def(k);
        let head = *self.heads[k as usize].get_or_insert_with(|| tc.def(d, &[]));
        tc.app(head, args)
    }

    /// The type `a ≡ b`, as the theorems write it.
    pub fn path(&self, tc: &mut Tc, a: Tm, b: Tm) -> Tm {
        self.path_of(tc, self.nat.1, a, b)
    }

    /// `Path {0} ty a b`, as the theorems write it.
    pub fn path_of(&self, tc: &mut Tc, ty: Tm, a: Tm, b: Tm) -> Tm {
        let mut t = tc.m.type_text(self.def(K::BothWays));
        while let Some((_, rest)) = pi(tc, t) {
            t = rest;
        }
        tc.app(tc.m.terms.head_of(t), &[ty, a, b])
    }

    /// `(compare_def, Ordering DataId, sort, levels, Ordering Tm, first ConId)` from `K::CompareLt`.
    pub fn ordering(&self, tc: &mut Tc) -> (DefId, DataId, u32, antt_values::Levels, Tm, ConId) {
        let mut rest = tc.m.type_text(self.def(K::CompareLt));
        let mut path_ty = Tm(0);
        for _ in 0..3 {
            let Some((a, b)) = pi(tc, rest) else {
                unreachable!("the type of compare-lt");
            };
            (path_ty, rest) = (a, b);
        }
        let args = tc.m.terms.applied(path_ty).1;
        let ord_tm = args[0];
        let cmp_call = args[1];
        let Node::Data(ord_data, ord_sort, ord_levels) = tc.m.node(ord_tm) else {
            unreachable!("Ordering data");
        };
        let cmp_def =
            tc.m.terms
                .def(tc.m.terms.head_of(cmp_call))
                .expect("compare")
                .0;
        let first_con = tc.m.data(ord_data).first_con;
        (cmp_def, ord_data, ord_sort, ord_levels, ord_tm, first_con)
    }

    /// That `a < b`, of two numerals for which it holds.
    pub fn below(&mut self, tc: &mut Tc, a: Tm, b: Tm) -> Tm {
        // (a b : ℕ) → Path Ordering (compare a b) lt → a < b
        let ty = tc.m.type_text(self.def(K::CompareLt));
        let premise = || Some(pi(tc, pi(tc, pi(tc, ty)?.1)?.1)?.0);
        let less = premise().and_then(|t| tc.m.terms.children(t).last().copied());
        let answer = tc.path(less.expect("the type of a member"));
        self.call(tc, K::CompareLt, &[a, b, answer])
    }

    /// The data type of the member's first or second argument: its former, and its first constructor.
    pub fn data_of(&self, tc: &mut Tc, k: K, second: bool) -> (Tm, ConId) {
        let ty = tc.m.type_text(self.def(k));
        let rest = || {
            if second {
                Some(pi(tc, ty)?.1)
            } else {
                Some(ty)
            }
        };
        let former = || Some(tc.m.terms.head_of(pi(tc, rest()?)?.0));
        let it = former().and_then(|t| Some((t, data(tc, t)?)));
        let (former, d) = it.expect("the type of a member");
        (former, tc.m.data(d).first_con)
    }
}

fn pi(tc: &Tc, t: Tm) -> Option<(Tm, Tm)> {
    match tc.m.node(t) {
        Node::Pi(a, b) => Some((a, b)),
        _ => None,
    }
}

fn data(tc: &Tc, t: Tm) -> Option<DataId> {
    match tc.m.node(t) {
        Node::Data(d, ..) => Some(d),
        _ => None,
    }
}

/// Between `Int` and the machine's numerals. A long one is paid for by its length.
pub trait Numerals {
    /// `None`: it is no numeral as it stands.
    fn number(&mut self, v: Val) -> Option<Int>;
    /// `n` is not below 0.
    fn numeral(&mut self, n: &Int) -> Tm;
    fn numeral_value(&mut self, n: &Int) -> Val;
}

impl Numerals for Tc<'_, '_> {
    fn number(&mut self, v: Val) -> Option<Int> {
        match self.m.view(v) {
            View::Nat(n) => Some(Int::from(i128::from(n))),
            View::Big => {
                let limbs = self.m.words_of(v);
                self.m.meter.tick(limbs.len() as u64 / 4);
                let bytes = Vec::from_iter(limbs.iter().flat_map(|w| w.0.to_le_bytes()));
                Some(Int::from_le_bytes(false, &bytes))
            }
            _ => None,
        }
    }

    fn numeral(&mut self, n: &Int) -> Tm {
        if let Some(n) = n.to_i128().and_then(|n| u64::try_from(n).ok()) {
            return self.m.nat_node(n);
        }
        self.m.meter.tick(u64::from(n.bits()) / 256);
        let digit = |c: &[u8]| c.iter().rev().fold(0, |d, &b| d << 8 | u32::from(b));
        let digits = Vec::from_iter(n.to_le_bytes().chunks(4).map(digit));
        self.mk(Node::Big(&digits))
    }

    fn numeral_value(&mut self, n: &Int) -> Val {
        let small = n.to_i128().and_then(|n| u64::try_from(n).ok());
        if let Some(n) = small.filter(|&n| n <= Val::MAX_NAT) {
            return Val::nat(n);
        }
        self.m.meter.tick(u64::from(n.bits()) / 256);
        self.m.of_wide(&BigUint::from_bytes_le(&n.to_le_bytes()))
    }
}
