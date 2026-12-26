// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! `orm`: describe a table as a struct, and read and write its rows with typed
//! queries instead of SQL strings. It works with `db` and `postgres`, and
//! another crate can add a database. Part of issue #69; the design is RFC 1542.
//!
//! ```text
//! orm::table! {
//!     pub struct Note in notes { key id: i64, owner_id: i64, body: String }
//! }
//! orm::insert_into(notes::table).values(&note).execute(&mut db)?;
//! let mine = notes::table.filter(notes::owner_id.eq(7)).order(notes::id.desc()).load(&mut db)?;
//! orm::update(notes::table.find(1)).set(notes::body.eq("coffee")).execute(&mut db)?;
//! orm::delete(notes::table.find(1)).execute(&mut db)?;
//! ```
//!
//! Owns: a statement as data and its SQL (`statement`), the `table!` macro and
//! typed columns (`table`), queries (`query`), and `Backend`, what a database
//! has to do, with one adapter each for `db` and `postgres` (`backend`). Never
//! absorbs: a database, a network protocol, or changes of a schema that is in
//! use (`migrate` keeps those).
//!
//! What it keeps:
//! - `statement` is proved (`src/sql.rt`, README.md): the SQL asks for exactly
//!   the statement given, no value enters the text, each placeholder stands for
//!   its own value, and a tuple of fields reads back from its own values only;
//! - a query that names another table's column, compares a column with another
//!   type, asks a `NOT NULL` column for NULL, or updates or deletes with no
//!   filter does not compile, and nor does a table with a name that SQL
//!   reserves;
//! - every adapter gives the same rows for the same query: one suite in
//!   `tests/suite.rs` runs on each.

pub mod backend;
pub mod query;

pub mod statement;
pub mod table;

pub use backend::{transaction, write_and_run, Answer, Backend, Error};
pub use query::{create_table, delete, delete_all, insert_into, not, update, update_all, Condition, Count, QueryDsl};
pub use table::{Find, Table};

#[cfg(test)]
mod tests;
