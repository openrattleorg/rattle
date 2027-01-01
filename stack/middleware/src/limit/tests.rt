//! The properties `limit` claims, with the layer called directly (a clock that
//! the test moves), on whole routers over an in-memory stream, and over a real
//! socket.

use crate::limit::{Config, Error, Limit};
use crate::{Layer, Stack};
use http::request::{Parsed, parse};
use http::response::Response;
use http::router::Router;
use server::{Call, Handler, handle, serve};
use std::io::{Cursor, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

const SECOND: u64 = 1_000_000_000;

/// A clock that stands still until a test moves it, in nanoseconds.
#[derive(Clone, Default)]
struct Moved(Arc<AtomicU64>);

impl Moved {
    fn forward(&self, nanos: u64) {
        self.0.fetch_add(nanos, Ordering::SeqCst);
    }
    fn clock(&self) -> impl Fn() -> Duration + Send + Sync + 'static {
        let nanos = Arc::clone(&self.0);
        move || Duration::from_nanos(nanos.load(Ordering::SeqCst))
    }
}

/// A limit of `requests` in `per_secs` seconds on a clock that the test moves.
fn limited(requests: u32, per_secs: u64, clock: &Moved) -> Config {
    Config::new(requests, Duration::from_secs(per_secs)).clock(clock.clock())
}

/// A handler that counts how often it ran.
fn counting(ran: &Arc<AtomicU64>) -> Handler {
    let ran = Arc::clone(ran);
    Box::new(move |_: &Call| {
        ran.fetch_add(1, Ordering::SeqCst);
        Response::text(200, "ok")
    })
}

fn send(handler: &Handler, peer: Option<&str>, path: &str, extra: &str) -> Response {
    let raw = format!("GET {path} HTTP/1.1\r\nHost: a\r\n{extra}\r\n");
    let Ok(Parsed::Done(request, _)) = parse(raw.as_bytes()) else { panic!("not a request") };
    let peer: Option<SocketAddr> = peer.map(|p| p.parse().unwrap());
    handler(&Call { request: &request, params: Vec::new(), body: b"", peer })
}

fn status(handler: &Handler, peer: &str) -> u16 {
    send(handler, Some(peer), "/x", "").status
}

fn retry_after(response: &Response) -> Vec<String> {
    response.headers().iter().filter(|(n, _)| n.eq_ignore_ascii_case("retry-after")).map(|(_, v)| v.clone()).collect()
}

const A: &str = "192.0.2.1:50000";
const B: &str = "192.0.2.2:50000";

#[test]
fn a_burst_passes_and_the_next_is_refused_with_the_time_to_wait() {
    let clock = Moved::default();
    let ran = Arc::new(AtomicU64::new(0));
    let handler = limited(3, 3, &clock).build().unwrap().wrap(counting(&ran));
    for _ in 0..3 {
        assert_eq!(status(&handler, A), 200);
    }
    let refused = send(&handler, Some(A), "/x", "");
    assert_eq!(refused.status, 429);
    assert_eq!(retry_after(&refused), ["1"]);
    assert_eq!(refused.body, b"too many requests");
    assert!(String::from_utf8(refused.to_bytes()).unwrap().starts_with("HTTP/1.1 429 Too Many Requests\r\n"));
    // A refused request never reached the handler.
    assert_eq!(ran.load(Ordering::SeqCst), 3);
}

#[test]
fn the_time_to_wait_is_rounded_up_to_a_second_and_never_zero() {
    let clock = Moved::default();
    // One request every 2.5 seconds, a bucket of one.
    let handler = limited(2, 5, &clock).burst(1).build().unwrap().wrap(counting(&Arc::default()));
    assert_eq!(status(&handler, A), 200);
    let wait = || {
        let r = send(&handler, Some(A), "/x", "");
        assert_eq!(r.status, 429);
        retry_after(&r)
    };
    assert_eq!(wait(), ["3"], "2.5 s rounds up to 3");
    clock.forward(2 * SECOND + SECOND / 2 - 1);
    assert_eq!(wait(), ["1"], "one nanosecond short is still a whole second, not 0");
    clock.forward(1);
    assert_eq!(status(&handler, A), 200);
}

