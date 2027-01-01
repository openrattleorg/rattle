// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! The adapter for PostgreSQL on a server that is played: it gives the answers that it was told to give, and writes down
//! what it was asked. CI has no real server, and a real one gives none of the wrong rows below.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::JoinHandle;

use postgres::{Config, Connection, Options};

use super::{note, notes};
use crate::statement::{Type, Value};
use crate::{insert_into, transaction, Backend, Error, QueryDsl};

/// What the server says to one statement: the rows, the tag, and whether a transaction is open after it (`T`), has failed
/// (`E`) or is not there (`I`).
struct Answer {
    /// The types of the columns, as the server numbers them.
    types: &'static [u32],
    rows: Vec<Vec<Option<&'static str>>>,
    tag: &'static str,
    status: u8,
    /// The code of an error, which the server gives in place of all the rest.
    error: Option<&'static str>,
}

const BOOL: u32 = 16;
const BIGINT: u32 = 20;
const INTEGER: u32 = 23;
const TEXT: u32 = 25;
const NUMERIC: u32 = 1700;
const UUID: u32 = 2950;

fn says(tag: &'static str, status: u8) -> Answer {
    Answer { types: &[], rows: vec![], tag, status, error: None }
}

fn row(types: &'static [u32], row: Vec<Option<&'static str>>) -> Answer {
    assert_eq!(types.len(), row.len());
    Answer { types, rows: vec![row], ..says("SELECT 1", b'I') }
}

/// A statement, and its values as they were sent.
type Asked = (String, Vec<Option<String>>);

fn frame(out: &mut Vec<u8>, ty: u8, body: &[u8]) {
    out.push(ty);
    out.extend((body.len() as u32 + 4).to_be_bytes());
    out.extend(body);
}

fn bytes_of(answer: &Answer) -> Vec<u8> {
    let mut out = Vec::new();
    if let Some(code) = answer.error {
        frame(&mut out, b'E', format!("SERROR\0VERROR\0C{code}\0Mno\0\0").as_bytes());
        frame(&mut out, b'Z', &[answer.status]);
        return out;
    }
    frame(&mut out, b'1', &[]);
    frame(&mut out, b'2', &[]);
    if !answer.rows.is_empty() {
        let mut columns = (answer.types.len() as u16).to_be_bytes().to_vec();
        for ty in answer.types {
            // A name, a table and a column, the type, and then a size, a modifier and a format. The adapter reads the type.
            columns.extend(b"c\0");
            columns.extend([0; 6]);
            columns.extend(ty.to_be_bytes());
            columns.extend([0; 8]);
        }
        frame(&mut out, b'T', &columns);
        for row in &answer.rows {
            let mut cells = (row.len() as u16).to_be_bytes().to_vec();
            for cell in row {
                cells.extend(cell.map_or(-1, |text| text.len() as i32).to_be_bytes());
                cells.extend(cell.unwrap_or("").as_bytes());
            }
            frame(&mut out, b'D', &cells);
        }
    } else {
        frame(&mut out, b'n', &[]);
    }
    frame(&mut out, b'C', format!("{}\0", answer.tag).as_bytes());
    frame(&mut out, b'Z', &[answer.status]);
    out
}

fn read(stream: &mut TcpStream, length: usize) -> Option<Vec<u8>> {
    let mut bytes = vec![0; length];
    stream.read_exact(&mut bytes).ok().map(|()| bytes)
}

