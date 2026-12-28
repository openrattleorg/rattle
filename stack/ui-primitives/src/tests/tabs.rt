use super::{attr, node, text, with_role};
use crate::tabs::Tabs;
use crate::{Key, Target};
use ui::a11y::Role;

fn tabs() -> Tabs {
    Tabs::new("settings", &[("General", false), ("Advanced", true), ("About", false)])
}

fn panels() -> Vec<ui::element::Element> {
    ["general", "advanced", "about"].iter().map(|body| node("p", &[], vec![text(body)])).collect()
}

#[test]
fn arrows_select_the_next_enabled_tab_and_go_round() {
    let mut tabs = tabs();
    assert_eq!(tabs.selected(), 0);
    let reply = tabs.key(Key::Right);
    assert_eq!((reply.focus, reply.chose), (Some(Target::Item(2)), Some(2)), "Advanced is disabled");
    assert_eq!(tabs.key(Key::Right).chose, Some(0), "round to the first");
    assert_eq!(tabs.key(Key::Left).chose, Some(2), "round to the last");
    assert_eq!(tabs.key(Key::Home).chose, Some(0));
    assert_eq!(tabs.key(Key::End).chose, Some(2));
    assert_eq!(tabs.key(Key::Down).chose, None, "Up and Down are not the tab list's");
    assert_eq!(tabs.select(1).chose, None, "a disabled tab cannot be clicked");
    assert_eq!(tabs.selected(), 2);
}

#[test]
fn only_the_selected_tab_and_its_panel_are_reached() {
    let mut tabs = tabs();
    tabs.key(Key::End);
    let view = tabs.view("Settings", panels()).unwrap();
    let list = with_role(&view, Role::TabList);
    assert_eq!(list[0].name, "Settings");
    let found = with_role(&view, Role::Tab);
    let selected: Vec<_> = found.iter().map(|tab| tab.states.selected).collect();
    assert_eq!(selected, [Some(false), Some(false), Some(true)]);
    assert!(found[1].states.disabled);
    let shown = with_role(&view, Role::TabPanel);
    assert_eq!(shown.len(), 1, "other panels are hidden");
    assert_eq!(shown[0].name, "About", "a panel is named by its tab");
    assert_eq!(attr(&view, &found[2].path, "aria-controls"), attr(&view, &shown[0].path, "id"));
    let stops = ui::a11y::focus_order(&view);
    assert_eq!(stops, vec![found[2].path.clone(), shown[0].path.clone()], "Tab: the selected tab, then its panel");
}

#[test]
fn no_disabled_tab_or_its_panel_is_selected_when_none_is_enabled() {
    let tabs = Tabs::new("settings", &[("General", true)]);
    let view = tabs.view("Settings", vec![node("p", &[], vec![text("general")])]).unwrap();
    let found = with_role(&view, Role::Tab);
    assert_eq!(found.len(), 1);
    assert!(found[0].states.disabled);
    assert_eq!(found[0].states.selected, Some(false));
    assert!(with_role(&view, Role::TabPanel).is_empty());
    assert!(ui::a11y::focus_order(&view).is_empty());
}
