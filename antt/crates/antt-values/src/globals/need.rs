// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The items of a session, which threads share and load as they need them, and what a thread elaborates with.

use super::*;
use crate::held::Held;
use crate::limit::{Limit, No, Res, limit, want};
use crate::load::{CUT, Nodes, Reader, extension};
use crate::machine::Exact;
use crate::machine::Machine;
use crate::raw::{Lent, Tied, address_space};
use crate::reads::{ELIMINATED, LITERAL, Read};
use crate::shape::Shapes;
use crate::term::{Builder, List, Name, Node, Pen, SYM, Tm, tag};
use crate::{data, held, kan, native, text};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, PoisonError};

/// What comes of asking for the body of a definition that was loaded without one.
pub enum Late<'a> {
    /// a part of tag 20
    Given(&'a [u8]),
    Never,
    NotYet,
}

/// Where items come from. Tables: 0 definitions and symbols, 1 data, 2 records.
pub trait Source {
    /// One part (tag 1 to 3, with or without 16), whose names and levels count from 0. A definition may be of kind 5, a type
    /// alone: it has a body, which `late` gives.
    fn item(&self, table: u8, id: u32) -> &[u8];
    fn late(&self, def: u32) -> Late<'_>;
    /// It has no body because its text has holes, and may compute when they are filled.
    fn has_holes(&self, def: u32) -> bool;
    /// It is not private to another module, nor a function of a `where` block.
    fn may_be_named(&self, _def: u32) -> bool {
        true
    }
    /// The bindings from number `from` on: parts of tag 0, 6 or 7.
    fn bindings(&self, from: usize) -> Vec<Vec<u8>>;
}

#[derive(Default)]
pub struct Need {
    source: Lent,
    spare: Vec<Nodes>,
    /// a limit that was caught, of those that are no one's own allowance
    pub(crate) felt: Option<Limit>,
    /// how many bindings it has seen taken in
    bound: usize,
    /// how often it was told what may be otherwise for another task
    pub(crate) told: u64,
}

impl Need {
    pub(crate) fn rest(&mut self) {
        self.spare.truncate(4);
        self.spare.retain(|it| !it.holds_much());
    }
}

/// One for a run.
#[derive(Clone)]
pub struct Session(Arc<Globals>);

impl Session {
    pub fn new() -> Session {
        // an eighth of the address space, in words of four bytes
        let g = Globals::new(1 << (address_space() / 32).clamp(1 << 20, 1 << 31).ilog2());
        let rules = kan::start(&g, &mut Pen::default());
        assert!(g.rules.set(rules).is_ok());
        Session(Arc::new(g))
    }

    /// The body that came late for this definition is withdrawn: it is asked for again.
    pub fn take_back(&self, outer: u32) {
        let item = (self.0.standing(0, outer)).and_then(|id| self.0.loaded(id.0));
        if let Some(Decl::Def(def)) = item.map(|it| &it.decl)
            && def.body == Body::Late
            && def.gift.swap(0, Relaxed) != 0
        {
            self.0.withdrawn.fetch_add(1, Relaxed);
        }
    }

    /// How many words its items hold.
    pub fn words(&self) -> usize {
        self.0.terms.lasting()
    }
}

/// One for a thread. Its machine has the room of the largest task so far: so many halvings less than the most.
pub struct Worker(Option<Tied>, Session, u32);

/// Steps of the wire, bytes of values, and the lowest address of the stack that may be used (0: none).
#[derive(Clone, Copy)]
pub struct Limits {
    pub steps: u64,
    pub bytes: u64,
    pub floor: usize,
}

impl Worker {
    pub fn new(session: &Session) -> Worker {
        Worker(None, session.clone(), 5)
    }

    /// False: the address space for a task, some ten megabytes at first, is not to be had.
    pub fn has_room(&mut self) -> bool {
        if self.0.is_none() {
            self.0 = Tied::new(self.1.0.clone(), self.2);
        }
        self.0.is_some()
    }

