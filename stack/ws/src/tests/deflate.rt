//! Tests for `permessage-deflate` (RFC 7692): the negotiation of the
//! extension, RSV1 handling, and the compression of messages with
//! `compress`. The size limit applies after decompression.

use crate::deflate;
use crate::decode::{Decoder, Event, Limits, Role};
use crate::encode::Encoder;
use crate::handshake::{accept, accept_deflate, Opening, Refusal};
use http::request::{parse, Parsed, Request};
use super::{binary, client, text, unmasked, KEY};

fn limits() -> Limits {
    Limits::new(1 << 20)
}

/// A server's view of what a client sends (masked frames), with deflate on.
fn from_client_deflate(input: &[u8]) -> Result<Vec<Event>, crate::close::Error> {
    let mut decoder = Decoder::new_deflate(Role::Server, limits());
    let mut events = Vec::new();
    let mut rest = input;
    while !rest.is_empty() {
        let (used, event) = decoder.feed(rest)?;
        assert!(used > 0, "fed {} bytes and used none", rest.len());
        rest = &rest[used..];
        events.extend(event);
    }
    Ok(events)
}

/// A client's view of what a server sends (unmasked frames), with deflate on.
fn from_server_deflate(input: &[u8]) -> Result<Vec<Event>, crate::close::Error> {
    let mut decoder = Decoder::new_deflate(Role::Client, limits());
    let mut events = Vec::new();
    let mut rest = input;
    while !rest.is_empty() {
        let (used, event) = decoder.feed(rest)?;
        assert!(used > 0, "fed {} bytes and used none", rest.len());
        rest = &rest[used..];
        events.extend(event);
    }
    Ok(events)
}

const GOOD: [&str; 5] = [
    "Host: server.example.com",
    "Upgrade: websocket",
    "Connection: Upgrade",
    "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==",
    "Sec-WebSocket-Version: 13",
];

fn head(request_line: &str, headers: &[&str]) -> Request {
    let mut text = format!("{request_line}\r\n");
    for header in headers {
        text.push_str(header);
        text.push_str("\r\n");
    }
    text.push_str("\r\n");
    match parse(text.as_bytes()) {
        Ok(Parsed::Done(request, used)) => {
            assert_eq!(used, text.len());
            request
        }
        other => panic!("{text:?} gave {other:?}"),
    }
}

/// The good request, and these headers as well.
fn with(extra: &[&str]) -> Request {
    head("GET /chat HTTP/1.1", &[&GOOD[..], extra].concat())
}

/// The status and headers of a handshake's answer, as `Opening::check` takes them.
fn answer_of(handshake: &crate::handshake::Handshake) -> (u16, Vec<(String, String)>) {
    let response = handshake.response();
    let text = String::from_utf8(response.to_bytes()).unwrap();
    let headers = text
        .lines()
        .skip(1)
        .filter_map(|line| line.split_once(": "))
        .map(|(n, v)| (n.to_string(), v.to_string()))
        .collect();
    (response.status, headers)
}

#[test]
fn the_server_accepts_an_offer_with_no_context_takeover_both_ways() {
    let answer = deflate::accept_server(&[deflate::VALUE]);
    assert_eq!(answer, Some(deflate::VALUE));
    // The flags may come in any order and in any case.
    let answer = deflate::accept_server(&["permessage-deflate; client_no_context_takeover; server_no_context_takeover"]);
    assert_eq!(answer, Some(deflate::VALUE));
    let answer = deflate::accept_server(&["PERMESSAGE-DEFLATE; SERVER_NO_CONTEXT_TAKEOVER; CLIENT_NO_CONTEXT_TAKEOVER"]);
    assert_eq!(answer, Some(deflate::VALUE));
    // Several lines are one list, and other extensions may come along.
    let answer = deflate::accept_server(&["x-other", "permessage-deflate; server_no_context_takeover; client_no_context_takeover"]);
    assert_eq!(answer, Some(deflate::VALUE));
}

