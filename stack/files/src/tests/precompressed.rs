//! `Files::precompressed(true)`: a compressed file beside the original is
//! sent in its place, chosen by `Accept-Encoding`, with an `ETag`, ranges and
//! conditions of its own.

use super::{body, fetch, field_of, get, header, make_old, request, start, symlink, Dir, Files};
use crate::plan::choose_form;
use http::response::Response;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, UNIX_EPOCH};

const PLAIN: &[u8] = b"export const x = 1;";
// No real compressed bytes: they are sent as they are, whatever they hold.
const BR: &[u8] = b"br: 0123456";
const GZ: &[u8] = b"gzip: 0123456";

/// The day of `make_old`, in seconds.
const OLD: u64 = 1_577_836_800;

fn set_time(path: &PathBuf, secs: u64, nanos: u32) {
    let file = fs::OpenOptions::new().write(true).open(path).unwrap();
    file.set_modified(UNIX_EPOCH + Duration::new(secs, nanos)).unwrap();
}

/// `site/app.js` and both forms, all of the same time, as `gzip` leaves them.
fn app() -> Dir {
    let dir = Dir::new();
    for (name, content) in [("site/app.js", PLAIN), ("site/app.js.br", BR), ("site/app.js.gz", GZ)] {
        make_old(&dir.write(name, content));
    }
    dir
}

fn ask(files: &Files, method: &str, path: &str, headers: &[(&str, &str)]) -> Response {
    files.respond(&request(method, path, headers))
}

/// The answer for `/app.js` to an `Accept-Encoding`.
fn accepting(files: &Files, accept: &str) -> Response {
    ask(files, "GET", "/app.js", &[("Accept-Encoding", accept)])
}

fn etag(response: &Response) -> String {
    field_of(response, "ETag").expect("an ETag").to_string()
}

#[test]
fn a_compressed_file_is_not_used_unless_it_is_turned_on() {
    let dir = app();
    let response = accepting(&dir.site(), "br, gzip");
    assert_eq!((response.status, body(&response).as_slice()), (200, PLAIN));
    assert_eq!((field_of(&response, "Content-Encoding"), field_of(&response, "Vary")), (None, None));
    // The fields of a part, and their order, are those of a folder that never heard of forms.
    let part = ask(&dir.site(), "GET", "/app.js", &[("Accept-Encoding", "br"), ("Range", "bytes=0-1")]);
    let names: Vec<&str> = part.headers().iter().map(|(name, _)| name.as_str()).collect();
    assert!(names.starts_with(&["ETag", "Last-Modified", "Content-Range", "Content-Type", "X-Content-Type-Options", "Accept-Ranges"]), "{names:?}");
}

#[test]
fn choose_form_ranks_available_codings_and_can_keep_the_original() {
    let choose = |accept, forms: &[&'static str]| {
        choose_form(&request("GET", "/app.js", &[("Accept-Encoding", accept)]), forms)
    };
    let forms = ["gzip", "br"];
    // Equal weights follow the form order, not the order of the field.
    assert_eq!(choose("br, gzip", &forms), Some("gzip"));
    assert_eq!(choose("br", &[]), None);
}

