// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! One suite for every adapter: the same calls give the same rows.

use super::{note, notes, Note};
use crate::statement::{Type, Value};
use crate::{create_table, delete, delete_all, insert_into, not, transaction, update, update_all};
use crate::{Backend, Condition, Count, Error, Find, QueryDsl};

fn ids(rows: Vec<Note>) -> Vec<i64> {
    rows.into_iter().map(|row| row.id).collect()
}

fn suite<B: Backend>(db: &mut B) {
    create_table(notes::table).execute(db).unwrap();
    create_table(notes::table).execute(db).unwrap();
    assert_eq!(notes::table.count(db), Ok(0));

    // Create. Texts that would be SQL, if they ever got into the statement.
    let tea = note(1, 7, "buy tea", false, None);
    let evil = note(2, 7, "'); DROP TABLE notes; -- \" $1 ?", true, Some("x' OR '1'='1"));
    let empty = note(3, i64::MIN, "", false, Some("wörk\n\\"));
    for row in [&tea, &evil, &empty] {
        assert_eq!(insert_into(notes::table).values(row).execute(db), Ok(1));
    }
    assert!(matches!(insert_into(notes::table).values(&tea).execute(db), Err(Error::Database(_))), "the key is there already");

    // Read
    assert_eq!(notes::table.find(1).first(db), Ok(Some(tea.clone())));
    assert_eq!(notes::table.find(2).first(db), Ok(Some(evil.clone())));
    assert_eq!(notes::table.find(3).first(db), Ok(Some(empty.clone())));
    assert_eq!(notes::table.find(99).first(db), Ok(None));
    let mine = notes::table.filter(notes::owner_id.eq(7).and(notes::body.ne(""))).order(notes::id.desc()).limit(20).load(db);
    assert_eq!(mine, Ok(vec![evil.clone(), tea.clone()]));
    assert_eq!(notes::table.filter(notes::folder.eq("x' OR '1'='1")).count(db), Ok(1));
    assert_eq!(notes::table.filter(notes::pinned.eq(true)).load(db), Ok(vec![evil.clone()]));
    let by = |condition: crate::query::Filter<notes::table>, db: &mut B| ids(notes::table.filter(condition).order(notes::id.asc()).load(db).unwrap());
    assert_eq!(by(notes::id.lt(2), db), [1]);
    assert_eq!(by(notes::id.le(2), db), [1, 2]);
    assert_eq!(by(notes::id.gt(2), db), [3]);
    assert_eq!(by(notes::id.ge(2), db), [2, 3]);
    assert_eq!(by(notes::id.ne(2), db), [1, 3]);
    assert_eq!(by(notes::id.eq(1).or(notes::id.eq(3)), db), [1, 3]);
    assert_eq!(by(not(notes::id.eq(1).or(notes::id.eq(3))), db), [2]);
    // NULL is unknown: neither the condition nor its opposite picks it.
    assert_eq!(by(notes::folder.is_null(), db), [1]);
    assert_eq!(by(notes::folder.is_not_null(), db), [2, 3]);
    assert_eq!(by(notes::folder.ne("a"), db), [2, 3]);
    assert_eq!(by(not(notes::folder.eq("a")), db), [2, 3]);
    // A second filter narrows the first, before an order and after it.
    assert_eq!(ids(notes::table.filter(notes::owner_id.eq(7)).filter(notes::id.gt(1)).load(db).unwrap()), [2]);
    assert_eq!(ids(notes::table.order(notes::id.desc()).filter(notes::owner_id.eq(7)).filter(notes::id.gt(1)).load(db).unwrap()), [2]);
    // NULL comes first in ascending order and last in descending order, whatever the database does by itself.
    assert_eq!(ids(notes::table.order(notes::folder.asc()).load(db).unwrap())[0], 1);
    assert_eq!(ids(notes::table.order(notes::folder.desc()).load(db).unwrap())[2], 1);
    assert_eq!(ids(notes::table.order(notes::pinned.desc()).order(notes::id.desc()).load(db).unwrap()), [2, 3, 1]);
    assert_eq!(ids(notes::table.order(notes::id.asc()).limit(1).offset(1).load(db).unwrap()), [2]);
    assert_eq!(ids(notes::table.order(notes::id.asc()).offset(1).load(db).unwrap()), [2, 3]);
    assert_eq!(ids(notes::table.order(notes::id.asc()).limit(0).load(db).unwrap()), []);

    // Update
    let changed = update(notes::table.find(1)).set((notes::body.eq("buy coffee"), notes::folder.eq("home"))).execute(db);
    assert_eq!(changed, Ok(1));
    assert_eq!(notes::table.find(1).first(db), Ok(Some(note(1, 7, "buy coffee", false, Some("home")))));
    assert_eq!(update(notes::table.find(1)).set(notes::folder.set_null()).execute(db), Ok(1));
    assert_eq!(notes::table.find(1).first(db).unwrap().unwrap().folder, None);
    assert_eq!(update(notes::table.find(99)).set(notes::body.eq("x")).execute(db), Ok(0));
    assert_eq!(notes::table.find(2).first(db), Ok(Some(evil)), "an update of another row changed this one");

    // A transaction keeps nothing when its body fails, and the next one works.
    let failed = transaction(db, |db| {
        assert_eq!(delete_all(notes::table).execute(db), Ok(3));
        assert_eq!(notes::table.count(db), Ok(0));
        Err::<(), _>(Error::Refused)
    });
    assert_eq!(failed, Err(Error::Refused));
    assert_eq!(notes::table.count(db), Ok(3));
    let inner = transaction(db, |db| {
        update_all(notes::table).set(notes::pinned.eq(true)).execute(db)?;
        assert!(transaction(db, |_| Ok(())).is_err(), "a transaction started inside another");
        Ok(())
    });
    assert_eq!(inner, Ok(()));
    assert_eq!(notes::table.filter(notes::pinned.eq(true)).count(db), Ok(3), "the outer transaction was lost");
    // A statement fails inside, and the body hides it: a database that gave up then must not claim that all was kept.
    let hidden = transaction(db, |db| {
        update(notes::table.find(1)).set(notes::body.eq("half")).execute(db)?;
        let _ = insert_into(notes::table).values(&empty).execute(db);
        Ok(())
    });
    let kept = notes::table.find(1).first(db).unwrap().unwrap().body == "half";
    assert_eq!(hidden.is_ok(), kept, "{hidden:?}");

    // Delete
    assert_eq!(delete(notes::table.filter(notes::owner_id.eq(7))).execute(db), Ok(2));
    assert_eq!(ids(notes::table.load(db).unwrap()), [3]);
    assert_eq!(delete_all(notes::table).execute(db), Ok(1));
    assert_eq!(notes::table.count(db), Ok(0));
}

