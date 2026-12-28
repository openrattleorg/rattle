// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The last step: writes out.rs's slots as AnTT text, and each as a line of JSON for the drafts.
//! In a large term, a part that would print several times is bound by a let where that saves text, right under the binder of its innermost variable.
use crate::out::*;
use crate::util::*;
use std::fmt::Write;
use std::rc::Rc;

pub struct Opts<'a> {
    /// The names for Unfold(k, e). With none, e prints alone.
    unfold: &'a dyn Fn(u32) -> Vec<String>,
}
impl<'a> Opts<'a> {
    pub fn new(unfold: &'a dyn Fn(u32) -> Vec<String>) -> Self { Opts { unfold } }
}
/// A body, or a part of a signature, of at most so many characters is printed with nothing shared.
const BODY_TREE: u32 = 300;
const SIG_TREE: u32 = 3000;
/// The least size of a shared term, and of one whose let must state its type.
const SHARE: u32 = 12;
const SHARE_TYPED: u32 = 60;
/// What a let costs, in characters.
const COST: f64 = 14.0;
/// A text longer than this is a failure.
const LIMIT: f64 = 3e8;
#[derive(Default)]
pub struct Emitted {
    name: String, lean: String, kind: &'static str,
    /// A definition's clause is in body, and a theorem's in term.
    pub sig: String, body: String, pub term: String,
    /// The globals that sig and body mention, and those that term mentions: sorted, and without the slot's own names.
    uses: Vec<String>, term_uses: Vec<String>,
    /// All names that a data type or a mutual block declares.
    names: Vec<String>,
}

/// antt infers the term's type.
const INFER: u8 = 1;
/// antt infers the term's type, or a let can state it.
const TYPED: u8 = 2;
/// The term has a _ or the slot's own name in it, so it prints where it stands.
const PINNED: u8 = 4;
/// fv is the set of free variables, and size an estimate of the characters with nothing shared.
#[derive(Clone, Copy)]
struct Info { fv: u32, size: u32, flags: u8 }
/// A number with this bit set isn't a key. Its other bits are the node of a term without parts.
const ATOM: u32 = 1 << 31;
/// A node at one place: under `home`, the key of the binder where a let for it would stand. Key 0 is the root, above the term that is printed.
#[derive(Clone, Copy)]
struct Key {
    node: A, home: u32,
    /// Its parts are kids[kids..kids + n].
    kids: u32, n: u32,
    /// How often the text mentions it, and how often it is written out.
    wanted: f64, written: f64,
    may_bind: bool, bound: bool,
    /// An optional type must be written.
    typed: bool,
    /// The key of the type that its let states, or 0.
    states: u32,
}
type Prec = u16;
const TOP: Prec = 0; const ARROW: Prec = 1; const TIMES: Prec = 14; const APP: Prec = 9000; const ARG: Prec = 9001;
/// A line breaks at the first gap after so many bytes.
const WIDTH: usize = 110;

struct Printer<'a> {
    o: &'a Out, opts: &'a Opts<'a>,
    info: Map<A, Info>,
    /// A set of variables is an index into cells: a shared list, the greatest variable first. 0 is the empty set.
    cells: Vec<(V, u32)>, celltab: Map<(V, u32), u32>, unions: Map<(u32, u32), u32>,
    unfolds: Map<u32, Rc<Vec<String>>>,
    /// The globals in the slot's terms, and those that its Unfolds name. No binder may hide them.
    globals: Set<&'a str>, unfolded: Set<String>,
    /// The keys of the term that is printed. post has them with parts first, and lets has the bound ones by their homes.
    keys: Vec<Key>, kids: Vec<u32>, post: Vec<u32>, memo: Map<(A, u32), u32>, lets: Map<u32, Vec<u32>>, letname: Map<u32, Rc<str>>,
    /// The level and the key of each variable's binder, and of the innermost Unfold, out of which no let moves.
    env: Map<V, (u32, u32)>, level: u32, wall: (u32, u32),
    /// An entry of homes holds only in the scope whose stamp it has.
    stamp: u32, stamps: u32, homes: Vec<(u32, u32, u32)>,
    share: bool,
    /// The names in scope: of each variable, how often each is taken, how many come from each stem, and the stem for each hint.
    name: Map<V, Rc<str>>, live: Map<Rc<str>, u32>, count: Map<Rc<str>, u32>, stems: Map<Sym, Rc<str>>, trail: Vec<(Rc<str>, Rc<str>)>,
    uses: Set<String>,
    /// The data types being declared, which are written without levels in their own declaration.
    inside: Set<&'a str>,
    /// The text, and where its last line starts.
    s: String, line: usize,
    indent: usize, own: &'a str,
    /// hidden: the variables that are bound again in their own scope. leaned: the variables of the types stated for terms whose type antt can't infer.
    hidden: Set<V>, leaned: Vec<u32>,
}

impl<'a> Printer<'a> {
    fn new(o: &'a Out, opts: &'a Opts<'a>) -> Self {
        Printer { o, opts, info: Map::default(), cells: vec![(0, 0)], celltab: Map::default(), unions: Map::default(), unfolds: Map::default(), globals: Set::default(), unfolded: Set::default(),
            keys: vec![], kids: vec![], post: vec![], memo: Map::default(), lets: Map::default(), letname: Map::default(),
            env: Map::default(), level: 0, wall: (0, 0), stamp: 0, stamps: 0, homes: vec![], share: false,
            name: Map::default(), live: Map::default(), count: Map::default(), stems: Map::default(), trail: vec![], uses: Set::default(), inside: Set::default(), s: String::new(), line: 0, indent: 4, own: "", hidden: Set::default(), leaned: vec![] }
    }
    fn list(&self, l: List) -> &'a [u32] { &self.o.lists[l as usize] }
    fn text(&self, s: Sym) -> &'a str { self.o.text(s) }

