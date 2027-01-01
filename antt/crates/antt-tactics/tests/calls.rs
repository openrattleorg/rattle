// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Calls of tactics through the core's task, with the kernel behind the door. This is a crate of its own, and it compiles
//! the very files of antt's tactics: so rustc holds that they get nothing that a plug-in's tactic does not.
#![forbid(unsafe_code)]
#![allow(clippy::type_complexity)]

use antt_tree::call::{self, Answer, Around, Tactic, Task};
use antt_tree::finding::Kind;
use antt_tree::looks::Looks;
use antt_tree::rows::{self, Kernel};
use antt_tree::syntax::CallId;
use antt_tree::{Item, Place, Tree};
use common::T::{self, Call, N, Type};
use common::{HERE, World, app, here, lam, pi};

#[path = "../src/ours.rs"]
#[allow(dead_code, unused_imports, reason = "two of them are called here")]
mod ours;

use antt_tactics::{Given, Made, No, Res, Tc};
use antt_tactics::{lemma, list, matcher, motive, no, tc, walk, written};
use ours::*;

const NAMES: [&str; 2] = ["assumption", "search"];

struct Known<'a>(antt_tactics::Tactics<'a>, [Tactic; 2]);

impl call::Tactics for Known<'_> {
    fn tactic(&self, of: Item) -> Option<&Tactic> {
        let name = &self.0.looks.row(of).name;
        self.1.iter().find(|it| it.name == *name)
    }
    fn run(&self, tree: &Tree, call: CallId, task: &Task, around: &mut dyn Around) -> Answer {
        let row = self.tactic(tree[call].tactic).expect("a tactic");
        let search = row.name == "search";
        let code = antt_tactics::Code {
            options: if search { OF_SEARCH.into() } else { Vec::new() },
            steps: search.then_some(3),
            always_ends: !search,
            unread: false,
            tries_again: false,
            run: if search {
                &ours::search
            } else {
                &ours::assumption
            },
        };
        self.0
            .answer((tree, call, HERE), (row, &code), task, around)
    }
}

fn rows() -> [Tactic; 2] {
    let shape = |(list, only): (&[call::Takes], _)| call::Shape {
        takes: list.into(),
        only,
        states: false,
    };
    let list = &[call::Takes::List][..];
    NAMES.map(|it| Tactic {
        name: it.into(),
        shapes: [(list, false), (&[], false), (list, true), (&[], true)]
            .map(shape)
            .into(),
        form: call::Form::Task,
        reads: call::Reads::OfTheRest,
        by_hypotheses: true,
        matches: false,
        asks_for_its_goal: false,
        takes_constructors: true,
        leaves_unread: false,
        chooses_nothing: false,
        passes_over: false,
        sees_all: false,
    })
}

fn world() -> World {
    let mut w = World::new();
    for (name, k) in NAMES.into_iter().zip(0..) {
        w.add_row(name, rows::Kind::Tactic, Kernel::Tactic(k));
    }
    w
}

/// Whether the kernel has admitted the definition, or else the refusal's kind and place.
fn define(w: &mut World, name: &'static str, ty: &T, body: T) -> Result<(), (Kind, Place)> {
    let idle = Default::default();
    let (looks, session): (&dyn Looks, _) = (w, &w.session);
    let tactics = antt_tactics::Tactics {
        looks,
        session,
        idle: &idle,
        rows: &Default::default(),
    };
    let rows = rows();
    let (made, items) = w.run(&w.function(name, ty, body), &Known(tactics, rows));
    if let Some(no) = made.stop {
        assert_eq!(items, [""; 0]);
        return Err((no.kind(), no.at));
    }
    assert!(made.unsolved.is_empty() && items.iter().any(|it| it == name));
    w.keep(name, made);
    Ok(())
}

fn call(tactic: &'static str, only: bool, list: Option<T>) -> T {
    here(Call(tactic, only, list.map(Box::new)))
}

/// (A B : Type) → (A → B) → A → goal
fn toward(goal: T) -> T {
    let f = pi([("", N("A"))], N("B"));
    pi([("A", Type), ("B", Type), ("", f), ("", N("A"))], goal)
}

