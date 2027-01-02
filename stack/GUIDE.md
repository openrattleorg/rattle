# Build an app with the stack

This guide takes you from an empty file to a small web app that runs: a page, a JSON API, a form, a login with a session, and data in PostgreSQL. It needs about an hour, most of it reading. Everything is Rattle in its Rust dialect with the standard library only, built by the Rattle compiler. There is no Cargo, no crates.io and no other dependency.

You need:

- Linux on x86-64: the compiler runs only there so far, and its programs too. On a Mac or an ARM machine, `stack/in-linux.sh COMMAND` runs one command of this guide in a container (it needs Docker). The commands are for `bash`.
- `git`, `curl` and Python 3.
- The Rattle compiler. The scripts fetch the one that CI uses, once, with `gh` (GitHub's command, signed in: `gh auth login`). If you have a folder with `rattle` and its built `std-unwind/` (`stack/rattle-std.sh` makes one), name it in `STACK_RATTLE` and nothing is fetched.
- For part 4 only, Docker, or a PostgreSQL server, 14 or newer, that you may use (part 4 shows both).

**Nothing here is proved.** The stack is held to its tests, every build of it is `--unproved`, and nobody outside has reviewed its cryptography ([stack README](README.md)). Learn with it, and do not keep real people's data in it yet.

A word on words. A **crate** is one unit of Rattle code that compiles on its own. **The stack** is the crates in this folder. Each one has a README with the details; the last part of this guide lists them.

## 1. Build the stack, and a first page

Clone the repository, and name a folder for what you build:

```sh
git clone https://github.com/openrattleorg/rattle
cd rattle
export STACK_OUT="$PWD/out"
```

Now write the smallest app. `Router` maps a method and a path to a **handler**, a function from a request to a response. `serve` takes a socket and the router, and answers requests until the program ends. This is `stack/guide/examples/hello.rt`; write it as `hello.rt` in the folder that you are in:

<!-- file: stack/guide/examples/hello.rt -->
```rust
#![dialect(Rust)]

// The smallest app: one route and one answer. `stack/GUIDE.md` builds it first.
use http::response::Response;
use http::router::Router;
use server::{serve, Call, Handler};
use std::net::TcpListener;

fn main() -> std::io::Result<()> {
    let router = Router::new().route("GET", "/", Box::new(|_: &Call| Response::text(200, "hello\n")) as Handler);
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    eprintln!("hello: listening on http://127.0.0.1:8080");
    serve(listener, router)
}
```

Build it. `test.sh` builds every crate of the stack, runs the tests of the ones you name, and builds the programs that `STACK_PROGRAMS` asks for on those crates: a name and a source file, with a tab between them (`\t` below). `hello` uses `http` and `server`. `guide` is the app of the next parts, so name it as well and it is ready when you get there:

```sh
STACK_PROGRAMS="$(printf 'hello\t%s' "$PWD/hello.rt")" stack/test.sh http server guide
"$STACK_OUT/asked/hello"
```

The table at the end of the build says how many tests of each crate passed and failed. The failures it knows are listed with their reasons at the top of `stack/rattle.sh`, most of them because Rattle's standard library starts no program yet; one that is not listed is an error.

In a second terminal:

```text
$ curl -i 127.0.0.1:8080/
HTTP/1.1 200 OK
Content-Type: text/plain; charset=utf-8
Content-Length: 6

hello
$ curl -i 127.0.0.1:8080/nothing
HTTP/1.1 404 Not Found
Content-Type: text/plain; charset=utf-8
Content-Length: 9

not found
```

That is a web server. The router answered `404` for a path it does not know and would answer `405` for a known path with another method, and the server refuses a request that is too big, too slow or malformed before your handler sees it. The [`server`](server/README.md) README lists each case. Stop `hello` with Ctrl-C.

## 2. The app

The app is the crate [`guide`](guide/README.md), in `stack/guide`. It keeps notes that anyone can read and only a signed-in person can add. ([`notes`](notes/README.md), the other example, gives each person notes of their own and keeps them in a file.)

| Route | What it does |
|---|---|
| `GET /` | The page: every note, and a form to add one when you are signed in |
| `GET /login` | The sign-in form and the sign-up form |
| `POST /signup` | Takes `name` and `password` from a form, makes the account, signs you in |
| `POST /login` | Takes `name` and `password`, signs you in |
| `POST /logout` | Signs you out |
| `POST /notes` | The page's form: adds a note, then goes back to `/` |
| `GET /api/notes` | `{"notes": [...]}` |
| `POST /api/notes` | Takes `{"text": "..."}` and adds a note. `401` without a session |
| `GET /health` | `ok`, for load balancers |

Which stack crate does what:

| Part of the app | Crate |
|---|---|
| The socket, and calling a handler for each request | [`server`](server/README.md) |
| Routes, requests and responses | [`http`](http/README.md) |
| The HTML pages | [`ui`](ui/README.md) |
| The JSON of the API | [`json`](json/README.md) |
| A signed cookie that holds who you are | [`session`](session/README.md) |
| Password hashes | [`auth`](auth/README.md) |
| The database | [`postgres`](postgres/README.md) |
| Random bytes | [`crypto`](crypto/README.md) |

## 3. Run it

You built the program in part 1: it is `$STACK_OUT/guide`. Start it. With no database set, it keeps its data in memory. `GUIDE_PLAIN_HTTP=1` is for a try on your own machine, and the reason is in part 5.

```text
$ GUIDE_PLAIN_HTTP=1 "$STACK_OUT/guide" 127.0.0.1:8080
guide: no PGHOST, so the data stays in memory
guide: listening on http://127.0.0.1:8080
```

Open <http://127.0.0.1:8080/> in a browser: you see the notes (none yet) and a link to sign in. Create an account there, add a note, sign out. Or do the same with `curl`, to see what goes over the wire. Reading is open:

```text
$ curl -i 127.0.0.1:8080/api/notes
HTTP/1.1 200 OK
Content-Type: application/json
Content-Length: 12

{"notes":[]}
```

Writing needs a session:

```text
$ curl -i -d '{"text": "hello"}' 127.0.0.1:8080/api/notes
HTTP/1.1 401 Unauthorized
Content-Type: text/plain; charset=utf-8
Content-Length: 13

sign in first
```

Sign up. A browser sends a form as `name=ann&password=correct+horse`; `--data-urlencode` does the same for you. The answer is a `303`, which sends the browser to `/`, and a `Set-Cookie` with your session. `-c cookies.txt` keeps the cookie in a file, and `-b cookies.txt` sends it back later, as a browser does:

```text
$ curl -i -c cookies.txt --data-urlencode name=ann --data-urlencode 'password=correct horse' 127.0.0.1:8080/signup
HTTP/1.1 303 See Other
Location: /
Set-Cookie: sid=AAAAAGsoYwVhbm4.2N4CLSJgGYYgk56Q3Y-DKbc0hKgUz9TcIcIbaqqwkIo; Max-Age=3600; Path=/; HttpOnly; SameSite=Lax
Content-Length: 0

```

Now the same two writes, one through the API and one through the form, each with the cookie:

```text
$ curl -b cookies.txt -d '{"text": "hello from the API"}' 127.0.0.1:8080/api/notes
{"count":1}
$ curl -i -b cookies.txt --data-urlencode 'text=hello from the form' 127.0.0.1:8080/notes
HTTP/1.1 303 See Other
Location: /
Content-Length: 0

$ curl 127.0.0.1:8080/api/notes
{"notes":["hello from the API","hello from the form"]}
```

The page is rendered on the server. With the cookie, it shows who you are and the form:

```text
$ curl -b cookies.txt 127.0.0.1:8080/
<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>Notes</title></head><body><h1>Notes</h1><p>Signed in as ann.</p><form method="post" action="/logout"><button type="submit">Sign out</button></form><form method="post" action="/notes"><p><label for="text">New note</label><input id="text" name="text" maxlength="500" required=""></p><button type="submit">Add note</button></form><ul id="notes"><li>hello from the API</li><li>hello from the form</li></ul></body></html>
```

Two things that should fail, do. A wrong password gets a `401` with the sign-in page again. A POST that a browser sends on behalf of another site gets a `403` (`Origin` is the field a browser fills in with the page that sent the request):

```text
$ curl -i --data-urlencode name=ann --data-urlencode 'password=wrong password' 127.0.0.1:8080/login
HTTP/1.1 401 Unauthorized
Content-Type: text/html; charset=utf-8
Content-Length: 914

<!DOCTYPE html>... <p role="alert">wrong name or password</p> ...
$ curl -i -b cookies.txt -H 'Origin: http://evil.test' --data-urlencode text=x 127.0.0.1:8080/notes
HTTP/1.1 403 Forbidden
Content-Type: text/plain; charset=utf-8
Content-Length: 18

cross-site request
```

Sign out sends a cookie that has `Max-Age=0`, which tells the browser to drop it:

```text
$ curl -i -b cookies.txt -X POST 127.0.0.1:8080/logout
HTTP/1.1 303 See Other
Location: /
Set-Cookie: sid=; Max-Age=0; Path=/; HttpOnly; SameSite=Lax
Content-Length: 0

```

Stop the app with Ctrl-C. Everything it knew is gone: the data was in memory.

## 4. Keep the data in PostgreSQL

The app keeps its data in PostgreSQL 14 or newer. Below are two ways: a server on your machine with Docker, and one you already have. Read the one you want. Both give you the variables that `psql` reads, and from there on the steps are the same.

### On your machine with Docker

Start a PostgreSQL server. In Docker, this makes one that only your own machine can reach:

```sh
docker run -d --name guide-pg -e POSTGRES_PASSWORD=secret -e POSTGRES_DB=guide \
  -e POSTGRES_HOST_AUTH_METHOD=scram-sha-256 -e POSTGRES_INITDB_ARGS=--auth-host=scram-sha-256 \
  -p 127.0.0.1:5432:5432 postgres
```

`-p 127.0.0.1:5432:5432` gives the port to your machine only. The two `scram` settings make every connection prove that it knows the password, with the method that the `postgres` crate speaks. The image's default lets connections from `127.0.0.1` in with no password at all, and the crate refuses a server that asks for a clear-text or MD5 password.

The app reads the same variables that `psql` does. When `PGHOST` is set, the data goes to PostgreSQL:

```text
$ export PGHOST=127.0.0.1 PGUSER=postgres PGPASSWORD=secret PGDATABASE=guide
$ GUIDE_PLAIN_HTTP=1 "$STACK_OUT/guide" 127.0.0.1:8080
guide: listening on http://127.0.0.1:8080
```

The app connects, signs in and makes its two tables before it listens, so a wrong password stops it at the start:

```text
$ PGPASSWORD=wrong "$STACK_OUT/guide" 127.0.0.1:8080
guide: FATAL 28P01: password authentication failed for user "postgres"
```

The first start takes a few seconds: `docker logs guide-pg` says `ready to accept connections` when the server can be reached. This connection has no TLS: the password proof and the data cross the network readable, so keep the database on the same machine or on a private network. When you are done: `docker rm -f guide-pg`.

### A server you already have

Any PostgreSQL 14 or newer works, on another machine or at a hosting company, as long as it speaks TLS 1.3 and signs you in with SCRAM-SHA-256. Give the direct address of the server: a pooler in front of it that changes connections between transactions drops what a session sets.

You need the certificate of the authority that signed the server's, as a PEM file: the app has no roots of its own. Take it from whoever runs the server, over a way you trust, since it decides whom the app believes. TLS is on with `PGSSLMODE=verify-full` and `PGSSLROOTCERT`. `read -rs` takes the password without showing it (paste it, press Enter):

```text
$ export PGHOST=db.example.com PGUSER=app PGDATABASE=guide
$ read -rs PGPASSWORD && export PGPASSWORD
$ export PGSSLMODE=verify-full PGSSLROOTCERT="$PWD/root.pem"
$ GUIDE_PLAIN_HTTP=1 "$STACK_OUT/guide" 127.0.0.1:8080
guide: listening on http://127.0.0.1:8080
```

A root that is not the server's stops the app at the start, before the password is sent. `verify-full` is the only mode the app takes: `require` and `verify-ca` are refused, since they would encrypt without knowing who is at the other end. Leave out `channel_binding=require`, which some connection strings carry: the app does no channel binding and refuses `PGCHANNELBINDING=require`.

### Use it

Sign up and add a note as in part 3. Then stop the app, start it again, and read the list:

```text
$ curl 127.0.0.1:8080/api/notes
{"notes":["kept in PostgreSQL"]}
```

The account is kept too: signing in with the same name and password works again, and gives a new cookie. Look at the tables with `psql` (with Docker: `docker exec guide-pg psql -U postgres guide`):

```sql
select id, text from notes;
select name, left(hash, 32) as hash from users;
```

```text
 id |        text
----+--------------------
  1 | kept in PostgreSQL
(1 row)

 name |               hash
------+----------------------------------
 ann  | $pbkdf2-sha256$i=600000$sZWVTVfQ
(1 row)
```

The password is not in the table, only its hash: the text `$pbkdf2-sha256$i=600000$SALT$HASH` names the method, the number of rounds, a random salt and the result.

The stack has TLS 1.3 ([`tls`](tls/README.md), used by [`https`](https/README.md), [`client`](client/README.md) and [`postgres`](postgres/README.md)). The app uses it for the database only when you ask with the two variables, and only with the certificate checked. In code, give `Config::tls` the roots that you trust, as the [`postgres`](postgres/README.md#tls) README says.

## 5. How the app works

Six small files. Read them in this order.

### The data: `store.rt`

The routes never mention PostgreSQL. They talk to a `Store`, a **trait** (a list of functions that a type can promise to have). `Memory` is one that keeps everything in a `Vec`. The tests and your first try use it.

<!-- file: stack/guide/src/store.rt -->
```rust
//! Where the app keeps its data. The routes talk to this trait only, so
//! the same app runs on memory (tests, a first try) and on PostgreSQL.

use crate::MAX_NOTES;

/// A store that failed. The text is for the log, never for the browser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreError(pub String);

/// What the app asks of the place where its data is.
pub trait Store: Send {
    /// The newest `MAX_NOTES` notes, oldest first.
    fn notes(&mut self) -> Result<Vec<String>, StoreError>;
    /// Adds a note. Past `MAX_NOTES`, the oldest is dropped.
    fn add_note(&mut self, text: &str) -> Result<(), StoreError>;
    /// Adds a user. `false` when the name is taken.
    fn add_user(&mut self, name: &str, hash: &str) -> Result<bool, StoreError>;
    /// The stored password hash of a user.
    fn hash_of(&mut self, name: &str) -> Result<Option<String>, StoreError>;
}

/// Everything in memory, gone when the program ends.
#[derive(Default)]
pub struct Memory {
    notes: Vec<String>,
    users: Vec<(String, String)>,
}

impl Store for Memory {
    fn notes(&mut self) -> Result<Vec<String>, StoreError> {
        Ok(self.notes.clone())
    }

    fn add_note(&mut self, text: &str) -> Result<(), StoreError> {
        if self.notes.len() == MAX_NOTES {
            self.notes.remove(0);
        }
        self.notes.push(text.to_string());
        Ok(())
    }

    fn add_user(&mut self, name: &str, hash: &str) -> Result<bool, StoreError> {
        if self.users.iter().any(|(taken, _)| taken == name) {
            return Ok(false);
        }
        self.users.push((name.to_string(), hash.to_string()));
        Ok(true)
    }

    fn hash_of(&mut self, name: &str) -> Result<Option<String>, StoreError> {
        Ok(self.users.iter().find(|(user, _)| user == name).map(|(_, hash)| hash.clone()))
    }
}
```

### Reading a form: `form.rt`

A browser sends a form as `name=ann&text=hello+world%21`. A `+` is a space and `%21` is a byte written in hex. `percent_decode` from `http` does the second; the first is one `replace`. The function refuses a body that is not valid, and one with more than 20 fields.

<!-- file: stack/guide/src/form.rt -->
```rust
//! Reads the body of an HTML form: `application/x-www-form-urlencoded`
//! (WHATWG URL Standard, section 5.1). Pure: bytes in, fields out.

use http::router::percent_decode;

/// The most fields one form may have.
pub const MAX_FIELDS: usize = 20;

/// The fields of a form body, in the order sent. `a=1&b=x+y%21` is
/// `[("a", "1"), ("b", "x y!")]`. A `+` is a space, `%XX` is a byte, and a
/// field with no `=` has an empty value. Empty pieces (`a=1&&b=2`) are
/// skipped. A body that is not UTF-8, has a bad `%XX` or has more than
/// `MAX_FIELDS` fields is not a form.
pub fn parse(body: &[u8]) -> Result<Vec<(String, String)>, &'static str> {
    let text = std::str::from_utf8(body).map_err(|_| "the form is not UTF-8")?;
    let mut fields = Vec::new();
    for piece in text.split('&').filter(|piece| !piece.is_empty()) {
        if fields.len() == MAX_FIELDS {
            return Err("the form has too many fields");
        }
        let (name, value) = piece.split_once('=').unwrap_or((piece, ""));
        fields.push((decode(name)?, decode(value)?));
    }
    Ok(fields)
}

/// One name or value of a form: `+` is a space, and `%XX` is a byte.
fn decode(part: &str) -> Result<String, &'static str> {
    percent_decode(&part.replace('+', " ")).ok_or("the form has a bad %-escape")
}

/// The first field called `name`.
pub fn get<'a>(fields: &'a [(String, String)], name: &str) -> Option<&'a str> {
    fields.iter().find(|(field, _)| field == name).map(|(_, value)| value.as_str())
}
```

### The pages: `pages.rt`

A page is a tree of elements, which `ui` renders to text. Every text that you give it is escaped, so a note that says `<script>` shows as those characters and never runs. That is why the app never builds HTML from strings.

<!-- file: stack/guide/src/pages.rt -->
```rust
//! The two pages, built as `ui` element trees and rendered on the server.
//! Every text goes through `ui`, which escapes it, so a note or a name can
//! never add markup or script.

use ui::element::{Element, Node};
use ui::render::render_to_string;

/// A tag with attributes and children. The names are constants of this
/// file, so a bad one is a bug here and stops the program.
fn tag(name: &str, attrs: &[(&str, &str)], children: Vec<Element>) -> Element {
    let mut node = Node::new(name).expect("a constant tag");
    for (key, value) in attrs {
        node = node.attr(key, value).expect("a constant attribute");
    }
    Element::node(node.with_children(children).expect("constant children"))
}

/// A tag with only text in it.
fn text(tag_name: &str, words: &str) -> Element {
    tag(tag_name, &[], vec![Element::text(words)])
}

/// A whole page with `title` and `body`.
fn document(title: &str, body: Vec<Element>) -> String {
    let head = tag("head", &[], vec![tag("meta", &[("charset", "utf-8")], vec![]), text("title", title)]);
    let html = tag("html", &[("lang", "en")], vec![head, tag("body", &[], body)]);
    format!("<!DOCTYPE html>{}", render_to_string(&html))
}

/// A form that posts to `action` with one button.
fn button_form(action: &str, label: &str) -> Element {
    tag("form", &[("method", "post"), ("action", action)], vec![tag("button", &[("type", "submit")], vec![Element::text(label)])])
}

/// A labeled input; `id` ties the label to it.
fn field(id: &str, name: &str, kind: &str, label: &str, autocomplete: &str) -> Element {
    tag(
        "p",
        &[],
        vec![
            tag("label", &[("for", id)], vec![Element::text(label)]),
            tag(
                "input",
                &[("id", id), ("name", name), ("type", kind), ("autocomplete", autocomplete), ("required", "")],
                vec![],
            ),
        ],
    )
}

/// The home page: the notes, and a form to add one when `user` is signed in.
pub fn home(notes: &[String], user: Option<&str>) -> String {
    let mut body = vec![text("h1", "Notes")];
    match user {
        Some(name) => {
            body.push(text("p", &format!("Signed in as {name}.")));
            body.push(button_form("/logout", "Sign out"));
            body.push(tag(
                "form",
                &[("method", "post"), ("action", "/notes")],
                vec![
                    tag(
                        "p",
                        &[],
                        vec![
                            tag("label", &[("for", "text")], vec![Element::text("New note")]),
                            tag("input", &[("id", "text"), ("name", "text"), ("maxlength", "500"), ("required", "")], vec![]),
                        ],
                    ),
                    tag("button", &[("type", "submit")], vec![Element::text("Add note")]),
                ],
            ));
        }
        None => body.push(tag(
            "p",
            &[],
            vec![tag("a", &[("href", "/login")], vec![Element::text("Sign in or create an account")]), Element::text(" to add notes.")],
        )),
    }
    let mut list = Node::new("ul").expect("a constant tag").attr("id", "notes").expect("a constant attribute");
    for (i, note) in notes.iter().enumerate() {
        list = list.child(Element::node(Node::new("li").expect("a constant tag").key(&i.to_string()).child(Element::text(note)).expect("a text child"))).expect("keys differ");
    }
    body.push(Element::node(list));
    document("Notes", body)
}

/// The sign-in and sign-up forms, with a message above them when there is one.
pub fn login(message: Option<&str>) -> String {
    let mut body = vec![text("h1", "Sign in")];
    if let Some(message) = message {
        body.push(tag("p", &[("role", "alert")], vec![Element::text(message)]));
    }
    body.push(tag(
        "form",
        &[("method", "post"), ("action", "/login")],
        vec![
            field("login-name", "name", "text", "Name", "username"),
            field("login-password", "password", "password", "Password", "current-password"),
            tag("button", &[("type", "submit")], vec![Element::text("Sign in")]),
        ],
    ));
    body.push(text("h2", "New here?"));
    body.push(tag(
        "form",
        &[("method", "post"), ("action", "/signup")],
        vec![
            field("signup-name", "name", "text", "Name", "username"),
            field("signup-password", "password", "password", "Password", "new-password"),
            tag("button", &[("type", "submit")], vec![Element::text("Create account")]),
        ],
    ));
    document("Sign in", body)
}
```

### The app: `lib.rt`

The top of the file says what the app promises. Each line is a test in `tests.rt`:

<!-- file: stack/guide/src/lib.rt -->
```rust
#![dialect(Rust)]

//! `guide`: the app that `stack/GUIDE.md` builds: a page, a JSON API, a
//! form, a login with a session, and data in PostgreSQL. `ui` renders the
//! pages, `json` reads and writes the API, `http` routes, `session` and
//! `auth` log people in, and `postgres` keeps the data.
//!
//! Owns: the routes, the rules for a name, a password and a note, and how a
//! login becomes a session. Never absorbs: the socket (`main.rt`), the
//! clock and the random source (they come in through `Settings`), and the
//! storage (`Store`, with `Memory` and `Database`).
//!
//! The properties it keeps, tested in `tests.rt`:
//!
//! - A note shows on the page exactly as typed, escaped, so it can never add
//!   markup or script. A note has 1 to `MAX_NOTE` characters and no U+0000
//!   (no page can show it); anything else is refused with 400 and changes
//!   nothing. The list keeps the newest `MAX_NOTES`, the oldest goes first.
//! - Reading is open. Adding a note, by the form or by the API, needs a
//!   session: without one the form goes to `/login` and the API answers 401.
//!   A cookie that was changed, or is older than `SESSION_SECONDS`, is no
//!   session.
//! - A name is 3 to 32 letters, digits and `_`; a password is 8 to 200
//!   bytes. A password is stored only as its `auth` hash, never as typed.
//! - A wrong password and an unknown name get the same answer, so the
//!   login does not tell who has an account. A name that is taken gets 409.
//! - The session cookie is `HttpOnly`, `SameSite=Lax` and, unless the
//!   settings turn it off for plain-HTTP development, `Secure` with the
//!   `__Host-` prefix. Signing out deletes it.
//! - A POST that comes from another site (an `Origin` that is not our
//!   `Host`, or `Sec-Fetch-Site` other than `same-origin` and `none`) gets
//!   403 and changes nothing.
//! - A store that fails gives 500 with no detail, and the app goes on.
//!
//! Not here: a limit on login tries (a hash costs the server real time, so
//! put a limit in front), a way to end a session on the server before its
//! time (the cookie is signed, not looked up), and TLS (see `server`).
```

Then what it uses, and its limits:

<!-- file: stack/guide/src/lib.rt -->
```rust
pub mod database;
pub mod form;
pub mod pages;
pub mod store;

use auth::password;
use http::response::Response;
use http::router::Router;
use json::Value;
use server::{Call, Handler};
use session::cookie::{Cookies, SetCookie};
use session::signed::{self, Keys, Policy};
use std::sync::{Arc, Mutex, MutexGuard};
use store::Store;

pub const MAX_NOTE: usize = 500;
pub const MAX_NOTES: usize = 100;
/// How long a login lasts.
pub const SESSION_SECONDS: u64 = 3600;
/// The most iterations a stored hash may ask of one login check.
const MAX_ITERATIONS: u32 = 1_000_000;
```

A `Settings` holds what the app takes from the outside world: the keys that sign cookies, the clock and the random source. They are arguments, not calls inside the code, so a test can set the time and the "random" bytes. `App` is one store behind a `Mutex` (one request at a time uses it), and these settings.

<!-- file: stack/guide/src/lib.rt -->
```rust
/// What the app takes from outside: keys, the clock, the random source.
pub struct Settings {
    /// 32 bytes or more each, newest first.
    pub keys: Keys,
    /// `true` for the `Secure` cookie, which browsers send only over HTTPS
    /// (a proxy that ends TLS is enough). `false` only for plain-HTTP
    /// development.
    pub secure: bool,
    /// PBKDF2 iterations for a new password: `password::RECOMMENDED_ITERATIONS`.
    pub iterations: u32,
    /// Seconds since 1970.
    pub now: Box<dyn Fn() -> u64 + Send + Sync>,
    /// Fills the buffer with random bytes; `false` when it cannot.
    pub random: Box<dyn Fn(&mut [u8]) -> bool + Send + Sync>,
}

/// The running app: its store, its settings and what a login needs.
struct App {
    store: Mutex<Box<dyn Store>>,
    settings: Settings,
    /// The hash that an unknown name is checked against, so that it costs
    /// the same as a known one.
    decoy: String,
}

const LOGIN_FAILED: &str = "wrong name or password";
```

`app` makes the router. Each route is a function from the app and the call to a response, and `route` wraps it in a handler that holds the app. The **decoy** is a hash of a password that nobody has. A login for a name that does not exist is checked against it, so that it takes the same time as a login for a name that does:

<!-- file: stack/guide/src/lib.rt -->
```rust
/// The app's routes over a store.
pub fn app(store: Box<dyn Store>, settings: Settings) -> Result<Router<Handler>, String> {
    let decoy = new_hash(&settings, "a password nobody has")?;
    let app = Arc::new(App { store: Mutex::new(store), settings, decoy });
    let router = Router::new();
    let router = route(router, "GET", "/", &app, home);
    let router = route(router, "GET", "/login", &app, |_, _| login_page(200, None));
    let router = route(router, "POST", "/login", &app, log_in);
    let router = route(router, "POST", "/signup", &app, sign_up);
    let router = route(router, "POST", "/logout", &app, log_out);
    let router = route(router, "POST", "/notes", &app, add_from_form);
    let router = route(router, "GET", "/api/notes", &app, api_list);
    let router = route(router, "POST", "/api/notes", &app, api_add);
    Ok(router.route("GET", "/health", Box::new(|_: &Call| Response::text(200, "ok")) as Handler))
}

/// `router` with one more route, whose handler gets the app as well as the call.
fn route(router: Router<Handler>, method: &str, path: &str, app: &Arc<App>, run: fn(&App, &Call) -> Response) -> Router<Handler> {
    let app = app.clone();
    router.route(method, path, Box::new(move |call: &Call| run(&app, call)) as Handler)
}
```

#### Who is signed in

A session is a cookie called `__Host-sid` (`sid` in the plain-HTTP try of part 3). Its value is the name of the user, a time and a signature that only this server can make. `start_session` makes the cookie. `user` reads it back and checks the signature and the age. A cookie that was changed, or is older than an hour, is no session. The `__Host-` prefix makes a browser keep the cookie only if it is `Secure` (sent over HTTPS only), has no `Domain` (this host only) and has `Path=/`. That is why the plain-HTTP try drops the prefix.

<!-- file: stack/guide/src/lib.rt -->
```rust
impl App {
    /// The store, locked. A panic while it was held does not lock everyone out.
    fn store(&self) -> MutexGuard<'_, Box<dyn Store>> {
        self.store.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The name of the session cookie. A browser takes a `__Host-` cookie only over HTTPS.
    fn cookie_name(&self) -> &'static str {
        if self.settings.secure { "__Host-sid" } else { "sid" }
    }

    /// Who is signed in: the name in a valid session cookie.
    fn user(&self, call: &Call) -> Option<String> {
        let cookies = Cookies::from_request(call.request);
        let now = (self.settings.now)();
        let verified = signed::read(&self.settings.keys, self.cookie_name(), &cookies, now, &Policy::new(SESSION_SECONDS)).ok()?;
        String::from_utf8(verified.payload).ok()
    }

    /// `response` with a new session for `name`, going back to the home page.
    fn start_session(&self, name: &str) -> Response {
        let now = (self.settings.now)();
        let issued = signed::issue(&self.settings.keys, self.cookie_name(), name.as_bytes(), now, &Policy::new(SESSION_SECONDS));
        let response = redirect("/");
        match issued.and_then(|cookie| cookie.secure(self.settings.secure).add_to(response)) {
            Ok(response) => response,
            Err(_) => server_error(),
        }
    }
}
```

Small helpers for answers. The one to notice is `store_failed`: the reason goes to the log and the browser gets `something went wrong`, so a database error never shows its SQL or its host to a stranger.

<!-- file: stack/guide/src/lib.rt -->
```rust
/// Sends the browser to `to` with a GET, also after a POST.
fn redirect(to: &str) -> Response {
    Response::new(303).header("Location", to).expect("a constant header")
}

/// The answer to a fault of ours: it says no more than that there was one.
fn server_error() -> Response {
    Response::text(500, "something went wrong")
}

/// Logs what failed, and tells the browser nothing about it.
fn store_failed(why: store::StoreError) -> Response {
    eprintln!("guide: the store failed: {}", why.0);
    server_error()
}

/// `response` with `body`, whose content type is `kind`.
fn with_type(mut response: Response, kind: &str, body: String) -> Response {
    response.body = body.into_bytes();
    response.header("Content-Type", kind).expect("constant header")
}

/// A page as a response.
fn html(status: u16, page: String) -> Response {
    with_type(Response::new(status), "text/html; charset=utf-8", page)
}

/// The page with the sign-in and sign-up forms, and `message` above them.
fn login_page(status: u16, message: Option<&str>) -> Response {
    html(status, pages::login(message))
}
```

A browser sends a form from any site to any site, with your cookie. `SameSite=Lax` stops the cookie on most of those, and this check is a second layer: a POST whose `Origin` is not our own `Host` (or is `http://` when the app is `Secure`), or that the browser marks as from another site (`Sec-Fetch-Site`), is refused.

<!-- file: stack/guide/src/lib.rt -->
```rust
/// A request that a browser sent for another site. Browsers say so in
/// `Origin` (the page that sent it) and `Sec-Fetch-Site`. `curl` sends
/// neither, and is let through.
fn cross_site(app: &App, call: &Call) -> bool {
    let request = call.request;
    if let Some(site) = request.header("Sec-Fetch-Site") {
        if site != "same-origin" && site != "none" {
            return true;
        }
    }
    // With a `Secure` cookie the app is reached over TLS, and an `http://` page of its name is another site.
    match (request.header("Origin"), request.header("Host")) {
        (Some(origin), Some(host)) => !http::origin::is_this_site(origin, host, app.settings.secure),
        (Some(_), None) => true,
        (None, _) => false,
    }
}
```

#### Notes

The page, the two ways to add a note, and the rule for a note. The API and the form share `check_note`, so they cannot disagree.

<!-- file: stack/guide/src/lib.rt -->
```rust
/// `GET /`: the notes, and the form for a new one when signed in.
fn home(app: &App, call: &Call) -> Response {
    let notes = match app.store().notes() {
        Ok(notes) => notes,
        Err(why) => return store_failed(why),
    };
    html(200, pages::home(&notes, app.user(call).as_deref()))
}

/// `GET` of the API: every note, as JSON.
fn api_list(app: &App, _: &Call) -> Response {
    match app.store().notes() {
        Ok(notes) => {
            let items = notes.into_iter().map(Value::String).collect();
            with_type(Response::new(200), "application/json", json::encode(&Value::Object(vec![("notes".into(), Value::Array(items))].into())))
        }
        Err(why) => store_failed(why),
    }
}

/// `POST` of the API: adds the note of a JSON body, and answers how many there are.
fn api_add(app: &App, call: &Call) -> Response {
    if cross_site(app, call) {
        return Response::text(403, "cross-site request");
    }
    if app.user(call).is_none() {
        return Response::text(401, "sign in first");
    }
    let note = match read_note(call.body) {
        Ok(note) => note,
        Err(why) => return Response::text(400, why),
    };
    let mut store = app.store();
    let counted = store.add_note(&note).and_then(|()| store.notes());
    match counted {
        Ok(notes) => {
            let count = Value::Object(vec![("count".into(), Value::Number(notes.len() as f64))].into());
            with_type(Response::new(201), "application/json", json::encode(&count))
        }
        Err(why) => store_failed(why),
    }
}

/// Adds the note of the home page's form, and goes back to that page.
fn add_from_form(app: &App, call: &Call) -> Response {
    if cross_site(app, call) {
        return Response::text(403, "cross-site request");
    }
    if app.user(call).is_none() {
        return redirect("/login");
    }
    let fields = match form::parse(call.body) {
        Ok(fields) => fields,
        Err(why) => return Response::text(400, why),
    };
    let note = match check_note(form::get(&fields, "text").unwrap_or("")) {
        Ok(note) => note,
        Err(why) => return Response::text(400, why),
    };
    match app.store().add_note(note) {
        Ok(()) => redirect("/"),
        Err(why) => store_failed(why),
    }
}

/// `{"text": "..."}` and nothing else.
fn read_note(body: &[u8]) -> Result<String, &'static str> {
    let text = std::str::from_utf8(body).map_err(|_| "the body is not UTF-8")?;
    let value = json::decode(text).map_err(|_| "the body is not JSON")?;
    let Value::Object(entries) = value else { return Err("send {\"text\": \"...\"}") };
    let [(key, Value::String(note))] = entries.as_slice() else { return Err("send {\"text\": \"...\"}") };
    if key != "text" {
        return Err("send {\"text\": \"...\"}");
    }
    check_note(note).map(str::to_string)
}

