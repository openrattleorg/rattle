// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Congruences of constructors, their helpers, and no confusion.
//! An element of an indexed sort stands with its indices, as one tuple: an equation at one index says too little of the fields without K.

use super::text::*;
use super::{Gen, Of};
use crate::Res;
use antt_tree::rows::Derived;
use antt_values::{Level, Node};
use std::rc::Rc;

/// The two sides of a constructor's fields, and the equations between them. An entry that nothing names may be anything.
#[derive(Clone)]
struct Sides {
    c: usize,
    s: Rc<[E]>,
    /// what the types of the first side's fields stand under
    env: Rc<[E]>,
    t: Vec<E>,
    e: Vec<E>,
}

impl Gen<'_, '_, '_> {
    fn id(&mut self, l: Level, a: E, x: E, y: E) -> E {
        let (d, levels) = (self.el.m.data_id(self.prim.id.data), self.el.m.levels(&[l]));
        app(
            &closed(self.el.m.reference(Node::Data(d, 0, levels))),
            [a, x, y],
        )
    }

    fn refl(&mut self) -> E {
        Rc::new(X::Con(
            self.el.m.con_id(self.prim.refl.data, self.prim.refl.con),
            Vec::new(),
        ))
    }

    /// What the helper at the dependent place d takes: places among the sides' fields and equations.
    fn taken_by(&self, c: usize, d: usize) -> [Vec<usize>; 3] {
        let all = &self.fields[c];
        let first = all
            .iter()
            .position(|f| f.depended_on)
            .expect("a dependent place");
        let upto = |wanted: fn(&Of) -> bool| (0..=d).filter(|&k| wanted(&all[k])).collect();
        [
            upto(|f| f.named),
            (first..all.len()).collect(),
            upto(|f| f.depended_on),
        ]
    }

    /// The fields after d as one type, where `at` stands for field d; one field alone is its type.
    fn tail_type(&mut self, it: &Sides, d: usize, at: E) -> (E, Level) {
        let xs = Vec::from_iter((d + 1..it.s.len()).map(|_| self.v("x")));
        let fields = Vec::from_iter(it.s[..d].iter().cloned().chain([at]).chain(vars(&xs)));
        let env = self.env(it.c, &fields);
        let mut tele = Tele::from_iter(
            (d + 1..)
                .zip(xs)
                .map(|(k, x)| (x, self.field_type(it.c, k, &env))),
        );
        let levels = Vec::from_iter(self.fields[it.c][d + 1..].iter().map(|f| f.level));
        let level = levels
            .into_iter()
            .reduce(|a, b| self.el.m.level_max(a, b))
            .expect("a field");
        (
            if tele.len() == 1 {
                tele.remove(0).1
            } else {
                Rc::new(X::Times(tele))
            },
            level,
        )
    }

    /// The fields after d, moved along the equation at d.
    fn moved(&mut self, it: &Sides, d: usize, tails: &[(u32, u32)]) -> E {
        let (y, env) = (self.v("y"), it.env.clone());
        let (line, level) = self.tail_type(it, d, var(y));
        let mut parts =
            Vec::from_iter((d + 1..it.s.len()).map(|k| self.component(it, k, d, tails)));
        let parts = if parts.len() == 1 {
            parts.remove(0)
        } else {
            tuple(parts)
        };
        let (tr, ty) = (
            self.def(self.prim.tr, &[self.fields[it.c][d].level, level]),
            self.field_type(it.c, d, &env),
        );
        let from = self.component(it, d, d, tails);
        app(
            &tr,
            [
                ty,
                it.s[d].clone(),
                lams(&[y], line),
                from,
                it.e[d].clone(),
                parts,
            ],
        )
    }

    /// Field k of the second side, after the equations before `upto` have moved it.
    fn component(&mut self, it: &Sides, k: usize, upto: usize, tails: &[(u32, u32)]) -> E {
        self.el.m.meter.probe();
        let Some(d) = self.fields[it.c][..upto]
            .iter()
            .rposition(|f| f.depended_on)
        else {
            return it.t[k].clone();
        };
        let Some(&(_, tail)) = tails.iter().find(|it| it.0 == d as u32) else {
            return self.moved(it, d, tails);
        };
        let [s, t, e] = self.taken_by(it.c, d);
        let pick = |from: &[E], which: Vec<usize>| {
            Vec::from_iter(which.into_iter().map(|k| from[k].clone()))
        };
        let args = [pick(&it.s, s), pick(&it.t, t), pick(&it.e, e)].concat();
        proj(&app(&self.derived(tail, false), args), k - d - 1)
    }

    fn equation(&mut self, it: &Sides, k: usize, env: &Rc<[E]>, tails: &[(u32, u32)]) -> E {
        let (ty, there) = (
            self.field_type(it.c, k, env),
            self.component(it, k, k, tails),
        );
        self.id(self.fields[it.c][k].level, ty, it.s[k].clone(), there)
    }

    /// New variables for the second side and the equations from place `from` on, with their types.
    fn generalized(&mut self, it: &mut Sides, from: usize, tails: &[(u32, u32)]) -> (Tele, Tele) {
        self.generalized_to(it, from, it.s.len(), tails)
    }

    /// `generalized`, with the equations before `upto` alone.
    fn generalized_to(
        &mut self,
        it: &mut Sides,
        from: usize,
        upto: usize,
        tails: &[(u32, u32)],
    ) -> (Tele, Tele) {
        if from == it.s.len() {
            return Default::default();
        }
        let (ts, es) = (
            self.field_vars(it.c),
            Vec::from_iter(it.s.iter().map(|_| self.v("e"))),
        );
        for k in from..ts.len() {
            (it.t[k], it.e[k]) = (var(ts[k]), var(es[k]));
        }
        let (s_env, t_env) = (it.env.clone(), self.env(it.c, &it.t));
        let fields = (from..ts.len())
            .map(|k| (ts[k], self.field_type(it.c, k, &t_env)))
            .collect();
        (
            fields,
            (from..upto)
                .map(|k| (es[k], self.equation(it, k, &s_env, tails)))
                .collect(),
        )
    }

    fn sides_at(&mut self, c: usize, xs: &[V]) -> Sides {
        let s = vars(xs);
        Sides {
            c,
            env: self.env(c, &s),
            t: s.clone(),
            e: s.clone(),
            s: s.into(),
        }
    }

    fn sides(&mut self, c: usize) -> (Tele, Sides) {
        let xs = self.field_vars(c);
        (self.field_tele(c, &xs), self.sides_at(c, &xs))
    }

    /// The goal `Id Y lhs (c t̄)`, Y being the sort's `whole`, from the equations at j and after it.
    fn congruence(&mut self, it: &Sides, j: usize, goal: &[E; 2], tails: &[(u32, u32)]) -> E {
        if j == it.s.len() {
            return self.refl();
        }
        self.el.m.deeper();
        self.el.m.meter.charge(5 * it.s.len() as u64);
        self.el.m.will_hold_beside(3 * size_of_val(&it.t[..]));
        let (b, p, universe, env) = (self.v("b"), self.v("p"), self.data.universe, it.env.clone());
        let (mut moving, depended_on) = (it.clone(), self.fields[it.c][j].depended_on);
        (moving.t[j], moving.e[j]) = (var(b), var(p));
        let from = if depended_on { j + 1 } else { it.s.len() };
        let (fields, equations) = self.generalized(&mut moving, from, tails);
        let there = self.whole_con(it.c, std::mem::take(&mut moving.t));
        drop(moving);
        let mut done = it.clone();
        (done.t[j], done.e[j]) = (it.s[j].clone(), self.refl());
        let motive = pis(
            &[fields, equations].concat(),
            self.id(universe, goal[0].clone(), goal[1].clone(), there),
        );
        let (fields, equations) = self.generalized(&mut done, from, tails);
        let base = lams(
            &bound(&[fields, equations].concat()),
            self.congruence(&done, j + 1, goal, tails),
        );
        let (j_rule, ty) = (
            self.def(self.prim.j, &[self.fields[it.c][j].level, universe]),
            self.field_type(it.c, j, &env),
        );
        let front = [
            ty,
            it.s[j].clone(),
            lams(&[b, p], motive),
            base,
            it.t[j].clone(),
            it.e[j].clone(),
        ];
        app(
            &j_rule,
            front
                .into_iter()
                .chain(it.t[from..].iter().chain(&it.e[from..]).cloned()),
        )
    }

    fn ap(&mut self, s: u32, c: usize, found: &mut Derived) -> Res {
        let (sort, con, n) = (
            self.names.0[s as usize].clone(),
            self.names.1[c].clone(),
            self.fields[c].len(),
        );
        let mut tails = Vec::new();
        for d in (0..n.saturating_sub(2))
            .filter(|&d: &usize| self.fields[c][d].depended_on)
            .collect::<Vec<_>>()
        {
            let ([of_s, of_t, of_e], (s_tele, mut it)) = (self.taken_by(c, d), self.sides(c));
            let (t_tele, e_tele) = self.generalized_to(&mut it, of_t[0], d + 1, &tails);
            let pick = |tele: &Tele, which: &[usize], from: usize| {
                Tele::from_iter(which.iter().map(|&k| tele[k - from].clone()))
            };
            let tele = [
                pick(&s_tele, &of_s, 0),
                t_tele,
                pick(&e_tele, &of_e, of_t[0]),
            ]
            .concat();
            let (ty, body) = (
                self.tail_type(&it, d, it.s[d].clone()).0,
                self.moved(&it, d, &tails),
            );
            tails.push((
                d as u32,
                self.put(&format!("{sort}.tail_{con}_{d}"), false, &tele, ty, body)?,
            ));
        }
        let name = format!("{sort}.ap_{con}");
        self.begins(&name);
        let (s_tele, mut it) = self.sides(c);
        let (t_tele, e_tele) = self.generalized(&mut it, 0, &tails);
        let (y, lhs, universe, whole) = (
            self.v("Y"),
            self.v("lhs"),
            self.data.universe,
            self.whole(s),
        );
        let (left, right) = (
            self.whole_con(c, it.s.to_vec()),
            self.whole_con(c, it.t.clone()),
        );
        let shared = [
            (y, self.universe(universe), whole.clone()),
            (lhs, var(y), left.clone()),
        ];
        let body = lets(
            &shared,
            self.congruence(&it, 0, &[var(y), var(lhs)], &tails),
        );
        let ty = self.id(universe, whole, left, right);
        let ap = self.put(&name, false, &[s_tele, t_tele, e_tele].concat(), ty, body)?;
        found.ap.push((c as u32, ap));
        found.tails.push((c as u32, tails));
        Ok(())
    }

    /// The type of a way down the balanced tree of these constructors.
    fn ways(&mut self, cons: &[usize], y: &E, s: V, top: &E) -> E {
        self.el.m.meter.probe();
        let (l, r) = cons.split_at(cons.len() / 2);
        let tele = match *cons {
            [] => Tele::new(),
            [c] => {
                let (mut tele, it) = self.sides(c);
                let at = self.whole_con(c, it.s.to_vec());
                tele.push((
                    self.v("e"),
                    self.id(self.data.universe, y.clone(), var(s), at),
                ));
                tele
            }
            _ => Tele::from([l, r].map(|half| {
                (
                    self.v("k"),
                    pis(&[(self.v("w"), self.ways(half, y, s, top))], top.clone()),
                )
            })),
        };
        pis(&tele, top.clone())
    }

    /// The way `w` is followed as far as it leads toward c.
    fn follow(&mut self, cons: &[usize], c: usize, w: E, leaf: Vec<E>, r: V) -> E {
        self.el.m.meter.probe();
        if cons.len() == 1 {
            return app(&w, leaf);
        }
        let ((left, right), further) = (cons.split_at(cons.len() / 2), self.v("w"));
        let goes_left = c < right[0];
        let on = lams(
            &[further],
            self.follow(
                if goes_left { left } else { right },
                c,
                var(further),
                leaf,
                r,
            ),
        );
        let off = lams(&[self.v("_")], var(r));
        app(&w, if goes_left { [on, off] } else { [off, on] })
    }

    fn way(&mut self, cons: &[usize], c: usize, leaf: E) -> E {
        self.el.m.meter.probe();
        if cons.len() == 1 {
            return leaf;
        }
        let ((left, right), l, r) = (cons.split_at(cons.len() / 2), self.v("l"), self.v("r"));
        let (half, by) = if c < right[0] { (left, l) } else { (right, r) };
        lams(&[l, r], app(&var(by), [self.way(half, c, leaf)]))
    }

    pub(super) fn no_confusion(&mut self, s: u32, found: &mut Derived) -> Res {
        let (cons, name, universe) = (
            self.cons_of(s),
            self.names.0[s as usize].clone(),
            self.data.universe,
        );
        cons.iter().try_for_each(|&c| self.ap(s, c, found))?;
        let (y, top, high) = (self.whole(s), self.universe(self.top), self.succ(self.top));
        let [r, a, b, e, w, ways, inner, outer] =
            ["R", "s", "t", "e", "w", "x", "x", "x"].map(|x| self.v(x));
        let between = self.id(universe, y.clone(), var(a), var(b));
        let from = |g: &mut Self, a: E| {
            let between = g.id(universe, y.clone(), a, var(b));
            pis(&[(b, y.clone()), (e, between)], top.clone())
        };
        let rest = |g: &mut Self, b: E| {
            let between = g.id(universe, y.clone(), var(a), b);
            pis(&[(e, between)], top.clone())
        };
        let by_way = self.elim_whole((s, b), high, rest, |g, c| {
            let ((all, xs, _), e) = (g.method(c, "_"), g.v("e"));
            let leaf = vars(&[&xs[..], &[e]].concat());
            lams(&all, lams(&[e], g.follow(&cons, c, var(w), leaf, r)))
        });
        let by_way = self.on_whole(s, by_way);
        let from_both = from(self, var(a));
        let by_case = self.elim_whole((s, a), high, from, |g, c| {
            let ((all, xs, _), [t, e, e2]) = (g.method(c, "_"), ["t", "e", "e"].map(|x| g.v(x)));
            let mut it = g.sides_at(c, &xs);
            let tails = found
                .tails
                .iter()
                .find(|it| it.0 == c as u32)
                .map_or(&[][..], |it| &it.1);
            let (fields, mut given) = g.generalized(&mut it, 0, tails);
            let (left, right) = (g.whole_con(c, it.s.to_vec()), g.whole_con(c, it.t.clone()));
            let ap = found
                .ap
                .iter()
                .find(|it| it.0 == c as u32)
                .expect("derived")
                .1;
            let ap = app(&g.derived(ap, false), [&it.s[..], &it.t, &it.e].concat());
            let path = g.id(universe, y.clone(), left.clone(), right);
            given.push((g.v("α"), g.id(universe, path, var(e2), ap)));
            let leaf = pis(&[(g.v("k"), pis(&given, var(r)))], var(r));
            let way = g.way(&cons, c, lams(&bound(&fields), lams(&[e2], leaf)));
            lams(
                &all,
                lams(&[t, e], app(&var(inner), [left, way, var(t), var(e)])),
            )
        });
        let by_case = self.on_whole(s, by_case);
        let shared = [
            (
                ways,
                pis(&[(a, y.clone())], self.universe(high)),
                lams(&[a], self.ways(&cons, &y, a, &top)),
            ),
            (
                inner,
                pis(
                    &[(a, y.clone()), (w, app(&var(ways), [var(a)]))],
                    from_both.clone(),
                ),
                lams(&[a, w], by_way),
            ),
            (outer, pis(&[(a, y.clone())], from_both.clone()), by_case),
        ];
        let body = lets(
            &shared,
            lams(&[a, b, e], app(&var(outer), vars(&[a, b, e]))),
        );
        let (mut tele, ty) = (vec![(r, top)], pis(&[(a, y.clone())], from_both));
        let statement = self.put(&format!("{name}.NoConfusion"), true, &tele, ty, body)?;
        let (at, refl) = (app(&self.derived(statement, true), [var(r)]), self.refl());
        let on_the_diagonal = |a: E| app(&at, [a.clone(), a, refl.clone()]);
        let motive = |_: &mut Self, a| on_the_diagonal(a);
        let cases = self.elim_whole((s, a), self.top, motive, |g, c| {
            let ((all, xs, _), k) = (g.method(c, "_"), g.v("k"));
            lams(
                &all,
                lams(&[k], app(&var(k), vec![refl.clone(); xs.len() + 1])),
            )
        });
        tele.push((a, y.clone()));
        let diag = self.put(
            &format!("{name}.diag"),
            true,
            &tele,
            on_the_diagonal(var(a)),
            self.at_whole(s, &cases, var(a)),
        )?;
        let (goal, start) = (
            app(&at, vars(&[a, b, e])),
            app(&self.derived(diag, true), vars(&[r, a])),
        );
        let j_rule = self.def(self.prim.j, &[universe, self.top]);
        let body = app(
            &j_rule,
            [
                y.clone(),
                var(a),
                lams(&[b, e], goal.clone()),
                start,
                var(b),
                var(e),
            ],
        );
        tele.extend([(b, y), (e, between)]);
        found.no_confusion_fn =
            Some(self.put(&format!("{name}.no_confusion"), true, &tele, goal, body)?);
        (found.no_confusion, found.diag) = (Some(statement), Some(diag));
        Ok(())
    }
}
