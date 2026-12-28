// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Translates inductive types with their constructors and recursors, as decl.rs does for other constants. A type becomes a record or a
//! data type, and gets a code: a map into V⁰, the iterative sets, with a proof inj that it is injective, built from the lemmas of
//! Base/Inductive.antt. A predicate becomes a record of proofs, or the least predicate that is closed under its constructors.
use crate::env::*;
use crate::fail;
use crate::level::{self, ItemId};
use crate::out::*;
use crate::sig::*;
use crate::term::{N::*, *};
use crate::tr::*;
use crate::util::*;

/// Record and PropRecord are for types with η (Ind::structure_like); a PropRecord is a proposition whose fields are all proofs.
#[derive(Clone, Copy, PartialEq)]
enum Class { Record, PropRecord, Data, Pred }
/// A type of the block. The local x stands for it at the parameters, and idx are locals for its indices.
struct Family { c: Name, x: E, idx: Vec<E>, sort: L }
/// A recursive field, of the type ∀ ys, (family fam) idx.
struct RecField { fam: usize, ys: Vec<E>, idx: Vec<E> }
/// A constructor of the family fam. ty is its type at the parameters, with the families' locals for the types; idx are its result's indices.
struct Ctor { c: Name, fam: usize, ty: E, fields: Vec<E>, recs: Vec<Option<RecField>>, idx: Vec<E> }
/// Types that are declared together, at the levels ls and the parameters ps. top is a level above all of the block's locals.
struct Block { ls: Ls, ps: Vec<E>, fams: Vec<Family>, cons: Vec<Ctor>, class: Class, top: u32 }

pub fn label(item: ItemId, i: usize) -> String { crate::names::field(level::item_const(item).0, i) }

/// The part of a recursive structure's item that is the projection of field i.
fn part_of_field(i: usize) -> &'static str {
    static PARTS: std::sync::LazyLock<Vec<String>> = std::sync::LazyLock::new(|| (0..64).map(|i| format!("proj{i}")).collect());
    &PARTS[i]
}
/// Field i of v : w, where w is a structure. Some only if w is recursive, because it is then a data type and not a record.
pub fn project(tr: &mut Tr, v: A, w: E, i: usize) -> Option<A> {
    let (f, xs) = tr.cx.spine(w);
    let Const(c, ls) = tr.cx.n(f) else { return None };
    if ind(c).structure_like() { return None }
    let (u, s) = tr.use_sig(c, ls);
    let (g, t) = (tr.global(&u, part_of_field(i)), tr.cx.const_type(c, ls));
    let g = tr.telescope(g, t, &s, &s.takes, &xs, false).0;
    Some(tr.l.o.app(g, v))
}

/// a with m's terms for variables. It doesn't rename binders, so no binder of a may capture a variable of these terms.
fn subst(o: &mut Out, a: A, m: &Map<V, A>) -> A {
    fn under(o: &mut Out, v: V, b: A, m: &Map<V, A>, seen: &mut Map<A, A>) -> A {
        if !m.contains_key(&v) { return go(o, b, m, seen) }
        let mut m = m.clone();
        m.remove(&v);
        go(o, b, &m, &mut Map::default())
    }
    fn list(o: &mut Out, l: List, m: &Map<V, A>, seen: &mut Map<A, A>) -> List {
        let xs: Vec<A> = o.lists[l as usize].clone().into_iter().map(|x| go(o, x, m, seen)).collect();
        o.list(&xs)
    }
    fn go(o: &mut Out, a: A, m: &Map<V, A>, seen: &mut Map<A, A>) -> A {
        if let Some(&r) = seen.get(&a) { return r }
        let n = match o.n(a) {
            AN::Var(v) => return m.get(&v).copied().unwrap_or(a),
            AN::App(f, x) => { let f = go(o, f, m, seen); AN::App(f, go(o, x, m, seen)) }
            AN::Named(f, k, s, x) => { let f = go(o, f, m, seen); AN::Named(f, k, s, go(o, x, m, seen)) }
            AN::Lam(v, b) => AN::Lam(v, under(o, v, b, m, seen)),
            AN::Pi(v, t, b) => { let t = go(o, t, m, seen); AN::Pi(v, t, under(o, v, b, m, seen)) }
            AN::Sigma(v, t, b) => { let t = go(o, t, m, seen); AN::Sigma(v, t, under(o, v, b, m, seen)) }
            AN::Let(v, t, e, b) => { let t = go(o, t, m, seen); let e = go(o, e, m, seen); AN::Let(v, t, e, under(o, v, b, m, seen)) }
            AN::Ann(t, e) => { let t = go(o, t, m, seen); AN::Ann(t, go(o, e, m, seen)) }
            AN::Proj(x, l) => AN::Proj(go(o, x, m, seen), l),
            AN::Record(l, xs) => AN::Record(l, list(o, xs, m, seen)),
            AN::Tuple(xs) => AN::Tuple(list(o, xs, m, seen)),
            AN::Coe(v, l) => {
                let mut xs = o.lists[l as usize].clone();
                for k in 0..4 { xs[k] = if k == 2 { under(o, v, xs[k], m, seen) } else { go(o, xs[k], m, seen) } }
                AN::Coe(v, o.list(&xs))
            }
            AN::Unfold(k, e) => AN::Unfold(k, go(o, e, m, seen)),
            AN::Elim(x, ms, cs) => { let x = go(o, x, m, seen); let ms = list(o, ms, m, seen); AN::Elim(x, ms, list(o, cs, m, seen)) }
            AN::Case(c, s, b) => AN::Case(c, s, go(o, b, m, seen)),
            AN::TLam(v, t, b) => { let t = go(o, t, m, seen); AN::TLam(v, t, under(o, v, b, m, seen)) }
            n => n,
        };
        let r = o.mk(n);
        seen.insert(a, r);
        r
    }
    if m.is_empty() { a } else { go(o, a, m, &mut Map::default()) }
}

/// Whether one of the locals xs occurs in e. xs[0] must have the lowest level.
fn mentions(cx: &Cx, e: E, xs: &[E]) -> bool {
    let (low, mut todo, mut seen) = (cx.level(xs[0]), vec![e], Set::default());
    while let Some(e) = todo.pop() {
        if cx.level(e) < low || !seen.insert(e) { continue }
        if xs.contains(&e) { return true }
        cx.n(e).map(|x, _| { todo.push(x); x });
    }
    false
}
/// e with the locals xs for the types of the block at their np parameters.
fn replace(cx: &mut Cx, e: E, all: &[Name], np: usize, xs: &[E], seen: &mut Map<E, E>) -> E {
    if let Some(&r) = seen.get(&e) { return r }
    let r = match cx.n(e) {
        App(..) | Const(..) => {
            let (f, ys) = cx.spine(e);
            let k = if let Const(c, _) = cx.n(f) { all.iter().position(|&t| t == c) } else { None };
            let (g, from) = match k {
                Some(k) => { if ys.len() < np { fail!("ind", "{} is used without all its parameters", show(all[k])) } (xs[k], np) }
                None => (if let Const(..) = cx.n(f) { f } else { replace(cx, f, all, np, xs, seen) }, 0),
            };
            let ys: Vec<E> = ys[from..].iter().map(|&y| replace(cx, y, all, np, xs, seen)).collect();
            cx.apps(g, &ys)
        }
        n => { let m = n.map(|x, _| replace(cx, x, all, np, xs, seen)); cx.remk(e, m) }
    };
    seen.insert(e, r);
    r
}
/// The type of c applied to the parameters ps.
fn at_params(tr: &mut Tr, c: Name, ls: Ls, ps: &[E]) -> E {
    let mut t = tr.cx.const_type(c, ls);
    for _ in ps { let Pi(_, b) = tr.cx.n(t) else { fail!("ind", "the type of {} doesn't start with a Π for each parameter", show(c)) }; t = b }
    tr.cx.inst(t, ps)
}
/// A local at this level or above, named as the binder b.
fn local_at(tr: &mut Tr, b: E, level: u32, ty: E, tag: u32) -> E {
    let z = tr.cx.lzero();
    let s = tr.cx.mk(Sort(z));
    let floor = tr.cx.local(level - 1, s, DATA);
    tr.fresh(b, ty, tag, &[floor])
}
/// The block of t at the levels ls and the parameters ps, with locals from the level base on.
/// A type with η is a record, and a record is declared alone.
fn records_alone(t: Name) {
    let all = &ind(t).all;
    if all.len() > 1 && all.iter().any(|&c| ind(c).structure_like()) { fail!("mutual", "{} is declared together with other types, and one of them is a structure that isn't recursive", show(t)) }
}
fn open_block(tr: &mut Tr, t: Name, ls: Ls, ps: &[E], base: u32) -> Block {
    let all = &ind(t).all;
    records_alone(t);
    let m = all.len() as u32;
    let (mut fams, mut top) = (vec![], base + m);
    for (j, &c) in all.iter().enumerate() {
        let (mut r, mut idx) = (at_params(tr, c, ls, ps), vec![]);
        let sort = loop {
            match tr.cx.n(r) {
                Pi(a, b) => { let g = tr.first_tag(a); let y = local_at(tr, r, top, a, g); top = tr.cx.level(y) + 1; idx.push(y); r = tr.cx.inst(b, &[y]) }
                Sort(l) => break l,
                _ => { let w = tr.cx.whnf(r); if w == r { fail!("ind", "the type of {} doesn't end in a Sort", show(c)) } r = w }
            }
        };
        let ty = tr.cx.bind(Pi, &idx, r);
        let x = tr.cx.local(base + j as u32, ty, if tr.cx.is_zero(sort) { DATA } else { UNBUNDLED });
        fams.push(Family { c, x, idx, sort });
    }
    let prop = tr.cx.is_zero(fams[0].sort);
    let xs: Vec<E> = fams.iter().map(|f| f.x).collect();
    let structure = ind(t).structure_like();
    let (mut cons, mut proofs) = (vec![], true);
    for (j, &c) in all.iter().enumerate() {
        for &k in &ind(c).ctors {
            let ty = at_params(tr, k, ls, ps);
            let ty = replace(&mut tr.cx, ty, all, ps.len(), &xs, &mut Map::default());
            let (mut r, mut fields, mut recs) = (ty, vec![], vec![]);
            let record = structure && (!prop || tr.cx.open_pis(ty, top, usize::MAX).0.iter().all(|&x| { let a = tr.cx.local_type(x); tr.cx.is_prop(a) }));
            while let Pi(a, b) = tr.cx.n(r) {
                let (mut a, mut rec) = (a, None);
                if mentions(&tr.cx, a, &xs) {
                    let (mut u, mut ys, mut l) = (a, vec![], top + 1);
                    loop {
                        if let Pi(d, e) = tr.cx.n(u) {
                            let g = tr.first_tag(d);
                            let y = local_at(tr, u, l, d, g);
                            l = tr.cx.level(y) + 1;
                            ys.push(y);
                            u = tr.cx.inst(e, &[y]);
                            continue;
                        }
                        let (h, idx) = tr.cx.spine(u);
                        if let Some(fam) = xs.iter().position(|&x| x == h) { rec = Some(RecField { fam, ys: ys.clone(), idx }); break }
                        let w = tr.cx.whnf(u);
                        if w == u { fail!("nested", "{} has a field of a nested type, which isn't supported", show(k)) }
                        u = w;
                    }
                    if !prop { a = tr.cx.bind(Pi, &ys, u) }
                }
                let proof = tr.cx.is_prop(a);
                proofs &= proof;
                let g = if !proof { DATA } else if prop && !structure { proof_tag(EL) } else { proof_tag(tr.field_shape(a, (!prop).then_some(fams[0].sort), record)) };
                let x = local_at(tr, r, top, a, g);
                top = tr.cx.level(x) + 1;
                if let Some(f) = &rec { top = top.max(tr.cx.above(&f.ys)) }
                fields.push(x);
                recs.push(rec);
                r = tr.cx.inst(b, &[x]);
            }
            cons.push(Ctor { c: k, fam: j, ty, fields, recs, idx: tr.cx.spine(r).1 });
        }
    }
    let class = match (prop, structure) { (false, true) => Class::Record, (false, false) => Class::Data, (true, true) if proofs => Class::PropRecord, _ => Class::Pred };
    Block { ls, ps: ps.to_vec(), fams, cons, class, top }
}
fn item_at(tr: &mut Tr, c: Name, ls: Ls) -> ItemId { level::resolve(&mut tr.cx, c, ls).item }
fn new_var(tr: &mut Tr, hint: &str) -> (V, A) { let v = tr.l.o.new_var(hint, 0); (v, tr.l.o.var(v)) }
fn slot(item: ItemId, name: String, kind: &'static str, binders: Vec<Binder>, result: A, body: Body) -> Slot {
    Slot { name, lean: level::show_item(item), kind, levels: level::level_params(item), binders, result, body, abbrev: false, unfolding: vec![], mutual: 0 }
}
fn pis(tr: &mut Tr, xs: &[E], mut r: A) -> A {
    for &x in xs.iter().rev() { let (t, v) = (tr.local_ty(x, false), tr.v(x, false)); r = tr.l.o.mk(AN::Pi(v, t, r)) }
    r
}
fn vars(tr: &mut Tr, xs: &[E]) -> Vec<V> { xs.iter().map(|&x| tr.v(x, false)).collect() }
fn record(o: &mut Out, labels: &[String], xs: &[A]) -> A {
    let ls: Vec<Sym> = labels.iter().map(|l| o.sym(l)).collect();
    let (ls, xs) = (o.list(&ls), o.list(xs));
    o.mk(AN::Record(ls, xs))
}
/// Gives these binders the form of indices: a type comes bundled with its code, and a proof is under El.
fn plain_indices(s: &mut Sig, from: usize, to: usize, explicit: bool) {
    for i in from..to.min(s.params.len()) {
        let p = &mut s.params[i];
        if explicit { p.mode = Mode::Explicit }
        p.kind = if let PK::Proof(_) = p.kind { PK::Proof(EL) } else { PK::Data };
        s.takes[i] = false;
        s.coded_takes[i] = false;
    }
}
/// The shape that keeps the written Π of the proposition t, and has El for the bound proofs and the result.
fn flat_shape(tr: &mut Tr, t: E) -> Sh {
    let Pi(a, b) = tr.cx.n(t) else { return EL };
    let d = tr.cx.is_prop(a).then_some(EL);
    let x = tr.fresh(t, a, DATA, &[t]);
    let b = tr.cx.inst(b, &[x]);
    let c = flat_shape(tr, b);
    tr.sh(Shape::Pi(d, c))
}

