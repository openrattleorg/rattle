// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `omega` (s4 §4.13): linear arithmetic over the native numbers.

mod atoms;
/// Native `Prim.Native.Nat.compare` and Boolean comparison (`leb`, `ltb`, `eqb`, `not`, etc.) reading and proof turning for `omega`.
///
/// Any equation `e (compare a b) ≡ c` or `c ≡ e (compare a b)` (or its denial) where `e` is 0..=2 eliminations of 0-parameter
/// enumerations with constant constructor arms (covering `compare`, `leb`, `ltb`, `eqb`, `not ∘ leb`, etc.) is turned into its
/// exact arithmetic equivalent (`a < b`, `a ≡ b`, `b < a`, `a ≤ b`, `b ≤ a`, `a ≢ b`, or `⊥`) using only `Prim.Native.Nat.Arith`.
mod compare {
    use super::Call;
    use super::kit::K;
    use super::proof::{Node as P, Pf};
    use super::read::Stated;
    use super::rules::Given;
    use super::write::{Exs, Node as Ex, added_up};
    use antt_values::globals::Con;
    use antt_values::{Binder, ConId, Cx, DataId, Levels, Node as Tn, Tag, Tm, Val, View};
    use std::rc::Rc;

    /// Step budget for forcing one side or arm when recognizing a comparison equation.
    const COMPARE_STEPS: u64 = 256;

    /// One `elim D (λ _. out_ty) c_0 … c_{k-1} acc` layer around `compare a b`.
    #[derive(Clone)]
    pub struct ElimLayer {
        pub data: DataId,
        pub sort: u32,
        pub out_data: DataId,
        pub out_sort: u32,
        pub out_levels: Levels,
        pub arms: Vec<ConId>,
    }

    /// A recognized comparison equation (or its denial) ready to turn forward or backward.
    pub struct CompareInfo {
        pub data: DataId,
        pub sort: u32,
        pub levels: Levels,
        pub con_count: u32,
        pub first_con: ConId,
        pub target: u32,
        pub target_con: ConId,
        pub flipped: bool,
        pub negated: bool,
        pub a: Val,
        pub b: Val,
        /// Innermost (`Ordering`) first, outermost last.
        pub layers: Vec<ElimLayer>,
        /// Final constructor index in `data` for `[lt, eq, gt]`.
        pub arms: [u32; 3],
        /// Whether arm `k` is compatible with the hypothesis / target.
        pub mask: [bool; 3],
        pub stated: Stated,
        pub stated_ty: Val,
    }

    impl Call<'_, '_, '_> {
        /// Recognizes `Path D (e (compare a b)) target`, `Path D target (e (compare a b))`, or its denial `… → ⊥`.
        pub fn read_compare(&mut self, cx: Cx, ty: Val) -> Option<Rc<CompareInfo>> {
            let head = self.tc.m.force(ty);
            if head.tag() == Tag::Pi {
                let dom = self.tc.m.pi_dom(head);
                let x = match self.tc.mentions_its_variable(head) {
                    true => self.tc.m.assume(cx, dom).1,
                    false => Val::STAR,
                };
                let cod = self.tc.m.pi_cod(head, x);
                let cod = self.tc.m.force(cod);
                let is_bot =
                    matches!(self.tc.m.view(cod), View::Data(d, ..) if d == self.kit.bottom.0);
                if !is_bot {
                    return None;
                }
                let dom = self.tc.m.force(dom);
                return self.read_compare_eq(cx, dom, true);
            }
            self.read_compare_eq(cx, head, false)
        }

