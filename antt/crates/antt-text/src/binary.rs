// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The BINARY form of a sequence of admitted kernel items — what a checked-module artifact's body
//! holds (antt-elab's `artifact.rs`, docs/packaging.md §4.3a) in place of core text, so that
//! loading a module costs one linear pass over compact node records instead of lexing, parsing
//! and scope-checking its printed terms.
//!
//! What is encoded is exactly what the text body carried: every admitted item (definition, data
//! declaration, record) in an order a reader can admit one by one, each with its names, its
//! level parameters and ITS TERMS — for a definition the sub-DAG of the session arena reachable
//! from its type and body, for a data declaration the sub-DAG reachable from its SIGNATURE's
//! terms (`DataSig`, exactly as the kernel's `prepare_data` received it: nothing derived is stored, the
//! reader's kernel derives again), for a record its `RecordSig`. Nodes are written in the order of
//! a walk from the item's roots ([`as_written`]), numbered from 0, a child always before its parent,
//! so sharing inside an item is kept node for node and a re-loaded item has the
//! kernel's interface/body hashes of the item that was encoded (the hash encoding writes a node
//! reached twice as a back-reference: `antt_terms::trace`).
//!
//! The layout is [`antt_bytes::items`]'s.
//!
//! DECODING goes through the kernel's public front door only: names and levels are interned
//! with `Terms::name`/`Terms::level` once per file, external references are resolved once each by
//! stable name (`Globals::lookup`, `lookup_data`, a sort's constructors — the
//! lookups the text scope checker makes per occurrence), every node enters the arena through
//! `Terms::add` (whose older-children check is the structural validation), and each item is handed
//! to `Globals::prepare_*` exactly as the text front end hands it. Anything wrong with the bytes is
//! an error before the item it is in is prepared; nothing here admits anything — the caller runs
//! Phase B (`Session::load_items`). The items of a body that is read whole ([`decode`]) share their
//! equal nodes, but for those that are marked [`tag::OWN`].
//!
//! A check that uses the cache admits what it loads from it on trust, so for such a check the
//! reader and writer are
//! trusted to round-trip, which the cache's writers verify of each body they make ([`read_back`]).
//! `antt check --no-cache` reads no such bytes.

use crate::digest::Installed;
use crate::hashed::{Map, Set, TextMap};
use antt_bytes::bytes::{put_str, put_uint};
pub use antt_bytes::items::{DecodeError, MAGIC, Ref, tag};
use antt_bytes::items::{PNode, Reader, charge_name, itag, put_ref, read_pnode};
use antt_terms::Globals;
use antt_terms::data::{ConSig, DataSig, FieldSig, SortSig};
use antt_terms::globals::{DataName, DefBody, ItemRef, PreparedItem};
use antt_terms::level::{Level, LevelParam};
use antt_terms::record::RecordSig;
use antt_terms::syntax::{
    ConRef, DataId, DefId, Draft, Ix, LevelId, Name, RecordId, SortRef, Terms, Tm, TmId, Written,
};
use std::sync::Arc;

// ============================================================================ references

/// What the writer and the reader see of a session.
#[derive(Clone, Copy)]
pub struct Source<'a> {
    terms: &'a Terms,
    items: Installed<'a>,
    names: &'a Globals,
}

impl<'a> Source<'a> {
    pub fn of(g: &'a Globals) -> Source<'a> {
        let (terms, items) = (g.terms(), Installed::of(g));
        Source {
            terms,
            items,
            names: g,
        }
    }

    fn lookup(&self, name: &str) -> Option<DefId> {
        self.names.lookup(name)
    }

    fn lookup_data(&self, name: &str) -> Option<DataName> {
        self.names.lookup_data(name)
    }
}

// ============================================================================ encoding

/// Why a sequence of items cannot be encoded.
#[derive(Debug)]
pub enum NotEncodable {
    /// a term holds a metavariable (never admitted — an API misuse)
    Term(String),
    /// the caller has no `DataSig` for a data declaration it asks to encode
    NoSignature(String),
}

/// Lists of the nodes reachable from items' roots, kept under those roots, for a caller that
/// encodes and reads back the same items more than once. FOR ONE SESSION's items only: with
/// another session's they can make the encoder panic or the read-back refuse, no worse.
#[derive(Default)]
pub struct NodeLists(
    std::cell::RefCell<Map<Box<[TmId]>, Nodes>>,
    std::sync::Arc<Map<DefId, Vec<DefId>>>,
);

/// One list of nodes, shared by those who hold it.
type Nodes = std::sync::Arc<[TmId]>;

impl NodeLists {
    /// For a caller that writes these definitions by their types alone, each with the definitions with no body to which its body leads.
    pub fn leaving_out(bodies: std::sync::Arc<Map<DefId, Vec<DefId>>>) -> NodeLists {
        NodeLists(Default::default(), bodies)
    }

    fn of(&self, ts: &Terms, roots: &[TmId]) -> Nodes {
        let kept = self.0.borrow().get(roots).cloned();
        kept.unwrap_or_else(|| self.with_places(ts, roots).0)
    }

    /// [`NodeLists::of`], and the place of each node in the list.
    fn with_places(&self, ts: &Terms, roots: &[TmId]) -> (Nodes, Map<TmId, u32>) {
        if let Some(kept) = self.0.borrow().get(roots) {
            return (kept.clone(), kept.iter().copied().zip(0..).collect());
        }
        let (made, places) = as_written(ts, roots);
        let made: Nodes = made.into();
        self.0.borrow_mut().insert(roots.into(), made.clone());
        (made, places)
    }
}

/// The nodes reachable from `roots` in the order in which an item's node records are written: root after root, each node behind its children, and those from
/// left to right. It does not turn on where the nodes lie in the arena, so an item is written alike whatever it shares with other items. And the place of each.
fn as_written(ts: &Terms, roots: &[TmId]) -> (Vec<TmId>, Map<TmId, u32>) {
    let (mut places, mut written) = (Map::new(), Vec::new());
    let mut work: Vec<(TmId, bool)> = roots.iter().rev().map(|&t| (t, false)).collect();
    // (terms have no cycle, so a node that is met again has been written)
    while let Some((t, children_written)) = work.pop() {
        if children_written {
            places.insert(t, written.len() as u32);
            written.push(t);
        } else if !places.contains_key(&t) {
            work.push((t, true));
            let children = work.len();
            ts.each_child(t, &mut |c| work.push((c, false)));
            work[children..].reverse();
        }
    }
    (written, places)
}

/// Which of a definition's `nodes`, which stand [`as_written`] at `places`, get [`tag::OWN`].
fn its_own(ts: &Terms, roots: &[TmId], nodes: &[TmId], places: &Map<TmId, u32>) -> Vec<bool> {
    let (mut own, mut children) = (vec![false; nodes.len()], Vec::new());
    (roots.iter()).for_each(|root| own[places[root] as usize] = true);
    for &t in nodes {
        let a_record_type = matches!(ts.get(t), Tm::RecTy(_));
        ts.push_children_under(t, 0, &mut children);
        let bound = |&(_, binders): &(TmId, u32)| binders > 0 || a_record_type;
        (children.drain(..).filter(bound)).for_each(|(c, _)| own[places[&c] as usize] = true);
    }
    for (at, &t) in nodes.iter().enumerate() {
        let mut it = own[at];
        ts.each_child(t, &mut |c| it = it || own[places[&c] as usize]);
        own[at] = it;
    }
    own
}

/// Every term of a data signature, in the order its item lists them as roots.
fn data_roots(sig: &DataSig) -> Vec<TmId> {
    let mut roots: Vec<TmId> = sig.params.iter().map(|(_, t)| *t).collect();
    for s in &sig.sorts {
        roots.extend(s.indices.iter().map(|(_, t)| *t));
    }
    for c in &sig.cons {
        for f in &c.fields {
            match f {
                FieldSig::Ext { ty, .. } => roots.push(*ty),
                FieldSig::Rec { doms, indices, .. } => {
                    roots.extend(doms.iter().map(|(_, t)| *t));
                    roots.extend(indices.iter().copied());
                }
            }
        }
        roots.extend(c.target_indices.iter().copied());
        for (phi, m) in &c.boundary {
            roots.push(*phi);
            roots.push(*m);
        }
    }
    roots
}

/// A telescope as the arena holds it: names and types in order.
type Telescope = Vec<(Name, TmId)>;

/// An admitted record's parameter and field telescopes.
fn record_telescopes(ts: &Terms, decl: &antt_terms::record::RecordDecl) -> (Telescope, Telescope) {
    let run = |fs: antt_terms::syntax::Fields| (0..fs.len()).map(|k| ts.field(fs, k)).collect();
    (run(decl.params), run(decl.fields))
}

struct Encoder<'g> {
    g: Source<'g>,
    lists: &'g NodeLists,
    strings: Vec<String>,
    string_ix: TextMap<String, u32>,
    levels: Vec<Level>,
    level_ix: TextMap<Level, u32>,
    refs: Vec<Ref>,
    ref_ix: TextMap<Ref, u32>,
    /// the items being encoded, by session id → their position in the file
    local_defs: Map<DefId, u32>,
    local_datas: Map<DataId, u32>,
    local_records: Map<RecordId, u32>,
    /// what has been written already, by session id, with its index in `string_ix`, `level_ix` or
    /// `ref_ix`: only a first occurrence builds its name
    names_met: Map<Name, u32>,
    levels_met: Map<LevelId, u32>,
    defs_met: Map<DefId, u32>,
    sorts_met: Map<SortRef, u32>,
    cons_met: Map<ConRef, u32>,
    records_met: Map<RecordId, u32>,
}

impl<'g> Encoder<'g> {
    fn string(&mut self, s: &str) -> u32 {
        if let Some(&i) = self.string_ix.get(s) {
            return i;
        }
        let i = self.strings.len() as u32;
        self.strings.push(s.to_string());
        self.string_ix.insert(s.to_string(), i);
        i
    }
    fn name(&mut self, n: Name) -> u32 {
        if let Some(&i) = self.names_met.get(&n) {
            debug_assert_eq!(Some(&i), self.string_ix.get(&*self.g.terms.name_str(n)));
            return i;
        }
        let s = self.g.terms.name_str(n);
        let i = self.string(&s);
        self.names_met.insert(n, i);
        i
    }
    fn level_value(&mut self, l: Level) -> u32 {
        if let Some(&i) = self.level_ix.get(&l) {
            return i;
        }
        let i = self.levels.len() as u32;
        self.levels.push(l.clone());
        self.level_ix.insert(l, i);
        i
    }
    fn level(&mut self, l: LevelId) -> u32 {
        if let Some(&i) = self.levels_met.get(&l) {
            debug_assert_eq!(Some(&i), self.level_ix.get(&self.g.terms.get_level(l)));
            return i;
        }
        let v = self.g.terms.get_level(l);
        let i = self.level_value(v);
        self.levels_met.insert(l, i);
        i
    }
    fn reference(&mut self, r: Ref) -> u32 {
        if let Some(&i) = self.ref_ix.get(&r) {
            return i;
        }
        let i = self.refs.len() as u32;
        self.refs.push(r.clone());
        self.ref_ix.insert(r, i);
        i
    }
    fn def_named(&self, d: DefId) -> Ref {
        match self.local_defs.get(&d) {
            Some(&k) => Ref::LocalDef(k),
            None => Ref::Def(
                (self.g.items.def(d))
                    .expect("an admitted definition")
                    .name
                    .to_string()
                    .into(),
            ),
        }
    }
    fn def_ref(&mut self, d: DefId) -> u32 {
        if let Some(&i) = self.defs_met.get(&d) {
            debug_assert_eq!(Some(&i), self.ref_ix.get(&self.def_named(d)));
            return i;
        }
        let i = self.reference(self.def_named(d));
        self.defs_met.insert(d, i);
        i
    }
    fn sort_named(&self, s: SortRef) -> Ref {
        match self.local_datas.get(&s.data) {
            Some(&k) => Ref::LocalSort(k, s.sort),
            None => Ref::Sort(
                (self
                    .g
                    .items
                    .data(s.data)
                    .expect("an admitted declaration")
                    .sorts[s.sort as usize]
                    .name)
                    .to_string()
                    .into(),
            ),
        }
    }
    fn sort_ref(&mut self, s: SortRef) -> u32 {
        if let Some(&i) = self.sorts_met.get(&s) {
            debug_assert_eq!(Some(&i), self.ref_ix.get(&self.sort_named(s)));
            return i;
        }
        let i = self.reference(self.sort_named(s));
        self.sorts_met.insert(s, i);
        i
    }
    fn con_named(&self, c: ConRef) -> Ref {
        match self.local_datas.get(&c.data) {
            Some(&k) => Ref::LocalCon(k, c.con),
            None => {
                let decl = self.g.items.data(c.data).expect("an admitted declaration");
                let con = &decl.cons[c.con as usize];
                Ref::Con(
                    decl.sorts[con.sort as usize].name.to_string().into(),
                    con.name.to_string().into(),
                )
            }
        }
    }
    fn con_ref(&mut self, c: ConRef) -> u32 {
        if let Some(&i) = self.cons_met.get(&c) {
            debug_assert_eq!(Some(&i), self.ref_ix.get(&self.con_named(c)));
            return i;
        }
        let i = self.reference(self.con_named(c));
        self.cons_met.insert(c, i);
        i
    }
    fn record_named(&self, r: RecordId) -> Ref {
        match self.local_records.get(&r) {
            Some(&k) => Ref::LocalRecord(k),
            None => Ref::Record(
                (self.g.items.record(r))
                    .expect("an admitted record")
                    .name
                    .to_string()
                    .into(),
            ),
        }
    }
    fn record_ref(&mut self, r: RecordId) -> u32 {
        if let Some(&i) = self.records_met.get(&r) {
            debug_assert_eq!(Some(&i), self.ref_ix.get(&self.record_named(r)));
            return i;
        }
        let i = self.reference(self.record_named(r));
        self.records_met.insert(r, i);
        i
    }

    /// The N node records of the sub-DAG reachable from `roots`; returns the index map for
    /// writing the roots and signature terms after them.
    fn nodes(
        &mut self,
        out: &mut Vec<u8>,
        (roots, first): (&[TmId], usize),
        item: &str,
    ) -> Result<Map<TmId, u32>, NotEncodable> {
        let (nodes, index) = self.lists.with_places(self.g.terms, roots);
        // (a root comes after all that it reaches)
        for root in &roots[..first] {
            put_uint(out, u64::from(index[root]) + 1);
        }
        put_uint(out, nodes.len() as u64);
        // (only a definition has a first root, its type; the other items share nothing)
        let own = (first > 0).then(|| its_own(self.g.terms, roots, &nodes, &index));
        for (i, &t) in nodes.iter().enumerate() {
            let at = out.len();
            self.encode_node(out, t, i as u32, &index, item)?;
            if own.as_ref().is_none_or(|own| own[i]) {
                out[at] |= tag::OWN;
            }
        }
        Ok(index)
    }

    fn encode_node(
        &mut self,
        out: &mut Vec<u8>,
        t: TmId,
        me: u32,
        index: &Map<TmId, u32>,
        item: &str,
    ) -> Result<(), NotEncodable> {
        let ts = self.g.terms;
        // a child: its back-distance (children are earlier in the file by construction)
        let ch = |out: &mut Vec<u8>, c: TmId| {
            let ci = index[&c];
            debug_assert!(ci < me, "a child is written before its parent");
            put_uint(out, u64::from(me - ci));
        };
        macro_rules! node {
            ($tag:expr $(, $c:expr)*) => {{
                out.push($tag);
                $( ch(out, $c); )*
            }};
        }
        let args_run = |out: &mut Vec<u8>, a: antt_terms::syntax::Args| {
            put_uint(out, a.len() as u64);
            for k in 0..a.len() {
                ch(out, ts.arg(a, k));
            }
        };
        match ts.get(t) {
            Tm::Var(Ix(i)) => {
                out.push(tag::VAR);
                put_uint(out, u64::from(i));
            }
            Tm::Def(d, ls) => {
                out.push(tag::DEF);
                let r = self.def_ref(d);
                put_uint(out, u64::from(r));
                self.level_args(out, ls);
            }
            Tm::Let(x, a, d, u) => {
                out.push(tag::LET);
                let xi = self.name(x);
                put_uint(out, u64::from(xi));
                ch(out, a);
                ch(out, d);
                ch(out, u);
            }
            Tm::The(a, u) => node!(tag::THE, a, u),
            Tm::Type(l) => {
                out.push(tag::TYPE);
                let li = self.level(l);
                put_uint(out, u64::from(li));
            }
            Tm::Pi(x, a, b) => {
                out.push(tag::PI);
                let xi = self.name(x);
                put_uint(out, u64::from(xi));
                ch(out, a);
                ch(out, b);
            }
            Tm::Lam(x, b) => {
                out.push(tag::LAM);
                let xi = self.name(x);
                put_uint(out, u64::from(xi));
                ch(out, b);
            }
            Tm::App(f, u) => node!(tag::APP, f, u),
            Tm::RecTy(fs) | Tm::Rec(fs) => {
                out.push(if matches!(ts.get(t), Tm::RecTy(_)) {
                    tag::RECTY
                } else {
                    tag::REC
                });
                put_uint(out, fs.len() as u64);
                for k in 0..fs.len() {
                    let (f, a) = ts.field(fs, k);
                    let fi = self.name(f);
                    put_uint(out, u64::from(fi));
                    ch(out, a);
                }
            }
            Tm::Proj(u, f) => {
                out.push(tag::PROJ);
                ch(out, u);
                let fi = self.name(f);
                put_uint(out, u64::from(fi));
            }
            Tm::Meta(_) => {
                return Err(NotEncodable::Term(format!("{item}: a metavariable")));
            }
            Tm::DataTy(s, ls) => {
                out.push(tag::DATATY);
                let r = self.sort_ref(s);
                put_uint(out, u64::from(r));
                self.level_args(out, ls);
            }
            Tm::Con(c, a) => {
                out.push(tag::CON);
                let r = self.con_ref(c);
                put_uint(out, u64::from(r));
                args_run(out, a);
            }
            Tm::Lit(l) => {
                let lit = ts.get_lit(l);
                let ext = (self.g.items.natives.name(lit.ext))
                    .expect("an admitted literal's extension is enabled");
                out.push(tag::LIT);
                let ei = self.string(ext);
                put_uint(out, u64::from(ei));
                put_uint(out, lit.bytes.len() as u64);
                out.extend_from_slice(&lit.bytes);
            }
            Tm::Elim(s, ls) => {
                out.push(tag::ELIM);
                let r = self.sort_ref(s);
                put_uint(out, u64::from(r));
                self.level_args(out, ls);
            }
            Tm::PathCon(c, ls) => {
                out.push(tag::PATHCON);
                let r = self.con_ref(c);
                put_uint(out, u64::from(r));
                self.level_args(out, ls);
            }
            Tm::RecordTy(r, ls) => {
                out.push(tag::RECORDTY);
                let ri = self.record_ref(r);
                put_uint(out, u64::from(ri));
                self.level_args(out, ls);
            }
            Tm::IType => out.push(tag::ITYPE),
            Tm::I0 => out.push(tag::I0),
            Tm::I1 => out.push(tag::I1),
            Tm::CofType => out.push(tag::COFTYPE),
            Tm::CofEq(a, b) => node!(tag::COFEQ, a, b),
            Tm::CofAnd(a, b) => node!(tag::COFAND, a, b),
            Tm::CofOr(a, b) => node!(tag::COFOR, a, b),
            Tm::CofTop => out.push(tag::COFTOP),
            Tm::CofBot => out.push(tag::COFBOT),
            Tm::CofSym(d) => {
                out.push(tag::COFSYM);
                let r = self.def_ref(d);
                put_uint(out, u64::from(r));
            }
            Tm::PrfType(a) => node!(tag::PRFTYPE, a),
            Tm::Prf => out.push(tag::PRF),
            Tm::Bind(x, a) | Tm::ILam(x, a) | Tm::CLam(x, a) | Tm::Ext(x, a) | Tm::ExtLam(x, a) => {
                out.push(match ts.get(t) {
                    Tm::Bind(..) => tag::BIND,
                    Tm::ILam(..) => tag::ILAM,
                    Tm::CLam(..) => tag::CLAM,
                    Tm::Ext(..) => tag::EXT,
                    _ => tag::EXTLAM,
                });
                let xi = self.name(x);
                put_uint(out, u64::from(xi));
                ch(out, a);
            }
            Tm::LamP(a, b) => node!(tag::LAMP, a, b),
            Tm::ExtBody(a, b) => node!(tag::EXTBODY, a, b),
            Tm::ExtApp(a) => {
                out.push(tag::EXTAPP);
                args_run(out, a);
            }
            Tm::SubTy(a, b, c) => node!(tag::SUBTY, a, b, c),
            Tm::InS(a) => node!(tag::INS, a),
            Tm::OutS(a) => node!(tag::OUTS, a),
            Tm::Sys(a) => {
                out.push(tag::SYS);
                args_run(out, a);
            }
            Tm::Coe(a, b, c, d) => node!(tag::COE, a, b, c, d),
            Tm::FCoe(a, b, c, d) => node!(tag::FCOE, a, b, c, d),
            Tm::TCoe(a) => {
                out.push(tag::TCOE);
                args_run(out, a);
            }
            Tm::Spec(a) => {
                out.push(tag::SPEC);
                args_run(out, a);
            }
            Tm::HCom(a) => {
                out.push(tag::HCOM);
                args_run(out, a);
            }
            Tm::V(a, b, c, d) => node!(tag::V, a, b, c, d),
            Tm::VIn(a) => {
                out.push(tag::VIN);
                args_run(out, a);
            }
            Tm::VProj(a) => {
                out.push(tag::VPROJ);
                args_run(out, a);
            }
            Tm::Box(a) => {
                out.push(tag::BOX);
                args_run(out, a);
            }
            Tm::Cap(a) => {
                out.push(tag::CAP);
                args_run(out, a);
            }
        }
        Ok(())
    }

