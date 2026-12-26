// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Queries, in Diesel's words. Each type here carries its table, so a condition on
//! one table can't be used on another.

use std::marker::PhantomData;

use crate::backend::{Answer, Backend, Error};
use crate::statement::{self, Cell, Statement, Type, Value};
use crate::table::{row_of, Table};

// ---- Conditions, orders and changes

/// A condition on the rows of `T`.
pub struct Filter<T> {
    filter: statement::Filter,
    of: PhantomData<fn() -> T>,
}

/// `column.eq(value)`: a condition, or in `set` a change.
pub struct Eq<T> {
    column: &'static str,
    value: Value,
    of: PhantomData<fn() -> T>,
}

/// `column.set_null()`: a change.
pub struct SetNull<T> {
    column: &'static str,
    ty: Type,
    of: PhantomData<fn() -> T>,
}

/// `column.asc()` or `column.desc()`.
pub struct Order<T> {
    order: statement::Order,
    of: PhantomData<fn() -> T>,
}

impl<T> Filter<T> {
    pub(crate) fn new(filter: statement::Filter) -> Self {
        Filter { filter, of: PhantomData }
    }
}

impl<T> Eq<T> {
    pub(crate) fn new(column: &'static str, value: Value) -> Self {
        Eq { column, value, of: PhantomData }
    }
}

impl<T> SetNull<T> {
    pub(crate) fn new(column: &'static str, ty: Type) -> Self {
        SetNull { column, ty, of: PhantomData }
    }
}

impl<T> Order<T> {
    pub(crate) fn new(column: &'static str, descending: bool) -> Self {
        Order { order: statement::Order { column, descending }, of: PhantomData }
    }
}

fn both(a: statement::Filter, b: statement::Filter) -> statement::Filter {
    statement::Filter::And(Box::new(a), Box::new(b))
}

/// What can stand in a `filter`.
pub trait Condition<T>: Sized {
    fn condition(self) -> statement::Filter;

    fn and(self, other: impl Condition<T>) -> Filter<T> {
        Filter::new(both(self.condition(), other.condition()))
    }

    fn or(self, other: impl Condition<T>) -> Filter<T> {
        Filter::new(statement::Filter::Or(Box::new(self.condition()), Box::new(other.condition())))
    }
}

impl<T> Condition<T> for Filter<T> {
    fn condition(self) -> statement::Filter {
        self.filter
    }
}

impl<T> Condition<T> for Eq<T> {
    fn condition(self) -> statement::Filter {
        statement::Filter::Compare(self.column, statement::Op::Eq, self.value)
    }
}

/// The rows of which `condition` is false. One that is unknown, since it compares with a NULL, stays unknown.
pub fn not<T>(condition: impl Condition<T>) -> Filter<T> {
    Filter::new(statement::Filter::Not(Box::new(condition.condition())))
}

/// What can stand in a `set`: one change, or a tuple of up to eight. Two changes of one column are refused when they run.
pub trait Changes<T> {
    fn add_to(self, cells: &mut Vec<Cell>);
}

impl<T> Changes<T> for Eq<T> {
    fn add_to(self, cells: &mut Vec<Cell>) {
        cells.push(Cell { column: self.column, value: self.value });
    }
}

impl<T> Changes<T> for SetNull<T> {
    fn add_to(self, cells: &mut Vec<Cell>) {
        cells.push(Cell { column: self.column, value: Value::Null(self.ty) });
    }
}

macro_rules! tuples {
    ($($($name:ident $at:tt),+;)*) => {$(
        impl<T, $($name: Changes<T>),+> Changes<T> for ($($name,)+) {
            fn add_to(self, cells: &mut Vec<Cell>) {
                $(self.$at.add_to(cells);)+
            }
        }
    )*};
}
tuples! {
    A 0;
    A 0, B 1;
    A 0, B 1, C 2;
    A 0, B 1, C 2, D 3;
    A 0, B 1, C 2, D 3, E 4;
    A 0, B 1, C 2, D 3, E 4, F 5;
    A 0, B 1, C 2, D 3, E 4, F 5, G 6;
    A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7;
}

// ---- Reading

/// The rows of `T` that a condition picks. `update` and `delete` take one of these, and so never a whole table.
pub struct Filtered<T> {
    filter: statement::Filter,
    of: PhantomData<fn() -> T>,
}

impl<T> Filtered<T> {
    pub(crate) fn new(filter: statement::Filter) -> Self {
        Filtered { filter, of: PhantomData }
    }
}

/// A query with an order or a limit. It can only be read.
pub struct Query<T> {
    filter: Option<statement::Filter>,
    order: Vec<statement::Order>,
    limit: Option<i64>,
    offset: Option<i64>,
    of: PhantomData<fn() -> T>,
}

/// What can be asked of a table, of the rows that a filter picks, and of a query.
pub trait QueryDsl: Sized {
    type Table: Table;
    /// What `filter` gives.
    type Filtered;

    fn query(self) -> Query<Self::Table>;

    /// Only the rows of which this holds, and what was asked before.
    fn filter(self, condition: impl Condition<Self::Table>) -> Self::Filtered;

    /// Sorts the rows. The order that is given first counts first.
    fn order(self, order: Order<Self::Table>) -> Query<Self::Table> {
        let mut query = self.query();
        query.order.push(order.order);
        query
    }

    /// At most this many rows.
    fn limit(self, rows: u32) -> Query<Self::Table> {
        let mut query = self.query();
        query.limit = Some(rows.into());
        query
    }