#[test]
fn a_refill_keeps_the_part_of_a_nanosecond_that_a_period_over_requests_leaves() {
    let clock = Moved::default();
    // One request every third of a second, a bucket of one: the first whole nanosecond at or past a third is
    // 333,333,334.
    let handler = limited(3, 1, &clock).burst(1).build().unwrap().wrap(counting(&Arc::default()));
    assert_eq!(status(&handler, A), 200);
    clock.forward(333_333_333);
    assert_eq!(status(&handler, A), 429, "a third of a second has not passed yet");
    clock.forward(1);
    assert_eq!(status(&handler, A), 200);
}

#[test]
fn a_wait_just_over_a_second_is_two_seconds() {
    let clock = Moved::default();
    // One request every 1,000,000,000 and a third nanoseconds.
    let handler =
        Config::new(3, Duration::from_nanos(3 * SECOND + 1)).burst(1).clock(clock.clock()).build().unwrap().wrap(counting(&Arc::default()));
    assert_eq!(status(&handler, A), 200);
    let refused = send(&handler, Some(A), "/x", "");
    assert_eq!(refused.status, 429);
    assert_eq!(retry_after(&refused), ["2"]);
}

#[test]
fn many_periods_let_in_exactly_requests_each_with_no_drift_either_way() {
    let clock = Moved::default();
    // Three a second, a bucket of three. Rounding each third of a second down would let a fourth in early after
    // enough periods, rounding it up would hold one back: by the end of second p exactly 3 + 3p are let in, and
    // one nanosecond before it one fewer.
    let handler = limited(3, 1, &clock).build().unwrap().wrap(counting(&Arc::default()));
    let take_all = || (0..).take_while(|_| status(&handler, A) == 200).count();
    assert_eq!(take_all(), 3);
    for p in 1..=1000 {
        clock.forward(SECOND - 1);
        assert_eq!(take_all(), 2, "one nanosecond before second {p}");
        clock.forward(1);
        assert_eq!(take_all(), 1, "at second {p}");
    }
}

#[test]
fn one_request_comes_back_every_period_over_requests_and_an_idle_client_saves_no_more_than_the_burst() {
    let clock = Moved::default();
    let handler = limited(2, 2, &clock).build().unwrap().wrap(counting(&Arc::default()));
    assert_eq!((status(&handler, A), status(&handler, A), status(&handler, A)), (200, 200, 429));
    clock.forward(SECOND - 1);
    assert_eq!(status(&handler, A), 429, "one nanosecond too early");
    clock.forward(1);
    assert_eq!(status(&handler, A), 200, "a whole second later one is back");
    assert_eq!(status(&handler, A), 429, "and only one");
    // A very long rest gives the burst back and nothing more.
    clock.forward(3600 * SECOND);
    assert_eq!((status(&handler, A), status(&handler, A), status(&handler, A)), (200, 200, 429));
}

#[test]
fn a_burst_of_its_own_is_the_size_of_the_bucket_not_the_rate() {
    let clock = Moved::default();
    // One a second on average, five at once.
    let handler = limited(1, 1, &clock).burst(5).build().unwrap().wrap(counting(&Arc::default()));
    let codes: Vec<u16> = (0..7).map(|_| status(&handler, A)).collect();
    assert_eq!(codes, [200, 200, 200, 200, 200, 429, 429]);
    clock.forward(SECOND);
    assert_eq!((status(&handler, A), status(&handler, A)), (200, 429));
}

#[test]
fn a_refused_request_costs_nothing() {
    let clock = Moved::default();
    let handler = limited(1, 10, &clock).build().unwrap().wrap(counting(&Arc::default()));
    assert_eq!(status(&handler, A), 200);
    // Hammering for nine seconds changes nothing: the ten seconds are over at t = 10 s.
    for _ in 0..9 {
        clock.forward(SECOND);
        for _ in 0..50 {
            assert_eq!(status(&handler, A), 429);
        }
    }
    clock.forward(SECOND);
    assert_eq!(status(&handler, A), 200);
}

