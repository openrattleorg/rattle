//! Messages from the browser are checked before changing the model.

use super::*;
use crate::rich_text::browser::{block_html, receive, Patch};

fn patch(editor: &mut RichText, message: &str, first: usize, removed: usize, added: usize) {
    assert_eq!(receive(editor, message), Ok(Some(Patch { first, removed: Some(removed), added })));
}

fn history_paint(editor: &mut RichText, message: &str, painted: &[Block]) {
    let patch = receive(editor, message).unwrap().expect("an open draft needs a paint");
    let blocks = editor.document().blocks();
    let mut updated = painted[..patch.first].to_vec();
    updated.extend_from_slice(&blocks[patch.first..patch.first + patch.added]);
    updated.extend_from_slice(&painted[patch.first + patch.removed.unwrap_or(painted.len())..]);
    assert_eq!(updated, blocks, "apply the patch to the last painted blocks");
    assert_eq!(patch, Patch::repaint(editor));
}

#[test]
fn browser_preserves_direction_and_sends_only_the_changed_block() {
    let mut edit = editor((0..200).map(|_| plain(Kind::Paragraph, "abc")).collect());
    let changed_text = |edit: &RichText| {
        edit.document().blocks()[93].runs().iter().map(|run: &Run| run.text()).collect::<String>()
    };
    assert_eq!(receive(&mut edit, "sync"), Ok(Some(Patch { first: 0, removed: None, added: 200 })));
    assert_eq!(receive(&mut edit, "select 94 2 93 1"), Ok(None));
    assert_eq!(edit.selection(), Selection::new(Position::new(94, 2), Position::new(93, 1)));
    patch(&mut edit, "type 94 2 93 1 93 1 94 2\n😀", 93, 2, 1);
    assert_eq!(changed_text(&edit), "a😀c");
    assert_eq!(at(&edit), (93, 2));
    patch(&mut edit, "undo", 93, 1, 2);
    assert_eq!(edit.selection(), Selection::new(Position::new(94, 2), Position::new(93, 1)));
    patch(&mut edit, "redo", 93, 2, 1);
    patch(&mut edit, "type 93 2 93 2\nz", 93, 1, 1);
    assert_eq!(changed_text(&edit), "a😀zc");
}

#[test]
fn browser_uses_native_ranges_and_model_fallbacks() {
    let mut edit = paragraph("a😀\nbc");
    patch(&mut edit, "backspace 0 3 0 3 0 1 0 3", 0, 1, 1);
    assert_eq!(short(edit.document()), "abc");
    patch(&mut edit, "delete 0 1 0 1 0 1 0 3", 0, 1, 1);
    assert_eq!(short(edit.document()), "a");
    patch(&mut edit, "soft 0 1 0 1", 0, 1, 1);
    patch(&mut edit, "enter 0 2 0 2", 0, 1, 2);
    assert_eq!(short(edit.document()), "a/\n");
    let empty = block_html(&edit.document().blocks()[1]);
    assert!(empty.contains("data-rich-placeholder"));
    let soft_break = block_html(&plain(Kind::Paragraph, "a\nb"));
    assert_eq!(soft_break.matches("<br").count(), 1);
    assert!(!soft_break.contains("data-rich-placeholder"));
    patch(&mut edit, "backspace 1 0 1 0", 0, 2, 1);
    patch(&mut edit, "enter 0 2 0 2", 0, 1, 2);
    patch(&mut edit, "delete 0 2 0 2", 0, 2, 1);
    assert_eq!(short(edit.document()), "a/");
}

