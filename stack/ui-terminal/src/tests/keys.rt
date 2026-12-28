use crate::keys::{Decoder, Input};
use ui_state::events::data::{Modifiers, MouseKind};

const NONE: Modifiers = Modifiers { shift: false, ctrl: false, alt: false, meta: false };

fn key(key: &str, modifiers: Modifiers) -> Input {
    Input::Key { key: key.to_string(), modifiers }
}

#[test]
fn keys_have_the_names_a_browser_gives_them() {
    let ctrl = Modifiers { ctrl: true, ..NONE };
    let shift = Modifiers { shift: true, ..NONE };
    let alt = Modifiers { alt: true, ..NONE };
    for (bytes, wanted) in [
        ("a", key("a", NONE)),
        ("A", key("A", shift)),
        ("\u{e9}", key("\u{e9}", NONE)),
        ("\r", key("Enter", NONE)),
        ("\t", key("Tab", NONE)),
        ("\x7f", key("Backspace", NONE)),
        ("\x03", key("c", ctrl)),
        ("\x1b[A", key("ArrowUp", NONE)),
        ("\x1bOB", key("ArrowDown", NONE)),
        ("\x1b[Z", key("Tab", shift)),
        ("\x1b[3~", key("Delete", NONE)),
        ("\x1b[6~", key("PageDown", NONE)),
        ("\x1b[1;5C", key("ArrowRight", ctrl)),
        ("\x1bx", key("x", alt)),
    ] {
        assert_eq!(Decoder::new().feed(bytes.as_bytes()), [wanted], "{bytes:?}");
    }
}

#[test]
fn the_mouse_counts_cells_from_zero() {
    let mouse = |kind| Input::Mouse { kind, button: 0, x: 4, y: 1, modifiers: NONE };
    let inputs = Decoder::new().feed(b"\x1b[<0;5;2M\x1b[<0;5;2m\x1b[<65;1;1M\x1b[<0;0;1M");
    let wheel = Input::Wheel { down: true, x: 0, y: 0, modifiers: NONE };
    assert_eq!(inputs, [mouse(MouseKind::Down), mouse(MouseKind::Up), wheel]);
}

#[test]
fn bytes_give_the_same_inputs_however_they_are_split() {
    let bytes = "a\u{e9}\u{4e16}\x1b[1;5C\x1b[<0;5;2M\x1bOH\x1bx\x1b[200~one\r\ntwo\x1b[A\x1b[201~z\x1b[3~\u{1f600}".as_bytes();
    let whole = Decoder::new().feed(bytes);
    assert_eq!(whole.len(), 11);
    for first in 0..=bytes.len() {
        for second in first..=bytes.len() {
            let mut decoder = Decoder::new();
            let mut inputs = decoder.feed(&bytes[..first]);
            inputs.extend(decoder.feed(&bytes[first..second]));
            inputs.extend(decoder.feed(&bytes[second..]));
            assert_eq!(inputs, whole, "split at {first} and {second}");
        }
    }
}

#[test]
fn a_paste_is_one_input_and_never_keys() {
    let mut decoder = Decoder::new();
    let inputs = decoder.feed(b"\x1b[200~rm\r\n\x1b[A\x03\x1b[201~");
    assert_eq!(inputs, [Input::Paste("rm\n\x1b[A\x03".to_string())]);
    // Quiet in the middle of a paste is not the Escape key.
    assert!(decoder.feed(b"\x1b[200~\x1b").is_empty());
    assert!(decoder.quiet().is_empty());
    assert_eq!(decoder.feed(b"\r\x1b[201~x"), [Input::Paste("\x1b\n".to_string()), key("x", NONE)]);
}

#[test]
fn a_long_paste_comes_in_parts_that_lose_nothing() {
    let text = "\u{4e16}x".repeat(700_000);
    let mut decoder = Decoder::new();
    let mut inputs = decoder.feed(format!("\x1b[200~{text}").as_bytes());
    inputs.extend(decoder.feed(b"\x1b[201~"));
    let parts = inputs.iter().map(|input| if let Input::Paste(text) = input { text.as_str() } else { panic!("{input:?}") });
    assert!(inputs.len() > 1);
    assert!(parts.collect::<String>() == text);
}

#[test]
fn a_long_paste_with_stray_continuations_does_not_split_a_valid_utf8_char() {
    let mut raw = b"\x1b[200~".to_vec();
    let pad = (1 << 20) - 6;
    raw.resize(raw.len() + pad, b'a');
    raw.extend_from_slice("€".as_bytes());
    raw.extend(std::iter::repeat_n(0x80u8, 12));
    // Feed without PASTE_END so paste() takes the LONGEST_PASTE cut path.
    let mut decoder = Decoder::new();
    let inputs = decoder.feed(&raw);
    assert_eq!(inputs.len(), 1, "expected one chunk cut at LONGEST_PASTE");
    let Input::Paste(first) = &inputs[0] else { panic!("expected Paste") };
    assert!(first.contains('€'), "valid € before stray continuation bytes was split/corrupted");
    assert_eq!(first.chars().last(), Some('\u{fffd}'));
    let mut rest = decoder.feed(b"\x1b[201~");
    assert!(!rest.is_empty());
    let _ = rest.pop();
}

#[test]
fn an_unknown_sequence_gives_nothing() {
    let mut decoder = Decoder::new();
    assert_eq!(decoder.feed(b"\x1b[?1;2c\x1b[99~\x1b[5n\xff\xc3(b"), [key("(", NONE), key("b", NONE)]);
    let mut long = b"\x1b[".to_vec();
    long.extend([b'1'; 100]);
    assert!(decoder.feed(&long).is_empty());
    assert_eq!(decoder.feed(b"a"), [key("a", NONE)]);
}

#[test]
fn an_escape_that_nothing_follows_is_the_escape_key() {
    let mut decoder = Decoder::new();
    assert!(decoder.feed(b"\x1b").is_empty());
    assert_eq!(decoder.quiet(), [key("Escape", NONE)]);
    assert!(decoder.quiet().is_empty());
}
