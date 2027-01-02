// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Finished terms as parts of the wire, each with lists of names and levels of its own.

use crate::globals::{DataId, DefId, Globals, RecId};
use crate::level::{GONE, MOST_PARAMETERS};
use crate::machine::Machine;
use crate::term::{Binder, BlankId, Level, Levels, Name, Node, Tm, tag};

pub fn put(out: &mut Vec<u8>, mut n: u128) {
    while n >= 128 {
        out.push(n as u8 | 128);
        n >>= 7;
    }
    out.push(n as u8);
}

pub fn put_text(out: &mut Vec<u8>, text: &[u8]) {
    put(out, text.len() as u128);
    out.extend(text);
}

/// The nodes of one part: `term` gives the numbers of roots, `finish` writes the list.
#[derive(Default)]
pub struct Writer {
    /// the head of the spine that was last found to hold no redex
    plain: Tm,
    nodes: Vec<u8>,
    count: u32,
    /// terms, names and levels, which lie in one store: what each is in its list
    placed: Places,
    names: u32,
    levels: u32,
    stack: Vec<u32>,
    after: Vec<u8>,
    /// the names and levels of the part, each with its number
    listed: Vec<(u32, u32)>,
    front: Front,
    /// terms whose nodes are asked for, and of the last part their numbers there, each with its place in `asked`
    pub asked: Vec<Tm>,
    pub found: Vec<(u32, usize)>,
    /// what the nodes so far name, as `mention` gives it
    pub mentions: Vec<u64>,
    /// of the level parameters that no declaration has the last that was written, or else a blank
    pub open: Option<Result<BlankId, u32>>,
    /// it writes for a reader: a level that was given up is written as its bound
    pub shows: bool,
}

/// The definition of which this may be the word.
pub fn definition_of(mention: u64) -> Option<DefId> {
    (mention & 3 == 0).then_some(DefId((mention >> 2) as u32))
}

/// A word for the item, constructor or universe that the node is.
#[inline]
pub fn mention(m: &Machine, t: Tm) -> Option<u64> {
    let (kind, it): (_, u64) = match m.terms.node(t) {
        Node::Def(DefId(it), _) | Node::Record(RecId(it), _) => (0, it.into()),
        Node::Data(DataId(it), ..) | Node::Elim(DataId(it), ..) => (0, it.into()),
        Node::Con(c, _) | Node::PathCon(c, _) => (1, c.0.into()),
        Node::Type(l) => (2, l.0.into()),
        _ => return None,
    };
    Some(it << 2 | kind)
}

/// The type with which two parts begin: its nodes, how many they are, and how many names and levels they list.
#[derive(Default)]
struct Front {
    ty: Tm,
    nodes: Vec<u8>,
    counts: [u32; 3],
    listed: Vec<(u32, u32)>,
}

/// A row is a place of the store over a number. Those past `last` are free.
#[derive(Default)]
struct Places {
    rows: Vec<u64>,
    last: usize,
    taken: usize,
}

impl Places {
    #[inline]
    fn row(&self, key: u32) -> usize {
        let mut at = (u64::from(key).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) as usize;
        loop {
            at &= self.last;
            let it = self.rows[at];
            if it == 0 || (it >> 32) as u32 == key {
                return at;
            }
            at += 1;
        }
    }

    #[inline]
    fn get(&self, key: u32) -> Option<u32> {
        let it = *self.rows.get((self.taken > 0).then(|| self.row(key))?)?;
        (it != 0).then_some(it as u32)
    }

    /// Of a key that it does not have.
    #[inline]
    fn put(&mut self, key: u32, value: u32) {
        if 2 * self.taken >= self.last {
            self.grow();
        }
        let at = self.row(key);
        self.rows[at] = u64::from(key) << 32 | u64::from(value);
        self.taken += 1;
    }

    #[cold]
    fn grow(&mut self) {
        let old = Vec::from_iter(self.rows.iter().take(self.last + 1).copied());
        self.clear();
        crate::machine::lengthen(&mut self.rows, 128.max(4 * old.len()), 0);
        self.last = 128.max(4 * old.len()) - 1;
        for it in old.into_iter().filter(|&it| it != 0) {
            let at = self.row((it >> 32) as u32);
            self.rows[at] = it;
            self.taken += 1;
        }
    }

    fn clear(&mut self) {
        let used = self.rows.len().min(self.last + 1);
        self.rows[..used].fill(0);
        self.rows.truncate(1 << 16);
        (self.last, self.taken) = (self.last.min(127), 0);
    }
}

