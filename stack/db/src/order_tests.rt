// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Tests for `ORDER BY` with the name or the number of a column of the
//! answer. The rows wanted are those of SQLite 3 for the same statements, but for
//! `ORDER BY count` and a name of the answer that two joined tables have, which SQLite refuses. What is refused here as ambiguous is so in PostgreSQL.

use crate::engine::{self, Tables};
use crate::parse;
use crate::value::Value;

/// `t (id, n, name)`, whose rows are in no column's order but that of `id`.
fn tables() -> Tables {
    let mut t = Tables::new();
    for sql in ["CREATE TABLE t (id INTEGER PRIMARY KEY, n INTEGER, name TEXT)", "INSERT INTO t VALUES (1, 5, 'b'), (2, 9, 'c'), (3, 1, 'a'), (4, 5, 'a')"] {
        engine::run(&mut t, &parse::parse(sql).unwrap().0, &[]).unwrap();
    }
    t
}

/// The rows of `sql`, each as its values with a space between.
fn shown(sql: &str) -> Result<Vec<String>, String> {
    let (statement, _) = parse::parse(sql)?;
    let rows = engine::run(&mut tables(), &statement, &[])?.rows;
    let cell = |v: &Value| match v {
        Value::Null => "NULL".to_string(),
        Value::Int(n) => n.to_string(),
        Value::Text(t) => t.clone(),
    };
    Ok(rows.iter().map(|row| row.iter().map(cell).collect::<Vec<_>>().join(" ")).collect())
}

#[test]
fn a_number_is_the_column_of_the_answer_at_that_place() {
    assert_eq!(shown("SELECT name, id FROM t ORDER BY 1, 2 DESC").unwrap(), ["a 4", "a 3", "b 1", "c 2"]);
    assert_eq!(shown("SELECT name, id FROM t ORDER BY 2 DESC").unwrap(), ["a 4", "a 3", "c 2", "b 1"]);
    // `*` stands for its columns, before or after others.
    assert_eq!(shown("SELECT * FROM t ORDER BY 2 DESC, 1").unwrap(), ["2 9 c", "1 5 b", "4 5 a", "3 1 a"]);
    assert_eq!(shown("SELECT 0 - id, * FROM t ORDER BY 4, 1").unwrap(), ["-4 4 5 a", "-3 3 1 a", "-1 1 5 b", "-2 2 9 c"]);
    assert_eq!(shown("SELECT a.name, b.n FROM t a JOIN t b ON a.id = b.id ORDER BY 2, 1").unwrap(), ["a 1", "a 5", "b 5", "c 9"]);
    assert_eq!(shown("SELECT name, count(*) FROM t GROUP BY name ORDER BY 2 DESC, 1 DESC").unwrap(), ["a 2", "c 1", "b 1"]);
    assert_eq!(shown("SELECT count(*) FROM t ORDER BY 1").unwrap(), ["4"]);
    // Inside an expression a number is a number.
    assert_eq!(shown("SELECT id FROM t ORDER BY 2 - id").unwrap(), ["4", "3", "2", "1"]);
}

#[test]
fn a_number_that_is_no_column_of_the_answer_is_refused() {
    for sql in ["SELECT name FROM t ORDER BY 0", "SELECT name FROM t ORDER BY 2", "SELECT name FROM t WHERE id > 9 ORDER BY 2", "SELECT * FROM t ORDER BY 4"] {
        assert!(shown(sql).unwrap_err().contains("the answer has columns 1 to"), "{sql}");
    }
}

#[test]
fn a_name_is_the_column_of_the_answer_before_the_one_of_the_table() {
    // The table has a column `n` too: what is sorted is what is shown.
    assert_eq!(shown("SELECT 0 - n AS n, id FROM t ORDER BY n, id").unwrap(), ["-9 2", "-5 1", "-5 4", "-1 3"]);
    assert_eq!(shown("SELECT id, n * 2 AS twice FROM t ORDER BY twice DESC, id").unwrap(), ["2 18", "1 10", "4 10", "3 2"]);
    assert_eq!(shown("SELECT name, sum(n) AS total FROM t GROUP BY name ORDER BY total").unwrap(), ["b 5", "a 6", "c 9"]);
    assert_eq!(shown("SELECT name, count(*) FROM t GROUP BY name ORDER BY count DESC, name").unwrap(), ["a 2", "b 1", "c 1"]);
    // Inside an expression, and with its table, a name is the table's column.
    assert_eq!(shown("SELECT 0 - n AS n FROM t WHERE id < 4 ORDER BY n + 0").unwrap(), ["-1", "-5", "-9"]);
    assert_eq!(shown("SELECT 0 - n AS n FROM t WHERE id < 4 ORDER BY t.n").unwrap(), ["-1", "-5", "-9"]);
    // A name that two different columns of the answer have says neither.
    assert!(shown("SELECT id AS n, n FROM t ORDER BY n").unwrap_err().contains("ambiguous"));
    assert_eq!(shown("SELECT n AS x, n AS x FROM t WHERE id < 4 ORDER BY x").unwrap(), ["1 1", "5 5", "9 9"]);
}