#[test]
fn the_server_accepts_the_offers_of_chrome_and_firefox() {
    // RFC 7692 section 7.1.1: a server may add both flags to its answer
    // although the offer did not carry them, and section 7.1.2.2: it may
    // ignore the hint of `client_max_window_bits`. The answer is `VALUE`.
    for offer in [
        "permessage-deflate; client_max_window_bits",
        "permessage-deflate",
        "permessage-deflate; server_no_context_takeover",
        "permessage-deflate; client_no_context_takeover",
        "permessage-deflate; client_max_window_bits=15",
        "permessage-deflate; client_max_window_bits=8",
        "permessage-deflate; client_max_window_bits=\"10\"",
        "permessage-deflate; server_max_window_bits=15",
        "permessage-deflate; server_max_window_bits=\"15\"; client_max_window_bits",
        "permessage-deflate; server_no_context_takeover; client_no_context_takeover; client_max_window_bits=15",
    ] {
        assert_eq!(deflate::accept_server(&[offer]), Some(deflate::VALUE), "{offer:?}");
    }
    // The answer never carries a window: `client_max_window_bits` may not be
    // answered unless it was offered, and a hint is not worth a parameter.
    assert!(!deflate::VALUE.contains("window"));
}

#[test]
fn the_server_declines_an_offer_it_cannot_take() {
    for offer in [
        // A parameter that is not defined for an offer.
        "permessage-deflate; unknown",
        "permessage-deflate; unknown=1",
        "permessage-deflate; no_context_takeover",
        "permessage-deflate; server_no_context_takeover; x-extra=1",
        // The same parameter twice, in any case.
        "permessage-deflate; server_no_context_takeover; server_no_context_takeover",
        "permessage-deflate; client_no_context_takeover; CLIENT_NO_CONTEXT_TAKEOVER",
        "permessage-deflate; client_max_window_bits; client_max_window_bits=10",
        "permessage-deflate; server_max_window_bits=15; server_max_window_bits=15",
        // A bad value: a flag with one, and a window that is not 8 to 15
        // without a leading zero.
        "permessage-deflate; server_no_context_takeover=1",
        "permessage-deflate; client_no_context_takeover=true",
        "permessage-deflate; client_max_window_bits=7",
        "permessage-deflate; client_max_window_bits=16",
        "permessage-deflate; client_max_window_bits=08",
        "permessage-deflate; client_max_window_bits=+9",
        "permessage-deflate; client_max_window_bits=abc",
        "permessage-deflate; client_max_window_bits=",
        "permessage-deflate; client_max_window_bits=300",
        "permessage-deflate; server_max_window_bits",
        "permessage-deflate; server_max_window_bits=16",
        // A server window below 15: `deflate` looks back the whole 32 KiB.
        "permessage-deflate; server_max_window_bits=8",
        "permessage-deflate; server_max_window_bits=10",
        "permessage-deflate; server_max_window_bits=14",
        "permessage-deflate; client_max_window_bits; server_max_window_bits=10",
    ] {
        assert_eq!(deflate::accept_server(&[offer]), None, "{offer:?}");
    }
    assert_eq!(deflate::accept_server(&["x-other"]), None);
    assert_eq!(deflate::accept_server(&[]), None);
    // A list that is not well formed is declined as a whole.
    assert_eq!(deflate::accept_server(&["permessage-deflate; a=\"open"]), None);
}

#[test]
fn several_offers_of_the_extension_are_alternatives() {
    // RFC 7692 section 7.1.3: the server accepts by picking any supported
    // one of the offers. One it cannot take does not decline the others.
    let rfc = "permessage-deflate; client_max_window_bits; server_max_window_bits=10, permessage-deflate; client_max_window_bits";
    assert_eq!(deflate::accept_server(&[rfc]), Some(deflate::VALUE));
    let answer = deflate::accept_server(&["permessage-deflate; unknown, permessage-deflate"]);
    assert_eq!(answer, Some(deflate::VALUE));
    // The first that works is taken wherever it is, across header lines too.
    let answer = deflate::accept_server(&[
        "permessage-deflate; server_max_window_bits=9",
        "permessage-deflate; client_max_window_bits=7",
        "x-other, permessage-deflate; server_no_context_takeover",
    ]);
    assert_eq!(answer, Some(deflate::VALUE));
    let answer = deflate::accept_server(&["permessage-deflate; server_no_context_takeover; client_no_context_takeover, permessage-deflate; unknown"]);
    assert_eq!(answer, Some(deflate::VALUE));
    // When none works, none is taken.
    let answer = deflate::accept_server(&[
        "permessage-deflate; server_max_window_bits=9, permessage-deflate; unknown",
        "permessage-deflate; client_max_window_bits=7",
    ]);
    assert_eq!(answer, None);
}

#[test]
fn the_server_accepts_several_equivalent_offers_of_the_same_extension() {
    // Every offer carries the pair and nothing else, in any order or case:
    // they all negotiate the same configuration, and it is accepted once.
    let answer = deflate::accept_server(&["permessage-deflate; server_no_context_takeover; client_no_context_takeover, permessage-deflate; client_no_context_takeover; server_no_context_takeover"]);
    assert_eq!(answer, Some(deflate::VALUE));
    let answer = deflate::accept_server(&[
        "permessage-deflate; server_no_context_takeover; client_no_context_takeover",
        "PERMESSAGE-DEFLATE; CLIENT_NO_CONTEXT_TAKEOVER; SERVER_NO_CONTEXT_TAKEOVER",
    ]);
    assert_eq!(answer, Some(deflate::VALUE));
}

