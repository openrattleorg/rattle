// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! `table!`, and what it makes: a struct for a row, and a typed value for each
//! column.

use std::marker::PhantomData;

use crate::backend::Error;
use crate::query::{Eq, Filter, Filtered, Order, SetNull};
use crate::statement::{self, Field, Fields, Op, Scalar, Value};

/// The type of a struct's field, with what a condition on its column compares with: the type itself, or for an
/// `Option<T>` a `T`, since `= NULL` is never true in SQL.
pub trait ColumnType: Field {
    type Inner: Scalar;
}

impl ColumnType for bool {
    type Inner = bool;
}

impl ColumnType for i64 {
    type Inner = i64;
}

impl ColumnType for String {
    type Inner = String;
}

impl<T: Scalar> ColumnType for Option<T> {
    type Inner = T;
}

/// What can be compared with a column that holds an `S`, or be put in it. It is not `Into`, since a `bool` is an
/// `Into<i64>`: `owner_id.eq(true)` would compile, and ask for the owner 1.
pub trait ValueFor<S: Scalar> {
    fn to_scalar(self) -> S;
}

macro_rules! values_for {
    ($($Column:ty: $($Given:ty),+;)*) => {$($(
        impl ValueFor<$Column> for $Given {
            fn to_scalar(self) -> $Column {
                self.into()
            }
        }
    )+)*};
}
values_for! {
    bool: bool;
    i64: i64, i32, i16, i8, u32, u16, u8;
    String: String, &String, &str;
}

/// A table: `table!` makes one, as `notes::table`.
pub trait Table: Copy {
    type Row;
    /// The type of the key. An `Option` is none: a key is never NULL.
    type Key: Scalar;
    const NAME: &'static str;
    const KEY: &'static str;
    fn columns() -> Vec<statement::Column>;
    fn values(row: &Self::Row) -> Vec<Value>;
    /// `None` if the values are not those of a row.
    fn row(values: &[Value]) -> Option<Self::Row>;
}

pub(crate) fn row_of<T: Table>(values: &[Value]) -> Result<T::Row, Error> {
    T::row(values).ok_or_else(|| Error::Row(format!("{values:?} is no row of {}", T::NAME)))
}

/// `values` as fields, whose types say which.
pub fn fields_of<F: Fields>(values: &[Value]) -> Option<F> {
    F::take(values, 0)
}

/// `fields` as values.
pub fn values_of<F: Fields>(fields: &F) -> Vec<Value> {
    let mut values = Vec::new();
    fields.put(&mut values);
    values
}

/// A column of the table `T` that holds a `V`: `table!` makes them, as `notes::body`.
pub struct Column<T, V> {
    name: &'static str,
    of: PhantomData<fn() -> (T, V)>,
}

impl<T, V> Clone for Column<T, V> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T, V> Copy for Column<T, V> {}

impl<T, V> Column<T, V> {
    /// For `table!`. Nothing checks here that the table has this column.
    #[doc(hidden)]
    pub const fn new(name: &'static str) -> Self {
        Column { name: checked(name), of: PhantomData }
    }
}

impl<T, V: ColumnType> Column<T, V> {
    /// The column is this value. In `set`, the column gets it.
    pub fn eq(self, value: impl ValueFor<V::Inner>) -> Eq<T> {
        Eq::new(self.name, value.to_scalar().to_value())
    }

    pub fn ne(self, value: impl ValueFor<V::Inner>) -> Filter<T> {
        self.compare(Op::Ne, value.to_scalar())
    }

    pub fn lt(self, value: impl ValueFor<V::Inner>) -> Filter<T> {
        self.compare(Op::Lt, value.to_scalar())
    }

    pub fn le(self, value: impl ValueFor<V::Inner>) -> Filter<T> {
        self.compare(Op::Le, value.to_scalar())
    }

    pub fn gt(self, value: impl ValueFor<V::Inner>) -> Filter<T> {
        self.compare(Op::Gt, value.to_scalar())
    }

    pub fn ge(self, value: impl ValueFor<V::Inner>) -> Filter<T> {
        self.compare(Op::Ge, value.to_scalar())
    }

    fn compare(self, op: Op, value: V::Inner) -> Filter<T> {
        Filter::new(statement::Filter::Compare(self.name, op, value.to_value()))
    }

    /// The smallest first, and NULL before all.
    pub fn asc(self) -> Order<T> {
        Order::new(self.name, false)
    }

    /// The largest first, and NULL after all.
    pub fn desc(self) -> Order<T> {
        Order::new(self.name, true)
    }
}

impl<T, V: Scalar> Column<T, Option<V>> {
    pub fn is_null(self) -> Filter<T> {
        Filter::new(statement::Filter::IsNull(self.name))
    }

    pub fn is_not_null(self) -> Filter<T> {
        Filter::new(statement::Filter::Not(Box::new(statement::Filter::IsNull(self.name))))
    }

    /// In `set`, the column becomes NULL.
    pub fn set_null(self) -> SetNull<T> {
        SetNull::new(self.name, V::ty())
    }
}

/// `notes::table.find(1)`: the row with this key.
pub trait Find: Table {
    fn find(self, key: impl ValueFor<Self::Key>) -> Filtered<Self> {
        Filtered::new(statement::Filter::Compare(Self::KEY, Op::Eq, key.to_scalar().to_value()))
    }
}

impl<T: Table> Find for T {}

