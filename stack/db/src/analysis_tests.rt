// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Tests for the errors that must not depend on the rows a table holds:
//! `sum` and `avg` refuse an argument known not to be a number — a negated
//! or an arithmetic one over TEXT — before any row is read. SELECT, UPDATE
//! and DELETE refuse unknown columns even when no row matches.

use crate::engine::{self, Output, Tables};
use crate::parse;
use crate::value::Value;

fn int(n: i64) -> Value {
    Value::Int(n)
}

fn text(t: &str) -> Value {
    Value::Text(t.into())
}

/// Runs `sql` with no parameters on tables in memory.
fn run(tables: &mut Tables, sql: &str) -> Result<Output, String> {
    let (statement, wanted) = parse::parse(sql)?;
    assert_eq!(wanted, 0, "{sql}");
    engine::run(tables, &statement, &[])
}

fn rows(tables: &mut Tables, sql: &str) -> Vec<Vec<Value>> {
    run(tables, sql).unwrap().rows
}

// ---- sum and avg refuse a negated text argument up front -----------------

#[test]
fn sum_and_avg_refuse_a_negated_text_column_whatever_the_rows_hold() {
    let mut t = Tables::new();
    run(&mut t, "CREATE TABLE e (r TEXT)").unwrap();
    // An empty table: no row is ever read, so the refusal comes before any row.
    for sql in ["SELECT sum(-r) FROM e", "SELECT avg(-r) FROM e"] {
        assert!(run(&mut t, sql).unwrap_err().contains("can't take text"), "{sql}");
    }
    // Once rows hold text the same queries fail the same way.
    run(&mut t, "INSERT INTO e VALUES ('x'), (NULL)").unwrap();
    for sql in ["SELECT sum(-r) FROM e", "SELECT avg(-r) FROM e"] {
        assert!(run(&mut t, sql).unwrap_err().contains("can't take text"), "{sql}");
    }
    // A negated INTEGER column is a number: it sums, and over no rows it is NULL.
    run(&mut t, "CREATE TABLE n (x INTEGER)").unwrap();
    assert_eq!(rows(&mut t, "SELECT sum(-x) FROM n"), vec![vec![Value::Null]]);
    run(&mut t, "INSERT INTO n VALUES (2), (3)").unwrap();
    assert_eq!(rows(&mut t, "SELECT sum(-x) FROM n"), vec![vec![int(-5)]]);
    // -5 over 2, truncating like `/`.
    assert_eq!(rows(&mut t, "SELECT avg(-x) FROM n"), vec![vec![int(-2)]]);
}

#[test]
fn sum_and_avg_refuse_an_arithmetic_text_argument_whatever_the_rows_hold() {
    let mut t = Tables::new();
    run(&mut t, "CREATE TABLE e (r TEXT)").unwrap();
    // An empty table: an arithmetic operation with a known text operand can
    // never yield a number, so it is refused before any row is read, as
    // `sum(r)` already is.
    for sql in [
        "SELECT sum(r + 0) FROM e",
        "SELECT avg(r * 2) FROM e",
        "SELECT sum(r - 1) FROM e",
        "SELECT sum(r / 2) FROM e",
        "SELECT sum('a' + 1) FROM e",
    ] {
        assert!(run(&mut t, sql).unwrap_err().contains("can't take text"), "{sql}");
    }
    // Once rows hold text the same queries fail the same way.
    run(&mut t, "INSERT INTO e VALUES ('x')").unwrap();
    for sql in ["SELECT sum(r + 0) FROM e", "SELECT avg(r * 2) FROM e"] {
        assert!(run(&mut t, sql).unwrap_err().contains("can't take text"), "{sql}");
    }
    // An arithmetic expression over INTEGER is a number, and a text operand
    // is refused even over an INTEGER column.
    run(&mut t, "CREATE TABLE n (x INTEGER)").unwrap();
    assert_eq!(rows(&mut t, "SELECT sum(x + 1) FROM n"), vec![vec![Value::Null]]);
    run(&mut t, "INSERT INTO n VALUES (2), (3)").unwrap();
    assert_eq!(rows(&mut t, "SELECT sum(x + 1) FROM n"), vec![vec![int(7)]]);
    assert_eq!(rows(&mut t, "SELECT sum(x * 2) FROM n"), vec![vec![int(10)]]);
    assert!(run(&mut t, "SELECT sum(x * 'a') FROM n").unwrap_err().contains("can't take text"));
    // min and max still take text.
    assert_eq!(rows(&mut t, "SELECT min(r) FROM e"), vec![vec![text("x")]]);
}

// ---- a plain SELECT refuses an unknown column whatever the rows hold -----

#[test]
fn a_plain_select_refuses_an_unknown_column_on_an_empty_table() {
    let mut t = Tables::new();
    run(&mut t, "CREATE TABLE e (x INTEGER)").unwrap();
    // An empty table: no row is ever read, so the name is checked before any row.
    for sql in [
        "SELECT nope FROM e",
        "SELECT x, nope FROM e",
        "SELECT x FROM e WHERE nope = 1",
        "SELECT x FROM e ORDER BY nope",
        "SELECT count(*) FROM e WHERE nope = 1",
    ] {
        assert!(run(&mut t, sql).unwrap_err().contains("no column nope"), "{sql}");
    }
    // Known columns over an empty table still give the SQL result.
    assert!(rows(&mut t, "SELECT x FROM e").is_empty());
    assert_eq!(rows(&mut t, "SELECT count(*) FROM e"), vec![vec![int(0)]]);
    // Once rows exist, the same unknown column fails the same way.
    run(&mut t, "INSERT INTO e VALUES (1), (2)").unwrap();
    for sql in [
        "SELECT nope FROM e",
        "SELECT x, nope FROM e",
        "SELECT x FROM e WHERE nope = 1",
        "SELECT x FROM e ORDER BY nope",
        "SELECT count(*) FROM e WHERE nope = 1",
    ] {
        assert!(run(&mut t, sql).unwrap_err().contains("no column nope"), "{sql}");
    }
    assert_eq!(rows(&mut t, "SELECT x FROM e ORDER BY x DESC"), vec![vec![int(2)], vec![int(1)]]);
}

#[test]
fn update_and_delete_refuse_unknown_columns_even_when_no_row_matches() {
    let mut t = Tables::new();
    run(&mut t, "CREATE TABLE t (id INTEGER PRIMARY KEY, a INTEGER)").unwrap();
    for sql in [
        "UPDATE t SET a = 1 WHERE nope = 1",
        "UPDATE t SET a = nope",
        "DELETE FROM t WHERE nope = 1",
    ] {
        assert_eq!(run(&mut t, sql).unwrap_err(), "no column nope", "{sql}");
    }

    run(&mut t, "INSERT INTO t VALUES (1, 12)").unwrap();
    // Neither a missing key nor a scan that finds no match can hide a bad name.
    for sql in [
        "UPDATE t SET a = nope WHERE id = 7",
        "UPDATE t SET id = id, a = a + nope WHERE a = 7",
    ] {
        assert_eq!(run(&mut t, sql).unwrap_err(), "no column nope", "{sql}");
    }
    // Check names, but only evaluate SET for rows that match.
    assert_eq!(run(&mut t, "UPDATE t SET a = a / 0 WHERE id = 7").unwrap().changed, 0);
    assert_eq!(run(&mut t, "DELETE FROM t WHERE id = 7").unwrap().changed, 0);
    assert_eq!(rows(&mut t, "SELECT * FROM t"), vec![vec![int(1), int(12)]]);
}
