// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! The values a cell holds and the two column types. Pure.
//!
//! Typing is strict: an INTEGER column holds whole numbers and a TEXT
//! column text, either may hold NULL unless it is NOT NULL, and nothing is
//! converted on the way in.

use std::cmp::Ordering;

/// A column's type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Integer,
    Text,
}

/// One cell.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Value {
    Null,
    Int(i64),
    Text(String),
}

impl PartialOrd for Value {
    fn partial_cmp(&self, other: &Value) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The order of `sort_cmp`.
impl Ord for Value {
    fn cmp(&self, other: &Value) -> Ordering {
        self.sort_cmp(other)
    }
}

impl Value {
    /// Whether this value may go in a column of type `ty` (NULL fits both).
    pub fn fits(&self, ty: Type) -> bool {
        matches!((self, ty), (Value::Null, _) | (Value::Int(_), Type::Integer) | (Value::Text(_), Type::Text))
    }

    /// The order ORDER BY uses: NULL first, then numbers, then text by its
    /// bytes. Total, so sorting never fails.
    pub fn sort_cmp(&self, other: &Value) -> Ordering {
        fn rank(v: &Value) -> u8 {
            match v {
                Value::Null => 0,
                Value::Int(_) => 1,
                Value::Text(_) => 2,
            }
        }
        match (self, other) {
            (Value::Int(a), Value::Int(b)) => a.cmp(b),
            (Value::Text(a), Value::Text(b)) => a.as_bytes().cmp(b.as_bytes()),
            _ => rank(self).cmp(&rank(other)),
        }
    }

    /// The truth of a WHERE result: true, false, or unknown (`None`) for
    /// NULL. Only a number has a truth: zero is false.
    pub fn truth(&self) -> Result<Option<bool>, String> {
        match self {
            Value::Null => Ok(None),
            Value::Int(n) => Ok(Some(*n != 0)),
            Value::Text(_) => Err("a condition must be a number or NULL, not text".into()),
        }
    }

    /// The value of a truth.
    pub fn of_truth(truth: Option<bool>) -> Value {
        match truth {
            None => Value::Null,
            Some(b) => Value::Int(b as i64),
        }
    }
}
