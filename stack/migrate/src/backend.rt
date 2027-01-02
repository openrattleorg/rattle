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
//! first one wrote. The table is taken only from this role, the database's
//! owner or a superuser (`postgres::migrate::trusted_table`), and locked, before it is
//! read and again before it is written. Statements that PostgreSQL refuses inside a transaction
//! (`CREATE INDEX CONCURRENTLY`, for one) cannot be a migration.

use db::engine::Output;
use db::store::Database;
use db::value::Value;
use postgres::migrate::{lock_trusted_table, lock_trusted_table_to_read};

use crate::run::{Applied, Backend, TABLE};

/// The key of the advisory lock: the bytes of "rattlemg". Another program
/// that takes the same key on the same database waits for migrations.
pub const LOCK_KEY: i64 = 0x7261_7474_6c65_6d67;

/// How a step of `postgres` begins. Not left to the database's default: see the top of this file.
const BEGIN_POSTGRES: &str = "BEGIN ISOLATION LEVEL READ COMMITTED";
/// The same for reading the records when no transaction is open.
const BEGIN_POSTGRES_READ: &str = "BEGIN ISOLATION LEVEL READ COMMITTED READ ONLY";

fn bad(what: &str) -> String {
    format!("the table {TABLE} has a bad {what}")
}

impl Backend for Database {
    fn in_transaction(&self) -> bool {
        Database::in_transaction(self)
    }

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

/// The records in the table, inside a transaction that is open; none if there is no table.
fn read_applied(conn: &mut postgres::Connection) -> Result<Vec<Applied>, String> {
    let shown = |e: postgres::Error| e.to_string();
    let Some(table) = lock_trusted_table_to_read(conn, TABLE).map_err(shown)? else { return Ok(Vec::new()) };
    let rows = conn.query(&format!("SELECT version, name, checksum, applied_at FROM {table} ORDER BY version"), &[]).map_err(shown)?;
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

impl Backend for postgres::Connection {
    fn in_transaction(&self) -> bool {
        self.tx_status() != postgres::TxStatus::Idle
    }

    fn begin(&mut self) -> Result<(), String> {
        self.execute(BEGIN_POSTGRES, &[]).map_err(|e| e.to_string())?;
        self.execute("SELECT pg_catalog.pg_advisory_xact_lock($1::pg_catalog.int8)", &[&LOCK_KEY]).map(|_| ()).map_err(|e| e.to_string())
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
            "CREATE TABLE IF NOT EXISTS {TABLE} (version BIGINT PRIMARY KEY, name pg_catalog.text NOT NULL, checksum pg_catalog.text NOT NULL, applied_at BIGINT NOT NULL)"
        );
        self.execute(&sql, &[]).map(|_| ()).map_err(|e| e.to_string())
    }

    fn applied(&mut self) -> Result<Vec<Applied>, String> {
        // `apply` asks inside its own transaction, `status` in none, and the lock needs one. It writes nothing.
        if Backend::in_transaction(self) {
            return read_applied(self);
        }
        self.execute(BEGIN_POSTGRES_READ, &[]).map_err(|e| e.to_string())?;
        let rows = read_applied(self);
        let ended = Backend::rollback(self);
        rows.and_then(|rows| ended.map(|()| rows))
    }

    fn record(&mut self, applied: &Applied) -> Result<(), String> {
        let version = i64::try_from(applied.version).map_err(|_| bad("version"))?;
        let table = lock_trusted_table(self, TABLE).map_err(|e| e.to_string())?;
        let sql = format!("INSERT INTO {table} (version, name, checksum, applied_at) VALUES ($1, $2, $3, $4)");
        self.execute(&sql, &[&version, &applied.name, &applied.checksum, &applied.applied_at]).map(|_| ()).map_err(|e| e.to_string())
    }

    fn run(&mut self, statement: &str) -> Result<(), String> {
        self.execute(statement, &[]).map_err(|e| e.to_string())?;
        // What ended the runner's transaction would let the statements after it commit one by one.
        if self.tx_status() != postgres::TxStatus::InTransaction {
            return Err("the statement ended the transaction that the migration runs in".into());
        }
        Ok(())
    }
}