        fn read_compare_eq(&mut self, cx: Cx, ty: Val, negated: bool) -> Option<Rc<CompareInfo>> {
            let (cmp_def, ord_data, _, _, _, ord_first) = self.kit.ordering(self.tc);
            let m = &mut *self.tc.m;
            let View::Ext(1, family, &[[from, _], [to, _]]) = m.view(ty) else {
                return None;
            };
            let end = |t| match m.node(t) {
                Tn::Eq(r, s) if m.terms.var(r) == Some(0) => Some(s),
                Tn::Eq(r, s) if m.terms.var(s) == Some(0) => Some(r),
                _ => None,
            };
            let ends = (m.node(end(from)?), m.node(end(to)?));
            matches!(ends, (Tn::Zero, Tn::One) | (Tn::One, Tn::Zero)).then_some(())?;
            let varies = m.terms.mentions(family, 0, 1) || m.terms.rooted(family);
            let along = match varies {
                true => Val::dim(m.fresh(ty.flags())),
                false => Val::ZERO,
            };
            let [along, zero, one] = [along, Val::ZERO, Val::ONE].map(|r| m.raw([r]));
            let line = m.family(ty, along);
            let line = m.within(COMPARE_STEPS, |m| m.force(line))?;
            let View::Data(data, sort, _, d_args) = m.view(line) else {
                return None;
            };
            if !d_args.is_empty() || !m.data(data).params.is_empty() || m.data(data).levels > 0 {
                return None;
            }
            // (the proof eliminates into `Type 0`, with a term for each constructor)
            let small = m.level_nat(0);
            let info = m.data(data);
            let plain = |it: &Con| it.fields.is_empty() && it.dims == 0;
            if info.universe != small || info.sorts.len() != 1 || !info.cons.iter().all(plain) {
                return None;
            }
            let (con_count, first_con) = (info.cons.len() as u32, info.first_con);
            if !(2..=4).contains(&con_count) {
                return None;
            }
            let levels = m.levels(&[]);
            let lhs = m.on_a_face(ty, zero)?;
            let lhs = m.within(COMPARE_STEPS, |m| m.force(lhs))?;
            let rhs = m.on_a_face(ty, one)?;
            let rhs = m.within(COMPARE_STEPS, |m| m.force(rhs))?;
            let as_con = |v: Val| match m.view(v) {
                View::Con(c, args) if args.is_empty() && m.con_ref(c).data == data => {
                    Some((c, m.con_ref(c).at))
                }
                _ => None,
            };
            let (scrut, target_con, target, flipped) = match (as_con(lhs), as_con(rhs)) {
                (None, Some((c, idx))) => (lhs, c, idx, false),
                (Some((c, idx)), None) => (rhs, c, idx, true),
                _ => return None,
            };
            // Peel 0..=2 constant-constructor eliminations down to `compare a b`.
            let mut cur = scrut;
            let mut cur_out = (data, sort, levels);
            let mut rev_layers: Vec<ElimLayer> = Vec::new();
            for _ in 0..=2 {
                match m.view(cur) {
                    View::Call(d, _, args) | View::Rigid(d, _, args)
                        if d == cmp_def && args.len() == 2 =>
                    {
                        let (a, b) = (args.get(0), args.get(1));
                        let mut layers = rev_layers;
                        layers.reverse();
                        // Compute final constructor index in `data` for each of `[lt, eq, gt]`.
                        let mut arms = [0u32; 3];
                        for k in 0..3u32 {
                            let mut c = ConId(ord_first.0 + k);
                            for layer in &layers {
                                let idx = m.con_ref(c).at as usize;
                                c = *layer.arms.get(idx)?;
                            }
                            if m.con_ref(c).data != data {
                                return None;
                            }
                            arms[k as usize] = m.con_ref(c).at;
                        }
                        let mask = [
                            (arms[0] == target) ^ negated,
                            (arms[1] == target) ^ negated,
                            (arms[2] == target) ^ negated,
                        ];
                        // Skip tautologies (nothing learned forward, trivial backward if ever needed).
                        if mask == [true, true, true] {
                            return None;
                        }
                        let (stated, stated_ty) = self.stated_for_mask(cx, a, b, mask)?;
                        return Some(Rc::new(CompareInfo {
                            data,
                            sort,
                            levels,
                            con_count,
                            first_con,
                            target,
                            target_con,
                            flipped,
                            negated,
                            a,
                            b,
                            layers,
                            arms,
                            mask,
                            stated,
                            stated_ty,
                        }));
                    }
                    View::Elim(esort, on, cases, indices)
                        if indices.is_empty() && rev_layers.len() < 2 =>
                    {
                        let part = m.elim_part(cases, Some(esort));
                        let edata = DataId(m.aux(part));
                        let einfo = m.data(edata);
                        if !einfo.params.is_empty() || einfo.levels > 0 || einfo.sorts.len() != 1 {
                            return None;
                        }
                        let (_, shared) = m.function(part);
                        let ncons = einfo.cons.len();
                        if shared.len() != 1 + ncons {
                            return None;
                        }
                        let mut arm_cons = Vec::with_capacity(ncons);
                        for i in 0..ncons {
                            let v = m.within(COMPARE_STEPS, |m| m.force(shared.get(1 + i)))?;
                            let View::Con(c, cargs) = m.view(v) else {
                                return None;
                            };
                            if !cargs.is_empty() || m.con_ref(c).data != cur_out.0 {
                                return None;
                            }
                            arm_cons.push(c);
                        }
                        let elevels = m.levels(&[]);
                        rev_layers.push(ElimLayer {
                            data: edata,
                            sort: esort,
                            out_data: cur_out.0,
                            out_sort: cur_out.1,
                            out_levels: cur_out.2,
                            arms: arm_cons,
                        });
                        cur_out = (edata, esort, elevels);
                        cur = m.within(COMPARE_STEPS, |m| m.force(on))?;
                        if rev_layers.len() == 2 && edata != ord_data {
                            return None;
                        }
                    }
                    _ => return None,
                }
            }
            None
        }

