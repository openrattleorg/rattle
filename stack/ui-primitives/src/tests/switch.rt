use super::with_role;
use crate::switch::Switch;
use crate::Key;
use ui::a11y::{Checked, Role};

#[test]
fn space_and_enter_flip_it_unless_disabled() {
    let mut switch = Switch::new(false);
    assert!(switch.key(Key::Space));
    assert!(switch.is_on());
    assert!(switch.key(Key::Enter));
    assert!(!switch.is_on());
    assert!(!switch.key(Key::Right), "other keys do nothing");
    let mut off = Switch::new(true).disabled(true);
    assert!(!off.key(Key::Space));
    assert!(!off.toggle());
    assert!(off.is_on());
}

#[test]
fn the_tree_has_a_named_switch_that_is_on_or_off() {
    let mut switch = Switch::new(false);
    let found = with_role(&switch.view("Wi-Fi").unwrap(), Role::Switch);
    assert_eq!((found[0].name.as_str(), found[0].states.checked), ("Wi-Fi", Some(Checked::False)));
    switch.toggle();
    let found = with_role(&switch.view("Wi-Fi").unwrap(), Role::Switch);
    assert_eq!(found[0].states.checked, Some(Checked::True));
    let off = with_role(&Switch::new(false).disabled(true).view("Wi-Fi").unwrap(), Role::Switch);
    assert!(off[0].states.disabled);
}
