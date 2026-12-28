//! Connection IDs and stateless resets (RFC 9000 sections 5.1, 7.3 and 10.3).

use super::Numbers;
use crate::quic::Side;
use crate::quic::error::{ErrorCode, TransportError};
use crate::quic::frame::Frame;
use crate::quic::ids::{Ids, MAX_ISSUED, MAX_RESET, Seen, check_params, write_reset};
use crate::quic::params::{Params, PreferredAddress};
use std::collections::{BTreeSet, VecDeque};

const OURS: &[u8] = b"ours";
const THEIRS: &[u8] = b"theirs";

fn with_limit(limit: u64) -> Params {
    Params { active_connection_id_limit: limit, ..Params::default() }
}

/// This side takes `ours` IDs and the peer `theirs`.
fn ids(ours: u64, theirs: u64) -> Ids {
    let mut it = Ids::new(&with_limit(ours), OURS, THEIRS);
    it.on_params(&with_limit(theirs)).unwrap();
    it
}

/// The ID of the peer with this sequence number.
fn id(sequence: u64) -> Vec<u8> {
    format!("id {sequence}").into_bytes()
}

fn token(sequence: u64) -> [u8; 16] {
    [(sequence as u8).wrapping_add(100); 16]
}

fn new(sequence: u64, retire_prior_to: u64) -> Frame {
    Frame::NewConnectionId { sequence, retire_prior_to, id: id(sequence), reset_token: token(sequence) }
}

fn retire(sequence: u64) -> Frame {
    Frame::RetireConnectionId { sequence }
}

fn frames(it: &mut Ids) -> Vec<Frame> {
    let frames: Vec<Frame> = std::iter::from_fn(|| it.next_frame(1_200)).take(1_000).collect();
    assert!(frames.len() < 1_000);
    frames
}

fn fails(it: &mut Ids, frame: &Frame, code: ErrorCode) {
    let frame_type = if matches!(frame, Frame::RetireConnectionId { .. }) { 0x19 } else { 0x18 };
    assert_eq!(it.on_frame(frame, 0), Err(TransportError { code, frame_type }), "{frame:?}");
}

fn datagram(token: [u8; 16], len: usize) -> Vec<u8> {
    let mut out = vec![0x41; len - 16];
    out.extend(token);
    out
}

#[test]
fn the_peer_gets_as_many_ids_as_it_takes() {
    for (limit, needed) in [(2, 1), (3, 2), (MAX_ISSUED as u64, MAX_ISSUED - 1), (1 << 60, MAX_ISSUED - 1)] {
        let mut it = ids(2, limit);
        assert_eq!(it.needed(), needed);
        let issued: Vec<u64> = (0..9).filter_map(|value| it.issue(&[value; 4], [value; 16])).collect();
        assert_eq!(issued, (1..=needed as u64).collect::<Vec<u64>>());
        assert_eq!(it.needed(), 0);
        let sent: Vec<Frame> = (0..needed as u8)
            .map(|value| Frame::NewConnectionId {
                sequence: value as u64 + 1,
                retire_prior_to: 0,
                id: vec![value; 4],
                reset_token: [value; 16],
            })
            .collect();
        assert_eq!(frames(&mut it), sent);
        assert_eq!(it.sequence_of(OURS), Some(0));
        assert_eq!((it.sequence_of(&[0; 4]), it.sequence_of(b"none")), (Some(1), None));
    }
}

#[test]
fn no_id_is_issued_before_the_peer_says_how_many() {
    let mut it = Ids::new(&with_limit(2), OURS, THEIRS);
    assert_eq!((it.needed(), it.issue(b"next", [0; 16])), (0, None));
}

#[test]
fn a_new_id_has_the_length_of_the_first_and_is_new() {
    let mut it = ids(2, 4);
    assert_eq!(it.issue(b"abc", [0; 16]), None);
    assert_eq!(it.issue(b"abcde", [0; 16]), None);
    assert_eq!(it.issue(OURS, [0; 16]), None);
    assert_eq!(it.issue(b"abcd", [0; 16]), Some(1));
    assert_eq!(it.issue(b"abcd", [0; 16]), None);
}

#[test]
fn a_retired_id_is_replaced() {
    let mut it = ids(2, 2);
    it.issue(b"abcd", [1; 16]);
    frames(&mut it);
    assert_eq!(it.on_frame(&retire(0), 1), Ok(Some(OURS.to_vec())));
    assert_eq!((it.sequence_of(OURS), it.needed()), (None, 1));
    // The same frame again, sent because its packet seemed lost.
    assert_eq!(it.on_frame(&retire(0), 1), Ok(None));
    assert_eq!(it.issue(b"efgh", [2; 16]), Some(2));
}

