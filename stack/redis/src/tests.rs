//! The properties the module docs claim: the pure parts on bytes (the parser
//! of every reply type, the limits, the command writer), then the whole
//! client over loopback and Unix sockets against a scripted fake server, which also
//! plays the servers that misbehave.
//!
//! Each guard is tested in one place only, so that a planted bug in it
//! (`stack/controls.py`) fails exactly one test.

mod collections;
mod secure;
mod subscribe;
#[cfg(unix)]
mod unix;

use crate::error::Error;
use crate::pool::{Pool, PoolError};
use crate::resp::{command, Limits, Parser, Value};
use crate::reuse::{self, PoolOptions, Why};
use crate::{Config, Connection, Options, Ttl};
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

// ---- helpers for bytes ----

fn simple(text: &str) -> Vec<u8> {
    format!("+{text}\r\n").into_bytes()
}

fn err(text: &str) -> Vec<u8> {
    format!("-{text}\r\n").into_bytes()
}

fn integer(n: i64) -> Vec<u8> {
    format!(":{n}\r\n").into_bytes()
}

fn bulk(data: &[u8]) -> Vec<u8> {
    let mut out = format!("${}\r\n", data.len()).into_bytes();
    out.extend_from_slice(data);
    out.extend_from_slice(b"\r\n");
    out
}

fn null_bulk() -> Vec<u8> {
    b"$-1\r\n".to_vec()
}

fn array(elements: &[Vec<u8>]) -> Vec<u8> {
    let mut out = format!("*{}\r\n", elements.len()).into_bytes();
    for e in elements {
        out.extend_from_slice(e);
    }
    out
}

fn args(words: &[&[u8]]) -> Vec<Vec<u8>> {
    words.iter().map(|word| word.to_vec()).collect()
}

fn null_array() -> Vec<u8> {
    b"*-1\r\n".to_vec()
}

/// Feeds `bytes` to a fresh parser one byte at a time and gives the values,
/// so that a reply split at every byte boundary is tested.
fn parse_byte_by_byte(bytes: &[u8], limits: Limits) -> Result<Vec<Value>, Error> {
    let mut parser = Parser::new(limits);
    let mut values = Vec::new();
    for &b in bytes {
        parser.feed(&[b]);
        while let Some(v) = parser.next_value()? {
            values.push(v);
        }
    }
    while let Some(v) = parser.next_value()? {
        values.push(v);
    }
    Ok(values)
}

/// Feeds `bytes` to a fresh parser all at once and gives the values.
fn parse_all(bytes: &[u8], limits: Limits) -> Result<Vec<Value>, Error> {
    let mut parser = Parser::new(limits);
    parser.feed(bytes);
    let mut values = Vec::new();
    while let Some(v) = parser.next_value()? {
        values.push(v);
    }
    Ok(values)
}

// ---- the parser: every reply type ----

#[test]
fn resp2_simple_types_parse() {
    let bytes = [
        simple("OK"),
        err("ERR unknown command"),
        integer(12345),
        integer(-1),
        bulk(b"hello"),
        bulk(b""),
        null_bulk(),
        array(&[bulk(b"a"), integer(1), simple("x")]),
        null_array(),
    ]
    .concat();
    let values = parse_all(&bytes, Limits::default()).unwrap();
    assert_eq!(values, vec![
        Value::SimpleString("OK".to_string()),
        Value::Error("ERR unknown command".to_string()),
        Value::Integer(12345),
        Value::Integer(-1),
        Value::BulkString(Some(b"hello".to_vec())),
        Value::BulkString(Some(Vec::new())),
        Value::BulkString(None),
        Value::Array(Some(vec![
            Value::BulkString(Some(b"a".to_vec())),
            Value::Integer(1),
            Value::SimpleString("x".to_string()),
        ])),
        Value::Array(None),
    ]);
}

#[test]
fn resp3_types_parse() {
    let bytes = [
        b"_\r\n".to_vec(),                          // null
        b"#t\r\n".to_vec(),                         // boolean true
        b"#f\r\n".to_vec(),                         // boolean false
        b",3.14\r\n".to_vec(),                      // double
        b",inf\r\n".to_vec(),                       // double infinity
        b",-inf\r\n".to_vec(),                      // double -infinity
        b",nan\r\n".to_vec(),                       // double NaN
        b"(3492890652409043852930850943825024385\r\n".to_vec(), // big number
        b"=15\r\ntxt:Some string\r\n".to_vec(),     // verbatim string
        b"!21\r\nSYNTAX invalid syntax\r\n".to_vec(), // blob error
        b"%1\r\n$3\r\nfoo\r\n$3\r\nbar\r\n".to_vec(), // map
        b"~2\r\n$3\r\none\r\n$3\r\ntwo\r\n".to_vec(), // set
        b">2\r\n$7\r\nmessage\r\n$5\r\nhello\r\n".to_vec(), // push
        b"|1\r\n$5\r\nttl-1\r\n:3600\r\n$5\r\nvalue\r\n".to_vec(), // attribute
    ]
    .concat();
    let values = parse_all(&bytes, Limits::default()).unwrap();
    assert_eq!(values.len(), 14);
    assert_eq!(values[0], Value::Null);
    assert_eq!(values[1], Value::Boolean(true));
    assert_eq!(values[2], Value::Boolean(false));
    assert_eq!(values[3], Value::Double(3.14));
    assert_eq!(values[4], Value::Double(f64::INFINITY));
    assert_eq!(values[5], Value::Double(f64::NEG_INFINITY));
    assert!(matches!(values[6], Value::Double(n) if n.is_nan()));
    assert_eq!(values[7], Value::BigNumber("3492890652409043852930850943825024385".to_string()));
    assert_eq!(values[8], Value::VerbatimString(b"txt:Some string".to_vec()));
    assert_eq!(values[9], Value::BlobError(b"SYNTAX invalid syntax".to_vec()));
    assert_eq!(values[10], Value::Map(vec![(
        Value::BulkString(Some(b"foo".to_vec())),
        Value::BulkString(Some(b"bar".to_vec())),
    )]));
    assert_eq!(values[11], Value::Set(vec![
        Value::BulkString(Some(b"one".to_vec())),
        Value::BulkString(Some(b"two".to_vec())),
    ]));
    assert_eq!(values[12], Value::Push(vec![
        Value::BulkString(Some(b"message".to_vec())),
        Value::BulkString(Some(b"hello".to_vec())),
    ]));
    // The attribute is the 14th value (index 13).
    match &values[13] {
        Value::Attribute { attributes, reply } => {
            assert_eq!(attributes, &vec![(
                Value::BulkString(Some(b"ttl-1".to_vec())),
                Value::Integer(3600),
            )]);
            assert_eq!(**reply, Value::BulkString(Some(b"value".to_vec())));
        }
        other => panic!("expected an attribute, got {other:?}"),
    }
}

/// `INFO` and `CLIENT LIST` are bulk strings in RESP2 and verbatim strings in RESP3: the text is the same.
#[test]
fn the_text_of_a_verbatim_string_has_no_format() {
    let replies = [bulk(b"id=3 name="), b"=14\r\ntxt:id=3 name=\r\n".to_vec(), b"=14\r\nmkd:id=3 name=\r\n".to_vec()].concat();
    for value in parse_all(&replies, Limits::default()).unwrap() {
        assert_eq!(value.as_str(), Some("id=3 name="), "{value:?}");
    }
    let edges = parse_all(b"=4\r\ntxt:\r\n=6\r\ntxt:\xff\xff\r\n", Limits::default()).unwrap();
    assert_eq!(edges.iter().map(Value::as_str).collect::<Vec<_>>(), [Some(""), None]);
    // One that a caller made, shorter than its format, is no string and no panic.
    assert_eq!(Value::VerbatimString(b"txt".to_vec()).as_str(), None);
    assert_eq!(Value::VerbatimString(b"txtXdata".to_vec()).as_str(), None);
    // Only the first `:` is not text, and the end of the text stays.
    assert_eq!(Value::VerbatimString(b"txt:db0:keys=1\r\n".to_vec()).as_str(), Some("db0:keys=1\r\n"));
}

#[test]
fn nested_aggregates_parse() {
    // An array containing an array containing a map.
    let inner_map = b"%1\r\n$3\r\nkey\r\n$5\r\nvalue\r\n".to_vec();
    let inner_array = array(&[inner_map]);
    let outer = array(&[inner_array]);
    let values = parse_all(&outer, Limits::default()).unwrap();
    assert_eq!(values, vec![Value::Array(Some(vec![Value::Array(Some(vec![
        Value::Map(vec![(
            Value::BulkString(Some(b"key".to_vec())),
            Value::BulkString(Some(b"value".to_vec())),
        )]),
    ]))]))]);
}

#[test]
fn every_split_gives_the_same_values() {
    // Every reply type, fed whole and one byte at a time: the values are
    // the same, so a reply split at any byte boundary parses identically.
    let bytes = [
        simple("OK"),                                     // simple string
        err("ERR bad"),                                   // simple error
        integer(42),                                      // integer
        integer(i64::MIN),                                // the lowest integer
        bulk(b"some value with \r\n inside"),             // bulk string
        array(&[bulk(b"a"), array(&[integer(1), integer(2)]), null_bulk()]), // array
        b"%1\r\n+key\r\n:7\r\n".to_vec(),                 // map
        b">1\r\n+push\r\n".to_vec(),                      // push
        b"_\r\n".to_vec(),                                // null
        b"#t\r\n".to_vec(),                               // boolean
        b",3.25\r\n".to_vec(),                            // double
        b"(3492890652409043852930850943825024385\r\n".to_vec(), // big number
        b"=15\r\ntxt:Some string\r\n".to_vec(),           // verbatim string
        b"~2\r\n$3\r\none\r\n$3\r\ntwo\r\n".to_vec(),     // set
        b"!21\r\nSYNTAX invalid syntax\r\n".to_vec(),     // blob error
        b"|1\r\n$5\r\nttl-1\r\n:3600\r\n$5\r\nvalue\r\n".to_vec(), // attribute
    ]
    .concat();
    let whole = parse_all(&bytes, Limits::default()).unwrap();
    let split = parse_byte_by_byte(&bytes, Limits::default()).unwrap();
    assert_eq!(whole, split);
    assert_eq!(whole.len(), 16);
}

#[test]
fn a_big_number_keeps_its_sign() {
    for text in ["+9223372036854775808", "-9223372036854775809"] {
        let reply = format!("({text}\r\n");
        assert_eq!(parse_byte_by_byte(reply.as_bytes(), Limits::default()), Ok(vec![Value::BigNumber(text.to_string())]));
    }
    for reply in [b"(+\r\n".as_slice(), b"(+-1\r\n"] {
        assert!(matches!(parse_all(reply, Limits::default()), Err(Error::Protocol(_))));
    }
}

