//! Tests for `pool`: reuse, the limits, the idle time, the one retry, and
//! the sharing of one pool by several threads.

use crate::pool::{normalize_host, Clock, Limits, Pool};
use crate::request::Request;
use crate::{Error, Options, CONTINUE_WAIT};
use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

fn options() -> Options {
    Options { timeout: Duration::from_secs(5), ..Options::default() }
}

fn get(url: &str) -> Request {
    Request::new("GET", url).unwrap()
}

fn post(url: &str) -> Request {
    Request::new("POST", url).unwrap().body(b"data")
}

fn bind() -> (TcpListener, SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    (listener, address)
}

/// A clock a test can advance by hand: the pool sees the time move only
/// when the test says so.
#[derive(Clone)]
struct Manual {
    inner: Arc<ManualInner>,
}

struct ManualInner {
    base: Instant,
    elapsed: Mutex<Duration>,
}

impl Manual {
    fn new() -> Manual {
        Manual { inner: Arc::new(ManualInner { base: Instant::now(), elapsed: Mutex::new(Duration::ZERO) }) }
    }

    fn advance(&self, by: Duration) {
        *self.inner.elapsed.lock().unwrap() += by;
    }
}

impl Clock for Manual {
    fn now(&self) -> Instant {
        self.inner.base + *self.inner.elapsed.lock().unwrap()
    }
}

/// A clock that parks on a chosen call: `now` waits until the test
/// releases it, so a thread inside `put` can be held there while the test
/// checks whether the idle lock is held during the clock call.
#[derive(Clone)]
struct Parking {
    inner: Arc<ParkingInner>,
}

struct ParkingInner {
    base: Instant,
    state: Mutex<ParkingState>,
    changed: Condvar,
}

struct ParkingState {
    calls: usize,
    park_at: usize,
    parked: bool,
    release: bool,
}

impl Parking {
    fn new() -> Parking {
        Parking { inner: Arc::new(ParkingInner {
            base: Instant::now(),
            state: Mutex::new(ParkingState { calls: 0, park_at: 0, parked: false, release: false }),
            changed: Condvar::new(),
        }) }
    }

    /// Park on the `call`-th call of `now` (0 parks on none).
    fn park_on(&self, call: usize) {
        self.inner.state.lock().unwrap().park_at = call;
    }

    /// Wait until the parked call has started, or panic after `limit`.
    fn wait_parked(&self, limit: Duration) {
        let deadline = Instant::now() + limit;
        let mut state = self.inner.state.lock().unwrap();
        while !state.parked {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                panic!("the clock was never parked");
            }
            let (guard, _) = self.inner.changed.wait_timeout(state, left).unwrap();
            state = guard;
        }
    }

    /// Let the parked call finish.
    fn release(&self) {
        let mut state = self.inner.state.lock().unwrap();
        state.release = true;
        self.inner.changed.notify_all();
    }
}

impl Clock for Parking {
    fn now(&self) -> Instant {
        let mut state = self.inner.state.lock().unwrap();
        state.calls += 1;
        if state.calls == state.park_at {
            state.parked = true;
            self.inner.changed.notify_all();
            while !state.release {
                state = self.inner.changed.wait(state).unwrap();
            }
        }
        self.inner.base
    }
}

/// Reads one request from `stream`: the head and its body. Returns `None`
/// when the client closed or the read timed out.
fn read_request(stream: &mut TcpStream) -> Option<Vec<u8>> {
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        match stream.read_exact(&mut byte) {
            Ok(()) => head.push(byte[0]),
            Err(_) => return None,
        }
        if head.len() > 16 * 1024 {
            return None;
        }
    }
    let text = String::from_utf8_lossy(&head).to_lowercase();
    let length = text.split("content-length: ").nth(1)
        .map_or(0, |t| t.split("\r\n").next().unwrap().trim().parse().unwrap_or(0));
    let mut body = vec![0u8; length];
    if length > 0 && stream.read_exact(&mut body).is_err() {
        return None;
    }
    head.extend_from_slice(&body);
    Some(head)
}

/// Whether the response says the connection will close.
fn says_close(response: &[u8]) -> bool {
    String::from_utf8_lossy(response).to_lowercase().contains("connection: close")
}

/// A scripted server: accepts connections and, on each, reads requests and
/// writes the queued responses in order. A response that says `Connection:
/// close` ends the connection; so does a read that times out (the client
/// has moved to another connection) or that ends. When the queue is empty
/// the server stops and gives back how many connections it accepted and
/// the request heads it read.
fn scripted(responses: Vec<Vec<u8>>) -> (SocketAddr, JoinHandle<(usize, Vec<String>)>) {
    let (listener, address) = bind();
    let handle = std::thread::spawn(move || {
        let mut queue: VecDeque<Vec<u8>> = responses.into();
        let mut connections = 0;
        let mut seen = Vec::new();
        while !queue.is_empty() {
            let (mut stream, _) = listener.accept().unwrap();
            connections += 1;
            stream.set_nodelay(true).unwrap();
            stream.set_read_timeout(Some(options().timeout)).unwrap();
            while let Some(response) = queue.pop_front() {
                let Some(request) = read_request(&mut stream) else {
                    queue.push_front(response);
                    break;
                };
                seen.push(String::from_utf8_lossy(&request).to_string());
                if stream.write_all(&response).is_err() {
                    queue.push_front(response);
                    break;
                }
                if says_close(&response) {
                    break;
                }
            }
        }
        (connections, seen)
    });
    (address, handle)
}

#[test]
fn a_connection_is_reused_for_a_second_request() {
    let (address, server) = scripted(vec![
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo".to_vec(),
    ]);
    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 1, "the connection is idle in the pool");
    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    let (connections, seen) = server.join().unwrap();
    assert_eq!(connections, 1, "both requests came on one connection");
    assert_eq!(seen.len(), 2);
}