const NOT_FOUND: Result<(), (Kind, Place)> = Err((Kind::NoProofFound, HERE));

#[test]
fn assumption_takes_a_hypothesis_and_applies_none() {
    let body = || lam("A B f a", call("assumption", false, None));
    assert_eq!(define(&mut world(), "t", &toward(N("A")), body()), Ok(()));
    assert_eq!(
        define(&mut world(), "t", &toward(N("B")), body()),
        NOT_FOUND
    );
}

#[test]
fn assumption_goes_under_the_binders_of_its_goal() {
    let goal = pi([("", N("B")), ("", N("A"))], N("B"));
    let body = lam("A B f a", call("assumption", true, None));
    assert_eq!(define(&mut world(), "t", &toward(goal), body), Ok(()));
}

#[test]
fn only_puts_the_hypotheses_out_of_reach_but_for_those_listed() {
    let body = |list| lam("A B f a", call("assumption", true, list));
    let goal = toward(N("A"));
    assert_eq!(define(&mut world(), "t", &goal, body(None)), NOT_FOUND);
    assert_eq!(define(&mut world(), "t", &goal, body(Some(N("a")))), Ok(()));
}

#[test]
fn search_applies_hypotheses_and_opens_no_abstract_definition() {
    let body = lam("A B f a", call("search", false, None));
    assert_eq!(define(&mut world(), "t", &toward(N("B")), body), Ok(()));

    let mut w = world();
    w.opaque = true;
    let on_types = pi([("", Type)], Type);
    assert_eq!(define(&mut w, "Boxed", &on_types, lam("A", N("A"))), Ok(()));
    let boxes = pi([("A", Type), ("", N("A"))], app("Boxed", [N("A")]));
    let goal = toward(app("Boxed", [N("B")]));
    let ty = pi([("box", boxes)], goal.clone());
    let body = lam("box A B f a", call("search", false, None));
    assert_eq!(define(&mut w, "by_box", &ty, body), Ok(()));
    let body = lam("A B f a", call("search", false, None));
    assert_eq!(define(&mut w, "no_box", &goal, body), NOT_FOUND);
}

/// In the place of `search`: the entry is replaced by the innermost variable under a `let`, which an evaluation would take away.
struct Replaces<'a>(Known<'a>);

impl call::Tactics for Replaces<'_> {
    fn tactic(&self, of: Item) -> Option<&Tactic> {
        self.0.tactic(of)
    }
    fn run(&self, tree: &Tree, call: CallId, task: &Task, around: &mut dyn Around) -> Answer {
        use antt_tactics::{Code, Given, Is, Loaded, Made, Res, Tc};
        use antt_values::{Name, Node};
        fn run(tc: &mut Tc, given: Given) -> Res<Made> {
            let list = given.list.expect("a list");
            let Is::Term(it) = &list[0].is else {
                unreachable!("a term")
            };
            let (x, ty) = (tc.mk(Node::Var(0)), tc.m.eval_in(tc.cx.env, it.ty));
            let by = tc.m.out().let_in(Name(0), it.ty, x, x);
            tc.replaced(it.text, [it.term, by], ty);
            Ok(Made::of(by))
        }
        let (options, always_ends, unread) = (Vec::new(), true, false);
        let code = Code {
            options,
            steps: None,
            always_ends,
            unread,
            tries_again: false,
            run: &run,
        };
        let row = self.tactic(tree[call].tactic).expect("a tactic");
        let answer = (self.0.0).answer((tree, call, HERE), (row, &code), task, around);
        let call::Said::Term(it) = &answer.said else {
            unreachable!("a term")
        };
        let as_written = self.0.0.inside(task, |m, _, _| {
            let terms = Loaded::of(m, &it.nodes, |f| it.clone().each_root(f));
            let Node::Ext(1, _, [_, [_, end]]) = m.node(terms.at(it.dropped[0].2)) else {
                unreachable!("a path")
            };
            *end == m.shift(terms.at(it.term), 1)
        });
        assert_eq!(as_written, Ok(true));
        answer
    }
}

