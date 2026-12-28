// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! What a query comes to on a database that only writes down what it is asked, and the small rules around it.

mod compile;
mod parser;
mod server;
mod suite;

use crate::statement::{self, RESERVED, can_ask, Cell, Dialect, Names, Places, Statement, Type, Value};
use crate::table;
use crate::{transaction, Answer, Backend, Condition, Count, Error, Find, QueryDsl};

crate::table! {
    #[derive(Clone, Debug, PartialEq)]
    pub struct Note in notes {
        key id: i64,
        owner_id: i64,
        body: String,
        pinned: bool,
        folder: Option<String>,
    }
}

fn note(id: i64, owner_id: i64, body: &str, pinned: bool, folder: Option<&str>) -> Note {
    Note { id, owner_id, body: body.into(), pinned, folder: folder.map(Into::into) }
}

pub(crate) const EMBEDDED: Dialect = Dialect {
    names: Names::Plain,
    places: Places::Question,
    orders_nulls: false,
    needs_where: false,
    bool_type: "INTEGER",
    int_type: "INTEGER",
    text_type: "TEXT",
};

pub(crate) const SERVER: Dialect = Dialect {
    names: Names::Quotes,
    places: Places::Dollar,
    orders_nulls: true,
    needs_where: false,
    bool_type: "BOOLEAN",
    int_type: "BIGINT",
    text_type: "TEXT",
};

/// Spanner's own dialect. That of BigQuery differs in the type of a text, `STRING`.
pub(crate) const CLOUD: Dialect = Dialect {
    names: Names::Backticks,
    places: Places::At,
    orders_nulls: false,
    needs_where: true,
    bool_type: "BOOL",
    int_type: "INT64",
    text_type: "STRING(MAX)",
};

/// An adapter as an app's own crate could write one: it keeps what it is asked, and answers with `rows`.
struct Recorder {
    dialect: Dialect,
    asked: Vec<(String, Vec<Value>)>,
    rows: Vec<Vec<Value>>,
}

impl Recorder {
    fn new(dialect: Dialect) -> Recorder {
        Recorder { dialect, asked: Vec::new(), rows: Vec::new() }
    }

    fn last(&self) -> (&str, &[Value]) {
        let (sql, values) = self.asked.last().unwrap();
        (sql, values)
    }
}

impl Backend for Recorder {
    fn dialect(&self) -> Dialect {
        self.dialect
    }

    fn run(&mut self, sql: &str, values: &[&Value], _columns: &[Type]) -> Result<Answer, Error> {
        self.asked.push((sql.into(), values.iter().map(|value| (*value).clone()).collect()));
        Ok(Answer { rows: self.rows.clone(), changed: 0 })
    }
}

/// For `assert_eq!`: an error of a database can't be compared, but what it says can.
impl PartialEq for Error {
    fn eq(&self, other: &Error) -> bool {
        format!("{self:?}") == format!("{other:?}")
    }
}

fn text(s: &str) -> Value {
    Value::Text(s.into())
}

#[test]
fn each_database_gets_its_own_sql_with_the_values_beside_it() {
    let (db, server) = (&mut Recorder::new(EMBEDDED), &mut Recorder::new(SERVER));
    let read = || notes::table.filter(notes::owner_id.eq(7).and(notes::body.ne(""))).order(notes::id.desc()).limit(20);
    read().load(db).unwrap();
    read().load(server).unwrap();
    let values: &[Value] = &[Value::Int(7), text(""), Value::Int(20)];
    assert_eq!(
        db.last(),
        ("SELECT id, owner_id, body, pinned, folder FROM notes WHERE (owner_id = ? AND body <> ?) ORDER BY id DESC LIMIT ?", values)
    );
    assert_eq!(
        server.last(),
        (
            "SELECT \"id\", \"owner_id\", \"body\", \"pinned\", \"folder\" FROM \"notes\" WHERE (\"owner_id\" = $1 AND \"body\" <> $2) ORDER BY \"id\" DESC NULLS LAST LIMIT $3",
            values
        )
    );
    crate::create_table(notes::table).execute(db).unwrap();
    crate::create_table(notes::table).execute(server).unwrap();
    assert_eq!(
        db.last().0,
        "CREATE TABLE IF NOT EXISTS notes (id INTEGER PRIMARY KEY, owner_id INTEGER NOT NULL, body TEXT NOT NULL, pinned INTEGER NOT NULL, folder TEXT)"
    );
    assert_eq!(
        server.last().0,
        "CREATE TABLE IF NOT EXISTS \"notes\" (\"id\" BIGINT PRIMARY KEY, \"owner_id\" BIGINT NOT NULL, \"body\" TEXT NOT NULL, \"pinned\" BOOLEAN NOT NULL, \"folder\" TEXT)"
    );
    crate::insert_into(notes::table).values(&note(1, 7, "tea", false, None)).execute(server).unwrap();
    assert_eq!(
        server.last(),
        (
            "INSERT INTO \"notes\" (\"id\", \"owner_id\", \"body\", \"pinned\", \"folder\") VALUES ($1, $2, $3, $4, $5)",
            &[Value::Int(1), Value::Int(7), text("tea"), Value::Bool(false), Value::Null(Type::Text)][..]
        )
    );
    crate::update(notes::table.find(1)).set((notes::body.eq("coffee"), notes::folder.set_null())).execute(db).unwrap();
    assert_eq!(db.last(), ("UPDATE notes SET body = ?, folder = ? WHERE id = ?", &[text("coffee"), Value::Null(Type::Text), Value::Int(1)][..]));
}