#[test]
fn accept_encoding_chooses_the_form_and_every_answer_says_vary() {
    let dir = app();
    let files = dir.site().precompressed(true);
    let sent = |response: &Response, want: Option<&str>, asked: &str| {
        let bytes = match want {
            Some("br") => BR,
            Some(_) => GZ,
            None => PLAIN,
        };
        assert_eq!((response.status, field_of(response, "Content-Encoding")), (200, want), "{asked}");
        assert_eq!(response.promised_length(), Some(bytes.len() as u64), "{asked}");
        assert_eq!(body(response), bytes, "{asked}");
        assert_eq!(field_of(response, "Content-Type"), Some("text/javascript; charset=utf-8"), "{asked}");
        assert_eq!(field_of(response, "Vary"), Some("Accept-Encoding"), "{asked}");
    };
    sent(&get(&files, "/app.js"), None, "no field");
    for (accept, want) in [
        // An empty field asks for no coding, and one that cannot be read says nothing.
        ("", None),
        ("gzip;q=2", None),
        // One form, the other, both.
        ("gzip", Some("gzip")),
        ("GZIP", Some("gzip")),
        ("br", Some("br")),
        ("gzip, deflate, br, zstd", Some("br")),
        ("deflate, zstd", None),
        // The weights decide before the order here does.
        ("gzip, br;q=0.9", Some("gzip")),
        ("gzip;q=0.1, br;q=0.2", Some("br")),
        ("gzip;q=0.001", Some("gzip")),
        // q=0 refuses, and `*` is every coding that is not named.
        ("gzip;q=0", None),
        ("gzip;q=0, br;q=0.0", None),
        ("br;q=0, gzip", Some("gzip")),
        ("br;q=0, *", Some("gzip")),
        ("*", Some("br")),
        ("*;q=0", None),
        // The original when it is preferred, and also when it is refused and nothing else is left.
        ("identity, gzip;q=0.5", None),
        ("identity, gzip", Some("gzip")),
        ("identity;q=0, gzip", Some("gzip")),
        ("identity;q=0", None),
    ] {
        sent(&accepting(&files, accept), want, accept);
    }
    // Two lines are one list.
    let two = ask(&files, "GET", "/app.js", &[("Accept-Encoding", "br;q=0.5"), ("accept-encoding", "gzip")]);
    sent(&two, Some("gzip"), "two lines");
    // With one form only, that form.
    fs::remove_file(dir.0.join("site/app.js.br")).unwrap();
    sent(&accepting(&files, "br, gzip"), Some("gzip"), "no br");
    sent(&accepting(&files, "br"), None, "no br");
    // With none, nothing depends on the field.
    fs::remove_file(dir.0.join("site/app.js.gz")).unwrap();
    let alone = accepting(&files, "br, gzip");
    assert_eq!((body(&alone).as_slice(), field_of(&alone, "Vary")), (PLAIN, None));
}

#[test]
fn a_compressed_file_older_than_its_original_is_not_used() {
    let dir = app();
    let files = dir.site().precompressed(true);
    let (br, gz) = (dir.0.join("site/app.js.br"), dir.0.join("site/app.js.gz"));
    set_time(&br, OLD - 1, 0);
    let response = accepting(&files, "br, gzip");
    assert_eq!((field_of(&response, "Content-Encoding"), body(&response).as_slice()), (Some("gzip"), GZ));
    set_time(&gz, OLD - 1, 0);
    let response = accepting(&files, "br, gzip");
    assert_eq!((field_of(&response, "Content-Encoding"), body(&response).as_slice()), (None, PLAIN));
    assert_eq!(field_of(&response, "Vary"), None);
    // One made later than the original, as a build does it. Its tag and date are of its own time.
    // Windows keeps times in steps of 100 nanoseconds.
    set_time(&br, OLD + 1, 100);
    let response = accepting(&files, "br, gzip");
    assert_eq!((body(&response).as_slice(), etag(&response).as_str()), (BR, "\"b-5e0be101-64-br\""));
    assert_eq!(field_of(&response, "Last-Modified"), Some("Wed, 01 Jan 2020 00:00:01 GMT"));
}

#[test]
fn a_time_that_was_cut_to_whole_seconds_is_not_older() {
    let dir = app();
    let files = dir.site().precompressed(true);
    set_time(&dir.0.join("site/app.js"), OLD, 286_445_165);
    // Some builds of `pigz` and `brotli` leave out the nanoseconds of the original.
    assert_eq!(body(&accepting(&files, "br")), BR);
    // A whole second less is older, whatever its nanoseconds are.
    set_time(&dir.0.join("site/app.js.br"), OLD - 1, 999_999_999);
    assert_eq!(body(&accepting(&files, "br")), PLAIN);
}