#[test]
fn a_response_that_says_close_is_not_pooled() {
    let (address, server) = scripted(vec![
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nhi".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo".to_vec(),
    ]);
    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 0, "a connection that says close is not pooled");
    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    let (connections, _) = server.join().unwrap();
    assert_eq!(connections, 2, "the second request needed a fresh connection");
}

#[test]
fn a_body_that_ends_with_the_connection_is_not_pooled() {
    // No Content-Length and no chunked coding: the body ends when the
    // server closes, so the connection is done.
    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        // Connection 1: read request 1, write a response with no length,
        // then close: the body ends at the close.
        let (mut stream1, _) = listener.accept().unwrap();
        stream1.set_nodelay(true).unwrap();
        let _ = read_request(&mut stream1).unwrap();
        stream1.write_all(b"HTTP/1.1 200 OK\r\n\r\nhi").unwrap();
        drop(stream1);
        // Connection 2: the next request needs a fresh one.
        let (mut stream2, _) = listener.accept().unwrap();
        stream2.set_nodelay(true).unwrap();
        let _ = read_request(&mut stream2).unwrap();
        stream2.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo").unwrap();
        2
    });
    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 0, "a body that ends at the close is not pooled");
    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    assert_eq!(server.join().unwrap(), 2, "the second request needed a fresh connection");
}

#[test]
fn an_idle_connection_older_than_the_limit_is_dropped() {
    let clock = Manual::new();
    let limits = Limits { per_host: 2, total: 8, idle: Duration::from_secs(10) };
    let pool = Pool::with_clock(clock.clone(), limits);

    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        let (mut stream1, _) = listener.accept().unwrap();
        stream1.set_nodelay(true).unwrap();
        stream1.set_read_timeout(Some(Duration::from_millis(500))).unwrap();
        let _ = read_request(&mut stream1).unwrap();
        stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi").unwrap();
        // Wait for a second request on this connection: if the pool dropped
        // it, the client opens a new one instead.
        if read_request(&mut stream1).is_some() {
            stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo").unwrap();
            "reused"
        } else {
            let (mut stream2, _) = listener.accept().unwrap();
            stream2.set_nodelay(true).unwrap();
            let _ = read_request(&mut stream2).unwrap();
            stream2.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo").unwrap();
            "fresh"
        }
    });

    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 1, "the connection is idle in the pool");

    // Advance the clock past the idle limit: the pool must drop it.
    clock.advance(Duration::from_secs(11));

    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    assert_eq!(server.join().unwrap(), "fresh", "the idle connection was dropped");
}

#[test]
fn an_idle_connection_within_the_limit_is_reused() {
    let clock = Manual::new();
    let limits = Limits { per_host: 2, total: 8, idle: Duration::from_secs(10) };
    let pool = Pool::with_clock(clock.clone(), limits);

    let (address, server) = scripted(vec![
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo".to_vec(),
    ]);

    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");

    // Advance the clock but stay within the idle limit.
    clock.advance(Duration::from_secs(5));

    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    let (connections, _) = server.join().unwrap();
    assert_eq!(connections, 1, "the connection was within the idle limit");
}

#[test]
fn a_reused_connection_that_fails_before_any_byte_is_retried_once() {
    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        // Connection 1: read request 1, write a keep-alive response, and
        // keep the connection open, silent. The peek before the second
        // request sees a clean socket, so the client takes the connection;
        // the server then closes it without answering, which is the failure
        // the retry is for.
        let (mut stream1, _) = listener.accept().unwrap();
        stream1.set_nodelay(true).unwrap();
        stream1.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let _ = read_request(&mut stream1).unwrap();
        stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi").unwrap();
        // Request 2 arrives on this same connection: close it without
        // answering, so the client fails before any byte of the answer.
        let _ = read_request(&mut stream1).unwrap();
        drop(stream1);
        // Connection 2: the retry. Read request 2 and answer it.
        let (mut stream2, _) = listener.accept().unwrap();
        stream2.set_nodelay(true).unwrap();
        let request2 = read_request(&mut stream2).unwrap();
        stream2.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo").unwrap();
        String::from_utf8_lossy(&request2).to_string()
    });

    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 1, "the connection is idle in the pool");

    // The second request takes the pooled connection. The server closes it
    // without answering, so the client fails before any byte and retries
    // once on a fresh connection: the GET is idempotent.
    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    let request2 = server.join().unwrap();
    assert!(request2.starts_with("GET / HTTP/1.1"), "{request2}");
}

#[test]
fn a_non_idempotent_request_is_not_retried() {
    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        let (mut stream1, _) = listener.accept().unwrap();
        stream1.set_nodelay(true).unwrap();
        stream1.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let _ = read_request(&mut stream1).unwrap();
        stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi").unwrap();
        // The POST arrives on this same connection: close it without
        // answering, so the client fails before any byte of the answer.
        let _ = read_request(&mut stream1).unwrap();
        drop(stream1);
        // A second connection would mean the client wrongly retried: a
        // POST is not idempotent.
        std::thread::sleep(Duration::from_millis(500));
        listener.set_nonblocking(true).unwrap();
        listener.accept().is_err()
    });

    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&post(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 1, "the connection is idle in the pool");

    // The second POST takes the pooled connection. The server closes it
    // without answering, so the client fails before any byte. A POST is
    // not idempotent, so there is no retry: the error is returned.
    let result = pool.send(&post(&url), &options());
    assert!(result.is_err(), "the POST should fail, not retry: {result:?}");
    assert!(server.join().unwrap(), "no second connection should have arrived");
}

