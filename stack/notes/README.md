# notes

The example app of the stack, with accounts: people sign up and sign in, and each one sees and edits only their own notes, which are still there after a restart. [`ui`](../ui/README.md) renders the page on the server, [`json`](../json/README.md) reads and writes the API, [`http`](../http/README.md) routes, [`server`](../server/README.md) owns the socket, [`db`](../db/README.md) keeps everything in one file, [`orm`](../orm/README.md) reads and writes it, [`auth`](../auth/README.md) hashes the passwords and [`session`](../session/README.md) signs the cookie. Copy it to start your own.

From the repository root, build and start the app. Use an absolute output
path because `stack/test.sh` changes into `stack/` before building.

```sh
STACK_OUT="$PWD/out" stack/test.sh notes
NOTES_DB="$PWD/notes.db" ./out/notes 127.0.0.1:8080
```

The program listens on the address you supply. If you omit the address,
it listens on all interfaces, using `PORT` or port 8080 by default.
`notes [ADDRESS] [--tls CHAIN KEY]` serves HTTPS instead, with the certificate
chain and the key read from PEM files at the start ([`https`](../https/README.md)):
a fault in them stops the program before it listens. Over TLS the cookie is `Secure`
and named `__Host-sid` with no `NOTES_SECURE`.

| Setting | What it does |
|---|---|
| `NOTES_DB` | The database file. Default `notes.db` in the current folder. One program at a time may use it |
| `NOTES_KEY` | The key that signs the cookie, 32 bytes or more. Without it the program makes a new key at each start, so everyone signs in again after a restart. Keep one key secret, like a password |
| `NOTES_CLIENT_HEADER` | For an app behind a proxy: the header in which the proxy puts the client's address (for example `X-Real-IP`), used for the limit on sign in attempts. Set it only if the proxy always replaces that header and nobody can reach the app except through it. Never `X-Forwarded-For`. See [Sign in attempts](#sign-in-attempts) |
| `NOTES_SECURE=1` | Say that a proxy ends TLS in front of the app (not needed with `--tls`): the cookie is then `Secure` and named `__Host-sid` |

