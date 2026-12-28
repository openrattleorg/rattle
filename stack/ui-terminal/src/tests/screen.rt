use crate::paint::Colors;
use crate::screen::colors;

#[test]
fn the_environment_says_which_colors_there_are() {
    let with = |set: &[(&str, &str)]| {
        colors(&|name| set.iter().find(|(key, _)| *key == name).map(|(_, value)| value.to_string()))
    };
    assert_eq!(with(&[("TERM", "xterm-256color")]), Colors::Table);
    assert_eq!(with(&[("COLORTERM", "truecolor")]), Colors::Full);
    assert_eq!(with(&[("COLORTERM", "truecolor"), ("NO_COLOR", "1")]), Colors::None);
    assert_eq!(with(&[("COLORTERM", "24bit"), ("NO_COLOR", "")]), Colors::Full);
    assert_eq!(with(&[("TERM", "dumb")]), Colors::None);
}