    fn level_args(&mut self, out: &mut Vec<u8>, ls: antt_terms::syntax::LevelArgs) {
        put_uint(out, ls.len() as u64);
        for k in 0..ls.len() {
            let id = self.g.terms.level_arg_id(ls, k);
            let li = self.level(id);
            put_uint(out, u64::from(li));
        }
    }
}

fn put_level(out: &mut Vec<u8>, l: &Level) {
    let (n, params) = l.summands();
    put_uint(out, n);
    put_uint(out, params.len() as u64);
    for &(p, off) in params {
        put_uint(out, u64::from(p.0));
        put_uint(out, off);
    }
}

/// Encode `items` (admitted items of `g`, in an order each comes after every item of the list it
/// mentions) as one body. `data_sig` supplies the signature each data declaration was admitted
/// from (the kernel keeps only what it derived from it). The items' own names and their external
/// references' are written as the kernel has them.
pub fn encode(
    g: &Globals,
    items: &[ItemRef],
    data_sig: &dyn Fn(DataId) -> Option<DataSig>,
) -> Result<Vec<u8>, NotEncodable> {
    encode_with(&NodeLists::default(), Source::of(g), items, data_sig)
}

/// [`encode`], reusing and adding to `lists`.
pub fn encode_with(
    lists: &NodeLists,
    g: Source<'_>,
    items: &[ItemRef],
    data_sig: &dyn Fn(DataId) -> Option<DataSig>,
) -> Result<Vec<u8>, NotEncodable> {
    let mut e = Encoder {
        g,
        lists,
        strings: Vec::new(),
        string_ix: TextMap::default(),
        levels: Vec::new(),
        level_ix: TextMap::default(),
        refs: Vec::new(),
        ref_ix: TextMap::default(),
        local_defs: Map::new(),
        local_datas: Map::new(),
        local_records: Map::new(),
        names_met: Map::new(),
        levels_met: Map::new(),
        defs_met: Map::new(),
        sorts_met: Map::new(),
        cons_met: Map::new(),
        records_met: Map::new(),
    };
    for (k, it) in items.iter().enumerate() {
        match *it {
            ItemRef::Def(d) => e.local_defs.insert(d, k as u32),
            ItemRef::Data(x) => e.local_datas.insert(x, k as u32),
            ItemRef::Record(r) => e.local_records.insert(r, k as u32),
        };
    }
    let ts = g.terms;
    // items first (they discover the tables), into their own buffer
    let mut body: Vec<u8> = Vec::new();
    put_uint(&mut body, items.len() as u64);
    for it in items {
        match *it {
            ItemRef::Def(d) => {
                let def = g.items.def(d).expect("an admitted definition");
                let stated = lists.1.get(&d);
                let bd = def.body.held().filter(|_| stated.is_none());
                body.push(match def.body {
                    _ if stated.is_some() => itag::STATED,
                    DefBody::Checked(_) => itag::DEF,
                    DefBody::Assumed => itag::ASSUMED,
                    DefBody::Sealed => itag::SEALED,
                    DefBody::Symbol(_) => itag::SYMBOL,
                    DefBody::Withheld => unreachable!("{:?}: it unwinds", def.body.term()),
                });
                let ni = e.string(&def.name);
                put_uint(&mut body, u64::from(ni));
                put_uint(&mut body, def.level_names.len() as u64);
                for ln in def.level_names.iter() {
                    let li = e.string(ln);
                    put_uint(&mut body, u64::from(li));
                }
                let roots: Vec<TmId> = [def.ty].into_iter().chain(bd).collect();
                let index = e.nodes(&mut body, (&roots, 1), &def.name)?;
                for root in roots {
                    put_uint(&mut body, u64::from(index[&root]));
                }
                if let Some(rests_on) = stated {
                    put_uint(&mut body, rests_on.len() as u64);
                    for below in rests_on {
                        let at = e.def_ref(*below);
                        put_uint(&mut body, u64::from(at));
                    }
                }
            }
            ItemRef::Data(x) => {
                let decl = g.items.data(x).expect("an admitted declaration");
                let name = decl.sorts[0].name.to_string();
                let sig = data_sig(x).ok_or_else(|| NotEncodable::NoSignature(name.clone()))?;
                body.push(itag::DATA);
                let index = e.nodes(&mut body, (&data_roots(&sig), 0), &name)?;
                let node = |body: &mut Vec<u8>, t: TmId| put_uint(body, u64::from(index[&t]));
                // the signature
                put_uint(&mut body, sig.level_names.len() as u64);
                for ln in &sig.level_names {
                    let li = e.string(ln);
                    put_uint(&mut body, u64::from(li));
                }
                let lv = e.level_value(sig.level.clone());
                put_uint(&mut body, u64::from(lv));
                put_uint(&mut body, sig.params.len() as u64);
                for (pn, pt) in &sig.params {
                    let si = e.string(pn);
                    put_uint(&mut body, u64::from(si));
                    node(&mut body, *pt);
                }
                put_uint(&mut body, sig.sorts.len() as u64);
                for s in &sig.sorts {
                    let si = e.string(&s.name);
                    put_uint(&mut body, u64::from(si));
                    put_uint(&mut body, s.indices.len() as u64);
                    for (iname, it) in &s.indices {
                        let ii = e.string(iname);
                        put_uint(&mut body, u64::from(ii));
                        node(&mut body, *it);
                    }
                }
                put_uint(&mut body, sig.cons.len() as u64);
                for c in &sig.cons {
                    let ci = e.string(&c.name);
                    put_uint(&mut body, u64::from(ci));
                    put_uint(&mut body, c.fields.len() as u64);
                    for f in &c.fields {
                        match f {
                            FieldSig::Ext { name, ty } => {
                                body.push(itag::FIELD_EXT);
                                let fi = e.string(name);
                                put_uint(&mut body, u64::from(fi));
                                node(&mut body, *ty);
                            }
                            FieldSig::Rec {
                                name,
                                doms,
                                sort,
                                indices,
                            } => {
                                body.push(itag::FIELD_REC);
                                let fi = e.string(name);
                                put_uint(&mut body, u64::from(fi));
                                put_uint(&mut body, doms.len() as u64);
                                for (dn, dt) in doms {
                                    let di = e.string(dn);
                                    put_uint(&mut body, u64::from(di));
                                    node(&mut body, *dt);
                                }
                                put_uint(&mut body, u64::from(*sort));
                                put_uint(&mut body, indices.len() as u64);
                                for it in indices {
                                    node(&mut body, *it);
                                }
                            }
                        }
                    }
                    put_uint(&mut body, u64::from(c.sort));
                    put_uint(&mut body, c.target_indices.len() as u64);
                    for it in &c.target_indices {
                        node(&mut body, *it);
                    }
                    put_uint(&mut body, c.dims.len() as u64);
                    for dn in &c.dims {
                        let di = e.string(dn);
                        put_uint(&mut body, u64::from(di));
                    }
                    put_uint(&mut body, c.boundary.len() as u64);
                    for (phi, m) in &c.boundary {
                        node(&mut body, *phi);
                        node(&mut body, *m);
                    }
                }
            }
            ItemRef::Record(r) => {
                let decl = g.items.record(r).expect("an admitted record");
                body.push(itag::RECORD);
                let (params, fields) = record_telescopes(ts, decl);
                let roots: Vec<TmId> = params.iter().chain(&fields).map(|(_, t)| *t).collect();
                let index = e.nodes(&mut body, (&roots, 0), &decl.name)?;
                let ni = e.string(&decl.name);
                put_uint(&mut body, u64::from(ni));
                put_uint(&mut body, decl.level_names.len() as u64);
                for ln in decl.level_names.iter() {
                    let li = e.string(ln);
                    put_uint(&mut body, u64::from(li));
                }
                let lv = e.level_value(decl.level.clone());
                put_uint(&mut body, u64::from(lv));
                put_uint(&mut body, params.len() as u64);
                for (pn, pt) in &params {
                    let si = e.name(*pn);
                    put_uint(&mut body, u64::from(si));
                    put_uint(&mut body, u64::from(index[pt]));
                }
                put_uint(&mut body, fields.len() as u64);
                for (fname, ft) in &fields {
                    let si = e.name(*fname);
                    put_uint(&mut body, u64::from(si));
                    put_uint(&mut body, u64::from(index[ft]));
                }
            }
        }
    }
    // a reference may name a string not yet in the table
    let refs = std::mem::take(&mut e.refs);
    for r in &refs {
        match r {
            Ref::Def(n) | Ref::Sort(n) | Ref::Record(n) => {
                e.string(n);
            }
            Ref::Con(s, n) => {
                e.string(s);
                e.string(n);
            }
            _ => {}
        }
    }
    let mut out: Vec<u8> = Vec::with_capacity(body.len() + 4096);
    out.extend_from_slice(MAGIC);
    put_uint(&mut out, e.strings.len() as u64);
    for s in &e.strings {
        put_str(&mut out, s);
    }
    put_uint(&mut out, e.levels.len() as u64);
    for l in &e.levels {
        put_level(&mut out, l);
    }
    put_uint(&mut out, refs.len() as u64);
    for r in &refs {
        put_ref(&mut out, r, |name| e.string_ix[name]);
    }
    out.extend_from_slice(&body);
    Ok(out)
}

// ============================================================================ decoding

/// What decoding a body produced: the items, PREPARED in file order (ids minted, blocks frozen,
/// data declarations derived — nothing checked or admitted), each with its name for reporting,
/// and the signature each data declaration was prepared from.
pub struct Decoded {
    pub items: Vec<PreparedItem>,
    /// per item: its name (a data declaration's first sort)
    pub names: Vec<String>,
    pub data_sigs: Vec<(DataId, DataSig)>,
}

/// A reference as the reader resolved it: an installed item's id, or a position in this file.
#[derive(Clone, Copy, Debug)]
enum Target {
    Def(DefId),
    Sort(SortRef),
    /// with the constructor's field count, for the arity of a `Con` node naming it
    Con(ConRef, u32),
    Record(RecordId),
    LocalDef(u32),
    LocalSort(u32, u32),
    LocalCon(u32, u32),
    LocalRecord(u32),
}

/// A reference's kind, for a refusal's message.
fn kind_of(t: Target) -> &'static str {
    match t {
        Target::Def(_) | Target::LocalDef(_) => "a definition",
        Target::Sort(_) | Target::LocalSort(..) => "a sort",
        Target::Con(..) | Target::LocalCon(..) => "a constructor",
        Target::Record(_) | Target::LocalRecord(_) => "a record",
    }
}

struct Decoder<'a> {
    r: Reader<'a>,
    /// what the name of every item of the bytes must begin with ([`decode`])
    under: &'a str,
    strings: Vec<&'a str>,
    /// per string: its interned name, from the first term that uses it as one (a binder's, a
    /// field's). Most strings of a table are items' and references' full names, which no term holds
    /// and which would only take room in the session's arena
    names: Vec<Option<Name>>,
    levels: Vec<Level>,
    level_ids: Vec<LevelId>,
    /// per reference of the table: what it resolved to. `None`: nothing yet, in a body that is read item by item ([`Opened`])
    targets: Vec<Option<Target>>,
    /// of such a body, the references: each is resolved when an item first uses it
    refs: &'a [Ref],
    /// the id of each item prepared so far, by file position
    local: Vec<Option<ItemRef>>,
    /// while a data declaration's nodes are decoded: its position and the id it will get (its
    /// boundary terms may name its own sorts and earlier constructors)
    current_data: Option<(u32, DataId)>,
    /// per data item of this file prepared so far: each constructor's field count (for the arity
    /// of a later item's `Con` node naming it)
    local_cons: Map<u32, Vec<u32>>,
    /// the native extensions this session has enabled, by name
    natives: Vec<(&'static str, antt_terms::native::ExtIx)>,
    /// `None`: nodes are written one by one
    runs: Option<Runs>,
    /// the node in hand has a part that is not written yet
    above_new: bool,
    /// the bytes of names copied so far ([`charge_name`])
    copied: u64,
}

/// The runs that one reading has put into the arena, by their entries: each is put there once.
#[derive(Default)]
struct Runs {
    levels: Map<Box<[LevelId]>, antt_terms::syntax::LevelArgs>,
    args: Map<Box<[TmId]>, antt_terms::syntax::Args>,
    fields: Map<Box<[(Name, TmId)]>, antt_terms::syntax::Fields>,
    /// the nodes of the statement of the definition that holds the body of the seal in hand, each with whether it has [`tag::OWN`]; the seal shares those that do
    stated: Vec<(TmId, bool)>,
    /// which records of the item in hand have [`tag::OWN`]
    marks: Vec<bool>,
    /// The new nodes of the item in hand, and the runs that name them: laid out while other hands write, and written at once.
    draft: Draft,
    new_args: Vec<antt_terms::syntax::Args>,
    new_fields: Vec<antt_terms::syntax::Fields>,
    /// nothing is shared: nodes only go through `draft`
    shares_nothing: bool,
}

impl Runs {
    fn write(&mut self, ts: &Terms) -> Written {
        let at = ts.write_draft(&mut self.draft);
        if self.shares_nothing {
            self.new_args.clear();
            self.new_fields.clear();
        }
        for run in self.new_args.drain(..).map(|it| at.args(it)) {
            let entries = (0..run.len()).map(|k| ts.arg(run, k)).collect();
            self.args.entry(entries).or_insert(run);
        }
        for run in self.new_fields.drain(..).map(|it| at.fields(it)) {
            let entries = (0..run.len()).map(|k| ts.field(run, k)).collect();
            self.fields.entry(entries).or_insert(run);
        }
        at
    }
}

fn once<T: Eq + std::hash::Hash, R: Copy>(
    made: Option<&mut Map<Box<[T]>, R>>,
    entries: Vec<T>,
    make: impl FnOnce(&[T]) -> R,
) -> R {
    let Some(made) = made else {
        return make(&entries);
    };
    if let Some(&run) = made.get(&entries[..]) {
        return run;
    }
    let run = make(&entries);
    made.insert(entries.into(), run);
    run
}

