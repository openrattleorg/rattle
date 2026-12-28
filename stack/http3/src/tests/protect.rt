//! Sealing and opening packets, first those of RFC 9001 Appendix A.

use super::{Numbers, protected, unhex};
use crate::quic::error::{Discard, ErrorCode, TransportError};
use crate::quic::frame::{self, Frame};
use crate::quic::header::{self, Header, HeaderError, Kind, Packet};
use crate::quic::protect::{self, Keys, OpenError, SealError, Suite};
use crate::quic::{Side, number, params, varint};
use crate::rfc9001_vectors::*;

const DCID: &str = "8394c8f03e515708";
const FORGED: OpenError = OpenError::Discard(Discard::Forged);

fn opened(keys: &Keys, packet: &[u8], largest: Option<u64>) -> Result<(u64, Vec<u8>), OpenError> {
    let number_at = protected(packet).number_at;
    let unmasked = keys.unmask(packet, number_at).map_err(OpenError::Discard)?;
    keys.open(packet, &unmasked, largest).map(|it| (it.number, it.payload))
}

#[test]
fn the_client_initial_of_rfc_9001_seals_and_opens() {
    let (client, server) = protect::initial_keys(&unhex(DCID));
    let mut payload = unhex(CLIENT_FRAMES);
    payload.resize(1162, 0);
    let header = Header::Initial { dcid: unhex(DCID), scid: Vec::new(), token: Vec::new() };
    let packet = client.seal(&header, 2, 4, &payload).unwrap();
    assert_eq!(packet, unhex(CLIENT_PACKET));
    assert_eq!(opened(&client, &packet, None), Ok((2, payload.clone())));
    assert_eq!(opened(&server, &packet, None), Err(FORGED));

    let frames = frame::decode_all(&payload, Kind::Initial, Side::Client).unwrap();
    assert!(matches!(&frames[..], [Frame::Crypto { offset: 0, data }, Frame::Padding(917)] if data.len() == 241));
}

#[test]
fn the_server_initial_of_rfc_9001_seals_and_opens() {
    let (_, server) = protect::initial_keys(&unhex(DCID));
    let header = Header::Initial { dcid: Vec::new(), scid: unhex("f067a5502a4262b5"), token: Vec::new() };
    let packet = server.seal(&header, 1, 2, &unhex(SERVER_FRAMES)).unwrap();
    assert_eq!(packet, unhex(SERVER_PACKET));
    assert_eq!(opened(&server, &packet, None), Ok((1, unhex(SERVER_FRAMES))));
}

#[test]
fn the_retry_of_rfc_9001_has_its_tag() {
    let packet = unhex(RETRY_PACKET);
    let Ok((Packet::Retry { dcid, scid, token, tag }, _)) = header::read(&packet, 0) else { panic!() };
    assert_eq!((dcid.len(), &scid, &token[..]), (0, &unhex("f067a5502a4262b5"), &b"token"[..]));
    let without_tag = header::write_retry(&dcid, &scid, &token).unwrap();
    assert_eq!(without_tag, packet[..packet.len() - 16]);
    assert_eq!(protect::retry_tag(&unhex(DCID), &without_tag), Some(tag));
    assert_ne!(protect::retry_tag(&unhex("8394c8f03e515709"), &without_tag), Some(tag));
}

fn chacha_secret() -> [u8; 32] {
    unhex("9ac312a7f877468ebe69422748ad00a15443f18203a07d6060f688f30f21632b").try_into().unwrap()
}

#[test]
fn the_chacha20_packet_of_rfc_9001_seals_and_opens() {
    let keys = Keys::new(Suite::ChaCha20Poly1305, &chacha_secret());
    let header = Header::OneRtt { dcid: Vec::new(), spin: false, key_phase: false };
    let packet = keys.seal(&header, 654_360_564, 3, &[1]).unwrap();
    assert_eq!(packet, unhex("4cfe4189655e5cd55c41f69080575d7999c25a5bfb"));
    assert_eq!(opened(&keys, &packet, Some(654_360_563)), Ok((654_360_564, vec![1])));
}