#[test]
fn the_client_checks_the_servers_answer() {
    let offered = &[deflate::VALUE];
    assert_eq!(deflate::check_client(offered, &[deflate::VALUE]), Ok(()));
    assert_eq!(
        deflate::check_client(offered, &["PERMESSAGE-DEFLATE; SERVER_NO_CONTEXT_TAKEOVER; CLIENT_NO_CONTEXT_TAKEOVER"]),
        Ok(())
    );
    assert_eq!(
        deflate::check_client(offered, &["permessage-deflate; client_no_context_takeover; server_no_context_takeover"]),
        Ok(())
    );
    assert_eq!(deflate::check_client(offered, &[]), Err("the server did not choose the extension we offered"));
    assert_eq!(
        deflate::check_client(offered, &["x-other"]),
        Err("the server chose an extension we did not offer")
    );
    // Both flags are required: this crate cannot take over a context either way.
    assert_eq!(
        deflate::check_client(offered, &["permessage-deflate"]),
        Err("the server did not agree to server_no_context_takeover")
    );
    assert_eq!(
        deflate::check_client(offered, &["permessage-deflate; server_no_context_takeover"]),
        Err("the server did not agree to client_no_context_takeover")
    );
    assert_eq!(
        deflate::check_client(offered, &["permessage-deflate; client_no_context_takeover"]),
        Err("the server did not agree to server_no_context_takeover")
    );
    // No parameter the client did not offer (RFC 7692 section 7.1): the bare
    // `no_context_takeover` was never offered, nor is a window size.
    assert_eq!(
        deflate::check_client(offered, &["permessage-deflate; no_context_takeover"]),
        Err("the server chose a parameter we did not offer")
    );
    assert_eq!(
        deflate::check_client(offered, &["permessage-deflate; server_no_context_takeover; client_no_context_takeover; client_max_window_bits=15"]),
        Err("the server chose a parameter we did not offer")
    );
    // An offer without the pair cannot be answered with it.
    assert_eq!(
        deflate::check_client(&["permessage-deflate; server_no_context_takeover"], &[deflate::VALUE]),
        Err("the server chose a parameter we did not offer")
    );
}

#[test]
fn a_server_compressed_message_is_read_by_a_client() {
    let message = "Hello, Hello, Hello! Hello, Hello, Hello!";
    let mut encoder = Encoder::deflate();
    let frame = encoder.text(message, true).unwrap();
    assert_eq!(frame[0], 0x80 | 0x40 | 0x1, "RSV1 and Text with FIN");
    assert_eq!(frame[1] & 0x80, 0, "a server frame is not masked");
    let events = from_server_deflate(&frame).unwrap();
    assert_eq!(events, vec![text(message)]);
}

#[test]
fn a_client_compressed_message_is_read_by_a_server() {
    let message = "Hello, Hello, Hello! Hello, Hello, Hello!";
    let mut encoder = Encoder::client_deflate(Box::new(|| KEY));
    let frame = encoder.text(message, true).unwrap();
    assert_eq!(frame[0], 0x80 | 0x40 | 0x1, "RSV1 and Text with FIN");
    assert_eq!(frame[1] & 0x80, 0x80, "a client frame is masked");
    let events = from_client_deflate(&frame).unwrap();
    assert_eq!(events, vec![text(message)]);
}

#[test]
fn a_binary_message_round_trips() {
    let data: Vec<u8> = (0..300u32).map(|i| (i * 7) as u8).collect();
    let mut encoder = Encoder::deflate();
    let frame = encoder.binary(&data, true).unwrap();
    assert_eq!(frame[0], 0x80 | 0x40 | 0x2, "RSV1 and Binary with FIN");
    let events = from_server_deflate(&frame).unwrap();
    assert_eq!(events, vec![binary(&data)]);
}

#[test]
fn a_fragmented_message_is_compressed_as_a_whole() {
    let mut encoder = Encoder::deflate();
    let first = encoder.text("Hello, ", false).unwrap();
    assert!(first.is_empty(), "nothing is written before the last fragment");
    let second = encoder.text("World!", true).unwrap();
    assert_eq!(second[0], 0x80 | 0x40 | 0x1, "RSV1 and Text with FIN");
    let events = from_server_deflate(&second).unwrap();
    assert_eq!(events, vec![text("Hello, World!")]);
}

