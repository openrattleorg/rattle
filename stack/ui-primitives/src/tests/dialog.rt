use super::{nodes, node, text, with_role, attr};
use crate::dialog::Dialog;
use crate::Key;
use ui::a11y::Role;
use ui::element::Element;

fn body() -> Vec<Element> {
    vec![
        node("input", &[("aria-label", "Name")], vec![]),
        node("button", &[], vec![text("Save")]),
        node("button", &[], vec![text("Close")]),
    ]
}

/// A page: the button that opens the dialog at [0], the dialog at [1].
fn page(dialog: &Dialog) -> Element {
    node("div", &[], vec![node("button", &[], vec![text("Edit")]), dialog.view("Edit name", body()).unwrap()])
}

#[test]
fn focus_is_trapped_inside_and_returned_on_close() {
    let mut dialog = Dialog::new("edit");
    let at = vec![1];
    let opener = vec![0];
    dialog.open(&page(&dialog), &at, opener.clone());
    let open = page(&dialog);
    // Reopened against the page as rendered open: the first stop inside.
    let mut fresh = Dialog::new("edit");
    let first = fresh.open(&open, &at, opener.clone());
    assert_eq!(first, vec![1, 1], "the name field after the title");
    let mut focus = first;
    let mut visited = Vec::new();
    for _ in 0..4 {
        focus = fresh.key(&open, &at, Some(&focus), Key::Tab).unwrap();
        visited.push(focus.clone());
    }
    assert_eq!(visited, vec![vec![1, 2], vec![1, 3], vec![1, 1], vec![1, 2]], "Tab goes round inside");
    let back = fresh.key(&open, &at, Some(&vec![1, 1]), Key::BackTab).unwrap();
    assert_eq!(back, vec![1, 3], "Shift+Tab from the first stop goes to the last");
    let from_outside = fresh.key(&open, &at, Some(&opener), Key::Tab).unwrap();
    assert!(from_outside.starts_with(&at), "focus outside is pulled in: {from_outside:?}");
    let returned = fresh.key(&open, &at, Some(&vec![1, 2]), Key::Escape);
    assert_eq!(returned, Some(opener), "Escape gives focus back to the opener");
    assert!(!fresh.is_open());
    assert_eq!(fresh.key(&open, &at, Some(&vec![1, 2]), Key::Tab), None, "closed, it traps nothing");
    let closed = page(&fresh);
    assert!(with_role(&closed, Role::Dialog).is_empty(), "closed, it is out of the tree");
    assert_eq!(ui::a11y::focus_order(&closed), vec![vec![0]], "closed, Tab reaches only the opener");
}

#[test]
fn an_open_dialog_is_a_named_modal_in_the_tree() {
    let mut dialog = Dialog::new("edit");
    dialog.open(&page(&dialog), &vec![1], vec![0]);
    let open = page(&dialog);
    let found = with_role(&open, Role::Dialog);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "Edit name", "named by its title");
    assert_eq!(attr(&open, &found[0].path, "aria-modal").as_deref(), Some("true"));
    assert!(nodes(&open).iter().any(|node| node.role == Role::Heading(2) && node.name == "Edit name"));
    assert_eq!(dialog.close(), Some(vec![0]));
    assert_eq!(dialog.close(), None, "the opener is given back once");
}

#[test]
fn a_dialog_with_nothing_to_focus_keeps_focus_on_itself() {
    let mut dialog = Dialog::new("note");
    let view = |dialog: &Dialog| node("div", &[], vec![dialog.view("Saved", vec![text("Done.")]).unwrap()]);
    let first = dialog.open(&view(&dialog), &vec![0], vec![]);
    assert_eq!(first, vec![0], "no stop inside: the dialog itself");
    assert_eq!(dialog.key(&view(&dialog), &vec![0], Some(&vec![0]), Key::Tab), Some(vec![0]));
}