#[test]
fn a_key_update_makes_the_next_secret_and_keeps_the_header_key() {
    for suite in [Suite::Aes128Gcm, Suite::ChaCha20Poly1305] {
        let old = Keys::new(suite, &chacha_secret());
        let new = old.next();
        let header = Header::OneRtt { dcid: Vec::new(), spin: true, key_phase: true };
        let packet = new.seal(&header, 9, 1, &[1; 3]).unwrap();
        // The keys before the update read the phase, and the keys after it open the packet.
        let unmasked = old.unmask(&packet, 1).unwrap();
        assert_eq!(unmasked.key_phase(), Some(true));
        assert_eq!(old.open(&packet, &unmasked, Some(8)), Err(FORGED));
        assert_eq!(new.open(&packet, &unmasked, Some(8)).unwrap().number, 9);

        // `ku` in A.5 is the secret of the next keys, but for the header's.
        let updated = unhex("1223504755036d556342ee9361d253421a826c9ecdf3c7148684b36b714881f9");
        let fresh = Keys::new(suite, &updated.try_into().unwrap());
        let of_fresh = fresh.seal(&header, 9, 1, &[1; 3]).unwrap();
        assert_eq!(of_fresh[2..], packet[2..]);
        assert_ne!(of_fresh[..2], packet[..2]);
    }
}

#[test]
fn a_changed_packet_never_opens() {
    let (client, _) = protect::initial_keys(b"abcdefgh");
    let header = Header::Initial { dcid: vec![1; 8], scid: vec![2; 3], token: vec![3; 5] };
    let packet = client.seal(&header, 77, 2, &[1; 40]).unwrap();
    let number_at = protected(&packet).number_at;
    for bit in 0..8 * packet.len() {
        let mut changed = packet.clone();
        changed[bit / 8] ^= 1 << (bit % 8);
        let unmasked = client.unmask(&changed, number_at).unwrap();
        assert_eq!(client.open(&changed, &unmasked, Some(76)), Err(FORGED), "bit {bit}");
    }
}

#[test]
fn reserved_bits_close_the_connection_only_if_the_peer_sealed_them() {
    let keys = Keys::new(Suite::Aes128Gcm, &[7; 32]);
    let short = Header::OneRtt { dcid: Vec::new(), spin: false, key_phase: false };
    let long = Header::Handshake { dcid: Vec::new(), scid: Vec::new() };
    for (header, bit) in [(&short, 0x08), (&short, 0x10), (&long, 0x04), (&long, 0x08)] {
        // `seal` never sets those bits, so this goes below it.
        let mut plain = header.write(1, 1, 19).unwrap();
        plain[0] |= bit;
        let number_at = plain.len() - 1;
        let packet = keys.seal_after(plain, 1, 1, &[1; 3]).unwrap();
        let unmasked = keys.unmask(&packet, number_at).unwrap();
        let error = TransportError { code: ErrorCode::PROTOCOL_VIOLATION, frame_type: 0 };
        assert_eq!(keys.open(&packet, &unmasked, None), Err(OpenError::Close(error)));
        // With a wrong tag it says nothing about them.
        let mut forged = packet.clone();
        forged[number_at + 1] ^= 1;
        let unmasked = keys.unmask(&forged, number_at).unwrap();
        assert_eq!(keys.open(&forged, &unmasked, None), Err(FORGED));
    }
}

#[test]
fn what_cannot_be_protected_is_not_sealed() {
    let keys = Keys::new(Suite::Aes128Gcm, &[7; 32]);
    let header = Header::OneRtt { dcid: vec![1], spin: false, key_phase: false };
    assert_eq!(keys.seal(&header, 0, 1, &[]), Err(SealError::NoFrame));
    assert_eq!(keys.seal(&header, 0, 1, &[1, 0]), Err(SealError::TooShort));
    assert!(keys.seal(&header, 0, 1, &[1, 0, 0]).is_ok());
    assert_eq!(keys.seal(&header, varint::MAX + 1, 4, &[1]), Err(SealError::NumberTooLarge));
    assert_eq!(keys.seal(&header, 0, 5, &[1]), Err(SealError::Header(HeaderError::NumberLength)));
    assert_eq!(keys.unmask(&[0x40; 20], 1), Err(Discard::NoSample));
    assert_eq!(keys.unmask(&[0x40; 20], usize::MAX), Err(Discard::NoSample));
    assert_eq!(format!("{keys:?}"), "Keys(Aes128Gcm)");
}

