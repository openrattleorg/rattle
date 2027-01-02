//! The properties the crate doc claims, through the real routes and the
//! real `server::handle`.

use crate::store::{Memory, Store, StoreError};
use crate::{app, database, form, Settings, MAX_NOTE, MAX_NOTES, SESSION_SECONDS};
use session::signed::Keys;
use std::io::{Cursor, Read, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

struct Pipe(Cursor<Vec<u8>>, Vec<u8>);

impl Read for Pipe {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
}

impl Write for Pipe {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.1.write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

struct Reply {
    status: u16,
    head: String,
    body: String,
}

impl Reply {
    /// The value of a header, as sent.
    fn header(&self, name: &str) -> Option<&str> {
        let prefix = format!("{}: ", name.to_ascii_lowercase());
        self.head.lines().find(|line| line.to_ascii_lowercase().starts_with(&prefix)).map(|line| &line[prefix.len()..])
    }

    /// `name=value` of the cookie that this reply sets, ready for a `Cookie` field.
    fn cookie(&self) -> String {
        self.header("Set-Cookie").expect("a Set-Cookie field").split(';').next().unwrap().to_string()
    }
}

/// An app on memory with a clock that a test can move.
struct Site {
    router: http::router::Router<server::Handler>,
    clock: Arc<AtomicU64>,
    store: Arc<Mutex<Memory>>,
}

/// A store that a test can look into: it shares its `Memory`.
struct Shared(Arc<Mutex<Memory>>);

impl Store for Shared {
    fn notes(&mut self) -> Result<Vec<String>, StoreError> {
        self.0.lock().unwrap().notes()
    }
    fn add_note(&mut self, text: &str) -> Result<(), StoreError> {
        self.0.lock().unwrap().add_note(text)
    }
    fn add_user(&mut self, name: &str, hash: &str) -> Result<bool, StoreError> {
        self.0.lock().unwrap().add_user(name, hash)
    }
    fn hash_of(&mut self, name: &str) -> Result<Option<String>, StoreError> {
        self.0.lock().unwrap().hash_of(name)
    }
}

/// A store that fails every time.
struct Broken;

impl Store for Broken {
    fn notes(&mut self) -> Result<Vec<String>, StoreError> {
        Err(StoreError("secret detail: the disk is on fire".into()))
    }
    fn add_note(&mut self, _: &str) -> Result<(), StoreError> {
        Err(StoreError("secret detail: the disk is on fire".into()))
    }
    fn add_user(&mut self, _: &str, _: &str) -> Result<bool, StoreError> {
        Err(StoreError("secret detail: the disk is on fire".into()))
    }
    fn hash_of(&mut self, _: &str) -> Result<Option<String>, StoreError> {
        Err(StoreError("secret detail: the disk is on fire".into()))
    }
}

fn settings(clock: &Arc<AtomicU64>, secure: bool) -> Settings {
    let clock = clock.clone();
    Settings {
        keys: Keys::new(&[&[7u8; 32]]).unwrap(),
        secure,
        iterations: auth::password::MIN_ITERATIONS,
        now: Box::new(move || clock.load(Ordering::SeqCst)),
        random: Box::new(|buf| {
            buf.fill(9);
            true
        }),
    }
}

fn site_with(secure: bool) -> Site {
    let clock = Arc::new(AtomicU64::new(1_000_000));
    let store = Arc::new(Mutex::new(Memory::default()));
    let router = app(Box::new(Shared(store.clone())), settings(&clock, secure)).unwrap();
    Site { router, clock, store }
}

fn site() -> Site {
    site_with(true)
}

impl Site {
    fn ask(&self, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> Reply {
        let mut request = format!("{method} {path} HTTP/1.1\r\nHost: shop.test\r\nContent-Length: {}\r\n", body.len());
        for (name, value) in headers {
            request.push_str(&format!("{name}: {value}\r\n"));
        }
        request.push_str(&format!("\r\n{body}"));
        let mut pipe = Pipe(Cursor::new(request.into_bytes()), Vec::new());
        server::handle(&mut pipe, &self.router).unwrap();
        let out = String::from_utf8(pipe.1).unwrap();
        let (head, body) = out.split_once("\r\n\r\n").unwrap();
        Reply { status: head[9..12].parse().unwrap(), head: head.to_string(), body: body.to_string() }
    }

    fn get(&self, path: &str) -> Reply {
        self.ask("GET", path, &[], "")
    }

    fn sign_up(&self, name: &str, password: &str) -> Reply {
        self.ask("POST", "/signup", &[], &format!("name={name}&password={password}"))
    }

    /// A signed-in cookie for `name`.
    fn session(&self, name: &str) -> String {
        let reply = self.sign_up(name, "correct horse");
        assert_eq!(reply.status, 303, "{}", reply.body);
        reply.cookie()
    }

    fn api_add(&self, cookie: &str, body: &str) -> Reply {
        self.ask("POST", "/api/notes", &[("Cookie", cookie)], body)
    }

    fn notes(&self) -> Vec<String> {
        self.store.lock().unwrap().notes().unwrap()
    }
}

#[test]
fn a_note_added_through_the_api_is_listed_and_shown() {
    let site = site();
    let cookie = site.session("ann");
    let added = site.api_add(&cookie, r#"{"text": "buy milk"}"#);
    assert_eq!((added.status, added.body.as_str()), (201, r#"{"count":1}"#));
    let list = site.get("/api/notes");
    assert_eq!((list.status, list.body.as_str()), (200, r#"{"notes":["buy milk"]}"#));
    let page = site.get("/");
    assert_eq!(page.status, 200);
    assert!(page.body.starts_with("<!DOCTYPE html><html lang=\"en\">"), "{}", page.body);
    assert!(page.body.contains("<li>buy milk</li>"), "{}", page.body);
    let health = site.get("/health");
    assert_eq!((health.status, health.body.as_str()), (200, "ok"));
}

#[test]
fn a_note_added_through_the_form_is_listed() {
    let site = site();
    let cookie = site.session("ann");
    let posted = site.ask("POST", "/notes", &[("Cookie", &cookie)], "text=buy+milk+%26+eggs%21");
    assert_eq!(posted.status, 303);
    assert_eq!(posted.header("Location"), Some("/"));
    assert_eq!(site.notes(), ["buy milk & eggs!"]);
}

#[test]
fn a_note_cannot_add_markup_to_the_page() {
    let site = site();
    let cookie = site.session("ann");
    let attack = r#"{"text": "<script>alert(1)</script><img src=x onerror=y>&"}"#;
    assert_eq!(site.api_add(&cookie, attack).status, 201);
    let page = site.get("/").body;
    assert!(!page.contains("<script") && !page.contains("<img"), "{page}");
    assert!(page.contains("&lt;script&gt;alert(1)&lt;/script&gt;&lt;img src=x onerror=y&gt;&amp;"), "{page}");
}

#[test]
fn a_note_shows_exactly_as_typed_or_is_refused() {
    let site = site();
    let cookie = site.session("ann");
    assert_eq!(site.api_add(&cookie, r#"{"text": "one\r\ntwo\rthree\tfour\u0001"}"#).status, 201);
    let page = site.get("/").body;
    assert!(page.contains("<li>one&#13;\ntwo&#13;three\tfour\u{1}</li>"), "{page:?}");
    // No page can show U+0000 (a parser drops it), so such a note is refused.
    let refused = site.api_add(&cookie, r#"{"text": "a\u0000b"}"#);
    assert_eq!((refused.status, refused.body.as_str()), (400, "the note has a NUL character"));
    assert_eq!(site.notes().len(), 1);
}

#[test]
fn bad_notes_are_refused_and_change_nothing() {
    let site = site();
    let cookie = site.session("ann");
    let long = format!(r#"{{"text": "{}"}}"#, "é".repeat(MAX_NOTE + 1));
    let exact = format!(r#"{{"text": "{}"}}"#, "é".repeat(MAX_NOTE));
    for body in ["", "nope", "[]", r#"{"text": 1}"#, r#"{"txt": "a"}"#, r#"{"text": "a", "x": 1}"#, r#"{"text": ""}"#, long.as_str()] {
        assert_eq!(site.api_add(&cookie, body).status, 400, "{body}");
    }
    for form_body in ["", "text=", "other=a", &format!("text={}", "a".repeat(MAX_NOTE + 1)), "text=a%00b", "text=%zz"] {
        assert_eq!(site.ask("POST", "/notes", &[("Cookie", &cookie)], form_body).status, 400, "{form_body}");
    }
    assert!(site.notes().is_empty());
    assert_eq!(site.api_add(&cookie, &exact).status, 201);
}

#[test]
fn the_list_keeps_only_the_newest_notes() {
    let site = site();
    let cookie = site.session("ann");
    for i in 0..MAX_NOTES + 3 {
        assert_eq!(site.api_add(&cookie, &format!(r#"{{"text": "n{i}"}}"#)).status, 201);
    }
    let kept = site.notes();
    assert_eq!(kept.len(), MAX_NOTES);
    assert_eq!(kept.first().map(String::as_str), Some("n3"));
    assert_eq!(kept.last().map(String::as_str), Some(format!("n{}", MAX_NOTES + 2).as_str()));
}

#[test]
fn reading_is_open_and_writing_needs_a_session() {
    let site = site();
    assert_eq!(site.get("/").status, 200);
    assert_eq!(site.get("/api/notes").status, 200);
    let api = site.ask("POST", "/api/notes", &[], r#"{"text": "x"}"#);
    assert_eq!((api.status, api.body.as_str()), (401, "sign in first"));
    let form = site.ask("POST", "/notes", &[], "text=x");
    assert_eq!((form.status, form.header("Location")), (303, Some("/login")));
    assert!(site.notes().is_empty());
}

#[test]
fn a_changed_or_old_cookie_is_no_session() {
    let site = site();
    let cookie = site.session("ann");
    assert_eq!(site.api_add(&cookie, r#"{"text": "a"}"#).status, 201);
    let (name, value) = cookie.split_once('=').unwrap();
    let flipped = format!("{name}={}", value.replacen('A', "B", 1).replacen('Q', "R", 1));
    assert_ne!(flipped, cookie);
    assert_eq!(site.api_add(&flipped, r#"{"text": "b"}"#).status, 401);
    assert_eq!(site.api_add("__Host-sid=garbage", r#"{"text": "b"}"#).status, 401);
    site.clock.fetch_add(SESSION_SECONDS + 1, Ordering::SeqCst);
    assert_eq!(site.api_add(&cookie, r#"{"text": "b"}"#).status, 401);
    assert_eq!(site.notes(), ["a"]);
}

#[test]
fn the_home_page_offers_the_form_only_to_someone_signed_in() {
    let site = site();
    let anonymous = site.get("/").body;
    assert!(anonymous.contains("href=\"/login\"") && !anonymous.contains("action=\"/notes\""), "{anonymous}");
    let cookie = site.session("ann");
    let page = site.ask("GET", "/", &[("Cookie", &cookie)], "").body;
    assert!(page.contains("Signed in as ann.") && page.contains("action=\"/notes\"") && page.contains("action=\"/logout\""), "{page}");
}

#[test]
fn signing_up_starts_a_session_and_stores_only_a_hash() {
    let site = site();
    let reply = site.sign_up("ann_1", "correct+horse");
    assert_eq!((reply.status, reply.header("Location")), (303, Some("/")));
    let stored = site.store.lock().unwrap().hash_of("ann_1").unwrap().unwrap();
    assert!(stored.starts_with("$pbkdf2-sha256$i="), "{stored}");
    assert!(!stored.contains("correct"), "{stored}");
    let login = site.ask("POST", "/login", &[], "name=ann_1&password=correct+horse");
    assert_eq!((login.status, login.header("Location")), (303, Some("/")));
    let cookie = login.cookie();
    assert_eq!(site.api_add(&cookie, r#"{"text": "hi"}"#).status, 201);
}

#[test]
fn names_and_passwords_have_rules_and_a_taken_name_is_409() {
    let site = site();
    for name in ["", "ab", "has space", "semi;colon", "<b>", &"a".repeat(33), "é_é"] {
        assert_eq!(site.sign_up(name, "correct horse").status, 400, "{name}");
    }
    for password in ["", "short", &"p".repeat(201)] {
        assert_eq!(site.sign_up("bob", password).status, 400, "{password}");
    }
    assert_eq!(site.sign_up(&"a".repeat(32), &"p".repeat(200)).status, 303);
    assert_eq!(site.sign_up("abc", "12345678").status, 303);
    assert_eq!(site.sign_up("abc", "another one").status, 409);
    assert_eq!(site.ask("POST", "/signup", &[], "name=%zz").status, 400);
    // The first account is still the first one's.
    assert_eq!(site.ask("POST", "/login", &[], "name=abc&password=12345678").status, 303);
    assert_eq!(site.ask("POST", "/login", &[], "name=abc&password=another+one").status, 401);
}

#[test]
fn a_wrong_password_and_an_unknown_name_get_the_same_answer() {
    let site = site();
    assert_eq!(site.sign_up("ann", "correct horse").status, 303);
    let wrong = site.ask("POST", "/login", &[], "name=ann&password=wrong+horse+x");
    let unknown = site.ask("POST", "/login", &[], "name=nobody&password=wrong+horse+x");
    let odd = site.ask("POST", "/login", &[], "name=%3Cb%3E&password=x");
    // The password that an unknown name is checked against is no way in.
    let decoy = site.ask("POST", "/login", &[], "name=nobody&password=a+password+nobody+has");
    for reply in [&wrong, &unknown, &odd, &decoy] {
        assert_eq!(reply.status, 401);
        assert!(reply.header("Set-Cookie").is_none());
        assert!(reply.body.contains("wrong name or password"), "{}", reply.body);
    }
    assert_eq!(wrong.body, unknown.body);
    assert_eq!(wrong.body, odd.body);
    assert_eq!(wrong.body, decoy.body);
}

#[test]
fn the_session_cookie_is_locked_down_and_signing_out_deletes_it() {
    let site = site();
    let set = site.sign_up("ann", "correct horse").header("Set-Cookie").unwrap().to_string();
    assert!(set.starts_with("__Host-sid="), "{set}");
    for attribute in ["Secure", "HttpOnly", "SameSite=Lax", "Path=/", "Max-Age=3600"] {
        assert!(set.contains(attribute), "{attribute} in {set}");
    }
    let out = site.ask("POST", "/logout", &[], "");
    assert_eq!((out.status, out.header("Location")), (303, Some("/")));
    let gone = out.header("Set-Cookie").unwrap();
    assert!(gone.starts_with("__Host-sid=;") && gone.contains("Max-Age=0"), "{gone}");
}

#[test]
fn plain_http_development_turns_secure_and_the_prefix_off() {
    let site = site_with(false);
    let set = site.sign_up("ann", "correct horse").header("Set-Cookie").unwrap().to_string();
    assert!(set.starts_with("sid=") && !set.contains("Secure") && set.contains("HttpOnly"), "{set}");
    let cookie = set.split(';').next().unwrap();
    assert_eq!(site.api_add(cookie, r#"{"text": "a"}"#).status, 201);
}

#[test]
fn a_post_from_another_site_is_refused_and_changes_nothing() {
    let site = site();
    let cookie = site.session("ann");
    let body = r#"{"text": "x"}"#;
    for headers in [
        vec![("Origin", "http://evil.test")],
        vec![("Origin", "null")],
        vec![("Sec-Fetch-Site", "cross-site")],
        vec![("Sec-Fetch-Site", "same-site")],
        vec![("Origin", "http://shop.test.evil.test")],
        // The cookie is `Secure`, so a page over plain HTTP is another site.
        vec![("Origin", "http://shop.test")],
    ] {
        let mut all = vec![("Cookie", cookie.as_str())];
        all.extend(headers.iter().copied());
        assert_eq!(site.ask("POST", "/api/notes", &all, body).status, 403, "{headers:?}");
        assert_eq!(site.ask("POST", "/notes", &all, "text=x").status, 403, "{headers:?}");
        assert_eq!(site.ask("POST", "/logout", &all, "").status, 403, "{headers:?}");
        assert_eq!(site.ask("POST", "/login", &all, "name=ann&password=correct+horse").status, 403, "{headers:?}");
        assert_eq!(site.ask("POST", "/signup", &all, "name=eve&password=correct+horse").status, 403, "{headers:?}");
    }
    assert!(site.notes().is_empty());
    assert!(site.store.lock().unwrap().hash_of("eve").unwrap().is_none());
    // Our own pages, and tools that send no such field, are let through.
    for headers in [vec![("Origin", "https://shop.test")], vec![("Sec-Fetch-Site", "same-origin")], vec![("Sec-Fetch-Site", "none")]] {
        let mut all = vec![("Cookie", cookie.as_str())];
        all.extend(headers.iter().copied());
        assert_eq!(site.ask("POST", "/api/notes", &all, body).status, 201, "{headers:?}");
    }
}

#[test]
fn a_store_that_fails_gives_a_500_without_detail_and_the_app_goes_on() {
    let clock = Arc::new(AtomicU64::new(1_000_000));
    let router = app(Box::new(Broken), settings(&clock, true)).unwrap();
    let site = Site { router, clock, store: Arc::new(Mutex::new(Memory::default())) };
    for reply in [
        site.get("/"),
        site.get("/api/notes"),
        site.sign_up("ann", "correct horse"),
        site.ask("POST", "/login", &[], "name=ann&password=correct+horse"),
    ] {
        assert_eq!(reply.status, 500);
        assert_eq!(reply.body, "something went wrong");
    }
    assert_eq!(site.get("/health").status, 200);
}

#[test]
fn a_form_is_read_as_a_browser_writes_it() {
    let field = |name: &str, value: &str| (name.to_string(), value.to_string());
    assert_eq!(form::parse(b"a=1&b=x+y%21&c&&d=%2B").unwrap(), [field("a", "1"), field("b", "x y!"), field("c", ""), field("d", "+")]);
    assert_eq!(form::parse(b"").unwrap(), []);
    assert_eq!(form::get(&form::parse(b"a=1&a=2").unwrap(), "a"), Some("1"));
    assert!(form::parse(b"a=%zz").is_err());
    assert!(form::parse(b"a=%ff").is_err());
    assert!(form::parse(&[b'a', b'=', 0xff]).is_err());
    let many = vec!["a=1"; form::MAX_FIELDS + 1].join("&");
    assert!(form::parse(many.as_bytes()).is_err());
    assert_eq!(form::parse(many[..many.len() - 4].as_bytes()).unwrap().len(), form::MAX_FIELDS);
}

#[test]
fn the_login_page_has_both_forms_and_shows_a_message_as_text() {
    let site = site();
    let page = site.get("/login").body;
    for part in ["action=\"/login\"", "action=\"/signup\"", "type=\"password\"", "autocomplete=\"new-password\"", "for=\"login-name\""] {
        assert!(page.contains(part), "{part} in {page}");
    }
    let refused = site.ask("POST", "/signup", &[], "name=%3Cscript%3E&password=correct+horse");
    assert_eq!(refused.status, 400);
    assert!(!refused.body.contains("<script"), "{}", refused.body);
}

/// ISRG Root X2, the root that a Let's Encrypt chain of ECDSA P-384 ends in (a public certificate; its SHA-256
/// fingerprint is 69729B8E...CB1470).
const ROOT: &str = "\
-----BEGIN CERTIFICATE-----\n\
MIICGzCCAaGgAwIBAgIQQdKd0XLq7qeAwSxs6S+HUjAKBggqhkjOPQQDAzBPMQsw\n\
CQYDVQQGEwJVUzEpMCcGA1UEChMgSW50ZXJuZXQgU2VjdXJpdHkgUmVzZWFyY2gg\n\
R3JvdXAxFTATBgNVBAMTDElTUkcgUm9vdCBYMjAeFw0yMDA5MDQwMDAwMDBaFw00\n\
MDA5MTcxNjAwMDBaME8xCzAJBgNVBAYTAlVTMSkwJwYDVQQKEyBJbnRlcm5ldCBT\n\
ZWN1cml0eSBSZXNlYXJjaCBHcm91cDEVMBMGA1UEAxMMSVNSRyBSb290IFgyMHYw\n\
EAYHKoZIzj0CAQYFK4EEACIDYgAEzZvVn4CDCuwJSvMWSj5cz3es3mcFDR0HttwW\n\
+1qLFNvicWDEukWVEYmO6gbf9yoWHKS5xcUy4APgHoIYOIvXRdgKam7mAHf7AlF9\n\
ItgKbppbd9/w+kHsOdx1ymgHDB/qo0IwQDAOBgNVHQ8BAf8EBAMCAQYwDwYDVR0T\n\
AQH/BAUwAwEB/zAdBgNVHQ4EFgQUfEKWrt5LSDv6kviejM9ti6lyN5UwCgYIKoZI\n\
zj0EAwMDaAAwZQIwe3lORlCEwkSHRhtFcP9Ymd70/aTSVaYgLXTWNLxBo1BfASdW\n\
tL4ndQavEi51mI38AjEAi/V3bNTIZargCyzuFJ0nN6T5U6VR5CmD1/iQMVtCnwr1\n\
/q4AaOeMSQ+2b1tbFfLn\n\
-----END CERTIFICATE-----\n
";

/// The settings of `config_from` with the variables given and `ROOT` in a file named `root.pem`.
fn pg_config(vars: &[(&str, &str)]) -> Result<Option<postgres::Config>, String> {
    let var = |name: &str| vars.iter().find(|(n, _)| *n == name).map(|(_, v)| v.to_string());
    let read = |path: &str| if path == "root.pem" { Ok(ROOT.to_string()) } else { Err(format!("{path}: no such file")) };
    database::config_from(&var, &read)
}

#[test]
fn without_pghost_the_data_stays_in_memory_and_a_setting_for_tls_is_not_dropped() {
    assert!(pg_config(&[]).unwrap().is_none());
    let error = pg_config(&[("PGSSLMODE", "verify-full"), ("PGSSLROOTCERT", "root.pem")]).unwrap_err();
    assert!(error.contains("PGHOST is not"), "{error}");
}

#[test]
fn with_no_tls_variables_the_connection_is_plain_as_before() {
    let base = [("PGHOST", "db.test"), ("PGUSER", "ann"), ("PGPASSWORD", "x"), ("PGDATABASE", "notes"), ("PGPORT", "6543")];
    let config = pg_config(&base).unwrap().unwrap();
    assert_eq!((config.host.as_str(), config.port, config.user.as_str(), config.database.as_deref()), ("db.test", 6543, "ann", Some("notes")));
    assert!(config.tls.is_none());
    // an empty file name is none, as libpq reads it
    let empty = pg_config(&[("PGHOST", "db.test"), ("PGUSER", "ann"), ("PGSSLROOTCERT", "")]).unwrap().unwrap();
    assert!(empty.tls.is_none());
    assert!(pg_config(&[("PGHOST", "db.test")]).unwrap_err().contains("PGUSER"));
    assert!(pg_config(&[("PGHOST", "db.test"), ("PGUSER", "ann"), ("PGPORT", "x")]).unwrap_err().contains("PGPORT"));
}

#[test]
fn verify_full_with_a_root_file_turns_tls_on_for_the_host_named() {
    let config = pg_config(&[("PGHOST", "db.test"), ("PGUSER", "ann"), ("PGSSLMODE", "verify-full"), ("PGSSLROOTCERT", "root.pem")]).unwrap().unwrap();
    let tls = config.tls.expect("TLS is on");
    assert_eq!(tls.roots.len(), 1);
    assert_eq!(tls.server_name, None, "the name checked is PGHOST");
    assert!(!tls.direct);
}

#[test]
fn channel_binding_that_is_required_is_refused_in_words_and_the_other_words_are_checked() {
    let base = [("PGHOST", "db.test"), ("PGUSER", "ann")];
    let with = |value: &str| pg_config(&[&base[..], &[("PGCHANNELBINDING", value)]].concat());
    let error = with("require").unwrap_err();
    assert!(error.contains("no channel binding") && error.contains("verify-full"), "{error}");
    for fine in ["disable", "prefer"] {
        assert!(with(fine).unwrap().is_some(), "{fine}");
    }
    for other in ["always", ""] {
        assert!(with(other).unwrap_err().contains("not one of disable, prefer, require"), "{other}");
    }
}

#[test]
fn any_other_tls_setting_is_refused_with_what_to_change() {
    let base = [("PGHOST", "db.test"), ("PGUSER", "ann")];
    let with = |extra: &[(&str, &str)]| pg_config(&[&base[..], extra].concat()).unwrap_err();
    for mode in ["require", "prefer", "allow", "verify-ca", "disable", "Verify-Full", ""] {
        let error = with(&[("PGSSLMODE", mode), ("PGSSLROOTCERT", "root.pem")]);
        assert!(error.contains(&format!("PGSSLMODE={mode} is not supported")) && error.contains("verify-full"), "{error}");
    }
    // set and empty (`PGSSLMODE=$MODE` with no `MODE`) is not "no TLS asked for": libpq refuses it too
    assert!(with(&[("PGSSLMODE", ""), ("PGSSLROOTCERT", "")]).contains("PGSSLMODE= is not supported"));
    assert!(with(&[("PGSSLMODE", "verify-full")]).contains("needs PGSSLROOTCERT"));
    assert!(with(&[("PGSSLROOTCERT", "root.pem")]).contains("PGSSLMODE is not"));
    assert!(with(&[("PGSSLMODE", "verify-full"), ("PGSSLROOTCERT", "system")]).contains("name the file"));
    assert!(with(&[("PGSSLMODE", "verify-full"), ("PGSSLROOTCERT", "gone.pem")]).contains("cannot read gone.pem"));
    // a file that is there and holds no certificate: the sentence names the variable and the file
    let var = |name: &str| [("PGHOST", "db.test"), ("PGUSER", "ann"), ("PGSSLMODE", "verify-full"), ("PGSSLROOTCERT", "notes.txt")].iter().find(|(n, _)| *n == name).map(|(_, v)| v.to_string());
    let error = database::config_from(&var, &|_| Ok("just some text\n".to_string())).unwrap_err();
    assert!(error.starts_with("PGSSLROOTCERT: notes.txt: no certificate could be read"), "{error}");
}
