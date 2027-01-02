//! The properties the module docs claim.
//!
//! The strings to sign are compared with the examples of Microsoft's "Authorize
//! with Shared Key" page, which gives no key. The signatures here were computed
//! from that page's rules by a second implementation, under a made-up key.
//! The operations run against a scripted fake server over loopback.

use crate::error::{Error, ServerError};
use crate::shared_key::{self, Key, Request};
use crate::store::{Config, MAX_BODY, MAX_NAME, Store};
use crate::{base64, sas};
use client::{Options, Roots};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::thread::JoinHandle;

/// Base64 of "open rattle: a key for tests only".
const KEY: &str = "b3BlbiByYXR0bGU6IGEga2V5IGZvciB0ZXN0cyBvbmx5";

/// Friday, 26 June 2015, 23:39:12 GMT.
const NOW: i64 = 1_435_361_952;

fn config(endpoint: &str) -> Config {
    Config {
        endpoint: endpoint.to_string(),
        account: "myaccount".to_string(),
        key: Key::from_base64(KEY).unwrap(),
        container: "photos".to_string(),
    }
}

/// Accepts one connection, reads the request, sends `answer` and closes. The
/// handle gives back the request.
fn fake_server(answer: &'static str) -> (SocketAddr, JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let thread = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut byte = [0u8; 1];
        while !request.ends_with(b"\r\n\r\n") {
            stream.read_exact(&mut byte).unwrap();
            request.push(byte[0]);
        }
        let head = String::from_utf8_lossy(&request).to_lowercase();
        let length = head
            .split("content-length: ")
            .nth(1)
            .and_then(|rest| rest.split("\r\n").next())
            .map_or(0, |n| n.parse::<usize>().unwrap());
        let mut body = vec![0; length];
        stream.read_exact(&mut body).unwrap();
        request.extend_from_slice(&body);
        stream.write_all(answer.as_bytes()).unwrap();
        String::from_utf8(request).unwrap()
    });
    (address, thread)
}

#[test]
fn base64_writes_the_vectors_of_rfc_4648() {
    let vectors = [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ];
    for (bytes, text) in vectors {
        assert_eq!(base64::encode(bytes.as_bytes()), text);
        assert_eq!(base64::decode(text), Some(bytes.as_bytes().to_vec()));
    }
    let all: Vec<u8> = (0..=255).collect();
    assert_eq!(base64::decode(&base64::encode(&all)), Some(all));
}

#[test]
fn base64_takes_one_way_to_write_bytes() {
    for bad in ["Zg", "Zg=", "Zh==", "Zm9=", "Z===", "====", "Zg=a", "Zm9v\n", "Zm 9", "Zm-_"] {
        assert_eq!(base64::decode(bad), None, "{bad:?}");
    }
}

#[test]
fn a_key_is_base64_and_is_never_printed() {
    assert!(Key::from_base64("").is_none());
    assert!(Key::from_base64("not base64").is_none());
    let printed = format!("{:?}", Store::new(config("http://127.0.0.1:1")).unwrap());
    assert!(printed.contains("redacted"));
    assert!(!printed.contains(KEY) && !printed.contains("open rattle") && !printed.contains("111, 112"), "{printed}");
}

fn string_of(method: &str, query: &[(&str, &str)]) -> String {
    let ms_headers = [("x-ms-version", "2015-02-21"), ("x-ms-date", "Fri, 26 Jun 2015 23:39:12 GMT")];
    let request = Request { method, path: "/mycontainer", query, length: 0, content_type: "", ms_headers: &ms_headers };
    shared_key::string_to_sign("myaccount", &request)
}

#[test]
fn the_string_to_sign_is_that_of_the_documented_examples() {
    let empty = "\n\n\n\n\n\n\n\n\n\n\n\n";
    let ms = "x-ms-date:Fri, 26 Jun 2015 23:39:12 GMT\nx-ms-version:2015-02-21\n";
    let metadata = [("restype", "container"), ("comp", "metadata"), ("timeout", "20")];
    assert_eq!(
        string_of("GET", &metadata),
        format!("GET{empty}{ms}/myaccount/mycontainer\ncomp:metadata\nrestype:container\ntimeout:20")
    );
    assert_eq!(
        string_of("PUT", &[("restype", "container"), ("timeout", "30")]),
        format!("PUT{empty}{ms}/myaccount/mycontainer\nrestype:container\ntimeout:30")
    );
    let list = [
        ("restype", "container"),
        ("comp", "list"),
        ("include", "snapshots"),
        ("include", "metadata"),
        ("include", "uncommittedblobs"),
    ];
    let resource = "/myaccount/mycontainer\ncomp:list\ninclude:metadata,snapshots,uncommittedblobs\nrestype:container";
    assert_eq!(string_of("GET", &list), format!("GET{empty}{ms}{resource}"));
}

