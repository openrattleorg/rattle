use super::*;
use crate::close::{CloseCode, Error};
use crate::decode::{Decoder, Event, Limits, Role};
use crate::utf8::Utf8;

fn feed_all(decoder: &mut Decoder, input: &[u8]) -> Result<Vec<Event>, Error> {
    let mut rest = input;
    let mut events = Vec::new();
    while !rest.is_empty() {
        let (used, event) = decoder.feed(rest)?;
        rest = &rest[used..];
        events.extend(event);
    }
    Ok(events)
}

fn is_protocol(result: &Result<Vec<Event>, Error>) -> bool {
    matches!(result, Err(Error::Protocol(_)))
}

#[test]
fn the_rfc_examples_are_read() {
    // RFC 6455 section 5.7. The ping and its answer: errata 3432 says that the
    // second one is a pong, not a ping.
    let big = Limits::new(1 << 20);
    let hello = |bytes: &[u8], role| read(role, big, &[bytes]);
    assert_eq!(hello(&[0x81, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f], Role::Client), (vec![text("Hello")], None));
    let masked_hello = [0x81, 0x85, 0x37, 0xfa, 0x21, 0x3d, 0x7f, 0x9f, 0x4d, 0x51, 0x58];
    assert_eq!(hello(&masked_hello, Role::Server), (vec![text("Hello")], None));
    assert_eq!(client(TEXT, b"Hello"), masked_hello, "the test helper writes the RFC's bytes");
    let fragments = [0x01, 0x03, 0x48, 0x65, 0x6c, 0x80, 0x02, 0x6c, 0x6f];
    assert_eq!(hello(&fragments, Role::Client), (vec![text("Hello")], None));
    assert_eq!(
        hello(&[0x89, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f], Role::Client),
        (vec![Event::Ping(b"Hello".to_vec())], None)
    );
    let pong = [0x8a, 0x85, 0x37, 0xfa, 0x21, 0x3d, 0x7f, 0x9f, 0x4d, 0x51, 0x58];
    assert_eq!(hello(&pong, Role::Server), (vec![Event::Pong(b"Hello".to_vec())], None));
    let data: Vec<u8> = (0..65536u32).map(|i| (i * 7) as u8).collect();
    let mut two_fifty_six = vec![0x82, 0x7E, 0x01, 0x00];
    two_fifty_six.extend_from_slice(&data[..256]);
    assert_eq!(hello(&two_fifty_six, Role::Client), (vec![binary(&data[..256])], None));
    let mut sixty_four_kib = vec![0x82, 0x7F, 0, 0, 0, 0, 0, 1, 0, 0];
    sixty_four_kib.extend_from_slice(&data);
    assert_eq!(hello(&sixty_four_kib, Role::Client), (vec![binary(&data)], None));
}

/// A conversation of a client with every kind of frame, each length form but
/// the biggest, a text message split between frames and a control frame in
/// the middle of it.
fn conversation() -> (Vec<u8>, Vec<Event>) {
    let big: Vec<u8> = (0..300u32).map(|i| (i * 31) as u8).collect();
    let mut bytes = Vec::new();
    bytes.extend(client(TEXT, b"Hello"));
    bytes.extend(client(TEXT_MORE, "Héllo ".as_bytes()));
    bytes.extend(client(PING, b"are you there"));
    bytes.extend(client(MORE, "wörld".as_bytes()));
    bytes.extend(client(PONG, b""));
    bytes.extend(client(LAST, b"!"));
    bytes.extend(client(BINARY, &big));
    bytes.extend(client(TEXT, b""));
    bytes.extend(client(CLOSE, &[0x03, 0xE8, b'b', b'y', b'e']));
    let events = vec![
        text("Hello"),
        Event::Ping(b"are you there".to_vec()),
        Event::Pong(Vec::new()),
        text("Héllo wörld!"),
        binary(&big),
        text(""),
        Event::Close(Some(crate::close::Close { code: CloseCode::NORMAL, reason: "bye".into() })),
    ];
    (bytes, events)
}

