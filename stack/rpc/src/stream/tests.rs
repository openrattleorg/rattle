//! Stream functions end to end, over a real socket.

use crate::{mount, Error, Events, HttpTransport, Reply, Transport, MAX_FAILURES, MAX_RETRY};
use http::router::Router;
use std::io;
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Duration;

/// Calls of `ticks`, and the `Last-Event-ID` each was given.
static TICK_CALLS: Mutex<Vec<Option<String>>> = Mutex::new(Vec::new());
/// How many events `ticks` has sent, on every call.
static TICKS_SENT: AtomicUsize = AtomicUsize::new(0);

crate::stream_fn! {
    /// 1 to `last`, each with its number as id. Its first call drops the
    /// connection after `drop_after` events.
    fn ticks(cx: &mut Context, last: u32, drop_after: u32) -> Result<Events<u32>, String> {
        let after = cx.last_event_id().map(str::to_string);
        let call = {
            let mut calls = TICK_CALLS.lock().unwrap();
            calls.push(after.clone());
            calls.len()
        };
        if last == 0 {
            return Err("nothing to send".to_string());
        }
        let start = after.and_then(|id| id.parse::<u32>().ok()).map_or(1, |n| n + 1);
        let events = (start..=last).map(move |n| {
            if call == 1 && n > drop_after {
                return Err(io::Error::other("the connection drops"));
            }
            TICKS_SENT.fetch_add(1, Ordering::SeqCst);
            Ok((n.to_string(), n))
        });
        Ok(Events::new(events).retry(Duration::from_millis(10)))
    }
}

fn with_server(run: impl FnOnce(&HttpTransport)) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = server::Server::new(listener).unwrap();
    let stopper = server.stopper();
    let router = mount(Router::new(), vec![ticks::route()]);
    let serving = std::thread::spawn(move || server.serve(router));
    run(&HttpTransport::new(&format!("http://{address}")));
    stopper.stop(Duration::from_secs(5));
    serving.join().unwrap().unwrap();
}

/// The one test that calls `ticks`, since its counters are shared.
#[test]
fn a_dropped_stream_resumes_after_the_last_event_and_gives_each_once() {
    with_server(|transport| {
        let mut subscription = ticks::subscribe(transport, 5, 2);
        let got: Vec<u32> = subscription.by_ref().map(Result::unwrap).collect();
        assert_eq!(got, vec![1, 2, 3, 4, 5]);
        assert_eq!(subscription.last_id(), Some("5"));
        assert_eq!(subscription.next(), None, "a stream that ended stays ended");
        // Two calls: the first, and one that went on after event 2. The
        // `end` event means no third.
        assert_eq!(*TICK_CALLS.lock().unwrap(), vec![None, Some("2".to_string())]);
        assert_eq!(TICKS_SENT.load(Ordering::SeqCst), 5);

        // The function's own error ends the subscription, typed, and no
        // call follows it.
        TICK_CALLS.lock().unwrap().clear();
        let errors: Vec<_> = ticks::subscribe(transport, 0, 0).collect();
        assert_eq!(errors, vec![Err(Error::Failed("nothing to send".to_string()))]);
        assert_eq!(TICK_CALLS.lock().unwrap().len(), 1);

        // Arguments of the wrong type are the server's 400, never retried.
        let refused: Vec<Result<u32, Error<String>>> = crate::subscribe(transport, "ticks", vec![crate::Value::Bool(true)]).collect();
        assert!(matches!(refused.as_slice(), [Err(Error::Status(400, _))]), "{refused:?}");
        assert_eq!(TICK_CALLS.lock().unwrap().len(), 1, "the body never ran");
    });
}

#[test]
fn a_stream_is_written_until_the_connection_closes() {
    let events = Events::new(std::iter::once(Ok(("1".to_string(), 1u32))));
    let response = events.into_values().into_response();
    assert!(response.is_streamed());
    assert!(!response.is_chunked());
}

/// A transport whose every call fails, counting them.
struct Down(AtomicUsize);

impl Transport for Down {
    fn post(&self, _: &str, _: &str, _: Vec<u8>) -> Result<Reply, String> {
        Err("down".to_string())
    }
    fn open(&self, _: &str, _: &str, _: Vec<u8>, _: &[(&str, &str)]) -> Result<crate::Opened, String> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Err("down".to_string())
    }
}

