// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Parts follow Lean, Mathlib or other projects, whose authors NOTICE.md names.

//! Lean's declarations, read from the dump that lean/Dump.lean writes. This is the first step: it also puts in the overrides of
//! base/TrOv.lean and declares the twins (twin.rs). After that the declarations don't change, and all threads share them.
//! Terms stay in the dump's format until a thread imports one into its own arena (term.rs).
use crate::term::*;
use crate::util::*;
use std::sync::OnceLock;

/// An interned name. Names compare by number.
pub type Name = u32;
/// A term of the dump. Cx::import makes it a term of a thread.
pub type Raw = u32;

/// The kind of a binder: (x), {x}, ⦃x⦄ or [x].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Bi { Explicit, Implicit, Strict, Inst }
/// The hint that tells Lean's kernel which side of a comparison to unfold first. Regular has the definition's height.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hint { Opaque, Abbrev, Regular(u32) }
/// Lean's reducibility attribute.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Red { Reducible, InstanceReducible, ImplicitReducible, Semireducible, Irreducible }

/// Most fields of Ind, Rule and Rec are those of Lean's InductiveVal, RecursorRule and RecursorVal.
pub struct Ind {
    pub params: usize, pub indices: usize, pub all: Vec<Name>, pub ctors: Vec<Name>,
    nested: usize, recursive: bool, pub reflexive: bool,
    /// Declared by 'structure' or 'class': the fields' names, in the constructor's order.
    pub fields: Option<Vec<Name>>,
}
impl Ind {
    /// One constructor, no index, not recursive: Lean has η for it.
    pub fn structure_like(&self) -> bool { self.ctors.len() == 1 && self.indices == 0 && !self.recursive }
}
pub struct Rule { pub ctor: Name, pub fields: usize, pub rhs: Raw }
pub struct Rec {
    pub all: Vec<Name>, pub params: usize, pub indices: usize, pub motives: usize, pub minors: usize,
    pub k: bool, pub rules: Vec<Rule>,
    /// The type of the major premise.
    pub ind: Name,
}
impl Rec {
    /// The position of the major premise.
    pub fn major(&self) -> usize { self.params + self.motives + self.minors + self.indices }
}
pub enum Kind {
    Axiom, Quot,
    Thm(Raw), Opaque(Raw), Def(Raw, Hint),
    Ind(Ind),
    Ctor { ind: Name, params: usize, fields: usize },
    Rec(Rec),
}
/// A projection function of a structure.
#[derive(Clone, Copy)]
pub struct ProjFn { pub ctor: Name, pub params: usize, pub index: usize, pub class: bool }
pub struct Decl {
    pub name: Name, pub module: u32, pub levels: Vec<Name>, pub ty: Raw, pub kind: Kind,
    pub red: Red, pub instance: bool, pub class: bool, pub matcher: bool, pub aux_rec: bool, pub no_confusion: bool,
    pub proj: Option<ProjFn>,
    /// First and last line of the command, if Lean records one.
    pub range: Option<(u32, u32)>,
}
impl Decl {
    /// A definition that unfolds everywhere because of how Lean marks it.
    pub fn open_by_mark(&self) -> bool {
        matches!(self.kind, Kind::Def(..)) && (matches!(self.red, Red::Reducible | Red::InstanceReducible | Red::ImplicitReducible) || matches!(self.kind, Kind::Def(_, Hint::Abbrev))
            || self.instance || self.matcher || self.aux_rec || self.no_confusion || self.proj.is_some())
    }
}
pub struct Module {
    pub name: String,
    /// Each comes after those that it uses. An inductive block stands together: types, constructors, recursors.
    pub decls: Vec<Name>,
}

#[derive(Default)]
pub struct Env {
    pub names: Vec<String>,
    ids: Map<String, Name>,
    /// By name; None for a name that is no constant of the dump.
    pub decls: Vec<Option<Decl>>,
    /// In import order.
    pub modules: Vec<Module>,
    cells: &'static [Cell],
    /// The terms of overrides and twins, numbered after cells.
    more: Vec<Cell>,
    /// By name: the definition leads to twin::OPS, through definitions that get twins or are unfolded in place.
    pub reach: Vec<bool>,
    /// From a definition to its twin and the theorem that the two are equal.
    pub twin: Map<Name, (Name, Name)>,
    /// From a twin or its theorem back to the definition.
    pub twinned: Map<Name, Name>,
    /// The constants whose names have a mark (own.rs), by the names that the project gave them.
    pub own: Map<String, Name>,
}
/// The one instance that gets a twin, for proofs by decide over all its elements.
pub const TWINNED_INSTANCE: &str = "ZMod.commRing";
pub static ENV: OnceLock<Env> = OnceLock::new();
pub fn env() -> &'static Env { ENV.get().unwrap() }
pub fn decl(c: Name) -> &'static Decl { env().decls[c as usize].as_ref().unwrap_or_else(|| crate::fail!("missing", "{} isn't in the dump", show(c))) }
pub fn ind(c: Name) -> &'static Ind { if let Kind::Ind(i) = &decl(c).kind { i } else { crate::fail!("ind", "{} isn't an inductive type", show(c)) } }
pub fn find(s: &str) -> Option<Name> { env().ids.get(s).copied().filter(|&c| env().decls[c as usize].is_some()) }
/// The constant that the project declares as s.
pub fn asked(s: &str) -> Option<Name> { env().own.get(s).copied().or_else(|| find(s)) }
pub fn named(s: &str) -> Name { find(s).unwrap_or_else(|| crate::fail!("missing", "{s} isn't in the dump")) }
pub fn show(c: Name) -> &'static str { &env().names[c as usize] }