#[test]
fn browser_commands_change_only_the_selected_text_and_kinds() {
    let mut edit = paragraph("abcd");
    patch(&mut edit, "bold 0 3 0 1", 0, 1, 1);
    patch(&mut edit, "italic 0 3 0 1", 0, 1, 1);
    assert!(edit.is_on(Mark::Bold) && edit.is_on(Mark::Italic));
    patch(&mut edit, "kind 0 3 0 1\nh6", 0, 1, 1);
    assert_eq!(edit.kind(), heading(6));
    patch(&mut edit, "kind 0 3 0 1\nol", 0, 1, 1);
    assert_eq!(edit.kind(), NUMBER);
    patch(&mut edit, "link 0 3 0 1\nhttps://example.org/", 0, 1, 1);
    assert_eq!(edit.link().unwrap().address(), "https://example.org/");
    patch(&mut edit, "link 0 3 0 1", 0, 1, 1);
    assert!(edit.link().is_none());
    patch(&mut edit, "cut 0 3 0 1", 0, 1, 1);
    assert_eq!(short(edit.document()), "1. ad");
    patch(&mut edit, "undo", 0, 1, 1);
    assert_eq!(edit.selection(), Selection::new(Position::new(0, 3), Position::new(0, 1)));
}

#[test]
fn browser_native_replacement_is_one_step_and_close_ends_typing() {
    let mut edit = paragraph("thei");
    patch(&mut edit, "replace 0 4 0 4 0 0 0 4\ntheir", 0, 1, 1);
    patch(&mut edit, "type 0 5 0 5\n!", 0, 1, 1);
    assert_eq!(receive(&mut edit, "close"), Ok(None));
    patch(&mut edit, "type 0 6 0 6\n?", 0, 1, 1);
    patch(&mut edit, "undo", 0, 1, 1);
    assert_eq!(short(edit.document()), "their!");
    patch(&mut edit, "undo", 0, 1, 1);
    assert_eq!(short(edit.document()), "their");
    patch(&mut edit, "undo", 0, 1, 1);
    assert_eq!(short(edit.document()), "thei");
    assert_eq!(at(&edit), (0, 4));
}

#[test]
fn browser_rejects_bad_messages_before_editing() {
    let mut edit = paragraph("abc");
    let before = edit.clone();
    for bad in [
        "", "paste 0 0 0 0\ntext", "composition 0 0 0 0", "sync 0", "close\nx",
        "select 0 1 0 4", "select 4294967295 0 0 0", "select -1 0 0 0",
        "type 0 999 0 0\nX", "type 0 1 0 0", "enter 0 0", "enter 0 0 0 0\nunwanted",
        "soft 0 0 0 0 0 0 0 4", "backspace 0 0 0 0 0 2 0 1",
        "delete 0 0 0 0 1 0 2 0", "replace 0 0 0 0", "cut 0 0 0 0 0 0 0 1",
        "bold 0 0 0 0 extra", "italic 0 0 0 0\nx", "kind 0 3 0 0\nh7",
        "kind 0 3 0 0\nscript", "link 0 2 0 1\njavascript:alert(1)", "undo 0", "redo\nx",
    ] {
        assert!(receive(&mut edit, bad).is_err(), "accepted {bad:?}");
        assert_eq!(edit, before);
    }
    let big = "😀".repeat(MAX_CHARACTERS + 1);
    assert!(receive(&mut edit, &format!("type 0 0 0 0\n{big}")).is_err());
    let too_many = "a".repeat(MAX_CHARACTERS + 1);
    assert!(receive(&mut edit, &format!("type 0 0 0 0\n{too_many}")).is_err());
    assert_eq!(edit, before);
}

#[test]
fn browser_paste_uses_the_requested_format_and_one_history_step() {
    let mut edit = paragraph("abc");
    let html = "<strong>X</strong>";
    patch(&mut edit, &format!("paste-html 0 2 0 1 {}\n{html}plain", html.len()), 0, 1, 1);
    assert_eq!(short(edit.document()), "a*X*c");
    patch(&mut edit, "undo", 0, 1, 1);
    assert_eq!(short(edit.document()), "abc");
    assert_eq!(edit.selection(), Selection::new(Position::new(0, 2), Position::new(0, 1)));
    patch(&mut edit, "paste-text 0 2 0 1\nx\ny", 0, 1, 2);
    assert_eq!(short(edit.document()), "ax\nyc");
    patch(&mut edit, "undo", 0, 2, 1);
    assert_eq!(short(edit.document()), "abc");
}