/// A telescope as it is written: names and types.
pub type Named = Vec<(Name, Tm)>;

/// A field of a constructor: its name, and its type, or domains, sort and indices.
pub enum FieldOf {
    Ext(Name, Tm),
    Rec(Name, Named, u32, Vec<Tm>),
}

pub struct ConOf {
    pub fields: Vec<FieldOf>,
    pub sort: u32,
    pub indices: Vec<Tm>,
    pub dims: Vec<Name>,
    pub boundary: Vec<[Tm; 2]>,
}

fn texts(out: &mut Vec<u8>, all: &[&str]) {
    put(out, all.len() as u128);
    all.iter().for_each(|it| put_text(out, it.as_bytes()));
}

impl Writer {
    /// A part: its tag, its id if it has one, the nodes, and what `rest` writes after them.
    fn part(
        &mut self,
        tag: u8,
        id: Option<u32>,
        rest: impl FnOnce(&mut Self, &mut Vec<u8>),
    ) -> Vec<u8> {
        let mut after = std::mem::take(&mut self.after);
        after.clear();
        rest(self, &mut after);
        let mut out = Vec::with_capacity(16 + self.nodes.len() + after.len());
        out.push(tag);
        id.into_iter().for_each(|id| put(&mut out, id.into()));
        let each = |(k, t): (usize, &Tm)| Some((self.placed.get(t.0)?, k));
        self.found = self.asked.iter().enumerate().filter_map(each).collect();
        self.finish(&mut out);
        out.extend(&after);
        self.after = after;
        out
    }

    fn root(&mut self, m: &mut Machine, out: &mut Vec<u8>, t: Tm) {
        put(out, self.term(m, t).into());
    }

    fn roots(&mut self, m: &mut Machine, out: &mut Vec<u8>, ts: &[Tm]) {
        put(out, ts.len() as u128);
        ts.iter().for_each(|&t| self.root(m, out, t));
    }

    fn tele(&mut self, m: &mut Machine, out: &mut Vec<u8>, tele: &Named) {
        put(out, tele.len() as u128);
        for &(x, t) in tele {
            put_text(out, m.text_of(x).as_bytes());
            self.root(m, out, t);
        }
    }

    /// Part 1. `kind` 0: type and body; 1: an axiom; 2: sealed; 3: a symbol, whose bound is `ty`; 4: no body yet.
    pub fn def(
        &mut self,
        m: &mut Machine,
        id: u32,
        levels: &[&str],
        rank: u128,
        kind: u8,
        ty: Tm,
        body: Option<Tm>,
    ) -> Vec<u8> {
        if let (2, Node::Sub(a, ..)) = (kind, m.node(ty))
            && a == std::mem::take(&mut self.front.ty)
        {
            std::mem::swap(&mut self.nodes, &mut self.front.nodes);
            [self.count, self.names, self.levels] = self.front.counts;
            (self.front.listed.iter()).for_each(|&(key, n)| self.placed.put(key, n));
            self.placed.put(a.0, self.count - 1);
        }
        self.part(1, Some(id), |w, out| {
            texts(out, levels);
            put(out, rank);
            out.push(kind);
            ([ty].into_iter().chain(body)).for_each(|t| w.root(m, out, t));
        })
    }

    /// The next part begins with this type, and so does the sealed constant of that type, if it comes.
    pub fn begin_with(&mut self, m: &mut Machine, ty: Tm) {
        if self.term(m, ty) + 1 == self.count {
            self.front.ty = ty;
            self.front.nodes.clone_from(&self.nodes);
            self.front.counts = [self.count, self.names, self.levels];
            self.front.listed.clone_from(&self.listed);
        }
    }

    /// For another task.
    pub fn reset(&mut self) {
        self.finish(&mut Vec::new());
        self.front.ty = Tm(0);
        self.mentions.clear();
        self.open = None;
    }

