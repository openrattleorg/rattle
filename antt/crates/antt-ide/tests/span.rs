// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use antt_ide::Span;

#[test]
fn visible_clamps_ranges_and_keeps_character_boundaries() {
    assert_eq!(
        Span::visible("abc", 0, 0),
        Span { start: 0, end: 1 },
        "an empty range still shows one character"
    );
    assert_eq!(
        Span::visible("aé\n", 1, 2),
        Span { start: 1, end: 3 },
        "an end inside `é` advances to its boundary"
    );
    assert_eq!(
        Span::visible("aé\n", 2, 2),
        Span { start: 1, end: 3 },
        "a start inside `é` moves to its beginning"
    );
}

#[test]
fn visible_keeps_the_forbidden_whitespace_at_the_end_of_a_file() {
    let prefix = "-- 𝕀\n";
    for c in ['\t', '\u{a0}', '\u{2003}'] {
        let text = format!("{prefix}{c}\n");
        let start = prefix.len();
        let end = start + c.len_utf8();
        assert_eq!(
            Span::visible(&text, start, end),
            Span::new(start, end),
            "{c:?}"
        );
    }
}

#[test]
fn visible_at_eof_shows_the_last_non_blank_character() {
    assert_eq!(Span::visible("abc", 99, 99), Span { start: 2, end: 3 });
    assert_eq!(
        Span::visible("aé\n", 3, 3),
        Span { start: 1, end: 3 },
        "the final newline is replaced by the last non-blank character"
    );
    assert_eq!(Span::visible("aé \n", 3, 4), Span::new(1, 3));
    assert_eq!(Span::visible("aé\r\n", 3, 5), Span::new(1, 3));
    assert_eq!(Span::visible("aé\t\n", 3, 3), Span::new(1, 3));
}