#[test]
fn a_failure_after_some_answer_bytes_is_not_retried() {
    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.set_nodelay(true).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        // Request 1: a complete keep-alive answer.
        let _ = read_request(&mut stream).unwrap();
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi").unwrap();
        // Request 2 on the same connection: only part of the answer, then
        // the connection dies.
        let _ = read_request(&mut stream).unwrap();
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Le").unwrap();
    });

    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 1, "the connection is idle in the pool");

    // The client reuses the connection, reads part of the answer, and the
    // connection dies. Some bytes were read, so there is no retry: the
    // error is returned.
    let result = pool.send(&get(&url), &options());
    assert!(matches!(result, Err(Error::Malformed(_))), "expected a malformed answer, got {result:?}");
    server.join().unwrap();
}

#[test]
fn a_fresh_connection_that_fails_before_any_byte_is_not_retried() {
    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        // Accept the connection and close it at once, without answering.
        let (stream, _) = listener.accept().unwrap();
        drop(stream);
    });

    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    // The pool is empty: a fresh connection is made. The server closes it
    // before any answer byte. The connection was not reused, so there is
    // no retry: the error is returned.
    let result = pool.send(&get(&url), &options());
    assert!(result.is_err(), "the fresh connection should fail: {result:?}");
    server.join().unwrap();
}

#[test]
fn the_retry_happens_at_most_once() {
    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        // Connection 1: read request 1, write a keep-alive answer, and
        // keep it open, silent. Request 2 arrives on it: close without
        // answering, so the client fails before any byte and retries.
        let (mut stream1, _) = listener.accept().unwrap();
        stream1.set_nodelay(true).unwrap();
        stream1.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let _ = read_request(&mut stream1).unwrap();
        stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi").unwrap();
        let _ = read_request(&mut stream1).unwrap();
        drop(stream1);
        // Connection 2: the one retry. Read request 2 and close without
        // answering, so the retry fails before any byte too.
        let (mut stream2, _) = listener.accept().unwrap();
        stream2.set_nodelay(true).unwrap();
        stream2.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let _ = read_request(&mut stream2).unwrap();
        drop(stream2);
        // A third connection would mean the client retried again, which
        // is not allowed.
        std::thread::sleep(Duration::from_millis(500));
        listener.set_nonblocking(true).unwrap();
        listener.accept().is_err()
    });

    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 1, "the connection is idle in the pool");

    // The reused connection fails before any byte; the client retries once
    // on a fresh connection. That one also fails before any byte, and the
    // client must NOT retry again: the error is returned.
    let result = pool.send(&get(&url), &options());
    assert!(result.is_err(), "the retry should fail too: {result:?}");
    assert!(server.join().unwrap(), "no third connection should have arrived");
}

#[test]
fn a_zero_per_host_limit_prevents_pooling() {
    let limits = Limits { per_host: 0, total: 8, idle: Duration::from_secs(60) };
    let pool = Pool::new(limits);

    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        let mut connections = 0;
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            connections += 1;
            stream.set_nodelay(true).unwrap();
            let _ = read_request(&mut stream).unwrap();
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi").unwrap();
        }
        connections
    });

    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 0, "nothing is pooled with per_host 0");
    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"hi");
    assert_eq!(server.join().unwrap(), 2, "two separate connections");
}

#[test]
fn a_zero_total_limit_prevents_pooling() {
    let limits = Limits { per_host: 2, total: 0, idle: Duration::from_secs(60) };
    let pool = Pool::new(limits);

    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        let mut connections = 0;
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            connections += 1;
            stream.set_nodelay(true).unwrap();
            let _ = read_request(&mut stream).unwrap();
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi").unwrap();
        }
        connections
    });

    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 0, "nothing is pooled with total 0");
    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"hi");
    assert_eq!(server.join().unwrap(), 2, "two separate connections");
}

#[test]
fn the_total_limit_drops_the_longest_idle_and_keeps_the_new_one() {
    // Two listeners on different ports are two hosts as far as the pool
    // is concerned. With `total: 1`, only one idle connection is kept in
    // all: when a second one is returned, the one that has been idle
    // longest is dropped and the new one is kept.
    let clock = Manual::new();
    let limits = Limits { per_host: 2, total: 1, idle: Duration::from_secs(60) };
    let pool = Pool::with_clock(clock.clone(), limits);

    let (listener_a, address_a) = bind();
    let server_a = std::thread::spawn(move || {
        // A's connection is pooled first. When B's connection arrives and
        // the pool is full, A is the longest-idle and is dropped: the next
        // request to A needs a fresh connection.
        let (mut stream, _) = listener_a.accept().unwrap();
        stream.set_nodelay(true).unwrap();
        stream.set_read_timeout(Some(Duration::from_millis(500))).unwrap();
        let _ = read_request(&mut stream).unwrap();
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nA1").unwrap();
        if read_request(&mut stream).is_some() {
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nA2").unwrap();
            "reused"
        } else {
            let (mut stream2, _) = listener_a.accept().unwrap();
            stream2.set_nodelay(true).unwrap();
            let _ = read_request(&mut stream2).unwrap();
            stream2.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nA2").unwrap();
            "fresh"
        }
    });

    let (listener_b, address_b) = bind();
    let server_b = std::thread::spawn(move || {
        // B's connection is returned when the pool already holds A's, so
        // A is dropped and B is kept: the next request to B reuses it.
        let (mut stream, _) = listener_b.accept().unwrap();
        stream.set_nodelay(true).unwrap();
        stream.set_read_timeout(Some(Duration::from_millis(500))).unwrap();
        let _ = read_request(&mut stream).unwrap();
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nB1").unwrap();
        if read_request(&mut stream).is_some() {
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nB2").unwrap();
            "reused"
        } else {
            let (mut stream2, _) = listener_b.accept().unwrap();
            stream2.set_nodelay(true).unwrap();
            let _ = read_request(&mut stream2).unwrap();
            stream2.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nB2").unwrap();
            "fresh"
        }
    });

    let url_a = format!("http://{address_a}/");
    let url_b = format!("http://{address_b}/");

    // A1: a fresh connection to A, pooled. The pool now holds 1 of 1.
    assert_eq!(pool.send(&get(&url_a), &options()).unwrap().body, b"A1");
    assert_eq!(pool.len(), 1);

    // Let A be the one that has been idle longest.
    clock.advance(Duration::from_secs(10));

    // B1: a fresh connection to B. The pool is full, so the longest-idle
    // connection (A's) is dropped and B's is kept.
    assert_eq!(pool.send(&get(&url_b), &options()).unwrap().body, b"B1");
    assert_eq!(pool.len(), 1, "A was evicted for B");

    // B2: B's connection is still idle, so it is reused.
    assert_eq!(pool.send(&get(&url_b), &options()).unwrap().body, b"B2");
    assert_eq!(server_b.join().unwrap(), "reused", "B's connection was kept");

    // A2: A was evicted, so a fresh connection is made.
    assert_eq!(pool.send(&get(&url_a), &options()).unwrap().body, b"A2");
    assert_eq!(server_a.join().unwrap(), "fresh", "A's connection was dropped");
}