impl<'a> Decoder<'a> {
    fn string(&mut self) -> Result<&'a str, DecodeError> {
        let i = self.r.index(self.strings.len(), "string")?;
        Ok(self.strings[i])
    }
    /// A kernel name, an item's own.
    fn kernel_name(&mut self) -> Result<String, DecodeError> {
        let name = self.string()?;
        if !name.starts_with(self.under) {
            return Err(self.r.err(format!(
                "the item `{name}` is not named under the module these bytes belong to"
            )));
        }
        charge_name(&self.r, &mut self.copied, name)?;
        Ok(name.to_string())
    }
    /// The next string of the body, as a copy of its own.
    fn owned(&mut self) -> Result<String, DecodeError> {
        let s = self.string()?;
        charge_name(&self.r, &mut self.copied, s)?;
        Ok(s.to_string())
    }
    fn name(&mut self, ts: &Terms) -> Result<Name, DecodeError> {
        let i = self.r.index(self.names.len(), "string")?;
        Ok(*self.names[i].get_or_insert_with(|| ts.name(self.strings[i])))
    }
    fn level_id(&mut self) -> Result<LevelId, DecodeError> {
        let i = self.r.index(self.level_ids.len(), "level")?;
        Ok(self.level_ids[i])
    }
    /// A declaration's universe, which may mention only the declaration's `nparams` level
    /// parameters. (The kernel's scope pass asks the same on trust. Here it is refused
    /// at decoding, before anything is prepared.)
    fn declared_level(&mut self, nparams: usize) -> Result<Level, DecodeError> {
        let i = self.r.index(self.levels.len(), "level")?;
        let l = self.levels[i].clone();
        if !l.params_below(nparams as u32) {
            return Err(self.r.err(format!(
                "a declaration's universe `{l}` names a level parameter it does not have (it has {nparams})"
            )));
        }
        Ok(l)
    }
    fn target(&mut self, rx: &dyn Receiver) -> Result<Target, DecodeError> {
        let i = self.r.index(self.targets.len(), "reference")?;
        if self.targets[i].is_none() {
            self.targets[i] = (self.refs.get(i)).and_then(|it| resolve(rx.source(), it).ok());
        }
        self.targets[i].ok_or_else(|| {
            self.r.err(format!(
                "reference {i} of the file's table names an item that the session does not hold"
            ))
        })
    }
    fn local_item(&self, k: u32) -> Result<ItemRef, DecodeError> {
        self.local
            .get(k as usize)
            .copied()
            .flatten()
            .ok_or_else(|| {
                self.r.err(format!(
                    "a reference to item {k}, which is not an earlier item of this file"
                ))
            })
    }
    fn def_id(&mut self, rx: &dyn Receiver) -> Result<DefId, DecodeError> {
        match self.target(rx)? {
            Target::Def(d) => Ok(d),
            Target::LocalDef(k) => match self.local_item(k)? {
                ItemRef::Def(d) => Ok(d),
                _ => Err(self.r.err(format!("item {k} is not a definition"))),
            },
            t => Err(self
                .r
                .err(format!("{} where a definition is expected", kind_of(t)))),
        }
    }
    fn local_data(&self, k: u32) -> Result<DataId, DecodeError> {
        if let Some((me, id)) = self.current_data
            && me == k
        {
            return Ok(id);
        }
        match self.local_item(k)? {
            ItemRef::Data(x) => Ok(x),
            _ => Err(self.r.err(format!("item {k} is not a data declaration"))),
        }
    }
    fn sort_ref(&mut self, rx: &dyn Receiver) -> Result<SortRef, DecodeError> {
        match self.target(rx)? {
            Target::Sort(s) => Ok(s),
            Target::LocalSort(k, sort) => Ok(SortRef {
                data: self.local_data(k)?,
                sort,
            }),
            t => Err(self
                .r
                .err(format!("{} where a sort is expected", kind_of(t)))),
        }
    }
    /// A constructor reference and, where it is known (an installed declaration's, or an
    /// earlier item's of this file), its field count — `None` only for the declaration whose own
    /// nodes are being read, whose boundary terms the kernel's shape check polices.
    fn con_ref(&mut self, rx: &dyn Receiver) -> Result<(ConRef, Option<u32>), DecodeError> {
        match self.target(rx)? {
            Target::Con(c, nfields) => Ok((c, Some(nfields))),
            Target::LocalCon(k, con) => {
                let data = self.local_data(k)?;
                let nfields =
                    match self.local_cons.get(&k) {
                        Some(cons) => Some(*cons.get(con as usize).ok_or_else(|| {
                            self.r.err(format!("item {k} has no constructor {con}"))
                        })?),
                        None => None,
                    };
                Ok((ConRef { data, con }, nfields))
            }
            t => Err(self
                .r
                .err(format!("{} where a constructor is expected", kind_of(t)))),
        }
    }
    fn record_id(&mut self, rx: &dyn Receiver) -> Result<RecordId, DecodeError> {
        match self.target(rx)? {
            Target::Record(r) => Ok(r),
            Target::LocalRecord(k) => match self.local_item(k)? {
                ItemRef::Record(r) => Ok(r),
                _ => Err(self.r.err(format!("item {k} is not a record"))),
            },
            t => Err(self
                .r
                .err(format!("{} where a record is expected", kind_of(t)))),
        }
    }

    /// Item `k`'s N node records, each handed to `rx`; returns the handle of each file index.
    fn nodes(&mut self, rx: &mut dyn Receiver, k: usize) -> Result<Vec<TmId>, DecodeError> {
        self.first_nodes(rx, k, usize::MAX, &[])
    }

    /// [`Self::nodes`], the first `most` of them. `held`: those at the beginning that an earlier call has read.
    fn first_nodes(
        &mut self,
        rx: &mut dyn Receiver,
        k: usize,
        most: usize,
        held: &[TmId],
    ) -> Result<Vec<TmId>, DecodeError> {
        let n = (self.r.uint()? as usize).min(most);
        if n > self.r.left() {
            return Err(self.r.err(format!(
                "{n} nodes in a body of {} bytes",
                self.r.bytes.len()
            )));
        }
        let (mut ids, mut new): (Vec<TmId>, _) = (Vec::with_capacity(n), Vec::new());
        self.runs.iter_mut().for_each(|it| it.marks.clear());
        for i in 0..n {
            let marked = (self.r.bytes.get(self.r.pos)).is_some_and(|t| t & tag::OWN != 0);
            self.above_new = false;
            let tm = self.decode_node(rx, i, &ids)?;
            ids.push(match (held.get(i), &mut self.runs) {
                (Some(&held), _) if same_node(rx.terms(), tm, rx.terms().get(held)) => held,
                (Some(_), _) => {
                    return Err(self.r.err(format!("node {i} is not the one that came in")));
                }
                (None, None) => rx.node(k, i, tm).map_err(|m| self.r.err(m))?,
                (None, Some(runs)) if runs.shares_nothing => rx.terms().draft(&mut runs.draft, tm),
                (None, Some(runs)) => {
                    let had = (!marked && !self.above_new).then(|| rx.shared(k, tm));
                    let stated = (runs.stated.get(i))
                        .filter(|it| it.1 && !self.above_new)
                        .filter(|it| same_node(rx.terms(), tm, rx.terms().get(it.0)));
                    let had = stated.map(|it| Ok(it.0)).or(had);
                    runs.marks.push(marked);
                    had.unwrap_or(Err(None)).unwrap_or_else(|nth| {
                        new.extend((!marked).then_some((i, nth)));
                        rx.terms().draft(&mut runs.draft, tm)
                    })
                }
            });
        }
        if let Some(runs) = &mut self.runs {
            let at = runs.write(rx.terms());
            ids.iter_mut().for_each(|t| *t = at.tm(*t));
            (new.into_iter()).for_each(|(i, nth)| rx.may_be_shared(k, ids[i], nth));
        }
        Ok(ids)
    }

    fn child(&mut self, i: usize, ids: &[TmId]) -> Result<TmId, DecodeError> {
        let d = self.r.uint()? as usize;
        if d == 0 || d > i {
            return Err(self.r.err(format!("node {i}: a child at distance {d}")));
        }
        self.above_new |= ids[i - d].is_scratch();
        Ok(ids[i - d])
    }

    fn level_args(&mut self, ts: &Terms) -> Result<antt_terms::syntax::LevelArgs, DecodeError> {
        let n = self.r.uint()? as usize;
        if n > self.r.left() {
            return Err(self.r.err("a level-argument run longer than the body"));
        }
        let mut ls = Vec::with_capacity(n);
        for _ in 0..n {
            ls.push(self.level_id()?);
        }
        let made = self.runs.as_mut().map(|runs| &mut runs.levels);
        Ok(once(made, ls, |ls| ts.level_args_once(ls)))
    }

    /// A run of children whose length satisfies `ok` (the shape `Terms::add` asserts, checked
    /// here so that a bad body is an error, not a panic).
    fn run(
        &mut self,
        ts: &Terms,
        i: usize,
        ids: &[TmId],
        what: &str,
        ok: impl Fn(usize) -> bool,
    ) -> Result<antt_terms::syntax::Args, DecodeError> {
        let n = self.r.uint()? as usize;
        // (entries may repeat one child, so `i` does not bound `n`; the bytes left do)
        if n > self.r.left() || !ok(n) {
            return Err(self.r.err(format!("node {i}: a {what} run of length {n}")));
        }
        let mut xs = Vec::with_capacity(n);
        for _ in 0..n {
            xs.push(self.child(i, ids)?);
        }
        let Some(runs) = &mut self.runs else {
            return Ok(ts.args(&xs));
        };
        if xs.is_empty() {
            return Ok(antt_terms::syntax::Args::NONE);
        }
        if let Some(run) = (!self.above_new).then(|| runs.args.get(&xs[..])).flatten() {
            return Ok(*run);
        }
        self.above_new = true;
        let run = ts.draft_args(&mut runs.draft, &xs);
        runs.new_args.push(run);
        Ok(run)
    }

    fn decode_node(
        &mut self,
        rx: &dyn Receiver,
        i: usize,
        ids: &[TmId],
    ) -> Result<Tm, DecodeError> {
        let ts = rx.terms();
        let t = self.r.u8()? & !tag::OWN;
        Ok(match t {
            tag::VAR => Tm::Var(Ix(self.r.u32()?)),
            tag::DEF => {
                let d = self.def_id(rx)?;
                Tm::Def(d, self.level_args(ts)?)
            }
            tag::LET => {
                let x = self.name(ts)?;
                Tm::Let(
                    x,
                    self.child(i, ids)?,
                    self.child(i, ids)?,
                    self.child(i, ids)?,
                )
            }
            tag::THE => Tm::The(self.child(i, ids)?, self.child(i, ids)?),
            tag::TYPE => Tm::Type(self.level_id()?),
            tag::PI => {
                let x = self.name(ts)?;
                Tm::Pi(x, self.child(i, ids)?, self.child(i, ids)?)
            }
            tag::LAM => {
                let x = self.name(ts)?;
                Tm::Lam(x, self.child(i, ids)?)
            }
            tag::APP => Tm::App(self.child(i, ids)?, self.child(i, ids)?),
            tag::RECTY | tag::REC => {
                let n = self.r.uint()? as usize;
                if n > self.r.left() {
                    return Err(self.r.err(format!("node {i}: {n} fields")));
                }
                let mut fs = Vec::with_capacity(n);
                for _ in 0..n {
                    let f = self.name(ts)?;
                    fs.push((f, self.child(i, ids)?));
                }
                let fs = match &mut self.runs {
                    Some(runs) if !fs.is_empty() && !runs.fields.contains_key(&fs[..]) => {
                        self.above_new = true;
                        let run = ts.draft_fields(&mut runs.draft, &fs);
                        runs.new_fields.push(run);
                        run
                    }
                    runs => once(runs.as_mut().map(|it| &mut it.fields), fs, |fs| {
                        ts.fields(fs)
                    }),
                };
                if t == tag::RECTY {
                    Tm::RecTy(fs)
                } else {
                    Tm::Rec(fs)
                }
            }
            tag::PROJ => {
                let u = self.child(i, ids)?;
                Tm::Proj(u, self.name(ts)?)
            }
            tag::DATATY => {
                let s = self.sort_ref(rx)?;
                Tm::DataTy(s, self.level_args(ts)?)
            }
            tag::LIT => {
                // by the extension's NAME, among those this session has enabled; whether the
                // payload is one of its literals is the kernel's scope pass to say, as for any term
                let name = self.string()?;
                let Some(&(_, ext)) = self.natives.iter().find(|(n, _)| *n == name) else {
                    return Err(self.r.err(format!(
                        "node {i}: a literal of the native extension `{name}`, which this session has not enabled"
                    )));
                };
                let n = self.r.uint()? as usize;
                let bytes = self.r.take(n)?;
                Tm::Lit(
                    ts.lit(antt_terms::syntax::Lit {
                        ext,
                        bytes: bytes.into(),
                    })
                    .0,
                )
            }
            tag::CON => {
                // a point constructor carries exactly its fields (the text front end's arity
                // rule; nothing in the kernel's scope pass re-checks it)
                let (c, nfields) = self.con_ref(rx)?;
                let fields = self
                    .run(ts, i, ids, "field", |n| {
                        nfields.is_none_or(|f| f as usize == n)
                    })
                    .map_err(|mut e| {
                        if let Some(f) = nfields {
                            e.message += &format!(" (the constructor takes {f} field(s))");
                        }
                        e
                    })?;
                Tm::Con(c, fields)
            }
            tag::ELIM => {
                let s = self.sort_ref(rx)?;
                Tm::Elim(s, self.level_args(ts)?)
            }
            tag::PATHCON => {
                let (c, _) = self.con_ref(rx)?;
                Tm::PathCon(c, self.level_args(ts)?)
            }
            tag::RECORDTY => {
                let r = self.record_id(rx)?;
                Tm::RecordTy(r, self.level_args(ts)?)
            }
            tag::ITYPE => Tm::IType,
            tag::I0 => Tm::I0,
            tag::I1 => Tm::I1,
            tag::COFTYPE => Tm::CofType,
            tag::COFEQ => Tm::CofEq(self.child(i, ids)?, self.child(i, ids)?),
            tag::COFAND => Tm::CofAnd(self.child(i, ids)?, self.child(i, ids)?),
            tag::COFOR => Tm::CofOr(self.child(i, ids)?, self.child(i, ids)?),
            tag::COFTOP => Tm::CofTop,
            tag::COFBOT => Tm::CofBot,
            tag::COFSYM => Tm::CofSym(self.def_id(rx)?),
            tag::PRFTYPE => Tm::PrfType(self.child(i, ids)?),
            tag::PRF => Tm::Prf,
            tag::BIND => {
                let x = self.name(ts)?;
                Tm::Bind(x, self.child(i, ids)?)
            }
            tag::ILAM => {
                let x = self.name(ts)?;
                Tm::ILam(x, self.child(i, ids)?)
            }
            tag::CLAM => {
                let x = self.name(ts)?;
                Tm::CLam(x, self.child(i, ids)?)
            }
            tag::LAMP => Tm::LamP(self.child(i, ids)?, self.child(i, ids)?),
            tag::EXT => {
                let x = self.name(ts)?;
                Tm::Ext(x, self.child(i, ids)?)
            }
            tag::EXTBODY => Tm::ExtBody(self.child(i, ids)?, self.child(i, ids)?),
            tag::EXTLAM => {
                let x = self.name(ts)?;
                Tm::ExtLam(x, self.child(i, ids)?)
            }
            tag::EXTAPP => Tm::ExtApp(self.run(ts, i, ids, "extension-application", |n| n >= 2)?),
            tag::SUBTY => Tm::SubTy(
                self.child(i, ids)?,
                self.child(i, ids)?,
                self.child(i, ids)?,
            ),
            tag::INS => Tm::InS(self.child(i, ids)?),
            tag::OUTS => Tm::OutS(self.child(i, ids)?),
            tag::SYS => Tm::Sys(self.run(ts, i, ids, "system", |n| n % 2 == 0)?),
            tag::COE => Tm::Coe(
                self.child(i, ids)?,
                self.child(i, ids)?,
                self.child(i, ids)?,
                self.child(i, ids)?,
            ),
            tag::FCOE => Tm::FCoe(
                self.child(i, ids)?,
                self.child(i, ids)?,
                self.child(i, ids)?,
                self.child(i, ids)?,
            ),
            tag::TCOE => Tm::TCoe(self.run(ts, i, ids, "tcoe", |n| n >= 4)?),
            tag::SPEC => Tm::Spec(self.run(ts, i, ids, "tcoe's line", |n| n >= 1)?),
            tag::HCOM => Tm::HCom(self.run(ts, i, ids, "hcom", |n| n >= 4 && n % 2 == 0)?),
            tag::V => Tm::V(
                self.child(i, ids)?,
                self.child(i, ids)?,
                self.child(i, ids)?,
                self.child(i, ids)?,
            ),
            tag::VIN => Tm::VIn(self.run(ts, i, ids, "vin", |n| n == 6)?),
            tag::VPROJ => Tm::VProj(self.run(ts, i, ids, "vproj", |n| n == 5)?),
            tag::BOX => Tm::Box(self.run(ts, i, ids, "box", |n| n >= 4 && (n - 4) % 3 == 0)?),
            tag::CAP => Tm::Cap(self.run(ts, i, ids, "cap", |n| n >= 4 && n % 2 == 0)?),
            other => return Err(self.r.err(format!("node {i}: unknown term tag {other}"))),
        })
    }

    fn node_ix(&mut self, ids: &[TmId]) -> Result<TmId, DecodeError> {
        let i = self.r.index(ids.len(), "node")?;
        Ok(ids[i])
    }

    /// (name, term) pairs: a parameter or index telescope, a field's domains.
    fn telescope(&mut self, ids: &[TmId]) -> Result<Vec<(String, TmId)>, DecodeError> {
        let n = self.r.uint()? as usize;
        if n > self.r.left() {
            return Err(self.r.err("a telescope longer than the body"));
        }
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            let x = self.owned()?;
            v.push((x, self.node_ix(ids)?));
        }
        Ok(v)
    }

    fn level_names(&mut self) -> Result<Vec<String>, DecodeError> {
        let n = self.r.uint()? as usize;
        if n > self.r.left() {
            return Err(self.r.err("more level parameters than bytes"));
        }
        (0..n).map(|_| self.owned()).collect()
    }

    fn node_list(&mut self, ids: &[TmId]) -> Result<Vec<TmId>, DecodeError> {
        let n = self.r.uint()? as usize;
        if n > self.r.left() {
            return Err(self.r.err("a term list longer than the body"));
        }
        (0..n).map(|_| self.node_ix(ids)).collect()
    }

    fn data_sig(&mut self, ids: &[TmId]) -> Result<DataSig, DecodeError> {
        let level_names = self.level_names()?;
        let level = self.declared_level(level_names.len())?;
        let params = self.telescope(ids)?;
        let ns = self.r.uint()? as usize;
        if ns > self.r.left() {
            return Err(self.r.err("more sorts than bytes"));
        }
        let mut sorts = Vec::with_capacity(ns);
        for _ in 0..ns {
            let name = self.kernel_name()?;
            let indices = self.telescope(ids)?;
            sorts.push(SortSig { name, indices });
        }
        let nc = self.r.uint()? as usize;
        if nc > self.r.left() {
            return Err(self.r.err("more constructors than bytes"));
        }
        let mut cons = Vec::with_capacity(nc);
        for _ in 0..nc {
            // (a constructor's kernel name carries its module like a sort's: mapped alike)
            let name = self.kernel_name()?;
            let nf = self.r.uint()? as usize;
            if nf > self.r.left() {
                return Err(self.r.err("more fields than bytes"));
            }
            let mut fields = Vec::with_capacity(nf);
            for _ in 0..nf {
                fields.push(match self.r.u8()? {
                    itag::FIELD_EXT => {
                        let name = self.owned()?;
                        FieldSig::Ext {
                            name,
                            ty: self.node_ix(ids)?,
                        }
                    }
                    itag::FIELD_REC => {
                        let name = self.owned()?;
                        let doms = self.telescope(ids)?;
                        let sort = self.r.u32()?;
                        let indices = self.node_list(ids)?;
                        FieldSig::Rec {
                            name,
                            doms,
                            sort,
                            indices,
                        }
                    }
                    other => return Err(self.r.err(format!("unknown field tag {other}"))),
                });
            }
            let sort = self.r.u32()?;
            let target_indices = self.node_list(ids)?;
            let nd = self.r.uint()? as usize;
            if nd > self.r.left() {
                return Err(self.r.err("more dimensions than bytes"));
            }
            let dims: Vec<String> = (0..nd).map(|_| self.owned()).collect::<Result<_, _>>()?;
            let nb = self.r.uint()? as usize;
            if nb > self.r.left() {
                return Err(self.r.err("more faces than bytes"));
            }
            let mut boundary = Vec::with_capacity(nb);
            for _ in 0..nb {
                boundary.push((self.node_ix(ids)?, self.node_ix(ids)?));
            }
            cons.push(ConSig {
                name,
                fields,
                sort,
                target_indices,
                dims,
                boundary,
            });
        }
        Ok(DataSig {
            level_names,
            level,
            params,
            sorts,
            cons,
        })
    }

    fn record_sig(&mut self, ids: &[TmId]) -> Result<RecordSig, DecodeError> {
        let name = self.kernel_name()?;
        let level_names = self.level_names()?;
        let level = self.declared_level(level_names.len())?;
        let params = self.telescope(ids)?;
        let fields = self.telescope(ids)?;
        Ok(RecordSig {
            name,
            level_names,
            level,
            params,
            fields,
        })
    }
}