    fn cell(&mut self, v: V, rest: u32) -> u32 {
        let n = self.cells.len() as u32;
        let c = *self.celltab.entry((v, rest)).or_insert(n);
        if c == n { self.cells.push((v, rest)) }
        c
    }
    fn union(&mut self, a: u32, b: u32) -> u32 {
        if a == b || b == 0 { return a }
        if a == 0 { return b }
        let key = (a.min(b), a.max(b));
        if let Some(&r) = self.unions.get(&key) { return r }
        let ((v, x), (w, y)) = (self.cells[a as usize], self.cells[b as usize]);
        let r = if v == w { let r = self.union(x, y); self.cell(v, r) } else if v > w { let r = self.union(x, b); self.cell(v, r) } else { let r = self.union(a, y); self.cell(w, r) };
        self.unions.insert(key, r);
        r
    }
    fn has(&self, mut s: u32, v: V) -> bool {
        while s != 0 { let (w, r) = self.cells[s as usize]; if w <= v { return w == v } s = r }
        false
    }
    fn remove(&mut self, s: u32, v: V) -> u32 {
        if !self.has(s, v) { return s }
        let (w, r) = self.cells[s as usize];
        if w == v { return r }
        let r = self.remove(r, v);
        self.cell(w, r)
    }
    fn typed(&self, t: A) -> bool { !matches!(self.o.n(t), AN::Global(g, _) if self.text(g) == "_") }
    fn unfold_names(&mut self, k: u32) -> Rc<Vec<String>> {
        if let Some(r) = self.unfolds.get(&k) { return r.clone() }
        let r = Rc::new(if k == OPTIONAL { vec![] } else { (self.opts.unfold)(k) });
        for x in r.iter() { self.unfolded.insert(x.clone()); }
        self.unfolds.insert(k, r.clone());
        r
    }
    fn marked(&self, a: A) -> Option<(A, A)> {
        match self.o.n(a) { AN::Unfold(INLINE, e) => Some((NONE, e)), AN::Ann(t, e) => if let AN::Unfold(STATED, e) = self.o.n(e) { Some((t, e)) } else { None }, _ => None }
    }
    fn info(&mut self, a: A) -> Info {
        if let Some(&i) = self.info.get(&a) { return i }
        if let Some((t, e)) = self.marked(a) {
            let i = self.info(e);
            if t != NONE { self.info(t); }
            self.info.insert(a, i);
            return i;
        }
        let (mut fv, mut size, mut pin) = (0u32, 0u32, 0u8);
        macro_rules! kid { ($x:expr, $more:expr) => {{ let i = self.info($x); fv = self.union(fv, i.fv); size = size.saturating_add(i.size).saturating_add($more); pin |= i.flags & PINNED; i.flags }}; }
        macro_rules! under { ($v:expr, $x:expr, $more:expr) => {{ let i = self.info($x); let f = self.remove(i.fv, $v); fv = self.union(fv, f); size = size.saturating_add(i.size).saturating_add($more); pin |= i.flags & PINNED; i.flags }}; }
        let both = INFER | TYPED;
        let flags = match self.o.n(a) {
            AN::Var(v) => { fv = self.cell(v, 0); size = 2; both }
            AN::Global(g, l) => {
                let (g, l) = (self.text(g), self.text(l));
                self.globals.insert(g);
                size = (g.len() + if l.is_empty() { 0 } else { l.len() + 3 }) as u32;
                if g == "_" || g == self.own { pin = PINNED }
                if g == "_" || l.is_empty() && crate::names::is_ctor(g) { 0 } else { both }
            }
            AN::App(f, x) => { let i = kid!(f, 2); kid!(x, 0); if i & INFER != 0 { both } else { 0 } }
            AN::Named(f, _, l, x) => { let i = kid!(f, 6 + self.text(l).len() as u32); kid!(x, 0); if i & INFER != 0 { both } else { 0 } }
            AN::Lam(v, b) => { under!(v, b, 6); 0 }
            AN::TLam(v, t, b) => { kid!(t, 8); under!(v, b, 2) & both }
            AN::Pi(v, t, b) | AN::Sigma(v, t, b) => { let i = kid!(t, 8); let j = under!(v, b, 0); if i & j & INFER != 0 { both } else { 0 } }
            AN::Let(v, t, e, b) => { if self.typed(t) { kid!(t, 3); } kid!(e, 12); under!(v, b, 0) & both }
            AN::Ann(t, e) if self.o.is_optional(a) => { let i = self.info(t); (fv, pin) = (i.fv, i.flags & PINNED); kid!(e, 0); TYPED }
            AN::Ann(t, e) => { kid!(t, 16); kid!(e, 0); both }
            AN::Proj(x, l) => { kid!(x, 2 + self.text(l).len() as u32); both }
            AN::Record(ls, xs) => { for (&l, &x) in self.list(ls).iter().zip(self.list(xs)) { kid!(x, 5 + self.text(l).len() as u32); } size = size.saturating_add(10); 0 }
            AN::Tuple(xs) => { for &x in self.list(xs) { kid!(x, 2); } 0 }
            AN::Univ(l) => { size = 5 + self.text(l).len() as u32; both }
            AN::Nat(_) | AN::Dim(_) => { size = 2; 0 }
            AN::Coe(v, l) => { let l = self.list(l); kid!(l[0], 10); kid!(l[1], 0); under!(v, l[2], 0); kid!(l[3], 0); both }
            AN::Unfold(k, e) => { let i = kid!(e, 0); if self.unfold_names(k).is_empty() { i & !PINNED } else { size = size.saturating_add(20); 0 } }
            AN::Elim(x, ms, cs) => { kid!(x, 16); for &m in self.list(ms) { kid!(m, 2); } for &c in self.list(cs) { kid!(c, 3); } both }
            AN::Case(c, _, b) => { let i = self.info(c); size = i.size; kid!(b, 2); 0 }
        };
        let i = Info { fv, size, flags: flags | pin };
        self.info.insert(a, i);
        i
    }