#[test]
fn a_put_sends_a_block_blob_that_is_signed() {
    let (address, server) = fake_server("HTTP/1.1 201 Created\r\nContent-Length: 0\r\n\r\n");
    let store = Store::new(config(&format!("http://{address}/"))).unwrap();
    store.put("a b/é.txt", b"hello", "text/plain", NOW).unwrap();
    let sent = server.join().unwrap();
    assert!(sent.starts_with("PUT /photos/a%20b/%C3%A9.txt HTTP/1.1\r\n"), "{sent}");
    for line in [
        "x-ms-date: Fri, 26 Jun 2015 23:39:12 GMT",
        "x-ms-version: 2020-12-06",
        "x-ms-blob-type: BlockBlob",
        "Content-Type: text/plain",
        "Content-Length: 5",
        "Authorization: SharedKey myaccount:XW9xJ5c76OFJpdSfczlMyQT8QUBpEf89zVg0cUuTc0I=",
    ] {
        assert!(sent.contains(&format!("\r\n{line}\r\n")), "no `{line}` in {sent}");
    }
    assert!(sent.ends_with("\r\n\r\nhello"));
}

#[test]
fn an_emulator_has_the_account_twice_in_what_is_signed() {
    let (address, server) = fake_server("HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\ncat");
    let mut config = config(&format!("http://{address}/devstoreaccount1"));
    config.account = "devstoreaccount1".to_string();
    let store = Store::new(config).unwrap();
    assert_eq!(store.get("cat.jpg", NOW).unwrap(), b"cat");
    let sent = server.join().unwrap();
    assert!(sent.starts_with("GET /devstoreaccount1/photos/cat.jpg HTTP/1.1\r\n"), "{sent}");
    let line = "\r\nAuthorization: SharedKey devstoreaccount1:F+m0LjWxCNz0tiiTg1ael06j8w+4zF/jzlu8kI9PKs8=\r\n";
    assert!(sent.contains(line), "{sent}");
    assert!(!sent.contains("x-ms-blob-type") && !sent.contains("Content-Length"), "{sent}");
}

#[test]
fn head_gives_the_headers_and_delete_succeeds_on_202() {
    let (address, server) = fake_server("HTTP/1.1 200 OK\r\nContent-Length: 7\r\nETag: \"abc\"\r\n\r\n");
    let store = Store::new(config(&format!("http://{address}"))).unwrap();
    let headers = store.head("cat.jpg", NOW).unwrap();
    assert!(headers.iter().any(|(name, value)| name == "ETag" && value == "\"abc\""));
    assert!(server.join().unwrap().starts_with("HEAD /photos/cat.jpg HTTP/1.1\r\n"));

    let (address, server) = fake_server("HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\n\r\n");
    let store = Store::new(config(&format!("http://{address}"))).unwrap();
    store.delete("cat.jpg", NOW).unwrap();
    assert!(server.join().unwrap().starts_with("DELETE /photos/cat.jpg HTTP/1.1\r\n"));
}

fn refused(answer: &'static str) -> Error {
    let (address, server) = fake_server(answer);
    let store = Store::new(config(&format!("http://{address}"))).unwrap();
    let error = store.get("cat.jpg", NOW).unwrap_err();
    server.join().unwrap();
    error
}

#[test]
fn a_refusal_has_the_status_and_the_code() {
    let from_header = refused("HTTP/1.1 404 Not Found\r\nx-ms-error-code: BlobNotFound\r\nContent-Length: 0\r\n\r\n");
    assert_eq!(from_header, Error::Server(ServerError { status: 404, code: "BlobNotFound".to_string() }));
    let from_body = refused(
        "HTTP/1.1 403 Forbidden\r\nContent-Length: 49\r\n\r\n<Error><Code>AuthenticationFailed</Code></Error>\n",
    );
    assert_eq!(from_body, Error::Server(ServerError { status: 403, code: "AuthenticationFailed".to_string() }));
    let without = refused("HTTP/1.1 500 Oops\r\nContent-Length: 6\r\n\r\n<Code>");
    assert_eq!(without.to_string(), "server returned status 500");
}

#[test]
fn names_that_could_reach_another_blob_are_refused_before_anything_is_sent() {
    // Nothing listens on port 1, so what is sent fails as `Client`.
    let store = Store::new(config("http://127.0.0.1:1")).unwrap();
    for name in ["", "..", "a/../b", "./a", "a//b", "/a", "a/", "a\r\nb", "a\0"] {
        assert!(matches!(store.get(name, NOW), Err(Error::BadName(_))), "{name:?}");
        assert!(matches!(store.link(name, NOW, 60), Err(Error::BadName(_))), "{name:?}");
    }
    let long = "a".repeat(MAX_NAME + 1);
    assert!(matches!(store.delete(&long, NOW), Err(Error::TooLarge(_))));
    let body = vec![0; MAX_BODY + 1];
    assert!(matches!(store.put("big", &body, "", NOW), Err(Error::TooLarge(_))));
    for content_type in ["a\r\nx-ms-copy-source: b", " text/plain", "text/plain ", "é"] {
        assert_eq!(store.put("a", b"", content_type, NOW), Err(Error::BadContentType), "{content_type:?}");
    }
    for now in [-1, i64::MAX] {
        assert!(matches!(store.get("a", now), Err(Error::BadTime(_))), "{now}");
    }
    assert!(matches!(store.get("a?b=c#d", NOW), Err(Error::Client(_))));
}

