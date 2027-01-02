# guide

The example app that [`GUIDE.md`](../GUIDE.md) builds, step by step: a page, a JSON API, a form, a login with a session, and data in PostgreSQL. Start with the guide; this page is the reference.

| Part | Crate it uses |
|---|---|
| Pages, rendered on the server | [`ui`](../ui/README.md) |
| The JSON API | [`json`](../json/README.md) |
| Routes, requests, responses | [`http`](../http/README.md) |
| The socket | [`server`](../server/README.md) |
| A signed session cookie | [`session`](../session/README.md) |
| Password hashes | [`auth`](../auth/README.md) |
| PostgreSQL | [`postgres`](../postgres/README.md) |
| Random bytes for keys and salts | [`crypto`](../crypto/README.md) |

```sh
export STACK_OUT="$PWD/out"
stack/test.sh guide
GUIDE_PLAIN_HTTP=1 "$STACK_OUT/guide" 127.0.0.1:8080
```

| Route | What it does |
|---|---|
| `GET /` | The page: the notes, and a form to add one when signed in |
| `GET /login` | The sign-in and sign-up forms |
| `POST /signup`, `POST /login`, `POST /logout` | Form posts; the first two start a session |
| `POST /notes` | The page's form: adds a note, then `303` to `/` |
| `GET /api/notes`, `POST /api/notes` | `{"notes": [...]}`; and `{"text": "..."}` in, `{"count": n}` out, `401` without a session |
| `GET /health` | `ok` |

The program takes its address as the first argument (default `0.0.0.0:8080`, or `PORT`). The data is in PostgreSQL when `PGHOST` is set, with `PGPORT` (5432), `PGUSER`, `PGPASSWORD` and `PGDATABASE`, and in memory otherwise. `PGSSLMODE=verify-full` with `PGSSLROOTCERT=FILE` (PEM) adds TLS 1.3 with the certificate and the name checked; any other `PGSSLMODE`, or one variable without the other, is refused with a sentence. `GUIDE_PLAIN_HTTP=1` turns off `Secure` and the `__Host-` prefix of the session cookie, for a try on `http://127.0.0.1`; never set it behind a real address.

What it keeps is listed at the top of `src/lib.rt`, and each line has a test in `src/tests.rt`: notes are shown escaped and exactly as typed, limited in size and count; writing needs a session, which expires and cannot be changed; a login does not say whether a name exists; a post from another site is refused; a failing store gives a `500` with no detail. What it does not do is in part 8 of the guide: TLS, a limit on login tries, ending a session on the server, a key that survives a restart, a pool of connections.

## Tests

```sh
stack/test.sh guide                 # 23 tests over the real routes and server::handle, then test.py
python3 -B stack/controls.py guide  # a planted bug for each guard
python3 -B stack/guide/test.py OUT  # the guide against the real program in OUT, the STACK_OUT of that run; set PGHOST... to include PostgreSQL
```

`config_from`, which reads the variables, has tests that need no server. The `Database` store has no unit test, since it needs a server: `test.py` runs it against a real PostgreSQL when `PGHOST` is set, and CI does not set it, so that part runs by hand (the tests of the `postgres` crate itself use a scripted fake server, with TLS and a certificate made for the test). Two guards have a test but no control, because a planted change to them breaks many tests and not one: that a password is stored only as its hash, and that the session cookie is `Secure`. The second is also enforced by the `__Host-` rules of `session`, which have controls.