#[test]
fn each_client_has_a_bucket_of_its_own_and_every_port_of_one_host_shares_it() {
    let clock = Moved::default();
    let handler = limited(1, 60, &clock).build().unwrap().wrap(counting(&Arc::default()));
    assert_eq!(status(&handler, "192.0.2.1:1000"), 200);
    assert_eq!(status(&handler, "192.0.2.1:2000"), 429, "another port of the same host");
    assert_eq!(status(&handler, "192.0.2.2:1000"), 200, "another host");
    assert_eq!(status(&handler, "192.0.2.2:2000"), 429);
}

#[test]
fn an_ipv6_client_counts_by_its_first_64_bits_and_an_ipv4_in_ipv6_is_the_ipv4() {
    let clock = Moved::default();
    let handler = limited(1, 60, &clock).build().unwrap().wrap(counting(&Arc::default()));
    assert_eq!(status(&handler, "[2001:db8:1:2:aaaa::1]:80"), 200);
    assert_eq!(status(&handler, "[2001:db8:1:2:bbbb::2]:80"), 429, "same /64");
    assert_eq!(status(&handler, "[2001:db8:1:3::1]:80"), 200, "next /64");
    assert_eq!(status(&handler, "[::ffff:192.0.2.9]:80"), 200);
    assert_eq!(status(&handler, "192.0.2.9:80"), 429, "the same host, written two ways");
    assert_eq!(status(&handler, "192.0.2.10:80"), 200, "a neighbor is not the same host");
}

#[test]
fn requests_with_no_peer_share_one_bucket() {
    let clock = Moved::default();
    let handler = limited(2, 60, &clock).build().unwrap().wrap(counting(&Arc::default()));
    let codes: Vec<u16> = (0..3).map(|_| send(&handler, None, "/x", "").status).collect();
    assert_eq!(codes, [200, 200, 429]);
    // A client with an address is not in that bucket.
    assert_eq!(status(&handler, A), 200);
}

#[test]
fn no_header_is_believed_unless_a_key_reads_it() {
    let clock = Moved::default();
    let handler = limited(1, 60, &clock).build().unwrap().wrap(counting(&Arc::default()));
    // A client that names itself differently each time is still one host.
    assert_eq!(send(&handler, Some(A), "/x", "X-Forwarded-For: 203.0.113.1\r\n").status, 200);
    assert_eq!(send(&handler, Some(A), "/x", "X-Forwarded-For: 203.0.113.2\r\n").status, 429);
    assert_eq!(send(&handler, Some(A), "/x", "Forwarded: for=203.0.113.3\r\n").status, 429);
    // The caller that trusts a proxy says which header to read.
    let behind_proxy = limited(1, 60, &clock)
        .key(|call| call.request.header("x-real-ip").map(str::to_string))
        .build()
        .unwrap()
        .wrap(counting(&Arc::default()));
    let by = |ip: &str| send(&behind_proxy, Some(A), "/x", &format!("X-Real-IP: {ip}\r\n")).status;
    assert_eq!((by("203.0.113.1"), by("203.0.113.2"), by("203.0.113.1")), (200, 200, 429));
    // No header: the one shared bucket.
    assert_eq!((send(&behind_proxy, Some(A), "/x", "").status, send(&behind_proxy, Some(B), "/x", "").status), (200, 429));
}

#[test]
fn an_exempt_path_is_never_counted_or_refused() {
    let clock = Moved::default();
    let handler = limited(1, 60, &clock).exempt_path("/health").build().unwrap().wrap(counting(&Arc::default()));
    for _ in 0..5 {
        assert_eq!(send(&handler, Some(A), "/health", "").status, 200);
    }
    assert_eq!(status(&handler, A), 200, "the health checks took nothing from the bucket");
    assert_eq!(status(&handler, A), 429);
    assert_eq!(send(&handler, Some(A), "/health", "").status, 200, "also while the client is over its rate");
    // Exactly that path, not what starts with it.
    assert_eq!(send(&handler, Some(A), "/health/deep", "").status, 429);
    assert_eq!(send(&handler, Some(A), "/healthz", "").status, 429);
    // The query is not part of the path.
    assert_eq!(send(&handler, Some(A), "/health?full=1", "").status, 200);
}

