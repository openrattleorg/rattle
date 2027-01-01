// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use super::{CLIENT, NOW, Provider, certificates, field, lock};
use crate::desktop::{self, App, Cancel, Error, Limits, Registration, SignedIn};
use client::request::Request;
use client::{Options, Response, url::Url};
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const PATH: &str = "/oauth/back/test";
const WAIT: Duration = Duration::from_secs(20);

fn provider() -> Provider {
    let provider = Provider::new();
    provider.set(|behaviour| behaviour.public = true);
    provider
}

fn app(provider: &Provider, require_issuer: bool) -> App {
    let issuer = &provider.inside.issuer;
    App {
        provider: Registration {
            issuer: issuer.clone(),
            authorization_endpoint: format!("{issuer}/authorize"),
            token_endpoint: format!("{issuer}/token"),
            jwks_uri: format!("{issuer}/jwks"),
            issuer_in_response: require_issuer,
        },
        client_id: CLIENT.to_string(),
        scope: "openid email".to_string(),
        redirect_path: PATH.to_string(),
        name: "Notes <&>".to_string(),
        return_message: "Go back <now> & check \"Sign in\".".to_string(),
    }
}

struct Attempt {
    cancel: Cancel,
    opened: Receiver<String>,
    worker: JoinHandle<Result<SignedIn, Error>>,
}

fn start(app: App, limits: Limits, launch: Result<(), Error>) -> Attempt {
    let cancel = Cancel::new();
    let worker_cancel = cancel.clone();
    let (send, opened) = mpsc::channel();
    let worker = thread::spawn(move || {
        desktop::run(&app, certificates::roots(1), &worker_cancel, limits, move |address: &str| {
            send.send(address.to_string()).unwrap();
            Ok(move || launch)
        }, || Ok(NOW))
    });
    Attempt { cancel, opened, worker }
}

fn send(address: &str) -> Result<Response, client::Error> {
    let options = Options { timeout: WAIT, tls: Some(certificates::roots(1)), ..Options::default() };
    client::send(&Request::new("GET", address)?, &options)
}

fn agree(address: &str) -> String {
    let response = send(address).unwrap();
    assert_eq!(response.status, 302);
    response.header("Location").unwrap().to_string()
}

fn socket(uri: &str) -> std::io::Result<TcpStream> {
    let url = Url::parse(uri).unwrap();
    let socket = TcpStream::connect(url.authority())?;
    socket.set_read_timeout(Some(WAIT))?;
    socket.set_write_timeout(Some(WAIT))?;
    Ok(socket)
}

fn raw(uri: &str, head: &str) -> String {
    let mut socket = socket(uri).unwrap();
    socket.write_all(head.as_bytes()).unwrap();
    let mut reply = String::new();
    socket.read_to_string(&mut reply).unwrap();
    reply
}

fn callback_parts(back: &str) -> (&str, &str, &str) {
    let (uri, query) = back.split_once('?').unwrap();
    let at = uri.strip_prefix("http://").unwrap().split('/').next().unwrap();
    (uri, query, at)
}

#[test]
fn a_desktop_app_signs_in() {
    let provider = provider();
    let issued_at = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    provider.set(|behaviour| behaviour.issued_at = issued_at);
    let app = app(&provider, true);
    let (send_url, opened) = mpsc::channel();
    let worker = thread::spawn(move || {
        desktop::sign_in_with(&app, certificates::roots(1), &Cancel::new(), move |address: &str| {
            assert!(address.starts_with("https://"));
            send_url.send(address.to_string()).is_ok()
        })
    });
    let address = opened.recv_timeout(WAIT).unwrap();
    let back = agree(&address);
    let (uri, query, _) = callback_parts(&back);
    let page = send(&back).unwrap();
    assert_eq!(page.status, 200);
    assert_eq!(page.header("Cache-Control"), Some("no-store"));
    assert_eq!(page.header("Content-Security-Policy"), Some("default-src 'none'"));
    let html = std::str::from_utf8(&page.body).unwrap();
    assert!(html.contains("Notes &lt;&amp;&gt;"));
    assert!(html.contains("Go back &lt;now&gt; &amp; check &quot;Sign in&quot;."));
    assert!(!html.contains(&field(query, "code").unwrap()));
    assert!(!html.contains(&field(query, "state").unwrap()));

    let person = worker.join().unwrap().unwrap();
    assert_eq!(person.id.subject(), "24400320");
    assert_eq!(person.tokens.refresh_token.as_deref(), Some("refresh & 1"));
    let shown = format!("{person:?}");
    assert!(!shown.contains("refresh & 1") && !shown.contains("an access token"));
    let requests = lock(&provider.inside.token_requests);
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].0, None);
    assert_eq!(field(&requests[0].1, "redirect_uri").as_deref(), Some(uri));
    assert!(field(&requests[0].1, "client_secret").is_none());
    assert!(socket(uri).is_err());
}