    /// The level and the key of the innermost binder of a variable in the set s.
    fn home(&mut self, s: u32) -> (u32, u32) {
        if s == 0 { return (0, 0) }
        let h = self.homes[s as usize];
        if h.0 == self.stamp { return (h.1, h.2) }
        let (v, rest) = self.cells[s as usize];
        let e = self.env.get(&v).copied().unwrap_or((0, 0));
        let r = if e.0 == self.level { e } else { let r = self.home(rest); if r.0 > e.0 { r } else { e } };
        self.homes[s as usize] = (self.stamp, r.0, r.1);
        r
    }
    /// Are the variables of the set s bound at this level or above?
    fn in_scope(&self, mut s: u32, level: u32) -> bool {
        while s != 0 {
            let (v, rest) = self.cells[s as usize];
            if !self.env.get(&v).map_or(self.name.contains_key(&v), |e| e.0 <= level) { return false }
            s = rest;
        }
        true
    }
    fn meets(&self, mut s: u32, vs: &Set<V>) -> bool {
        while s != 0 { let (v, rest) = self.cells[s as usize]; if vs.contains(&v) { return true } s = rest }
        false
    }
    fn atom(&self, a: A) -> bool { matches!(self.o.n(a), AN::Var(_) | AN::Global(..) | AN::Univ(_) | AN::Nat(_) | AN::Dim(_)) }
    fn under<T>(&mut self, v: V, k: u32, f: impl FnOnce(&mut Self) -> T) -> T {
        self.level += 1; self.stamps += 1;
        // A variable that its scope doesn't name gets no name, so no stated type may name it.
        let named = match self.keys[k as usize].node { NONE => true, a => match self.o.n(a) {
            AN::Lam(_, b) | AN::Pi(_, _, b) | AN::Sigma(_, _, b) | AN::TLam(_, _, b) => self.uses_var(b, v),
            AN::Coe(_, l) => self.uses_var(self.list(l)[2], v),
            _ => true,
        } };
        let (old, stamp) = (self.env.insert(v, (if named { self.level } else { u32::MAX }, k)), self.stamp);
        if old.is_some() || self.name.contains_key(&v) { self.hidden.insert(v); }
        self.stamp = self.stamps;
        let r = f(self);
        match old { Some(e) => { self.env.insert(v, e); } None => { self.env.remove(&v); } }
        self.level -= 1; self.stamp = stamp;
        r
    }
    fn walled<T>(&mut self, k: u32, f: impl FnOnce(&mut Self) -> T) -> T {
        self.level += 1;
        let old = std::mem::replace(&mut self.wall, (self.level, k));
        let r = f(self);
        self.wall = old; self.level -= 1;
        r
    }
    fn new_key(&mut self, node: A, home: u32, may_bind: bool) -> u32 {
        if self.keys.len() > 200_000_000 { crate::fail!("too-large", "the term has too many parts to print") }
        self.keys.push(Key { node, home, kids: 0, n: 0, wanted: 0.0, written: 0.0, may_bind, bound: false, typed: false, states: 0 });
        self.keys.len() as u32 - 1
    }
    fn close(&mut self, k: u32, kids: &[u32]) -> u32 {
        let key = &mut self.keys[k as usize];
        key.kids = self.kids.len() as u32; key.n = kids.len() as u32;
        self.kids.extend_from_slice(kids);
        self.post.push(k);
        k
    }
    /// May a let bind f, the head of an application?
    fn may_bind_head(&self, f: A) -> bool {
        let f = self.marked(f).map_or(f, |m| m.1);
        let mut h = f;
        if matches!(self.o.n(f), AN::App(..)) { return false }
        while let AN::App(g, x) | AN::Named(g, _, _, x) = self.o.n(h) { if matches!(self.o.n(self.marked(x).map_or(x, |m| m.1)), AN::Lam(..) | AN::TLam(..)) { return false } h = g }
        !matches!(self.o.n(h), AN::Global(g, _) if self.text(g) == "◌≡◌")
    }
    /// The key of a, here. inline: it must print in place. lams: so many λs at its head belong to a case's pattern.
    fn visit(&mut self, a: A, inline: bool, lams: usize) -> u32 {
        let (mark, a) = self.marked(a).map_or((None, a), |(t, e)| (Some(t), e));
        let n = self.o.n(a);
        if let AN::Unfold(k, e) = n { if self.unfolds[&k].is_empty() { return self.visit(e, inline, lams) } }
        if self.atom(a) { return a | ATOM }
        let i = self.info[&a];
        let (mut home, mut states, mut never) = (0, None, false);
        if self.share {
            states = mark;
            if states == Some(NONE) { (states, never) = (None, true) }
            let h = self.home(i.fv);
            home = if h.0 > self.wall.0 { h.1 } else { self.wall.1 };
            if !inline {
                if let Some(&k) = self.memo.get(&(a, home)) { return k }
                states = states.filter(|t| self.info[t].flags & PINNED == 0 && self.in_scope(self.info[t].fv, h.0.max(self.wall.0)));
                // If antt can't infer the term's type, the stated type must mean the same at each use, so none of its variables may be bound again.
                if let (Some(t), 0) = (states, i.flags & TYPED) { let fv = self.info[&t].fv; if self.meets(fv, &self.hidden) { states = None } else { self.leaned.push(fv) } }
            }
        }
        let may_bind = self.share && !inline && !never && (i.flags & TYPED != 0 || states.is_some()) && i.flags & PINNED == 0 && i.size >= if i.flags & INFER != 0 { SHARE } else { SHARE_TYPED };
        let k = self.new_key(a, home, may_bind);
        if self.share && !inline { self.memo.insert((a, home), k); }
        if let (Some(t), true) = (states, may_bind) { self.keys[k as usize].states = self.visit(t, false, 0) }
        match n {
            AN::App(f, x) => { let f = self.visit(f, !self.may_bind_head(f), 0); let x = self.visit(x, false, 0); self.close(k, &[f, x]) }
            AN::Named(..) => {
                let (mut h, mut xs) = (a, vec![]);
                while let AN::App(f, x) | AN::Named(f, _, _, x) = self.o.n(h) { xs.push(x); h = f }
                let mut ks = vec![self.visit(h, true, 0)];
                for &x in xs.iter().rev() { ks.push(self.visit(x, false, 0)) }
                self.close(k, &ks)
            }
            AN::Lam(v, b) => {
                let b = self.under(v, k, |p| p.visit(b, lams > 1, lams.saturating_sub(1)));
                self.close(k, &[b])
            }
            AN::Pi(v, t, b) | AN::Sigma(v, t, b) | AN::TLam(v, t, b) => { let t = self.visit(t, false, 0); let b = self.under(v, k, |p| p.visit(b, false, 0)); self.close(k, &[t, b]) }
            AN::Let(v, t, e, b) => {
                let t = if self.typed(t) { Some(self.visit(t, false, 0)) } else { None };
                let e = self.visit(e, false, 0);
                let b = self.under(v, k, |p| p.visit(b, false, 0));
                match t { Some(t) => self.close(k, &[e, b, t]), None => self.close(k, &[e, b]) }
            }
            AN::Ann(t, e) => { let t = self.visit(t, false, 0); let e = self.visit(e, false, 0); self.close(k, &[t, e]) }
            AN::Proj(x, _) => { let x = self.visit(x, false, 0); self.close(k, &[x]) }
            AN::Record(_, xs) | AN::Tuple(xs) => { let ks: Vec<u32> = self.list(xs).iter().map(|&x| self.visit(x, false, 0)).collect(); self.close(k, &ks) }
            AN::Coe(v, l) => {
                let l = self.list(l);
                let (r, s) = (self.visit(l[0], false, 0), self.visit(l[1], false, 0));
                let t = self.under(v, k, |p| p.visit(l[2], false, 0));
                let x = self.visit(l[3], false, 0);
                self.close(k, &[r, s, t, x])
            }
            AN::Unfold(_, e) => { let e = self.walled(k, |p| p.visit(e, false, 0)); self.close(k, &[e]) }
            AN::Elim(x, ms, cs) => {
                let mut ks = vec![self.visit(x, false, 0)];
                for &m in self.list(ms) { ks.push(self.visit(m, false, 0)) }
                for &c in self.list(cs) { ks.push(self.visit(c, true, 0)) }
                self.close(k, &ks)
            }
            AN::Case(_, sh, b) => { let n = self.text(sh).len(); let b = self.visit(b, n > 0, n); self.close(k, &[b]) }
            _ => unreachable!(),
        }
    }
    fn kids_of(&self, k: u32) -> std::ops::Range<usize> { let k = &self.keys[k as usize]; k.kids as usize..(k.kids + k.n) as usize }
    fn kid(&self, k: u32, i: usize) -> u32 { self.kids[self.keys[k as usize].kids as usize + i] }
    /// Decides what is bound, parents before children.
    fn decide(&mut self) {
        let mut total = 0.0;
        self.keys[0].wanted = 1.0;
        for j in (0..self.post.len()).rev() {
            let k = self.post[j];
            let key = self.keys[k as usize];
            let mut written = key.wanted;
            let (mut bound, mut typed) = (false, key.typed);
            if key.may_bind && key.wanted > 0.0 {
                let h = self.keys[key.home as usize].written;
                let (m, size) = (key.wanted / h, self.info[&key.node].size as f64);
                if m > 1.5 && (m - 1.0) * size > COST + 4.0 * m { bound = true; typed = true; written = h }
            }
            let kk = &mut self.keys[k as usize];
            kk.written = written; kk.bound = bound; kk.typed = typed;
            total += written * (4 + 4 * key.n) as f64;
            if bound && key.states != 0 && key.states & ATOM == 0 { self.keys[key.states as usize].wanted += written }
            let n = if k == 0 || key.node == NONE { None } else { Some(self.o.n(key.node)) };
            for (i, x) in self.kids_of(k).enumerate() {
                let x = self.kids[x];
                if x & ATOM != 0 { continue }
                match n {
                    Some(AN::Ann(..)) if i == 0 && !typed && self.o.is_optional(key.node) => continue,
                    Some(AN::Let(..)) if i == 1 && typed => self.keys[x as usize].typed = true,
                    Some(AN::Proj(..) | AN::Elim(..)) if i == 0 => self.keys[x as usize].typed = true,
                    _ => {}
                }
                self.keys[x as usize].wanted += written;
            }
        }
        if total > LIMIT { crate::fail!("too-large", "the text would have about {total:.0} characters") }
        for &k in &self.post { let key = &self.keys[k as usize]; if key.bound { self.lets.entry(key.home).or_default().push(k) } }
    }

