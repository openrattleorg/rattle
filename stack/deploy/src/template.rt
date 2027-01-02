//! Values put into the long templates, those of `aws_setup` and
//! `google_setup`.
//!
//! Owns: `filled`. The values passed the checks of `App`, so none can leave
//! its quotes.

/// `template` with each mark, such as `@NAME@`, replaced by its value. It goes
/// piece by piece, so that a value is never searched for another mark: an image
/// may hold an `@`.
pub fn filled(template: &str, values: &[(&str, &str)]) -> String {
    let mut text = String::new();
    let mut rest = template;
    while let Some((at, mark, value)) = values.iter().filter_map(|(mark, value)| Some((rest.find(mark)?, mark, value))).min() {
        text.push_str(&rest[..at]);
        text.push_str(value);
        rest = &rest[at + mark.len()..];
    }
    text.push_str(rest);
    text
}
