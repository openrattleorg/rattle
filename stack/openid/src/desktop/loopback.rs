// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use super::{App, Cancel, Error};
use auth::oauth::{self, PublicRedirect, State};
use http::request::{self, Framing, Parsed};
use http::response::Response;
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_millis(10);
const CONNECTIONS: usize = 8;
const CONNECTION_TIME: Duration = Duration::from_secs(1);

pub(super) fn connection_time() -> Duration {
    // The socket tests deliberately give a descheduled browser room to write.
    if cfg!(test) { Duration::from_secs(20) } else { CONNECTION_TIME }
}

pub(super) fn open(ipv4: Option<SocketAddr>) -> Result<TcpListener, Error> {
    #[cfg(windows)]
    let bound = {
        use foreign::loopback::listen_exclusive;
        let address = ipv4.unwrap_or_else(|| SocketAddr::from(([127, 0, 0, 1], 0)));
        listen_exclusive(address).or_else(|_| listen_exclusive(SocketAddr::from(([0, 0, 0, 0, 0, 0, 0, 1], 0))))
    };
    #[cfg(not(windows))]
    let bound = match ipv4 {
        Some(address) => TcpListener::bind(address),
        None => TcpListener::bind("127.0.0.1:0"),
    }.or_else(|_| TcpListener::bind("[::1]:0"));
    let listener = bound.map_err(loopback_error)?;
    listener.set_nonblocking(true).map_err(loopback_error)?;
    Ok(listener)
}

fn loopback_error(error: io::Error) -> Error {
    Error::Loopback(error.kind())
}

struct Connection {
    socket: TcpStream,
    head: Vec<u8>,
    expires: Instant,
}

enum ReadHead {
    Waiting,
    Closed,
    Bad(u16),
    Ready(request::Request),
}

impl Connection {
    fn new(socket: TcpStream, now: Instant, time: Duration, deadline: Instant) -> Connection {
        Connection { socket, head: Vec::new(), expires: (now + time).min(deadline) }
    }

    fn read_head(&mut self, now: Instant) -> ReadHead {
        if now >= self.expires {
            return ReadHead::Closed;
        }
        let mut bytes = [0; 2048];
        let left = (request::MAX_HEAD - self.head.len()).min(bytes.len());
        match self.socket.read(&mut bytes[..left]) {
            Ok(0) => return ReadHead::Closed,
            Ok(read) => self.head.extend_from_slice(&bytes[..read]),
            Err(error) if matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted) => return ReadHead::Waiting,
            Err(_) => return ReadHead::Closed,
        }
        match request::parse(&self.head) {
            Ok(Parsed::Incomplete) => ReadHead::Waiting,
            Ok(Parsed::Done(head, count)) if count == self.head.len() => ReadHead::Ready(head),
            Err(request::Refused::TooLarge) => ReadHead::Bad(431),
            _ => ReadHead::Bad(400),
        }
    }

    fn reply(&mut self, response: &Response) {
        // A browser that cannot read this small response is free to close its tab.
        let _ = self.socket.write_all(&response.to_bytes());
    }
}

pub(super) fn wait(
    listener: TcpListener,
    host: &str,
    app: &App,
    state: &State,
    cancel: &Cancel,
    deadline: Instant,
    connection_time: Duration,
    browser: &mut impl FnMut() -> Result<(), Error>,
) -> Result<PublicRedirect, Error> {
    let mut connections: Vec<Connection> = Vec::new();
    loop {
        cancel.check()?;
        if Instant::now() >= deadline {
            return Err(Error::TimedOut);
        }
        browser()?;
        // Pending readers have independent limits. Once all eight slots are
        // taken, new connections wait in the OS listen queue until a slot frees.
        for _ in connections.len()..CONNECTIONS {
            match listener.accept() {
                Ok((socket, _)) => {
                    if socket.set_nonblocking(true).is_ok() {
                        connections.push(Connection::new(socket, Instant::now(), connection_time, deadline));
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) if matches!(error.kind(), io::ErrorKind::Interrupted | io::ErrorKind::ConnectionAborted) => {}
                Err(error) => return Err(loopback_error(error)),
            }
        }

        let mut at = 0;
        while at < connections.len() {
            let head = connections[at].read_head(Instant::now());
            let status = match head {
                ReadHead::Waiting => {
                    at += 1;
                    continue;
                }
                ReadHead::Closed => {
                    connections.swap_remove(at);
                    continue;
                }
                ReadHead::Bad(status) => status,
                ReadHead::Ready(request) => match check(&request, host, app, state) {
                    Ok(code) => {
                        cancel.check()?;
                        if Instant::now() >= deadline {
                            return Err(Error::TimedOut);
                        }
                        drop(listener);
                        connections[at].reply(&page(app));
                        return Ok(code);
                    }
                    Err(status) => status,
                },
            };
            connections.swap_remove(at).reply(&refusal(status));
        }
        std::thread::sleep(POLL);
    }
}

fn check(request: &request::Request, host: &str, app: &App, state: &State) -> Result<PublicRedirect, u16> {
    let mut hosts = request.headers.iter().filter(|(name, _)| name.eq_ignore_ascii_case("Host"));
    if !hosts.next().is_some_and(|(_, found)| found == host) || hosts.next().is_some() {
        return Err(400);
    }
    if request.path != app.redirect_path {
        return Err(404);
    }
    if request.method != "GET" {
        return Err(405);
    }
    if request.framing() != Ok(Framing::Length(0)) {
        return Err(400);
    }
    let query = request.query.as_deref().ok_or(400u16)?;
    oauth::check_public_redirect(query, state, &app.provider.issuer, app.provider.issuer_in_response).map_err(|_| 400)
}

fn refusal(status: u16) -> Response {
    let response = Response::new(status);
    response.header("Connection", "close").and_then(|response| response.header("Cache-Control", "no-store"))
        .unwrap_or_else(|_| Response::new(status))
}

fn page(app: &App) -> Response {
    let name = escape(&app.name);
    let message = escape(&app.return_message);
    let mut response = refusal(200).header("Content-Type", "text/html; charset=utf-8")
        .and_then(|response| response.header("Content-Security-Policy", "default-src 'none'"))
        .and_then(|response| response.header("Referrer-Policy", "no-referrer"))
        .unwrap_or_else(|_| refusal(200));
    response.body = format!("<!doctype html><meta charset=utf-8><title>{name}</title><h1>{name}</h1><p>{message}</p>").into_bytes();
    response
}

fn escape(text: &str) -> String {
    let mut escaped = String::new();
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(character),
        }
    }
    escaped
}

#[cfg(test)]
#[test]
fn a_silent_connection_expires_at_one_second() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let peer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (socket, _) = listener.accept().unwrap();
    socket.set_nonblocking(true).unwrap();
    let start = Instant::now();
    let mut connection = Connection::new(socket, start, CONNECTION_TIME, start + Duration::from_secs(300));
    assert!(matches!(connection.read_head(start + Duration::from_millis(999)), ReadHead::Waiting));
    assert!(matches!(connection.read_head(start + Duration::from_secs(1)), ReadHead::Closed));
    drop(peer);
}