/// `note` when it may be stored, else why not.
fn check_note(note: &str) -> Result<&str, &'static str> {
    // No page can show U+0000: a parser drops it (see `ui::render`).
    if note.contains('\0') {
        return Err("the note has a NUL character");
    }
    match note.chars().count() {
        0 => Err("the note is empty"),
        n if n > MAX_NOTE => Err("the note is longer than 500 characters"),
        _ => Ok(note),
    }
}
```

#### Accounts

A name is 3 to 32 letters, digits and `_`; a password is 8 to 200 bytes. Sign-up hashes the password with a salt (random bytes, so two people with the same password have different hashes) and stores the hash. Sign-in finds the hash, and checks the password against it. A wrong password, an unknown name and a name that cannot be a name all give the same answer.

<!-- file: stack/guide/src/lib.rt -->
```rust
/// Whether `name` may be the name of an account.
fn valid_name(name: &str) -> bool {
    (3..=32).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Whether `password` has a length that an account may use.
fn valid_password(password: &str) -> bool {
    (8..=200).contains(&password.len())
}

/// The `name` and `password` of a sign-in or sign-up form.
fn credentials(call: &Call) -> Result<(String, String), Response> {
    let fields = form::parse(call.body).map_err(|why| login_page(400, Some(why)))?;
    let name = form::get(&fields, "name").unwrap_or("").to_string();
    let password = form::get(&fields, "password").unwrap_or("").to_string();
    Ok((name, password))
}

/// The hash of `password` that is stored, with a new random salt.
fn new_hash(settings: &Settings, password: &str) -> Result<String, String> {
    let mut salt = [0u8; 16];
    if !(settings.random)(&mut salt) {
        return Err("no random bytes for a salt".to_string());
    }
    password::hash(password.as_bytes(), &salt, settings.iterations).map_err(|why| format!("cannot hash a password: {why:?}"))
}

/// Makes an account and signs it in.
fn sign_up(app: &App, call: &Call) -> Response {
    if cross_site(app, call) {
        return Response::text(403, "cross-site request");
    }
    let (name, password) = match credentials(call) {
        Ok(pair) => pair,
        Err(response) => return response,
    };
    if !valid_name(&name) {
        return login_page(400, Some("a name is 3 to 32 letters, digits or _"));
    }
    if !valid_password(&password) {
        return login_page(400, Some("a password is 8 to 200 bytes"));
    }
    let Ok(hash) = new_hash(&app.settings, &password) else { return server_error() };
    match app.store().add_user(&name, &hash) {
        Ok(true) => app.start_session(&name),
        Ok(false) => login_page(409, Some("that name is taken")),
        Err(why) => store_failed(why),
    }
}

/// Checks a name and a password, and starts a session. The answer never tells which was wrong.
fn log_in(app: &App, call: &Call) -> Response {
    if cross_site(app, call) {
        return Response::text(403, "cross-site request");
    }
    let (name, password) = match credentials(call) {
        Ok(pair) => pair,
        Err(response) => return response,
    };
    if !valid_name(&name) || !valid_password(&password) {
        return login_page(401, Some(LOGIN_FAILED));
    }
    let stored = match app.store().hash_of(&name) {
        Ok(stored) => stored,
        Err(why) => return store_failed(why),
    };
    // An unknown name is checked against the decoy, so it takes as long.
    let known = stored.is_some();
    let hash = stored.as_deref().unwrap_or(&app.decoy);
    match password::verify(password.as_bytes(), hash, MAX_ITERATIONS) {
        Ok(true) if known => app.start_session(&name),
        Ok(_) => login_page(401, Some(LOGIN_FAILED)),
        Err(why) => {
            eprintln!("guide: a stored hash is not usable: {why:?}");
            server_error()
        }
    }
}
```

<!-- file: stack/guide/src/lib.rt -->
```rust
/// Signs out: the browser is told to delete its cookie.
fn log_out(app: &App, call: &Call) -> Response {
    if cross_site(app, call) {
        return Response::text(403, "cross-site request");
    }
    let gone = SetCookie::delete(app.cookie_name()).secure(app.settings.secure).add_to(redirect("/"));
    gone.unwrap_or_else(|_| server_error())
}
```

<!-- file: stack/guide/src/lib.rt -->
```rust
#[cfg(test)]
mod tests;
```

### PostgreSQL: `database.rt`

The same `Store`, on a `postgres::Connection`. Values go beside the SQL as `$1`, `$2`, never inside it, so no input can change what a statement does. Adding a note and trimming the table to the newest 100 happen in one transaction. If the connection breaks (the server restarted, a statement took too long, a hosted server ended an idle session), the next call opens a new one, and a connection that nobody has used for 30 seconds is closed and opened again, so that a request does not have to be the one that finds out.

`config_from` reads the variables that `psql` does. TLS is on only for `PGSSLMODE=verify-full` with `PGSSLROOTCERT=FILE`: the certificate has to lead to a root in that file and be for `PGHOST`. Any other `PGSSLMODE` (an empty one too), a missing or unreadable file, and a file with no certificate in it are refused with a sentence that says what to change, so the app never connects with less checking than the variables ask for. So is `PGCHANNELBINDING=require`, which some connection strings carry: the client does no channel binding, and says so instead of ignoring the word. With neither variable the connection is plain, as in the first way of part 4.

<!-- file: stack/guide/src/database.rt -->
```rust
//! The store on PostgreSQL. Every value goes beside the SQL as a `$1`
//! parameter, never into it.

use crate::store::{Store, StoreError};
use crate::MAX_NOTES;
use postgres::{Config, Connection, Options};
use std::sync::Arc;
use std::time::{Duration, Instant};

const SCHEMA: [&str; 2] = [
    "CREATE TABLE IF NOT EXISTS users (name text PRIMARY KEY, hash text NOT NULL)",
    "CREATE TABLE IF NOT EXISTS notes (id bigserial PRIMARY KEY, text text NOT NULL)",
];

/// A connection that nobody has used for this long is not used again: the next
/// statement opens a new one. A hosted database that scales to zero ends idle
/// sessions, and a statement is better not the first thing to find out. Asking
/// the old one first (`SELECT 1`) would not do: where a firewall dropped it
/// without a word, the question waits for the whole limit of a statement.
const IDLE: Duration = Duration::from_secs(30);

/// One connection, opened again when it is no longer usable (the server
/// restarted, a statement timed out, it was idle and the server ended it).
pub struct Database {
    config: Config,
    connection: Option<Connection>,
    used: Instant,
}

/// What the store says of an error of the database.
fn failed(error: postgres::Error) -> StoreError {
    StoreError(error.to_string())
}

impl Database {
    /// Connects, and creates the tables if they are not there. Fails when
    /// the database cannot be reached, so a wrong password stops the
    /// program at the start and not at the first request.
    pub fn connect(config: Config) -> Result<Database, StoreError> {
        let mut database = Database { config, connection: None, used: Instant::now() };
        database.connection()?;
        Ok(database)
    }

    /// The connection, opened again when it is broken or was idle for too long.
    fn connection(&mut self) -> Result<&mut Connection, StoreError> {
        if self.used.elapsed() > IDLE {
            self.connection = None;
        }
        self.used = Instant::now();
        if !self.connection.as_ref().is_some_and(Connection::is_usable) {
            let mut connection = Connection::connect(&self.config, &Options::default()).map_err(failed)?;
            for sql in SCHEMA {
                connection.execute(sql, &[]).map_err(failed)?;
            }
            self.connection = Some(connection);
        }
        Ok(self.connection.as_mut().expect("opened above"))
    }
}

impl Store for Database {
    fn notes(&mut self) -> Result<Vec<String>, StoreError> {
        let keep = MAX_NOTES as i32;
        let rows = self
            .connection()?
            .query("SELECT text FROM notes ORDER BY id DESC LIMIT $1::int", &[&keep])
            .map_err(failed)?;
        let mut notes = Vec::new();
        for row in &rows {
            notes.push(row.get_text(0).map_err(failed)?.unwrap_or_default().to_string());
        }
        notes.reverse();
        Ok(notes)
    }

    fn add_note(&mut self, text: &str) -> Result<(), StoreError> {
        let keep = MAX_NOTES as i32;
        let mut transaction = self.connection()?.transaction().map_err(failed)?;
        transaction.execute("INSERT INTO notes (text) VALUES ($1)", &[&text]).map_err(failed)?;
        let sql = "DELETE FROM notes WHERE id NOT IN (SELECT id FROM notes ORDER BY id DESC LIMIT $1::int)";
        transaction.execute(sql, &[&keep]).map_err(failed)?;
        transaction.commit().map_err(failed)
    }

    fn add_user(&mut self, name: &str, hash: &str) -> Result<bool, StoreError> {
        let sql = "INSERT INTO users (name, hash) VALUES ($1, $2) ON CONFLICT DO NOTHING";
        Ok(self.connection()?.execute(sql, &[&name, &hash]).map_err(failed)? == 1)
    }

    fn hash_of(&mut self, name: &str) -> Result<Option<String>, StoreError> {
        let rows = self.connection()?.query("SELECT hash FROM users WHERE name = $1", &[&name]).map_err(failed)?;
        match rows.get(0) {
            Some(row) => Ok(row.get_text(0).map_err(failed)?.map(str::to_string)),
            None => Ok(None),
        }
    }
}

/// The settings from the variables that `psql` reads: `PGHOST`, `PGPORT`
/// (5432), `PGUSER`, `PGPASSWORD`, `PGDATABASE`, and for TLS `PGSSLMODE` and
/// `PGSSLROOTCERT`. `var` gives a variable, `read` gives the text of a file.
/// `Ok(None)` means no `PGHOST`: keep the data in memory.
///
/// TLS is `verify-full` or nothing: `PGSSLMODE=verify-full` with
/// `PGSSLROOTCERT=FILE` (PEM) checks the server's certificate against the
/// roots in that file and the name in `PGHOST`; with neither variable the
/// connection is plain, as before. Anything else is refused with a sentence
/// that says what to change, so a setting is never quietly weaker than it
/// looks. That includes a `PGSSLMODE` that is set and empty, which `psql`
/// refuses too, and `PGCHANNELBINDING=require` (the word in the connection
/// strings of some hosts): the client does no channel binding, so it says so
/// and does not connect.
pub fn config_from(
    var: &dyn Fn(&str) -> Option<String>,
    read: &dyn Fn(&str) -> Result<String, String>,
) -> Result<Option<Config>, String> {
    let (mode, root) = (var("PGSSLMODE"), var("PGSSLROOTCERT").filter(|file| !file.is_empty()));
    match var("PGCHANNELBINDING").as_deref() {
        None | Some("disable" | "prefer") => {}
        Some("require") => {
            return Err("PGCHANNELBINDING=require is not supported: this client does no channel binding (SCRAM-SHA-256-PLUS). Leave it out: PGSSLMODE=verify-full checks the server's certificate and name".into());
        }
        Some(other) => return Err(format!("PGCHANNELBINDING={other} is not one of disable, prefer, require")),
    }
    let Some(host) = var("PGHOST") else {
        if mode.is_some() || root.is_some() {
            return Err("PGSSLMODE or PGSSLROOTCERT is set, but PGHOST is not, so there is no database to connect to".into());
        }
        return Ok(None);
    };
    let port = var("PGPORT").map_or(Ok(5432), |port| port.parse()).map_err(|_| "PGPORT is not a port")?;
    let user = var("PGUSER").ok_or("PGHOST is set, so PGUSER has to be")?;
    let mut config = Config::new(&host, port, &user);
    if let Some(password) = var("PGPASSWORD") {
        config = config.password(&password);
    }
    if let Some(database) = var("PGDATABASE") {
        config = config.database(&database);
    }
    match (mode.as_deref(), root) {
        (None, None) => Ok(Some(config)),
        (Some("verify-full"), Some(path)) => {
            if path == "system" {
                return Err("PGSSLROOTCERT=system is not supported: name the file with the root certificate".into());
            }
            let text = read(&path).map_err(|why| format!("PGSSLROOTCERT: cannot read {path}: {why}"))?;
            let roots = postgres::roots::from_pem(&text).map_err(|why| format!("PGSSLROOTCERT: {path}: {why}"))?;
            Ok(Some(config.tls(Arc::new(roots))))
        }
        (Some("verify-full"), None) => Err("PGSSLMODE=verify-full needs PGSSLROOTCERT, the file with the root certificate (PEM): the app has no roots of its own".into()),
        (Some(other), _) => Err(format!("PGSSLMODE={other} is not supported: use verify-full, or leave PGSSLMODE out to connect without TLS")),
        (None, Some(_)) => Err("PGSSLROOTCERT is set, but PGSSLMODE is not: set PGSSLMODE=verify-full to use it".into()),
    }
}
```

### Starting it: `main.rt`

The program reads its address, makes a signing key from 32 random bytes (so a restart signs everybody out), picks the store from the variables (`config_from`) and serves.

<!-- file: stack/guide/src/main.rt -->
```rust
#![dialect(Rust)]

//! Runs the guide app: `guide [ADDRESS]`, by default 0.0.0.0:8080 (the port
//! can also come from `PORT`, as container platforms set it).
//!
//! The data is in PostgreSQL when `PGHOST` is set, with `PGPORT` (5432),
//! `PGUSER`, `PGPASSWORD` and `PGDATABASE` as `psql` reads them, and in
//! memory otherwise. `PGSSLMODE=verify-full` with `PGSSLROOTCERT=FILE` adds
//! TLS (see `database::config_from`). `GUIDE_PLAIN_HTTP=1` turns off the
//! `Secure` flag of the session cookie, for a try on `http://127.0.0.1`.

use guide::database::{config_from, Database};
use guide::store::{Memory, Store};
use guide::Settings;
use session::signed::Keys;
use std::net::TcpListener;
use std::time::{SystemTime, UNIX_EPOCH};

/// The database that the environment names, or memory when it names none.
fn store() -> Result<Box<dyn Store>, String> {
    let var = |name: &str| std::env::var(name).ok();
    let read = |path: &str| std::fs::read_to_string(path).map_err(|why| why.to_string());
    let Some(config) = config_from(&var, &read)? else {
        eprintln!("guide: no PGHOST, so the data stays in memory");
        return Ok(Box::new(Memory::default()));
    };
    Ok(Box::new(Database::connect(config).map_err(|why| why.0)?))
}

/// Reads the settings, opens the database and serves until the program is stopped.
fn run() -> Result<(), String> {
    let address = std::env::args().nth(1).unwrap_or_else(|| format!("0.0.0.0:{}", std::env::var("PORT").unwrap_or_else(|_| "8080".into())));
    let mut key = [0u8; 32];
    crypto::random::fill(&mut key).map_err(|why| why.to_string())?;
    let settings = Settings {
        keys: Keys::new(&[&key]).map_err(|why| format!("{why:?}"))?,
        secure: std::env::var("GUIDE_PLAIN_HTTP").as_deref() != Ok("1"),
        iterations: auth::password::RECOMMENDED_ITERATIONS,
        now: Box::new(|| SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs())),
        random: Box::new(|buf| crypto::random::fill(buf).is_ok()),
    };
    let router = guide::app(store()?, settings)?;
    let listener = TcpListener::bind(&address).map_err(|why| format!("cannot listen on {address}: {why}"))?;
    eprintln!("guide: listening on http://{}", listener.local_addr().map_err(|why| why.to_string())?);
    server::serve(listener, router).map_err(|why| why.to_string())
}