// Codes

/// A variable with its type, and the type's code, AnTT level and Lean sort (1 for a proposition).
#[derive(Clone)]
struct CodedVar { v: V, ty: A, code: A, lev: String, sort: L }
/// A field of a constructor, translated.
enum Field { Data(CodedVar), Proof(V, A, String, L), Rec { v: V, fam: usize, ys: Vec<CodedVar>, idx: Vec<A> } }
impl Field { fn v(&self) -> V { match self { Field::Data(t) => t.v, Field::Proof(v, ..) | Field::Rec { v, .. } => *v } } }
fn coded_var(tr: &mut Tr, x: E) -> CodedVar { let t = tr.cx.local_type(x); CodedVar { v: tr.v(x, false), ty: tr.ty(t), code: tr.code(t), lev: tr.alev(t), sort: data_sort(tr, t) } }
/// The sort of t, and 1 for a proposition.
fn data_sort(tr: &mut Tr, t: E) -> L { let l = tr.cx.sort_of(t); if tr.cx.is_zero(l) { tr.cx.lsucc(l) } else { l } }
/// The translations of idx as indices of the family x.
fn index_terms(tr: &mut Tr, x: E, idx: &[E]) -> Vec<A> {
    let e = tr.cx.apps(x, idx);
    let (mut a, mut r) = (tr.ty(e), vec![]);
    while let AN::App(f, y) = tr.l.o.n(a) { r.push(y); a = f }
    r.reverse();
    r
}
fn fields_of(tr: &mut Tr, b: &Block, k: &Ctor) -> Vec<Field> {
    k.fields.iter().zip(&k.recs).map(|(&x, r)| match r {
        Some(r) => Field::Rec { v: tr.v(x, false), fam: r.fam, ys: r.ys.iter().map(|&y| coded_var(tr, y)).collect(), idx: index_terms(tr, b.fams[r.fam].x, &r.idx) },
        None if tr.cx.tag(x) > 1 => {
            let (z, a) = (tr.cx.lzero(), tr.cx.local_type(x));
            let l = tr.form_sort(tr.cx.tag(x) - 2, a).unwrap_or_else(|| tr.cx.lsucc(z));
            Field::Proof(tr.v(x, false), tr.local_ty(x, false), level::alevel(&tr.cx, l), l)
        }
        None => Field::Data(coded_var(tr, x)),
    }).collect()
}
/// The types of n variables as one nested Σ-type, with its code and level. ty and code are NONE if n is 0.
struct Bundle { ty: A, code: A, lev: String, n: usize }
fn bundle(tr: &mut Tr, idx: &[E]) -> Bundle {
    let ts: Vec<CodedVar> = idx.iter().map(|&y| coded_var(tr, y)).collect();
    sigma(tr, &ts)
}
fn sigma(tr: &mut Tr, ts: &[CodedVar]) -> Bundle {
    let Some(last) = ts.last() else { return Bundle { ty: NONE, code: NONE, lev: String::new(), n: 0 } };
    let (mut ty, mut code, mut l) = (last.ty, last.code, last.sort);
    for k in (0..ts.len() - 1).rev() {
        let (t, ls) = (&ts[k], format!("{}, {}", ts[k].lev, level::alevel(&tr.cx, l)));
        let (f, g) = (tr.l.o.lam(t.v, ty), tr.l.o.lam(t.v, code));
        code = tr.l.o.call("Σ_coded'", &ls, &[t.ty, f, t.code, g]);
        ty = tr.l.o.mk(AN::Sigma(t.v, t.ty, ty));
        l = tr.cx.lmk(LN::Max(t.sort, l));
    }
    Bundle { ty, code, lev: level::alevel(&tr.cx, l), n: ts.len() }
}
/// xs, which must not be empty, as a point of a nested Σ-type. parts splits it again.
fn nest(o: &mut Out, xs: &[A]) -> A { let (&l, r) = xs.split_last().unwrap(); r.iter().rev().fold(l, |t, &x| o.tuple(&[x, t])) }
fn parts(o: &mut Out, mut w: A, n: usize) -> Vec<A> {
    let mut r = vec![];
    for k in 0..n { if k + 1 == n { r.push(w) } else { r.push(o.proj(w, "0")); w = o.proj(w, "1") } }
    r
}
/// What the codes of a block are built over: its AnTT level tau and the next one, each type at the parameters, the indices of each,
/// and a variable i of the interval, for paths.
/// There are two ways to prove inj. By paths, it works for all types but doesn't compute. By Id and J, it computes (see inj_computes).
struct Codes { tau: String, above: String, heads: Vec<A>, bundles: Vec<Bundle>, i: (V, A) }
impl Codes {
    fn pairs(&self, o: &mut Out, xs: &[A]) -> A {
        let Some((&l, r)) = xs.split_last() else { return o.global("ind_nil", &self.tau) };
        r.iter().rev().fold(l, |t, &x| o.call("ind_pair", &self.tau, &[x, t]))
    }
    /// The code of the fields, with the values that m gives them. hyps has the codes of the recursive fields. Proofs don't count.
    fn fields_code(&self, o: &mut Out, fs: &[Field], m: &Map<V, A>, hyps: &Map<V, A>) -> A {
        let mut xs = vec![];
        for f in fs {
            match f {
                Field::Proof(..) => {}
                Field::Data(t) => {
                    let x = o.var(t.v);
                    let r = o.call("ind_field", &format!("{}, {}", t.lev, self.tau), &[t.ty, t.code, x]);
                    xs.push(subst(o, r, m))
                }
                Field::Rec { v, ys, .. } => {
                    let vs: Vec<A> = ys.iter().map(|y| o.var(y.v)).collect();
                    let mut r = o.apps(hyps[v], &vs);
                    for y in ys.iter().rev() { let g = o.lam(y.v, r); r = o.call("ind_branches", &format!("{}, {}", y.lev, self.tau), &[y.ty, y.code, g]) }
                    xs.push(subst(o, r, m))
                }
            }
        }
        self.pairs(o, &xs)
    }
    /// a at m, as a function of i.
    fn line(&self, o: &mut Out, a: A, m: &Map<V, A>) -> A { let a = subst(o, a, m); o.lam(self.i.0, a) }
    /// A new variable w of the Σ-type of the indices of the type j, and that type at the parts of w.
    fn family(&self, o: &mut Out, j: usize) -> (V, A) {
        let w = o.new_var("w", 0);
        let x = o.var(w);
        let ps = parts(o, x, self.bundles[j].n);
        (w, o.apps(self.heads[j], &ps))
    }
    fn total(&self, o: &mut Out, j: usize) -> A { let (w, f) = self.family(o, j); o.mk(AN::Sigma(w, self.bundles[j].ty, f)) }
    /// Turns e, an equation in total(j), into one between x and y at the given indices. by is the lemma, ind_refit or same_refit.
    fn refit(&self, o: &mut Out, j: usize, by: &str, indices: A, x: A, y: A, e: A) -> A {
        let (b, (w, f)) = (&self.bundles[j], self.family(o, j));
        let f = o.lam(w, f);
        o.call(by, &format!("{}, {}", b.lev, self.tau), &[b.ty, b.code, f, indices, x, y, e])
    }
    /// The path between x and y, two values of the recursive field f that are applied to k arguments. q equates their codes.
    fn below(&self, o: &mut Out, f: &Field, k: usize, (x, y, hyp, q): (A, A, A, A), mi: &Map<V, A>, m1: &Map<V, A>) -> A {
        let Field::Rec { fam, ys, idx, .. } = f else { unreachable!() };
        if k == ys.len() {
            let mut args: Vec<A> = idx.iter().map(|&a| subst(o, a, m1)).collect();
            args.extend([y, q]);
            let r = o.apps(hyp, &args);
            if idx.is_empty() { return r }
            let l = nest(o, idx);
            let l = self.line(o, l, mi);
            return self.refit(o, *fam, "ind_refit", l, x, y, r);
        }
        let t = &ys[k];
        let mut rest = o.apps(self.heads[*fam], idx);
        for z in ys[k + 1..].iter().rev() { rest = o.mk(AN::Pi(z.v, z.ty, rest)) }
        let rest = o.lam(t.v, rest);
        let (c, d, cc) = (self.line(o, t.ty, mi), self.line(o, rest, mi), self.line(o, t.code, mi));
        let (lv, qv, ls) = (o.new_var("l", 0), o.new_var("q", 0), format!("{}, {}", t.lev, self.tau));
        let (l, q2, d0, d1) = (o.var(lv), o.var(qv), o.mk(AN::Dim(0)), o.mk(AN::Dim(1)));
        let (l0, l1, li) = (o.app(l, d0), o.app(l, d1), o.app(l, self.i.1));
        let (mut mi, mut m1) = (mi.clone(), m1.clone());
        mi.insert(t.v, li);
        m1.insert(t.v, l1);
        let next = (o.app(x, l0), o.app(y, l1), o.app(hyp, l0), q2);
        let r = self.below(o, f, k + 1, next, &mi, &m1);
        let (e, blank) = (o.call("ind_branches_path", &ls, &[c, cc, q, l]), o.global("_", ""));
        let r = o.mk(AN::Let(qv, blank, e, r));
        let r = o.lam(lv, r);
        o.call("ind_fun_path", &ls, &[c, d, x, y, r])
    }
    /// Makes a path for each field from p, an equation between the fields' codes at m0 and at m1.
    /// The result is the path that end builds from the fields' values at i.
    fn paths(&self, o: &mut Out, fs: &[Field], m0: &Map<V, A>, m1: &Map<V, A>, hyps: &Map<V, A>, mut p: A, end: impl FnOnce(&mut Out, &Map<V, A>) -> A) -> A {
        let (mut mi, mut lets): (Map<V, A>, Vec<(V, A)>) = Default::default();
        let mut left = fs.iter().filter(|f| !matches!(f, Field::Proof(..))).count();
        for f in fs {
            let v = f.v();
            let (x, y) = (m0.get(&v).copied().unwrap_or_else(|| o.var(v)), m1[&v]);
            let e = if let Field::Proof(_, t, lev, _) = f {
                let l = subst(o, *t, &mi);
                if l == *t { mi.insert(v, x); continue }
                let l = o.lam(self.i.0, l);
                o.call("ind_law", lev, &[l, x])
            } else {
                left -= 1;
                let q = if left == 0 { p } else {
                    let (q, r, w) = (o.call("ind_fst", &self.tau, &[p]), o.call("ind_snd", &self.tau, &[p]), o.new_var("p", 0));
                    lets.push((w, r));
                    p = o.var(w);
                    q
                };
                if let Field::Data(t) = f {
                    let (a, c) = (self.line(o, t.ty, &mi), self.line(o, t.code, &mi));
                    o.call("ind_field_path", &format!("{}, {}", t.lev, self.tau), &[a, c, x, y, q])
                } else { self.below(o, f, 0, (x, y, hyps[&v], q), &mi, m1) }
            };
            let w = o.new_var("e", 0);
            lets.push((w, e));
            let e = o.var(w);
            mi.insert(v, o.app(e, self.i.1));
        }
        let r = end(o, &mi);
        let (r, blank) = (o.lam(self.i.0, r), o.global("_", ""));
        lets.iter().rev().fold(r, |r, &(w, e)| o.mk(AN::Let(w, blank, e, r)))
    }
    /// The statement that x, at the indices is, and y, at js, are equal if their codes are.
    fn goal(&self, o: &mut Out, j: usize, vcode: A, computes: bool, (is, x): (&[A], A), (js, y): (&[A], A)) -> A {
        let (u, a, b) = (o.global("V⁰", &self.tau), o.apps(vcode, is), o.apps(vcode, js));
        let (a, b) = (o.app(a, x), o.app(b, y));
        let mut from = o.path(&self.above, u, a, b);
        if computes { from = o.call("Prf", &self.above, &[from]) }
        let to = if is.is_empty() { o.call(if computes { "Id" } else { "Path" }, &self.tau, &[self.heads[j], x, y]) } else {
            let (t, i, k) = (self.total(o, j), nest(o, is), nest(o, js));
            let (x, y) = (o.tuple(&[i, x]), o.tuple(&[k, y]));
            o.call(if computes { "Id" } else { "Path" }, &self.tau, &[t, x, y])
        };
        let v = o.blank();
        o.mk(AN::Pi(v, from, to))
    }
}
/// Whether the code of c gets an inj that computes. It doesn't if a recursive field is a function, or if c is a record
/// with a field whose values aren't made of constructors alone, such as a function, a type or a quotient.
fn inj_computes(tr: &mut Tr, c: Name) -> bool {
    static KNOWN: std::sync::LazyLock<std::sync::Mutex<Map<Name, bool>>> = std::sync::LazyLock::new(Default::default);
    let d = ind(c);
    if d.reflexive { return false }
    if !d.structure_like() { return true }
    if let Some(&r) = KNOWN.lock().unwrap().get(&c) { return r }
    if !tr.cx.side { return tr.aside(|t| inj_computes(t, c)).unwrap_or_else(|f| std::panic::resume_unwind(Box::new(f))) }
    let (_, ls) = tr.own(d.ctors[0]);
    let t = tr.cx.const_type(d.ctors[0], ls);
    let (xs, _) = tr.cx.open_pis(t, 1, usize::MAX);
    let r = xs[d.params..].iter().all(|&x| {
        let t = tr.cx.local_type(x);
        if tr.cx.is_prop(t) { return true }
        let w = tr.cx.quiet(|cx| cx.whnf(t));
        match tr.cx.n(tr.cx.head(w)) {
            Pi(..) | Sort(_) => false,
            Const(k, _) => match decl(k).kind { Kind::Ind(_) => inj_computes(tr, k), Kind::Quot | Kind::Axiom | Kind::Opaque(_) => false, _ => true },
            _ => true,
        }
    });
    KNOWN.lock().unwrap().insert(c, r);
    r
}
/// For an inj that computes: the fields of a constructor that are coded as one Σ-type. They are the data, and the proofs
/// that the type or code of a later such field mentions.
struct Kept { vs: Vec<V>, all: Bundle }
fn kept(tr: &mut Tr, fs: &[Field]) -> Kept {
    let (mut ts, mut named): (Vec<CodedVar>, Set<V>) = Default::default();
    for f in fs.iter().rev() {
        let t = match f {
            Field::Data(t) => t.clone(),
            &Field::Proof(v, ty, ref lev, sort) if named.contains(&v) => {
                let o = &mut tr.l.o;
                let (a, b) = (o.new_var("a", 0), o.new_var("_", 0));
                let x = o.var(a);
                let h = o.call("same_refl", lev, &[ty, x]);
                let h = o.lams(&[a, b], h);
                CodedVar { v, ty, code: o.call("same_law", lev, &[ty, h]), lev: lev.clone(), sort }
            }
            _ => continue,
        };
        named.extend(tr.l.o.variables(&[t.ty, t.code]));
        ts.push(t);
    }
    ts.reverse();
    Kept { vs: ts.iter().map(|t| t.v).collect(), all: sigma(tr, &ts) }
}
impl Codes {
    fn tuple(&self, o: &mut Out, k: &Kept, m: &Map<V, A>) -> A { let xs: Vec<A> = k.vs.iter().map(|&v| m[&v]).collect(); nest(o, &xs) }
    fn kept_code(&self, o: &mut Out, fs: &[Field], k: &Kept, m: &Map<V, A>, hyps: &Map<V, A>) -> A {
        let mut xs = vec![];
        if k.all.n > 0 { let t = self.tuple(o, k, m); xs.push(o.call("ind_field", &format!("{}, {}", k.all.lev, self.tau), &[k.all.ty, k.all.code, t])) }
        xs.extend(fs.iter().filter_map(|f| hyps.get(&f.v())));
        self.pairs(o, &xs)
    }
    /// A proof of Id t x y, where made is a term over the fields' variables, x is made at m0, y is made at m1, and p equates their codes.
    fn same(&self, o: &mut Out, fs: &[Field], k: &Kept, (t, x, made): (A, A, A), m0: &Map<V, A>, m1: &Map<V, A>, hyps: &Map<V, A>, mut p: A) -> A {
        let recs: Vec<(V, usize, &[A])> = fs.iter().filter_map(|f| if let Field::Rec { v, fam, idx, .. } = f { Some((*v, *fam, &idx[..])) } else { None }).collect();
        let (n, blank) = (recs.len() + (k.all.n > 0) as usize, o.global("_", ""));
        let (mut qs, mut lets) = (vec![], vec![]);
        for i in 0..n {
            if i + 1 == n { qs.push(p); break }
            qs.push(o.call("same_fst", &self.tau, &[blank, blank, blank, blank, p]));
            let (r, w) = (o.call("same_snd", &self.tau, &[blank, blank, blank, blank, p]), o.new_var("p", 0));
            if i + 2 == n { p = r } else { lets.push((w, r)); p = o.var(w) }
        }
        let goal = |o: &mut Out, m: &Map<V, A>| { let y = subst(o, made, m); o.call("Id", &self.tau, &[t, x, y]) };
        // The motive quantifies over what depends on the kept fields: proofs, and recursive fields with their equations.
        let (mut moved, mut zs): (Set<V>, Vec<(A, V, A)>) = (k.vs.iter().copied().collect(), vec![]);
        let (mut m, mut known) = (m1.clone(), vec![]);
        for f in fs {
            let (v, ty) = match f { &Field::Proof(v, ty, ..) => (v, ty), Field::Rec { v, fam, idx, .. } => (*v, o.apps(self.heads[*fam], idx)), _ => continue };
            let moves = !moved.contains(&v) && o.variables(&[ty]).iter().any(|u| moved.contains(u));
            if moves {
                let z = o.new_var("h", 0);
                moved.insert(v);
                zs.push((m1[&v], z, ty));
                m.insert(v, o.var(z));
            }
            let Field::Rec { fam, idx, .. } = f else { continue };
            let mut args: Vec<A> = idx.iter().map(|&a| subst(o, a, m1)).collect();
            args.extend([m1[&v], qs[n - recs.len() + known.len()]]);
            let mut e = o.apps(hyps[&v], &args);
            if moves {
                let (i, y, total, z) = (nest(o, idx), o.var(v), self.total(o, *fam), o.new_var("e", 0));
                let to = o.tuple(&[i, y]);
                let (from, own) = (subst(o, to, m0), o.new_var("own", 0));
                // The left end of the equation stays at m0.
                let hole = o.var(own);
                m.insert(own, from);
                zs.push((e, z, o.call("Id", &self.tau, &[total, hole, to])));
                e = o.var(z);
            }
            known.push(e);
        }
        let (mut at, mut steps) = (m.clone(), vec![]);
        for v in &k.vs { at.insert(*v, m0[v]); }
        for (i, &(v, fam, idx)) in recs.iter().enumerate() {
            let (to, mut e0, is) = (at[&v], known[i], idx.iter().map(|&a| subst(o, a, m0)).collect::<Vec<A>>());
            if !is.is_empty() { let l = nest(o, &is); e0 = self.refit(o, fam, "same_refit", l, m0[&v], to, e0) }
            let (u, e) = (o.new_var("u", 0), o.new_var("_", 0));
            let ux = o.var(u);
            at.insert(v, ux);
            let g = goal(o, &at);
            steps.push((o.apps(self.heads[fam], &is), m0[&v], o.lams(&[u, e], g), to, e0));
            at.insert(v, m0[&v]);
        }
        let mut r = o.call("same_refl", &self.tau, &[t, x]);
        for &(a, from, motive, to, e) in steps.iter().rev() { r = o.call("J", &format!("{}, {}", self.tau, self.tau), &[a, from, motive, r, to, e]) }
        if k.all.n > 0 {
            let (w, e) = (o.new_var("w", 0), o.new_var("_", 0));
            let wx = o.var(w);
            for (v, y) in k.vs.iter().zip(parts(o, wx, k.all.n)) { m.insert(*v, y); }
            let mut g = goal(o, &m);
            for &(_, z, ty) in zs.iter().rev() { let ty = subst(o, ty, &m); g = o.mk(AN::Pi(z, ty, g)) }
            let (motive, base) = (o.lams(&[w, e], g), o.lams(&zs.iter().map(|z| z.1).collect::<Vec<_>>(), r));
            let (from, to, ls) = (self.tuple(o, k, m0), self.tuple(o, k, m1), format!("{}, {}", k.all.lev, self.tau));
            let e = o.call("same_field", &ls, &[k.all.ty, k.all.code, from, to, qs[0]]);
            r = o.call("J", &ls, &[k.all.ty, from, motive, base, to, e]);
            for z in &zs { r = o.app(r, z.0) }
        }
        lets.iter().rev().fold(r, |r, &(w, e)| o.mk(AN::Let(w, blank, e, r)))
    }
}
fn by_paths(o: &mut Out, tau: &str, t: A, xs: [A; 2]) -> A { let f = o.global("by_paths", tau); let f = o.named(f, Mode::Implicit, "α", t); o.apps(f, &xs) }
/// New variables for vs: as variables, as terms, and as a substitution.
fn copies(o: &mut Out, vs: &[V]) -> (Vec<V>, Vec<A>, Map<V, A>) {
    let ws: Vec<V> = vs.iter().map(|&v| { let h = o.text(o.vars[v as usize].hint).to_string(); o.new_var(&h, 0) }).collect();
    let xs: Vec<A> = ws.iter().map(|&w| o.var(w)).collect();
    let m = vs.iter().copied().zip(xs.iter().copied()).collect();
    (ws, xs, m)
}