#[test]
fn browser_paste_rejects_bad_coordinates_and_excess_html() {
    let mut edit = paragraph("abc");
    let before = edit.clone();
    for bad in ["paste-html 0 0 0 4 5\nhello", "paste-text 0 0 0 0 0 0 0 0\nhello",
                "paste-html 0 0 0 0\nhello", "paste-html 0 0 0 0 +1\nhello",
                "paste-html 0 0 0 0 6\nhello", "paste-html 0 0 0 0 1\néplain",
                "paste-html 0 0 0 0 1 0\nxplain"] {
        assert!(receive(&mut edit, bad).is_err(), "accepted {bad:?}");
        assert_eq!(edit, before);
    }
    let oversized = "a".repeat(crate::rich_text::MAX_HTML + 1);
    assert!(receive(&mut edit, &format!("paste-html 0 3 0 3 {}\n{oversized}", oversized.len())).is_err());
    assert_eq!(edit, before);
}

#[test]
fn browser_paste_falls_back_only_when_the_html_has_no_supported_blocks() {
    let html = "<svg><text>drawing</text></svg><div><div></div></div>";
    for (text, expected) in [("", "abc"), ("fallback", "afallbackc")] {
        let mut edit = paragraph("abc");
        patch(&mut edit, &format!("paste-html 0 2 0 1 {}\n{html}{text}", html.len()), 0, 1, 1);
        assert_eq!(shown(&edit), expected);
        assert_eq!(edit.can_undo(), !text.is_empty());
    }

    let mut edit = paragraph("abc");
    let oversized = "x".repeat(MAX_CHARACTERS + 1);
    let overflow = format!("paste-html 0 0 0 0 {}\n{html}{oversized}", html.len());
    assert!(receive(&mut edit, &overflow).is_err());
    assert_eq!(shown(&edit), "abc");
}

#[test]
fn browser_paste_keeps_explicit_empty_blocks() {
    for (html, kind) in [("<p></p>", Kind::Paragraph), ("<ol><li></li></ol>", NUMBER), ("<h2></h2>", heading(2))] {
        let mut edit = paragraph("abc");
        patch(&mut edit, &format!("paste-html 0 3 0 0 {}\n{html}plain", html.len()), 0, 1, 1);
        assert_eq!(edit.kind(), kind);
        assert!(edit.document().blocks()[0].is_empty());
    }
}

#[test]
fn browser_paste_keeps_an_empty_item_that_holds_an_empty_block() {
    for (html, expected) in [
        ("<ol><li><div></div></li></ol>", "1. "),
        ("<ol><li><div><section></section></div></li></ol>", "1. "),
        ("<ol><li><p></p></li></ol>", "1. "),
        ("<ol><li><div></div><li><div>b</div></li></ol>", "1. \n1. b"),
        ("<ol><li>a<div></div></li></ol>", "1. a"),
        ("<li><div></div></li>", "- "),
        ("<li><div>a</div></li><li><p>b</p></li><div>c</div>", "- a\n- b\nc"),
        ("<ol><li><div></div><ul><li>b</li></ul></li></ol>", "- b"),
        ("<ol><li><ul>b</ul></li></ol>", "- b"),
    ] {
        let mut edit = editor(Vec::new());
        receive(&mut edit, &format!("paste-html 0 0 0 0 {}\n{html}plain", html.len())).unwrap();
        assert_eq!(shown(&edit), expected, "{html}");
    }
}