#[test]
fn the_events_are_the_same_in_every_split_and_a_byte_at_a_time() {
    let (bytes, events) = conversation();
    assert_eq!(from_client(&bytes), (events.clone(), None));
    assert_eq!(from_client_by_byte(&bytes), (events.clone(), None));
    let limits = Limits::new(1 << 20);
    for cut in 0..=bytes.len() {
        let got = read(Role::Server, limits, &[&bytes[..cut], &bytes[cut..]]);
        assert_eq!(got, (events.clone(), None), "split at {cut}");
    }
    for size in 2..=19 {
        let chunks: Vec<&[u8]> = bytes.chunks(size).collect();
        assert_eq!(read(Role::Server, limits, &chunks), (events.clone(), None), "pieces of {size}");
    }
}

#[test]
fn a_64_kib_frame_is_read_in_pieces_of_any_size() {
    let data: Vec<u8> = (0..65536u32).map(|i| (i * 13) as u8).collect();
    let bytes = client(BINARY, &data);
    assert_eq!(bytes[1], 0x80 | 127, "the 64-bit length form");
    let limits = Limits::new(1 << 20);
    for cut in [1, 2, 3, 9, 10, 11, 13, 14, 15, 100, 65000, bytes.len() - 1] {
        let got = read(Role::Server, limits, &[&bytes[..cut], &bytes[cut..]]);
        assert_eq!(got, (vec![binary(&data)], None), "split at {cut}");
    }
    assert_eq!(from_client_by_byte(&bytes), (vec![binary(&data)], None));
}

#[test]
fn masked_frames_are_required_of_a_client_and_refused_from_a_server() {
    let limits = Limits::new(1000);
    // Two bytes are enough to know: nothing of the payload is waited for.
    let mut server = Decoder::new(Role::Server, limits);
    assert!(matches!(server.feed(&[0x81, 0x05]), Err(Error::Protocol(_))));
    let mut client_side = Decoder::new(Role::Client, limits);
    assert!(matches!(client_side.feed(&[0x81, 0x85]), Err(Error::Protocol(_))));
    // Each is happy with its own kind.
    assert_eq!(read(Role::Server, limits, &[&client(TEXT, b"a")]), (vec![text("a")], None));
    assert_eq!(read(Role::Client, limits, &[&unmasked(TEXT, b"a")]), (vec![text("a")], None));
    // Control frames and empty frames too.
    assert!(read(Role::Server, limits, &[&unmasked(PING, b"")]).1.is_some());
    assert!(read(Role::Client, limits, &[&client(CLOSE, b"")]).1.is_some());
}

#[test]
fn reserved_bits_and_opcodes_are_refused_at_the_first_byte() {
    for first in [0xC1u8, 0xA1, 0x91, 0xF1, 0x41, 0x21, 0x11, 0xC8, 0xC9, 0xCA, 0xC0] {
        let mut decoder = Decoder::new(Role::Server, Limits::new(1000));
        assert!(matches!(decoder.feed(&[first]), Err(Error::Protocol(_))), "first byte {first:#x}");
    }
    for opcode in (3..=7).chain(0xB..=0xF) {
        for fin in [0x80, 0x00] {
            let mut decoder = Decoder::new(Role::Server, Limits::new(1000));
            let first = fin | opcode;
            assert!(matches!(decoder.feed(&[first]), Err(Error::Protocol(_))), "first byte {first:#x}");
        }
    }
}

