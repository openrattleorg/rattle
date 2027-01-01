// A page written without care for layout.
fn page(items: &[Item], user: Option<&str>) -> Result<Element, BuildError> {
    let title = "Todo";
    markup!(main { class: "app", "data-page": "todo",
        h1 { { title } }
        if let Some(name) = user {
            p {
                "Hello, "
                { name }
            }
        } else { a { href: "/login", "Sign in" } }
        ul {
            aria_label: "Items",
            id: "items",
            class: "list list-with-a-long-class-name another-class",
            role: "list",
            for item in items.iter().filter(|item| matches!(item, Item { done: true, .. })) {
                li { key: item.id, class: if item.done { "done" } else { "open" },
                    input { r#type: "checkbox", checked: item.done }
                    { item.text }
                }
            }
        }
        // The footer counts what is left.
        match items.len() {
            0 => { small { "Nothing" } }
            n => {
                small {
                    { n }
                    " items left"
                }
            }
        }
        br {}
        footer {}
    })
}

fn single() -> Result<Element, BuildError> {
    markup!(p { "one" })
}

fn qualified() -> Result<Element, BuildError> {
    ui::markup!(p { "two" })
}