#[test]
fn the_extremes_of_an_integer_parse() {
    // i64::MIN and i64::MAX are valid RESP integers. The magnitude of
    // i64::MIN does not fit in a positive i64, so it is accumulated as a
    // negative number; one past either end of the range is a protocol
    // error.
    let values = parse_all(b":-9223372036854775808\r\n:9223372036854775807\r\n", Limits::default()).unwrap();
    assert_eq!(values, vec![Value::Integer(i64::MIN), Value::Integer(i64::MAX)]);
    // The lowest integer, one byte at a time too.
    let split = parse_byte_by_byte(b":-9223372036854775808\r\n", Limits::default()).unwrap();
    assert_eq!(split, vec![Value::Integer(i64::MIN)]);
    let result = parse_all(b":9223372036854775808\r\n", Limits::default());
    assert!(matches!(result, Err(Error::Protocol(_))), "{result:?}");
    let result = parse_all(b":-9223372036854775809\r\n", Limits::default());
    assert!(matches!(result, Err(Error::Protocol(_))), "{result:?}");
}

// ---- the parser: limits ----

#[test]
fn the_depth_limit_is_enforced() {
    let limits = Limits { max_depth: 2, ..Limits::default() };
    // Three levels of arrays: depth 0 (outer), 1 (middle), 2 (inner), and the
    // integer inside is at depth 3, which is over the limit of 2.
    let inner = array(&[integer(1)]);
    let middle = array(&[inner]);
    let outer = array(&[middle]);
    let result = parse_all(&outer, limits);
    assert!(matches!(result, Err(Error::TooLarge(_))), "{result:?}");
    // With a limit of 3 the same bytes are fine.
    let limits = Limits { max_depth: 3, ..Limits::default() };
    let result = parse_all(&outer, limits);
    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn the_depth_limit_counts_an_aggregate_before_it_opens() {
    // The limit is how many aggregates may be open at once: at the limit a
    // scalar still parses, but no aggregate header does, not even one that
    // holds nothing.
    let no_aggregate = Limits { max_depth: 0, ..Limits::default() };
    let result = parse_all(b":1\r\n", no_aggregate);
    assert!(result.is_ok(), "{result:?}");
    for bytes in [b"*0\r\n".to_vec(), b"%0\r\n".to_vec(), b"~0\r\n".to_vec(), b">0\r\n".to_vec(), b"|0\r\n:1\r\n".to_vec()] {
        let result = parse_all(&bytes, no_aggregate);
        assert!(matches!(result, Err(Error::TooLarge(_))), "{bytes:?}: {result:?}");
    }

    // One aggregate may be open: an empty array is fine, an aggregate
    // inside it is refused whatever it holds.
    let one = Limits { max_depth: 1, ..Limits::default() };
    let result = parse_all(b"*0\r\n", one);
    assert!(result.is_ok(), "{result:?}");
    let result = parse_all(b"*1\r\n:1\r\n", one);
    assert!(result.is_ok(), "{result:?}");
    let result = parse_all(b"*1\r\n*0\r\n", one);
    assert!(matches!(result, Err(Error::TooLarge(_))), "{result:?}");
    let result = parse_all(b"*1\r\n%0\r\n", one);
    assert!(matches!(result, Err(Error::TooLarge(_))), "{result:?}");
}

#[test]
fn the_element_count_limit_is_enforced() {
    let limits = Limits { max_elements: 2, ..Limits::default() };
    let too_many = array(&[integer(1), integer(2), integer(3)]);
    let result = parse_all(&too_many, limits);
    assert!(matches!(result, Err(Error::TooLarge(_))), "{result:?}");
    let just_right = array(&[integer(1), integer(2)]);
    let result = parse_all(&just_right, limits);
    assert!(result.is_ok(), "{result:?}");
    // A map with too many entries is also refused.
    let map = b"%3\r\n+ a\r\n:1\r\n+ b\r\n:2\r\n+ c\r\n:3\r\n".to_vec();
    let result = parse_all(&map, limits);
    assert!(matches!(result, Err(Error::TooLarge(_))), "{result:?}");
}

#[test]
fn the_element_budget_counts_every_element_of_the_reply() {
    // The budget is for the whole reply, not per aggregate: two arrays of
    // two elements each are within a per-aggregate limit of four, but the
    // reply holds six elements in total and is refused.
    let limits = Limits { max_elements: 4, ..Limits::default() };
    let inner = array(&[integer(1), integer(2)]);
    let result = parse_all(&array(&[inner.clone(), inner]), limits);
    assert!(matches!(result, Err(Error::TooLarge(_))), "{result:?}");

    // Four elements in one array are exactly the budget.
    let just_right = array(&[integer(1), integer(2), integer(3), integer(4)]);
    let result = parse_all(&just_right, limits);
    assert!(result.is_ok(), "{result:?}");

    // A map entry is a key and a value: with a budget of four, two entries
    // (four values) fit exactly and three do not.
    let two = b"%2\r\n+a\r\n:1\r\n+b\r\n:2\r\n".to_vec();
    let result = parse_all(&two, limits);
    assert!(result.is_ok(), "{result:?}");
    let three = b"%3\r\n+a\r\n:1\r\n+b\r\n:2\r\n+c\r\n:3\r\n".to_vec();
    let result = parse_all(&three, limits);
    assert!(matches!(result, Err(Error::TooLarge(_))), "{result:?}");
}

#[test]
fn the_bulk_size_limit_is_enforced() {
    let limits = Limits { max_bulk: 4, ..Limits::default() };
    let too_big = bulk(b"hello");
    let result = parse_all(&too_big, limits);
    assert!(matches!(result, Err(Error::TooLarge(_))), "{result:?}");
    let just_right = bulk(b"hell");
    let result = parse_all(&just_right, limits);
    assert!(result.is_ok(), "{result:?}");
    // A blob error over the limit is refused too.
    let blob = b"!10\r\n0123456789\r\n".to_vec();
    let result = parse_all(&blob, limits);
    assert!(matches!(result, Err(Error::TooLarge(_))), "{result:?}");
}

#[test]
fn a_limit_is_checked_before_anything_is_allocated() {
    // A bulk string that claims to be huge but whose bytes never arrive:
    // the limit is checked at the header, before we wait for the body.
    let limits = Limits { max_bulk: 10, ..Limits::default() };
    let mut parser = Parser::new(limits);
    parser.feed(b"$999999999\r\n");
    let result = parser.next_value();
    assert!(matches!(result, Err(Error::TooLarge(_))), "{result:?}");
}

#[test]
fn a_line_over_the_line_limit_is_refused() {
    let limits = Limits { max_line: 8, ..Limits::default() };
    // A line of exactly the limit is fine.
    let mut parser = Parser::new(limits);
    parser.feed(b"+12345678\r\n");
    assert_eq!(parser.next_value().unwrap(), Some(Value::SimpleString("12345678".to_string())));
    // One byte more, terminator already in: refused.
    let mut parser = Parser::new(limits);
    parser.feed(b"+123456789\r\n");
    assert!(matches!(parser.next_value(), Err(Error::TooLarge(_))));
    // The same for an error line and for a big number line.
    let mut parser = Parser::new(limits);
    parser.feed(b"-123456789\r\n");
    assert!(matches!(parser.next_value(), Err(Error::TooLarge(_))));
    let mut parser = Parser::new(limits);
    parser.feed(b"(123456789\r\n");
    assert!(matches!(parser.next_value(), Err(Error::TooLarge(_))));
    // And for the header line of an aggregate.
    let mut parser = Parser::new(limits);
    parser.feed(b"*123456789\r\n");
    assert!(matches!(parser.next_value(), Err(Error::TooLarge(_))));
}

#[test]
fn an_unterminated_line_is_refused_as_soon_as_it_is_too_long() {
    // A hostile server sends `+` and then bytes without ever ending the
    // line. The parser refuses it as soon as the line provably passes the
    // limit, without waiting for a terminator that may never come.
    let limits = Limits { max_line: 4, ..Limits::default() };
    let mut parser = Parser::new(limits);
    parser.feed(b"+1234");
    assert!(matches!(parser.next_value().unwrap(), None));
    parser.feed(b"5");
    assert!(matches!(parser.next_value(), Err(Error::TooLarge(_))));
}

#[test]
fn a_reply_over_the_reply_limit_is_refused() {
    let limits = Limits { max_reply: 32, ..Limits::default() };
    // An array of ten elements, eight of them in: the buffered reply is over
    // the limit while the value is still incomplete.
    let mut parser = Parser::new(limits);
    parser.feed(b"*10\r\n:1\r\n:2\r\n:3\r\n:4\r\n:5\r\n:6\r\n:7\r\n:8\r\n");
    assert!(matches!(parser.next_value(), Err(Error::TooLarge(_))));
    // A whole value over the limit is refused too, when it is complete.
    let mut parser = Parser::new(limits);
    let mut bytes = b"$30\r\n".to_vec();
    bytes.extend_from_slice(&[b'x'; 30]);
    bytes.extend_from_slice(b"\r\n");
    parser.feed(&bytes);
    assert!(matches!(parser.next_value(), Err(Error::TooLarge(_))));
    // A value within the limit still parses.
    let mut parser = Parser::new(limits);
    parser.feed(b"$10\r\n0123456789\r\n");
    assert_eq!(parser.next_value().unwrap(), Some(Value::BulkString(Some(b"0123456789".to_vec()))));
}

// ---- the parser: malformed input ----

#[test]
fn malformed_input_is_refused_without_panicking() {
    // Each of these is malformed on its own: the parser can see the error
    // without waiting for more bytes.
    let cases: Vec<Vec<u8>> = vec![
        b"?\r\n".to_vec(),                                    // unknown type
        b"+bare \n".to_vec(),                                  // bare \n
        b"+bare \rX".to_vec(),                                 // bare \r
        b":not a number\r\n".to_vec(),                         // bad integer
        b":99999999999999999999\r\n".to_vec(),                 // integer overflow
        b"$-2\r\n".to_vec(),                                   // negative bulk length
        b"*-2\r\n".to_vec(),                                   // negative array count
        b"#x\r\n".to_vec(),                                    // bad boolean
        b",not a double\r\n".to_vec(),                         // bad double
        b"(12a34\r\n".to_vec(),                                // big number not digits
        b"=3\r\nab\r\n".to_vec(),                              // verbatim too short
        b"=5\r\ntxtXdata\r\n".to_vec(),                        // verbatim no ':'
        b"%-1\r\n".to_vec(),                                   // negative map count
    ];
    for bytes in cases {
        let result = parse_all(&bytes, Limits::default());
        assert!(result.is_err(), "expected an error for {bytes:?}, got {result:?}");
    }
}

#[test]
fn incomplete_input_produces_no_value() {
    // These are not malformed: the parser waits for more bytes and produces
    // no value, which is correct for an incremental parser.
    let cases: Vec<Vec<u8>> = vec![
        b"+no terminator".to_vec(),                            // no \r\n yet
        b"$5\r\nhell\r\n".to_vec(),                            // bulk claims 5, has 4 before \r\n
        b"$5\r\nhelloX".to_vec(),                              // bulk not yet followed by \r\n
        b"*2\r\n:1\r\n".to_vec(),                              // array short of elements
        b"!5\r\nhelloX".to_vec(),                              // blob error not yet followed by \r\n
    ];
    for bytes in cases {
        let result = parse_all(&bytes, Limits::default());
        assert!(result.is_ok(), "expected no error for incomplete {bytes:?}, got {result:?}");
        assert!(result.unwrap().is_empty(), "expected no value for incomplete {bytes:?}");
    }
}

#[test]
fn after_a_protocol_error_the_parser_keeps_returning_it() {
    let mut parser = Parser::new(Limits::default());
    parser.feed(b"?\r\n");
    let first = parser.next_value();
    assert!(matches!(first, Err(Error::Protocol(_))));
    // The parser is now failed: it keeps returning the same error.
    let second = parser.next_value();
    assert!(matches!(second, Err(Error::Protocol(_))));
    // Feeding more bytes does not help.
    parser.feed(b"+OK\r\n");
    let third = parser.next_value();
    assert!(matches!(third, Err(Error::Protocol(_))));
}

#[test]
fn a_length_that_is_missing_or_negative_is_refused() {
    let refused = |bytes: &[u8], what| assert_eq!(parse_all(bytes, Limits::default()), Err(Error::Protocol(what)));
    refused(b"$\r\n", "a bulk length is not a decimal number");
    refused(b"$-2\r\n", "a negative bulk length");
    refused(b"=-2\r\n", "a negative verbatim length");
    refused(b"!-1\r\n", "a negative blob error length");
}

#[test]
fn a_body_that_is_not_followed_by_crlf_is_refused() {
    let refused = |bytes: &[u8], what| assert_eq!(parse_all(bytes, Limits::default()), Err(Error::Protocol(what)));
    refused(b"$2\r\nabXX", "a bulk string is not followed by \\r\\n");
    refused(b"=5\r\ntxt:aXX", "a verbatim string is not followed by \\r\\n");
    refused(b"!2\r\nabXX", "a blob error is not followed by \\r\\n");
}

#[test]
fn a_verbatim_string_needs_its_colon_and_may_have_no_data() {
    assert_eq!(parse_all(b"=4\r\ntxt:\r\n", Limits::default()), Ok(vec![Value::VerbatimString(b"txt:".to_vec())]));
    assert_eq!(parse_all(b"=7\r\ntxtXabc\r\n", Limits::default()), Err(Error::Protocol("a verbatim string has no ':' after its format")));
}

#[test]
fn the_bulk_limit_covers_big_numbers_verbatim_strings_and_blob_errors() {
    let limits = Limits { max_bulk: 3, ..Limits::default() };
    assert_eq!(parse_all(b"(123\r\n", limits), Ok(vec![Value::BigNumber("123".to_string())]));
    assert_eq!(parse_all(b"(1234\r\n", limits), Err(Error::TooLarge("a big number from the server")));
    assert_eq!(parse_all(b"=5\r\ntxt:a\r\n", limits), Err(Error::TooLarge("a verbatim string from the server")));
    assert_eq!(parse_all(b"!3\r\nabc\r\n", limits), Ok(vec![Value::BlobError(b"abc".to_vec())]));
}

#[test]
fn a_reply_of_exactly_the_reply_limit_is_taken() {
    // `$3\r\nabc\r\n` is nine bytes.
    assert_eq!(parse_all(b"$3\r\nabc\r\n", Limits { max_reply: 9, ..Limits::default() }), Ok(vec![Value::BulkString(Some(b"abc".to_vec()))]));
    // Seven bytes of an unfinished reply are still within a limit of seven.
    assert_eq!(parse_all(b"$5\r\nabc", Limits { max_reply: 7, ..Limits::default() }), Ok(Vec::new()));
}

#[test]
fn a_null_with_anything_after_the_underscore_is_refused() {
    assert_eq!(parse_all(b"_x\r\n", Limits::default()), Err(Error::Protocol("a null is not exactly _\\r\\n")));
}

#[test]
fn a_header_that_claims_more_than_the_element_budget_is_refused_at_once() {
    // None of the three elements has to arrive.
    let limits = Limits { max_elements: 2, ..Limits::default() };
    assert_eq!(parse_all(b"*3\r\n", limits), Err(Error::TooLarge("too many elements in a reply")));
}

// ---- the command writer ----

#[test]
fn a_command_is_an_array_of_bulk_strings() {
    let bytes = command(&[b"SET", b"key", b"value"]);
    assert_eq!(bytes, b"*3\r\n$3\r\nSET\r\n$3\r\nkey\r\n$5\r\nvalue\r\n".to_vec());
}

#[test]
fn an_argument_with_special_bytes_keeps_its_own_length() {
    // An argument that contains \r\n or $ or * must not change the framing.
    let bytes = command(&[b"GET", b"a\r\n$9\r\ninjected"]);
    assert_eq!(bytes, b"*2\r\n$3\r\nGET\r\n$15\r\na\r\n$9\r\ninjected\r\n".to_vec());
    // And the parser reads it back as exactly two arguments.
    let values = parse_all(&bytes, Limits::default()).unwrap();
    assert_eq!(values, vec![Value::Array(Some(vec![
        Value::BulkString(Some(b"GET".to_vec())),
        Value::BulkString(Some(b"a\r\n$9\r\ninjected".to_vec())),
    ]))]);
}

#[test]
fn an_empty_command_is_an_empty_array() {
    let bytes = command(&[]);
    assert_eq!(bytes, b"*0\r\n".to_vec());
}

// ---- the fake server ----

/// What a `Peer` talks through: a socket, or TLS over one (`secure`).
trait Channel: Read + Write {
    fn set_timeout(&mut self, timeout: Duration);
    /// Ends the server's side as one that is gone does: nothing is said first.
    fn cut(&mut self);
}

impl Channel for TcpStream {
    fn set_timeout(&mut self, timeout: Duration) {
        self.set_read_timeout(Some(timeout)).unwrap();
    }
    fn cut(&mut self) {
        self.shutdown(Shutdown::Write).unwrap();
    }
}

/// The server side of one connection, run by a script on its own thread.
/// The parser stays alive between commands: several commands can arrive in
/// one write (pipelining), and the bytes past the first command must survive
/// until the next `read_command`.
struct Peer {
    stream: Box<dyn Channel>,
    parser: Parser,
}

impl Peer {
    fn new(stream: impl Channel + 'static) -> Peer {
        Peer { stream: Box::new(stream), parser: Parser::new(Limits::default()) }
    }

    /// Reads one command (an array of bulk strings) and gives its arguments.
    fn read_command(&mut self) -> Vec<Vec<u8>> {
        let mut chunk = [0u8; 4096];
        loop {
            if let Some(value) = self.parser.next_value().expect("the client sent a bad command") {
                let Value::Array(Some(items)) = value else { panic!("a command is not an array") };
                return items.into_iter().map(|item| match item {
                    Value::BulkString(Some(bytes)) => bytes,
                    other => panic!("a command argument is not a bulk string: {other:?}"),
                }).collect();
            }
            let n = self.stream.read(&mut chunk).expect("the client closed the connection");
            assert!(n > 0, "the client closed the connection");
            self.parser.feed(&chunk[..n]);
        }
    }

    fn send(&mut self, bytes: &[u8]) {
        self.stream.write_all(bytes).unwrap();
    }

    /// Whether the client closed the connection without sending more. Only
    /// a clean end of the stream counts: a read error (a timeout, a reset)
    /// is not a close.
    fn closed(&mut self) -> bool {
        if self.parser.has_pending() {
            return false;
        }
        self.stream.set_timeout(Duration::from_secs(5));
        let mut one = [0u8; 1];
        matches!(self.stream.read(&mut one), Ok(0))
    }
}

enum FakeAddress {
    Tcp(u16),
    #[cfg(unix)]
    Unix(unix::SocketDir),
}

#[derive(Clone, Copy)]
enum SocketKind {
    Tcp,
    #[cfg(unix)]
    Unix,
}

fn over_sockets(check: impl Fn(SocketKind)) {
    check(SocketKind::Tcp);
    #[cfg(unix)]
    check(SocketKind::Unix);
}

impl SocketKind {
    fn start(self, script: impl FnOnce(&mut Peer) + Send + 'static) -> Fake {
        match self {
            SocketKind::Tcp => Fake::start(script),
            #[cfg(unix)]
            SocketKind::Unix => {
                let dir = unix::SocketDir::new();
                let thread = dir.start(script);
                Fake { address: FakeAddress::Unix(dir), thread }
            }
        }
    }
}

struct Fake {
    address: FakeAddress,
    thread: JoinHandle<()>,
}

impl Fake {
    fn start(script: impl FnOnce(&mut Peer) + Send + 'static) -> Fake {
        Fake::raw(|stream| script(&mut Peer::new(stream)))
    }

    /// A server whose script gets the socket itself.
    fn raw(script: impl FnOnce(TcpStream) + Send + 'static) -> Fake {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let thread = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            let _ = stream.set_nodelay(true);
            script(stream);
        });
        Fake { address: FakeAddress::Tcp(port), thread }
    }

    fn config(&self) -> Config {
        match &self.address {
            FakeAddress::Tcp(port) => Config::new("127.0.0.1", *port),
            #[cfg(unix)]
            FakeAddress::Unix(_) => Config::new("", 0),
        }
    }

    fn connect(&self, config: &Config, options: &Options) -> Result<Connection, Error> {
        match &self.address {
            FakeAddress::Tcp(_) => Connection::connect(config, options),
            #[cfg(unix)]
            FakeAddress::Unix(dir) => Connection::connect_unix(dir.path(), config, options),
        }
    }

    /// Waits for the script, so that its assertions count.
    fn finish(self) {
        self.thread.join().expect("the script of the fake server failed");
    }
}