#[test]
fn a_dialect_chooses_its_quotes_its_places_and_its_types() {
    let db = &mut Recorder::new(CLOUD);
    crate::create_table(notes::table).execute(db).unwrap();
    assert_eq!(
        db.last().0,
        "CREATE TABLE IF NOT EXISTS `notes` (`id` INT64 PRIMARY KEY, `owner_id` INT64 NOT NULL, `body` STRING(MAX) NOT NULL, `pinned` BOOL NOT NULL, `folder` STRING(MAX))"
    );
    crate::update(notes::table.find(1)).set(notes::body.eq("x")).execute(db).unwrap();
    assert_eq!(db.last().0, "UPDATE `notes` SET `body` = @p1 WHERE `id` = @p2");
    // Spanner and BigQuery refuse to change a whole table without a `WHERE`. A query needs none.
    crate::update_all(notes::table).set(notes::body.eq("x")).execute(db).unwrap();
    assert_eq!(db.last().0, "UPDATE `notes` SET `body` = @p1 WHERE TRUE");
    crate::delete_all(notes::table).execute(db).unwrap();
    assert_eq!(db.last().0, "DELETE FROM `notes` WHERE TRUE");
    notes::table.count(db).unwrap_err();
    assert_eq!(db.last().0, "SELECT COUNT(*) FROM `notes`");
    let db = &mut Recorder::new(Dialect { places: Places::Colon, ..Dialect::STANDARD });
    crate::delete(notes::table.find(1)).execute(db).unwrap();
    assert_eq!(db.last().0, "DELETE FROM \"notes\" WHERE \"id\" = :1");
}

/// The name of a type comes from the adapter, and is read as nothing else.
#[test]
fn a_type_that_is_more_than_a_type_is_refused() {
    for word in ["TEXT", "INT64", "STRING(MAX)", "VARCHAR(255)"] {
        assert!(statement::is_type(word), "{word}");
    }
    for word in ["", "text", "8BIT", "TEXT NOT NULL", "TEXT)", "TEXT(9", "TEXT(9))", "TEXT(9) KEY", "TEXT(')", "(9)", "NULL", "KEY", "COUNT(9)"] {
        assert!(!statement::is_type(word), "{word}");
        let db = &mut Recorder::new(Dialect { text_type: word, ..Dialect::STANDARD });
        assert_eq!(crate::create_table(notes::table).execute(db), Err(Error::Refused), "{word}");
        assert!(db.asked.is_empty());
    }
}

/// PostgreSQL refuses such a statement and `db` keeps the last value, so neither is asked.
#[test]
fn a_column_that_is_set_twice_is_refused_and_nothing_is_sent() {
    for dialect in [EMBEDDED, SERVER, CLOUD] {
        let db = &mut Recorder::new(dialect);
        let twice = crate::update(notes::table.find(1)).set((notes::body.eq("a"), notes::pinned.eq(true), notes::body.eq("b")));
        assert_eq!(twice.execute(db), Err(Error::Refused));
        assert_eq!(crate::update_all(notes::table).set((notes::folder.set_null(), notes::folder.eq("x"))).execute(db), Err(Error::Refused));
        let cell = |n| Cell { column: "id", value: Value::Int(n) };
        assert!(!can_ask(dialect, &Statement::Insert { table: "notes", cells: vec![cell(1), cell(2)] }));
        assert!(db.asked.is_empty());
        assert_eq!(crate::update(notes::table.find(1)).set((notes::body.eq("a"), notes::folder.eq("a"))).execute(db), Ok(0));
    }
}

