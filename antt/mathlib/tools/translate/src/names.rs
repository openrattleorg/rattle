// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! AnTT names for Lean's constants, binders, fields and modules. The constants are named once, before the translation starts.
//! The text mentions globals without their modules, so each constant gets a name of its own: List.cons_append is List-cons-append.
use crate::env::*;
use crate::level::{self, ItemId};
use crate::term::*;
use crate::util::*;
use std::sync::{OnceLock, RwLock};

/// antt's reserved words and signs.
const KEYWORDS: &str = "data record deriving module where use mod pub package open as unfoldable abbrev axiom unfold unfolding ruleset mutual infix infixl infixr elim let in do λ Type 𝕀 𝔽 coe fcoe tcoe hcom com instance pattern syntax → × ↦ = | : [ ] ← ⊔ ∀ ∧ ∨ _";
/// The names of antt's Prim, which every module sees.
const PRIM: &str = "rw rw⁻¹ simp search grw cc omega grind grind_qf hlevel assumption reify first_of cap V vin vproj in_s out_s Id refl J tr J' coerced Unit tt IsProp IsSet ⊥ absurd ¬◌ Dec yes no Discrete ∥◌∥₁ ∣◌∣₁ squash₁ ∥∥₁_rec Path";
/// No constant and no binder takes these names.
const KEPT: &str = "ml std native Prim Lib some none inl inr true false zero suc nil cons lt eq gt sym ap subst U El Ω at only with out dec enc eqv dite iff_of_true out_eq";
/// Words that don't name a function inside a lemma's name.
const STOP: &str = "left right of iff self comm assoc cancel symm trans refl mono pos nonneg neg' apply def ext congr inj rec cases induction to from on at by with and or not if then else aux lemma prime' le' mk elim intro val prop cast' id' spec injective surjective bijective same ne' eq' nil' is has exists forall unique imp true false lt' strict anti total antisymm irrefl asymm rfl simp norm' top' bot' get set' fun apply' coe' ind rev mp mpr left' right' base step lift' trichotomy wf a b c d e f g h i j k l m n p q r s t u v w x y z";
/// Words that do, beside the names of Lean's definitions.
const FNS: &str = "eq ne le lt ge gt mem subset dvd add mul one zero sub div neg inv pow smul sup inf top bot";
/// Words that binders take, so no constant is shortened to them.
const COMMON: &str = "motive minor major value state index start stop first second third other result input output bound limit carrier proof order scale shift count length degree weight domain source target center radius point basis field group space cover chain heq inst this";

#[derive(Default)]
pub struct Names {
    /// By Lean's name, and empty if that is no constant.
    own: Vec<String>,
    taken: Set<String>,
    keywords: Set<&'static str>,
    /// The module of each name that is written by hand.
    homes: Map<String, String>,
    ctors: Set<String>,
    by_name: Map<String, Name>,
    /// The names that `item` has made, each with its constant.
    parts: RwLock<Map<String, Name>>,
    modules: Vec<String>,
}
static NAMES: OnceLock<Names> = OnceLock::new();
/// base is the folder with NAMES.tsv and src.
pub fn init(base: &str) { let _ = NAMES.set(Names::build(base)); }
pub fn names() -> &'static Names { NAMES.get().unwrap() }