/// The table with one row, for the tests of how a transaction ends.
fn one_note<B: Backend>(db: &mut B) {
    create_table(notes::table).execute(db).unwrap();
    delete_all(notes::table).execute(db).unwrap();
    insert_into(notes::table).values(&note(1, 7, "tea", false, None)).execute(db).unwrap();
}

/// No transaction is open, only the row of `one_note` is there, and the next transaction is kept.
fn is_as_before<B: Backend + Idle>(db: &mut B) {
    assert!(db.is_idle(), "a transaction is still open");
    assert_eq!(ids(notes::table.load(db).unwrap()), [1]);
    assert_eq!(transaction(db, |db| insert_into(notes::table).values(&note(2, 7, "x", false, None)).execute(db)), Ok(1));
    assert_eq!(notes::table.count(db), Ok(2));
    assert_eq!(delete(notes::table.find(2)).execute(db), Ok(1));
}

/// Whether the connection is outside any transaction, as the database itself says.
trait Idle {
    fn is_idle(&self) -> bool;
}

impl Idle for db::store::Database {
    fn is_idle(&self) -> bool {
        !self.in_transaction()
    }
}

impl Idle for postgres::Connection {
    fn is_idle(&self) -> bool {
        self.tx_status() == postgres::TxStatus::Idle
    }
}