        fn stated_for_mask(
            &mut self,
            cx: Cx,
            a: Val,
            b: Val,
            mask: [bool; 3],
        ) -> Option<(Stated, Val)> {
            let suc_a = self.tc.m.con_value(self.kit.suc, &[a]);
            let suc_b = self.tc.m.con_value(self.kit.suc, &[b]);
            let le_val = |call: &mut Self, x: Val, y: Val| {
                let le_fn = call.tc.m.closed(antt_values::Lenv::NONE, call.kit.le.1);
                call.tc.m.apps(le_fn, [x, y])
            };
            let eq_val = |call: &mut Self, x: Val, y: Val| {
                let mut t = call.tc.m.type_text(call.kit.def(K::BothWays));
                while let Tn::Pi(_, rest) = call.tc.m.node(t) {
                    t = rest;
                }
                let path_fn = call
                    .tc
                    .m
                    .closed(antt_values::Lenv::NONE, call.tc.m.terms.head_of(t));
                call.tc.m.apps(path_fn, [call.kit.numbers, x, y])
            };
            match mask {
                [true, false, false] => Some((Stated::Le(suc_a, b), le_val(self, suc_a, b))),
                [false, true, false] => Some((Stated::Eq(a, b), eq_val(self, a, b))),
                [false, false, true] => Some((Stated::Le(suc_b, a), le_val(self, suc_b, a))),
                [true, true, false] => Some((Stated::Le(a, b), le_val(self, a, b))),
                [false, true, true] => Some((Stated::Le(b, a), le_val(self, b, a))),
                [true, false, true] => {
                    let a_tm = self.tc.m.quote(cx, a);
                    let b_tm = self.tc.m.quote(cx, b);
                    let eq_tm = self.kit.path(self.tc, a_tm, b_tm);
                    let pi_tm = self.tc.mk(Tn::Pi(eq_tm, self.kit.bottom.1));
                    let ne_ty = self.tc.m.eval_in(cx.env, pi_tm);
                    Some((Stated::NotEq(a, b), ne_ty))
                }
                [false, false, false] => Some((Stated::Absurd, self.kit.absurd)),
                [true, true, true] => None,
            }
        }

        /// Forward turning for a hypothesis `given : Path D (e (compare a b)) target` (or its denial).
        pub fn turn_compare_forward(&mut self, cx: Cx, given: Given) -> Option<(Stated, Pf)> {
            let info = self.read_compare(cx, given.ty)?;
            let stated = info.stated;
            let pf = self.pf(P::CompareForward(info, given.proof));
            Some((stated, pf))
        }

        /// Backward turning for a goal `ty = Path D (e (compare a b)) target`.
        pub fn turn_compare_backward(&mut self, cx: Cx, ty: Val) -> Option<(Pf, Val)> {
            let info = self.read_compare(cx, ty)?;
            if info.negated {
                return None;
            }
            let premise = info.stated_ty;
            let rule = self.pf(P::CompareBackward(info));
            Some((rule, premise))
        }

        /// Builds a closed proof term for one of 5 arithmetic contradictions:
        /// 0: `a < b → a ≡ b → ⊥`, 1: `b < a → a ≡ b → ⊥`, 2: `a < b → b < a → ⊥`,
        /// 3: `a ≤ b → b < a → ⊥`, 4: `b ≤ a → a < b → ⊥`.
        fn denial_of(&mut self, which: usize, [a, b]: [Tm; 2], [p, q]: [Tm; 2]) -> Tm {
            let (term, first) = self.compare_denials[which].unwrap_or_else(|| {
                let mut exs = Exs::default();
                let [x, y] = [0, 1].map(|i| exs.mk(Ex::At(i)));
                let [lt, gt] = [(x, y), (y, x)].map(|(u, v)| (false, exs.mk(Ex::Suc(u)), v, 1));
                let [le, ge] = [(x, y), (y, x)].map(|(u, v)| (false, u, v, 1));
                let same = |k| (true, x, y, k);
                let facts = [[lt, same(-1)], [gt, same(1)], [lt, gt], [le, gt], [ge, lt]][which];
                let it = added_up(self.tc, &mut self.kit, &exs, &facts);
                let pair = (it.term, it.atoms[0] as usize);
                self.compare_denials[which] = Some(pair);
                pair
            });
            let args = [
                if first == 0 { a } else { b },
                if first == 0 { b } else { a },
                p,
                q,
            ];
            self.tc.app(term, &args)
        }

