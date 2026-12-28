# orm

An ORM for Rattle. You describe a table as a struct, and then read and write its rows with typed queries instead of SQL strings. It works with the embedded [`db`](../db/README.md) and with [`postgres`](../postgres/README.md), and you can [add another database](#add-a-database) from your own crate. If you have used [Diesel](https://diesel.rs/) in Rust, the queries will look familiar. Tracking: [#69](https://github.com/openrattleorg/rattle/issues/69). Design: [RFC 1542](../../rfcs/1542-orm.md).

```rust
use orm::{Condition, Find, QueryDsl};

orm::table! {
    #[derive(Clone, Debug, PartialEq)]
    pub struct Note in notes {
        key id: i64,
        owner_id: i64,
        body: String,
        folder: Option<String>,
    }
}

let mut db = db::store::Database::open(Path::new("app.db"))?;       // or a postgres::Connection
orm::create_table(notes::table).execute(&mut db)?;

let tea = Note { id: 1, owner_id: 7, body: "buy tea".into(), folder: None };
orm::insert_into(notes::table).values(&tea).execute(&mut db)?;

let one: Option<Note> = notes::table.find(1).first(&mut db)?;
let mine: Vec<Note> = notes::table
    .filter(notes::owner_id.eq(7).and(notes::body.ne("")))
    .order(notes::id.desc())
    .limit(20)
    .load(&mut db)?;

orm::update(notes::table.find(1)).set((notes::body.eq("coffee"), notes::folder.set_null())).execute(&mut db)?;
orm::delete(notes::table.find(1)).execute(&mut db)?;
```

The compiler catches common mistakes: comparing a column with a value of the wrong type, using a column of another table, or calling `update` or `delete` without a filter. Values are always sent separately from the SQL, so they can't inject anything. The code that writes the SQL is [proved correct](#what-is-proved). For a whole app that uses it, see [`notes/src/store.rt`](../notes/src/store.rt).

| Part | What it does |
|---|---|
| `table!` | Declares a table. It makes the struct for a row, and a module with the table and its columns (`notes::table`, `notes::body`). The key comes first. A column is an `i64`, a `bool` or a `String`, or an `Option` of one if it can be NULL |
| `query` | The queries. On a table: `find`, `filter`, `order`, `limit`, `offset`, `load`, `first` and `count`. To make changes: `create_table`, `insert_into`, `update`, `delete`, and `update_all` and `delete_all` for a whole table |
| `transaction` | Runs a closure in a transaction. If the closure returns an error or panics, everything it did is rolled back. Transactions can't be nested |
| `Backend` | The trait that connects `orm` to a database. `db` and `postgres` have it already |
| `Error` | `Refused` if the query can't be written as SQL, `Row` if a row doesn't fit its struct, and `Database` for an error from the database. That one is passed on unchanged, so `error.downcast_ref::<postgres::Error>()` gives you the original |
| `statement` | The layer below the queries: a statement as plain data, and `write`, which turns it into SQL |

## Databases

The same queries work on both databases, with a few differences:

| | `db` | PostgreSQL |
|---|---|---|
| Types for `i64`, `bool` and `String` | `INTEGER`, `INTEGER` (0 or 1), `TEXT` | `BIGINT`, `BOOLEAN`, `TEXT` |
| Sorting and comparing text | By bytes | By the database's collation, so the order can differ |
| When a statement in a transaction fails | You can carry on and still commit the rest | The whole transaction is lost, and `transaction` returns an error |

NULL sorts first on both, or last with `desc()`.

## Add a database

Implement `Backend` for your database's connection. You can do this in your own crate, without changing `orm`:

```rust
use orm::statement::{Dialect, Names, Places, Type, Value};
use orm::{Answer, Backend, Error};

impl Backend for Spanner {
    fn dialect(&self) -> Dialect {
        Dialect {
            names: Names::Backticks,
            places: Places::At,
            needs_where: true,
            bool_type: "BOOL",
            int_type: "INT64",
            text_type: "STRING(MAX)",
            ..Dialect::STANDARD
        }
    }

    fn run(&mut self, sql: &str, values: &[&Value], columns: &[Type]) -> Result<Answer, Error> {
        // Send `sql` with `values` beside it, and give the rows back.
    }
}
```

Most databases need only these two methods. `Dialect` describes how the database writes SQL: how it quotes names, what its placeholders look like, what its types are called, whether NULL needs an explicit place in the sort order, and whether changing a whole table needs a `WHERE`.

If that isn't enough, you can override more:

- **`ask`**, when one kind of statement needs different SQL. BigQuery, for example, wants `PRIMARY KEY NOT ENFORCED` in `CREATE TABLE`. Handle that statement yourself and pass the others to `write_and_run`. The proof doesn't cover SQL you write there.
- **`begin`, `commit` and `rollback`**, when transactions work differently. Their doc comments say what each one must guarantee.

`orm` will get more types and statements over time. To keep your adapter compiling when it does, start your dialect from `Dialect::STANDARD`, and end each `match` on a `Type`, `Value` or `Statement` with a `_` arm that returns an error.

There are no adapters for other databases yet. The generated SQL was tried once by hand (24 December 2026) on SQLite 3.46, on MySQL 8 and on emulators of Spanner and BigQuery, and all of them accepted every kind of statement.

## What is proved

Rattle proves that the SQL means what the statement says: the right table, columns, conditions and order, with each value in its own place. This holds for every statement and every dialect, so a new adapter gets it for free. In more detail:

- **The SQL says exactly what was asked.** [`specs/Grammar.antt`](specs/Grammar.antt) defines how SQL is read. The proof shows that reading the generated SQL by those rules gives back the statement you started with.
- **Values never appear in the SQL.** It holds only placeholders, and each one stands for the right value. The grammar has no rule for a literal value, a comment or a second statement.
- **A statement is refused only for a known reason.** These are: a name that isn't allowed (it must be lowercase letters, digits and `_`, at most 63 characters, and not a reserved word), an empty list of columns, a column set twice, a filter nested more than 30 levels deep, an offset without a limit, or a column type in the dialect that isn't a plain type name.
- **A row reads back as it was written.** Turning a row's fields into values and back gives the same fields.
- **`write` never panics.**

What is not proved:

- **That real databases read SQL the way our grammar does.** To check this for `db`, a test gives 20,000 random statements to its parser.
- **`table!`, the typed queries and the adapters.** These are ordinary code with ordinary tests.
- **That a dialect is right about its database.** If you say that it quotes names with backticks, the proof believes you.
- **That `write` always finishes.**
- **The databases and the compilers.**

The proved code is [`src/sql.rt`](src/sql.rt). rustc can't read contracts, so [`src/statement.rt`](src/statement.rt) holds the same code without them, as in [`http`](../http/README.md). A test fails if the two differ, so change both together. To check the proof, with a compiler in `rattle/build/rattle`:

```sh
cd stack/orm && bazel build //:sql
```

The theorem is the contract of `write` in that file. CI checks it on every change here. It also runs [`proof_controls.py`](proof_controls.py), which plants bugs in the SQL writer and makes sure that the proof rejects each one.

## Limits

- A query reads one table. There are no joins, sums or groups yet, and each insert adds one row.
- A filter can chain about 30 conditions with `.and(..)`, because each one adds a level of nesting. One `set` takes up to eight changes.
- You choose the key of each new row; the database doesn't generate one.
- A column can't be named after a Rust keyword, such as `type`, because it is also a field of the struct.
- `#[cfg(..)]` doesn't work inside `table!`. To leave out a whole table, put it in a module that has the `#[cfg(..)]`.
- `create_table` does nothing if the table exists, even if its columns are different. To change a table, use [`migrate`](../migrate/README.md).

## Tests

`stack/test.sh orm`. The same suite, `src/tests/suite.rt`, runs on both databases. The PostgreSQL part needs a server: set `ORM_POSTGRES=host:port:user:password:database` to a scratch database (the tests create and drop the schemas `orm_suite`, `orm_unfinished` and `orm_dies` there). Without it those tests do nothing. CI sets no server, so there `src/tests/server.rt` plays one, giving the answers a real server would, and some wrong ones.