fn unfinished<B: Backend + Idle>(db: &mut B) {
    one_note(db);
    let spoil = |db: &mut B| {
        assert_eq!(delete_all(notes::table).execute(db), Ok(1));
        assert_eq!(insert_into(notes::table).values(&note(5, 7, "lost", false, None)).execute(db), Ok(1));
    };

    // The body gives an error of its own, and one that the database gave.
    let own = transaction(db, |db| {
        spoil(db);
        Err::<(), _>(Error::Refused)
    });
    assert_eq!(own, Err(Error::Refused));
    is_as_before(db);
    let given = transaction(db, |db| {
        spoil(db);
        insert_into(notes::table).values(&note(5, 7, "twice", false, None)).execute(db)
    });
    assert!(matches!(given, Err(Error::Database(_))), "{given:?}");
    is_as_before(db);

    // One inside another is refused before its body runs. An error that is passed on undoes the outer one too.
    let mut ran = false;
    let both = transaction(db, |db| {
        spoil(db);
        transaction(db, |_| {
            ran = true;
            Ok(())
        })
    });
    assert!(matches!(both, Err(Error::Database(_))), "{both:?}");
    is_as_before(db);
    // An error that is caught leaves the outer one open and whole.
    let outer = transaction(db, |db| {
        insert_into(notes::table).values(&note(3, 7, "before", false, None)).execute(db)?;
        assert!(transaction(db, |_| {
            ran = true;
            Ok(())
        })
        .is_err());
        insert_into(notes::table).values(&note(4, 7, "after", false, None)).execute(db)
    });
    assert_eq!(outer, Ok(1));
    assert_eq!(ids(notes::table.order(notes::id.asc()).load(db).unwrap()), [1, 3, 4]);
    delete(notes::table.filter(notes::id.gt(1))).execute(db).unwrap();
    // The body undoes the transaction itself: that is no success.
    let undone = transaction(db, |db| {
        spoil(db);
        db.rollback()
    });
    assert!(matches!(undone, Err(Error::Database(_))), "{undone:?}");
    is_as_before(db);
    assert!(!ran, "the body of an inner transaction ran");
}

#[test]
fn a_panic_in_a_transaction_of_the_embedded_database_rolls_it_back() {
    let path = std::env::temp_dir().join(format!("orm-panics-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut db = db::store::Database::open(&path).unwrap();
    one_note(&mut db);
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        transaction(&mut db, |db| -> Result<(), Error> {
            delete_all(notes::table).execute(db)?;
            panic!("stop")
        })
    }));
    assert!(caught.is_err());
    is_as_before(&mut db);
    drop(db);
    is_as_before(&mut db::store::Database::open(&path).unwrap());
    std::fs::remove_file(&path).unwrap();
}