#[test]
fn lengths_must_use_the_fewest_bytes() {
    let header = |first: u8, form: &[u8]| {
        let mut bytes = vec![first];
        bytes.extend_from_slice(form);
        bytes
    };
    let sixteen = |n: u16| header(0x82, &[[0x80 | 126].as_slice(), &n.to_be_bytes()].concat());
    let sixty_four = |n: u64| header(0x82, &[[0x80 | 127].as_slice(), &n.to_be_bytes()].concat());
    let refused = |bytes: Vec<u8>| {
        let mut decoder = Decoder::new(Role::Server, Limits::new(1 << 20));
        feed_all(&mut decoder, &bytes)
    };
    // The refusal comes with the length bytes, with no payload and no key.
    for n in [0, 1, 124, 125] {
        assert!(is_protocol(&refused(sixteen(n))), "{n} in 16 bits");
    }
    for n in [0, 1, 125, 126, 65535] {
        assert!(is_protocol(&refused(sixty_four(n))), "{n} in 64 bits");
    }
    for n in [1u64 << 63, u64::MAX, (1 << 63) + 70000] {
        assert!(is_protocol(&refused(sixty_four(n))), "{n} with the top bit");
    }
    // The shortest forms are fine.
    assert_eq!(refused(sixteen(126)), Ok(Vec::new()));
    assert_eq!(refused(sixty_four(65536)), Ok(Vec::new()));
    let mut whole = sixteen(126);
    whole.extend(KEY);
    whole.extend((0..126).map(|i| 7 ^ KEY[i % 4]));
    assert_eq!(refused(whole), Ok(vec![binary(&[7; 126])]));
}

#[test]
fn control_frames_are_at_most_125_bytes_and_never_fragmented() {
    let limits = Limits::new(1 << 20);
    for first in [PING, PONG, CLOSE] {
        if first != CLOSE {
            let (events, error) = read(Role::Server, limits, &[&client(first, &[b'x'; 125])]);
            assert_eq!((events.len(), error), (1, None), "{first:#x} with 125 bytes");
        }
        // 126 bytes cannot be written in the short form; the length byte says so.
        let mut decoder = Decoder::new(Role::Server, limits);
        assert!(matches!(decoder.feed(&[first, 0x80 | 126]), Err(Error::Protocol(_))), "{first:#x} 126");
        let mut decoder = Decoder::new(Role::Server, limits);
        assert!(matches!(decoder.feed(&[first, 0x80 | 127]), Err(Error::Protocol(_))), "{first:#x} 127");
        // No FIN: refused with the first byte.
        let mut decoder = Decoder::new(Role::Server, limits);
        assert!(matches!(decoder.feed(&[first & 0x0F]), Err(Error::Protocol(_))), "{first:#x} fragmented");
    }
    // A full close of 125 bytes: a code and 123 bytes of reason.
    let mut body = vec![0x03, 0xE8];
    body.extend([b'r'; 123]);
    let (events, error) = from_client(&client(CLOSE, &body));
    assert_eq!(error, None);
    assert!(matches!(&events[..], [Event::Close(Some(close))] if close.reason.len() == 123));
}

#[test]
fn control_frames_may_sit_between_the_fragments_of_a_message() {
    let mut bytes = Vec::new();
    bytes.extend(client(BINARY & 0x7F, &[1, 2]));
    bytes.extend(client(PING, b"a"));
    bytes.extend(client(MORE, &[3]));
    bytes.extend(client(PONG, b"b"));
    bytes.extend(client(PING, b""));
    bytes.extend(client(LAST, &[4, 5]));
    let events = vec![
        Event::Ping(b"a".to_vec()),
        Event::Pong(b"b".to_vec()),
        Event::Ping(Vec::new()),
        binary(&[1, 2, 3, 4, 5]),
    ];
    assert_eq!(from_client(&bytes), (events.clone(), None));
    assert_eq!(from_client_by_byte(&bytes), (events, None));
}