#[test]
fn rsv1_is_an_error_on_a_control_frame() {
    let frame = client(0x80 | 0x40 | 0x9, b"hi");
    let result = from_client_deflate(&frame);
    assert!(matches!(result, Err(crate::close::Error::Protocol(_))), "{result:?}");
}

#[test]
fn rsv1_is_an_error_on_a_continuation_frame() {
    let mut bytes = client(0x80 | 0x1, b"Hello");
    bytes.extend(client(0x80 | 0x40 | 0x0, b" World"));
    let result = from_client_deflate(&bytes);
    assert!(matches!(result, Err(crate::close::Error::Protocol(_))), "{result:?}");
}

#[test]
fn rsv1_is_an_error_when_deflate_is_not_negotiated() {
    let frame = client(0x80 | 0x40 | 0x1, b"Hello");
    let mut decoder = Decoder::new(Role::Server, limits());
    let result = decoder.feed(&frame);
    assert!(matches!(result, Err(crate::close::Error::Protocol(_))), "{result:?}");
}

#[test]
fn rsv2_and_rsv3_are_always_an_error() {
    for bits in [0x20, 0x10, 0x30] {
        let frame = client(0x80 | bits | 0x1, b"Hello");
        let result = from_client_deflate(&frame);
        assert!(matches!(result, Err(crate::close::Error::Protocol(_))), "bits {bits:#x}: {result:?}");
    }
}

#[test]
fn the_size_limit_applies_after_decompression() {
    let small_limits = Limits::new(100);
    let big = "a".repeat(200);
    let mut encoder = Encoder::deflate();
    let frame = encoder.text(&big, true).unwrap();
    let mut decoder = Decoder::new_deflate(Role::Client, small_limits);
    let result = decoder.feed(&frame);
    assert!(matches!(result, Err(crate::close::Error::TooBig(_))), "{result:?}");
}

#[test]
fn a_message_under_the_limit_after_decompression_is_accepted() {
    let message = "Hello, World!";
    let mut encoder = Encoder::deflate();
    let frame = encoder.text(message, true).unwrap();
    let mut decoder = Decoder::new_deflate(Role::Client, limits());
    let mut rest = &frame[..];
    let mut events = Vec::new();
    while !rest.is_empty() {
        let (used, event) = decoder.feed(rest).unwrap();
        rest = &rest[used..];
        events.extend(event);
    }
    assert_eq!(events, vec![text(message)]);
}

#[test]
fn a_bad_compressed_payload_is_a_protocol_error() {
    let frame = client(0x80 | 0x40 | 0x1, &[0xFF, 0xFF, 0xFF, 0xFF]);
    let result = from_client_deflate(&frame);
    assert!(matches!(result, Err(crate::close::Error::Protocol(_))), "{result:?}");
}

#[test]
fn an_empty_message_round_trips() {
    let mut encoder = Encoder::deflate();
    let frame = encoder.text("", true).unwrap();
    assert_eq!(frame[0], 0x80 | 0x40 | 0x1);
    let events = from_server_deflate(&frame).unwrap();
    assert_eq!(events, vec![text("")]);
}

#[test]
fn interleaved_messages_are_refused_with_deflate() {
    let mut encoder = Encoder::deflate();
    encoder.text("Hello", false).unwrap();
    let result = encoder.binary(b"world", true);
    assert!(matches!(result, Err(crate::encode::SendError::Interleaved)), "{result:?}");
}

#[test]
fn control_frames_are_not_compressed() {
    let mut encoder = Encoder::deflate();
    let ping = encoder.ping(b"hi").unwrap();
    assert_eq!(ping[0] & 0x40, 0, "RSV1 is not set on a ping");
    let events = from_server_deflate(&ping).unwrap();
    assert_eq!(events, vec![Event::Ping(b"hi".to_vec())]);
}

#[test]
fn a_compressed_text_message_is_checked_for_utf8_after_decompression() {
    let invalid = [0xFF, 0xFE, 0xFD];
    let mut encoder = Encoder::deflate();
    let frame = encoder.binary(&invalid, true).unwrap();
    let mut text_frame = frame.clone();
    text_frame[0] = (text_frame[0] & !0x0F) | 0x1;
    let result = from_server_deflate(&text_frame);
    assert!(matches!(result, Err(crate::close::Error::BadUtf8(_))), "{result:?}");
}

