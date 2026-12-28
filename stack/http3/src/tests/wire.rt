//! Integers, packet numbers, headers, frames and transport parameters.

use super::{Numbers, protected, unhex};
use crate::quic::error::{Discard, ErrorCode, TransportError};
use crate::quic::frame::{self, Direction, EcnCounts, Frame, MAX_STREAMS, Unsendable};
use crate::quic::header::{self, Header, HeaderError, Kind, Packet, Protected};
use crate::quic::params::{self, Params, PreferredAddress};
use crate::quic::varint::{self, Reader, TooLarge};
use crate::quic::{Side, number};
use crate::rfc9001_vectors::CLIENT_FRAMES;

#[test]
fn integers_read_as_in_appendix_a_1() {
    for (bytes, value) in [
        ("c2197c5eff14e88c", 151_288_809_941_952_652),
        ("9d7f3e7d", 494_878_333),
        ("7bbd", 15_293),
        ("25", 37),
        ("4025", 37),
    ] {
        assert_eq!(Reader::new(&unhex(bytes)).varint(), Some(value));
    }
}

#[test]
fn integers_take_the_fewest_bytes_and_come_back() {
    for (value, len) in [
        (0, 1),
        (63, 1),
        (64, 2),
        (16_383, 2),
        (16_384, 4),
        ((1 << 30) - 1, 4),
        (1 << 30, 8),
        (varint::MAX, 8),
    ] {
        let mut bytes = Vec::new();
        varint::write(value, &mut bytes).unwrap();
        assert_eq!((bytes.len(), varint::len(value)), (len, Ok(len)));
        assert_eq!(Reader::new(&bytes).varint(), Some(value));
        for cut in 0..len {
            let mut reader = Reader::new(&bytes[..cut]);
            assert_eq!((reader.varint(), reader.position()), (None, 0));
        }
    }
    let mut out = vec![7];
    assert_eq!(varint::write(varint::MAX + 1, &mut out), Err(TooLarge));
    assert_eq!(out, [7]);
}

#[test]
fn packet_numbers_are_cut_as_in_appendix_a_2() {
    assert_eq!(number::len(0xac5c02, Some(0xabe8b3)), Some(2));
    assert_eq!(number::len(0xace8fe, Some(0xabe8b3)), Some(3));
    // The last that one byte can tell apart, and the first that needs two.
    assert_eq!((number::len(127, None), number::len(128, None)), (Some(1), Some(2)));
    assert_eq!((number::len(1 << 31, Some(0)), number::len((1 << 31) + 1, Some(0))), (Some(4), None));
    assert_eq!(number::len(5, Some(5)), None);
    assert_eq!(number::len(varint::MAX + 1, Some(varint::MAX)), None);
}

#[test]
fn packet_numbers_are_restored_as_in_appendix_a_3() {
    assert_eq!(number::restore(0x9b32, 2, Some(0xa82f_30ea)), 0xa82f_9b32);
    // Below a border that the largest has passed, and above one that it hasn't.
    assert_eq!(number::restore(0xff, 1, Some(0x100)), 0xff);
    assert_eq!(number::restore(0x01, 1, Some(0xfe)), 0x101);
    // Neither below 0 nor above the last number.
    assert_eq!(number::restore(0xff, 1, None), 0xff);
    assert_eq!(number::restore(0, 1, Some(varint::MAX - 1)), varint::MAX - 0xff);
}

#[test]
fn a_number_that_was_cut_enough_is_always_restored() {
    let mut numbers = Numbers(1);
    let mut restored = 0;
    for _ in 0..20_000 {
        let acked = numbers.next() >> (2 + numbers.next() % 61);
        let sent = acked + 1 + (numbers.next() >> (33 + numbers.next() % 31));
        let Some(len) = number::len(sent, Some(acked)) else {
            continue;
        };
        let cut = (sent & ((1 << (8 * len)) - 1)) as u32;
        // The receiver has opened the acknowledged one, and maybe any up to this one.
        for largest in [acked, acked + (sent - acked) / 2, sent - 1] {
            assert_eq!(number::restore(cut, len, Some(largest)), sent);
        }
        restored += 1;
    }
    assert!(restored > 10_000);
}

const LONG_IDS: &str = "08 0102030405060708 04 a1a2a3a4";