/// A transport that keeps the default `open`.
struct Plain;

impl Transport for Plain {
    fn post(&self, _: &str, _: &str, _: Vec<u8>) -> Result<Reply, String> {
        Err("no".to_string())
    }
}

#[test]
fn a_cut_json_answer_keeps_the_read_error() {
    struct Cut;

    impl io::Read for Cut {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::UnexpectedEof, "the connection closed early"))
        }
    }

    let body = io::Read::chain(&br#"{"err":"#[..], Cut);
    let opened = crate::Opened { status: 200, content_type: Some("application/json".into()), body: Box::new(body) };
    let error = super::not_streamed::<String>(opened, Some("application/json"), "not a stream");
    assert_eq!(error, Error::Transport("the connection closed early".into()));
}

#[test]
fn the_queue_is_read_in_order_and_stops_at_the_first_error() {
    // The first event straddles two reads. The second read brings the rest.
    let first = &b"data: "[..];
    let rest = &b"1\n\nevent: other\ndata: skip\n\ndata: 2\n\ndata: bad\n\ndata: 3\n\n"[..];
    let body = io::Read::chain(first, rest);
    let mut stream = crate::subscribe::<u32, String>(&Plain, "ticks", Vec::new()).retry(Duration::ZERO);
    stream.reader = Some((Box::new(body), super::Parser::new()));
    assert_eq!(stream.next(), Some(Ok(1)));
    assert_eq!(stream.next(), Some(Ok(2)));
    assert_eq!(stream.next(), Some(Err(Error::Malformed("an event that is not JSON"))));
    assert_eq!(stream.next(), None);
    assert_eq!(stream.calls, 0, "no reconnect while there are queued events");
}

#[test]
fn a_server_that_cannot_be_reached_is_given_up_after_a_bound() {
    let down = Down(AtomicUsize::new(0));
    let got: Vec<Result<u32, Error<String>>> = ticks::subscribe(&down, 5, 5).retry(Duration::from_millis(1)).collect();
    assert!(matches!(got.as_slice(), [Err(Error::Transport(why))] if why.contains("down")), "{got:?}");
    assert_eq!(down.0.load(Ordering::SeqCst), MAX_FAILURES as usize);
    let got: Vec<Result<u32, Error<String>>> = ticks::subscribe(&Plain, 5, 5).retry(Duration::from_millis(1)).collect();
    assert!(matches!(got.as_slice(), [Err(Error::Transport(why))] if why.contains("cannot stream")), "{got:?}");
}

