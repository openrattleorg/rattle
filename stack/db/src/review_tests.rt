// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Tests for the review fixes: a grouped query refuses a column the table
//! does not have whatever rows it holds, in every clause including WHERE,
//! and the parser's depth limit counts a chain of binary operators — `+`,
//! `*`, `AND` and `OR` — in every clause.

use crate::engine::{self, Output, Tables};
use crate::parse::{self, MAX_DEPTH};
use crate::value::Value;

fn int(n: i64) -> Value {
    Value::Int(n)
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

/// A table `sale (region TEXT, amount INTEGER)` with five rows.
fn sale() -> Tables {
    let mut tables = Tables::new();
    run(&mut tables, "CREATE TABLE sale (region TEXT, amount INTEGER)").unwrap();
    run(&mut tables, "INSERT INTO sale VALUES ('east', 10), ('west', 20), ('east', 5), ('west', NULL), ('north', 7)").unwrap();
    tables
}

// ---- a column the table does not have -----------------------------------

#[test]
fn a_grouped_query_refuses_an_unknown_column_whatever_the_rows_hold() {
    let mut t = Tables::new();
    run(&mut t, "CREATE TABLE e (x INTEGER)").unwrap();
    // An empty table: no row is ever read, so the name is checked before any row.
    for sql in [
        "SELECT sum(nope) FROM e",
        "SELECT avg(nope) FROM e",
        "SELECT min(nope) FROM e",
        "SELECT max(nope) FROM e",
        "SELECT sum(x + nope) FROM e",
        "SELECT x FROM e GROUP BY x HAVING sum(nope) > 1",
        "SELECT x FROM e GROUP BY x ORDER BY sum(nope)",
        "SELECT count(*) FROM e GROUP BY nope",
        "SELECT sum(x) FROM e WHERE nope = 1",
        "SELECT x FROM e WHERE nope = 1 GROUP BY x",
    ] {
        assert!(run(&mut t, sql).unwrap_err().contains("no column nope"), "{sql}");
    }
    // Known columns over an empty table still give the SQL result.
    assert_eq!(rows(&mut t, "SELECT sum(x) FROM e"), vec![vec![Value::Null]]);
    assert_eq!(rows(&mut t, "SELECT count(*) FROM e"), vec![vec![int(0)]]);
    assert!(rows(&mut t, "SELECT x FROM e GROUP BY x").is_empty());
    // Once rows exist, the same unknown column fails the same way.
    run(&mut t, "INSERT INTO e VALUES (1), (2)").unwrap();
    for sql in [
        "SELECT sum(nope) FROM e",
        "SELECT sum(x + nope) FROM e",
        "SELECT x FROM e GROUP BY x HAVING sum(nope) > 1",
        "SELECT x FROM e GROUP BY x ORDER BY sum(nope)",
        "SELECT count(*) FROM e GROUP BY nope",
        "SELECT sum(x) FROM e WHERE nope = 1",
        "SELECT x FROM e WHERE nope = 1 GROUP BY x",
    ] {
        assert!(run(&mut t, sql).unwrap_err().contains("no column nope"), "{sql}");
    }
}

// ---- the parser's depth limit --------------------------------------------

#[test]
fn the_depth_limit_counts_a_chain_of_binary_operators_in_every_clause() {
    // `1+1+...+1` with `n` operators: n + 1 terms.
    let chain = |n: usize| format!("1{}", "+1".repeat(n));
    let deep = chain(MAX_DEPTH + 1);
    for sql in [
        format!("SELECT {deep} FROM sale"),
        format!("SELECT x FROM sale WHERE {deep} = 1"),
        format!("SELECT x FROM sale GROUP BY {deep}"),
        format!("SELECT x FROM sale GROUP BY x HAVING {deep} > 1"),
        format!("SELECT x FROM sale ORDER BY {deep}"),
        format!("SELECT x FROM sale LIMIT {deep}"),
    ] {
        assert!(parse::parse(&sql).unwrap_err().contains("nests deeper"), "{sql}");
    }
    // A chain of multiplications is counted too.
    let deep = format!("1{}", "*1".repeat(MAX_DEPTH + 1));
    assert!(parse::parse(&format!("SELECT {deep} FROM sale")).unwrap_err().contains("nests deeper"));
    // A short chain still parses and runs.
    let mut t = sale();
    assert_eq!(rows(&mut t, "SELECT 1 + 1 + 1 FROM sale"), vec![vec![int(3)]; 5]);
}

#[test]
fn the_depth_limit_counts_a_chain_of_and_or_operators_too() {
    // `1 AND 1 AND ... AND 1` with `n` operators: n + 1 terms.
    let and_chain = |n: usize| format!("1{}", " AND 1".repeat(n));
    let or_chain = |n: usize| format!("1{}", " OR 1".repeat(n));
    let deep_and = and_chain(MAX_DEPTH + 1);
    let deep_or = or_chain(MAX_DEPTH + 1);
    for sql in [
        format!("SELECT {deep_and} FROM sale"),
        format!("SELECT x FROM sale WHERE {deep_and} = 1"),
        format!("SELECT x FROM sale GROUP BY {deep_and}"),
        format!("SELECT x FROM sale GROUP BY x HAVING {deep_and} > 1"),
        format!("SELECT x FROM sale ORDER BY {deep_and}"),
        format!("SELECT x FROM sale LIMIT {deep_and}"),
        format!("SELECT {deep_or} FROM sale"),
        format!("SELECT x FROM sale WHERE {deep_or} = 1"),
    ] {
        assert!(parse::parse(&sql).unwrap_err().contains("nests deeper"), "{sql}");
    }
    // A chain just under the limit still parses and runs.
    let mut t = sale();
    let ok = and_chain(MAX_DEPTH - 4);
    assert_eq!(rows(&mut t, &format!("SELECT {ok} FROM sale")), vec![vec![int(1)]; 5]);
    assert_eq!(rows(&mut t, "SELECT count(*) FROM sale WHERE 1 OR 0"), vec![vec![int(5)]]);
    assert_eq!(rows(&mut t, "SELECT count(*) FROM sale WHERE 1 AND 0"), vec![vec![int(0)]]);
}