#[test]
fn a_long_header_reads_up_to_its_number() {
    let mut initial = unhex(&format!("c3 00000001 {LONG_IDS} 02 7e7f 4015"));
    let number_at = initial.len();
    initial.extend_from_slice(&[9; 21]);
    let expected = Protected {
        kind: Kind::Initial,
        dcid: unhex("0102030405060708"),
        scid: unhex("a1a2a3a4"),
        token: unhex("7e7f"),
        spin: false,
        number_at,
    };
    assert_eq!(header::read(&initial, 0), Ok((Packet::Protected(expected), initial.len())));

    // The others have no token.
    for (first, kind) in [("d0", Kind::ZeroRtt), ("e0", Kind::Handshake)] {
        let mut packet = unhex(&format!("{first} 00000001 {LONG_IDS} 14"));
        packet.extend_from_slice(&[9; 20]);
        let read = protected(&packet);
        assert_eq!((read.kind, read.token.len(), read.number_at), (kind, 0, packet.len() - 20));
    }
}

#[test]
fn a_short_header_has_a_connection_id_of_our_length() {
    let mut packet = unhex("60 0102030405");
    packet.extend_from_slice(&[9; 20]);
    let Ok((Packet::Protected(read), len)) = header::read(&packet, 5) else { panic!() };
    assert_eq!((read.kind, read.spin, read.number_at, len), (Kind::OneRtt, true, 6, 26));
    assert_eq!(read.dcid, unhex("0102030405"));
    assert_eq!(header::read(&packet, 7), Err(Discard::NoSample));
    assert_eq!(header::read(&packet[..3], 5), Err(Discard::Cut));
}

#[test]
fn a_bad_header_drops_the_packet() {
    let ids = "00 00";
    let sample = "09".repeat(20);
    let long = "01".repeat(21);
    for (packet, reason) in [
        (String::new(), Discard::Cut),
        ("c0 000000".into(), Discard::Cut),
        ("c0 00000001 05 01020304".into(), Discard::Cut),
        (format!("80 00000001 {ids} 00 14 {sample}"), Discard::FixedBit),
        (format!("00 {sample}"), Discard::FixedBit),
        (format!("c0 00000001 15 {long} 00 00 14 {sample}"), Discard::ConnectionId),
        (format!("c0 00000001 00 15 {long} 00 14 {sample}"), Discard::ConnectionId),
        // A token and a length that go past the end, and a length under a sample.
        (format!("c0 00000001 {ids} 40ff {sample}"), Discard::Cut),
        (format!("c0 00000001 {ids} 00 15 {sample}"), Discard::Cut),
        (format!("c0 00000001 {ids} 00 13 {sample}"), Discard::NoSample),
        (format!("e0 00000001 {ids} ffffffffffffffff {sample}"), Discard::Cut),
        (format!("f0 00000001 {ids} {}", "09".repeat(15)), Discard::Cut),
        (format!("f0 00000001 {ids} {}", "09".repeat(16)), Discard::NoToken),
        (format!("80 00000000 {ids}"), Discard::Versions),
        (format!("80 00000000 {ids} 000001"), Discard::Versions),
    ] {
        assert_eq!(header::read(&unhex(&packet), 0), Err(reason), "{packet}");
    }
}

#[test]
fn another_version_may_have_longer_ids_and_no_fixed_bit() {
    let id = "01".repeat(255);
    let packet = unhex(&format!("80 6b3343cf ff {id} 00 1234"));
    let (dcid, scid) = (vec![1; 255], Vec::new());
    let read = Packet::OtherVersion { version: 0x6b33_43cf, dcid: dcid.clone(), scid: scid.clone() };
    assert_eq!(header::read(&packet, 0), Ok((read, packet.len())));

    let answer = header::write_version_negotiation(&dcid, &scid, &[1, 0x6b33_43cf]).unwrap();
    let read = Packet::VersionNegotiation { dcid: scid, scid: dcid, versions: vec![1, 0x6b33_43cf] };
    assert_eq!(header::read(&answer, 0), Ok((read, answer.len())));
    assert_eq!(header::write_version_negotiation(&[0; 256], &[], &[1]), Err(HeaderError::ConnectionId));
}