    /// A task: all values, blanks and terms of the one before are gone. Limits unwind up to `Machine::catch`, or
    /// through this call if they are met before the work begins (`limit::caught`).
    pub fn task<T>(
        &mut self,
        source: &dyn Source,
        limits: Limits,
        work: impl for<'h> FnOnce(&mut Machine<'h>) -> T,
    ) -> T {
        let done = self.task_kept(source, limits, work);
        self.rest();
        done
    }

    /// The same, and all that it has made stays for `go_on`, until `rest` or the next task.
    pub fn task_kept<T>(
        &mut self,
        source: &dyn Source,
        limits: Limits,
        work: impl for<'h> FnOnce(&mut Machine<'h>) -> T,
    ) -> T {
        // (twice its bytes, of 32 GiB)
        let less = (limits.bytes.saturating_sub(1).leading_zeros()).saturating_sub(30);
        if less < self.2
            && let Some(wider) = Tied::new(self.1.0.clone(), less)
        {
            (self.0, self.2) = (Some(wider), less);
        }
        self.lent(source, |m| {
            m.meter.begin(u64::MAX, limits.floor);
            m.need.felt = None;
            m.bind_more();
            m.begin(limits.steps, limits.bytes, limits.floor);
            work(m)
        })
    }

    /// After `task_kept`, of the same source, if no blank has been made: values, terms, what was found and what was read
    /// stay, and the bytes count on. The steps begin anew.
    pub fn go_on<T>(
        &mut self,
        source: &dyn Source,
        limits: Limits,
        work: impl for<'h> FnOnce(&mut Machine<'h>) -> T,
    ) -> T {
        self.lent(source, |m| {
            m.begin_again(limits.steps, limits.floor);
            work(m)
        })
    }

    /// Gives back what a large task has held.
    pub fn rest(&mut self) {
        self.0.iter_mut().for_each(|it| it.with(|m| m.rest()));
    }

    fn lent<T>(
        &mut self,
        source: &dyn Source,
        work: impl for<'h> FnOnce(&mut Machine<'h>) -> T,
    ) -> T {
        self.has_room();
        let m = (self.0.as_mut()).unwrap_or_else(|| limit(Limit::Memory));
        let work = |m: &mut Machine<'_>| {
            let done = work(m);
            m.tell_the_audit();
            (done, m.audit.spoiled)
        };
        let (done, spoiled) = m.with(|m| Lent::lend(m, |m| &mut m.need.source, source, work));
        if spoiled {
            self.0 = None;
        }
        done
    }
}

/// Names with the numbers of their types' nodes.
type Named = (Vec<Name>, Vec<u32>);

fn tele(nodes: &Nodes, b: &mut Builder, r: &mut Reader) -> Res<Named> {
    let all = r.list(|r| Ok((b.name(r.bytes()?), nodes.root(r)?)))?;
    Ok(all.into_iter().unzip())
}

fn terms(nodes: &mut Nodes, b: &mut Builder, roots: &[u32]) -> Tele {
    roots.iter().map(|&k| nodes.term(b, k)).collect()
}

fn data(g: &Globals, b: &mut Builder, nodes: &mut Nodes, r: &mut Reader, id: DataId) -> Res<Data> {
    let (levels, universe, (names, params)) = (r.parameters()?, r.level(b)?, tele(nodes, b, r)?);
    let sorts = r.list(|r| tele(nodes, b, r))?;
    let cons = r.list(|r| {
        let mut names = Vec::new();
        let fields = r.list(|r| match (r.u8()?, names.push(b.name(r.bytes()?))) {
            (0, _) => Ok(((Vec::new(), vec![nodes.root(r)?]), None)),
            _ => Ok((
                tele(nodes, b, r)?,
                Some((r.u32()?, r.list(|r| nodes.root(r))?)),
            )),
        })?;
        let (sort, indices) = (r.u32()?, r.list(|r| nodes.root(r))?);
        names.extend(r.list(|r| Ok(b.name(r.bytes()?)))?);
        Ok((names, fields, sort, indices, r.list(|r| nodes.root(r))?))
    })?;
    let first_con = g.new_cons(id, cons.iter().map(|c| c.1.len() as u32));
    nodes.build(g, b, Some((id.0, first_con)));
    let con = |(names, fields, sort, indices, faces): &(Vec<Name>, Vec<_>, u32, Vec<_>, Vec<_>)| {
        let field = |((names, types), rec): &(Named, Option<(u32, Vec<_>)>)| match rec {
            None => Field::Ext(nodes.term(b, types[0])),
            Some((sort, indices)) => Field::Rec {
                doms: terms(nodes, b, types),
                names: names[..].into(),
                sort: *sort,
                indices: terms(nodes, b, indices),
            },
        };
        Con {
            fields: fields.iter().map(field).collect(),
            sort: *sort,
            indices: terms(nodes, b, indices),
            dims: (names.len() - fields.len()) as u32,
            names: names[..].into(),
            boundary: terms(nodes, b, faces).as_chunks().0.into(),
        }
    };
    let cons = cons.iter().map(con).collect();
    let sort = |(names, indices): Named| Sort {
        indices: terms(nodes, b, &indices),
        names: names.into(),
    };
    Ok(Data {
        levels,
        universe,
        sorts: sorts.into_iter().map(sort).collect(),
        params: terms(nodes, b, &params),
        names: names.into(),
        cons,
        first_con,
        derived: Default::default(),
    })
}