/// Whether `name` can name a table or a column, for `table!` to ask while the program compiles. It is `statement::is_name`,
/// which is proved but can't run then, and a test compares the two.
pub const fn is_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > 63 || bytes[0].is_ascii_digit() {
        return false;
    }
    let mut i = 0;
    while i < bytes.len() {
        if !(bytes[i].is_ascii_lowercase() || bytes[i].is_ascii_digit() || bytes[i] == b'_') {
            return false;
        }
        i += 1;
    }
    let mut word = 0;
    while word < statement::RESERVED.len() {
        if same(statement::RESERVED[word].as_bytes(), bytes) {
            return false;
        }
        word += 1;
    }
    true
}

/// `name`, if it can name a table or a column. `table!` calls this in a `const`, so a panic here is an error of the compiler.
#[doc(hidden)]
pub const fn checked(name: &'static str) -> &'static str {
    assert!(is_name(name), "a table or a column can't have this name: SQL reserves it, or it is not in small letters");
    name
}

const fn same(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// Declares a table: the struct of its rows, and a module named like the table with its columns.
///
/// ```text
/// orm::table! {
///     #[derive(Clone, Debug, PartialEq)]
///     pub struct Note in notes {
///         key id: i64,
///         body: String,
///         folder: Option<String>,
///     }
/// }
/// ```
///
/// The key comes first. An `Option` may be NULL, and nothing else may. The module has `notes::table`, and
/// `notes::id`, `notes::body` and `notes::folder`. The struct and the module are as visible as the struct is said to
/// be, and the fields are `pub`.
#[macro_export]
macro_rules! table {
    // The module is one level below the struct, so the same visibility has another name in it. It has to be the same:
    // a type that is seen from further than the struct can't have it as its row.
    ($(#[$meta:meta])* struct $($rest:tt)*) => {
        $crate::table!(@declare [$(#[$meta])*] [,] [pub(super),] $($rest)*);
    };
    ($(#[$meta:meta])* pub(super) struct $($rest:tt)*) => {
        $crate::table!(@declare [$(#[$meta])*] [pub(super),] [pub(in super::super),] $($rest)*);
    };
    ($(#[$meta:meta])* pub(crate) struct $($rest:tt)*) => {
        $crate::table!(@declare [$(#[$meta])*] [pub(crate),] [pub(crate),] $($rest)*);
    };
    ($(#[$meta:meta])* pub struct $($rest:tt)*) => {
        $crate::table!(@declare [$(#[$meta])*] [pub,] [pub,] $($rest)*);
    };

    (
        @declare [$($meta:tt)*] [$vis:vis,] [$inner:vis,] $Row:ident in $table:ident {
            $(#[$about_key:meta])* key $key:ident : $Key:ty
            $(, $(#[$about:meta])* $field:ident : $Type:ty)* $(,)?
        }
    ) => {
        $($meta)*
        $vis struct $Row {
            $(#[$about_key])*
            pub $key: $Key,
            $($(#[$about])* pub $field: $Type,)*
        }

        #[allow(non_camel_case_types, non_upper_case_globals, dead_code, missing_docs)]
        $vis mod $table {
            // For the types of the fields.
            #[allow(unused_imports)]
            use super::*;

            const _: &str = $crate::table::checked(stringify!($table));

            #[derive(Clone, Copy, Debug)]
            $inner struct table;

            $inner const $key: $crate::table::Column<table, $Key> = $crate::table::Column::new(stringify!($key));
            $($inner const $field: $crate::table::Column<table, $Type> = $crate::table::Column::new(stringify!($field));)*
        }

        // Beside the module and not in it: a struct inside a function has no path that the module could name it by.
        // A name that is bound here starts with `orm_`, since a column of the same name, where its constant is in
        // scope, would stand in its place.
        impl $crate::Table for $table::table {
            type Row = $Row;
            type Key = $Key;
            const NAME: &'static str = stringify!($table);
            const KEY: &'static str = stringify!($key);

            fn columns() -> Vec<$crate::statement::Column> {
                vec![
                    $crate::statement::Column {
                        name: stringify!($key),
                        ty: <$Key as $crate::statement::Field>::column_type(),
                        key: true,
                        nullable: false,
                    },
                    $($crate::statement::Column {
                        name: stringify!($field),
                        ty: <$Type as $crate::statement::Field>::column_type(),
                        key: false,
                        nullable: <$Type as $crate::statement::Field>::nullable(),
                    },)*
                ]
            }

            fn values(orm_row: &$Row) -> Vec<$crate::statement::Value> {
                $crate::table::values_of(&$crate::table!(@fields orm_row $key $($field)*))
            }

            fn row(orm_values: &[$crate::statement::Value]) -> Option<$Row> {
                let orm_fields: $crate::table!(@types $Key $(, $Type)*) = $crate::table::fields_of(orm_values)?;
                Some($crate::table!(@row $Row, orm_fields, [] $key $($field)*))
            }
        }
    };

    // The fields of a row as pairs in pairs, `(a, (b, ()))`, and the type of that.
    (@fields $row:ident) => { () };
    (@fields $row:ident $field:ident $($later:ident)*) => {
        (::core::clone::Clone::clone(&$row.$field), $crate::table!(@fields $row $($later)*))
    };
    (@types) => { () };
    (@types $Type:ty $(, $Later:ty)*) => { ($Type, $crate::table!(@types $($Later),*)) };

    // The row from its fields, one pair at a time.
    (@row $Row:ident, $fields:expr, [$($done:tt)*]) => {{
        let () = $fields;
        $Row { $($done)* }
    }};
    (@row $Row:ident, $fields:expr, [$($done:tt)*] $field:ident $($later:ident)*) => {{
        let (orm_head, orm_tail) = $fields;
        $crate::table!(@row $Row, orm_tail, [$($done)* $field: orm_head,] $($later)*)
    }};
}
