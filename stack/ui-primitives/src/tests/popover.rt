use super::{role_attr, with_role};
use crate::popover::Popover;
use crate::{Key, Target};
use ui::a11y::Role;

#[test]
fn escape_and_a_click_outside_close_it() {
    let mut popover = Popover::new("share");
    popover.toggle();
    assert!(popover.is_open());
    assert_eq!(popover.key(Key::Escape).focus, Some(Target::Trigger), "focus back to the button");
    assert!(!popover.is_open());
    assert_eq!(popover.key(Key::Escape).focus, None, "closed: nothing to do");
    popover.toggle();
    popover.click_outside();
    assert!(!popover.is_open());
}

#[test]
fn the_button_says_whether_the_panel_is_open() {
    let mut popover = Popover::new("share");
    let button = popover.trigger("Share").unwrap();
    assert_eq!(role_attr(&button, Role::Button, "aria-expanded").as_deref(), Some("false"));
    assert!(with_role(&popover.panel(vec![]).unwrap(), Role::Dialog).is_empty(), "closed: hidden");
    popover.toggle();
    let button = popover.trigger("Share").unwrap();
    assert_eq!(role_attr(&button, Role::Button, "aria-expanded").as_deref(), Some("true"));
    assert_eq!(role_attr(&button, Role::Button, "aria-controls").as_deref(), Some("share"));
    let panel = popover.panel(vec![]).unwrap();
    assert_eq!(role_attr(&panel, Role::Dialog, "id").as_deref(), Some("share"));
}