#[test]
fn browser_paste_leaves_only_the_nested_list_after_an_empty_item_paragraph() {
    for (html, expected) in [
        ("<ol><li><p></p><ul><li>b</li></ul></li></ol>", "- b"),
        ("<ol><li><p> </p>\n<!--gap--><UL><li>b</li></UL></li></ol>", "- b"),
        ("<ol><li><p>a</p><ul><li>b</li></ul></li></ol>", "1. a\n- b"),
        ("<ol><li><p></p></li><li><ul><li>b</li></ul></li></ol>", "1. \n- b"),
        ("<ol><li><p></p>a</li></ol>", "1. \n1. a"),
        ("<ol><li><p></p><br>a</li></ol>", "1. \n1. /a"),
    ] {
        let mut edit = editor(Vec::new());
        receive(&mut edit, &format!("paste-html 0 0 0 0 {}\n{html}plain", html.len())).unwrap();
        assert_eq!(shown(&edit), expected, "{html}");
    }
}

#[test]
fn browser_paste_uses_good_html_even_when_its_plain_text_is_too_long() {
    let html = "<strong>é</strong>";
    let oversized = "x".repeat(crate::rich_text::MAX_HTML + 1);
    let mut edit = paragraph("abc");
    patch(&mut edit, &format!("paste-html 0 2 0 1 {}\n{html}{oversized}", html.len()), 0, 1, 1);
    assert_eq!(short(edit.document()), "a*é*c");
}

#[test]
fn browser_composition_targets_an_existing_word_and_undo_restores_the_caret() {
    let mut edit = paragraph("one two");
    assert_eq!(receive(&mut edit, "compose-start 0 7 0 7 0 4 0 7"), Ok(None));
    patch(&mut edit, "compose-end\ntwó", 0, 1, 1);
    assert_eq!(short(edit.document()), "one twó");
    patch(&mut edit, "undo", 0, 1, 1);
    assert_eq!(short(edit.document()), "one two");
    assert_eq!(at(&edit), (0, 7));
    assert!(!edit.can_undo());
    patch(&mut edit, "redo", 0, 1, 1);
    assert_eq!(short(edit.document()), "one twó");
}

#[test]
fn browser_composition_delta_is_relative_to_the_blocks_before_the_preview() {
    let mut edit = editor(vec![plain(Kind::Paragraph, "abc"), plain(Kind::Paragraph, "שלום")]);
    assert_eq!(receive(&mut edit, "compose-start 1 2 0 1"), Ok(None));
    assert_eq!(receive(&mut edit, "compose-update\n日"), Ok(None));
    assert_eq!(edit.document().blocks().len(), 1);
    patch(&mut edit, "compose-end\n日本", 0, 2, 1);
    assert_eq!(short(edit.document()), "a日本ום");
}

#[test]
fn browser_undo_uses_the_new_step_of_an_active_composition() {
    let mut edit = editor(vec![plain(Kind::Paragraph, "old"), plain(Kind::Paragraph, "abc"), plain(Kind::Paragraph, "def")]);
    patch(&mut edit, "type 0 3 0 3\n!", 0, 1, 1);
    let painted = edit.document().blocks().to_vec();
    assert_eq!(receive(&mut edit, "compose-start 2 2 1 1"), Ok(None));
    assert_eq!(receive(&mut edit, "compose-update\n日"), Ok(None));
    assert_eq!(shown(&edit), "old!\na日f");

    history_paint(&mut edit, "undo", &painted);
    assert_eq!(shown(&edit), "old!\nabc\ndef");
    assert_eq!(edit.selection(), Selection::new(Position::new(2, 2), Position::new(1, 1)));
    assert!(receive(&mut edit, "compose-end\nlate").is_err());
    patch(&mut edit, "redo", 1, 2, 1);
    assert_eq!(shown(&edit), "old!\na日f");
}