// Types

/// The predicate j at idx, as a Lean term: all predicates that are closed under the constructors hold at idx.
fn encoding(tr: &mut Tr, b: &Block, j: usize, idx: &[E]) -> E {
    let mut r = tr.cx.apps(b.fams[j].x, idx);
    for k in b.cons.iter().rev() { r = tr.cx.mk(Pi(k.ty, r)) }
    let xs: Vec<E> = b.fams.iter().map(|f| f.x).collect();
    tr.cx.bind(Pi, &xs, r)
}
fn con_type(tr: &mut Tr, b: &Block, k: &Ctor) -> A {
    let r = tr.cx.apps(b.fams[k.fam].x, &k.idx);
    let r = tr.ty(r);
    pis(tr, &k.fields, r)
}
/// The constructor of the AnTT data type. The item's main part wraps it.
fn data_ctor(tr: &mut Tr, b: &Block, k: &Ctor) -> A { let i = item_at(tr, k.c, b.ls); let n = crate::base::item_name(i, "con"); tr.l.o.global(&n, "") }
fn type_takes(tr: &mut Tr, item: ItemId, s: &mut Sig) {
    let (c, ls) = tr.own(item);
    let np = ind(c).params;
    plain_indices(s, np, usize::MAX, true);
    let t = tr.cx.const_type(c, ls);
    let (xs, _) = tr.open_sig(t, s);
    let b = open_block(tr, c, ls, &xs[..np], xs.len() as u32 + 1);
    if b.class == Class::Data && b.fams.iter().any(|f| env().binders(decl(f.c).ty).len() < np + f.idx.len()) { fail!("ind", "a type in the block of {} doesn't have a written Π for each index", show(c)) }
    let mut terms: Vec<A> = b.ps.iter().map(|&x| tr.local_ty(x, false)).collect();
    for f in &b.fams { for &y in &f.idx { terms.push(tr.local_ty(y, false)) } }
    if b.class == Class::Pred { let e = encoding(tr, &b, 0, &b.fams[0].idx); terms.push(tr.val(e)) }
    else { for k in &b.cons { for &x in &k.fields { terms.push(tr.local_ty(x, false)) } if b.class == Class::Data { terms.push(con_type(tr, &b, k)) } } }
    let main = tr.codes_in(&b.ps, &terms);
    s.takes[..np].copy_from_slice(&main);
    if matches!(b.class, Class::Record | Class::Data) {
        for k in &b.cons {
            for f in fields_of(tr, &b, k) { match f { Field::Data(t) => terms.push(t.code), Field::Rec { ys, .. } => terms.extend(ys.iter().map(|y| y.code)), _ => {} } }
        }
        for f in &b.fams { let u = bundle(tr, &f.idx); if u.n > 0 { terms.push(u.code) } }
    }
    let all = tr.codes_in(&b.ps, &terms);
    s.coded_takes[..np].copy_from_slice(&all);
}
fn type_slots(tr: &mut Tr, item: ItemId) -> Vec<Slot> {
    let (c, ls) = tr.own(item);
    let d = ind(c);
    // The first type declares the whole block. Naming it makes this item depend on it.
    records_alone(c);
    if d.all[0] != c { let i = item_at(tr, d.all[0], ls); tr.name(i, "main"); return vec![] }
    let items: Vec<ItemId> = d.all.iter().map(|&t| item_at(tr, t, ls)).collect();
    let sigs: Vec<_> = items.iter().map(|&i| tr.sig(i)).collect();
    let opened: Vec<(Vec<E>, E)> = d.all.iter().zip(&sigs).map(|(&t, s)| { let t = tr.cx.const_type(t, ls); tr.open_sig(t, s) }).collect();
    let base = opened.iter().map(|x| x.0.len()).max().unwrap() as u32 + 1;
    let b = open_block(tr, c, ls, &opened[0].0[..d.params], base);
    let name = |i: ItemId, p: &str| crate::base::item_name(i, p);
    let levels = level::level_params(item).join(", ");
    let mut r = vec![];
    // The binders of the parameters, and a part of the type j applied to them.
    let at = |tr: &mut Tr, j: usize, part: &str, levels: &str, coded: bool| -> (Vec<Binder>, A) {
        let s = &sigs[j];
        let bs = tr.binders(&b.ps, s, if coded { &s.coded_takes } else { &s.takes }, coded);
        let f = tr.l.o.global(&name(items[j], part), levels);
        let f = tr.at_vars(f, &bs);
        (bs, f)
    };
    if matches!(b.class, Class::PropRecord | Class::Pred) {
        for j in 0..items.len() {
            let (s, (xs, res), it) = (&sigs[j], &opened[j], items[j]);
            let part = if s.res == Res::Pred { "code" } else { "main" };
            let bs = tr.binders(xs, s, &s.takes, false);
            let all = |tr: &mut Tr, p: &str| { let f = tr.l.o.global(&name(it, p), &levels); tr.at_vars(f, &bs) };
            let (code, form, zero, result) = (all(tr, part), all(tr, "form"), tr.l.o.univ("0"), tr.ty(*res));
            let el = tr.l.o.call("El", "", &[code]);
            let arrow = |tr: &mut Tr, a, z| { let v = tr.l.o.blank(); tr.l.o.mk(AN::Pi(v, a, z)) };
            let (h, hx) = new_var(tr, "h");
            let (enc, dec, line);
            if b.class == Class::PropRecord {
                let fs = b.cons[0].fields.iter().enumerate().map(|(i, &x)| (label(it, i), tr.v(x, false), tr.local_ty(x, false))).collect();
                let (head, rec) = (tr.cx.mk(Const(c, ls)), tr.sh(Shape::Rec));
                let lev = tr.form_lev(rec, head);
                let univ = tr.l.o.univ(&lev);
                r.push(slot(it, name(it, "form"), "data", bs.clone(), univ, Body::Record(fs)));
                let body = tr.l.o.call("⟪◌⟫", &lev, &[form]);
                r.push(slot(it, name(it, part), "def", bs.clone(), result, Body::Term(body)));
                let (y, i) = (tr.l.o.new_var("y", 0), tr.l.o.new_var("i", 0));
                let same = tr.l.o.lams(&[h, y, i], hx);
                (enc, dec, line) = (tr.l.o.call("Prf-intro", &lev, &[form]), tr.l.o.call("Prf-elim", &lev, &[form, same]), vec![name(it, part)]);
            } else {
                let f = &b.fams[j];
                let n = xs.len() - d.params;
                let e = encoding(tr, &b, j, &f.idx);
                let e = tr.cx.bind(Lam, &f.idx, e);
                let e = tr.cx.beta(e, &xs[d.params..]);
                let m = tr.cx.mark();
                let body = if n == f.idx.len() { tr.val(e) } else { tr.data_arg(e, *res) };
                let t = tr.cx.take(m);
                let needs = tr.items_of(t);
                r.push(Slot { unfolding: tr.line(&needs), ..slot(it, name(it, part), "def", bs.clone(), result, Body::Term(body)) });
                if s.res != Res::Pred { continue }
                let v = tr.l.o.new_var("out", 0);
                r.push(slot(it, name(it, "form"), "data", bs.clone(), zero, Body::Record(vec![("out".into(), v, el)])));
                let (x, y) = (tr.l.o.proj(hx, "out"), record(&mut tr.l.o, &["out".into()], &[hx]));
                (enc, dec, line) = (tr.l.o.lam(h, x), tr.l.o.lam(h, y), vec![]);
            }
            if d.structure_like() {
                let (a, z) = (arrow(tr, form, el), arrow(tr, el, form));
                r.push(Slot { unfolding: line.clone(), ..slot(it, name(it, "enc"), "opaque", bs.clone(), a, Body::Term(enc)) });
                r.push(Slot { unfolding: line, ..slot(it, name(it, "dec"), "opaque", bs.clone(), z, Body::Term(dec)) });
            }
        }
        if b.class == Class::Pred {
            for j in 0..items.len() {
                let part = if sigs[j].res == Res::Pred { "code" } else { "main" };
                for (k, p) in ["fold", "unfold"].into_iter().enumerate() {
                    let (t, s, e, se) = fold_type(tr, &b, j, k == 0);
                    let (result, bs) = (tr.form_ty(s, t), at(tr, j, p, &levels, false).0);
                    let h = tr.cx.local(b.top, e, proof_tag(if k == 0 { se } else { EL }));
                    let (hx, vs) = (tr.var(h, false), vars(tr, &[&b.fams[j].idx[..], &[h]].concat()));
                    let body = if k == 0 { tr.to_el(hx, se, e) } else { tr.from_el(hx, se, e) };
                    let body = tr.l.o.lams(&vs, body);
                    r.push(Slot { unfolding: vec![name(items[j], part)], ..slot(items[j], name(items[j], p), "opaque", bs, result, Body::Term(body)) });
                }
            }
        }
        return r;
    }
    let (tau, above) = (level::alevel(&tr.cx, b.fams[0].sort), level::value(&tr.cx, b.fams[0].sort));
    let univ = tr.l.o.univ(&tau);
    let heads: Vec<A> = (0..items.len()).map(|j| at(tr, j, "main", &levels, false).1).collect();
    let cs = Codes { tau, above, heads, bundles: b.fams.iter().map(|f| bundle(tr, &f.idx)).collect(), i: new_var(tr, "i") };
    let fs: Vec<Vec<Field>> = b.cons.iter().map(|k| fields_of(tr, &b, k)).collect();
    let (none, coded_labels) = (Map::default(), ["code".to_string(), "inj".to_string()]);
    if b.class == Class::Record {
        let labels = crate::names::fields(c);
        let fields = b.cons[0].fields.iter().zip(&labels).map(|(&x, l)| (l.clone(), tr.v(x, false), tr.local_ty(x, false))).collect();
        let bs = at(tr, 0, "main", "", false).0;
        r.push(slot(item, name(item, "main"), "data", bs, univ, Body::Record(fields)));
        let ((s, sx), (t, tx), (p, px)) = (new_var(tr, "s"), new_var(tr, "t"), new_var(tr, "p"));
        let [m0, m1] = [sx, tx].map(|x| fs[0].iter().zip(&labels).map(|(f, l)| (f.v(), tr.l.o.proj(x, l))).collect::<Map<V, A>>());
        if inj_computes(tr, c) {
            let k = kept(tr, &fs[0]);
            let xs: Vec<A> = fs[0].iter().map(|f| tr.l.o.var(f.v())).collect();
            let made = record(&mut tr.l.o, &labels, &xs);
            let o = &mut tr.l.o;
            let (code, inj) = (cs.kept_code(o, &fs[0], &k, &m0, &none), cs.same(o, &fs[0], &k, (cs.heads[0], sx, made), &m0, &m1, &none, px));
            let both = [o.lam(s, code), o.lams(&[s, t, p], inj)];
            let (body, result, bs) = (record(&mut tr.l.o, &coded_labels, &both), tr.l.o.call("Coded", &cs.tau, &[cs.heads[0]]), at(tr, 0, "coded", "", true).0);
            r.push(Slot { abbrev: true, ..slot(item, name(item, "coded"), "def", bs, result, Body::Term(body)) });
            return r;
        }
        let code = cs.fields_code(&mut tr.l.o, &fs[0], &m0, &none);
        let inj = if fs[0].iter().all(|f| matches!(f, Field::Proof(..))) { tr.l.o.lam(cs.i.0, sx) } else {
            cs.paths(&mut tr.l.o, &fs[0], &m0, &m1, &none, px, |o, mi| {
                let xs: Vec<A> = fs[0].iter().map(|f| mi[&f.v()]).collect();
                record(o, &labels, &xs)
            })
        };
        let both = [tr.l.o.lam(s, code), tr.l.o.lams(&[s, t, p], inj)];
        let (body, result, bs) = (by_paths(&mut tr.l.o, &cs.tau, cs.heads[0], both), tr.l.o.call("Coded", &cs.tau, &[cs.heads[0]]), at(tr, 0, "coded", "", true).0);
        r.push(slot(item, name(item, "coded"), "opaque", bs, result, Body::Term(body)));
        return r;
    }
    // The data declarations, in which the types are named without levels.
    let bare: Map<V, A> = (0..items.len()).map(|j| (tr.v(b.fams[j].x, false), at(tr, j, "main", "", false).1)).collect();
    for j in 0..items.len() {
        let bs = tr.binders(&opened[j].0, &sigs[j], &sigs[j].takes, false);
        let params = bs.len() - b.fams[j].idx.len();
        let ctors = b.cons.iter().filter(|k| k.fam == j).map(|k| { let t = con_type(tr, &b, k); (name(item_at(tr, k.c, ls), "con"), subst(&mut tr.l.o, t, &bare)) }).collect();
        r.push(Slot { mutual: (items.len() > 1) as u32, ..slot(items[j], name(items[j], "main"), "data", bs, univ, Body::Data { params, ctors }) });
    }
    // The projections of a recursive structure.
    for k in b.cons.iter().filter(|k| ind(b.fams[k.fam].c).fields.is_some()) {
        let (j, con, vs) = (k.fam, data_ctor(tr, &b, k), vars(tr, &k.fields));
        let (x, xv) = new_var(tr, "x");
        let mut m: Map<V, A> = (0..items.len()).map(|j| (tr.v(b.fams[j].x, false), cs.heads[j])).collect();
        for (i, &y) in k.fields.iter().enumerate() {
            let (t, (bs, f)) = (tr.local_ty(y, false), at(tr, j, part_of_field(i), &levels, false));
            let o = &mut tr.l.o;
            let (t, y) = (subst(o, t, &m), o.var(vs[i]));
            let (motive, case) = (o.lam(x, t), o.case(con, &"x".repeat(vs.len()), &vs, y));
            let z = o.new_var("z", 0);
            let zv = o.var(z);
            let body = o.elim(zv, &[motive], &[case]);
            let (result, body) = (o.mk(AN::Pi(x, cs.heads[j], t)), o.lam(z, body));
            m.insert(vs[i], o.app(f, xv));
            r.push(Slot { abbrev: true, ..slot(items[j], name(items[j], part_of_field(i)), "def", bs, result, Body::Term(body)) });
        }
    }
    let computes = d.all.iter().all(|&t| inj_computes(tr, t));
    data_codes(tr, &b, &cs, &fs, &items, &levels, &at, computes, &mut r);
    for j in 0..items.len() {
        let (s, xs) = (&sigs[j], &opened[j].0);
        let bs = tr.binders(xs, s, &s.coded_takes, true);
        let is: Vec<A> = xs[d.params..].iter().map(|&x| tr.var(x, false)).collect();
        let (vc, vi) = (at(tr, j, "vcode", &levels, true).1, at(tr, j, "vinj", &levels, true).1);
        let o = &mut tr.l.o;
        let (t, code) = (o.apps(cs.heads[j], &is), o.apps(vc, &is));
        let inj = if is.is_empty() { vi } else {
            let vs = ["x", "y", "p"].map(|h| o.new_var(h, 0));
            let [x, y, p] = vs.map(|v| o.var(v));
            let (e, l) = (o.apps(vi, &[&is[..], &[x], &is[..], &[y, p]].concat()), nest(o, &is));
            let e = if computes { cs.refit(o, j, "same_refit", l, x, y, e) } else { let l = o.lam(cs.i.0, l); cs.refit(o, j, "ind_refit", l, x, y, e) };
            o.lams(&vs, e)
        };
        let result = o.call("Coded", &cs.tau, &[t]);
        let body = if computes { record(o, &coded_labels, &[code, inj]) } else { by_paths(o, &cs.tau, t, [code, inj]) };
        r.push(Slot { abbrev: computes, ..slot(items[j], name(items[j], "coded"), if computes { "def" } else { "opaque" }, bs, result, Body::Term(body)) });
    }
    r
}

