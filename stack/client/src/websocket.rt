//! Opening a WebSocket to a server: the handshake over a connection of
//! this client, then a `ws::blocking::Socket` for the messages.
//!
//! Owns: `connect` for `ws://` and `connect_secure` for `wss://` (the same
//! handshake over TLS, with the roots of `Options.tls` and the URL's host as
//! the name that the certificate has to be for), the `ws://` and `wss://`
//! forms of a URL, and the randomness the protocol asks of a client (the key
//! of the handshake and a mask for each frame).
//! Never absorbs: the protocol itself (the `ws` crate: the handshake
//! request and the check of its answer, frames, the closing handshake), or
//! what a message means.
//! The properties it keeps, tested in `tests.rs`: `ws://` and `http://`
//! URLs are read by `connect` and `wss://` and `https://` ones by
//! `connect_secure`, and each function refuses the other's kind, so a `wss://`
//! URL is never opened in the clear and a `ws://` one never takes `Options.tls`
//! for a promise; connecting,
//! writing the handshake and reading its answer share one deadline; an
//! answer that is not the server's `101` for our own key is refused and no
//! socket is given; bytes the server sent right after its `101` are the
//! first frames, not lost; each connection draws a new key.
//!
//! The randomness: each `RandomState` is keyed from the system's random
//! source, and SipHash under a secret key gives values that cannot be told
//! from random by anyone who does not know it, which is what a mask key
//! needs (RFC 6455 section 10.3: a peer must not predict the next one).

use http::response::Wire;
use crate::response::{parse_more, Parsed};
use crate::url::Url;
use crate::{connect as dial_tcp, connect_failure, failure, read_more, secure_config, unless_ended, Error, Explain, Options, Within};
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Instant;
use tls::stream::TlsStream;
use ws::blocking::Socket;
use ws::connection::Connection;
use ws::decode::Limits;
use ws::handshake::Opening;

/// An open WebSocket and the subprotocol the server chose, if any. `S` is the connection: a `Box<dyn Wire>` for
/// `connect` (the type that a server's route gets too), a `TlsStream<TcpStream>` for `connect_secure`.
pub struct Connected<S: Read + Write = Box<dyn Wire>> {
    pub socket: Socket<S>,
    pub protocol: Option<String>,
}

/// Reads a `ws://` URL (or an `http://` one, which names the same place), or a `wss://` one (or an `https://`
/// one). `Url::secure` says which.
pub fn parse(url: &str) -> Result<Url, Error> {
    let scheme = |s: &str| url.get(..s.len()).is_some_and(|head| head.eq_ignore_ascii_case(s));
    if scheme("wss://") {
        return Url::parse(&format!("https://{}", &url[6..]));
    }
    if scheme("ws://") {
        return Url::parse(&format!("http://{}", &url[5..]));
    }
    Url::parse(url)
}

/// Opens a WebSocket to `url`, offering `protocols`. Connecting, the
/// handshake and its answer are given `options.timeout`; after that a read
/// waits for as long as the next message takes and a write for at most the
/// timeout. Set a read timeout on `socket.get_ref()` to wait less. Messages
/// are limited to `options.max_body` bytes. A `wss://` URL is refused here:
/// it is for `connect_secure`.
pub fn connect(url: &str, protocols: &[&str], options: &Options) -> Result<Connected, Error> {
    connect_with(url, protocols, &[], options)
}

/// `connect` with `headers` added to the handshake request, a `Cookie` say.
/// A field the handshake writes itself, or one that could split the
/// request, is a `BadRequest`.
pub fn connect_with(url: &str, protocols: &[&str], headers: &[(&str, &str)], options: &Options) -> Result<Connected, Error> {
    let url = parse(url)?;
    if url.secure {
        return Err(Error::BadUrl("a wss:// or https:// URL is opened with connect_secure, which checks the certificate"));
    }
    let deadline = Instant::now().checked_add(options.timeout).ok_or(Error::BadRequest("the timeout is too long"))?;
    let mut next = random();
    let (opening, request) = opening(&url, protocols, headers, &mut next)?;
    let stream = dial_tcp(&url, deadline)?;
    let mut within = Within { stream, deadline };
    let (protocol, early) = handshake(&mut within, &opening, &request, options)?;
    let stream = within.stream;
    unless_ended(stream.set_read_timeout(None)).map_err(failure)?;
    unless_ended(stream.set_write_timeout(Some(options.timeout))).map_err(failure)?;
    Ok(Connected { socket: socket(Box::new(stream) as Box<dyn Wire>, early, options, next), protocol })
}