#[test]
fn a_time_before_1970_is_compared_as_it_is_and_sent_as_1970() {
    let dir = app();
    let files = dir.site().precompressed(true);
    let before = |name: &str, millis: u64| {
        let path = dir.0.join(name);
        let time = UNIX_EPOCH - Duration::from_millis(millis);
        fs::OpenOptions::new().write(true).open(&path).unwrap().set_modified(time).unwrap();
        fs::metadata(&path).unwrap().modified().unwrap() == time
    };
    if !before("site/app.js", 10_000) {
        return; // this file system has no such time
    }
    // Half a second earlier is in the second before, and half a second later in the same one.
    for (millis, want) in [(20_000, PLAIN), (10_500, PLAIN), (10_000, BR), (9_500, BR)] {
        assert!(before("site/app.js.br", millis));
        let response = accepting(&files, "br");
        assert_eq!(body(&response), want, "{millis}");
        assert_eq!(field_of(&response, "Last-Modified"), Some("Thu, 01 Jan 1970 00:00:00 GMT"), "{millis}");
    }
    assert_eq!(etag(&accepting(&files, "identity")), "\"13-0-0\"");
}

#[test]
fn each_form_has_its_own_etag_and_the_conditions_are_about_the_form_that_is_sent() {
    let dir = app();
    // The same length and time everywhere: only the coding tells the forms apart.
    for name in ["site/app.js.br", "site/app.js.gz"] {
        make_old(&dir.write(name, &vec![b'x'; PLAIN.len()]));
    }
    let files = dir.site().precompressed(true);
    let (plain, br, gzip) = (etag(&accepting(&files, "")), etag(&accepting(&files, "br")), etag(&accepting(&files, "gzip")));
    assert!(plain != br && br != gzip && gzip != plain, "{plain} {br} {gzip}");
    assert_eq!(plain, etag(&get(&dir.site(), "/app.js")), "the tag of the original is the one it always had");

    let conditional = |accept, name, tag: &str| ask(&files, "GET", "/app.js", &[("Accept-Encoding", accept), (name, tag)]);
    for (accept, own, others) in [("", &plain, [&br, &gzip]), ("br", &br, [&plain, &gzip]), ("gzip", &gzip, [&plain, &br])] {
        // 304 says what a cache needs to find the answer it has, and not how it is coded.
        let unchanged = conditional(accept, "If-None-Match", own);
        assert_eq!((unchanged.status, etag(&unchanged)), (304, own.clone()), "{accept}");
        assert_eq!(field_of(&unchanged, "Vary"), Some("Accept-Encoding"), "{accept}");
        assert_eq!(field_of(&unchanged, "Content-Encoding"), None, "{accept}");
        assert_eq!(conditional(accept, "If-Match", own).status, 200, "{accept}");
        assert_eq!(conditional(accept, "If-Modified-Since", "Wed, 01 Jan 2020 00:00:00 GMT").status, 304, "{accept}");
        assert_eq!(conditional(accept, "If-Modified-Since", "Tue, 31 Dec 2019 23:59:59 GMT").status, 200, "{accept}");
        // The tag of a file younger than two seconds is weak, for a form too.
        let young = files.respond_at(&request("GET", "/app.js", &[("Accept-Encoding", accept)]), OLD as i64 + 1);
        assert_eq!(etag(&young), format!("W/{own}"), "{accept}");
        for other in others {
            assert_eq!(conditional(accept, "If-None-Match", other).status, 200, "{accept}: {other}");
            let failed = conditional(accept, "If-Match", other);
            assert_eq!((failed.status, field_of(&failed, "Vary")), (412, Some("Accept-Encoding")), "{accept}: {other}");
            assert_eq!(field_of(&failed, "Content-Encoding"), None, "{accept}: {other}");
        }
    }
}