/// The type of fold, from the encoding to the predicate j, or of unfold, the way back, with its shape; then the encoding with its shape.
fn fold_type(tr: &mut Tr, b: &Block, j: usize, fold: bool) -> (E, Sh, E, Sh) {
    let f = &b.fams[j];
    let (e, t) = (encoding(tr, b, j, &f.idx), tr.cx.mk(Const(f.c, b.ls)));
    let t = tr.cx.apps(t, &[&b.ps[..], &f.idx[..]].concat());
    let r = tr.cx.mk(if fold { Pi(e, t) } else { Pi(t, e) });
    let mut se = EL;
    for k in b.cons.iter().rev() { let d = flat_shape(tr, k.ty); se = tr.sh(Shape::Pi(Some(d), se)) }
    for _ in &b.fams { se = tr.sh(Shape::Pi(None, se)) }
    let mut s = tr.sh(if fold { Shape::Pi(Some(se), EL) } else { Shape::Pi(Some(EL), se) });
    for &y in f.idx.iter().rev() { let d = (tr.cx.tag(y) > 1).then_some(EL); s = tr.sh(Shape::Pi(d, s)) }
    (tr.cx.bind(Pi, &f.idx, r), s, e, se)
}
/// The variables and the shape of a case; each recursive field has a new variable for its hypothesis.
fn pattern(o: &mut Out, fs: &[Field]) -> (Vec<V>, String, Map<V, A>) {
    let (mut vs, mut shape, mut hyps) = (vec![], String::new(), Map::default());
    for f in fs {
        vs.push(f.v());
        if let Field::Rec { v, .. } = f { let h = o.new_var("ih", 0); vs.push(h); shape.push_str("rh"); hyps.insert(*v, o.var(h)); } else { shape.push('x') }
    }
    (vs, shape, hyps)
}
type At<'a> = &'a dyn Fn(&mut Tr, usize, &str, &str, bool) -> (Vec<Binder>, A);
/// The parts vcode and vinj of each data type: its code and the proof that this is injective, at all indices and by elim.
fn data_codes(tr: &mut Tr, b: &Block, cs: &Codes, fs: &[Vec<Field>], items: &[ItemId], levels: &str, at: At, computes: bool, r: &mut Vec<Slot>) {
    let m = items.len();
    let ks: Vec<Kept> = if computes { fs.iter().map(|f| kept(tr, f)).collect() } else { vec![] };
    let cons: Vec<A> = b.cons.iter().map(|k| data_ctor(tr, b, k)).collect();
    let ends: Vec<Vec<A>> = b.cons.iter().map(|k| index_terms(tr, b.fams[k.fam].x, &k.idx)).collect();
    let idx: Vec<Vec<(V, A)>> = b.fams.iter().map(|f| f.idx.iter().map(|&y| (tr.v(y, false), tr.local_ty(y, false))).collect()).collect();
    let vcodes: Vec<A> = (0..m).map(|j| at(tr, j, "vcode", levels, true).1).collect();
    let names: Vec<String> = items.iter().map(|&i| crate::base::item_name(i, "vcode")).collect();
    let binders: Vec<Vec<Binder>> = (0..m).map(|j| at(tr, j, "vcode", levels, true).0).collect();
    let o = &mut tr.l.o;
    let none = Map::default();
    let universe = o.global("V⁰", &cs.tau);
    // (is) (x : T is) → body if pi, else λ is x. body, over new variables.
    let over = |o: &mut Out, j: usize, pi: bool, body: &mut dyn FnMut(&mut Out, &[A], A) -> A| {
        let (ws, is, map) = copies(o, &idx[j].iter().map(|y| y.0).collect::<Vec<_>>());
        let x = o.new_var("x", 0);
        let xv = o.var(x);
        let mut t = body(o, &is, xv);
        if !pi { return o.lams(&[&ws[..], &[x]].concat(), t) }
        let u = o.apps(cs.heads[j], &is);
        t = o.mk(AN::Pi(x, u, t));
        for k in (0..ws.len()).rev() { let u = subst(o, idx[j][k].1, &map); t = o.mk(AN::Pi(ws[k], u, t)) }
        t
    };
    let number = |k: usize| b.cons[..k].iter().filter(|c| c.fam == b.cons[k].fam).count();
    let alone = |j: usize| b.cons.iter().filter(|c| c.fam == j).count() == 1;
    let motives: Vec<A> = (0..m).map(|j| over(o, j, false, &mut |_, _, _| universe)).collect();
    let cases: Vec<A> = (0..cons.len()).map(|k| {
        let (vs, shape, hyps) = pattern(o, &fs[k]);
        let own: Map<V, A> = fs[k].iter().map(|f| (f.v(), o.var(f.v()))).collect();
        let mut t = if computes { cs.kept_code(o, &fs[k], &ks[k], &own, &hyps) } else { cs.fields_code(o, &fs[k], &none, &hyps) };
        if !alone(b.cons[k].fam) { let n = o.nat(crate::big::Big::of(number(k) as u32)); t = o.call("ind_tag", &cs.tau, &[n, t]) }
        o.case(cons[k], &shape, &vs, t)
    }).collect();
    for j in 0..m {
        let (result, body) = (over(o, j, true, &mut |_, _, _| universe), over(o, j, false, &mut |o, _, x| o.elim(x, &motives, &cases)));
        r.push(Slot { abbrev: computes, ..slot(items[j], names[j].clone(), "def", binders[j].clone(), result, Body::Term(body)) });
    }
    let claim = |o: &mut Out, j: usize, is: &[A], x: A| over(o, j, true, &mut |o, js, y| cs.goal(o, j, vcodes[j], computes, (is, x), (js, y)));
    let motives: Vec<A> = (0..m).map(|j| over(o, j, false, &mut |o, is, x| claim(o, j, is, x))).collect();
    let cases: Vec<A> = (0..cons.len()).map(|k| {
        let j = b.cons[k].fam;
        let (vs, shape, hyps) = pattern(o, &fs[k]);
        let own: Vec<V> = fs[k].iter().map(|f| f.v()).collect();
        let xs: Vec<A> = own.iter().map(|&v| o.var(v)).collect();
        let x = o.apps(cons[k], &xs);
        let motive = over(o, j, false, &mut |o, js, y| cs.goal(o, j, vcodes[j], computes, (&ends[k], x), (js, y)));
        let ((ws, _, m1), p) = (copies(o, &own), o.new_var("p", 0));
        let px = o.var(p);
        let any = o.global("_", "");
        let q = if alone(j) { px } else if computes { o.call("same_untag", &cs.tau, &[any, any, any, px]) } else { o.call("ind_untag", &cs.tau, &[px]) };
        let (space, point) = if ends[k].is_empty() { (cs.heads[j], x) } else { let i = nest(o, &ends[k]); (cs.total(o, j), o.tuple(&[i, x])) };
        let end = |o: &mut Out, mi: &Map<V, A>| subst(o, point, mi);
        let m0: Map<V, A> = own.iter().copied().zip(xs.iter().copied()).collect();
        let from = |o: &mut Out, q: A| if computes { cs.same(o, &fs[k], &ks[k], (space, point, point), &m0, &m1, &hyps, q) } else { cs.paths(o, &fs[k], &none, &m1, &hyps, q, end) };
        let same = if fs[k].iter().filter(|f| !matches!(f, Field::Proof(..))).count() < 2 || alone(j) { from(o, q) } else {
            let w = o.new_var("p", 0);
            let wx = o.var(w);
            let t = from(o, wx);
            o.mk(AN::Let(w, any, q, t))
        };
        let same = o.lam(p, same);
        let mut inner = vec![o.case(cons[k], &"x".repeat(ws.len()), &ws, same)];
        if !alone(j) {
            let tt = o.global("tt", "");
            let t = if computes { o.call("same_apart", "", &[any, any, any, any, any, px, tt]) } else { o.call("ind_apart", "", &[px, tt]) };
            let t = o.lam(p, t);
            inner.push(o.case(any, "", &[], t));
        }
        let t = over(o, j, false, &mut |o, _, y| o.elim(y, &[motive], &inner));
        o.case(cons[k], &shape, &vs, t)
    }).collect();
    for j in 0..m {
        let (result, body) = (over(o, j, true, &mut |o, is, x| claim(o, j, is, x)), over(o, j, false, &mut |o, _, x| o.elim(x, &motives, &cases)));
        let s = slot(items[j], crate::base::item_name(items[j], "vinj"), if computes { "def" } else { "opaque" }, binders[j].clone(), result, Body::Term(body));
        r.push(if computes { Slot { abbrev: true, ..s } } else { Slot { unfolding: names.clone(), ..s } });
    }
}