#[test]
fn the_idle_time_starts_at_the_return_not_at_the_send() {
    let clock = Manual::new();
    let limits = Limits { per_host: 2, total: 8, idle: Duration::from_secs(10) };
    let pool = Pool::with_clock(clock.clone(), limits);

    let (listener, address) = bind();
    let server_clock = clock.clone();
    let server = std::thread::spawn(move || {
        let (mut stream1, _) = listener.accept().unwrap();
        stream1.set_nodelay(true).unwrap();
        stream1.set_read_timeout(Some(Duration::from_millis(500))).unwrap();
        let _ = read_request(&mut stream1).unwrap();
        // The exchange takes nine seconds of clock time: the server moves
        // the clock while the request is in flight, before it answers.
        server_clock.advance(Duration::from_secs(9));
        stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi").unwrap();
        // A second request on this connection means the pool kept it: the
        // idle time is counted from the return, not from the send.
        if read_request(&mut stream1).is_some() {
            stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo").unwrap();
            "reused"
        } else {
            // The pool dropped the connection: the client opened a fresh one.
            let (mut stream2, _) = listener.accept().unwrap();
            stream2.set_nodelay(true).unwrap();
            let _ = read_request(&mut stream2).unwrap();
            stream2.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo").unwrap();
            "fresh"
        }
    });

    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 1, "the connection is idle in the pool");

    // Two seconds more of idleness on top of the nine the exchange took:
    // eleven seconds since the send, but only two since the return, so the
    // ten second limit still holds and the connection is reused.
    clock.advance(Duration::from_secs(2));

    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    assert_eq!(server.join().unwrap(), "reused", "the idle time is counted from the return");
}

#[test]
fn an_http_1_0_response_is_not_pooled() {
    let (address, server) = scripted(vec![
        b"HTTP/1.0 200 OK\r\nContent-Length: 2\r\n\r\nhi".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo".to_vec(),
    ]);
    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 0, "an HTTP/1.0 answer is never kept");
    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    let (connections, _) = server.join().unwrap();
    assert_eq!(connections, 2, "the second request needed a fresh connection");
}

#[test]
fn a_chunked_response_is_pooled_and_reused() {
    let (address, server) = scripted(vec![
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nhi\r\n0\r\n\r\n".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo".to_vec(),
    ]);
    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 1, "a complete chunked body leaves the connection pooled");
    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    let (connections, seen) = server.join().unwrap();
    assert_eq!(connections, 1, "both requests came on one connection");
    assert_eq!(seen.len(), 2);
}

#[test]
fn a_response_with_no_body_is_pooled_and_reused() {
    // A 304 answer is not exercised here: the rule that a 304 has no body
    // is watched by `the_body_ends_where_the_status_method_and_fields_say`
    // in `tests.rs`, and the negative controls require exactly the named
    // tests to fail when that rule is broken.
    let (address, server) = scripted(vec![
        b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\n".to_vec(),
        b"HTTP/1.1 204 No Content\r\n\r\n".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo".to_vec(),
    ]);
    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&Request::new("HEAD", &url).unwrap(), &options()).unwrap();
    assert_eq!((r1.status, r1.body.as_slice()), (200, &b""[..]), "a HEAD answer has no body");
    assert_eq!(pool.len(), 1, "a HEAD answer leaves the connection pooled");
    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.status, 204);
    assert!(r2.body.is_empty(), "a 204 answer has no body");
    assert_eq!(pool.len(), 1, "a 204 answer leaves the connection pooled");
    let r3 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r3.body, b"yo");
    let (connections, seen) = server.join().unwrap();
    assert_eq!(connections, 1, "all three requests came on one connection");
    assert_eq!(seen.len(), 3);
}

#[test]
fn a_mixed_case_connection_close_is_not_pooled() {
    let (address, server) = scripted(vec![
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\ncOnNeCtIoN: Close\r\n\r\nhi".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo".to_vec(),
    ]);
    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 0, "a `close` in any case is not pooled");
    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    let (connections, _) = server.join().unwrap();
    assert_eq!(connections, 2, "the second request needed a fresh connection");
}

