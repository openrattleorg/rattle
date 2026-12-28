// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Rules for case splits in proofs. Lean eliminates into Prop through a motive, so the goal and the branches would be under El.
//! Here a structure is taken apart by its projections, and other splits call the lemmas of Base.Cases, which keep the goal's shape.
use crate::env::*;
use crate::out::*;
use crate::sig::*;
use crate::term::{N::*, *};
use crate::tr::*;
use crate::util::*;
use std::sync::LazyLock;

/// The numbers are places of arguments: what is split, then the branches. Contra has the place of the refutation of ¬p.
#[derive(Clone, Copy, PartialEq)]
enum Case { Ex(usize, usize), Or(usize, usize, usize), Some(usize, usize), Void, Absurd, Contra(usize), Split(usize, usize, usize), Same, IntroEq, Eq }
static CASES: LazyLock<Map<Name, (Case, usize)>> = LazyLock::new(|| {
    use Case::*;
    [("Exists.casesOn", Ex(3, 4), 5), ("Exists.recOn", Ex(3, 4), 5), ("Exists.rec", Ex(4, 3), 5), ("Exists.elim", Ex(3, 4), 5),
     ("Or.casesOn", Or(3, 4, 5), 6), ("Or.recOn", Or(3, 4, 5), 6), ("Or.rec", Or(5, 3, 4), 6), ("Or.elim", Or(3, 4, 5), 6),
     ("Nonempty.casesOn", Some(2, 3), 4), ("Nonempty.recOn", Some(2, 3), 4), ("Nonempty.rec", Some(3, 2), 4), ("Nonempty.elim", Some(2, 3), 4),
     ("False.elim", Void, 2), ("False.casesOn", Void, 2), ("False.recOn", Void, 2), ("False.rec", Void, 2), ("absurd", Absurd, 4),
     ("Classical.byContradiction", Contra(1), 2), ("Decidable.byContradiction", Contra(2), 3), ("by_contra", Contra(1), 2), ("by_contradiction", Contra(1), 2),
     ("dite", Split(1, 3, 4), 5), ("Classical.byCases", Split(0, 2, 3), 4), ("Decidable.byCases", Split(0, 3, 4), 5), ("by_cases", Split(0, 2, 3), 4),
     ("eagerReduce", Same, 2), ("inferInstance", Same, 2), ("Lean.Grind.nestedProof", Same, 2), ("Lean.Grind.intro_with_eq", IntroEq, 5), ("Eq.casesOn", Eq, 6), ("Eq.recOn", Eq, 6)]
        .iter().filter_map(|&(s, k, n)| Option::Some((find(s)?, (k, n)))).collect()
});