fn main() {
    if let Err(why) = run() {
        eprintln!("guide: {why}");
        std::process::exit(1);
    }
}
```

## 6. Test it

```sh
stack/test.sh guide                  # the 23 tests, and this guide against the real program
python3 -B stack/controls.py guide   # plant one bug at a time; the named test must fail
```

A test sends a real request through the real routes and `server::handle`, over an in-memory pipe. Here is one. It signs up, then checks that a wrong password and an unknown name get the same answer:

<!-- file: stack/guide/src/tests.rt -->
```rust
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
```

`controls.py` is how the stack checks its tests. For each guard it plants the bug a careless change could make (the limit one too high, the check removed) in a copy, and requires that the one named test fails. A test that passes with the bug planted does not test it.

`guide/test.py`, which `test.sh` runs at its end, checks that every line of the files above is in this text and in the files, runs the steps of parts 1 and 3 against the programs that were just built, builds an app of your own as part 7 says, and, when `PGHOST` is set, runs the PostgreSQL steps as well. The `Database` store has no unit test: it needs a server, so this script is its test, and CI has no server for it yet.

## 7. Make it your own

An app of yours is a crate beside the others. Copy the guide's under a name of your own, here `myapp`, and give it a line in the list of `stack/test.sh`: its folder, its name and the crates it uses.

```sh
cp -r stack/guide stack/myapp
sed -i 's/guide::/myapp::/g' stack/myapp/src/main.rt
sed -i 's|^  "guide:guide:\(.*\)"$|&\n  "myapp:myapp:\1"|' stack/test.sh
stack/test.sh myapp
"$STACK_OUT/myapp" 127.0.0.1:8080
```

Then change it. The usual first changes are a new column (one line in `SCHEMA`, one in `Store`, one in `Memory`), a new page (one function in `pages.rt`, one route in `app`) and a new rule for a note (`check_note`, and a test).

To give a crate to everybody, give each claim in its doc a test, and each guard a control in `controls.py`. The [stack README](README.md) has the rules.

## 8. What is not here

- **TLS.** Put a reverse proxy in front that ends TLS, and bind the app to `127.0.0.1`. The [`server`](server/README.md) README has the Caddy file. Then drop `GUIDE_PLAIN_HTTP`, so that the cookie is `Secure`.
- **A limit on login tries.** A hash costs the server real time, so an attacker can use that. Rate-limit at the proxy.
- **Ending a session on the server.** The cookie is signed, not looked up. Signing out removes it from the browser, but a copy of it works until it expires, in an hour. The [`session`](session/README.md) README says how to keep a list of live sessions.
- **A key that survives a restart.** Each start makes a new key, so a restart signs everyone out.
- **A pool of connections.** One connection, used by one request at a time.
- **Migrations.** `CREATE TABLE IF NOT EXISTS` makes the tables once. A change to a table is yours to write.
- **Windows and macOS.** The Rattle compiler builds the stack for x86-64 Linux so far.

## 9. Where to go next

| You want | Read |
|---|---|
| Logs: one JSON line each, and one for each request | [`log`](log/README.md) |
| Counters, timings and health checks | [`metrics`](metrics/README.md) |
| Layers around every handler: CORS, gzip | [`middleware`](middleware/README.md) |
| Static files, with ranges and caching | [`files`](files/README.md), [`assets`](assets/README.md) |
| Background jobs and schedules | [`jobs`](jobs/README.md) |
| WebSockets, and calling your own functions from the page | [`ws`](ws/README.md), [`rpc`](rpc/README.md) |
| Pages that update in the browser | [`ui-state`](ui-state/README.md), [`ui-web`](ui-web/README.md), [`ui-live`](ui-live/README.md) |
| A small database in one file, with no server | [`db`](db/README.md) |
| Tokens for an API instead of cookies | [`auth`](auth/README.md) |
| Calling other servers | [`client`](client/README.md) |
| A container, a cloud, a function | [`cloud`](cloud/README.md), [`deploy`](deploy/README.md), [`serverless`](serverless/README.md) |