        /// Builds `e(var_o)` by folding `info.layers` over `var_o`.
        fn eval_layers(&mut self, info: &CompareInfo, mut acc: Tm) -> Tm {
            let zero = self.tc.m.level_nat(0);
            let h = self.tc.m.name("_");
            for layer in &info.layers {
                let out_ty = self
                    .tc
                    .mk(Tn::Data(layer.out_data, layer.out_sort, layer.out_levels));
                let motive = self.tc.m.out().lam(h, Binder::Term, out_ty);
                let mut args = vec![motive];
                for &c in &layer.arms {
                    args.push(self.tc.mk(Tn::Con(c, &[])));
                }
                args.push(acc);
                let lv = self.tc.m.levels(&[zero]);
                let elim = self.tc.m.elim_node(layer.data, layer.sort, lv);
                acc = self.tc.app(elim, &args);
            }
            acc
        }

        /// `Path D lhs rhs` (flipping sides if `info.flipped`).
        fn eq_in_data(&mut self, info: &CompareInfo, expr: Tm) -> Tm {
            let data_ty = self.tc.mk(Tn::Data(info.data, info.sort, info.levels));
            let target = self.tc.mk(Tn::Con(info.target_con, &[]));
            match info.flipped {
                false => self.kit.path_of(self.tc, data_ty, expr, target),
                true => self.kit.path_of(self.tc, data_ty, target, expr),
            }
        }

        /// Proof of `⊥` from `path : Path D c_left c_right` where `c_left != c_right`.
        fn apart_constructors(&mut self, info: &CompareInfo, left_idx: u32, path_tm: Tm) -> Tm {
            let zero = self.tc.m.level_nat(0);
            let one = self.tc.m.level_succ(zero);
            let type0 = self.tc.mk(Tn::Type(zero));
            let h = self.tc.m.name("_");
            let motive = self.tc.m.out().lam(h, Binder::Term, type0);
            let yes = self.kit.nat.1;
            let no = self.kit.bottom.1;
            let mut args = vec![motive];
            for idx in 0..info.con_count {
                args.push(if idx == left_idx { yes } else { no });
            }
            // Inside `Coe`, dimension `i` is `var(0)`, so `path_tm` is shifted by 1.
            let path_under_i = self.tc.m.shift(path_tm, 1);
            let i_var = self.tc.m.out().var(0);
            let at_i = self.tc.mk(Tn::ExtApp(path_under_i, &[i_var]));
            args.push(at_i);
            let lv = self.tc.m.levels(&[one]);
            let elim = self.tc.m.elim_node(info.data, info.sort, lv);
            let line = self.tc.app(elim, &args);
            let [r0, r1] = [Tn::Zero, Tn::One].map(|it| self.tc.mk(it));
            let nat0 = self.tc.m.nat_node(0);
            let i_name = self.tc.m.name("i");
            self.tc
                .m
                .out()
                .named(Tn::Coe([r0, r1, line, nat0]), &[i_name])
        }

        /// `elim ⊥ {0} (λ _. goal_tm) absurd_tm`.
        fn exfalso(&mut self, goal_tm: Tm, absurd_tm: Tm) -> Tm {
            let zero = self.tc.m.level_nat(0);
            let lv = self.tc.m.levels(&[zero]);
            let elim = self.tc.m.elim_node(self.kit.bottom.0, 0, lv);
            let h = self.tc.m.name("_");
            let goal_1 = self.tc.m.shift(goal_tm, 1);
            let motive = self.tc.m.out().lam(h, Binder::Term, goal_1);
            self.tc.app(elim, &[motive, absurd_tm])
        }

        /// Type of `info.stated` at `[a, b]`.
        fn stated_tm(&mut self, info: &CompareInfo, [a, b]: [Tm; 2]) -> Tm {
            let suc_a = self.tc.mk(Tn::Con(self.kit.suc, &[a]));
            let suc_b = self.tc.mk(Tn::Con(self.kit.suc, &[b]));
            match info.mask {
                [true, false, false] => self.tc.app(self.kit.le.1, &[suc_a, b]),
                [false, true, false] => self.kit.path(self.tc, a, b),
                [false, false, true] => self.tc.app(self.kit.le.1, &[suc_b, a]),
                [true, true, false] => self.tc.app(self.kit.le.1, &[a, b]),
                [false, true, true] => self.tc.app(self.kit.le.1, &[b, a]),
                [true, false, true] => {
                    let eq = self.kit.path(self.tc, a, b);
                    self.tc.mk(Tn::Pi(eq, self.kit.bottom.1))
                }
                [false, false, false] | [true, true, true] => self.kit.bottom.1,
            }
        }