#[test]
fn accept_deflate_negotiates_when_the_offer_has_the_pair() {
    let request = with(&[&format!("Sec-WebSocket-Extensions: {}", deflate::VALUE)]);
    let handshake = accept_deflate(&request, &[]).unwrap();
    assert!(handshake.deflate());
    let answer = handshake.response();
    let extensions = answer
        .headers()
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case("sec-websocket-extensions"))
        .map(|(_, v)| v.as_str());
    assert_eq!(extensions, Some(deflate::VALUE));
    // Without `accept_deflate` the same offer is never accepted.
    let handshake = accept(&request, &[]).unwrap();
    assert!(!handshake.deflate());
    let answer = handshake.response();
    assert!(answer.headers().iter().all(|(n, _)| !n.eq_ignore_ascii_case("sec-websocket-extensions")));
}

#[test]
fn accept_deflate_negotiates_what_a_browser_offers() {
    for offer in ["permessage-deflate; client_max_window_bits", "permessage-deflate"] {
        let request = with(&[&format!("Sec-WebSocket-Extensions: {offer}")]);
        let handshake = accept_deflate(&request, &[]).unwrap_or_else(|e| panic!("{offer:?}: {e:?}"));
        assert!(handshake.deflate(), "{offer:?}");
        let answer = handshake.response();
        let extensions: Vec<&str> = answer
            .headers()
            .iter()
            .filter(|(n, _)| n.eq_ignore_ascii_case("sec-websocket-extensions"))
            .map(|(_, v)| v.as_str())
            .collect();
        assert_eq!(extensions, vec![deflate::VALUE], "{offer:?}");
    }
}

#[test]
fn accept_deflate_declines_an_offer_it_cannot_take() {
    for offer in [
        "permessage-deflate; no_context_takeover",
        "permessage-deflate; client_max_window_bits=7",
        "permessage-deflate; server_max_window_bits=10",
        "permessage-deflate; unknown",
        "permessage-deflate; server_no_context_takeover; server_no_context_takeover",
    ] {
        let request = with(&[&format!("Sec-WebSocket-Extensions: {offer}")]);
        let handshake = accept_deflate(&request, &[]).unwrap_or_else(|e| panic!("{offer:?}: {e:?}"));
        assert!(!handshake.deflate(), "{offer:?}");
        let answer = handshake.response();
        assert!(
            answer.headers().iter().all(|(n, _)| !n.eq_ignore_ascii_case("sec-websocket-extensions")),
            "{offer:?}"
        );
    }
}

#[test]
fn accept_deflate_takes_the_offer_that_works_among_several() {
    // The first offer cannot be taken, the second can: the answer names the
    // extension once, and it is negotiated.
    let request = with(&["Sec-WebSocket-Extensions: permessage-deflate; server_max_window_bits=10, permessage-deflate; client_max_window_bits"]);
    let handshake = accept_deflate(&request, &[]).unwrap();
    assert!(handshake.deflate());
    let answer = handshake.response();
    let extensions: Vec<&str> = answer
        .headers()
        .iter()
        .filter(|(n, _)| n.eq_ignore_ascii_case("sec-websocket-extensions"))
        .map(|(_, v)| v.as_str())
        .collect();
    assert_eq!(extensions, vec![deflate::VALUE]);
    // None that can be taken: no extension in the answer.
    let request = with(&["Sec-WebSocket-Extensions: permessage-deflate; server_max_window_bits=10, permessage-deflate; unknown"]);
    let handshake = accept_deflate(&request, &[]).unwrap();
    assert!(!handshake.deflate());
}

#[test]
fn accept_deflate_negotiates_several_equivalent_offers_of_the_extension() {
    // Two offers of the extension, each with the pair and nothing else:
    // all are accepted, and the answer names the extension once.
    let request = with(&[&format!("Sec-WebSocket-Extensions: {v}, {v}", v = deflate::VALUE)]);
    let handshake = accept_deflate(&request, &[]).unwrap();
    assert!(handshake.deflate());
    let answer = handshake.response();
    let extensions: Vec<&str> = answer
        .headers()
        .iter()
        .filter(|(n, _)| n.eq_ignore_ascii_case("sec-websocket-extensions"))
        .map(|(_, v)| v.as_str())
        .collect();
    assert_eq!(extensions, vec![deflate::VALUE]);
}

#[test]
fn accept_deflate_still_checks_the_grammar_of_the_extensions_list() {
    let request = with(&["Sec-WebSocket-Extensions: foo; bar=\"open"]);
    assert!(matches!(accept_deflate(&request, &[]), Err(Refusal::Malformed(_))));
}

