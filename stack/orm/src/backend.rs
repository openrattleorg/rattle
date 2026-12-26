// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! What a database has to do for `orm`. Each adapter is a file of its own below,
//! and nothing else in this crate names a database. Another crate can add one
//! by implementing `Backend` for its own type, with no change here: what
//! differs in the SQL is data (`Dialect`), and a statement that no dialect can
//! describe is the adapter's to answer (`Backend::ask`).

mod db;
mod postgres;

use std::fmt;

use crate::statement::{self, Dialect, Statement, Type, Value};

/// What went wrong.
#[derive(Debug)]
pub enum Error {
    /// The statement can't be asked, so nothing was sent: `statement::can_ask` says no.
    Refused,
    /// The error of the database's own client, as it came. To act on one, ask for its type:
    /// `error.downcast_ref::<postgres::Error>()`. `db` gives a text and no type.
    Database(Box<dyn std::error::Error + Send + Sync>),
    /// A row does not fit the struct: the table in the database is another than the one declared.
    Row(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Refused => write!(f, "a filter nests deeper than {} conditions, a column is set twice, or a name can't be used", statement::MOST_LEVELS),
            Error::Database(error) => write!(f, "the database gave an error: {error}"),
            Error::Row(message) => write!(f, "a row does not fit its struct: {message}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Database(error) => Some(&**error),
            _ => None,
        }
    }
}

/// What a statement gives back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answer {
    pub rows: Vec<Vec<Value>>,
    /// How many rows an INSERT, UPDATE or DELETE changed.
    pub changed: u64,
}

/// A database that `orm` can speak to.
///
/// `Type`, `Value` and `Statement` get new variants as `orm` grows, so an adapter ends each `match` on them with a `_`
/// that gives an error. It then goes on compiling, and says which part it does not know yet.
pub trait Backend {
    /// How this database writes SQL. Start from `Dialect::STANDARD`, so that a field that is added later has a value.
    fn dialect(&self) -> Dialect;

    /// Answers one statement. `columns` are the types of the columns that it returns.
    ///
    /// `write_and_run` does this for every database whose SQL its dialect describes, and that text is proved. A database
    /// that wants something else for a statement gives its own answer to that one, and the rest to `write_and_run`. The
    /// proof says nothing about SQL that is written here. A name is safe to put in it if `statement::is_name` says yes.
    fn ask(&mut self, statement: &Statement, columns: &[Type]) -> Result<Answer, Error> {
        write_and_run(self, statement, columns)
    }

    /// Runs one statement that is written. The first of `values` is for its first placeholder, and a NULL says which type
    /// it is of. `columns` are the types of the columns that it returns, and a row has to have a value of each: a NULL is
    /// `Value::Null` of that type.
    fn run(&mut self, sql: &str, values: &[&Value], columns: &[Type]) -> Result<Answer, Error>;

    /// Starts a transaction. It has to fail if one is open: a database that only warns of it needs its own `begin`.
    fn begin(&mut self) -> Result<(), Error> {
        self.run("BEGIN", &[], &[]).map(|_| ())
    }

    /// Keeps what the transaction did. It has to fail if the database undid it instead, or if none is open.
    fn commit(&mut self) -> Result<(), Error> {
        self.run("COMMIT", &[], &[]).map(|_| ())
    }

    /// Undoes what the transaction did. If it can't, `self` has to refuse every later statement, since
    /// `transaction` has no other way to end what is open.
    fn rollback(&mut self) -> Result<(), Error> {
        self.run("ROLLBACK", &[], &[]).map(|_| ())
    }
}

/// Writes `statement` in the dialect of this database, and runs it.
pub fn write_and_run<B: Backend + ?Sized>(db: &mut B, statement: &Statement, columns: &[Type]) -> Result<Answer, Error> {
    let sql = statement::write(db.dialect(), statement).ok_or(Error::Refused)?;
    db.run(&sql.text, &sql.values, columns)
}

/// Rolls back when it is dropped before `kept` is set, also by a panic.
struct Open<'a, B: Backend> {
    db: &'a mut B,
    kept: bool,
}

impl<B: Backend> Drop for Open<'_, B> {
    fn drop(&mut self) {
        if !self.kept {
            // The error that led here is the one to report.
            let _ = self.db.rollback();
        }
    }
}

/// Runs `body` in a transaction: all that it did is kept if it gives `Ok`, and
/// none of it if it gives an error or panics. `db` is then outside any
/// transaction, or, if its connection was lost, refuses every later statement.
///
/// One inside another is refused before its body runs, and the outer one stays
/// open. `body` must not end the transaction itself.
pub fn transaction<B: Backend, R>(db: &mut B, body: impl FnOnce(&mut B) -> Result<R, Error>) -> Result<R, Error> {
    db.begin()?;
    let mut open = Open { db, kept: false };
    let result = body(open.db)?;
    open.db.commit()?;
    open.kept = true;
    Ok(result)
}