/// The table in the file is not always the one that the struct declares.
#[test]
fn a_row_of_db_that_does_not_fit_is_an_error() {
    let path = std::env::temp_dir().join(format!("orm-fit-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut db = db::store::Database::open(&path).unwrap();
    one_note(&mut db);
    assert!(matches!(db.run("SELECT id, owner_id FROM notes", &[], &[Type::Int]), Err(Error::Row(_))), "a column too many");
    assert_eq!(db.run("SELECT id FROM notes", &[], &[Type::Int]).unwrap().rows, [[Value::Int(1)]]);
    db.execute("UPDATE notes SET pinned = 2", &[]).unwrap();
    assert!(matches!(notes::table.load(&mut db), Err(Error::Row(_))), "2 was read as a bool");
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn an_unfinished_transaction_in_the_embedded_database_is_rolled_back() {
    let path = std::env::temp_dir().join(format!("orm-unfinished-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut db = db::store::Database::open(&path).unwrap();
    unfinished(&mut db);
    // A commit that can't be written: a folder is where the new file has to go.
    one_note(&mut db);
    let partial = path.with_extension("db.partial");
    std::fs::create_dir(&partial).unwrap();
    let failed = transaction(&mut db, |db| delete_all(notes::table).execute(db));
    assert!(matches!(failed, Err(Error::Database(_))), "{failed:?}");
    std::fs::remove_dir(&partial).unwrap();
    is_as_before(&mut db);
    drop(db);
    is_as_before(&mut db::store::Database::open(&path).unwrap());
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn the_embedded_database_has_its_dialect() {
    let path = std::env::temp_dir().join(format!("orm-dialect-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    assert_eq!(db::store::Database::open(&path).unwrap().dialect(), super::EMBEDDED);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn the_embedded_database_passes_the_suite() {
    let path = std::env::temp_dir().join(format!("orm-suite-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut db = db::store::Database::open(&path).unwrap();
    suite(&mut db);
    drop(db);
    std::fs::remove_file(&path).unwrap();
}

/// A connection to the scratch database that `ORM_POSTGRES` names as `host:port:user:password:database`, if it is set.
/// Each test drops its own schema, so that two can run at once.
fn server(schema: &str) -> Option<postgres::Connection> {
    use postgres::{Config, Connection, Options};
    let spec = std::env::var("ORM_POSTGRES").ok()?;
    let parts: Vec<&str> = spec.split(':').collect();
    let [host, port, user, password, database] = parts[..] else { panic!("ORM_POSTGRES is host:port:user:password:database") };
    let config = Config::new(host, port.parse().unwrap(), user).password(password).database(database);
    let mut db = Connection::connect(&config, &Options::default()).unwrap();
    db.execute(&format!("CREATE SCHEMA IF NOT EXISTS {schema}"), &[]).unwrap();
    db.execute(&format!("SET search_path TO {schema}"), &[]).unwrap();
    Some(db)
}

#[test]
fn a_postgres_server_passes_the_suite() {
    let Some(mut db) = server("orm_suite") else { return };
    db.execute("DROP TABLE IF EXISTS notes", &[]).unwrap();
    suite(&mut db);
    db.execute("DROP SCHEMA orm_suite CASCADE", &[]).unwrap();
}

#[test]
fn an_unfinished_transaction_on_a_postgres_server_is_rolled_back() {
    let Some(mut db) = server("orm_unfinished") else { return };
    unfinished(&mut db);
    // The connection is lost in the middle: it refuses every later statement, and the server keeps nothing.
    one_note(&mut db);
    let mut other = server("orm_unfinished").unwrap();
    let pid = i64::from(db.backend_pid().unwrap());
    let lost = transaction(&mut db, |db| {
        delete_all(notes::table).execute(db)?;
        other.query("SELECT pg_terminate_backend($1::int)", &[&pid]).unwrap();
        notes::table.count(db)
    });
    assert!(matches!(lost, Err(Error::Database(_))), "{lost:?}");
    assert!(!db.is_usable());
    assert!(notes::table.count(&mut db).is_err());
    assert!(transaction(&mut db, |_| Ok(())).is_err());
    is_as_before(&mut other);
    other.execute("DROP SCHEMA orm_unfinished CASCADE", &[]).unwrap();
}

/// A panic ends a program built with Rattle at once, with nothing rolled back by it. This is such an end.
#[test]
fn a_program_that_dies_in_a_transaction_keeps_nothing() {
    const FILE: &str = "ORM_TEST_DIES_WITH";
    if let Some(path) = std::env::var_os(FILE) {
        let mut db = db::store::Database::open(path.as_ref()).unwrap();
        let _ = transaction(&mut db, |db| {
            delete_all(notes::table).execute(db)?;
            let Some(mut server) = server("orm_dies") else { std::process::abort() };
            transaction(&mut server, |server| -> Result<(), Error> {
                delete_all(notes::table).execute(server)?;
                std::process::abort()
            })
        });
        return;
    }
    let path = std::env::temp_dir().join(format!("orm-dies-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    one_note(&mut db::store::Database::open(&path).unwrap());
    let mut server = server("orm_dies");
    if let Some(server) = &mut server {
        one_note(server);
    }
    let ended = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "tests::suite::a_program_that_dies_in_a_transaction_keeps_nothing"])
        .env(FILE, &path)
        .output()
        .unwrap();
    assert_eq!(ended.status.code(), None, "it ended by itself: {}", String::from_utf8_lossy(&ended.stdout));
    is_as_before(&mut db::store::Database::open(&path).unwrap());
    std::fs::remove_file(&path).unwrap();
    if let Some(server) = &mut server {
        is_as_before(server);
        server.execute("DROP SCHEMA orm_dies CASCADE", &[]).unwrap();
    }
}