    fn free(&self, s: &str) -> bool { !self.live.contains_key(s) && !self.globals.contains(s) && !self.unfolded.contains(s) }
    fn take(&mut self, stem: Rc<str>, s: Rc<str>) -> Rc<str> {
        *self.live.entry(s.clone()).or_insert(0) += 1;
        *self.count.entry(stem.clone()).or_insert(0) += 1;
        self.trail.push((stem, s.clone()));
        s
    }
    fn fresh(&mut self, stem: Rc<str>, numbered: bool) -> Rc<str> {
        if !numbered && self.free(&stem) { return self.take(stem.clone(), stem) }
        let mut n = self.count.get(&stem).copied().unwrap_or(0) + numbered as u32;
        let sep = if stem.ends_with(|c: char| c.is_ascii_digit()) { "_" } else { "" };
        loop {
            let s = format!("{stem}{sep}{}", n.max(1));
            if self.free(&s) && !crate::names::is_global(&s) { return self.take(stem, s.into()) }
            n += 1;
        }
    }
    fn fresh_var(&mut self, v: V) -> Rc<str> {
        let h = self.o.vars[v as usize].hint;
        let stem = match self.stems.get(&h) { Some(b) => b.clone(), None => { let b: Rc<str> = crate::names::names().param(self.text(h)).into(); self.stems.insert(h, b.clone()); b } };
        self.fresh(stem, false)
    }
    fn release(&mut self, mark: usize) {
        while self.trail.len() > mark {
            let (b, s) = self.trail.pop().unwrap();
            *self.count.get_mut(&b).unwrap() -= 1;
            let c = self.live.get_mut(&s).unwrap(); *c -= 1;
            if *c == 0 { self.live.remove(&s); }
        }
    }
    fn set(&mut self, v: V, s: Rc<str>) -> (V, Option<Rc<str>>) { (v, self.name.insert(v, s)) }
    fn unset(&mut self, old: Vec<(V, Option<Rc<str>>)>) { for (v, s) in old.into_iter().rev() { match s { Some(s) => { self.name.insert(v, s); } None => { self.name.remove(&v); } } } }
    /// The name of a signature's binder. Named arguments mention it, so it can't change.
    fn fixed(&mut self, s: &str) -> Rc<str> {
        if self.globals.contains(s) || self.unfolded.contains(s) { crate::fail!("name-clash", "the binder {s} hides a global") }
        let s: Rc<str> = s.into();
        self.take(s.clone(), s)
    }

    fn put(&mut self, s: &str) { self.s.push_str(s) }
    fn newline(&mut self) { while self.s.ends_with(' ') { self.s.pop(); } self.s.push('\n'); self.line = self.s.len(); for _ in 0..self.indent { self.s.push(' ') } }
    fn gap(&mut self) { if self.s.len() - self.line > WIDTH { self.newline() } else { self.s.push(' ') } }
    fn paren(&mut self, on: bool, f: impl FnOnce(&mut Self)) { if on { self.s.push('(') } f(self); if on { self.s.push(')') } }
    fn global(&mut self, g: Sym) { let g = self.text(g); let n = if g.starts_with("ℤ.") { "ℤ" } else { g }; if !self.uses.contains(n) { self.uses.insert(n.into()); } self.put(g) }
    fn node(&self, k: u32) -> AN { if k & ATOM != 0 { self.o.n(k & !ATOM) } else { self.o.n(self.keys[k as usize].node) } }
    fn bound(&self, k: u32) -> bool { k & ATOM == 0 && self.keys[k as usize].bound }
    fn in_place(&self, k: u32) -> bool { k & ATOM == 0 && !self.keys[k as usize].bound }
    fn has_lets(&self, k: u32) -> bool { self.lets.contains_key(&k) }
    fn uses_var(&self, b: A, v: V) -> bool { self.has(self.info[&b].fv, v) }

