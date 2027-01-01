// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Types as statements, and numbers as sums over atoms. What has been learned of a value, or of a pair, is kept for the whole call.

use super::Call;
use super::atoms::{Atoms, Is};
use super::kit::{K, Numerals};
use super::write::{Ex, Exs, Node, price_of_a_product};
use crate::int::Int;
use antt_values::value::OPEN;
use antt_values::{Cx, Kind, Map, Node as Tn, Tag, Val, View};

pub use super::atoms::Atom;

/// A product is multiplied out if it comes to no more monomials, before like ones are collected, and none has more factors.
pub const MONOMIALS: u64 = 64;
const DEGREE: u64 = 128;
/// So many calls at a number's head are opened one by one, so that an operation beneath keeps its operands as they are written.
const OPENED: u32 = 4;
/// The units of work that one of them may take.
const AN_OPENING: u64 = 200;

/// What a type says of numbers.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Stated {
    Le(Val, Val),
    Eq(Val, Val),
    Absurd,
    NotLe(Val, Val),
    NotEq(Val, Val),
}

#[derive(Clone, Copy)]
pub enum Shape {
    Numeral(Ex),
    Suc(Val),
    /// of `+ * - / % min max`
    Op(K, Val, Val),
    /// as the text writes it
    Pred(Val),
    Whole,
}

/// The top of a number: what it is read as, the value with its calls folded, and what was read.
#[derive(Clone, Copy)]
pub struct Look {
    pub shape: Shape,
    pub folded: Val,
    pub head: Val,
}

#[derive(Default)]
pub struct Known {
    pub exs: Exs,
    /// [`Call::extent`]
    sizes: Vec<[u64; 3]>,
    statements: Map<Val, Option<Stated>>,
    looks: Map<Val, Look>,
    /// with products whole, and multiplied out
    numbers: [Map<Val, Ex>; 2],
    /// the atom that a product is while it is whole
    pub products: Map<Ex, Atom>,
    pub atoms: Atoms,
    pub forms: super::forms::Forms,
}

/// The machine words that the number takes.
pub fn words(k: &Int) -> u64 {
    1 + u64::from(k.bits() / 64)
}