#[test]
fn with_deflate_offers_the_pair_and_check_takes_the_servers_agreement() {
    // The nonce of the RFC's example (section 4.1, as corrected by erratum 3150).
    let nonce: [u8; 16] = core::array::from_fn(|i| i as u8 + 1);
    let opening = Opening::with_deflate(nonce, &[]).unwrap();
    let bytes = opening.request("server.example.com", "/chat", &[]).unwrap();
    let request_text = String::from_utf8(bytes.clone()).unwrap();
    let extensions_line = format!("Sec-WebSocket-Extensions: {}\r\n", deflate::VALUE);
    assert!(request_text.contains(extensions_line.as_str()), "{request_text}");
    let request = match parse(&bytes) {
        Ok(Parsed::Done(request, used)) if used == bytes.len() => request,
        other => panic!("{other:?}"),
    };
    // The server agrees: the answer carries the pair, and the client takes it.
    let handshake = accept_deflate(&request, &[]).unwrap();
    assert!(handshake.deflate());
    let (status, headers) = answer_of(&handshake);
    assert_eq!(opening.check(status, &headers), Ok(None));
    assert!(opening.agreed_deflate(&headers));
    // The server declines (a plain `accept` never negotiates the extension),
    // which RFC 7692 allows: the connection opens without compression.
    let handshake = accept(&request, &[]).unwrap();
    assert!(!handshake.deflate());
    let (status, headers) = answer_of(&handshake);
    assert_eq!(opening.check(status, &headers), Ok(None));
    assert!(!opening.agreed_deflate(&headers));
}

#[test]
fn check_refuses_an_answer_with_a_parameter_never_offered() {
    let opening = Opening::with_deflate([9; 16], &[]).unwrap();
    // A correct answer to this opening's key, with no extension.
    let request = head(
        "GET / HTTP/1.1",
        &[
            "Host: h",
            "Upgrade: websocket",
            "Connection: Upgrade",
            &format!("Sec-WebSocket-Key: {}", opening.key()),
            "Sec-WebSocket-Version: 13",
        ],
    );
    let (_, good) = answer_of(&accept(&request, &[]).unwrap());
    let with_extension = |value: &str| {
        let mut headers = good.clone();
        headers.push(("Sec-WebSocket-Extensions".to_string(), value.to_string()));
        headers
    };
    // A decline is not an error.
    assert_eq!(opening.check(101, &good), Ok(None));
    // The bare `no_context_takeover` was never offered.
    assert_eq!(
        opening.check(101, &with_extension("permessage-deflate; no_context_takeover")),
        Err("the server chose a parameter we did not offer")
    );
    // Neither is a window size.
    assert_eq!(
        opening.check(
            101,
            &with_extension("permessage-deflate; server_no_context_takeover; client_no_context_takeover; client_max_window_bits=15")
        ),
        Err("the server chose a parameter we did not offer")
    );
    // Only one of the two flags: the other direction is not agreed.
    assert_eq!(
        opening.check(101, &with_extension("permessage-deflate; server_no_context_takeover")),
        Err("the server did not agree to client_no_context_takeover")
    );
    // The pair, agreed: the opening is taken.
    assert_eq!(opening.check(101, &with_extension(deflate::VALUE)), Ok(None));
}

#[test]
fn a_compressed_message_may_be_fragmented_across_frames() {
    let message = "Hello, Hello, Hello! Hello, Hello, Hello!";
    let compressed = deflate::compress(message.as_bytes());
    let mid = compressed.len() / 2;
    assert!(mid > 0 && mid < compressed.len());
    // RSV1 on the first frame only; the rest is a continuation.
    let mut bytes = client(0x40 | 0x1, &compressed[..mid]); // FIN clear, RSV1, text
    bytes.extend(client(0x80, &compressed[mid..])); // FIN, continuation
    let events = from_client_deflate(&bytes).unwrap();
    assert_eq!(events, vec![text(message)]);
}

#[test]
fn a_control_frame_may_sit_between_the_fragments_of_a_compressed_message() {
    let message = "Hello, Hello, Hello!";
    let compressed = deflate::compress(message.as_bytes());
    let mid = compressed.len() / 2;
    let mut bytes = client(0x40 | 0x1, &compressed[..mid]);
    bytes.extend(client(0x89, b"hi")); // a ping between the fragments
    bytes.extend(client(0x80, &compressed[mid..]));
    let events = from_client_deflate(&bytes).unwrap();
    assert_eq!(events, vec![Event::Ping(b"hi".to_vec()), text(message)]);
}