#[test]
fn a_datagram_splits_into_the_packets_of_one_connection() {
    let packet = |first: &str, id: &str| unhex(&format!("{first} 00000001 01 {id} 00 14 {}", "09".repeat(20)));
    let (one, other, two) = (packet("e0", "aa"), packet("e0", "bb"), packet("d0", "aa"));
    let short = [unhex("40 aa"), vec![9; 25]].concat();
    let datagram = [one.clone(), other.clone(), two.clone(), short].concat();
    let (mut kinds, mut ranges) = (Vec::new(), Vec::new());
    for (packet, range) in header::split(&datagram, 1) {
        let Packet::Protected(it) = packet else { panic!() };
        kinds.push(it.kind);
        ranges.push(range);
    }
    assert_eq!(kinds, [Kind::Handshake, Kind::ZeroRtt, Kind::OneRtt]);
    let after = one.len() + other.len();
    assert_eq!(ranges, [0..one.len(), after..after + two.len(), after + two.len()..datagram.len()]);

    // What doesn't read ends the datagram, and the packets before it stay.
    assert_eq!(header::split(&[one.clone(), vec![0; 40], one].concat(), 1).len(), 1);
}

#[test]
fn a_header_with_bad_parts_is_not_written() {
    let long = vec![0; 21];
    let header = Header::Handshake { dcid: Vec::new(), scid: long.clone() };
    assert_eq!(header.write(0, 1, 20), Err(HeaderError::ConnectionId));
    let header = Header::OneRtt { dcid: long, spin: false, key_phase: false };
    assert_eq!(header.write(0, 1, 20), Err(HeaderError::ConnectionId));
    let header = Header::OneRtt { dcid: Vec::new(), spin: false, key_phase: false };
    assert_eq!(header.write(0, 0, 20), Err(HeaderError::NumberLength));
    assert_eq!(header.write(0, 5, 20), Err(HeaderError::NumberLength));
    assert_eq!(header::write_retry(&[], &[1], &[]), Err(HeaderError::NoToken));
}

fn one_of_each() -> Vec<(Frame, &'static str)> {
    use Direction::{Bidirectional, Unidirectional};
    vec![
        (Frame::Padding(3), "000000"),
        (Frame::Ping, "01"),
        (Frame::Ack { ranges: vec![(7, 10)], delay: 64, ecn: None }, "02 0a 4040 00 03"),
        (
            Frame::Ack {
                ranges: vec![(20, 20), (10, 18), (0, 3)],
                delay: 0,
                ecn: Some(EcnCounts { ect0: 1, ect1: 2, ce: 3 }),
            },
            "03 14 00 02 00 0008 0503 010203",
        ),
        (Frame::ResetStream { stream: 4, code: 5, final_size: 100 }, "04 04 05 4064"),
        (Frame::StopSending { stream: 4, code: 5 }, "05 04 05"),
        (Frame::Crypto { offset: 1, data: vec![9, 8] }, "06 01 02 0908"),
        (Frame::NewToken { token: vec![7] }, "07 01 07"),
        (Frame::Stream { stream: 4, offset: 0, fin: false, data: vec![1] }, "0a 04 01 01"),
        (Frame::Stream { stream: 4, offset: 2, fin: true, data: Vec::new() }, "0f 04 02 00"),
        (Frame::MaxData { limit: 1 }, "10 01"),
        (Frame::MaxStreamData { stream: 1, limit: 2 }, "11 01 02"),
        (Frame::MaxStreams { direction: Bidirectional, limit: 3 }, "12 03"),
        (Frame::MaxStreams { direction: Unidirectional, limit: MAX_STREAMS }, "13 d000000000000000"),
        (Frame::DataBlocked { limit: 1 }, "14 01"),
        (Frame::StreamDataBlocked { stream: 1, limit: 2 }, "15 01 02"),
        (Frame::StreamsBlocked { direction: Bidirectional, limit: 3 }, "16 03"),
        (Frame::StreamsBlocked { direction: Unidirectional, limit: 3 }, "17 03"),
        (
            Frame::NewConnectionId { sequence: 2, retire_prior_to: 2, id: vec![5; 4], reset_token: [6; 16] },
            "18 02 02 04 05050505 06060606060606060606060606060606",
        ),
        (Frame::RetireConnectionId { sequence: 1 }, "19 01"),
        (Frame::PathChallenge([1; 8]), "1a 0101010101010101"),
        (Frame::PathResponse([1; 8]), "1b 0101010101010101"),
        (
            Frame::Close { code: ErrorCode::from_alert(40), frame_type: 6, reason: b"no".to_vec() },
            "1c 4128 06 02 6e6f",
        ),
        (Frame::CloseApplication { code: 1, reason: Vec::new() }, "1d 01 00"),
        (Frame::HandshakeDone, "1e"),
    ]
}

