// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! What the compiler refuses. A test can't hold a query that does not compile, so these ask for its cause: a type
//! that lacks a trait, or a method that is not there. No compiler is started, so the tests also run when built with Rattle.

use std::marker::PhantomData;

use super::notes;
use crate::query::{Changes, Eq, Filter, Filtered, Order, Query, SetNull, Update, Write};
use crate::statement::Scalar;
use crate::table::{checked, Column, ColumnType, ValueFor};
use crate::{Condition, Count, Find, QueryDsl};

crate::table! { struct User in users { key id: i64, name: String } }

/// Whether a type has a trait. The constant of `Look` itself comes before that of `Without`, and is there only if it has.
macro_rules! has {
    ($Type:ty, $Trait:path) => {{
        #[allow(dead_code)]
        trait Without {
            const HAS: bool = false;
        }
        #[allow(dead_code)]
        struct Look<T>(PhantomData<T>);
        impl<T> Without for Look<T> {}
        #[allow(dead_code)]
        impl<T: $Trait> Look<T> {
            const HAS: bool = true;
        }
        <Look<$Type>>::HAS
    }};
}

/// What a column of the type `V` compares with.
type Inner<V> = <V as ColumnType>::Inner;

#[test]
fn a_value_of_another_type_does_not_compile() {
    let _: fn(Column<notes::table, i64>, i64) -> Eq<notes::table> = Column::eq;
    let _: fn(Column<notes::table, String>, &'static str) -> Filter<notes::table> = Column::ne;
    let _: fn(notes::table, i64) -> Filtered<notes::table> = Find::find;
    assert!(has!(i64, ValueFor<Inner<i64>>) && has!(i32, ValueFor<Inner<i64>>) && has!(u32, ValueFor<Inner<i64>>));
    assert!(has!(&'static str, ValueFor<Inner<String>>) && has!(String, ValueFor<Inner<String>>) && has!(bool, ValueFor<Inner<bool>>));
    assert!(!has!(&'static str, ValueFor<Inner<i64>>));
    assert!(!has!(bool, ValueFor<Inner<i64>>));
    assert!(!has!(i64, ValueFor<Inner<String>>));
    assert!(!has!(bool, ValueFor<Inner<String>>));
    assert!(!has!(i64, ValueFor<Inner<bool>>));
}

#[test]
fn a_column_of_another_table_does_not_compile() {
    let _: fn(notes::table, Order<notes::table>) -> Query<notes::table> = QueryDsl::order;
    assert!(has!(Eq<notes::table>, Condition<notes::table>) && has!(Filter<notes::table>, Condition<notes::table>));
    assert!(!has!(Eq<users::table>, Condition<notes::table>));
    assert!(!has!(Filter<users::table>, Condition<notes::table>));
    assert!(!has!(Order<users::table>, Into<Order<notes::table>>));
    assert!(has!((Eq<notes::table>, SetNull<notes::table>), Changes<notes::table>));
    assert!(!has!(Eq<users::table>, Changes<notes::table>));
    assert!(!has!(SetNull<users::table>, Changes<notes::table>));
    assert!(!has!((Eq<notes::table>, Eq<users::table>), Changes<notes::table>));
}

/// What a method gives that a column does not have.
#[derive(Debug, PartialEq)]
struct Absent;

/// The method of a type itself comes before that of a trait, so these answer only where the column has none.
trait Fallback: Sized {
    fn is_null(self) -> Absent {
        Absent
    }

    fn is_not_null(self) -> Absent {
        Absent
    }

    fn set_null(self) -> Absent {
        Absent
    }
}

impl<T, V> Fallback for Column<T, V> {}

trait Given {
    const ABSENT: bool = false;

    fn is_absent(&self) -> bool {
        Self::ABSENT
    }
}

impl Given for Absent {
    const ABSENT: bool = true;
}

impl<T> Given for Filter<T> {}
impl<T> Given for SetNull<T> {}

#[test]
fn null_where_there_is_none_does_not_compile() {
    assert!(!notes::folder.is_null().is_absent() && !notes::folder.is_not_null().is_absent() && !notes::folder.set_null().is_absent());
    assert!(notes::body.is_null().is_absent() && notes::owner_id.is_null().is_absent() && notes::pinned.is_null().is_absent());
    assert!(notes::body.is_not_null().is_absent());
    assert!(notes::body.set_null().is_absent());
    // A key is never NULL, and neither is what a column compares with: that is never true in SQL.
    assert!(has!(i64, Scalar) && !has!(Option<i64>, Scalar));
    assert!(!has!(Option<String>, ValueFor<Inner<Option<String>>>));
}

#[test]
fn changing_a_whole_table_by_accident_does_not_compile() {
    let _: fn(Filtered<notes::table>) -> Update<notes::table> = crate::update;
    let _: fn(Filtered<notes::table>) -> Write = crate::delete;
    assert!(!has!(notes::table, Into<Filtered<notes::table>>));
    // A limit would be lost.
    assert!(!has!(Query<notes::table>, Into<Filtered<notes::table>>));
    assert!(has!(notes::table, Count) && has!(Filtered<notes::table>, Count) && !has!(Query<notes::table>, Count));
}

/// `table!` makes its columns with this in a `const`, where a panic is an error of the compiler.
#[test]
#[should_panic]
fn a_column_with_a_name_that_sql_reserves_does_not_compile() {
    let _ = Column::<notes::table, i64>::new("group");
}

/// `table!` asks this of the name of the table, in a `const` too.
#[test]
#[should_panic]
fn a_table_with_a_name_that_sql_reserves_does_not_compile() {
    let _ = checked("order");
}

/// The struct of an app is seldom `pub`. Each way to say who sees it has to work, and so do comments and attributes.
mod seen {
    crate::table! { #[derive(Clone)] struct Own in owns { /** The key. */ key id: i64, name: String } }
    crate::table! { pub(crate) struct Ours in ours { key id: i64, #[allow(unused)] name: String } }
    crate::table! { /** A row. */ pub struct All in alls { /** The key. */ key id: i64, /** Its name. */ name: String, } }
    pub mod inner {
        crate::table! { pub(super) struct Above in aboves { key id: i64, name: String } }
    }

    pub fn own() -> i64 {
        let own = Own { id: 1, name: "x".into() };
        let _ = (owns::table, owns::id, inner::aboves::table, inner::aboves::name);
        own.clone().id + inner::Above { id: 2, name: own.name }.id
    }
}

#[test]
fn a_table_is_as_visible_as_its_struct_says() {
    assert_eq!(seen::own(), 3);
    let _ = (seen::ours::table.find(1), seen::ours::name.eq("x"), seen::alls::table.find(1), seen::alls::name.eq("x"));
    assert_eq!(seen::Ours { id: 1, name: String::new() }.id, seen::All { id: 1, name: String::new() }.id);
}