fn number(bytes: &[u8]) -> i32 {
    i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

/// The type and the body of the next message, or `None` when the client is gone.
fn message(stream: &mut TcpStream) -> Option<(u8, Vec<u8>)> {
    let head = read(stream, 5)?;
    Some((head[0], read(stream, number(&head[1..]) as usize - 4)?))
}

/// The SQL of a `Parse`: it follows the empty name of the statement.
fn sql_of(parse: &[u8]) -> String {
    let sql = &parse[1..];
    let end = sql.iter().position(|b| *b == 0).unwrap();
    String::from_utf8(sql[..end].to_vec()).unwrap()
}

/// The values of a `Bind`: they follow two empty names, no formats, and their number.
fn values_of(bind: &[u8]) -> Vec<Option<String>> {
    let count = u16::from_be_bytes([bind[4], bind[5]]);
    let mut rest = &bind[6..];
    (0..count)
        .map(|_| {
            let length = number(rest);
            rest = &rest[4..];
            if length < 0 {
                return None;
            }
            let (text, later) = rest.split_at(length as usize);
            rest = later;
            Some(String::from_utf8(text.to_vec()).unwrap())
        })
        .collect()
}

/// A connection to a server that gives these answers, one for each statement, and then nothing more. The thread gives what
/// it was asked once the connection is closed.
fn play(answers: Vec<Answer>) -> (Connection, JoinHandle<Vec<Asked>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let length = number(&read(&mut stream, 4).unwrap());
        read(&mut stream, length as usize - 4).unwrap();
        let mut hello = Vec::new();
        frame(&mut hello, b'R', &[0; 4]);
        frame(&mut hello, b'Z', b"I");
        stream.write_all(&hello).unwrap();
        let mut answers = answers.into_iter();
        let mut asked: Vec<Asked> = Vec::new();
        while let Some((ty, body)) = message(&mut stream) {
            match ty {
                b'P' => asked.push((sql_of(&body), vec![])),
                b'B' => asked.last_mut().unwrap().1 = values_of(&body),
                b'S' => {
                    let Some(answer) = answers.next() else { break };
                    stream.write_all(&bytes_of(&answer)).unwrap();
                }
                _ => {}
            }
        }
        asked
    });
    (Connection::connect(&Config::new("127.0.0.1", port, "ana"), &Options::default()).unwrap(), server)
}

/// The statements that the server was asked, once the connection is closed.
fn asked(db: Connection, server: JoinHandle<Vec<Asked>>) -> Vec<String> {
    drop(db);
    server.join().unwrap().into_iter().map(|(sql, _)| sql).collect()
}

#[test]
fn the_server_gets_each_value_beside_the_sql_and_its_rows_come_back() {
    let found = row(&[BIGINT, BIGINT, TEXT, BOOL, TEXT], vec![Some("1"), Some("-9223372036854775808"), Some("' $1"), Some("t"), None]);
    let (mut db, server) = play(vec![says("INSERT 0 1", b'I'), found]);
    let one = note(1, i64::MIN, "' $1", true, None);
    assert_eq!(insert_into(notes::table).values(&one).execute(&mut db), Ok(1));
    assert_eq!(notes::table.load(&mut db), Ok(vec![one]));
    drop(db);
    let sent = [Some("1"), Some("-9223372036854775808"), Some("' $1"), Some("t"), None];
    let asked = server.join().unwrap();
    assert_eq!(asked[0].0, "INSERT INTO \"notes\" (\"id\", \"owner_id\", \"body\", \"pinned\", \"folder\") VALUES ($1, $2, $3, $4, $5)");
    assert_eq!(asked[0].1.iter().map(Option::as_deref).collect::<Vec<_>>(), sent);
}

#[test]
fn a_row_of_another_table_than_the_one_declared_is_an_error() {
    let (mut db, _server) = play(vec![
        row(&[BIGINT, BIGINT], vec![Some("1"), Some("2")]),
        row(&[BIGINT], vec![Some("one")]),
        row(&[BOOL], vec![Some("yes")]),
        row(&[INTEGER], vec![Some("1")]),
    ]);
    // A column too many, and then two values that are none of their type.
    assert!(matches!(db.run("SELECT", &[], &[Type::Int]), Err(Error::Row(_))));
    assert!(matches!(db.run("SELECT", &[], &[Type::Int]), Err(Error::Row(_))));
    assert!(matches!(db.run("SELECT", &[], &[Type::Bool]), Err(Error::Row(_))));
    assert_eq!(db.run("SELECT", &[], &[Type::Int]).unwrap().rows, [[Value::Int(1)]]);
}