/// A data signature names its OWN declaration by id only where the text front end could have
/// written it — in a constructor's boundary terms (`crate::data`'s markers and provisional
/// constructors), as one of its sorts or an EARLIER constructor, indices in range — and nowhere
/// else: not in a parameter, index, field or target type, where an own sort would be the
/// non-positive occurrence the text front end refuses as `NotStrictlyPositive` and the kernel's
/// signature check refuses when the item is CHECKED. Checked here so that the kernel's
/// derivation, which runs at prepare time before any check, never meets an index no front end
/// could have produced, and so that under trusted admission (no signature check) a body cannot
/// install a signature shape the text body could not even spell. An admitted signature never
/// has such a reference, so an honest file never fails this.
fn own_references_ok(ts: &Terms, sig: &DataSig, own: DataId) -> Result<(), String> {
    let nsorts = sig.sorts.len() as u32;
    let names_own = |tm: Tm| match tm {
        Tm::DataTy(s, _) | Tm::Elim(s, _) => s.data == own,
        Tm::Con(c, _) | Tm::PathCon(c, _) => c.data == own,
        _ => false,
    };
    // outside the boundaries: no self-reference at all
    let mut outside: Vec<TmId> = sig.params.iter().map(|(_, t)| *t).collect();
    for s in &sig.sorts {
        outside.extend(s.indices.iter().map(|(_, t)| *t));
    }
    for c in &sig.cons {
        for f in &c.fields {
            match f {
                FieldSig::Ext { ty, .. } => outside.push(*ty),
                FieldSig::Rec { doms, indices, .. } => {
                    outside.extend(doms.iter().map(|(_, t)| *t));
                    outside.extend(indices.iter().copied());
                }
            }
        }
        outside.extend(c.target_indices.iter().copied());
    }
    // Every node reachable from `roots` and not walked before, checked by `ok`. One set serves all
    // the walks, so K constructors sharing an N-node face cost N, not K times N. That is sound because
    // each walk's test is weaker than the one before: no own reference, then none to k or later.
    let mut seen = Set::new();
    let mut walk = |roots: &[TmId], ok: &dyn Fn(Tm) -> Result<(), String>| -> Result<(), String> {
        let mut work: Vec<TmId> = roots.to_vec();
        while let Some(t) = work.pop() {
            if !seen.insert(t) {
                continue;
            }
            ok(ts.get(t))?;
            ts.each_child(t, &mut |c| work.push(c));
        }
        Ok(())
    };
    walk(&outside, &|tm| {
        if names_own(tm) {
            Err("a data signature names its own declaration outside a boundary (a non-positive occurrence)".into())
        } else {
            Ok(())
        }
    })?;
    // inside constructor k's boundary: its sorts, and constructors before k
    for (k, c) in sig.cons.iter().enumerate() {
        let roots: Vec<TmId> = c.boundary.iter().flat_map(|(p, m)| [*p, *m]).collect();
        walk(&roots, &|tm| match tm {
            Tm::DataTy(s, _) | Tm::Elim(s, _) if s.data == own && s.sort >= nsorts => Err(format!(
                "a boundary names sort {} of a declaration with {nsorts}",
                s.sort
            )),
            Tm::Con(r, _) | Tm::PathCon(r, _) if r.data == own && r.con as usize >= k => {
                Err(format!(
                    "constructor {k}'s boundary names constructor {}, which is not earlier",
                    r.con
                ))
            }
            _ => Ok(()),
        })?;
    }
    Ok(())
}

/// Resolve an external reference in `g`'s tables (an installed item — the module it belongs to was
/// loaded or elaborated before this one), or keep a local one for the item decoder.
fn resolve(g: Source<'_>, r: &Ref) -> Result<Target, String> {
    Ok(match r {
        Ref::Def(n) => Target::Def(
            g.lookup(n)
                .ok_or_else(|| format!("no definition `{n}` is installed"))?,
        ),
        Ref::Sort(n) => match g.lookup_data(n) {
            Some(DataName::Sort(s)) => Target::Sort(s),
            _ => return Err(format!("no data type `{n}` is installed")),
        },
        Ref::Con(sn, cn) => match g.lookup_data(sn) {
            Some(DataName::Sort(s)) => {
                let decl = g.items.data(s.data).expect("an installed declaration");
                let con = (decl.sorts[s.sort as usize].cons.iter().copied())
                    .find(|&c| *decl.cons[c as usize].name == **cn)
                    .ok_or_else(|| format!("data type `{sn}` has no constructor `{cn}`"))?;
                let c = ConRef { data: s.data, con };
                Target::Con(c, decl.cons[con as usize].fields.len() as u32)
            }
            _ => return Err(format!("no data type `{sn}` is installed")),
        },
        Ref::Record(n) => match g.lookup_data(n) {
            Some(DataName::Record(r)) => Target::Record(r),
            _ => return Err(format!("no record `{n}` is installed")),
        },
        Ref::LocalDef(k) => Target::LocalDef(*k),
        Ref::LocalSort(k, s) => Target::LocalSort(*k, *s),
        Ref::LocalCon(k, c) => Target::LocalCon(*k, *c),
        Ref::LocalRecord(k) => Target::LocalRecord(*k),
    })
}

type Tables<'a> = antt_bytes::items::Tables<'a, Level>;

fn read_tables<'a>(r: &mut Reader<'a>) -> Result<Tables<'a>, DecodeError> {
    antt_bytes::items::read_tables(r, &|n, summands| {
        let summands = Vec::from_iter(summands.iter().map(|&(p, k)| (LevelParam(p), k)));
        Level::from_summands(n, &summands)
    })
}

/// The strings of a body among which its own items' names stand, and the names of the other bodies' items that it mentions.
pub fn names_in(bytes: &[u8]) -> Result<(Vec<&str>, Vec<Arc<str>>), DecodeError> {
    let Tables {
        mut strings, refs, ..
    } = read_tables(&mut Reader { bytes, pos: 0 })?;
    let (mut items, mut cons) = (Vec::new(), Vec::new());
    for it in refs {
        match it {
            Ref::Def(name) | Ref::Sort(name) | Ref::Record(name) => items.push(name),
            Ref::Con(sort, con) => {
                items.push(sort);
                cons.push(con);
            }
            _ => {}
        }
    }
    let outside: crate::hashed::Set<&str> = items.iter().chain(&cons).map(|it| &**it).collect();
    strings.retain(|it| !outside.contains(it));
    drop(outside);
    // (address: the references to one string of the table share it, so equal addresses are repeats; the order of the names is not used)
    items.sort_unstable_by_key(|it| it.as_ptr() as usize);
    items.dedup_by_key(|it| it.as_ptr() as usize);
    Ok((strings, items))
}

/// Where the items [`read_items`] reads go: prepared in a session for admission ([`decode`]), or held
/// against the items the bytes were encoded from ([`read_back`]). The bytes are read by the same
/// code either way, so what the writer verified is what a load will do.
trait Receiver {
    fn terms(&self) -> &Terms;
    fn source(&self) -> Source<'_>;
    /// Node record `i` of item `k` as read, its children the handles returned for earlier
    /// records. Returns the handle by which later records, and the item, refer to it.
    fn node(&mut self, k: usize, i: usize, tm: Tm) -> Result<TmId, String>;
    /// An earlier item's node that item `k` may take for `tm`. `Err`: there is none; with the first like it and its number, if that is known by now.
    fn shared(&mut self, _k: usize, _tm: Tm) -> Result<TmId, Option<(TmId, u32)>> {
        Err(None)
    }
    /// Item `k` has written this node, for which [`Receiver::shared`] had none.
    fn may_be_shared(&mut self, _k: usize, _node: TmId, _nth: Option<(TmId, u32)>) {}
    /// Called for each reference of the file's table as resolved, before any item is read.
    fn external(&self, t: Target) -> Result<(), String>;
    /// The id item `k`, a data declaration, will bear: its boundary terms may name it.
    fn data_id(&self, k: usize) -> Result<DataId, String>;
    fn definition(
        &mut self,
        k: usize,
        name: String,
        level_names: Vec<String>,
        ty: TmId,
        body: DefBody,
    ) -> Result<DefId, String>;
    /// Of the definition that comes next, whose body was left out.
    fn rests_on(&mut self, these: Vec<DefId>) -> Result<(), String>;
    fn data(&mut self, k: usize, sig: DataSig) -> Result<DataId, String>;
    fn record(&mut self, k: usize, sig: RecordSig) -> Result<RecordId, String>;
    /// Called once after the last of the `n` items.
    fn finish(&mut self, n: usize) -> Result<(), String>;
}

/// The numbers that the definitions of one body get as they are prepared (`antt_terms::globals::Def::unfold_rank`): the first gets
/// `first`, each later one one more, and none more than `last`. So of two definitions of the body conversion unfolds first the one that
/// stands later in it, whichever of the two has the greater id. Once the body is read, or refused, the definitions that the session prepares
/// next get `after`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Numbering {
    pub first: u128,
    pub last: u128,
    pub after: u128,
}

/// The [`Receiver`] of [`decode`]: each item handed to the kernel's `prepare_*`.
struct Preparing<'g> {
    g: &'g mut Globals,
    /// `first`: the number of the definition that comes next
    numbering: Option<Numbering>,
    /// of a definition that comes by its statement ([`Part::Statement`])
    rests_on: Vec<DefId>,
    /// The nodes that this reading has made, for later items to share: the first of a kind, with its hash, the last item that took it, and how many more that item
    /// has taken. Two records of ONE item never get one node, since a cache's hash sees what an item's terms share.
    made: Vec<Option<(TmId, u32, u32, u32)>>,
    /// how many of these are taken
    rows: usize,
    /// the others, by the first and their number
    again: Map<(TmId, u32), TmId>,
    out: Decoded,
}

fn sum_of(tm: Tm) -> u32 {
    use std::hash::BuildHasher;
    (antt_terms::store::FixedState::default().hash_one(tm) >> 32) as u32
}

impl Preparing<'_> {
    /// Where such a node stands in `made`, or else is to stand.
    fn row(&self, tm: Option<Tm>, sum: u32) -> Result<usize, usize> {
        let last = self.made.len() - 1;
        let mut row = sum as usize & last;
        while let Some(it) = self.made[row] {
            if it.1 == sum && tm.is_some_and(|tm| self.g.terms().get(it.0) == tm) {
                return Ok(row);
            }
            row = (row + 1) & last;
        }
        Err(row)
    }

    /// Room for one more.
    fn widen(&mut self) {
        self.rows += 1;
        if 2 * self.rows > self.made.len() {
            let wider = vec![None; 2 * self.made.len()];
            for it in std::mem::replace(&mut self.made, wider)
                .into_iter()
                .flatten()
            {
                let row = self.row(None, it.1).expect_err("nothing is sought");
                self.made[row] = Some(it);
            }
        }
    }
}

impl Receiver for Preparing<'_> {
    fn terms(&self) -> &Terms {
        self.g.terms()
    }
    fn source(&self) -> Source<'_> {
        Source::of(self.g)
    }
    fn node(&mut self, _: usize, _: usize, tm: Tm) -> Result<TmId, String> {
        Ok(self.g.terms().add(tm))
    }
    fn shared(&mut self, k: usize, tm: Tm) -> Result<TmId, Option<(TmId, u32)>> {
        let row = self.row(Some(tm), sum_of(tm)).map_err(|_| None)?;
        let (first, _, taken_by, more) = self.made[row].as_mut().expect("a full row");
        if std::mem::replace(taken_by, k as u32) != k as u32 {
            *more = 0;
            return Ok(*first);
        }
        *more += 1;
        let nth = (*first, *more);
        self.again.get(&nth).copied().ok_or(Some(nth))
    }
    fn may_be_shared(&mut self, k: usize, node: TmId, nth: Option<(TmId, u32)>) {
        let tm = self.g.terms().get(node);
        let sum = sum_of(tm);
        let nth = nth.or_else(|| match self.row(Some(tm), sum) {
            Ok(row) => {
                let (first, .., more) = self.made[row].as_mut().expect("a full row");
                *more += 1;
                Some((*first, *more))
            }
            Err(row) => {
                self.made[row] = Some((node, sum, k as u32, 0));
                self.widen();
                None
            }
        });
        nth.inspect(|nth| _ = self.again.entry(*nth).or_insert(node));
    }
    fn external(&self, _: Target) -> Result<(), String> {
        Ok(())
    }
    fn data_id(&self, _: usize) -> Result<DataId, String> {
        Ok(self.g.next_data_id())
    }
    fn definition(
        &mut self,
        _: usize,
        name: String,
        level_names: Vec<String>,
        ty: TmId,
        body: DefBody,
    ) -> Result<DefId, String> {
        let lrefs: Vec<&str> = level_names.iter().map(String::as_str).collect();
        if let Some(n) = &mut self.numbering {
            self.g.set_unfold_rank(n.first);
            n.first = n.last.min(n.first.saturating_add(1));
        }
        let p = match body {
            DefBody::Checked(body) => self.g.prepare_definition(&name, &lrefs, ty, body),
            DefBody::Assumed => self.g.prepare_assumed_definition(&name, &lrefs, ty),
            DefBody::Sealed => self.g.prepare_sealed_definition(&name, &lrefs, ty),
            DefBody::Symbol(_) if !lrefs.is_empty() || self.g.terms().get(ty) != Tm::CofType => {
                return Err(format!(
                    "`{name}` reads as a proposition symbol with level parameters, or of another sort than 𝔽: the file is malformed"
                ));
            }
            DefBody::Symbol(bound) => self.g.prepare_symbol(&name, bound),
            DefBody::Withheld => {
                (self.g).prepare_withheld_definition(&name, &lrefs, ty, &self.rests_on)
            }
        };
        let id = p.id();
        self.out.items.push(PreparedItem::Def(p));
        self.out.names.push(name);
        Ok(id)
    }
    fn rests_on(&mut self, these: Vec<DefId>) -> Result<(), String> {
        self.rests_on = these;
        Ok(())
    }
    fn data(&mut self, _: usize, sig: DataSig) -> Result<DataId, String> {
        let name = sig
            .sorts
            .first()
            .map(|s| s.name.clone())
            .unwrap_or_default();
        let p = self.g.prepare_data(sig.clone());
        let id = p.id();
        self.out.data_sigs.push((id, sig));
        self.out.items.push(PreparedItem::Data(p));
        self.out.names.push(name);
        Ok(id)
    }
    fn record(&mut self, _: usize, sig: RecordSig) -> Result<RecordId, String> {
        let p = self.g.prepare_record(&sig);
        let id = p.id();
        self.out.items.push(PreparedItem::Record(p));
        self.out.names.push(sig.name);
        Ok(id)
    }
    fn finish(&mut self, _: usize) -> Result<(), String> {
        Ok(())
    }
}

/// Decode a body into `g`: intern its levels (and each name that a term uses, as it is met), resolve
/// its external references, rebuild every item's terms in the arena and PREPARE each item in file
/// order (nothing is checked or admitted). Every item's name must begin with `under` (a plain string
/// test: for one module's cache file or record, which holds items named under that module only, pass
/// `<module>.` with the dot; `""` allows every name). On an error the items prepared so far are left
/// prepared and the arena's open segment may hold a half-built item: the caller abandons both
/// (`Globals::abandon_prepared`,
/// `Globals::discard_open_terms`), as after a text that stops part-way.
///
/// `bodyless`: whether the bytes may hold a definition with NO body ([`Bodyless`]). `numbering`: the numbers that the definitions get;
/// `None`: each gets the session's number of the moment.
pub fn decode(
    bytes: &[u8],
    g: &mut Globals,
    under: &str,
    bodyless: &Bodyless,
    numbering: Option<Numbering>,
) -> Result<Decoded, DecodeError> {
    let mut rx = Preparing {
        g,
        numbering,
        rests_on: Vec::new(),
        made: vec![
            None;
            (bytes.len() / 64)
                .clamp(1 << 6, 1 << 16)
                .next_power_of_two()
        ],
        rows: 0,
        again: Map::new(),
        out: Decoded {
            items: Vec::new(),
            names: Vec::new(),
            data_sigs: Vec::new(),
        },
    };
    let home = rx.g.set_home(under.len());
    let read = read_items(bytes, &mut rx, under, bodyless, Some(Runs::default()));
    rx.g.set_home(home);
    if let Some(n) = numbering {
        rx.g.set_unfold_rank(n.after);
    }
    read?;
    Ok(rx.out)
}

/// What a reader does with a definition that has no body: an ASSUMPTION, what an axiom is, and what `antt check
/// --allow-holes` admits a declaration with holes by. [`read_items`] is the one place where bytes can
/// bring one into a session, and it refuses the whole body, before anything is admitted, unless
/// its caller says which they are, or takes any.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Bodyless {
    #[default]
    Refused,
    /// These, by the session's names, are the declarations reported as axioms or, in a run under `--allow-holes`,
    /// as having holes: the body's definitions with no body must be exactly these, so
    /// that none comes in unreported.
    Exactly(Vec<String>),
    /// As `Exactly`, and the bodies of other definitions may have been left out ([`NodeLists::leaving_out`]). For a load on trust alone.
    OfAPart(Vec<String>),
    /// whichever there are, and no body left out: the caller asks the kernel's trust report
    Assumed,
    /// whichever there are: the writer's own check of what it wrote ([`read_back`])
    Any,
}

/// Read a body: its tables, then each item's node records and the item itself to `rx`, in file
/// order. It returns the byte at which each item begins.
fn read_items(
    bytes: &[u8],
    rx: &mut dyn Receiver,
    under: &str,
    bodyless: &Bodyless,
    runs: Option<Runs>,
) -> Result<Vec<usize>, DecodeError> {
    let mut r = Reader { bytes, pos: 0 };
    let tables = read_tables(&mut r)?;
    let level_ids: Vec<LevelId> = {
        let ts = rx.terms();
        tables.levels.iter().map(|l| ts.level(l.clone())).collect()
    };
    let mut targets = Vec::with_capacity(tables.refs.len());
    for (i, rf) in tables.refs.iter().enumerate() {
        let t = resolve(rx.source(), rf)
            .and_then(|t| rx.external(t).map(|()| t))
            .map_err(|m| r.err(format!("reference {i} of the file's table: {m}")))?;
        targets.push(Some(t));
    }
    let mut d = Decoder {
        r,
        under,
        names: vec![None; tables.strings.len()],
        strings: tables.strings,
        levels: tables.levels,
        level_ids,
        targets,
        refs: &[],
        local: Vec::new(),
        current_data: None,
        local_cons: Map::new(),
        natives: (rx.source().items.natives.set().iter())
            .map(|(ix, e)| (e.name(), ix))
            .collect(),
        runs,
        above_new: false,
        copied: 0,
    };
    let n = d.r.uint()? as usize;
    if n > d.r.left() {
        return Err(d.r.err("more items than bytes"));
    }
    d.local = vec![None; n];
    let (mut begins, mut bodyless_read) = (Vec::with_capacity(n), 0);
    for k in 0..n {
        begins.push(d.r.pos);
        bodyless_read += usize::from(d.item(rx, k, bodyless, false)?);
    }
    if d.r.pos != bytes.len() {
        return Err(d.r.err("bytes after the last item"));
    }
    // (item names are distinct, or the kernel refuses the second: so as many is all of them)
    if let Bodyless::Exactly(reported) | Bodyless::OfAPart(reported) = bodyless
        && bodyless_read != reported.len()
    {
        return Err(d.r.err(format!(
            "{} declaration(s) are reported as axioms or as having holes, and {bodyless_read} definition(s) have no body",
            reported.len()
        )));
    }
    rx.finish(n).map_err(|m| d.r.err(m))?;
    Ok(begins)
}