#[test]
fn a_configuration_that_cannot_work_is_refused() {
    for endpoint in ["", "127.0.0.1:1", "ftp://host", "http://", "http:///a", "http://host?a=b", "http://host/a b"] {
        assert!(matches!(Store::new(config(endpoint)), Err(Error::BadConfig(_))), "{endpoint:?}");
    }
    for account in ["", "ab", "My", "a/b", "abc-def", &"a".repeat(25)] {
        let mut config = config("https://host");
        config.account = account.to_string();
        assert!(matches!(Store::new(config), Err(Error::BadConfig(_))), "{account:?}");
    }
    for container in ["", "ab", "Photos", "a/b", "-ab", "ab-", "a--b", "..", "$other", &"a".repeat(64)] {
        let mut config = config("https://host");
        config.container = container.to_string();
        assert!(matches!(Store::new(config), Err(Error::BadName(_))), "{container:?}");
    }
    let mut config = config("https://host");
    config.container = "$web".to_string();
    assert!(Store::new(config).is_ok());
}

#[test]
fn plain_http_is_for_a_loopback_host_only() {
    for endpoint in [
        "http://myaccount.blob.core.windows.net",
        "http://10.0.0.5:10000/myaccount",
        "http://0.0.0.0:10000",
        "http://localhost.example.com",
        "http://127.0.0.1.example.com",
        "http://[2001:db8::1]",
    ] {
        assert!(matches!(Store::new(config(endpoint)), Err(Error::BadConfig(_))), "{endpoint:?}");
    }
    for endpoint in ["http://localhost:10000", "http://127.0.0.2", "http://[::1]:10000/a", "https://10.0.0.5"] {
        assert!(Store::new(config(endpoint)).is_ok(), "{endpoint:?}");
    }
}

#[test]
fn an_https_endpoint_gets_tls_and_no_request_in_the_clear() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!("https://{}", listener.local_addr().unwrap());

    // Without roots to trust, nothing is even connected.
    listener.set_nonblocking(true).unwrap();
    let error = Store::new(config(&endpoint)).unwrap().get("cat.jpg", NOW).unwrap_err();
    assert!(matches!(error, Error::Client(why) if why.contains("Options.tls")), "{error}");
    assert!(listener.accept().is_err());
    listener.set_nonblocking(false).unwrap();

    // With them, the first bytes are a TLS handshake record, and the peer
    // that doesn't answer it gets nothing else.
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut received = vec![0; 5];
        stream.read_exact(&mut received).unwrap();
        let mut record = vec![0; usize::from(u16::from_be_bytes([received[3], received[4]]))];
        stream.read_exact(&mut record).unwrap();
        received.extend(record);
        stream.shutdown(std::net::Shutdown::Write).unwrap();
        let _ = stream.read_to_end(&mut received);
        received
    });
    let options = Options { tls: Some(Arc::new(Roots::new())), ..Options::default() };
    let store = Store::with_options(config(&endpoint), options).unwrap();
    assert!(matches!(store.put("cat.jpg", b"a cat", "image/jpeg", NOW), Err(Error::Client(_))));
    let received = server.join().unwrap();
    assert_eq!(&received[..2], &[0x16, 0x03]);
    let text = String::from_utf8_lossy(&received);
    assert!(!text.contains("SharedKey") && !text.contains("x-ms-") && !text.contains("a cat"), "{text}");
}

#[test]
fn a_link_reads_one_blob_until_its_end() {
    assert_eq!(
        sas::string_to_sign("myaccount", "photos", "a b.txt", "2015-06-26T23:49:12Z", "https"),
        "r\n\n2015-06-26T23:49:12Z\n/blob/myaccount/photos/a b.txt\n\n\nhttps\n2020-12-06\nb\n\n\n\n\n\n\n"
    );
    let store = Store::new(config("https://myaccount.blob.core.windows.net")).unwrap();
    assert_eq!(
        store.link("a b.txt", NOW, 600).unwrap(),
        "https://myaccount.blob.core.windows.net/photos/a%20b.txt?sv=2020-12-06&se=2015-06-26T23%3A49%3A12Z&sr=b\
         &sp=r&spr=https&sig=ueSRDzp0qcpMma6n8arXC1q3FGnARLXkwpQBUI5S7xg%3D"
    );
    let plain = Store::new(config("http://127.0.0.1:10000/myaccount")).unwrap().link("a", NOW, 1).unwrap();
    assert!(plain.starts_with("http://127.0.0.1:10000/myaccount/photos/a?sv="), "{plain}");
    assert!(!plain.contains("spr="), "{plain}");
    for seconds in [0, 7 * 24 * 60 * 60 + 1] {
        assert!(matches!(store.link("a", NOW, seconds), Err(Error::BadTime(_))), "{seconds}");
    }
}
