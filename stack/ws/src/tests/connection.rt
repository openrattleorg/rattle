use super::*;
use crate::close::{CloseCode, Error};
use crate::connection::{Connection, State};
use crate::decode::{Event, Limits};
use crate::encode::SendError;

fn server() -> Connection {
    Connection::server(Limits::new(1 << 20))
}

/// Reads one event from `input` (which holds exactly one frame).
fn event(conn: &mut Connection, input: &[u8]) -> Event {
    let (used, event) = conn.receive(input).unwrap();
    assert_eq!(used, input.len());
    event.unwrap()
}

fn close_frame(code: u16, reason: &str) -> Vec<u8> {
    [&[0x88, 2 + reason.len() as u8][..], &code.to_be_bytes(), reason.as_bytes()].concat()
}

#[test]
fn a_ping_is_answered_with_a_pong_of_the_same_payload() {
    for payload in [&b""[..], b"Hello", &[7; 125]] {
        let mut conn = server();
        let ping = event(&mut conn, &client(PING, payload));
        assert_eq!(conn.answer(&ping), Some(unmasked(PONG, payload)));
        assert_eq!(conn.state(), State::Open);
    }
    // A pong and a message are not answered.
    let mut conn = server();
    let pong = event(&mut conn, &client(PONG, b"x"));
    assert_eq!(conn.answer(&pong), None);
    let message = event(&mut conn, &client(TEXT, b"x"));
    assert_eq!(conn.answer(&message), None);
}

#[test]
fn a_close_is_answered_with_its_code_once_and_ends_the_connection() {
    let mut conn = server();
    let close = event(&mut conn, &client(CLOSE, b"\x03\xE8bye"));
    assert_eq!(conn.state(), State::CloseReceived);
    assert_eq!(conn.answer(&close), Some(close_frame(1000, "")), "the code is echoed, the reason is not");
    assert_eq!(conn.state(), State::Closed);
    assert_eq!(conn.answer(&close), None, "one close frame, never two");
    // A close with no code is answered with one that has none.
    let mut conn = server();
    let close = event(&mut conn, &client(CLOSE, b""));
    assert_eq!(conn.answer(&close), Some(vec![0x88, 0x00]));
    assert_eq!(conn.state(), State::Closed);
}

#[test]
fn we_close_first_and_then_read_until_the_peers_close() {
    let mut conn = server();
    assert_eq!(conn.close(CloseCode::GOING_AWAY, "bye"), Ok(close_frame(1001, "bye")));
    assert_eq!(conn.state(), State::CloseSent);
    // Nothing more goes out...
    assert_eq!(conn.text("x", true), Err(SendError::Closed));
    assert_eq!(conn.binary(b"x", true), Err(SendError::Closed));
    assert_eq!(conn.ping(b""), Err(SendError::Closed));
    assert_eq!(conn.pong(b""), Err(SendError::Closed));
    assert_eq!(conn.close(CloseCode::NORMAL, ""), Err(SendError::Closed));
    // ...and everything may still come in, without an answer.
    let message = event(&mut conn, &client(TEXT, b"late"));
    assert_eq!(message, text("late"));
    let ping = event(&mut conn, &client(PING, b"late"));
    assert_eq!(conn.answer(&ping), None);
    assert_eq!(conn.state(), State::CloseSent);
    let close = event(&mut conn, &client(CLOSE, b"\x03\xE9"));
    assert_eq!(conn.state(), State::Closed);
    assert_eq!(conn.answer(&close), None, "ours went out already");
}

#[test]
fn after_the_peers_close_only_data_and_our_close_may_be_sent() {
    let mut conn = server();
    event(&mut conn, &client(CLOSE, b"\x03\xE8"));
    assert_eq!(conn.state(), State::CloseReceived);
    // The rest of a message may go out (section 5.5.1), and a new one.
    assert!(conn.text("rest", false).is_ok());
    assert!(conn.text("of it", true).is_ok());
    assert!(conn.binary(b"more", true).is_ok());
    // No ping or pong: the peer reads none.
    assert_eq!(conn.ping(b""), Err(SendError::PeerClosed));
    assert_eq!(conn.pong(b""), Err(SendError::PeerClosed));
    // Nothing may come in: not a frame, not a byte.
    assert!(matches!(conn.receive(&client(TEXT, b"x")), Err(Error::Protocol(_))));
    assert_eq!(conn.state(), State::CloseReceived, "that is for `fail` to end");
    // Our close completes the handshake.
    assert!(conn.close(CloseCode::NORMAL, "").is_ok());
    assert_eq!(conn.state(), State::Closed);
}

#[test]
fn after_the_peers_close_no_pong_is_owed() {
    // Both events read before either is answered: the pong would go out after
    // the peer's close, where nobody reads it (section 5.5.2).
    let mut conn = server();
    let ping = event(&mut conn, &client(PING, b"x"));
    let close = event(&mut conn, &client(CLOSE, b""));
    assert_eq!(conn.state(), State::CloseReceived);
    assert_eq!(conn.answer(&ping), None);
    assert!(conn.answer(&close).is_some());
}