#[test]
fn bad_callbacks_leave_the_attempt_waiting() {
    let provider = provider();
    let attempt = start(app(&provider, true), Limits::default(), Ok(()));
    let back = agree(&attempt.opened.recv_timeout(WAIT).unwrap());
    let (uri, query, host) = callback_parts(&back);
    let state = field(query, "state").unwrap();
    let without_state = query.split('&').filter(|part: &&str| !part.starts_with("state=")).collect::<Vec<_>>().join("&");
    let without_issuer = query.split('&').filter(|part: &&str| !part.starts_with("iss=")).collect::<Vec<_>>().join("&");
    let issuer = query.split('&').find(|part: &&str| part.starts_with("iss=")).unwrap();
    for bad in [
        without_state, query.replace(&state, "wrong"), format!("{query}&%73tate={state}"),
        without_issuer.clone(), format!("{without_issuer}&iss=https%3A%2F%2Felsewhere.example"),
        format!("error=access_denied&state=wrong&{issuer}"), format!("{query}&error=access_denied"),
        format!("state={state}&{issuer}&code="), format!("{query}&other=%xx"),
        format!("{query}&padding={}", "a".repeat(auth::oauth::MAX_QUERY)),
    ] {
        assert_eq!(send(&format!("{uri}?{bad}")).unwrap().status, 400);
        assert_eq!(provider.token_requests(), 0);
    }
    for bad_host in ["localhost", "other.example"] {
        let port = host.rsplit_once(':').unwrap().1;
        let reply = raw(uri, &format!("GET {PATH}?{query} HTTP/1.1\r\nHost: {bad_host}:{port}\r\n\r\n"));
        assert!(reply.starts_with("HTTP/1.1 400 "));
    }
    let reply = raw(uri, &format!("GET {PATH}?{query} HTTP/1.1\r\nHost: {host}\r\nHost: {host}\r\n\r\n"));
    assert!(reply.starts_with("HTTP/1.1 400 "));
    let reply = raw(uri, &format!("POST {PATH}?{query} HTTP/1.1\r\nHost: {host}\r\n\r\n"));
    assert!(reply.starts_with("HTTP/1.1 405 "));
    let reply = raw(uri, &format!("GET /favicon.ico?{query} HTTP/1.1\r\nHost: {host}\r\n\r\n"));
    assert!(reply.starts_with("HTTP/1.1 404 "));
    assert_eq!(provider.token_requests(), 0);

    assert_eq!(send(&back).unwrap().status, 200);
    assert!(attempt.worker.join().unwrap().is_ok());
    assert!(send(&back).is_err());
    assert_eq!(provider.token_requests(), 1);
}

#[test]
fn an_issuer_is_compared_even_when_it_was_not_advertised() {
    let provider = provider();
    let attempt = start(app(&provider, false), Limits::default(), Ok(()));
    let back = agree(&attempt.opened.recv_timeout(WAIT).unwrap());
    let (uri, query, _) = callback_parts(&back);
    let no_issuer = query.split("&iss=").next().unwrap();
    let wrong = format!("{uri}?{no_issuer}&iss=https%3A%2F%2Felsewhere.example");
    assert_eq!(send(&wrong).unwrap().status, 400);
    assert_eq!(provider.token_requests(), 0);
    assert_eq!(send(&format!("{uri}?{no_issuer}")).unwrap().status, 200);
    assert!(attempt.worker.join().unwrap().is_ok());
}