    /// Part 2.
    pub fn data(
        &mut self,
        m: &mut Machine,
        id: u32,
        (levels, universe): (&[&str], Level),
        params: &Named,
        sorts: &[Named],
        cons: &[ConOf],
    ) -> Vec<u8> {
        self.part(2, Some(id), |w, out| {
            texts(out, levels);
            w.open = w.open.max(Self::put_level(m, (out, false), universe));
            w.tele(m, out, params);
            put(out, sorts.len() as u128);
            sorts.iter().for_each(|indices| w.tele(m, out, indices));
            put(out, cons.len() as u128);
            for con in cons {
                put(out, con.fields.len() as u128);
                for field in &con.fields {
                    match field {
                        &FieldOf::Ext(x, ty) => {
                            out.push(0);
                            put_text(out, m.text_of(x).as_bytes());
                            w.root(m, out, ty);
                        }
                        FieldOf::Rec(x, doms, sort, indices) => {
                            out.push(1);
                            put_text(out, m.text_of(*x).as_bytes());
                            w.tele(m, out, doms);
                            put(out, (*sort).into());
                            w.roots(m, out, indices);
                        }
                    }
                }
                put(out, con.sort.into());
                w.roots(m, out, &con.indices);
                put(out, con.dims.len() as u128);
                (con.dims.iter()).for_each(|&i| put_text(out, m.text_of(i).as_bytes()));
                w.roots(m, out, con.boundary.as_flattened());
            }
        })
    }

    /// Part 3.
    pub fn record(
        &mut self,
        m: &mut Machine,
        id: u32,
        (levels, universe): (&[&str], Level),
        params: &Named,
        fields: &Named,
    ) -> Vec<u8> {
        self.part(3, Some(id), |w, out| {
            texts(out, levels);
            w.open = w.open.max(Self::put_level(m, (out, false), universe));
            w.tele(m, out, params);
            w.tele(m, out, fields);
        })
    }

    /// Part 4.
    pub fn gift(&mut self, m: &mut Machine, id: u32, body: Tm) -> Vec<u8> {
        self.part(4, Some(id), |w, out| w.root(m, out, body))
    }

    /// Part 5. `kind` 0: type, term; 1: two types; 2: two terms and their type. `first`: ids on the wire.
    pub fn judge(
        &mut self,
        m: &mut Machine,
        first: &[u32],
        levels: &[&str],
        kind: u8,
        terms: &[Tm],
    ) -> Vec<u8> {
        self.part(5, None, |w, out| {
            put(out, first.len() as u128);
            first.iter().for_each(|&id| put(out, id.into()));
            texts(out, levels);
            out.push(kind);
            terms.iter().for_each(|&t| w.root(m, out, t));
        })
    }

    /// The term has its node.
    pub fn has(&self, t: Tm) -> bool {
        self.placed.get(t.0).is_some()
    }

    /// `nodes` of the wire; the writer is as new.
    pub fn finish(&mut self, out: &mut Vec<u8>) {
        put(out, self.count.into());
        out.append(&mut self.nodes);
        (self.count, self.names, self.levels) = (0, 0, 0);
        self.placed.clear();
        self.plain = Tm(0);
        self.listed.clear();
        self.stack.clear();
    }

    /// `level` of the wire.
    /// Returns a parameter that no declaration has.
    fn put_level(
        m: &Machine,
        (out, shows): (&mut Vec<u8>, bool),
        l: Level,
    ) -> Option<Result<BlankId, u32>> {
        let pairs = || (m.terms.level_pairs(l)).filter(|it| !(shows && it.0 == GONE));
        put(out, m.terms.level_constant(l).into());
        put(out, pairs().count() as u128);
        for (p, k) in pairs() {
            put(out, p.into());
            put(out, k.into());
        }
        let all = m.terms.level_pairs(l).map(|it| it.0);
        all.filter(|&p| p >= MOST_PARAMETERS).last().map(Err)
    }

    #[inline(always)]
    fn number(&mut self, n: u32) {
        match n {
            ..128 => self.nodes.push(n as u8),
            _ => self.long_number(n),
        }
    }

    fn long_number(&mut self, mut n: u32) {
        while n >= 128 {
            self.nodes.push(n as u8 | 128);
            n >>= 7;
        }
        self.nodes.push(n as u8);
    }

    /// The children's numbers, from this place of the stack on.
    fn stacked(&mut self, m: &mut Machine, ts: &[Tm]) -> usize {
        let from = self.stack.len();
        for &t in ts {
            let k = self.term(m, t);
            self.stack.push(k);
        }
        from
    }

    fn unstacked(&mut self, me: u32, count: bool, from: usize) -> u32 {
        if count {
            self.number((self.stack.len() - from) as u32);
        }
        (from..self.stack.len()).for_each(|k| self.number(me - self.stack[k]));
        self.stack.truncate(from);
        me
    }

    fn name(&mut self, g: &Globals, n: Name) {
        // (no place of the store is 1)
        if let Some(known) = self.placed.get(n.0.max(1)) {
            return self.number(known);
        }
        self.placed.put(n.0.max(1), self.names);
        self.listed.push((n.0.max(1), self.names));
        self.number(self.names);
        self.names += 1;
        match n {
            Name(0) => put_text(&mut self.nodes, b"_"),
            _ => {
                let text = g.terms.spelling(n);
                self.number(text.len() as u32);
                self.nodes.extend(text);
            }
        }
    }