fn components(s: &str) -> Vec<&str> {
    let (mut r, mut from, mut quoted) = (vec![], 0, false);
    for (i, c) in s.char_indices() {
        match c { '«' => quoted = true, '»' => quoted = false, '.' if !quoted => { r.push(&s[from..i]); from = i + 1 } _ => {} }
    }
    r.push(&s[from..]);
    r
}
/// The components that the author wrote, without the private prefix and the macro scopes.
fn user(s: &str) -> Vec<&str> {
    let mut c = components(s);
    if c[0] == "_private" { if let Some(i) = c.iter().position(|&x| x == "«0»" || x == "0") { c.drain(..=i); } }
    if let Some(i) = c.iter().position(|&x| x == "_@") { c.truncate(i.max(1)) }
    c
}
/// s without the characters that antt doesn't allow in a name, and with an x in front if it can't begin a name.
fn clean(s: &str) -> String {
    let s: String = s.chars().filter(|c| !"«»✝".contains(*c)).map(|c| {
        let odd = "(){}⦃⦄.;,@\"◌-".contains(c) || c.is_whitespace() || c.is_control()
            || matches!(c as u32, 0x590..=0x8ff | 0x200b..=0x200f | 0x2028..=0x202e | 0x2060..=0x206f | 0xfb1d..=0xfdff | 0xfe00..=0xfe0f | 0xfe70..=0xfeff | 0xad);
        if odd { '_' } else if c == '′' { '\'' } else { c }
    }).collect();
    if s.starts_with(|c: char| c.is_ascii_digit() || c == '?' || c == '\'' || c == '!') || s.starts_with("b'") && s.len() > 2 { format!("x{s}") } else { s }
}
fn snake(s: &str) -> String {
    let cs: Vec<char> = s.chars().collect();
    let mut o = String::new();
    for (i, &c) in cs.iter().enumerate() {
        if c.is_ascii_uppercase() {
            let low = i > 0 && (cs[i - 1].is_ascii_lowercase() || cs[i - 1].is_ascii_digit());
            let next = i > 0 && i + 1 < cs.len() && cs[i - 1].is_ascii_uppercase() && cs[i + 1].is_ascii_lowercase();
            if low || next { o.push('_') }
            o.push(c.to_ascii_lowercase())
        } else { o.push(c) }
    }
    o
}
fn capital(s: &str) -> String { let mut c = s.chars(); match c.next() { Some(x) => format!("{}{}", x.to_ascii_uppercase(), c.as_str()), None => String::new() } }
/// A word that names a type gets a capital, and the others get snake case. A dash joins two words that both name a type or a function.
fn restyle(types: &Set<String>, fns: &Set<String>, stop: &Set<&str>, s: &str) -> String {
    let (mut o, mut prev) = (String::new(), false);
    for (i, w) in s.split('_').enumerate() {
        let core = w.trim_end_matches('\'');
        let ty = core.chars().any(|c| c.is_ascii_uppercase()) && types.contains(&capital(core)) && !(fns.contains(core) && core.starts_with(|c: char| c.is_ascii_lowercase()));
        let name = ty || fns.contains(core) && !stop.contains(core);
        if i > 0 { o.push(if prev && name { '-' } else { '_' }) }
        o.push_str(&if ty { capital(w) } else { snake(w) });
        prev = name;
    }
    o
}
/// s with so many digits of a hash of c's whole name.
fn hashed(c: Name, s: &str, digits: usize) -> String {
    let h = show(c).bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    format!("{s}-{}", &format!("{:016x}", h.rotate_left(29))[..digits])
}
fn antt_files(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(r) = std::fs::read_dir(d) else { return };
    let mut v: Vec<_> = r.flatten().map(|e| e.path()).collect();
    v.sort();
    for p in v { if p.is_dir() { antt_files(&p, out) } else if p.extension().is_some_and(|x| x == "antt") { out.push(p) } }
}