/// The server sends `7` for a number and for a text, so only the type of the column tells them apart.
#[test]
fn a_column_of_another_type_than_the_field_is_an_error() {
    let wrong = [(BIGINT, "7", Type::Text), (NUMERIC, "7", Type::Text), (BOOL, "t", Type::Text), (TEXT, "7", Type::Int), (NUMERIC, "7", Type::Int), (TEXT, "t", Type::Bool)];
    for (oid, text, ty) in wrong {
        let (mut db, _server) = play(vec![Answer { types: Box::leak(Box::new([oid])), rows: vec![vec![Some(text)], vec![None]], ..says("SELECT 2", b'I') }]);
        assert!(matches!(db.run("SELECT", &[], &[ty]), Err(Error::Row(_))), "{oid} as {ty:?}");
    }
    let (mut db, _server) = play(vec![row(&[UUID, BIGINT], vec![Some("a0"), None])]);
    assert_eq!(db.run("SELECT", &[], &[Type::Text, Type::Text]).unwrap().rows, [[Value::Text("a0".into()), Value::Null(Type::Text)]]);
}

#[test]
fn a_transaction_on_a_server_inside_another_is_refused_and_not_sent() {
    let (mut db, server) = play(vec![says("BEGIN", b'T'), says("COMMIT", b'I')]);
    let outer = transaction(&mut db, |db| {
        assert!(matches!(transaction(db, |_| Ok(())), Err(Error::Database(_))));
        Ok(())
    });
    assert_eq!(outer, Ok(()));
    assert_eq!(asked(db, server), ["BEGIN", "COMMIT"]);
}

/// What the server is asked rests on this, and CI has no real one to refuse a wrong type or to sort a NULL.
#[test]
fn the_adapter_has_the_dialect_of_postgres() {
    let (db, _server) = play(vec![]);
    assert_eq!(db.dialect(), super::SERVER);
}

/// An open transaction that has failed is one too.
#[test]
fn a_transaction_after_one_that_failed_and_is_open_is_refused_and_not_sent() {
    let (mut db, server) = play(vec![says("BEGIN", b'T'), says("SELECT 0", b'E')]);
    db.begin().unwrap();
    db.run("SELECT", &[], &[]).unwrap();
    assert!(transaction(&mut db, |_| Ok(())).is_err());
    assert_eq!(asked(db, server), ["BEGIN", "SELECT"]);
}

/// The app gets the error that the client of its database gave, with all that it says.
#[test]
fn an_error_of_the_database_reaches_the_app_as_it_came() {
    let (mut db, _server) = play(vec![Answer { error: Some("23505"), ..says("", b'I') }]);
    let error = insert_into(notes::table).values(&note(1, 7, "tea", false, None)).execute(&mut db).unwrap_err();
    let Error::Database(given) = &error else { panic!("{error:?}") };
    let Some(postgres::Error::Server(said)) = given.downcast_ref::<postgres::Error>() else { panic!("{given:?}") };
    assert_eq!(said.sqlstate, "23505");
    assert_eq!(std::error::Error::source(&error).unwrap().to_string(), given.to_string());
}

#[test]
fn a_transaction_that_the_server_undid_is_no_success() {
    let (mut db, _server) = play(vec![says("BEGIN", b'T'), says("ROLLBACK", b'I'), says("ROLLBACK", b'I')]);
    let Err(Error::Database(error)) = transaction(&mut db, |_| Ok(())) else { panic!("it says that it was kept") };
    assert_eq!(error.downcast_ref::<postgres::Error>(), Some(&postgres::Error::RolledBack));
}

#[test]
fn a_transaction_on_a_server_that_its_body_ended_is_no_success() {
    let (mut db, server) = play(vec![says("BEGIN", b'T'), says("ROLLBACK", b'I'), says("ROLLBACK", b'I')]);
    assert!(matches!(transaction(&mut db, |db| db.rollback()), Err(Error::Database(_))));
    // No COMMIT: the server would only warn of it.
    assert_eq!(asked(db, server), ["BEGIN", "ROLLBACK", "ROLLBACK"]);
}
