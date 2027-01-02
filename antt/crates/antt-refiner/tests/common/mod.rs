// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A host in small: it lowers terms to trees, keeps rows, and puts parts to the kernel.

use antt_judge::Kernel as Judge;
use antt_refiner::{Worker, group};
use antt_tree::call::Tactics;
use antt_tree::finding::{KernelKind, Limit, Said};
use antt_tree::ids::{Ref, Sort, Table};
use antt_tree::looks::{Around, Late, Looks, Mark, Prim};
use antt_tree::made::{Answer, Ask, Made, Mode, Part};
use antt_tree::rows::{self, Derived, Kernel, Row};
use antt_tree::syntax::{self as s, BinderKind, List, Tm, TmId};
use antt_tree::{Item, Name, Place, Tree};
use antt_values::Session;
use std::cell::{Cell, OnceCell, RefCell};

#[derive(Clone)]
pub enum T {
    /// a variable, else the declaration itself, else an earlier one
    N(&'static str),
    Type,
    Blank,
    Hole,
    /// `{x}` is implicit, and the empty name binds nothing
    Pi(Vec<(&'static str, T)>, Box<T>),
    /// the variables, apart by spaces
    Lam(&'static str, Box<T>),
    App(&'static str, Vec<T>),
    /// the term at [`HERE`]
    Here(Box<T>),
}

pub const HERE: Place = Place { start: 7, end: 9 };

pub fn pi<const N: usize>(binders: [(&'static str, T); N], end: T) -> T {
    T::Pi(binders.into(), end.into())
}

pub fn lam(vars: &'static str, body: T) -> T {
    T::Lam(vars, body.into())
}

pub fn app<const N: usize>(head: &'static str, args: [T; N]) -> T {
    T::App(head, args.into())
}

pub fn here(t: T) -> T {
    T::Here(t.into())
}

struct Lower<'a> {
    rows: &'a [Row],
    own: &'static str,
    tree: Tree,
    names: Vec<&'static str>,
    scope: Vec<(&'static str, s::Var)>,
}

impl Lower<'_> {
    fn name(&mut self, text: &'static str) -> Name {
        if let Some(k) = self.names.iter().position(|it| *it == text) {
            return Name::new(k);
        }
        self.names.push(text);
        self.tree.add_name(text)
    }

    fn label(&mut self, text: &'static str) -> s::Label {
        let (name, at) = (self.name(text), Place::default());
        s::Label { name, at }
    }

    fn bind(&mut self, text: &'static str) -> s::Var {
        let name = self.name(text);
        let x = self.tree.add_var(s::VarInfo {
            name,
            at: Place::default(),
            slot: self.scope.len() as u32,
            origin: s::Origin::Written,
            instance: false,
        });
        self.scope.push((text, x));
        x
    }

    fn item(&self, name: &str) -> Option<(Item, &Row)> {
        let k = self.rows.iter().position(|it| it.name == name)?;
        Some((Item(k as u32), &self.rows[k]))
    }

    fn term(&mut self, t: &T) -> TmId {
        let depth = self.scope.len();
        let tm = match t {
            T::Here(t) => {
                let t = self.term(t);
                self.tree.set_tm(t, self.tree[t], HERE, self.tree.marks(t));
                return t;
            }
            T::N(x) => match self.scope.iter().rev().find(|it| it.0 == *x) {
                Some(it) => Tm::Var(it.1),
                None if *x == self.own => Tm::Sibling(s::DeclId::new(0)),
                None => match self.item(x).expect("a name in scope") {
                    (c, row) if matches!(row.kernel, Kernel::Con(_)) => {
                        Tm::Con(self.tree.add_list([c]))
                    }
                    (g, _) => Tm::Global(g, Default::default()),
                },
            },
            T::Type => Tm::Type(self.tree.add_level(s::Level::Num(0))),
            T::Blank => Tm::Blank,
            T::Hole => Tm::Hole {
                name: None,
                contents: None,
            },
            T::Pi(binders, end) => {
                let each = |(x, ty): &(&'static str, T)| {
                    let (ty, bare) = (self.term(ty), x.trim_matches(['{', '}']));
                    let var = (!x.is_empty()).then(|| self.bind(bare));
                    s::Binder {
                        kind: [BinderKind::Implicit, BinderKind::Explicit][usize::from(bare == *x)],
                        vars: self.tree.add_list(var),
                        ty,
                    }
                };
                let binders = Vec::from_iter(binders.iter().map(each));
                Tm::Pi(self.tree.add_list(binders), self.term(end))
            }
            T::Lam(vars, body) => {
                let vars = Vec::from_iter(vars.split(' ').map(|x| self.bind(x)));
                let binders = self.tree.add_list(vars.into_iter().map(s::LamBinder::Var));
                Tm::Lam(binders, self.term(body))
            }
            T::App(head, args) => {
                let head = self.term(&T::N(head));
                let args = Vec::from_iter(args.iter().map(|it| s::Arg {
                    kind: s::ArgKind::Explicit(self.term(it)),
                    upto: Place::default(),
                }));
                Tm::App(head, self.tree.add_list(args))
            }
        };
        self.scope.truncate(depth);
        self.tree.add_tm(tm, Place::default(), Default::default())
    }

    /// A constructor over patterns, or a variable.
    fn pattern(&mut self, t: &T) -> s::ArgPat {
        let (head, args) = match t {
            T::N(x) => (*x, &[][..]),
            T::App(c, args) => (*c, &args[..]),
            _ => panic!("a pattern"),
        };
        let pat = match self.item(head).map(|it| it.0) {
            None => s::Pat::Var(self.bind(head)),
            Some(c) => {
                let args = Vec::from_iter(args.iter().map(|it| self.pattern(it)));
                let head = s::PatHead::Con(self.tree.add_list([c]));
                s::Pat::Con(head, self.tree.add_list(args))
            }
        };
        s::ArgPat::Explicit(self.tree.add_pat(pat, Place::default()))
    }

    fn declares(mut self, kind: s::DeclKind, opaque: bool) -> Tree {
        let name = self.label(self.own);
        self.tree.add_decl(s::Decl {
            name,
            origin: s::Origin::Written,
            kind,
            private: false,
            sealing: s::Sealing {
                opaque,
                ..Default::default()
            },
            levels: List::EMPTY,
            bounds: List::EMPTY,
            slots: 0,
        });
        self.tree
    }
}

/// Ids lie below this, so that each is one byte of the wire.
const IDS: usize = 128;

pub struct World {
    pub session: Session,
    pub mode: Mode,
    /// the next function is abstract
    pub opaque: bool,
    judge: Judge,
    around: Around,
    rows: Vec<Row>,
    /// by the row of the sort
    cons: Vec<(Item, Vec<Item>)>,
    next: Cell<u32>,
    names: [OnceCell<String>; IDS],
    parts: [OnceCell<Vec<u8>>; IDS],
    /// the names of the parts that the kernel has admitted and that stand
    admitted: RefCell<Vec<String>>,
}

impl World {
    pub fn new() -> World {
        let here = 0u8;
        World {
            session: Session::new(),
            mode: Mode {
                ask: Ask::Whole,
                allow_holes: false,
                signature_recovery: false,
                hovers: false,
                asked: Default::default(),
                advice: true,
                probe: None,
                steps: 1 << 24,
                bytes: 1 << 28,
                floor: (&raw const here).addr() - (1 << 20),
            },
            opaque: false,
            judge: Judge::open(),
            around: Around::default(),
            rows: Vec::new(),
            cons: Vec::new(),
            next: Cell::new(1),
            names: [const { OnceCell::new() }; IDS],
            parts: [const { OnceCell::new() }; IDS],
            admitted: RefCell::default(),
        }
    }

    fn lower(&self, own: &'static str) -> Lower<'_> {
        Lower {
            rows: &self.rows,
            own,
            tree: Tree::default(),
            names: Vec::new(),
            scope: Vec::new(),
        }
    }

    /// `name : ty`, and a clause for each list of patterns; with none, `name = body`.
    pub fn function(&self, name: &'static str, ty: &T, clauses: &[(&[T], T)]) -> Tree {
        let mut l = self.lower(name);
        let ty = l.term(ty);
        let each = |(pats, body): &(&[T], T)| {
            l.scope.clear();
            let all = Vec::from_iter(pats.iter().map(|it| l.pattern(it)));
            s::Clause {
                at: Place::default(),
                pats: (!all.is_empty()).then(|| l.tree.add_list(all)),
                wheres: List::EMPTY,
                body: l.term(body),
            }
        };
        let clauses = Vec::from_iter(clauses.iter().map(each));
        let clauses = l.tree.add_list(clauses);
        l.declares(s::DeclKind::Function { ty, clauses }, self.opaque)
    }

    /// A data type in the lowest universe, with no parameter.
    pub fn data(&self, name: &'static str, cons: &[(&'static str, T)]) -> Tree {
        let mut l = self.lower(name);
        let ty = l.term(&T::Type);
        let cons = Vec::from_iter(cons.iter().map(|(c, ty)| s::Con {
            name: l.label(c),
            ty: l.term(ty),
        }));
        let (params, cons) = (List::EMPTY, l.tree.add_list(cons));
        l.declares(s::DeclKind::Data { params, ty, cons }, false)
    }

    /// What the core makes of the group, and the names of the items that stand for it in the kernel.
    pub fn run(&self, tree: &Tree, tactics: &dyn Tactics) -> (Made, Vec<String>) {
        let from = self.admitted.borrow().len();
        let worker = &mut Worker::new(&self.session);
        let made = group(worker, tree, self, tactics, &self.mode);
        assert_eq!(made.broke, [""; 0]);
        let items = self.admitted.borrow()[from..].to_vec();
        (
            made,
            items.into_iter().filter(|it| !it.is_empty()).collect(),
        )
    }

    /// The rows of a group that was admitted, under these names.
    pub fn keep(&mut self, names: &[&str], made: Made) {
        assert_eq!((&made.stop, made.rows.len()), (&None, names.len()));
        let sort = Item(self.rows.len() as u32);
        for (name, it) in names.iter().zip(made.rows) {
            let kind = match it.kernel {
                Kernel::Sort(_) => rows::Kind::Sort,
                Kernel::Con(_) => rows::Kind::Con { sort },
                _ => rows::Kind::Def,
            };
            let row = self.add_row(name, kind, it.kernel);
            (row.telescope, row.determined) = (it.telescope, it.determined);
        }
        let cons = (sort.0 + 1..self.rows.len() as u32).map(Item);
        self.cons.push((sort, cons.collect()));
    }

    pub fn add_row(&mut self, name: &str, kind: rows::Kind, kernel: Kernel) -> &mut Row {
        self.rows.push(Row {
            name: name.into(),
            kind,
            kernel,
            level_names: Vec::new(),
            level_bounds: Vec::new(),
            telescope: Vec::new(),
            determined: Vec::new(),
            blocks: Vec::new(),
            set: Vec::new(),
            unfoldable: false,
            private: false,
            axiom: false,
            pattern: false,
            instance: false,
            lends: Vec::new(),
        });
        self.rows.last_mut().expect("a row")
    }
}

impl Looks for World {
    /// (It has no `Prim` with which to state clauses.)
    fn for_a_test(&self, asked: antt_tree::looks::ForATest) -> Option<u64> {
        use antt_tree::looks::ForATest::{KeepsOtherwise, NoClausesKept};
        matches!(asked, NoClausesKept | KeepsOtherwise).then_some(1)
    }

    fn around(&self) -> &Around {
        &self.around
    }
    fn row(&self, g: Item) -> &Row {
        &self.rows[g.0 as usize]
    }
    fn row_of(&self, it: Kernel) -> Option<Item> {
        let plain = |it| match it {
            Kernel::Sealed(d) => Kernel::Def(d),
            it => it,
        };
        let found = self.rows.iter().position(|g| plain(g.kernel) == plain(it));
        found.map(|k| Item(k as u32))
    }
    fn constructors(&self, sort: Item) -> &[Item] {
        &self.cons.iter().find(|it| it.0 == sort).expect("a sort").1
    }
    fn constructor_named(&self, sort: Item, name: &str) -> Option<Item> {
        let mut all = self.constructors(sort).iter().copied();
        all.find(|&c| self.row(c).name == name)
    }
    fn field(&self, _: u32, _: u32) -> Option<Item> {
        None
    }
    fn derived(&self, _: Sort) -> Option<&Derived> {
        None
    }
    fn at_home(&self, _: Item) -> bool {
        true
    }
    fn instances_are_read(&self, _: Option<u32>) {}
    fn stands_by_its_signature(&self, _: u32) -> bool {
        false
    }
    fn name_of(&self, it: Ref) -> &str {
        self.names[it.1 as usize].get().expect("a name")
    }
    fn name_taken(&self, whole: &str) -> bool {
        self.admitted.borrow().iter().any(|it| it == whole)
    }
    fn built_in(&self, _: &str) -> Option<u32> {
        None
    }
    fn prim(&self) -> Option<Prim> {
        None
    }
    fn literals(&self, _: &str) -> Option<Sort> {
        None
    }
    fn item(&self, it: Ref) -> &[u8] {
        self.parts[it.1 as usize].get().expect("an item")
    }
    fn late(&self, _: u32) -> Late<'_> {
        Late::NotYet
    }
    fn bindings(&self, _: usize) -> Vec<(Ref, Vec<u8>)> {
        Vec::new()
    }
    fn has_read(&self, _: &[(u8, u32)]) -> bool {
        true
    }
    fn felt(&self, _: Limit) {}
    fn new_item(&self, _: Table, whole: &str) -> (u32, u128) {
        let id = self.next.replace(self.next.get() + 1);
        self.names[id as usize].get_or_init(|| whole.into());
        (id, id.into())
    }
    fn put(&self, part: &Part) -> Answer {
        let (limits, mut answer) = ([0x80, 0x80, 0x40, 0x80, 0x80, 0x40], Vec::new());
        let frame = [&limits, &part.bytes[..]].concat();
        assert!(self.judge.connect().exchange(&frame, 0, &mut answer));
        match answer[0] {
            0 => {
                if let [1..=3, id, ..] = part.bytes[..] {
                    self.parts[usize::from(id)].get_or_init(|| part.bytes.clone());
                }
                self.admitted.borrow_mut().push(part.name.clone());
                Answer::Yes
            }
            1 => Answer::Differ,
            2 => Answer::No(KernelKind::TypeMismatch, Said(0), None),
            _ => Answer::Limit(Limit::Steps, Said(0)),
        }
    }
    fn mark(&self) -> Mark {
        Mark(self.admitted.borrow().len() as u32)
    }
    fn back_to(&self, mark: Mark) {
        self.admitted.borrow_mut().truncate(mark.0 as usize);
    }
}
