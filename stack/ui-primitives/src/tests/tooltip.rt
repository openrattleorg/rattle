use super::{node, role_attr, with_role};
use crate::tooltip::Tooltip;
use crate::Key;
use ui::a11y::Role;

#[test]
fn focus_or_hover_shows_it_and_escape_hides_it() {
    let mut tooltip = Tooltip::new("tip");
    tooltip.hover(true);
    assert!(tooltip.is_shown());
    tooltip.hover(false);
    assert!(!tooltip.is_shown());
    tooltip.focus(true);
    assert!(tooltip.is_shown());
    tooltip.key(Key::Escape);
    assert!(!tooltip.is_shown(), "Escape dismisses it while focus stays");
}

#[test]
fn a_shown_tip_describes_its_trigger() {
    let mut tooltip = Tooltip::new("tip");
    let page = |tooltip: &Tooltip| node("div", &[], vec![tooltip.trigger("Save").unwrap(), tooltip.tip("Ctrl+S").unwrap()]);
    let hidden = page(&tooltip);
    assert!(with_role(&hidden, Role::Tooltip).is_empty());
    assert_eq!(role_attr(&hidden, Role::Button, "aria-describedby"), None);
    tooltip.focus(true);
    let shown = page(&tooltip);
    assert_eq!(with_role(&shown, Role::Tooltip)[0].name, "Ctrl+S");
    assert_eq!(role_attr(&shown, Role::Button, "aria-describedby").as_deref(), Some("tip"));
}
