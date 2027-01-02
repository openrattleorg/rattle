# db

An embedded SQL database in one file, written in Rattle with no C library. The whole database is held in memory and each commit writes the whole file, so it fits an app's own data, not a data warehouse. One process at a time opens a file. Issue: [#281](https://github.com/openrattleorg/rattle/issues/281).

```rust
use db::store::Database;
use db::value::Value;

let mut db = Database::open(Path::new("shop.db"))?;
db.execute("CREATE TABLE item (id INTEGER PRIMARY KEY, name TEXT NOT NULL)", &[])?;
db.execute("INSERT INTO item VALUES (?, ?)", &[Value::Int(1), Value::Text("tea".into())])?;
let found = db.execute("SELECT name FROM item WHERE id = ?", &[Value::Int(1)])?;
```

| Part | What it does |
|---|---|
| `value` | `Value` (`Null`, `Int(i64)`, `Text`) and the two column types; strict, nothing is converted |
| `parse` | Reads one SQL `Statement` from text. It handles CREATE TABLE, DROP TABLE, INSERT, SELECT (joins, table aliases and `t.col`, WHERE, GROUP BY, HAVING, ORDER BY, LIMIT, OFFSET, `count(*)`, `count(expr)` and the aggregates `sum`, `avg`, `min`, `max` in the SELECT list, HAVING and ORDER BY), UPDATE, DELETE, BEGIN, COMMIT, ROLLBACK. Anything else, and anything after the statement, is an error. Depth and size are bounded. `group` and `having` are reserved. The parser reads aggregate names as functions only when `(` follows |
| `engine` | Runs a statement on the tables in memory, all or nothing. The primary key has an ordered in-memory index: `WHERE key = constant` reads its row directly and `WHERE key <, <=, >, >= constant` reads only the matching key range (with the constant on either side), while every other filter scans the table. NULL is unknown and aggregates skip it, giving NULL over an empty group; overflow and division by zero are errors |
| `join` | `[INNER] JOIN ... ON`, `LEFT/RIGHT/FULL [OUTER] JOIN ... ON`, `CROSS JOIN` and qualified names, in SELECT only (`UPDATE` and `DELETE` take plain names). A plain name that two tables have is an error, even when no row is read, except a name of the answer in `ORDER BY`. `NATURAL` joins are refused. A SELECT may have up to 64 JOIN clauses after the first table. Each join can produce up to 1,000,000 rows of at most 10,000 columns. All joins together may read up to 30,000,000 values, including the keys read to build lookup tables. `inner`, `join` and `on` are reserved words |
| `order` | What `ORDER BY` names: a name alone is first a column of the answer (`SELECT 0 - n AS n ... ORDER BY n` sorts what is shown), then one of the table; a number alone is the column of the answer at that place, from 1. A name that two different columns of the answer have is an error, as in PostgreSQL. Inside an expression both are what they are elsewhere |
| `aggregate` | The aggregates `sum`, `avg`, `min` and `max` over a group's values (added in `i128`, so row order does not matter), `count(*)` over its rows, `count(expr)` over the rows where it is not NULL, and which columns a grouped query may name |
| `file` | The file's bytes: a header, the tables and an FNV-1a sum. A file cut short, damaged or crafted is refused whole |
| `store` | `Database`: opens a file, runs statements with `?` parameters (exactly as many as the statement has), commits by writing a new file, flushing it and renaming it over the old one |
| `db FILE SQL` | A command that runs one statement and prints the rows, split by tabs (`print`). A reader that has gone, as in `db FILE SQL \| head -1`, is no error |

The database looks up a single equality between columns of the same type by value. It checks other `ON` conditions pair by pair. For a large inner join you can move extra conditions to `WHERE` to keep the lookup. With a left join that can change the result. For example, `LEFT JOIN sale ON item.id = sale.item_id AND sale.total > 4` keeps items with no sale over 4 and fills the sale columns with NULL. Moving `sale.total > 4` to `WHERE` removes those items.

What it keeps, each tested in `src/tests.rt`, `src/aggregate_tests.rt`, `src/analysis_tests.rt`, `src/having_tests.rt`, `src/order_tests.rt`, `src/expr_tests.rt`, `src/join/tests.rt`, `src/review_tests.rt` and `src/stress_tests.rt`:

- values from the program go in only as `?` parameters and are data however they read;
- a value that does not fit its column, a NULL in a NOT NULL column and a repeated primary key are refused;
- a column that the table does not have is an error whatever rows the table holds, in SELECT, UPDATE and DELETE, and so is one that INSERT or SET names twice;
- a primary key is indexed in memory in key order; equality and range comparisons on it use the index, while inserts, deletes, updates (including moving many keys in one statement) and reopening a file keep the index in step, and a failed statement leaves both the rows and the index as they were;
- the index is private and supported mutations go through statements (`engine::run`, or `Database::execute` over it): INSERT, UPDATE, DELETE, rollback and reopening leave both index maps at the rows' current positions after every outcome. `Table.rows` is public for reading; editing it directly bypasses the index and is not supported;
- `sum`, `avg`, `min` and `max` skip NULLs and give NULL over an empty group; `sum` and `avg` need INTEGER — a TEXT column, a text literal, a `||` concatenation, a negation of one or arithmetic with a known text operand is refused before any row is read — add up in `i128` so the row order does not matter, and report an overflow only when the final result does not fit i64; `avg` gives an INTEGER too, truncated toward zero (the mean of 1 and 2 is 1); `count(expr)` counts the rows where it is not NULL; `group` and `having` are reserved words while the aggregate names stay usable as names; GROUP BY splits the rows into groups, HAVING keeps the groups whose condition is true, a column named outside an aggregate must be a grouping column unless the whole expression is one of the GROUP BY expressions, and every column a SELECT names must exist in the table;
- a failed statement changes nothing, and ROLLBACK forgets every change since BEGIN;
- what committed is in the file when `execute` returns; a commit that fails before its rename leaves the old file. If the folder can't be flushed, the commit is an error that says that the change may not be durable: the new file is in place, and after a power cut it is that one or the old one, whole. The transaction stays open to try again if the old file was left, and is over if the new one is in place. Windows can't flush a folder, so there `Ok` doesn't cover a power cut.

The sum finds damage, not tampering: whoever can write the file can write a good sum, so every table is checked against its own columns as it is read.

Run its tests with `stack/test.sh db`.
