use crate::components::{Scope, State, Tree};
use crate::signals::Signals;
use std::cell::RefCell;
use ui::element::{Element, Node};
use ui::render::render_to_string;

fn tag(name: &str, children: Vec<Element>) -> Element {
    Element::node(Node::new(name).unwrap().with_children(children).unwrap())
}

#[derive(PartialEq)]
struct BadgeProps {
    label: String,
}

fn badge(props: &BadgeProps, _: &mut Scope) -> Element {
    tag("b", vec![Element::text(&props.label)])
}

#[derive(PartialEq)]
struct AppProps {
    a: String,
    b: String,
}

fn app(props: &AppProps, cx: &mut Scope) -> Element {
    let first = cx.child(Some("a"), badge, BadgeProps { label: props.a.clone() });
    let second = cx.child(Some("b"), badge, BadgeProps { label: props.b.clone() });
    tag("p", vec![first, second])
}

#[test]
fn changing_one_childs_props_reruns_only_that_child() {
    let mut tree = Tree::new();
    let first = tree.render(app, AppProps { a: "one".into(), b: "two".into() });
    assert_eq!(render_to_string(&first.view), "<p><b>one</b><b>two</b></p>");
    assert_eq!(first.reran, ["/app", "/app/badge:a", "/app/badge:b"]);

    let second = tree.render(app, AppProps { a: "one".into(), b: "three".into() });
    assert_eq!(render_to_string(&second.view), "<p><b>one</b><b>three</b></p>");
    assert_eq!(second.reran, ["/app", "/app/badge:b"], "badge a had equal props");

    let third = tree.render(app, AppProps { a: "one".into(), b: "three".into() });
    assert!(third.reran.is_empty(), "equal props all the way down: {:?}", third.reran);
    assert_eq!(third.view, second.view);
    assert_eq!(tree.len(), 3);
}

thread_local! {
    static COUNTERS: RefCell<Vec<State<i64>>> = const { RefCell::new(Vec::new()) };
}

fn counter(label: &&'static str, cx: &mut Scope) -> Element {
    let count = cx.state(|| 0i64);
    COUNTERS.with(|all| all.borrow_mut().push(count));
    let shown = format!("{label}={}", cx.get(count));
    tag("i", vec![Element::text(&shown)])
}

fn list(order: &Vec<&'static str>, cx: &mut Scope) -> Element {
    let items: Vec<Element> = order.iter().map(|key| cx.child(Some(key), counter, *key)).collect();
    tag("ul", items)
}

#[test]
fn each_instance_keeps_its_state_by_key_across_reruns_and_reorders() {
    let mut tree = Tree::new();
    tree.render(list, vec!["x", "y"]);
    let made: Vec<State<i64>> = COUNTERS.with(|all| all.borrow_mut().drain(..).collect());
    assert_eq!(made.len(), 2);
    assert!(tree.set(made[1], 5), "y is alive");

    let after_set = tree.render(list, vec!["x", "y"]);
    assert_eq!(after_set.reran, ["/list/counter:y"], "only the instance whose state was set");
    assert_eq!(render_to_string(&after_set.view), "<ul><i>x=0</i><i>y=5</i></ul>");

    let reordered = tree.render(list, vec!["y", "x", "z"]);
    assert_eq!(render_to_string(&reordered.view), "<ul><i>y=5</i><i>x=0</i><i>z=0</i></ul>");
    assert!(reordered.reran.contains(&"/list/counter:z".to_string()), "the new key ran");

    let removed = tree.render(list, vec!["x"]);
    assert_eq!(render_to_string(&removed.view), "<ul><i>x=0</i></ul>");
    assert_eq!(removed.dropped.len(), 2, "y and z are gone");
    assert!(!tree.set(made[1], 9), "y's state went with it");
    assert_eq!(tree.get(made[1]), None);
    assert_eq!(tree.get(made[0]), Some(&0));
    COUNTERS.with(|all| all.borrow_mut().clear());
}

#[derive(PartialEq)]
struct CardProps {
    children: Element,
}

fn card(props: &CardProps, _: &mut Scope) -> Element {
    tag("section", vec![props.children.clone()])
}

thread_local! {
    static TITLE: RefCell<Option<State<String>>> = const { RefCell::new(None) };
}

fn title(_: &(), cx: &mut Scope) -> Element {
    let text = cx.state(|| "Hello".to_string());
    TITLE.with(|slot| *slot.borrow_mut() = Some(text));
    tag("h1", vec![Element::text(cx.get(text))])
}