#[test]
fn a_compressed_message_fragmented_across_feeds_is_read_by_a_client() {
    let message = "Hello, Hello, Hello!";
    let compressed = deflate::compress(message.as_bytes());
    let mid = compressed.len() / 2;
    let first = unmasked(0x40 | 0x2, &compressed[..mid]); // FIN clear, RSV1, binary
    let last = unmasked(0x80, &compressed[mid..]);
    let mut decoder = Decoder::new_deflate(Role::Client, limits());
    let (used, event) = decoder.feed(&first).unwrap();
    assert_eq!(used, first.len());
    assert_eq!(event, None);
    let (used, event) = decoder.feed(&last).unwrap();
    assert_eq!(used, last.len());
    assert_eq!(event, Some(binary(message.as_bytes())));
}

#[test]
fn a_compressed_message_is_bounded_by_max_frame_in_total() {
    // Incompressible bytes: the compressed payload is longer than the input.
    // Split into two frames that each fit `max_frame`, while their total does
    // not: the message limit itself applies after decompression.
    let data: Vec<u8> = (0..100u32).map(|i| (i * 7) as u8).collect();
    let compressed = deflate::compress(&data);
    let mid = compressed.len() / 2;
    assert!(mid > 0 && mid < compressed.len());
    let limits = Limits { max_frame: compressed.len() - 1, max_message: 1 << 20 };
    let mut bytes = client(0x40 | 0x2, &compressed[..mid]); // FIN clear, RSV1, binary
    bytes.extend(client(0x80, &compressed[mid..]));
    let mut decoder = Decoder::new_deflate(Role::Server, limits);
    let mut rest = &bytes[..];
    let mut error = None;
    while !rest.is_empty() {
        match decoder.feed(rest) {
            Ok((used, _)) => {
                assert!(used > 0, "fed {} bytes and used none", rest.len());
                rest = &rest[used..];
            }
            Err(e) => {
                error = Some(e);
                break;
            }
        }
    }
    assert_eq!(error, Some(crate::close::Error::TooBig("a compressed message over the limit")));
}

/// "Hello, Hello, Hello! Hello, Hello, Hello!" as a raw DEFLATE stream
/// flushed with a sync flush by zlib (Python: `compressobj(wbits=-15)` and
/// `Z_SYNC_FLUSH`), with the trailing `00 00 ff ff` that RFC 7692 section
/// 7.2 removes from the payload. The stream has no final block.
const RFC7692_PAYLOAD: [u8; 17] = [
    0xf2, 0x48, 0xcd, 0xc9, 0xc9, 0xd7, 0x51, 0xf0, 0x40, 0xa2, 0x14, 0x51, 0x78, 0x30, 0x41, 0x00, 0x00,
];

#[test]
fn an_rfc7692_payload_written_by_zlib_is_read() {
    let frame = client(0x80 | 0x40 | 0x1, &RFC7692_PAYLOAD); // FIN, RSV1, text
    let events = from_client_deflate(&frame).unwrap();
    assert_eq!(events, vec![text("Hello, Hello, Hello! Hello, Hello, Hello!")]);
}

#[test]
fn an_rfc7692_payload_may_be_fragmented_across_frames() {
    let mid = RFC7692_PAYLOAD.len() / 2;
    let mut bytes = client(0x40 | 0x1, &RFC7692_PAYLOAD[..mid]); // FIN clear, RSV1, text
    bytes.extend(client(0x80, &RFC7692_PAYLOAD[mid..])); // FIN, continuation
    let events = from_client_deflate(&bytes).unwrap();
    assert_eq!(events, vec![text("Hello, Hello, Hello! Hello, Hello, Hello!")]);
}

#[test]
fn an_empty_rfc7692_payload_is_read() {
    // An empty message flushed with a sync flush is the empty stored block
    // alone; with its `00 00 ff ff` removed, one header byte is left.
    let frame = client(0x80 | 0x40 | 0x1, &[0x00]); // FIN, RSV1, text
    let events = from_client_deflate(&frame).unwrap();
    assert_eq!(events, vec![text("")]);
}

#[test]
fn a_complete_final_stream_is_read_too() {
    // The payload this crate's own encoder writes: a complete DEFLATE
    // stream with its final block set.
    let payload = deflate::compress(b"Hello, World!");
    let frame = unmasked(0x80 | 0x40 | 0x1, &payload); // FIN, RSV1, text
    let events = from_server_deflate(&frame).unwrap();
    assert_eq!(events, vec![text("Hello, World!")]);
}

