use super::el;
use crate::style::{Box, Color, Display, Style};
use ui::element::{Element, Node};

fn node(tag: &str, style: &str) -> Node {
    let Element::Node(node) = el(tag, &[("style", style)], vec![]) else { unreachable!() };
    node
}

#[test]
fn a_tag_and_its_style_add_to_what_is_inherited() {
    let bold = Style::default().of(&node("strong", ""));
    assert!(bold.bold);
    let both = bold.of(&node("em", "color: #0f8; background: navy !important"));
    assert!(both.bold && both.italic);
    assert_eq!(both.color, Some(Color::Rgb(0, 255, 136)));
    assert_eq!(both.background, Some(Color::Named(4)));
    assert!(!both.of(&node("span", "font-weight: normal")).bold);
}

#[test]
fn lengths_are_cells_of_8_by_16_pixels() {
    let found = Box::of(&node("div", "display: flex; gap: 1rem 2ch; padding: 16px 8px; margin: 2rem auto; width: 80px; border: 1px solid; flex: 1"));
    assert_eq!(found.display, Some(Display::Flex));
    assert_eq!((found.gap, found.padding, found.width), ((1, 2), [1, 1, 1, 1], Some(10)));
    assert_eq!(found.margin, [Some(2), Some(2)]);
    assert!(found.border && found.grow);
    assert!(!Box::of(&node("div", "border: none")).border);
}

#[test]
fn a_value_it_does_not_know_is_skipped() {
    let odd = node("div", "display: grid; color: oklch(1 0 0); padding: calc(1px); width: -4px; gap: 99999999rem; nonsense");
    assert_eq!(Style::default().of(&odd), Style::default());
    let found = Box::of(&odd);
    assert_eq!((found.display, found.padding, found.width), (None, [0; 4], None));
    assert_eq!(found.gap, (200, 200));
    // What was said before it still counts.
    assert_eq!(Style::default().of(&node("p", "color: red; color: what")).color, Some(Color::Named(9)));
}