#[test]
fn fragments_must_continue_in_order_and_one_message_at_a_time() {
    let decoder = |bytes: &[u8]| feed_all(&mut Decoder::new(Role::Server, Limits::new(1000)), bytes);
    // A continuation with nothing before it, with FIN or without.
    assert!(is_protocol(&decoder(&client(LAST, b"x"))));
    assert!(is_protocol(&decoder(&client(MORE, b"x"))));
    // A new message inside an unfinished one, of either type.
    for second in [TEXT, BINARY, TEXT_MORE, BINARY & 0x7F] {
        let bytes = [client(TEXT_MORE, b"a"), client(second, b"b")].concat();
        assert!(is_protocol(&decoder(&bytes)), "{second:#x} after a text fragment");
    }
    // After the last fragment, a continuation has nothing to continue again.
    let done = [client(TEXT_MORE, b"a"), client(LAST, b"b"), client(LAST, b"c")].concat();
    assert!(is_protocol(&decoder(&done)));
    // The first message still counts: its event came before the error.
    assert_eq!(from_client(&done).0, vec![text("ab")]);
}

#[test]
fn a_frame_over_its_limit_is_refused_when_its_header_is_read() {
    let limits = Limits { max_frame: 100, max_message: 1000 };
    let header = |len: usize| client(BINARY, &vec![0; len])[..2 + if len > 125 { 2 } else { 0 } + 4].to_vec();
    // At the limit: the header is taken and the payload awaited.
    let mut decoder = Decoder::new(Role::Server, limits);
    assert_eq!(decoder.feed(&header(100)), Ok((6, None)));
    // One over: the header alone is refused, with nothing held.
    let mut decoder = Decoder::new(Role::Server, limits);
    assert!(matches!(decoder.feed(&header(101)), Err(Error::TooBig(_))));
    assert_eq!(decoder.buffered(), 0);
    // A length of a terabyte, and the biggest that a 64-bit length may be.
    for len in [1u64 << 40, (1 << 63) - 1] {
        let mut bytes = vec![0x82, 0x80 | 127];
        bytes.extend(len.to_be_bytes());
        bytes.extend(KEY);
        let mut decoder = Decoder::new(Role::Server, limits);
        assert!(matches!(decoder.feed(&bytes), Err(Error::TooBig(_))), "{len}");
        assert_eq!(decoder.buffered(), 0);
    }
    // The frame limit does not count control frames, which have their own.
    let (events, error) = read(Role::Server, Limits { max_frame: 10, max_message: 10 }, &[&client(PING, &[0; 125])]);
    assert_eq!((events.len(), error), (1, None));
    // A refused frame is TooBig, which is close code 1009.
    assert_eq!(Error::TooBig("x").code(), CloseCode::TOO_BIG);
}

#[test]
fn a_message_over_its_limit_is_refused_across_fragments() {
    let limits = Limits { max_frame: 100, max_message: 10 };
    // 6 and 4 make exactly 10: fine.
    let ok = [client(TEXT_MORE, b"abcdef"), client(LAST, b"ghij")].concat();
    assert_eq!(read(Role::Server, limits, &[&ok]), (vec![text("abcdefghij")], None));
    // 6 and 5: the second header is refused before its payload comes.
    let first = client(TEXT_MORE, b"abcdef");
    let second = client(LAST, b"ghijk");
    let mut decoder = Decoder::new(Role::Server, limits);
    assert_eq!(decoder.feed(&first), Ok((first.len(), None)));
    assert_eq!(decoder.buffered(), 6);
    assert!(matches!(decoder.feed(&second[..6]), Err(Error::TooBig(_))));
    assert_eq!(decoder.buffered(), 0, "what was held is let go");
    // Many small frames add up the same way.
    let mut many = Vec::new();
    for i in 0..11 {
        many.extend(client(if i == 0 { BINARY & 0x7F } else { MORE }, b"x"));
    }
    let (events, error) = read(Role::Server, limits, &[&many]);
    assert!(events.is_empty());
    assert!(matches!(error, Some(Error::TooBig(_))));
}