/// BigQuery keeps no key by itself, and wants to hear that the app knows it. No other database has these words.
struct Warehouse(Recorder);

impl Backend for Warehouse {
    fn dialect(&self) -> Dialect {
        self.0.dialect()
    }

    fn ask(&mut self, statement: &Statement, columns: &[Type]) -> Result<Answer, Error> {
        let Statement::CreateTable { table, columns: fields } = statement else { return crate::write_and_run(self, statement, columns) };
        if !can_ask(self.dialect(), statement) {
            return Err(Error::Refused);
        }
        let fields: Vec<String> = fields.iter().map(|field| format!("`{}` STRING{}", field.name, if field.key { " PRIMARY KEY NOT ENFORCED" } else { "" })).collect();
        self.run(&format!("CREATE TABLE `{table}` ({})", fields.join(", ")), &[], columns)
    }

    fn run(&mut self, sql: &str, values: &[&Value], columns: &[Type]) -> Result<Answer, Error> {
        self.0.run(sql, values, columns)
    }
}

#[test]
fn an_adapter_can_answer_a_statement_in_its_own_way() {
    crate::table! { struct Tag in tags { key name: String, color: Option<String> } }
    let db = &mut Warehouse(Recorder::new(CLOUD));
    crate::create_table(tags::table).execute(db).unwrap();
    crate::insert_into(tags::table).values(&Tag { name: "tea".into(), color: None }).execute(db).unwrap();
    let asked: Vec<&str> = db.0.asked.iter().map(|(sql, _)| sql.as_str()).collect();
    assert_eq!(
        asked,
        ["CREATE TABLE `tags` (`name` STRING PRIMARY KEY NOT ENFORCED, `color` STRING)", "INSERT INTO `tags` (`name`, `color`) VALUES (@p1, @p2)"]
    );
    assert_eq!(db.0.last().1[1], Value::Null(Type::Text), "a NULL says its type");
}

#[test]
fn first_never_asks_for_more_rows_than_the_limit_that_was_given() {
    let db = &mut Recorder::new(EMBEDDED);
    for (query, limit) in [(notes::table.query(), 1), (notes::table.limit(5), 1), (notes::table.limit(0), 0)] {
        assert_eq!(query.first(db).unwrap(), None);
        assert_eq!(db.last().1, [Value::Int(limit)]);
    }
}

#[test]
fn a_row_that_does_not_fit_the_struct_is_an_error_and_not_a_guess() {
    let db = &mut Recorder::new(EMBEDDED);
    let good = vec![Value::Int(1), Value::Int(7), text("tea"), Value::Bool(true), Value::Null(Type::Text)];
    db.rows = vec![good.clone()];
    assert_eq!(notes::table.load(db).unwrap(), [note(1, 7, "tea", true, None)]);
    let mut bad = vec![good[..4].to_vec(), good.iter().cloned().chain([Value::Null(Type::Text)]).collect()];
    for (at, value) in [(0, Value::Null(Type::Int)), (1, text("7")), (1, Value::Bool(true)), (2, Value::Int(3)), (3, Value::Int(1)), (4, Value::Bool(false)), (4, Value::Null(Type::Int))] {
        let mut row = good.clone();
        row[at] = value;
        bad.push(row);
    }
    for row in bad {
        db.rows = vec![row.clone()];
        assert!(matches!(notes::table.load(db), Err(Error::Row(_))), "{row:?}");
    }
    db.rows = vec![];
    assert!(matches!(notes::table.count(db), Err(Error::Row(_))));
    db.rows = vec![vec![Value::Int(-1)]];
    assert!(matches!(notes::table.count(db), Err(Error::Row(_))));
}

/// `levels` conditions, each inside the next.
fn nested(levels: usize) -> crate::query::Filter<notes::table> {
    let mut filter = crate::not(notes::id.eq(0));
    for _ in 2..levels {
        filter = filter.and(notes::id.ge(1));
    }
    filter
}