impl Names {
    /// Notes the names that the base's open modules declare, and then those that they import from other modules.
    fn scan(&mut self, base: &str) {
        let src = std::path::Path::new(base).join("src");
        let (mut files, mut brought) = (vec![], vec![]);
        antt_files(&src.join("Base"), &mut files);
        for f in files {
            let m = format!("ml.{}", f.strip_prefix(&src).unwrap().with_extension("").to_str().unwrap().replace('/', "."));
            if !crate::base::open_module(&m) { continue }
            let text = std::fs::read_to_string(&f).unwrap();
            let mut lines = text.lines().peekable();
            while let Some(l) = lines.next() {
                let w: Vec<&str> = l.split_whitespace().collect();
                if w.is_empty() || w[0].starts_with("--") { continue }
                let k = w.iter().take_while(|x| matches!(**x, "instance" | "pattern" | "unfoldable" | "abbrev" | "axiom" | "pub")).count();
                if w.get(k) == Some(&"from") && w.get(k + 2) == Some(&"use") {
                    let mut list = w[k + 3..].join(" ");
                    while let Some(more) = lines.next_if(|x| x.starts_with(' ')) { list.push_str(more) }
                    if !crate::base::open_module(w[k + 1]) {
                        brought.extend(list.split(',').map(str::trim).filter(|x| !x.is_empty()).map(|x| (x.to_string(), w[k + 1].to_string())));
                    }
                } else if k > 0 && w[k - 1] == "pub" && w.len() > k + 1 && w[k] != "use" && !l.starts_with(' ') {
                    let name = if matches!(w[k], "data" | "record") { w[k + 1] } else { w[k] };
                    self.homes.entry(name.into()).or_insert(m.clone());
                }
            }
        }
        for (x, m) in brought { self.homes.entry(x).or_insert(m); }
    }
    /// The names that are taken from the start, and the Lean names of the constants that the base stands for.
    fn of_base(base: &str) -> (Names, Set<String>) {
        let mut n = Names { keywords: KEYWORDS.split(' ').collect(), ..Default::default() };
        let mut in_base: Set<String> = Set::default();
        n.ctors.insert("∣◌∣₁".into());
        for l in std::fs::read_to_string(format!("{base}/NAMES.tsv")).unwrap_or_default().lines().skip(1) {
            let w: Vec<&str> = l.split('\t').collect();
            if w.len() > 4 && w[1] == "generic" && w[2] == "main" { in_base.insert(w[0].into()); }
            if w.get(7) == Some(&"con") { n.ctors.insert(w[3].into()); }
            if w.len() > 4 && w[2] != "fields" { n.homes.entry(w[3].into()).or_insert(w[4].into()); }
        }
        n.scan(base);
        for x in PRIM.split(' ') { n.homes.entry(x.into()).or_insert("Prim".into()); }
        for x in n.homes.keys() {
            n.taken.insert(x.clone());
            if x.contains('◌') { for p in x.split('◌').filter(|p| !p.is_empty()) { n.taken.insert(p.into()); } }
        }
        for x in KEYWORDS.split(' ').chain(KEPT.split(' ')) { n.taken.insert(x.into()); }
        (n, in_base)
    }
    fn build(base: &str) -> Names {
        let (mut n, in_base) = Names::of_base(base);
        let e = env();
        n.own = vec![String::new(); e.names.len()];
        let (mut types, mut fns): (Set<String>, Set<String>) = (Set::default(), FNS.split(' ').map(String::from).collect());
        let every: Vec<Name> = e.modules.iter().flat_map(|m| m.decls.iter().copied()).collect();
        let mut all = every.clone();
        all.sort_by(|&a, &b| (show(a).starts_with("_private"), show(a).len(), show(a)).cmp(&(show(b).starts_with("_private"), show(b).len(), show(b))));
        let mut is_type = vec![false; e.names.len()];
        let mut cx = Cx::default();
        for &c in &all {
            let d = decl(c);
            if matches!(d.kind, Kind::Thm(_)) { continue }
            if cx.nodes.len() > 2_000_000 { cx = Cx::default() }
            let mut t = cx.import(d.ty, &[], &[]);
            while let N::Pi(_, b) = cx.n(t) { t = b }
            is_type[c as usize] = matches!(cx.n(t), N::Sort(_));
            if d.range.is_none() { continue }
            let s = clean(user(show(c)).last().unwrap());
            if is_type[c as usize] { types.insert(capital(&s)); } else if !d.instance { fns.insert(s); }
        }
        let stop: Set<&str> = STOP.split(' ').collect();
        let common: Set<&str> = COMMON.split(' ').collect();
        let word = |c: Option<Name>, s: &str| if c.is_some_and(|c| is_type[c as usize]) { capital(s) } else { restyle(&types, &fns, &stop, s) };
        // The short name leaves out a namespace that is neither a constant nor a word for a type.
        let compose = |full: bool, c: Name| -> String {
            let cs = user(show(c));
            let mut o: Vec<String> = vec![];
            for i in 0..cs.len() {
                let s = clean(cs[i]);
                if i + 1 == cs.len() { o.push(word(Some(c), &s)); break }
                match find(&cs[..=i].join(".")) {
                    Some(p) => o.push(word(Some(p), &s)),
                    None => if full || types.contains(&s) { o.push(s) },
                }
            }
            o.join("-")
        };
        let written = |c: Name| { let d = decl(c); d.range.is_some() && !user(show(c)).last().unwrap().starts_with('_') || matches!(d.kind, Kind::Ctor { .. } | Kind::Ind(_)) };
        let short: Vec<(Name, String)> = all.iter().filter(|&&c| written(c)).map(|&c| (c, compose(false, c))).collect();
        let mut count: Map<&str, u32> = Map::default();
        for (_, s) in &short { *count.entry(s).or_insert(0) += 1 }
        let root = |c: Name| user(show(c)).len() == 1;
        // The constants in the source are named first, and of them those without a namespace.
        // For one that the base stands for, the name is only the stem of the names under it, so it isn't taken.
        for first in [true, false] {
            for (c, s) in &short {
                if root(*c) != first || !n.own[*c as usize].is_empty() { continue }
                let brief = !s.contains(['-', '_']) && (s.chars().count() < 5 || common.contains(s.as_str()) || stop.contains(s.as_str()));
                let s = if first && brief && show(*c).starts_with("_private") || show(*c).contains("._@.") { hashed(*c, &compose(true, *c), 4) }
                    else if !first && (count[s.as_str()] > 1 || brief || n.taken.contains(s)) { compose(true, *c) }
                    else { s.clone() };
                if in_base.contains(show(*c)) { n.own[*c as usize] = compose(true, *c) } else { n.give(*c, s) }
            }
        }
        // What Lean generated is named after the constant that it belongs to.
        for &c in &all {
            if !n.own[c as usize].is_empty() { continue }
            let whole = components(show(c));
            let cs = user(show(c));
            let private = whole.len() - cs.len() - whole.iter().position(|&x| x == "_@").map_or(0, |i| whole.len() - i);
            let parent = (1..cs.len()).rev().find_map(|i| {
                let p = find(&whole[..private + i].join(".")).or_else(|| find(&cs[..i].join(".")))?;
                if n.own[p as usize].is_empty() { None } else { Some((i, p)) }
            });
            let s = match parent {
                Some((i, p)) => format!("{}-{}", n.own[p as usize], cs[i..].iter().map(|x| { let x = clean(x.trim_start_matches('_')); if is_type[c as usize] { capital(&x) } else { snake(&x) } }).collect::<Vec<_>>().join("-")),
                None => compose(true, c).replace("-_", "-"),
            };
            if in_base.contains(show(c)) { n.own[c as usize] = s } else { n.give(c, s) }
        }
        for &c in &every {
            if in_base.contains(show(c)) { continue }
            n.by_name.insert(n.own[c as usize].clone(), c);
            if matches!(decl(c).kind, Kind::Ctor { ind, .. } if matches!(&decl(ind).kind, Kind::Ind(i) if i.fields.is_none() && (i.params > 0 || !decl(ind).levels.is_empty()))) { n.ctors.insert(n.own[c as usize].clone()); }
        }
        // A module with children keeps its own text in a child named Root.
        let mut parents: Set<String> = Set::default();
        for m in &e.modules { let c = components(&m.name); for i in 1..c.len() { parents.insert(c[..i].join(".")); } }
        for m in &e.modules {
            let mut c: Vec<String> = components(&m.name).iter().map(|x| { let x = clean(x); if matches!(x.as_str(), "Lib" | "Root" | "Prim" | "ml" | "std" | "native") || n.keywords.contains(x.as_str()) { x + "'" } else { x } }).collect();
            if c[0] == "Base" { c[0].push('\'') }
            if parents.contains(&m.name) { c.push("Root".into()) }
            let name = c.join(".");
            // The draft of a module is a file of its name, and link.py and check.py make a path of its parts.
            assert!(name.split('.').all(|p| !p.is_empty() && !p.contains(['/', '\\', '\0'])), "the dump's module {} has no name for a file", m.name);
            n.modules.push(name);
        }
        n
    }
    /// Names c by s, with a prime or a hash if s is taken.
    fn give(&mut self, c: Name, mut s: String) {
        if self.taken.contains(&s) {
            let primed = format!("{s}'");
            s = if decl(c).range.is_some() && !show(c).starts_with("_private") && !self.taken.contains(&primed) { primed }
                else { (4..).map(|k| hashed(c, &s, k)).find(|x| !self.taken.contains(x)).unwrap() };
        }
        self.taken.insert(s.clone());
        self.own[c as usize] = s;
    }
    /// The name of a part of an item. pattern is "" or has 0 or _ for each level. part is main, form, code, or a word to put behind a dash.
    pub fn item(&self, c: Name, pattern: &str, part: &str) -> String {
        let mut s = self.own[c as usize].clone();
        if pattern.is_empty() && matches!(part, "main" | "form") { return s }
        if !pattern.is_empty() { s.push('-'); s.extend(pattern.chars().map(|x| if x == '0' { '⁰' } else { 'ˢ' })) }
        match part { "main" | "form" => {} "code" => s.push('ᵖ'), p => { s.push('-'); s.push_str(p) } }
        while self.taken.contains(&s) { s.push('\'') }
        if !self.parts.read().unwrap().contains_key(&s) { self.parts.write().unwrap().insert(s.clone(), c); }
        s
    }
    /// A legal name for a binder, which no global or keyword has. Level parameters begin with ℓ, so a binder that does gets a prime.
    pub fn param(&self, hint: &str) -> String {
        let mut s = clean(&user(hint).join("_"));
        if s.is_empty() || s.chars().all(|c| c == '_') { s = "x".into() }
        if s.starts_with('ℓ') && s.chars().nth(1).is_some_and(|c| c != '\'') && !s.ends_with('\'') { s.push('\'') }
        while self.taken.contains(&s) { s.push('\'') }
        s
    }
    fn label(&self, field: &str) -> String {
        let mut s = snake(&clean(user(field).last().unwrap()));
        if s.is_empty() || s == "_" { s = "x".into() }
        if self.keywords.contains(s.as_str()) { s.push('\'') }
        s
    }
    /// The AnTT path of a Lean module, without the ml. in front.
    pub fn module_at(&self, m: u32) -> &str { &self.modules[m as usize] }
    /// The module that declares a global.
    pub fn home(&self, name: &str) -> Option<String> {
        if let Some(m) = self.homes.get(name) { return Some(m.clone()) }
        let c = self.by_name.get(name).copied().or_else(|| self.parts.read().unwrap().get(name).copied())?;
        Some(format!("ml.{}", self.module_at(decl(c).module)))
    }
}