// Constructors and recursors

/// Locals for fold and unfold of each family, from the level b.top on.
fn folds(tr: &mut Tr, b: &Block) -> Vec<[E; 2]> {
    (0..b.fams.len()).map(|j| [true, false].map(|fold| {
        let (t, s, ..) = fold_type(tr, b, j, fold);
        tr.cx.local(b.top + 2 * j as u32 + fold as u32, t, proof_tag(s))
    })).collect()
}
/// a with the constants fold and unfold for the locals that folds made.
fn close_folds(tr: &mut Tr, b: &Block, fs: &[[E; 2]], a: A) -> A {
    let (mut m, free) = (Map::default(), tr.l.o.variables(&[a]));
    for (j, f) in fs.iter().enumerate() {
        for (x, part) in [(f[0], "fold"), (f[1], "unfold")] {
            let v = tr.v(x, false);
            if !free.contains(&v) { continue }
            let (u, s) = tr.use_sig(b.fams[j].c, b.ls);
            let (g, t) = (tr.global(&u, part), tr.cx.const_type(b.fams[j].c, b.ls));
            m.insert(v, tr.telescope(g, t, &s, &s.takes, &b.ps, false).0);
        }
    }
    subst(&mut tr.l.o, a, &m)
}
/// The translation of e : r, as a proof or as data.
fn translate_as(tr: &mut Tr, e: E, r: E, res: Res) -> A {
    let Res::Proof(s) = res else { return tr.data_arg(e, r) };
    let was = std::mem::replace(&mut tr.l.in_proof, true);
    let t = tr.check(e, r, s);
    tr.l.in_proof = was;
    t
}
fn con_body(tr: &mut Tr, c: Name, ls: Ls, xs: &[E], r: E, res: Res) -> A {
    let Kind::Ctor { ind: t, params, .. } = decl(c).kind else { unreachable!() };
    let b = open_block(tr, t, ls, &xs[..params], xs.len() as u32 + 1);
    let k = b.cons.iter().position(|k| k.c == c).unwrap();
    let (con, fields) = (&b.cons[k], &xs[params..]);
    if b.class != Class::Pred {
        let vs: Vec<A> = fields.iter().map(|&x| tr.var(x, false)).collect();
        if b.class == Class::Data { let f = data_ctor(tr, &b, con); return tr.l.o.apps(f, &vs) }
        let e = record(&mut tr.l.o, &crate::names::fields(t), &vs);
        let Res::Proof(s) = res else { return e };
        let rec = tr.sh(Shape::Rec);
        if s == rec { return e }
        let u = tr.form_ty(rec, r);
        let e = tr.l.o.mk(AN::Ann(u, e));
        return tr.coerce(e, rec, r, s, r);
    }
    let fs = folds(tr, &b);
    let mut bound: Vec<E> = b.fams.iter().map(|f| f.x).collect();
    let top = b.top + 2 * fs.len() as u32;
    for (i, k) in b.cons.iter().enumerate() { bound.push(tr.cx.local(top + i as u32, k.ty, DATA)) }
    let args: Vec<E> = con.fields.iter().zip(&con.recs).map(|(&x, r)| match r {
        None => x,
        Some(r) => {
            let h = tr.cx.apps(x, &r.ys);
            let e = tr.cx.apps(fs[r.fam][1], &[&r.idx[..], &[h], &bound[..]].concat());
            tr.cx.bind(Lam, &r.ys, e)
        }
    }).collect();
    let e = tr.cx.apps(bound[b.fams.len() + k], &args);
    let e = tr.cx.subst(e, &con.fields, fields);
    let e = tr.cx.bind(Lam, &bound, e);
    let idx: Vec<E> = con.idx.iter().map(|&i| tr.cx.subst(i, &con.fields, fields)).collect();
    let e = tr.cx.apps(fs[con.fam][0], &[&idx[..], &[e]].concat());
    let a = translate_as(tr, e, r, res);
    close_folds(tr, &b, &fs, a)
}