#[test]
fn every_frame_is_written_as_the_rfc_draws_it_and_reads_back() {
    for (frame, bytes) in one_of_each() {
        let bytes = unhex(bytes);
        let mut out = vec![0xee];
        frame.encode(&mut out).unwrap();
        assert_eq!(out[1..], bytes, "{frame:?}");
        assert_eq!(frame::decode(&bytes), Ok((frame.clone(), bytes.len())));
        assert_eq!(frame.kind(), bytes[0] as u64);

        // Cut anywhere it is refused, but for PADDING, which is then only shorter.
        if !matches!(frame, Frame::Padding(_)) {
            for cut in 1..bytes.len() {
                let error = TransportError { code: ErrorCode::FRAME_ENCODING_ERROR, frame_type: frame.kind() };
                assert_eq!(frame::decode(&bytes[..cut]), Err(error), "{frame:?} cut to {cut}");
            }
        }
    }
}

#[test]
fn a_stream_frame_with_no_length_takes_the_rest() {
    let stream = |fin| Frame::Stream { stream: 4, offset: 0, fin, data: vec![1, 2, 3] };
    assert_eq!(frame::decode(&unhex("08 04 010203")), Ok((stream(false), 5)));
    assert_eq!(frame::decode(&unhex("09 04 010203")), Ok((stream(true), 5)));
    let offset = Frame::Stream { stream: 4, offset: 7, fin: false, data: vec![1] };
    assert_eq!(frame::decode(&unhex("0c 04 07 01")), Ok((offset, 4)));
}

fn refused(bytes: &str) -> (ErrorCode, u64) {
    let error = frame::decode(&unhex(bytes)).unwrap_err();
    (error.code, error.frame_type)
}

#[test]
fn frames_with_bad_values_are_encoding_errors() {
    let token = "06".repeat(16);
    for (bytes, kind) in [
        // A range below 0, a gap below 0, and a second range below 0.
        ("02 03 00 00 04".to_string(), 0x02),
        ("02 03 00 01 02 0000".into(), 0x02),
        ("02 0a 00 01 00 0009".into(), 0x02),
        // More ranges than there are bytes for.
        ("02 0a 00 ffffffffffffffff 00".into(), 0x02),
        // An end past 2^62 - 1.
        ("06 ffffffffffffffff 01 00".into(), 0x06),
        ("0e 00 ffffffffffffffff 01 00".into(), 0x0e),
        ("07 00".into(), 0x07),
        // One more than 2^60 streams.
        ("12 d000000000000001".into(), 0x12),
        ("17 d000000000000001".into(), 0x17),
        // Retiring what comes later, and IDs of 0 and 21 bytes.
        (format!("18 01 02 01 05 {token}"), 0x18),
        (format!("18 01 00 00 {token}"), 0x18),
        (format!("18 01 00 15 {} {token}", "05".repeat(21)), 0x18),
        // Types that no frame has.
        ("1f".into(), 0x1f),
        ("4040".into(), 0x40),
    ] {
        assert_eq!(refused(&bytes), (ErrorCode::FRAME_ENCODING_ERROR, kind), "{bytes}");
    }
    // The end may be 2^62 - 1 itself, and the ID may have 20 bytes.
    assert!(frame::decode(&unhex("06 fffffffffffffffe 01 00")).is_ok());
    assert!(frame::decode(&unhex(&format!("18 01 00 14 {} {token}", "05".repeat(20)))).is_ok());
}

#[test]
fn a_type_in_a_longer_form_is_a_violation() {
    assert_eq!(refused("4001"), (ErrorCode::PROTOCOL_VIOLATION, 0x01));
    assert_eq!(refused("80000001"), (ErrorCode::PROTOCOL_VIOLATION, 0x01));
}