// The dump (lean/dump.c) is a list of cells, each of two u32 words. The header has four u64: a magic number, and the cells where the
// declarations, their order and the names start. Each term has a segment of its own, and a Raw is the segment's first cell, which has
// the root and the number of cells. The nodes and levels follow, each after its parts, which it refers to by their cell in the segment.
// A node's first word has its tag in the top four bits.
type Cell = [u32; 2];
const MAGIC: usize = 0x31504d55444e4c;
const APP: u32 = 0; const VAR: u32 = 1; const CONST: u32 = 2; const SORT: u32 = 3; const LAM: u32 = 4; const PI: u32 = 5; const LET: u32 = 6;
const PROJ: u32 = 7; const NAT: u32 = 8; const STR: u32 = 9; const LZERO: u32 = 10; const LSUCC: u32 = 11; const LMAX: u32 = 12;
const LIMAX: u32 = 13; const LPARAM: u32 = 14; const LIST: u32 = 15;
#[inline] fn split(c: Cell) -> (u32, u32) { (c[0] >> 28, c[0] & 0xfff_ffff) }
/// The number of cells of a node.
#[inline] fn width(tag: u32, a: u32) -> usize {
    match tag { LAM | PI | LET | PROJ => 2, NAT | LIST => a as usize / 2 + 1, STR => (a as usize + 3) / 4 / 2 + 1, _ => 1 }
}
fn bi(k: u32) -> Bi { [Bi::Explicit, Bi::Implicit, Bi::Strict, Bi::Inst][k as usize] }
fn flat(cells: &[Cell]) -> &[u32] { unsafe { std::slice::from_raw_parts(cells.as_ptr() as *const u32, cells.len() * 2) } }
fn bytes(words: &[u32]) -> &[u8] { unsafe { std::slice::from_raw_parts(words.as_ptr() as *const u8, words.len() * 4) } }
extern "C" { fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8; }
const PROT_READ: i32 = 1; const MAP_SHARED: i32 = 1;

/// Whether each node of a term's segment names only nodes before it as its parts, and the root is one of them.
fn ordered(s: &[Cell]) -> bool {
    let mut node = vec![false; s.len()];
    let mut i = 1;
    while i < s.len() {
        let (tag, a) = split(s[i]);
        let next = i + width(tag, a);
        if next > s.len() { return false }
        let earlier = |part: u32| node.get(part as usize) == Some(&true);
        let well = match tag {
            APP | LMAX | LIMAX => earlier(a) && earlier(s[i][1]),
            LAM | PI => earlier(a) && earlier(s[i][1]),
            LET => earlier(a) && earlier(s[i][1]) && earlier(s[i + 1][0]),
            CONST => earlier(s[i][1]),
            PROJ | SORT | LSUCC => earlier(a),
            LIST => (1..=a as usize).all(|k| earlier(s[i + k / 2][k % 2])),
            _ => true,
        };
        if !well { return false }
        node[i] = true;
        i = next;
    }
    node.get(s[0][0] as usize) == Some(&true)
}