/// Opens up to n written Π of t, with locals from the level top on and with the tags that tag gives.
fn open_tagged(tr: &mut Tr, mut t: E, n: usize, mut top: u32, tag: &mut dyn FnMut(&mut Tr, usize, E) -> u32) -> (Vec<E>, E) {
    let mut ys = vec![];
    while let (Pi(a, b), true) = (tr.cx.n(t), ys.len() < n) {
        let g = tag(tr, ys.len(), a);
        let y = local_at(tr, t, top, a, g);
        top = tr.cx.level(y) + 1;
        ys.push(y);
        t = tr.cx.inst(b, &[y]);
    }
    (ys, t)
}
fn rec_body(tr: &mut Tr, c: Name, ls: Ls, xs: &[E], r: E, res: Res) -> A {
    let Kind::Rec(d) = &decl(c).kind else { unreachable!() };
    let own = tr.cx.ls(ls);
    let ls = tr.cx.levels(&own[own.len() - decl(d.all[0]).levels.len()..]);
    let b = open_block(tr, d.all[0], ls, &xs[..d.params], xs.len() as u32 + 1);
    let (motives, minors) = (&xs[d.params..][..d.motives], &xs[d.params + d.motives..][..d.minors]);
    let (idx, major) = (&xs[d.params + d.motives + d.minors..d.major()], xs[d.major()]);
    let j = d.all.iter().position(|&t| t == d.ind).unwrap();
    match b.class {
        Class::Record | Class::PropRecord => {
            let fs: Vec<E> = (0..b.cons[0].fields.len()).map(|i| tr.cx.mk(Proj(d.ind, i as u32, major))).collect();
            let e = tr.cx.apps(minors[0], &fs);
            translate_as(tr, e, r, res)
        }
        Class::Data => {
            let proof = matches!(res, Res::Proof(_));
            let ms: Vec<A> = motives.iter().map(|&m| {
                let t = tr.cx.local_type(m);
                let (ys, _) = open_tagged(tr, t, usize::MAX, b.top, &mut |tr, _, a| tr.first_tag(a));
                let e = tr.cx.apps(m, &ys);
                let (e, vs) = (tr.ty(e), vars(tr, &ys));
                tr.l.o.lams(&vs, e)
            }).collect();
            let cases: Vec<A> = b.cons.iter().zip(minors).map(|(k, &m)| {
                let (u, s) = tr.use_sig(k.c, ls);
                let (n, t) = (k.fields.len(), tr.cx.local_type(m));
                let all = n + k.recs.iter().flatten().count();
                let (ys, end) = open_tagged(tr, t, all, b.top, &mut |tr, i, a| {
                    if i < n { if let PK::Proof(h) = s.params[d.params + i].kind { proof_tag(h) } else { DATA } } else if proof { proof_tag(flat_shape(tr, a)) } else { DATA }
                });
                let e = tr.cx.apps(m, &ys);
                let body = translate_as(tr, e, end, if proof { Res::Proof(EL) } else { Res::Data });
                let (mut vs, mut shape, mut h) = (vec![], String::new(), n);
                for i in 0..n {
                    vs.push(tr.v(ys[i], false));
                    if k.recs[i].is_some() { vs.push(tr.v(ys[h], false)); h += 1; shape.push_str("rh") } else { shape.push('x') }
                }
                let f = tr.name(u.item, "con");
                let f = tr.l.o.global(&f, "");
                tr.l.o.case(f, &shape, &vs, body)
            }).collect();
            let x = tr.var(major, false);
            tr.l.o.elim(x, &ms, &cases)
        }
        Class::Pred => {
            let fs = folds(tr, &b);
            let top = b.top + 2 * fs.len() as u32;
            let e = if matches!(res, Res::Proof(_)) { induction(tr, &b, &fs, top, motives, minors, j, idx, major) } else { into_data(tr, &b, &fs, top, motives[0], minors, idx, major, r) };
            let a = translate_as(tr, e, r, res);
            close_folds(tr, &b, &fs, a)
        }
    }
}
/// The name of the constructor c in patterns and where the type is known.
pub fn con_name(tr: &mut Tr, c: Name, ls: Ls) -> Option<A> {
    let u = tr.use_sig(c, ls).0;
    let n = match crate::base::row(u.item, "main") {
        Some(r) if r.open == "con" => r.antt.clone(),
        Some(r) => match &*r.antt { "Int-of_nat" => "ℤ.of_nat".into(), "Int-neg_succ" => "ℤ.neg_succ".into(), _ => return None },
        None => tr.name(u.item, "con"),
    };
    Some(tr.l.o.global(&n, ""))
}
/// The recursor c into data at its arguments xs, up to the major premise, as an elim. None if the type has indices or comes with others.
pub fn elim(tr: &mut Tr, c: Name, ls: Ls, xs: &[E]) -> Option<A> {
    let Kind::Rec(d) = &decl(c).kind else { return None };
    if d.all.len() != 1 || d.motives != 1 || d.indices != 0 || d.k || !level::no_zeros(&tr.cx, c, ls) || decl(c).levels.len() == decl(d.ind).levels.len() { return None }
    let own = tr.cx.ls(ls);
    let at = tr.cx.levels(&own[1..]);
    let (top, t) = (tr.cx.above(xs), tr.cx.const_type(d.ind, at));
    let ps = tr.cx.open_pis(t, top, d.params).0;
    let b = open_block(tr, d.ind, at, &ps, top + d.params as u32);
    if b.class != Class::Data { return None }
    let names: Vec<A> = b.cons.iter().map(|k| con_name(tr, k.c, at)).collect::<Option<_>>()?;
    let (mut t, mut doms) = (tr.cx.const_type(c, ls), vec![]);
    for i in 0..xs.len() { let Pi(a, r) = tr.cx.n(t) else { unreachable!() }; doms.push(tr.cx.inst_spelled(a, &xs[..i])); t = r }
    let (ys, sort) = open_tagged(tr, doms[d.params], 1, b.top, &mut |_, _, _| DATA);
    let e = tr.cx.beta(xs[d.params], &ys);
    let u = tr.cx.infer(e);
    let m = tr.ty(e);
    let (m, vs) = (tr.conv(m, u, sort, false), vars(tr, &ys));
    let m = tr.l.o.lams(&vs, m);
    let mut cases = vec![];
    for (j, k) in b.cons.iter().enumerate() {
        let (s, n) = (tr.use_sig(k.c, at).1, k.fields.len());
        let all = n + k.recs.iter().flatten().count();
        let (ys, end) = open_tagged(tr, doms[d.params + 1 + j], all, b.top, &mut |_, i, _| if i < n { if let PK::Proof(h) = s.params[d.params + i].kind { proof_tag(h) } else { DATA } } else { DATA });
        let e = tr.cx.beta(xs[d.params + 1 + j], &ys);
        let body = tr.data_arg(e, end);
        let (mut vs, mut shape, mut h) = (vec![], String::new(), n);
        for i in 0..n {
            vs.push(tr.v(ys[i], false));
            if k.recs[i].is_some() { vs.push(tr.v(ys[h], false)); h += 1; shape.push_str("rh") } else { shape.push('x') }
        }
        cases.push(tr.l.o.case(names[j], &shape, &vs, body));
    }
    let mut x = tr.data_arg(xs[d.major()], doms[d.major()]);
    if !tr.l.o.inferable(x) && !tr.l.o.is_optional(x) { let u = tr.ty(doms[d.major()]); x = tr.l.o.mk(AN::Ann(u, x)) }
    Some(tr.l.o.elim(x, &[m], &cases))
}
/// The recursor of a predicate T into Prop. It unfolds major at the predicate T idx ∧ ∀ h, motive idx h, and takes the second part.
fn induction(tr: &mut Tr, b: &Block, fs: &[[E; 2]], top: u32, motives: &[E], minors: &[E], j: usize, idx: &[E], major: E) -> E {
    let cx = &mut tr.cx;
    let and = named("And");
    let both = |cx: &mut Cx, j: usize, is: &[E], top: u32| {
        let t = cx.mk(Const(b.fams[j].c, b.ls));
        let t = cx.apps(t, &[&b.ps[..], is].concat());
        let h = cx.local(top, t, DATA);
        let m = cx.apps(motives[j], &[is, &[h]].concat());
        (t, h, cx.bind(Pi, &[h], m))
    };
    let cs: Vec<E> = (0..b.fams.len()).map(|j| { let (t, _, m) = both(cx, j, &b.fams[j].idx, top); let e = cx.call("And", &[], &[t, m]); cx.bind(Lam, &b.fams[j].idx, e) }).collect();
    let xs: Vec<E> = b.fams.iter().map(|f| f.x).collect();
    let steps: Vec<E> = b.cons.iter().zip(minors).map(|(k, &m)| {
        let t = cx.subst(k.ty, &xs, &cs);
        let (ys, _) = cx.open_pis(t, top, k.fields.len());
        let (mut args, mut hyps) = (vec![], vec![]);
        for (i, r) in k.recs.iter().enumerate() {
            let Some(r) = r else { args.push(k.fields[i]); continue };
            let x = cx.apps(k.fields[i], &r.ys);
            let (l, q) = (cx.mk(Proj(and, 0, x)), cx.mk(Proj(and, 1, x)));
            let q = cx.app(q, l);
            args.push(cx.bind(Lam, &r.ys, l));
            hyps.push(cx.bind(Lam, &r.ys, q));
        }
        let (t, h, all) = both(cx, k.fam, &k.idx, top + ys.len() as u32);
        let f = cx.mk(Const(k.c, b.ls));
        let (made, e) = (cx.apps(f, &[&b.ps[..], &args[..]].concat()), cx.apps(m, &[&args[..], &hyps[..]].concat()));
        let e = cx.bind(Lam, &[h], e);
        let e = cx.call("And.intro", &[], &[t, all, made, e]);
        let e = cx.subst(e, &k.fields, &ys);
        cx.bind(Lam, &ys, e)
    }).collect();
    let e = cx.apps(fs[j][1], &[idx, &[major], &cs[..], &steps[..]].concat());
    let e = cx.mk(Proj(and, 1, e));
    cx.app(e, major)
}
/// The recursor of a predicate into data: False.rec if there is no constructor, else the minor premise, cast to the given indices.
fn into_data(tr: &mut Tr, b: &Block, fs: &[[E; 2]], top: u32, motive: E, minors: &[E], idx: &[E], major: E, r: E) -> E {
    let (f, level) = (&b.fams[0], tr.cx.sort_of(r));
    let cx = &mut tr.cx;
    if b.cons.is_empty() {
        let no = cx.call("False", &[], &[]);
        let (c, m) = (cx.bind(Lam, &f.idx, no), cx.mk(Lam(no, r)));
        let e = cx.apps(fs[0][1], &[idx, &[major, c]].concat());
        return cx.call("False.rec", &[level], &[m, e]);
    }
    let k = &b.cons[0];
    if k.recs.iter().any(|r| r.is_some()) { fail!("large", "{}: a recursive predicate, into data", show(f.c)) }
    // Lean allows this recursor only if each field that is data is an index. The proofs come out of unfold one by one.
    let (data, proofs): (Vec<E>, Vec<E>) = k.fields.iter().partition(|&&x| cx.tag(x) == DATA);
    let place: Vec<usize> = data.iter().map(|x| k.idx.iter().position(|i| i == x).unwrap()).collect();
    let (own, given): (Vec<E>, Vec<E>) = place.iter().map(|&i| (f.idx[i], idx[i])).unzip();
    let others: Vec<E> = f.idx.iter().copied().filter(|y| !own.contains(y)).collect();
    if !others.is_empty() && own.iter().any(|&y| mentions(cx, cx.local_type(y), &others)) { fail!("large", "{}: the type of a field depends on an index that isn't a field", show(f.c)) }
    let mut got: Vec<E> = vec![];
    for (i, &h) in proofs.iter().enumerate() {
        let t = cx.local_type(h);
        let t = cx.bind(Pi, &proofs[..i], t);
        let (again, _) = cx.open_pis(t, top, i);
        let step = cx.bind(Lam, &again, h);
        let (c, step) = (cx.subst(t, &data, &own), cx.bind(Lam, &k.fields, step));
        let c = cx.bind(Lam, &f.idx, c);
        got.push(cx.apps(fs[0][1], &[idx, &[major, c, step], &got[..]].concat()));
    }
    let args: Vec<E> = k.fields.iter().map(|x| match data.iter().position(|y| y == x) { Some(i) => given[i], None => got[proofs.iter().position(|y| y == x).unwrap()] }).collect();
    let minor = cx.apps(minors[0], &args);
    if others.is_empty() { return minor }
    if k.idx.iter().any(|&i| !proofs.is_empty() && mentions(cx, i, &proofs)) { fail!("large", "{}: an index of the constructor depends on a proof", show(f.c)) }
    let [start, start_own] = [&given, &own].map(|ys| k.idx.iter().map(|&i| cx.subst(i, &data, ys)).collect::<Vec<E>>());
    // The indices as one type, by PSigma.
    let n = f.idx.len();
    let mut steps = vec![];
    let mut ty = cx.local_type(f.idx[n - 1]);
    for k in (0..n - 1).rev() {
        let a = cx.local_type(f.idx[k]);
        let ls = [cx.sort_of(a), cx.sort_of(ty)];
        let fam = cx.bind(Lam, &f.idx[k..k + 1], ty);
        ty = cx.call("PSigma", &ls, &[a, fam]);
        steps.push((ls, a, fam));
    }
    steps.reverse();
    let tuple = |cx: &mut Cx, is: &[E]| {
        let mut t = f.idx[n - 1];
        for k in (0..n - 1).rev() { let (ls, a, fam) = steps[k]; t = cx.call("PSigma.mk", &ls, &[a, fam, f.idx[k], t]) }
        cx.subst(t, &f.idx, is)
    };
    let (l, from, to) = (cx.sort_of(ty), tuple(cx, &start), tuple(cx, idx));
    let (a, z, made) = (tuple(cx, &start_own), tuple(cx, &f.idx), tuple(cx, &k.idx));
    let (c, refl) = (cx.call("Eq", &[l], &[ty, a, z]), cx.call("Eq.refl", &[l], &[ty, made]));
    let (c, refl) = (cx.bind(Lam, &f.idx, c), cx.bind(Lam, &k.fields, refl));
    let e = cx.apps(fs[0][1], &[idx, &[major, c, refl]].concat());
    let w = cx.local(top, ty, DATA);
    let (mut is, mut x) = (vec![], w);
    for k in 0..n { if k + 1 == n { is.push(x) } else { let s = named("PSigma"); is.push(cx.mk(Proj(s, 0, x))); x = cx.mk(Proj(s, 1, x)) } }
    let q = cx.call("Eq", &[l], &[ty, from, w]);
    let q = cx.local(top + 1, q, DATA);
    let head = cx.mk(Const(f.c, b.ls));
    let (t, t0) = (cx.apps(head, &[&b.ps[..], &is[..]].concat()), cx.apps(head, &[&b.ps[..], &start[..]].concat()));
    let h = cx.local(top + 2, t, DATA);
    let m = cx.apps(motive, &[&is[..], &[h]].concat());
    let m = cx.bind(Pi, &[h], m);
    let (m, at) = (cx.bind(Lam, &[w, q], m), cx.mk(Lam(t0, minor)));
    cx.call("Eq.rec", &[level, l], &[ty, from, m, at, to, e, major])
}
/// For a constructor or a recursor: the binders' locals, the result, the body and the names to unfold.
fn ctor_or_rec(tr: &mut Tr, item: ItemId, s: &Sig) -> (Vec<E>, A, A, Vec<String>) {
    let (c, ls) = tr.own(item);
    let t = tr.cx.const_type(c, ls);
    let (xs, r) = tr.open_sig(t, s);
    let result = if let Res::Proof(h) = s.res { tr.form_ty(h, r) } else { tr.ty(r) };
    let m = tr.cx.mark();
    let body = if let Kind::Ctor { .. } = decl(c).kind { con_body(tr, c, ls, &xs, r, s.res) } else { rec_body(tr, c, ls, &xs, r, s.res) };
    let mut line = vec![];
    if let Res::Proof(_) = s.res { let t = tr.cx.take(m); let needs = tr.items_of(t); line = tr.line(&needs) }
    (xs, result, body, line)
}
/// Sets in s which codes a type, a constructor or a recursor takes, and the form of its indices.
pub fn takes(tr: &mut Tr, item: ItemId, s: &mut Sig) {
    let was = tr.open.take();
    let r = attempt(|| {
        let c = level::item_const(item).0;
        match &decl(c).kind {
            Kind::Ind(_) => return type_takes(tr, item, s),
            Kind::Rec(d) if !matches!(s.res, Res::Proof(_)) => for i in d.major() - d.indices..d.major() { if let PK::Type { .. } = s.params[i].kind { plain_indices(s, i, i + 1, false) } },
            _ => {}
        }
        let (xs, result, body, _) = ctor_or_rec(tr, item, s);
        let mut terms: Vec<A> = xs.iter().map(|&x| tr.local_ty(x, false)).collect();
        terms.extend([result, body]);
        s.takes = tr.codes_in(&xs, &terms);
    });
    tr.open = was;
    if let Err(f) = r { std::panic::panic_any(f) }
}
/// The slots of a type (the first type of a block has those of all), of a constructor or of a recursor.
pub fn slots(tr: &mut Tr, item: ItemId) -> Vec<Slot> {
    if let Kind::Ind(_) = decl(level::item_const(item).0).kind { return type_slots(tr, item) }
    let s = tr.sig(item);
    let (xs, result, body, unfolding) = ctor_or_rec(tr, item, &s);
    let (bs, proof) = (tr.binders(&xs, &s, &s.takes, false), matches!(s.res, Res::Proof(_)));
    let name = tr.name(item, "main");
    vec![Slot { abbrev: !proof, unfolding, ..slot(item, name, if proof { "opaque" } else { "def" }, bs, result, Body::Term(body)) }]
}