#[test]
fn the_table_is_bounded_and_a_full_bucket_is_forgotten() {
    let clock = Moved::default();
    let limit = limited(1, 10, &clock).max_keys(3).build().unwrap();
    let handler = limit.wrap(counting(&Arc::default()));
    for host in 1..=3 {
        assert_eq!(status(&handler, &format!("192.0.2.{host}:1")), 200);
    }
    assert_eq!(limit.tracked(), 3);
    // No bucket is full again: a fourth is refused, and told when the first one is.
    clock.forward(4 * SECOND);
    let refused = send(&handler, Some("192.0.2.4:1"), "/x", "");
    assert_eq!(refused.status, 429);
    assert_eq!(retry_after(&refused), ["6"]);
    assert_eq!(limit.tracked(), 3, "a refused newcomer takes no place");
    // The clients that are tracked are still tracked, with their buckets.
    assert_eq!(status(&handler, "192.0.2.1:1"), 429);
    // Once their buckets are full again they are forgotten, and a newcomer fits.
    clock.forward(6 * SECOND);
    assert_eq!(status(&handler, "192.0.2.4:1"), 200);
    assert_eq!(limit.tracked(), 1);
    // A flood of addresses never grows the table past its bound.
    for host in 10..200 {
        let _ = status(&handler, &format!("192.0.2.{host}:1"));
        assert!(limit.tracked() <= 3);
    }
}

#[test]
fn a_new_client_waits_for_a_full_bucket_even_when_its_owner_may_still_make_requests() {
    let clock = Moved::default();
    // Two requests in ten seconds, a bucket of two, room for one client.
    let limit = limited(2, 10, &clock).max_keys(1).build().unwrap();
    let handler = limit.wrap(counting(&Arc::default()));
    assert_eq!(status(&handler, A), 200);
    let refused = send(&handler, Some(B), "/x", "");
    assert_eq!(refused.status, 429);
    assert_eq!(retry_after(&refused), ["5"], "A's bucket is full again in 5 s");
    assert_eq!(status(&handler, A), 200, "A still has its second request");
    assert_eq!(retry_after(&send(&handler, Some(B), "/x", "")), ["10"]);
    clock.forward(10 * SECOND);
    assert_eq!(status(&handler, B), 200);
    assert_eq!(limit.tracked(), 1);
}

#[test]
fn a_flood_of_new_clients_cannot_reset_a_client_that_is_over_its_rate() {
    let clock = Moved::default();
    let limit = limited(1, 1000, &clock).max_keys(2).build().unwrap();
    let handler = limit.wrap(counting(&Arc::default()));
    assert_eq!(status(&handler, A), 200);
    assert_eq!(status(&handler, B), 200);
    for host in 10..60 {
        assert_eq!(status(&handler, &format!("192.0.2.{host}:1")), 429);
    }
    assert_eq!(status(&handler, A), 429);
    assert_eq!(status(&handler, B), 429);
}

#[test]
fn a_rate_that_cannot_work_is_refused_when_built() {
    let one = Duration::from_secs(1);
    let refused = |config: Config| config.build().err();
    assert_eq!(refused(Config::new(0, one)), Some(Error::NoRequests));
    assert_eq!(refused(Config::new(1, Duration::ZERO)), Some(Error::NoPeriod));
    assert_eq!(refused(Config::new(1, one).burst(0)), Some(Error::NoBurst));
    assert_eq!(refused(Config::new(1, one).max_keys(0)), Some(Error::NoKeys));
    assert_eq!(refused(Config::new(2, Duration::from_nanos(1))), Some(Error::TooFast));
    assert_eq!(refused(Config::new(1, one).exempt_path("health")), Some(Error::BadPath("health".to_string())));
    assert_eq!(refused(Config::new(1, Duration::from_nanos(1))), None, "one a nanosecond is the fastest there is");
    assert!(Config::new(100, Duration::from_secs(60)).burst(10).exempt_path("/health").build().is_ok());
}

#[test]
fn no_sum_overflows_at_the_largest_values() {
    let clock = Moved::default();
    let limit = Config::new(1, Duration::MAX).burst(u32::MAX).clock(clock.clock()).build().unwrap();
    let handler = limit.wrap(counting(&Arc::default()));
    assert_eq!((status(&handler, A), status(&handler, A)), (200, 200));
    let fast = Config::new(u32::MAX, Duration::from_secs(u64::MAX)).burst(u32::MAX).clock(clock.clock()).build().unwrap();
    let handler = fast.wrap(counting(&Arc::default()));
    assert_eq!(status(&handler, A), 200);
    // Retry-After of the longest wait is a number, not a panic.
    let slow = Config::new(1, Duration::MAX).clock(clock.clock()).build().unwrap().wrap(counting(&Arc::default()));
    assert_eq!(status(&slow, A), 200);
    assert_eq!(status(&slow, A), 429);
}