impl Call<'_, '_, '_> {
    pub fn statement(&mut self, cx: Cx, ty: Val) -> Option<Stated> {
        if let Some(&known) = self.known.statements.get(&ty) {
            return known;
        }
        let head = self.tc.m.force(ty);
        let it = self.claim(head).or_else(|| self.a_denial(cx, head));
        self.known.statements.insert(ty, it);
        it
    }

    /// An order, an equation or ⊥, of a type in head form.
    fn claim(&mut self, ty: Val) -> Option<Stated> {
        let m = &mut *self.tc.m;
        match m.view(ty) {
            View::Data(d, _, _, args) if d == self.kit.le.0 => {
                Some(Stated::Le(args.get(0), args.get(1)))
            }
            View::Data(d, ..) if d == self.kit.bottom.0 => Some(Stated::Absurd),
            View::Ext(1, family, &[[from, _], [to, _]]) => {
                let end = |t| match m.node(t) {
                    Tn::Eq(r, s) if m.terms.var(r) == Some(0) => Some(s),
                    Tn::Eq(r, s) if m.terms.var(s) == Some(0) => Some(r),
                    _ => None,
                };
                let ends = (m.node(end(from)?), m.node(end(to)?));
                matches!(ends, (Tn::Zero, Tn::One) | (Tn::One, Tn::Zero)).then_some(())?;
                let varies = m.terms.mentions(family, 0, 1) || m.terms.rooted(family);
                let along = match varies {
                    true => Val::dim(m.fresh(ty.flags())),
                    false => Val::ZERO,
                };
                let [along, zero, one] = [along, Val::ZERO, Val::ONE].map(|r| m.raw([r]));
                let line = m.family(ty, along);
                let line = m.force(line);
                matches!(m.view(line), View::Data(d, ..) if d == self.kit.nat.0).then_some(())?;
                Some(Stated::Eq(m.on_a_face(ty, zero)?, m.on_a_face(ty, one)?))
            }
            _ => None,
        }
    }

    fn a_denial(&mut self, cx: Cx, pi: Val) -> Option<Stated> {
        (pi.tag() == Tag::Pi).then_some(())?;
        let dom = self.tc.m.pi_dom(pi);
        let head = self.tc.m.force(dom);
        let denied = match self.claim(head)? {
            Stated::Le(a, b) => Stated::NotLe(a, b),
            Stated::Eq(a, b) => Stated::NotEq(a, b),
            _ => return None,
        };
        let x = match self.tc.mentions_its_variable(pi) {
            true => self.tc.m.assume(cx, dom).1,
            false => Val::STAR,
        };
        let end = self.tc.m.pi_cod(pi, x);
        let end = self.tc.m.force(end);
        matches!(self.tc.m.view(end), View::Data(d, ..) if d == self.kit.bottom.0).then_some(denied)
    }

    /// Counts work of our own, in units of the meter.
    pub fn toil(&mut self, units: u64) {
        self.tc.m.meter.tick(units);
        self.keeps_to_its_share();
    }

    /// Long numbers are paid for before they are multiplied or divided.
    pub fn pays_for(&mut self, a: &Int, b: &Int) {
        self.toil(price_of_a_product(a, b));
    }

    pub fn ex(&mut self, node: Node) -> Ex {
        let of = |e: Ex| self.known.sizes[e.0 as usize];
        let size = match node {
            Node::Num(_) => [1, 1, 0],
            Node::At(_) => [1; 3],
            Node::Suc(a) => {
                let [nodes, terms, degree] = of(a);
                [nodes.saturating_add(1), terms.saturating_add(1), degree]
            }
            Node::Add(a, b) | Node::Mul(a, b) => {
                let ([n, p, d], [m, q, e]) = (of(a), of(b));
                let nodes = n.saturating_add(m).saturating_add(1);
                match node {
                    Node::Add(..) => [nodes, p.saturating_add(q), d.max(e)],
                    _ => [nodes, p.saturating_mul(q), d.saturating_add(e)],
                }
            }
        };
        let it = self.known.exs.mk(node);
        if it.0 as usize == self.known.sizes.len() {
            self.known.sizes.push(size);
        }
        it
    }

    /// Its nodes as a tree, the monomials that it multiplies out to, and their greatest degree.
    pub fn extent(&self, e: Ex) -> [u64; 3] {
        self.known.sizes[e.0 as usize]
    }

    pub fn multiplies_out(&self, product: Ex) -> bool {
        let [_, terms, degree] = self.extent(product);
        terms <= MONOMIALS && degree <= DEGREE
    }

    pub fn numeral(&self, e: Ex) -> Option<&Int> {
        match self.known.exs.node(e) {
            Node::Num(n) => Some(n),
            _ => None,
        }
    }

    pub fn top(&mut self, v: Val) -> Look {
        if let Some(&known) = self.known.looks.get(&v) {
            return known;
        }
        // (a recursion is run, and not read layer by layer: a call of its own that a clause has left, and what is closed)
        let opened = self.tc.m.open(v);
        let folded = match self.fires(opened) {
            true => self.tc.m.force(opened),
            false => self.tc.fold(opened),
        };
        let (mut head, mut shape) = (folded, self.shape(folded, true));
        let mut opened_calls = 0;
        while shape.is_none()
            && opened_calls < OPENED
            && head.tag() == Tag::Call
            && head.flags() & OPEN != 0
            && let Some(next) = self.tc.m.within(AN_OPENING, |m| {
                let next = m.step(head);
                m.open(next)
            })
        {
            (head, shape) = (next, self.shape(next, false));
            opened_calls += 1;
        }
        if let Some(Shape::Op(_, left, _)) = shape.filter(|_| opened_calls > 0 && head.waits()) {
            let left = self.tc.m.open(left);
            shape = shape.filter(|_| !self.fires(left));
        }
        if shape.is_none() && head.waits() {
            head = self.tc.m.force(folded);
            shape = self.shape(head, false);
        }
        let shape = shape.unwrap_or(Shape::Whole);
        let it = Look {
            shape,
            folded,
            head,
        };
        self.known.looks.insert(v, it);
        it
    }

    /// Whether an eliminator is about to take a constructor apart.
    fn fires(&mut self, mut v: Val) -> bool {
        let m = &mut *self.tc.m;
        while v.waits() && m.is_frame(v) {
            let on = m.open(m.part(v, 0));
            if m.kind(v) == Kind::Elim && !on.neutral() {
                return true;
            }
            m.tick();
            v = on;
        }
        false
    }

    /// What the value is at sight.
    fn shape(&mut self, v: Val, written: bool) -> Option<Shape> {
        match self.tc.m.view(v) {
            View::Nat(_) | View::Big => {
                let n = self.tc.number(v)?;
                Some(Shape::Numeral(self.ex(Node::Num(n))))
            }
            View::Con(c, fields) if c == self.kit.suc => Some(Shape::Suc(fields.get(0))),
            View::Con(..) => Some(Shape::Numeral(self.ex(Node::Num(Int::ZERO)))),
            View::Call(d, _, args) | View::Rigid(d, _, args) => {
                match (self.kit.operation(d)?, args.len()) {
                    (K::Pred, 1) if written => Some(Shape::Pred(args.get(0))),
                    (K::Pred | K::Pow, _) => None,
                    (op, 2) => Some(Shape::Op(op, args.get(0), args.get(1))),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The number over its atoms. A product of unknowns is an atom, unless `products` are multiplied out.
    pub fn number(&mut self, cx: Cx, root: Val, products: bool) -> Ex {
        self.enters(cx);
        let mut todo = vec![(root, products)];
        while let Some(&(v, products)) = todo.last() {
            if self.known.numbers[usize::from(products)].contains_key(&v) {
                todo.pop();
                continue;
            }
            self.toil(1);
            match self.one_number(cx, v, products) {
                Ok(e) => _ = self.known.numbers[usize::from(products)].insert(v, e),
                Err(first) => todo.push(first),
            }
        }
        self.known.numbers[usize::from(products)][&root]
    }

    /// `Err`: this is to be read first.
    fn one_number(&mut self, cx: Cx, v: Val, products: bool) -> Result<Ex, (Val, bool)> {
        let of = |it: &Self, v, products| {
            let known = it.known.numbers[usize::from(products)].get(&v);
            known.copied().ok_or((v, products))
        };
        let look = self.top(v);
        let (op, a, b) = match look.shape {
            Shape::Numeral(e) => return Ok(e),
            Shape::Suc(a) => {
                let a = of(self, a, products)?;
                let next = self.numeral(a).map(|n| Node::Num(n + &Int::ONE));
                return Ok(self.ex(next.unwrap_or(Node::Suc(a))));
            }
            Shape::Op(op, a, b) => (op, a, b),
            // (an atom is the same however products are read)
            _ if products && !matches!(look.shape, Shape::Pred(_)) => return of(self, v, false),
            Shape::Whole => return Ok(self.at(cx, v, Is::Plain, None)),
            Shape::Pred(a) => {
                let e = of(self, a, products)?;
                return match self.known.exs.node(e).clone() {
                    Node::Num(n) if n.is_zero() => Ok(e),
                    Node::Num(n) => Ok(self.ex(Node::Num(&n - &Int::ONE))),
                    Node::Suc(less) => Ok(less),
                    _ if products => of(self, v, false),
                    _ => Ok(self.at(cx, v, Is::Pred(a), Some((K::Pred, e, e)))),
                };
            }
        };
        if products && !matches!(op, K::Add | K::Mul) {
            return of(self, v, false);
        }
        let divides = matches!(op, K::Div | K::Mod);
        if divides {
            let by = of(self, b, false)?;
            // (by 0 it is worked out of a numeral alone: of another number no theorem of the kit says so in one step)
            let whole = match self.numeral(by) {
                Some(n) if n.is_zero() => {
                    let of = of(self, a, false)?;
                    self.numeral(of).is_none()
                }
                by => by.is_none(),
            };
            if whole {
                return Ok(self.at(cx, v, Is::Op(op, a, b), None));
            }
        }
        let (x, y) = (of(self, a, products)?, of(self, b, products)?);
        let numerals = [x, y].map(|e| self.numeral(e).is_some());
        if numerals == [true; 2] {
            let [n, k] = [x, y].map(|e| self.numeral(e).cloned().expect("a numeral"));
            let n = self.worked_out(op, &n, &k);
            return Ok(self.ex(Node::Num(n)));
        }
        let a_multiple = numerals.contains(&true);
        match op {
            K::Add => Ok(self.ex(Node::Add(x, y))),
            K::Mul if a_multiple => Ok(self.ex(Node::Mul(x, y))),
            K::Mul if products => {
                let whole = of(self, v, false)?;
                let it = self.ex(Node::Mul(x, y));
                if !self.multiplies_out(it) {
                    return Ok(whole);
                }
                if let Node::At(atom) = *self.known.exs.node(whole) {
                    self.known.products.entry(it).or_insert(Atom(atom));
                }
                Ok(it)
            }
            _ => Ok(self.at(cx, v, Is::Op(op, a, b), Some((op, x, y)))),
        }
    }

    /// What the operation comes to at two numerals. As in `Prim.Native.Nat`, `n / 0` is 0 and `n % 0` is `n`.
    pub fn worked_out(&mut self, op: K, a: &Int, b: &Int) -> Int {
        match op {
            K::Mul | K::Div | K::Mod => self.pays_for(a, b),
            _ => self.toil((words(a) + words(b)) / 8),
        }
        match op {
            K::Add => a + b,
            K::Mul => a * b,
            K::Sub => (a - b).max(Int::ZERO),
            K::Div if b.is_zero() => Int::ZERO,
            K::Mod if b.is_zero() => a.clone(),
            K::Div => a.div_floor(b),
            K::Mod => a.rem_euclid(b),
            K::Min => a.min(b).clone(),
            _ => a.max(b).clone(),
        }
    }

    /// The terms of the statement that are atoms while products are whole, in the order of reading: the left side before the right, operands
    /// before their operation, a divisor before its dividend. With each: whether it stands under an operation that is an atom itself.
    /// They may name a pattern's variables, and are made no atoms of the call.
    pub fn atoms_written(&mut self, it: Stated) -> Vec<(Val, bool)> {
        let mut found = (Vec::new(), Map::default());
        if let Stated::Le(a, b) | Stated::Eq(a, b) | Stated::NotLe(a, b) | Stated::NotEq(a, b) = it
        {
            for side in [a, b] {
                self.atoms_in(side, false, &mut found);
            }
        }
        found.0
    }

    /// Whether it has an atom.
    fn atoms_in(
        &mut self,
        v: Val,
        under: bool,
        found: &mut (Vec<(Val, bool)>, Map<(Val, bool), bool>),
    ) -> bool {
        self.tc.m.deeper();
        if let Some(&has) = found.1.get(&(v, under)) {
            return has;
        }
        let has = match self.top(v).shape {
            Shape::Numeral(_) => false,
            Shape::Suc(a) => self.atoms_in(a, under, found),
            Shape::Op(K::Add, a, b) => {
                self.atoms_in(a, under, found) | self.atoms_in(b, under, found)
            }
            Shape::Op(K::Mul, a, b) => {
                let mut apart = (Vec::new(), Map::default());
                match [a, b].map(|it| self.atoms_in(it, under, &mut apart)) {
                    [true, true] => {
                        found.0.extend(apart.0.iter().map(|it| (it.0, true)));
                        found.0.push((v, under))
                    }
                    _ => found.0.extend(&apart.0),
                }
                !apart.0.is_empty()
            }
            Shape::Pred(a) if let Shape::Suc(less) = self.top(a).shape => {
                self.atoms_in(less, under, found)
            }
            shape => {
                let has = match shape {
                    Shape::Pred(a) => self.atoms_in(a, true, found),
                    Shape::Op(K::Div | K::Mod, a, by) => {
                        self.atoms_in(by, true, found) | self.atoms_in(a, true, found)
                    }
                    Shape::Op(_, a, b) => {
                        self.atoms_in(a, true, found) | self.atoms_in(b, true, found)
                    }
                    _ => true,
                };
                found.0.extend(has.then_some((v, under)));
                has
            }
        };
        found.1.insert((v, under), has);
        has
    }
}