pub fn is_global(s: &str) -> bool { names().taken.contains(s) }
/// The name of the code of a type so named.
pub fn code_of(x: &str) -> String { format!("c{x}") }
/// Is this a global whose type antt may fail to infer? These are the names that end in -con (translated constructors),
/// the base's constructors other than zero and suc, and the functions that stand for the constructors of Lean's types with parameters or levels.
pub fn is_ctor(s: &str) -> bool {
    let n = names();
    if n.ctors.contains(s) { return !matches!(s, "zero" | "suc") }
    if s.trim_end_matches('\'').ends_with("-con") { return true }
    s.trim_end_matches('\'').ends_with(['⁰', 'ˢ']) && n.parts.read().unwrap().get(s).is_some_and(|&c| n.ctors.contains(&n.own[c as usize]))
}
/// The labels of a structure's fields. They differ from each other and from the names that sig.rs may give its parameters.
pub fn fields(structure: Name) -> Vec<String> {
    let Kind::Ind(i) = &decl(structure).kind else { crate::fail!("names", "{} isn't an inductive type", show(structure)) };
    let raw: Vec<Name> = match &i.fields { Some(f) => f.clone(), None => env().binders(decl(i.ctors[0]).ty)[i.params..].iter().map(|b| b.0).collect() };
    let (params, mut kept) = (env().binders(decl(structure).ty), vec![]);
    for (k, b) in params.iter().enumerate() { let x = names().param(show(b.0)); kept.extend([names().param(&code_of(&x)), names().param(&format!("i{}", k + 1)), x]) }
    if params.iter().map(|b| show(b.0)).any(|s| s.starts_with('_') || s.starts_with("inst") || s.is_empty() || s.starts_with("a.")) { kept.extend(["a".into(), "h".into()]) }
    let mut r: Vec<String> = vec![];
    for f in raw { let mut s = names().label(show(f)); while r.contains(&s) || kept.contains(&s) { s.push('\'') } r.push(s) }
    r
}
pub fn field(structure: Name, i: usize) -> String { fields(structure).swap_remove(i) }
pub fn module_of(i: ItemId) -> String { format!("ml.{}", names().module_at(decl(level::item_const(i).0).module)) }