#[test]
fn a_denial_and_provider_errors_stay_distinct_without_an_exchange() {
    let provider = provider();
    for (error, expected) in [
        ("access_denied", Error::Denied), ("invalid_scope", Error::Provider), ("temporarily_unavailable", Error::Provider),
    ] {
        let attempt = start(app(&provider, true), Limits::default(), Ok(()));
        let back = agree(&attempt.opened.recv_timeout(WAIT).unwrap());
        let (uri, query, _) = callback_parts(&back);
        let answer = send(&format!("{uri}?error={error}&error_description=private-text&{}", query.split_once('&').unwrap().1)).unwrap();
        assert_eq!(answer.status, 200);
        let text = std::str::from_utf8(&answer.body).unwrap();
        assert!(!text.contains(error) && !text.contains("private-text"));
        assert_eq!(attempt.worker.join().unwrap().unwrap_err(), expected);
        assert_eq!(provider.token_requests(), 0);
        assert!(socket(uri).is_err());
    }
}

#[test]
fn a_silent_and_an_oversized_request_do_not_stop_a_real_callback() {
    let provider = provider();
    let attempt = start(app(&provider, true), Limits::default(), Ok(()));
    let back = agree(&attempt.opened.recv_timeout(WAIT).unwrap());
    let (uri, _, host) = callback_parts(&back);
    let mut silent = socket(uri).unwrap();
    silent.write_all(b"GET / HTTP/1.1\r\n").unwrap();
    let prefix = format!("GET {PATH} HTTP/1.1\r\nHost: {host}\r\nX-Large: ");
    let large = format!("{prefix}{}", "a".repeat(http::request::MAX_HEAD - prefix.len()));
    assert!(raw(uri, &large).starts_with("HTTP/1.1 431 "));
    assert_eq!(send(&back).unwrap().status, 200);
    assert!(attempt.worker.join().unwrap().is_ok());
    let mut byte = [0; 1];
    assert_eq!(silent.read(&mut byte).unwrap(), 0);
}

#[test]
fn two_sign_ins_cannot_use_each_others_answer() {
    let provider = provider();
    let first = start(app(&provider, true), Limits::default(), Ok(()));
    let second = start(app(&provider, true), Limits::default(), Ok(()));
    let one = agree(&first.opened.recv_timeout(WAIT).unwrap());
    let two = agree(&second.opened.recv_timeout(WAIT).unwrap());
    let (one_uri, one_query, _) = callback_parts(&one);
    let (two_uri, two_query, _) = callback_parts(&two);
    assert_ne!(one_uri, two_uri);
    assert_eq!(send(&format!("{one_uri}?{two_query}")).unwrap().status, 400);
    assert_eq!(send(&format!("{two_uri}?{one_query}")).unwrap().status, 400);
    assert_eq!(provider.token_requests(), 0);
    assert_eq!(send(&one).unwrap().status, 200);
    assert_eq!(send(&two).unwrap().status, 200);
    assert!(first.worker.join().unwrap().is_ok());
    assert!(second.worker.join().unwrap().is_ok());
    assert_eq!(provider.token_requests(), 2);
}

#[test]
fn closing_a_tab_and_cancelling_keeps_the_next_attempt_independent() {
    let provider = provider();
    let first = start(app(&provider, true), Limits::default(), Ok(()));
    let old = agree(&first.opened.recv_timeout(WAIT).unwrap());
    let (old_uri, old_query, _) = callback_parts(&old);
    let browser = socket(old_uri).unwrap();
    browser.shutdown(Shutdown::Both).unwrap();
    let second = start(app(&provider, true), Limits::default(), Ok(()));
    let new = agree(&second.opened.recv_timeout(WAIT).unwrap());
    first.cancel.cancel();
    assert_eq!(first.worker.join().unwrap().unwrap_err(), Error::Cancelled);
    assert!(socket(old_uri).is_err());
    let (uri, _, _) = callback_parts(&new);
    assert_eq!(send(&format!("{uri}?{old_query}")).unwrap().status, 400);
    assert_eq!(send(&new).unwrap().status, 200);
    assert!(second.worker.join().unwrap().is_ok());
    assert_eq!(provider.token_requests(), 1);
}