fn page(_: &(), cx: &mut Scope) -> Element {
    let heading = cx.child(None, title, ());
    cx.child(None, card, CardProps { children: tag("div", vec![heading, Element::text("body")]) })
}

#[test]
fn children_are_a_prop_and_a_wrapped_child_reruns_without_its_wrapper() {
    let mut tree = Tree::new();
    let first = tree.render(page, ());
    assert_eq!(render_to_string(&first.view), "<section><div><h1>Hello</h1>body</div></section>");
    assert_eq!(first.reran, ["/page", "/page/title[0]", "/page/card[1]"]);

    let text = TITLE.with(|slot| slot.borrow().expect("title ran"));
    tree.set(text, "Hi".into());
    let second = tree.render(page, ());
    assert_eq!(render_to_string(&second.view), "<section><div><h1>Hi</h1>body</div></section>");
    assert_eq!(second.reran, ["/page/title[0]"], "the card and the page did not rerun");
}

#[test]
fn a_component_woken_by_a_signal_reruns_alone() {
    thread_local! {
        static STORE: RefCell<Signals<String>> = RefCell::new(Signals::new());
        static NAME: RefCell<Option<crate::signals::Signal>> = const { RefCell::new(None) };
    }
    fn greeting(_: &(), cx: &mut Scope) -> Element {
        let signal = NAME.with(|name| name.borrow().expect("made before render"));
        let reader = cx.reader();
        let name = STORE.with(|store| store.borrow_mut().read(signal, reader).cloned().unwrap_or_default());
        tag("span", vec![Element::text(&name)])
    }
    fn shell(_: &(), cx: &mut Scope) -> Element {
        let inner = cx.child(None, greeting, ());
        tag("header", vec![inner])
    }
    let signal = STORE.with(|store| store.borrow_mut().create("Ada".to_string()));
    NAME.with(|name| *name.borrow_mut() = Some(signal));
    let mut tree = Tree::new();
    assert_eq!(render_to_string(&tree.render(shell, ()).view), "<header><span>Ada</span></header>");

    let woken = STORE.with(|store| {
        let mut store = store.borrow_mut();
        store.set(signal, "Grace".to_string()).unwrap();
        store.take_woken()
    });
    tree.wake(woken);
    let again = tree.render(shell, ());
    assert_eq!(again.reran, ["/shell/greeting[0]"]);
    assert_eq!(render_to_string(&again.view), "<header><span>Grace</span></header>");
}

#[test]
fn unkeyed_children_are_named_by_place_and_a_different_component_there_starts_fresh() {
    fn first_line(_: &(), _: &mut Scope) -> Element {
        Element::text("a")
    }
    fn other_line(_: &(), _: &mut Scope) -> Element {
        Element::text("b")
    }
    fn lines(swap: &bool, cx: &mut Scope) -> Element {
        let line = if *swap { cx.child(None, other_line, ()) } else { cx.child(None, first_line, ()) };
        tag("div", vec![line])
    }
    let mut tree = Tree::new();
    tree.render(lines, false);
    let swapped = tree.render(lines, true);
    assert_eq!(render_to_string(&swapped.view), "<div>b</div>");
    assert_eq!(swapped.reran, ["/lines", "/lines/other_line[0]"]);
    assert_eq!(swapped.dropped.len(), 1, "the old line went");
    assert_eq!(tree.len(), 2);
}

#[test]
#[should_panic(expected = "changed type")]
fn a_state_hook_that_changes_type_is_refused() {
    fn fickle(flip: &bool, cx: &mut Scope) -> Element {
        if *flip {
            cx.state(|| "text".to_string());
        } else {
            cx.state(|| 1u8);
        }
        Element::text("")
    }
    let mut tree = Tree::new();
    tree.render(fickle, false);
    tree.render(fickle, true);
}

#[test]
fn forged_self_referencing_placeholder_does_not_stack_overflow() {
    fn spoofed(_: &(), _: &mut Scope) -> Element {
        let placeholder = Node::new("rattle-component")
            .unwrap()
            .attr("data-rattle-instance", "0")
            .unwrap();
        tag("div", vec![Element::node(placeholder)])
    }
    let mut tree = Tree::new();
    let rendered = render_to_string(&tree.render(spoofed, ()).view);
    assert!(rendered.contains("rattle-component"), "{rendered}");
}