#[test]
fn an_id_that_the_peer_cannot_have_is_not_retired() {
    let mut it = ids(2, 3);
    it.issue(b"abcd", [1; 16]);
    // Issued, but not told yet.
    fails(&mut it.clone(), &retire(1), ErrorCode::PROTOCOL_VIOLATION);
    frames(&mut it);
    assert_eq!(it.clone().on_frame(&retire(1), 0), Ok(Some(b"abcd".to_vec())));
    fails(&mut it, &retire(2), ErrorCode::PROTOCOL_VIOLATION);
    // Nor the one on the very packet that asks for it.
    fails(&mut it, &retire(0), ErrorCode::PROTOCOL_VIOLATION);
}

#[test]
fn a_side_without_ids_issues_none_and_none_can_be_retired() {
    let mut it = Ids::new(&with_limit(2), b"", THEIRS);
    it.on_params(&with_limit(4)).unwrap();
    assert_eq!((it.needed(), it.issue(b"", [0; 16])), (0, None));
    assert_eq!(it.on_frame(&retire(0), 1).unwrap_err().code, ErrorCode::PROTOCOL_VIOLATION);
}

#[test]
fn a_peer_without_ids_gives_none() {
    let mut it = Ids::new(&with_limit(2), OURS, b"");
    it.on_params(&with_limit(2)).unwrap();
    assert_eq!(it.take_unused(), None);
    assert_eq!(it.destination(), b"");
    fails(&mut it, &new(1, 0), ErrorCode::PROTOCOL_VIOLATION);
}

#[test]
fn the_peers_ids_are_kept_up_to_the_limit() {
    let mut it = ids(3, 2);
    assert_eq!(it.destination(), THEIRS);
    for sequence in [1, 2, 1, 2] {
        assert_eq!(it.on_frame(&new(sequence, 0), 0), Ok(None));
    }
    assert_eq!((it.id(1), it.id(2), it.id(3)), (Some(&id(1)[..]), Some(&id(2)[..]), None));
    assert_eq!(it.destination(), THEIRS);
    fails(&mut it.clone(), &new(3, 0), ErrorCode::CONNECTION_ID_LIMIT_ERROR);
    // One more is fine if it takes the place of another.
    assert_eq!(it.on_frame(&new(3, 1), 0), Ok(None));
    assert_eq!((it.id(0), it.destination()), (None, &id(1)[..]));
    assert_eq!(frames(&mut it), [retire(0)]);
}

#[test]
fn ids_that_are_still_on_their_way_count() {
    let mut it = ids(3, 2);
    fails(&mut it.clone(), &new(3, 0), ErrorCode::CONNECTION_ID_LIMIT_ERROR);
    fails(&mut it.clone(), &new(u64::MAX >> 2, 0), ErrorCode::CONNECTION_ID_LIMIT_ERROR);
    it.on_frame(&new(2, 0), 0).unwrap();
    fails(&mut it.clone(), &new(3, 0), ErrorCode::CONNECTION_ID_LIMIT_ERROR);
    it.on_frame(&new(1, 0), 0).unwrap();
    assert_eq!(it.id(1), Some(&id(1)[..]));
    // Those that never came and are to be retired no longer count.
    let mut it = ids(3, 2);
    it.on_frame(&new(2, 0), 0).unwrap();
    it.on_frame(&new(4, 2), 0).unwrap();
    fails(&mut it.clone(), &new(5, 2), ErrorCode::CONNECTION_ID_LIMIT_ERROR);
    it.on_frame(&new(1 << 60, 1 << 60), 0).unwrap();
    assert_eq!(it.destination(), id(1 << 60));
}

#[test]
fn an_id_that_comes_after_its_end_is_retired_at_once() {
    let mut it = ids(3, 2);
    it.on_frame(&new(3, 2), 0).unwrap();
    assert_eq!(frames(&mut it), [retire(0)]);
    it.on_frame(&new(1, 0), 0).unwrap();
    assert_eq!((it.id(1), it.destination()), (None, &id(3)[..]));
    assert_eq!(frames(&mut it), [retire(1)]);
    // A lower `retire_prior_to` changes nothing.
    it.on_frame(&new(2, 1), 0).unwrap();
    assert_eq!(frames(&mut it), []);
    assert_eq!(it.id(2), Some(&id(2)[..]));
}