// ---- a whole router -----------------------------------------------------------------------------------

fn routes() -> Router<Handler> {
    let ok = || -> Handler { Box::new(|_: &Call| Response::text(200, "ok")) };
    Router::new().route("GET", "/hi", ok()).route("GET", "/health", ok())
}

/// A connection in memory: reads `input`, collects what is written.
struct Pipe {
    input: Cursor<Vec<u8>>,
    output: Vec<u8>,
}

impl Read for Pipe {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.input.read(buf)
    }
}

impl Write for Pipe {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.output.write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn paths_that_no_route_has_are_counted_too() {
    let clock = Moved::default();
    let limit: Limit = limited(2, 60, &clock).build().unwrap();
    let router = Stack::new().layer(limit).router(routes());
    let get = |path: &str| format!("GET {path} HTTP/1.1\r\nHost: a\r\n\r\n");
    let last = "GET /hi HTTP/1.1\r\nHost: a\r\nConnection: close\r\n\r\n";
    let input = format!("{}{}{}{last}", get("/nope1"), get("/nope2"), get("/hi"));
    let mut pipe = Pipe { input: Cursor::new(input.into_bytes()), output: Vec::new() };
    handle(&mut pipe, &router).unwrap();
    let out = String::from_utf8_lossy(&pipe.output).into_owned();
    let codes: Vec<&str> = out.split("HTTP/1.1 ").skip(1).map(|a| &a[..3]).collect();
    assert_eq!(codes, ["404", "404", "429", "429"], "{out}");
    assert!(out.contains("Retry-After: 30\r\n"), "{out}");
}

fn tcp(address: SocketAddr, request: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut out = String::new();
    stream.read_to_string(&mut out).unwrap();
    out
}

#[test]
fn the_stack_limits_a_client_over_a_real_socket_and_not_a_health_check() {
    let limit = Config::new(2, Duration::from_secs(3600)).exempt_path("/health").build().unwrap();
    let router = Stack::new().layer(limit).router(routes());
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || serve(listener, router));
    let get = |path: &str| tcp(address, &format!("GET {path} HTTP/1.1\r\nHost: a\r\nConnection: close\r\n\r\n"));
    let seen: Vec<String> = (0..4).map(|_| get("/hi").lines().next().unwrap().to_string()).collect();
    assert_eq!(seen, ["HTTP/1.1 200 OK", "HTTP/1.1 200 OK", "HTTP/1.1 429 Too Many Requests", "HTTP/1.1 429 Too Many Requests"]);
    let out = get("/hi");
    assert!(out.contains("Retry-After: ") && out.ends_with("\r\n\r\ntoo many requests"), "{out}");
    assert!(get("/health").starts_with("HTTP/1.1 200 OK\r\n"));
}

#[test]
fn a_full_table_is_not_gone_over_again_for_each_refused_client() {
    let clock = Moved::default();
    let limit = limited(1, 10, &clock).max_keys(100_000).build().unwrap();
    let handler = limit.wrap(counting(&Arc::default()));
    let from = |n: u32| status(&handler, &format!("10.{}.{}.{}:1", n >> 16, (n >> 8) & 255, n & 255));
    for n in 0..100_000 {
        assert_eq!(from(n), 200);
    }
    let started = std::time::Instant::now();
    for n in 100_000..120_000 {
        assert_eq!(from(n), 429);
    }
    // Two passes over 100,000 buckets for each of 20,000 newcomers would take minutes.
    assert!(started.elapsed() < Duration::from_secs(30), "{:?}", started.elapsed());
    // At the time the pass found, the full buckets are forgotten and a newcomer gets in.
    clock.0.store(10 * SECOND, Ordering::SeqCst);
    assert_eq!(from(100_000), 200);
    assert_eq!(limit.tracked(), 1);
}