#[test]
// On Windows the reset that the close sends drops the answer the client had not read yet.
#[cfg_attr(windows, ignore = "Windows drops unread data when the peer resets")]
fn an_answer_sent_before_the_body_was_read_still_counts_in_the_pool() {
    let (listener, address) = bind();
    let peer = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.read_exact(&mut [0u8; 1]).unwrap();
        stream.write_all(b"HTTP/1.1 413 Content Too Large\r\nContent-Length: 0\r\n\r\n").unwrap();
        // Closes here, with most of the request unread: more than any socket buffers.
    });
    let pool = Pool::new(Limits::default());
    let request = Request::new("POST", &format!("http://{address}/")).unwrap().body(&vec![b'x'; 64 << 20]);
    let answer = pool.send(&request, &options()).unwrap();
    assert_eq!(answer.status, 413, "the answer sent before the body was read still counts");
    assert_eq!(pool.len(), 0, "a write that failed is not pooled");
    peer.join().unwrap();
}

#[test]
fn an_early_error_answer_with_a_request_body_is_not_pooled() {
    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.set_nodelay(true).unwrap();
        // Read only the head, not the body.
        let mut head = Vec::new();
        let mut byte = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            stream.read_exact(&mut byte).unwrap();
            head.push(byte[0]);
        }
        // Answer early with an error, with no `Connection: close`.
        stream.write_all(b"HTTP/1.1 413 Payload Too Large\r\nContent-Length: 0\r\n\r\n").unwrap();
        // Keep the connection open; the test thread joins us.
        std::thread::sleep(Duration::from_millis(200));
    });

    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let post = Request::new("POST", &url).unwrap().body(b"data");
    let answer = pool.send(&post, &options()).unwrap();
    assert_eq!(answer.status, 413);
    assert_eq!(pool.len(), 0, "an early error with a request body is not pooled");
    server.join().unwrap();
}

#[test]
fn the_pool_key_normalizes_host_names_and_ipv6_addresses() {
    // Host names are case-insensitive (RFC 3986 section 3.2.2).
    assert_eq!(normalize_host("EXAMPLE.com"), "example.com");
    assert_eq!(normalize_host("example.com"), "example.com");
    assert_eq!(normalize_host("ExAmPlE.CoM"), "example.com");
    // An IPv6 address has many equivalent text forms (RFC 4291 section 2.2);
    // the canonical form is the one `Ipv6Addr::to_string` gives.
    assert_eq!(normalize_host("::1"), "::1");
    assert_eq!(normalize_host("0:0:0:0:0:0:0:1"), "::1");
    assert_eq!(normalize_host("2001:0db8:0000:0000:0000:0000:0000:0001"), "2001:db8::1");
    // An IPv4 address has a single text form; lowercasing changes nothing.
    assert_eq!(normalize_host("127.0.0.1"), "127.0.0.1");
}

#[test]
fn per_host_counts_differently_cased_names_of_one_host_as_one() {
    // `localhost` resolves to the loopback on every platform this crate
    // tests on (see `the_client_talks_to_the_stack_server` in `tests.rs`).
    // With `per_host: 1`, two spellings of the same name must share one
    // pool key: the second request reuses the pooled connection instead of
    // opening and pooling a second one.
    let limits = Limits { per_host: 1, total: 8, idle: Duration::from_secs(60) };
    let pool = Pool::new(limits);

    let (listener, address) = bind();
    let port = address.port();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.set_nodelay(true).unwrap();
        stream.set_read_timeout(Some(Duration::from_millis(500))).unwrap();
        let _ = read_request(&mut stream).unwrap();
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi").unwrap();
        // The second request should arrive on this same connection, taken
        // from the pool. If a fresh connection arrives instead, the pool
        // did not recognise the two names as one host.
        if read_request(&mut stream).is_some() {
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo").unwrap();
            "reused"
        } else {
            let (mut stream2, _) = listener.accept().unwrap();
            stream2.set_nodelay(true).unwrap();
            let _ = read_request(&mut stream2).unwrap();
            stream2.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo").unwrap();
            "fresh"
        }
    });

    let upper = format!("http://LOCALHOST:{port}/");
    let lower = format!("http://localhost:{port}/");

    let r1 = pool.send(&get(&upper), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 1, "the first connection is pooled");

    let r2 = pool.send(&get(&lower), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    assert_eq!(pool.len(), 1, "still one connection: the two names are one host");
    assert_eq!(server.join().unwrap(), "reused", "the second request reused the pooled connection");
}

#[test]
fn two_threads_send_through_one_shared_pool_at_the_same_time() {
    // One pool shared by two threads: both sends are in flight at the same
    // time, on two separate connections, and both connections go back to
    // the pool. The server holds both answers until both requests have
    // arrived, which proves the two requests overlapped.
    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        // Accept the two connections the two threads each open.
        let (mut stream1, _) = listener.accept().unwrap();
        let (mut stream2, _) = listener.accept().unwrap();
        stream1.set_nodelay(true).unwrap();
        stream2.set_nodelay(true).unwrap();
        stream1.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        stream2.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        // Read one request from each. Both must arrive before any answer
        // is written: the two sends are in flight at the same time.
        let _req1 = read_request(&mut stream1).unwrap();
        let _req2 = read_request(&mut stream2).unwrap();
        // Both requests have arrived; now answer both.
        stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\none").unwrap();
        stream2.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\ntwo").unwrap();
        // Keep both open so the pool can hold them.
        std::thread::sleep(Duration::from_millis(300));
        2
    });

    let pool = Arc::new(Pool::new(Limits::default()));
    let url = format!("http://{address}/");

    let pool_a = Arc::clone(&pool);
    let url_a = url.clone();
    let a = std::thread::spawn(move || pool_a.send(&get(&url_a), &options()).unwrap());

    let pool_b = Arc::clone(&pool);
    let url_b = url.clone();
    let b = std::thread::spawn(move || pool_b.send(&get(&url_b), &options()).unwrap());

    let ra = a.join().unwrap();
    let rb = b.join().unwrap();
    // Each thread got one of the two answers.
    assert!(ra.body == b"one" || ra.body == b"two", "first answer: {:?}", ra.body);
    assert!(rb.body == b"one" || rb.body == b"two", "second answer: {:?}", rb.body);
    assert_ne!(ra.body, rb.body, "the two threads got different answers");
    // Both connections went back to the pool: two idle.
    assert_eq!(pool.len(), 2, "both connections are idle after the two sends");
    assert_eq!(server.join().unwrap(), 2);
}

