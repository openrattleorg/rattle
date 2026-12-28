// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! The adapter for the embedded `db`. It has no type for a `bool`, so one is kept
//! as the INTEGER 0 or 1.

use db::store::Database;
use db::value::Value as Cell;

use super::{Answer, Backend, Error};
use crate::statement::{Dialect, Names, Places, Type, Value};

const DIALECT: Dialect = Dialect {
    names: Names::Plain,
    places: Places::Question,
    orders_nulls: false,
    needs_where: false,
    bool_type: "INTEGER",
    int_type: "INTEGER",
    text_type: "TEXT",
};

fn to_cell(value: &Value) -> Cell {
    match value {
        Value::Null(_) => Cell::Null,
        Value::Bool(b) => Cell::Int(i64::from(*b)),
        Value::Int(n) => Cell::Int(*n),
        Value::Text(text) => Cell::Text(text.clone()),
    }
}

fn from_cell(cell: Cell, ty: Type) -> Result<Value, Error> {
    match (cell, ty) {
        (Cell::Null, ty) => Ok(Value::Null(ty)),
        (Cell::Int(0), Type::Bool) => Ok(Value::Bool(false)),
        (Cell::Int(1), Type::Bool) => Ok(Value::Bool(true)),
        (Cell::Int(n), Type::Int) => Ok(Value::Int(n)),
        (Cell::Text(text), Type::Text) => Ok(Value::Text(text)),
        (cell, ty) => Err(Error::Row(format!("{cell:?} is no {ty:?}"))),
    }
}

impl Backend for Database {
    fn dialect(&self) -> Dialect {
        DIALECT
    }

    fn run(&mut self, sql: &str, values: &[&Value], columns: &[Type]) -> Result<Answer, Error> {
        let cells: Vec<Cell> = values.iter().map(|value| to_cell(value)).collect();
        let output = self.execute(sql, &cells).map_err(|error| Error::Database(error.into()))?;
        let mut rows = Vec::with_capacity(output.rows.len());
        for row in output.rows {
            if row.len() != columns.len() {
                return Err(Error::Row(format!("{} columns, and not {}", row.len(), columns.len())));
            }
            rows.push(row.into_iter().zip(columns).map(|(cell, ty)| from_cell(cell, *ty)).collect::<Result<_, _>>()?);
        }
        Ok(Answer { rows, changed: output.changed as u64 })
    }
}