/// Opens a WebSocket to a `wss://` URL, over TLS 1.3: the certificate of the server is checked against the roots
/// of `options.tls` (none: `BadUrl`, before anything is sent) and the URL's host is the name that it has to be
/// for. The deadline covers the TLS handshake too. Afterwards, as `connect`: set a read timeout on
/// `socket.get_ref().get_ref()` (the `TcpStream`) to wait less. An `ws://` URL is refused here.
pub fn connect_secure(url: &str, protocols: &[&str], options: &Options) -> Result<Connected<TlsStream<TcpStream>>, Error> {
    connect_secure_with(url, protocols, &[], options)
}

/// `connect_secure` with `headers` added to the handshake request.
pub fn connect_secure_with(
    url: &str,
    protocols: &[&str],
    headers: &[(&str, &str)],
    options: &Options,
) -> Result<Connected<TlsStream<TcpStream>>, Error> {
    let url = parse(url)?;
    if !url.secure {
        return Err(Error::BadUrl("connect_secure takes a wss:// or https:// URL; a ws:// one is for connect"));
    }
    let config = secure_config(&url, options)?;
    let deadline = Instant::now().checked_add(options.timeout).ok_or(Error::BadRequest("the timeout is too long"))?;
    let mut next = random();
    let (opening, request) = opening(&url, protocols, headers, &mut next)?;
    let tcp = dial_tcp(&url, deadline)?;
    let mut stream = TlsStream::connect(tcp, config, Some(deadline)).map_err(connect_failure)?;
    let (protocol, early) = handshake(&mut stream, &opening, &request, options)?;
    // From here on the stream touches no timeout: a read waits as long as the caller's timeout on the socket.
    stream.set_deadline(None);
    unless_ended(stream.get_ref().set_read_timeout(None)).map_err(failure)?;
    unless_ended(stream.get_ref().set_write_timeout(Some(options.timeout))).map_err(failure)?;
    Ok(Connected { socket: socket(stream, early, options, next), protocol })
}

/// The opening handshake and the bytes of its request.
fn opening(
    url: &Url,
    protocols: &[&str],
    headers: &[(&str, &str)],
    next: &mut impl FnMut() -> u64,
) -> Result<(Opening, Vec<u8>), Error> {
    let mut nonce = [0u8; 16];
    nonce[..8].copy_from_slice(&next().to_le_bytes());
    nonce[8..].copy_from_slice(&next().to_le_bytes());
    let opening = Opening::new(nonce, protocols).map_err(Error::BadRequest)?;
    let request = opening.request(&url.authority(), &url.target, headers).map_err(Error::BadRequest)?;
    Ok((opening, request))
}

/// Writes the request and reads the answer to it from `stream`: the protocol chosen and the bytes that came
/// after the head, which are the first frames.
fn handshake(
    stream: &mut (impl Read + Write + Explain),
    opening: &Opening,
    request: &[u8],
    options: &Options,
) -> Result<(Option<String>, Vec<u8>), Error> {
    stream.write_all(request).map_err(|e| stream.explain(e))?;
    let mut buf = Vec::new();
    let mut seen = 0;
    let (head, used) = loop {
        match parse_more(&buf, options, &mut seen)? {
            Parsed::Done(head, used) => break (head, used),
            Parsed::Incomplete => {
                if read_more(stream, &mut buf)? == 0 {
                    return Err(Error::Malformed("the answer ended inside its head"));
                }
            }
        }
    };
    let protocol = opening.check(head.status, &head.headers).map_err(Error::Malformed)?;
    Ok((protocol, buf.split_off(used)))
}

/// The socket for messages, over a connection whose handshake is done.
fn socket<S: Read + Write>(
    stream: S,
    early: Vec<u8>,
    options: &Options,
    mut next: impl FnMut() -> u64 + Send + 'static,
) -> Socket<S> {
    let keys = Box::new(move || {
        let [a, b, c, d, ..] = next().to_le_bytes();
        [a, b, c, d]
    });
    Socket::new(stream, Connection::client(Limits::new(options.max_body), keys), early)
}

/// A source of random numbers for one connection.
fn random() -> impl FnMut() -> u64 + Send + 'static {
    let state = RandomState::new();
    let mut count = 0u64;
    move || {
        count += 1;
        state.hash_one(count)
    }
}