#[test]
fn an_id_that_was_given_up_does_not_come_back() {
    let mut it = ids(3, 2);
    it.on_frame(&new(1, 0), 0).unwrap();
    assert_eq!(it.retire(1), Ok(true));
    it.on_frame(&new(1, 0), 0).unwrap();
    assert_eq!(it.id(1), None);
    assert_eq!(it.retire(1), Ok(false));
    assert_eq!(frames(&mut it), [retire(1)]);
}

#[test]
fn one_id_has_one_number_and_one_token() {
    let mut it = ids(4, 2);
    it.on_frame(&new(1, 0), 0).unwrap();
    let with = |sequence, id: Vec<u8>, reset_token| Frame::NewConnectionId {
        sequence,
        retire_prior_to: 0,
        id,
        reset_token,
    };
    for frame in [
        with(1, id(2), token(1)),
        with(1, id(1), token(2)),
        with(2, id(1), token(2)),
        with(2, id(2), token(1)),
        with(2, THEIRS.to_vec(), token(2)),
        // The number of the ID from the handshake.
        with(0, THEIRS.to_vec(), token(0)),
    ] {
        fails(&mut it.clone(), &frame, ErrorCode::PROTOCOL_VIOLATION);
    }
    it.on_frame(&with(2, id(2), token(2)), 0).unwrap();
}

#[test]
fn a_new_path_gets_an_id_that_no_other_had() {
    let mut it = ids(3, 2);
    assert_eq!(it.take_unused(), None);
    it.on_frame(&new(1, 0), 0).unwrap();
    it.on_frame(&new(2, 0), 0).unwrap();
    assert_eq!((it.take_unused(), it.take_unused(), it.take_unused()), (Some(1), Some(2), None));
    // The one in use can't be given up.
    assert_eq!(it.retire(0), Ok(false));
    assert!(it.switch_to(2) && !it.switch_to(7));
    assert_eq!(it.destination(), id(2));
    assert_eq!((it.retire(0), it.retire(2)), (Ok(true), Ok(false)));
    assert_eq!(frames(&mut it), [retire(0)]);
}

#[test]
fn when_the_id_in_use_is_retired_a_fresh_one_takes_over() {
    let mut it = ids(4, 2);
    for sequence in 1..=3 {
        it.on_frame(&new(sequence, 0), 0).unwrap();
    }
    // Another path has the first of them.
    assert_eq!(it.take_unused(), Some(1));
    it.on_frame(&new(4, 1), 0).unwrap();
    assert_eq!(it.destination(), id(2));
    assert_eq!(it.take_unused(), Some(3));

    // Without a fresh one, it shares that of the other path.
    let mut it = ids(2, 2);
    it.on_frame(&new(1, 0), 0).unwrap();
    assert_eq!(it.take_unused(), Some(1));
    let frame = Frame::NewConnectionId { sequence: 1, retire_prior_to: 1, id: id(1), reset_token: token(1) };
    it.on_frame(&frame, 0).unwrap();
    assert_eq!(it.destination(), id(1));
}

#[test]
fn a_peer_that_leaves_no_id_breaks_the_rules() {
    let mut it = ids(2, 2);
    it.on_frame(&new(1, 0), 0).unwrap();
    it.retire(1).unwrap();
    let frame = Frame::NewConnectionId { sequence: 1, retire_prior_to: 1, id: id(1), reset_token: token(1) };
    fails(&mut it, &frame, ErrorCode::PROTOCOL_VIOLATION);
}

#[test]
fn a_peer_that_never_acknowledges_a_retired_id_is_stopped() {
    let mut it = ids(2, 2);
    for sequence in 1..=8 {
        it.on_frame(&new(sequence, sequence), 0).unwrap();
        frames(&mut it);
    }
    fails(&mut it.clone(), &new(9, 9), ErrorCode::CONNECTION_ID_LIMIT_ERROR);
    it.on_acked(&retire(0));
    it.on_frame(&new(9, 9), 0).unwrap();
}

#[test]
fn a_lost_frame_is_sent_again_while_it_matters() {
    let mut it = ids(3, 2);
    it.issue(b"abcd", [1; 16]);
    it.on_frame(&new(1, 1), 0).unwrap();
    let sent = frames(&mut it);
    assert_eq!(sent.len(), 2);
    sent.iter().for_each(|frame| it.on_lost(frame));
    assert_eq!(frames(&mut it), sent);
    assert_eq!(frames(&mut it), []);
    // The peer has retired one, and has acknowledged the other.
    it.on_frame(&retire(1), 0).unwrap();
    it.on_acked(&sent[0]);
    sent.iter().for_each(|frame| it.on_lost(frame));
    assert_eq!(frames(&mut it), []);
}