#[test]
fn a_connection_with_bytes_after_the_answer_is_not_reused() {
    // The server sends a forged second answer right after the first one,
    // in the same write so both arrive together. The bytes after the end
    // of the first answer are read with it, so the connection is not
    // pooled: the next request takes a fresh one and never sees the
    // forged answer.
    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        let (mut stream1, _) = listener.accept().unwrap();
        stream1.set_nodelay(true).unwrap();
        stream1.set_read_timeout(Some(Duration::from_millis(500))).unwrap();
        // Read request 1, answer it, then send a forged second answer
        // right after it in the same write (surplus bytes).
        let _ = read_request(&mut stream1).unwrap();
        stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhiHTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo").unwrap();
        // If the client wrongly pooled the connection, its second request
        // would arrive here and read the forged answer.
        if read_request(&mut stream1).is_some() {
            stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nbad").unwrap();
            "reused"
        } else {
            // The client opened a fresh connection: the forged answer was
            // not taken as the next one.
            let (mut stream2, _) = listener.accept().unwrap();
            stream2.set_nodelay(true).unwrap();
            let _ = read_request(&mut stream2).unwrap();
            stream2.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo").unwrap();
            "fresh"
        }
    });

    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 0, "bytes after the answer: the connection is not pooled");

    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    assert_eq!(server.join().unwrap(), "fresh", "the forged answer was not taken as the next answer");
}

#[test]
fn a_post_succeeds_after_the_server_closed_the_idle_connection() {
    // The server closes the idle connection after answering. The peek
    // before reuse sees the end of the file, drops the connection, and
    // opens a fresh one for the POST: it succeeds on the fresh connection.
    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        // Connection 1: read request 1, answer, then close, as a server
        // closing an idle connection does.
        let (mut stream1, _) = listener.accept().unwrap();
        stream1.set_nodelay(true).unwrap();
        let _ = read_request(&mut stream1).unwrap();
        stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi").unwrap();
        drop(stream1);
        // Connection 2: the POST arrives on a fresh connection, because
        // the pool peeked the closed one and dropped it.
        let (mut stream2, _) = listener.accept().unwrap();
        stream2.set_nodelay(true).unwrap();
        let request2 = read_request(&mut stream2).unwrap();
        stream2.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo").unwrap();
        String::from_utf8_lossy(&request2).to_string()
    });

    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 1, "the connection is idle in the pool");

    // Give the server's close time to reach the client's socket, so the
    // peek before reuse sees the end of the file.
    std::thread::sleep(Duration::from_millis(100));

    // The server has closed the idle connection. The peek before reuse
    // sees the end of the file, drops the connection, and opens a fresh
    // one for the POST: it succeeds, no retry is needed.
    let r2 = pool.send(&post(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    let request2 = server.join().unwrap();
    assert!(request2.starts_with("POST / HTTP/1.1"), "{request2}");
}

#[test]
fn the_idle_lock_is_not_held_while_the_clock_is_read() {
    // A thread inside `put` parks in the clock. The idle lock is held only
    // while the idle list changes: while the thread is parked, another
    // thread calling `len` must not block with it.
    let clock = Parking::new();
    let pool = Arc::new(Pool::with_clock(clock.clone(), Limits::default()));

    let (address, server) = scripted(vec![
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo".to_vec(),
    ]);
    let url = format!("http://{address}/");

    // The first send pools its connection: two calls of the clock (the
    // start of `send`, the `put` that returns the connection).
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 1, "the first connection is idle in the pool");

    // Park the fourth call: the `put` of the second send (each send calls
    // the clock once at its start and once in `put`).
    clock.park_on(4);

    let pool_w = Arc::clone(&pool);
    let url_w = url.clone();
    let worker = std::thread::spawn(move || pool_w.send(&get(&url_w), &options()).unwrap());

    // Wait until the worker is parked inside `put`'s clock call, then call
    // `len` from this thread: it must not block with the worker.
    clock.wait_parked(Duration::from_secs(5));

    let (done, answer) = std::sync::mpsc::channel();
    let pool_l = Arc::clone(&pool);
    let reader = std::thread::spawn(move || {
        let _ = done.send(pool_l.len());
    });
    let received = answer.recv_timeout(Duration::from_secs(2));
    assert!(received.is_ok(), "len blocked while another thread was parked in put's clock call");

    clock.release();
    let r2 = worker.join().unwrap();
    assert_eq!(r2.body, b"yo");
    reader.join().unwrap();
    assert_eq!(received.unwrap(), 0, "the second connection is in flight, not idle");
    server.join().unwrap();
}