/// A transport that answers each call with the next of its answers, and
/// keeps the `Last-Event-ID` each call was given.
struct Script {
    answers: Mutex<Vec<(u16, &'static str, String)>>,
    asked: Mutex<Vec<Option<String>>>,
}

impl Transport for Script {
    fn post(&self, _: &str, _: &str, _: Vec<u8>) -> Result<Reply, String> {
        Err("not used".to_string())
    }
    fn open(&self, _: &str, _: &str, _: Vec<u8>, headers: &[(&str, &str)]) -> Result<crate::Opened, String> {
        self.asked.lock().unwrap().push(headers.iter().find(|(n, _)| *n == "last-event-id").map(|(_, v)| v.to_string()));
        let mut answers = self.answers.lock().unwrap();
        if answers.is_empty() {
            return Err("no more answers".to_string());
        }
        let (status, content_type, body) = answers.remove(0);
        Ok(crate::Opened { status, content_type: Some(content_type.to_string()), body: Box::new(io::Cursor::new(body)) })
    }
}

/// What a subscription gives when the server answers `answers` in turn,
/// and the id each call sent.
fn scripted(answers: Vec<(u16, &'static str, String)>) -> (Vec<Result<u32, Error<String>>>, Vec<Option<String>>) {
    let script = Script { answers: Mutex::new(answers), asked: Mutex::default() };
    let got = crate::subscribe(&script, "ticks", vec![]).retry(Duration::from_millis(1)).collect();
    (got, script.asked.into_inner().unwrap())
}

const STREAM: &str = "text/event-stream";
const END: &str = "event: end\ndata: null\n\n";

#[test]
fn a_subscription_reads_events_by_their_type_and_id() {
    let first = "id: 3\ndata: 1\n\nevent: other\ndata: 9\n\nevent: message\ndata: 2\n\nid: 4\ndata: 8".to_string();
    let second = "id\ndata: 3\n\n".to_string();
    let third = format!("data: 4\n\n{END}data: 5\n\n");
    let (got, asked) = scripted(vec![(200, STREAM, first), (200, "Text/Event-Stream; charset=utf-8", second), (200, STREAM, third)]);
    assert_eq!(got, [Ok(1), Ok(2), Ok(3), Ok(4)]);
    // Event 4 was cut before its end, so it was not seen; an empty id is no id.
    assert_eq!(asked, [None, Some("3".to_string()), None]);
}

#[test]
fn a_call_that_brings_an_event_starts_the_count_of_failures_again() {
    let calls = MAX_FAILURES * 2;
    let mut answers: Vec<_> = (0..calls).map(|n| (200, STREAM, format!("data: {n}\n\n"))).collect();
    answers.push((200, STREAM, END.to_string()));
    let (got, asked) = scripted(answers);
    assert_eq!(got, (0..calls).map(Ok).collect::<Vec<_>>());
    assert_eq!(asked.len() as u32, calls + 1);
    // An event of another type is no value, so it does not.
    let (got, asked) = scripted((0..calls).map(|_| (200, STREAM, "event: other\ndata: 1\n\n".to_string())).collect());
    assert!(matches!(got.as_slice(), [Err(Error::Transport(why))] if why.contains("ended before its end event")), "{got:?}");
    assert_eq!(asked.len() as u32, MAX_FAILURES);
}

#[test]
fn an_answer_that_cannot_be_read_ends_the_subscription() {
    let json = "application/json";
    let malformed = |why| Err(Error::Malformed(why));
    for (answer, want) in [
        ((200, STREAM, "data: x\n\ndata: 1\n\n".to_string()), malformed("an event that is not JSON")),
        ((200, STREAM, format!("data: {}\n\n", "1".repeat(crate::sse::MAX_LINE))), malformed("a line or an event over its limit")),
        ((200, "text/plain", "data: 1\n\n".to_string()), malformed("the answer is not a stream of events")),
        ((200, json, "{\"err\":\"no\"}".to_string()), Err(Error::Failed("no".to_string()))),
        ((403, json, "{\"err\":\"no\"}".to_string()), Err(Error::Failed("no".to_string()))),
        ((200, json, "{\"ok\":1}".to_string()), malformed("the answer is neither a stream nor an error")),
        ((200, json, "{\"err\":\"a\",\"ok\":1}".to_string()), malformed("the answer is neither a stream nor an error")),
        ((500, STREAM, "é".repeat(150)), Err(Error::Status(500, "é".repeat(100)))),
    ] {
        let said = format!("{} {}", answer.0, answer.1);
        let (got, asked) = scripted(vec![answer]);
        assert_eq!((got, asked.len()), (vec![want], 1), "{said}");
    }
    let (got, _) = scripted(vec![(200, STREAM, "data: \"1\"\n\n".to_string())]);
    assert!(matches!(got.as_slice(), [Err(Error::Malformed(_))]), "{got:?}");
}

#[test]
fn the_server_sets_the_wait_up_to_a_bound() {
    let ask = |retry: &str| {
        let script = Script { answers: Mutex::new(vec![(200, STREAM, format!("{retry}data: 1\n\n"))]), asked: Mutex::default() };
        let mut subscription = crate::subscribe::<u32, String>(&script, "ticks", vec![]).retry(Duration::from_millis(7));
        assert_eq!(subscription.next(), Some(Ok(1)));
        subscription.retry
    };
    assert_eq!(ask(""), Duration::from_millis(7));
    assert_eq!(ask("retry: 25\n"), Duration::from_millis(25));
    assert_eq!(ask("retry: 60001\n"), MAX_RETRY);
    assert_eq!(ask("retry: 99999999999999999999\n"), MAX_RETRY);
    assert_eq!(crate::subscribe::<u32, String>(&Plain, "ticks", vec![]).retry(MAX_RETRY * 2).retry, MAX_RETRY);
}