    /// Prints a, sharing its parts if it is larger than `tree`.
    fn root(&mut self, a: A, prec: Prec, tree: u32) {
        let size = self.info(a).size;
        self.share = size > tree;
        self.homes.resize(self.cells.len(), (u32::MAX, 0, 0));
        loop {
            self.keys.clear(); self.kids.clear(); self.post.clear(); self.memo.clear(); self.lets.clear(); self.letname.clear(); self.leaned.clear();
            self.stamps += 1; self.stamp = self.stamps; self.level = 0; self.wall = (0, 0);
            let k = self.new_key(a, 0, false);
            let x = self.visit(a, false, 0);
            self.close(k, &[x]);
            if !self.leaned.iter().any(|&s| self.meets(s, &self.hidden)) { break }
        }
        self.decide();
        self.term(0, prec)
    }
    /// A chain of keys. Each has a binder's type and the next key, and the last has the result r and the proof b.
    fn visit_both(&mut self, bs: &[(V, A)], r: A, b: A) -> u32 {
        let k = self.new_key(NONE, 0, false);
        let Some((&(v, t), rest)) = bs.split_first() else { let (r, b) = (self.visit(r, false, 0), self.visit(b, false, 0)); return self.close(k, &[r, b]) };
        let t = self.visit(t, false, 0);
        let x = self.under(v, k, |p| p.visit_both(rest, r, b));
        self.close(k, &[t, x])
    }
    /// Prints a theorem so that its statement and proof begin with the same binders and lets, which antt's kernel then reads and types once.
    fn both(&mut self, s: &Slot, b: A, own: &[String], e: &mut Emitted) {
        let from = s.binders.iter().rposition(|b| b.mode != Mode::Explicit).map_or(0, |k| k + 1);
        let (mut bs, mut r, mut b): (Vec<(V, A)>, A, A) = (s.binders[from..].iter().map(|x| (x.var, x.ty)).collect(), s.result, b);
        while let (AN::Pi(v, t, u), AN::Lam(w, c)) = (self.o.n(r), self.o.n(b)) { if v != w { break } bs.push((v, t)); (r, b) = (u, c) }
        let head = Slot { binders: s.binders[..from].to_vec(), ..s.clone() };
        self.sig_head(&head);
        self.share = true;
        self.homes.resize(self.cells.len(), (u32::MAX, 0, 0));
        let first = loop {
            self.keys.clear(); self.kids.clear(); self.post.clear(); self.memo.clear(); self.lets.clear(); self.letname.clear(); self.leaned.clear();
            self.stamps += 1; self.stamp = self.stamps; self.level = 0; self.wall = (0, 0);
            let k = self.new_key(NONE, 0, false);
            let x = self.visit_both(&bs, r, b);
            self.close(k, &[x]);
            if !self.leaned.iter().any(|&s| self.meets(s, &self.hidden)) { break x }
        };
        self.decide();
        let mut chain = vec![first];
        for _ in &bs { chain.push(self.kid(*chain.last().unwrap(), 1)) }
        let (mut stated, mut todo): (Set<u32>, Vec<u32>) = (Set::default(), chain.iter().map(|&k| self.kid(k, 0)).collect());
        while let Some(k) = todo.pop() {
            if k & ATOM != 0 || !stated.insert(k) { continue }
            let key = self.keys[k as usize];
            let skip = (!key.typed && self.o.is_optional(key.node)) as usize;
            todo.extend(self.kids_of(k).skip(skip).map(|i| self.kids[i]));
            if key.bound && key.states != 0 { todo.push(key.states) }
        }
        // The lets that only the proof needs come after all binders.
        let (homes, mut late): (Vec<u32>, Vec<u32>) = ([0].into_iter().chain(chain[..bs.len()].iter().copied()).collect(), vec![]);
        for h in &homes { if let Some(l) = self.lets.get_mut(h) { late.extend(l.iter().filter(|k| !stated.contains(k))); l.retain(|k| stated.contains(k)); if l.is_empty() { self.lets.remove(h); } } }
        let names: Vec<Rc<str>> = bs.iter().map(|x| if x.0 == 0 { "_".into() } else { self.fresh_var(x.0) }).collect();
        for proof in [false, true] {
            let (mark, mut old) = (self.trail.len(), vec![]);
            if proof { self.indent = 2; self.put(&lhs_of(&head)); self.put(" = ") }
            self.put_lets(0);
            for (k, x) in bs.iter().enumerate() {
                if proof { self.put("λ "); self.put(&names[k]); self.put(".") } else { self.put("("); self.put(&names[k]); self.put(" : "); self.term(self.kid(chain[k], 0), TOP); self.put(") →") }
                self.gap();
                old.push(self.set(x.0, names[k].clone()));
                self.put_lets(chain[k]);
            }
            let last = chain[bs.len()];
            if proof && !late.is_empty() { self.lets.insert(last, std::mem::take(&mut late)); self.put_lets(last) }
            self.term(self.kid(last, proof as usize), TOP);
            self.unset(old); self.release(mark);
            if proof { e.term = self.take_text(); e.term_uses = self.take_uses(own) } else { e.sig = self.take_text(); e.uses = self.take_uses(own) }
        }
    }
    /// The lets of a scope. Their names stay until the caller releases them.
    fn put_lets(&mut self, k: u32) {
        let Some(n) = self.lets.get(&k).map(|l| l.len()) else { return };
        let stem: Rc<str> = "s".into();
        for i in 0..n {
            let l = self.lets[&k][i];
            if self.s.len() - self.line > self.indent && !self.s.ends_with('(') { self.newline() }
            let s = self.fresh(stem.clone(), true);
            self.put("let "); self.put(&s);
            if let AN::Ann(..) = self.node(l) { self.put(" : "); self.term(self.kid(l, 0), TOP); self.put(" = "); self.term(self.kid(l, 1), TOP) } else {
                let t = self.keys[l as usize].states;
                if t != 0 { self.put(" : "); self.term(t, TOP) }
                self.put(" = "); self.put_node(l, TOP)
            }
            self.put(" in");
            self.letname.insert(l, s);
        }
        self.newline();
    }
    /// The body of a binder k, behind the lets that stand there.
    fn body(&mut self, k: u32, b: u32, prec: Prec) {
        if !self.has_lets(k) { return self.term(b, prec) }
        let mark = self.trail.len();
        self.paren(prec > TOP, |p| { p.put_lets(k); p.term(b, TOP) });
        self.release(mark)
    }
    fn term(&mut self, k: u32, prec: Prec) {
        if k & ATOM != 0 { return self.put_atom(k & !ATOM, prec) }
        if self.bound(k) { let s = self.letname[&k].clone(); return self.put(&s) }
        self.put_node(k, prec)
    }
    fn put_atom(&mut self, a: A, prec: Prec) {
        match self.o.n(a) {
            AN::Var(v) => { let Some(s) = self.name.get(&v).cloned() else { crate::fail!("unbound", "the variable {} is not bound", self.text(self.o.vars[v as usize].hint)) }; self.put(&s) }
            AN::Global(g, l) => { let l = self.text(l); if l.is_empty() || self.inside.contains(self.text(g)) { self.global(g) } else { self.paren(prec > APP, |p| { p.global(g); p.put(" {"); p.put(l); p.put("}") }) } }
            AN::Univ(l) => { let l = self.text(l); self.paren(prec > APP, |p| { p.put("Type "); p.paren(l.contains(' '), |p| p.put(l)) }) }
            AN::Nat(n) => self.put(&self.o.nats[n as usize].to_string()),
            AN::Dim(d) => self.put(if d == 0 { "0" } else { "1" }),
            _ => unreachable!(),
        }
    }
    /// Prints n λs from k on: `pattern` writes their names, and the lets and the body follow.
    fn lams(&mut self, mut k: u32, n: usize, pattern: impl FnOnce(&mut Self, &[Rc<str>])) {
        let (mark, mut ks, mut names) = (self.trail.len(), vec![], vec![]);
        for _ in 0..n {
            let AN::Lam(v, b) = self.node(k) else { crate::fail!("print", "a case has fewer λs than its shape has letters") };
            let s: Rc<str> = if self.uses_var(b, v) { self.fresh_var(v) } else { "_".into() };
            names.push(s.clone()); ks.push((k, v, s));
            k = self.kid(k, 0);
        }
        pattern(self, &names);
        let mut old = vec![];
        for (j, v, s) in ks { old.push(self.set(v, s)); self.put_lets(j) }
        self.term(k, TOP);
        self.unset(old); self.release(mark)
    }
    /// How many λs stand side by side from k on.
    fn lam_run(&self, k: u32) -> usize {
        let (mut n, mut j) = (1, self.kid(k, 0));
        while self.in_place(j) && matches!(self.node(j), AN::Lam(..)) { n += 1; j = self.kid(j, 0) }
        n
    }
    fn brackets(m: Mode) -> (&'static str, &'static str) { match m { Mode::Explicit => ("(", ")"), Mode::Implicit => ("{", "}"), Mode::Inst => ("⦃", "⦄") } }
    fn put_node(&mut self, k: u32, prec: Prec) {
        let key = self.keys[k as usize];
        if k == 0 { let x = self.kid(k, 0); return self.body(k, x, prec) }
        match self.o.n(key.node) {
            AN::App(..) => {
                let (mut h, mut xs) = (k, vec![]);
                loop {
                    xs.push(self.kid(h, 1));
                    h = self.kid(h, 0);
                    if !self.in_place(h) || !matches!(self.node(h), AN::App(..)) { break }
                }
                xs.reverse();
                self.paren(prec > APP, |p| { p.head(h); for &x in &xs { p.gap(); p.term(x, ARG) } })
            }
            AN::TLam(..) => self.paren(prec > TOP, |p| {
                let (mark, mut old, mut j) = (p.trail.len(), vec![], k);
                p.put("λ");
                loop {
                    let AN::TLam(v, _, b) = p.node(j) else { unreachable!() };
                    let s = if p.uses_var(b, v) { p.fresh_var(v) } else { "_".into() };
                    p.put(" ("); p.put(&s); p.put(" : "); p.term(p.kid(j, 0), TOP); p.put(")");
                    old.push(p.set(v, s));
                    let x = p.kid(j, 1);
                    if p.has_lets(j) || !p.in_place(x) || !matches!(p.node(x), AN::TLam(..)) { break }
                    j = x;
                }
                let x = p.kid(j, 1);
                if !p.has_lets(j) && p.in_place(x) && matches!(p.node(x), AN::Lam(..)) { p.lams(x, p.lam_run(x), |p, xs| { for x in xs { p.put(" "); p.put(x) } p.put(". ") }) }
                else { p.put(". "); p.body(j, x, TOP) }
                p.unset(old); p.release(mark)
            }),
            AN::Named(..) => {
                let (mut h, mut ms) = (key.node, vec![]);
                loop { match self.o.n(h) { AN::App(f, _) => { ms.push(None); h = f } AN::Named(f, m, l, _) => { ms.push(Some((m, l))); h = f } _ => break } }
                if matches!(self.o.n(h), AN::Global(g, _) if plain(self.text(g))) { ms.fill(None) }
                self.paren(prec > APP, |p| {
                    p.head(p.kid(k, 0));
                    for (i, m) in ms.iter().rev().enumerate() {
                        let x = p.kid(k, i + 1);
                        p.gap();
                        match *m { None => p.term(x, ARG), Some((m, l)) => { let (a, b) = Self::brackets(m); p.put(a); p.put(p.text(l)); p.put(" = "); p.term(x, TOP); p.put(b) } }
                    }
                })
            }
            AN::Lam(..) => self.paren(prec > TOP, |p| p.lams(k, p.lam_run(k), |p, xs| { p.put("λ"); for x in xs { p.put(" "); p.put(x) } p.put(". ") })),
            AN::Pi(v, _, b) => self.paren(prec > ARROW, |p| p.binder(k, v, b, " →", TIMES, TOP)),
            AN::Sigma(v, _, b) => self.paren(prec > TIMES, |p| p.binder(k, v, b, " ×", APP, APP)),
            AN::Let(v, t, ..) => self.paren(prec > TOP, |p| {
                let mark = p.trail.len();
                let s = p.fresh_var(v);
                if p.share && p.s.len() - p.line > p.indent && !p.s.ends_with('(') { p.newline() }
                p.put("let "); p.put(&s);
                if p.typed(t) { p.put(" : "); p.term(p.kid(k, 2), TOP) }
                p.put(" = "); p.term(p.kid(k, 0), TOP); p.put(" in"); p.gap();
                let old = vec![p.set(v, s)];
                p.body(k, p.kid(k, 1), TOP);
                p.unset(old); p.release(mark)
            }),
            AN::Ann(..) if !key.typed && self.o.is_optional(key.node) => self.term(self.kid(k, 1), prec),
            AN::Ann(..) => self.paren(prec > TOP, |p| {
                let mark = p.trail.len();
                let s = p.fresh("a".into(), false);
                p.put("let "); p.put(&s); p.put(" : "); p.term(p.kid(k, 0), TOP); p.put(" = "); p.term(p.kid(k, 1), TOP); p.put(" in "); p.put(&s);
                p.release(mark)
            }),
            AN::Proj(_, l) => {
                let x = self.kid(k, 0);
                let bare = self.bound(x) || matches!(self.node(x), AN::Var(_) | AN::Proj(..));
                self.paren(!bare, |p| p.term(x, TOP));
                self.put("."); self.put(self.text(l))
            }
            AN::Record(ls, _) => self.paren(prec > APP, |p| {
                p.put("record {");
                for (i, &l) in p.list(ls).iter().enumerate() { if i > 0 { p.put(";") } p.gap(); p.put(p.text(l)); p.put(" = "); p.term(p.kid(k, i), TOP) }
                p.put(if key.n == 0 { "}" } else { " }" })
            }),
            AN::Tuple(_) => { self.put("("); for i in 0..key.n as usize { if i > 0 { self.put(","); self.gap() } self.term(self.kid(k, i), TOP) } self.put(")") }
            AN::Coe(v, l) => self.paren(prec > APP, |p| {
                p.put("coe "); p.term(p.kid(k, 0), ARG); p.put(" "); p.term(p.kid(k, 1), ARG); p.put(" (");
                let mark = p.trail.len();
                let s = if p.uses_var(p.list(l)[2], v) { p.fresh_var(v) } else { "_".into() };
                p.put(&s); p.put(". ");
                let old = vec![p.set(v, s)];
                p.body(k, p.kid(k, 2), TOP);
                p.unset(old); p.release(mark);
                p.put(")"); p.gap(); p.term(p.kid(k, 3), ARG)
            }),
            AN::Unfold(u, _) => self.paren(prec > TOP, |p| {
                p.put("unfold");
                for x in p.unfolds[&u].clone().iter() { p.gap(); p.put(x); p.uses.insert(x.clone()); }
                p.put(" in"); p.gap();
                p.body(k, p.kid(k, 0), TOP)
            }),
            AN::Elim(_, ms, _) => self.paren(prec > TOP, |p| {
                let m = p.list(ms).len();
                p.put("elim "); p.term(p.kid(k, 0), ARG); p.put(" as");
                for i in 1..=m { p.gap(); p.term(p.kid(k, i), ARG) }
                p.gap(); p.put("[");
                for i in m + 1..key.n as usize { p.gap(); if i > m + 1 { p.put("| ") } p.term(p.kid(k, i), TOP) }
                p.put(" ]")
            }),
            AN::Case(c, sh, _) => {
                let (sh, AN::Global(c, _)) = (self.text(sh), self.o.n(c)) else { crate::fail!("print", "a case has no constructor") };
                let b = self.kid(k, 0);
                self.lams(b, sh.len(), |p, xs| {
                    p.global(c);
                    let sh = sh.as_bytes();
                    for (i, x) in xs.iter().enumerate() {
                        if sh[i] == b'h' { continue }
                        p.put(" ");
                        match xs.get(i + 1) { Some(h) if sh[i + 1] == b'h' && &**h != "_" => { p.put("("); p.put(x); p.put(" → "); p.put(h); p.put(")") } _ => p.put(x) }
                    }
                    p.put(" ↦ ")
                })
            }
            _ => unreachable!(),
        }
    }
    fn head(&mut self, h: u32) {
        if self.in_place(h) && matches!(self.node(h), AN::Lam(..) | AN::Tuple(_) | AN::Record(..)) { crate::fail!("print", "antt can't infer the type of an application's head") }
        self.term(h, if matches!(self.node(h), AN::Coe(..)) { ARG } else { APP })
    }
    fn binder(&mut self, k: u32, v: V, b: A, op: &str, left: Prec, right: Prec) {
        if !self.uses_var(b, v) { self.term(self.kid(k, 0), left + 1); self.put(op); self.gap(); return self.body(k, self.kid(k, 1), right) }
        let mark = self.trail.len();
        let s = self.fresh_var(v);
        self.put("("); self.put(&s); self.put(" : "); self.term(self.kid(k, 0), TOP); self.put(")"); self.put(op); self.gap();
        let old = vec![self.set(v, s)];
        self.body(k, self.kid(k, 1), right);
        self.unset(old); self.release(mark)
    }