impl Decoder<'_> {
    /// Reads the item that begins where the reader stands, the file's item number `k`, and hands it to `rx`. Whether it is a definition with no body.
    fn item(
        &mut self,
        rx: &mut dyn Receiver,
        k: usize,
        bodyless: &Bodyless,
        statement_alone: bool,
    ) -> Result<bool, DecodeError> {
        let d = self;
        let (mut has_no_body, kind) = (false, d.r.u8()?);
        if let Some(runs) = d.runs.as_mut().filter(|_| kind != itag::SEALED) {
            runs.stated.clear();
        }
        match kind {
            itag::DEF | itag::ASSUMED | itag::SEALED | itag::SYMBOL | itag::STATED => {
                let name = d.kernel_name()?;
                if kind == itag::STATED && !matches!(bodyless, Bodyless::OfAPart(_) | Bodyless::Any)
                {
                    return Err(d.r.err(format!("the body of `{name}` was left out")));
                }
                if kind == itag::ASSUMED {
                    match bodyless {
                        Bodyless::Refused => {
                            return Err(d.r.err(format!(
                                "`{name}` is a definition with no body, and nothing reports it as an axiom or as having holes"
                            )));
                        }
                        Bodyless::Exactly(reported) | Bodyless::OfAPart(reported)
                            if !reported.contains(&name) =>
                        {
                            return Err(d.r.err(format!(
                                "`{name}` is a definition with no body, and is not reported as an axiom or as having holes"
                            )));
                        }
                        _ => has_no_body = true,
                    }
                }
                let level_names = d.level_names()?;
                let of_the_type = d.r.uint()? as usize;
                let (ty, body) = if statement_alone && kind == itag::DEF {
                    let ids = d.first_nodes(rx, k, of_the_type, &[])?;
                    let ty = ids.last().filter(|_| ids.len() == of_the_type);
                    let ty = *ty.ok_or_else(|| d.r.err(format!("`{name}` has no type")))?;
                    (ty, DefBody::Withheld)
                } else {
                    let ids = d.nodes(rx, k)?;
                    let ty = d.node_ix(&ids)?;
                    if let Some(runs) = d.runs.as_mut() {
                        runs.stated.clear();
                        if name.ends_with(".@unfolding") {
                            let its = &ids[..of_the_type.min(ids.len())];
                            let (mut rest, mut from) = (ty, 0);
                            while let Tm::Pi(_, face, past) = rx.terms().get(rest)
                                && let Tm::PrfType(_) = rx.terms().get(face)
                                && let Some(at) = its[from..].iter().position(|it| *it == face)
                            {
                                (rest, from) = (past, from + at + 1);
                            }
                            let marked = its.iter().copied().zip(runs.marks.iter().copied());
                            runs.stated.extend(marked.skip(from));
                        }
                    }
                    if of_the_type.checked_sub(1).and_then(|at| ids.get(at)) != Some(&ty) {
                        return Err(d.r.err(format!(
                            "the type of `{name}` is not where it is said to end"
                        )));
                    }
                    let body = match kind {
                        itag::DEF => DefBody::Checked(d.node_ix(&ids)?),
                        itag::SYMBOL => DefBody::Symbol(d.node_ix(&ids)?),
                        itag::ASSUMED => DefBody::Assumed,
                        itag::STATED => {
                            let rests_on = (0..d.r.uint()?).map(|_| d.def_id(rx));
                            let rests_on = rests_on.collect::<Result<_, _>>()?;
                            rx.rests_on(rests_on).map_err(|m| d.r.err(m))?;
                            DefBody::Withheld
                        }
                        _ => DefBody::Sealed,
                    };
                    (ty, body)
                };
                let id = rx
                    .definition(k, name, level_names, ty, body)
                    .map_err(|m| d.r.err(m))?;
                d.local[k] = Some(ItemRef::Def(id));
            }
            itag::DATA => {
                let id = rx.data_id(k).map_err(|m| d.r.err(m))?;
                d.current_data = Some((k as u32, id));
                let sig = {
                    let ids = d.nodes(rx, k)?;
                    let sig = d.data_sig(&ids)?;
                    own_references_ok(rx.terms(), &sig, id).map_err(|m| d.r.err(m))?;
                    sig
                };
                d.current_data = None;
                d.local_cons.insert(
                    k as u32,
                    sig.cons.iter().map(|c| c.fields.len() as u32).collect(),
                );
                let got = rx.data(k, sig).map_err(|m| d.r.err(m))?;
                assert_eq!(
                    got, id,
                    "a data declaration was read under a different id from the one the kernel gave it"
                );
                d.local[k] = Some(ItemRef::Data(got));
            }
            itag::RECORD => {
                let sig = {
                    let ids = d.nodes(rx, k)?;
                    d.record_sig(&ids)?
                };
                let id = rx.record(k, sig).map_err(|m| d.r.err(m))?;
                d.local[k] = Some(ItemRef::Record(id));
            }
            other => return Err(d.r.err(format!("unknown item tag {other}"))),
        }
        Ok(has_no_body)
    }
}

/// How much of an item [`Opened::decode`] reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    Whole,
    /// Of a definition with a body: its type alone (`DefBody::Withheld`; [`Opened::body_of`] reads the rest). `rests_on`: the definitions with no body to which the body
    /// leads, each by its number in this body or by its name.
    Statement {
        rests_on: Vec<Result<usize, String>>,
    },
}

/// A body of which a session takes the items that it is asked for, and not all ([`Opened::decode`]). It keeps, from one
/// call to the next, what a reader of the whole body keeps from one item to the next: the tables, what their references
/// have resolved to, and the id of each item that came in. FOR ONE SESSION: the ids are that session's.
pub struct Opened {
    bytes: Vec<u8>,
    /// the byte at which each item begins ([`read_back_with`] gives them to the writer)
    begins: Vec<usize>,
    /// the strings of the body's table, one after the other, and where each lies in that: read as text once
    text: String,
    strings: Vec<std::ops::Range<usize>>,
    names: Vec<Option<Name>>,
    levels: Vec<Level>,
    level_ids: Vec<LevelId>,
    refs: Vec<Ref>,
    targets: Vec<Option<Target>>,
    local: Vec<Option<ItemRef>>,
    local_cons: Map<u32, Vec<u32>>,
    /// the items that the last call of [`Opened::decode`] prepared
    latest: Vec<usize>,
}

/// What [`Opened::read`] gives: its levels are not interned yet.
pub struct TablesRead(Opened);

impl TablesRead {
    pub fn on(self, g: &Globals) -> Opened {
        let level_ids = (self.0.levels.iter().map(|l| g.terms().level(l.clone()))).collect();
        Opened {
            level_ids,
            ..self.0
        }
    }
}

impl Opened {
    /// Reads the tables of the body `bytes`, whose items begin at `begins`. Nothing is resolved, and nothing is asked of a session but to intern the levels.
    pub fn new(bytes: Vec<u8>, begins: Vec<usize>, g: &Globals) -> Result<Opened, DecodeError> {
        Ok(Opened::read(bytes, begins)?.on(g))
    }

    /// The first half of [`Opened::new`], which wants no session.
    pub fn read(bytes: Vec<u8>, begins: Vec<usize>) -> Result<TablesRead, DecodeError> {
        let mut r = Reader {
            bytes: &bytes,
            pos: 0,
        };
        let tables = read_tables(&mut r)?;
        let n = r.uint()? as usize;
        if n != begins.len() || begins.first().is_some_and(|first| *first != r.pos) {
            return Err(r.err(format!(
                "the body holds {n} items from byte {}, and its directory lists {} from byte {:?}",
                r.pos,
                begins.len(),
                begins.first()
            )));
        }
        let mut text = String::new();
        let strings = (tables.strings.iter())
            .map(|s| {
                let at = text.len();
                text.push_str(s);
                at..text.len()
            })
            .collect::<Vec<_>>();
        let (levels, refs) = (tables.levels, tables.refs);
        Ok(TablesRead(Opened {
            names: vec![None; strings.len()],
            text,
            strings,
            levels,
            level_ids: Vec::new(),
            targets: vec![None; refs.len()],
            refs,
            local: vec![None; n],
            local_cons: Map::new(),
            latest: Vec::new(),
            begins,
            bytes,
        }))
    }

    /// The item number `k` of the body, if it has come in.
    pub fn came(&self, k: usize) -> Option<ItemRef> {
        self.local.get(k).copied().flatten()
    }

    /// As [`decode`], of the items `which` alone: each by its number in the body, rising, with the number that it gets if it is a definition
    /// ([`Numbering`]). None of them has come in, and all that they mention has: items of this body by an earlier call or earlier in
    /// `which`, others as installed items of `g`. `after`: the number for what the session prepares next. A definition with no
    /// body must be one of those that `bodyless` names; that the body holds all of those is not asked here.
    pub fn decode(
        &mut self,
        g: &mut Globals,
        which: &[(usize, u128, Part)],
        after: u128,
        under: &str,
        bodyless: &Bodyless,
    ) -> Result<Decoded, DecodeError> {
        let mut latest = Vec::new();
        let (read, out) = self.reading(g, under, |d, rx, begins| {
            // (a call brings few items: sharing was measured to spare nothing)
            d.runs = Some(Runs {
                shares_nothing: true,
                ..Runs::default()
            });
            let mut read = Ok(());
            for &(k, number, ref part) in which {
                let Some(&at) = begins.get(k).filter(|_| d.local[k].is_none()) else {
                    read = Err(d
                        .r
                        .err(format!("item {k} is not there, or has come in already")));
                    break;
                };
                d.r.pos = at;
                rx.numbering = Some(Numbering {
                    first: number,
                    last: number,
                    after,
                });
                // (noted first: an item that is refused half-way may have left something)
                latest.push(k);
                let alone = match part {
                    Part::Whole => false,
                    Part::Statement { rests_on } => {
                        // (one of this call's is not in the kernel's table yet)
                        let of_this_file = |name: &Result<usize, String>| match name {
                            Ok(at) => match d.local.get(*at) {
                                Some(Some(ItemRef::Def(id))) => Some(*id),
                                _ => None,
                            },
                            Err(name) => (rx.g.lookup(name))
                                .filter(|id| rx.g.def(*id).is_some_and(|d| d.body.is_assumed())),
                        };
                        let Some(ids) = rests_on.iter().map(of_this_file).collect() else {
                            let why = format!("item {k} rests on an axiom that has not come in");
                            read = Err(d.r.err(why));
                            break;
                        };
                        rx.rests_on = ids;
                        true
                    }
                };
                if let Err(e) = d.item(rx, k, bodyless, alone) {
                    read = Err(e);
                    break;
                }
            }
            rx.g.set_unfold_rank(after);
            read
        });
        self.latest = latest;
        // (after an error nothing of this call is admitted: the caller abandons what was prepared)
        if read.is_err() {
            self.forget_the_latest();
        }
        read?;
        Ok(out)
    }

    /// The body of the definition number `k`, which came in by its statement ([`Part::Statement`]), read into the session's arena. All that it mentions is installed.
    pub fn body_of(&mut self, g: &mut Globals, k: usize, under: &str) -> Result<TmId, DecodeError> {
        let read = self.reading(g, under, |d, rx, begins| {
            d.r.pos = begins[k];
            if d.r.u8()? != itag::DEF {
                return Err(d.r.err(format!("item {k} has no body")));
            }
            d.kernel_name()?;
            d.level_names()?;
            let of_the_type = d.r.uint()? as usize;
            // (the type's nodes are those that came with the statement, so the two share as they would have)
            let Some(ItemRef::Def(def)) = d.local[k] else {
                return Err(d.r.err(format!("item {k} has not come in")));
            };
            let ty = rx.g.def(def).expect("it has come in").ty;
            let held = as_written(rx.g.terms(), &[ty]).0;
            if held.len() != of_the_type {
                return Err(d
                    .r
                    .err(format!("the type of item {k} is not the one that came in")));
            }
            let ids = d.first_nodes(rx, k, usize::MAX, &held)?;
            d.node_ix(&ids)?;
            d.node_ix(&ids)
        });
        read.0
    }

    /// `read`, with a reader over this body's tables and a receiver that prepares what it is handed.
    fn reading<R>(
        &mut self,
        g: &mut Globals,
        under: &str,
        read: impl FnOnce(&mut Decoder<'_>, &mut Preparing<'_>, &[usize]) -> R,
    ) -> (R, Decoded) {
        let strings: Vec<&str> = (self.strings.iter())
            .map(|at| &self.text[at.clone()])
            .collect();
        let mut d = Decoder {
            r: Reader {
                bytes: &self.bytes,
                pos: 0,
            },
            under,
            strings,
            names: std::mem::take(&mut self.names),
            levels: std::mem::take(&mut self.levels),
            level_ids: std::mem::take(&mut self.level_ids),
            targets: std::mem::take(&mut self.targets),
            refs: &self.refs,
            local: std::mem::take(&mut self.local),
            current_data: None,
            local_cons: std::mem::take(&mut self.local_cons),
            natives: g.natives().iter().map(|(ix, e)| (e.name(), ix)).collect(),
            runs: None,
            above_new: false,
            copied: 0,
        };
        let mut rx = Preparing {
            g,
            numbering: None,
            rests_on: Vec::new(),
            made: Vec::new(),
            rows: 0,
            again: Map::new(),
            out: Decoded {
                items: Vec::new(),
                names: Vec::new(),
                data_sigs: Vec::new(),
            },
        };
        let home = rx.g.set_home(under.len());
        let read = read(&mut d, &mut rx, &self.begins);
        rx.g.set_home(home);
        self.names = d.names;
        self.levels = d.levels;
        self.level_ids = d.level_ids;
        self.targets = d.targets;
        self.local = d.local;
        self.local_cons = d.local_cons;
        (read, rx.out)
    }

    /// The strings among which its own items' names stand, as in [`names_in`].
    pub fn own_names(&self) -> impl Iterator<Item = &str> {
        let outside = self.refs.iter().flat_map(|it| match it {
            Ref::Def(name) | Ref::Sort(name) | Ref::Record(name) => [Some(&**name), None],
            Ref::Con(sort, con) => [Some(&**sort), Some(&**con)],
            _ => [None, None],
        });
        let outside: crate::hashed::Set<&str> = outside.flatten().collect();
        let all = self.strings.iter().map(|at| &self.text[at.clone()]);
        all.filter(move |it| !outside.contains(it))
    }

    /// What the last call of [`Opened::decode`] prepared did not come in after all: it was refused or abandoned.
    pub fn forget_the_latest(&mut self) {
        for k in std::mem::take(&mut self.latest) {
            self.local[k] = None;
            self.local_cons.remove(&(k as u32));
        }
    }
}

// ============================================================================ read-back

/// Why [`read_back`] refused: the bytes did not decode, or decoded to other items.
#[derive(Debug)]
pub struct NotReadBack(pub String);

impl std::fmt::Display for NotReadBack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The [`Receiver`] of [`read_back`]: nothing is built. Node record `i` of item `k` is held to the
/// `i`-th node of `items[k]` in the encoder's order and takes ITS handle, and item `k` takes
/// `items[k]`'s id; so what is read refers to the session's own nodes and items, and equal means
/// identical: the same forms, operands, names, levels, references and sharing.
struct Comparing<'a> {
    g: Source<'a>,
    lists: &'a NodeLists,
    items: &'a [ItemRef],
    listed: Set<ItemRef>,
    data_sig: &'a dyn Fn(DataId) -> Option<DataSig>,
    /// the item whose node records are being read, its nodes as encoded, and how many were read
    current: Option<(usize, Nodes, usize)>,
}

/// Whether a node as read is the node encoded, their children being the same handles already. A
/// form that holds a run (of arguments, fields or level arguments) holds a fresh one when read, so
/// its run is compared entry by entry; every other form compares as a value.
fn same_node(ts: &Terms, read: Tm, was: Tm) -> bool {
    let args = |a: antt_terms::syntax::Args, b: antt_terms::syntax::Args| {
        a.len() == b.len() && (0..a.len()).all(|k| ts.arg(a, k) == ts.arg(b, k))
    };
    let fields = |a: antt_terms::syntax::Fields, b: antt_terms::syntax::Fields| {
        a.len() == b.len() && (0..a.len()).all(|k| ts.field(a, k) == ts.field(b, k))
    };
    let levels = |a: antt_terms::syntax::LevelArgs, b: antt_terms::syntax::LevelArgs| {
        a.len() == b.len() && (0..a.len()).all(|k| ts.level_arg_id(a, k) == ts.level_arg_id(b, k))
    };
    match (read, was) {
        (Tm::Def(d, l), Tm::Def(e, m)) => d == e && levels(l, m),
        (Tm::DataTy(s, l), Tm::DataTy(t, m)) | (Tm::Elim(s, l), Tm::Elim(t, m)) => {
            s == t && levels(l, m)
        }
        (Tm::RecordTy(r, l), Tm::RecordTy(s, m)) => r == s && levels(l, m),
        (Tm::PathCon(c, l), Tm::PathCon(d, m)) => c == d && levels(l, m),
        (Tm::RecTy(f), Tm::RecTy(g)) | (Tm::Rec(f), Tm::Rec(g)) => fields(f, g),
        (Tm::Con(c, a), Tm::Con(d, b)) => c == d && args(a, b),
        (Tm::ExtApp(a), Tm::ExtApp(b))
        | (Tm::TCoe(a), Tm::TCoe(b))
        | (Tm::Spec(a), Tm::Spec(b))
        | (Tm::Sys(a), Tm::Sys(b))
        | (Tm::HCom(a), Tm::HCom(b))
        | (Tm::Box(a), Tm::Box(b))
        | (Tm::Cap(a), Tm::Cap(b))
        | (Tm::VIn(a), Tm::VIn(b))
        | (Tm::VProj(a), Tm::VProj(b)) => args(a, b),
        _ => match was {
            // the forms above, read as another form
            Tm::Def(..)
            | Tm::DataTy(..)
            | Tm::Elim(..)
            | Tm::RecordTy(..)
            | Tm::PathCon(..)
            | Tm::RecTy(_)
            | Tm::Rec(_)
            | Tm::Con(..)
            | Tm::ExtApp(_)
            | Tm::TCoe(_)
            | Tm::Spec(_)
            | Tm::Sys(_)
            | Tm::HCom(_)
            | Tm::Box(_)
            | Tm::Cap(_)
            | Tm::VIn(_)
            | Tm::VProj(_) => false,
            // No wildcard: a new form is sorted into one list or the other before this compiles.
            // These hold handles, indices and interned names and levels only.
            Tm::Var(_)
            | Tm::Let(..)
            | Tm::The(..)
            | Tm::Type(_)
            | Tm::Pi(..)
            | Tm::Lam(..)
            | Tm::App(..)
            | Tm::Proj(..)
            | Tm::Meta(_)
            | Tm::Lit(_)
            | Tm::IType
            | Tm::I0
            | Tm::I1
            | Tm::CofType
            | Tm::CofEq(..)
            | Tm::CofAnd(..)
            | Tm::CofOr(..)
            | Tm::CofTop
            | Tm::CofBot
            | Tm::CofSym(_)
            | Tm::PrfType(_)
            | Tm::Prf
            | Tm::Bind(..)
            | Tm::ILam(..)
            | Tm::CLam(..)
            | Tm::LamP(..)
            | Tm::Ext(..)
            | Tm::ExtBody(..)
            | Tm::ExtLam(..)
            | Tm::SubTy(..)
            | Tm::InS(_)
            | Tm::OutS(..)
            | Tm::Coe(..)
            | Tm::FCoe(..)
            | Tm::V(..) => read == was,
        },
    }
}

