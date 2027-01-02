// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Parts follow Lean, Mathlib or other projects, whose authors NOTICE.md names.

//! Lean's declarations, as the dump has them. Immutable and shared by all threads.
use crate::term::*;
use crate::util::*;
use std::sync::OnceLock;

/// An interned name. Names compare by number.
pub type Name = u32;
/// A term of the dump. Cx::import makes it a term of a thread.
pub type Raw = u32;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Bi { Explicit, Implicit, Strict, Inst }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hint { Opaque, Abbrev, Regular(u32) }
/// Lean's reducibility attribute.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Red { Reducible, InstanceReducible, ImplicitReducible, Semireducible, Irreducible }

pub struct Ind {
    pub params: usize, pub indices: usize, pub all: Vec<Name>, pub ctors: Vec<Name>,
    pub nested: usize, pub recursive: bool, pub reflexive: bool,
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
impl Rec { pub fn major(&self) -> usize { self.params + self.motives + self.minors + self.indices } }
pub enum Kind {
    Axiom, Quot,
    Thm(Raw), Opaque(Raw), Def(Raw, Hint),
    Ind(Ind),
    Ctor { ind: Name, index: usize, params: usize, fields: usize },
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
    /// For a structural recursion: the argument. wf: by well-founded recursion.
    pub structural: Option<u32>, pub wf: bool,
}
/// c x₁ … xₙ = r, where one argument may be a constructor at variables; the variables are bound in the order in which they stand.
#[derive(Clone, Copy)]
pub struct Law { pub thm: Name, pub args: usize, pub major: Option<(usize, Name)> }
pub struct Module { pub name: String, pub imports: Vec<u32>, /// each after those that it uses; an inductive block together: types, constructors, recursors
    pub decls: Vec<Name> }

#[derive(Default)]
pub struct Env {
    pub names: Vec<String>,
    pub ids: Map<String, Name>,
    /// By name; None for a name that is no constant of the dump.
    pub decls: Vec<Option<Decl>>,
    /// In import order.
    pub modules: Vec<Module>,
    cells: &'static [Cell],
    /// The terms of the joined dumps, numbered after cells.
    more: Vec<Cell>,
    /// twin.rs: what reaches the operations on ℕ; a definition's twin and the theorem between them; the way back from both.
    pub reach: Vec<bool>,
    pub twin: Map<Name, (Name, Name)>,
    pub twinned: Map<Name, Name>,
    aliases: Vec<bool>,
    /// The functions of FIELDS, each with its class and its place there.
    pub direct: Map<Name, (Name, ProjFn)>,
    /// Base's own operations on ℤ, by where antt takes Lean's step (CI in kernel.rs): a file of overrides declares TrSoft.always.X, atConstructor.X or atNumerals.X.
    /// And Int.rec, if it declares TrSoft.sealedInt.
    pub clean: Map<Name, u8>,
    pub shut_rec: Option<Name>,
    /// With TR_SEAL: the definitions that no need opens, and the casts among them.
    pub sealed: Vec<bool>,
    /// Sealed for a client alone.
    pub late: Set<Name>,
    pub casts: Set<Name>,
    pub heads: Set<Name>,
    /// The values that TR_REFOLD may have replaced.
    pub unfolded: Vec<(Name, Raw)>,
    /// The carriers among the sealed definitions, and the fields over these.
    pub bundled: Set<Name>,
    /// Open definitions that read an instance at another type, field by field.
    pub vias: Set<Name>,
    /// Written definitions that stay open by need, since only a cast of a whole type could keep them shut.
    pub loose: Set<Name>,
    /// A client's definitions that unfold everywhere (a file .open in TR_SEAL, which TR_OWN_OUT writes).
    pub own_open: Set<Name>,
    /// The laws (TrLaw.X in a file of overrides) of constants that base defines in its own way: Lean's step is a hard step along the law.
    pub laws: Map<Name, Law>,
    /// A structure that is an axiom now: the functions of its fields.
    fields: Map<Name, Vec<Name>>,
    /// For an operation that computes at numerals: its law at constructors, with their places.
    pub cases: Map<Name, Vec<(Name, Vec<(usize, Name)>)>>,
    /// A constructor that is a definition now: its law of η.
    pub views: Map<Name, Name>,
    /// The type and the value as they were before TR_SEAL.
    pub before: Map<(Name, bool), Raw>,
}
#[inline] pub fn sealed(c: Name) -> bool { env().sealed.get(c as usize).copied().unwrap_or(false) && !crate::base::all(c).iter().any(|r| r.part == "main" && r.open == "abbrev" && !env().heads.contains(&c)) }
/// Projection functions that are definitions like any other.
const HEADS: &str = "Membership.mem LE.le LT.lt Dvd.dvd HasSubset.Subset HasSSubset.SSubset DFunLike.coe SetLike.coe HasQuotient.Quotient Quiver.Hom CategoryTheory.CategoryStruct.comp CategoryTheory.CategoryStruct.id";
/// Shut like HEADS, but a definition that Lean marks reducible reads their fields directly (Cx::read_direct).
const FIELDS: &str = "Norm.norm NNNorm.nnnorm ENorm.enorm Dist.dist NNDist.nndist EDist.edist Inner.inner";
/// The one instance that gets a twin, in a client: for proofs by decide over all of its elements.
pub const TWINNED_INSTANCE: &str = "ZMod.commRing";
pub const LIBRARIES: &str = "Mathlib Init Std Lean Batteries Aesop Qq Plausible ProofWidgets ImportGraph LeanSearchClient";
/// Where data that holds types stays open by need: modules, then names.
const LOOSE: &str = "Mathlib.CategoryTheory Mathlib.AlgebraicGeometry Mathlib.Algebra.Category Mathlib.Algebra.Homology Mathlib.Topology.Sheaves Mathlib.Topology.Category Mathlib.Geometry.RingedSpace Mathlib.RepresentationTheory Mathlib.AlgebraicTopology Mathlib.Condensed Mathlib.Combinatorics.Quiver Mathlib.Order.Category Mathlib.RingTheory.Extension Mathlib.Algebra.Module.Presentation Mathlib.Tactic Init.Grind Init.Omega Init.Data.Int.Linear Init.Data.Nat.Linear Init.Data.Nat.Internal Init.Data.RArray Lean Std";
const LOOSE_NAMES: &str = "Algebra.Extension Algebra.Generators Algebra.Presentation Algebra.PreSubmersive Algebra.Submersive ProfiniteGrp finGaloisGroup FiniteGaloisIntermediateField exteriorPower.presentation AbstractCompletion RelSeries OrderedFinpartition Composition Nat.beq Nat.ble Nat.mod TrBase. TrOv. _private.";
/// New casts (0), types (1), values (2) and new open definitions (3), with a table of names.
#[derive(Default)]
pub struct SealFile { names: Vec<String>, ids: Map<String, u32>, words: Vec<u32> }
impl SealFile {
    fn id(&mut self, s: String) -> u32 { let n = self.names.len() as u32; let i = *self.ids.entry(s.clone()).or_insert(n); if i == n { self.names.push(s) } i }
    pub fn add(&mut self, kind: u32, name: &str, levels: &[Name], ty: &[Cell], val: &[Cell], text: &dyn Fn(Name) -> String) {
        let n = self.id(name.into());
        self.words.extend([kind, n, levels.len() as u32]);
        for &l in levels { let l = self.id(text(l)); self.words.push(l) }
        for s in [ty, val] {
            let (mut t, mut i) = (s.to_vec(), 1);
            while i < s.len() {
                let (tag, a) = split(s[i]);
                match tag {
                    CONST | LPARAM => t[i][0] = tag << 28 | self.id(text(a)),
                    PROJ => t[i][1] = self.id(text(s[i][1])),
                    LAM | PI => t[i + 1][0] = self.id(text(s[i + 1][0])),
                    LET => t[i + 1][1] = self.id(text(s[i + 1][1] & 0x7fff_ffff)) | s[i + 1][1] & 1 << 31,
                    _ => {}
                }
                i += width(tag, a);
            }
            self.words.push(t.len() as u32);
            self.words.extend(flat(&t));
        }
    }
    pub fn write(&self, path: &str) {
        let text = self.names.join("\n");
        let mut o = (text.len() as u64).to_le_bytes().to_vec();
        o.extend(text.bytes());
        o.extend(bytes(&self.words));
        std::fs::write(path, o).unwrap()
    }
}
pub static ENV: OnceLock<Env> = OnceLock::new();
pub fn env() -> &'static Env { ENV.get().unwrap() }
pub fn decl(c: Name) -> &'static Decl { env().decls[c as usize].as_ref().unwrap_or_else(|| crate::fail!("missing", "{}", show(c))) }
pub fn find(s: &str) -> Option<Name> { env().ids.get(s).copied().filter(|&c| env().decls[c as usize].is_some()) }
pub fn named(s: &str) -> Name { find(s).unwrap_or_else(|| crate::fail!("missing", "{s}")) }
pub fn show(c: Name) -> &'static str { &env().names[c as usize] }

// The dump (../translate/lean/dump.c) is cells of two u32. The header has four u64: a magic number and the cells where the declarations, their order
// and the names start. A Raw is the first cell of a term's own segment: (root, number of cells), then its nodes and levels, each after
// its parts, which it names by their cell in the segment. A node's first word has its tag in the top four bits.
pub type Cell = [u32; 2];
const APP: u32 = 0; const VAR: u32 = 1; const CONST: u32 = 2; const SORT: u32 = 3; const LAM: u32 = 4; const PI: u32 = 5; const LET: u32 = 6;
const PROJ: u32 = 7; const NAT: u32 = 8; const STR: u32 = 9; const LZERO: u32 = 10; const LSUCC: u32 = 11; const LMAX: u32 = 12;
const LIMAX: u32 = 13; const LPARAM: u32 = 14; const LIST: u32 = 15;
#[inline] fn split(c: Cell) -> (u32, u32) { (c[0] >> 28, c[0] & 0xfff_ffff) }
#[inline] fn width(tag: u32, a: u32) -> usize {
    match tag { LAM | PI | LET | PROJ => 2, NAT | LIST => a as usize / 2 + 1, STR => (a as usize + 3) / 4 / 2 + 1, _ => 1 }
}
fn bi(k: u32) -> Bi { [Bi::Explicit, Bi::Implicit, Bi::Strict, Bi::Inst][k as usize] }
fn flat(cells: &[Cell]) -> &[u32] { unsafe { std::slice::from_raw_parts(cells.as_ptr() as *const u32, cells.len() * 2) } }
fn bytes(words: &[u32]) -> &[u8] { unsafe { std::slice::from_raw_parts(words.as_ptr() as *const u8, words.len() * 4) } }
extern "C" { fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8; }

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
    /// The dump, joined with the overrides that TR_OV lists (paths, with : between).
    pub fn load(path: &str) -> Env {
        let list = std::env::var("TR_OV").unwrap_or_default();
        let mut env = Env::load_with(path, &list.split(':').filter(|p| !p.is_empty()).collect::<Vec<_>>());
        for p in std::env::var("TR_EXT").unwrap_or_default().split(':').filter(|p| !p.is_empty()) { env.extend(Env::read(p)) }
        if let Ok(p) = std::env::var("TR_MADE") { env.adopt(Env::read(&p)) }
        if list.split(':').filter(|p| !p.is_empty()).count() > 1 { env.settle() }
        env.clean = env.names.iter().filter_map(|s| { let (k, x) = s.strip_prefix("TrSoft.")?.split_once('.')?; Some((*env.ids.get(x)?, 1 + ["always", "atConstructor", "atNumerals"].iter().position(|&w| w == k)? as u8)) })
            .filter(|x| env.decls[x.0 as usize].is_some()).collect();
        if env.ids.contains_key("TrSoft.sealedInt") { env.shut_rec = env.ids.get("Int.rec").copied() }
        if std::env::var_os("TR_SEAL").is_some() { env.unwrap(); if let Ok(p) = std::env::var("TR_REFOLD") { env.refold(&p) } }
        env.decided();
        env.twins();
        if let Ok(s) = std::env::var("TR_SEAL") { env.seal(&s.split(':').filter(|p| !p.is_empty()).collect::<Vec<_>>()); env.find_aliases() }
        env
    }
    /// The operations of a copied instance and its laws as projections of the first one (TR_REFOLD: the dump of base/refold/TrAux.lean), where the dump has all that they name.
    fn refold(&mut self, path: &str) {
        let f = Env::read(path);
        let map: Vec<Name> = f.names.iter().map(|s| self.intern(s)).collect();
        for d in f.decls.iter().flatten() {
            let (Some(&c), Kind::Def(v, _) | Kind::Thm(v)) = (f.names[d.name as usize].strip_prefix("TrOv.").and_then(|x| self.ids.get(x)), &d.kind) else { continue };
            let Some(x) = self.decls[c as usize].as_ref() else { continue };
            if self.names[c as usize].rsplit_once('.').is_some_and(|p| include_str!("../base/refold/SKIP.txt").lines().any(|l| l == p.0)) { continue }
            if let Kind::Def(w, _) = x.kind { self.unfolded.push((c, w)) }
            let x = self.decls[c as usize].as_ref().unwrap();
            if f.constants(*v).iter().any(|&k| self.decls[map[k as usize] as usize].is_none()) { continue }
            let levels: Vec<_> = d.levels.iter().copied().zip(x.levels.iter().copied()).collect();
            let v = self.copy(&f, *v, &map, &levels);
            if let Kind::Def(w, _) | Kind::Thm(w) = &mut self.decls[c as usize].as_mut().unwrap().kind { *w = v }
        }
    }
    /// Where Lean had unfolded Classical.propDecidable to its choice, the override stands again.
    fn decided(&mut self) {
        let [Some(&dec), Some(&ty), Some(&choice)] = ["Classical.propDecidable", "Decidable", "Classical.choice"].map(|s| self.ids.get(s)) else { return };
        let Some(Kind::Def(v, _)) = self.decls[dec as usize].as_ref().map(|d| &d.kind) else { return };
        if self.names_any(*v, |k| k == choice) { return }
        let fold = |env: &mut Env, e: Raw| {
            if !env.names_any(e, |k| k == choice) { return e }
            let (s, mut i, mut hits) = (env.segment(e), 1, vec![]);
            let call = |k: u32, c: Name| { let (tag, f) = split(s[k as usize]); tag == APP && s[f as usize][0] == CONST << 28 | c };
            while i < s.len() {
                let (tag, a) = split(s[i]);
                if tag == APP && call(a, choice) && call(s[a as usize][1], ty) { hits.push((i, a as usize, s[s[a as usize][1] as usize])) }
                i += width(tag, a);
            }
            if hits.is_empty() { return e }
            // the cell of the choice at its type takes the constant
            let mut t = s.to_vec();
            for (i, f, d) in hits { (t[i][1], t[f]) = (d[1], [CONST << 28 | dec, s[split(d).1 as usize][1]]) }
            env.more.extend(t.iter());
            (env.cells.len() + env.more.len() - t.len()) as Raw
        };
        for c in 0..self.decls.len() {
            let Some(d) = &self.decls[c] else { continue };
            let (ty, value) = (d.ty, if let Kind::Thm(v) | Kind::Def(v, _) | Kind::Opaque(v) = d.kind { Some(v) } else { None });
            let (ty, value) = (fold(self, ty), value.map(|v| fold(self, v)));
            let d = self.decls[c].as_mut().unwrap();
            d.ty = ty;
            if let (Some(v), Kind::Thm(w) | Kind::Def(w, _) | Kind::Opaque(w)) = (value, &mut d.kind) { *w = v }
        }
        for k in 0..self.unfolded.len() { self.unfolded[k].1 = fold(self, self.unfolded[k].1) }
    }
    /// An irreducible_def becomes a plain definition, and its equation holds by refl.
    fn unwrap(&mut self) {
        let inner: Map<Name, Name> = self.names.iter().enumerate().filter_map(|(w, s)| {
            s.find("wrapped._@.")?;
            Some((w as Name, self.constants(self.decls[w].as_ref()?.ty).into_iter().find(|&k| self.names[k as usize].contains("definition._@."))?))
        }).collect();
        let (Some(&eq), Some(&refl)) = (self.ids.get("Eq"), self.ids.get("Eq.refl")) else { return };
        let same: Vec<Name> = (0..self.names.len() as Name).collect();
        for c in 0..self.decls.len() {
            let Some(d) = &self.decls[c] else { continue };
            let (Kind::Def(v, _) | Kind::Thm(v)) = d.kind else { continue };
            if !self.names_any(v, |k| inner.contains_key(&k)) || self.names_any(d.ty, |k| inner.contains_key(&k)) { continue }
            let new = if let Kind::Thm(_) = d.kind {
                let mut s = self.segment(d.ty).to_vec();
                let (mut i, mut pis) = (s[0][0] as usize, vec![]);
                while split(s[i]).0 == PI { pis.push(i); i = s[i][1] as usize }
                let mut xs = vec![];
                while split(s[i]).0 == APP { xs.push(s[i][1]); i = split(s[i]).1 as usize }
                if split(s[i]) != (CONST, eq) || xs.len() != 3 { continue }
                s.push([CONST << 28 | refl, s[i][1]]);
                for x in [xs[2], xs[1]] { s.push([APP << 28 | s.len() as u32 - 1, x]) }
                let mut r = s.len() as u32 - 1;
                for &p in pis.iter().rev() { let at = s.len() as u32; s.extend([[LAM << 28 | split(s[p]).1, r], s[p + 1]]); r = at }
                s[0] = [r, s.len() as u32];
                let at = self.cells.len() + self.more.len();
                self.more.extend(s);
                at as Raw
            } else {
                let (s, mut i) = (self.segment(v), 1);
                while !(split(s[i]).0 == CONST && inner.contains_key(&split(s[i]).1)) { i += width(split(s[i]).0, split(s[i]).1) }
                let params = |s: &[Cell], i: usize| -> Vec<Name> { let at = s[i][1] as usize; flat(&s[at..])[1..=split(s[at]).1 as usize].iter().map(|&k| split(s[k as usize]).1).collect() };
                let (wrapped, from) = (self.decls[split(s[i]).1 as usize].as_ref().unwrap(), self.decls[inner[&split(s[i]).1] as usize].as_ref().unwrap());
                let (t, mut j) = (self.segment(wrapped.ty), 1);
                while split(t[j]) != (CONST, from.name) { j += width(split(t[j]).0, split(t[j]).1) }
                let given = params(s, i);
                let levels: Vec<(Name, Name)> = from.levels.iter().zip(params(t, j)).map(|(&u, p)| (u, given[wrapped.levels.iter().position(|&q| q == p).unwrap()])).collect();
                let Kind::Def(w, _) = from.kind else { continue };
                let cells = self.segment(w).to_vec();
                self.copy(&Env { more: cells, ..Env::default() }, 0, &same, &levels)
            };
            match &mut self.decls[c].as_mut().unwrap().kind { Kind::Def(v, _) | Kind::Thm(v) => *v = new, _ => {} }
        }
    }
    /// Declares c.nat and c.nat_eq : c = c.nat. The kernel makes the twin's value, and the level of the equation.
    fn twins(&mut self) {
        let ops: Set<Name> = crate::twin::OPS.iter().filter_map(|s| self.ids.get(*s).copied()).collect();
        let stop: Set<Name> = ["Nat.div", "Nat.modCore"].iter().filter_map(|s| self.ids.get(*s).copied()).chain(self.clean.keys().copied()).collect();
        let (Some(&eq), Some(&refl)) = (self.ids.get("Eq"), self.ids.get("Eq.refl")) else { return };
        let mut reach = vec![false; self.names.len()];
        for m in 0..self.modules.len() {
            let mut out = vec![];
            for c in std::mem::take(&mut self.modules[m].decls) {
                out.push(c);
                let d = self.decls[c as usize].as_ref().unwrap();
                let Kind::Def(v, hint) = d.kind else { continue };
                if d.matcher || d.aux_rec || d.no_confusion || stop.contains(&c) || self.former(d.ty).is_some() { continue }
                if !ops.contains(&c) && !self.names_any(v, |k| reach.get(k as usize) == Some(&true)) { continue }
                let s = self.segment(d.ty).to_vec();
                let (mut i, mut poly) = (s[0][0] as usize, !d.levels.is_empty());
                while split(s[i]).0 == PI {
                    let mut a = split(s[i]).1 as usize;
                    while split(s[a]).0 == PI { a = s[a][1] as usize }
                    poly |= split(s[a]).0 == SORT && split(s[split(s[a]).1 as usize]).0 != LZERO;
                    i = s[i][1] as usize
                }
                // over types: unfolded in place if it is open, else left
                if poly { reach[c as usize] = marked(d); continue }
                reach[c as usize] = true;
                while split(s[i]).0 == APP { i = split(s[i]).1 as usize }
                let decides = split(s[i]).0 == CONST && self.names[split(s[i]).1 as usize].starts_with("Decidable");
                // a library's recursion may be by clauses, which don't convert with Lean's value
                let recursion = crate::table::on() && d.structural.is_some();
                let twinned = crate::table::on() && self.names[c as usize] == TWINNED_INSTANCE;
                if (d.instance || hint == Hint::Abbrev || d.proj.is_some()) && !decides && !recursion && !twinned { continue }
                let (module, levels, ty, red) = (d.module, d.levels.clone(), d.ty, d.red);
                let (t, e) = (self.intern(&format!("{}.nat", self.names[c as usize])), self.intern(&format!("{}.nat_eq", self.names[c as usize])));
                let mut raw = |head: Name, args: &[Name]| {
                    let mut s = s.clone();
                    let mut push = |cell: Cell| { s.push(cell); s.len() as u32 - 1 };
                    let ps: Vec<u32> = levels.iter().map(|&u| push([LPARAM << 28 | u, 0])).collect();
                    let words: Vec<u32> = std::iter::once(LIST << 28 | ps.len() as u32).chain(ps).chain([0]).collect();
                    let own = words.chunks_exact(2).map(|w| push([w[0], w[1]])).min().unwrap();
                    let zero = push([LZERO << 28, 0]);
                    let one = push([LSUCC << 28 | zero, 0]);
                    let one = push([LIST << 28 | 1, one]);
                    let f = push([CONST << 28 | head, one]);
                    let mut f = push([APP << 28 | f, u32::MAX]);
                    let at = f as usize;
                    for &a in args { let a = push([CONST << 28 | a, own]); f = push([APP << 28 | f, a]) }
                    s[at][1] = s[0][0];
                    s[0] = [f, s.len() as u32];
                    self.more.extend(s);
                    (self.cells.len() + self.more.len() - f as usize - 1) as Raw
                };
                let (ety, ev) = (raw(eq, &[c, t]), raw(refl, &[c]));
                let blank = |name, ty, kind, red| Decl { name, module, levels: levels.clone(), ty, kind, red, instance: false, class: false,
                    matcher: false, aux_rec: false, no_confusion: false, proj: None, range: None, structural: None, wf: false };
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
    /// Joins the constructors that fill defaults (TR_MADE: the dump of lean/TrDefaults.lean) of the structures at hand, each with its proofs last in the latest module that it needs.
    fn adopt(&mut self, mut f: Env) {
        let owner = |s: &str| s.split_once(".ofDefaults").or(s.split_once(".along")).or(s.rsplit_once(".gcongr")).map(|x| x.0.to_string());
        let part = |s: &str| format!("{}{}", owner(s).unwrap_or_default(), s.contains(".along"));
        for m in f.modules.iter_mut().filter(|m| m.name == "TrDefaults") { m.decls.retain(|&c| owner(&f.names[c as usize]).and_then(|s| self.ids.get(&s)).is_some_and(|&s| self.decls[s as usize].is_some())) }
        self.extend(f);
        let Some(from) = self.modules.iter().position(|m| m.name == "TrDefaults") else { return };
        let (all, mut home): (Vec<Name>, Map<String, u32>) = (std::mem::take(&mut self.modules[from].decls), Map::default());
        for &c in &all {
            let d = self.decls[c as usize].as_ref().unwrap();
            let (Kind::Thm(v) | Kind::Def(v, _)) = d.kind else { continue };
            let last = self.constants(d.ty).into_iter().chain(self.constants(v)).map(|k| self.decls[k as usize].as_ref().unwrap().module).filter(|&m| m != from as u32).max().unwrap_or(0);
            let h = home.entry(part(&self.names[c as usize])).or_default();
            *h = last.max(*h)
        }
        for c in all {
            let (s, d) = (part(&self.names[c as usize]), self.decls[c as usize].as_mut().unwrap());
            d.module = home[&s];
            if [".ofDefaults", ".along", ".gcongr", ".gcongr'"].iter().any(|x| self.names[c as usize].ends_with(x)) { d.range = Some((0, 0)) }
            self.modules[home[&s] as usize].decls.push(c)
        }
    }
    /// Joins a dump of further modules (TR_EXT): what is new comes last in its module.
    fn extend(&mut self, f: Env) {
        let had: Vec<bool> = self.decls.iter().map(|d| d.is_some()).collect();
        let complex = self.ids.get("Complex.instInv").is_some_and(|&c| self.decls[c as usize].as_ref().is_some_and(|d| self.modules[d.module as usize].decls.contains(&c)));
        self.join(std::slice::from_ref(&f));
        for n in ["Int.add", "Int.mul", "Int.neg", "Int.sub", "Int.pow"] { if let Some(d) = self.ids.get(n).and_then(|&c| self.decls[c as usize].as_mut()) { d.red = Red::Semireducible } }
        let plain = |c: Name| { let s = &f.names[c as usize][..]; s.strip_prefix("TrLaw.").unwrap_or(s) };
        let mut listed = vec![false; self.names.len()];
        for m in &self.modules { for &c in &m.decls { listed[c as usize] = true } }
        let mut todo: Vec<Name> = f.modules.iter().filter(|m| m.name.starts_with("Link") || m.name.starts_with("Tr") && (complex || m.name != "TrComplex")).flat_map(|m| &m.decls).map(|&c| self.ids[plain(c)]).collect();
        let mut wanted = vec![false; self.names.len()];
        while let Some(c) = todo.pop() {
            let Some(d) = self.decls[c as usize].as_ref().filter(|_| !listed[c as usize] && !wanted[c as usize]) else { continue };
            wanted[c as usize] = true;
            todo.extend(self.block(c)); todo.extend(self.constants(d.ty));
            match &d.kind { Kind::Thm(v) | Kind::Def(v, _) | Kind::Opaque(v) => todo.extend(self.constants(*v)), Kind::Rec(r) => for u in &r.rules { todo.extend(self.constants(u.rhs)) }, _ => {} }
        }
        for c in f.modules.iter().flat_map(|m| &m.decls) {
            let c = self.ids[plain(*c)];
            if !wanted[c as usize] { continue }
            let Some(d) = self.decls[c as usize].as_ref().filter(|_| !self.names[c as usize].starts_with("TrOv.")) else { continue };
            if !std::mem::replace(&mut listed[c as usize], true) {
                // a new constant with an override takes along what the override names
                let (m, uses) = (d.module, if let Kind::Def(v, _) = d.kind { self.constants(v) } else { vec![] });
                for k in uses {
                    let from = self.decls[k as usize].as_ref().unwrap().module;
                    if self.modules[m as usize].name.starts_with("Tr") || !self.modules[from as usize].name.starts_with("Tr") { continue }
                    self.decls[k as usize].as_mut().unwrap().module = m;
                    self.modules[from as usize].decls.retain(|&x| x != k);
                    listed[k as usize] = true;
                    self.modules[m as usize].decls.push(k)
                }
                self.modules[m as usize].decls.push(c)
            }
        }
        for c in 0..self.decls.len() { if !listed[c] && !had.get(c).is_some_and(|&h| h) { self.decls[c] = None } }
    }
    /// The written type ends in a Sort: Some(true) if that is not Prop.
    pub fn former(&self, e: Raw) -> Option<bool> {
        let s = self.segment(e);
        let mut i = s[0][0] as usize;
        while split(s[i]).0 == PI { i = s[i][1] as usize }
        (split(s[i]).0 == SORT).then(|| split(s[split(s[i]).1 as usize]).0 != LZERO)
    }
    pub fn cells(&self, e: Raw) -> &[Cell] { self.segment(e) }
    /// The constant at the head of a type, behind its arrows.
    pub fn result_head(&self, e: Raw) -> Option<Name> {
        let s = self.segment(e);
        let mut i = s[0][0] as usize;
        while split(s[i]).0 == PI { i = s[i][1] as usize }
        while split(s[i]).0 == APP { i = split(s[i]).1 as usize }
        (split(s[i]).0 == CONST).then(|| split(s[i]).1)
    }
    /// Types of the loose modules and names that are shut all the same, since they have instances of their own: those of base/SYNONYMS.txt,
    /// or, with TR_LIST=synonyms, each that has one, which is printed.
    fn synonyms(&self) -> Set<Name> {
        if std::env::var("TR_LIST").as_deref() != Ok("synonyms") { return include_str!("../base/SYNONYMS.txt").lines().filter_map(|s| self.ids.get(s).copied()).collect() }
        let mut r = Set::default();
        for d in self.decls.iter().flatten().filter(|d| d.instance) {
            let s = self.segment(d.ty);
            let mut i = s[0][0] as usize;
            while split(s[i]).0 == PI { i = s[i][1] as usize }
            while split(s[i]).0 == APP {
                let mut x = s[i][1] as usize;
                while split(s[x]).0 == APP { x = split(s[x]).1 as usize }
                if split(s[x]).0 == CONST { r.insert(split(s[x]).1); }
                i = split(s[i]).1 as usize
            }
        }
        r.retain(|&c| self.decls[c as usize].as_ref().is_some_and(|d| matches!(d.kind, Kind::Def(..)) && !marked(d) && d.range.is_some() && self.former(d.ty) == Some(true) && !self.loose.contains(&c) && !self.clean.contains_key(&c)
            && self.modules[d.module as usize].name.starts_with("Mathlib") && !self.modules[d.module as usize].name.starts_with("Mathlib.Tactic")
            && (LOOSE_NAMES.split(' ').any(|p| self.names[c as usize].starts_with(p)) || LOOSE.split(' ').any(|p| self.modules[d.module as usize].name.starts_with(p)))));
        for &c in &r { println!("synonym {}", self.names[c as usize]) }
        r
    }
    /// The first field of a structure, if it is a type, a field is an instance, and the structure has a category. The libraries' stand in base/CARRIERS.txt
    /// (TR_LIST=carriers prints them), so that they don't depend on what the dump holds. Outside the libraries any field, and no category is asked for.
    fn carriers(&self) -> String {
        let list = std::env::var("TR_LIST").as_deref() == Ok("carriers");
        let cats: Vec<Name> = ["Category", "LargeCategory", "SmallCategory"].iter().filter_map(|s| self.ids.get(&format!("CategoryTheory.{s}")).copied()).collect();
        let mut has: Set<Name> = Set::default();
        for d in self.decls.iter().flatten().filter(|d| d.instance) {
            let s = self.segment(d.ty);
            let mut i = s[0][0] as usize;
            while split(s[i]).0 == PI { i = s[i][1] as usize }
            if split(s[i]).0 != APP { continue }
            let (f, mut x) = (split(s[i]).1 as usize, s[i][1] as usize);
            while split(s[x]).0 == APP { x = split(s[x]).1 as usize }
            if split(s[f]).0 == CONST && cats.contains(&split(s[f]).1) && split(s[x]).0 == CONST { has.insert(split(s[x]).1); }
        }
        let mut r: Vec<&str> = include_str!("../base/CARRIERS.txt").lines().collect();
        for d in self.decls.iter().flatten() {
            let library = LIBRARIES.split(' ').any(|l| self.modules[d.module as usize].name.split('.').next() == Some(l));
            let any = !list && !library;
            let Some(p) = d.proj.filter(|p| (p.index == 0 || any) && !p.class) else { continue };
            let Some(Decl { kind: Kind::Ctor { ind, .. }, .. }) = &self.decls[p.ctor as usize] else { continue };
            if !has.contains(ind) && !any || self.former(d.ty) != Some(true) || self.binders(d.ty).len() != p.params + 1 { continue }
            if !self.modules[d.module as usize].decls.iter().any(|&k| self.decls[k as usize].as_ref().is_some_and(|e| e.instance && e.proj.is_some_and(|q| q.ctor == p.ctor) && self.names_any(e.ty, |k| k == d.name))) && !list { continue }
            if library && list { println!("carrier {}", self.names[d.name as usize]) }
            if !library { r.push(&self.names[d.name as usize]) }
        }
        r.join(" ")
    }
    fn seal(&mut self, files: &[&str]) {
        let _ = SHUT.set(include_str!("../base/SHUT.txt").lines().filter_map(|s| self.ids.get(s).copied()).collect());
        let carriers = self.carriers();
        // the fields over a carrier are definitions, at the types that Lean writes for them
        for h in carriers.split(' ') {
            let Some((c, p)) = self.ids.get(h).and_then(|&c| Some((c, self.decls[c as usize].as_ref()?.proj?))) else { continue };
            let over: Vec<Name> = self.decls.iter().flatten().filter(|d| d.proj.is_some_and(|q| q.ctor == p.ctor) && self.names_any(d.ty, |k| k == c)).map(|d| d.name).collect();
            for k in over { let d = self.decls[k as usize].as_mut().unwrap(); (d.proj, d.red) = (None, Red::Reducible); self.bundled.insert(k); }
            self.bundled.insert(c);
        }
        for h in FIELDS.split(' ') {
            let Some((c, p)) = self.ids.get(h).and_then(|&c| Some((c, self.decls[c as usize].as_ref()?.proj?))) else { continue };
            if let Some(Decl { kind: Kind::Ctor { ind, .. }, .. }) = self.decls[p.ctor as usize] { self.direct.insert(c, (ind, p)); }
        }
        for h in HEADS.split(' ').chain(FIELDS.split(' ')).chain(carriers.split(' ')) {
            let Some(d) = self.ids.get(h).and_then(|&c| self.decls[c as usize].as_mut()) else { continue };
            if let Kind::Def(_, k) = &mut d.kind { *k = Hint::Regular(0) }
            (d.proj, d.red, d.instance) = (None, Red::Semireducible, false);
            self.heads.insert(d.name);
        }
        let blank = |name, module, levels, ty, v| Decl { name, module, levels, ty, kind: Kind::Def(v, Hint::Regular(100_000)), red: Red::Semireducible, instance: false, class: false,
            matcher: false, aux_rec: false, no_confusion: false, proj: None, range: None, structural: None, wf: false };
        let open = |name, module, levels, ty, v| Decl { kind: Kind::Def(v, Hint::Abbrev), red: Red::Reducible, ..blank(name, module, levels, ty, v) };
        let mut loose = include_str!("../base/LOOSE.txt").to_string();
        for f in files {
            let b = std::fs::read(f).unwrap_or_else(|e| panic!("{f}: {e}"));
            if f.ends_with(".open") { self.own_open.extend(std::str::from_utf8(&b).unwrap().lines().filter_map(|s| self.ids.get(s).copied())) }
            if f.ends_with(".loose") || f.ends_with(".open") { loose += std::str::from_utf8(&b).unwrap(); continue }
            let n = u64::from_le_bytes(b[..8].try_into().unwrap()) as usize;
            let map: Vec<Name> = std::str::from_utf8(&b[8..8 + n]).unwrap().split('\n').map(|s| self.intern(s)).collect();
            let w: Vec<u32> = b[8 + n..].chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
            let (mut i, mut new) = (0, vec![]);
            while i < w.len() {
                let (kind, c, k) = (w[i], map[w[i + 1] as usize], w[i + 2] as usize);
                let levels: Vec<Name> = w[i + 3..i + 3 + k].iter().map(|&l| map[l as usize]).collect();
                i += 3 + k;
                let mut raw = [0; 2];
                for r in &mut raw {
                    let cells: Vec<Cell> = w[i + 1..i + 1 + 2 * w[i] as usize].chunks(2).map(|c| [c[0], c[1]]).collect();
                    i += 1 + cells.len() * 2;
                    if !cells.is_empty() { *r = self.copy(&Env { more: cells, ..Env::default() }, 0, &map, &[]) }
                }
                if kind == 0 { self.decls[c as usize] = Some(blank(c, u32::MAX, levels, raw[0], raw[1])); self.casts.insert(c); new.push(c); continue }
                if kind == 3 { self.decls[c as usize] = Some(open(c, u32::MAX, levels, raw[0], raw[1])); self.vias.insert(c); new.push(c); continue }
                let Some(d) = self.decls[c as usize].as_mut() else { continue };
                if kind == 1 { self.before.entry((c, false)).or_insert(d.ty); d.ty = raw[0] } else if let Kind::Def(v, _) = &mut d.kind { self.before.entry((c, true)).or_insert(*v); *v = raw[1] }
            }
            // a cast stands in the last module that its type or value names
            while !new.is_empty() {
                new.retain(|&c| {
                    let d = self.decls[c as usize].as_ref().unwrap();
                    let mut us = self.constants(d.ty);
                    if let Kind::Def(v, _) = d.kind { us.extend(self.constants(v)) }
                    if us.iter().any(|&u| self.decls[u as usize].is_none()) { self.decls[c as usize] = None; self.casts.remove(&c); self.vias.remove(&c); return false }
                    let m = us.iter().map(|&u| self.decls[u as usize].as_ref().unwrap().module).max().unwrap_or(0);
                    if m == u32::MAX { return true }
                    self.decls[c as usize].as_mut().unwrap().module = m;
                    self.modules[m as usize].decls.push(c);
                    false
                });
            }
        }
        if std::env::args().nth(1).as_deref() == Some("seal") {
            let any = self.decls[self.ids["id"] as usize].as_ref().unwrap().ty;
            for k in 0..40_000 { let c = self.intern(&format!("TrSeal.new_{k}")); self.decls[c as usize] = Some(blank(c, 0, vec![], any, any)); self.casts.insert(c); }
            for k in 0..40_000 { let c = self.intern(&format!("TrSeal.open_{k}")); self.decls[c as usize] = Some(open(c, 0, vec![], any, any)); }
            for k in 1..40 { self.intern(&format!("u_{k}")); }
        }
        self.loose = loose.lines().filter_map(|s| self.ids.get(s).copied()).collect();
        let synonyms = self.synonyms();
        self.sealed = self.decls.iter().map(|d| d.as_ref().is_some_and(|d| {
            if self.casts.contains(&d.name) || self.shut_rec == Some(d.name) || synonyms.contains(&d.name) || shut(d.name) { return true }
            if self.clean.contains_key(&d.name) { return false }
            if self.loose.contains(&d.name) { return false }
            let (s, m) = (&self.names[d.name as usize], &self.modules[d.module as usize].name);
            matches!(d.kind, Kind::Def(..)) && !marked(d) && d.range.is_some() && !s.rsplit('.').next().unwrap().starts_with('_')
                && !LOOSE_NAMES.split(' ').any(|p| s.starts_with(p)) && (self.heads.contains(&d.name) || !LOOSE.split(' ').any(|p| m.starts_with(p)) || m.starts_with("Mathlib") && !m.starts_with("Mathlib.Tactic") && self.former(d.ty) == Some(false))
        })).collect();
        // for a client, all that the library keeps shut
        for (s, open) in crate::table::constants() {
            let Some(d) = self.ids.get(s).and_then(|&c| self.decls[c as usize].as_ref()) else { continue };
            if !open && matches!(d.kind, Kind::Def(..)) && !marked(d) && !self.sealed[d.name as usize] && !self.clean.contains_key(&d.name) { self.sealed[d.name as usize] = true; self.late.insert(d.name); }
        }
    }
    /// The dump, joined with dumps of overrides (base/TrOv.lean): X, and each private X, has the value of TrOv.X (« » dropped), and a use of TrOv.X is a use of X.
    /// What an override uses comes before X: a constant of a later module moves to X's module. An axiom in place of a type shuts it.
    pub fn load_with(path: &str, overrides: &[&str]) -> Env {
        let mut env = Env::read(path);
        if !overrides.is_empty() { env.join(&overrides.iter().map(|p| Env::read(p)).collect::<Vec<_>>()) }
        env
    }
    fn intern(&mut self, s: &str) -> Name {
        if let Some(&n) = self.ids.get(s) { return n }
        self.names.push(s.into());
        self.decls.push(None);
        self.ids.insert(s.into(), self.names.len() as Name - 1);
        self.names.len() as Name - 1
    }
    /// Copies a term of another dump; levels renames level parameters.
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
    fn join(&mut self, files: &[Env]) {
        let mut maps: Vec<Vec<Name>> = files.iter().map(|f| f.names.iter().map(|s| self.intern(s)).collect()).collect();
        let mut known: Vec<bool> = self.decls.iter().map(|d| d.is_some()).collect();
        for (f, map) in files.iter().zip(&maps) { for d in f.decls.iter().flatten() { known[map[d.name as usize] as usize] = true } }
        let mut private: Map<&str, Vec<Name>> = Map::default();
        for (c, s) in self.names.iter().enumerate() {
            if let (true, true, Some(k)) = (known[c], s.starts_with("_private."), s.find(".0.")) { private.entry(&s[k + 3..]).or_default().push(c as Name) }
        }
        // (file, override, target); an auxiliary declaration has no range
        let mut over = vec![];
        for (k, f) in files.iter().enumerate() {
            for d in f.decls.iter().flatten() {
                let (Some(x), Some(_)) = (f.names[d.name as usize].strip_prefix("TrOv."), d.range) else { continue };
                let x = x.replace(['«', '»'], "");
                let public = self.ids.get(&x).copied().filter(|&c| known[c as usize]);
                for c in public.into_iter().chain(private.get(&*x).into_iter().flatten().copied()) { if !over.iter().any(|o: &(usize, Name, Name)| o.2 == c) { over.push((k, d.name, c)) } }
            }
        }
        let gone: Map<Name, Name> = over.iter().rev().map(|&(k, o, c)| (maps[k][o as usize], c)).collect();
        for map in &mut maps { for n in map { if let Some(&c) = gone.get(n) { *n = c } } }
        // an auxiliary declaration of TrOv.X takes a free name under X
        let mut named = Set::default();
        for (f, map) in files.iter().zip(&mut maps) {
            for d in f.decls.iter().flatten() {
                let (Some(x), None) = (f.names[d.name as usize].strip_prefix("TrOv."), d.range) else { continue };
                let mut x = x.replace(['«', '»'], "");
                while self.ids.contains_key(&x) { x += "_1" }
                map[d.name as usize] = self.intern(&x);
                named.insert(map[d.name as usize]);
            }
        }
        let mut laws = vec![];
        for (f, map) in files.iter().zip(&mut maps) {
            for d in f.decls.iter().flatten() {
                let Some(x) = f.names[d.name as usize].strip_prefix("TrLaw.") else { continue };
                assert!(!self.ids.contains_key(x), "{x}: the name of a law is taken");
                map[d.name as usize] = self.intern(x);
                named.insert(map[d.name as usize]);
                if d.range.is_some() { laws.push(map[d.name as usize]) }
            }
        }
        let mut index: Map<String, u32> = self.modules.iter().enumerate().map(|(i, m)| (m.name.clone(), i as u32)).collect();
        // the modules of overrides come last
        for last in [false, true] {
            for f in files {
                for m in f.modules.iter().filter(|m| m.name.starts_with("TrOv") == last) {
                    if index.contains_key(&m.name) { continue }
                    index.insert(m.name.clone(), self.modules.len() as u32);
                    self.modules.push(Module { name: m.name.clone(), imports: m.imports.iter().map(|&j| index[&f.modules[j as usize].name]).collect(), decls: vec![] })
                }
            }
        }
        for (f, map) in files.iter().zip(&maps) {
            let mods: Vec<u32> = f.modules.iter().map(|m| index[&m.name]).collect();
            let at = |n: Name| map[n as usize];
            let all = |ns: &[Name]| ns.iter().map(|&n| at(n)).collect::<Vec<_>>();
            for d in f.decls.iter().flatten() {
                if self.decls[at(d.name) as usize].is_some() || self.names[at(d.name) as usize] != f.names[d.name as usize] && !named.contains(&at(d.name)) { continue }
                let mut cp = |e: Raw| self.copy(f, e, map, &[]);
                let kind = match &d.kind {
                    Kind::Axiom => Kind::Axiom,
                    Kind::Quot => Kind::Quot,
                    Kind::Thm(v) => Kind::Thm(cp(*v)),
                    Kind::Opaque(v) => Kind::Opaque(cp(*v)),
                    Kind::Def(v, h) => Kind::Def(cp(*v), *h),
                    Kind::Ind(i) => Kind::Ind(Ind { all: all(&i.all), ctors: all(&i.ctors), fields: i.fields.as_ref().map(|x| all(x)), ..*i }),
                    Kind::Ctor { ind, index, params, fields } => Kind::Ctor { ind: at(*ind), index: *index, params: *params, fields: *fields },
                    Kind::Rec(r) => Kind::Rec(Rec {
                        all: all(&r.all), ind: at(r.ind),
                        rules: r.rules.iter().map(|u| Rule { ctor: at(u.ctor), fields: u.fields, rhs: cp(u.rhs) }).collect(), ..*r
                    }),
                };
                let ty = cp(d.ty);
                self.decls[at(d.name) as usize] = Some(Decl {
                    name: at(d.name), module: mods[d.module as usize], levels: all(&d.levels), ty, kind,
                    proj: d.proj.map(|p| ProjFn { ctor: at(p.ctor), ..p }), ..*d
                });
            }
        }
        let (mut shut, mut fields) = (vec![], Map::<Name, Vec<Name>>::default());
        over.sort_by_key(|&(_, _, c)| !matches!(self.decls[c as usize].as_ref().unwrap().kind, Kind::Ind(_)));
        for &(k, o, c) in &over {
            let (d, x) = (files[k].decls[o as usize].as_ref().unwrap(), self.decls[c as usize].as_ref().unwrap());
            if let Kind::Axiom = d.kind {
                if let Kind::Ind(i) = &x.kind {
                    shut.push(x.module);
                    fields.insert(c, i.fields.iter().flatten().map(|&f| self.ids[&format!("{}.{}", self.names[c as usize], self.names[f as usize])]).collect());
                }
                let x = self.decls[c as usize].as_mut().unwrap();
                (x.kind, x.red, x.proj, x.structural, x.wf) = (Kind::Axiom, Red::Irreducible, None, None, false);
                continue
            }
            let (Kind::Thm(v) | Kind::Def(v, _) | Kind::Opaque(v)) = d.kind else { panic!("{} has no value", files[k].names[o as usize]) };
            assert!(d.levels.len() == x.levels.len(), "{}: the override has a different number of universe levels", files[k].names[o as usize]);
            let levels: Vec<_> = d.levels.iter().copied().zip(x.levels.iter().copied()).collect();
            let v = self.copy(&files[k], v, &maps[k], &levels);
            let x = self.decls[c as usize].as_mut().unwrap();
            // a part of a type that became an axiom is a definition like any other
            if let (Kind::Def(_, h), true) = (&d.kind, matches!(x.kind, Kind::Ctor { .. } | Kind::Rec(_)) || (x.proj.is_some() || x.aux_rec || x.no_confusion || d.red == Red::Reducible) && shut.contains(&x.module)) {
                (x.kind, x.red, x.proj, x.aux_rec, x.no_confusion, x.range) = (Kind::Def(v, *h), d.red, None, false, false, x.range.or(Some((0, 0))));
            }
            if shut.contains(&x.module) { x.proj = None }
            match &mut x.kind { Kind::Thm(w) | Kind::Def(w, _) | Kind::Opaque(w) => *w = v, _ => panic!("{} cannot be overridden", self.names[c as usize]) }
            (x.structural, x.wf) = (None, false);
            if let (Red::Irreducible, Kind::Def(_, h), Kind::Def(_, g)) = (d.red, &d.kind, &mut x.kind) { (*g, x.red, x.instance) = (*h, d.red, false) }
        }
        let mut types: Vec<Name> = fields.keys().copied().collect();
        types.sort_by_key(|&t| self.decls[t as usize].as_ref().unwrap().module);
        fields.extend(std::mem::take(&mut self.fields));
        if !fields.is_empty() { self.unproject(&fields) }
        self.fields = fields;
        let mut heads: Vec<(Name, Name)> = laws.iter().map(|&t| (self.law(t), t)).collect();
        let changed: Set<Name> = over.iter().map(|o| o.2).chain(laws).collect();
        let mut state = vec![0u8; self.names.len()];
        for m in 0..self.modules.len() {
            let mut out = vec![];
            for c in std::mem::take(&mut self.modules[m].decls) {
                if changed.contains(&c) { self.place(c, m as u32, m as u32, &mut state, &mut out) } else if state[c as usize] == 0 { state[c as usize] = 2; out.push(c) }
                while let Some(k) = heads.iter().position(|h| state[h.0 as usize] == 2) { self.place(heads.remove(k).1, m as u32, m as u32, &mut state, &mut out) }
            }
            self.modules[m].decls.extend(out);
        }
        // what is replaced in the module of such a type comes along, though the dump lacks it
        for t in types {
            let (m, top) = (self.decls[t as usize].as_ref().unwrap().module, self.modules.len() as u32);
            let mut rest: Vec<&Decl> = over.iter().filter_map(|o| self.decls[o.2 as usize].as_ref()).filter(|d| d.module == m).collect();
            rest.sort_by_key(|d| (d.name != t, d.range));
            for c in rest.iter().map(|d| d.name).collect::<Vec<_>>() {
                self.place(c, m, top, &mut state, &mut vec![]);
                while let Some(k) = heads.iter().position(|h| state[h.0 as usize] == 2) { self.place(heads.remove(k).1, m, top, &mut state, &mut vec![]) }
            }
        }
        if !shut.is_empty() { self.sweep(&shut, &changed) }
    }
    /// What the overrides' dumps brought and no module lists takes a place if something listed uses it, and goes if not. Base's axioms stay.
    fn settle(&mut self) {
        let mut state = vec![0u8; self.names.len()];
        for m in &self.modules { for &c in &m.decls { state[c as usize] = 2 } }
        let parts = |d: &Decl| [Some(d.ty), if let Kind::Thm(v) | Kind::Def(v, _) | Kind::Opaque(v) = d.kind { Some(v) } else { None }].into_iter().flatten();
        let mut laws: Vec<(Name, Name)> = self.laws.iter().map(|(&c, l)| (c, l.thm)).chain(self.views.iter().map(|(&c, &t)| (c, t))).filter(|l| state[l.1 as usize] == 0).collect();
        laws.sort();
        for m in 0..self.modules.len() {
            let mut out = vec![];
            for c in std::mem::take(&mut self.modules[m].decls) {
                for e in parts(self.decls[c as usize].as_ref().unwrap()) {
                    if self.names_any(e, |k| state[k as usize] == 0) { for u in self.constants(e) { self.place(u, m as u32, m as u32, &mut state, &mut out) } }
                }
                out.push(c)
            }
            while let Some(k) = laws.iter().position(|l| state[l.0 as usize] == 2 && self.decls[l.0 as usize].as_ref().unwrap().module <= m as u32) { self.place(laws.remove(k).1, m as u32, m as u32, &mut state, &mut out) }
            self.modules[m].decls.extend(out);
        }
        self.laws.retain(|_, l| state[l.thm as usize] == 2);
        self.views.retain(|_, t| state[*t as usize] == 2);
        let mut todo: Vec<Name> = self.decls.iter().flatten().filter(|d| ["TrBase.", "TrSoft."].iter().any(|p| self.names[d.name as usize].starts_with(p))).map(|d| d.name).collect();
        while let Some(c) = todo.pop() {
            if std::mem::replace(&mut state[c as usize], 2) == 2 { continue }
            todo.extend(self.block(c));
            for e in parts(self.decls[c as usize].as_ref().unwrap()) { todo.extend(self.constants(e)) }
        }
        for c in 0..self.decls.len() { if state[c] != 2 { self.decls[c] = None } }
    }
    /// Records the law that thm states; gives the head of its left side.
    fn law(&mut self, thm: Name) -> Name {
        let s = self.segment(self.decls[thm as usize].as_ref().unwrap().ty);
        let spine = |mut i: u32| { let mut xs = vec![]; while split(s[i as usize]).0 == APP { xs.push(s[i as usize][1]); i = split(s[i as usize]).1 } xs.reverse(); (split(s[i as usize]), xs) };
        let mut i = s[0][0];
        while split(s[i as usize]).0 == PI { i = s[i as usize][1] }
        let sides = spine(i).1;
        let ((_, c), xs) = spine(sides[1]);
        let (eta, major) = (split(s[sides[2] as usize]).0 == VAR && xs.len() > 1, xs.iter().position(|&x| split(s[x as usize]).0 != VAR).map(|p| (p, spine(xs[p]).0.1)));
        let at: Vec<(usize, Name)> = (0..xs.len()).filter(|&p| split(s[xs[p] as usize]).0 != VAR).map(|p| (p, spine(xs[p]).0.1)).collect();
        if major.is_some() && self.ids.contains_key(&format!("TrSoft.atNumerals.{}", self.names[c as usize])) { self.cases.entry(c).or_default().push((thm, at)) }
        else if eta { self.views.insert(c, thm); } else { self.laws.insert(c, Law { thm, args: xs.len(), major }); }
        c
    }
    /// A projection out of a structure that is one no longer becomes a call of the field's function.
    fn unproject(&mut self, fields: &Map<Name, Vec<Name>>) {
        for c in 0..self.decls.len() {
            let Some(d) = &self.decls[c] else { continue };
            let value = if let Kind::Thm(v) | Kind::Def(v, _) | Kind::Opaque(v) = d.kind { Some(v) } else { None };
            let [ty, value] = [Some(d.ty), value].map(|e| self.unprojected(e?, fields));
            let d = self.decls[c].as_mut().unwrap();
            if let Some(t) = ty { d.ty = t }
            if let (Some(v), Kind::Thm(w) | Kind::Def(w, _) | Kind::Opaque(w)) = (value, &mut d.kind) { *w = v }
        }
    }
    fn unprojected(&mut self, e: Raw, fields: &Map<Name, Vec<Name>>) -> Option<Raw> {
        let (s, mut i, mut hit) = (self.segment(e), 1, false);
        while i < s.len() { let (tag, a) = split(s[i]); hit |= tag == PROJ && fields.contains_key(&s[i][1]); i += width(tag, a) }
        if !hit { return None }
        // cell 1 is the empty list of levels; the two cells of a projection hold the function and the call
        let (mut t, mut at) = (vec![[0, s.len() as u32 + 1], [LIST << 28, 0]], vec![0u32; s.len()]);
        i = 1;
        while i < s.len() {
            let (tag, a) = split(s[i]);
            let (n, w) = (t.len(), width(tag, a));
            at[i] = n as u32;
            t.extend_from_slice(&s[i..i + w]);
            let m = |k: u32| at[k as usize];
            match tag {
                PROJ if fields.contains_key(&s[i][1]) => {
                    t[n] = [CONST << 28 | fields[&s[i][1]][s[i + 1][0] as usize], 1];
                    t[n + 1] = [APP << 28 | n as u32, m(a)];
                    at[i] += 1
                }
                APP | LAM | PI | LMAX | LIMAX => t[n] = [tag << 28 | m(a), m(s[i][1])],
                LET => { t[n] = [tag << 28 | m(a), m(s[i][1])]; t[n + 1][0] = m(s[i + 1][0]) }
                CONST => t[n][1] = m(s[i][1]),
                SORT | LSUCC | PROJ => t[n][0] = tag << 28 | m(a),
                LIST => for k in 1..=a as usize { t[n + k / 2][k % 2] = m(s[i + k / 2][k % 2]) },
                _ => {}
            }
            i += w;
        }
        t[0][0] = at[s[0][0] as usize];
        let r = (self.cells.len() + self.more.len()) as Raw;
        self.more.extend(t);
        Some(r)
    }
    /// Drops what nothing else uses among the private and auxiliary declarations of the modules ms, and the auxiliary ones of what changed.
    fn sweep(&mut self, ms: &[u32], changed: &Set<Name>) {
        let (first, mut loose) = (*ms.iter().min().unwrap() as usize, vec![false; self.names.len()]);
        for &c in self.modules[first..].iter().flat_map(|x| &x.decls) {
            let (d, s) = (self.decls[c as usize].as_ref().unwrap(), &self.names[c as usize]);
            loose[c as usize] = if ms.contains(&d.module) { s.starts_with("_private.") || !changed.contains(&c) && (s.contains("._@.") || s.ends_with(".noConfusion") || d.range.is_none() || d.aux_rec || d.no_confusion || d.matcher) }
                else { !changed.contains(&c) && d.range.is_none() && s.rsplit_once('.').is_some_and(|p| [p.0, p.0.split_once(".0.").map_or("", |q| q.1)].iter().any(|x| self.ids.get(*x).is_some_and(|k| changed.contains(k)))) };
        }
        let mut todo: Vec<Name> = self.modules[first..].iter().flat_map(|x| &x.decls).copied().filter(|&c| !loose[c as usize]).collect();
        let listed: Set<Name> = ms.iter().flat_map(|&m| &self.modules[m as usize].decls).copied().collect();
        let strays: Vec<Name> = self.decls.iter().flatten().filter(|d| ms.contains(&d.module) && !listed.contains(&d.name) && !changed.contains(&d.name) && (d.no_confusion || self.names[d.name as usize].ends_with(".noConfusion"))).map(|d| d.name).collect();
        for c in strays { self.decls[c as usize] = None }
        while let Some(c) = todo.pop() {
            let d = self.decls[c as usize].as_ref().unwrap();
            let value = if let Kind::Thm(v) | Kind::Def(v, _) | Kind::Opaque(v) = d.kind { Some(v) } else { None };
            for e in [Some(d.ty), value].into_iter().flatten() {
                if self.names_any(e, |k| loose[k as usize]) { for u in self.constants(e) { if std::mem::take(&mut loose[u as usize]) { todo.push(u) } } }
            }
        }
        for m in &mut self.modules[first..] { m.decls.retain(|&c| !loose[c as usize]) }
        for (c, _) in loose.iter().enumerate().filter(|p| *p.1) { self.decls[c] = None }
    }
    /// Joins the constants of base/notation whose terms the dump can read; placed: it stands behind the last constant that it names.
    pub fn join_notes(&mut self, path: &str, want: &[(&str, bool)]) {
        let f = Env::read(path);
        let map: Vec<Name> = f.names.iter().map(|s| self.intern(s)).collect();
        let listed: Set<Name> = self.modules.iter().flat_map(|m| &m.decls).copied().collect();
        for &(n, placed) in want {
            let Some(d) = f.ids.get(n).and_then(|&c| f.decls[c as usize].as_ref()) else { eprintln!("note {n}: not in the dump"); continue };
            let (Kind::Thm(v) | Kind::Def(v, _)) = d.kind else { continue };
            let uses: Vec<Name> = f.constants(d.ty).into_iter().chain(f.constants(v)).map(|c| map[c as usize]).collect();
            if uses.iter().any(|&c| self.decls[c as usize].is_none() || !listed.contains(&c) && !self.names[c as usize].starts_with("Tr")) { continue }
            let module = uses.iter().map(|&c| self.decls[c as usize].as_ref().unwrap().module).max().unwrap_or(0);
            let (ty, w, name) = (self.copy(&f, d.ty, &map, &[]), self.copy(&f, v, &map, &[]), map[d.name as usize]);
            let kind = if let Kind::Def(_, h) = d.kind { Kind::Def(w, h) } else { Kind::Thm(w) };
            self.decls[name as usize] = Some(Decl { name, module, levels: d.levels.iter().map(|&l| map[l as usize]).collect(), ty, kind, proj: None, ..*d });
            if placed {
                let blocks: Vec<Name> = uses.iter().flat_map(|&c| self.block(c)).collect();
                let ds = &mut self.modules[module as usize].decls;
                let at = ds.iter().rposition(|c| blocks.contains(c)).map_or(0, |k| k + 1);
                ds.insert(at, name)
            }
        }
    }
    /// Puts c's block after what it uses. state: 1 on the way, 2 placed.
    fn place(&mut self, c: Name, module: u32, top: u32, state: &mut [u8], out: &mut Vec<Name>) {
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
        for u in uses { if block.len() == 1 || !block.contains(&u) { self.place(u, module, top, state, out) } }
        for x in block {
            state[x as usize] = 2;
            self.decls[x as usize].as_mut().unwrap().module = module;
            if module < top { self.modules[module as usize].decls.push(x) } else { out.push(x) }
        }
    }
    /// The types, constructors and recursors that are declared with c; c alone if it is none of these.
    pub fn block(&self, c: Name) -> Vec<Name> {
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
    fn read(path: &str) -> Env {
        use std::os::fd::AsRawFd;
        let file = std::fs::File::open(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let len = file.metadata().unwrap().len() as usize;
        let all: &'static [u8] = unsafe {
            let p = mmap(std::ptr::null_mut(), len, 1, 1, file.as_raw_fd(), 0);
            assert!(p as isize != -1, "{path}: mmap failed");
            std::slice::from_raw_parts(p, len)
        };
        let cells: &'static [Cell] = unsafe { std::slice::from_raw_parts(all.as_ptr() as *const Cell, len / 8) };
        let at = |i: usize| cells[i][0] as usize | (cells[i][1] as usize) << 32;
        assert!(len > 32 && at(0) == 0x31504d55444e4c, "{path}: not a complete dump");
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
            env.modules.push(Module { name, imports: r.list(), decls: vec![] });
        }
        env.decls.resize_with(count, || None);
        loop {
            let name = r.w();
            if name == 0 { break }
            let (module, levels, ty, f) = (r.w(), r.list(), r.w(), r.w());
            let on = |k: u32| f >> k & 1 == 1;
            let proj = on(10).then(|| ProjFn { ctor: r.w(), params: r.n(), index: r.n(), class: r.w() == 1 });
            let range = on(11).then(|| (r.w(), r.w()));
            let structural = on(12).then(|| r.w());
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
                6 => Kind::Ctor { ind: r.w(), index: r.n(), params: r.n(), fields: r.n() },
                _ => Kind::Rec(Rec {
                    all: r.list(), params: r.n(), indices: r.n(), motives: r.n(), minors: r.n(), k: r.w() == 1, ind: r.w(),
                    rules: (0..r.n()).map(|_| Rule { ctor: r.w(), fields: r.n(), rhs: r.w() }).collect(),
                }),
            };
            let red = [Red::Reducible, Red::InstanceReducible, Red::ImplicitReducible, Red::Semireducible, Red::Irreducible][(f & 15) as usize];
            env.decls[name as usize] = Some(Decl {
                name, module, levels, ty, kind, red, instance: on(4), class: on(5), matcher: on(6), aux_rec: on(7), no_confusion: on(8),
                proj, range, structural, wf: on(9),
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
    /// About the number of nodes of a raw term. O(1).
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
    /// The constants that a raw term names, each once.
    pub fn constants(&self, e: Raw) -> Vec<Name> {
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
    /// The level parameters as the text names them from the left, a constant's levels in the order that it has.
    pub fn levels_as_read(&self, e: Raw, order: &dyn Fn(Name) -> Vec<usize>) -> Vec<Name> {
        fn go(s: &[Cell], i: usize, r: &mut Vec<Name>, fuel: &mut u32, order: &dyn Fn(Name) -> Vec<usize>) {
            if *fuel == 0 { return }
            *fuel -= 1;
            let (tag, a) = split(s[i]);
            match tag {
                LPARAM => if !r.contains(&a) { r.push(a) },
                SORT | LSUCC => go(s, a as usize, r, fuel, order),
                APP | PI | LAM | LMAX | LIMAX => { go(s, a as usize, r, fuel, order); go(s, s[i][1] as usize, r, fuel, order) }
                CONST => { let l = s[i][1] as usize; let ls = &flat(&s[l..])[1..=split(s[l]).1 as usize]; for k in order(a) { go(s, ls[k] as usize, r, fuel, order) } }
                _ => {}
            }
        }
        let (s, mut r) = (self.segment(e), vec![]);
        let mut i = s[0][0] as usize;
        while split(s[i]).0 == PI { go(s, split(s[i]).1 as usize, &mut r, &mut 300, order); i = s[i][1] as usize }
        go(s, i, &mut r, &mut 300, order);
        r
    }
    /// A hash of a raw term that names of bound variables and levels don't move. of: what stands for a constant, or None for a theorem: a proof counts as one mark.
    /// mute: for each constant, a bit for each argument that counts as one mark too.
    pub fn mark(&self, e: Raw, levels: &[Name], mute: &[u64], of: &mut dyn FnMut(Name) -> Option<u64>) -> u64 {
        const PROOF: u64 = 1;
        let mix = |xs: &[u64]| xs.iter().fold(0xcbf29ce484222325u64, |h, &x| ((h ^ x).wrapping_mul(0x9e3779b97f4a7c15)).rotate_left(29)) | 2;
        let s = self.segment(e);
        let (mut h, mut rest, mut i) = (vec![0u64; s.len()], vec![0u64; s.len()], 1);
        while i < s.len() {
            let ((tag, a), b) = (split(s[i]), s[i][1]);
            let (t, m) = (tag as u64, |k: u32| h[k as usize]);
            h[i] = match tag {
                APP => { rest[i] = rest[a as usize] >> 1; if m(a) == PROOF { PROOF } else { mix(&[t, m(a), if rest[a as usize] & 1 == 1 { PROOF } else { m(b) }]) } }
                CONST => { rest[i] = mute.get(a as usize).copied().unwrap_or(0); of(a).map_or(PROOF, |c| mix(&[t, c, m(b)])) }
                LAM if m(b) == PROOF => PROOF,
                LAM => mix(&[t, m(a), m(b)]),
                PI => mix(&[t, m(a), m(b), s[i + 1][1] as u64]),
                LET => mix(&[t, m(a), m(b), m(s[i + 1][0])]),
                PROJ => mix(&[t, m(a), s[i + 1][0] as u64]),
                SORT | LSUCC => mix(&[t, m(a)]),
                LMAX | LIMAX => mix(&[t, m(a), m(b)]),
                LPARAM => mix(&[t, levels.iter().position(|&l| l == a).map_or(99, |k| k as u64)]),
                LIST => mix(&flat(&s[i..])[1..=a as usize].iter().map(|&k| m(k)).collect::<Vec<_>>()),
                _ => mix(&flat(&s[i..i + width(tag, a)]).iter().map(|&w| w as u64).collect::<Vec<_>>()),
            };
            i += width(tag, a);
        }
        h[s[0][0] as usize]
    }
    pub fn has_let(&self, e: Raw) -> bool {
        let (s, mut i) = (self.segment(e), 1);
        while i < s.len() { let (tag, a) = split(s[i]); if tag == LET { return true } i += width(tag, a) }
        false
    }
    /// The names of all binders in a raw term.
    pub fn bound(&self, e: Raw) -> Vec<Name> {
        let s = self.segment(e);
        let (mut r, mut i) = (vec![], 1);
        while i < s.len() {
            let (tag, a) = split(s[i]);
            if tag == LAM || tag == PI { r.push(s[i + 1][0]) } else if tag == LET { r.push(s[i + 1][1] & 0x7fff_ffff) }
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
pub fn named_in(s: &[Cell]) -> Vec<Name> {
    let (mut r, mut i) = (vec![], 1);
    while i < s.len() { let (tag, a) = split(s[i]); if tag == CONST { r.push(a) } i += width(tag, a) }
    r
}
/// Lean or a deriving handler made it for programs, printing or tactics: the library has it only where something names it.
pub fn incidental(c: Name) -> bool {
    let (s, d) = (show(c), decl(c));
    if matches!(d.kind, Kind::Ind(_) | Kind::Ctor { .. } | Kind::Rec(_)) { return false }
    let last = s.split("._@.").next().unwrap().rsplit('.').next().unwrap();
    let numbered = |p: &str| last.strip_prefix(p).is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit() || b == b'_'));
    last.starts_with('_') || crate::derive::element(c) || matches!(last, "ofNat" | "ofNat_ctorIdx") && d.range.is_none() || s.contains("._@.") && d.range.is_none() || d.matcher || d.aux_rec || d.no_confusion || numbered("eq_") || numbered("match_") || numbered("hcongr_") || numbered("congr_eq_")
        || matches!(last, "wrapped" | "definition" | "eq_def" | "eq_unfold" | "congr_simp" | "noConfusionType" | "ctorIdx" | "toCtorIdx" | "ctorElim" | "ctorElimType" | "sizeOf_spec" | "splitter" | "go" | "repr" | "hash" | "induct" | "fun_cases" | "elim" | "inj" | "injEq" | "eq") && d.range.is_none()
        || d.instance && env().constants(d.ty).iter().any(|&k| matches!(show(k), "Repr" | "ToString" | "Hashable" | "Lean.ToExpr" | "Lean.ToJson" | "Lean.FromJson" | "Std.ToFormat" | "Lean.ToMessageData" | "SizeOf" | "Lean.Quote" | "ReprAtom" | "Plausible.SampleableExt" | "Plausible.Shrinkable" | "Plausible.Arbitrary" | "Plausible.Testable"))
}
/// Another name of a theorem, for dot notation or deprecated: in the library a use of it is a use of that theorem.
#[inline] pub fn alias(c: Name) -> bool { env().aliases.get(c as usize).copied().unwrap_or(false) }
impl Env {
    /// The theorem that c passes its arguments to.
    pub fn target(&self, c: Name) -> Option<Name> {
        let Kind::Thm(v) = self.decls[c as usize].as_ref()?.kind else { return None };
        let s = self.segment(v);
        if s.len() > 120 { return None }
        let mut i = s[0][0] as usize;
        if self.binders(v).len() > self.binders(self.decls[c as usize].as_ref()?.ty).len() { return None }
        while split(s[i]).0 == LAM { i = s[i][1] as usize }
        while split(s[i]).0 == APP { i = split(s[i]).1 as usize }
        let (CONST, t) = split(s[i]) else { return None };
        let thm = |k: Name| matches!(&self.decls[k as usize], Some(Decl { kind: Kind::Thm(_), .. }));
        let own = self.constants(self.decls[c as usize].as_ref()?.ty);
        (thm(t) && self.decls[t as usize].as_ref()?.range.is_some() && self.constants(v).iter().all(|&k| k == t || own.contains(&k) || !thm(k) && !matches!(self.decls[k as usize].as_ref().map(|d| &d.kind), Some(Kind::Ctor { .. })))).then_some(t)
    }
    pub fn find_aliases(&mut self) {
        let old: Set<&str> = include_str!("../base/UNUSED.txt").lines().chain(include_str!("../base/DEPRECATED.txt").lines()).collect();
        let dot = |c: usize| ["LE.le.", "LT.lt.", "GE.ge.", "GT.gt.", "Eq.", "Ne."].iter().any(|p| self.names[c].starts_with(p))
            && self.decls[c].as_ref().is_some_and(|d| !self.modules[d.module as usize].name.starts_with("Init."));
        // a name for dot notation speaks of what its theorem speaks of
        let said = |c: Name| self.constants(self.decls[c as usize].as_ref().unwrap().ty).into_iter().collect::<Set<Name>>();
        self.aliases = (0..self.names.len()).map(|c| (dot(c) || old.contains(&*self.names[c])) && self.target(c as Name).is_some_and(|t| old.contains(&*self.names[c]) || said(t) == said(c as Name))).collect();
    }
}
/// It stands in a module for tactics or programs, or is deprecated and unused (base/UNUSED.txt): the library has it only where something names it.
pub fn support(c: Name) -> bool {
    if alias(c) { return true }
    static UNUSED: std::sync::LazyLock<Set<Name>> = std::sync::LazyLock::new(|| include_str!("../base/UNUSED.txt").lines().filter_map(find).collect());
    if UNUSED.contains(&c) || show(c).contains(".Simps.") || show(c).contains(".simps.") { return true }
    let d = decl(c);
    if d.instance || matches!(d.kind, Kind::Def(..)) && d.red != Red::Semireducible {
        let s = env().segment(d.ty);
        let mut i = s[0][0] as usize;
        while split(s[i]).0 == PI { i = s[i][1] as usize }
        while split(s[i]).0 == APP { i = split(s[i]).1 as usize }
        let k = if split(s[i]).0 == CONST { show(split(s[i]).1) } else { "" };
        if k.starts_with("Lean.") && !k.ends_with(".LawfulOfScientific") && !k.ends_with(".PowIdentity") || k.starts_with("Mathlib.Tactic.") || k.starts_with("Mathlib.Meta.") || matches!(k, "Trans" | "Coe" | "CoeTC" | "CoeHTCT" | "CoeOut" | "CoeOTC" | "CoeHead" | "CoeTail" | "CoeDep" | "CoeT" | "CoeFun" | "CoeSort" | "CanLift") { return true }
    }
    const PLAIN: &str = "Init.Prelude Init.Core Init.SimpLemmas Init.PropLemmas Init.Classical Init.ByCases Init.WF Init.Ext Init.Data.Nat Init.Data.Int Init.Data.List Init.Data.Fin Init.Data.Option Init.Data.Function Init.Data.Ord Init.Data.Order Init.Data.Prod Init.Data.Sum Init.Data.Bool Init.Data.Subtype Init.Data.Rat Init.Data.Zero Init.Data.NeZero Init.Data.Cast Init.Data.ULift Init.Data.PLift Init.Data.BEq Batteries.Logic Batteries.Data.List Batteries.Data.Nat Batteries.Data.Fin Batteries.Data.Int Batteries.Data.Rat Batteries.Classes";
    const NOT: &str = "Linear Internal Simproc Control ControlImpl Impl ToString Repr Monadic ToArray ToArrayImpl UInt SInt BitVec String Array Vector Package Cooper OfNat";
    let m = &env().modules[decl(c).module as usize].name;
    let under = |p: &str| m.strip_prefix(p).is_some_and(|r| r.is_empty() || r.starts_with('.'));
    if "Mathlib.Tactic Mathlib.Util Mathlib.Lean Mathlib.Testing Lean Std Aesop Qq Plausible ProofWidgets ImportGraph LeanSearchClient".split(' ').any(under) { return true }
    (under("Init") || under("Batteries")) && (!PLAIN.split(' ').any(under) || NOT.split(' ').any(|p| m.split('.').any(|x| x == p)))
}
/// It abbreviates a class, perhaps behind arrows.
pub fn class_alias(c: Name) -> bool {
    let Kind::Def(v, _) = decl(c).kind else { return false };
    let s = env().segment(v);
    let mut i = s[0][0] as usize;
    while matches!(split(s[i]).0, LAM | PI) { i = s[i][1] as usize }
    while split(s[i]).0 == APP { i = split(s[i]).1 as usize }
    split(s[i]).0 == CONST && { let k = split(s[i]).1; decl(k).class || marked(decl(k)) && class_alias(k) }
}
static SHUT: OnceLock<Set<Name>> = OnceLock::new();
/// Shut whatever Lean's marks say.
pub fn shut(c: Name) -> bool { SHUT.get().is_some_and(|s| s.contains(&c)) }
pub fn marked(d: &Decl) -> bool {
    matches!(d.kind, Kind::Def(..)) && !shut(d.name) && (matches!(d.red, Red::Reducible | Red::InstanceReducible | Red::ImplicitReducible) || matches!(d.kind, Kind::Def(_, Hint::Abbrev))
        || d.instance || d.matcher || d.aux_rec || d.no_confusion || d.proj.is_some())
}
impl Cx {
    /// A closed term as cells. prefix names its first binders. rename: level parameters become u_1, u_2, … in the order of levels, which grows.
    pub fn export(&self, e: E, prefix: &[(Name, Bi)], levels: &mut Vec<Name>, rename: bool) -> Vec<Cell> {
        struct X<'a> { c: &'a Cx, o: Vec<Cell>, es: Map<E, u32>, ls: Map<L, u32>, lists: Map<Ls, u32>, levels: &'a mut Vec<Name>, rename: bool }
        impl X<'_> {
            fn put(&mut self, tag: u32, a: u32, rest: &[u32]) -> u32 {
                let mut w = vec![tag << 28 | a];
                w.extend(rest);
                w.resize(width(tag, a) * 2, 0);
                self.o.extend(w.chunks(2).map(|c| [c[0], c[1]]));
                (self.o.len() - w.len() / 2) as u32
            }
            fn level(&mut self, l: L) -> u32 {
                if let Some(&r) = self.ls.get(&l) { return r }
                let r = match self.c.ln(l) {
                    LN::Zero => self.put(LZERO, 0, &[]),
                    LN::Succ(a) => { let a = self.level(a); self.put(LSUCC, a, &[]) }
                    LN::Max(a, b) => { let (a, b) = (self.level(a), self.level(b)); self.put(LMAX, a, &[b]) }
                    LN::IMax(a, b) => { let (a, b) = (self.level(a), self.level(b)); self.put(LIMAX, a, &[b]) }
                    LN::Param(p) => {
                        if !self.levels.contains(&p) { self.levels.push(p) }
                        let k = self.levels.iter().position(|&x| x == p).unwrap();
                        self.put(LPARAM, if self.rename { env().ids[&format!("u_{}", k + 1)] } else { p }, &[])
                    }
                };
                self.ls.insert(l, r);
                r
            }
            fn go(&mut self, e: E, prefix: &[(Name, Bi)]) -> u32 {
                if prefix.is_empty() { if let Some(&r) = self.es.get(&e) { return r } }
                let r = match self.c.n(e) {
                    N::Var(k) => self.put(VAR, k, &[]),
                    N::Sort(l) => { let l = self.level(l); self.put(SORT, l, &[]) }
                    N::Const(c, ls) => {
                        let l = match self.lists.get(&ls) { Some(&l) => l, None => { let xs: Vec<u32> = self.c.ls(ls).iter().map(|&l| self.level(l)).collect(); let l = self.put(LIST, xs.len() as u32, &xs); self.lists.insert(ls, l); l } };
                        self.put(CONST, c, &[l])
                    }
                    N::App(f, x) => { let (f, x) = (self.go(f, &[]), self.go(x, &[])); self.put(APP, f, &[x]) }
                    N::Lam(a, b) | N::Pi(a, b) => {
                        let (n, k) = prefix.first().or(self.c.binder.get(&e)).copied().unwrap_or((env().ids["x"], Bi::Explicit));
                        let (a, b) = (self.go(a, &[]), self.go(b, prefix.get(1..).unwrap_or(&[])));
                        self.put(if matches!(self.c.n(e), N::Lam(..)) { LAM } else { PI }, a, &[b, n, k as u32])
                    }
                    N::Let(a, v, b) => { let n = self.c.binder.get(&e).map_or(env().ids["x"], |b| b.0); let (a, v, b) = (self.go(a, &[]), self.go(v, &[]), self.go(b, &[])); self.put(LET, a, &[v, b, n]) }
                    N::Proj(s, i, x) => { let x = self.go(x, &[]); self.put(PROJ, x, &[s, i]) }
                    N::Nat(n) => { let mut w: Vec<u32> = match &self.c.nats[n as usize] { crate::big::Big::S(x) => vec![*x], crate::big::Big::L(v) => v.clone() }.iter().flat_map(|&x| [x as u32, (x >> 32) as u32]).collect(); while w.last() == Some(&0) { w.pop(); } self.put(NAT, w.len() as u32, &w) }
                    N::Str(s) => { let b = self.c.strs[s as usize].as_bytes(); let w: Vec<u32> = b.chunks(4).map(|c| { let mut x = [0; 4]; x[..c.len()].copy_from_slice(c); u32::from_le_bytes(x) }).collect(); self.put(STR, b.len() as u32, &w) }
                    _ => crate::fail!("seal", "a local is left"),
                };
                if prefix.is_empty() { self.es.insert(e, r); }
                r
            }
        }
        let mut x = X { c: self, o: vec![[0, 0]], es: Map::default(), ls: Map::default(), lists: Map::default(), levels, rename };
        let r = x.go(e, prefix);
        x.o[0] = [r, x.o.len() as u32];
        x.o
    }
    /// A hash of cells that goes by the constants' texts and not by binders' names.
    pub fn shape_hash(&self, s: &[Cell]) -> u64 {
        let (mut h, mut i) = (0xcbf29ce484222325u64, 1);
        let mut mix = |x: u64| h = (h ^ x).wrapping_mul(0x100000001b3).rotate_left(23);
        let text = |n: Name| show(n).bytes().fold(7u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
        while i < s.len() {
            let (tag, a) = split(s[i]);
            match tag {
                CONST | LPARAM => { mix(tag as u64); mix(text(a)); mix(s[i][1] as u64) }
                PROJ => { mix(s[i][0] as u64); mix(text(s[i][1])); mix(s[i + 1][0] as u64) }
                LAM | PI => { mix(s[i][0] as u64); mix(s[i][1] as u64) }
                LET => { mix(s[i][0] as u64); mix(s[i][1] as u64); mix(s[i + 1][0] as u64) }
                _ => for c in &s[i..i + width(tag, a)] { mix(c[0] as u64); mix(c[1] as u64) },
            }
            i += width(tag, a);
        }
        h
    }
    /// A raw term with its level parameters replaced (one that params lacks stays). mdata, optParam, autoParam, outParam and semiOutParam
    /// are gone already. Records each binder's name in self.binder, where none is recorded; a 'have' is a Let of kind Implicit.
    pub fn import(&mut self, e: Raw, params: &[Name], levels: &[L]) -> E {
        let s = env().segment(e);
        let (mut memo, mut put) = (vec![0u32; s.len()], vec![false; s.len()]);
        let mut i = 1;
        while i < s.len() {
            let (tag, a) = split(s[i]);
            let b = s[i][1];
            let m = |k: u32| memo[k as usize];
            let r = match tag {
                APP if put[a as usize] => { let r = self.beta(m(a), &[m(b)]); put[i] = matches!(self.n(r), N::Lam(..)); r }
                APP => self.mk(N::App(m(a), m(b))),
                VAR => self.mk(N::Var(a)),
                CONST if alias(a) => {
                    let (d, ls) = (decl(a), self.ls(m(b)));
                    let Kind::Thm(v) = d.kind else { unreachable!() };
                    let r = self.import(v, &d.levels, &ls);
                    put[i] = matches!(self.n(r), N::Lam(..));
                    r
                }
                CONST => self.mk(N::Const(a, m(b))),
                SORT => self.mk(N::Sort(m(a))),
                LAM | PI => {
                    let r = self.mk(if tag == LAM { N::Lam(m(a), m(b)) } else { N::Pi(m(a), m(b)) });
                    self.binder.entry(r).or_insert((s[i + 1][0], bi(s[i + 1][1])));
                    if self.naming { self.named.entry(r).or_insert(s[i + 1][0]); }
                    r
                }
                LET => {
                    let r = self.mk(N::Let(m(a), m(b), m(s[i + 1][0])));
                    self.binder.entry(r).or_insert((s[i + 1][1] & 0x7fff_ffff, bi(s[i + 1][1] >> 31)));
                    if self.naming { self.named.entry(r).or_insert(s[i + 1][1] & 0x7fff_ffff); }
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
    /// The distinct constants at their levels and the distinct levels of Sorts in a raw term, which is not imported.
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
    /// max, with the simplifications of Lean's mk_max.
    pub fn join(&mut self, a: L, b: L) -> L {
        if a == b || self.ln(b) == LN::Zero { return a }
        if self.ln(a) == LN::Zero { return b }
        if let LN::Max(x, y) = self.ln(b) { if x == a || y == a { return b } }
        if let LN::Max(x, y) = self.ln(a) { if x == b || y == b { return a } }
        let ((x, i), (y, j)) = (self.offset(a), self.offset(b));
        if x == y { return if i > j { a } else { b } }
        self.lmk(LN::Max(a, b))
    }
    /// imax, with the simplifications of Lean's mk_imax.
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
