use super::{attr, with_role};
use crate::password_field::{Autocomplete, PasswordField};
use crate::Key;
use ui::a11y::{focus_order, Role};

fn view(field: &PasswordField) -> ui::element::Element {
    field.view("Password", "Show password").unwrap()
}

#[test]
fn typing_keeps_the_text() {
    let mut field = PasswordField::new("password", Autocomplete::Current);
    field.type_text("secret");
    assert_eq!(field.text(), "secret");
    assert!(!field.is_shown());
    field.toggle();
    assert!(field.is_shown());
    assert_eq!(field.text(), "secret", "showing keeps what was typed");
    field.toggle();
    assert!(!field.is_shown());
    assert_eq!(field.text(), "secret");
}

#[test]
fn show_button_carries_aria_pressed_and_a_label() {
    let mut field = PasswordField::new("password", Autocomplete::Current);
    field.type_text("secret");
    let hidden = view(&field);
    let buttons = with_role(&hidden, Role::Button);
    assert_eq!(buttons.len(), 1);
    assert_eq!(buttons[0].name, "Show password");
    assert_eq!(attr(&hidden, &buttons[0].path, "aria-pressed").as_deref(), Some("false"));
    field.toggle();
    let shown = view(&field);
    let buttons = with_role(&shown, Role::Button);
    assert_eq!(attr(&shown, &buttons[0].path, "aria-pressed").as_deref(), Some("true"));
    let inputs = with_role(&shown, Role::TextBox);
    assert_eq!(attr(&shown, &inputs[0].path, "type").as_deref(), Some("text"));
    let hidden = PasswordField::new("password", Autocomplete::Current)
        .view("Password", "Show password")
        .unwrap();
    let inputs = with_role(&hidden, Role::TextBox);
    assert_eq!(attr(&hidden, &inputs[0].path, "type").as_deref(), Some("password"));
}

#[test]
fn showing_keeps_the_caret_and_what_was_typed() {
    let mut field = PasswordField::new("password", Autocomplete::Current);
    field.type_text("secret");
    field.show();
    assert_eq!(field.text(), "secret");
    assert!(field.is_shown());
    let shown = view(&field);
    let inputs = with_role(&shown, Role::TextBox);
    assert_eq!(attr(&shown, &inputs[0].path, "value").as_deref(), Some("secret"));
}

#[test]
fn submitting_hides_it_again() {
    let mut field = PasswordField::new("password", Autocomplete::Current);
    field.type_text("secret");
    field.show();
    assert!(field.is_shown());
    assert!(!field.key(Key::Enter), "Enter is left to the form");
    assert!(!field.is_shown(), "submitting hides it");
    field.show();
    field.submit();
    assert!(!field.is_shown());
}

#[test]
fn the_debug_form_leaves_out_the_text() {
    let mut field = PasswordField::new("password", Autocomplete::Current);
    let empty = format!("{field:?}");
    field.type_text("correct horse");
    assert_eq!(format!("{field:?}"), empty, "nor does it tell whether there is a text");
    field.show();
    for printed in [format!("{field:?}"), format!("{field:#?}"), format!("{:?}", Some(&field))] {
        assert!(printed.contains("[redacted]") && !printed.contains("correct horse"), "{printed}");
        assert!(printed.contains("shown: true"), "{printed}");
    }
}

#[test]
fn autocomplete_is_current_or_new_as_the_caller_says() {
    let current = PasswordField::new("password", Autocomplete::Current)
        .view("Password", "Show")
        .unwrap();
    let inputs = with_role(&current, Role::TextBox);
    assert_eq!(attr(&current, &inputs[0].path, "autocomplete").as_deref(), Some("current-password"));
    let new = PasswordField::new("password", Autocomplete::New).view("Password", "Show").unwrap();
    let inputs = with_role(&new, Role::TextBox);
    assert_eq!(attr(&new, &inputs[0].path, "autocomplete").as_deref(), Some("new-password"));
}

#[test]
fn disabled_does_nothing() {
    let mut field = PasswordField::new("password", Autocomplete::Current).disabled(true);
    field.type_text("rust");
    assert_eq!(field.text(), "");
    assert!(!field.toggle());
    assert!(!field.is_shown());
    let shown = view(&field);
    assert!(with_role(&shown, Role::TextBox)[0].states.disabled);
    assert!(with_role(&shown, Role::Button)[0].states.disabled);
}

#[test]
fn the_tree_has_one_text_box_and_one_button() {
    let field = PasswordField::new("password", Autocomplete::Current);
    let shown = view(&field);
    assert_eq!(with_role(&shown, Role::TextBox).len(), 1);
    let buttons = with_role(&shown, Role::Button);
    assert_eq!(buttons.len(), 1);
    let order = focus_order(&shown);
    assert_eq!(order.len(), 2, "text box and show button are Tab stops");
    assert_eq!(order[0], with_role(&shown, Role::TextBox)[0].path);
    assert_eq!(order[1], buttons[0].path);
}