#[test]
fn text_is_refused_at_the_first_byte_that_cannot_be_valid() {
    // (the bytes of a text frame that says it is 100 bytes long, and the
    // index of the byte that no text can have there)
    let cases: [(&[u8], usize); 9] = [
        (b"ok\xFF", 2),
        (b"ok\xC0\x80", 2),
        (b"ok\xC1\xBF", 2),
        (b"ok\xE0\x80\x80", 3),
        (b"ok\xED\xA0\x80", 3),
        (b"ok\xF4\x90\x80\x80", 3),
        (b"ok\xF5", 2),
        (b"ok\x80", 2),
        (b"ok\xE2\x82\x41", 4),
    ];
    for (payload, bad) in cases {
        let mut decoder = Decoder::new(Role::Server, Limits::new(1000));
        let mut head = vec![0x81, 0x80 | 100];
        head.extend(KEY);
        assert_eq!(decoder.feed(&head), Ok((6, None)));
        for (i, byte) in payload.iter().enumerate() {
            let result = decoder.feed(&[byte ^ KEY[i % 4]]);
            if i < bad {
                assert_eq!(result, Ok((1, None)), "{payload:?} byte {i}");
            } else {
                assert!(matches!(result, Err(Error::BadUtf8(_))), "{payload:?} byte {i}: {result:?}");
                break;
            }
        }
        assert_eq!(decoder.buffered(), 0);
    }
    // A last frame that ends in the middle of a character.
    let (events, error) = from_client(&client(TEXT, b"ab\xE2\x82"));
    assert!(events.is_empty() && matches!(error, Some(Error::BadUtf8(_))));
    // The same bytes in a binary message are only bytes.
    assert_eq!(from_client(&client(BINARY, b"ab\xE2\x82\xFF")).0, vec![binary(b"ab\xE2\x82\xFF")]);
    // And in a text message, nothing is wrong with 4-byte characters, the
    // highest one or the ones that are not characters (U+FFFE).
    for good in ["\u{10FFFF}", "\u{FFFE}", "\u{D7FF}", "\u{E000}", "\0", "a\u{1F600}b"] {
        assert_eq!(from_client(&client(TEXT, good.as_bytes())), (vec![text(good)], None), "{good:?}");
    }
}

#[test]
fn text_may_split_inside_a_character_across_fragments() {
    // "a", then the euro sign E2 82 AC in three pieces, then "b".
    let bytes = [
        client(TEXT_MORE, b"a\xE2"),
        client(MORE, b"\x82"),
        client(PING, b"between"),
        client(MORE, b"\xAC"),
        client(LAST, b"b"),
    ]
    .concat();
    let events = vec![Event::Ping(b"between".to_vec()), text("a€b")];
    assert_eq!(from_client(&bytes), (events.clone(), None));
    assert_eq!(from_client_by_byte(&bytes), (events, None));
    // What the next fragment starts with has to fit what came before.
    let bad = [client(TEXT_MORE, b"a\xE2"), client(LAST, b"b")].concat();
    let (events, error) = from_client(&bad);
    assert!(events.is_empty() && matches!(error, Some(Error::BadUtf8(_))));
    // Autobahn 6.2.3 and 6.2.4: valid text in fragments of one byte each, so that most of
    // them end inside a character.
    for text in ["Hello-\u{b5}@\u{df}\u{f6}\u{e4}\u{fc}\u{e0}\u{e1}-UTF-8!!", "\u{3ba}\u{1f79}\u{3c3}\u{3bc}\u{3b5}"] {
        let mut singles: Vec<Vec<u8>> = text.bytes().enumerate().map(|(i, b)| client(if i == 0 { TEXT_MORE } else { MORE }, &[b])).collect();
        singles.push(client(LAST, b""));
        assert_eq!(from_client(&singles.concat()), (vec![self::text(text)], None), "{text:?}");
    }
    // A message ends at its last fragment, and the next one starts fresh.
    let next = [client(TEXT, b"x"), client(TEXT, b"\x82")].concat();
    assert!(matches!(from_client(&next).1, Some(Error::BadUtf8(_))));
}

