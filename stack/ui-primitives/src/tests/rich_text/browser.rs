//! Messages from the browser are checked before changing the model.

use super::*;
use crate::rich_text::browser::{block_html, receive, Patch};

fn patch(editor: &mut RichText, message: &str, first: usize, removed: usize, added: usize) {
    assert_eq!(receive(editor, message), Ok(Some(Patch { first, removed: Some(removed), added })));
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
