//! How a connection ends (RFC 9000 section 10), with times in microseconds.

use crate::quic::error::{ErrorCode, TransportError};
use crate::quic::frame::Frame;
use crate::quic::header::Kind;
use crate::quic::lifetime::{Cause, Lifetime, MAX_REASON, Phase};
use crate::quic::params::Params;

/// A probe period.
const PERIOD: u64 = 100_000;

const FAULT: TransportError = TransportError { code: ErrorCode::FLOW_CONTROL_ERROR, frame_type: 0x08 };

fn with_idle(milliseconds: u64) -> Params {
    Params { max_idle_timeout: milliseconds, ..Params::default() }
}

fn open(ours: u64, theirs: u64) -> Lifetime {
    let mut it = Lifetime::new(&with_idle(ours), 0);
    it.on_params(&with_idle(theirs));
    it
}

fn their_close() -> Frame {
    Frame::CloseApplication { code: 9, reason: b"bye".to_vec() }
}

#[test]
fn the_smaller_idle_timeout_counts() {
    for (ours, theirs, end) in [
        (1_000, 2_000, Some(1_000_000)),
        (2_000, 1_000, Some(1_000_000)),
        (0, 1_000, Some(1_000_000)),
        (1_000, 0, Some(1_000_000)),
        (0, 0, None),
        (0, u64::MAX, Some(u64::MAX)),
    ] {
        assert_eq!(open(ours, theirs).timer(PERIOD), end, "{ours} {theirs}");
    }
}

#[test]
fn before_the_peers_parameters_only_the_own_timeout_counts() {
    assert_eq!(Lifetime::new(&with_idle(1_000), 5).timer(PERIOD), Some(1_000_005));
    assert_eq!(Lifetime::new(&with_idle(0), 5).timer(PERIOD), None);
}

#[test]
fn a_connection_has_time_for_three_probe_periods() {
    let mut it = open(1, 1);
    assert_eq!(it.timer(PERIOD), Some(300_000));
    // The period of the moment counts.
    assert_eq!(it.timer(2 * PERIOD), Some(600_000));
    assert!(!it.on_timeout(299_999, PERIOD));
    assert!(it.on_timeout(300_000, PERIOD));
}

#[test]
fn a_silent_connection_ends_without_a_word() {
    let mut it = open(1_000, 0);
    assert!(!it.on_timeout(999_999, PERIOD));
    assert_eq!((it.phase(), it.cause()), (Phase::Open, None));
    assert!(it.on_timeout(1_000_000, PERIOD));
    assert_eq!((it.phase(), it.cause()), (Phase::Over, Some(&Cause::Idle)));
    assert!(!it.is_close_due());
    assert_eq!((it.close_frame(Kind::OneRtt), it.timer(PERIOD)), (None, None));
}

#[test]
fn a_packet_that_comes_starts_the_idle_time_again() {
    let mut it = open(1_000, 0);
    it.on_received(700_000);
    assert_eq!(it.timer(PERIOD), Some(1_700_000));
}

#[test]
fn only_the_first_question_after_a_packet_starts_the_idle_time_again() {
    let mut it = open(1_000, 0);
    // An acknowledgment alone doesn't.
    it.on_sent(false, 100_000);
    assert_eq!(it.timer(PERIOD), Some(1_000_000));
    it.on_sent(true, 200_000);
    assert_eq!(it.timer(PERIOD), Some(1_200_000));
    // Probes to a silent peer don't.
    it.on_sent(true, 300_000);
    assert_eq!(it.timer(PERIOD), Some(1_200_000));
    it.on_received(400_000);
    it.on_sent(true, 500_000);
    assert_eq!(it.timer(PERIOD), Some(1_500_000));
}

#[test]
fn a_closed_connection_stays_for_three_probe_periods() {
    let mut it = open(1_000, 0);
    it.close(FAULT, "too much", 50, PERIOD);
    assert_eq!((it.phase(), it.is_close_due()), (Phase::Closing, true));
    let frame = Frame::Close { code: FAULT.code, frame_type: 0x08, reason: b"too much".to_vec() };
    assert_eq!(it.cause(), Some(&Cause::Ours(frame.clone())));
    // What comes or goes, or a new period, doesn't move the end.
    it.on_received(60);
    it.on_sent(true, 60);
    assert_eq!(it.timer(9 * PERIOD), Some(300_050));
    assert!(!it.on_timeout(300_049, PERIOD));
    assert!(it.on_timeout(300_050, PERIOD));
    assert_eq!((it.cause(), it.is_close_due()), (Some(&Cause::Ours(frame)), false));
}