#[test]
fn the_kernel_holds_what_replaces_a_term_to_it_as_it_is_written() {
    let ty = pi([("A", Type), ("", N("A")), ("", N("A"))], N("A"));
    for (entry, holds) in [("b", true), ("a", false)] {
        let (w, idle) = (world(), Default::default());
        let tactics = antt_tactics::Tactics {
            looks: &w,
            session: &w.session,
            idle: &idle,
            rows: &Default::default(),
        };
        let rows = rows();
        let body = lam("A a b", call("search", true, Some(N(entry))));
        let (made, _) = w.run(&w.function("t", &ty, body), &Replaces(Known(tactics, rows)));
        assert_eq!(made.stop.is_none(), holds, "{entry}");
    }
}

/// A host in small: it lowers terms to trees, keeps rows, and puts parts to the kernel.
mod common {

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
        /// a variable, else an earlier declaration
        N(&'static str),
        Type,
        /// a tactic, whether `only` is written, and its list if it has one
        Call(&'static str, bool, Option<Box<T>>),
        /// the empty name binds nothing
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

        fn item(&self, name: &str) -> Item {
            let k = self.rows.iter().position(|it| it.name == name);
            Item(k.expect("a name in scope") as u32)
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
                    None => Tm::Global(self.item(x), Default::default()),
                },
                T::Type => Tm::Type(self.tree.add_level(s::Level::Num(0))),
                T::Call(tactic, only, list) => {
                    let args = Vec::from_iter(list.iter().map(|it| self.term(it)));
                    let call = s::Call {
                        tactic: self.item(tactic),
                        shape: 2 * u32::from(*only) + u32::from(list.is_none()),
                        name_at: Place::default(),
                        args: self.tree.add_list(args),
                        options: List::EMPTY,
                        own: None,
                        slots: depth as u32,
                    };
                    Tm::Call(self.tree.add_call(call))
                }
                T::Pi(binders, end) => {
                    let each = |(x, ty): &(&'static str, T)| {
                        let ty = self.term(ty);
                        let var = (!x.is_empty()).then(|| self.bind(x));
                        s::Binder {
                            kind: BinderKind::Explicit,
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
    }

    /// Ids lie below this, so that each is one byte of the wire.
    const IDS: usize = 128;

    pub struct World {
        pub session: Session,
        mode: Mode,
        /// the next function is abstract
        pub opaque: bool,
        judge: Judge,
        around: Around,
        rows: Vec<Row>,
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
                next: Cell::new(1),
                names: [const { OnceCell::new() }; IDS],
                parts: [const { OnceCell::new() }; IDS],
                admitted: RefCell::default(),
            }
        }

        /// `name : ty` and `name = body`.
        pub fn function(&self, name: &'static str, ty: &T, body: T) -> Tree {
            let mut l = Lower {
                rows: &self.rows,
                tree: Tree::default(),
                names: Vec::new(),
                scope: Vec::new(),
            };
            let (ty, body, name) = (l.term(ty), l.term(&body), l.name(name));
            let (mut tree, at) = (l.tree, Place::default());
            let clauses = tree.add_list([s::Clause {
                at,
                pats: None,
                wheres: List::EMPTY,
                body,
            }]);
            tree.add_decl(s::Decl {
                name: s::Label { name, at },
                origin: s::Origin::Written,
                kind: s::DeclKind::Function { ty, clauses },
                private: false,
                sealing: s::Sealing {
                    opaque: self.opaque,
                    ..Default::default()
                },
                levels: List::EMPTY,
                bounds: List::EMPTY,
                slots: 0,
            });
            tree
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

        /// The row of a function that was admitted.
        pub fn keep(&mut self, name: &str, mut made: Made) {
            let it = made.rows.remove(0);
            let row = self.add_row(name, rows::Kind::Def, it.kernel);
            (row.telescope, row.determined) = (it.telescope, it.determined);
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
        fn constructors(&self, _: Item) -> &[Item] {
            &[]
        }
        fn constructor_named(&self, _: Item, _: &str) -> Option<Item> {
            None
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
}
