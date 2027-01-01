//! The rules of the event stream format, on bytes, whatever the split.

use super::{Event, Parser, TooLarge, MAX_DATA, MAX_IDS, MAX_LINE};

/// The events `bytes` give, fed `step` bytes at a time.
fn parse(bytes: &[u8], step: usize) -> Result<Vec<Event>, TooLarge> {
    let mut parser = Parser::new();
    let mut events = Vec::new();
    for piece in bytes.chunks(step.max(1)) {
        events.extend(parser.feed(piece)?);
    }
    Ok(events)
}

fn event(id: Option<&str>, kind: Option<&str>, data: &str) -> Event {
    Event { id: id.map(str::to_string), event: kind.map(str::to_string), data: data.to_string(), retry: None }
}

#[test]
fn events_read_the_same_whatever_the_split_and_line_end() {
    let lf = "data: one\ndata:two\n\n: a comment\nid: 7\nevent: tick\ndata:  three\n\nunknown: x\ndata\n\n";
    let want = vec![event(None, None, "one\ntwo"), event(Some("7"), Some("tick"), " three"), event(Some("7"), None, "")];
    for text in [lf.to_string(), lf.replace('\n', "\r\n"), lf.replace('\n', "\r")] {
        for step in [usize::MAX, 1, 2, 5] {
            assert_eq!(parse(text.as_bytes(), step), Ok(want.clone()), "{text:?} by {step}");
        }
    }
}

#[test]
fn the_parser_keeps_the_specification_rules() {
    // A byte order mark at the start is dropped, and only there.
    let bom = b"\xEF\xBB\xBFdata: a\n\n\xEF\xBB\xBFdata: b\n\n";
    for step in [usize::MAX, 1] {
        assert_eq!(parse(bom, step).unwrap(), vec![event(None, None, "a")], "by {step}");
    }
    // An event with no data line is not dispatched; its type is dropped.
    assert_eq!(parse(b"event: x\n\ndata: y\n\n", 1).unwrap(), vec![event(None, None, "y")]);
    // An id with a NUL is ignored; an empty id is kept, empty; the id lasts.
    let ids = b"id: 1\ndata: a\n\nid: 2\0\ndata: b\n\nid\ndata: c\n\n";
    assert_eq!(parse(ids, 1).unwrap(), vec![event(Some("1"), None, "a"), event(Some("1"), None, "b"), event(Some(""), None, "c")]);
    // Retry is read only when it is digits, at once, dispatched or not.
    let mut parser = Parser::new();
    parser.feed(b"retry: 25\n").unwrap();
    assert_eq!(parser.retry(), Some(25));
    parser.feed(b"retry: 3x\nretry: -1\nretry:\n\n").unwrap();
    assert_eq!(parser.retry(), Some(25));
    // An unfinished event is never given.
    assert_eq!(parse(b"data: half", 1).unwrap(), vec![]);
}

#[test]
fn an_empty_type_is_message() {
    // WHATWG HTML 9.2.6: the type is "message" unless the event type buffer
    // holds something other than the empty string.
    for step in [usize::MAX, 1] {
        let events = parse(b"event: tick\ndata: 1\n\nevent:\ndata: 2\n\nevent: \ndata: 3\n\nevent: x\nevent:\ndata: 4\n\n", step);
        let want = vec![event(None, Some("tick"), "1"), event(None, None, "2"), event(None, None, "3"), event(None, None, "4")];
        assert_eq!(events, Ok(want), "by {step}");
    }
    // Written, an empty type is no type at all: it reads back as "message".
    let bytes = Event { event: Some(String::new()), ..Event::data("x") }.to_bytes().unwrap();
    assert_eq!(bytes, b"data: x\n\n");
}

#[test]
fn written_events_read_back_as_they_were() {
    let cases = [
        Event { id: Some("42".into()), event: Some("note".into()), data: "a\nb\n\nc".into(), retry: None },
        Event::data(""),
        Event::data(":not a comment: \u{fc}"),
        Event { id: Some(String::new()), ..Event::data("x") },
    ];
    for written in cases {
        let bytes = written.to_bytes().unwrap();
        assert_eq!(parse(&bytes, 1).unwrap(), vec![written.clone()], "{:?}", String::from_utf8_lossy(&bytes));
    }
    // A CR or CRLF in the data reads back as LF.
    assert_eq!(parse(&Event::data("a\r\nb\rc").to_bytes().unwrap(), 1).unwrap(), vec![Event::data("a\nb\nc")]);
    let with_retry = Event { retry: Some(9), ..Event::data("r") };
    let mut parser = Parser::new();
    assert_eq!(parser.feed(&with_retry.to_bytes().unwrap()).unwrap(), vec![Event::data("r")]);
    assert_eq!(parser.retry(), Some(9));
    // An id or a type that would end its line is refused, not written.
    assert!(Event { id: Some("1\n2".into()), ..Event::data("x") }.to_bytes().is_err());
    assert!(Event { id: Some("1\02".into()), ..Event::data("x") }.to_bytes().is_err());
    assert!(Event { event: Some("a\rb".into()), ..Event::data("x") }.to_bytes().is_err());
}

#[test]
fn a_line_or_data_over_its_limit_is_refused() {
    let mut parser = Parser::new();
    assert_eq!(parser.feed(&vec![b'a'; MAX_LINE]).map(|e| e.len()), Ok(0));
    assert_eq!(parser.feed(b"a"), Err(TooLarge::Line));
    let line = format!("data: {}\n", "x".repeat(MAX_LINE - 7));
    let mut parser = Parser::new();
    let mut refused = None;
    for _ in 0..(MAX_DATA / (MAX_LINE - 7) + 2) {
        if let Err(e) = parser.feed(line.as_bytes()) {
            refused = Some(e);
            break;
        }
    }
    assert_eq!(refused, Some(TooLarge::Data));
}

#[test]
fn the_ids_that_small_events_inherit_are_bounded_for_each_feed() {
    let id = "i".repeat(60 * 1024);
    let fit = MAX_IDS / id.len();
    let mut parser = Parser::new();
    assert_eq!(parser.feed(format!("id: {id}\n").as_bytes()), Ok(vec![]));
    // As many as fit, and again in the next call: the bound is for what one call gives.
    for _ in 0..2 {
        assert_eq!(parser.feed("data\n\n".repeat(fit).as_bytes()).map(|events| events.len()), Ok(fit));
    }
    assert_eq!(parser.feed("data\n\n".repeat(fit + 1).as_bytes()), Err(TooLarge::Ids));
}
