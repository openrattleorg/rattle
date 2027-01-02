# migrate

Schema migrations for the embedded [`db`](../db/README.md) and for [`postgres`](../postgres/README.md): a list of numbered SQL scripts that brings a database up to the newest version, each script once. Std only, plus `crypto` for SHA-256. Issue: [#281](https://github.com/openrattleorg/rattle/issues/281).

```rust
use migrate::Migration;

const MIGRATIONS: &[Migration] = &[
    Migration { version: 1, name: "users", sql: include_str!("../sql/1_users.sql") },
    Migration { version: 2, name: "orders", sql: include_str!("../sql/2_orders.sql") },
];

let mut db = db::store::Database::open(Path::new("app.db"))?;
let applied = migrate::apply(&mut db, MIGRATIONS)?;          // the versions it ran now: [1, 2]
let status = migrate::status(&mut db, MIGRATIONS)?;          // current: Some(2), pending: [], writes nothing
```

The same calls take a `postgres::Connection`.

| Part | What it does |
|---|---|
| `Migration` | A version (1 up to `i64::MAX`), a name and the SQL text. A `&'static [Migration]`, so an app can `include_str!` its files |
| `apply`, `apply_at` | Makes the table, checks the list against it, runs what is missing, in order. Returns the versions it ran. `apply_at` takes the time to record (seconds since 1970); `apply` reads the clock |
| `status` | `Status { current, pending }` and every refusal `apply` would give, with no write (not even the table). On PostgreSQL an open transaction must be `READ COMMITTED` |
| `checksum` | SHA-256 of the SQL in hex, with `\r\n` read as `\n` |
| `statements` | The SQL split at each `;` that ends one |
| `Backend` | What a database must do (begin with a lock, commit, roll back, make the table, read and write its rows, run a statement). `Database` and `Connection` have it |
| `Error` | `List`, `Sql`, `Changed`, `Unknown`, `Missing`, `Failed` and `Backend`; each one that is about a migration names its version |

## What it keeps

Each point has a test in `src/tests.rt`, and the guards have controls in `stack/controls.py`.

- **The list is checked before anything runs.** A version is 1 or more, and versions must rise strictly (no repeat, no step back). The first need not be 1, and numbers may be skipped. Each migration needs a name and at least one statement. A quote or comment that never closes, a `BEGIN` or `COMMIT` and the other cases below are found in every migration of the list first, so a typo in migration 9 stops a run that would have applied 3 to 5.
- **The table** `schema_migrations` holds `version`, `name`, `checksum` and `applied_at` (seconds since 1970). It is made when it is missing. On PostgreSQL it counts only if it belongs to the role that asks, to the owner of the database or to a superuser, and has no trigger of another role ([why, and what to do with a table that is refused](../postgres/README.md)); `status` asks the same, so a role that only reads the status needs a table of the database's owner.
- **One migration, one transaction.** Its statements and its row in the table commit together. When a statement fails, everything of that migration is undone, the earlier ones stay, `apply` stops and says `migration N failed: ...`. A migration must not start or end a transaction itself (`PREPARE TRANSACTION` ends it too).
- **Not inside your own transaction.** `apply` commits and rolls back, so it refuses a database or connection with a transaction open and leaves it as it was.
- **An edit after the fact is refused.** When a migration that ran has other SQL now, `apply` says `migration N was changed after it ran` and runs nothing. Renaming it is fine; only the SQL counts. The checksum ignores a Windows checkout's `\r\n`, so the same file on two systems is the same migration.
- **A program older than its database is refused.** When the table holds a version the list does not have, `apply` says `the database has migration N, which this program does not know`. So is a gap: a version below the newest applied one that never ran (`migration N never ran, but a newer one did`), which usually means two branches that both added a migration.
- **No down migrations.** Going back is a new migration.

## Several statements, and what the splitter refuses

Both databases run one statement at a time, so `statements` cuts the SQL at each `;` that is not inside `'...'` or `"..."` (a doubled quote stays inside) or a comment, nor in parentheses (`CREATE RULE ... DO (...; ...)`) or in the `BEGIN ATOMIC ... END` of a `CREATE FUNCTION` or `CREATE PROCEDURE`. Comments are taken out: `/* ... */` (which nest, as in PostgreSQL) becomes a space, and of `-- ...` only the line feed or carriage return that ends it stays, or a space at the end of the input. So both can be used in a migration for either database. PostgreSQL joins two strings as it would in the file itself: over a line end, but not with a `/* ... */` between them. It refuses what it cannot cut safely: `$` outside a quote (dollar quoting), `E'...'` strings, and a quote, `/*`, `(` or `BEGIN ATOMIC` that never closes. Put such SQL in a function that the migration calls, or write it as plain SQL.

## One process at a time

- **`db`**: a file is opened by one process at a time ([its README](../db/README.md)), so there is nothing to lock. Two processes that open the same file would each hold their own copy and the last commit would win, whether or not they migrate.
- **`postgres`**: each step is `BEGIN ISOLATION LEVEL READ COMMITTED` and then `pg_advisory_xact_lock(8241996836448333159)`, the bytes of `rattlemg` (`LOCK_KEY`). The server holds the lock until COMMIT or ROLLBACK, and lets it go if the connection dies. The step reads the table only after it holds the lock, so a second process that waited sees what the first did and goes on from there. The level is named because the lock only helps under it: under `REPEATABLE READ` or `SERIALIZABLE` (a database or role default) the first statement of the transaction, the lock itself, takes the snapshot before the wait, and the second process would not see what the first wrote and would run it again (a real server with `default_transaction_isolation = 'serializable'` did exactly that). A statement that PostgreSQL refuses inside a transaction (`CREATE INDEX CONCURRENTLY`) cannot be a migration. Other work on the database is not stopped: the lock only keeps migrators apart.

## Tests

`stack/test.sh migrate` runs over real `db` files, with no server. Four tests need a server, and do nothing unless `MIGRATE_POSTGRES=host:port:user:password:database` names a scratch database: `postgres_does_what_db_does_and_one_session_at_a_time` runs the same steps on PostgreSQL, and four sessions at once (it drops `schema_migrations`, `users` and `orders` there), `postgres_refuses_an_open_transaction_and_commits_nothing_of_it` calls `apply` inside a transaction, and `postgres_takes_the_table_of_no_other_role` and `postgres_runs_no_code_of_a_role_that_shadows_or_races` try what a second role can do (their user has to be a superuser: they make and drop the databases `migrate_test` and `migrate_shadow` and some roles). CI sets no server, so they are not part of CI. They were run by hand against PostgreSQL 16, 17 and 19.

Run its tests with `stack/test.sh migrate`.
