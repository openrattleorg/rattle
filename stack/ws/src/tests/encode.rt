use super::*;
use crate::close::{Close, CloseCode};
use crate::decode::{Event, Limits, Role};
use crate::encode::{Encoder, SendError};

fn as_seen_by_a_client(bytes: &[u8]) -> Vec<Event> {
    let (events, error) = read(Role::Client, Limits::new(1 << 20), &[bytes]);
    assert_eq!(error, None);
    events
}

#[test]
fn the_encoder_writes_the_rfc_frames() {
    let mut encoder = Encoder::new();
    assert_eq!(encoder.text("Hello", true), Ok(vec![0x81, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f]));
    assert_eq!(encoder.text("Hel", false), Ok(vec![0x01, 0x03, 0x48, 0x65, 0x6c]));
    assert_eq!(encoder.text("lo", true), Ok(vec![0x80, 0x02, 0x6c, 0x6f]));
    assert_eq!(encoder.ping(b"Hello"), Ok(vec![0x89, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f]));
    assert_eq!(encoder.pong(b"Hello"), Ok(vec![0x8a, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f]));
    let data = vec![0xAB; 256];
    assert_eq!(encoder.binary(&data, true).unwrap()[..4], [0x82, 0x7E, 0x01, 0x00]);
    let data = vec![0xAB; 65536];
    assert_eq!(encoder.binary(&data, true).unwrap()[..10], [0x82, 0x7F, 0, 0, 0, 0, 0, 1, 0, 0]);
    assert_eq!(encoder.close(CloseCode::NORMAL, "bye"), Ok(vec![0x88, 0x05, 0x03, 0xE8, b'b', b'y', b'e']));
}

#[test]
fn lengths_are_written_in_the_fewest_bytes_and_read_back() {
    for len in [0usize, 1, 124, 125, 126, 127, 255, 256, 65535, 65536, 70000] {
        let data: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
        let frame = Encoder::new().binary(&data, true).unwrap();
        let header = match len {
            0..=125 => 2,
            126..=65535 => 4,
            _ => 10,
        };
        assert_eq!(frame.len(), header + len, "length {len}");
        assert_eq!(frame[1] & 0x80, 0, "a server frame is never masked");
        assert_eq!(as_seen_by_a_client(&frame), vec![binary(&data)], "length {len}");
    }
}

#[test]
fn fragments_continue_one_message_at_a_time() {
    let mut encoder = Encoder::new();
    let mut wire = Vec::new();
    wire.extend(encoder.text("a", false).unwrap());
    // A message of the other type cannot start, and neither can one of the same type... as a new one.
    assert_eq!(encoder.binary(b"x", true), Err(SendError::Interleaved));
    assert_eq!(encoder.binary(b"x", false), Err(SendError::Interleaved));
    // Control frames can.
    wire.extend(encoder.ping(b"p").unwrap());
    wire.extend(encoder.text("b", false).unwrap());
    wire.extend(encoder.pong(b"q").unwrap());
    wire.extend(encoder.text("c", true).unwrap());
    // The next message may be of either type.
    wire.extend(encoder.binary(&[1, 2], false).unwrap());
    wire.extend(encoder.binary(&[3], true).unwrap());
    wire.extend(encoder.text("", true).unwrap());
    assert_eq!(
        as_seen_by_a_client(&wire),
        vec![Event::Ping(b"p".to_vec()), Event::Pong(b"q".to_vec()), text("abc"), binary(&[1, 2, 3]), text("")]
    );
}

#[test]
fn control_bodies_over_125_bytes_are_refused() {
    let mut encoder = Encoder::new();
    assert!(encoder.ping(&[0; 125]).is_ok());
    assert!(encoder.pong(&[0; 125]).is_ok());
    assert_eq!(encoder.ping(&[0; 126]), Err(SendError::TooLong));
    assert_eq!(encoder.pong(&[0; 126]), Err(SendError::TooLong));
    // A close body is the code and the reason: 2 + 123.
    assert_eq!(encoder.close(CloseCode::NORMAL, &"r".repeat(124)), Err(SendError::TooLong));
    assert!(!encoder.is_closed(), "a refused close does not close");
    let frame = encoder.close(CloseCode::NORMAL, &"r".repeat(123)).unwrap();
    assert_eq!(frame.len(), 2 + 125);
    assert_eq!(
        as_seen_by_a_client(&frame),
        vec![Event::Close(Some(Close { code: CloseCode::NORMAL, reason: "r".repeat(123) }))]
    );
    // A reason of 62 two-byte characters is 124 bytes: too long, though fewer than 123 characters.
    assert_eq!(Encoder::new().close(CloseCode::NORMAL, &"\u{e9}".repeat(62)), Err(SendError::TooLong));
}

