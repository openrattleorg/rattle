//! The properties `compress` claims, with the layer called directly and over
//! a whole router.

use crate::Layer;
use crate::compress::Gzip;
use http::request::{Parsed, parse};
use http::response::Response;
use server::{Call, Handler};

const PAGE: &str = "<li class=\"item\">hello, world</li>\n";

fn page() -> String {
    PAGE.repeat(20)
}

fn answer(status: u16, content_type: &str, body: &str, extra: &[(&str, &str)]) -> Handler {
    let (content_type, body) = (content_type.to_string(), body.to_string());
    let extra: Vec<(String, String)> = extra.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect();
    Box::new(move |_: &Call| {
        let mut r = Response::new(status);
        r.body = body.clone().into_bytes();
        if !content_type.is_empty() {
            r = r.header("Content-Type", &content_type).unwrap();
        }
        for (n, v) in &extra {
            r = r.header(n, v).unwrap();
        }
        r
    })
}

fn send(handler: &Handler, accept: Option<&str>) -> Response {
    let line = accept.map(|a| format!("Accept-Encoding: {a}\r\n")).unwrap_or_default();
    let raw = format!("GET /x HTTP/1.1\r\nHost: a\r\n{line}\r\n");
    let Ok(Parsed::Done(request, _)) = parse(raw.as_bytes()) else { panic!("not a request") };
    handler(&Call { request: &request, params: Vec::new(), body: b"", peer: None })
}

fn get<'a>(r: &'a Response, name: &str) -> Option<&'a str> {
    r.headers().iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
}

fn gzipped(r: &Response) -> bool {
    get(r, "content-encoding") == Some("gzip")
}

#[test]
fn text_is_compressed_for_a_client_that_accepts_gzip() {
    let handler = Gzip::new().wrap(answer(200, "text/html; charset=utf-8", &page(), &[]));
    let r = send(&handler, Some("gzip, deflate, br"));
    assert!(gzipped(&r));
    assert_eq!(get(&r, "vary"), Some("Accept-Encoding"));
    assert_eq!(get(&r, "content-type"), Some("text/html; charset=utf-8"));
    assert!(r.body.len() < page().len() / 5);
    assert_eq!(compress::gunzip(&r.body, 1 << 20).unwrap(), page().into_bytes());
    // The length sent is that of the gzip body.
    let head = String::from_utf8_lossy(&r.to_head_bytes()).to_string();
    assert!(head.contains(&format!("Content-Length: {}\r\n", r.body.len())), "{head}");
}

#[test]
fn accept_encoding_weights_are_read() {
    let handler = Gzip::new().wrap(answer(200, "application/json", &page(), &[]));
    let cases = [
        (None, false),
        (Some(""), false),
        (Some("identity"), false),
        (Some("br"), false),
        (Some("gzip"), true),
        (Some("GZIP"), true),
        (Some("x-gzip"), true),
        (Some("gzip;q=0.5"), true),
        (Some("gzip; q=1"), true),
        (Some("gzip;q=0"), false),
        (Some("gzip;q=0.000"), false),
        (Some("gzip;q=nope"), false),
        (Some("gzip;q=2"), false),
        (Some("*"), true),
        (Some("*;q=0"), false),
        (Some("gzip;q=0, *"), false),
        (Some("*, gzip;q=0"), false),
        (Some("*;q=0, gzip"), true),
        (Some("br;q=1, gzip;q=0.1"), true),
    ];
    for (accept, want) in cases {
        let r = send(&handler, accept);
        assert_eq!(gzipped(&r), want, "Accept-Encoding: {accept:?}");
        assert_eq!(get(&r, "vary"), Some("Accept-Encoding"), "{accept:?}");
        if !want {
            assert_eq!(r.body, page().into_bytes());
        }
    }
}

#[test]
fn only_bodies_worth_it_are_compressed() {
    let small = "x".repeat(255);
    let page = page();
    let skip: [(&str, u16, &str, &str, &[(&str, &str)]); 7] = [
        ("an image", 200, "image/png", &page, &[]),
        ("no type", 200, "", &page, &[]),
        ("a small body", 200, "text/plain", &small, &[]),
        ("already encoded", 200, "text/plain", &page, &[("Content-Encoding", "br")]),
        ("a range", 206, "text/plain", &page, &[("Content-Range", "bytes 0-9/100")]),
        ("a 304", 304, "text/plain", &page, &[]),
        ("a 204", 204, "text/plain", &page, &[]),
    ];
    for (what, status, content_type, body, extra) in skip {
        let r = send(&Gzip::new().wrap(answer(status, content_type, body, extra)), Some("gzip"));
        assert!(!gzipped(&r), "{what}");
        assert_eq!(get(&r, "vary"), None, "{what}: no Vary when the answer cannot change");
    }
    // 256 bytes is enough, and min_size moves the line.
    let at = "x".repeat(256);
    assert!(gzipped(&send(&Gzip::new().wrap(answer(200, "text/plain", &at, &[])), Some("gzip"))));
    assert!(!gzipped(&send(&Gzip::new().min_size(257).wrap(answer(200, "text/plain", &at, &[])), Some("gzip"))));
    // A body that does not get shorter is sent as it was, still with Vary.
    let mut x = 1u32;
    let noise: String = (0..2000)
        .map(|_| {
            x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            char::from(b'!' + ((x >> 16) % 94) as u8)
        })
        .collect();
    let r = send(&Gzip::new().min_size(16).wrap(answer(200, "text/plain", &noise, &[])), Some("gzip"));
    assert!(!gzipped(&r) || r.body.len() < noise.len());
    for t in ["text/css", "application/javascript", "image/svg+xml", "application/ld+json", "application/wasm"] {
        assert!(gzipped(&send(&Gzip::new().wrap(answer(200, t, &page, &[])), Some("gzip"))), "{t}");
    }
}

#[test]
fn a_streamed_body_passes_as_it_is() {
    let pieces: Handler = Box::new(|_: &Call| {
        Response::streaming(200, vec![Ok(page().into_bytes())].into_iter())
            .header("Content-Type", "text/plain")
            .unwrap()
    });
    let r = send(&Gzip::new().wrap(pieces), Some("gzip"));
    assert!(r.is_streamed());
    assert!(!gzipped(&r));
    assert_eq!(r.next_piece().unwrap().unwrap(), page().into_bytes());
}

#[test]
fn a_strong_etag_is_made_weak_and_vary_is_kept() {
    let extra = [("ETag", "\"v1\""), ("Vary", "Origin"), ("Cache-Control", "max-age=60")];
    let r = send(&Gzip::new().wrap(answer(200, "text/plain", &page(), &extra)), Some("gzip"));
    assert!(gzipped(&r));
    assert_eq!(get(&r, "etag"), Some("W/\"v1\""));
    assert_eq!(get(&r, "cache-control"), Some("max-age=60"));
    let vary: Vec<&str> = r.headers().iter().filter(|(n, _)| n == "Vary").map(|(_, v)| v.as_str()).collect();
    assert_eq!(vary, ["Origin", "Accept-Encoding"]);
    // Uncompressed, the strong tag stays.
    let plain = send(&Gzip::new().wrap(answer(200, "text/plain", &page(), &extra)), None);
    assert_eq!(get(&plain, "etag"), Some("\"v1\""));
    // A weak tag stays as it was.
    let weak = send(&Gzip::new().wrap(answer(200, "text/plain", &page(), &[("ETag", "W/\"v2\"")])), Some("gzip"));
    assert_eq!(get(&weak, "etag"), Some("W/\"v2\""));
}