fn options() -> Options {
    Options {
        connect_timeout: Duration::from_secs(5),
        timeout: Duration::from_secs(5),
        ..Options::default()
    }
}

fn connect(fake: &Fake) -> Connection {
    fake.connect(&fake.config(), &options()).unwrap()
}

// ---- the whole client against it ----

#[test]
fn a_session_auth_selects_and_runs_commands_in_order() {
    over_sockets(|socket| {
        let fake = socket.start(|p| {
            // AUTH
            let args = p.read_command();
            assert_eq!(args, vec![b"AUTH".to_vec(), b"pencil".to_vec()]);
            p.send(&simple("OK"));
            // SELECT
            let args = p.read_command();
            assert_eq!(args, vec![b"SELECT".to_vec(), b"2".to_vec()]);
            p.send(&simple("OK"));
            // GET
            let args = p.read_command();
            assert_eq!(args, vec![b"GET".to_vec(), b"name".to_vec()]);
            p.send(&bulk(b"alice"));
            // SET without expiry
            let args = p.read_command();
            assert_eq!(args, vec![b"SET".to_vec(), b"name".to_vec(), b"bob".to_vec()]);
            p.send(&simple("OK"));
            // SET with expiry
            let args = p.read_command();
            assert_eq!(args, vec![
                b"SET".to_vec(), b"name".to_vec(), b"bob".to_vec(),
                b"PX".to_vec(), b"5000".to_vec(),
            ]);
            p.send(&simple("OK"));
            // DEL
            let args = p.read_command();
            assert_eq!(args, vec![b"DEL".to_vec(), b"a".to_vec(), b"b".to_vec()]);
            p.send(&integer(2));
            // INCR
            let args = p.read_command();
            assert_eq!(args, vec![b"INCR".to_vec(), b"counter".to_vec()]);
            p.send(&integer(43));
            // EXPIRE
            let args = p.read_command();
            assert_eq!(args, vec![b"EXPIRE".to_vec(), b"name".to_vec(), b"60".to_vec()]);
            p.send(&integer(1));
            assert!(p.closed());
        });
        let config = fake.config().password("pencil").database(2);
        let mut conn = fake.connect(&config, &options()).unwrap();
        assert_eq!(conn.get("name").unwrap(), Some(b"alice".to_vec()));
        conn.set("name", b"bob", None).unwrap();
        conn.set("name", b"bob", Some(Duration::from_millis(5000))).unwrap();
        assert_eq!(conn.del(&["a", "b"]).unwrap(), 2);
        assert_eq!(conn.incr("counter").unwrap(), 43);
        assert!(conn.expire("name", 60).unwrap());
        drop(conn);
        fake.finish();
    });
}