    /// Binders side by side. Those of one mode and type share their brackets. Their names stay until the caller releases them.
    fn binders(&mut self, bs: &[Binder]) {
        let mut i = 0;
        while i < bs.len() {
            let (b, mut j) = (&bs[i], i + 1);
            let fv = self.info(b.ty).fv;
            while j < bs.len() && bs[j].mode == b.mode && bs[j].ty == b.ty && !bs[i..j].iter().any(|x| self.has(fv, x.var)) { j += 1 }
            let (l, r) = Self::brackets(b.mode);
            if i > 0 { self.gap() }
            self.put(l);
            let names: Vec<Rc<str>> = bs[i..j].iter().map(|x| self.fixed(&x.name)).collect();
            self.put(&names.join(" ")); self.put(" : "); self.root(b.ty, TOP, SIG_TREE); self.put(r);
            for (x, s) in bs[i..j].iter().zip(names) { self.name.insert(x.var, s); }
            i = j;
        }
    }
    /// A constructor's type, which may have no let.
    fn ctor_type(&mut self, mut t: A) {
        let (mark, mut old) = (self.trail.len(), vec![]);
        while let AN::Pi(v, a, b) = self.o.n(t) {
            t = b;
            if !self.uses_var(b, v) { self.root(a, TIMES + 1, u32::MAX); self.put(" →"); self.gap(); continue }
            let s = self.fresh_var(v);
            self.put("("); self.put(&s); self.put(" : "); self.root(a, TOP, u32::MAX); self.put(") →"); self.gap();
            old.push(self.set(v, s));
        }
        self.root(t, TOP, u32::MAX);
        self.unset(old); self.release(mark)
    }
    fn take_text(&mut self) -> String { self.line = 0; std::mem::take(&mut self.s) }
    fn take_uses(&mut self, own: &[String]) -> Vec<String> {
        let mut v: Vec<String> = self.uses.drain().filter(|x| x != "_" && !own.contains(x)).collect();
        v.sort();
        v
    }
    /// Finds the info of the slot's terms, and the globals in them.
    fn survey(&mut self, s: &'a Slot) {
        self.own = &s.name;
        for b in &s.binders { self.info(b.ty); }
        self.info(s.result);
        match &s.body {
            Body::Term(t) => { self.info(*t); }
            Body::Record(fs) => for f in fs { self.info(f.2); },
            Body::Data { ctors, .. } => { self.inside.insert(&s.name); for c in ctors { self.info(c.1); self.globals.insert(&c.0); } }
            Body::Hole => {}
        }
        self.globals.insert(&s.name);
        for u in &s.unfolding { self.globals.insert(u); }
    }
    /// A theorem's signature up to the end of its binders.
    fn sig_head(&mut self, s: &Slot) {
        for l in &s.levels { let l: Rc<str> = l.as_str().into(); self.take(l.clone(), l); }
        self.indent = 4;
        self.put(marks_of(s)); self.put("pub "); self.put(&s.name);
        if !s.levels.is_empty() { self.put(" {"); self.put(&s.levels.join(" ")); self.put("}") }
        self.put(" : ");
        if !s.binders.is_empty() { self.binders(&s.binders); self.put(" →"); self.gap() }
    }
    /// The signature, or the whole of a data type or record, at this indentation. marks: with abbrev or unfoldable in front.
    fn sig(&mut self, s: &Slot, pad: usize, marks: bool) {
        let levels = &s.levels;
        for l in levels { let l: Rc<str> = l.as_str().into(); self.take(l.clone(), l); }
        let head = if levels.is_empty() { s.name.clone() } else { format!("{} {{{}}}", s.name, levels.join(" ")) };
        self.indent = pad + 4;
        let params = match &s.body { Body::Record(_) => Some(("record", s.binders.len())), Body::Data { params, .. } => Some(("data", *params)), _ => None };
        let rest = match params {
            Some((w, n)) => { self.put("pub "); self.put(w); self.put(" "); self.put(&head); if n > 0 { self.put(" "); self.binders(&s.binders[..n]) } &s.binders[n..] }
            None => {
                if marks { self.put(marks_of(s)) }
                self.put("pub "); self.put(&head);
                &s.binders[..]
            }
        };
        self.put(" : ");
        let mark = self.trail.len();
        if !rest.is_empty() { self.binders(rest); self.put(" →"); self.gap() }
        self.root(s.result, TOP, SIG_TREE);
        if params.is_none() { return }
        self.release(mark);
        self.put(" where");
        match &s.body {
            Body::Record(fs) => for (l, v, t) in fs {
                self.indent = pad + 2; self.newline(); self.indent = pad + 6;
                self.put("pub "); self.put(l);
                let x = if self.free(l) && !l.starts_with(|c: char| c.is_ascii_digit()) { let l: Rc<str> = l.as_str().into(); self.take(l.clone(), l) } else { let x = self.fresh_var(*v); self.put(" as "); self.put(&x); x };
                self.put(" : "); self.root(*t, TOP, SIG_TREE);
                self.name.insert(*v, x);
            },
            Body::Data { ctors, .. } => for (c, t) in ctors {
                self.indent = pad + 2; self.newline(); self.indent = pad + 6;
                self.put(c); self.put(" : "); self.ctor_type(*t);
            },
            _ => {}
        }
    }
    fn clause(&mut self, lhs: &str, t: A) {
        self.indent = 2;
        self.put(lhs); self.put(" = ");
        self.root(t, TOP, BODY_TREE)
    }
}
fn marks_of(s: &Slot) -> &'static str {
    if s.abbrev { if s.unfolding.is_empty() { "abbrev " } else { "unfoldable abbrev " } } else if matches!(s.kind, "thm" | "aux" | "opaque") { "" } else { "unfoldable " }
}
fn lhs_of(s: &Slot) -> String {
    let mut o = s.name.clone();
    for b in &s.binders { match b.mode { Mode::Explicit => write!(o, " {}", b.name), Mode::Implicit => write!(o, " {{{}}}", b.name), Mode::Inst => write!(o, " ⦃{}⦄", b.name) }.unwrap() }
    o
}
fn declared(s: &Slot) -> Vec<String> {
    let mut v = vec![s.name.clone()];
    if let Body::Data { ctors, .. } = &s.body { v.extend(ctors.iter().map(|c| c.0.clone())) }
    v
}