#[test]
fn a_full_host_keeps_the_new_connection_and_drops_its_oldest() {
    // `per_host` and `total` are both 1: when the second connection to the
    // same host is returned, the first one — the longest-idle — is dropped
    // and the new one is kept (the full-pool rule), not the other way
    // round.
    let limits = Limits { per_host: 1, total: 1, idle: Duration::from_secs(60) };
    let pool = Arc::new(Pool::new(limits));

    let (returned, first) = std::sync::mpsc::channel();
    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        // Two connections, because the two sends are in flight at the same
        // time: the server reads both requests before answering either. It
        // waits for the first connection to return to the pool before
        // answering the second, so the first really is the oldest.
        let (mut stream1, _) = listener.accept().unwrap();
        let (mut stream2, _) = listener.accept().unwrap();
        stream1.set_nodelay(true).unwrap();
        stream2.set_nodelay(true).unwrap();
        stream1.set_read_timeout(Some(options().timeout)).unwrap();
        stream2.set_read_timeout(Some(options().timeout)).unwrap();
        let _ = read_request(&mut stream1).unwrap();
        let _ = read_request(&mut stream2).unwrap();
        stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\none").unwrap();
        first.recv_timeout(options().timeout).unwrap();
        stream2.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\ntwo").unwrap();
        // The third request reuses whichever connection the pool kept: the
        // newer one, if the oldest was dropped for it.
        if read_request(&mut stream1).is_some() {
            stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nthree").unwrap();
            "first"
        } else if read_request(&mut stream2).is_some() {
            stream2.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nthree").unwrap();
            "second"
        } else {
            "none"
        }
    });

    let url = format!("http://{address}/");

    // Two sends in flight at the same time, on two fresh connections.
    let send = || {
        let pool = Arc::clone(&pool);
        let url = url.clone();
        let returned = returned.clone();
        std::thread::spawn(move || {
            let response = pool.send(&get(&url), &options()).unwrap();
            if response.body == b"one" {
                returned.send(()).unwrap();
            }
            response
        })
    };
    let a = send();
    let b = send();

    let ra = a.join().unwrap();
    let rb = b.join().unwrap();
    assert!(ra.body == b"one" || ra.body == b"two", "first answer: {:?}", ra.body);
    assert!(rb.body == b"one" || rb.body == b"two", "second answer: {:?}", rb.body);
    assert_ne!(ra.body, rb.body, "the two sends got different answers");
    assert_eq!(pool.len(), 1, "one connection is idle");

    // The third request reuses the connection the pool kept: the newer
    // one, because the oldest was dropped for it.
    let r3 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r3.body, b"three");
    assert_eq!(server.join().unwrap(), "second", "the oldest connection was dropped for the new one");
}

#[test]
fn a_local_refusal_on_a_reused_connection_is_not_retried() {
    // Prime the pool, then reuse the connection with `max_head: 0`: the
    // head is refused before any byte is read — a local refusal on a
    // connection that is still open. The request was delivered, so the
    // retry must not fire: retrying would send it twice (RFC 9110
    // section 9.2.2).
    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        let mut seen = 0;
        let (mut stream, _) = listener.accept().unwrap();
        stream.set_nodelay(true).unwrap();
        stream.set_read_timeout(Some(Duration::from_millis(500))).unwrap();
        let _ = read_request(&mut stream).unwrap();
        seen += 1;
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi").unwrap();
        // The second request arrives on this same connection. A retry
        // would open a fresh connection instead: count what arrives.
        if read_request(&mut stream).is_some() {
            seen += 1;
        }
        std::thread::sleep(Duration::from_millis(300));
        listener.set_nonblocking(true).unwrap();
        if let Ok((mut fresh, _)) = listener.accept() {
            fresh.set_read_timeout(Some(Duration::from_millis(500))).unwrap();
            if read_request(&mut fresh).is_some() {
                seen += 1;
            }
        }
        seen
    });

    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 1, "the connection is idle in the pool");

    // `max_head: 0` refuses any head before a byte is read.
    let refused = Options { max_head: 0, ..options() };
    let result = pool.send(&get(&url), &refused);
    assert!(matches!(result, Err(Error::TooLarge(_))), "expected TooLarge, got {result:?}");

    assert_eq!(server.join().unwrap(), 2, "the request was delivered once, not retried");
}

#[test]
fn a_forged_answer_sent_in_a_later_write_is_peeked_before_reuse() {
    // The server answers, then sends a forged second answer in a separate
    // write, after the client has read the first answer and pooled the
    // connection. No byte came after the answer while it was read, so the
    // connection is pooled — but the peek before the next reuse sees the
    // forged byte and drops the connection, so the forged answer is never
    // taken as the next one.
    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        let (mut stream1, _) = listener.accept().unwrap();
        stream1.set_nodelay(true).unwrap();
        stream1.set_read_timeout(Some(Duration::from_millis(500))).unwrap();
        let _ = read_request(&mut stream1).unwrap();
        stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi").unwrap();
        // The forged answer, in its own write, after the first one was read.
        std::thread::sleep(Duration::from_millis(200));
        stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nxx").unwrap();
        // If the client wrongly reused the connection, its second request
        // would arrive here and read the forged answer.
        if read_request(&mut stream1).is_some() {
            stream1.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nbad").unwrap();
            "reused"
        } else {
            let (mut stream2, _) = listener.accept().unwrap();
            stream2.set_nodelay(true).unwrap();
            let _ = read_request(&mut stream2).unwrap();
            stream2.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo").unwrap();
            "fresh"
        }
    });

    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 1, "no byte came after the answer yet: pooled");

    // Let the forged answer reach the socket, so the peek before the next
    // reuse sees it.
    std::thread::sleep(Duration::from_millis(400));

    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo", "the forged answer was not taken as the next answer");
    assert_eq!(server.join().unwrap(), "fresh", "the peeked connection was dropped");
}

#[test]
fn bytes_after_a_chunked_answer_are_not_pooled() {
    // A forged second answer coalesced with a chunked answer: the bytes
    // after the last chunk are read with it, so the connection is not
    // pooled and the next request takes a fresh one.
    let (address, server) = scripted(vec![
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nhi\r\n0\r\n\r\nHTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo".to_vec(),
    ]);
    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi", "the chunked body is decoded");
    assert_eq!(pool.len(), 0, "bytes after the last chunk: the connection is not pooled");
    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    let (connections, _) = server.join().unwrap();
    assert_eq!(connections, 2, "the second request needed a fresh connection");
}

