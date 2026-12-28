//! Which packets arrived and when to say so (RFC 9000 section 13.2), with times in
//! microseconds.

use super::Numbers;
use crate::quic::Side;
use crate::quic::acks::{Ack, Acks, Ecn, MAX_RANGES};
use crate::quic::frame::{EcnCounts, Frame};
use crate::quic::params::Params;
use crate::quic::recovery::{Content, INITIAL_RTT, Recovery, Space, Timeout};
use std::collections::{BTreeMap, BTreeSet};

use Space::{Application, Handshake, Initial};

/// The default `max_ack_delay`.
const DELAY: u64 = 25_000;

fn acks() -> Acks {
    Acks::new(&Params::default())
}

/// Packets that ask for an acknowledgment, all at the time 0.
fn after(numbers: &[u64]) -> Acks {
    let mut it = acks();
    numbers.iter().for_each(|number| it.on_packet(Application, *number, true, None, 0));
    it
}

fn next(it: &mut Acks, space: Space, now: u64) -> Option<Ack> {
    it.next_frame(space, 1_200, now)
}

fn ranges(it: &mut Acks) -> Vec<(u64, u64)> {
    match next(it, Application, 0) {
        Some(Ack { frame: Frame::Ack { ranges, .. }, .. }) => ranges,
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_ranges_are_those_of_the_packets_that_came() {
    let mut random = Numbers(0x1111_2222_3333_4444);
    for _ in 0..300 {
        let (mut it, mut model) = (acks(), BTreeSet::new());
        for _ in 0..60 {
            let number = random.below(50) as u64;
            assert_eq!(it.is_new(Application, number), !model.contains(&number));
            it.on_packet(Application, number, false, None, 0);
            if !model.insert(number) {
                continue;
            }
            assert_eq!(it.largest(Application), model.last().copied());
            let got = ranges(&mut it);
            assert!(got.iter().all(|it| it.0 <= it.1) && got.windows(2).all(|it| it[1].1 + 1 < it[0].0));
            let named: BTreeSet<u64> = got.iter().flat_map(|it| it.0..=it.1).collect();
            assert_eq!(named, model);
        }
    }
}

#[test]
fn a_handshake_packet_is_acknowledged_at_once() {
    for space in [Initial, Handshake] {
        let mut it = acks();
        it.on_packet(space, 0, true, None, 70);
        assert_eq!(it.timer(), Some(70));
        assert!(it.is_due(space, 70) && !it.is_due(Application, 70));
        // No delay is told, even if the caller took its time.
        let frame = Frame::Ack { ranges: vec![(0, 0)], delay: 0, ecn: None };
        assert_eq!(next(&mut it, space, 9_000), Some(Ack { frame, told: Some(0) }));
        assert_eq!((it.timer(), it.is_due(space, 9_000)), (None, false));
        assert_eq!(next(&mut it, space, 9_000), None);
    }
}

#[test]
fn a_packet_waits_for_a_second_one_or_for_the_delay() {
    let mut it = acks();
    it.on_packet(Application, 0, true, None, 100);
    assert_eq!(it.timer(), Some(100 + DELAY));
    assert!(!it.is_due(Application, 99 + DELAY) && it.is_due(Application, 100 + DELAY));
    let mut second = it.clone();
    second.on_packet(Application, 1, true, None, 200);
    assert!(second.is_due(Application, 200));
    // Once acknowledged, the count starts again.
    next(&mut second, Application, 200).unwrap();
    second.on_packet(Application, 2, true, None, 300);
    assert_eq!(second.timer(), Some(300 + DELAY));
    // One that asks for nothing doesn't count, and doesn't put the time off.
    it.on_packet(Application, 1, false, None, 5_000);
    assert_eq!(it.timer(), Some(100 + DELAY));
    let mut other = Acks::new(&Params { max_ack_delay: 7, ..Params::default() });
    other.on_packet(Application, 0, true, None, 0);
    assert_eq!(other.timer(), Some(7_000));
}

#[test]
fn a_gap_is_told_at_once() {
    // After an ACK frame, one more packet: is that one urgent?
    let is_urgent = |before: &[u64], number| {
        let mut it = after(before);
        next(&mut it, Application, 0);
        it.on_packet(Application, number, true, None, 0);
        it.is_due(Application, 0)
    };
    assert!(!is_urgent(&[4], 5));
    assert!(is_urgent(&[4], 6));
    assert!(is_urgent(&[4], 3));
    assert!(is_urgent(&[4, 6], 5));
    // The gap before 6 was told already.
    assert!(!is_urgent(&[4, 6], 7));
    assert!(!is_urgent(&[1, 9, 3], 10));
    // The first packet of all may have any number.
    assert!(!is_urgent(&[], 9));
    // One between that asks for nothing is no gap.
    let mut it = after(&[4]);
    next(&mut it, Application, 0);
    it.on_packet(Application, 5, false, None, 0);
    it.on_packet(Application, 6, true, None, 0);
    assert!(!it.is_due(Application, 0));
    // Nor are packets that are forgotten.
    let mut it = after(&[4]);
    it.on_packet(Application, 9, false, None, 0);
    let told = next(&mut it, Application, 0).unwrap().told.unwrap();
    it.on_ack_arrived(Application, told);
    it.on_packet(Application, 10, true, None, 0);
    assert!(!it.is_due(Application, 0));
}

#[test]
fn an_acknowledgment_is_not_acknowledged() {
    let mut it = acks();
    for number in 0..10 {
        it.on_packet(Application, 2 * number, false, None, 0);
        it.on_packet(Handshake, 2 * number, false, None, 0);
    }
    assert_eq!(it.timer(), None);
    assert!(!it.is_due(Application, u64::MAX) && !it.is_due(Handshake, u64::MAX));
    // A packet that goes anyway names them.
    assert_eq!(ranges(&mut it).len(), 10);
    assert_eq!(next(&mut it, Application, 0), None);
}

#[test]
fn marks_are_counted_and_congestion_is_told_at_once() {
    let mut it = acks();
    it.on_packet(Application, 0, true, Some(Ecn::Ect0), 0);
    assert!(!it.is_due(Application, 0));
    // The same packet again counts once.
    it.on_packet(Application, 0, true, Some(Ecn::Ce), 0);
    assert!(!it.is_due(Application, 0));
    next(&mut it, Application, 0).unwrap();
    it.on_packet(Application, 1, true, Some(Ecn::Ce), 0);
    assert!(it.is_due(Application, 0));
    it.on_packet(Application, 2, false, Some(Ecn::Ect1), 0);
    it.on_packet(Application, 3, false, Some(Ecn::Ect1), 0);
    it.on_packet(Application, 4, false, None, 0);
    let ecn = |it: &mut Acks, space| match next(it, space, 0) {
        Some(Ack { frame: Frame::Ack { ecn, .. }, .. }) => ecn,
        other => panic!("{other:?}"),
    };
    assert_eq!(ecn(&mut it, Application), Some(EcnCounts { ect0: 1, ect1: 2, ce: 1 }));
    // Each space has its own counts.
    it.on_packet(Handshake, 0, true, None, 0);
    assert_eq!(ecn(&mut it, Handshake), None);
}

#[test]
fn the_delay_is_that_of_the_largest_packet() {
    let delay = |it: &mut Acks, now| match next(it, Application, now) {
        Some(Ack { frame: Frame::Ack { delay, .. }, .. }) => delay,
        other => panic!("{other:?}"),
    };
    let mut it = acks();
    it.on_packet(Application, 5, true, None, 1_000);
    it.on_packet(Application, 3, true, None, 2_000);
    // In units of 8 microseconds.
    assert_eq!(delay(&mut it, 2_600), 200);
    let mut it = Acks::new(&Params { ack_delay_exponent: 0, ..Params::default() });
    it.on_packet(Application, 5, true, None, 1_000);
    it.on_packet(Application, 6, false, None, 1_500);
    assert_eq!(delay(&mut it, 1_507), 7);
}

#[test]
fn a_frame_fits_and_names_the_highest_ranges() {
    let mut full = acks();
    for (at, number) in [0, 3, 4, 200, 20_000, 20_002, 1 << 20, 1 << 40].into_iter().enumerate() {
        full.on_packet(Application, number, true, (at == 0).then_some(Ecn::Ect0), 0);
    }
    let all = ranges(&mut full.clone());
    assert_eq!(all.len(), 7);
    let mut most = 0;
    for room in 0..60 {
        let mut it = full.clone();
        let Some(Ack { frame, told }) = it.next_frame(Application, room, 80_000) else {
            assert!(most == 0 && it.is_due(Application, 0));
            continue;
        };
        let mut bytes = Vec::new();
        frame.encode(&mut bytes).unwrap();
        assert!(bytes.len() <= room);
        let Frame::Ack { ranges, .. } = frame else { panic!("{frame:?}") };
        assert_eq!(ranges, all[..ranges.len()]);
        assert!(ranges.len() >= most);
        most = ranges.len();
        // It says so if some are missing, and the next frame names them.
        assert_eq!(told, (most == 7).then_some(1 << 40));
        assert_eq!(it.timer(), None);
        assert_eq!(it.next_frame(Application, 60, 0).is_some(), most < 7);
    }
    assert_eq!(most, 7);
    // A type, 8 bytes of number, 2 of delay, a count, a range and three marks; then
    // the gaps and ranges, whose gaps take 8, 4, 1, 4, 2 and 1 bytes.
    let least = |count| {
        (0..60).find(|room| {
            let ack = full.clone().next_frame(Application, *room, 80_000);
            ack.is_some_and(|it| matches!(it.frame, Frame::Ack { ranges, .. } if ranges.len() == count))
        })
    };
    assert_eq!([1, 2, 3, 4, 5, 6, 7].map(least), [16, 25, 30, 32, 37, 40, 42].map(Some));
}

#[test]
fn what_the_peer_knows_is_not_repeated() {
    let mut it = after(&[0, 1, 5, 6]);
    let told = next(&mut it, Application, 0).unwrap().told;
    assert_eq!(told, Some(6));
    // 7 came since, and so did 3, which no frame has named yet.
    it.on_packet(Application, 7, true, None, 0);
    it.on_packet(Application, 3, true, None, 0);
    it.on_ack_arrived(Application, 6);
    let again = next(&mut it, Application, 0).unwrap();
    assert_eq!(again.frame, Frame::Ack { ranges: vec![(5, 7), (3, 3)], delay: 0, ecn: None });
    assert!(!it.is_new(Application, 2));
    it.on_ack_arrived(Application, 7);
    // Nothing is left to say, and nothing that old is taken.
    assert_eq!((next(&mut it, Application, 0), it.timer()), (None, None));
    for number in 0..8 {
        assert!(!it.is_new(Application, number));
        it.on_packet(Application, number, true, None, 0);
    }
    assert_eq!((next(&mut it, Application, 0), it.largest(Application)), (None, Some(7)));
    it.on_packet(Application, 8, true, None, 0);
    // An old one that arrives late takes nothing back.
    it.on_ack_arrived(Application, 6);
    assert!(!it.is_new(Application, 7));
    assert_eq!(ranges(&mut it), [(8, 8)]);
}

#[test]
fn a_packet_that_no_frame_had_room_for_is_kept() {
    let mut it = after(&[0, 1_000]);
    let first = next(&mut it, Application, 0).unwrap();
    it.on_packet(Application, 500, true, None, 0);
    // Room for one range.
    let cut = it.next_frame(Application, 6, 0).unwrap();
    assert_eq!(cut, Ack { frame: Frame::Ack { ranges: vec![(1_000, 1_000)], delay: 0, ecn: None }, told: None });
    it.on_ack_arrived(Application, first.told.unwrap());
    assert_eq!(ranges(&mut it), [(1_000, 1_000), (500, 500)]);
}

#[test]
fn a_peer_that_leaves_gaps_does_not_fill_the_memory() {
    let mut it = acks();
    for number in 1..10_000 {
        it.on_packet(Application, 2 * number, true, None, 0);
    }
    let last = 2 * 9_999;
    let expected: Vec<(u64, u64)> = (0..MAX_RANGES as u64).map(|it| (last - 2 * it, last - 2 * it)).collect();
    assert_eq!(ranges(&mut it.clone()), expected);
    // Packets that were forgotten are never taken twice.
    let oldest = expected[MAX_RANGES - 1].0;
    assert!((0..oldest).all(|number| !it.is_new(Application, number)));
    assert!(it.is_new(Application, oldest + 1));
    // With all ranges in use, a new one at the low end would be lost at once.
    let mut it = acks();
    for number in 0..MAX_RANGES as u64 {
        it.on_packet(Application, 100 + 2 * number, true, None, 0);
    }
    assert!(!it.is_new(Application, 98) && it.is_new(Application, 99) && it.is_new(Application, 101));
}

#[test]
fn the_spaces_are_apart() {
    let mut it = acks();
    it.on_packet(Initial, 3, true, None, 5);
    it.on_packet(Application, 9, true, None, 6);
    assert!(it.is_new(Handshake, 3) && it.is_new(Application, 3) && !it.is_new(Initial, 3));
    assert_eq!([Initial, Handshake, Application].map(|space| it.largest(space)), [Some(3), None, Some(9)]);
    assert_eq!(it.timer(), Some(5));
    it.discard(Initial);
    assert_eq!(it.timer(), Some(6 + DELAY));
    assert_eq!(next(&mut it, Initial, 5), None);
}

/// Two sides that only have `recovery` and `acks` send packets over a path that
/// drops, repeats and reorders them. Each packet that asks for it is acknowledged
/// or counts as lost, no ACK frame is late, and then both sides fall silent.
#[test]
fn two_sides_acknowledge_each_other_and_stop() {
    struct End {
        acks: Acks,
        recovery: Recovery,
        /// What to do when a sent packet arrives.
        told: BTreeMap<u64, u64>,
        to_send: usize,
    }
    let mut random = Numbers(0x7777_1234_5678_9abc);
    for round in 0..60 {
        let drop = [0, 10, 50][round % 3];
        let mut ends = [Side::Client, Side::Server].map(|side| {
            let mut recovery = Recovery::new(side, 1_200, INITIAL_RTT);
            recovery.on_confirmed(0);
            End { acks: acks(), recovery, told: BTreeMap::new(), to_send: 40 }
        });
        // When each packet arrives, at whom, with its number and frames.
        let mut path: Vec<(u64, usize, u64, Vec<Frame>)> = Vec::new();
        let (mut now, mut packets, mut steps) = (0, 0, 0);
        loop {
            steps += 1;
            assert!(steps < 10_000, "round {round} doesn't end");
            for me in 0..2 {
                let end = &mut ends[me];
                // A probe goes even over the window.
                let mut probes = matches!(end.recovery.on_timeout(now), Timeout::Probe(_)) as usize;
                end.to_send += probes;
                loop {
                    let asks = probes > 0 || end.to_send > 0 && end.recovery.congestion.may_send(1_200);
                    probes = 0;
                    if !asks && !end.acks.is_due(Application, now) {
                        break;
                    }
                    let number = end.recovery.next_number(Application);
                    let ack = end.acks.next_frame(Application, 100, now);
                    end.told.extend(ack.iter().filter_map(|it| Some((number, it.told?))));
                    let mut frames: Vec<Frame> = ack.into_iter().map(|it| it.frame).collect();
                    if asks {
                        end.to_send -= 1;
                        frames.push(Frame::Ping);
                    }
                    end.recovery.on_sent(Application, 1_200, Content::of(&frames), now);
                    packets += 1;
                    assert!(packets < 10_000, "round {round} doesn't end");
                    for _ in 0..1 + random.below(2) {
                        if random.below(100) >= drop {
                            path.push((now + 10_000 + random.below(30_000) as u64, 1 - me, number, frames.clone()));
                        }
                    }
                }
                assert!(end.acks.timer().is_none_or(|it| it > now));
            }
            let timers = ends.iter().flat_map(|it| [it.acks.timer(), it.recovery.timer()]).flatten();
            let Some(then) = timers.chain(path.iter().map(|it| it.0)).min() else {
                break;
            };
            now = then.max(now);
            for at in (0..path.len()).rev().filter(|at| path[*at].0 <= now).collect::<Vec<_>>() {
                let (_, me, number, frames) = path.swap_remove(at);
                let end = &mut ends[me];
                if !end.acks.is_new(Application, number) {
                    continue;
                }
                for frame in &frames {
                    if let Frame::Ack { ranges, delay, .. } = frame {
                        for it in end.recovery.on_ack(Application, ranges, delay << 3, None, now).unwrap().acked {
                            if let Some(told) = end.told.remove(&it.number) {
                                end.acks.on_ack_arrived(Application, told);
                            }
                        }
                    }
                }
                let asks = frames.iter().any(Frame::is_ack_eliciting);
                end.acks.on_packet(Application, number, asks, None, now);
                assert!(!asks || end.acks.timer().is_some_and(|it| it <= now + DELAY));
            }
        }
        assert!(ends.iter().all(|it| it.to_send == 0));
        // With nothing dropped, no more packets than one ACK frame for each.
        assert!(drop > 0 || packets <= 160 + 20, "{packets}");
    }
}