#[test]
fn a_filter_that_nests_too_deep_is_refused_and_nothing_is_sent() {
    let db = &mut Recorder::new(EMBEDDED);
    assert_eq!(notes::table.filter(nested(statement::MOST_LEVELS)).count(db), Err(Error::Row("no count came back".into())));
    assert_eq!(db.asked.len(), 1);
    assert_eq!(notes::table.filter(nested(statement::MOST_LEVELS + 1)).count(db), Err(Error::Refused));
    assert_eq!(db.asked.len(), 1);
}

#[test]
fn a_transaction_keeps_all_or_nothing_and_ends_even_after_a_panic() {
    let words = |db: &Recorder| db.asked.iter().map(|(sql, _)| sql.clone()).collect::<Vec<_>>();
    let db = &mut Recorder::new(EMBEDDED);
    assert_eq!(transaction(db, |_| Ok(3)), Ok(3));
    assert_eq!(words(db), ["BEGIN", "COMMIT"]);
    let db = &mut Recorder::new(EMBEDDED);
    assert_eq!(transaction(db, |_| Err::<(), _>(Error::Refused)), Err(Error::Refused));
    assert_eq!(words(db), ["BEGIN", "ROLLBACK"]);
}

#[test]
fn a_panic_in_a_transaction_rolls_it_back() {
    let mut db = Recorder::new(EMBEDDED);
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| transaction(&mut db, |_| -> Result<(), Error> { panic!("stop") })));
    assert!(caught.is_err());
    assert_eq!(db.asked.last().unwrap().0, "ROLLBACK");
}

/// Columns named like what `table!` itself binds, in a function, and seen from nowhere else.
#[test]
fn a_table_inside_a_function_with_names_the_macro_uses_works() {
    crate::table! {
        /// A comment on the struct,
        #[derive(Debug, PartialEq)]
        struct Leaf in leaves {
            /// on the key,
            key row: i64,
            /// and on a column.
            head: String,
            tail: Option<bool>,
            fields: i64,
        }
    }
    let leaf = Leaf { row: 1, head: "a".into(), tail: None, fields: 2 };
    let db = &mut Recorder::new(EMBEDDED);
    crate::insert_into(leaves::table).values(&leaf).execute(db).unwrap();
    assert_eq!(db.last(), ("INSERT INTO leaves (row, head, tail, fields) VALUES (?, ?, ?, ?)", &[Value::Int(1), text("a"), Value::Null(Type::Bool), Value::Int(2)][..]));
    db.rows = vec![db.last().1.to_vec()];
    assert_eq!(leaves::table.find(1).first(db), Ok(Some(leaf)));
}

/// `table!` asks `table::is_name` while the program compiles, and `write` asks the proved `statement::is_name`.
#[test]
fn both_checks_of_a_name_agree() {
    let long = "a".repeat(63);
    let longer = "a".repeat(64);
    let mut names = vec!["", "a", "_", "_1", "1a", "Note", "no te", "no-te", "nöte", "a\"b", "a;b", "count", "counts", "sum", "selects", &long, &longer];
    names.extend(RESERVED);
    for name in names {
        assert_eq!(table::is_name(name), statement::is_name(name), "{name:?}");
        assert_eq!(table::is_name(name) && RESERVED.contains(&name), false, "{name:?}");
    }
    assert!(table::is_name("_1") && table::is_name("count") && table::is_name(&long));
    assert!(!table::is_name("Note") && !table::is_name("a\"b") && !table::is_name(&longer));
}

#[test]
fn a_statement_without_columns_or_with_a_bad_name_is_refused() {
    let count = |table: &'static str| Statement::Count { table, filter: None };
    assert!(can_ask(EMBEDDED, &count("notes")));
    assert!(!can_ask(EMBEDDED, &count("notes; DROP TABLE notes")));
    assert!(!can_ask(EMBEDDED, &count("select")));
    assert!(!can_ask(EMBEDDED, &Statement::Insert { table: "notes", cells: vec![] }));
    assert!(!can_ask(EMBEDDED, &Statement::CreateTable { table: "notes", columns: vec![] }));
    assert_eq!(statement::write(EMBEDDED, &count("select")), None);
    let window = |limit, offset| Statement::Select { table: "notes", columns: vec!["id"], filter: None, order: vec![], limit, offset };
    assert!(can_ask(EMBEDDED, &window(Some(Value::Int(1)), Some(Value::Int(1)))));
    assert!(!can_ask(EMBEDDED, &window(None, Some(Value::Int(1)))), "`db` reads no OFFSET without a LIMIT");
}