#[test]
fn every_kind_of_packet_goes_there_and_back() {
    let mut numbers = Numbers(2);
    for round in 0..400 {
        let suite = if round % 2 == 0 { Suite::Aes128Gcm } else { Suite::ChaCha20Poly1305 };
        let keys = Keys::new(suite, &numbers.bytes(32).try_into().unwrap());
        let (dcid_len, scid_len) = (numbers.below(21), numbers.below(21));
        let (dcid, scid) = (numbers.bytes(dcid_len), numbers.bytes(scid_len));
        let token_len = numbers.below(80);
        let header = match numbers.below(4) {
            0 => Header::Initial { dcid, scid, token: numbers.bytes(token_len) },
            1 => Header::ZeroRtt { dcid, scid },
            2 => Header::Handshake { dcid, scid },
            _ => Header::OneRtt { dcid, spin: round % 3 == 0, key_phase: round % 5 < 2 },
        };
        let sent = numbers.next() >> (2 + numbers.below(60));
        let len = number::len(sent, sent.checked_sub(1)).unwrap();
        let payload_len = 3 + numbers.below(1300);
        let payload = numbers.bytes(payload_len);
        let packet = keys.seal(&header, sent, len, &payload).unwrap();

        let Ok((Packet::Protected(read), end)) = header::read(&packet, dcid_len) else { panic!() };
        assert_eq!((read.kind, end), (header.kind(), packet.len()));
        let unmasked = keys.unmask(&packet, read.number_at).unwrap();
        let phase = matches!(header, Header::OneRtt { key_phase: true, .. });
        assert_eq!(unmasked.key_phase(), (read.kind == Kind::OneRtt).then_some(phase));
        let opened = keys.open(&packet, &unmasked, sent.checked_sub(1)).unwrap();
        assert_eq!((opened.number, opened.payload), (sent, payload));
    }
}

#[test]
fn no_bytes_make_a_reader_panic() {
    let mut numbers = Numbers(3);
    let (client, _) = protect::initial_keys(b"seed");
    let starts = [unhex(CLIENT_PACKET), unhex(SERVER_PACKET), unhex(CLIENT_FRAMES), Vec::new()];
    let (mut packets, mut frames) = (0, 0);
    for round in 0..20_000 {
        // Random bytes, or real ones cut and with some changed.
        let mut bytes = starts[round % 4].clone();
        bytes.truncate(1 + numbers.below(300));
        if bytes.is_empty() {
            let len = 1 + numbers.below(80);
            bytes = numbers.bytes(len);
        }
        for _ in 0..numbers.below(4) {
            let at = numbers.below(bytes.len());
            bytes[at] = numbers.next() as u8;
        }
        for (packet, range) in header::split(&bytes, round % 21) {
            assert!(range.end <= bytes.len() && !range.is_empty());
            if let Packet::Protected(it) = packet {
                let unmasked = client.unmask(&bytes[range.clone()], it.number_at).unwrap();
                assert_eq!(client.open(&bytes[range], &unmasked, None), Err(FORGED));
                packets += 1;
            }
        }
        if let Ok((frame, len)) = frame::decode(&bytes) {
            assert!((1..=bytes.len()).contains(&len));
            // What reads can be written, and reads the same again.
            let mut out = Vec::new();
            frame.encode(&mut out).unwrap();
            assert_eq!(frame::decode(&out), Ok((frame, out.len())));
            frames += 1;
        }
        if let Ok(params) = params::decode(&bytes, Side::Server) {
            let again = params.encode(Side::Server).unwrap();
            assert_eq!(params::decode(&again, Side::Server), Ok(params));
        }
    }
    assert!(packets > 1000 && frames > 1000, "{packets} packets, {frames} frames");
}