impl Comparing<'_> {
    fn item(&self, k: usize) -> Result<ItemRef, String> {
        self.items
            .get(k)
            .copied()
            .ok_or_else(|| format!("item {k}, of {} encoded", self.items.len()))
    }

    /// The terms item `k`'s node records were written from, as the encoder lists them.
    fn roots(&self, k: usize) -> Result<Vec<TmId>, String> {
        Ok(match self.item(k)? {
            ItemRef::Def(d) => {
                let def = self.g.items.def(d).expect("an admitted definition");
                let body = (def.body.held()).filter(|_| !self.lists.1.contains_key(&d));
                [def.ty].into_iter().chain(body).collect()
            }
            ItemRef::Data(x) => data_roots(
                &(self.data_sig)(x)
                    .ok_or_else(|| format!("item {k} has no signature to compare"))?,
            ),
            ItemRef::Record(r) => {
                let decl = self.g.items.record(r).expect("an admitted record");
                let (params, fields) = record_telescopes(self.g.terms, decl);
                params.iter().chain(&fields).map(|(_, t)| *t).collect()
            }
        })
    }

    fn nodes_of(&self, k: usize) -> Result<Nodes, String> {
        Ok(self.lists.of(self.g.terms, &self.roots(k)?))
    }

    /// Refuses unless as many node records of item `k` were read as the item has nodes.
    fn all_nodes_read(&mut self, k: usize) -> Result<(), String> {
        let (encoded, read) = match self.current.take() {
            Some((at, nodes, read)) if at == k => (nodes.len(), read),
            _ => (self.nodes_of(k)?.len(), 0),
        };
        if read != encoded {
            return Err(format!(
                "item {k} reads with {read} node(s), {encoded} encoded"
            ));
        }
        Ok(())
    }

    fn same_telescope<N: AsRef<str>>(
        what: &str,
        read: &[(String, TmId)],
        was: &[(N, TmId)],
    ) -> Result<(), String> {
        if read.len() != was.len() {
            return Err(format!("{} {what}(s), {} encoded", read.len(), was.len()));
        }
        for (at, ((rn, rt), (wn, wt))) in read.iter().zip(was).enumerate() {
            if rn != wn.as_ref() || rt != wt {
                return Err(format!(
                    "{what} {at} (`{}`) reads with another name or type",
                    wn.as_ref()
                ));
            }
        }
        Ok(())
    }

    // (each signature is taken apart field by field, so that a field added to it is compared or
    // this does not compile)
    fn same_data(read: &DataSig, was: &DataSig) -> Result<(), String> {
        let DataSig {
            level_names,
            level,
            params,
            sorts,
            cons,
        } = read;
        if *level_names != was.level_names || *level != was.level {
            return Err("its level parameters or universe differ".into());
        }
        Self::same_telescope("parameter", params, &was.params)?;
        if sorts.len() != was.sorts.len() || cons.len() != was.cons.len() {
            return Err("it has another number of sorts or constructors".into());
        }
        for (SortSig { name, indices }, w) in sorts.iter().zip(&was.sorts) {
            if *name != w.name {
                return Err(format!("sort `{}` is named `{name}`", w.name));
            }
            Self::same_telescope("index", indices, &w.indices)
                .map_err(|m| format!("sort `{}`: {m}", w.name))?;
        }
        for (r, w) in cons.iter().zip(&was.cons) {
            Self::same_con(r, w).map_err(|m| format!("constructor `{}`: {m}", w.name))?;
        }
        Ok(())
    }

    fn same_con(read: &ConSig, was: &ConSig) -> Result<(), String> {
        let ConSig {
            name,
            fields,
            sort,
            target_indices,
            dims,
            boundary,
        } = read;
        if *name != was.name || *sort != was.sort || *dims != was.dims {
            return Err(format!(
                "its name (`{name}`), sort or dimension names differ"
            ));
        }
        if fields.len() != was.fields.len() {
            return Err(format!(
                "{} field(s), {} encoded",
                fields.len(),
                was.fields.len()
            ));
        }
        for (at, (r, w)) in fields.iter().zip(&was.fields).enumerate() {
            let same = match (r, w) {
                (FieldSig::Ext { name: rn, ty: rt }, FieldSig::Ext { name: wn, ty: wt }) => {
                    rn == wn && rt == wt
                }
                (
                    FieldSig::Rec {
                        name: rn,
                        doms: rd,
                        sort: rs,
                        indices: ri,
                    },
                    FieldSig::Rec {
                        name: wn,
                        doms: wd,
                        sort: ws,
                        indices: wi,
                    },
                ) => rn == wn && rs == ws && rd == wd && ri == wi,
                _ => false,
            };
            if !same {
                return Err(format!("field {at} reads as another field"));
            }
        }
        if *target_indices != was.target_indices || *boundary != was.boundary {
            return Err("its target indices or boundary read as other terms".into());
        }
        Ok(())
    }
}

impl Receiver for Comparing<'_> {
    fn terms(&self) -> &Terms {
        self.g.terms
    }
    fn source(&self) -> Source<'_> {
        self.g
    }
    fn node(&mut self, k: usize, i: usize, tm: Tm) -> Result<TmId, String> {
        if !matches!(self.current, Some((at, ..)) if at == k) {
            self.current = Some((k, self.nodes_of(k)?, 0));
        }
        let ts = self.g.terms;
        let (_, encoded, read) = self.current.as_mut().expect("set above");
        let Some(&was) = encoded.get(i) else {
            return Err(format!(
                "item {k} reads with more than the {} node(s) encoded",
                encoded.len()
            ));
        };
        if !same_node(ts, tm, ts.get(was)) {
            return Err(format!("node {i} of item {k} reads as another node"));
        }
        *read = i + 1;
        Ok(was)
    }
    // A reader resolves the table before it has any of the file's items: a name that resolves
    // here only because the writer's session holds them would not resolve for it.
    fn external(&self, t: Target) -> Result<(), String> {
        let named = match t {
            Target::Def(d) => ItemRef::Def(d),
            Target::Sort(s) => ItemRef::Data(s.data),
            Target::Con(c, _) => ItemRef::Data(c.data),
            Target::Record(r) => ItemRef::Record(r),
            Target::LocalDef(_)
            | Target::LocalSort(..)
            | Target::LocalCon(..)
            | Target::LocalRecord(_) => return Ok(()),
        };
        if self.listed.contains(&named) {
            return Err(
                "it names one of the file's own items, which are referred to by position".into(),
            );
        }
        Ok(())
    }
    fn data_id(&self, k: usize) -> Result<DataId, String> {
        match self.item(k)? {
            ItemRef::Data(x) => Ok(x),
            _ => Err(format!(
                "item {k} reads as a data declaration, another kind was encoded"
            )),
        }
    }
    fn definition(
        &mut self,
        k: usize,
        name: String,
        level_names: Vec<String>,
        ty: TmId,
        body: DefBody,
    ) -> Result<DefId, String> {
        let ItemRef::Def(id) = self.item(k)? else {
            return Err(format!(
                "item {k} reads as a definition, another kind was encoded"
            ));
        };
        self.all_nodes_read(k)?;
        let was = self.g.items.def(id).expect("an admitted definition");
        let same_levels = level_names
            .iter()
            .map(String::as_str)
            .eq(was.level_names.iter().map(|l| &**l));
        if name != *was.name || !same_levels {
            return Err(format!(
                "item {k} (`{}`) reads as `{name}` or with other level parameters",
                was.name
            ));
        }
        if ty != was.ty {
            return Err(format!("the type of `{name}` reads as another term"));
        }
        let stated = self.lists.1.contains_key(&id);
        if (if stated { DefBody::Withheld } else { was.body }) != body {
            return Err(format!("the body of `{name}` reads as another term"));
        }
        Ok(id)
    }
    fn rests_on(&mut self, these: Vec<DefId>) -> Result<(), String> {
        let item = (self.current.as_ref()).map(|(k, ..)| self.item(*k));
        match item.transpose()? {
            Some(ItemRef::Def(d)) if self.lists.1.get(&d) == Some(&these) => Ok(()),
            _ => Err("what a body rests on reads as another list".into()),
        }
    }
    fn data(&mut self, k: usize, sig: DataSig) -> Result<DataId, String> {
        let id = self.data_id(k)?;
        self.all_nodes_read(k)?;
        let was =
            (self.data_sig)(id).ok_or_else(|| format!("item {k} has no signature to compare"))?;
        Self::same_data(&sig, &was).map_err(|m| format!("item {k}, a data declaration: {m}"))?;
        Ok(id)
    }
    fn record(&mut self, k: usize, sig: RecordSig) -> Result<RecordId, String> {
        let ItemRef::Record(id) = self.item(k)? else {
            return Err(format!(
                "item {k} reads as a record, another kind was encoded"
            ));
        };
        self.all_nodes_read(k)?;
        let was = self.g.items.record(id).expect("an admitted record");
        let ts = self.g.terms;
        let RecordSig {
            name,
            level_names,
            level,
            params: read_params,
            fields: read_fields,
        } = sig;
        let same_levels = level_names
            .iter()
            .map(String::as_str)
            .eq(was.level_names.iter().map(|l| &**l));
        if name != *was.name || !same_levels || level != was.level {
            return Err(format!(
                "record `{}` reads with another name, level parameters or universe",
                was.name
            ));
        }
        let (params, fields) = record_telescopes(ts, was);
        let named = |run: Vec<(Name, TmId)>| -> Vec<(std::sync::Arc<str>, TmId)> {
            run.into_iter().map(|(n, t)| (ts.name_str(n), t)).collect()
        };
        Self::same_telescope("parameter", &read_params, &named(params))
            .and_then(|()| Self::same_telescope("field", &read_fields, &named(fields)))
            .map_err(|m| format!("record `{}`: {m}", was.name))?;
        Ok(id)
    }
    fn finish(&mut self, n: usize) -> Result<(), String> {
        if n != self.items.len() {
            return Err(format!("{n} item(s), {} encoded", self.items.len()));
        }
        Ok(())
    }
}

/// Whether `bytes`, read as [`decode`] reads them, give back `items` as `g` holds them (`data_sig` as
/// [`encode`] was given it, `under` as [`decode`] will be), node for node: the same forms, operands, names (binder names
/// too), levels, references and sharing, under the same item names, level parameters, universes
/// and signature shapes. A reference by name to one of `items` is refused, and so is a panic while
/// reading, except a resource limit's, which resumes. Nothing is built in the arena but the runs
/// the nodes read hold, which are dropped again; levels stay interned, as after a load (the names that
/// the terms use are `g`'s own already).
pub fn read_back(
    bytes: &[u8],
    g: &Globals,
    items: &[ItemRef],
    data_sig: &dyn Fn(DataId) -> Option<DataSig>,
    under: &str,
) -> Result<(), NotReadBack> {
    let (lists, g) = (NodeLists::default(), Source::of(g));
    read_back_with(&lists, bytes, g, items, data_sig, under).map(|_| ())
}

/// [`read_back`], reusing and adding to `lists`, under the roots it finds for each item itself. It returns the byte at which each item
/// begins ([`Opened::new`]).
pub fn read_back_with(
    lists: &NodeLists,
    bytes: &[u8],
    g: Source<'_>,
    items: &[ItemRef],
    data_sig: &dyn Fn(DataId) -> Option<DataSig>,
    under: &str,
) -> Result<Vec<usize>, NotReadBack> {
    let mut rx = Comparing {
        g,
        lists,
        items,
        listed: items.iter().copied().collect(),
        data_sig,
        current: None,
    };
    let scratch = g.terms.scratch();
    let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // (the writer's own check of what it wrote: whether a READER takes it is the reader's)
        read_items(bytes, &mut rx, under, &Bodyless::Any, None)
    }));
    // (no handle into what was read outlives this call)
    drop(scratch);
    match read {
        Ok(Ok(begins)) => Ok(begins),
        Ok(Err(e)) => Err(NotReadBack(e.to_string())),
        // a resource limit is the session's to report, not a finding about the bytes
        Err(panic) if panic.is::<antt_terms::store::ResourceLimitExceeded>() => {
            std::panic::resume_unwind(panic)
        }
        Err(panic) => {
            let why = panic
                .downcast_ref::<&str>()
                .map(|s| (*s).to_string())
                .or_else(|| panic.downcast_ref::<String>().cloned())
                .unwrap_or_default();
            Err(NotReadBack(format!("the reader panicked: {why}")))
        }
    }
}

// ============================================================================ printing (audit)

/// A body rendered for a human: each item's header in the text format's shape and its terms in
/// an s-expression rendering after `antt_terms`'s `sexp` grammar (with `(data X ℓ…)`,
/// `(con X.c …)`, `(elim X ℓ…)`, `(pcon X.c ℓ…)`, `(record R ℓ…)` for what that grammar reaches by
/// name, a definition as `(def f ℓ…)`, `eapp` for `ext@`, a binder node as `(x t)`, and an extension type's layers and an
/// hcom's tubes as the nodes nest rather than flattened), external references by their stable
/// names, binders by the names in the file. An AUDIT listing of what the bytes hold — it needs no
/// session and no imports —, not a file any antt front end reads back (three programs do parse it:
/// the reference checker and a script of the differential tests, which change with it, and one
/// outside this tree: the standing promise below); a term is printed as a tree, so a node the item shares
/// is written out at each occurrence (the file stores it once).
///
/// Names. A binder the printer names (`lam`, `Pi`, `let`, `ilam`, `clam`, `elam`, `Ext`, a binder
/// node) gets a suffix (`x1`) until it spells no name in scope, none of the words the listing
/// prints for a constant (`I i0 i1 F top bot *`), not `sys`, and no field label of a record type in
/// the item. A header's names, a record type's field labels and `lam*`'s `*` are never renamed. Every name is
/// written through the text format's quoting rule (`f` in double quotes when the rule asks, as every
/// library-qualified name does: `(def "std.Path.refl")`), where a variable means it as where
/// it is bound. That rule quotes a number. A label of `Sg`, `rec` or a projection, and a variable that
/// means a `Sg`'s label, go through the rule for a field's name, under which a number as one writes it
/// stands bare. A variable spelled `*` alone stays unquoted (and always carries the
/// mark, `*@0`: below; no listing of checked items shows a variable meaning a `lam*`'s proof: the
/// kernel wants the constant `*` as the argument of a `[φ]`-function, and no other place takes a proof).
///
/// Reading a variable: a bare name means the NEAREST name of that spelling in scope, whoever
/// bound it; `x@k` (`k` the digits after the last `@`; the name before it quoted when it needs
/// it: `"a.b"@1`) means the one `k` further out, which only names that are never renamed can make
/// necessary; a variable spelled like one of the seven constant words carries the mark even at
/// `k` = 0 (`F@0`), so that a bare one of them in a term is the constant, and so does a variable
/// that is applied (`(f@0 x)`). `@` is a delimiter of both of antt's lexers and the quoting rule quotes a name that
/// holds one, so in an item, outside quotes, `@` begins a mark and nothing else (a name with a
/// double quote in it is written with an escape, `"a\u{22}b"`: [`crate::names`]).
///
/// Reading a form: where a TERM stands, an unmarked word after `(` is one of the listing's own
/// heads, whatever is in scope and whatever the file's items are called. A reference to a global
/// has a head that says its kind (`def`, `data`, `record`, `elim`, `con`, `pcon`), and an
/// application begins with a marked variable or with `(`. What else begins with `(` stands where
/// the form around it expects it, not a term: a binder node `(x t)`, a field `(l A)`, a face
/// `(φ t)` of a `sys`, the body `(A (sys …))` of an `Ext`. (How this came about:
/// `docs/packaging.md` §4.3a.)
///
/// A data declaration's constructor line is a header, not a term. The names in scope at a place
/// in it are not the names the line shows before that place (a recursive field and the
/// dimensions bind in the boundary only). The sort's parameters are written as the variables
/// they are under the names that ARE in scope: in the target the parameters and the external
/// fields, in a recursive field's type those and its own domains' names. A sort of the
/// declaration is a name bound outside all of those, and is written as such a variable would be:
/// `D@1` under one nearer `D`, `F@0` if it spells a constant word (`docs/listing.md`, "A sort in a
/// header").
///
/// A translator may parse this listing and build its kernels' input
/// from it. It can rely, with notice and not with stability, on three things: (1) in a term a reference to a global never
/// stands bare: it is `(def f ℓ…)`, `(data D ℓ…)`, `(con D.c …)`, `(elim D ℓ…)`, `(pcon D.c ℓ…)` or
/// `(record R ℓ…)` (headers are not terms: a constructor line shows its sort as `D p…`, the `D`
/// marked where the bare word would read as something else); (2) the
/// mark `x@k` (`k` ≥ 1, except where the bare word would read as something else, above, where it is
/// written at `k` = 0 too); (3) a name is quoted where a variable means it exactly as where it is bound (`*`
/// excepted). Any of the three may change, and a change to one is announced before it lands. Nothing
/// else about the listing's format is promised.
///
/// A listing is what another checker judges, so there is none with a part of an item left out. `Err`
/// for a listing of more than [`LISTING_BYTE_BUDGET`] bytes (also [`DecodeError::at_a_limit`]), for an item that has more than [`PRINT_NODE_BUDGET`] nodes as a tree or nests too deep for
/// `stack`, the calling thread's budget (these two say [`DecodeError::at_a_limit`]), for a malformed file, and for
/// bytes after the last item.
pub fn print(bytes: &[u8], stack: antt_terms::StackBudget) -> Result<String, DecodeError> {
    let (listing, passed_over) = print_passing_over(bytes, stack)?;
    passed_over.into_iter().next().map_or(Ok(listing), Err)
}

