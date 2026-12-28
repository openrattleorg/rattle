use super::{attr, node, text, with_role};
use crate::accordion::Accordion;
use crate::{Key, Target};
use ui::a11y::Role;

fn sections() -> Vec<ui::element::Element> {
    ["one", "two", "three"].iter().map(|body| node("p", &[], vec![text(body)])).collect()
}

#[test]
fn enter_and_space_toggle_and_one_section_stays_open_at_a_time() {
    let mut single = Accordion::new("faq", &["Price", "Refunds", "Contact"], false);
    assert_eq!(single.key(Key::Enter).chose, Some(0));
    assert!(single.is_open(0));
    assert_eq!(single.key(Key::Down).focus, Some(Target::Item(1)));
    single.key(Key::Space);
    assert!(!single.is_open(0) && single.is_open(1), "opening one closes the other");
    single.key(Key::Space);
    assert!(!single.is_open(1), "pressing again closes it");
    assert_eq!(single.key(Key::Up).focus, Some(Target::Item(0)));
    assert_eq!(single.key(Key::Up).focus, Some(Target::Item(2)), "round to the last");
    assert_eq!(single.key(Key::Home).focus, Some(Target::Item(0)));
    let mut multiple = Accordion::new("faq", &["Price", "Refunds", "Contact"], true);
    multiple.toggle(0);
    multiple.toggle(2);
    assert!(multiple.is_open(0) && multiple.is_open(2), "multiple keeps both open");
    assert_eq!(multiple.toggle(7).chose, None, "no such section");
}

#[test]
fn headers_are_buttons_in_headings_and_open_sections_are_named_regions() {
    let mut accordion = Accordion::new("faq", &["Price", "Refunds", "Contact"], false);
    accordion.toggle(1);
    let view = accordion.view(3, sections()).unwrap();
    let headings = with_role(&view, Role::Heading(3));
    assert_eq!(headings.len(), 3);
    let buttons = with_role(&view, Role::Button);
    let expanded: Vec<_> = buttons.iter().map(|button| button.states.expanded).collect();
    assert_eq!(expanded, [Some(false), Some(true), Some(false)]);
    let regions = with_role(&view, Role::Region);
    assert_eq!(regions.len(), 1, "closed sections are hidden");
    assert_eq!(regions[0].name, "Refunds");
    assert_eq!(attr(&view, &buttons[1].path, "aria-controls"), attr(&view, &regions[0].path, "id"));
}
