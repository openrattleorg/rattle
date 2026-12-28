use super::*;
use crate::close::{Close, CloseCode, Error};
use crate::decode::Event;

#[test]
fn only_codes_that_may_be_on_the_wire_make_a_close_code() {
    // RFC 6455 section 7.4: 1000 to 1003 and 1007 to 1011; the registry adds
    // 1012 to 1014; 3000 to 4999 are for libraries and applications.
    let allowed = |code: u16| matches!(code, 1000..=1003 | 1007..=1014 | 3000..=4999);
    for code in 0..=u16::MAX {
        let made = CloseCode::new(code);
        assert_eq!(made.is_some(), allowed(code), "code {code}");
        assert_eq!(made.map(CloseCode::get), allowed(code).then_some(code));
    }
    for never in [0, 999, 1004, 1005, 1006, 1015, 1016, 2000, 2999, 5000, 65535] {
        assert_eq!(CloseCode::new(never), None, "{never}");
    }
    assert_eq!(CloseCode::PROTOCOL_ERROR.get(), 1002);
    assert_eq!(CloseCode::INVALID_DATA.get(), 1007);
    assert_eq!(CloseCode::TOO_BIG.get(), 1009);
}

#[test]
fn a_close_body_is_empty_or_a_code_and_utf8() {
    let close = |body: &[u8]| from_client(&client(CLOSE, body));
    let some = |code: u16, reason: &str| {
        (vec![Event::Close(Some(Close { code: CloseCode::new(code).unwrap(), reason: reason.into() }))], None)
    };
    assert_eq!(close(&[]), (vec![Event::Close(None)], None));
    assert_eq!(close(&[0x03, 0xE8]), some(1000, ""));
    assert_eq!(close(b"\x03\xE8bye"), some(1000, "bye"));
    assert_eq!(close(&[&[0x0F, 0xA0][..], "h\u{e9}llo \u{1F600}".as_bytes()].concat()), some(4000, "h\u{e9}llo \u{1F600}"));
    // A body of one byte is neither nothing nor a code.
    assert!(matches!(close(&[0x03]).1, Some(Error::Protocol(_))));
    // Codes that may not be on the wire, from section 7.4 and the Autobahn suite (7.9, 7.13).
    for code in [0u16, 999, 1004, 1005, 1006, 1015, 1016, 1100, 2000, 2999, 5000, 65535] {
        let bad = close(&code.to_be_bytes());
        assert!(matches!(bad.1, Some(Error::Protocol(_))), "{code}");
    }
    // A reason that is not UTF-8 is a different fault (section 8.1).
    for reason in [&b"\xFF"[..], b"\xC0\x80", b"\xED\xA0\x80", b"a\xE2\x82"] {
        let bad = close(&[&[0x03, 0xE8][..], reason].concat());
        assert!(matches!(bad.1, Some(Error::BadUtf8(_))), "{reason:?}");
    }
    // The longest reason fits: 2 + 123 bytes.
    let longest = vec![b'r'; 123];
    assert_eq!(close(&[&[0x03, 0xE8][..], &longest].concat()), some(1000, &"r".repeat(123)));
}

#[test]
fn every_error_names_the_close_code_of_the_rfc() {
    // What the peer did, in bytes, and the code that RFC 6455 gives for it.
    let cases: Vec<(&str, Vec<u8>, u16)> = vec![
        ("reserved bit", vec![0xC1], 1002),
        ("reserved opcode", vec![0x83], 1002),
        ("unmasked client frame", vec![0x81, 0x00], 1002),
        ("fragmented ping", vec![0x09], 1002),
        ("long control frame", vec![0x89, 0xFE], 1002),
        ("long length in the wrong form", vec![0x82, 0xFE, 0, 5], 1002),
        ("continuation of nothing", client(LAST, b"x"), 1002),
        ("text after text", [client(TEXT_MORE, b"a"), client(TEXT, b"b")].concat(), 1002),
        ("bad close code", client(CLOSE, &[0x03, 0xED]), 1002),
        ("one byte close", client(CLOSE, &[0x03]), 1002),
        ("bytes after close", [client(CLOSE, &[]), client(PING, &[])].concat(), 1002),
        ("bad UTF-8 text", client(TEXT, b"\xFF"), 1007),
        ("text that stops in a character", client(TEXT, b"\xE2\x82"), 1007),
        ("bad UTF-8 reason", client(CLOSE, b"\x03\xE8\xFF"), 1007),
        ("message over the limit", client(BINARY, &[0; 2000]), 1009),
    ];
    for (what, bytes, code) in cases {
        let (_, error) = read(Role::Server, Limits::new(1000), &[&bytes]);
        let error = error.unwrap_or_else(|| panic!("{what}: no error"));
        assert_eq!(error.code().get(), code, "{what}");
        // The words go into a close frame, next to the code: 123 bytes at most, and some.
        assert!((1..=123).contains(&error.reason().len()), "{what}: {}", error.reason());
    }
}

use crate::decode::{Limits, Role};
