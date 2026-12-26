use super::{at, attr, with_role};
use crate::otp_field::{Characters, OtpField, MAX_LENGTH};
use ui::a11y::{focus_order, tree, Role};

#[test]
fn typing_signals_only_the_transition_to_a_complete_code() {
    let mut field = OtpField::new("code", 6, Characters::Digits);
    for digit in ["0", "1", "2", "3", "4"] {
        let end = field.text().len();
        assert!(!field.replace(end..end, digit));
    }
    assert!(field.replace(5..5, "5"));
    assert_eq!(field.text(), "012345");
    assert!(!field.replace(6..6, "6"), "typing after a full code does nothing");
    assert_eq!(field.text(), "012345");
    assert!(!field.type_text("012345"));
    assert!(!field.replace(2..3, "8"), "replacing a digit leaves the code complete");
    assert_eq!(field.text(), "018345");
    assert!(!field.replace(5..6, ""), "Backspace opens a slot again");
    assert!(field.replace(5..5, "9"));
    assert_eq!(field.text(), "018349");
}

#[test]
fn paste_fills_available_slots_and_preserves_the_unselected_suffix() {
    let mut field = OtpField::new("code", 6, Characters::Digits);
    assert!(field.type_text("12 3-45\u{a0}678"));
    assert_eq!(field.text(), "123456");
    assert!(!field.type_text("1256"));
    assert!(field.replace(2..2, "3-4 77"));
    assert_eq!(field.text(), "123456");
    assert!(!field.replace(2..4, "9 8 7"));
    assert_eq!(field.text(), "129856");
    assert!(!field.replace(0..6, " - "));
    assert_eq!(field.text(), "129856", "a paste with no allowed characters changes nothing");
}

#[test]
fn the_app_chooses_the_alphabet_and_the_field_bounds_its_length() {
    let mut digits = OtpField::new("code", 3, Characters::Digits);
    assert!(!digits.type_text("A١２٣4"));
    assert_eq!(digits.text(), "4", "digit shape does not change the ASCII alphabet");
    let mut letters = OtpField::new("code", 3, Characters::Alphanumeric);
    assert!(letters.type_text("A- é-b１2"));
    assert_eq!(letters.text(), "Ab2");
    let mut long = OtpField::new("code", usize::MAX, Characters::Digits);
    assert!(long.replace(usize::MAX..usize::MAX, &"7".repeat(MAX_LENGTH + 1)));
    assert_eq!(long.text().len(), MAX_LENGTH);
    let mut short = OtpField::new("code", 0, Characters::Digits);
    assert!(short.type_text("96"));
    assert_eq!(short.text(), "9");
}

#[test]
fn only_the_real_named_text_box_is_in_the_accessibility_tree() {
    let mut field = OtpField::new("code", 6, Characters::Digits);
    assert!(!field.type_text("12"));
    let shown = field.view("Code de connexion").unwrap();
    let inputs = with_role(&shown, Role::TextBox);
    assert_eq!(inputs.len(), 1);
    let input = &inputs[0];
    assert_eq!(input.name, "Code de connexion");
    assert_eq!(attr(&shown, &input.path, "autocomplete").as_deref(), Some("one-time-code"));
    assert_eq!(attr(&shown, &input.path, "inputmode").as_deref(), Some("numeric"));
    assert_eq!(attr(&shown, &input.path, "value").as_deref(), Some("12"));
    assert_eq!(attr(&shown, &input.path, "maxlength"), None);
    // After a refused character the renderer puts the field's own text back.
    assert_eq!(attr(&shown, &input.path, "data-ui-field").as_deref(), Some(""));
    assert_eq!(focus_order(&shown), [input.path.clone()]);
    let boxes = vec![2];
    assert!(tree(&shown).children.iter().all(|child| !child.path.starts_with(&boxes)));
    assert_eq!(attr(&shown, &boxes, "aria-hidden").as_deref(), Some("true"));
    assert_eq!(at(&shown, &boxes).children().len(), 6);
    assert_eq!(attr(&shown, &vec![2, 0], "data-state").as_deref(), Some("filled"));
    assert_eq!(attr(&shown, &vec![2, 2], "data-state").as_deref(), Some("empty"));

    let shown = OtpField::new("code", 6, Characters::Alphanumeric).view("Code").unwrap();
    let inputs = with_role(&shown, Role::TextBox);
    assert_eq!(attr(&shown, &inputs[0].path, "inputmode"), None);
}
