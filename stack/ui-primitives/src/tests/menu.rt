use super::{attr, role_attr, with_role};
use crate::menu::Menu;
use crate::{Key, Reply, Target};
use ui::a11y::Role;

fn menu() -> Menu {
    Menu::new("file", &[("New", false), ("Open", false), ("Print", true), ("Quit", false)])
}

#[test]
fn arrows_open_move_round_and_skip_disabled_items() {
    let mut menu = menu();
    assert_eq!(menu.key(Key::Down), Reply { focus: Some(Target::Item(0)), chose: None }, "Down opens on the first");
    assert!(menu.is_open());
    assert_eq!(menu.key(Key::Down).focus, Some(Target::Item(1)));
    assert_eq!(menu.key(Key::Down).focus, Some(Target::Item(3)), "Print is disabled");
    assert_eq!(menu.key(Key::Down).focus, Some(Target::Item(0)), "round to the first");
    assert_eq!(menu.key(Key::Up).focus, Some(Target::Item(3)), "round to the last");
    assert_eq!(menu.key(Key::Home).focus, Some(Target::Item(0)));
    assert_eq!(menu.key(Key::End).focus, Some(Target::Item(3)));
    assert_eq!(menu.key(Key::Char('o')).focus, Some(Target::Item(1)), "typeahead");
    assert_eq!(menu.key(Key::Char('p')), Reply::default(), "a disabled match is skipped");
    let mut closed = self::menu();
    assert_eq!(closed.key(Key::Up).focus, Some(Target::Item(3)), "Up opens on the last");
}

#[test]
fn choosing_or_escape_closes_and_returns_focus_to_the_button() {
    let mut menu = menu();
    menu.key(Key::Enter);
    menu.key(Key::Down);
    assert_eq!(menu.key(Key::Enter), Reply { focus: Some(Target::Trigger), chose: Some(1) });
    assert!(!menu.is_open());
    menu.toggle();
    assert_eq!(menu.key(Key::Escape), Reply { focus: Some(Target::Trigger), chose: None });
    assert!(!menu.is_open());
    menu.key(Key::Space);
    assert_eq!(menu.key(Key::Tab), Reply::default(), "Tab closes and lets focus go on");
    assert!(!menu.is_open());
    menu.toggle();
    assert_eq!(menu.click(2), Reply::default(), "a disabled item is not chosen");
    assert!(menu.is_open());
    assert_eq!(menu.toggle().focus, Some(Target::Trigger));
}

#[test]
fn the_tree_has_a_button_a_menu_and_its_items() {
    let mut menu = menu();
    let closed = menu.view("File").unwrap();
    assert_eq!(role_attr(&closed, Role::Button, "aria-expanded").as_deref(), Some("false"));
    assert_eq!(role_attr(&closed, Role::Button, "aria-haspopup").as_deref(), Some("menu"));
    assert!(with_role(&closed, Role::Menu).is_empty(), "closed, the menu is hidden");
    menu.key(Key::Down);
    menu.key(Key::Down);
    let open = menu.view("File").unwrap();
    assert_eq!(role_attr(&open, Role::Button, "aria-expanded").as_deref(), Some("true"));
    assert_eq!(with_role(&open, Role::Menu).len(), 1);
    let items = with_role(&open, Role::MenuItem);
    let names: Vec<&str> = items.iter().map(|item| item.name.as_str()).collect();
    assert_eq!(names, ["New", "Open", "Print", "Quit"]);
    assert!(items[2].states.disabled);
    let tabindex: Vec<_> = items.iter().map(|item| attr(&open, &item.path, "tabindex")).collect();
    assert_eq!(tabindex, [Some("-1".into()), Some("0".into()), Some("-1".into()), Some("-1".into())], "only the active item");
}

#[test]
fn a_menu_with_no_enabled_item_still_closes_with_escape_tab_and_the_button() {
    let mut menu = Menu::new("edit", &[("Cut", true), ("Copy", true)]);
    assert_eq!(menu.toggle(), Reply::default(), "focus stays on the button");
    assert!(menu.is_open(), "it opens, so its disabled items are announced");
    let open = menu.view("Edit").unwrap();
    assert_eq!(role_attr(&open, Role::Button, "aria-expanded").as_deref(), Some("true"));
    assert_eq!(with_role(&open, Role::MenuItem).len(), 2);
    assert_eq!(menu.key(Key::Down), Reply::default(), "nothing to move to");
    assert_eq!(menu.key(Key::Char('c')), Reply::default());
    assert!(menu.is_open());
    assert_eq!(menu.key(Key::Escape), Reply { focus: Some(Target::Trigger), chose: None });
    assert!(!menu.is_open(), "Escape closes it");
    menu.key(Key::Down);
    menu.key(Key::Tab);
    assert!(!menu.is_open(), "Tab closes it");
    menu.key(Key::Enter);
    assert_eq!(menu.key(Key::Enter), Reply::focus(Target::Trigger), "the button has focus, so pressing it again closes");
    assert!(!menu.is_open());
}