        /// Writes the forward turning term: `h : Path D (e (compare a b)) target` (or its denial) ↦ proof of `info.stated`.
        pub(super) fn write_compare_forward(
            &mut self,
            info: &CompareInfo,
            a: Tm,
            b: Tm,
            h_tm: Tm,
        ) -> Tm {
            let (cmp_def, ord_data, ord_sort, _, ord_tm, _) = self.kit.ordering(self.tc);
            let cmp_head = self.tc.def(cmp_def, &[]);
            let cmp_ab = self.tc.app(cmp_head, &[a, b]);
            let h_name = self.tc.m.name("h");

            // Motive: `λ o. Path Ordering (compare a b) o → H_ty(o) → Goal`
            let cmp_ab_1 = self.tc.m.shift(cmp_ab, 1);
            let o_var = self.tc.m.out().var(0);
            let eq_o = self.kit.path_of(self.tc, ord_tm, cmp_ab_1, o_var);
            let e_o = self.eval_layers(info, o_var);
            let h_base = self.eq_in_data(info, e_o);
            let h_ty_o = match info.negated {
                false => h_base,
                true => self.tc.mk(Tn::Pi(h_base, self.kit.bottom.1)),
            };
            let h_ty_under_eq = self.tc.m.shift(h_ty_o, 1);
            let a_s2 = self.tc.m.shift(a, 2);
            let b_s2 = self.tc.m.shift(b, 2);
            let goal_2 = self.stated_tm(info, [a_s2, b_s2]);
            let goal_3 = self.tc.m.shift(goal_2, 1);
            let inner_pi = self.tc.mk(Tn::Pi(h_ty_under_eq, goal_3));
            let outer_pi = self.tc.mk(Tn::Pi(eq_o, inner_pi));
            let motive = self.tc.m.out().lam(h_name, Binder::Term, outer_pi);

            // 3 arms: `λ eq h'. ...` (at depth + 2: `eq = var(1)`, `h' = var(0)`)
            let [a2, b2] = [a_s2, b_s2];
            let goal_at_2 = self.stated_tm(info, [a2, b2]);
            let mut args = vec![motive];
            for k in 0..3usize {
                let eq_v = self.tc.m.out().var(1);
                let h_v = self.tc.m.out().var(0);
                let body = if !info.mask[k] {
                    let absurd_tm = if !info.negated {
                        let left_idx = if info.flipped {
                            info.target
                        } else {
                            info.arms[k]
                        };
                        self.apart_constructors(info, left_idx, h_v)
                    } else {
                        let target_tm = self.tc.mk(Tn::Con(info.target_con, &[]));
                        let refl_target = self.tc.path(target_tm);
                        self.tc.app(h_v, &[refl_target])
                    };
                    if info.mask == [false, false, false] {
                        absurd_tm
                    } else {
                        self.exfalso(goal_at_2, absurd_tm)
                    }
                } else {
                    let cmp_k = [K::CompareLt, K::CompareEq, K::CompareGt][k];
                    let told = self.kit.call(self.tc, cmp_k, &[a2, b2, eq_v]);
                    match info.mask {
                        [true, false, false] | [false, true, false] | [false, false, true] => told,
                        [true, true, false] => {
                            // Goal: a ≤ b; ByContra(a, b, λ nba. denial(...))
                            let [a3, b3] = [self.tc.m.shift(a2, 1), self.tc.m.shift(b2, 1)];
                            let told3 = self.tc.m.shift(told, 1);
                            let nba = self.tc.m.out().var(0);
                            let bot = if k == 0 {
                                self.denial_of(2, [a3, b3], [told3, nba])
                            } else {
                                self.denial_of(1, [a3, b3], [nba, told3])
                            };
                            let lam = self.tc.m.out().lam(h_name, Binder::Term, bot);
                            self.kit.call(self.tc, K::ByContra, &[a2, b2, lam])
                        }
                        [false, true, true] => {
                            // Goal: b ≤ a; ByContra(b, a, λ nab. denial(...))
                            let [a3, b3] = [self.tc.m.shift(a2, 1), self.tc.m.shift(b2, 1)];
                            let told3 = self.tc.m.shift(told, 1);
                            let nab = self.tc.m.out().var(0);
                            let bot = if k == 1 {
                                self.denial_of(0, [a3, b3], [nab, told3])
                            } else {
                                self.denial_of(2, [a3, b3], [nab, told3])
                            };
                            let lam = self.tc.m.out().lam(h_name, Binder::Term, bot);
                            self.kit.call(self.tc, K::ByContra, &[b2, a2, lam])
                        }
                        [true, false, true] => {
                            // Goal: a ≡ b → ⊥
                            let [a3, b3] = [self.tc.m.shift(a2, 1), self.tc.m.shift(b2, 1)];
                            let told3 = self.tc.m.shift(told, 1);
                            let e_var = self.tc.m.out().var(0);
                            let which = if k == 0 { 0 } else { 1 };
                            let bot = self.denial_of(which, [a3, b3], [told3, e_var]);
                            self.tc.m.out().lam(h_name, Binder::Term, bot)
                        }
                        _ => unreachable!("handled above"),
                    }
                };
                let arm = self.tc.m.out().lam(h_name, Binder::Term, body);
                let arm = self.tc.m.out().lam(h_name, Binder::Term, arm);
                args.push(arm);
            }
            args.push(cmp_ab);
            let zero = self.tc.m.level_nat(0);
            let lv = self.tc.m.levels(&[zero]);
            let elim = self.tc.m.elim_node(ord_data, ord_sort, lv);
            let applied = self.tc.app(elim, &args);
            let cmp_ab_under_i = self.tc.m.shift(cmp_ab, 1);
            let refl_cmp = self.tc.path(cmp_ab_under_i);
            self.tc.app(applied, &[refl_cmp, h_tm])
        }