struct Words(&'static [u32]);
impl Words {
    fn w(&mut self) -> u32 { let x = self.0[0]; self.0 = &self.0[1..]; x }
    fn n(&mut self) -> usize { self.w() as usize }
    fn list(&mut self) -> Vec<u32> { let n = self.n(); let (a, b) = self.0.split_at(n); self.0 = b; a.to_vec() }
}

impl Env {
    /// The dump, with the overrides of the dumps that TR_OV lists (paths, with : between).
    pub fn load(path: &str, base: &str) -> Env {
        let mut env = Env::read(path);
        crate::own::mark(&mut env, base);
        let overrides: Vec<Env> = std::env::var("TR_OV").unwrap_or_default().split(':').filter(|p| !p.is_empty()).map(Env::read).collect();
        if !overrides.is_empty() { env.add_overrides(&overrides) }
        env.declare_twins();
        env
    }
    /// Sets reach, and declares the twin c.nat and c.nat_eq : c = c.nat for the definitions c that have it and aren't unfolded in place.
    /// The terms stored here only tell which constants these use. Cx::const_type and Cx::value make the real ones.
    fn declare_twins(&mut self) {
        let ops: Set<Name> = crate::twin::OPS.iter().filter_map(|s| self.ids.get(*s).copied()).collect();
        // The base replaces the bodies of these two, so what Lean's bodies use doesn't count.
        let replaced: Set<Name> = ["Nat.div", "Nat.modCore"].iter().filter_map(|s| self.ids.get(*s).copied()).collect();
        let (Some(&eq), Some(&refl)) = (self.ids.get("Eq"), self.ids.get("Eq.refl")) else { return };
        let mut reach = vec![false; self.names.len()];
        for m in 0..self.modules.len() {
            let mut out = vec![];
            for c in std::mem::take(&mut self.modules[m].decls) {
                out.push(c);
                let d = self.decls[c as usize].as_ref().unwrap();
                let Kind::Def(v, hint) = d.kind else { continue };
                if d.matcher || d.aux_rec || d.no_confusion || replaced.contains(&c) || self.ends_in_sort(d.ty) { continue }
                if !ops.contains(&c) && !self.names_any(v, |k| reach.get(k as usize) == Some(&true)) { continue }
                let s = self.segment(d.ty).to_vec();
                let (mut i, mut poly) = (s[0][0] as usize, !d.levels.is_empty());
                while split(s[i]).0 == PI {
                    let mut a = split(s[i]).1 as usize;
                    while split(s[a]).0 == PI { a = s[a][1] as usize }
                    poly |= split(s[a]).0 == SORT && split(s[split(s[a]).1 as usize]).0 != LZERO;
                    i = s[i][1] as usize
                }
                // A definition over types or levels gets no twin. It is unfolded in place if it is open, and else left as it is.
                if poly { reach[c as usize] = d.open_by_mark(); continue }
                reach[c as usize] = true;
                while split(s[i]).0 == APP { i = split(s[i]).1 as usize }
                let decides = split(s[i]).0 == CONST && self.names[split(s[i]).1 as usize].starts_with("Decidable");
                // These are unfolded in place too, but a decision procedure gets a twin.
                if (d.instance || hint == Hint::Abbrev || d.proj.is_some()) && !decides && self.names[c as usize] != TWINNED_INSTANCE { continue }
                let (module, ty, red) = (d.module, d.ty, d.red);
                if [".nat", ".nat_eq"].iter().any(|s| self.ids.get(&format!("{}{s}", self.names[c as usize])).is_some_and(|&n| self.decls[n as usize].is_some())) {
                    assert!(!ops.contains(&c), "the dump declares a name that the base has for the twin of {}", self.names[c as usize]);
                    continue;
                }
                let (t, e) = (self.intern(&format!("{}.nat", self.names[c as usize])), self.intern(&format!("{}.nat_eq", self.names[c as usize])));
                let mut raw = |head: Name, args: &[Name]| {
                    let (mut s, root) = (s.clone(), s[0][0]);
                    let mut push = |cell: Cell| { s.push(cell); s.len() as u32 - 1 };
                    let no_levels = push([LIST << 28, 0]);
                    let zero = push([LZERO << 28, 0]);
                    let one = push([LSUCC << 28 | zero, 0]);
                    let one = push([LIST << 28 | 1, one]);
                    let f = push([CONST << 28 | head, one]);
                    let mut f = push([APP << 28 | f, root]);
                    for &a in args { let a = push([CONST << 28 | a, no_levels]); f = push([APP << 28 | f, a]) }
                    s[0] = [f, s.len() as u32];
                    self.more.extend(s);
                    (self.cells.len() + self.more.len() - f as usize - 1) as Raw
                };
                let (ety, ev) = (raw(eq, &[c, t]), raw(refl, &[c]));
                let blank = |name, ty, kind, red| Decl { name, module, levels: vec![], ty, kind, red, instance: false, class: false,
                    matcher: false, aux_rec: false, no_confusion: false, proj: None, range: None };
                self.decls[t as usize] = Some(blank(t, ty, Kind::Def(v, if hint == Hint::Abbrev { Hint::Regular(1) } else { hint }), red));
                self.decls[e as usize] = Some(blank(e, ety, Kind::Thm(ev), Red::Semireducible));
                self.twin.insert(c, (t, e)); self.twinned.insert(t, c); self.twinned.insert(e, c);
                out.extend([t, e]);
            }
            self.modules[m].decls = out;
        }
        reach.resize(self.names.len(), false);
        self.reach = reach;
    }
    /// Whether the type, as written, ends in a Sort.
    fn ends_in_sort(&self, e: Raw) -> bool {
        let s = self.segment(e);
        let mut i = s[0][0] as usize;
        while split(s[i]).0 == PI { i = s[i][1] as usize }
        split(s[i]).0 == SORT
    }
    fn intern(&mut self, s: &str) -> Name {
        if let Some(&n) = self.ids.get(s) { return n }
        self.names.push(s.into());
        self.decls.push(None);
        self.ids.insert(s.into(), self.names.len() as Name - 1);
        self.names.len() as Name - 1
    }
    /// The constant of that name, if the dump declares it.
    pub fn declared(&self, s: &str) -> Option<Name> { self.ids.get(s).copied().filter(|&c| self.decls[c as usize].is_some()) }
    /// Gives c the name s, or s with more marks if that is taken.
    pub fn rename(&mut self, c: Name, mut s: String) {
        while self.ids.contains_key(&s) { s.push(crate::own::MARK) }
        self.ids.insert(s.clone(), c);
        let old = std::mem::replace(&mut self.names[c as usize], s);
        self.ids.remove(&old);
        if self.decls[c as usize].is_some() { self.own.insert(old, c); }
    }
    /// Copies a term of another dump. map gives this dump's number for each name of the other, and levels renames level parameters.
    fn copy(&mut self, from: &Env, e: Raw, map: &[Name], levels: &[(Name, Name)]) -> Raw {
        let (s, at, mut i) = (from.segment(e), self.more.len(), 1);
        self.more.extend_from_slice(s);
        let t = &mut self.more[at..];
        while i < s.len() {
            let (tag, a) = split(s[i]);
            match tag {
                CONST => t[i][0] = tag << 28 | map[a as usize],
                LPARAM => t[i][0] = tag << 28 | levels.iter().find(|p| p.0 == a).map_or(map[a as usize], |p| p.1),
                PROJ => t[i][1] = map[s[i][1] as usize],
                LAM | PI => t[i + 1][0] = map[s[i + 1][0] as usize],
                LET => t[i + 1][1] = map[(s[i + 1][1] & 0x7fff_ffff) as usize] | s[i + 1][1] & 1 << 31,
                _ => {}
            }
            i += width(tag, a);
        }
        (self.cells.len() + at) as Raw
    }
    /// X, and each private X, gets the value of TrOv.X (with « » dropped), and a use of TrOv.X becomes a use of X.
    /// What an override uses comes before X, so a constant of a later module moves to X's module.
    fn add_overrides(&mut self, files: &[Env]) {
        let mut maps: Vec<Vec<Name>> = files.iter().map(|f| f.names.iter().map(|s| self.intern(s)).collect()).collect();
        let mut known: Vec<bool> = self.decls.iter().map(|d| d.is_some()).collect();
        for (f, map) in files.iter().zip(&maps) { for d in f.decls.iter().flatten() { known[map[d.name as usize] as usize] = true } }
        let mut private: Map<&str, Vec<Name>> = Map::default();
        for (c, s) in self.names.iter().enumerate() {
            if let (true, true, Some(k)) = (known[c], s.starts_with("_private."), s.find(".0.")) { private.entry(&s[k + 3..]).or_default().push(c as Name) }
        }
        // (file, override, target). Only a declaration with a range is an override; one without is auxiliary.
        let mut over = vec![];
        for (k, f) in files.iter().enumerate() {
            for d in f.decls.iter().flatten() {
                let (Some(x), Some(_)) = (f.names[d.name as usize].strip_prefix("TrOv."), d.range) else { continue };
                let x = x.replace(['«', '»'], "");
                let public = self.ids.get(&x).copied().filter(|&c| known[c as usize]);
                // A wrong proof is refused, but a wrong body isn't. So a definition is overridden only under its public name, which own.rs has checked.
                let proved = |c: &Name| !self.decls[*c as usize].as_ref().is_some_and(|d| matches!(d.kind, Kind::Def(..)));
                for c in public.into_iter().chain(private.get(&*x).into_iter().flatten().copied().filter(proved)) { if !over.iter().any(|o: &(usize, Name, Name)| o.2 == c) { over.push((k, d.name, c)) } }
            }
        }
        let gone: Map<Name, Name> = over.iter().rev().map(|&(k, o, c)| (maps[k][o as usize], c)).collect();
        for map in &mut maps { for n in map { if let Some(&c) = gone.get(n) { *n = c } } }
        // An auxiliary declaration of TrOv.X takes a free name under X.
        let mut renamed = Set::default();
        for (f, map) in files.iter().zip(&mut maps) {
            for d in f.decls.iter().flatten() {
                let (Some(x), None) = (f.names[d.name as usize].strip_prefix("TrOv."), d.range) else { continue };
                let mut x = x.replace(['«', '»'], "");
                while self.ids.contains_key(&x) { x += "_1" }
                map[d.name as usize] = self.intern(&x);
                renamed.insert(map[d.name as usize]);
            }
        }
        let mut index: Map<String, u32> = self.modules.iter().enumerate().map(|(i, m)| (m.name.clone(), i as u32)).collect();
        let mut added = vec![];
        for (f, map) in files.iter().zip(&maps) {
            let mut mods: Vec<u32> = vec![];
            for m in &f.modules {
                let n = self.modules.len() as u32;
                let i = *index.entry(m.name.clone()).or_insert(n);
                if i == n { self.modules.push(Module { name: m.name.clone(), decls: vec![] }) }
                mods.push(i);
            }
            let at = |n: Name| map[n as usize];
            let all = |ns: &[Name]| ns.iter().map(|&n| at(n)).collect::<Vec<_>>();
            for d in f.decls.iter().flatten() {
                if self.decls[at(d.name) as usize].is_some() || self.names[at(d.name) as usize] != f.names[d.name as usize] && !renamed.contains(&at(d.name)) { continue }
                let mut cp = |e: Raw| self.copy(f, e, map, &[]);
                let kind = match &d.kind {
                    Kind::Axiom => Kind::Axiom,
                    Kind::Quot => Kind::Quot,
                    Kind::Thm(v) => Kind::Thm(cp(*v)),
                    Kind::Opaque(v) => Kind::Opaque(cp(*v)),
                    Kind::Def(v, h) => Kind::Def(cp(*v), *h),
                    Kind::Ind(i) => Kind::Ind(Ind { all: all(&i.all), ctors: all(&i.ctors), fields: i.fields.as_ref().map(|x| all(x)), ..*i }),
                    Kind::Ctor { ind, params, fields } => Kind::Ctor { ind: at(*ind), params: *params, fields: *fields },
                    Kind::Rec(r) => Kind::Rec(Rec {
                        all: all(&r.all), ind: at(r.ind),
                        rules: r.rules.iter().map(|u| Rule { ctor: at(u.ctor), fields: u.fields, rhs: cp(u.rhs) }).collect(), ..*r
                    }),
                };
                let ty = cp(d.ty);
                added.push(at(d.name));
                self.decls[at(d.name) as usize] = Some(Decl {
                    name: at(d.name), module: mods[d.module as usize], levels: all(&d.levels), ty, kind,
                    proj: d.proj.map(|p| ProjFn { ctor: at(p.ctor), ..p }), ..*d
                });
            }
        }
        for &(k, o, c) in &over {
            let (d, x) = (files[k].decls[o as usize].as_ref().unwrap(), self.decls[c as usize].as_ref().unwrap());
            let (Kind::Thm(v) | Kind::Def(v, _) | Kind::Opaque(v)) = d.kind else { panic!("the override {} doesn't have a value", files[k].names[o as usize]) };
            assert!(d.levels.len() == x.levels.len(), "the override {} has another number of universe levels than its target", files[k].names[o as usize]);
            let levels: Vec<_> = d.levels.iter().copied().zip(x.levels.iter().copied()).collect();
            let v = self.copy(&files[k], v, &maps[k], &levels);
            let x = self.decls[c as usize].as_mut().unwrap();
            match &mut x.kind { Kind::Thm(w) | Kind::Def(w, _) | Kind::Opaque(w) => *w = v, _ => panic!("{} can't be overridden because it doesn't have a value", self.names[c as usize]) }
        }
        let changed: Set<Name> = over.iter().map(|o| o.2).collect();
        let mut state = vec![0u8; self.names.len()];
        for m in 0..self.modules.len() {
            let mut out = vec![];
            for c in std::mem::take(&mut self.modules[m].decls) {
                if changed.contains(&c) { self.place(c, m as u32, m as u32, &mut state, &mut out) }
                else if state[c as usize] == 0 { state[c as usize] = 2; out.push(c) }
            }
            self.modules[m].decls.extend(out);
        }
        // Where a project has its own constants under known names, the text may still name the known ones. So these get their places too.
        if self.own.is_empty() { return }
        for c in added {
            let (m, mut out) = (self.decls[c as usize].as_ref().unwrap().module, vec![]);
            self.place(c, m, m, &mut state, &mut out);
            self.modules[m as usize].decls.extend(out);
        }
    }
    /// Puts c's block after what it uses, in module or an earlier one. out collects the constants of the module current.
    /// state is 1 for a constant whose uses are being placed, and 2 for one that is placed.
    fn place(&mut self, c: Name, module: u32, current: u32, state: &mut [u8], out: &mut Vec<Name>) {
        if state[c as usize] == 2 { return }
        assert!(state[c as usize] == 0, "an override makes {} use itself", self.names[c as usize]);
        let block = self.block(c);
        let mut uses = vec![];
        for &x in &block {
            state[x as usize] = 1;
            let d = self.decls[x as usize].as_ref().unwrap();
            uses.extend(self.constants(d.ty));
            if let Kind::Thm(v) | Kind::Def(v, _) | Kind::Opaque(v) = d.kind { uses.extend(self.constants(v)) }
        }
        let module = module.min(self.decls[c as usize].as_ref().unwrap().module);
        for u in uses { if block.len() == 1 || !block.contains(&u) { self.place(u, module, current, state, out) } }
        for x in block {
            state[x as usize] = 2;
            self.decls[x as usize].as_mut().unwrap().module = module;
            if module < current { self.modules[module as usize].decls.push(x) } else { out.push(x) }
        }
    }
    /// The types, constructors and recursors that are declared with c; c alone if it is none of these.
    fn block(&self, c: Name) -> Vec<Name> {
        let ind = |n: Name| match &self.decls[n as usize].as_ref().unwrap().kind { Kind::Ind(i) => i, _ => unreachable!() };
        let all = match &self.decls[c as usize].as_ref().unwrap().kind {
            Kind::Ind(i) => &i.all,
            Kind::Ctor { ind: i, .. } => &ind(*i).all,
            Kind::Rec(r) => &r.all,
            _ => return vec![c],
        };
        let recs = all.iter().map(|&i| format!("{}.rec", self.names[i as usize]))
            .chain((1..=ind(all[0]).nested).map(|k| format!("{}.rec_{k}", self.names[all[0] as usize])));
        all.iter().copied().chain(all.iter().flat_map(|&i| ind(i).ctors.clone())).chain(recs.map(|s| self.ids[&s])).collect()
    }
    pub fn read(path: &str) -> Env {
        use std::os::fd::AsRawFd;
        let file = std::fs::File::open(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let len = file.metadata().unwrap().len() as usize;
        let all: &'static [u8] = unsafe {
            let p = mmap(std::ptr::null_mut(), len, PROT_READ, MAP_SHARED, file.as_raw_fd(), 0);
            assert!(p as isize != -1, "{path}: can't map the file into memory");
            std::slice::from_raw_parts(p, len)
        };
        let cells: &'static [Cell] = unsafe { std::slice::from_raw_parts(all.as_ptr() as *const Cell, len / 8) };
        let at = |i: usize| cells[i][0] as usize | (cells[i][1] as usize) << 32;
        assert!(len > 32 && at(0) == MAGIC, "{path} isn't a complete dump");
        let count = cells[at(3)][0] as usize;
        let ends = &flat(&cells[at(3)..])[1..=count];
        let text = &all[at(3) * 8 + 4 + 4 * count..];
        let mut env = Env { cells, ..Env::default() };
        env.names.reserve(count);
        env.ids.reserve(count);
        let mut from = 0;
        for (i, &to) in ends.iter().enumerate() {
            let s = String::from_utf8_lossy(&text[from..to as usize]).into_owned();
            env.ids.insert(s.clone(), i as Name);
            env.names.push(s);
            from = to as usize;
        }
        let mut r = Words(flat(&cells[at(1)..at(2)]));
        for _ in 0..r.n() {
            let name = env.names[r.n()].clone();
            r.list(); // its imports, not used
            env.modules.push(Module { name, decls: vec![] });
        }
        env.decls.resize_with(count, || None);
        loop {
            let name = r.w();
            if name == 0 { break }
            let (module, levels, ty, f) = (r.w(), r.list(), r.w(), r.w());
            let on = |k: u32| f >> k & 1 == 1;
            let proj = on(10).then(|| ProjFn { ctor: r.w(), params: r.n(), index: r.n(), class: r.w() == 1 });
            let range = on(11).then(|| (r.w(), r.w()));
            if on(12) { r.w(); } // the argument of a structural recursion, not used
            let kind = match r.w() {
                0 => Kind::Axiom,
                1 => Kind::Quot,
                2 => Kind::Thm(r.w()),
                3 => Kind::Opaque(r.w()),
                4 => Kind::Def(r.w(), match r.w() { 0 => Hint::Opaque, 1 => Hint::Abbrev, h => Hint::Regular(h - 2) }),
                5 => {
                    let (params, indices, all, ctors, nested, g) = (r.n(), r.n(), r.list(), r.list(), r.n(), r.w());
                    Kind::Ind(Ind { params, indices, all, ctors, nested, recursive: g & 1 != 0, reflexive: g & 2 != 0, fields: (g & 4 != 0).then(|| r.list()) })
                }
                6 => { let (ind, _index) = (r.w(), r.w()); Kind::Ctor { ind, params: r.n(), fields: r.n() } }
                _ => Kind::Rec(Rec {
                    all: r.list(), params: r.n(), indices: r.n(), motives: r.n(), minors: r.n(), k: r.w() == 1, ind: r.w(),
                    rules: (0..r.n()).map(|_| Rule { ctor: r.w(), fields: r.n(), rhs: r.w() }).collect(),
                }),
            };
            let red = [Red::Reducible, Red::InstanceReducible, Red::ImplicitReducible, Red::Semireducible, Red::Irreducible][(f & 15) as usize];
            env.decls[name as usize] = Some(Decl {
                name, module, levels, ty, kind, red, instance: on(4), class: on(5), matcher: on(6), aux_rec: on(7), no_confusion: on(8),
                proj, range,
            });
        }
        for c in Words(flat(&cells[at(2)..at(3)])).list() {
            let m = env.decls[c as usize].as_ref().unwrap().module;
            env.modules[m as usize].decls.push(c);
        }
        for d in env.decls.iter().flatten() {
            env.ordered(d.ty, path);
            match &d.kind {
                Kind::Thm(v) | Kind::Def(v, _) | Kind::Opaque(v) => env.ordered(*v, path),
                Kind::Rec(r) => for u in &r.rules { env.ordered(u.rhs, path) },
                _ => {}
            }
        }
        env
    }
    /// The dump writes each part of a term before the node that has it. Every walk over a term rests on that: with a part that isn't
    /// an earlier node, a walk could come round to where it was, and never end.
    fn ordered(&self, e: Raw, path: &str) {
        let s = self.segment(e);
        assert!(ordered(s), "{path}: a term names a part that isn't an earlier node of it");
    }
    #[inline] fn segment(&self, e: Raw) -> &[Cell] {
        let s = if (e as usize) < self.cells.len() { &self.cells[e as usize..] } else { &self.more[e as usize - self.cells.len()..] };
        &s[..s[0][1] as usize]
    }
    /// About the number of nodes of a raw term.
    pub fn size(&self, e: Raw) -> usize { self.segment(e).len() }
    /// Whether a raw term names a constant that passes the test.
    pub fn names_any(&self, e: Raw, test: impl Fn(Name) -> bool) -> bool {
        let (s, mut i) = (self.segment(e), 1);
        while i < s.len() {
            let (tag, a) = split(s[i]);
            if tag == CONST && test(a) { return true }
            i += width(tag, a);
        }
        false
    }
    /// A hash of a raw term, whatever parts of it are shared. part gives that of a constant, and the levels of params count by position.
    pub fn print(&self, e: Raw, params: &[Name], part: &mut dyn FnMut(Name) -> crate::own::Print) -> crate::own::Print {
        use crate::own::{hash, number};
        let s = self.segment(e);
        let (mut memo, mut i) = (vec![[0; 32]; s.len()], 1);
        while i < s.len() {
            let (tag, a) = split(s[i]);
            let b = s[i][1];
            let m = |k: u32| &memo[k as usize][..];
            memo[i] = match tag {
                APP => hash("app", &[m(a), m(b)]),
                VAR => hash("var", &[&number(a as usize)]),
                CONST => hash("const", &[&part(a), m(b)]),
                SORT => hash("sort", &[m(a)]),
                LAM => hash("lam", &[m(a), m(b)]),
                PI => hash("pi", &[m(a), m(b)]),
                LET => hash("let", &[m(a), m(b), m(s[i + 1][0])]),
                PROJ => hash("proj", &[&part(b), &number(s[i + 1][0] as usize), m(a)]),
                NAT => hash("nat", &[&flat(&s[i..])[1..=a as usize].iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>()]),
                STR => hash("str", &[&bytes(&flat(&s[i..])[1..])[..a as usize]]),
                LZERO => hash("zero", &[]),
                LSUCC => hash("succ", &[m(a)]),
                LMAX => hash("max", &[m(a), m(b)]),
                LIMAX => hash("imax", &[m(a), m(b)]),
                LPARAM => match params.iter().position(|&p| p == a) { Some(k) => hash("param", &[&number(k)]), None => hash("free", &[self.names[a as usize].as_bytes()]) },
                _ => hash("list", &flat(&s[i..])[1..=a as usize].iter().map(|&k| m(k)).collect::<Vec<_>>()),
            };
            i += width(tag, a);
        }
        memo[s[0][0] as usize]
    }
    /// The constants that a raw term names, each once, with the structures of its projections.
    fn constants(&self, e: Raw) -> Vec<Name> {
        let s = self.segment(e);
        let (mut r, mut i) = (vec![], 1);
        while i < s.len() {
            let (tag, a) = split(s[i]);
            if tag == CONST { r.push(a) } else if tag == PROJ { r.push(s[i][1]) }
            i += width(tag, a);
        }
        r.sort_unstable();
        r.dedup();
        r
    }
    /// The names and kinds of the written Π (or λ) prefix of a raw term.
    pub fn binders(&self, e: Raw) -> Vec<(Name, Bi)> {
        let s = self.segment(e);
        let (mut r, mut i) = (vec![], s[0][0] as usize);
        let first = split(s[i]).0;
        while matches!(first, LAM | PI) && split(s[i]).0 == first {
            r.push((s[i + 1][0], bi(s[i + 1][1])));
            i = s[i][1] as usize;
        }
        r
    }
}
impl Cx {
    /// A raw term as a term of this arena, with levels for params; a parameter that params lacks stays. The dump has no mdata, and gives
    /// `optParam a b` and its kin as `a`. A binder's name goes to self.binder unless one is there, and a `have` is a Let of kind Implicit.
    pub fn import(&mut self, e: Raw, params: &[Name], levels: &[L]) -> E {
        let s = env().segment(e);
        let mut memo = vec![0u32; s.len()];
        let mut i = 1;
        while i < s.len() {
            let (tag, a) = split(s[i]);
            let b = s[i][1];
            let m = |k: u32| memo[k as usize];
            let r = match tag {
                APP => self.mk(N::App(m(a), m(b))),
                VAR => self.mk(N::Var(a)),
                CONST => self.mk(N::Const(a, m(b))),
                SORT => self.mk(N::Sort(m(a))),
                LAM | PI => {
                    let r = self.mk(if tag == LAM { N::Lam(m(a), m(b)) } else { N::Pi(m(a), m(b)) });
                    self.binder.entry(r).or_insert((s[i + 1][0], bi(s[i + 1][1])));
                    r
                }
                LET => {
                    let r = self.mk(N::Let(m(a), m(b), m(s[i + 1][0])));
                    self.binder.entry(r).or_insert((s[i + 1][1] & 0x7fff_ffff, bi(s[i + 1][1] >> 31)));
                    r
                }
                PROJ => self.mk(N::Proj(b, s[i + 1][0], m(a))),
                NAT => self.nat(crate::big::Big::of_words(&flat(&s[i..])[1..=a as usize])),
                STR => self.string(std::str::from_utf8(&bytes(&flat(&s[i..])[1..])[..a as usize]).unwrap()),
                LZERO => self.lzero(),
                LSUCC => self.lsucc(m(a)),
                LMAX => self.join(m(a), m(b)),
                LIMAX => self.ijoin(m(a), m(b)),
                LPARAM => match params.iter().position(|&p| p == a) { Some(k) => levels[k], None => self.lmk(LN::Param(a)) },
                _ => { let ls: Vec<L> = flat(&s[i..])[1..=a as usize].iter().map(|&k| m(k)).collect(); self.levels(&ls) }
            };
            memo[i] = r;
            i += width(tag, a);
        }
        memo[s[0][0] as usize]
    }
    /// The constants at their levels, and the levels of Sorts, in a raw term, each once. This is cheaper than to import the term.
    pub fn uses(&mut self, e: Raw, params: &[Name], levels: &[L]) -> (Vec<(Name, Ls)>, Vec<L>) {
        let s = env().segment(e);
        let mut memo: Map<u32, u32> = Map::default();
        let (mut cs, mut sorts, mut i) = (vec![], vec![], 1);
        while i < s.len() {
            let (tag, a) = split(s[i]);
            if tag == APP { i += 1; continue }
            let b = s[i][1];
            let m = |k: u32| memo[&k];
            let r = match tag {
                CONST => { cs.push((a, m(b))); None }
                SORT => { sorts.push(m(a)); None }
                LZERO => Some(self.lzero()),
                LSUCC => Some(self.lsucc(m(a))),
                LMAX => Some(self.join(m(a), m(b))),
                LIMAX => Some(self.ijoin(m(a), m(b))),
                LPARAM => Some(match params.iter().position(|&p| p == a) { Some(k) => levels[k], None => self.lmk(LN::Param(a)) }),
                LIST => { let ls: Vec<L> = flat(&s[i..])[1..=a as usize].iter().map(|&k| m(k)).collect(); Some(self.levels(&ls)) }
                _ => None,
            };
            if let Some(r) = r { memo.insert(i as u32, r); }
            i += width(tag, a);
        }
        cs.sort_unstable(); cs.dedup();
        sorts.sort_unstable(); sorts.dedup();
        (cs, sorts)
    }
    fn offset(&self, mut l: L) -> (L, u32) { let mut k = 0; while let LN::Succ(a) = self.ln(l) { l = a; k += 1 } (l, k) }
    /// max, simplified as by mk_max in Lean's kernel.
    fn join(&mut self, a: L, b: L) -> L {
        if a == b || self.ln(b) == LN::Zero { return a }
        if self.ln(a) == LN::Zero { return b }
        if let LN::Max(x, y) = self.ln(b) { if x == a || y == a { return b } }
        if let LN::Max(x, y) = self.ln(a) { if x == b || y == b { return a } }
        let ((x, i), (y, j)) = (self.offset(a), self.offset(b));
        if x == y { return if i > j { a } else { b } }
        self.lmk(LN::Max(a, b))
    }
    /// imax, simplified as by mk_imax in Lean's kernel.
    pub fn ijoin(&mut self, a: L, b: L) -> L {
        if self.never_zero(b) { return self.join(a, b) }
        if a == b || self.ln(b) == LN::Zero || self.ln(a) == LN::Zero { return b }
        if let LN::Succ(z) = self.ln(a) { if self.ln(z) == LN::Zero { return b } }
        self.lmk(LN::IMax(a, b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A segment with these nodes and this root.
    fn segment(root: u32, nodes: &[Cell]) -> Vec<Cell> {
        std::iter::once([root, nodes.len() as u32 + 1]).chain(nodes.iter().copied()).collect()
    }

    #[test]
    fn parts_stand_before_their_node() {
        // Sort 0, a list of one level, a constant, a binder's type and the binder: Π (x : C) → Sort 0
        let good = [[LZERO << 28, 0], [SORT << 28 | 1, 0], [LIST << 28 | 1, 1], [CONST << 28, 3], [PI << 28 | 4, 2], [0, 0]];
        assert!(ordered(&segment(5, &good)));
        // a PI whose body is itself, one whose body comes later, and a part that is the middle of a node
        assert!(!ordered(&segment(2, &[[LZERO << 28, 0], [PI << 28 | 1, 2], [0, 0]])));
        assert!(!ordered(&segment(2, &[[LZERO << 28, 0], [PI << 28 | 1, 4], [0, 0], [APP << 28 | 2, 1]])));
        assert!(!ordered(&segment(4, &[[LZERO << 28, 0], [PI << 28 | 1, 1], [PI << 28 | 1, 2], [APP << 28 | 3, 1]])));
        // a root that is no node, and a node that runs past the end
        assert!(!ordered(&segment(0, &[[LZERO << 28, 0]])));
        assert!(!ordered(&segment(1, &[[LAM << 28, 0]])));
    }
}
