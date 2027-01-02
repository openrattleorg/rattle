# postgres

A blocking PostgreSQL client for the Rattle back end, on `std::net`. It connects, signs in with SCRAM-SHA-256, runs statements through the extended query protocol, copies data in and out in text format, listens on channels and delivers their notifications (`LISTEN`/`NOTIFY`), and ends the session in order. Every decision lives in pure modules with no I/O (`message`, `frontend`, `scram`, `binding`, `login`, `exchange`, `copy`, `row`, `param`, `value`, `vector`, `reuse`, `upgrade`, `notify`, `statements`), so they can be proved; what remains in `lib.rt` is a small amount of trusted I/O (the socket, the deadlines, the system's random bytes on Unix). Issue: [#282](https://github.com/openrattleorg/rattle/issues/282).

**TLS is on only when you ask for it** (`Config::tls`, below). Without it everything, the password proof included, crosses the network readable, so use that on a private network, never across the internet. A server that asks for a clear-text or an MD5 password is refused with an error that says why, and the password is never sent. The one thing sent as it is is a short-lived [sign-in token](#sign-in-tokens) of a managed database, inside TLS.

```rust
use postgres::{Config, Connection, Options};

let config = Config::new("10.0.0.7", 5432, "app").password(&secret).database("shop");
let mut db = Connection::connect(&config, &Options::default())?;

// Values go beside the SQL, never into it.
let rows = db.query("SELECT id, name FROM users WHERE name = $1 AND age > $2::int", &[&name, &18])?;
for row in &rows {
    println!("{:?} {:?}", row.get_i64(0)?, row.get_text(1)?);   // None is SQL NULL
}

let mut tx = db.transaction()?;          // dropped without commit: ROLLBACK
tx.execute("UPDATE accounts SET balance = balance - $1 WHERE id = $2", &[&50, &1])?;
tx.execute("UPDATE accounts SET balance = balance + $1 WHERE id = $2", &[&50, &2])?;
tx.commit()?;
db.close()?;
```

| Part | What it does |
|---|---|
| `Connection::connect` | Start-up (protocol 3.0, `client_encoding=UTF8`), then sign in. One deadline, `connect_timeout`, covers connecting and signing in |
| `query`, `execute` | `Parse`, `Bind`, `Describe`, `Execute`, `Sync` in one write. The SQL is one statement with `$1`, `$2`, ...; the values are sent in `Bind`, each with its own length, in text format. A raw `LISTEN` or `UNLISTEN` at the start is refused here — use `listen` and `unlisten`; a listener started from nested SQL is found by the pool's server check. There is no function that builds SQL from values, and a NUL byte in the SQL is refused. `execute` returns the count from the command tag |
| `ToParam` | Strings, `bool`, the integer types, `f64`, `Bytea`, `Date`, `TimestampTz`, `Vec<T>` (a one-dimensional array), pgvector `Vector`, `&T` and `Option<T>` (`None` is NULL). A bare NULL has no type for the server to guess: write `$1::int` |
| `Rows`, `Row` | Columns (name and type OID), rows, the command tag. `Row::get` gives `Option<&[u8]>` (`None` is NULL); `get_i32`, `get_i64` and `get_bool` read it in text or binary form and say `BadValue` when it does not fit; `get_text` reads text-typed columns in either form; `get_date`, `get_array` and `get_vector` are text-only; `value` adds `get_f64`, `get_bytea`, `get_timestamptz` and `get_uuid` (also in text or binary form) |
| `transaction` | `BEGIN`, and a guard that `ROLLBACK`s when dropped. `commit` says `RolledBack` when the transaction had failed and the server rolled it back instead. One inside another is refused |
| `Options::max_statements` | Off at 0, the default. Above 0, a connection keeps that many statements prepared on the server, so the SQL of a repeated call is parsed once. See [Statements kept between calls](#statements-kept-between-calls) |
| `Options::cancel_timeout` | Off at 0, the default. Above 0, a statement that is still running at its deadline is cancelled on the server. See [Cancelling at the deadline](#cancelling-at-the-deadline) |
| `run_transaction` | Runs a function in a transaction and commits, and runs it again when the server ended the transaction because it met another one. See [below](#transactions-that-run-again) |
| `Config::tls`, `Tls` | TLS 1.3 with the certificate checked. See "TLS" below |
| `Config::token` | A function that makes a [sign-in token](#sign-in-tokens), in place of a password |
| `copy_from_stdin`, `copy_to_stdout` | `COPY ... FROM STDIN` and `COPY ... TO STDOUT` in text format (chapter 55 of the protocol docs; see [COPY](#copy)) |
| `CopyIn` | The guard of a `COPY FROM STDIN`: `write` sends `CopyData`, `finish` sends `CopyDone` and gives the count from the `COPY n` tag, `fail` aborts with `CopyFail`. Dropping it without either aborts it too |
| `CopyOut` | The data of a `COPY TO STDOUT` and its command tag; `rows_affected` reads the count |
| `listen`, `unlisten`, `notify` | `LISTEN "channel"`, `UNLISTEN "channel"`, `NOTIFY "channel", E'payload'`. Channel names are quoted as identifiers (`"` doubled), payloads as escape string literals (`E'...'` with each `\` and each `'` doubled), so the payload is delivered exactly whether or not standard conforming strings are on; a NUL, an empty name or a name over 63 bytes is refused. `listen` and `unlisten` are refused with `BadRequest` while a transaction is open, because PostgreSQL applies them at commit and a rollback could make the record of what the session listens on wrong; a server error on `listen` means the channel is not recorded as listened |
| `next_notification` | Waits at most the given `Duration` for the next notification, oldest first; queued ones are returned without reading the socket. Says `Ok(None)` when the time is up between two messages — the connection stays usable, and the decoder keeps the bytes of a message that has only partly arrived. After a non-fatal server error the connection is read on to `ReadyForQuery` before the error is returned; a timeout during that read leaves the connection unusable |
| `is_listening`, `pending_notifications` | Whether the client recorded an active `LISTEN` channel (the pool checks the server for listeners started from nested SQL or COPY), and how many notifications are waiting |
| `migrate` | Schema migrations: an ordered list of (version, name, SQL) from the caller, a `schema_migrations` table recording each applied one with the SHA-256 of its SQL, one transaction per migration and its record, and an advisory lock so two processes do not migrate at once (see below) |
| `close` | `Terminate`; a dropped connection sends it too |
| `Pool` | Connections kept for reuse, with a size limit and a wait limit (see below) |
| `Error` | `Connect`, `Timeout`, `Io`, `Protocol`, `NoTls`, `Tls`, `TooLarge`, `Unsupported`, `Auth`, `Server` (with the SQLSTATE, message, detail, hint and position), `BadRequest`, `NoColumn`, `BadValue`, `RolledBack`, `Unusable` |

## TLS

```rust
use postgres::{Config, Roots};

let mut roots = Roots::new();
roots.add_der(&std::fs::read("root.der")?)?;            // the CA that signed the server's certificate
let config = Config::new("db.example.com", 5432, "app").password(&secret).tls(std::sync::Arc::new(roots));
```

This is libpq's **`sslmode=verify-full`** and nothing weaker. The server's certificate chain must lead to one of the roots you give (`sslrootcert`) and be valid now, and the certificate must be for the host name (or address) in `Config::host`, or for `Tls::server_name` when the name to check is not the one to connect to. A refusal, a server that does not do TLS, or a bad certificate is an error **before the start-up message, the password or any statement is sent**; the client never goes on in plain text.

- **There is no default set of roots** (the system's store is not read) and no setting that skips a check. An empty `Roots` trusts nothing. `sslmode=require` and `prefer` (encrypt, but talk to anyone) and `verify-ca` (no name check) are left out on purpose: they would give the feeling of safety without the thing that matters, that the server is the one you meant.
- **`SSLRequest`** is the way in by default: eight bytes, then one byte back. Only `S` goes on. `N`, an `ErrorResponse`, another byte and a closed connection are all errors (`Error::NoTls` for the first two). The server's own text is never read, because it has not proved who it is.
- **Bytes after the `S` are refused** (CVE-2021-23214: someone on the path adds bytes to the `S` so that they are read later as if they were part of the secure channel). The answer is read one byte at a time, and the socket is looked at straight afterwards: if anything is already waiting, the connection ends with a `Protocol` error and no `ClientHello` is sent. After the handshake the protocol decoder starts empty, so nothing from before the handshake can reach it.
- **`Tls::direct`** is `sslnegotiation=direct` (PostgreSQL 17 and later): no `SSLRequest`, the handshake starts at once, and the server has to pick the ALPN name `postgresql` or the connection is refused. (The name is also offered with `SSLRequest`, where it is not required, as libpq does.)
- The secure channel is `tls::stream::TlsStream`: TLS 1.3 with ChaCha20-Poly1305 or, for a server that does not take it, AES-128-GCM, and X25519 or P-256 key exchange (the client offers both and a share of each, so a server with only P-256, such as PostgreSQL before 18, is reached); a server that allows AES-256-GCM only cannot be reached. An end of the connection without the server's `close_notify` is an error (`Error::Tls(Truncated)`), so a cut answer cannot look like a whole one. The statement deadline reaches the socket as it does for plain text. A dropped connection sends `Terminate` and then `close_notify`.
- `Options::connect_timeout` counts the handshake too. The system clock is read once for each handshake, for the validity of the certificates.

## COPY

`COPY ... FROM STDIN` and `COPY ... TO STDOUT` in text format, as chapter 55 of the PostgreSQL protocol docs describes:

```rust
// Out: the whole copy comes back as text-format bytes and the tag.
let out = db.copy_to_stdout("COPY users TO STDOUT")?;
println!("{} rows", out.rows_affected().unwrap_or(0));

// In: a guard sends the data, ends the copy, or aborts it.
let mut copy = db.copy_from_stdin("COPY users FROM STDIN")?;
copy.write(&postgres::copy::text_row(&[Some("1"), Some("alice")]))?;
copy.write(b"2\tbob\n")?;
let n = copy.finish()?;                 // 2, from the `COPY 2` tag
// or copy.fail("the source ran out")?; // aborts with CopyFail
// dropping the guard without finish or fail aborts it too
```

- Only text format: a `CopyInResponse` or `CopyOutResponse` whose format codes are not all text is refused, and so is `COPY BOTH` (streaming replication). COPY statements take no parameters yet. `write` sends the bytes as they are, so **escaping is the caller's job**: a tab or a line feed left in a value would add a column or a row. `copy::text_row` writes one row with its values escaped and `None` as `\N`.
- Limits: each `CopyData` from the server is bounded by `max_message` as every message is; the whole `COPY TO STDOUT` is bounded by `max_result_bytes` and by `max_rows` (rows are counted by newline). A `CopyData` we send is framed with an Int32 length like every message to the server.
- An error in the middle of a copy — the server refusing a row in `FROM STDIN`, or failing while sending in `TO STDOUT` — is read on to `ReadyForQuery`, so the connection is usable again (a failed transaction stays failed until it is rolled back). `fail` aborts a `FROM STDIN` copy with `CopyFail`, and the connection stays usable too. Before each `write` of a `FROM STDIN` copy, what the server has already sent is read (a bounded amount), so an error in the middle stops the writes; the client then sends `CopyDone` to end copy-in mode (a server in copy-in mode discards further `CopyData` until `CopyDone` or `CopyFail` and only then sends `ReadyForQuery`, chapter 55).
- A COPY that arrives where this client does not expect one — started through `query` or `execute`, or in the wrong direction (`copy_from_stdin` on a `TO STDOUT` statement, and the reverse) — is refused and the connection becomes unusable: the server is mid-copy in a direction this client cannot finish.

## Text conversions

Beyond plain text, the `value` module converts `f64`, `bytea`, `date`,
`timestamptz` and one-dimensional arrays, as parameters (`ToParam`) and from
rows (the `Row` getters). The formats are PostgreSQL's own text output, so
what the client sends is what the server reads back and what it reads is what
the server wrote; malformed text is `Error::BadValue`, which leaves the
connection usable.

- `f64` (`float8`): Rust's own text form of the value, which reads back the
  same value but never uses exponent notation (a large value is written out
  in full decimal), with `NaN`, `Infinity` and `-Infinity` for the
  non-finite values. `row.get_f64(i)` reads it. Reading refuses text that
  overflows to an infinity (PostgreSQL's float8 input reports it out of
  range); only the spellings of an infinity itself read as one.
- `bytea`: the hex format, `\x` and two lowercase hex digits per byte (the
  server's default `bytea_output`); the escape format is refused. `Bytea` is
  the type; `row.get_bytea(i)` reads it.
- `date`: the ISO output `YYYY-MM-DD`, with ` BC` for a year before 1 AD and
  `infinity`/`-infinity`. The year stays in PostgreSQL's range, 4713 BC to
  5874897 AD, and the day must exist; `Date::new` checks both.
  `row.get_date(i)` reads it.
- `timestamptz`: `YYYY-MM-DD HH:MM:SS`, an optional fraction of one to six
  digits (the server removes trailing zeros) scaled to microseconds, then
  the UTC offset `+HH`, `+HH:MM` or `+HH:MM:SS` (`-` for west) — the civil
  time in the session's time zone with its offset (`+05:30` is 19800
  seconds) — plus `infinity`/`-infinity`. Only AD dates are read: a ` BC`
  value is refused, and the year stays in 1 to 294276 AD — the AD part of
  PostgreSQL's `timestamptz` range, which the docs give as 4713 BC to 294276
  AD (below `date`'s 5874897 AD). `TimestampTz` keeps the
  civil time and the offset as printed; `row.get_timestamptz(i)` reads it.
  `TimestampTz::from_unix_micros(i64)` builds the instant `micros`
  microseconds after 1970-01-01 00:00:00 UTC (offset zero, if in range), and
  `unix_micros()` gives them back (`None` for the infinities and for an
  instant past `i64::MAX` microseconds after 1970, which the top of
  PostgreSQL's range is); both use integer arithmetic only.
- Arrays: `{e1,e2,...}` (`{}` is empty), a NULL element is the unquoted word
  `NULL` in any letter case, and an element is double-quoted when it is empty,
  contains `{}`, `,`, `"`, `\` or white space, or is the word `NULL`; a
  backslash escapes the next character inside quotes and in unquoted
  elements alike. `Vec<T>` is a parameter for the scalar types `T` (each
  element's own text form, `None` a NULL element; a `Vec` of arrays is not a
  parameter) and `row.get_array::<T>(i)` reads a `Vec<Option<T>>` (the outer
  `None` is SQL NULL, each inner `None` a NULL element). Only one dimension:
  a nested `{` is refused, an empty unquoted element (`{a,}`, `{,}`) is
  refused (the server never writes one — it quotes an empty string as
  `""`), and the reader refuses an element type that is itself an array.

`Date` and `TimestampTz` keep their fields private (`DateDay` and `CivilTime`
have no public fields): a caller builds one only through the checked
constructor (`Date::new`, `TimestampTz::new`), and reads the fields through
getters (`year()`, `month()`, `day()`, and for `TimestampTz` also `hour()`,
`minute()`, `second()`, `microsecond()`, `offset_seconds()`), so a day that
does not exist or a year the server refuses cannot be constructed.

## Vector search

In a database with the [pgvector extension](https://github.com/pgvector/pgvector#vector-type)
installed, use `Vector` for the text-format `vector` type. The constructor checks
the application's expected column dimension, a count of 1 to 16,000 elements,
and that every `f32` element is finite. Results are read by `Row::get_vector`;
`None` is SQL NULL. The type OID is assigned by each database installation,
so the getter checks the text rather than requiring a fixed OID.

For a table `items` with an `id` column followed by `embedding vector(3)`,
build a nearest-neighbour query with `VectorQuery`:

```rust
use postgres::{Vector, VectorDistance, VectorQuery};

let target = Vector::new(3, vec![1.0, 0.0, 0.5])?;
let nearest = VectorQuery::new(None, "items", "embedding", 3, &target, VectorDistance::Euclidean, 5)?;
let rows = db.query(nearest.sql(), &nearest.params())?;
for row in &rows {
    println!("{:?} {:?}", row.get_i64(0)?, row.get_vector(1)?);
}
```

The schema (if supplied), table and column are exact names, not SQL
fragments. Use `Some("app")` for a table in schema `app`, or `None` to use
the session's search path. The pgvector type and operators must be visible to
the session. The query checks the vector's dimension against the supplied
column dimension, without inspecting the database. It returns all columns,
skips NULL embeddings, and sends the target and row limit as separate Bind
parameters. PostgreSQL ranks the results; the order of tied rows is not fixed.

For a custom projection or filter, write the SQL and bind its values with
`query` directly. `VectorDistance::operator()` gives the fixed SQL operator:
`<->` for Euclidean, `<#>` for negative inner product, and `<=>` for cosine.
This does not add binary vectors, index management, ORM helpers, or a proof
of the server's ranking. Tests use scripted protocol answers rather than a
live pgvector server.

## A pool of connections

Each `Connection::connect` is a TCP connect and a SCRAM sign-in (PBKDF2, 4,096 rounds by default), so a server that opens one per request wastes most of its time there. `Pool` keeps connections and lends them out.

```rust
use postgres::{Pool, PoolOptions};

let pool = Pool::new(&config, &Options::default(), &PoolOptions { max_size: 8, ..PoolOptions::default() })?;
let handler_pool = pool.clone();            // cheap: clones share one pool

let mut db = handler_pool.get()?;           // waits at most checkout_timeout, then PoolError::Timeout
let rows = db.query("SELECT 1", &[])?;      // a PooledConnection is a Connection
drop(db);                                   // back to the pool
pool.close();
```

| Setting | Default | Meaning |
|---|---|---|
| `max_size` | 10 | Most connections open at once, in use and idle together. At least 1 |
| `checkout_timeout` | 30 s | How long `get` waits, a new sign-in included. Then `PoolError::Timeout { waited, max_size }` |
| `max_lifetime` | 30 min | A connection this old is closed when it is returned, or before it is handed out again. `None`: no limit |
| `max_idle_age` | 10 min | An idle connection this old is closed, not reused. `None`: no limit |
| `check_listening` | `true` | Before a connection is kept, ask the server for `pg_catalog.pg_listening_channels()` so a listener started outside `listen` is seen. Needs that function (PostgreSQL has it). Set to `false` for a server without it; a raw `LISTEN` in `query` is still refused and `listen`/`unlisten` still work |

What it promises:

- A connection that saw an I/O error, a timeout, a protocol error or a fatal server error is closed when it is returned, never handed out again.
- A connection returned while it listens (`listen` without a matching `unlisten`; a raw `LISTEN` in `query` is refused, and `listen`/`unlisten` inside a transaction are refused too, so a rollback cannot make that record wrong) is closed, never handed to the next caller. A `LISTEN` or `UNLISTEN` run from inside a `DO` block, a function or a trigger is not recorded by `listen`, so when a query or COPY has run on a connection the pool asks the server for its channels with `SELECT pg_catalog.pg_listening_channels()` before keeping it (with a short time limit of its own, capped by `timeout`; on timeout or error the connection is closed), and closes it if it listens. Set `check_listening` to `false` for a server without that function. The pool drops the queued notifications of a connection it takes back.
- A connection that goes back to the pool is reset with `DISCARD ALL` first (one more round trip, with a time limit of two seconds or `timeout` if that is shorter), so a setting, a role, a temporary table or an advisory lock of one caller is not there for the next; a connection that cannot be reset is closed.
- A connection returned inside a transaction, open or failed, is closed too. It is not repaired: ending the session makes the server roll the transaction back, and nothing is sent on a connection in an unknown state. Commit or roll back before you drop the guard.
- Old and long-idle connections are closed lazily, at the next `get` and at a return: there is no thread of its own, as in Go's `database/sql`. A quiet pool keeps its idle connections until the next `get` or `close`. A server that restarts leaves dead idle connections; the first statement on one fails with an error, the guard is dropped, and the next `get` opens a fresh one.
- `close` ends the idle sessions, wakes every waiting `get` with `PoolError::Closed`, and closes the connections in use as they are returned.
- Nothing is opened until the first `get`. A failed sign-in gives its place back.
- Waiting threads are not served in order of arrival. The count is per process: `max_size` times the number of processes must stay below PostgreSQL's `max_connections`.
- Bad settings (a size of 0, a time of zero) are an error from `Pool::new`, not a panic.

The module doc of `pool` cites the rules of r2d2, Go's `database/sql` and deadpool that these follow, and lists each property with its test. The decisions (what to do next, keep or close, too old or not) are in `reuse`, with no I/O and a clock that is a parameter.

## Schema migrations

`migrate` (module `migrate`) applies an ordered list of migrations that the caller gives it:

```rust
use postgres::migrate::{migrate, Migration};

let migrations = [
    Migration { version: 1, name: "create_users", sql: "CREATE TABLE users (id BIGINT PRIMARY KEY, name TEXT)" },
    Migration { version: 2, name: "index_users_name", sql: "CREATE INDEX users_name ON users (name)" },
];
let applied = migrate(&mut db, &migrations)?;   // the versions it applied, in order
```

- The list is a version, a name and one statement of SQL each. Versions must be strictly increasing; an empty name or SQL, or a duplicated or out-of-order version, is refused before anything is sent.
- Each applied migration is recorded in a `schema_migrations` table (created if needed) together with the SHA-256 of its SQL text (`crypto::sha256`, as lower-case hex, with `\r\n` read as `\n`). The migration and its record run in one `READ COMMITTED` transaction, whatever the database's default: if either fails, both are rolled back.
- An advisory lock (`pg_advisory_lock`) keeps two processes from migrating at once. It is released explicitly when the connection is usable, and by the session ending otherwise.
- The `schema_migrations` table counts only if it is a plain table of this connection's role, of the owner of the database or of a superuser, with no trigger that can run another role's function. It is looked at and locked before it is read, and again before a record is written, so nobody can put another in its place in between. A role that may create tables in the schema could otherwise make the table first, and so say what has run or have its own code run by whoever migrates. A table of any other role is refused, also when the connection's role is a member of that one, since its other members could do the same. The way out, after a look at what the table holds: log in as the owner to migrate, or, after a look at its triggers too, give the table to the role that migrates (`ALTER TABLE schema_migrations OWNER TO deployer`). `SET ROLE app_owner` is no way out: a trigger function of the owner can run `SET ROLE NONE` and has the rights of the role that logged in. Rows are not judged, so grant nobody else `INSERT` on it. The two functions are public for a program with a table of the same kind: `trusted_table` and `lock_trusted_table` (the latter only inside a `READ COMMITTED` transaction: under a stricter level it would not see a trigger made since the transaction began, and is refused; where the server's default is stricter, run `SET TRANSACTION ISOLATION LEVEL READ COMMITTED` as the transaction's first statement).
- It refuses to run when the connection is already inside a transaction, when an applied migration's SQL text changed (the stored hash no longer matches), when the database has a version the list lacks, or when a version that was not applied is older than one that was. Migrations already applied with an unchanged text are skipped.
- The migration SQL runs as written, with no values bound to it; the record's values travel in `Bind`, never inside the SQL.

## Signing in

SCRAM-SHA-256 as in RFC 5802 with the details of RFC 7677 and the PostgreSQL docs ("SCRAM-SHA-256 Authentication"). The nonce comes from `Options::nonce`, which is `crypto::random::fill` by default (`/dev/urandom` on Unix and `ProcessPrng` on Windows; on any other system sign-in fails with the error `this system has no source of random bytes here`) and which a test or a caller can replace. PBKDF2 is built on `crypto::hmac_sha256`. The client checks that:

- the server's nonce begins with ours and adds to it;
- the iteration count is at most `Options::max_iterations` (default 600,000; PostgreSQL uses 4,096), before any hashing is done, so a server cannot keep us busy;
- and at least `Options::min_iterations` (default 4,096): the server chooses the salt and the count, and the proof it gets lets it try passwords, so a small count would make each try cheap. A server that stores its passwords with fewer iterations (`scram_iterations`) is refused until the option is lowered;
- the server's signature is right, compared in constant time. After SCRAM has started, `AuthenticationOk` counts only once that has happened: a server that says "ok" without proving it knows the password is an error.
- when a password was given and there is no TLS, a server that says `AuthenticationOk` at once and never starts SCRAM is an error too (`Error::Auth`): nothing else shows that it is the server that was meant. With TLS the certificate has shown it, and with no password given a server that trusts the connection is as good as before.

Not done: SASLprep (RFC 4013/7613). The password is used as its UTF-8 bytes. For an ASCII password that is identical. For one with characters that SASLprep would change (such as a no-break space or a compatibility form), the proof differs from the server's and sign-in fails with `28P01`; it never succeeds wrongly. The user name is sent empty in the SCRAM message, as libpq does: PostgreSQL takes it from the start-up message.

### Channel binding

Over TLS the password proof is bound to the certificate that the server presented: `SCRAM-SHA-256-PLUS` with `tls-server-end-point` (RFC 5802 section 6, RFC 5929 section 4; module `binding`). The certificate check trusts every CA in your roots. Binding is for the case where one of them, or someone who got a certificate from one, puts another server in the middle: that server can pass the client's proof on, but the proof carries the hash of the wrong certificate, and PostgreSQL refuses it. **Only `Tls::require_channel_binding` makes sure of that.** By default the client also signs in to a server that offers no binding, and someone in the middle can often arrange that (below).

| The server offers | The client (as libpq's `channel_binding=prefer`) | With `Tls::require_channel_binding` (libpq's `require`) |
|---|---|---|
| `SCRAM-SHA-256-PLUS` | uses it and sends `p=tls-server-end-point,,` and the hash | the same |
| `SCRAM-SHA-256` only | signs in and sends `y,,`: "I can do it and saw no offer" | `Error::Auth`, and nothing of the password is sent |
| no password check (`trust`) | goes on | `Error::Auth` |

```rust
let mut tls = postgres::Tls::new(roots);
tls.require_channel_binding = true;
let config = Config::new("db.example.com", 5432, "app").password(&secret).with_tls(tls);
```

Who notices what:

- **A wrong certificate: the server.** It compares the hash with that of its own certificate and answers with an error (`28000`, `SCRAM channel binding check failed`), which is `Error::Server` here. The client can't tell by itself.
- **An offer that somebody took out on the way: the server too.** It offered the binding, sees `y,,`, and refuses (`28000`, `SCRAM channel binding negotiation error`). The flag is under the proof, so changing it on the way makes the proof wrong.
- **The client alone can't tell** a hidden offer from a server that has none (PostgreSQL before 11, some poolers).
- **Nobody notices, by default,** in two cases. PostgreSQL offers binding, and refuses `y,,`, only on a connection that has TLS itself. So someone in the middle with a certificate that your roots trust can go on to it without TLS: the server truly offers no binding, takes `y,,`, and the sign-in works if `pg_hba.conf` lets that user in without TLS (a `host` line does; `hostssl` lines alone don't). Or they say that no password is needed and never ask the real server.
- **`require_channel_binding` ends both**: the client refuses any sign-in that isn't bound. Set it if your server does binding (PostgreSQL 11 and later, reached over TLS).

What binding doesn't do: it doesn't help when the server's own private key is stolen, because the certificate is then the right one; and whoever receives a proof can still try passwords against it offline, so the password has to be a strong one.

- **The hash** is the one of the certificate's signature algorithm: SHA-256, SHA-384 or SHA-512, with ECDSA or RSA PKCS#1 v1.5.
- **A certificate with any other signature algorithm** ends the sign-in when the server offers binding. The client doesn't go on without it, because whoever chose the certificate could then turn the binding off. You won't meet this today: `x509` verifies no Ed25519, RSASSA-PSS, MD5 or SHA-1 signature, so the certificate check has already refused such a certificate. Compared with libpq: it fails for Ed25519 too (RFC 5929 leaves the binding undefined there), it can do RSASSA-PSS, and it follows the RFC's rule that SHA-256 replaces MD5 and SHA-1, which is left out here.
- **Behind a proxy that ends TLS itself** and opens its own TLS connection to PostgreSQL, the certificates differ and the sign-in fails, as it should: the proxy is in the middle. (One that goes on without TLS is the first case above: the sign-in works unless binding is required.) There is no setting to turn binding off (libpq has `channel_binding=disable`).
- **Without TLS** there is nothing to bind to: the client sends `n,,` and does not take an offer of `SCRAM-SHA-256-PLUS`. (libpq ends the sign-in when it sees that offer without TLS.)

### Sign-in tokens

Managed databases also take a short-lived token in place of a password, and ask for it in clear text. `Config::token` takes the function that makes one:

```rust
let config = Config::new(host, 5432, "app").tls(roots).token(move || fresh_token().map_err(|_| "no token"));
```

- A token needs TLS, and can't be bound to a certificate. `connect` refuses one without `Config::tls`, with `Tls::require_channel_binding` or next to a password, before it connects.
- It is made after the certificate has been checked and only when the server asks for clear text. A server that asks for SCRAM or MD5 doesn't get it.
- Every new connection asks for a new one, those of a `Pool` too, so a token that has run out is never used again. The function runs on the thread that connects: the connect deadline can't stop it, but the time it takes counts.
- A password is still never sent in clear text, inside TLS either.

[`db-token`](../db-token/README.md) makes the tokens of AWS.

## Managed databases

What each cloud's documents say about reaching its PostgreSQL with `Config::tls`, read on 23 December 2026. **Nobody has run this client against any of them with an account yet.** If you do, please say in [#1422](https://github.com/openrattleorg/rattle/issues/1422) which version it was and what happened. The client speaks TLS 1.3 only, so a server that stops at TLS 1.2 can't be reached.

The roots are PEM or DER files. `Roots::add_der` takes DER, and `tls::pem::certificates` reads every certificate of a PEM file:

```rust
let mut roots = Roots::new();
for der in tls::pem::certificates(&std::fs::read_to_string("global-bundle.pem")?)? {
    roots.add_der(&der)?;
}
```

| Database | Roots to trust | Host and sign-in |
|---|---|---|
| Amazon RDS and Aurora | [The bundle of all regions](https://truststore.pki.rds.amazonaws.com/global/global-bundle.pem), or `REGION/REGION-bundle.pem` beside it. GovCloud has its own | The endpoint's name, port 5432. A password, or a token of `db-token` |
| Aurora DSQL | [Amazon Root CA 1](https://www.amazontrust.com/repository/AmazonRootCA1.pem) | The cluster's endpoint, port 5432, database `postgres`, a token of `db-token` |
| Azure Database for PostgreSQL | [DigiCert Global Root G2](https://cacerts.digicert.com/DigiCertGlobalRootG2.crt) and [Microsoft RSA Root CA 2017](https://www.microsoft.com/pkiops/certs/Microsoft%20RSA%20Root%20Certificate%20Authority%202017.crt), both | The server's full name. A password, or an Entra access token for `https://ossrdbms-aad.database.windows.net` through `Config::token` |
| Google Cloud SQL | The instance's own server CA: `gcloud sql ssl server-ca-certs list --format="value(cert)" --instance=NAME` | Needs a DNS name in the certificate, see below. A password, or an OAuth access token through `Config::token` |
| OCI Database with PostgreSQL | The CA certificate under "Connection details" of the database system | The full name shown there, port 5432, a password |

- **Cloud SQL.** By default each instance has a CA of its own, and its certificate has a DNS name only with Private Service Connect. This client always checks the name, so it can't reach the other instances in that mode. Choose the shared CA (`GOOGLE_MANAGED_CAS_CA`) or your own (`CUSTOMER_MANAGED_CAS_CA`): their certificates carry the instance's DNS name. Connect to that name, or keep the address in `Config::host` and put the name in `Tls::server_name`. For the shared CA the roots come from `gcloud sql ssl server-certs list --format="value(ca_cert.cert)" --instance=NAME`. A service account's user name is its e-mail address without `.gserviceaccount.com`.
- **Through a tunnel**, such as a bastion of Oracle Cloud: connect to `127.0.0.1` and put the database's full name in `Tls::server_name`.
- **Aurora DSQL** isn't all of PostgreSQL. A transaction that meets another one fails, at `commit` at the latest, with SQLSTATE `40001`: use [`run_transaction`](#transactions-that-run-again). A transaction changes at most 3,000 rows. It holds one statement that changes the schema, or statements that change rows, not both, so `postgres::migrate` and [`migrate`](../migrate/README.md) don't work there. The server ends a connection after an hour, which the pool's `max_lifetime` of 30 minutes stays under.

### Google Cloud Spanner

Spanner speaks its own protocol. For a database with the PostgreSQL dialect Google has [PGAdapter](https://github.com/GoogleCloudPlatform/pgadapter), a proxy that takes PostgreSQL connections and passes them on to Spanner. This client works through that proxy; it has no Spanner protocol of its own. What follows is from the proxy's documents, read on 23 December 2026. **Nobody has run this client against PGAdapter or Spanner yet**: the tests use a made-up server that gives a transaction the answers those documents name.

Run the proxy beside your app, on the same machine or in the same pod:

```sh
java -jar pgadapter.jar -p PROJECT -i INSTANCE -d DATABASE
```

```rust
let config = Config::new("127.0.0.1", 5432, "app").database("DATABASE");
let mut db = Connection::connect(&config, &Options::default())?;
let left = db.run_transaction(5, |tx| {
    let rows = tx.query("SELECT balance FROM accounts WHERE id = $1", &[&1])?;
    let balance = rows.get(0).ok_or(Error::BadValue("no such account"))?.get_i64(0)?.unwrap_or(0);
    tx.execute("UPDATE accounts SET balance = $1 WHERE id = $2", &[&(balance - 50), &1])?;
    Ok(balance - 50)
})?;
```

- The proxy signs in to Google Cloud, with the credentials of the machine or a file named with `-c`. By default it asks its own clients for nothing and speaks plain text, so whoever reaches its port has its rights: keep the port on the loopback address. With `-a` it asks for a password in clear text, which this client refuses.
- Spanner aborts read-write transactions as part of normal work. The proxy runs one again by itself where it can. When what the transaction had read has changed since, it says `40001`, and `run_transaction` runs yours again.
- A statement that changes the schema can't run inside a transaction, so `postgres::migrate` and [`migrate`](../migrate/README.md) don't work there.

## Base64 for SCRAM

The public `postgres::base64::{encode,decode}` API is exposed by `pub mod base64` in `src/lib.rt` for the Base64 used by SCRAM-SHA-256:

- `encode(bytes: &[u8]) -> String` implements RFC 4648 section 4: the alphabet is `A-Z`, `a-z`, `0-9`, `+`, `/` (not base64url), and padding is canonical: each group has four characters, with `=` only at the end when needed. SCRAM uses this encoding for the random nonce, the salt (`s=`), the client proof (`p=`) and the server signature (`v=`), as required by RFC 5802 section 2.2.
- `decode(text: &str) -> Option<Vec<u8>>` accepts only canonical RFC 4648/5802 input. It returns `None` for a length not divisible by four, padding in the middle or too much padding, characters outside the alphabet, or non-zero spare bits. Missing required padding, base64url characters, whitespace and otherwise non-canonical inputs are refused rather than silently normalized.

```rust
use postgres::base64::{encode, decode};

fn main() {
    assert_eq!(encode(b"foo"), "Zm9v");
    assert_eq!(decode("Zm9v"), Some(b"foo".to_vec()));
    assert_eq!(encode(b"f"), "Zg==");
    assert_eq!(decode("Zg="), None);   // missing required padding
    assert_eq!(decode("Zh=="), None);  // non-zero spare bits
}
```

## Statements kept between calls

By default the server parses the SQL of every call. With `Options::max_statements` above 0, a connection gives a statement a name when it first runs (`Parse` with a name) and later calls with the same SQL text only describe and bind it:

```rust
let options = Options { max_statements: 64, ..Options::default() };
let mut db = Connection::connect(&config, &options)?;
db.query("SELECT name FROM users WHERE id = $1", &[&1])?;   // Parse (named), Bind, Describe, Execute, Sync
db.query("SELECT name FROM users WHERE id = $1", &[&2])?;   // Describe (statement), Bind, Execute, Sync: no SQL
```

**It is off by default, and with it off the bytes sent are the same as before.** Turn it on for a connection, or a `Pool`, that talks to PostgreSQL itself or through a pooler in session mode. The rules are in the module `statements`, the tests in `src/tests/kept.rt`.

- **What is kept.** `SELECT`, `INSERT`, `UPDATE`, `DELETE`, `MERGE`, `VALUES` and `WITH`: the statements that `PREPARE` takes ("PREPARE" in the SQL reference). The first word decides, after white space only, so a statement that begins with a comment or a parenthesis is not kept. `BEGIN`, `COMMIT`, `ROLLBACK`, DDL, `SET`, `LISTEN`, `NOTIFY`, COPY, the statements of `transaction`, `listen`, `unlisten` and `notify`, any SQL over 16 KiB, and every statement while the transaction has failed are sent as before. The text is compared byte for byte: another letter case or another space is another statement.
- **How many.** At most `max_statements` for each connection, on the client and on the server. When a new one needs room, the one unused for the longest time goes: its `Close` is the first message of the same write, before the new `Parse`. The client holds the SQL text of each (at most `max_statements` times 16 KiB) and looks a statement up by comparing texts, so the limit is meant to be tens or a few hundred. **Put values in parameters, not in the SQL**: SQL that differs on every call is parsed every time and pushes the useful statements out.
- **Names.** `rattle_`, sixteen hex digits drawn once for the connection from `Options::nonce`, sixteen hex digits of the SHA-256 of the SQL text, and a counter. A name is never used twice, and a statement counts as kept only after the server's `ParseComplete`, as closed only after its `CloseComplete`. So a name stands for one SQL text for as long as the server may know it. The hash is for an `Options::nonce` that was replaced by one that is not random: two connections can then give the same name, but only to the same SQL text. If `Options::nonce` gives no random bytes at all, nothing is kept.
- **The columns are asked for on every call**, never remembered: a kept statement is sent as `Describe` (statement), `Bind`, `Execute`, `Sync`, and the rows are read with the `RowDescription` of that same answer.
- **A statement that the server no longer knows** (`DEALLOCATE`, `DISCARD ALL`: SQLSTATE `26000`) **or whose columns changed** (`ALTER TABLE` under a `SELECT *`: `0A000`, "cached plan must not change result type"). When the error answers `Describe`, the first message, the server "reads and discards messages until a Sync is reached" ("Extended Query" in the protocol docs): `Bind` and `Execute` were never read, so nothing ran. Outside a transaction, and for these two SQLSTATEs only, the client then drops the statement and sends the call once more, parsed anew under a new name. That second answer is the caller's, whatever it is. PostgreSQL 17 answers `Describe` that way for a statement it no longer knows and for changed columns of a statement that returns rows (read in its source, `exec_describe_statement_message`; the test against a real server is `statements_kept_on_a_real_server_run_once_and_follow_the_table`); where a server reports either one later, at `Bind`, the next point applies.
- **Nothing else is sent a second time.** Inside a transaction the same error has failed the transaction, so it goes to the caller (roll back and run the transaction again); the statement is dropped, and the next call parses it anew. Any other error that answers `Describe` goes to the caller as well: the server takes the locks of a statement there, so a cancel, a `lock_timeout` or a `statement_timeout` can end it, and sending the call again would wait a second time. An error that answers `Bind` goes to the caller too, because the server reads the values there and that can run a check of a domain. In both cases the statement is dropped, also when the cause was only a bad value, and the next call parses it anew. An error after `BindComplete` is the statement's own, and the statement stays.
- **Parameter types** are not sent (`Parse` gives none), so the server infers them when it parses and they stay for as long as the statement is kept. **A kept statement is therefore not always the same as sending the SQL again**, as PostgreSQL says of `PREPARE` ("semantically almost equivalent", in its Notes). If the type of a column changes while a statement that writes to it is kept (`ALTER TABLE ... ALTER COLUMN ... TYPE`), the statement keeps the old type of its parameter: the server may refuse a value at `Bind` that it would now take (the caller gets that error once, and the next call parses anew), or take the value as the old type and convert it, with no error. The same holds for what the server reads when it parses, such as a date written in the SQL text under another `DateStyle`. After such a change, use a new connection, or run `DEALLOCATE ALL` on this one: the client then parses each statement anew. None of this was tried on a server; it is from PostgreSQL's documentation and source.
- **Which table a name means** is settled when the statement is parsed, too. PostgreSQL parses a kept statement again when `search_path` changes or when a table that the statement uses is changed. It does not when a new table of the same name appears in a schema that comes earlier in an unchanged `search_path` (the same Notes of `PREPARE`). A kept statement that names the table without its schema then goes on reading and writing the old table, with no error, while a new connection uses the new one. A pool hands that connection on as it is. If you switch tables that way, write the schema in the SQL, or replace the connections that were open before the switch.
- **One deadline** (`Options::timeout`) covers the call, a second sending included.
- **A pool** hands a connection on with its statements: they belong to the session. So the pool resets such a connection with the statements that `DISCARD ALL` stands for, without `DEALLOCATE ALL` and `DISCARD PLANS`, all in one write. A statement that a caller prepared with `PREPARE` stays as well. A new connection starts with none.
- **Behind a pooler in transaction or statement mode** (PgBouncer's `pool_mode`), a name belongs to whichever server connection the call happened to use. **Leave this off there.** With it on: a name can only meet a statement with the same SQL text (see Names), each miss outside a transaction costs a second sending, each miss inside one fails the transaction, and the statements pile up on the server's connections, because a `Close` reaches whichever connection is next. A pooler that tracks prepared statements itself (PgBouncer's `max_prepared_statements`) was not tried with this client, and nothing here says that the second sending works through one.
- **What it costs when on:** a call can fail that would not fail with this off. Inside a transaction: once, after `DEALLOCATE`/`DISCARD` in the same session or a change of a table by anyone, and the transaction has failed with it. Outside one: once, when the error comes at `Bind` (see Parameter types). A cancel or a timeout while the server describes a kept statement costs that statement its place, and the next call parses it again. And the server plans a named statement differently: after some runs it may settle on one plan for all values (`plan_cache_mode` in the PostgreSQL docs), which for unevenly spread data can be slower than a plan for each call.

## Transactions that run again

A database may end a transaction because it met another one: SQLSTATE `40001` (at the isolation levels `REPEATABLE READ` and `SERIALIZABLE`, and always possible with Aurora DSQL and Spanner) or `40P01` (a deadlock). Nothing of it was kept, and the answer is to run it again from the start. `run_transaction(attempts, work)` does that:

- It sends `BEGIN`, calls `work`, and sends `COMMIT`. If a statement that `work` gives back the error of, or the `COMMIT`, fails with one of those two codes, it rolls back, waits, and starts over on the same connection, `attempts` times in all. Then it returns the server's error.
- The wait is up to 10 ms after the first attempt and doubles up to 1 s. Half of it is random, so that two transactions don't keep meeting.
- Any other error rolls back and is returned at once. So is a connection that breaks or runs out of time during `COMMIT`: the server may have kept the transaction, and running it again could do it twice.
- `work` may run several times. Keep out of it what must happen once, such as sending an e-mail, and read again inside it whatever it decides on.

## After an error

- A server error (`Error::Server`) is read on to `ReadyForQuery`, so the connection is in a known state and can carry on. A failed transaction stays failed (`tx_status()` says `Failed`) until it is rolled back.
- A fatal server error (`FATAL`, `PANIC`: for example the administrator ended the session), a broken or cut-off read, a timeout (unless the statement is [cancelled](#cancelling-at-the-deadline)), a message that is not the protocol, a result over its limit, and a COPY that arrives where this client does not expect one (through `query` or `execute`, or in the wrong direction) all make the connection **unusable**: every later call says `Error::Unusable` and sends nothing, and the socket is shut down. A late answer to a statement that timed out can never be taken for the answer to the next. A COPY run through `copy_from_stdin` or `copy_to_stdout` is different: an error in the middle of it is read on to `ReadyForQuery` and the connection stays usable. A `next_notification` wait that runs out of time between two messages is the one exception: it says `Ok(None)` and the connection stays usable (a timeout while reading on to `ReadyForQuery` after a server error does make it unusable).
- A call that our own checks refuse (`BadRequest`, a NUL in the SQL) sends nothing and changes nothing. One exception: `fail` on a `COPY FROM STDIN` guard takes the guard by value, so a `fail` refused for a NUL in its message still drops the guard, and dropping an unfinished guard aborts the copy with `CopyFail` — the copy must be ended on the server, not leaked.

## Limits and deadlines

`Options`: `connect_timeout` 10 s; `timeout` 30 s for one statement (writing it and reading the whole answer, one deadline, so a server that sends a byte now and then cannot hold the caller); `max_message` 16 MiB, checked as soon as the five header bytes of a message are in, before anything is buffered, and 30,000 bytes until the sign-in is done (`login::MAX_MESSAGE`, as in libpq), since until then nothing has shown who the server is; the parameters it reports take at most 256 KiB (`login::MAX_PARAMETERS`); `max_rows` 1,000,000; `max_result_bytes` 64 MiB; `max_iterations` 600,000 and `min_iterations` 4,096; `max_notifications` 1,000, the most notifications one connection holds at once, and `max_notification_bytes` 64 MiB, the most bytes of channel and payload text the queue holds at once (counted like `max_result_bytes`); a notification that arrives when the queue is full is `Error::TooLarge` and makes the connection unusable, so on a listening connection a statement that failed this way may still have taken effect. Every count and length inside a message is checked against the bytes that are left before anything is allocated, and the decoder never panics, whatever a server sends. It takes bytes in any split.

### Cancelling at the deadline

When `timeout` passes, the call ends and the connection is closed, but the server does not notice and goes on working. With `Options::cancel_timeout` the client tells it to stop:

```rust
let options = Options { timeout: Duration::from_secs(5), cancel_timeout: Duration::from_secs(2), ..Options::default() };
```

- **What is sent:** a `CancelRequest` with the key that the server gave at the start-up, on a second connection to the address that the first one reached. It goes over TLS, with the same checks of the certificate, when the first one does.
- **What the call says:** usually `Error::Server` with SQLSTATE `57014`, the code that the server's own `statement_timeout` gives too. The connection stays usable. A cancelled statement fails its transaction, as any other error does.
- **A cancel can come too late.** Inside a transaction the call then returns the normal answer, and the connection stays usable. A statement that has committed by then (`COMMIT`, or any statement outside a transaction) says `Error::Timeout` instead, and the connection is unusable, as without the option. The reason is a server that waits for a synchronous standby at each commit: a cancel ends that wait but not the commit, so the standby may not have it, and the server's warning about it can be switched off (`client_min_messages`). This includes a `SELECT`: it may have called a function that writes, and the answer doesn't say so.
- **With a synchronous standby, a cancel shows the write early.** While a commit waits for the standby, no other session sees what it wrote. A cancel ends that wait, so others see it at once, and it is lost if the standby takes over without it. `Error::Timeout` tells only the caller. Without the option the wait goes on after the call has ended. So leave the option off where nobody may see a write before the standby has it.
- **How long it takes:** at most `timeout` and `cancel_timeout` together. (Closing a TLS connection after `Error::Timeout` can add up to 5 seconds, with or without the option, when the server has stopped reading.) That is why it is off by default: a server that is gone would hold every call for the longer time.
- **The next statement is safe.** The server closes the second connection once it has signalled the session, and the client waits for that before it goes on. If the cancel can't be sent, the second connection breaks off in any other way, or that end or the answer doesn't come in time, the call says `Error::Timeout` and the connection is unusable, as without the option.
- **Not covered:** a statement that is still being written at its deadline, and COPY.

A `COPY TO STDOUT` is bounded by `max_result_bytes` and `max_rows` (rows counted by newline) as well as `max_message` per `CopyData`, and the `timeout` covers the whole copy. Each `write`, `finish` and `fail` of a `COPY FROM STDIN` gets one `timeout` deadline of its own, and reading what the copy has already sent is bounded too, so a server that keeps sending cannot hold the caller past the deadline or grow the buffer without bound.

Looking up a host name has no deadline (`std` cannot bound it); an address needs none.

## Not here yet

Turning channel binding off (see above), a client certificate (`sslcert`, `sslkey`), a certificate revocation list, the system's root store, TLS with AES-256-GCM, `sslmode=require`/`prefer`/`verify-ca` (see above), binary parameter formats and binary formats for types other than boolean, whole-number, float, supported text columns (`name`, `text`, `varchar`, `char`/`bpchar`), `bytea`, `uuid` and `timestamptz` query results (including binary COPY), parameters in COPY statements, `COPY BOTH` (streaming replication), cancelling a COPY, cancelling a statement from another thread, `Parse` with parameter types, keeping a statement that begins with a comment or a parenthesis, sending a call again after an error at `Bind`, sending several statements in one call, the other authentication methods (Kerberos, GSS, SSPI, clear-text, MD5).

```sh
stack/test.sh postgres
```

The tests run a scripted fake server over loopback for the order of messages and for servers that misbehave. They also use the example of RFC 7677. The pool's tests use a fake server that takes many connections. For TLS (`src/tests/secure.rt`) the fake server speaks `SSLRequest` and then TLS with `tls::ServerConnection`, with certificates that the tests build and sign themselves: a good chain, a wrong name, an unknown root, no roots, a forged signature, an expired certificate, `N`, bytes after the `S`, direct negotiation with and without the ALPN name, a cut without `close_notify`, a silent server, and a server that asks for a sign-in token; and for channel binding a certificate that matches, another valid certificate in the middle, a server that doesn't offer it, an offer that was taken out, and both refusals of `require_channel_binding`. Real runs against an official `postgres` image, with and without `ssl=on`, are done by hand for now (see the PR): `a_pool_against_a_real_server_shares_few_sessions_and_drops_bad_ones` is `#[ignore]`d and runs with `PGHOST` (and `PGPORT`) set, a role `alice` with the password `pencil` and a database `shop`, as `postgres-tests --ignored`. `kept::statements_kept_on_a_real_server_run_once_and_follow_the_table` needs the same; it counts with a sequence that each call ran once, also after `DEALLOCATE ALL`, `DISCARD ALL` and `ALTER TABLE`. `cancel::a_real_server_stops_the_statement_and_never_the_next_one` needs the same, and runs over TLS when `PGSSLROOTCERT` is set. `a_real_server_takes_the_bound_password` needs the same with `ssl=on`, and `PGSSLROOTCERT`, the root certificate in DER; `PGHOST` has to be a name or an address in the server's certificate.