#[test]
fn a_range_counts_in_the_form_that_is_sent() {
    let dir = app();
    let files = dir.site().precompressed(true);
    let ranged = |accept, range, if_range: Option<&str>| {
        let mut headers = vec![("Accept-Encoding", accept), ("Range", range)];
        headers.extend(if_range.map(|value| ("If-Range", value)));
        ask(&files, "GET", "/app.js", &headers)
    };
    let part = ranged("gzip", "bytes=6-8", None);
    assert_eq!((part.status, body(&part).as_slice()), (206, &b"012"[..]));
    assert_eq!(field_of(&part, "Content-Range"), Some("bytes 6-8/13"));
    assert_eq!((field_of(&part, "Content-Encoding"), field_of(&part, "Vary")), (Some("gzip"), Some("Accept-Encoding")));
    // Byte 15 is in the original (19 bytes) and past the end of the form.
    let past = ranged("gzip", "bytes=15-", None);
    assert_eq!((past.status, field_of(&past, "Content-Range")), (416, Some("bytes */13")));
    assert_eq!((field_of(&past, "Vary"), field_of(&past, "Content-Encoding")), (Some("Accept-Encoding"), None));
    let plain = ranged("", "bytes=15-", None);
    assert_eq!((plain.status, field_of(&plain, "Content-Range")), (206, Some("bytes 15-18/19")));

    // A part is only completed with the same form, by its tag.
    let gzip = etag(&part);
    assert_eq!(ranged("gzip", "bytes=6-", Some(&gzip)).status, 206);
    for (accept, whole) in [("", PLAIN), ("br", BR)] {
        let response = ranged(accept, "bytes=6-", Some(&gzip));
        assert_eq!((response.status, body(&response).as_slice()), (200, whole), "{accept}");
    }
    // The three files have one time, so a date does not say which of them the client has a part of.
    let date = "Wed, 01 Jan 2020 00:00:00 GMT";
    for accept in ["", "br", "gzip"] {
        let response = ranged(accept, "bytes=6-", Some(date));
        assert_eq!((response.status, field_of(&response, "Last-Modified")), (200, Some(date)), "{accept}");
    }
    let one = ask(&dir.site(), "GET", "/app.js", &[("Range", "bytes=6-"), ("If-Range", date)]);
    assert_eq!(one.status, 206, "without the option there are no forms, and the date is enough");
    // Nor does it when the forms are out of date or gone: the client may have a part of one of them.
    set_time(&dir.0.join("site/app.js.br"), OLD - 1, 0);
    set_time(&dir.0.join("site/app.js.gz"), OLD - 1, 0);
    for state in ["out of date", "gone"] {
        let response = ranged("gzip", "bytes=6-", Some(date));
        assert_eq!((response.status, body(&response).as_slice()), (200, PLAIN), "{state}");
        assert_eq!((field_of(&response, "Last-Modified"), field_of(&response, "Vary")), (Some(date), None), "{state}");
        let _ = fs::remove_file(dir.0.join("site/app.js.br"));
        let _ = fs::remove_file(dir.0.join("site/app.js.gz"));
    }
    assert_eq!(ranged("gzip", "bytes=6-", Some(&etag(&plain))).status, 206, "the tag is enough");
}

#[test]
fn what_beside_the_original_may_not_be_served_is_no_form_and_the_original_has_to_be_there() {
    let dir = Dir::new();
    dir.write("outside.br", b"outside");
    dir.write("site/.secret", b"secret");
    dir.write("site/real.br", BR);
    let original = |name: &str| make_old(&dir.write(&format!("site/{name}"), PLAIN));
    let files = dir.site().precompressed(true);
    let coded = |files: &Files, path: &str| {
        let response = ask(files, "GET", path, &[("Accept-Encoding", "br, gzip")]);
        assert_eq!(response.status, 200, "{path}");
        (body(&response), field_of(&response, "Content-Encoding").map(str::to_string))
    };
    let whole = (PLAIN.to_vec(), None);

    original("folder.js");
    dir.write("site/folder.js.br/x", b"a folder");
    assert_eq!(coded(&files, "/folder.js"), whole);
    // It does not stand in the way of the other form.
    dir.write("site/folder.js.gz", GZ);
    assert_eq!(coded(&files, "/folder.js"), (GZ.to_vec(), Some("gzip".to_string())));
    // Nor does a file that may not be read. Root may read every file, so for root there is nothing to see here.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        original("shut.js");
        dir.write("site/shut.js.gz", GZ);
        let shut = dir.write("site/shut.js.br", BR);
        fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::File::open(&shut).is_err() {
            assert_eq!(coded(&files, "/shut.js"), (GZ.to_vec(), Some("gzip".to_string())));
        }
    }

    // A form alone is a file with its own name, and no `/alone.js`.
    dir.write("site/alone.js.gz", GZ);
    assert_eq!(ask(&files, "GET", "/alone.js", &[("Accept-Encoding", "gzip")]).status, 404);
    assert_eq!(coded(&files, "/alone.js.gz"), (GZ.to_vec(), None));
    // The original may be a folder too.
    dir.write("site/sub.js/x", b"x");
    dir.write("site/sub.js.gz", GZ);
    assert_eq!(ask(&files, "GET", "/sub.js", &[("Accept-Encoding", "gzip")]).status, 404);

    // Windows without the privilege to make links: the Unix run covers the rest.
    original("out.js");
    original("hidden.js");
    original("in.js");
    let link = |target: &str, name: &str| symlink(target, &dir.0.join("site").join(name));
    if !link("../outside.br", "out.js.br") || !link(".secret", "hidden.js.br") || !link("real.br", "in.js.br") {
        return;
    }
    assert_eq!(coded(&files, "/out.js"), whole);
    assert_eq!(coded(&files, "/hidden.js"), whole);
    assert_eq!(coded(&files, "/in.js"), (BR.to_vec(), Some("br".to_string())));
    let open = files.clone().serve_dotfiles(true);
    assert_eq!(coded(&open, "/hidden.js"), (b"secret".to_vec(), Some("br".to_string())), "as the rule for dotfiles says");
}