#[test]
fn a_frame_that_a_peer_would_refuse_is_not_written() {
    let id = |retire_prior_to, len| {
        Frame::NewConnectionId { sequence: 1, retire_prior_to, id: vec![0; len], reset_token: [0; 16] }
    };
    for frame in [
        Frame::Padding(0),
        Frame::Ack { ranges: Vec::new(), delay: 0, ecn: None },
        Frame::Ack { ranges: vec![(5, 4)], delay: 0, ecn: None },
        // Two ranges that touch, that rise, and one after 0.
        Frame::Ack { ranges: vec![(5, 6), (3, 4)], delay: 0, ecn: None },
        Frame::Ack { ranges: vec![(1, 2), (5, 6)], delay: 0, ecn: None },
        Frame::Ack { ranges: vec![(0, 2), (0, 0)], delay: 0, ecn: None },
        Frame::NewToken { token: Vec::new() },
        Frame::Stream { stream: 0, offset: varint::MAX, fin: false, data: vec![0] },
        Frame::MaxStreams { direction: Direction::Bidirectional, limit: MAX_STREAMS + 1 },
        id(2, 8),
        id(0, 0),
        id(0, 21),
        // The first value fits and the second doesn't.
        Frame::StopSending { stream: 1, code: varint::MAX + 1 },
    ] {
        let mut out = vec![1, 2];
        assert_eq!(frame.encode(&mut out), Err(Unsendable), "{frame:?}");
        assert_eq!(out, [1, 2]);
    }
}

#[test]
fn each_packet_takes_only_its_frames() {
    // Table 3 and section 12.5 of RFC 9000: Initial, 0-RTT, Handshake, 1-RTT.
    for (frame, bytes) in one_of_each() {
        let allowed = match frame.kind() {
            0x00 | 0x01 | 0x1c => [true, true, true, true],
            0x02 | 0x03 | 0x06 => [true, false, true, true],
            0x07 | 0x19 | 0x1b | 0x1e => [false, false, false, true],
            _ => [false, true, false, true],
        };
        let bytes = unhex(bytes);
        let violation = TransportError { code: ErrorCode::PROTOCOL_VIOLATION, frame_type: frame.kind() };
        let packets = [Kind::Initial, Kind::ZeroRtt, Kind::Handshake, Kind::OneRtt];
        for (packet, allowed) in packets.into_iter().zip(allowed) {
            let expected = if allowed { Ok(vec![frame.clone()]) } else { Err(violation) };
            assert_eq!(frame::decode_all(&bytes, packet, Side::Server), expected, "{frame:?} in {packet:?}");
        }
        // A client may send all but two.
        let expected = if matches!(frame.kind(), 0x07 | 0x1e) { Err(violation) } else { Ok(vec![frame]) };
        assert_eq!(frame::decode_all(&bytes, Kind::OneRtt, Side::Client), expected);
    }
}

#[test]
fn a_payload_is_all_its_frames_and_never_empty() {
    let (mut payload, mut frames) = (Vec::new(), Vec::new());
    for (frame, _) in one_of_each() {
        frame.encode(&mut payload).unwrap();
        frames.push(frame);
    }
    assert_eq!(frame::decode_all(&payload, Kind::OneRtt, Side::Server), Ok(frames));
    let error = TransportError { code: ErrorCode::PROTOCOL_VIOLATION, frame_type: 0 };
    assert_eq!(frame::decode_all(&[], Kind::OneRtt, Side::Server), Err(error));
}

#[test]
fn only_some_frames_ask_for_an_acknowledgment() {
    for (frame, _) in one_of_each() {
        assert_eq!(frame.is_ack_eliciting(), !matches!(frame.kind(), 0x00 | 0x02 | 0x03 | 0x1c | 0x1d));
    }
}

fn all_params() -> Params {
    Params {
        original_destination_connection_id: Some(vec![1; 8]),
        max_idle_timeout: 30_000,
        stateless_reset_token: Some([2; 16]),
        max_udp_payload_size: 1200,
        initial_max_data: 1 << 20,
        initial_max_stream_data_bidi_local: 1,
        initial_max_stream_data_bidi_remote: 2,
        initial_max_stream_data_uni: 3,
        initial_max_streams_bidi: MAX_STREAMS,
        initial_max_streams_uni: 4,
        ack_delay_exponent: 20,
        max_ack_delay: (1 << 14) - 1,
        disable_active_migration: true,
        preferred_address: Some(PreferredAddress {
            ipv4: ([192, 0, 2, 1], 443),
            ipv6: ([3; 16], 8443),
            id: vec![4; 20],
            reset_token: [5; 16],
        }),
        active_connection_id_limit: 5,
        initial_source_connection_id: Some(Vec::new()),
        retry_source_connection_id: Some(vec![6; 20]),
    }
}