    fn level(&mut self, m: &Machine, l: Level) {
        if let Some(known) = self.placed.get(l.0) {
            return self.number(known);
        }
        self.placed.put(l.0, self.levels);
        self.listed.push((l.0, self.levels));
        self.number(self.levels);
        self.levels += 1;
        self.open = self
            .open
            .max(Self::put_level(m, (&mut self.nodes, self.shows), l));
    }

    fn begin(&mut self, tag: u8) -> u32 {
        self.nodes.push(tag);
        self.count += 1;
        self.count - 1
    }

    fn kids(&mut self, me: u32, count: bool, kids: &[u32]) -> u32 {
        if count {
            self.number(kids.len() as u32);
        }
        kids.iter().for_each(|k| self.number(me - k));
        me
    }

    fn node(&mut self, tag: u8, count: bool, kids: &[u32]) -> u32 {
        let me = self.begin(tag);
        self.kids(me, count, kids)
    }

    fn binder(&mut self, g: &Globals, tag: u8, x: Name, kids: &[u32]) -> u32 {
        let me = self.begin(tag);
        self.name(g, x);
        self.kids(me, false, kids)
    }

    fn named(&mut self, m: &Machine, tag: u8, item: u32, k: Option<u32>, ls: Levels) -> u32 {
        let me = self.begin(tag);
        self.number(m.outer_id(item).1);
        k.into_iter().for_each(|k| self.number(k));
        let ls = m.terms.levels(ls);
        self.number(ls.len() as u32);
        ls.iter().for_each(|&l| self.level(m, l));
        me
    }

    fn all(&mut self, m: &mut Machine, ts: &[Tm]) -> Vec<u32> {
        ts.iter().map(|&t| self.term(m, t)).collect()
    }

    fn literal(&mut self, of: &[u8], bytes: &[u8]) -> u32 {
        let used = match of {
            b"nat" => bytes.iter().rposition(|&b| b != 0).map_or(0, |k| k + 1),
            _ => bytes.len(),
        };
        let me = self.begin(tag::LIT);
        put_text(&mut self.nodes, of);
        put_text(&mut self.nodes, &bytes[..used]);
        me
    }

    /// The number of a term's node. A blank is written under tag 51, which no kernel reads.
    #[inline]
    pub fn term(&mut self, m: &mut Machine, t: Tm) -> u32 {
        let me = (self.placed.get(t.0)).unwrap_or_else(|| self.new_term(m, t));
        // (what many terms share may be written for each)
        m.has_written(self.nodes.len());
        me
    }