#[test]
fn a_name_of_the_answer_is_found_in_a_join() {
    assert_eq!(shown("SELECT a.n, b.id FROM t a JOIN t b ON a.id = b.id ORDER BY n, 2").unwrap(), ["1 3", "5 1", "5 4", "9 2"]);
    // Two columns, of two tables.
    assert!(shown("SELECT a.n, b.n FROM t a JOIN t b ON a.id = b.id ORDER BY n").unwrap_err().contains("ambiguous"));
    assert_eq!(shown("SELECT 0 - a.n AS n FROM t a JOIN t b ON a.id = b.id WHERE a.id < 4 ORDER BY n").unwrap(), ["-9", "-5", "-1"]);
}

#[test]
fn a_term_that_repeats_one_is_not_copied_again() {
    // The copies would be as many as the terms, each as large as the column's expression.
    let table = &tables()["t"];
    for order in ["m, m DESC, m", "1, 1 DESC, 1", "m, 1, m"] {
        let (statement, _) = parse::parse(&format!("SELECT n * 2 AS m FROM t ORDER BY {order}")).unwrap();
        let parse::Statement::Select { picks, mut order, .. } = statement else { panic!("not a SELECT") };
        let terms = crate::order::take(&picks, &mut order);
        crate::order::put(terms, &picks, &mut order, table).unwrap();
        assert_eq!(order.len(), 1, "{order:?}");
    }
}

#[test]
fn a_constant_of_the_answer_sorts_nothing() {
    // It is not the number of a column.
    assert_eq!(shown("SELECT name, 1 AS one, id FROM t ORDER BY one, id").unwrap(), ["b 1 1", "c 1 2", "a 1 3", "a 1 4"]);
    assert_eq!(shown("SELECT 9 AS x, id FROM t ORDER BY x, 1, id DESC").unwrap(), ["9 4", "9 3", "9 2", "9 1"]);
}

#[test]
fn the_same_column_twice_is_one_and_the_columns_of_a_star_count() {
    assert_eq!(shown("SELECT n, t.n FROM t ORDER BY n").unwrap(), ["1 1", "5 5", "5 5", "9 9"]);
    assert_eq!(shown("SELECT *, n FROM t ORDER BY n, id").unwrap(), ["3 1 a 1", "1 5 b 5", "4 5 a 5", "2 9 c 9"]);
    for sql in ["SELECT *, 0 - n AS n FROM t ORDER BY n", "SELECT 0 - n AS n, * FROM t ORDER BY n", "SELECT *, a.n FROM t a JOIN t b ON a.id = b.id ORDER BY n"] {
        assert!(shown(sql).unwrap_err().contains("column n is ambiguous"), "{sql}");
    }
}

#[test]
fn a_name_that_nobody_gave_is_not_looked_for() {
    assert_eq!(shown("SELECT id, 0 - n FROM t ORDER BY column2").unwrap_err(), "no column column2");
    // This one somebody gave.
    assert_eq!(shown("SELECT id, 0 - n AS column2 FROM t WHERE id < 4 ORDER BY column2").unwrap(), ["2 -9", "1 -5", "3 -1"]);
}

#[test]
fn an_expression_keeps_its_place_among_names_and_numbers() {
    assert_eq!(shown("SELECT id, n FROM t ORDER BY 0 - n, 1 DESC").unwrap(), ["2 9", "4 5", "1 5", "3 1"]);
    assert_eq!(shown("SELECT id, n FROM t ORDER BY 2, 0 - id").unwrap(), ["3 1", "4 5", "1 5", "2 9"]);
}

#[test]
fn count_of_the_rows_is_one_column_however_it_is_written() {
    for sql in ["SELECT count(*), count(*) AS count FROM t ORDER BY count", "SELECT count(*) AS count, count(*) FROM t ORDER BY count"] {
        assert_eq!(shown(sql).unwrap(), ["4 4"], "{sql}");
    }
    assert!(shown("SELECT count(*), 1 AS count FROM t ORDER BY count").unwrap_err().contains("ambiguous"));
}