Ctrl+C or SIGTERM stops it cleanly: open requests have 8 seconds to finish ([`server`](../server/README.md#sigterm-and-ctrlc)). A second one ends it at once.

Open <http://127.0.0.1:8080/> in a browser, or use these commands in another terminal. `-c` and `-b` keep the cookie in a file:

```sh
curl -c jar -X POST -d '{"name": "ana", "password": "correct horse"}' 127.0.0.1:8080/api/signup
curl -b jar -X POST -d '{"text": "hello"}' 127.0.0.1:8080/api/notes   # {"id":1,"text":"hello"}
curl -b jar 127.0.0.1:8080/api/notes                                  # {"notes":[{"id":1,"text":"hello"}]}
curl -b jar -X POST 127.0.0.1:8080/api/logout
curl 127.0.0.1:8080/api/notes                                         # sign in first (401)
```

## Routes

| Route | What it does |
|---|---|
| `GET /` | The page: forms to sign in and sign up, or, when signed in, your notes with forms to add, delete and sign out. Every word a person typed is escaped, so a note can't add markup or script |
| `POST /signup`, `/login`, `/logout` | The page's forms. Each answers `303` back to `/`, or the page again with the reason |
| `POST /notes`, `POST /notes/:id/delete` | The page's forms to add and delete a note |
| `POST /api/signup` | `{"name": "...", "password": "..."}`: makes an account and signs in. 201 and the cookie; 400 for a bad name or password, 409 for a taken name, 503 when there are `MAX_USERS` accounts |
| `POST /api/login` | The same body: 200 and the cookie, or 401 `wrong name or password`, the same answer for an unknown name |
| `POST /api/logout` | 204, ends the session and clears the cookie. Works with no session too |
| `GET /api/notes` | `{"notes": [{"id": 1, "text": "..."}]}`, yours only |
| `POST /api/notes` | `{"text": "..."}`, 1 to 500 characters and no U+0000: 201 and the note; 409 when you have 100 |
| `GET`, `PUT`, `DELETE /api/notes/:id` | Read, replace (`{"text": "..."}`) or delete one of your notes. A note that is not yours is 404, the same as one that does not exist |
| `GET /health` | `ok`, for load balancers and container checks |

Without a session, every route of notes answers 401. A name is 3 to 32 characters of `a-z`, `0-9`, `_` and `-`; a password is at least 8 characters (`auth` sets no minimum, so the app does). Errors are short plain text.

## Sign in attempts

A password hash takes about a third of a second of one core on purpose, so a guesser and a flood of fake sign ins both cost the server real work. Four limits, from the outside in:

| Limit | What it does |
|---|---|
| Each client, `ATTEMPTS` (10) in `ATTEMPTS_PER` (10 minutes) | `POST /login`, `/signup`, `/api/login` and `/api/signup` share one [`middleware::limit`](../middleware/README.md#rate-limit) for each client: 10 at once, then one back a minute. Over it, a request gets `429` and `Retry-After` before its body is read and without any hashing. No other route is counted. A request from another site is refused (`403`) before it is counted |
| Who the client is | The peer's address (IPv6 by its first 64 bits). No header is believed: `X-Forwarded-For` is whatever the client writes. Behind a proxy set `NOTES_CLIENT_HEADER` to the header that only the proxy sets (`Config::client_header`); a request without it, or with a value over 64 bytes, shares one bucket. **Without `NOTES_CLIENT_HEADER`, a request from a loopback address (`127.0.0.1`, `::1`), which is how a proxy on the same machine reaches the app, is not counted by this limit**: all its clients would share one bucket. So behind a proxy on the same machine, the per-client limit applies only when `NOTES_CLIENT_HEADER` is set; without it only the delay for a name and the cap on hashing apply |
| Each name | Following the OWASP [Authentication Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html), "Protect Against Automated Attacks" (the failed-login counter belongs to the account, not the address; the lockout grows with each failure, 1 s, 2 s, 4 s, and the sheet warns that a lockout must not become a way to deny other people service): the first 5 wrong passwords for a name cost nothing, then the name waits 1 s, 2 s, 4 s ... up to 60 s after each wrong one, and until then answers `429` and `Retry-After` without hashing. A name that is left alone for 15 minutes is forgotten, and a right password starts the count again. An unknown name is slowed down the same way, so the answers do not tell which names exist |
| The whole app, `MAX_HASHING` (4) | At most 4 passwords are hashed at once by sign in and sign up together. Another request gets `503` and `Retry-After: 1` at once, without hashing, whatever the client's address. A request that its checks turn down first (a bad name, a short password) takes no place. `Config::max_hashing` changes it for a machine with fewer cores |

A form shows a `429` or `503` the way it shows any refusal: the page again with the reason, and `Retry-After` kept.

**Why the name is never locked.** A lock that lasts until someone resets it would let anyone lock anyone else out, and this app has no password reset. The delay here is short (at most 60 s), ends by itself, and only slows sign in: a person who is already signed in is not affected, and a person who knows their password gets in when the delay is over. The price is that someone who can send a wrong password for a name every minute can keep that name slowed down, which the 60 s cap makes a nuisance and not a lock. The delay is per name and not per name and address on purpose: counting per address would let a guesser with many addresses try each name from each of them.

**What this does not stop.** Many addresses, each within its limit, can still make `MAX_HASHING` hashes at once for everyone: the 503 then protects the server and not the people who sign in during it. The state is in memory (see above).

## What is stored

One file with three tables. [`src/store.rt`](src/store.rt) declares them with [`orm`](../orm/README.md), which writes the SQL and never puts a value in it:

| Table | Holds |
|---|---|
| `users` | `id`, `name`, and the password as `auth`'s hash (`$pbkdf2-sha256$i=600000$SALT$HASH`): the password itself is never stored or logged |
| `sessions` | A random session id, its account and when it ends, a week after sign in |
| `notes` | `id`, the owner's id and the text |

The cookie is `sid=VALUE` (`__Host-sid` over TLS), `HttpOnly`, `SameSite=Lax` and `Path=/`, and `Secure` when the app is told it runs over TLS. Its value is only the session id, signed with `session` ([what that stops and what it doesn't](../session/README.md#signed-sessions)). The id is looked up in the database on every request, so signing out, or deleting a row, ends the session at once even if someone kept a copy of the cookie. A new sign in always makes a new session.

## What it does not do yet

- **TLS is new.** `--tls` serves HTTPS with [`https`](../https/README.md), which is tested and not proved and has had no outside review; until it has, put a proxy that ends TLS in front of a public server, bind notes to `127.0.0.1`, and set `NOTES_SECURE=1` ([server](../server/README.md#https)). Without `--tls`, over plain HTTP, a password and a cookie can be read on the way.
- **The limit on sign in attempts counts by the peer's address.** Behind a proxy on the same machine that address is loopback, and such requests are not counted unless `NOTES_CLIENT_HEADER` is set: without it, only the delay for a name and the cap on hashing apply. A proxy on another machine puts every client in one bucket unless the header is set. A guesser with many addresses has a limit for each, so the per-name delay is the limit that matters for one like that, and it allows about one guess a minute for each name once it is at its longest. It is kept in memory, so a restart forgets it, and so does each copy of the app on its own. See [Sign in attempts](#sign-in-attempts).
- **No CSRF token.** `SameSite=Lax` keeps the cookie off a cross-site POST, and a request that changes something is refused when its `Origin` is not its own `Host`. A browser that sends neither is not covered.
- **No password reset, no email, no change of password or name, no way to delete an account.**
- **No concurrency beyond one lock.** One request at a time touches the database, and each commit writes the whole file, so it suits an app's own small data (at most `MAX_USERS` accounts and `MAX_NOTES` notes each).
- **By default a panic ends the program**, and then `server` cannot answer 500 for it. So nothing in this crate unwraps, indexes or asserts on request data, and two tests read the sources for those words: a scan by line, and [`no-panic`](../no-panic/README.md), which skips comments and strings and finds `unwrap_err`, `debug_assert` and the like. Both are scans, not proofs: overflow, a division by zero and a panic inside a crate that the handlers call are not found.

## Tests

```sh
stack/test.sh notes
python3 -B stack/controls.py notes
```

The tests go through the real routes, `server::handle` and a real database file, and cover each line of the crate doc in `src/lib.rt`: sign up, a taken name, a weak password, a wrong password, sign in and out, a note for each account, another account's note being 404, a forged, other-key, renamed, doubled or expired cookie, a session the database forgot, notes that survive a restart, a request with no session, a request from another site, the caps, the escaping of notes, a database that fails, the limit on attempts for each address (and that a proxy's header is believed only when named), the cap on hashing at once, the delay for a name that keeps its password wrong, and requests made to hit every route with odd bodies and ids. The controls plant one mistake each (a dropped owner check, a cookie without `HttpOnly`, a session that is not ended, a database that forgets at start, and so on).
