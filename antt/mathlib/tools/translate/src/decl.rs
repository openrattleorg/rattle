// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Translates an item (level.rs) into AnTT declarations (out.rs's slots), and tells what each needs unfolded.
//! A type-valued definition gives the type and its code, a predicate its code in Ω and a record. Inductive types are ind.rs's.
use crate::base;
use crate::env::*;
use crate::fail;
use crate::kernel::T;
pub use crate::kernel::open_by_mark;
use crate::level::{self, ItemId};
use crate::out::*;
use crate::sig::*;
use crate::term::{N::*, *};
use crate::tr::*;
use crate::util::*;
#[path = "sigs.rs"]
pub mod sigs;

#[derive(Default)]
pub struct Done {
    pub slots: Vec<Slot>,
    /// What must unfold in the signatures, and in the body outside proofs.
    pub sig_needs: Vec<ItemId>, pub data_needs: Vec<ItemId>,
    /// The part of sig_needs that comes from the statements of hoisted proofs.
    pub extra_needs: Vec<ItemId>,
    pub fail: Option<Fail>,
}

impl Tr {
    /// The item's constant and its levels.
    pub fn own(&mut self, item: ItemId) -> (Name, Ls) {
        let own = level::own_levels(&mut self.cx, item);
        (level::item_const(item).0, self.cx.levels(&own))
    }
    /// The item's own constant, as a use names it.
    pub fn own_global(&mut self, item: ItemId, part: &'static str) -> A {
        let (n, l) = (self.name(item, part), level::level_params(item).join(", "));
        self.l.o.global(&n, &l)
    }
    /// Opens the telescope of the type t, from level 1.
    pub fn open_sig(&mut self, mut t: E, sig: &Sig) -> (Vec<E>, E) {
        let mut xs = vec![];
        for p in &sig.params {
            let Pi(a, b) = self.cx.n(t) else { unreachable!() };
            let a = self.cx.inst(a, &xs);
            let tag = match p.kind { PK::Data => DATA, PK::Type { .. } => UNBUNDLED, PK::Proof(s) => proof_tag(s) };
            let x = self.cx.local(xs.len() as u32 + 1, a, tag);
            for code in [false, true] {
                if (code && tag != UNBUNDLED) || self.l.vars.contains_key(&(x, code)) { continue }
                let v = self.l.o.new_var(if code { &p.code } else { &p.name }, (xs.len() as u32 + 1) * 2 + code as u32);
                self.l.vars.insert((x, code), v);
            }
            xs.push(x);
            t = b;
        }
        let r = self.cx.inst(t, &xs);
        (xs, r)
    }
    /// The AnTT type of a local; for an unbundled type, of its carrier or of its code.
    pub fn local_ty(&mut self, x: E, code: bool) -> A {
        let (a, tag) = (self.cx.local_type(x), self.cx.tag(x));
        if tag == DATA { return self.ty(a) }
        if tag > 1 { return self.form_ty(tag - 2, a) }
        let (mut t, mut ys) = (a, vec![]);
        while let Pi(d, b) = self.cx.n(t) {
            let g = self.first_tag(d);
            let y = self.fresh(t, d, g, &[x, *ys.last().unwrap_or(&x)]);
            ys.push(y);
            t = self.cx.inst(b, &[y]);
        }
        let Sort(l) = self.cx.n(t) else { unreachable!() };
        let l = level::alevel(&mut self.cx, l);
        let mut r = if code {
            let (f, vs) = (self.var(x, false), ys.iter().map(|&y| self.var(y, false)).collect::<Vec<_>>());
            let f = self.l.o.apps(f, &vs);
            self.l.o.call("Coded", &l, &[f])
        } else { self.l.o.univ(&l) };
        for &y in ys.iter().rev() {
            let (u, v) = (self.local_ty(y, false), self.v(y, false));
            r = self.l.o.mk(AN::Pi(v, u, r));
        }
        r
    }
    /// The binders of a signature. takes: which codes it takes. coded: it is the code of a type.
    pub fn binders(&mut self, xs: &[E], sig: &Sig, takes: &[bool], coded: bool) -> Vec<Binder> {
        let mut r = vec![];
        for (i, p) in sig.params.iter().enumerate().take(xs.len()) {
            let mode = sig.mode(p, coded);
            r.push(Binder { mode, name: p.name.clone(), var: self.v(xs[i], false), ty: self.local_ty(xs[i], false) });
            if takes[i] { r.push(Binder { mode: Mode::Inst, name: p.code.clone(), var: self.v(xs[i], true), ty: self.local_ty(xs[i], true) }) }
        }
        r
    }
    /// For each x: does its code stand in the terms?
    pub fn codes_in(&mut self, xs: &[E], terms: &[A]) -> Vec<bool> {
        let free = self.l.o.variables(terms);
        xs.iter().map(|&x| self.cx.tag(x) == UNBUNDLED && free.contains(&self.v(x, true))).collect()
    }
    /// The head at the variables of its telescope.
    pub fn at_vars(&mut self, mut f: A, bs: &[Binder]) -> A {
        for b in bs { let x = self.l.o.var(b.var); f = self.l.o.named(f, b.mode, &b.name, x) }
        f
    }
    /// The definitions that a trace unfolds. Projection functions are left out, since their uses are translated as projections.
    pub fn items_of(&mut self, t: T) -> Vec<ItemId> {
        let mut r = vec![];
        self.l.dear |= self.cx.is_dear(t);
        for e in self.cx.needs(t).unfold {
            let Const(c, ls) = self.cx.n(e) else { unreachable!() };
            if decl(c).proj.is_some() { continue }
            let u = level::resolve(&mut self.cx, c, ls);
            if !r.contains(&u.item) { r.push(u.item) }
        }
        r
    }
    /// The names for an unfolding line.
    pub fn line(&mut self, items: &[ItemId]) -> Vec<String> {
        let mut r = vec![];
        for &i in items {
            if let Some(row) = base::row(i, "main") { if row.open == "unfoldable" { r.push(row.antt.clone()) } continue }
            if self.open.is_some_and(|o| o.contains(&i)) { continue }
            let part = if self.sig(i).res == Res::Pred { "code" } else { "main" };
            r.push(self.name(i, part));
        }
        r.sort();
        r
    }
    /// A proof r of p that stands in data, and whose check needs t. If t has a shut definition, the proof becomes a lemma with an unfolding line of its own.
    pub fn hoist(&mut self, r: A, a: E, p: E, s: Sh, t: T) -> A {
        let mut items = self.items_of(t);
        items.retain(|&i| !open_by_mark(level::item_const(i).0));
        let line = self.line(&items);
        if line.is_empty() { return r }
        if let Some(&h) = self.l.hoisted.get(&(r, p)) { return h }
        if self.l.types.1 { fail!("internal", "the type of a let can't have a lemma of its own") }
        let (mut xs, mut todo, mut seen) = (vec![], vec![a, p], Set::default());
        while let Some(e) = todo.pop() {
            if self.cx.level(e) == 0 || !seen.insert(e) { continue }
            if let LetLocal(..) = self.cx.n(e) { fail!("let", "a proof under a let can't become a lemma") }
            if let Local(_, t, _) = self.cx.n(e) { xs.push(e); todo.push(t) } else { self.cx.n(e).map(|x, _| { todo.push(x); x }); }
        }
        xs.sort_by_key(|&x| self.cx.level(x));
        let m = self.cx.mark();
        let result = self.form_ty(s, p);
        let tys: Vec<A> = xs.iter().map(|&x| self.local_ty(x, false)).collect();
        let codes = self.codes_in(&xs, &[&tys[..], &[result, r]].concat());
        let mut bs = vec![];
        for (i, &x) in xs.iter().enumerate() {
            for code in [false, true] {
                if code && !codes[i] { continue }
                let var = self.v(x, code);
                let hint = self.l.o.text(self.l.o.vars[var as usize].hint).to_string();
                let mut name = crate::names::names().param(&hint);
                while bs.iter().any(|b: &Binder| b.name == name) { name = crate::names::names().param(&format!("{name}'")) }
                bs.push(Binder { mode: Mode::Explicit, name, var, ty: if code { self.local_ty(x, true) } else { tys[i] } });
            }
        }
        let extra = self.cx.take(m);
        self.l.sig_extra.push(extra);
        let h = if self.open.is_none() { self.l.o.mk(AN::Ann(result, r)) } else {
            let item = self.l.item;
            let name = base::item_name(item, &format!("aux{}", self.l.aux.len() + 1));
            let levels = level::level_params(item);
            let f = self.l.o.global(&name, &levels.join(", "));
            let h = self.at_vars(f, &bs);
            self.l.aux.push(Slot { name, lean: String::new(), kind: "aux", levels, binders: bs, result, body: Body::Term(r), abbrev: false, unfolding: line, mutual: 0 });
            h
        };
        self.l.hoisted.insert((r, p), h);
        h
    }
    fn value_at(&mut self, c: Name, ls: Ls, xs: &[E]) -> E {
        let Some(v) = self.cx.const_value(c, ls) else { fail!("axiom", "{}", show(c)) };
        self.cx.beta(v, xs)
    }
    /// The body as terms: the main one, and the code of a type.
    fn body(&mut self, c: Name, ls: Ls, xs: &[E], r: E, res: Res) -> (A, Option<A>) {
        let b = self.value_at(c, ls, xs);
        match res {
            Res::Proof(s) => { (self.l.in_proof, self.l.split.whole) = (true, Some(b)); let t = self.check_repaired(b, r, s); let t = self.wrap(t); self.l.in_proof = false; (t, None) }
            Res::Former => (self.ty(b), Some(self.code(b))),
            _ => { self.l.in_body = !self.cx.names_large(b); let t = self.data_arg(b, r); self.l.in_body = false; (t, None) }
        }
    }
    /// The type at the end of a signature.
    pub fn result(&mut self, r: E, res: Res) -> A {
        match (res, self.cx.n(r)) {
            (Res::Proof(s), _) => self.form_ty(s, r),
            (Res::Former, Sort(l)) => { let l = level::alevel(&mut self.cx, l); self.l.o.univ(&l) }
            _ => self.ty(r),
        }
    }
    /// Which codes the translation mentions: in the main part, and in the code of a type.
    pub fn body_takes(&mut self, item: ItemId, sig: &Sig) -> (Vec<bool>, Vec<bool>) {
        let was = self.open.take();
        self.l.item = item;
        let r = attempt(|| {
            let (c, ls) = self.own(item);
            let t = self.cx.const_type(c, ls);
            let (xs, r) = self.open_sig(t, sig);
            let mut terms: Vec<A> = xs.iter().map(|&x| self.local_ty(x, false)).collect();
            terms.push(self.result(r, sig.res));
            let (b, code) = self.body(c, ls, &xs, r, sig.res);
            terms.push(b);
            let main = self.codes_in(&xs, &terms);
            terms.extend(code);
            (main, self.codes_in(&xs, &terms))
        });
        self.open = was;
        r.unwrap_or_else(|f| std::panic::panic_any(f))
    }
    /// The slots of an item. proofs: theorems' bodies too.
    pub fn translate(&mut self, item: ItemId, proofs: bool) -> Done {
        self.l = State::default();
        self.l.item = item;
        self.cx.begin(200_000_000);
        self.cx.k.minimize = true;
        let mut done = Done::default();
        if base::is_base(item) {
            if sigs::on() { if let Err(f) = attempt(|| self.held(item, &mut done)) { done.fail = Some(f) } }
            return done;
        }
        if let Err(f) = attempt(|| self.slots(item, proofs, &mut done)) { done.fail = Some(f) }
        for t in std::mem::take(&mut self.l.sig_extra) { let r = self.items_of(t); done.extra_needs.extend(&r); done.sig_needs.extend(r) }
        let aux = std::mem::take(&mut self.l.aux);
        done.slots.splice(0..0, aux);
        done
    }
    fn slots(&mut self, item: ItemId, proofs: bool, done: &mut Done) {
        let (c, ls) = self.own(item);
        let d = decl(c);
        if matches!(d.kind, Kind::Ind(_) | Kind::Ctor { .. } | Kind::Rec(_)) {
            let m = self.cx.mark();
            done.slots = crate::ind::slots(self, item);
            let t = self.cx.take(m);
            done.sig_needs = self.items_of(t);
            return;
        }
        let sig = self.sig(item);
        if d.proj.is_some() && sig.res != Res::Pred { return }
        let t = self.cx.const_type(c, ls);
        let (xs, r) = self.open_sig(t, &sig);
        let m = self.cx.mark();
        let mut binders = self.binders(&xs, &sig, &sig.takes, false);
        let result = self.result(r, sig.res);
        let plain = (binders.clone(), result);
        for b in &mut binders { b.ty = self.state_types(b.ty, Some(&[])) }
        let result = self.state_types(result, Some(&[]));
        let t = self.cx.take(m);
        done.sig_needs = self.items_of(t);
        let (proof, levels) = (matches!(sig.res, Res::Proof(_)), level::level_params(item));
        let part = if sig.res == Res::Pred { "code" } else { "main" };
        let abbrev = !proof && self.open.is_some_and(|o| o.contains(&item));
        let slot = |name: String, kind, binders, result, body, abbrev, unfolding| Slot { name, lean: level::show_item(item), kind, levels: levels.clone(), binders, result, body, abbrev, unfolding, mutual: 0 };
        let name = self.name(item, part);
        done.slots.push(slot(name.clone(), if proof { "thm" } else { "def" }, binders.clone(), result, Body::Hole, false, vec![]));
        if sig.res == Res::Pred && sig.form {
            let f = self.own_global(item, "code");
            let f = self.at_vars(f, &binders);
            let (e, v, u) = (self.l.o.call("El", "", &[f]), self.l.o.new_var("out", 0), self.l.o.univ("0"));
            let n = self.name(item, "form");
            done.slots.push(slot(n, "data", binders.clone(), u, Body::Record(vec![("out".into(), v, e)]), false, vec![]));
        }
        if sig.res == Res::Former {
            let f = self.own_global(item, "main");
            let f = self.at_vars(f, &binders);
            let Sort(l) = self.cx.n(r) else { unreachable!() };
            let l = level::alevel(&mut self.cx, l);
            let (result, bs, n) = (self.l.o.call("Coded", &l, &[f]), self.binders(&xs, &sig, &sig.coded_takes, true), self.name(item, "coded"));
            done.slots.push(slot(n, "def", bs, result, Body::Hole, false, vec![]));
        }
        if proof && !proofs { return }
        let m = self.cx.mark();
        let (mut b, mut code) = self.body(c, ls, &xs, r, sig.res);
        let t = self.cx.take(m);
        let mut needs = self.items_of(t);
        if proof {
            self.l.in_proof = true;
            if !crate::sig::shown(c) && self.line(&needs).is_empty() {
                let mut rs: Vec<A> = plain.0.iter().map(|b| b.ty).chain([plain.1, b]).collect();
                self.state_all(&mut rs, Some(&[]));
                let s = &mut done.slots[0];
                (b, s.result) = (rs.pop().unwrap(), rs.pop().unwrap());
                for (x, t) in s.binders.iter_mut().zip(rs) { x.ty = t }
            } else { b = self.state_types(b, None) }
            self.l.in_proof = false;
            let t = self.cx.take(m);
            for i in self.items_of(t) { if !needs.contains(&i) { needs.push(i) } }
        }
        if !proof { b = self.state_types(b, Some(&needs)); code = code.map(|x| self.state_types(x, Some(&needs))); self.cx.drop_to(m) }
        let line = if abbrev { vec![] } else { self.line(&needs) };
        if !proof { done.data_needs = needs }
        if let Some(code) = code {
            let s = done.slots.last_mut().unwrap();
            (s.body, s.abbrev, s.unfolding) = (Body::Term(code), true, if abbrev { line.clone() } else { vec![name] });
        }
        let s = &mut done.slots[0];
        (s.body, s.abbrev, s.unfolding) = (Body::Term(b), abbrev, line);
    }
}