/// [`print`], for a reader: an item that has no listing at a limit stands in comment lines, with its type if that could be listed. With the text come the refusals of those items.
pub fn print_passing_over(
    bytes: &[u8],
    stack: antt_terms::StackBudget,
) -> Result<(String, Vec<DecodeError>), DecodeError> {
    print_within(bytes, stack, LISTING_BYTE_BUDGET)
}

/// [`print_passing_over`], with the listing's size held to `most` bytes.
pub(crate) fn print_within(
    bytes: &[u8],
    stack: antt_terms::StackBudget,
    most: u64,
) -> Result<(String, Vec<DecodeError>), DecodeError> {
    stack.check_thread();
    // the bytes of the listing's variable parts: names, levels, terms, and the scopes that are copied
    let spent = std::cell::Cell::new(0u64);
    let spend = |n: usize| spent.set(spent.get().saturating_add(n as u64));
    // a name as the listing writes it, counted; nothing once the listing is too long
    let named = |name: &str| {
        if spent.get() > most {
            return String::new();
        }
        let written = quote(name);
        spend(written.len());
        written
    };
    let too_long = |r: &Reader<'_>| DecodeError {
        at_a_limit: true,
        ..r.err(format!("the listing would be longer than {most} bytes"))
    };
    // (asked at each step of a loop whose count the bytes choose)
    macro_rules! within {
        ($r:expr) => {
            if spent.get() > most {
                return Err(too_long(&$r));
            }
        };
    }
    let marks = std::cell::Cell::new(0u64);
    let mut r = Reader { bytes, pos: 0 };
    let tables = read_tables(&mut r)?;
    let level_text = |l: &Level, names: &[&str]| {
        l.show_with(&|p: LevelParam| {
            names
                .get(p.0 as usize)
                .map_or_else(|| stand_in(&marks, &format!("α{}", p.0)), |s| named(s))
        })
    };
    let n_items = r.uint()? as usize;
    if n_items > r.left() {
        return Err(r.err("more items than bytes"));
    }
    let (mut out, mut passed_over) = (String::new(), Vec::new());
    // per item: its own names, for local references from later items
    let mut item_names: Vec<Vec<String>> = Vec::new(); // [item] → sort/record/def name(s)
    let mut item_cons: Vec<Vec<(u32, String)>> = Vec::new(); // [item] → (sort, con name)
    for k in 0..n_items {
        let (kind, begins, mut typed) = (r.u8()?, out.len(), None);
        // this item's names, for local references from later items (filled in as it is read)
        let mut done_names: Vec<String> = Vec::new();
        // a definition's name and level names come BEFORE its nodes, a declaration's after
        let (mut head, mut level_names): (String, Vec<&str>) = (String::new(), Vec::new());
        if matches!(
            kind,
            itag::DEF | itag::ASSUMED | itag::SEALED | itag::SYMBOL | itag::STATED
        ) {
            let name = tables.strings[r.index(tables.strings.len(), "string")?];
            let nl = r.uint()? as usize;
            for _ in 0..nl.min(bytes.len()) {
                within!(r);
                level_names.push(tables.strings[r.index(tables.strings.len(), "string")?]);
            }
            // (how many of the nodes are the type's)
            r.uint()?;
            head = named(name);
            done_names.push(name.to_string());
        }
        // the nodes, standalone
        let n = r.uint()? as usize;
        if n > r.left() {
            return Err(r.err("more nodes than bytes"));
        }
        let mut nodes: Vec<PNode> = Vec::with_capacity(n);
        for i in 0..n {
            nodes.push(read_pnode(&mut r, i)?);
        }
        let own_sorts: std::cell::RefCell<Vec<String>> = Default::default();
        let own_cons: std::cell::RefCell<Vec<(u32, String)>> = Default::default();
        let visits = std::cell::Cell::new(0u64);
        let too_deep = std::cell::Cell::new(false);
        let mut labels: Vec<&str> = nodes
            .iter()
            .filter(|n| n.tag == tag::RECTY)
            .flat_map(|n| n.ops.iter().skip(1).step_by(2))
            .filter_map(|s| tables.strings.get(*s as usize).copied())
            .collect();
        labels.sort_unstable();
        labels.dedup();
        let p = SxPrinter {
            tables: &tables,
            nodes: &nodes,
            item_names: &item_names,
            item_cons: &item_cons,
            me: k as u32,
            own_sorts: &own_sorts,
            own_cons: &own_cons,
            visits: &visits,
            too_deep: &too_deep,
            marks: &marks,
            spent: &spent,
            most,
            labels: &labels,
            stack,
        };
        match kind {
            itag::SYMBOL => {
                let _cof = r.index(n, "node")?;
                let bound = r.index(n, "node")?;
                out += &format!(
                    "symbol {head} ≤ {}\n\n",
                    p.term(bound, &level_names, &mut InScope::default())
                );
            }
            itag::DEF | itag::ASSUMED | itag::SEALED | itag::STATED => {
                let ty = r.index(n, "node")?;
                let body = (kind == itag::DEF)
                    .then(|| r.index(n, "node"))
                    .transpose()?;
                let lv = if level_names.is_empty() {
                    String::new()
                } else {
                    format!(
                        " {{{}}}",
                        level_names
                            .iter()
                            .map(|s| named(s))
                            .collect::<Vec<_>>()
                            .join(" ")
                    )
                };
                out += &format!(
                    "{}{head}{lv} : {}\n",
                    if kind == itag::SEALED { "sealed " } else { "" },
                    p.term(ty, &level_names, &mut InScope::default())
                );
                typed = (marks.get() == 0).then_some(out.len());
                out += &match body {
                    Some(body) => format!(
                        "{head} = {}\n\n",
                        p.term(body, &level_names, &mut InScope::default())
                    ),
                    None if kind == itag::SEALED => "\n".into(),
                    None if kind == itag::STATED => {
                        let mut below = Vec::new();
                        for _ in 0..r.uint()? {
                            within!(r);
                            let it = p.reference(r.uint()?);
                            spend(it.len() + 2);
                            below.push(it);
                        }
                        within!(r);
                        let below = below.join(", ");
                        format!("-- {head}: its body was left out; it rests on [{below}]\n\n")
                    }
                    None => format!(
                        "-- {head}: assumed — admitted by its type alone, no body (an axiom, or holes under antt check --allow-holes)\n\n"
                    ),
                };
            }
            itag::DATA | itag::RECORD => {
                // re-read the signature by hand (there is no arena here, so not through Decoder)
                if kind == itag::RECORD {
                    let name = tables.strings[r.index(tables.strings.len(), "string")?];
                    let nl = r.uint()? as usize;
                    for _ in 0..nl.min(bytes.len()) {
                        within!(r);
                        level_names.push(tables.strings[r.index(tables.strings.len(), "string")?]);
                    }
                    let level = &tables.levels[r.index(tables.levels.len(), "level")?];
                    let mut env = InScope::default();
                    let mut params = String::new();
                    let np = r.uint()? as usize;
                    for _ in 0..np.min(bytes.len()) {
                        within!(r);
                        let x = tables.strings[r.index(tables.strings.len(), "string")?];
                        let t = r.index(n, "node")?;
                        params +=
                            &format!(" ({} : {})", named(x), p.term(t, &level_names, &mut env));
                        env.push(Bound::Name(x.to_string()));
                    }
                    let lv = if level_names.is_empty() {
                        String::new()
                    } else {
                        format!(
                            " {{{}}}",
                            level_names
                                .iter()
                                .map(|s| named(s))
                                .collect::<Vec<_>>()
                                .join(" ")
                        )
                    };
                    out += &format!(
                        "record {}{lv}{params} : Type {} where\n",
                        named(name),
                        level_text(level, &level_names)
                    );
                    let nf = r.uint()? as usize;
                    for _ in 0..nf.min(bytes.len()) {
                        within!(r);
                        let f = tables.strings[r.index(tables.strings.len(), "string")?];
                        let t = r.index(n, "node")?;
                        out += &format!("  {} : {}\n", named(f), p.term(t, &level_names, &mut env));
                        env.push(Bound::Name(f.to_string()));
                    }
                    out.push('\n');
                    done_names.push(name.to_string());
                } else {
                    let nl = r.uint()? as usize;
                    for _ in 0..nl.min(bytes.len()) {
                        within!(r);
                        level_names.push(tables.strings[r.index(tables.strings.len(), "string")?]);
                    }
                    let level = &tables.levels[r.index(tables.levels.len(), "level")?];
                    let mut penv = InScope::default();
                    let mut params = String::new();
                    let np = r.uint()? as usize;
                    for _ in 0..np.min(bytes.len()) {
                        within!(r);
                        let x = tables.strings[r.index(tables.strings.len(), "string")?];
                        let t = r.index(n, "node")?;
                        params +=
                            &format!(" ({} : {})", named(x), p.term(t, &level_names, &mut penv));
                        penv.push(Bound::Name(x.to_string()));
                    }
                    let ns = r.uint()? as usize;
                    let mut sorts: Vec<String> = Vec::new();
                    let mut sort_heads: Vec<String> = Vec::new();
                    for _ in 0..ns.min(bytes.len()) {
                        within!(r);
                        let sname = tables.strings[r.index(tables.strings.len(), "string")?];
                        let ni = r.uint()? as usize;
                        spend(penv.size());
                        let mut env = penv.clone();
                        let mut tele = String::new();
                        for _ in 0..ni.min(bytes.len()) {
                            within!(r);
                            let x = tables.strings[r.index(tables.strings.len(), "string")?];
                            let t = r.index(n, "node")?;
                            tele += &format!(
                                "({} : {}) → ",
                                named(x),
                                p.term(t, &level_names, &mut env)
                            );
                            env.push(Bound::Name(x.to_string()));
                        }
                        sort_heads.push(format!(
                            "{} : {tele}Type {}",
                            named(sname),
                            level_text(level, &level_names)
                        ));
                        sorts.push(sname.to_string());
                    }
                    // the item's names must be known to print its own boundary's references
                    own_sorts.borrow_mut().extend(sorts.iter().cloned());
                    done_names = sorts.clone();
                    let lv = if level_names.is_empty() {
                        String::new()
                    } else {
                        format!(
                            " {{{}}}",
                            level_names
                                .iter()
                                .map(|s| named(s))
                                .collect::<Vec<_>>()
                                .join(" ")
                        )
                    };
                    out += &format!("data{lv}{params} {} where\n", sort_heads.join(" | "));
                    let nc = r.uint()? as usize;
                    for _ in 0..nc.min(bytes.len()) {
                        within!(r);
                        let cname = tables.strings[r.index(tables.strings.len(), "string")?];
                        let nf = r.uint()? as usize;
                        // the external scope (parameters + external fields) and the full one
                        spend(2 * penv.size());
                        let mut ext_env = penv.clone();
                        let mut all_env = penv.clone();
                        let mut fields = String::new();
                        for _ in 0..nf.min(bytes.len()) {
                            within!(r);
                            match r.u8()? {
                                itag::FIELD_EXT => {
                                    let x =
                                        tables.strings[r.index(tables.strings.len(), "string")?];
                                    let t = r.index(n, "node")?;
                                    let ty = p.term(t, &level_names, &mut ext_env);
                                    fields += &format!("({} : {ty}) → ", named(x));
                                    ext_env.push(Bound::Name(x.to_string()));
                                    all_env.push(Bound::Name(x.to_string()));
                                }
                                itag::FIELD_REC => {
                                    let x =
                                        tables.strings[r.index(tables.strings.len(), "string")?];
                                    let nd = r.uint()? as usize;
                                    let outside = ext_env.bound.len();
                                    let mut doms = String::new();
                                    for _ in 0..nd.min(bytes.len()) {
                                        within!(r);
                                        let y = tables.strings
                                            [r.index(tables.strings.len(), "string")?];
                                        let t = r.index(n, "node")?;
                                        doms += &format!(
                                            "({} : {}) → ",
                                            named(y),
                                            p.term(t, &level_names, &mut ext_env)
                                        );
                                        ext_env.push(Bound::Name(y.to_string()));
                                    }
                                    let sort = r.u32()? as usize;
                                    let ni = r.uint()? as usize;
                                    let mut idx = String::new();
                                    for _ in 0..ni.min(bytes.len()) {
                                        within!(r);
                                        let t = r.index(n, "node")?;
                                        idx +=
                                            &format!(" {}", p.term(t, &level_names, &mut ext_env));
                                    }
                                    let sname = sorts.get(sort).cloned();
                                    let sname = &sname.unwrap_or_else(|| stand_in(&marks, "?"));
                                    spend(sname.len() + ext_env.size());
                                    let inner = format!(
                                        "{doms}{}{}{idx}",
                                        sort_under(sname, &ext_env.bound),
                                        pnames(penv.bound.len(), &ext_env.bound)
                                    );
                                    ext_env.truncate(outside);
                                    fields += &if nd == 0 {
                                        format!("({} : {inner}) → ", named(x))
                                    } else {
                                        format!("({} : ({inner})) → ", named(x))
                                    };
                                    all_env.push(Bound::Name(x.to_string()));
                                }
                                other => return Err(r.err(format!("unknown field tag {other}"))),
                            }
                        }
                        let sort = r.u32()? as usize;
                        let ni = r.uint()? as usize;
                        let mut idx = String::new();
                        for _ in 0..ni.min(bytes.len()) {
                            within!(r);
                            let t = r.index(n, "node")?;
                            idx += &format!(" {}", p.term(t, &level_names, &mut ext_env));
                        }
                        let nd = r.uint()? as usize;
                        let mut dims = String::new();
                        for _ in 0..nd.min(bytes.len()) {
                            within!(r);
                            let d = tables.strings[r.index(tables.strings.len(), "string")?];
                            dims += &format!("({} : 𝕀) → ", named(d));
                            all_env.push(Bound::Name(d.to_string()));
                        }
                        let nb = r.uint()? as usize;
                        let mut faces: Vec<String> = Vec::new();
                        for _ in 0..nb.min(bytes.len()) {
                            within!(r);
                            let phi = r.index(n, "node")?;
                            let m = r.index(n, "node")?;
                            faces.push(format!(
                                "{} ↦ {}",
                                p.term(phi, &level_names, &mut all_env),
                                p.term(m, &level_names, &mut all_env)
                            ));
                        }
                        let sname = sorts.get(sort).cloned();
                        let sname = &sname.unwrap_or_else(|| stand_in(&marks, "?"));
                        spend(sname.len() + ext_env.size());
                        let bdry = if faces.is_empty() {
                            String::new()
                        } else {
                            format!(" [{}]", faces.join(" | "))
                        };
                        out += &format!(
                            "  {} : {fields}{dims}{}{}{idx}{bdry}\n",
                            named(cname),
                            sort_under(sname, &ext_env.bound),
                            pnames(penv.bound.len(), &ext_env.bound)
                        );
                        own_cons.borrow_mut().push((sort as u32, cname.to_string()));
                    }
                    out.push('\n');
                }
            }
            other => return Err(r.err(format!("unknown item tag {other}"))),
        }
        within!(r);
        if marks.get() > 0 {
            let at_a_limit = too_deep.get() || visits.get() > PRINT_NODE_BUDGET;
            let no_listing = r.err(format!(
                "`{}` has no listing: {}",
                (done_names.first()).map_or("an item".into(), |n| crate::names::stated(n)),
                if too_deep.get() {
                    format!(
                        "it is nested too deep to be listed on the {} MiB of stack that the listing runs with",
                        stack.bytes() >> 20
                    )
                } else if visits.get() > PRINT_NODE_BUDGET {
                    format!("written out as a tree it has more than {PRINT_NODE_BUDGET} nodes")
                } else {
                    "the file is malformed".to_string()
                }
            ));
            if !at_a_limit {
                return Err(no_listing);
            }
            let its_type = out[begins..typed.unwrap_or(begins)].lines();
            spend(no_listing.message.len());
            let said = no_listing.message.lines().chain(its_type);
            let said = String::from_iter(said.map(|it| format!("-- {it}\n")));
            out.truncate(begins);
            out += &(said + "\n");
            marks.set(0);
            passed_over.push(DecodeError {
                at_a_limit,
                ..no_listing
            });
        }
        item_names.push(done_names);
        item_cons.push(own_cons.into_inner());
    }
    if r.left() > 0 {
        return Err(r.err("bytes after the last item"));
    }
    Ok((out, passed_over))
}

/// A sort of the declaration in a constructor's line, `env` being the names in scope there: it is
/// written as a variable bound outside all of them would be.
fn sort_under(sort: &str, env: &[Bound]) -> String {
    let outermost = [Bound::Name(sort.to_string())];
    variable(&[&outermost, env].concat(), 0, false)
}

/// ` p₁ … pₙ` — the parameters a sort is applied to in a constructor's line: the first `np` names of
/// `env`, the names in scope there, each written as the variable it is.
pub(crate) fn pnames(np: usize, env: &[Bound]) -> String {
    (0..np)
        .map(|l| format!(" {}", variable(env, l, false)))
        .collect()
}

/// The variable that `env[l]` binds, `env` being the names in scope, innermost last. A bare name
/// means the NEAREST name of that spelling; the mark says how many nearer ones to pass over (names
/// the printer did not choose can spell the same: a label under a label, a header's name, `lam*`'s `*`).
/// No name holds `@` bare ([`quote`]), so the mark cannot be part of one. The mark is
/// written when there are any, and also at 0 where the bare word would read as something else:
/// for a variable spelled like one of the seven constant words, and where the caller says it is
/// `needed` (at the head of an application).
pub(crate) fn variable(env: &[Bound], l: usize, needed: bool) -> String {
    // (nearer ones are counted by the name, however each is written: `7` and `"7"` are one spelling)
    let name = env[l].name();
    let nearer = env[l + 1..].iter().filter(|n| n.name() == name).count();
    env[l].past(nearer, needed)
}

/// The names in scope while a term is written, indexed so that a lookup need not walk them all.
#[derive(Clone, Default)]
struct InScope {
    /// the innermost last
    bound: Vec<Bound>,
    /// of each name, its places in `bound`, in order
    places: TextMap<String, Vec<usize>>,
    /// Of each string that names binders, the first number that may be free. The numbers below it
    /// stay taken while the binder that set it is in scope: what took them stands outside that
    /// binder, or holds for the whole item.
    next: Map<u64, u32>,
}

impl InScope {
    fn push(&mut self, it: Bound) {
        let places = self.places.entry(it.name().to_string()).or_default();
        places.push(self.bound.len());
        self.bound.push(it);
    }

    fn truncate(&mut self, depth: usize) {
        for it in self.bound.drain(depth..) {
            (self.places.get_mut(it.name()).expect("pushed")).pop();
        }
    }

    /// The bytes of the names in scope.
    fn size(&self) -> usize {
        self.bound.iter().map(|it| it.name().len() + 1).sum()
    }

    fn has(&self, name: &str) -> bool {
        (self.places.get(name)).is_some_and(|places| !places.is_empty())
    }

