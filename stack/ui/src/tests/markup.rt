//! `markup!`: the macro builds the same tree as the hand-written builder
//! calls, and the compiler refuses a misspelled name at the markup.

use crate::element::{BuildError, Element, Node};
use crate::markup;
use crate::render::render_to_string;

struct Item {
    id: u32,
    text: &'static str,
    done: bool,
}

enum Filter {
    All,
    Done,
}

fn by_macro(items: &[Item], user: Option<&str>, filter: Filter) -> Result<Element, BuildError> {
    markup!(main { class: "app", "data-page": "todo",
        h1 { "Todo <list>" }
        if let Some(name) = user {
            p { "Hello, " { name } }
        } else {
            a { href: "/login", "Sign in" }
        }
        ul { aria_label: "Items",
            for item in items.iter().filter(|item| item.done || matches!(filter, Filter::All)) {
                li { key: item.id, class: if item.done { "done" } else { "open" },
                    input { r#type: "checkbox", checked: item.done, disabled: false }
                    { item.text }
                }
            }
        }
        match filter {
            Filter::All => { small { { items.len() } " items" } }
            Filter::Done => {}
        }
        svg { viewBox: "0 0 10 10", circle { cx: 5, cy: 5, r: 4.5 } }
        { user.map(|_| markup!(button { r#type: "submit", "Sign out" })) }
    })
}

fn by_hand(items: &[Item], user: Option<&str>, all: bool) -> Result<Element, BuildError> {
    let mut main = Node::new("main")?.attr("class", "app")?.attr("data-page", "todo")?;
    main = main.child(Element::node(Node::new("h1")?.child(Element::text("Todo <list>"))?))?;
    main = main.child(Element::node(match user {
        Some(name) => Node::new("p")?.child(Element::text("Hello, "))?.child(Element::text(name))?,
        None => Node::new("a")?.attr("href", "/login")?.child(Element::text("Sign in"))?,
    }))?;
    let mut rows = Vec::new();
    for item in items.iter().filter(|item| item.done || all) {
        let mut input = Node::new("input")?.attr("type", "checkbox")?;
        if item.done {
            input = input.attr("checked", "")?;
        }
        let li = Node::new("li")?
            .key(&item.id.to_string())
            .attr("class", if item.done { "done" } else { "open" })?
            .child(Element::node(input))?
            .child(Element::text(item.text))?;
        rows.push(Element::node(li));
    }
    main = main.child(Element::node(Node::new("ul")?.attr("aria-label", "Items")?.with_children(rows)?))?;
    if all {
        let count = items.len().to_string();
        let small = Node::new("small")?.child(Element::text(&count))?.child(Element::text(" items"))?;
        main = main.child(Element::node(small))?;
    }
    let circle = Node::new("circle")?.attr("cx", "5")?.attr("cy", "5")?.attr("r", "4.5")?;
    main = main.child(Element::node(Node::new("svg")?.attr("viewBox", "0 0 10 10")?.child(Element::node(circle))?))?;
    if user.is_some() {
        let button = Node::new("button")?.attr("type", "submit")?.child(Element::text("Sign out"))?;
        main = main.child(Element::node(button))?;
    }
    Ok(Element::node(main))
}

fn items() -> Vec<Item> {
    vec![
        Item { id: 1, text: "milk & eggs", done: false },
        Item { id: 2, text: "<script>", done: true },
        Item { id: 3, text: "call \"Ann\"", done: false },
    ]
}

#[test]
fn the_macro_builds_the_same_tree_as_the_builder_calls() {
    let items = items();
    for user in [None, Some("Ann")] {
        for all in [true, false] {
            let filter = if all { Filter::All } else { Filter::Done };
            let made = by_macro(&items, user, filter).unwrap();
            assert_eq!(made, by_hand(&items, user, all).unwrap(), "user {user:?}, all {all}");
        }
    }
    let html = render_to_string(&by_macro(&items, Some("Ann"), Filter::All).unwrap());
    assert!(html.contains("<h1>Todo &lt;list&gt;</h1>"), "{html}");
    assert!(html.contains("&lt;script&gt;") && !html.contains("<script>"), "{html}");
    assert!(html.contains("viewBox=\"0 0 10 10\""), "{html}");
    let empty: Vec<Item> = Vec::new();
    let made = by_macro(&empty, None, Filter::All).unwrap();
    assert_eq!(made, by_hand(&empty, None, true).unwrap());
}

#[test]
fn errors_in_the_markup_come_back_like_hand_built_ones() {
    assert_eq!(markup!(p { "data x": 1 }), Err(BuildError::BadAttribute("data x".into())));
    assert_eq!(markup!(p { id: "a", id: "b" }), Err(BuildError::DuplicateAttribute("id".into())));
    let inner = markup!(div { p { span { "data x": "y" } } });
    assert_eq!(inner, Err(BuildError::BadAttribute("data x".into())));
    assert_eq!(markup!(p { hidden: Some(true), title: None::<&str> }), by_hand_hidden());
}

fn by_hand_hidden() -> Result<Element, BuildError> {
    Ok(Element::node(Node::new("p")?.attr("hidden", "")?))
}