#[test]
fn nothing_follows_a_close_frame() {
    let mut encoder = Encoder::new();
    encoder.text("half", false).unwrap();
    assert!(encoder.close(CloseCode::GOING_AWAY, "").is_ok(), "a close may end an unfinished message");
    assert!(encoder.is_closed());
    for result in [
        encoder.text("x", true),
        encoder.text("x", false),
        encoder.binary(b"x", true),
        encoder.ping(b""),
        encoder.pong(b""),
        encoder.close(CloseCode::NORMAL, ""),
        encoder.close_without_code(),
    ] {
        assert_eq!(result, Err(SendError::Closed));
    }
    let mut encoder = Encoder::new();
    assert_eq!(as_seen_by_a_client(&encoder.close_without_code().unwrap()), vec![Event::Close(None)]);
    assert_eq!(encoder.ping(b""), Err(SendError::Closed));
}

#[test]
fn what_the_encoder_writes_is_read_back_whatever_the_code_and_the_fragments() {
    // Every code that can be made can be read: the type holds the encoder to the wire rules.
    for code in 0..=u16::MAX {
        if let Some(code) = CloseCode::new(code) {
            let frame = Encoder::new().close(code, "why").unwrap();
            assert_eq!(as_seen_by_a_client(&frame), vec![Event::Close(Some(Close { code, reason: "why".into() }))]);
        }
    }
    // Random messages, cut into random fragments, with random pings between.
    let mut rng = Rng(0xDEADBEEF);
    let alphabet = ['a', 'z', ' ', '\u{e9}', '\u{20ac}', '\u{1F600}', '\0'];
    for _ in 0..500 {
        let mut encoder = Encoder::new();
        let mut wire = Vec::new();
        let mut expected = Vec::new();
        for _ in 0..rng.below(4) + 1 {
            let is_text = rng.below(2) == 0;
            let chars: Vec<char> = (0..rng.below(40)).map(|_| alphabet[rng.below(7) as usize]).collect();
            let message: String = chars.iter().collect();
            let bytes: Vec<u8> = (0..rng.below(300)).map(|_| rng.below(256) as u8).collect();
            let pieces = rng.below(4) as usize + 1;
            let size = chars.len().max(bytes.len()).div_ceil(pieces).max(1);
            if is_text {
                let parts: Vec<String> = chars.chunks(size).map(|c| c.iter().collect()).collect();
                let parts = if parts.is_empty() { vec![String::new()] } else { parts };
                for (i, part) in parts.iter().enumerate() {
                    wire.extend(encoder.text(part, i + 1 == parts.len()).unwrap());
                    if i + 1 < parts.len() && rng.below(2) == 0 {
                        wire.extend(encoder.ping(part.as_bytes()).unwrap_or_default());
                        expected.extend(Some(Event::Ping(part.as_bytes().to_vec())).filter(|_| part.len() <= 125));
                    }
                }
                expected.push(text(&message));
            } else {
                let parts: Vec<&[u8]> = bytes.chunks(size).collect();
                let parts = if parts.is_empty() { vec![&[][..]] } else { parts };
                for (i, part) in parts.iter().enumerate() {
                    wire.extend(encoder.binary(part, i + 1 == parts.len()).unwrap());
                }
                expected.push(binary(&bytes));
            }
        }
        assert_eq!(as_seen_by_a_client(&wire), expected);
    }
}

#[test]
fn a_client_masks_every_frame_with_the_next_key() {
    let mut n = 0u8;
    let keys = Box::new(move || {
        n += 1;
        [n, 0x37, 0xfa, n.wrapping_mul(31)]
    });
    let mut encoder = Encoder::client(keys);
    let key = |n: u8| [n, 0x37, 0xfa, n.wrapping_mul(31)];
    // The RFC's example: "Hello" masked (section 5.7), here with our own keys.
    assert_eq!(encoder.text("Hello", true), Ok(masked(TEXT, b"Hello", key(1))));
    assert_eq!(encoder.ping(b"hi"), Ok(masked(0x89, b"hi", key(2))));
    assert_eq!(encoder.pong(b""), Ok(masked(0x8a, b"", key(3))));
    let data: Vec<u8> = (0..70000).map(|i| (i % 253) as u8).collect();
    assert_eq!(encoder.binary(&data, true), Ok(masked(BINARY, &data, key(4))));
    assert_eq!(encoder.close(CloseCode::NORMAL, "bye"), Ok(masked(0x88, b"\x03\xE8bye", key(5))));
    // And a server's decoder reads them back.
    let mut encoder = Encoder::client(Box::new(|| [1, 2, 3, 4]));
    let frames = [encoder.text("one", true).unwrap(), encoder.binary(&[0, 1, 2], true).unwrap(), encoder.close(CloseCode::NORMAL, "").unwrap()].concat();
    let (events, error) = read(Role::Server, Limits::new(1 << 20), &[&frames]);
    assert_eq!(error, None);
    assert_eq!(events, vec![text("one"), binary(&[0, 1, 2]), Event::Close(Some(Close { code: CloseCode::NORMAL, reason: String::new() }))]);
}