#[test]
fn launch_failure_closes_the_listener_and_an_expired_attempt_does_not_launch() {
    let provider = provider();
    let failed = start(app(&provider, true), Limits::default(), Err(Error::Browser));
    let address = failed.opened.recv_timeout(WAIT).unwrap();
    let uri = field(address.split_once('?').unwrap().1, "redirect_uri").unwrap();
    assert_eq!(failed.worker.join().unwrap().unwrap_err(), Error::Browser);
    assert!(socket(&uri).is_err());
    let expired = start(app(&provider, true), Limits { lifetime: Duration::ZERO, ..Limits::default() }, Ok(()));
    assert_eq!(expired.worker.join().unwrap().unwrap_err(), Error::TimedOut);
    assert!(matches!(expired.opened.try_recv(), Err(mpsc::TryRecvError::Disconnected)));
    assert_eq!(provider.token_requests(), 0);
}

#[test]
fn a_pending_browser_launch_does_not_hold_the_listener_open_after_cancel() {
    let provider = provider();
    let app = app(&provider, true);
    let cancel = Cancel::new();
    let worker_cancel = cancel.clone();
    let (send, started) = mpsc::channel();
    let (dropped, ended) = mpsc::channel::<()>();
    let worker = thread::spawn(move || {
        desktop::run(&app, certificates::roots(1), &worker_cancel, Limits::default(), move |address: &str| {
            send.send(address.to_string()).unwrap();
            Ok(move || { let _ = &dropped; Ok(()) })
        }, || Ok(NOW))
    });
    let address = started.recv_timeout(WAIT).unwrap();
    let uri = field(address.split_once('?').unwrap().1, "redirect_uri").unwrap();
    cancel.cancel();
    assert_eq!(worker.join().unwrap().unwrap_err(), Error::Cancelled);
    assert_eq!(ended.recv_timeout(WAIT), Err(RecvTimeoutError::Disconnected));
    assert!(socket(&uri).is_err());
    assert_eq!(provider.token_requests(), 0);
}

#[test]
fn ipv6_is_used_if_ipv4_cannot_bind() {
    if TcpListener::bind("[::1]:0").is_err() {
        return;
    }
    let provider = provider();
    let occupied = TcpListener::bind("127.0.0.1:0").unwrap();
    let limits = Limits { ipv4: Some(occupied.local_addr().unwrap()), ..Limits::default() };
    let attempt = start(app(&provider, true), limits, Ok(()));
    let back = agree(&attempt.opened.recv_timeout(WAIT).unwrap());
    assert!(back.starts_with("http://[::1]:"));
    assert_eq!(send(&back).unwrap().status, 200);
    assert!(attempt.worker.join().unwrap().is_ok());
}

#[test]
fn cancelling_during_exchange_discards_the_result() {
    let provider = provider();
    let (entered, exchanging) = mpsc::channel();
    let (resume, wait) = mpsc::channel();
    provider.set(|behaviour| behaviour.token_gate = Some((entered, wait)));
    let attempt = start(app(&provider, true), Limits::default(), Ok(()));
    let back = agree(&attempt.opened.recv_timeout(WAIT).unwrap());
    assert_eq!(send(&back).unwrap().status, 200);
    exchanging.recv_timeout(WAIT).unwrap();
    let (uri, _, _) = callback_parts(&back);
    assert!(socket(uri).is_err());
    attempt.cancel.cancel();
    resume.send(()).unwrap();
    assert_eq!(attempt.worker.join().unwrap().unwrap_err(), Error::Cancelled);
    assert_eq!(provider.token_requests(), 1);
    assert_eq!(provider.key_fetches(), 0);
}