#[test]
fn browser_redo_finishes_a_composition_before_looking_for_a_step() {
    let initial = vec![plain(Kind::Paragraph, "old"), plain(Kind::Paragraph, "abc")];
    for candidate in ["日", "b"] {
        let mut edit = editor(initial.clone());
        patch(&mut edit, "type 0 3 0 3\n!", 0, 1, 1);
        patch(&mut edit, "undo", 0, 1, 1);
        let painted = edit.document().blocks().to_vec();
        assert_eq!(receive(&mut edit, "compose-start 1 1 1 2"), Ok(None));
        assert_eq!(receive(&mut edit, &format!("compose-update\n{candidate}")), Ok(None));

        history_paint(&mut edit, "redo", &painted);
        if candidate == "b" {
            assert_eq!(shown(&edit), "old!\nabc");
        } else {
            assert_eq!(shown(&edit), "old\na日c");
            assert!(!edit.can_redo());
            patch(&mut edit, "undo", 1, 1, 1);
            assert_eq!(shown(&edit), "old\nabc");
        }
        assert!(receive(&mut edit, "compose-end\nlate").is_err());
    }
}

#[test]
fn browser_history_repaints_a_draft_over_several_blocks_with_or_without_a_step() {
    let initial = vec![plain(Kind::Paragraph, "left"), plain(Kind::Paragraph, "right")];
    for (command, has_step) in [("undo", false), ("redo", false), ("undo", true), ("redo", true)] {
        let mut edit = editor(initial.clone());
        if command == "redo" && has_step {
            patch(&mut edit, "type 0 0 0 0\n!", 0, 1, 1);
            patch(&mut edit, "undo", 0, 1, 1);
        }
        let painted = edit.document().blocks().to_vec();
        assert_eq!(receive(&mut edit, "compose-start 1 2 0 2"), Ok(None));
        if command == "undo" && has_step || command == "redo" && !has_step {
            assert_eq!(receive(&mut edit, "compose-update\n日"), Ok(None));
            assert_eq!(shown(&edit), "le日ght");
        }
        history_paint(&mut edit, command, &painted);
        let expected = match (command, has_step) {
            ("redo", true) => "!left\nright",
            ("redo", false) => "le日ght",
            _ => "left\nright",
        };
        assert_eq!(shown(&edit), expected);
        assert!(receive(&mut edit, "compose-end\nlate").is_err());
    }
}

#[test]
fn browser_redo_without_a_draft_or_step_leaves_the_typing_group_open() {
    let mut edit = paragraph("word");
    patch(&mut edit, "type 0 4 0 4\ns", 0, 1, 1);
    assert_eq!(receive(&mut edit, "redo"), Ok(None));
    patch(&mut edit, "type 0 5 0 5\nz", 0, 1, 1);
    patch(&mut edit, "undo", 0, 1, 1);
    assert_eq!(shown(&edit), "word");
}

#[test]
fn browser_rejects_unpaired_or_invalid_composition_messages() {
    let mut edit = paragraph("abc");
    let before = edit.clone();
    for bad in ["compose-end\nx", "compose-update\nx", "compose-start 0 5 0 0",
                "compose-start 0 1 0 1 0 2 0 1", "compose-start 0 1 0 1\nx"] {
        assert!(receive(&mut edit, bad).is_err(), "accepted {bad:?}");
        assert_eq!(edit, before);
    }
    assert_eq!(receive(&mut edit, "compose-start 0 3 0 3"), Ok(None));
    let draft = edit.clone();
    for bad in ["compose-end 0 0", "compose-update 0 0\nx", "compose-start 0 0 0 0",
                "type 0 0 0 0\nx", "undo 0", "redo\nx", "close", "paste-text 0 0 0 0\nx"] {
        assert!(receive(&mut edit, bad).is_err(), "accepted {bad:?}");
        assert_eq!(edit, draft);
    }
    assert_eq!(receive(&mut edit, "sync"), Ok(Some(Patch::repaint(&edit))));
    assert_eq!(short(edit.document()), "abc");
    assert!(receive(&mut edit, "compose-end\nx").is_err());
    assert_eq!(receive(&mut edit, "compose-start 0 3 0 3"), Ok(None));
    patch(&mut edit, "compose-end", 0, 1, 1);
    assert!(!edit.can_undo());
}