#[test]
fn an_empty_command_is_refused_before_anything_is_sent() {
    let fake = Fake::start(|p| {
        assert!(p.closed());
    });
    let mut conn = connect(&fake);
    let result = conn.command(&[]);
    assert!(matches!(result, Err(Error::BadRequest(_))), "{result:?}");
    assert!(conn.is_usable());
    drop(conn);
    fake.finish();
}

#[test]
fn an_empty_command_in_a_pipe_keeps_the_whole_batch_from_being_sent() {
    let fake = Fake::start(|p| {
        assert!(p.closed());
    });
    let mut conn = connect(&fake);
    let result = conn.pipe(&[&[b"INCR", b"counter"], &[]]);
    assert!(matches!(result, Err(Error::BadRequest(_))), "{result:?}");
    assert!(conn.is_usable());
    drop(conn);
    fake.finish();
}

#[test]
fn a_sub_millisecond_expiry_is_refused_before_anything_is_sent() {
    over_sockets(|socket| {
        // An expiry under one millisecond would be sent as `PX 0`, which the
        // server rejects; the client refuses it locally as `BadRequest` and
        // sends nothing.
        let fake = socket.start(|p| {
            // No command arrives: the client closes without sending.
            assert!(p.closed());
        });
        let mut conn = connect(&fake);
        let result = conn.set("key", b"value", Some(Duration::from_micros(500)));
        assert!(matches!(result, Err(Error::BadRequest(_))), "{result:?}");
        let result = conn.set("key", b"value", Some(Duration::ZERO));
        assert!(matches!(result, Err(Error::BadRequest(_))), "{result:?}");
        assert!(conn.is_usable());
        drop(conn);
        fake.finish();
    });
}

#[test]
fn get_of_a_missing_key_gives_none() {
    over_sockets(|socket| {
        let fake = socket.start(|p| {
            let args = p.read_command();
            assert_eq!(args, vec![b"GET".to_vec(), b"missing".to_vec()]);
            p.send(&null_bulk());
            assert!(p.closed());
        });
        let mut conn = connect(&fake);
        assert_eq!(conn.get("missing").unwrap(), None);
        drop(conn);
        fake.finish();
    });
}

#[test]
fn a_server_error_leaves_the_connection_usable() {
    over_sockets(|socket| {
        let fake = socket.start(|p| {
            let args = p.read_command();
            assert_eq!(args, vec![b"GET".to_vec(), b"bad".to_vec()]);
            p.send(&err("ERR not an integer or out of range"));
            // The connection is still usable: the next command is answered.
            let args = p.read_command();
            assert_eq!(args, vec![b"GET".to_vec(), b"good".to_vec()]);
            p.send(&bulk(b"fine"));
            assert!(p.closed());
        });
        let mut conn = connect(&fake);
        let result = conn.get("bad");
        assert!(matches!(result, Err(Error::Server(m)) if m.contains("not an integer")));
        assert!(conn.is_usable());
        assert_eq!(conn.get("good").unwrap(), Some(b"fine".to_vec()));
        drop(conn);
        fake.finish();
    });
}

#[test]
fn a_blob_error_leaves_the_connection_usable() {
    over_sockets(|socket| {
        let fake = socket.start(|p| {
            let _ = p.read_command();
            p.send(b"!21\r\nSYNTAX invalid syntax\r\n");
            let args = p.read_command();
            assert_eq!(args, vec![b"GET".to_vec(), b"good".to_vec()]);
            p.send(&bulk(b"fine"));
            assert!(p.closed());
        });
        let mut conn = connect(&fake);
        let result = conn.get("bad");
        assert!(matches!(result, Err(Error::Server(m)) if m.contains("SYNTAX")));
        assert!(conn.is_usable());
        assert_eq!(conn.get("good").unwrap(), Some(b"fine".to_vec()));
        drop(conn);
        fake.finish();
    });
}

#[test]
fn an_integer_at_the_extreme_of_i64_is_a_reply_not_an_error() {
    over_sockets(|socket| {
        // `:-9223372036854775808` is a valid RESP integer. Its magnitude does
        // not fit in a positive i64, so it used to be refused as a protocol
        // error, which would have destroyed an otherwise healthy connection.
        let fake = socket.start(|p| {
            let args = p.read_command();
            assert_eq!(args, vec![b"INCR".to_vec(), b"counter".to_vec()]);
            p.send(&integer(i64::MIN));
            // The connection is still usable: the next command is answered.
            let args = p.read_command();
            assert_eq!(args, vec![b"GET".to_vec(), b"good".to_vec()]);
            p.send(&bulk(b"fine"));
            assert!(p.closed());
        });
        let mut conn = connect(&fake);
        assert_eq!(conn.incr("counter").unwrap(), i64::MIN);
        assert!(conn.is_usable());
        assert_eq!(conn.get("good").unwrap(), Some(b"fine".to_vec()));
        drop(conn);
        fake.finish();
    });
}