#[test]
fn only_the_first_close_counts() {
    let mut it = open(0, 0);
    it.close_application(7, "done", 0, PERIOD);
    it.on_close_sent();
    it.close(FAULT, "", 10, PERIOD);
    assert_eq!(it.cause(), Some(&Cause::Ours(Frame::CloseApplication { code: 7, reason: b"done".to_vec() })));
    assert_eq!((it.is_close_due(), it.timer(PERIOD)), (false, Some(300_000)));
}

#[test]
fn a_closing_side_answers_ever_fewer_packets() {
    let mut it = open(0, 0);
    it.close(FAULT, "", 0, PERIOD);
    it.on_close_sent();
    let mut answered = Vec::new();
    for packet in 1..=100 {
        it.on_received(packet);
        if it.is_close_due() {
            it.on_close_sent();
            answered.push(packet);
        }
    }
    assert_eq!(answered, [1, 3, 7, 15, 31, 63]);
}

#[test]
fn the_application_close_is_hidden_before_the_handshake_ends() {
    let mut it = open(0, 0);
    assert_eq!(it.close_frame(Kind::OneRtt), None);
    it.close_application(7, "secret", 0, PERIOD);
    let plain = Frame::Close { code: ErrorCode::APPLICATION_ERROR, frame_type: 0, reason: Vec::new() };
    assert_eq!(it.close_frame(Kind::Initial), Some(plain.clone()));
    assert_eq!(it.close_frame(Kind::Handshake), Some(plain));
    let whole = Frame::CloseApplication { code: 7, reason: b"secret".to_vec() };
    assert_eq!(it.close_frame(Kind::OneRtt), Some(whole));

    // An error of the transport is the same everywhere.
    let mut it = open(0, 0);
    it.close(FAULT, "why", 0, PERIOD);
    let frame = Frame::Close { code: FAULT.code, frame_type: 0x08, reason: b"why".to_vec() };
    for kind in [Kind::Initial, Kind::Handshake, Kind::OneRtt] {
        assert_eq!(it.close_frame(kind), Some(frame.clone()));
    }
}

#[test]
fn a_long_reason_is_cut_between_characters() {
    for (reason, len) in [
        ("a".repeat(MAX_REASON), MAX_REASON),
        ("a".repeat(MAX_REASON + 1), MAX_REASON),
        // Two bytes each, after one of a single byte.
        (format!("a{}", "\u{e9}".repeat(MAX_REASON)), MAX_REASON - 1),
    ] {
        let mut it = open(0, 0);
        it.close_application(0, &reason, 0, PERIOD);
        let Some(Frame::CloseApplication { reason: sent, .. }) = it.close_frame(Kind::OneRtt) else {
            panic!("no frame");
        };
        assert_eq!(sent.len(), len);
        assert!(reason.starts_with(std::str::from_utf8(&sent).unwrap()));
    }
}

#[test]
fn the_peers_close_silences_this_side() {
    let mut it = open(1_000, 0);
    it.on_close(&their_close(), 50, PERIOD);
    assert_eq!((it.phase(), it.cause()), (Phase::Draining, Some(&Cause::Theirs(their_close()))));
    // Nothing brings it back.
    it.on_received(60);
    it.close(FAULT, "", 60, PERIOD);
    it.on_close(&Frame::CloseApplication { code: 1, reason: Vec::new() }, 60, PERIOD);
    it.on_reset(60, PERIOD);
    assert_eq!((it.phase(), it.cause()), (Phase::Draining, Some(&Cause::Theirs(their_close()))));
    assert!(!it.is_close_due());
    assert_eq!((it.close_frame(Kind::OneRtt), it.timer(PERIOD)), (None, Some(300_050)));
    assert!(it.on_timeout(300_050, PERIOD));
}

#[test]
fn a_reset_silences_this_side() {
    let mut it = open(1_000, 0);
    it.on_reset(50, PERIOD);
    assert_eq!((it.phase(), it.cause()), (Phase::Draining, Some(&Cause::Reset)));
    assert_eq!((it.is_close_due(), it.timer(PERIOD)), (false, Some(300_050)));
}

#[test]
fn a_closing_side_that_hears_a_close_falls_silent_but_waits_no_longer() {
    let end: [fn(&mut Lifetime); 2] =
        [|it| it.on_close(&their_close(), 90_000, PERIOD), |it| it.on_reset(90_000, PERIOD)];
    for end in end {
        let mut it = open(0, 0);
        it.close_application(7, "", 0, PERIOD);
        end(&mut it);
        assert_eq!((it.phase(), it.is_close_due()), (Phase::Draining, false));
        assert_eq!((it.close_frame(Kind::OneRtt), it.timer(PERIOD)), (None, Some(300_000)));
        assert!(matches!(it.cause(), Some(Cause::Ours(_))));
    }
}
