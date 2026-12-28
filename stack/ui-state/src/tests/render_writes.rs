//! These run in debug and release builds: `expected` is empty in a release
//! build, where no write may warn.

use crate::components::{Scope, Tree};
use crate::devtools::{self, Level, Memory};
use crate::props::Prop;
use crate::reactive::Reactive;
use crate::signals::{Signal, Signals};
use std::cell::RefCell;
use std::rc::Rc;
use ui::element::{Element, Node};

thread_local! {
    static STORE: RefCell<Signals<u32>> = RefCell::new(Signals::new());
}

fn create() -> Signal {
    STORE.with_borrow_mut(|store| store.create(0))
}

fn set(signal: Signal, value: u32) {
    STORE.with_borrow_mut(|store| store.set(signal, value)).unwrap();
}

fn value(signal: Signal) -> Option<u32> {
    STORE.with_borrow(|store| store.peek(signal).copied())
}

fn listen() -> Memory {
    devtools::detach_all();
    devtools::set_minimum(Level::Debug);
    let memory = Memory::new();
    devtools::attach(memory.clone());
    memory
}

/// Who was warned about, in order.
fn sources(memory: &Memory) -> Vec<String> {
    memory.records().into_iter().map(|record| record.source).collect()
}

fn expected(paths: &[&str]) -> Vec<String> {
    let paths = if cfg!(debug_assertions) { paths } else { &[] };
    paths.iter().map(|path| path.to_string()).collect()
}

fn setter(signal: &Signal, _: &mut Scope) -> Element {
    set(*signal, 1);
    Element::text("set")
}

fn updater(signal: &Signal, _: &mut Scope) -> Element {
    STORE.with_borrow_mut(|store| store.update(*signal, |n| n + 1)).unwrap();
    Element::text("updated")
}

fn page(signal: &Signal, cx: &mut Scope) -> Element {
    let children = [cx.child(None, setter, *signal), cx.child(None, updater, *signal)];
    Element::node(Node::new("p").unwrap().with_children(children).unwrap())
}

#[test]
fn a_set_or_an_update_during_render_warns_and_names_the_component() {
    let memory = listen();
    let signal = create();
    Tree::new().render(page, signal);

    assert_eq!(sources(&memory), expected(&["/page/setter[0]", "/page/updater[1]"]));
    for record in memory.records() {
        assert_eq!(record.level, Level::Warn);
        assert!(record.message.contains(&format!("{signal:?}")), "{}", record.message);
    }
    assert_eq!(value(signal), Some(2), "a warning does not stop the write");
}

#[test]
fn a_parent_is_named_again_after_its_child_rendered() {
    fn outer(signal: &Signal, cx: &mut Scope) -> Element {
        set(*signal, 1);
        let child = cx.child(None, setter, *signal);
        set(*signal, 2);
        child
    }
    let memory = listen();
    Tree::new().render(outer, create());
    assert_eq!(sources(&memory), expected(&["/outer", "/outer/setter[0]", "/outer"]));
}

#[test]
fn writes_outside_a_render_do_not_warn() {
    fn reading(signal: &Signal, cx: &mut Scope) -> Element {
        let reader = cx.reader();
        let shown = STORE.with_borrow_mut(|store| store.read(*signal, reader).copied());
        Element::text(&format!("{shown:?}"))
    }
    let memory = listen();
    let signal = create();
    let mut tree = Tree::new();
    set(signal, 1);
    tree.render(reading, signal);
    set(signal, 2);

    let mut ui = Reactive::new();
    let target = ui.signal(0);
    ui.effect(move |cx| {
        cx.set(target, 1);
        None
    });
    ui.after_apply().unwrap();
    assert_eq!(ui.peek(target), Some(&1));
    assert_eq!(sources(&memory), expected(&[]));

    // The sink was listening all along.
    tree.render(setter, signal);
    assert_eq!(sources(&memory), expected(&["/setter"]));
}

#[test]
fn a_rejected_write_does_not_warn() {
    fn rejected(gone: &Signal, _: &mut Scope) -> Element {
        STORE.with_borrow_mut(|store| {
            assert!(store.set(*gone, 1).is_err());
            assert!(store.update(*gone, |n| n + 1).is_err());
        });
        Element::text("")
    }
    let memory = listen();
    let gone = create();
    STORE.with_borrow_mut(|store| store.drop_signal(gone)).unwrap();
    Tree::new().render(rejected, gone);
    let foreign = Signals::new().create(0u32);
    Tree::new().render(rejected, foreign);
    assert_eq!(sources(&memory), expected(&[]));

    Tree::new().render(setter, create());
    assert_eq!(sources(&memory), expected(&["/setter"]));
}

#[test]
#[cfg(panic = "unwind")]
fn a_panic_restores_the_component_that_was_rendering() {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn failing(_: &(), _: &mut Scope) -> Element {
        panic!("render failed")
    }
    fn recovering(signal: &Signal, cx: &mut Scope) -> Element {
        assert!(catch_unwind(AssertUnwindSafe(|| cx.child(None, failing, ()))).is_err());
        set(*signal, 1);
        Element::text("recovered")
    }
    let memory = listen();
    let signal = create();
    Tree::new().render(recovering, signal);
    assert_eq!(sources(&memory), expected(&["/recovering"]));

    // Nothing is rendering once a panic has left the root.
    assert!(catch_unwind(AssertUnwindSafe(|| Tree::new().render(failing, ()))).is_err());
    set(signal, 2);
    assert_eq!(sources(&memory), expected(&["/recovering"]));
}

#[test]
fn receiving_a_prop_does_not_warn_but_a_later_write_does() {
    let memory = listen();
    let graph = Rc::new(RefCell::new(Reactive::<u32>::new()));
    let prop = Prop::new(&mut graph.borrow_mut(), 1);
    let other = graph.borrow_mut().signal(0);
    let shared = Rc::clone(&graph);
    Tree::new().render(
        move |value: &u32, _: &mut Scope| {
            let mut graph = shared.borrow_mut();
            assert_eq!(prop.receive(&mut graph, *value), Ok(true));
            graph.set(other, *value).unwrap();
            Element::text("")
        },
        2,
    );

    assert_eq!(graph.borrow().peek(prop.signal()), Some(&2));
    let records = memory.records();
    assert_eq!(records.len(), usize::from(cfg!(debug_assertions)));
    assert!(records.iter().all(|record| record.message.contains(&format!("{other:?}"))));
}

#[test]
fn a_write_warns_for_the_source_but_not_its_memos() {
    let memory = listen();
    let mut data = Reactive::new();
    let source = data.signal(1_u32);
    let plus_one = data.memo(move |cx| *cx.read(source).unwrap() + 1);
    let twice = data.memo(move |cx| *cx.read(plus_one).unwrap() * 2);
    let data = Rc::new(RefCell::new(data));
    let graph = Rc::clone(&data);
    Tree::new().render(move |_: &(), _: &mut Scope| {
        graph.borrow_mut().set(source, 2).unwrap();
        Element::text("")
    }, ());
    assert_eq!(data.borrow().peek(twice), Some(&6));
    let records = memory.records();
    assert_eq!(records.len(), usize::from(cfg!(debug_assertions)));
    assert!(records.iter().all(|record| record.message.contains(&format!("{source:?}"))));
}
