use crate::width::{char_width, cluster_width, clusters, drives_terminal};

#[test]
fn marks_take_no_cell_and_wide_characters_two() {
    for (c, width) in [('a', 1), ('\u{e9}', 1), ('\u{301}', 0), ('\u{200d}', 0), ('\u{4e16}', 2), ('\u{ac00}', 2), ('\u{1f600}', 2), ('\u{2502}', 1)] {
        assert_eq!(char_width(c), width, "{c:?}");
    }
}

#[test]
fn what_is_drawn_as_one_is_one_cluster() {
    let family = "\u{1f469}\u{200d}\u{1f467}";
    let flag = "\u{1f1f3}\u{1f1f1}";
    let text = format!("ae\u{301}{family}{flag}{flag}\u{1f44d}\u{1f3fd}b");
    let split: Vec<&str> = clusters(&text).collect();
    assert_eq!(split, ["a", "e\u{301}", family, flag, flag, "\u{1f44d}\u{1f3fd}", "b"]);
    assert_eq!(split.iter().map(|cluster| cluster_width(cluster)).collect::<Vec<_>>(), [1, 1, 2, 2, 2, 2, 1]);
}

#[test]
fn what_drives_a_terminal_is_known_and_stands_alone() {
    for c in ['\x1b', '\x07', '\n', '\u{9b}', '\u{202e}', '\u{2066}', '\u{2028}'] {
        assert!(drives_terminal(c), "{c:?}");
        assert_eq!(clusters(&format!("a{c}\u{301}")).nth(1), Some(c.to_string().as_str()));
    }
    assert!(!drives_terminal(' ') && !drives_terminal('\u{200d}'));
}