        /// Writes the backward turning function: `λ p. ... : Stated → Path D (e (compare a b)) target`.
        pub(super) fn write_compare_backward(&mut self, info: &CompareInfo, a: Tm, b: Tm) -> Tm {
            let (cmp_def, ord_data, ord_sort, _, ord_tm, _) = self.kit.ordering(self.tc);
            let cmp_head = self.tc.def(cmp_def, &[]);
            let h_name = self.tc.m.name("h");

            // Under outer `λ p.` (depth + 1):
            let [a1, b1] = [self.tc.m.shift(a, 1), self.tc.m.shift(b, 1)];
            let cmp_ab_1 = self.tc.app(cmp_head, &[a1, b1]);

            // Motive under `λ o.` (depth + 2): `Path Ordering (compare a b) o → Path D (e(o)) target`
            let cmp_ab_2 = self.tc.m.shift(cmp_ab_1, 1);
            let o_var = self.tc.m.out().var(0);
            let eq_o = self.kit.path_of(self.tc, ord_tm, cmp_ab_2, o_var);
            let e_o = self.eval_layers(info, o_var);
            let goal_o = self.eq_in_data(info, e_o);
            let goal_o_1 = self.tc.m.shift(goal_o, 1);
            let motive_pi = self.tc.mk(Tn::Pi(eq_o, goal_o_1));
            let motive = self.tc.m.out().lam(h_name, Binder::Term, motive_pi);

            // 3 arms under `λ p. ... (λ eq. ...)` (depth + 2: `p = var(1)`, `eq = var(0)`)
            let [a2, b2] = [self.tc.m.shift(a1, 1), self.tc.m.shift(b1, 1)];
            let mut args = vec![motive];
            for k in 0..3usize {
                let p_v = self.tc.m.out().var(1);
                let eq_v = self.tc.m.out().var(0);
                let body = if info.mask[k] {
                    let target_tm = self.tc.mk(Tn::Con(info.target_con, &[]));
                    self.tc.path(target_tm)
                } else {
                    let cmp_k = [K::CompareLt, K::CompareEq, K::CompareGt][k];
                    let told = self.kit.call(self.tc, cmp_k, &[a2, b2, eq_v]);
                    let bot = match info.mask {
                        [false, false, false] => p_v,
                        [true, false, false] => {
                            if k == 1 {
                                self.denial_of(0, [a2, b2], [p_v, told])
                            } else {
                                self.denial_of(2, [a2, b2], [p_v, told])
                            }
                        }
                        [false, true, false] => {
                            let which = if k == 0 { 0 } else { 1 };
                            self.denial_of(which, [a2, b2], [told, p_v])
                        }
                        [false, false, true] => {
                            if k == 0 {
                                self.denial_of(2, [a2, b2], [told, p_v])
                            } else {
                                self.denial_of(1, [a2, b2], [p_v, told])
                            }
                        }
                        [true, true, false] => self.denial_of(3, [a2, b2], [p_v, told]),
                        [false, true, true] => self.denial_of(4, [a2, b2], [p_v, told]),
                        [true, false, true] => self.tc.app(p_v, &[told]),
                        [true, true, true] => unreachable!("skipped"),
                    };
                    let arm_con = self
                        .tc
                        .mk(Tn::Con(ConId(info.first_con.0 + info.arms[k]), &[]));
                    let arm_goal = self.eq_in_data(info, arm_con);
                    self.exfalso(arm_goal, bot)
                };
                args.push(self.tc.m.out().lam(h_name, Binder::Term, body));
            }
            args.push(cmp_ab_1);
            let zero = self.tc.m.level_nat(0);
            let lv = self.tc.m.levels(&[zero]);
            let elim = self.tc.m.elim_node(ord_data, ord_sort, lv);
            let applied = self.tc.app(elim, &args);
            let cmp_ab_1_i = self.tc.m.shift(cmp_ab_1, 1);
            let refl_cmp = self.tc.path(cmp_ab_1_i);
            let body = self.tc.app(applied, &[refl_cmp]);
            self.tc.m.out().lam(h_name, Binder::Term, body)
        }
    }
}
mod forms;
mod goal;
mod hand;
pub mod kit;
mod lemmas;
mod list;
mod means;
mod proof;
mod read;
mod rules;
mod solve;
mod told;
pub mod write;