#[test]
fn transport_parameters_come_back_and_absent_ones_have_defaults() {
    let bytes = all_params().encode(Side::Server).unwrap();
    assert_eq!(params::decode(&bytes, Side::Server), Ok(all_params()));
    let default = Params::default();
    assert_eq!(params::decode(&[], Side::Client), Ok(default.clone()));
    assert_eq!(default.encode(Side::Client), Some(Vec::new()));
    assert_eq!((default.max_udp_payload_size, default.active_connection_id_limit), (65527, 2));
    assert_eq!((default.ack_delay_exponent, default.max_ack_delay), (3, 25));
}

/// The client's parameters inside the ClientHello of RFC 9001 A.2.
#[test]
fn the_parameters_of_the_rfcs_client_hello_read() {
    let hello = unhex(CLIENT_FRAMES);
    let start = hello.windows(4).position(|it| it == [0x00, 0x39, 0x00, 0x32]).unwrap() + 4;
    let read = params::decode(&hello[start..start + 0x32], Side::Client);
    let expected = Params {
        initial_max_data: varint::MAX,
        initial_max_stream_data_bidi_local: 65535,
        initial_max_stream_data_bidi_remote: 65535,
        initial_max_stream_data_uni: 65535,
        initial_max_streams_bidi: 16,
        initial_max_streams_uni: 16,
        max_idle_timeout: 30_000,
        initial_source_connection_id: Some(unhex("8394c8f03e515708")),
        ..Params::default()
    };
    assert_eq!(read, Ok(expected));
}

#[test]
fn bad_transport_parameters_are_refused() {
    let error = TransportError { code: ErrorCode::TRANSPORT_PARAMETER_ERROR, frame_type: 0 };
    let address = "00".repeat(24);
    let token = "06".repeat(16);
    for bytes in [
        // Cut, sent twice (known or not), and an integer with bytes after it or none.
        "01".to_string(),
        "01 02 05".into(),
        "01 01 05 01 01 05".into(),
        "1b 00 1b 00".into(),
        "01 02 0505".into(),
        "01 00".into(),
        // The limits of section 18.2.
        "03 02 44af".into(),
        "08 08 d000000000000001".into(),
        "09 08 d000000000000001".into(),
        "0a 01 15".into(),
        "0b 04 80004000".into(),
        "0c 01 00".into(),
        "0e 01 01".into(),
        "02 01 00".into(),
        format!("0f 15 {}", "05".repeat(21)),
        // A preferred address with no connection ID, and one that is too long.
        format!("0d 29 {address} 00 {token}"),
        format!("0d 2b {address} 01 05 {token} 00"),
    ] {
        assert_eq!(params::decode(&unhex(&bytes), Side::Server), Err(error), "{bytes}");
    }
    assert!(params::decode(&unhex(&format!("0d 2a {address} 01 05 {token}")), Side::Server).is_ok());
    // An unknown one is ignored.
    assert_eq!(params::decode(&unhex("1b 02 ffff"), Side::Client), Ok(Params::default()));
}

#[test]
fn a_client_may_not_send_a_servers_parameters() {
    let only = |change: fn(&mut Params, Params)| {
        let mut params = Params::default();
        change(&mut params, all_params());
        params
    };
    for params in [
        only(|it, all| it.original_destination_connection_id = all.original_destination_connection_id),
        only(|it, all| it.stateless_reset_token = all.stateless_reset_token),
        only(|it, all| it.preferred_address = all.preferred_address),
        only(|it, all| it.retry_source_connection_id = all.retry_source_connection_id),
    ] {
        assert_eq!(params.encode(Side::Client), None);
        let bytes = params.encode(Side::Server).unwrap();
        assert!(params::decode(&bytes, Side::Server).is_ok() && params::decode(&bytes, Side::Client).is_err());
    }
}
