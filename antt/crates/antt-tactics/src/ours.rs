// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! antt's own tactics. They get what a plug-in's tactic gets: `tests/calls.rs` compiles these files as a crate of its own,
//! so all that they name of the rest is public.

pub(crate) mod fields;
pub(crate) mod iff;
pub(crate) mod int;
pub(crate) mod linear;
/// Rule-role classification shared by `omega`, `grind_qf`, and `grind`.
///
/// A ruleset (such as `native.Int.linear`) mixes three kinds of lemmas:
/// - forward rules turning an unread or denied premise (`P` or `¬ P`) into facts the solver reads,
/// - backward rules turning an unread or extensionality goal into readable premises, and
/// - atom/trigger lemmas fired by calls and operations in context.
pub(crate) mod roles {
    use crate::omega::kit::Kit;
    use crate::tc::Tc;
    use antt_values::{Cx, DataId, Val, View};

    /// How a lemma turns between user statements and the arithmetic / e-graph core.
    ///
    /// `omega` instantiates `P = T = omega::rules::Pattern`;
    /// `grind` instantiates `P = grind::says::St`, `T = (grind::terms::N, grind::terms::N)`.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub enum TurnRole<P, T = P> {
        /// Fired by calls/atoms in context rather than by turning a statement directly.
        #[default]
        AtAtoms,
        /// Turns an unread premise (`denied == false`) or a denial `¬ P` (`denied == true`) forward.
        /// `target`: what such a rule also turns backward, if its end is a goal that the facts alone do not reach.
        Forward {
            pattern: P,
            denied: bool,
            target: Option<T>,
        },
        /// Turns an unread or extensionality goal backward into its premises.
        Backward(T),
    }

    impl<P, T> TurnRole<P, T> {
        pub fn is_forward(&self) -> bool {
            matches!(self, Self::Forward { .. })
        }

        pub fn is_backward(&self) -> bool {
            self.backward().is_some()
        }

        pub fn is_turning(&self) -> bool {
            !matches!(self, Self::AtAtoms)
        }

        pub fn forward_denied(&self) -> Option<&P> {
            match self {
                Self::Forward {
                    pattern,
                    denied: true,
                    ..
                } => Some(pattern),
                _ => None,
            }
        }

        pub fn backward(&self) -> Option<&T> {
            match self {
                Self::Backward(target) => Some(target),
                Self::Forward { target, .. } => target.as_ref(),
                Self::AtAtoms => None,
            }
        }
    }

    /// Whether `ty` forces to the data type `d`.
    pub fn is_data(tc: &mut Tc, ty: Val, d: DataId) -> bool {
        let ty = tc.m.force(ty);
        matches!(tc.m.view(ty), View::Data(its, ..) if its == d)
    }

    /// `A`, of `A → ⊥`.
    pub fn denied(tc: &mut Tc, kit: &Kit, ty: Val) -> Option<Val> {
        let (dom, pi) = tc.term_pi(ty)?;
        let x = tc.rigid(dom).1;
        let cod = tc.m.pi_cod(pi, x);
        is_data(tc, cod, kit.bottom.0).then_some(dom)
    }

    /// Whether an argument of type `dom` in `pi` acts as a non-dependent premise (and is not `ℕ`).
    pub fn is_premise_like(tc: &mut Tc, cx: Cx, kit: &Kit, dom: Val, pi: Val) -> bool {
        !is_data(tc, dom, kit.nat.0) && tc.nothing_depends_on_it(cx, pi)
    }

    /// No universe, and no data type without an index: a function at hand that ends there is more likely an operation than a proof.
    pub fn may_be_proved_at_hand(tc: &mut Tc, ty: Val) -> bool {
        let ty = tc.m.force(ty);
        match tc.m.view(ty) {
            View::Type(_) => false,
            View::Data(d, _, _, args) => args.len() > tc.m.data(d).params.len(),
            _ => true,
        }
    }
}
pub(crate) mod rules;

pub(crate) mod assumption;
pub(crate) mod cc;
pub(crate) mod grind;
pub(crate) mod grw;
pub(crate) mod hlevel;
pub(crate) mod omega;
pub(crate) mod reify;
pub(crate) mod rw;
pub(crate) mod search;
pub(crate) mod simp;

use crate::{Given, Made, Res, Tc};

// (each tactic's public entry runs in `Tc::by_spelling`)
macro_rules! by_spelling {
    ($($tactic:ident($($flag:ident)?)),*) => {$(
        pub fn $tactic(tc: &mut Tc, given: Given $(, $flag: bool)?) -> Res<Made> {
            tc.by_spelling(|tc| $tactic::$tactic(tc, given $(, $flag)?))
        }
    )*};
}
by_spelling!(assumption(), cc(), grind(ground), grw(), hlevel());
by_spelling!(omega(), reify(), rw(back), search(), simp());

pub use {grind::OPTIONS as OF_GRIND, search::OPTIONS as OF_SEARCH};

/// The prelude's lemmas that tactics name by themselves, beside the theorems of arithmetic.
pub fn lemmas_named() -> impl Iterator<Item = String> {
    let levels = hlevel::LEVELS.map(|it| format!("Prim.Derive.{it}"));
    levels
        .into_iter()
        .chain(grind::FOR_PROPOSITIONS.map(String::from))
}

/// What these files add to the handle.
pub(crate) mod added {
    pub use super::hlevel::{leads::Leading as _, shape::Shapes as _};
    pub use super::rw::{Conditions as _, open::Opens as _};
    pub use super::search::{fit::Records as _, seeker::Formers as _};
    pub use super::simp::{Closes as _, apply::Applies as _, rounds::Carries as _};
    pub use super::{iff::Converses as _, omega::kit::Numerals as _, rules::ReadsRules as _};
}