use crate::list::Function;
use crate::no::{Class, Part};
use crate::{Given, Made, No, Res, Tc};
use antt_values::{Cx, Limit, Map, Stopped, Tm, Val};
use means::{FUNCTIONS, Later, PAST};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::rc::Rc;

/// What search grants for one goal. A goal with many parts has as much.
pub const SHARE: u64 = 3_000_000;
/// The steps that all questions of one search have for lemmas.
const FOR_LEMMAS: u64 = 2_000_000;

/// What one call, or one question of search's, works with.
struct Call<'c, 'a, 'h> {
    tc: &'c mut Tc<'a, 'h>,
    kit: kit::Kit,
    cx: Cx,
    goal: Val,
    for_search: bool,
    /// the count of steps past which a question of search's is given up
    give_up_at: u64,
    known: read::Known,
    proofs: proof::Proofs,
    lemmas: lemmas::Known,
    list: Vec<list::Listed>,
    /// the list's rules and lemmas, once they are read
    listed: Option<Rc<[Rc<rules::Lemma>]>>,
    hand: hand::Hand,
    place: goal::Place,
    plans: goal::Plans,
    later: Later,
    /// a part was not read in which a function at hand may end
    a_function_may_turn: bool,
    /// a field that the look for such a function did not enter
    large: Option<(Cx, Val)>,
    /// By context and statement: the proofs; and by the reading and whether the counts were on, what came of the first means.
    proved: Map<(Val, Val), Tm>,
    bases: Map<(Val, Val, u8, bool), Rc<means::Base>>,
    compare_denials: [Option<(Tm, usize)>; 5],
}

impl<'c, 'a, 'h> Call<'c, 'a, 'h> {
    fn new(tc: &'c mut Tc<'a, 'h>, kit: kit::Kit, (cx, goal): (Cx, Val), for_search: bool) -> Self {
        let (known, proofs, lemmas, list, listed, hand) = Default::default();
        let (place, plans, later, a_function_may_turn, large, proved, bases) = Default::default();
        Call {
            tc,
            kit,
            cx,
            goal,
            for_search,
            give_up_at: u64::MAX,
            known,
            proofs,
            lemmas,
            list,
            listed,
            hand,
            place,
            plans,
            later,
            a_function_may_turn,
            large,
            proved,
            bases,
            compare_denials: [None; 5],
        }
    }

    /// What `work` gives, unless it is seen to have passed these steps. One long computation is left to search, which says so.
    fn on_a_share<T>(&mut self, steps: u64, work: impl FnOnce(&mut Self) -> T) -> Option<T> {
        self.give_up_at = self.tc.steps() + steps;
        let (doing, notes) = (self.tc.doing.clone(), self.tc.notes.len());
        let work = |it: &mut Self| crate::tc::not_too_deep(it, |it| it.tc, work);
        let done = antt_values::view::catch(self, |it| it.tc.m, work);
        match (done, std::mem::replace(&mut self.give_up_at, u64::MAX)) {
            (Ok(None), _) => antt_values::limit::limit(Limit::Nesting),
            (Ok(done), _) => done,
            (Err(Stopped::Broke), 0) => {
                self.tc.doing = doing;
                self.tc.notes.truncate(notes);
                None
            }
            (Err(stopped), _) => stopped.go_on(),
        }
    }

    /// It unwinds as a fault does, with a mark: a limit would be taken for that of an allowance, or end the task.
    fn keeps_to_its_share(&mut self) {
        if self.give_up_at != u64::MAX && self.tc.steps() > self.give_up_at {
            self.give_up_at = 0;
            Stopped::Broke.go_on()
        }
    }

    fn of_search(tc: &'c mut Tc<'a, 'h>, at: (Cx, Val), pieces: &[kit::Piece]) -> Option<Self> {
        let kit = kit::Kit::of(tc, pieces)?;
        Some(Call::new(tc, kit, at, true))
    }
}