/// The theorems whose arguments are all written as explicit.
pub static PLAIN: std::sync::OnceLock<Set<String>> = std::sync::OnceLock::new();
fn plain(name: &str) -> bool { PLAIN.get().is_some_and(|p| p.contains(name)) }
pub fn emit(o: &Out, s: &Slot, opts: &Opts) -> Emitted {
    let explicit = plain(&s.name).then(|| { let mut s = s.clone(); for b in &mut s.binders { b.mode = Mode::Explicit } s });
    let s = explicit.as_ref().unwrap_or(s);
    let mut p = Printer::new(o, opts);
    p.survey(s);
    if let (Body::Term(b), true) = (&s.body, s.abbrev && s.unfolding.is_empty() && matches!(s.kind, "thm" | "aux")) {
        if p.info(*b).size > BODY_TREE / 2 {
            let mut e = Emitted { name: s.name.clone(), lean: s.lean.clone(), kind: "thm", ..Default::default() };
            p.both(s, *b, &declared(s), &mut e);
            return e;
        }
    }
    p.sig(s, 0, true);
    let mut e = Emitted { name: s.name.clone(), lean: s.lean.clone(), kind: s.kind, sig: p.take_text(), ..Default::default() };
    let own = declared(s);
    match &s.body {
        Body::Record(_) | Body::Data { .. } => { e.kind = "data"; if own.len() > 1 { e.names = own.clone() } }
        Body::Hole => {}
        Body::Term(t) => {
            let thm = matches!(s.kind, "thm" | "aux");
            if thm { e.kind = "thm"; e.uses = p.take_uses(&own) }
            if !s.unfolding.is_empty() { p.put("unfolding"); p.indent = 4; for u in &s.unfolding { p.gap(); p.put(u); p.uses.insert(u.clone()); } p.indent = 0; p.newline() }
            p.clause(&lhs_of(s), *t);
            if thm { e.term = p.take_text(); e.term_uses = p.take_uses(&own); return e }
            e.body = p.take_text();
        }
    }
    e.uses = p.take_uses(&own);
    e
}
/// A mutual block of types, as one slot of kind "text".
pub fn emit_mutual(o: &Out, ss: &[&Slot], opts: &Opts) -> Emitted {
    let own: Vec<String> = ss.iter().flat_map(|s| declared(s)).collect();
    let (mut text, mut uses) = (String::from("mutual"), vec![]);
    for s in ss {
        let mut p = Printer::new(o, opts);
        for x in ss { p.survey(x) }
        p.indent = 2; p.newline();
        p.sig(s, 2, false);
        text.push_str(&p.take_text());
        uses.extend(p.take_uses(&own));
    }
    uses.sort(); uses.dedup();
    Emitted { name: ss[0].name.clone(), lean: ss[0].lean.clone(), kind: "text", sig: text, uses, names: own, ..Default::default() }
}

