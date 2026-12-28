# session

Cookies and signed sessions for the Rattle back end. Read a `Cookie` field, write a `Set-Cookie` field, sign a small value so that a browser can carry it, and keep the list of live session ids on the server so a logout can forget a session. The time and the keys are arguments, so the cookie and signing code reads no clock or random source; only `store::create` reads `crypto::random`, for a session id. Issue: [#277](https://github.com/openrattleorg/rattle/issues/277). It uses [`http`](../http/README.md) for `Request` and `Response`, [`crypto`](../crypto/README.md) for HMAC-SHA-256, the constant-time compare and the random source, and its end-to-end test runs through [`server`](../server/README.md).

| Module | What it does |
|---|---|
| `cookie` | `Cookies::from_request(&request)` reads every `Cookie` field. `SetCookie::new(name, value).max_age(3600).build()` writes a `Set-Cookie` value, `.add_to(response)` puts it on a response, and `SetCookie::delete(name)` removes a cookie |
| `signed` | `Keys::new(&[new, old])`, then `issue(&keys, "__Host-sid", payload, now, &Policy::new(3600))` makes the cookie and `read(&keys, "__Host-sid", &cookies, now, &policy)` checks it. `sign` and `verify` are the same on a bare value |
| `base64url` | `encode` and `decode`: RFC 4648 section 5 with no padding, and a reader that takes exactly what `encode` writes |
| `store` | The list of live session ids on the server, so a logout can forget a session. The `Store` trait (`create`, `create_with`, `get`, `renew`, `delete`, `delete_all`) and `Memory`, an in-memory store that is thread-safe, bounded and expiring, with the clock passed in |

```rust
let keys = Keys::new(&[&key_from_the_os])?;            // 32 bytes or more
let policy = Policy::new(3600);                         // one hour, 30 s of clock leeway
// log in:
let cookie = signed::issue(&keys, "__Host-sid", b"user=42", now, &policy)?;
let response = cookie.add_to(Response::text(200, "welcome"))?;
// later requests:
match signed::read(&keys, "__Host-sid", &Cookies::from_request(&request), now, &policy) {
    Ok(session) => { /* session.payload */ }
    Err(Failure::Expired) => { /* "your session ended, log in again" */ }
    Err(Failure::Absent | Failure::Invalid) => { /* not logged in */ }
}
```

## Standards

Cookies follow [RFC 6265](https://www.rfc-editor.org/rfc/rfc6265) and the server profile of its successor, [`draft-ietf-httpbis-rfc6265bis`](https://datatracker.ietf.org/doc/draft-ietf-httpbis-rfc6265bis/). The IESG approved it as a Proposed Standard in December 2025, and it is RFC-to-be 10025, in the RFC editor's final review; it was not yet published as an RFC when this crate was written (20 December 2026). It obsoletes RFC 6265, so the crate follows the draft where they differ: a quote around a value is part of the value, a name is a token, a name must not be empty, no field may repeat an attribute or a cookie name, the prefixes are matched without regard to case, the limits are 4096 bytes for name and value and 1024 for an attribute value, and a lifetime is at most 400 days. When the RFC appears, check the section numbers named in the code.

## Reading `Cookie`

| Input | Result |
|---|---|
| `a=1; b=2`, `a=1;b=2`, spaces or tabs around names and values | pairs `a`, `b` |
| More than one `Cookie` field | read as one list, in order |
| A name that occurs twice | both are kept, in the order sent: `get` is the first, `all` is each |
| `"x"` with quotes | the value is `"x"`, quotes included |
| No `=`, an empty name, a name that is not a token, a value with a space, comma, backslash, stray quote, control byte or byte over 127, a pair over 4096 bytes | that pair is ignored; the others are read |

Names are case sensitive. The head size is limited by `http` (16 KiB).

## Writing `Set-Cookie`

`SetCookie::new` starts from `Path=/; Secure; HttpOnly; SameSite=Lax` and no `Domain`, which keeps a cookie to the host that set it. Nothing is cleaned up: `build` returns an `Invalid` that says what is wrong, for each of these.

- A name that is not a token, a value that is not cookie octets, a path or a domain that holds a control byte, `;`, a space where it may not be, or anything else that could end the field or start another attribute.
- `__Secure-` without `Secure`, and `__Host-` without `Secure`, with a `Domain`, or with a `Path` other than `/`. The prefixes are matched in any case, as browsers do.
- `SameSite=None` without `Secure`.
- A lifetime is `Max-Age` in seconds, up to 400 days. There are no dates, so no clock format to get wrong.

Turn `Secure` off only for plain-HTTP development, and use a `__Host-` name for a session. A cookie is deleted with `SetCookie::delete(name)` plus the same `path` and `domain` that set it.

## Signed sessions

The value is `base64url(issued || payload) "." base64url(mac)`. `issued` is 8 bytes, big endian, in seconds. The mac is HMAC-SHA-256 over a fixed tag, the length and bytes of the cookie's name, and `issued || payload`, compared with `crypto::ct::eq` (no early exit). The name is signed, so a value copied into another cookie does not verify there.

| Rule | Why |
|---|---|
| `read` says `Absent`, `Expired` or `Invalid`, nothing finer | `Expired` is only told for a value we signed, so it gives a forger nothing; every other reason (format, signature, other name, from the future, twice) is the same answer |
| A value issued more than `leeway` seconds in the future is `Invalid` | A clock a little off is fine, a value from next year is not. Leeway does not stretch `max_age` |
| `Keys::new(&[newest, older, ...])`: the first key signs, all verify, and every key is tried every time | Replace a key without logging everybody out: put the new key first, and drop the old one once `max_age` has passed. `Verified::stale_key` tells you to send a fresh cookie |
| Every key must be 32 bytes or more, and there are at most 8 | Under 32 bytes the mac is weaker than its length (RFC 2104 section 3). `Debug` never shows a key |
| A name sent twice is `Invalid` | A site on a sibling domain can add a second cookie with the same name, perhaps its own valid session. Taking the first or the last would let it choose |
| `base64url` reads one spelling only | The mac is over bytes. A second spelling of the same bytes would be a second text that is "signed" |

### What this does not do

**The content is signed, not encrypted.** Whoever has the cookie can read the payload, and the browser's owner has it. Put an identifier in it, never a secret or anything the user may not see. (Encryption needs an AEAD cipher, which `crypto` does not have yet.)

**A signed cookie can be played back until it expires.** The value is a bearer token: if it is copied (from a stolen device, a log, an extension), the copy works as long as `max_age` allows, and signing it again changes nothing for the copy. So:

- Keep `max_age` short, and send a fresh cookie when `stale_key` says so, or when a value is half its age.
- For a real logout, signing is not enough: the server has to forget the session. `store` keeps that list: put a random session id in the payload (`store::create` or `store::create_with` makes one), keep the id in the store, and on logout delete the id and send `SetCookie::delete`. `read` is followed by a lookup of the id in the store. Without the lookup, `SetCookie::delete` only asks the browser to drop its copy.
- To end every session at once (a leaked key, a password change for all), remove the key from `Keys`, or call `store::delete_all` for each user.
- Keep the cookie `Secure` and `HttpOnly` (the defaults), so a script and a plain-HTTP link cannot read it.

The signature stops forgery and change, not theft. A form that changes state still needs a defence against cross-site requests (`SameSite=Lax` is one layer, not all of them).

## Live sessions

`store` keeps the list of live session ids on the server, so that a logout can forget a session. The flow:

1. **Log in.** `store::create(user, now, ttl)` (or `store::create_with(user, random, now, ttl)` with bytes the caller passes) makes a session id: `ID_BYTES` (16) random bytes, base64url encoded. Put the id in the signed cookie's payload (`signed::issue`), and the store remembers `user` and `expires = now + ttl`.
2. **Each request.** `signed::read` checks the cookie, then look the id up: `store::get(id, now)` returns the `Session` if the id is live (`now <= expires`), `None` otherwise. `store::renew(id, now, ttl)` extends the expiry (a sliding session) and never shortens a live one: the expiry becomes the later of its current value and `now + ttl`.
3. **Log out.** `store::delete(id)` forgets the id, and `SetCookie::delete(name)` asks the browser to drop its copy. A replayed cookie now finds no id in the store.

The `Store` trait is implemented by `Memory`: a `Mutex` around a `HashMap`, thread-safe, holding at most `max` live sessions (`DEFAULT_MAX` is 10,000). Expired sessions are dropped when they are looked at and when a new one is created, so they never block a new login. The calls that need the time take `now` (seconds since 1970) as an argument: `create`, `create_with`, `get` and `renew` take it; `delete` and `delete_all` only forget. The store reads no clock. `create` reads `crypto::random`; `create_with` takes the bytes from the caller, for tests and for a caller with its own source.

```rust
use session::store::{Memory, Store};

let store = Memory::new(10_000);
// log in:
let id = store.create("user=42", now, 3600)?;
let cookie = signed::issue(&keys, "__Host-sid", id.as_bytes(), now, &policy)?;
// later requests:
match signed::read(&keys, "__Host-sid", &cookies, now, &policy) {
    Ok(session) => {
        let sid = String::from_utf8(session.payload)?;
        match store.get(&sid, now) {
            Some(live) => { /* live.user */ }
            None => { /* log in again */ }
        }
    }
    Err(_) => { /* not logged in */ }
}
// log out, with the `sid` read as above:
store.delete(&sid);
SetCookie::delete("__Host-sid").add_to(response)?;
```

## Tests and controls

```sh
stack/test.sh session
python3 -B stack/controls.py session
```

Tests cover each rule above, including every single flipped bit of a signed value, and send a session through `server`. The `store` tests cover create, look up, renew, delete one, delete all of one user, the bound, the expiry edge, malformed input and the logout flow through a signed cookie. Each of 12 controls plants one bug (a lax base64 reader, a dropped check on the name, the leeway, the expiry edge, the rotation, the key length, the compare cut short, the duplicate name, a `;` in a path, the `__Host-` rules, the size edge and the field name) and names the one test that must fail.

Completes the row `server-cookies-sessions` of `FUNCTIONALITY-CHECKLIST.yaml`.

Reading a cookie that a client sent never panics: a program built with Rattle aborts on a panic, so one bad cookie would end the whole server. `no_part_of_the_session_code_can_panic_by_construction` scans `src/` with [`no-panic`](../no-panic/README.md); the two places that index on purpose carry their reason.