/// The tactic. It finds `arith` in its list, or among what the host hands over unlisted.
pub fn omega(tc: &mut Tc, given: Given) -> Res<Made> {
    let (cx, goal) = (tc.cx, tc.goal);
    tc.doing = Part::Form("omega-solving", vec![("way", Part::List(Vec::new()))]);
    let (pieces, others) = kit::apart(tc, given.list.into_iter().flatten().chain(given.own));
    let kit = kit::Kit::of(tc, &pieces);
    let kit = kit.ok_or_else(|| told::no(Class::CallIllFormed, "omega-has-no-kit", tc.at))?;
    if let Some(it) = others.iter().find(|it| it.back) {
        let no = told::no(Class::EntryUnusable, "omega-mark-on-an-entry", it.at);
        return Err(no.with("entry", Part::Text(it.whole)));
    }
    // (a hole behind a `let` has a name)
    let shown = |tc: &mut Tc| {
        let written = tc.first_open(cx, goal).map(|_| tc.m.quote(cx, goal));
        tc.m.first_in_term(written?)
    };
    if let Some(open) = hand::unknown(tc, cx, goal).or_else(|| shown(tc)) {
        return Err(told::not_determined(tc, (goal, "the goal", tc.at), open));
    }
    let mut call = Call::new(tc, kit, (cx, goal), false);
    (call.later.past, call.later.functions) = (PAST, FUNCTIONS);
    (call.later.lemmas, call.later.by_lemmas) = (u64::MAX, true);
    call.take_the_list(others)?;
    let done = catch_unwind(AssertUnwindSafe(|| call.all_passes())).unwrap_or_else(|stop| {
        call.tc.doing = told::doing(&mut call);
        resume_unwind(stop)
    });
    let proof = call.with_what_is_unread(done)?;
    Ok(Made::of(proof))
}

/// What [`closes`] comes to.
pub enum Closed {
    Proof(Tm),
    /// no goal for `omega`
    NotRead,
    Refused(Box<No>),
    /// the share that ran out
    GaveUp(u64),
}

/// Search asks for a proof of a type of a context. The first try goes by what is in reach, by `listed` (values with their types) and by
/// fields; the second adds `lemmas`, which are dear to make, and the functions at hand. `spent` counts what second tries have taken
/// for the one and for the other.
pub fn closes(
    tc: &mut Tc,
    at: (Cx, Val),
    (pieces, fits): (&[kit::Piece], u64),
    listed: &[(Val, Val)],
    lemmas: &mut dyn FnMut(&mut Tc) -> Vec<Function>,
    spent: &mut [u64; 2],
) -> Res<Closed> {
    let share = |n: u64| n * fits.clamp(100, 1000) / 1000;
    let Some(mut call) = Call::of_search(tc, at, pieces) else {
        return Ok(Closed::NotRead);
    };
    let alone = |call: &mut Call| {
        call.take_values(listed);
        call.pass()
    };
    let first = match call.on_a_share(share(SHARE), alone) {
        None => return Ok(Closed::GaveUp(share(SHARE))),
        Some(Ok(proof)) => return Ok(Closed::Proof(proof)),
        Some(Err(no)) if no.code == told::TOO_MANY_PARTS => return Ok(Closed::Refused(no)),
        Some(Err(no)) => no,
    };
    let left =
        [(FOR_LEMMAS, spent[0]), (FUNCTIONS, spent[1])].map(|it| share(it.0).saturating_sub(it.1));
    let with_lemmas = |call: &mut Call| {
        let all = if left[0] > 0 {
            lemmas(call.tc)
        } else {
            Vec::new()
        };
        call.take_functions(all);
        (
            [call.later.lemmas, call.later.functions],
            call.later.by_lemmas,
        ) = (left, true);
        call.all_passes()
    };
    let from = call.tc.steps();
    let second = crate::tc::within(&mut call, |it| it.tc, left[0] + left[1], with_lemmas);
    let functions = left[1] - call.later.functions.min(left[1]);
    spent[0] += (call.tc.steps() - from).saturating_sub(functions);
    spent[1] += functions;
    Ok(match second.unwrap_or(Err(first)) {
        Ok(proof) => Closed::Proof(proof),
        Err(no) if no.code == told::NOT_READ => Closed::NotRead,
        Err(no) => Closed::Refused(no),
    })
}

/// Advice for search's refusal: an equation with a flag at hand, like `t ≡ true`, of which nothing could be made, by its type.
pub fn flag_advice(
    tc: &mut Tc,
    cx: Cx,
    pieces: &[kit::Piece],
    listed: &[(Val, Val)],
    lemmas: Vec<Function>,
) -> Option<Val> {
    let mut call = Call::of_search(tc, (cx, Val::NONE), pieces)?;
    call.take_values(listed);
    call.take_functions(lemmas);
    (call.later.lemmas, call.later.by_lemmas) = (FOR_LEMMAS, true);
    let mut laid = call.laid_out(true);
    call.add_fields(cx, true, &mut laid);
    call.turn(&laid.items);
    call.flag(&laid.items)
}
