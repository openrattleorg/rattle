use super::{nodes, role_attr, with_role};
use crate::search_field::SearchField;
use crate::Key;
use crate::{Reply, Target};
use ui::a11y::{focus_order, Role};

fn view(field: &SearchField) -> ui::element::Element {
    field.view("Search", "Clear").unwrap()
}

#[test]
fn escape_clears_text_and_is_left_to_the_page_when_empty() {
    let mut field = SearchField::new("search");
    assert!(!field.key(Key::Escape), "empty: Escape is the page's");
    field.type_text("rust");
    assert!(field.key(Key::Escape), "non-empty: Escape clears");
    assert_eq!(field.text(), "");
    assert!(!field.key(Key::Escape), "cleared: Escape is the page's again");
}

#[test]
fn typing_keeps_the_text_and_clear_resets_it() {
    let mut field = SearchField::new("search");
    field.type_text("hello");
    assert_eq!(field.text(), "hello");
    assert_eq!(field.clear(), Reply::focus(Target::Trigger));
    assert_eq!(field.text(), "");
}

#[test]
fn the_clear_button_is_only_there_with_text() {
    let mut field = SearchField::new("search");
    let empty = view(&field);
    assert!(with_role(&empty, Role::Button).is_empty(), "no clear button when empty");
    assert_eq!(focus_order(&empty).len(), 1, "empty: only the search box is a Tab stop");
    field.type_text("rust");
    let shown = view(&field);
    let buttons: Vec<_> = with_role(&shown, Role::Button).into_iter().map(|b| b.name).collect();
    assert_eq!(buttons, vec!["Clear".to_string()]);
    let search = with_role(&shown, Role::SearchBox);
    assert_eq!(search.len(), 1);
    assert_eq!(search[0].name, "Search");
    let stops = focus_order(&shown);
    let names: Vec<String> = nodes(&shown)
        .into_iter()
        .filter(|node| stops.contains(&node.path))
        .map(|node| node.name)
        .collect();
    assert_eq!(names, vec!["Search".to_string(), "Clear".to_string()], "search box and clear button are Tab stops");
    let aria = role_attr(&shown, Role::Button, "aria-controls");
    assert_eq!(aria.as_deref(), Some("search"));
}

#[test]
fn disabled_does_nothing() {
    let mut field = SearchField::new("search").disabled(true);
    field.type_text("rust");
    assert_eq!(field.text(), "", "disabled: typing is ignored");
    assert!(!field.key(Key::Escape));
    let shown = view(&field);
    assert!(with_role(&shown, Role::SearchBox)[0].states.disabled);
}
