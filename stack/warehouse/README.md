# warehouse

A data warehouse from a server: load rows in batches, and page through a query's answer. Three are there: BigQuery over its REST API, with the access tokens of [`google-storage`](../google-storage/README.md), Amazon Redshift over its Data API, with the signed calls of [`aws`](../aws/README.md), and Snowflake over its SQL API, with the key pair of a user. Tracking: [#1430](https://github.com/openrattleorg/rattle/issues/1430).

**No real warehouse was used.** It has only run against a server in its tests, whose answers were written by hand after the documentation of the services. They are not recordings of the real ones.

| Module | What | Notes |
|---|---|---|
| `client` | `Warehouse` | One project: `new`, `at` for an emulator or a private endpoint, `in_location`, `in_batches_of` |
| `query` | `Query`, `Answer` | `Warehouse::query` waits for the end of a statement, `Answer::next_page` reads its rows |
| `load` | `Row`, `Loaded`, `Refused`, `Stopped` | `Warehouse::load` sends rows and names the bad ones |
| `value` | `Value`, `Type`, `Column` | What a cell and a parameter hold |
| `redshift` | `Redshift`, `Place`, `Statement`, `Answer` | The same for one database of Redshift: [see below](#amazon-redshift) |
| `snowflake` | `Snowflake`, `Statement`, `Answer` | The same for one account of Snowflake: [see below](#snowflake) |

## BigQuery

```rust
let scope = "https://www.googleapis.com/auth/bigquery";
let key = std::fs::read_to_string(path)?;
let tokens = Arc::new(Tokens::of_key_file_for(&key, scope, Some(roots.clone()))?);
let warehouse = Warehouse::new("my-project", tokens, Options { tls: Some(roots), ..Options::default() })?;

let row = Row { id: Some("order-17".into()), columns: vec![("id".into(), Value::Int(17)), ("city".into(), Value::Text(city.clone()))] };
for refused in warehouse.load("shop", "orders", &[row])?.refused {
    log(refused.row, refused.problems);
}

let query = Query::new("SELECT id FROM shop.orders WHERE city = @city").with("city", Value::Text(city)).at_most_bytes(1_000_000_000);
let mut answer = warehouse.query(&query)?;
while let Some(rows) = answer.next_page()? {
    // each row has a `Value` for each of `answer.columns()`
}
```

On Google Cloud, `Tokens::of_this_machine()` takes the token of the account that the server runs as. That account needs the right to this scope.

### Queries

| Rule | How |
|---|---|
| A value never becomes a part of the SQL | `Query::new` takes text of the program itself (`&'static str`), so SQL that is put together while the program runs does not compile. Values go beside it, each with a name and a type |
| A cut answer is an error | The pages have to have as many rows together as the answer says: otherwise `Incomplete`. A page that names itself as the next one is `Unreadable` |
| A cell has the type of its column | A cell that does not fit is `Unreadable`, never a guess |
| Cost has a limit if you set one | `at_most_bytes` lets the service refuse a statement that would read more |
| Memory has a limit | One page is in memory at a time. The service's answer with it has at most `Options::max_body` bytes; the values read from it take more. To notice a page that comes twice, the name of each page is kept as well, so that part grows with the number of pages. Ask for fewer rows with `page`, or raise the limit |

A parameter is a single value or a list. It is not null: write `IS NULL` in the SQL. The name of a table cannot be a parameter in this language.

`NUMERIC` and `BIGNUMERIC` stay text, since no number type here holds all of their digits. A timestamp is in microseconds since 1970, in UTC.

`StillRunning` means that the time of `wait` was over. The statement runs on in the warehouse, and is billed.

### Loads

Rows go in requests of at most 500 rows and 5 000 000 bytes: this crate's own choice, to change with `in_batches_of`. The service is asked to take the good rows of a request and to name the bad ones.

| What happened | What you get |
|---|---|
| The service did not take a row | It is in `refused`, with its place in what you gave, the column and the service's reason in one word |
| The service took none of the rows, since one of them does not fit the table | The good ones, of which it says `stopped`, are sent again without the bad one |
| A row cannot be sent: a name that no column can have, a column twice, more than a request holds | It is in `refused` as well, with one of `badColumnName`, `repeatedColumn`, `mixedList`, `outOfRange`, `tooDeep`, `tooLarge`, `badId` |
| A request failed | `Stopped`: the rows before `next` are settled, `in_doubt` rows from there may be in the table or not, now or later, and the rows after them are not in it |

The service's sentence about a bad row is left out, since it may hold the value.

Only two things are sent again: a request whose token was refused, which the service did not act on, and the good rows that it stopped because of a bad one, as the table says. After `Stopped`, the `in_doubt` rows from `next` on may be in the table already. The rows after them are not in it. A statement of Redshift or Snowflake can still be running and bring its rows after you looked, so see in the query history of the warehouse that it has ended, and then look which rows are there, before you load them again. For BigQuery nothing says whether a request whose answer was lost is over, so one look is no proof there. Or make sure that a second copy does no harm. A row with an `id` that arrives twice within about a minute is mostly kept once. The service does not promise it, so rows that must not be there twice need the look.

## Amazon Redshift

```rust
let shop = Redshift::new(Place::Workgroup("shop"), "dev", "eu-central-1", Keys::from_env()?, roots)?;

let row = Row { id: None, columns: vec![("id".into(), Value::Int(17)), ("city".into(), Value::Text(city.clone()))] };
let loaded = shop.load("public", "orders", &[row])?;

let statement = Statement::new("SELECT id FROM orders WHERE city = :city").with("city", Value::Text(city));
let mut answer = shop.query(&statement)?;
while let Some(rows) = answer.next_page()? {
    // each row has a `Value` for each of `answer.columns()`
}
```

`Place::Cluster` names a cluster instead. The user of the database comes from the keys, from `as_user` (clusters only) or from a secret of AWS Secrets Manager with `with_secret`. The keys stay the ones that were given: for temporary ones, make a new `Redshift` before they end.

| Rule | How |
|---|---|
| A value never becomes a part of the SQL | `Statement::new` takes text of the program itself, and values go beside it. In a load only the names of the table and its columns stand in the SQL, in quotes and after a check, with `NULL` and `''`, which this service does not take as parameters |
| A cut answer is an error | The pages have to have as many rows together as the service says: otherwise `Incomplete` |
| A number is exact or an error | The service sends whole numbers as JSON numbers, which are read here as `f64` and may lose their last digits from 2^53 on. Such a cell is `Inexact`: write `CAST(id AS VARCHAR)` for that column |
| A statement that fails is an error | `Failed` has the service's name for the statement, which keeps the reason for 24 hours. The reason itself is left out, since it may hold a value |

The service takes each parameter as text and makes of it what its place in the SQL asks for. Null, empty text, bytes, JSON and lists cannot go that way, and are refused here before anything is sent. For bytes, send their hexadecimal digits as text and write `TO_VARBYTE(:name, 'hex')`; for JSON, `JSON_PARSE(:name)`. Dates and times arrive as the text that the service writes.

A load sends one `INSERT` for each row, up to 40 in one transaction, which is the most that the service takes, and at most 200 000 bytes of them.

| What happened | What you get |
|---|---|
| One row fails | Its whole transaction is undone. The row is in `refused` with the reason `failed`, and the others are sent again without it |
| A row cannot be sent | It is in `refused`, with one of `badColumnName`, `repeatedColumn`, `noColumns`, `unknownType`, `emptyValue`, `outOfRange`, `tooLarge`, or `idNotKept` for a row with an `id`, which this service has no use for |
| Each of the several rows of a transaction fails | `Stopped` with `Failed` after that transaction: the table or a right may be missing. The rows are in `refused` |
| A request fails, or the time of `wait` is over | `Stopped`: the rows before `next` are settled, and `in_doubt` rows from there may be in the table or not |

The service does not say why in one word, so a row that failed for another reason than its values, such as a lock, is named as well. Each bad row costs one more transaction, and single `INSERT`s are slow in this warehouse. For many rows, put a file into S3 and send a `COPY` statement with `query`.

## Snowflake

```rust
let key = std::fs::read_to_string(path)?;
let shop = Snowflake::new("MYORG-SHOP", "APP", &key, roots)?.in_database("SHOP")?.with_warehouse("SMALL")?.as_role("APP")?;

let row = Row { id: None, columns: vec![("ID".into(), Value::Int(17)), ("CITY".into(), Value::Text(city.clone()))] };
let loaded = shop.load("PUBLIC", "ORDERS", &[row])?;

let statement = Statement::new("SELECT id FROM public.orders WHERE city = ?").with(Value::Text(city));
let mut answer = shop.query(&statement)?;
while let Some(rows) = answer.next_page()? {
    // each row has a `Value` for each of `answer.columns()`
}
```

The user signs in with an RSA key of 2048 to 4096 bits. Its public half is set once with `ALTER USER app SET RSA_PUBLIC_KEY = '..'`. The private key is a PEM text without a password, and stays in the program: each token is signed here, and is good for less than an hour. Without `in_database`, `with_warehouse` and `as_role`, the service takes what is set for the user. For an address of your own, such as that of a private link, use `at`.

**Names are as the service keeps them**, in these calls and in a load: `ORDERS` for a table that was made as `orders` without quotes.

| Rule | How |
|---|---|
| A value never becomes a part of the SQL | `Statement::new` takes text of the program itself, and each value goes beside it with its type, in the order of the `?`. In a load only the names of the table and its columns stand in the SQL, in quotes and after a check, with `NULL` |
| A cut answer is an error | The parts have to have as many rows together as the answer says, and each as many as was said for it: otherwise `Incomplete` |
| A value is exact or an error | A whole number beyond `i64`, or a timestamp with digits below a microsecond, is `Inexact`: write `TO_VARCHAR(id)` for that column. A time that does not say whether it is in seconds or nanoseconds is `Unreadable` |
| A statement that fails is an error | `Failed` has the service's name for the statement, to look for in its query history. The reason itself is left out, since it may hold a value |
| A time means the same for every user | Each statement runs in UTC, whatever the account is set to |

Null, JSON, lists and records cannot be parameters here, and are refused before anything is sent. For JSON, send its text and write `PARSE_JSON(?)`.

A load sends one `INSERT` for up to 100 rows and 1 000 000 bytes: this crate's own choice, to change with `in_batches_of`. Rows go together if they follow each other, name the same columns in the same order and have values of the same types. The service takes the type of a column from the first row, and could otherwise make the number 7 of the text `007`.

| What happened | What you get |
|---|---|
| A statement fails | It is sent again in halves, until each bad row is alone. That row is in `refused` with the service's code, such as `100038`, or `failed` without one |
| A row cannot be sent | It is in `refused`, with one of `badColumnName`, `repeatedColumn`, `noColumns`, `unknownType`, `outOfRange`, `tooLarge`, or `idNotKept` for a row with an `id`, which this service has no use for |
| None of the rows of a statement with several is taken (one row alone is only in `refused`), or the service says that the table, a column or a right is missing | `Stopped` with `Failed` after that statement. Its rows are in `refused` |
| A request fails, or the time of `wait` is over | `Stopped`: the rows before `next` are settled, and `in_doubt` rows from there may be in the table or not |

This counts on a failed `INSERT` leaving none of its rows behind. For many rows, put a file into a stage and send a `COPY INTO` statement with `query`.

## What it does not do

- **Files as a source** (load jobs of BigQuery), and its newer streaming interface with exactly one copy of each row.
- **Records as parameters**, and tables made or changed other than by a statement.
- **Stopping a statement** that still runs.

## Tests

`stack/test.sh warehouse`. A scripted server on this machine records what it was sent. Tests cover an answer of several pages, a load with one bad row, batches cut to the byte, pages that do not add up, cells of a wrong type, hostile names, a transaction without its bad row, a statement sent again in halves, loads that stop, refused tokens, a token's signature and claims, and a secret sent back in an error. Bugs are planted by `stack/controls.py warehouse`.