#[test]
fn the_limit_applies_to_an_rfc7692_payload_after_decompression() {
    // A sync-flush-style stream of one stored block, with the trailing
    // `00 00 ff ff` of the empty stored block removed: a non-final stored
    // block of 200 bytes, then the empty stored block's header byte.
    let mut payload: Vec<u8> = vec![0x00]; // BFINAL=0, BTYPE=00, padding
    let len = 200u16;
    payload.extend_from_slice(&len.to_le_bytes());
    payload.extend_from_slice(&(!len).to_le_bytes());
    payload.extend_from_slice(&[b'a'; 200]);
    payload.push(0x00); // the empty stored block's header and padding
    let frame = client(0x80 | 0x40 | 0x2, &payload); // FIN, RSV1, binary
    let limits = Limits { max_frame: 1 << 20, max_message: 100 };
    let mut decoder = Decoder::new_deflate(Role::Server, limits);
    let result = decoder.feed(&frame);
    assert!(matches!(result, Err(crate::close::Error::TooBig(_))), "{result:?}");
}

#[test]
fn a_final_block_followed_by_a_zero_octet_is_the_rfcs_hello() {
    // RFC 7692 section 7.2.3.4: "Hello" as a block with BFINAL set.
    let payload = [0xf3, 0x48, 0xcd, 0xc9, 0xc9, 0x07, 0x00, 0x00];
    assert_eq!(deflate::decompress(&payload, 100), Ok(b"Hello".to_vec()));
    assert_eq!(deflate::compress(b"Hello").last(), Some(&0x00));
}

#[test]
fn the_client_takes_a_server_max_window_bits_the_server_adds() {
    // RFC 7692 section 7.1.2.1: a server may name it although the offer did
    // not. `inflate` reads any window up to 32 KiB, so 8 to 15 are taken.
    let offered = &[deflate::VALUE];
    for bits in 8..=15 {
        let answer = format!("{}; server_max_window_bits={bits}", deflate::VALUE);
        assert_eq!(deflate::check_client(offered, &[&answer]), Ok(()), "{answer}");
    }
    let answer = format!("{}; SERVER_MAX_WINDOW_BITS=\"12\"", deflate::VALUE);
    assert_eq!(deflate::check_client(offered, &[&answer]), Ok(()));
    // The window is a number from 8 to 15 without a leading zero.
    for bad in ["", "=7", "=16", "=08", "=+9", "=abc", "=", "=1e1"] {
        let answer = format!("{}; server_max_window_bits{bad}", deflate::VALUE);
        assert_eq!(
            deflate::check_client(offered, &[&answer]),
            Err("the server chose a bad server_max_window_bits"),
            "{answer}"
        );
    }
    // The answer still needs both flags, and an unasked
    // `client_max_window_bits` is still refused, with a value or without.
    assert_eq!(
        deflate::check_client(offered, &["permessage-deflate; server_max_window_bits=15"]),
        Err("the server did not agree to server_no_context_takeover")
    );
    for refused in ["client_max_window_bits=15", "client_max_window_bits=8", "client_max_window_bits"] {
        let answer = format!("{}; server_max_window_bits=12; {refused}", deflate::VALUE);
        assert_eq!(
            deflate::check_client(offered, &[&answer]),
            Err("the server chose a parameter we did not offer"),
            "{answer}"
        );
    }
    // A window the client asked for is a ceiling: the same or smaller.
    let asked = &["permessage-deflate; server_no_context_takeover; client_no_context_takeover; server_max_window_bits=10"];
    for (bits, ok) in [(8, true), (10, true), (11, false), (15, false)] {
        let answer = format!("{}; server_max_window_bits={bits}", deflate::VALUE);
        let want = if ok { Ok(()) } else { Err("the server chose a larger window than we offered") };
        assert_eq!(deflate::check_client(asked, &[&answer]), want, "{answer}");
    }
}

#[test]
fn a_connection_opens_when_the_server_adds_a_server_max_window_bits() {
    let opening = Opening::with_deflate([9; 16], &[]).unwrap();
    let request = head(
        "GET / HTTP/1.1",
        &[
            "Host: h",
            "Upgrade: websocket",
            "Connection: Upgrade",
            &format!("Sec-WebSocket-Key: {}", opening.key()),
            "Sec-WebSocket-Version: 13",
        ],
    );
    let (_, good) = answer_of(&accept(&request, &[]).unwrap());
    let mut headers = good.clone();
    headers.push(("Sec-WebSocket-Extensions".to_string(), format!("{}; server_max_window_bits=12", deflate::VALUE)));
    assert_eq!(opening.check(101, &headers), Ok(None));
    assert!(opening.agreed_deflate(&headers));
}