impl Tr {
    /// Any two elements of a type of this shape convert.
    fn strict(&mut self, s: Sh) -> bool {
        match self.shape(s) {
            Shape::Pi(_, c) => self.strict(c),
            Shape::And(a, b) | Shape::Iff(a, b) => self.strict(a) && self.strict(b),
            Shape::Path | Shape::Ex(_) | Shape::Or(..) => false,
            _ => true,
        }
    }
    /// A proof that form_ty s p is a proposition, if one lemma gives it.
    fn prop_lemma(&mut self, s: Sh, p: E) -> Option<A> {
        let p = self.view(p);
        let xs = self.cx.spine(p).1;
        Some(match self.shape(s) {
            Shape::Path => { let ((l, a, x, y), c) = (self.ends(&xs), self.code(xs[0])); self.l.o.call("path-prop", &l, &[a, c, x, y]) }
            Shape::Ex(_) => { let (l, t) = (self.form_lev(s, p), self.form_ty(s, p)); let AN::App(_, x) = self.l.o.n(t) else { unreachable!() }; self.l.o.call("trunc-prop", &l, &[x]) }
            Shape::Or(a, b) => {
                let (l, x, y) = (format!("{}, {}", self.form_lev(a, xs[0]), self.form_lev(b, xs[1])), self.form_ty(a, xs[0]), self.form_ty(b, xs[1]));
                self.l.o.call("or-prop", &l, &[x, y])
            }
            _ => return None,
        })
    }
    /// The point at i of a path from u to v in form_ty s p.
    fn prop_line(&mut self, s: Sh, p: E, u: A, v: A, i: A, top: E) -> A {
        if self.strict(s) { return u }
        if let Some(f) = self.prop_lemma(s, p) { return self.l.o.apps(f, &[u, v, i]) }
        let xs = self.cx.spine(p).1;
        let parts = match self.shape(s) {
            Shape::Pi(d, c) => {
                let Pi(a, b) = self.cx.n(p) else { unreachable!() };
                let x = self.fresh(p, a, d.map_or(DATA, proof_tag), &[p, top]);
                let (b, w, y) = (self.cx.inst(b, &[x]), self.v(x, false), self.var(x, false));
                let (u, v) = (self.l.o.app(u, y), self.l.o.app(v, y));
                let r = self.prop_line(c, b, u, v, i, x);
                return self.l.o.lam(w, r);
            }
            Shape::And(a, b) => [(a, xs[0]), (b, xs[1])],
            Shape::Iff(a, b) => [(self.sh(Shape::Pi(Some(a), b)), self.cx.mk(Pi(xs[0], xs[1]))), (self.sh(Shape::Pi(Some(b), a)), self.cx.mk(Pi(xs[1], xs[0])))],
            _ => unreachable!(),
        };
        let r = [0, 1].map(|k| { let l = ["0", "1"][k]; let (u, v) = (self.l.o.proj(u, l), self.l.o.proj(v, l)); self.prop_line(parts[k].0, parts[k].1, u, v, i, top) });
        self.l.o.tuple(&r)
    }
    /// A proof that form_ty s p is a proposition.
    fn is_prop_form(&mut self, s: Sh, p: E) -> A {
        if self.strict(s) {
            let u = *self.l.any.get_or_insert_with(|| self.l.o.new_var("x", 0));
            let (x, blank) = (self.l.o.var(u), self.l.o.blank());
            return self.l.o.lams(&[u, blank, blank], x);
        }
        if let Some(f) = self.prop_lemma(s, p) { return f }
        let l = self.cx.above(&[p]);
        let top = self.cx.local(l + 2, p, DATA);
        let vs = [("u", l), ("v", l + 1), ("i", l + 2)].map(|(h, l)| self.l.o.new_var(h, l * 2));
        let [u, v, i] = vs.map(|v| self.l.o.var(v));
        let r = self.prop_line(s, p, u, v, i, top);
        self.l.o.lams(&vs, r)
    }
    /// A new local x of the type a, or of f's own binder type if a is data, and f applied to x.
    fn enter(&mut self, f: E, a: E, tag: u32, es: &[E]) -> (E, E) {
        let a = match self.cx.n(f) { Lam(b, _) if tag == DATA && self.soft(b, a) => b, _ => a };
        let x = self.fresh(f, a, tag, es);
        (x, self.cx.beta(f, &[x]))
    }
    /// λ h. f h ys as a proof of p, where h proves a in the shape d.
    fn branch(&mut self, f: E, a: E, d: u32, ys: &[E], p: E, s: Sh, top: &[E]) -> A {
        let (h, b) = self.enter(f, a, d, top);
        let b = self.cx.apps(b, ys);
        let (r, v) = (self.check(b, p, s), self.v(h, false));
        self.lam(v, r)
    }
    /// If c is casesOn, recOn or rec of a structure: the structure, the places of the major premise and the branch, and the number of fields.
    fn record_cases(&self, c: Name) -> Option<(Name, usize, usize, usize)> {
        let (t, k) = show(c).rsplit_once('.')?;
        if !matches!(k, "casesOn" | "recOn" | "rec") || !decl(c).aux_rec && !matches!(decl(c).kind, Kind::Rec(_)) { return None }
        let t = find(t)?;
        let Kind::Ind(d) = &env().decls[t as usize].as_ref()?.kind else { return None };
        if !d.structure_like() || matches!(&decl(c).kind, Kind::Rec(r) if r.motives > 1) { return None }
        let Kind::Ctor { fields, .. } = decl(d.ctors[0]).kind else { return None };
        Some(if k == "rec" { (t, d.params + 2, d.params + 1, fields) } else { (t, d.params + 1, d.params + 2, fields) })
    }
    /// x, if e is the constructor c of a record at the fields of x.
    pub fn whole_again(&mut self, c: Name, e: E, xs: &[E]) -> Option<E> {
        let Kind::Ctor { ind: t, params, fields } = decl(c).kind else { return None };
        if fields == 0 || xs.len() != params + fields || !self.l.in_proof { return None }
        let Proj(_, 0, x) = self.cx.n(xs[params]) else { return None };
        if !(0..fields).all(|i| self.cx.n(xs[params + i]) == Proj(t, i as u32, x)) || !ind(t).structure_like() { return None }
        let (a, b) = (self.cx.infer(x), self.cx.infer(e));
        self.soft(a, b).then_some(x)
    }
    /// A proof of what e proves, without the split or wrapper at its head.
    pub fn case_rewritten(&mut self, e: E) -> Option<E> {
        let c = self.cx.head_const(e)?;
        if c == self.known.ndrec && self.cx.head_n(e).1 > 6 {
            let (f, mut xs) = self.cx.spine(e);
            let (motive, m, ys) = self.trimmed(xs[2], xs[3], &xs[6..])?;
            (xs[2], xs[3]) = (motive, m);
            return Some(self.cx.apps(f, &[&xs[..6], &ys].concat()));
        }
        if let Some(&(k, n)) = CASES.get(&c) {
            let xs = self.cx.spine(e).1;
            if xs.len() < n { return None }
            let r = match k {
                Case::Same => { let z = self.cx.lzero(); self.cx.call("id", &[z], &xs[..2]) }
                Case::IntroEq => {
                    let (l, z) = (self.cx.above(&xs), self.cx.lzero());
                    let x = self.cx.local(l, xs[0], DATA);
                    let h = self.cx.call("Eq.mp", &[z], &[xs[0], xs[1], xs[3], x]);
                    let b = self.cx.app(xs[4], h);
                    self.cx.bind(Lam, &[x], b)
                }
                Case::Eq if self.cx.is_prop(xs[0]) => xs[5],
                _ => return None,
            };
            return Some(self.cx.apps(r, &xs[n..]));
        }
        let (t, major, minor, n) = self.record_cases(c)?;
        let xs = self.cx.spine(e).1;
        let all = major.max(minor) + 1;
        if xs.len() < all { return None }
        let x = xs[major];
        let fs: Vec<E> = (0..n).map(|i| self.cx.mk(Proj(t, i as u32, x))).collect();
        if self.cx.is_proof(x) {
            let Const(_, ls) = self.cx.n(self.cx.head(e)) else { unreachable!() };
            let (k, ls) = (ind(t).ctors[0], self.cx.ls(ls));
            let ls = self.cx.levels(&ls[ls.len() - decl(t).levels.len()..]);
            let u = self.cx.const_type(k, ls);
            let ys = self.cx.open_pis(u, 1, usize::MAX).0;
            if !ys[ind(t).params..].iter().all(|&y| self.cx.is_proof(y)) { return None }
        } else {
            let mut y = x;
            while let Proj(_, _, z) = self.cx.n(y) { y = z }
            if !matches!(self.cx.n(y), Local(..)) || n == 0 { return None }
        }
        let r = self.cx.beta(xs[minor], &fs);
        Some(self.cx.apps(r, &xs[all..]))
    }
    /// e proves p in the shape s, by a lemma of Base.Cases.
    pub fn case_check(&mut self, e: E, p: E, s: Sh) -> Option<A> {
        let &(k, n) = CASES.get(&self.cx.head_const(e)?)?;
        let xs = self.cx.spine(e).1;
        if xs.len() < n || matches!(k, Case::Same | Case::IntroEq) { return None }
        let (ys, top) = (&xs[n..], [e, p]);
        if k == Case::Eq {
            return self.tried(|tr| tr.cases_eq(&xs, p, s)).or_else(|| {
                let (ls, z) = ([self.cx.lzero(), self.cx.sort_of(xs[0])], [xs[0], xs[1], xs[2], xs[5], xs[3], xs[4]]);
                let r = self.cx.call("Eq.rec", &ls, &[&z[..], ys].concat());
                Some(self.check(r, p, s))
            });
        }
        if let Case::Contra(h) = k {
            if !ys.is_empty() || s == EL || !self.has_shape(s, xs[0]) || !self.same_form(s, xs[0], p) { return None }
            let (no, f) = (self.sh(Shape::False), self.cx.konst(self.known.fals, &[]));
            let (d, q) = (self.sh(Shape::Not(s)), self.cx.call("Not", &[], &[p]));
            let (d, q) = (self.sh(Shape::Pi(Some(d), no)), self.cx.mk(Pi(q, f)));
            let (l, g, w, h) = (self.form_lev(s, p), self.form_ty(s, p), self.is_prop_form(s, p), self.check(xs[h], q, d));
            return Some(self.l.o.call("by_contra", &l, &[g, w, h]));
        }
        let (l, g) = (self.form_lev(s, p), self.form_ty(s, p));
        let Const(_, ls) = self.cx.n(self.cx.head(e)) else { unreachable!() };
        let ls = self.cx.ls(ls);
        Some(match k {
            Case::Void | Case::Absurd => {
                let (no, f) = (self.sh(Shape::False), self.cx.konst(self.known.fals, &[]));
                let t = if k == Case::Void { xs[1] } else { self.cx.app(xs[3], xs[2]) };
                let t = self.check(t, f, no);
                if s == no { t } else { self.l.o.call("void", &l, &[g, t]) }
            }
            Case::Split(c, a, b) => {
                let d = self.shape_of(xs[c], Style::Native, false);
                let (not, q) = (self.sh(Shape::Not(d)), self.cx.call("Not", &[], &xs[c..c + 1]));
                let (lc, t, w) = (self.form_lev(d, xs[c]), self.form_ty(d, xs[c]), self.is_prop_form(d, xs[c]));
                let (a, b) = (self.branch(xs[a], xs[c], proof_tag(d), ys, p, s, &top), self.branch(xs[b], q, proof_tag(not), ys, p, s, &top));
                self.l.o.call("by_cases", &format!("{lc}, {l}"), &[t, w, g, a, b])
            }
            Case::Some(t, f) => {
                let q = self.cx.call("Nonempty", &ls, &xs[..1]);
                let (la, a, w, t, tag) = (self.alev(xs[0]), self.ty(xs[0]), self.is_prop_form(s, p), self.check(xs[t], q, EL), self.first_tag(xs[0]));
                let f = self.branch(xs[f], xs[0], tag, ys, p, s, &top);
                self.l.o.call("some_rec", &format!("{la}, {l}"), &[a, g, w, t, f])
            }
            Case::Or(t, f1, f2) => {
                let (t, st, q) = self.infer(xs[t]);
                let w = self.is_prop_form(s, p);
                if let Shape::Or(a, b) = self.shape(st) {
                    let zs = self.cx.spine(q).1;
                    let (ls, x, y) = (format!("{}, {}, {l}", self.form_lev(a, zs[0]), self.form_lev(b, zs[1])), self.form_ty(a, zs[0]), self.form_ty(b, zs[1]));
                    let (f1, f2) = (self.branch(xs[f1], zs[0], proof_tag(a), ys, p, s, &[e, p, q]), self.branch(xs[f2], zs[1], proof_tag(b), ys, p, s, &[e, p, q]));
                    self.l.o.call("or_rec", &ls, &[x, y, g, w, t, f1, f2])
                } else {
                    let or = self.cx.call("Or", &[], &xs[..2]);
                    let (t, x, y) = (self.coerce(t, st, q, EL, or), self.val(xs[0]), self.val(xs[1]));
                    let (f1, f2) = (self.branch(xs[f1], xs[0], proof_tag(EL), ys, p, s, &top), self.branch(xs[f2], xs[1], proof_tag(EL), ys, p, s, &top));
                    self.l.o.call("or_recᵖ", &l, &[x, y, g, w, t, f1, f2])
                }
            }
            Case::Ex(t, f) => {
                let (t, st, q) = self.infer(xs[t]);
                let (b, zs, t) = if let Shape::Ex(b) = self.shape(st) { (Some(b), self.cx.spine(q).1, t) } else {
                    let ex = self.cx.call("Exists", &ls, &xs[..2]);
                    (None, xs[..2].to_vec(), self.coerce(t, st, q, EL, ex))
                };
                let (tag, w) = (self.first_tag(zs[0]), self.is_prop_form(s, p));
                let (x, f) = self.enter(xs[f], zs[0], tag, &[e, p, q]);
                let body = self.cx.beta(zs[1], &[x]);
                let (f, v) = (self.branch(f, body, proof_tag(b.unwrap_or(EL)), ys, p, s, &[e, p, q, x]), self.v(x, false));
                let f = self.lam(v, f);
                if let Some(b) = b {
                    let (x, body) = self.ex_body(&zs);
                    let (ls, a, fam, v) = (format!("{}, {}, {l}", self.alev(zs[0]), self.form_lev(b, body)), self.ty(zs[0]), self.form_ty(b, body), self.v(x, false));
                    let fam = self.l.o.lam(v, fam);
                    self.l.o.call("ex_rec", &ls, &[a, fam, g, w, t, f])
                } else {
                    let (la, a, pr) = self.ex_parts(&zs);
                    self.l.o.call("ex_recᵖ", &format!("{la}, {l}"), &[a, pr, g, w, t, f])
                }
            }
            _ => unreachable!(),
        })
    }
    /// The motive f, the proof m and the further arguments ys of an Eq.ndrec, without the arguments that neither f nor m uses.
    fn trimmed(&mut self, f: E, m: E, ys: &[E]) -> Option<(E, E, Vec<E>)> {
        let Lam(a, b) = self.cx.n(f) else { return None };
        let l = self.cx.above(&[&[f, m], ys].concat());
        let y = self.cx.local(l, a, DATA);
        let b = self.cx.inst(b, &[y]);
        let (zs, g) = self.cx.open_pis(b, l + 1, ys.len());
        let (mut ws, mut body) = (vec![], m);
        while let (Lam(a, b), true) = (self.cx.n(body), ws.len() < zs.len()) { let w = self.cx.local(l + 1 + ws.len() as u32, a, DATA); ws.push(w); body = self.cx.inst(b, &[w]) }
        let (mut keep, n) = (vec![true; ys.len()], ws.len());
        let mut g = self.cx.bind(Pi, &zs[n..], g);
        for k in (0..n).rev() {
            let (g2, b2) = (self.cx.bind(Pi, &zs[k..k + 1], g), self.cx.bind(Lam, &ws[k..k + 1], body));
            let (Pi(_, u), Lam(_, v)) = (self.cx.n(g2), self.cx.n(b2)) else { unreachable!() };
            keep[k] = self.cx.loose(u) > 0 || self.cx.loose(v) > 0;
            if keep[k] { (g, body) = (g2, b2) }
        }
        if !keep.contains(&false) { return None }
        Some((self.cx.bind(Lam, &[y], g), body, ys.iter().zip(keep).filter(|x| x.1).map(|x| *x.0).collect()))
    }
    /// Eq.casesOn as the tactic cases writes it: the motive is y = b → HEq h t → G, where G names neither b nor t. The branch is then the proof, with no cast.
    fn cases_eq(&mut self, xs: &[E], p: E, s: Sh) -> Option<A> {
        if xs.len() < 8 { return None }
        let Lam(_, m) = self.cx.n(xs[2]) else { return None };
        let Lam(_, m) = self.cx.n(m) else { return None };
        let Pi(_, m) = self.cx.n(m) else { return None };
        let Pi(_, g) = self.cx.n(m) else { return None };
        if self.uses(g, 2, &mut Map::default()) + self.uses(g, 3, &mut Map::default()) > 0 { return None }
        let l = self.cx.sort_of(xs[0]);
        let refl = self.cx.call("Eq.refl", &[l], &xs[..2]);
        let b = self.cx.beta(xs[2], &[xs[1], refl]);
        let Pi(q, b) = self.cx.n(b) else { return None };
        let Pi(he, _) = self.cx.n(b) else { return None };
        let (qs, hs, refl) = (self.cx.spine(q).1, self.cx.spine(he).1, self.cx.head_const(xs[6]));
        if !self.cx.is(q, "Eq") || qs.len() != 3 || qs[0] != xs[0] || qs[2] != xs[1] || !self.cx.is(he, "HEq") || hs.len() != 4 || self.cx.loose(he) > 0 { return None }
        if refl != Some(self.known.refl) && refl != Some(self.known.rfl) || !self.soft(qs[1], xs[3]) { return None }
        let back = self.cx.call("Eq.symm", &[l], &[xs[0], xs[1], xs[3], xs[4]]);
        let x = self.fresh(b, he, proof_tag(EL), &[xs, &[p]].concat());
        let body = self.cx.beta(xs[5], &[back, x]);
        let body = self.cx.apps(body, &xs[8..]);
        let (r, v) = (self.check(body, p, s), self.v(x, false));
        if !self.l.o.variables(&[r]).contains(&v) { return Some(r) }
        let ys = [self.val(hs[0]), self.check(hs[1], hs[0], EL), self.val(hs[2]), self.check(hs[3], hs[2], EL)];
        let (t, h) = (self.ty(he), self.l.o.call("heq-any", "", &ys));
        Some(self.l.o.mk(AN::Let(v, t, h, r)))
    }
    /// Tr::infer by a lemma of Base.Cases.
    pub fn case_infer(&mut self, e: E) -> Option<(A, Sh, E)> {
        if !CASES.contains_key(&self.cx.head_const(e)?) { return None }
        let p = self.cx.infer(e);
        let p = self.cx.head_beta(p);
        let s = self.shape_of(p, Style::Native, false);
        let r = self.tried(|tr| tr.case_check(e, p, s))?;
        Some((self.named_term(r, s, p, |_, r| r), s, p))
    }
}