#[test]
fn crossing_closes_end_the_connection_with_one_close_frame_each() {
    let mut conn = server();
    assert!(conn.close(CloseCode::NORMAL, "").is_ok());
    let theirs = event(&mut conn, &client(CLOSE, b"\x03\xE8"));
    assert_eq!(conn.state(), State::Closed);
    assert_eq!(conn.answer(&theirs), None);
}

#[test]
fn a_fault_sends_one_close_with_its_code_and_stops_reading() {
    for error in [Error::Protocol("p"), Error::BadUtf8("u"), Error::TooBig("t")] {
        let mut conn = server();
        let frame = conn.fail(error).unwrap();
        assert_eq!(frame, close_frame(error.code().get(), error.reason()));
        assert_eq!(conn.state(), State::Closed);
        assert_eq!(conn.fail(error), None, "one close frame");
        assert!(conn.receive(&client(TEXT, b"x")).is_err(), "nothing is read after a fault");
        assert_eq!(conn.text("x", true), Err(SendError::Closed));
    }
    // A fault after our own close sends no second one.
    let mut conn = server();
    conn.close(CloseCode::NORMAL, "").unwrap();
    assert_eq!(conn.fail(Error::Protocol("p")), None);
    assert_eq!(conn.state(), State::Closed);
    // A fault of the decoder itself: the bytes of a bad frame.
    let mut conn = server();
    let error = conn.receive(&[0xC1]).unwrap_err();
    assert_eq!(conn.fail(error), Some(close_frame(1002, "a reserved bit is set")));
    // A close that was read and not yet answered, then a fault: the fault's code goes out.
    let mut conn = server();
    event(&mut conn, &client(CLOSE, b"\x03\xE8"));
    assert!(matches!(conn.fail(Error::Protocol("p")), Some(frame) if frame[2..4] == [0x03, 0xEA]));
}

#[test]
fn a_client_and_a_server_talk_and_close_cleanly() {
    // Keys of zero leave the payload as it is: how the mask is applied is
    // `encode`'s test; this one is about the conversation.
    let mut client = Connection::client(Limits::new(1 << 20), Box::new(|| [0; 4]));
    let mut server = server();
    // Three messages from the client, echoed in order.
    for word in ["one", "two", "three"] {
        let frame = client.text(word, true).unwrap();
        assert_ne!(frame[1] & 0x80, 0, "a client frame is masked");
        let got = event(&mut server, &frame);
        let Event::Message(crate::decode::Message::Text(said)) = got else { panic!("{got:?}") };
        let back = server.text(&said, true).unwrap();
        assert_eq!(back[1] & 0x80, 0, "a server frame is not");
        assert_eq!(event(&mut client, &back), text(word));
    }
    // A ping from the server is answered by the client with a masked pong.
    let ping = event(&mut client, &server.ping(b"p").unwrap());
    let pong = client.answer(&ping).unwrap();
    assert_eq!(event(&mut server, &pong), Event::Pong(b"p".to_vec()));
    // The client closes; the server echoes; both end Closed.
    let close = client.close(CloseCode::NORMAL, "done").unwrap();
    assert_eq!(client.state(), State::CloseSent);
    let theirs = event(&mut server, &close);
    let echo = server.answer(&theirs).unwrap();
    assert_eq!(server.state(), State::Closed);
    assert!(matches!(event(&mut client, &echo), Event::Close(Some(_))));
    assert_eq!(client.state(), State::Closed);
    // A client refuses a masked frame: a server never masks.
    let mut other = Connection::client(Limits::new(64), Box::new(|| [0; 4]));
    assert!(other.receive(&client_frame_for_test()).is_err());
    // A client's encoder takes one mask key per frame written. After the
    // peer's close, a ping or a pong is refused before the encoder is
    // called, so no key is consumed for a frame that is not written.
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = {
        let calls = Arc::clone(&calls);
        Box::new(move || {
            calls.fetch_add(1, Ordering::SeqCst);
            [0x37u8, 0xfa, 0x21, 0x3d]
        }) as crate::encode::Keys
    };
    let mut conn = Connection::client(Limits::new(1 << 20), counter);
    // A normal ping writes a frame and consumes one key.
    assert!(conn.ping(b"hello").is_ok());
    assert_eq!(calls.load(Ordering::SeqCst), 1, "one key for the frame actually written");
    // The peer's close arrives (a server's frame is not masked).
    event(&mut conn, &unmasked(CLOSE, b"\x03\xE8"));
    assert_eq!(conn.state(), State::CloseReceived);
    // Ping and pong are refused; no key is consumed for them.
    assert_eq!(conn.ping(b"x"), Err(SendError::PeerClosed));
    assert_eq!(conn.pong(b"x"), Err(SendError::PeerClosed));
    assert_eq!(calls.load(Ordering::SeqCst), 1, "no key consumed after the peer's close");
    // Our own close still writes (and consumes one key).
    assert!(conn.close(CloseCode::NORMAL, "").is_ok());
    assert_eq!(calls.load(Ordering::SeqCst), 2, "our close is written with its own key");
}

fn client_frame_for_test() -> Vec<u8> {
    client(TEXT, b"masked")
}
