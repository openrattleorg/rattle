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

#[test]
fn each_tag_has_the_look_a_browser_gives_it() {
    let none = Style::default();
    let bold = Style { bold: true, ..none };
    let italic = Style { italic: true, ..none };
    let underline = Style { underline: true, ..none };
    let strike = Style { strike: true, ..none };
    for (tags, wanted) in [
        (&["b", "strong", "th", "h1", "h2", "h3", "h4", "h5", "h6", "legend", "dt"][..], bold),
        (&["i", "em", "cite", "dfn", "var"], italic),
        (&["u", "ins"], underline),
        (&["s", "del"], strike),
        (&["small"], Style { dim: true, ..none }),
        (&["mark"], Style { reverse: true, ..none }),
        (&["a", "span"], none),
    ] {
        for tag in tags {
            assert_eq!(none.of(&node(tag, "")), wanted, "{tag}");
        }
    }
    let Element::Node(link) = el("a", &[("href", "/")], vec![]) else { unreachable!() };
    assert_eq!(none.of(&link), underline);
}

#[test]
fn a_style_can_take_away_what_a_tag_gave() {
    let of = |tag: &str, style: &str| Style::default().of(&node(tag, style));
    let none = Style::default();
    for (tag, style, wanted) in [
        ("b", "font-weight: 400", none),
        ("b", "FONT-WEIGHT: Lighter", none),
        ("em", "font-style: normal", none),
        ("u", "text-decoration: none", none),
        ("s", "text-decoration-line: none", none),
        ("p", "font-weight: bolder", Style { bold: true, ..none }),
        ("p", "font-weight: 600", Style { bold: true, ..none }),
        ("p", "font-style: oblique", Style { italic: true, ..none }),
        ("p", "text-decoration-line: underline", Style { underline: true, ..none }),
        ("p", "text-decoration: line-through", Style { strike: true, ..none }),
        ("p", "background-color: teal", Style { background: Some(Color::Named(6)), ..none }),
        ("p", "background: teal; background: what", Style { background: Some(Color::Named(6)), ..none }),
    ] {
        assert_eq!(of(tag, style), wanted, "{tag} {style}");
    }
}

#[test]
fn colors_have_their_names_and_their_digits() {
    let color = |name: &str| Style::default().of(&node("p", &format!("color: {name}"))).color;
    let names = [
        "black", "maroon", "green", "olive", "navy", "purple", "teal", "silver", "gray", "red", "lime", "yellow", "blue",
        "magenta", "cyan", "white",
    ];
    for (number, name) in (0..).zip(names) {
        assert_eq!(color(name), Some(Color::Named(number)), "{name}");
    }
    for (name, number) in [("darkred", 1), ("grey", 8), ("fuchsia", 13), ("aqua", 14)] {
        assert_eq!(color(name), Some(Color::Named(number)), "{name}");
    }
    assert_eq!(color("#0180fE"), Some(Color::Rgb(1, 128, 254)));
    for odd in ["#12", "#12345", "#12g", "123456", ""] {
        assert_eq!(color(odd), None, "{odd}");
    }
}

#[test]
fn a_box_takes_one_to_four_lengths() {
    let of = |style: &str| Box::of(&node("div", style));
    assert_eq!(of("padding: 16px").padding, [1, 2, 1, 2]);
    assert_eq!(of("padding: 16px 8px 32px").padding, [1, 1, 2, 1]);
    assert_eq!(of("padding: 16px 8px 32px 24px").padding, [1, 1, 2, 3]);
    assert_eq!(of("padding: 1rem; padding: 1px 2px 3px 4px 5px").padding, [1, 2, 1, 2]);
    assert_eq!(of("margin: 1rem 0 2rem").margin, [Some(1), Some(2)]);
    assert_eq!(of("gap: 1em").gap, (1, 2));
    // Lengths are rounded, and a number needs a unit unless it is 0.
    assert_eq!(of("padding: 7px 12px").padding, [0, 2, 0, 2]);
    assert_eq!(of("width: 5ch; width: 7").width, Some(5));
    assert_eq!(of("width: 5ch; width: 0").width, Some(5));
    assert_eq!(of("width: 5ch; width: 50%").width, Some(5));
    assert_eq!(of("width: 201ch").width, Some(200));
}

#[test]
fn a_box_reads_its_display_flex_and_border() {
    let of = |style: &str| Box::of(&node("div", style));
    for (name, wanted) in [
        ("none", Display::None),
        ("inline", Display::Inline),
        ("inline-block", Display::Inline),
        ("block", Display::Block),
        ("block; display: grid", Display::Block),
    ] {
        assert_eq!(of(&format!("display: {name}")).display, Some(wanted), "{name}");
    }
    assert!(of("flex-direction: column-reverse").column && !of("flex-direction: row").column);
    for (value, grows) in [("auto", true), ("2 1 0", true), ("0 1 auto", false), ("none", false)] {
        assert_eq!(of(&format!("flex: {value}")).grow, grows, "{value}");
    }
    assert!(of("flex-grow: 0.5").grow);
    for (value, drawn) in [("0", false), ("0px solid", false), ("solid none", false), ("", false), ("2px dashed red", true)] {
        assert_eq!(of(&format!("border: {value}")).border, drawn, "{value}");
    }
}