    fn new_term(&mut self, m: &mut Machine, t: Tm) -> u32 {
        m.deeper();
        if let Some(head) = m.terms.eliminated(t) {
            // an introduction at the root of a spine is reduced, since the kernel infers no type for it
            let short = if t == self.plain {
                t
            } else {
                m.without_redex(t)
            };
            if short != t {
                let me = self.term(m, short);
                self.placed.put(t.0, me);
                return me;
            }
            self.plain = head;
        }
        self.mentions.extend(mention(m, t));
        let (g, of) = (m.g, m.terms.tag(t));
        let dimension = |k: usize| g.terms.dimensions(t).get(k).copied().unwrap_or(Name(0));
        let me = match g.terms.node(t) {
            Node::Var(i) => {
                let me = self.begin(of);
                self.number(i);
                me
            }
            Node::App(f, args) => {
                let mut f = self.term(m, f);
                for &a in args {
                    let (a, me) = (self.term(m, a), self.count);
                    match [me - f, me - a] {
                        [f @ ..128, a @ ..128] => self.nodes.extend([of, f as u8, a as u8]),
                        [f, a] => {
                            self.nodes.push(of);
                            self.number(f);
                            self.number(a);
                        }
                    }
                    (f, self.count) = (me, me + 1);
                }
                f
            }
            Node::Def(d, ls) => self.named(m, of, d.0, None, ls),
            Node::Record(r, ls) => self.named(m, of, r.0, None, ls),
            Node::Data(d, s, ls) | Node::Elim(d, s, ls, ..) => self.named(m, of, d.0, Some(s), ls),
            Node::PathCon(c, ls) => {
                let (data, at) = m.con_place(c);
                self.named(m, of, data.0, Some(at), ls)
            }
            Node::Con(c, fields) => {
                let from = self.stacked(m, fields);
                let me = self.begin(of);
                self.number(m.outer_id(m.con_place(c).0.0).1);
                self.number(m.con_place(c).1);
                self.unstacked(me, true, from)
            }
            Node::Sym(p) => {
                let me = self.begin(of);
                self.number(m.outer_id(p.0).1);
                me
            }
            Node::Type(l) => {
                let me = self.begin(of);
                self.level(m, l);
                me
            }
            Node::Lam(Binder::Proof(_), _) => {
                let kids = self.all(m, g.terms.children(t));
                self.node(of, false, &kids)
            }
            Node::ExtLam(body) => {
                let body = self.term(m, body);
                self.binder(g, of, dimension(0), &[body])
            }
            Node::Pi(..) | Node::Let(..) | Node::Lam(..) => {
                let from = self.stacked(m, g.terms.children(t));
                let me = self.binder(g, of, g.terms.binder(t), &[]);
                self.unstacked(me, false, from)
            }
            Node::Proj(r, label) => {
                let r = self.term(m, r);
                let me = self.node(of, false, &[r]);
                self.name(g, label);
                me
            }
            Node::RecTy(labels, ts) | Node::Rec(labels, ts) => {
                let from = self.stacked(m, ts);
                let me = self.begin(of);
                self.number(ts.len() as u32);
                for (&label, k) in g.terms.labels(labels).iter().zip(from..) {
                    self.name(g, label);
                    self.number(me - self.stack[k]);
                }
                self.stack.truncate(from);
                me
            }
            Node::Nat(n) => self.literal(b"nat", &n.to_le_bytes()),
            Node::Big(digits) => {
                let bytes = digits.iter().flat_map(|d| d.to_le_bytes());
                self.literal(b"nat", &Vec::from_iter(bytes))
            }
            Node::Char(c) => self.literal(b"char", c.encode_utf8(&mut [0; 4]).as_bytes()),
            Node::Str(s) => self.literal(b"string", &g.terms.bytes(s)),
            Node::Ext(dims, family, faces) => {
                // (the count is one number in the term and a node each in the bytes: asked before they are written)
                if dims > 64 {
                    m.will_hold_beside((dims as usize).saturating_mul(16));
                }
                let (family, faces) = (self.term(m, family), self.all(m, faces.as_flattened()));
                let faces = self.node(tag::SYS, true, &faces);
                let body = self.node(tag::EXTBODY, false, &[family, faces]);
                let bind = |inner, k| self.binder(g, of, dimension(k), &[inner]);
                (0..dims as usize).rev().fold(body, bind)
            }
            Node::TCoe([r, s, line, x], indices) => {
                let (head, args) = crate::data::spine(&g.terms, line);
                let spec = self.all(m, &[&[head], &args[..]].concat());
                let spec = self.node(tag::SPEC, true, &spec);
                let line = self.binder(g, tag::BIND, dimension(0), &[spec]);
                let mut all = vec![self.term(m, r), self.term(m, s), line, self.term(m, x)];
                all.extend(self.all(m, indices));
                self.node(of, true, &all)
            }
            Node::Both(first, _) => self.term(m, first),
            Node::Blank(id) => {
                self.open = self.open.max(Some(Ok(id)));
                let (prefix, skip, at) = g.terms.placing(t);
                let (star, mut all) = (m.out().mk(Node::Star), Vec::new());
                for &x in at {
                    match g.terms.node(x) {
                        Node::Nothing(levels) => all.resize(all.len() + levels as usize, star),
                        _ => all.push(x),
                    }
                }
                let at = self.all(m, &all);
                let me = self.begin(tag::NAT);
                [id.0, prefix, skip]
                    .into_iter()
                    .for_each(|n| self.number(n));
                self.kids(me, true, &at)
            }
            Node::Moved(inner, at) => {
                let put = |_: &mut Machine, x: u32| at[at.len() - 1 - x as usize];
                let t = m.substitute(inner, &put);
                self.term(m, t)
            }
            node => {
                use tag::*;
                assert!(of <= CAP && of != BIND, "the wire has no {node:?}");
                let (mut kids, mut bound) = (Vec::new(), (0..).map(dimension));
                for (c, more) in g.terms.kids(t) {
                    let c = self.term(m, c);
                    kids.push(if more > 0 {
                        self.binder(g, BIND, bound.next().expect("no end"), &[c])
                    } else {
                        c
                    });
                }
                let count = matches!(of, EXTAPP | SYS | HCOM | VIN | VPROJ | BOX | CAP);
                self.node(of, count, &kids)
            }
        };
        self.placed.put(t.0, me);
        me
    }
}