#[test]
fn a_reply_split_at_every_byte_boundary_over_the_socket() {
    // The fake server sends each reply one byte at a time, so the client's
    // reads see every reply split at every byte boundary, not as a whole.
    let fake = Fake::start(|p| {
        let _ = p.read_command();
        let _ = p.read_command();
        let _ = p.read_command();
        let replies: Vec<Vec<u8>> = vec![bulk(b"split"), integer(i64::MIN), b"_\r\n".to_vec()];
        for reply in &replies {
            for &b in reply {
                p.send(&[b]);
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        assert!(p.closed());
    });
    let mut conn = connect(&fake);
    let replies = conn.pipe(&[
        &[b"GET", b"a"],
        &[b"INCR", b"counter"],
        &[b"GET", b"b"],
    ]).unwrap();
    assert_eq!(replies, vec![
        Value::BulkString(Some(b"split".to_vec())),
        Value::Integer(i64::MIN),
        Value::Null,
    ]);
    assert!(conn.is_usable());
    drop(conn);
    fake.finish();
}

#[test]
fn a_timeout_makes_the_connection_unusable() {
    let fake = Fake::start(|p| {
        let _ = p.read_command();
        // Never reply: the client's deadline passes.
        std::thread::sleep(Duration::from_secs(10));
    });
    let config = fake.config();
    let options = Options {
        connect_timeout: Duration::from_secs(5),
        timeout: Duration::from_millis(200),
        ..Options::default()
    };
    let mut conn = Connection::connect(&config, &options).unwrap();
    let result = conn.get("key");
    assert!(matches!(result, Err(Error::Timeout)), "{result:?}");
    assert!(!conn.is_usable());
    // Every later call says Unusable and sends nothing.
    let result = conn.get("key");
    assert!(matches!(result, Err(Error::Unusable)), "{result:?}");
    drop(conn);
    // The fake server thread is still sleeping; do not join it.
    std::mem::forget(fake);
}

#[test]
fn a_server_that_dribbles_bytes_cannot_hold_the_caller() {
    // One deadline covers the whole reply: the fake server waits 50 ms
    // before each byte, so the five bytes of `+OK\r\n` arrive over 250 ms
    // and the last one lands past the client's 200 ms timeout. An
    // implementation that reset the read timeout on every received byte
    // would let the reply through, since every gap between two bytes is
    // under the timeout.
    let fake = Fake::start(|p| {
        let _ = p.read_command();
        for &b in b"+OK\r\n" {
            std::thread::sleep(Duration::from_millis(50));
            if p.stream.write_all(&[b]).is_err() {
                return; // the client gave up and closed
            }
        }
    });
    let config = fake.config();
    let options = Options {
        connect_timeout: Duration::from_secs(5),
        timeout: Duration::from_millis(200),
        ..Options::default()
    };
    let mut conn = Connection::connect(&config, &options).unwrap();
    let result = conn.get("key");
    assert!(matches!(result, Err(Error::Timeout)), "{result:?}");
    assert!(!conn.is_usable());
    drop(conn);
    // The server may still be dripping; do not join it.
    std::mem::forget(fake);
}

#[test]
fn a_protocol_error_makes_the_connection_unusable() {
    over_sockets(|socket| {
        let fake = socket.start(|p| {
            let _ = p.read_command();
            p.send(b"?not resp at all\r\n");
            assert!(p.closed());
        });
        let mut conn = connect(&fake);
        let result = conn.get("key");
        assert!(matches!(result, Err(Error::Protocol(_))), "{result:?}");
        assert!(!conn.is_usable());
        let result = conn.get("key");
        assert!(matches!(result, Err(Error::Unusable)), "{result:?}");
        drop(conn);
        fake.finish();
    });
}

#[test]
fn a_reply_over_a_limit_makes_the_connection_unusable() {
    over_sockets(|socket| {
        let fake = socket.start(|p| {
            let _ = p.read_command();
            // The length alone, which fits the default limit but not the one below: the client does not wait for the bytes.
            p.send(b"$5\r\n");
            assert!(p.closed());
        });
        let config = fake.config();
        let options = Options {
            connect_timeout: Duration::from_secs(5),
            timeout: Duration::from_secs(5),
            limits: Limits { max_bulk: 4, ..Limits::default() },
        };
        let mut conn = fake.connect(&config, &options).unwrap();
        let result = conn.get("key");
        assert!(matches!(result, Err(Error::TooLarge(_))), "{result:?}");
        assert!(!conn.is_usable());
        assert_eq!(conn.get("key"), Err(Error::Unusable));
        drop(conn);
        fake.finish();
    });
}

#[test]
fn a_push_message_is_not_taken_for_a_reply() {
    over_sockets(|socket| {
        // RESP3 allows a push message at any time. It is not the reply to the
        // command: the client reads past it, and the stream stays in step, so
        // the next command gets its own reply and not the previous one.
        let fake = socket.start(|p| {
            let args = p.read_command();
            assert_eq!(args, vec![b"GET".to_vec(), b"k1".to_vec()]);
            p.send(b">1\r\n+ping\r\n"); // an interleaved push message
            p.send(&bulk(b"alice"));     // the actual reply
            let args = p.read_command();
            assert_eq!(args, vec![b"GET".to_vec(), b"k2".to_vec()]);
            p.send(&bulk(b"bob"));
            assert!(p.closed());
        });
        let mut conn = connect(&fake);
        assert_eq!(conn.get("k1").unwrap(), Some(b"alice".to_vec()));
        assert_eq!(conn.get("k2").unwrap(), Some(b"bob".to_vec()));
        assert!(conn.is_usable());
        drop(conn);
        fake.finish();
    });
}

#[test]
fn an_attribute_in_front_of_a_reply_is_not_taken_for_it() {
    over_sockets(|socket| {
        // RESP3 "Attributes": metadata, then the command's real reply.
        let fake = socket.start(|p| {
            p.read_command();
            p.send(b"|1\r\n+ttl\r\n:3600\r\n");
            p.send(&bulk(b"alice"));
            assert!(p.closed());
        });
        let mut conn = connect(&fake);
        assert_eq!(conn.get("k1").unwrap(), Some(b"alice".to_vec()));
        assert!(conn.is_usable());
        drop(conn);
        fake.finish();
    });
}

#[test]
fn pipelining_skips_a_push_message_between_replies() {
    over_sockets(|socket| {
        let fake = socket.start(|p| {
            let _ = p.read_command();
            let _ = p.read_command();
            p.send(&bulk(b"first"));
            p.send(b">1\r\n+ping\r\n"); // an interleaved push message
            p.send(&bulk(b"second"));
            assert!(p.closed());
        });
        let mut conn = connect(&fake);
        let replies = conn.pipe(&[
            &[b"GET", b"a"],
            &[b"GET", b"b"],
        ]).unwrap();
        assert_eq!(replies, vec![
            Value::BulkString(Some(b"first".to_vec())),
            Value::BulkString(Some(b"second".to_vec())),
        ]);
        assert!(conn.is_usable());
        drop(conn);
        fake.finish();
    });
}

#[test]
fn a_reply_of_an_unexpected_type_makes_the_connection_unusable() {
    over_sockets(|socket| {
        // GET answered with a simple string: the helper reports a protocol
        // error, and a connection that had one is never reused.
        let fake = socket.start(|p| {
            let _ = p.read_command();
            p.send(&simple("OK"));
            assert!(p.closed());
        });
        let mut conn = connect(&fake);
        let result = conn.get("key");
        assert!(matches!(result, Err(Error::Protocol(_))), "{result:?}");
        assert!(!conn.is_usable());
        // Every later call says Unusable and sends nothing.
        let result = conn.get("key");
        assert!(matches!(result, Err(Error::Unusable)), "{result:?}");
        drop(conn);
        fake.finish();
    });
}

#[test]
fn pipelining_sends_all_commands_and_reads_all_replies() {
    over_sockets(|socket| {
        let fake = socket.start(|p| {
            // Three commands arrive in one write; read them one by one.
            let args = p.read_command();
            assert_eq!(args, vec![b"GET".to_vec(), b"a".to_vec()]);
            let args = p.read_command();
            assert_eq!(args, vec![b"GET".to_vec(), b"b".to_vec()]);
            let args = p.read_command();
            assert_eq!(args, vec![b"INCR".to_vec(), b"counter".to_vec()]);
            // Reply to all three.
            p.send(&bulk(b"first"));
            p.send(&null_bulk());
            p.send(&integer(7));
            assert!(p.closed());
        });
        let mut conn = connect(&fake);
        let replies = conn.pipe(&[
            &[b"GET", b"a"],
            &[b"GET", b"b"],
            &[b"INCR", b"counter"],
        ]).unwrap();
        assert_eq!(replies, vec![
            Value::BulkString(Some(b"first".to_vec())),
            Value::BulkString(None),
            Value::Integer(7),
        ]);
        drop(conn);
        fake.finish();
    });
}

#[test]
fn pipelining_keeps_a_server_error_in_its_place() {
    over_sockets(|socket| {
        let fake = socket.start(|p| {
            let _ = p.read_command();
            let _ = p.read_command();
            p.send(&err("ERR first failed"));
            p.send(&bulk(b"second ok"));
            assert!(p.closed());
        });
        let mut conn = connect(&fake);
        let replies = conn.pipe(&[
            &[b"GET", b"a"],
            &[b"GET", b"b"],
        ]).unwrap();
        assert_eq!(replies.len(), 2);
        assert!(replies[0].is_error());
        assert_eq!(replies[1], Value::BulkString(Some(b"second ok".to_vec())));
        assert!(conn.is_usable());
        drop(conn);
        fake.finish();
    });
}

#[test]
fn a_pipeline_shares_one_deadline_for_all_its_commands() {
    // One deadline covers the whole batch: the fake server takes 150 ms
    // for the first reply and another 150 ms for the second, so the second
    // reply arrives past the client's 200 ms timeout for the batch, though
    // each reply alone is in time.
    let fake = Fake::start(|p| {
        let _ = p.read_command();
        let _ = p.read_command();
        for reply in [bulk(b"first"), bulk(b"second")] {
            std::thread::sleep(Duration::from_millis(150));
            if p.stream.write_all(&reply).is_err() {
                return; // the client gave up and closed
            }
        }
    });
    let config = fake.config();
    let options = Options {
        connect_timeout: Duration::from_secs(5),
        timeout: Duration::from_millis(200),
        ..Options::default()
    };
    let mut conn = Connection::connect(&config, &options).unwrap();
    let result = conn.pipe(&[
        &[b"GET", b"a"],
        &[b"GET", b"b"],
    ]);
    assert!(matches!(result, Err(Error::Timeout)), "{result:?}");
    assert!(!conn.is_usable());
    drop(conn);
    fake.finish();
}

#[test]
fn hello3_switches_to_resp3() {
    over_sockets(|socket| {
        let fake = socket.start(|p| {
            let args = p.read_command();
            assert_eq!(args, vec![b"HELLO".to_vec(), b"3".to_vec()]);
            // A RESP3 map reply to HELLO.
            p.send(b"%7\r\n$6\r\nserver\r\n$5\r\nredis\r\n$7\r\nversion\r\n$5\r\n7.0.0\r\n$5\r\nproto\r\n:3\r\n$2\r\nid\r\n:1\r\n$4\r\nmode\r\n$10\r\nstandalone\r\n$4\r\nrole\r\n$6\r\nmaster\r\n$7\r\nmodules\r\n*0\r\n");
            let args = p.read_command();
            assert_eq!(args, vec![b"GET".to_vec(), b"key".to_vec()]);
            // A RESP3 null reply.
            p.send(b"_\r\n");
            assert!(p.closed());
        });
        let config = fake.config().resp3();
        let mut conn = fake.connect(&config, &options()).unwrap();
        // RESP3 null is None, like a RESP2 null bulk string.
        assert_eq!(conn.get("key").unwrap(), None);
        drop(conn);
        fake.finish();
    });
}

#[test]
fn a_server_that_closes_the_connection_gives_an_io_error() {
    over_sockets(|socket| {
        let fake = socket.start(|p| {
            let _ = p.read_command();
            // Close without replying.
            p.stream.cut();
        });
        let mut conn = connect(&fake);
        let result = conn.get("key");
        assert!(matches!(result, Err(Error::Io(_))), "{result:?}");
        assert!(!conn.is_usable());
        drop(conn);
        fake.finish();
    });
}

// On Windows the reset drops what the client had not read yet.
#[cfg_attr(windows, ignore = "Windows drops unread data when the peer resets")]
#[test]
fn the_reason_that_a_server_gave_before_it_closed_is_read_after_the_reset() {
    let fake = Fake::raw(|mut stream| stream.write_all(&err("ERR max number of clients reached")).unwrap());
    let mut conn = connect(&fake);
    fake.finish(); // It has closed: what the client sends next is answered with a reset.
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    conn.wire.write(b"*", deadline).unwrap();
    std::thread::sleep(Duration::from_millis(50)); // the reset comes back
    assert_eq!(conn.wire.read_value(deadline), Ok(Value::Error("ERR max number of clients reached".to_string())));
    // A write says that the connection is over, and not that a timeout was refused. On a Mac it can take a few.
    let kind = loop {
        match conn.wire.write(b"*", deadline) {
            Ok(()) => std::thread::sleep(Duration::from_millis(10)),
            Err(Error::Io(kind)) => break kind,
            Err(other) => panic!("{other:?}"),
        }
    };
    assert!(std::time::Instant::now() < deadline, "the connection is over");
    assert_ne!(kind, std::io::ErrorKind::InvalidInput);
}

#[test]
fn only_the_refusal_of_a_connection_that_is_over_is_left_out_of_the_timeouts() {
    assert!(crate::unless_ended(Err(std::io::ErrorKind::InvalidInput.into())).is_ok());
    let other = crate::unless_ended(Err(std::io::ErrorKind::PermissionDenied.into()));
    assert_eq!(other.unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
}

#[test]
fn a_password_is_sent_before_hello() {
    over_sockets(|socket| {
        let fake = socket.start(|p| {
            // A server with a password refuses anything but `AUTH` first.
            let args = p.read_command();
            if args[0] != b"AUTH".to_vec() {
                p.send(&err("NOAUTH HELLO must be called with the client already authenticated"));
                return;
            }
            p.send(&simple("OK"));
            let args = p.read_command();
            assert_eq!(args, vec![b"HELLO".to_vec(), b"3".to_vec()]);
            p.send(b"%1\r\n$5\r\nproto\r\n:3\r\n");
            assert_eq!(p.read_command(), [b"SELECT".to_vec(), b"2".to_vec()]);
            p.send(&simple("OK"));
            assert_eq!(p.read_command(), [b"GET".to_vec(), b"name".to_vec()]);
            p.send(&bulk(b"alice"));
            assert!(p.closed());
        });
        let config = fake.config().password("pencil").resp3().database(2);
        let mut conn = fake.connect(&config, &options()).unwrap();
        assert_eq!(conn.get("name").unwrap(), Some(b"alice".to_vec()));
        drop(conn);
        fake.finish();
    });
}

#[test]
fn a_refused_sign_in_keeps_the_code_and_not_the_servers_words() {
    over_sockets(|socket| {
        for (reply, kept) in [
            ("ERR unknown command 'AUTH', with args beginning with: 'pencil' ", "ERR the server refused AUTH"),
            ("WRONGPASS invalid username-password pair", "WRONGPASS the server refused AUTH"),
            ("pencil is not a password", "ERR the server refused AUTH"),
        ] {
            let fake = socket.start(move |p| {
                assert_eq!(p.read_command(), vec![b"AUTH".to_vec(), b"pencil".to_vec()]);
                p.send(&err(reply));
            });
            let error = fake.connect(&fake.config().password("pencil"), &options()).err().expect("the server refused");
            assert_eq!(error, Error::Server(kept.to_string()));
            assert!(!format!("{error} {error:?}").contains("pencil"), "{error:?}");
            fake.finish();
        }
    });
}

// ---- hashes, lists, sets and keys ----

/// Reads one command, checks its words and sends the reply.
fn exchange(p: &mut Peer, words: &[&str], reply: &[u8]) {
    let expected: Vec<Vec<u8>> = words.iter().map(|w| w.as_bytes().to_vec()).collect();
    assert_eq!(p.read_command(), expected);
    p.send(reply);
}

#[test]
fn hash_helpers_send_their_commands_and_read_their_replies() {
    let fake = Fake::start(|p| {
        exchange(p, &["HSET", "user", "name", "alice"], &integer(1));
        exchange(p, &["HSET", "user", "name", "bob"], &integer(0));
        exchange(p, &["HGET", "user", "name"], &bulk(b"bob"));
        exchange(p, &["HGET", "user", "age"], &null_bulk());
        exchange(p, &["HGETALL", "user"], &array(&[bulk(b"name"), bulk(b"bob"), bulk(b"city"), bulk(b"Lyon")]));
        exchange(p, &["HGETALL", "nobody"], &array(&[]));
        exchange(p, &["HDEL", "user", "name", "city"], &integer(2));
        assert!(p.closed());
    });
    let mut conn = connect(&fake);
    assert!(conn.hset("user", "name", b"alice").unwrap());
    assert!(!conn.hset("user", "name", b"bob").unwrap());
    assert_eq!(conn.hget("user", "name").unwrap(), Some(b"bob".to_vec()));
    assert_eq!(conn.hget("user", "age").unwrap(), None);
    assert_eq!(conn.hgetall("user").unwrap(), vec![
        (b"name".to_vec(), b"bob".to_vec()),
        (b"city".to_vec(), b"Lyon".to_vec()),
    ]);
    assert_eq!(conn.hgetall("nobody").unwrap(), Vec::new());
    assert_eq!(conn.hdel("user", &["name", "city"]).unwrap(), 2);
    drop(conn);
    fake.finish();
}

#[test]
fn list_helpers_send_their_commands_and_read_their_replies() {
    let fake = Fake::start(|p| {
        exchange(p, &["RPUSH", "queue", "a"], &integer(1));
        exchange(p, &["RPUSH", "queue", "bc"], &integer(2));
        exchange(p, &["LPUSH", "queue", "z"], &integer(3));
        exchange(p, &["LRANGE", "queue", "0", "-1"], &array(&[bulk(b"z"), bulk(b"a"), bulk(b"bc")]));
        exchange(p, &["LPOP", "queue"], &bulk(b"z"));
        exchange(p, &["RPOP", "queue"], &bulk(b"bc"));
        exchange(p, &["LPOP", "empty"], &null_bulk());
        assert!(p.closed());
    });
    let mut conn = connect(&fake);
    assert_eq!(conn.rpush("queue", b"a").unwrap(), 1);
    assert_eq!(conn.rpush("queue", b"bc").unwrap(), 2);
    assert_eq!(conn.lpush("queue", &[b"z"]).unwrap(), 3);
    assert_eq!(conn.lrange("queue", 0, -1).unwrap(), vec![b"z".to_vec(), b"a".to_vec(), b"bc".to_vec()]);
    assert_eq!(conn.lpop("queue").unwrap(), Some(b"z".to_vec()));
    assert_eq!(conn.rpop("queue").unwrap(), Some(b"bc".to_vec()));
    assert_eq!(conn.lpop("empty").unwrap(), None);
    drop(conn);
    fake.finish();
}

#[test]
fn set_and_key_helpers_send_their_commands_and_read_their_replies() {
    let fake = Fake::start(|p| {
        exchange(p, &["SADD", "tags", "x"], &integer(1));
        exchange(p, &["SADD", "tags", "y"], &integer(1));
        exchange(p, &["SISMEMBER", "tags", "x"], &integer(1));
        exchange(p, &["SMEMBERS", "tags"], &array(&[bulk(b"x"), bulk(b"y")]));
        exchange(p, &["SREM", "tags", "x"], &integer(1));
        exchange(p, &["EXISTS", "tags"], &integer(1));
        exchange(p, &["EXISTS", "none"], &integer(0));
        exchange(p, &["PTTL", "none"], &integer(-2));
        exchange(p, &["PTTL", "tags"], &integer(-1));
        exchange(p, &["PTTL", "session"], &integer(1500));
        assert!(p.closed());
    });
    let mut conn = connect(&fake);
    assert!(conn.sadd("tags", b"x").unwrap());
    assert!(conn.sadd("tags", b"y").unwrap());
    assert!(conn.sismember("tags", b"x").unwrap());
    assert_eq!(conn.smembers("tags").unwrap(), vec![b"x".to_vec(), b"y".to_vec()]);
    assert_eq!(conn.srem("tags", &[b"x"]).unwrap(), 1);
    assert!(conn.exists("tags").unwrap());
    assert!(!conn.exists("none").unwrap());
    assert_eq!(conn.ttl("none").unwrap(), Ttl::Missing);
    assert_eq!(conn.ttl("tags").unwrap(), Ttl::Persistent);
    assert_eq!(conn.ttl("session").unwrap(), Ttl::Expires(Duration::from_millis(1500)));
    drop(conn);
    fake.finish();
}

#[test]
fn resp3_maps_and_sets_are_read_by_the_helpers() {
    let fake = Fake::start(|p| {
        exchange(p, &["HELLO", "3"], b"%1\r\n$5\r\nproto\r\n:3\r\n");
        exchange(p, &["HGETALL", "user"], b"%1\r\n$4\r\nname\r\n$3\r\nbob\r\n");
        exchange(p, &["SMEMBERS", "tags"], b"~1\r\n$1\r\nx\r\n");
        exchange(p, &["RPOP", "empty"], b"_\r\n");
        assert!(p.closed());
    });
    let mut conn = Connection::connect(&fake.config().resp3(), &options()).unwrap();
    assert_eq!(conn.hgetall("user").unwrap(), vec![(b"name".to_vec(), b"bob".to_vec())]);
    assert_eq!(conn.smembers("tags").unwrap(), vec![b"x".to_vec()]);
    assert_eq!(conn.rpop("empty").unwrap(), None);
    drop(conn);
    fake.finish();
}

#[test]
fn a_hash_reply_with_a_field_and_no_value_is_a_protocol_error() {
    let fake = Fake::start(|p| {
        exchange(p, &["HGETALL", "user"], &array(&[bulk(b"name")]));
        assert!(p.closed());
    });
    let mut conn = connect(&fake);
    let result = conn.hgetall("user");
    assert!(matches!(result, Err(Error::Protocol(_))), "{result:?}");
    assert!(!conn.is_usable());
    drop(conn);
    fake.finish();
}

#[test]
fn a_list_reply_with_a_null_element_is_a_protocol_error() {
    let fake = Fake::start(|p| {
        exchange(p, &["LRANGE", "queue", "0", "1"], &array(&[bulk(b"a"), null_bulk()]));
        assert!(p.closed());
    });
    let mut conn = connect(&fake);
    let result = conn.lrange("queue", 0, 1);
    assert!(matches!(result, Err(Error::Protocol(_))), "{result:?}");
    assert!(!conn.is_usable());
    drop(conn);
    fake.finish();
}

#[test]
fn a_large_reply_in_many_pieces_is_read_once() {
    // Parsing from the first byte again for each piece would take some
    // hundred million steps here.
    let elements: Vec<Vec<u8>> = (0..200_000).map(integer).collect();
    let bytes = array(&elements);
    let mut parser = Parser::new(Limits::default());
    let started = std::time::Instant::now();
    let mut read = None;
    for piece in bytes.chunks(1024) {
        parser.feed(piece);
        read = parser.next_value().unwrap();
    }
    assert!(started.elapsed() < Duration::from_secs(10), "{:?}", started.elapsed());
    let Some(Value::Array(Some(values))) = read else { panic!("{read:?}") };
    assert_eq!(values.len(), 200_000);
    assert_eq!(values[199_999], Value::Integer(199_999));
    assert!(!parser.has_pending());
}

// ---- the pool ----

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

/// Reads one command, or `None` when the client closed the connection.
/// `read_command` panics there, and a script of `Many` goes on after it, to
/// count the end.
fn try_read_command(p: &mut Peer) -> Option<Vec<Vec<u8>>> {
    let mut chunk = [0u8; 4096];
    loop {
        if let Some(value) = p.parser.next_value().expect("the client sent a bad command") {
            let Value::Array(Some(items)) = value else { panic!("a command is not an array") };
            return Some(items.into_iter().map(|item| match item {
                Value::BulkString(Some(bytes)) => bytes,
                other => panic!("a command argument is not a bulk string: {other:?}"),
            }).collect());
        }
        match p.stream.read(&mut chunk) {
            Ok(0) => return None,
            Ok(n) => p.parser.feed(&chunk[..n]),
            Err(_) => return None,
        }
    }
}

struct Many {
    port: u16,
    accepted: Arc<AtomicUsize>,
    ended: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    thread: JoinHandle<Vec<JoinHandle<()>>>,
}

impl Many {
    fn start(ended: &Arc<AtomicUsize>, script: impl Fn(usize, &mut Peer) + Send + Sync + 'static) -> Many {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (accepted, stop) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicBool::new(false)));
        let script = Arc::new(script);
        let (a, s) = (accepted.clone(), stop.clone());
        let thread = std::thread::spawn(move || {
            let mut scripts = Vec::new();
            loop {
                let (stream, _) = listener.accept().unwrap();
                if s.load(Ordering::SeqCst) {
                    return scripts;
                }
                let n = a.fetch_add(1, Ordering::SeqCst);
                let script = script.clone();
                scripts.push(std::thread::spawn(move || {
                    stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
                    let _ = stream.set_nodelay(true);
                    script(n, &mut Peer::new(stream));
                }));
            }
        });
        Many { port, accepted, ended: ended.clone(), stop, thread }
    }

    fn serving() -> Many {
        let ended = Arc::new(AtomicUsize::new(0));
        let count = ended.clone();
        Many::start(&ended, move |_, p| {
            loop {
                match try_read_command(p) {
                    Some(cmd) if !cmd.is_empty() => {
                        if cmd[0] == b"GET" {
                            p.send(&bulk(b"value"));
                        } else {
                            p.send(&simple("OK"));
                        }
                    }
                    _ => break,
                }
            }
            count.fetch_add(1, Ordering::SeqCst);
        })
    }

    fn config(&self) -> Config {
        Config::new("127.0.0.1", self.port)
    }

    fn accepted(&self) -> usize {
        self.accepted.load(Ordering::SeqCst)
    }

    fn wait_ended(&self, n: usize) {
        let until = Instant::now() + Duration::from_secs(5);
        while self.ended.load(Ordering::SeqCst) < n {
            assert!(Instant::now() < until, "the server saw {} ends, wanted {n}", self.ended.load(Ordering::SeqCst));
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn finish(self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(("127.0.0.1", self.port));
        for script in self.thread.join().unwrap() {
            let _ = script.join();
        }
    }
}

fn pool_of(many: &Many, max_size: usize) -> Pool {
    Pool::new(&many.config(), &options(), &PoolOptions { max_size, checkout_timeout: Duration::from_secs(5), max_lifetime: None, max_idle_age: None }).unwrap()
}

fn one_get(db: &mut Connection) {
    assert_eq!(db.get("k").unwrap(), Some(b"value".to_vec()));
}

#[test]
fn a_returned_connection_is_used_again_with_one_connection() {
    let many = Many::serving();
    let pool = pool_of(&many, 4);
    assert_eq!(pool.stats().open, 0);
    for _ in 0..3 {
        let mut db = pool.get().unwrap();
        one_get(&mut db);
    }
    let start = Instant::now();
    while many.accepted() < 1 {
        assert!(start.elapsed() < Duration::from_secs(5), "the fake server never accepted a connection");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(many.accepted(), 1);
    let stats = pool.stats();
    assert_eq!((stats.open, stats.idle, stats.max_size, stats.closed), (1, 1, 4, false));
    let (mut a, mut b) = (pool.get().unwrap(), pool.get().unwrap());
    one_get(&mut a);
    one_get(&mut b);
    assert_eq!((many.accepted(), pool.stats().open, pool.stats().idle), (2, 2, 0));
    drop((a, b));
    assert_eq!(pool.stats().idle, 2);
    pool.close();
    many.finish();
}

#[test]
fn get_waits_at_most_the_checkout_timeout_and_says_so() {
    let many = Many::serving();
    let pool = Pool::new(&many.config(), &options(), &PoolOptions { max_size: 1, checkout_timeout: Duration::from_millis(250), ..PoolOptions::default() }).unwrap();
    let held = pool.get().unwrap();
    let start = Instant::now();
    let error = pool.get().unwrap_err();
    let took = start.elapsed();
    match &error {
        PoolError::Timeout { waited, max_size } => {
            assert_eq!(*max_size, 1);
            assert!(*waited >= Duration::from_millis(200), "waited {waited:?}");
        }
        other => panic!("wanted a timeout, got {other:?}"),
    }
    assert!(took >= Duration::from_millis(200) && took < Duration::from_secs(3), "took {took:?}");
    let text = error.to_string();
    assert!(text.contains("all 1 are in use") && text.contains("max_size"), "{text}");
    assert_eq!((pool.stats().open, many.accepted()), (1, 1));
    drop(held);
    one_get(&mut pool.get().unwrap());
    assert_eq!(many.accepted(), 1);
    pool.close();
    many.finish();
}

#[test]
fn a_waiting_get_is_woken_when_a_connection_comes_back() {
    let many = Many::serving();
    let pool = pool_of(&many, 1);
    let held = pool.get().unwrap();
    let start = Instant::now();
    let giver = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        drop(held);
    });
    let mut db = pool.get().expect("the connection came back in time");
    let took = start.elapsed();
    assert!(took >= Duration::from_millis(100) && took < Duration::from_secs(3), "took {took:?}");
    one_get(&mut db);
    giver.join().unwrap();
    drop(db);
    assert_eq!(many.accepted(), 1);
    pool.close();
    many.finish();
}

#[test]
fn many_threads_share_a_small_pool_and_never_exceed_it() {
    let many = Many::serving();
    let pool = pool_of(&many, 3);
    let in_use = Arc::new(AtomicUsize::new(0));
    let most = Arc::new(AtomicUsize::new(0));
    let threads: Vec<_> = (0..8)
        .map(|_| {
            let (pool, in_use, most) = (pool.clone(), in_use.clone(), most.clone());
            std::thread::spawn(move || {
                for _ in 0..15 {
                    let mut db = pool.get().unwrap();
                    let now = in_use.fetch_add(1, Ordering::SeqCst) + 1;
                    most.fetch_max(now, Ordering::SeqCst);
                    one_get(&mut db);
                    std::thread::sleep(Duration::from_millis(1));
                    in_use.fetch_sub(1, Ordering::SeqCst);
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    assert!(most.load(Ordering::SeqCst) <= 3, "{} in use at once", most.load(Ordering::SeqCst));
    assert!(many.accepted() <= 3, "{} sessions were opened", many.accepted());
    let stats = pool.stats();
    assert_eq!((stats.open, stats.idle), (many.accepted(), many.accepted()), "everything is back");
    pool.close();
    many.wait_ended(many.accepted());
    many.finish();
}


#[test]
fn a_connection_that_failed_is_closed_and_never_handed_out_again() {
    let ended = Arc::new(AtomicUsize::new(0));
    let count = ended.clone();
    let many = Many::start(&ended, move |n, p| {
        if n == 0 {
            let _ = try_read_command(p);
            p.stream.cut();
        } else {
            loop {
                match try_read_command(p) {
                    Some(cmd) if !cmd.is_empty() => p.send(&bulk(b"value")),
                    _ => break,
                }
            }
            count.fetch_add(1, Ordering::SeqCst);
        }
    });
    let pool = Pool::new(&many.config(), &options(), &PoolOptions { max_size: 1, ..PoolOptions::default() }).unwrap();
    let mut db = pool.get().unwrap();
    let err = db.get("k").unwrap_err();
    assert!(!err.leaves_connection_usable(), "{err:?}");
    assert!(!db.is_usable());
    drop(db);
    assert_eq!((pool.stats().open, pool.stats().idle), (0, 0));
    let mut db = pool.get().unwrap();
    one_get(&mut db);
    assert_eq!(many.accepted(), 2);
    drop(db);
    pool.close();
    many.wait_ended(1);
    many.finish();
}


#[test]
fn a_connection_that_changed_database_is_not_reused() {
    let many = Many::serving();
    let pool = pool_of(&many, 1);
    {
        let mut db = pool.get().unwrap();
        db.command(&[b"SELECT", b"2"]).unwrap();
        assert!(!db.is_reusable());
    }
    assert_eq!((pool.stats().open, pool.stats().idle), (0, 0));
    let mut db = pool.get().unwrap();
    one_get(&mut db);
    assert_eq!(many.accepted(), 2);
    drop(db);
    pool.close();
    many.finish();
}

#[test]
fn a_connection_that_started_a_transaction_is_not_reused() {
    let many = Many::serving();
    let pool = pool_of(&many, 1);
    {
        let mut db = pool.get().unwrap();
        db.command(&[b"MULTI"]).unwrap();
        assert!(!db.is_reusable());
    }
    assert_eq!((pool.stats().open, pool.stats().idle), (0, 0));
    let mut db = pool.get().unwrap();
    one_get(&mut db);
    assert_eq!(many.accepted(), 2);
    drop(db);
    pool.close();
    many.finish();
}

#[test]
fn a_connection_that_watched_keys_is_not_reused() {
    let many = Many::serving();
    let pool = pool_of(&many, 1);
    {
        let mut db = pool.get().unwrap();
        db.command(&[b"WATCH", b"k"]).unwrap();
        assert!(!db.is_reusable());
    }
    assert_eq!((pool.stats().open, pool.stats().idle), (0, 0));
    let mut db = pool.get().unwrap();
    one_get(&mut db);
    assert_eq!(many.accepted(), 2);
    drop(db);
    pool.close();
    many.finish();
}

#[test]
fn a_connection_that_authenticated_as_someone_else_is_not_reused() {
    let many = Many::serving();
    let pool = pool_of(&many, 1);
    {
        let mut db = pool.get().unwrap();
        db.command(&[b"AUTH", b"other"]).unwrap();
        assert!(!db.is_reusable());
    }
    assert_eq!((pool.stats().open, pool.stats().idle), (0, 0));
    let mut db = pool.get().unwrap();
    one_get(&mut db);
    assert_eq!(many.accepted(), 2);
    drop(db);
    pool.close();
    many.finish();
}

#[test]
fn a_connection_that_subscribed_is_not_reused() {
    let ended = Arc::new(AtomicUsize::new(0));
    let count = ended.clone();
    let many = Many::start(&ended, move |n, p| {
        loop {
            let cmd = match try_read_command(p) {
                Some(cmd) if !cmd.is_empty() => cmd,
                _ => break,
            };
            let cmd0 = &cmd[0];
            let is_sub = cmd0.len() == b"SUBSCRIBE".len() && cmd0.iter().zip(b"SUBSCRIBE".iter()).all(|(a,b)| a.to_ascii_uppercase() == *b);
            let is_get = cmd0.len() == b"GET".len() && cmd0.iter().zip(b"GET".iter()).all(|(a,b)| a.to_ascii_uppercase() == *b);
            if is_sub {
                p.send(&array(&[bulk(b"subscribe"), bulk(&cmd[1]), integer(1)]));
                std::thread::sleep(Duration::from_millis(200));
                break;
            } else if is_get {
                p.send(&bulk(b"value"));
            } else {
                p.send(&simple("OK"));
            }
        }
        count.fetch_add(1, Ordering::SeqCst);
    });
    let pool = Pool::new(&many.config(), &options(), &PoolOptions { max_size: 1, ..PoolOptions::default() }).unwrap();
    {
        let mut db = pool.get().unwrap();
        db.command(&[b"SUBSCRIBE", b"c"]).unwrap();
        assert!(!db.is_reusable());
    }
    assert_eq!((pool.stats().open, pool.stats().idle), (0, 0));
    let mut db = pool.get().unwrap();
    one_get(&mut db);
    assert_eq!(many.accepted(), 2);
    drop(db);
    pool.close();
    many.wait_ended(2);
    many.finish();
}

#[test]
fn a_connection_that_turned_replies_off_is_not_reused() {
    let many = Many::serving();
    let pool = pool_of(&many, 1);
    {
        let mut db = pool.get().unwrap();
        db.command(&[b"CLIENT", b"REPLY", b"ON"]).unwrap();
        assert!(db.is_usable());
        assert!(!db.is_reusable());
    }
    assert_eq!((pool.stats().open, pool.stats().idle), (0, 0));
    let mut db = pool.get().unwrap();
    one_get(&mut db);
    assert_eq!(many.accepted(), 2);
    drop(db);
    pool.close();
    many.finish();
}

#[test]
fn a_connection_that_signed_in_with_hello_is_not_reused() {
    let many = Many::serving();
    let pool = pool_of(&many, 1);
    {
        let mut db = pool.get().unwrap();
        db.command(&[b"HELLO", b"3", b"AUTH", b"other", b"pw"]).unwrap();
        assert!(db.is_usable());
        assert!(!db.is_reusable());
    }
    assert_eq!((pool.stats().open, pool.stats().idle), (0, 0));
    let mut db = pool.get().unwrap();
    one_get(&mut db);
    assert_eq!(many.accepted(), 2);
    drop(db);
    pool.close();
    many.finish();
}

#[test]
fn a_connection_that_was_reset_is_not_reused() {
    let many = Many::serving();
    let pool = pool_of(&many, 1);
    {
        let mut db = pool.get().unwrap();
        db.command(&[b"RESET"]).unwrap();
        assert!(db.is_usable());
        assert!(!db.is_reusable());
    }
    assert_eq!((pool.stats().open, pool.stats().idle), (0, 0));
    let mut db = pool.get().unwrap();
    one_get(&mut db);
    assert_eq!(many.accepted(), 2);
    drop(db);
    pool.close();
    many.finish();
}


#[test]
fn a_connection_that_turned_monitor_on_is_not_reused() {
    let many = Many::serving();
    let pool = pool_of(&many, 1);
    {
        let mut db = pool.get().unwrap();
        db.command(&[b"MONITOR"]).unwrap();
        assert!(db.is_usable());
        assert!(!db.is_reusable());
    }
    assert_eq!((pool.stats().open, pool.stats().idle), (0, 0));
    let mut db = pool.get().unwrap();
    one_get(&mut db);
    assert_eq!(many.accepted(), 2);
    drop(db);
    pool.close();
    many.finish();
}

#[test]
fn a_connection_with_a_half_read_answer_is_closed_and_never_handed_out_again() {
    let ended = Arc::new(AtomicUsize::new(0));
    let count = ended.clone();
    let many = Many::start(&ended, move |n, p| {
        if n == 0 {
            let _ = try_read_command(p);
            // A complete reply followed by a second reply that is only partly
            // sent: the parser keeps the leftover bytes, so the connection has
            // a half-read answer and must not be handed to the next caller.
            let mut bytes = bulk(b"value");
            bytes.extend_from_slice(b"$5\r\nhe");
            p.send(&bytes);
            // Keep the connection open so the client reads the bytes we sent.
            std::thread::sleep(Duration::from_secs(2));
        } else {
            loop {
                match try_read_command(p) {
                    Some(cmd) if !cmd.is_empty() => p.send(&bulk(b"value")),
                    _ => break,
                }
            }
            count.fetch_add(1, Ordering::SeqCst);
        }
    });
    let pool = Pool::new(&many.config(), &options(), &PoolOptions { max_size: 1, ..PoolOptions::default() }).unwrap();
    let mut db = pool.get().unwrap();
    one_get(&mut db);
    assert!(db.is_usable());
    assert!(db.has_pending());
    drop(db);
    assert_eq!((pool.stats().open, pool.stats().idle), (0, 0));
    let mut db = pool.get().unwrap();
    one_get(&mut db);
    assert_eq!(many.accepted(), 2);
    drop(db);
    pool.close();
    many.wait_ended(1);
    many.finish();
}

/// Runs `with` on a connection from a pool of one, gives it back, and says
/// whether the pool kept it.
fn kept_after(pool: &Pool, with: impl FnOnce(&mut Connection)) -> bool {
    let mut db = pool.get().unwrap();
    with(&mut db);
    assert!(db.is_usable());
    drop(db);
    let stats = pool.stats();
    assert_eq!(stats.open, stats.idle);
    stats.idle == 1
}

#[test]
fn every_command_that_changes_the_session_closes_its_connection() {
    let many = Many::serving();
    let pool = pool_of(&many, 1);
    let commands: &[&[&[u8]]] = &[
        &[b"QUIT"],
        &[b"DISCARD"],
        &[b"READONLY"],
        &[b"ASKING"],
        &[b"PSUBSCRIBE", b"news.*"],
        &[b"SSUBSCRIBE", b"news"],
        &[b"UNSUBSCRIBE"],
        &[b"PUNSUBSCRIBE"],
        &[b"SUNSUBSCRIBE"],
        &[b"CLIENT", b"TRACKING", b"ON"],
        &[b"CLIENT", b"NO-EVICT", b"ON"],
        &[b"CLIENT", b"NO-TOUCH", b"ON"],
        &[b"CLIENT", b"SETNAME", b"reports"],
        &[b"client", b"Tracking", b"on"],
    ];
    for args in commands {
        let name = args.iter().map(|a| String::from_utf8_lossy(a)).collect::<Vec<_>>().join(" ");
        assert!(!kept_after(&pool, |db| { db.command(args).unwrap(); }), "{name} left its connection in the pool");
        assert!(!kept_after(&pool, |db| { db.pipe(&[&[b"GET", b"k"], args]).unwrap(); }), "{name} in a pipeline left its connection in the pool");
    }
    pool.close();
    many.finish();
}

#[test]
fn a_command_that_leaves_the_session_alone_keeps_its_connection() {
    let many = Many::serving();
    let pool = pool_of(&many, 1);
    let commands: &[&[&[u8]]] = &[
        &[b"PING"],
        &[b"SET", b"select", b"quit"],
        &[b"CLIENT"],
        &[b"CLIENT", b"ID"],
        &[b"CLIENT", b"GETNAME"],
        &[b"CLIENT", b"TRACKINGINFO"],
    ];
    for args in commands {
        assert!(kept_after(&pool, |db| { db.command(args).unwrap(); }), "{args:?}");
    }
    assert!(kept_after(&pool, one_get));
    assert_eq!(many.accepted(), 1);
    pool.close();
    many.finish();
}

fn aging_pool(many: &Many, max_lifetime: Option<Duration>, max_idle_age: Option<Duration>) -> Pool {
    Pool::new(&many.config(), &options(), &PoolOptions { max_size: 1, checkout_timeout: Duration::from_secs(5), max_lifetime, max_idle_age }).unwrap()
}

#[test]
fn an_idle_connection_that_is_idle_too_long_is_closed_and_replaced() {
    let many = Many::serving();
    let pool = aging_pool(&many, None, Some(Duration::from_millis(100)));
    assert!(kept_after(&pool, one_get));
    std::thread::sleep(Duration::from_millis(150));
    let mut db = pool.get().unwrap();
    one_get(&mut db);
    assert_eq!((many.accepted(), pool.stats().open), (2, 1));
    many.wait_ended(1);
    drop(db);
    pool.close();
    many.finish();
}

#[test]
fn on_idle_closes_by_age_and_by_idle_time_at_the_limit() {
    let options = PoolOptions { max_lifetime: Some(Duration::from_secs(100)), max_idle_age: Some(Duration::from_secs(10)), ..PoolOptions::default() };
    let born = Instant::now();
    let at = |ms: u64| born + Duration::from_millis(ms);
    assert_eq!(reuse::on_idle(&options, born, at(5_000), at(14_999)), None);
    assert_eq!(reuse::on_idle(&options, born, at(5_000), at(15_000)), Some(Why::TooLongIdle));
    assert_eq!(reuse::on_idle(&options, born, at(99_000), at(99_999)), None);
    assert_eq!(reuse::on_idle(&options, born, at(99_000), at(100_000)), Some(Why::TooOld));
    let no_limits = PoolOptions { max_lifetime: None, max_idle_age: None, ..options };
    assert_eq!(reuse::on_idle(&no_limits, born, born, at(100_000_000)), None);
}

#[test]
fn a_connection_past_its_lifetime_is_closed_when_it_is_returned() {
    let many = Many::serving();
    let pool = aging_pool(&many, Some(Duration::from_millis(100)), None);
    assert!(!kept_after(&pool, |db| {
        one_get(db);
        std::thread::sleep(Duration::from_millis(150));
    }));
    many.wait_ended(1);
    pool.close();
    many.finish();
}

#[test]
fn close_wakes_a_waiting_get_and_closes_what_comes_back() {
    let many = Many::serving();
    let pool = pool_of(&many, 1);
    let mut held = pool.get().unwrap();
    let other = pool.clone();
    let waiter = std::thread::spawn(move || {
        let start = Instant::now();
        (other.get().map(drop), start.elapsed())
    });
    std::thread::sleep(Duration::from_millis(200));
    pool.close();
    let (got, took) = waiter.join().unwrap();
    assert_eq!(got, Err(PoolError::Closed));
    assert!(took < Duration::from_secs(3), "took {took:?}");
    assert_eq!(pool.get().map(drop), Err(PoolError::Closed));
    one_get(&mut held);
    drop(held);
    many.wait_ended(1);
    let stats = pool.stats();
    assert_eq!((stats.open, stats.idle, stats.closed), (0, 0, true));
    many.finish();
}

#[test]
fn a_failed_sign_in_gives_its_place_back() {
    let many = Many::start(&Arc::new(AtomicUsize::new(0)), |n, p| {
        while let Some(command) = try_read_command(p) {
            p.send(&match command[0].as_slice() {
                b"AUTH" if n < 2 => err("WRONGPASS invalid username-password pair"),
                b"GET" => bulk(b"value"),
                _ => simple("OK"),
            });
        }
    });
    let pool = Pool::new(&many.config().password("pencil"), &options(), &PoolOptions { max_size: 1, checkout_timeout: Duration::from_secs(5), ..PoolOptions::default() }).unwrap();
    for _ in 0..2 {
        assert!(matches!(pool.get(), Err(PoolError::Connect(_))));
        assert_eq!(pool.stats().open, 0);
    }
    one_get(&mut pool.get().unwrap());
    pool.close();
    many.finish();
}

#[test]
fn a_sign_in_that_is_never_answered_ends_with_the_checkout_time() {
    let many = Many::start(&Arc::new(AtomicUsize::new(0)), |_, p| while try_read_command(p).is_some() {});
    let pool = Pool::new(&many.config().password("pencil"), &options(), &PoolOptions { max_size: 1, checkout_timeout: Duration::from_millis(300), ..PoolOptions::default() }).unwrap();
    let start = Instant::now();
    let got = pool.get().map(drop);
    let took = start.elapsed();
    assert!(matches!(got, Err(PoolError::Timeout { .. })), "{got:?}");
    assert!(took < Duration::from_secs(3), "took {took:?}");
    assert_eq!(pool.stats().open, 0);
    pool.close();
    many.finish();
}

#[test]
fn pool_options_that_cannot_work_are_refused() {
    let good = PoolOptions::default();
    let zero = Duration::ZERO;
    for bad in [
        PoolOptions { max_size: 0, ..good },
        PoolOptions { checkout_timeout: zero, ..good },
        PoolOptions { checkout_timeout: Duration::MAX, ..good },
        PoolOptions { max_lifetime: Some(zero), ..good },
        PoolOptions { max_idle_age: Some(zero), ..good },
    ] {
        assert!(matches!(Pool::new(&Config::new("127.0.0.1", 1), &options(), &bad), Err(Error::BadRequest(_))), "{bad:?}");
    }
    assert!(Pool::new(&Config::new("127.0.0.1", 1), &options(), &PoolOptions { max_lifetime: None, max_idle_age: None, ..good }).is_ok());
}