    /// Without the first rows.
    fn offset(self, rows: u32) -> Query<Self::Table> {
        let mut query = self.query();
        query.offset = Some(rows.into());
        query
    }

    fn load<B: Backend>(self, db: &mut B) -> Result<Vec<<Self::Table as Table>::Row>, Error> {
        let query = self.query();
        let columns = Self::Table::columns();
        let types: Vec<Type> = columns.iter().map(|column| column.ty).collect();
        let statement = Statement::Select {
            table: Self::Table::NAME,
            columns: columns.iter().map(|column| column.name).collect(),
            filter: query.filter,
            order: query.order,
            // An offset needs a limit beside it, so without one it gets the largest.
            limit: query.limit.or(query.offset.map(|_| i64::MAX)).map(Value::Int),
            offset: query.offset.map(Value::Int),
        };
        let Answer { rows, .. } = db.ask(&statement, &types)?;
        rows.iter().map(|row| row_of::<Self::Table>(row)).collect()
    }

    /// The first row, or `None` if there is none.
    fn first<B: Backend>(self, db: &mut B) -> Result<Option<<Self::Table as Table>::Row>, Error> {
        let mut query = self.query();
        query.limit = Some(query.limit.map_or(1, |rows| rows.min(1)));
        Ok(query.load(db)?.into_iter().next())
    }
}

impl<T: Table> QueryDsl for T {
    type Table = T;
    type Filtered = Filtered<T>;

    fn query(self) -> Query<T> {
        Query { filter: None, order: Vec::new(), limit: None, offset: None, of: PhantomData }
    }

    fn filter(self, condition: impl Condition<T>) -> Filtered<T> {
        Filtered::new(condition.condition())
    }
}

impl<T: Table> QueryDsl for Filtered<T> {
    type Table = T;
    type Filtered = Filtered<T>;

    fn query(self) -> Query<T> {
        Query { filter: Some(self.filter), order: Vec::new(), limit: None, offset: None, of: PhantomData }
    }

    fn filter(self, condition: impl Condition<T>) -> Filtered<T> {
        Filtered::new(both(self.filter, condition.condition()))
    }
}

impl<T: Table> QueryDsl for Query<T> {
    type Table = T;
    type Filtered = Query<T>;

    fn query(self) -> Query<T> {
        self
    }

    fn filter(mut self, condition: impl Condition<T>) -> Query<T> {
        let condition = condition.condition();
        self.filter = Some(match self.filter.take() {
            None => condition,
            Some(filter) => both(filter, condition),
        });
        self
    }
}

/// `count`, for a table and for the rows that a filter picks. A `Query` has none, since SQL counts before its limit.
pub trait Count: QueryDsl {
    fn count<B: Backend>(self, db: &mut B) -> Result<u64, Error> {
        let statement = Statement::Count { table: Self::Table::NAME, filter: self.query().filter };
        let Answer { rows, .. } = db.ask(&statement, &[Type::Int])?;
        match rows.first().map(Vec::as_slice) {
            Some([Value::Int(n)]) => u64::try_from(*n).map_err(|_| Error::Row(format!("{n} is no count"))),
            _ => Err(Error::Row("no count came back".into())),
        }
    }
}

impl<T: Table> Count for T {}
impl<T: Table> Count for Filtered<T> {}

// ---- Writing

/// A statement that changes something. Nothing happens before `execute`.
#[must_use = "nothing happens before `execute`"]
pub struct Write {
    statement: Statement,
}

impl Write {
    /// Runs it, and gives how many rows it changed.
    pub fn execute<B: Backend>(self, db: &mut B) -> Result<u64, Error> {
        db.ask(&self.statement, &[]).map(|answer| answer.changed)
    }
}

/// Makes the table, unless there is one of this name. It does not look whether that one has the same columns.
pub fn create_table<T: Table>(_: T) -> Write {
    Write { statement: Statement::CreateTable { table: T::NAME, columns: T::columns() } }
}

#[must_use = "it needs `values`"]
pub struct InsertInto<T>(PhantomData<fn() -> T>);

pub fn insert_into<T: Table>(_: T) -> InsertInto<T> {
    InsertInto(PhantomData)
}

impl<T: Table> InsertInto<T> {
    pub fn values(self, row: &T::Row) -> Write {
        let cells = T::columns().into_iter().zip(T::values(row)).map(|(column, value)| Cell { column: column.name, value });
        Write { statement: Statement::Insert { table: T::NAME, cells: cells.collect() } }
    }
}

#[must_use = "it needs `set`"]
pub struct Update<T> {
    filter: Option<statement::Filter>,
    of: PhantomData<fn() -> T>,
}

/// Changes the rows that a filter picks.
pub fn update<T: Table>(rows: Filtered<T>) -> Update<T> {
    Update { filter: Some(rows.filter), of: PhantomData }
}

/// Changes every row of the table.
pub fn update_all<T: Table>(_: T) -> Update<T> {
    Update { filter: None, of: PhantomData }
}

impl<T: Table> Update<T> {
    pub fn set(self, changes: impl Changes<T>) -> Write {
        let mut cells = Vec::new();
        changes.add_to(&mut cells);
        Write { statement: Statement::Update { table: T::NAME, cells, filter: self.filter } }
    }
}

/// Deletes the rows that a filter picks.
pub fn delete<T: Table>(rows: Filtered<T>) -> Write {
    Write { statement: Statement::Delete { table: T::NAME, filter: Some(rows.filter) } }
}

/// Deletes every row of the table.
pub fn delete_all<T: Table>(_: T) -> Write {
    Write { statement: Statement::Delete { table: T::NAME, filter: None } }
}