#[test]
fn frames_fit_in_the_room_they_get() {
    let mut it = ids(3, 2);
    it.issue(b"abcd", [1; 16]);
    it.on_frame(&new(1, 1), 0).unwrap();
    for room in 0..2 {
        assert_eq!(it.next_frame(room), None);
    }
    assert_eq!(it.next_frame(2), Some(retire(0)));
    // The type, two numbers, a length, the ID and the token.
    assert_eq!(it.next_frame(23), None);
    assert!(matches!(it.next_frame(24), Some(Frame::NewConnectionId { sequence: 1, .. })));
}

#[test]
fn the_preferred_address_brings_an_id() {
    let address = PreferredAddress { ipv4: ([0; 4], 0), ipv6: ([0; 16], 0), id: id(1), reset_token: token(1) };
    let theirs = Params { preferred_address: Some(address.clone()), ..Params::default() };
    let mut it = Ids::new(&with_limit(2), OURS, THEIRS);
    it.on_params(&theirs).unwrap();
    assert_eq!(it.on_frame(&new(1, 0), 0), Ok(None));
    fails(&mut it, &new(2, 0), ErrorCode::CONNECTION_ID_LIMIT_ERROR);
    assert_eq!(it.take_unused(), Some(1));

    // Not from a server whose ID has no bytes.
    let error = Ids::new(&with_limit(2), OURS, b"").on_params(&theirs).unwrap_err();
    assert_eq!(error, TransportError { code: ErrorCode::TRANSPORT_PARAMETER_ERROR, frame_type: 0 });

    // This side's own counts as well.
    let ours = Params { preferred_address: Some(address), ..Params::default() };
    let mut it = Ids::new(&ours, b"four", THEIRS);
    it.on_params(&with_limit(3)).unwrap();
    assert_eq!((it.sequence_of(&id(1)), it.needed()), (Some(1), 1));
    assert_eq!(it.issue(b"abcd", [0; 16]), Some(2));
    assert_eq!(it.on_frame(&retire(1), 0), Ok(Some(id(1))));
}

#[test]
fn a_reset_is_known_by_the_token_of_an_id_in_use() {
    let mut it = Ids::new(&with_limit(3), OURS, THEIRS);
    assert!(!it.is_reset(&datagram(token(0), 40)));
    it.on_params(&Params { stateless_reset_token: Some(token(0)), ..Params::default() }).unwrap();
    assert!(it.is_reset(&datagram(token(0), 40)) && it.is_reset(&datagram(token(0), 21)));
    assert!(!it.is_reset(&datagram(token(0), 20)));
    assert!(!it.is_reset(&token(0)[1..]) && !it.is_reset(&[]));
    for at in 0..16 {
        let mut wrong = token(0);
        wrong[at] ^= 1;
        assert!(!it.is_reset(&datagram(wrong, 40)));
    }
    // Not that of an ID that was never used, nor of one that was given up.
    it.on_frame(&new(1, 0), 0).unwrap();
    assert!(!it.is_reset(&datagram(token(1), 40)));
    it.switch_to(1);
    assert!(it.is_reset(&datagram(token(1), 40)) && it.is_reset(&datagram(token(0), 40)));
    it.retire(0).unwrap();
    assert!(it.is_reset(&datagram(token(1), 40)) && !it.is_reset(&datagram(token(0), 40)));
}

#[test]
fn a_reset_looks_like_a_short_packet_and_is_shorter_than_its_cause() {
    for first in [0x00, 0xff] {
        let random = [first; MAX_RESET];
        for (received, len) in [(0, None), (21, None), (22, Some(21)), (42, Some(41)), (43, Some(42)), (1_200, Some(42))] {
            let reset = write_reset(&token(7), received, &random);
            assert_eq!(reset.as_ref().map(Vec::len), len, "{received}");
            let Some(reset) = reset else { continue };
            assert_eq!(reset[0] & 0xc0, 0x40);
            assert_eq!(reset[0] & 0x3f, first & 0x3f);
            assert!(reset[1..reset.len() - 16].iter().all(|it| *it == first));
            assert!(reset.ends_with(&token(7)));
        }
    }
}