#[test]
fn an_index_has_forms_and_a_redirect_and_a_listing_are_as_before() {
    let dir = Dir::new();
    dir.write("site/index.html.br", BR);
    dir.write("site/d/app.js", PLAIN);
    make_old(&dir.write("site/e/index.html", b"<p>e</p>"));
    dir.write("site/e/index.html.gz", GZ);
    let files = dir.site().precompressed(true).redirect(true).list_directories(true).immutable(true);
    let index = ask(&files, "GET", "/e/", &[("Accept-Encoding", "gzip")]);
    assert_eq!((index.status, field_of(&index, "Content-Encoding"), body(&index).as_slice()), (200, Some("gzip"), GZ));
    assert_eq!(field_of(&index, "Content-Type"), Some("text/html; charset=utf-8"));
    assert_eq!(field_of(&index, "Cache-Control"), Some(crate::serve::IMMUTABLE));
    let moved = ask(&files, "GET", "/e", &[("Accept-Encoding", "gzip")]);
    assert_eq!((moved.status, field_of(&moved, "Location"), field_of(&moved, "Vary")), (301, Some("/e/"), None));
    // `index.html.br` alone is no index.
    for (path, link) in [("/", "href=\"/index.html.br\""), ("/d/", "href=\"/d/app.js\"")] {
        let listing = ask(&files, "GET", path, &[("Accept-Encoding", "br")]);
        assert_eq!((listing.status, field_of(&listing, "Content-Encoding"), field_of(&listing, "Vary")), (200, None, None), "{path}");
        assert!(String::from_utf8_lossy(&listing.body).contains(link), "{path}");
    }
}

#[test]
fn over_a_real_socket_head_says_what_get_says_of_the_form() {
    let dir = app();
    let address = start(Files::new(dir.0.join("site"), "/static").unwrap().precompressed(true));
    let accept = "Accept-Encoding: gzip, br;q=0.5\r\n";
    let (head, sent) = fetch(address, "GET", "/static/app.js", accept);
    assert!(head.starts_with("HTTP/1.1 200 OK\r\n"), "{head}");
    assert_eq!(sent, GZ);
    let (head_only, nothing) = fetch(address, "HEAD", "/static/app.js", accept);
    assert!(head_only.starts_with("HTTP/1.1 200 OK\r\n") && nothing.is_empty(), "{head_only}");
    for (name, want) in [
        ("Content-Encoding", Some("gzip")),
        ("Content-Length", Some("13")),
        ("Content-Type", Some("text/javascript; charset=utf-8")),
        ("Vary", Some("Accept-Encoding")),
        ("ETag", header(&head, "ETag")),
    ] {
        assert_eq!((header(&head, name), header(&head_only, name)), (want, want), "{name}");
    }
    let tag = header(&head, "ETag").unwrap();
    let (unchanged, nothing) = fetch(address, "HEAD", "/static/app.js", &format!("{accept}If-None-Match: {tag}\r\n"));
    assert!(unchanged.starts_with("HTTP/1.1 304") && nothing.is_empty(), "{unchanged}");
}