    /// [`variable`], for the name at place `l` of `bound`.
    fn variable(&self, l: usize, needed: bool) -> String {
        let places = self.places.get(self.bound[l].name()).expect("pushed");
        let nearer = places.len() - places.partition_point(|at| *at <= l);
        self.bound[l].past(nearer, needed)
    }
}

/// A name in scope. (It has no `==`: names are compared by [`Bound::name`], however they are written.)
#[derive(Clone)]
pub(crate) enum Bound {
    /// A label of a record type, which binds in the fields after it.
    Label(String),
    /// Any other: a header's name, a binder the printer names, `lam*`'s `*`.
    Name(String),
}

impl Bound {
    fn name(&self) -> &str {
        let (Bound::Label(name) | Bound::Name(name)) = self;
        name
    }

    /// How a variable bound here is written when `nearer` closer names share its spelling ([`variable`]).
    fn past(&self, nearer: usize, needed: bool) -> String {
        match nearer {
            0 if !needed && !LISTING_ATOMS.contains(&self.name()) => self.written(),
            skip => format!("{}@{skip}", self.written()),
        }
    }

    /// The name as it is written where a variable means it, which is as it is written where it is bound. A
    /// name spelled `*` (`lam*`'s, or a label or header name the file spells so) alone stays UNQUOTED
    /// here, as the kernel's sexp notation writes `lam*`'s variable; [`variable`] always marks it
    /// (`*@0`), so a bare `*` in a term is the constant (no binder the printer names is `*`).
    fn written(&self) -> String {
        match self {
            _ if self.name() == "*" => "*".to_string(),
            Bound::Label(name) => label_name(name),
            Bound::Name(name) => quote(name),
        }
    }
}

/// A name as the listing writes it ([`crate::names::text_name`]): in double quotes when, among others, it
/// holds a delimiter of the text format (`@` among them: a bare word with `@` in it is therefore never a
/// name), is one of its words, or is spelled like a number.
fn quote(name: &str) -> String {
    crate::names::text_name(name).into_owned()
}

/// A label of `Sg`, of `rec` or of a projection: like [`quote`], except that a number as one writes it
/// stands bare, as a label does in the text format.
fn label_name(name: &str) -> String {
    crate::names::text_label(name).into_owned()
}

/// What is written where a part of an item should stand, counted: [`print`] then gives no listing.
fn stand_in(marks: &std::cell::Cell<u64>, text: &str) -> String {
    marks.set(marks.get() + 1);
    text.to_string()
}

/// The words the listing prints bare for a term that is not a variable (the seven arms of
/// [`SxPrinter::write`] that print no parentheses; the `‹…›` markers aside). No binder the printer
/// names gets one of these spellings, so a bare word that it chose always means that variable and
/// never one of these constants. Names that it does not choose are printed as the file
/// has them and can still spell one: every header name (a record parameter the file calls `F`,
/// a field it calls `top`), a record type's field labels, and `lam*`'s binder, which is always
/// `*`. A VARIABLE so spelled is therefore printed with its mark even when nothing hides it,
/// `F@0`, `*@0`: wherever a term stands, a bare one of these words is the constant. (The word
/// still stands bare where a name is bound or a label written, as a global's name after its head
/// (`(def I)`), and in a level slot (after `Type`, and the ℓ… after a global's name), where a level
/// parameter is written by its name.)
const LISTING_ATOMS: [&str; 7] = ["I", "i0", "i1", "F", "top", "bot", "*"];

struct SxPrinter<'a> {
    tables: &'a Tables<'a>,
    nodes: &'a [PNode],
    /// the items before this one: their names, and their (sort, constructor) lists
    item_names: &'a [Vec<String>],
    item_cons: &'a [Vec<(u32, String)>],
    /// this item's position, and — for a data declaration, whose boundary terms may name them —
    /// its own sorts and the constructors listed so far
    me: u32,
    own_sorts: &'a std::cell::RefCell<Vec<String>>,
    own_cons: &'a std::cell::RefCell<Vec<(u32, String)>>,
    /// nodes printed so far for this item ([`PRINT_NODE_BUDGET`])
    visits: &'a std::cell::Cell<u64>,
    /// whether the listing ran out of stack
    too_deep: &'a std::cell::Cell<bool>,
    /// how often a mark (`‹…›`, `‹bad child›`, …) was written where a part of the item should stand:
    /// [`print`] then gives no listing. (A mark lexes as a name, so a reader could not tell.)
    marks: &'a std::cell::Cell<u64>,
    /// the bytes of the listing so far, and the most that it may come to
    spent: &'a std::cell::Cell<u64>,
    most: u64,
    /// every field label of every record type among this item's nodes, sorted: a label is printed
    /// as the file has it and binds in the fields after it, so no binder the printer names spells it
    labels: &'a [&'a str],
    stack: antt_terms::StackBudget,
}

/// How many node occurrences ONE item's listing prints before [`print`] gives up: more than all the
/// items of the 388 artifacts measured hold together (4.6 million nodes), so no
/// honest item comes near it, while an adversarial ladder of shared nodes, which unfolds to an
/// exponential tree, is given up after a bounded amount of work.
pub(crate) const PRINT_NODE_BUDGET: u64 = 5_000_000;

/// How long one listing may be. A node may be written with a name of any length, so the count of nodes alone bounds no memory.
pub const LISTING_BYTE_BUDGET: u64 = 1 << 29;

impl SxPrinter<'_> {
    fn mark(&self, text: &str) -> String {
        stand_in(self.marks, text)
    }
    fn s(&self, i: u64) -> &str {
        self.tables
            .strings
            .get(i as usize)
            .copied()
            .unwrap_or_else(|| {
                self.marks.set(self.marks.get() + 1);
                "?"
            })
    }
    fn level(&self, i: u64, level_names: &[&str]) -> String {
        match self.tables.levels.get(i as usize) {
            Some(l) => l.show_with(&|p: LevelParam| {
                level_names
                    .get(p.0 as usize)
                    .map_or_else(|| self.mark(&format!("α{}", p.0)), |s| quote(s))
            }),
            None => self.mark("?"),
        }
    }
    fn reference(&self, i: u64) -> String {
        let own_sorts = self.own_sorts.borrow();
        let own_cons = self.own_cons.borrow();
        // an item's names and constructors: an earlier item's, or this declaration's own so far
        let names = |k: u32| -> Option<&[String]> {
            if k == self.me {
                Some(&own_sorts[..])
            } else {
                self.item_names.get(k as usize).map(Vec::as_slice)
            }
        };
        let cons = |k: u32| -> Option<&[(u32, String)]> {
            if k == self.me {
                Some(&own_cons[..])
            } else {
                self.item_cons.get(k as usize).map(Vec::as_slice)
            }
        };
        let unknown = || self.mark("‹?›");
        match self.tables.refs.get(i as usize) {
            Some(Ref::Def(n) | Ref::Sort(n) | Ref::Record(n)) => quote(n),
            Some(Ref::Con(s, c)) => format!("{}.{}", quote(s), quote(c)),
            Some(Ref::LocalDef(k) | Ref::LocalRecord(k)) => names(*k)
                .and_then(|v| v.first())
                .map_or_else(unknown, |n| quote(n)),
            Some(Ref::LocalSort(k, s)) => names(*k)
                .and_then(|v| v.get(*s as usize))
                .map_or_else(unknown, |n| quote(n)),
            Some(Ref::LocalCon(k, c)) => match cons(*k).and_then(|v| v.get(*c as usize)) {
                Some((sort, cn)) => format!(
                    "{}.{}",
                    names(*k)
                        .and_then(|v| v.get(*sort as usize))
                        .map_or_else(unknown, |n| quote(n)),
                    quote(cn)
                ),
                None => unknown(),
            },
            None => unknown(),
        }
    }

    /// If node `i` is a variable that `env` reaches: which of its names binds it.
    fn variable_at(&self, i: usize, env: &InScope) -> Option<usize> {
        match self.nodes.get(i)? {
            PNode { tag: tag::VAR, ops } => {
                (env.bound.len()).checked_sub((*ops.first()? as usize).checked_add(1)?)
            }
            _ => None,
        }
    }

    /// Node `i` as an s-expression under binders `env` (innermost last).
    fn term(&self, i: usize, lv: &[&str], env: &mut InScope) -> String {
        let mut out = String::new();
        self.write(i, lv, env, &mut out);
        self.spent
            .set(self.spent.get().saturating_add(out.len() as u64));
        out
    }

    /// Whether the listing, with `more` bytes of the term being written, is too long: then it stays too long.
    fn over(&self, more: usize) -> bool {
        let over = self.spent.get().saturating_add(more as u64) > self.most;
        if over {
            self.spent.set(u64::MAX);
        }
        over
    }

    /// A fresh printed name for binder string index `s`, with its number: the file's name, with 1, 2, …
    /// appended until it is neither the name of a binder in scope, nor one of the listing's
    /// own atoms (an inner `i` under an outer `i` reads `i2`: `i1` is the interval's
    /// endpoint), nor a record type's field label anywhere in this item (a label under the
    /// binder would otherwise take over the binder's name in the fields after it), nor `sys`
    /// (a binder node is written `(i t)`: a dimension so spelled would read as a system). `_` is
    /// treated like any other name: in an artifact a variable is an index, so a `_` binder
    /// can be referred to (a constructor's unnamed fields become `_` binders that the case's
    /// body uses).
    // (out of line, so that its locals stay out of `write`'s frame, which sets how deep a nest can be listed)
    #[inline(never)]
    fn fresh(&self, s: u64, env: &InScope) -> (String, u32) {
        let base = self.s(s);
        let numbered = |n: u32| match n {
            0 => (base.to_string(), n),
            _ => (format!("{base}{n}"), n),
        };
        let free = |(name, _): &(String, u32)| {
            !(env.has(name)
                || LISTING_ATOMS.contains(&name.as_str())
                || name == "sys"
                || self.labels.binary_search(&name.as_str()).is_ok())
        };
        let from = env.next.get(&s).copied().unwrap_or(0);
        (from..).map(numbered).find(free).expect("one is free")
    }

    /// [`SxPrinter::term`], appended to `out`. One buffer serves the whole term: were each node's
    /// text made from its children's texts, a nest `n` deep would copy its innermost text `n` times
    /// (six minutes for the artifact that showed it, whose listing is 44 MB of nested numerals).
    fn write(&self, i: usize, lv: &[&str], env: &mut InScope, out: &mut String) {
        let Some(node) = self.nodes.get(i) else {
            return out.push_str(&self.mark("‹bad child›"));
        };
        // the listing prints a tree: a body whose sharing makes that tree enormous (no honest
        // module's does) is not followed to the end
        let visits = self.visits.get() + 1;
        self.visits.set(visits);
        if self.stack.exhausted() {
            self.too_deep.set(true);
        }
        if visits > PRINT_NODE_BUDGET || self.too_deep.get() || self.over(out.len()) {
            return out.push_str(&self.mark("‹…›"));
        }
        let o = &node.ops;
        // a child is a back-distance 1 ≤ Δ ≤ i; anything else (which the loader refuses) prints
        // as a marker rather than recursing — Δ = 0 would be this node itself
        let ch = |k: usize| -> usize {
            match o.get(k).copied().unwrap_or(0) as usize {
                d if d >= 1 && d <= i => i - d,
                _ => usize::MAX,
            }
        };
        // child `k`
        macro_rules! child {
            ($k:expr) => {
                self.write(ch($k), lv, env, out)
            };
        }
        // `(head c₀ c₁ …)` over the children named
        macro_rules! form {
            ($head:literal $(, $k:expr)*) => {{
                out.push_str(concat!("(", $head));
                $(out.push(' '); child!($k);)*
                out.push(')');
            }};
        }
        // `(head c₀ c₁ …)` over the run of children whose length stands at `from` (a space after
        // the head also when the run is empty)
        macro_rules! run {
            ($head:literal, $from:expr) => {{
                out.push_str(concat!("(", $head, " "));
                for k in 0..o.get($from).copied().unwrap_or(0) as usize {
                    if k > 0 {
                        out.push(' ');
                    }
                    child!($from + 1 + k);
                }
                out.push(')');
            }};
        }
        // `(head x b)`: child `k` under the binder named by string `o[0]`; the children in `before`
        // stand between the name and it, outside the binder (the name can be chosen first: it
        // goes by the names in scope, and `write` leaves those as it found them)
        macro_rules! under {
            ($open:literal, [$($before:expr),*], $k:expr) => {{
                let (x, number) = self.fresh(o[0], env);
                out.push_str($open);
                out.push_str(&quote(&x));
                $(out.push(' '); child!($before);)*
                out.push(' ');
                env.push(Bound::Name(x));
                let was = env.next.insert(o[0], number + 1);
                child!($k);
                env.next.insert(o[0], was.unwrap_or(0));
                env.truncate(env.bound.len() - 1);
                out.push(')');
            }};
        }
        // `(head g ℓ…)`: the global `o[0]` at the levels whose number stands at `o[1]`
        macro_rules! global {
            ($head:literal) => {{
                out.push_str(concat!("(", $head, " "));
                out.push_str(&self.reference(o[0]));
                for k in 0..o.get(1).copied().unwrap_or(0) as usize {
                    if self.over(out.len()) {
                        break;
                    }
                    out.push(' ');
                    out.push_str(&self.level(o.get(2 + k).copied().unwrap_or(0), lv));
                }
                out.push(')');
            }};
        }
        match node.tag {
            tag::VAR => {
                let ix = o[0] as usize;
                // (an index no scope reaches, in a malformed file as large as it likes)
                match (ix.checked_add(1)).and_then(|n| env.bound.len().checked_sub(n)) {
                    Some(l) => out.push_str(&env.variable(l, false)),
                    None => out.push_str(&self.mark(&format!("‹unbound {ix}›"))),
                }
            }
            tag::DEF => global!("def"),
            tag::LET => under!("(let ", [1, 2], 3),
            tag::THE => form!("the", 0, 1),
            tag::TYPE => {
                out.push_str("(Type ");
                out.push_str(&self.level(o[0], lv));
                out.push(')');
            }
            tag::PI => under!("(Pi ", [1], 2),
            tag::LAM => under!("(lam ", [], 1),
            // (a variable applied carries its mark, so that an unmarked word after `(` is a head)
            tag::APP => {
                out.push('(');
                match self.variable_at(ch(0), env) {
                    Some(l) => out.push_str(&env.variable(l, true)),
                    None => child!(0),
                }
                out.push(' ');
                child!(1);
                out.push(')');
            }
            // (`(Sg ` and `(rec ` keep their space when there is no field)
            tag::RECTY | tag::REC => {
                out.push_str(if node.tag == tag::RECTY {
                    "(Sg "
                } else {
                    "(rec "
                });
                let depth = env.bound.len();
                for k in 0..o[0] as usize {
                    if self.over(out.len()) {
                        break;
                    }
                    if k > 0 {
                        out.push(' ');
                    }
                    let label = self.s(o[1 + 2 * k]);
                    out.push('(');
                    out.push_str(&label_name(label));
                    out.push(' ');
                    child!(2 + 2 * k);
                    out.push(')');
                    // a record type's label binds in the fields after it; a literal's binds nothing
                    if node.tag == tag::RECTY {
                        env.push(Bound::Label(label.to_string()));
                    }
                }
                env.truncate(depth);
                out.push(')');
            }
            tag::PROJ => {
                out.push_str("(. ");
                child!(0);
                out.push(' ');
                out.push_str(&label_name(self.s(o[1])));
                out.push(')');
            }
            tag::DATATY => global!("data"),
            // (the payload's bytes in the order stored, each in hexadecimal: no extension is at hand
            // to print what they mean)
            tag::LIT => {
                let bytes: Vec<String> = o[2..].iter().map(|b| format!("{b:02x}")).collect();
                out.push_str(&format!(
                    "(lit {} [{}])",
                    quote(self.s(o[0])),
                    bytes.join(" ")
                ));
            }
            tag::CON => {
                out.push_str("(con ");
                out.push_str(&self.reference(o[0]));
                for k in 0..o.get(1).copied().unwrap_or(0) as usize {
                    out.push(' ');
                    child!(2 + k);
                }
                out.push(')');
            }
            tag::ELIM => global!("elim"),
            tag::PATHCON => global!("pcon"),
            tag::RECORDTY => global!("record"),
            tag::ITYPE => out.push('I'),
            tag::I0 => out.push_str("i0"),
            tag::I1 => out.push_str("i1"),
            tag::COFTYPE => out.push('F'),
            tag::COFEQ => form!("=", 0, 1),
            tag::COFAND => form!("and", 0, 1),
            tag::COFOR => form!("or", 0, 1),
            tag::COFTOP => out.push_str("top"),
            tag::COFBOT => out.push_str("bot"),
            tag::COFSYM => out.push_str(&format!("(sym {})", self.reference(o[0]))),
            tag::PRFTYPE => form!("Prf", 0),
            tag::PRF => out.push('*'),
            tag::BIND => under!("(", [], 1),
            tag::ILAM => under!("(ilam ", [], 1),
            tag::CLAM => under!("(clam ", [], 1),
            // `λ*:φ. t` binds the proof of φ in t (written `*`, as the kernel's sexp reader has it)
            tag::LAMP => {
                out.push_str("(lam* ");
                child!(0);
                out.push(' ');
                env.push(Bound::Name("*".to_string()));
                child!(1);
                env.truncate(env.bound.len() - 1);
                out.push(')');
            }
            tag::EXT => under!("(Ext ", [], 1),
            tag::EXTBODY => {
                out.push('(');
                child!(0);
                out.push(' ');
                child!(1);
                out.push(')');
            }
            tag::EXTLAM => under!("(elam ", [], 1),
            tag::EXTAPP => run!("eapp", 0),
            tag::SUBTY => form!("Sub", 0, 1, 2),
            tag::INS => form!("in_s", 0),
            tag::OUTS => form!("out_s", 0),
            // the children two by two: `(sys (φ t) (ψ u))`
            tag::SYS => {
                let n = o.first().copied().unwrap_or(0) as usize;
                out.push_str("(sys");
                for k in 0..n {
                    out.push_str(if k % 2 == 0 { " (" } else { " " });
                    child!(1 + k);
                    if k % 2 == 1 || k + 1 == n {
                        out.push(')');
                    }
                }
                out.push(')');
            }
            tag::COE => form!("coe", 0, 1, 2, 3),
            tag::FCOE => form!("fcoe", 0, 1, 2, 3),
            tag::TCOE => run!("tcoe", 0),
            // `((X p₁) p₂)`, as an application is listed
            tag::SPEC => {
                out.push_str(&"(".repeat((o.len() - 1).saturating_sub(1)));
                for k in 1..o.len() {
                    out.push_str(if k > 1 { " " } else { "" });
                    child!(k);
                    out.push_str(if k > 1 { ")" } else { "" });
                }
            }
            tag::HCOM => run!("hcom", 0),
            tag::V => form!("V", 0, 1, 2, 3),
            tag::VIN => run!("vin", 0),
            tag::VPROJ => run!("vproj", 0),
            tag::BOX => run!("box", 0),
            tag::CAP => run!("cap", 0),
            other => out.push_str(&self.mark(&format!("‹tag {other}›"))),
        }
    }
}