fn record(g: &Globals, b: &mut Builder, nodes: &mut Nodes, r: &mut Reader) -> Res<Record> {
    let (levels, universe) = (r.parameters()?, r.level(b)?);
    let ((names, params), (labels, fields)) = (tele(nodes, b, r)?, tele(nodes, b, r)?);
    nodes.build(g, b, None);
    Ok(Record {
        levels,
        universe,
        params: terms(nodes, b, &params),
        names: names.into(),
        labels: b.labels(&labels),
        fields: terms(nodes, b, &fields),
        derived: Default::default(),
    })
}

/// Of a declaration: `SYM`, if it names another item or a literal. It goes by the declaration's own text, since no read is noted for it.
fn flags(nodes: &Nodes, own: u32) -> u8 {
    let another = |(by, id)| matches!(by, tag::DEF | tag::COFSYM) || id != own;
    u8::from(nodes.has_literals() || nodes.references().any(another)) * SYM
}

/// From so many nodes on a body is not loaded with its type; the form of such a definition, which is not the wire's.
const LARGE: usize = 24;
const WITHHELD: u8 = u8::MAX;

impl<'h> Machine<'h> {
    /// A definition, which is loaded now if it has not been.
    #[inline]
    pub(super) fn def(&mut self, d: DefId) -> &'h Def {
        if let Some(Decl::Def(it)) = self.g.loaded(d.0).map(|it| &it.decl) {
            return it;
        }
        self.load(0, self.g.outer(ItemId(d.0)).1);
        self.g.def(d)
    }

    /// The definition of this id on the wire. Nothing is loaded or read.
    pub fn def_id(&mut self, outer: u32) -> DefId {
        self.g.name_def(outer)
    }

    pub fn symbol_id(&mut self, outer: u32) -> SymId {
        SymId(self.looked_at(tag::COFSYM, outer))
    }

    pub fn data_id(&mut self, outer: u32) -> DataId {
        let d = DataId(self.looked_at(tag::DATATY, outer));
        if self.g.bound.iter().any(|it| it.get() == Some(&d)) {
            self.reads.note(Read::Native, d.0);
        }
        d
    }

    pub fn record_id(&mut self, outer: u32) -> RecId {
        RecId(self.looked_at(tag::RECORDTY, outer))
    }

    pub fn con_id(&mut self, data: u32, k: u32) -> ConId {
        let data = self.data_id(data);
        ConId(self.g.data(data).first_con.0 + k)
    }

    fn looked_at(&mut self, by: u8, outer: u32) -> u32 {
        let id = self.named(by, outer).0;
        self.reads.note(Read::Interface, id);
        id
    }

    /// The table and id on the wire.
    pub fn outer_id(&self, item: u32) -> (u8, u32) {
        self.g.outer(ItemId(item))
    }

    /// The item that a node of this tag names, as far loaded as a reference needs.
    fn named(&mut self, by: u8, outer: u32) -> ItemId {
        let table = match by {
            tag::DEF | tag::COFSYM => 0,
            tag::RECORDTY => 2,
            _ => 1,
        };
        if let Some(known) = self.g.standing(table, outer) {
            return known;
        }
        if by == tag::DEF {
            return ItemId(self.g.name_def(outer).0);
        }
        self.load(table, outer);
        self.g.standing(table, outer).expect("loaded")
    }

    pub(super) fn asking<T: 'static>(
        &mut self,
        ask: impl FnOnce(&mut Self, &dyn Source) -> T,
    ) -> T {
        self.need.told += 1;
        self.loading(ask)
    }

    /// For an item or a body, which is the same for all who get it.
    fn loading<T: 'static>(&mut self, ask: impl FnOnce(&mut Self, &dyn Source) -> T) -> T {
        Lent::with(self, |m| &mut m.need.source, ask)
    }

    pub(crate) fn may_be_named(&mut self, d: DefId) -> bool {
        let outer = self.outer_id(d.0).1;
        self.asking(move |_, s| s.may_be_named(outer))
    }

    /// Of a definition that does not unfold: it stands by its type until its holes are filled.
    pub fn lacks_its_body(&mut self, d: DefId) -> bool {
        let outer = self.outer_id(d.0).1;
        !self.def_row(d).sealed()
            && self.is_an_axiom(d)
            && self.asking(move |_, s| s.has_holes(outer))
    }

    #[cold]
    fn load(&mut self, table: u8, outer: u32) {
        let loaded = self.loading(|m, s| m.install(s.item(table, outer)));
        loaded.unwrap_or_else(|_| panic!("item {outer} of table {table} is no part"));
    }

    /// A limit that is no one's own allowance, if one has been caught since this was last asked: what has been found may turn on it.
    pub fn felt(&mut self) -> Option<Limit> {
        self.need.felt.take()
    }

    /// Puts back what `felt` gave before an audit, on whose limits nothing turns.
    pub fn felt_again(&mut self, it: Option<Limit>) {
        self.need.felt = it;
    }

    /// What this task takes a late body for.
    pub(super) fn given_now(&mut self, d: DefId) -> Given {
        let given = self.given_so_far(d);
        // (a late body may be taken back, and a missing one may come)
        self.need.told += u64::from(match self.g.def(d).body {
            Body::Axiom => false,
            Body::Late => true,
            _ => !matches!(given, Given::Body(_)),
        });
        given
    }

    fn given_so_far(&mut self, d: DefId) -> Given {
        let given = |m: &Self| m.g.def(d).given().map(|it| Given::Body(it.0));
        if self.g.def(d).body == Body::Axiom {
            return Given::Never;
        }
        if let Some(given) = given(self) {
            return given;
        }
        let outer = self.g.outer(ItemId(d.0)).1;
        // (the source may have come to give the type alone)
        if self.g.def(d).body == Body::Withheld(true)
            && (self.loading(|m, s| m.take_in(s.item(0, outer), true))).is_ok()
        {
            return given(self).unwrap_or(Given::Not);
        }
        self.loading(|m, s| match s.late(outer) {
            Late::NotYet => Given::Not,
            Late::Never => Given::Never,
            Late::Given(part) => {
                m.install(part).expect("the body of a definition is a part");
                // (it may have been taken back since)
                given(m).unwrap_or(Given::Not)
            }
        })
    }

    fn bind_more(&mut self) {
        let (g, mut seen) = (self.g, self.need.bound);
        if !self.asking(|_, s| s.bindings(seen)).is_empty() {
            let mut taken = g.bindings.0.lock().unwrap_or_else(PoisonError::into_inner);
            for part in self.asking(|_, s| s.bindings(*taken)) {
                self.install(&part).expect("a binding is a part");
                *taken += 1;
            }
            seen = *taken;
        }
        self.need.bound = seen;
        if !self.of_items.begin(seen + g.withdrawn.load(Relaxed)) {
            let mut next = Some(&mut *self);
            while let Some(m) = next {
                m.shapes = Shapes::new();
                next = m.aside.as_deref_mut();
            }
        }
        if self.of_items.lasted.is_none() {
            let mut all = g.lasted.lock().unwrap_or_else(PoisonError::into_inner);
            if all.0 < seen {
                *all = (seen, Rows::new().into());
            }
            self.of_items.lasted = (all.0 == seen).then(|| all.1.clone());
        }
    }

    /// Takes in a part on trust: an item, a body or a binding. What it names is loaded from the source as far as that
    /// is needed. No task is charged for it.
    pub fn install(&mut self, part: &[u8]) -> Res {
        self.take_in(part, false)
    }

    /// A definition, as a later task would load it, and its body at once.
    pub fn install_whole(&mut self, outer: u32, part: &[u8]) -> DefId {
        self.install(part).expect("a definition is a part");
        let d = self.def_id(outer);
        if let Body::Withheld(_) = self.g.def(d).body {
            self.take_in(part, true)
                .expect("the body of a definition is a part");
        }
        d
    }

    /// `body_alone`: of a definition that was loaded without it.
    fn take_in(&mut self, part: &[u8], body_alone: bool) -> Res {
        self.meter.probe();
        let (g, r) = (self.g, &mut Reader(part));
        let kind = r.u8()? % 16;
        if matches!(kind, 0 | 6 | 7) {
            return self.take_binding(kind, r);
        }
        let (outer, mut nodes) = (r.u32()?, self.need.spare.pop().unwrap_or_default());
        nodes.read(&mut g.terms.build(&mut self.lasting), r)?;
        // (of a definition: levels, rank, form, and the root that comes first; a large body is left until it is opened)
        let mut head = (0, 0, 0, 0);
        if kind == 1 {
            head = (r.parameters()?, r.wide()?, r.u8()?, nodes.root(r)?);
            if body_alone {
                want(head.2 == 0, CUT.0)?;
                head.3 = nodes.root(r)?;
                nodes.only(head.3);
            } else if head.2 == 0 && nodes.beside(head.3) > LARGE {
                head.2 = WITHHELD;
                nodes.only(head.3);
            }
        }
        let own = ItemId(if matches!(kind, 2 | 3) {
            g.new_id().0
        } else {
            u32::MAX
        });
        nodes.name(|by, id| match by {
            tag::DEF | tag::COFSYM | tag::RECORDTY => self.named(by, id).0,
            _ if kind == 2 && id == outer => own.0,
            _ => self.named(by, id).0,
        });
        let mut b = g.terms.build(&mut self.lasting);
        let decl = match kind {
            2 => Decl::Data(Box::new(data(g, &mut b, &mut nodes, r, DataId(own.0))?)),
            3 => Decl::Record(Box::new(record(g, &mut b, &mut nodes, r)?)),
            1 if body_alone => {
                nodes.build(g, &mut b, None);
                let (body, mentions) = (nodes.term(&mut b, head.3), nodes.mentions(g, &mut b, &[]));
                g.give(g.name_def(outer), body, mentions);
                self.need.spare.push(nodes);
                return Ok(());
            }
            1 => {
                let (levels, rank, form, first) = head;
                nodes.build(g, &mut b, None);
                let ty = nodes.term(&mut b, first);
                let body = match form {
                    0 => Body::Defined(nodes.term(&mut b, nodes.root(r)?)),
                    5 | WITHHELD => Body::Withheld(form == WITHHELD),
                    _ => [Body::Axiom, Body::Sealed, Body::Late][usize::from(form / 2)],
                };
                // (of a seal, not what it hides)
                let shown = nodes.shown(first, form == 2);
                let mentions = [&shown[..], &[]].map(|under| nodes.mentions(g, &mut b, under));
                drop(b);
                match form {
                    3 => _ = self.put_symbol(outer, rank, ty, mentions),
                    _ => _ = self.put_def(outer, (levels, rank), ty, body, mentions),
                }
                self.need.spare.push(nodes);
                return Ok(());
            }
            4 => {
                let root = nodes.root(r)?;
                nodes.build(g, &mut b, None);
                let (body, mentions) = (nodes.term(&mut b, root), nodes.mentions(g, &mut b, &[]));
                g.give(g.name_def(outer), body, mentions);
                self.need.spare.push(nodes);
                return Ok(());
            }
            _ => return Err(CUT),
        };
        let mentions = [nodes.mentions(g, &mut b, &[]), List(0)];
        drop(b);
        let item = Item {
            outer: outer.into(),
            mentions,
            flags: flags(&nodes, own.0),
            decl,
        };
        g.put(own, item);
        let meter = &mut self.meter.for_all(Some(part.len()));
        data::install(g, &mut self.lasting, meter, own);
        g.stand(own);
        self.need.spare.push(nodes);
        Ok(())
    }

    fn take_binding(&mut self, kind: u8, r: &mut Reader) -> Res {
        let g = self.g;
        if kind == 0 {
            let (outer, name) = (r.u32()?, r.bytes()?);
            let mut all = text::BUILT_IN.iter();
            let id = all.position(|it| it[0].as_bytes() == name).ok_or(CUT)? as u32;
            g.item(id).outer.store(outer, Relaxed);
            g.stand(ItemId(id));
            return Ok(());
        }
        let x = extension(r.bytes()?).ok_or(CUT)?;
        if kind == 6 {
            let sort = self.data_id(r.u32()?);
            g.bound[x as usize].get_or_init(|| sort);
            return Ok(());
        }
        let (op, outer) = (
            native::operation(x, r.uint()?).ok_or(No("a binding"))?,
            r.u32()?,
        );
        let mut natives = g.natives.0.write().unwrap_or_else(PoisonError::into_inner);
        natives.insert(outer, op);
        if let Some(Decl::Def(def)) = g.loaded(g.name_def(outer).0).map(|it| &it.decl) {
            def.native.store(op, Relaxed);
        }
        Ok(())
    }

    fn put_def(
        &mut self,
        outer: u32,
        (levels, rank): (u32, u128),
        ty: Tm,
        body: Body,
        mentions: [List; 2],
    ) -> DefId {
        let (g, d) = (self.g, self.g.name_def(outer));
        let face = match body {
            Body::Sealed => held::face_of(g, &mut self.lasting, ty),
            _ => Held::NONE,
        };
        let natives = g.natives.0.read().unwrap_or_else(PoisonError::into_inner);
        let def = Def {
            levels,
            ty,
            body,
            rank,
            gift: Default::default(),
            native: natives.get(&outer).copied().unwrap_or(0).into(),
            face,
        };
        let item = Item {
            outer: outer.into(),
            mentions,
            flags: SYM,
            decl: Decl::Def(def),
        };
        g.put(ItemId(d.0), item);
        d
    }

    fn put_symbol(&mut self, outer: u32, rank: u128, bound: Tm, mentions: [List; 2]) -> SymId {
        let (g, id) = (self.g, self.g.new_id());
        let item = Item {
            outer: outer.into(),
            mentions,
            flags: SYM,
            decl: Decl::Symbol(held::symbol(g, rank, bound)),
        };
        g.put(id, item);
        g.stand(id);
        SymId(g.standing(0, outer).expect("it stands").0)
    }

    /// A definition that this task has made, which may be named from now on. Its terms are closed and hold no blank.
    pub fn admit(&mut self, outer: u32, levels: u32, rank: u128, ty: Tm, body: Body) -> DefId {
        let mut kept = Exact::new();
        let mut mentions: [Vec<u32>; 2] = Default::default();
        let (interface, hidden) = match (body, self.node(ty)) {
            (Body::Sealed, Node::Sub(a, face, u)) => ([a, face], Some(u)),
            (Body::Defined(t), _) => ([ty; 2], Some(t)),
            _ => ([ty; 2], None),
        };
        for t in interface {
            self.lasting(t, &mut kept, &mut mentions[0]);
        }
        let hidden = hidden.map(|t| self.lasting(t, &mut kept, &mut mentions[1]));
        let ty = self.lasting(ty, &mut kept, &mut mentions[1]);
        let body = match (body, hidden) {
            (Body::Defined(_), Some(t)) => Body::Defined(t),
            _ => body,
        };
        let mentions = mentions.map(|it| self.tidy(it));
        self.put_def(outer, (levels, rank), ty, body, mentions)
    }

    /// Ids by which the faces of a data declaration name it before it is admitted. Only the writer reads them.
    pub fn reserve_data(&mut self, outer: u32, cons: usize) -> (DataId, ConId) {
        let d = DataId(self.g.new_named(outer).0);
        self.audit.declares_data = true;
        (d, self.g.new_cons(d, std::iter::repeat_n(0, cons)))
    }

    /// As `admit`, of a symbol with this bound.
    pub fn admit_symbol(&mut self, outer: u32, rank: u128, bound: Tm) -> SymId {
        let mut mentions = Vec::new();
        let bound = self.lasting(bound, &mut Exact::new(), &mut mentions);
        let mentions = [self.tidy(mentions), List(0)];
        self.put_symbol(outer, rank, bound, mentions)
    }

    /// A term with no blank, for later tasks.
    pub fn keep_term(&mut self, t: Tm) -> Tm {
        self.lasting(t, &mut Exact::new(), &mut Vec::new())
    }

    fn tidy(&mut self, mut all: Vec<u32>) -> List {
        all.sort_unstable();
        all.dedup();
        self.terms.build(&mut self.lasting).list(&all)
    }

    /// The term as it would be loaded, in the table that lasts.
    fn lasting(&mut self, t: Tm, kept: &mut Exact<1>, mentions: &mut Vec<u32>) -> Tm {
        if let known @ 1.. = kept.get([t.0.into()]) {
            return Tm(known as u32);
        }
        self.meter.probe();
        let (g, node) = (self.g, self.node(t));
        let literal = |x| g.sort_of(x).map(|d| d.0 | LITERAL);
        mentions.extend(match node {
            Node::Sym(SymId(id)) => Some(id),
            Node::Record(RecId(id), _) | Node::Data(DataId(id), ..) => Some(id),
            Node::PathCon(c, _) => Some(g.con(c).data.0),
            Node::Con(c, _) => Some(g.con(c).data.0 | LITERAL),
            Node::Elim(d, ..) => Some(d.0 | ELIMINATED),
            Node::Nat(_) | Node::Big(_) => literal(Extension::Nat),
            Node::Char(_) => literal(Extension::Char),
            Node::Str(_) => literal(Extension::String),
            _ => None,
        });
        let new = match node {
            Node::Both(first, _) => self.lasting(first, kept, mentions),
            Node::Moved(inner, at) => {
                let put = |_: &mut Self, x: u32| at[at.len() - 1 - x as usize];
                let t = self.substitute(inner, &put);
                self.lasting(t, kept, mentions)
            }
            Node::Nat(_) | Node::Big(_) | Node::Char(_) | Node::Str(_) => {
                g.terms.build(&mut self.lasting).mk(node)
            }
            _ if g.terms.children(t).is_empty() => t,
            _ => self.lasting_over(t, |m, c| m.lasting(c, kept, mentions)),
        };
        assert!(
            !g.terms.hole(new),
            "a blank stands in a term that is to last"
        );
        kept.put([t.0.into()], new.0.into());
        new
    }

    /// What `rest` says of a part's nodes, as they are read, and of what follows them.
    pub(super) fn holds_read(
        &mut self,
        part: &[u8],
        rest: impl FnOnce(&mut Self, &mut Nodes, &mut Reader) -> Res,
    ) -> Res {
        let (r, mut nodes) = (&mut Reader(part), self.need.spare.pop().unwrap_or_default());
        (_, _) = (r.u8()?, r.u32()?);
        nodes.read(&mut self.out(), r)?;
        let said = rest(self, &mut nodes, r);
        self.need.spare.push(nodes);
        said
    }

    /// Terms with free variables from `nodes` of the wire, where tag 51 is a blank: those of these numbers.
    pub fn terms_from(&mut self, nodes: &[u8], roots: &[u32]) -> Res<Vec<Tm>> {
        let mut all = self.need.spare.pop().unwrap_or_default();
        all.read(&mut self.out(), &mut Reader(nodes))?;
        all.name(|by, id| match by {
            tag::DEF => self.def_id(id).0,
            tag::COFSYM => self.symbol_id(id).0,
            tag::RECORDTY => self.record_id(id).0,
            _ => self.data_id(id).0,
        });
        all.ask(roots)?;
        all.build(self.g, &mut self.out(), None);
        let made = terms(&mut all, &mut self.out(), roots).into_vec();
        self.need.spare.push(all);
        Ok(made)
    }

    /// The axioms whose bodies the task has asked for, by their ids on the wire.
    pub fn found_wanting(&mut self) -> Vec<u32> {
        let mut all = Vec::from_iter(self.reads.bodies());
        all.retain(|&d| matches!(&self.g.item(d).decl, Decl::Def(it) if it.body == Body::Axiom));
        let mut all = Vec::from_iter(all.into_iter().map(|d| self.outer_id(d).1));
        all.sort_unstable();
        all
    }

    /// What the task has read since it was last asked, as on the wire: table × 4 + kind, and the id.
    pub fn reads_so_far(&mut self, each: impl FnMut(u8, u32)) {
        self.reads.since(self.g, each);
    }
}