fn quote(s: &str, o: &mut String) {
    o.push('"');
    for c in s.chars() {
        match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"), c if (c as u32) < 32 => write!(o, "\\u{:04x}", c as u32).unwrap(), c => o.push(c) }
    }
    o.push('"')
}
/// The slot's line of JSON. module_of gives the module of a global. Those of Prim need no import, so they are left out.
pub fn json(e: &Emitted, module_of: &dyn Fn(&str) -> String) -> String {
    let mut o = String::with_capacity(e.sig.len() + e.body.len() + e.term.len() + 300);
    for (k, v) in [("{\"name\":", &*e.name), (",\"lean\":", &e.lean.replace(crate::own::MARK, "")), (",\"kind\":", e.kind), (",\"sig\":", &e.sig), (",\"body\":", &e.body)] { o.push_str(k); quote(v, &mut o) }
    if !e.term.is_empty() { o.push_str(",\"term\":"); quote(&e.term, &mut o) }
    for (k, us) in [(",\"uses\":[", &e.uses), (",\"term_uses\":[", &e.term_uses)] {
        o.push_str(k);
        let mut first = true;
        for u in us { let m = module_of(u); if m == "Prim" { continue } if !first { o.push(',') } first = false; o.push('['); quote(u, &mut o); o.push(','); quote(&m, &mut o); o.push(']') }
        o.push(']');
    }
    if !e.names.is_empty() { o.push_str(",\"names\":["); for (i, n) in e.names.iter().enumerate() { if i > 0 { o.push(',') } quote(n, &mut o) } o.push(']') }
    o.push('}');
    o
}
