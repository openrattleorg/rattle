use super::{el, t};
use crate::fields::{Draft, Edit, Edited, Held, checked, options, value};
use ui::element::{Element, Node};

fn node(element: Element) -> Node {
    let Element::Node(node) = element else { panic!("a text") };
    node
}

#[test]
fn a_draft_holds_until_the_app_gives_another_value() {
    let old = node(el("input", &[("value", "a")], vec![]));
    let draft = Draft::new(&old, Held::Value("ab".into()));
    assert_eq!(value(&old, Some(&draft)), "ab");
    assert!(!draft.stale(&node(el("input", &[("value", "a"), ("class", "x")], vec![]))));
    assert!(draft.stale(&node(el("input", &[("value", "")], vec![]))));
    let check = node(el("input", &[("type", "checkbox"), ("checked", "")], vec![]));
    let draft = Draft::new(&check, Held::Checked(false));
    assert!(checked(&check, None) && !checked(&check, Some(&draft)));
    assert!(draft.stale(&node(el("input", &[("type", "checkbox")], vec![]))));
}

#[test]
fn a_select_holds_its_selected_option_or_the_first_enabled_one() {
    let option = |attrs: &[(&str, &str)], text: &str| el("option", attrs, vec![t(text)]);
    let first = option(&[("disabled", "")], "Pick");
    let group = el("optgroup", &[("disabled", "")], vec![option(&[("value", "x")], "In a group")]);
    let pick = node(el("select", &[], vec![first.clone(), group.clone(), option(&[], " Two  words ")]));
    assert_eq!(value(&pick, None), "Two words");
    assert_eq!(options(&pick).iter().map(|option| option.disabled).collect::<Vec<_>>(), [true, true, false]);
    let picked = node(el("select", &[], vec![first, option(&[("value", "b"), ("selected", "")], "B")]));
    assert_eq!(value(&picked, None), "b");
}

#[test]
fn keys_move_and_delete_whole_characters() {
    let mut edit = Edit::new("ae\u{301}\u{1f44d}\u{1f3fd}".into(), 99);
    assert_eq!(edit.key("Backspace", false, false), Edited::Changed);
    assert_eq!(edit.value, "ae\u{301}");
    assert_eq!(edit.key("ArrowLeft", false, false), Edited::Moved);
    assert_eq!(edit.caret, 1);
    assert_eq!(edit.key("Delete", false, false), Edited::Changed);
    assert_eq!((edit.value.as_str(), edit.caret), ("a", 1));
    assert_eq!(edit.key("Delete", false, false), Edited::Moved);
    assert_eq!(edit.key("Backspace", false, true), Edited::Moved);
    assert_eq!(edit.value, "a");
    assert_eq!(edit.key("F5", false, false), Edited::No);
    // A caret inside a character is moved before it.
    assert_eq!(Edit::new("\u{4e16}".into(), 2).caret, 0);
}

#[test]
fn up_and_down_keep_the_column_in_a_text_area() {
    let mut edit = Edit::new("one\n\nthree".into(), 9);
    edit.key("ArrowUp", true, false);
    assert_eq!(edit.caret, 4);
    edit.key("ArrowUp", true, false);
    assert_eq!(edit.caret, 0);
    assert_eq!(edit.key("ArrowUp", true, false), Edited::No);
    edit.key("End", true, false);
    assert_eq!(edit.caret, 3);
    edit.key("ArrowDown", true, false);
    edit.key("ArrowDown", true, false);
    assert_eq!(edit.caret, 5);
    assert_eq!(edit.key("ArrowDown", false, false), Edited::No);
}

#[test]
fn inserted_text_keeps_to_the_limit_and_drops_controls() {
    let mut edit = Edit::new("ab".into(), 1);
    assert_eq!(edit.insert("x\n\x1b[2Jy", false, None), Edited::Changed);
    assert_eq!((edit.value.as_str(), edit.caret), ("ax[2Jyb", 6));
    let mut lines = Edit::new(String::new(), 0);
    lines.insert("a\n\tb\u{202e}", true, None);
    assert_eq!(lines.value, "a\n\tb");
    // As in a browser, the limit counts UTF-16 units.
    let mut short = Edit::new("abc".into(), 3);
    assert_eq!(short.insert("\u{1f600}\u{1f600}", false, Some(5)), Edited::Changed);
    assert_eq!(short.value, "abc\u{1f600}");
    assert_eq!(short.insert("d", false, Some(5)), Edited::Moved);
}