#[test]
fn a_cancelled_callback_does_not_start_an_exchange() {
    struct CancelOnDrop(Cancel);

    impl Drop for CancelOnDrop {
        fn drop(&mut self) {
            self.0.cancel();
        }
    }

    let provider = provider();
    let app = app(&provider, true);
    let cancel = Cancel::new();
    let at_close = CancelOnDrop(cancel.clone());
    let (send_url, opened) = mpsc::channel();
    let worker = thread::spawn(move || {
        desktop::run(&app, certificates::roots(1), &cancel, Limits::default(), move |address: &str| {
            send_url.send(address.to_string()).unwrap();
            Ok(move || { let _ = &at_close; Ok(()) })
        }, || Ok(NOW))
    });
    let back = agree(&opened.recv_timeout(WAIT).unwrap());
    assert_eq!(send(&back).unwrap().status, 200);
    assert_eq!(worker.join().unwrap().unwrap_err(), Error::Cancelled);
    assert_eq!(provider.token_requests(), 0);
}

#[test]
fn a_token_error_gives_no_provider_text() {
    let provider = provider();
    provider.set(|behaviour| behaviour.token = Some((400, r#"{"error":"private-code","error_description":"private-verifier"}"#)));
    let attempt = start(app(&provider, true), Limits::default(), Ok(()));
    let back = agree(&attempt.opened.recv_timeout(WAIT).unwrap());
    assert_eq!(send(&back).unwrap().status, 200);
    let error = attempt.worker.join().unwrap().unwrap_err();
    assert_eq!(error, Error::TokenStatus(400));
    assert!(!format!("{error:?}").contains("private"));
}

#[test]
fn a_non_https_provider_never_reaches_the_opener() {
    let provider = provider();
    let mut app = app(&provider, true);
    app.provider.authorization_endpoint = app.provider.authorization_endpoint.replacen("https://", "http://", 1);
    let attempt = start(app, Limits::default(), Ok(()));
    assert!(matches!(attempt.worker.join().unwrap(), Err(Error::Settings(_))));
    assert!(matches!(attempt.opened.try_recv(), Err(mpsc::TryRecvError::Disconnected)));
    assert_eq!(provider.token_requests(), 0);
}

#[test]
#[cfg(not(windows))]
fn the_launcher_gets_one_https_argument() {
    use desktop::browser::command;

    let address = "https://login.example/authorize?client_id=abc&state=xyz";
    let launch = command(address).unwrap();
    #[cfg(target_os = "macos")]
    let (program, argument) = ("/usr/bin/open", "-u");
    #[cfg(target_os = "linux")]
    let (program, argument) = ("/usr/bin/gio", "open");
    assert_eq!(launch.get_program().to_str(), Some(program));
    let mut args = launch.get_args();
    assert_eq!(args.next().unwrap().to_str(), Some(argument));
    assert_eq!(args.next().unwrap().to_str(), Some(address));
    assert!(args.next().is_none());
    assert!(command("-h").is_err());
    assert!(command("http://127.0.0.1:8080").is_err());
}

#[test]
fn the_provider_rejects_a_bad_verifier_and_the_app_rejects_bad_id_tokens() {
    let provider = provider();
    for fault in ["verifier", "signature", "nonce"] {
        provider.set(|behaviour| {
            behaviour.signs = if fault == "signature" { (8, "") } else { (7, "k1") };
            behaviour.claims = if fault == "nonce" { (r#""nonce":""#, r#""nonce":"wrong"#) } else { ("", "") };
        });
        let attempt = start(app(&provider, true), Limits::default(), Ok(()));
        let back = agree(&attempt.opened.recv_timeout(WAIT).unwrap());
        if fault == "verifier" {
            lock(&provider.inside.given).last_mut().unwrap().challenge = Some("wrong challenge".to_string());
        }
        assert_eq!(send(&back).unwrap().status, 200);
        assert_eq!(attempt.worker.join().unwrap().unwrap_err(), match fault {
            "nonce" => Error::IdToken(auth::id_token::Failure::Nonce),
            "signature" => Error::IdToken(auth::id_token::Failure::BadSignature),
            _ => Error::TokenStatus(400),
        });
    }
}

const GOOGLE_ISSUER: &str = "https://accounts.google.com";
const GOOGLE_REDIRECT_ISSUER: &str = "https%3A%2F%2Faccounts.google.com";

fn google_app(provider: &Provider) -> App {
    let discovery_url = auth::discovery::url(&provider.inside.issuer).unwrap();
    let response = send(&discovery_url).unwrap();
    assert_eq!(response.status, 200);
    let document = auth::discovery::read(std::str::from_utf8(&response.body).unwrap(), GOOGLE_ISSUER).unwrap();
    assert!(document.pkce_s256 && document.iss_parameter);
    let mut app = app(provider, true);
    app.scope = "openid email profile".to_string();
    app.provider = Registration {
        issuer: document.issuer,
        authorization_endpoint: document.authorization_endpoint,
        token_endpoint: document.token_endpoint,
        jwks_uri: document.jwks_uri,
        issuer_in_response: document.iss_parameter,
    };
    app
}

fn google_callback(attempt: &Attempt) -> String {
    let back = agree(&attempt.opened.recv_timeout(WAIT).unwrap());
    let (address, _) = back.rsplit_once("&iss=").unwrap();
    format!("{address}&iss={GOOGLE_REDIRECT_ISSUER}")
}

#[test]
fn a_google_shaped_provider_uses_the_desktop_opener_and_configured_issuer() {
    use auth::id_token::Failure;

    let provider = provider();
    // The endpoints and signing key are local fixtures. The published discovery fields are retained.
    let document = super::known::GOOGLE
        .replace(r#""issuer":"{at}""#, r#""issuer":"https://accounts.google.com""#)
        .replace(r#""RS256""#, r#""RS256","ES256""#);
    provider.set(|behaviour| {
        behaviour.scope = "openid email profile";
        behaviour.documents = Some((200, document));
    });

    const NONCE: &str = r#""nonce":""#;
    const PRESENTER: &str = r#""azp":"the app","nonce":""#;
    const AUDIENCE: &str = r#""aud":"the app""#;
    for (issuer, claims, fault) in [
        (GOOGLE_ISSUER, (NONCE, PRESENTER), None),
        ("accounts.google.com", (NONCE, PRESENTER), Some(Failure::Issuer)),
        (GOOGLE_ISSUER, (AUDIENCE, r#""aud":"another app","azp":"the app""#), Some(Failure::Audience)),
        (GOOGLE_ISSUER, (NONCE, r#""azp":"another app","nonce":""#), Some(Failure::Audience)),
        (GOOGLE_ISSUER, (NONCE, r#""azp":"the app","nonce":"wrong-"#), Some(Failure::Nonce)),
    ] {
        provider.set(|behaviour| {
            behaviour.token_issuer = Some(issuer);
            behaviour.claims = claims;
        });
        let count = provider.token_requests();
        let attempt = start(google_app(&provider), Limits::default(), Ok(()));
        let back = google_callback(&attempt);
        let (uri, query, _) = callback_parts(&back);
        if fault.is_none() {
            let code = field(query, "code").unwrap();
            let wrong = format!("{uri}?code={code}&state=wrong&iss={GOOGLE_REDIRECT_ISSUER}");
            assert_eq!(send(&wrong).unwrap().status, 400);
            assert_eq!(provider.token_requests(), count);
        }
        assert_eq!(send(&back).unwrap().status, 200);
        let answer = attempt.worker.join().unwrap();
        match fault {
            Some(failure) => assert_eq!(answer.unwrap_err(), Error::IdToken(failure)),
            None => assert_eq!(answer.unwrap().id.issuer(), GOOGLE_ISSUER),
        }
        assert!(send(&back).is_err());
        assert_eq!(provider.token_requests(), count + 1);
    }

    let count = provider.token_requests();
    let denied = start(google_app(&provider), Limits::default(), Ok(()));
    let back = google_callback(&denied);
    let (uri, query, _) = callback_parts(&back);
    let (_, state_and_issuer) = query.split_once('&').unwrap();
    assert_eq!(send(&format!("{uri}?error=access_denied&{state_and_issuer}")).unwrap().status, 200);
    assert_eq!(denied.worker.join().unwrap().unwrap_err(), Error::Denied);

    let cancelled = start(google_app(&provider), Limits::default(), Ok(()));
    let late = google_callback(&cancelled);
    cancelled.cancel.cancel();
    assert_eq!(cancelled.worker.join().unwrap().unwrap_err(), Error::Cancelled);
    assert!(send(&late).is_err());
    assert_eq!(provider.token_requests(), count);
}