#[test]
fn bytes_after_a_head_without_a_body_are_not_pooled() {
    // A forged second answer coalesced with a 204 answer, which has no
    // body: the bytes after the head are read with it, so the connection
    // is not pooled.
    let (address, server) = scripted(vec![
        b"HTTP/1.1 204 No Content\r\n\r\nHTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo".to_vec(),
    ]);
    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r1.status, 204);
    assert!(r1.body.is_empty(), "a 204 answer has no body");
    assert_eq!(pool.len(), 0, "bytes after the head: the connection is not pooled");
    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    let (connections, _) = server.join().unwrap();
    assert_eq!(connections, 2, "the second request needed a fresh connection");
}

fn expecting_post(url: &str) -> Request {
    post(url).expect_continue()
}

/// Reads the head of one request, one byte at a time, and says how long its
/// body is.
fn read_head_only(stream: &mut TcpStream) -> (Vec<u8>, usize) {
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        stream.read_exact(&mut byte).unwrap();
        head.push(byte[0]);
    }
    let text = String::from_utf8_lossy(&head).to_lowercase();
    let length = text.split("content-length: ").nth(1).map_or(0, |t| t.split("\r\n").next().unwrap().trim().parse().unwrap());
    (head, length)
}

#[test]
fn a_request_that_expects_100_continue_goes_back_to_the_pool_after_its_body_was_sent() {
    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.set_nodelay(true).unwrap();
        stream.set_read_timeout(Some(Duration::from_millis(1500))).unwrap();
        let (head, length) = read_head_only(&mut stream);
        assert!(String::from_utf8_lossy(&head).contains("Expect: 100-continue\r\n"));
        assert!(!String::from_utf8_lossy(&head).contains("Connection: close"), "a pooled request leaves the connection open");
        stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n").unwrap();
        let mut body = vec![0u8; length];
        stream.read_exact(&mut body).unwrap();
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi").unwrap();
        // The second request must come on this same connection.
        let second = read_request(&mut stream).map(|r| String::from_utf8_lossy(&r).to_string());
        if second.is_some() {
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo").unwrap();
        }
        (body, second.is_some())
    });
    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&expecting_post(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 1, "the body was sent and the answer read whole: pooled");
    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    let (body, reused) = server.join().unwrap();
    assert_eq!(body, b"data");
    assert!(reused, "the second request came on the same connection");
}

#[test]
fn a_final_status_instead_of_100_is_not_pooled_because_the_body_was_never_sent() {
    // The server answers without `Connection: close` and keeps the
    // connection open, as a keep-alive server may. It still waits for the
    // body that the client withheld, so a later request on that connection
    // would be taken for the body. 401 is refused by the rule for error
    // answers to a request with a body as well; 204 only by this one.
    for (status, reason) in [(401, "Unauthorized"), (204, "No Content")] {
        let (listener, address) = bind();
        let server = std::thread::spawn(move || {
            let (mut stream1, _) = listener.accept().unwrap();
            stream1.set_nodelay(true).unwrap();
            stream1.set_read_timeout(Some(Duration::from_millis(700))).unwrap();
            let (_, _) = read_head_only(&mut stream1);
            let answer = if status == 204 { format!("HTTP/1.1 204 {reason}\r\n\r\n") } else { format!("HTTP/1.1 {status} {reason}\r\nContent-Length: 0\r\n\r\n") };
            stream1.write_all(answer.as_bytes()).unwrap();
            // If the client reuses this connection, a request arrives here.
            if read_request(&mut stream1).is_some() {
                return "reused";
            }
            let (mut stream2, _) = listener.accept().unwrap();
            stream2.set_nodelay(true).unwrap();
            let _ = read_request(&mut stream2).unwrap();
            stream2.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo").unwrap();
            "fresh"
        });
        let pool = Pool::new(Limits::default());
        let url = format!("http://{address}/");
        let r1 = pool.send(&expecting_post(&url), &options()).unwrap();
        assert_eq!(r1.status, status);
        assert_eq!(pool.len(), 0, "{status}: the body was withheld, so the connection is dropped");
        let r2 = pool.send(&get(&url), &options()).unwrap();
        assert_eq!(r2.body, b"yo");
        assert_eq!(server.join().unwrap(), "fresh", "{status}");
    }
}

#[test]
fn a_late_100_continue_after_the_wait_does_not_spoil_the_pooled_connection() {
    // The server is slower than `CONTINUE_WAIT`: the client sends the body
    // anyway, and the `100 Continue` that comes afterward is skipped as an
    // interim answer. It must not stay in the socket, and the connection
    // may be reused.
    let (listener, address) = bind();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.set_nodelay(true).unwrap();
        stream.set_read_timeout(Some(Duration::from_millis(2000))).unwrap();
        let (_, length) = read_head_only(&mut stream);
        std::thread::sleep(CONTINUE_WAIT + Duration::from_millis(300));
        stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n").unwrap();
        let mut body = vec![0u8; length];
        stream.read_exact(&mut body).unwrap();
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi").unwrap();
        let second = read_request(&mut stream).is_some();
        if second {
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nyo").unwrap();
        }
        second
    });
    let pool = Pool::new(Limits::default());
    let url = format!("http://{address}/");
    let r1 = pool.send(&expecting_post(&url), &options()).unwrap();
    assert_eq!(r1.body, b"hi");
    assert_eq!(pool.len(), 1);
    let r2 = pool.send(&get(&url), &options()).unwrap();
    assert_eq!(r2.body, b"yo");
    assert!(server.join().unwrap(), "the second request came on the same connection");
}