#[test]
fn the_utf8_check_agrees_with_std_on_every_short_sequence() {
    // `ok`: std reads it, or it stops only because more bytes are due.
    // That is exactly "the check has not said no yet".
    fn check(bytes: &[u8]) {
        let mut utf8 = Utf8::new();
        let said_no = !bytes.iter().all(|&b| utf8.push(b));
        let (valid_prefix, complete) = match std::str::from_utf8(bytes) {
            Ok(_) => (true, true),
            Err(e) => (e.error_len().is_none(), false),
        };
        assert_eq!(!said_no, valid_prefix, "{bytes:02x?}");
        if !said_no {
            assert_eq!(utf8.at_boundary(), complete, "{bytes:02x?}");
        }
    }
    for a in 0..=255u8 {
        check(&[a]);
        for b in 0..=255u8 {
            check(&[a, b]);
        }
    }
    let edges = [0x00, 0x41, 0x7F, 0x80, 0x8F, 0x90, 0x9F, 0xA0, 0xBF, 0xC0, 0xC1, 0xC2, 0xDF, 0xE0, 0xED, 0xEE, 0xF0, 0xF4, 0xF5, 0xFF];
    for a in 0..=255u8 {
        for &b in &edges {
            for &c in &edges {
                check(&[a, b, c]);
                for &d in &edges {
                    check(&[a, b, c, d]);
                }
            }
        }
    }
}

#[test]
fn after_a_close_frame_or_an_error_no_bytes_are_taken() {
    let limits = Limits::new(1000);
    let mut decoder = Decoder::new(Role::Server, limits);
    let (used, event) = decoder.feed(&client(CLOSE, &[0x03, 0xE8])).unwrap();
    assert_eq!(used, 8);
    assert!(matches!(event, Some(Event::Close(Some(_)))));
    assert_eq!(decoder.feed(&[]), Ok((0, None)));
    let after = decoder.feed(&client(TEXT, b"x"));
    assert!(matches!(after, Err(Error::Protocol(_))));
    // An error is repeated, and a good frame after it is not read.
    assert_eq!(decoder.feed(&client(TEXT, b"x")), after);
    // The same after an error that came first.
    let mut decoder = Decoder::new(Role::Server, limits);
    let first = decoder.feed(&[0xC1]);
    assert!(matches!(first, Err(Error::Protocol(_))));
    assert_eq!(decoder.feed(&client(TEXT, b"x")), first);
    assert_eq!(decoder.buffered(), 0);
}

#[test]
fn random_bytes_in_random_splits_read_the_same_and_stay_within_limits() {
    let limits = Limits { max_frame: 200, max_message: 300 };
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    for round in 0..3000 {
        // A stream of frames, some good and some with a flipped byte, or plain noise.
        let mut stream = Vec::new();
        for _ in 0..rng.below(8) {
            let payload: Vec<u8> = (0..rng.below(150)).map(|_| rng.below(256) as u8).collect();
            let first = [TEXT, TEXT_MORE, BINARY, MORE, LAST, PING, PONG, CLOSE][rng.below(8) as usize];
            stream.extend(masked(first, &payload, [rng.below(256) as u8, 1, 2, 3]));
        }
        if rng.below(3) == 0 && !stream.is_empty() {
            let at = rng.below(stream.len() as u64) as usize;
            stream[at] = rng.below(256) as u8;
        }
        if rng.below(10) == 0 {
            stream = (0..rng.below(60)).map(|_| rng.below(256) as u8).collect();
        }
        let whole = read(Role::Server, limits, &[&stream]);
        let mut cuts: Vec<usize> = (0..rng.below(6)).map(|_| rng.below(stream.len() as u64 + 1) as usize).collect();
        cuts.sort();
        let mut chunks = Vec::new();
        let mut at = 0;
        for cut in cuts {
            chunks.push(&stream[at..cut]);
            at = cut;
        }
        chunks.push(&stream[at..]);
        assert_eq!(read(Role::Server, limits, &chunks), whole, "round {round}");
    }
}
