// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! `Backend` for the two databases of the stack. The only code here that
//! speaks SQL of its own: the table, and reading and writing its rows.
//!
//! `db`: a file has one process at a time (its README says so), so there is
//! nothing to lock; `begin` is `BEGIN`, and DDL is part of the transaction.
//!
//! `postgres`: `begin` is `BEGIN ISOLATION LEVEL READ COMMITTED` and then
//! `pg_advisory_xact_lock(LOCK_KEY)`, which waits until no other session
//! holds that key and is let go by the server at COMMIT or ROLLBACK, even if
//! the connection dies. Every step then reads the table with the lock held,
//! so a second process that waited sees what the first one did and skips it.
//! The level is named because the lock only helps under it: under
//! `REPEATABLE READ` or `SERIALIZABLE` (a stricter default of the database or
//! of the role) the snapshot is taken by the first statement, the lock
//! itself, before the wait, and a second process would not see what the
//! first one wrote. Statements that PostgreSQL refuses inside a transaction
//! (`CREATE INDEX CONCURRENTLY`, for one) cannot be a migration.

use db::engine::Output;
use db::store::Database;
use db::value::Value;

use crate::run::{Applied, Backend, TABLE};

/// The key of the advisory lock: the bytes of "rattlemg". Another program
/// that takes the same key on the same database waits for migrations.
pub const LOCK_KEY: i64 = 0x7261_7474_6c65_6d67;

/// How a step of `postgres` begins. Not left to the database's default: see the top of this file.
const BEGIN_POSTGRES: &str = "BEGIN ISOLATION LEVEL READ COMMITTED";

fn bad(what: &str) -> String {
    format!("the table {TABLE} has a bad {what}")
}

impl Backend for Database {
    fn begin(&mut self) -> Result<(), String> {
        self.execute("BEGIN", &[]).map(|_| ())
    }

    fn commit(&mut self) -> Result<(), String> {
        self.execute("COMMIT", &[]).map(|_| ())
    }

    fn rollback(&mut self) -> Result<(), String> {
        self.execute("ROLLBACK", &[]).map(|_| ())
    }

    fn create_table(&mut self) -> Result<(), String> {
        let sql = format!(
            "CREATE TABLE IF NOT EXISTS {TABLE} (version INTEGER PRIMARY KEY, name TEXT NOT NULL, checksum TEXT NOT NULL, applied_at INTEGER NOT NULL)"
        );
        self.execute(&sql, &[]).map(|_| ())
    }

    fn applied(&mut self) -> Result<Vec<Applied>, String> {
        let sql = format!("SELECT version, name, checksum, applied_at FROM {TABLE} ORDER BY version");
        let Output { rows, .. } = match self.execute(&sql, &[]) {
            Ok(output) => output,
            Err(e) if e == format!("no table {TABLE}") => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        let mut out = Vec::new();
        for row in rows {
            match row.as_slice() {
                [Value::Int(version), Value::Text(name), Value::Text(checksum), Value::Int(at)] => out.push(Applied {
                    version: u64::try_from(*version).map_err(|_| bad("version"))?,
                    name: name.clone(),
                    checksum: checksum.clone(),
                    applied_at: *at,
                }),
                _ => return Err(bad("row")),
            }
        }
        Ok(out)
    }

    fn record(&mut self, applied: &Applied) -> Result<(), String> {
        let version = i64::try_from(applied.version).map_err(|_| bad("version"))?;
        let sql = format!("INSERT INTO {TABLE} VALUES (?, ?, ?, ?)");
        let params = [
            Value::Int(version),
            Value::Text(applied.name.clone()),
            Value::Text(applied.checksum.clone()),
            Value::Int(applied.applied_at),
        ];
        self.execute(&sql, &params).map(|_| ())
    }

    fn run(&mut self, statement: &str) -> Result<(), String> {
        self.execute(statement, &[]).map(|_| ())
    }
}

impl Backend for postgres::Connection {
    fn begin(&mut self) -> Result<(), String> {
        self.execute(BEGIN_POSTGRES, &[]).map_err(|e| e.to_string())?;
        self.execute("SELECT pg_advisory_xact_lock($1::bigint)", &[&LOCK_KEY]).map(|_| ()).map_err(|e| e.to_string())
    }

    fn commit(&mut self) -> Result<(), String> {
        let rows = self.query("COMMIT", &[]).map_err(|e| e.to_string())?;
        if rows.tag() == "ROLLBACK" { Err("the transaction had failed, so COMMIT rolled it back".into()) } else { Ok(()) }
    }

    fn rollback(&mut self) -> Result<(), String> {
        self.execute("ROLLBACK", &[]).map(|_| ()).map_err(|e| e.to_string())
    }

    fn create_table(&mut self) -> Result<(), String> {
        let sql = format!(
            "CREATE TABLE IF NOT EXISTS {TABLE} (version BIGINT PRIMARY KEY, name TEXT NOT NULL, checksum TEXT NOT NULL, applied_at BIGINT NOT NULL)"
        );
        self.execute(&sql, &[]).map(|_| ()).map_err(|e| e.to_string())
    }

    fn applied(&mut self) -> Result<Vec<Applied>, String> {
        let shown = |e: postgres::Error| e.to_string();
        let found = self.query(&format!("SELECT to_regclass('{TABLE}')::text"), &[]).map_err(shown)?;
        let there = match found.get(0) {
            Some(row) => row.get_text(0).map_err(shown)?.is_some(),
            None => false,
        };
        if !there {
            return Ok(Vec::new());
        }
        let rows = self.query(&format!("SELECT version, name, checksum, applied_at FROM {TABLE} ORDER BY version"), &[]).map_err(shown)?;
        let mut out = Vec::new();
        for row in &rows {
            let version = row.get_i64(0).map_err(shown)?.and_then(|v| u64::try_from(v).ok()).ok_or_else(|| bad("version"))?;
            let name = row.get_text(1).map_err(shown)?.ok_or_else(|| bad("name"))?;
            let checksum = row.get_text(2).map_err(shown)?.ok_or_else(|| bad("checksum"))?;
            let applied_at = row.get_i64(3).map_err(shown)?.ok_or_else(|| bad("time"))?;
            out.push(Applied { version, name: name.to_string(), checksum: checksum.to_string(), applied_at });
        }
        Ok(out)
    }

    fn record(&mut self, applied: &Applied) -> Result<(), String> {
        let version = i64::try_from(applied.version).map_err(|_| bad("version"))?;
        let sql = format!("INSERT INTO {TABLE} (version, name, checksum, applied_at) VALUES ($1, $2, $3, $4)");
        self.execute(&sql, &[&version, &applied.name, &applied.checksum, &applied.applied_at]).map(|_| ()).map_err(|e| e.to_string())
    }

    fn run(&mut self, statement: &str) -> Result<(), String> {
        self.execute(statement, &[]).map(|_| ()).map_err(|e| e.to_string())
    }
}
