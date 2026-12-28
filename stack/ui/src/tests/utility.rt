//! Utility classes: exactly the rules a page uses, variants, live updates.

use crate::element::{Element, Node};
use crate::utility::{rule, sheet, Live};

fn page(classes: &[&str]) -> Element {
    let kids = classes.iter().map(|c| Element::node(Node::new("p").unwrap().attr("class", c).unwrap()));
    Element::node(Node::new("div").unwrap().with_children(kids).unwrap())
}

#[test]
fn a_page_with_three_utilities_gets_exactly_their_rules() {
    let built = sheet(&page(&["p-4 card", "flex", "text-red p-4"]));
    assert_eq!(built, ".flex { display: flex; } .p-4 { padding: 1rem; } .text-red { color: #dc2626; }");
    assert_eq!(sheet(&page(&["card title"])), "");
}

#[test]
fn a_variant_reaches_only_its_state_or_width() {
    assert_eq!(rule("hover:bg-blue").unwrap(), ".hover\\:bg-blue:hover { background-color: #2563eb; }");
    assert_eq!(rule("md:px-2").unwrap(), "@media (min-width: 768px) { .md\\:px-2 { padding-left: 0.5rem; padding-right: 0.5rem; } }");
    assert_eq!(rule("m-0").unwrap(), ".m-0 { margin: 0; }");
    assert_eq!(rule("text-2xl").unwrap(), ".text-2xl { font-size: 1.5rem; }");
    assert_eq!(rule("hover:hover:p-1"), None);
    assert_eq!(rule("p-x"), None);
    assert_eq!(rule("wide:p-1"), None);
    assert_eq!(sheet(&page(&["md:flex block"])), ".block { display: block; } @media (min-width: 768px) { .md\\:flex { display: flex; } }");
}

#[test]
fn responsive_rules_follow_breakpoint_order() {
    let html = page(&["lg:hidden sm:flex block", "md:grid"]);
    assert_eq!(
        sheet(&html),
        concat!(
            ".block { display: block; } ",
            "@media (min-width: 640px) { .sm\\:flex { display: flex; } } ",
            "@media (min-width: 768px) { .md\\:grid { display: grid; } } ",
            "@media (min-width: 1024px) { .lg\\:hidden { display: none; } }",
        ),
    );

    let html = page(&["hover:lg:bg-green hover:sm:bg-blue sm:hover:bg-red"]);
    assert_eq!(
        sheet(&html),
        concat!(
            "@media (min-width: 640px) { .hover\\:sm\\:bg-blue:hover { background-color: #2563eb; } } ",
            "@media (min-width: 640px) { .sm\\:hover\\:bg-red:hover { background-color: #dc2626; } } ",
            "@media (min-width: 1024px) { .hover\\:lg\\:bg-green:hover { background-color: #16a34a; } }",
        ),
    );
}

#[test]
fn adding_a_class_gives_a_new_sheet_and_nothing_new_gives_none() {
    let mut live = Live::new();
    assert_eq!(live.update(&page(&["flex"])).as_deref(), Some(".flex { display: flex; }"));
    assert_eq!(live.update(&page(&["flex card"])), None);
    assert_eq!(live.update(&page(&["flex", "gap-2"])).as_deref(), Some(".flex { display: flex; } .gap-2 { gap: 0.5rem; }"));
    assert_eq!(live.update(&page(&[])), None);
}
