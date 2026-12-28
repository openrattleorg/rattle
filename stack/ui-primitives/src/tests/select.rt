use super::{attr, role_attr, with_role};
use crate::select::Select;
use crate::{Key, Reply, Target};
use ui::a11y::Role;

fn select() -> Select {
    Select::new("size", &[("Small", false), ("Medium", true), ("Large", false), ("Huge", false)])
}

#[test]
fn opening_moving_and_choosing_with_keys() {
    let mut select = select();
    select.key(Key::Down);
    assert!(select.is_open(), "Down opens");
    select.key(Key::Down);
    assert_eq!(select.key(Key::Enter), Reply { focus: Some(Target::Trigger), chose: Some(2) }, "Medium is skipped");
    assert!(!select.is_open());
    select.key(Key::Space);
    select.key(Key::End);
    select.key(Key::Down);
    assert_eq!(select.key(Key::Enter).chose, Some(3), "no wrap past the last");
    select.key(Key::Up);
    select.key(Key::Home);
    select.key(Key::Up);
    assert_eq!(select.key(Key::Escape).chose, None, "Escape cancels");
    assert_eq!(select.chosen(), Some(3), "and keeps the choice");
    select.key(Key::Char('l'));
    assert!(select.is_open(), "a letter opens on its match");
    assert_eq!(select.key(Key::Tab), Reply { focus: None, chose: Some(2) }, "Tab chooses and moves on");
    assert_eq!(select.click(1), Reply::default(), "disabled");
    assert_eq!(select.chosen(), Some(2));
}

#[test]
fn reopening_starts_on_the_chosen_option() {
    let mut select = select();
    select.click(3);
    select.key(Key::Up);
    select.key(Key::Up);
    assert_eq!(select.key(Key::Enter).chose, Some(2), "opened on Huge, Up to Large");
}

#[test]
fn the_tree_has_a_named_combobox_and_its_options() {
    let mut select = select();
    let closed = select.view("Size", "Pick one").unwrap();
    let combo = with_role(&closed, Role::ComboBox);
    assert_eq!(combo[0].name, "Size");
    assert_eq!(combo[0].states.expanded, Some(false));
    assert!(with_role(&closed, Role::ListBox).is_empty(), "closed, the list is hidden");
    assert_eq!(role_attr(&closed, Role::ComboBox, "aria-activedescendant"), None);
    select.click(2);
    select.key(Key::Down);
    select.key(Key::Down);
    let open = select.view("Size", "Pick one").unwrap();
    assert_eq!(with_role(&open, Role::ComboBox)[0].states.expanded, Some(true));
    let options = with_role(&open, Role::Option);
    let selected: Vec<_> = options.iter().map(|option| option.states.selected).collect();
    assert_eq!(selected, [Some(false), Some(false), Some(true), Some(false)]);
    assert!(options[1].states.disabled);
    assert_eq!(
        role_attr(&open, Role::ComboBox, "aria-activedescendant"),
        attr(&open, &options[3].path, "id"),
        "the active option is announced"
    );
    assert_eq!(ui::a11y::focus_order(&open).len(), 1, "focus stays on the box");
}