#[test]
fn the_parameters_name_the_ids_of_the_handshake() {
    let seen = |retry: Option<&[u8]>| Seen {
        source: b"source".to_vec(),
        original: b"original".to_vec(),
        retry: retry.map(<[u8]>::to_vec),
    };
    let params = |source: Option<&[u8]>, original: Option<&[u8]>, retry: Option<&[u8]>| Params {
        initial_source_connection_id: source.map(<[u8]>::to_vec),
        original_destination_connection_id: original.map(<[u8]>::to_vec),
        retry_source_connection_id: retry.map(<[u8]>::to_vec),
        ..Params::default()
    };
    let (source, original, other) = (Some(&b"source"[..]), Some(&b"original"[..]), Some(&b"other"[..]));
    let bad = Err(TransportError { code: ErrorCode::TRANSPORT_PARAMETER_ERROR, frame_type: 0 });
    for (theirs, retry, right) in [
        (params(source, original, None), None, true),
        (params(None, original, None), None, false),
        (params(other, original, None), None, false),
        (params(source, None, None), None, false),
        (params(source, other, None), None, false),
        (params(source, original, other), other, true),
        (params(source, original, None), other, false),
        (params(source, original, other), None, false),
        (params(source, original, source), other, false),
    ] {
        let result = check_params(&theirs, Side::Server, &seen(retry));
        assert_eq!(result, if right { Ok(()) } else { bad }, "{theirs:?}");
    }
    assert_eq!(check_params(&params(source, None, None), Side::Client, &seen(None)), Ok(()));
    assert_eq!(check_params(&params(other, None, None), Side::Client, &seen(None)), bad);
    assert_eq!(check_params(&params(None, None, None), Side::Client, &seen(None)), bad);
}

/// Two sides that change their IDs all the time, over a path that drops, repeats and
/// reorders packets: neither breaks a rule, and each always has an ID that the other
/// knows once all has arrived.
#[test]
fn two_sides_change_ids_over_a_bad_path() {
    let mut random = Numbers(0x5151_7272_9393_b4b4);
    for run in 0..60 {
        let limits = [2 + random.below(4) as u64, 2 + random.below(4) as u64];
        let mut sides = [0, 1].map(|at: usize| {
            let mut it = Ids::new(&with_limit(limits[at]), &[at as u8; 8], &[1 - at as u8; 8]);
            it.on_params(&with_limit(limits[1 - at])).unwrap();
            it
        });
        let mut seen: [BTreeSet<u64>; 2] = Default::default();
        // Who sent it, its number, the ID on it, and its frame.
        let mut way: VecDeque<(usize, u64, Vec<u8>, Frame)> = VecDeque::new();
        let mut switches = 0;
        for step in 0..1_500 {
            let is_calm = step >= 1_000;
            let from = random.below(2);
            let side = &mut sides[from];
            while side.needed() > 0 {
                let id = random.bytes(8);
                side.issue(&id, [random.next() as u8; 16].map(|it| it ^ random.next() as u8)).unwrap();
            }
            if !is_calm && random.below(4) == 0 && let Some(next) = side.take_unused() {
                let old = (0..1_000_000).find(|it| side.id(*it) == Some(side.destination())).unwrap();
                assert!(side.switch_to(next) && side.retire(old).unwrap());
                switches += 1;
            }
            while let Some(frame) = side.next_frame(100) {
                let packet = (from, random.next(), side.destination().to_vec(), frame);
                if random.below(5) == 0 {
                    way.push_back(packet.clone());
                }
                way.push_back(packet);
            }
            for _ in 0..random.below(4) {
                if way.is_empty() {
                    break;
                }
                let at = if is_calm { 0 } else { random.below(way.len()) };
                let (from, number, id, frame) = way.remove(at).unwrap();
                let to = 1 - from;
                let is_dropped = !is_calm && random.below(3) == 0;
                // A packet for an ID that was retired meanwhile isn't taken either.
                let via = sides[to].sequence_of(&id);
                if let (false, Some(via)) = (is_dropped, via) {
                    if seen[to].insert(number) {
                        let result = sides[to].on_frame(&frame, via);
                        assert!(result.is_ok(), "run {run} step {step}: {frame:?} {result:?}");
                    }
                    sides[from].on_acked(&frame);
                } else {
                    sides[from].on_lost(&frame);
                }
            }
        }
        assert!(switches > 20 && way.is_empty(), "{switches} {}", way.len());
        for (at, side) in sides.iter().enumerate() {
            assert!(sides[1 - at].sequence_of(side.destination()).is_some());
            assert_eq!(side.needed(), 0);
        }
    }
}
