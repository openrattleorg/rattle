// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! A statement, as plain data, to the text of its SQL and the values that go beside it, and the fields of a row to its
//! values and back. `src/sql.rt` is the same text with contracts, which Rattle proves (README.md).

// BEGIN src/sql.rt, without its clauses. The test `proved::text_is_that_of_sql_rt` checks it.
/// What a column holds.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Bool,
    Int,
    Text,
}

/// A value of a row, or one to compare with.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A NULL in a column that holds this: some databases ask for the type of every value.
    Null(Type),
    Bool(bool),
    Int(i64),
    Text(String),
}

/// How a column is compared with a value.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

/// A condition on a row.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum Filter {
    Compare(&'static str, Op, Value),
    IsNull(&'static str),
    Not(Box<Filter>),
    And(Box<Filter>, Box<Filter>),
    Or(Box<Filter>, Box<Filter>),
}

/// A column to sort by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub column: &'static str,
    pub descending: bool,
}

/// A column, and the value it gets.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub column: &'static str,
    pub value: Value,
}

/// A column of a new table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Column {
    pub name: &'static str,
    pub ty: Type,
    /// The primary key. It is never NULL.
    pub key: bool,
    pub nullable: bool,
}

/// One statement on one table.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum Statement {
    CreateTable { table: &'static str, columns: Vec<Column> },
    Insert { table: &'static str, cells: Vec<Cell> },
    Select {
        table: &'static str,
        columns: Vec<&'static str>,
        filter: Option<Filter>,
        order: Vec<Order>,
        limit: Option<Value>,
        offset: Option<Value>,
    },
    Count { table: &'static str, filter: Option<Filter> },
    Update { table: &'static str, cells: Vec<Cell>, filter: Option<Filter> },
    Delete { table: &'static str, filter: Option<Filter> },
}

/// How a name stands in the SQL of a database.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Names {
    /// As it is. Only for a database that keeps no word for itself beyond those that `is_name` refuses: it would read
    /// a column named like one of its own words as something else.
    Plain,
    /// `"name"`, as in standard SQL.
    Quotes,
    /// `` `name` ``, as in MySQL and GoogleSQL.
    Backticks,
}

/// How the place of a value stands in the SQL of a database.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Places {
    /// `?` for each, in the order of the values.
    Question,
    /// `$1`, `$2` and so on.
    Dollar,
    /// `:1`, `:2` and so on.
    Colon,
    /// `@p1`, `@p2` and so on: parameters with a name, `p` and the number of the value.
    At,
}

/// What differs between databases in the SQL that `write` gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dialect {
    pub names: Names,
    pub places: Places,
    /// The database sorts NULL last, so it is told to sort it first.
    pub orders_nulls: bool,
    /// The database refuses an `UPDATE` or a `DELETE` of a whole table that has no `WHERE`, so it gets `WHERE TRUE`.
    pub needs_where: bool,
    /// The database's own name for the type of a `Type::Bool`, such as `BOOLEAN` or `NUMBER(1)`: `is_type`
    /// says what can stand here. A database without one keeps 0 and 1 in its `INTEGER`.
    pub bool_type: &'static str,
    /// The same for a `Type::Int`, which has 64 bits.
    pub int_type: &'static str,
    /// The same for a `Type::Text`.
    pub text_type: &'static str,
}

/// The text of a statement, and its values: the first is for the first placeholder.
#[derive(Clone, Debug, PartialEq)]
pub struct Sql<'a> {
    pub text: String,
    pub values: Vec<&'a Value>,
}

/// How deep the conditions of a filter may nest.
pub const MOST_LEVELS: usize = 30;

/// The words that no table and no column can have as a name, since SQL keeps them for itself.
pub const RESERVED: [&str; 36] = [
    "and", "as", "asc", "begin", "by", "commit", "create", "delete", "desc", "drop", "exists", "from", "group",
    "having", "if", "inner", "insert", "into", "is", "join", "key", "limit", "not", "null", "offset", "on",
    "or", "order", "primary", "rollback", "select", "set", "table", "update", "values", "where",
];

// ---- Which statements can be asked

fn same(a: &[u8], b: &[u8]) -> bool {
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

/// Whether `name` is a word that SQL keeps for itself.
fn is_reserved(name: &str) -> bool {
    for word in RESERVED.iter() {
        if same(word.as_bytes(), name.as_bytes()) {
            return true;
        }
    }
    false
}

/// Whether `word` is one that a statement of `write` has, and so is read as that and not as a type.
fn is_keyword(word: &[u8]) -> bool {
    let words = [
        "AND", "ASC", "BY", "COUNT", "DELETE", "DESC", "FIRST", "FROM", "INSERT", "INTO", "IS", "LAST", "LIMIT",
        "NOT", "NULL", "NULLS", "OFFSET", "OR", "ORDER", "SELECT", "SET", "UPDATE", "VALUES", "WHERE", "CREATE",
        "EXISTS", "IF", "KEY", "PRIMARY", "TABLE", "TRUE",
    ];
    for keyword in words.iter() {
        if same(keyword.as_bytes(), word) {
            return true;
        }
    }
    false
}

fn is_capital(b: u8) -> bool {
    (b >= b'A') & (b <= b'Z')
}

fn in_word(b: u8) -> bool {
    is_capital(b) | ((b >= b'0') & (b <= b'9'))
}

/// What follows the `(` of a type's size, such as `255)`.
fn is_size(text: &[u8]) -> bool {
    let Some((b, later)) = text.split_first() else { return false };
    if later.is_empty() { *b == b')' } else { in_word(*b) && is_size(later) }
}

/// What follows the first letter of a type: more of its name, and then a size or nothing.
fn ends_type(text: &[u8]) -> bool {
    let Some((b, later)) = text.split_first() else { return true };
    if in_word(*b) { ends_type(later) } else { *b == b'(' && is_size(later) }
}

/// How many bytes of a type are before its size.
fn name_of_type(text: &[u8]) -> usize {
    let Some((b, later)) = text.split_first() else { return 0 };
    if *b == b'(' { 0 } else { 1 + name_of_type(later) }
}

/// Whether `text` can be the name of a type in `Dialect`: capitals and digits, not first a digit, and no word that a
/// statement has. A size may follow in brackets, as in `STRING(MAX)`.
pub fn is_type(text: &str) -> bool {
    let bytes = text.as_bytes();
    let Some((b, later)) = bytes.split_first() else { return false };
    is_capital(*b) && ends_type(later) && !is_keyword(&bytes[..name_of_type(bytes)])
}

fn starts_name(b: u8) -> bool {
    ((b >= b'a') & (b <= b'z')) | (b == b'_')
}

fn in_name(b: u8) -> bool {
    starts_name(b) | ((b >= b'0') & (b <= b'9'))
}

fn is_plain(name: &[u8]) -> bool {
    if name.is_empty() || !starts_name(name[0]) {
        return false;
    }
    for b in name {
        if !in_name(*b) {
            return false;
        }
    }
    true
}

/// Whether `name` can name a table or a column: small letters, digits and `_`, not first a digit, at most 63 bytes,
/// and no word of SQL.
pub fn is_name(name: &str) -> bool {
    is_plain(name.as_bytes()) && name.len() <= 63 && !is_reserved(name)
}

fn are_names(columns: &[&'static str]) -> bool {
    for column in columns {
        if !is_name(column) {
            return false;
        }
    }
    true
}

fn sql_type(dialect: Dialect, ty: Type) -> &'static str {
    match ty {
        Type::Bool => dialect.bool_type,
        Type::Int => dialect.int_type,
        Type::Text => dialect.text_type,
    }
}

fn are_columns(dialect: Dialect, columns: &[Column]) -> bool {
    for column in columns {
        if !is_name(column.name) || !is_type(sql_type(dialect, column.ty)) {
            return false;
        }
    }
    true
}

fn are_cells(cells: &[Cell]) -> bool {
    for cell in cells {
        if !is_name(cell.column) {
            return false;
        }
    }
    true
}

fn has_column(cells: &[Cell], column: &str) -> bool {
    for cell in cells {
        if same(cell.column.as_bytes(), column.as_bytes()) {
            return true;
        }
    }
    false
}

/// Whether no column gets two values: a database refuses that, or keeps one of them.
fn are_different(cells: &[Cell]) -> bool {
    let mut rest = cells;
    while let Some((cell, later)) = rest.split_first() {
        if has_column(later, cell.column) {
            return false;
        }
        rest = later;
    }
    true
}

fn are_orders(order: &[Order]) -> bool {
    for item in order {
        if !is_name(item.column) {
            return false;
        }
    }
    true
}

fn fits(filter: &Filter, levels: usize) -> bool {
    if levels == 0 {
        return false;
    }
    match filter {
        Filter::Compare(column, _, _) => is_name(column),
        Filter::IsNull(column) => is_name(column),
        Filter::Not(a) => fits(a, levels - 1),
        Filter::And(a, b) => fits(a, levels - 1) && fits(b, levels - 1),
        Filter::Or(a, b) => fits(a, levels - 1) && fits(b, levels - 1),
    }
}

fn filter_fits(filter: &Option<Filter>) -> bool {
    match filter {
        None => true,
        Some(filter) => fits(filter, MOST_LEVELS),
    }
}

/// An `OFFSET` stands only after a `LIMIT`: some databases know no other.
fn is_window(limit: &Option<Value>, offset: &Option<Value>) -> bool {
    match (limit, offset) {
        (None, Some(_)) => false,
        _ => true,
    }
}

/// Whether `write` can write this statement: its names are names, it has a column and gives none two values, its filter
/// is not too deep, an offset comes with a limit, and the dialect has a type for each column of a new table.
pub fn can_ask(dialect: Dialect, statement: &Statement) -> bool {
    match statement {
        Statement::CreateTable { table, columns } => {
            is_name(table) && !columns.is_empty() && are_columns(dialect, columns)
        }
        Statement::Insert { table, cells } => {
            is_name(table) && !cells.is_empty() && are_cells(cells) && are_different(cells)
        }
        Statement::Select { table, columns, filter, order, limit, offset } => {
            is_name(table)
                && !columns.is_empty()
                && are_names(columns)
                && filter_fits(filter)
                && are_orders(order)
                && is_window(limit, offset)
        }
        Statement::Count { table, filter } => is_name(table) && filter_fits(filter),
        Statement::Update { table, cells, filter } => {
            is_name(table) && !cells.is_empty() && are_cells(cells) && are_different(cells) && filter_fits(filter)
        }
        Statement::Delete { table, filter } => is_name(table) && filter_fits(filter),
    }
}

// ---- The parts of the text

fn name(dialect: Dialect, name: &str, out: &mut String) {
    match dialect.names {
        Names::Plain => out.push_str(name),
        Names::Quotes => {
            out.push_str("\"");
            out.push_str(name);
            out.push_str("\"");
        }
        Names::Backticks => {
            out.push_str("`");
            out.push_str(name);
            out.push_str("`");
        }
    }
}

/// The place of a value: the one with this number, counted from 1.
fn mark(dialect: Dialect, number: usize, out: &mut String) {
    match dialect.places {
        Places::Question => {
            out.push_str("?");
            return;
        }
        Places::Dollar => out.push_str("$"),
        Places::Colon => out.push_str(":"),
        Places::At => out.push_str("@p"),
    }
    out.push_str(&number.to_string());
}

fn comparison(op: Op, out: &mut String) {
    match op {
        Op::Eq => out.push_str(" = "),
        Op::Ne => out.push_str(" <> "),
        Op::Lt => out.push_str(" < "),
        Op::Le => out.push_str(" <= "),
        Op::Gt => out.push_str(" > "),
        Op::Ge => out.push_str(" >= "),
    }
}

/// Keeps `value` for later, and writes its place.
fn value<'a>(dialect: Dialect, value: &'a Value, out: &mut String, values: &mut Vec<&'a Value>) {
    values.push(value);
    mark(dialect, values.len(), out);
}

fn condition<'a>(dialect: Dialect, filter: &'a Filter, out: &mut String, values: &mut Vec<&'a Value>) {
    match filter {
        Filter::Compare(column, op, compared) => {
            name(dialect, column, out);
            comparison(*op, out);
            value(dialect, compared, out, values);
        }
        Filter::IsNull(column) => {
            name(dialect, column, out);
            out.push_str(" IS NULL");
        }
        Filter::Not(a) => {
            out.push_str("(NOT ");
            condition(dialect, a, out, values);
            out.push_str(")");
        }
        Filter::And(a, b) => {
            out.push_str("(");
            condition(dialect, a, out, values);
            out.push_str(" AND ");
            condition(dialect, b, out, values);
            out.push_str(")");
        }
        Filter::Or(a, b) => {
            out.push_str("(");
            condition(dialect, a, out, values);
            out.push_str(" OR ");
            condition(dialect, b, out, values);
            out.push_str(")");
        }
    }
}

fn where_filter<'a>(dialect: Dialect, filter: &'a Option<Filter>, out: &mut String, values: &mut Vec<&'a Value>) {
    if let Some(filter) = filter {
        out.push_str(" WHERE ");
        condition(dialect, filter, out, values);
    }
}

/// The rows that an `UPDATE` or a `DELETE` is about.
fn where_changed<'a>(dialect: Dialect, filter: &'a Option<Filter>, out: &mut String, values: &mut Vec<&'a Value>) {
    if filter.is_none() && dialect.needs_where {
        out.push_str(" WHERE TRUE");
    } else {
        where_filter(dialect, filter, out, values);
    }
}

/// `, `, unless nothing comes before.
fn separate(comma: bool, out: &mut String) {
    if comma {
        out.push_str(", ");
    }
}

fn names(dialect: Dialect, columns: &[&'static str], out: &mut String) {
    let mut comma = false;
    for column in columns {
        separate(comma, out);
        name(dialect, column, out);
        comma = true;
    }
}

fn cell_names(dialect: Dialect, cells: &[Cell], out: &mut String) {
    let mut comma = false;
    for cell in cells {
        separate(comma, out);
        name(dialect, cell.column, out);
        comma = true;
    }
}

fn cell_values<'a>(dialect: Dialect, cells: &'a [Cell], out: &mut String, values: &mut Vec<&'a Value>) {
    let mut comma = false;
    for cell in cells {
        separate(comma, out);
        value(dialect, &cell.value, out, values);
        comma = true;
    }
}

fn changes<'a>(dialect: Dialect, cells: &'a [Cell], out: &mut String, values: &mut Vec<&'a Value>) {
    let mut comma = false;
    for cell in cells {
        separate(comma, out);
        name(dialect, cell.column, out);
        out.push_str(" = ");
        value(dialect, &cell.value, out, values);
        comma = true;
    }
}

fn direction(dialect: Dialect, descending: bool, out: &mut String) {
    if descending {
        out.push_str(" DESC");
        if dialect.orders_nulls {
            out.push_str(" NULLS LAST");
        }
    } else {
        out.push_str(" ASC");
        if dialect.orders_nulls {
            out.push_str(" NULLS FIRST");
        }
    }
}

fn order_by(dialect: Dialect, order: &[Order], out: &mut String) {
    let mut comma = false;
    for item in order {
        if comma {
            out.push_str(", ");
        } else {
            out.push_str(" ORDER BY ");
        }
        name(dialect, item.column, out);
        direction(dialect, item.descending, out);
        comma = true;
    }
}

/// `word` and the place of a value, if there is one.
fn optional<'a>(dialect: Dialect, word: &str, given: &'a Option<Value>, out: &mut String, values: &mut Vec<&'a Value>) {
    if let Some(given) = given {
        out.push_str(word);
        value(dialect, given, out, values);
    }
}

fn rule(key: bool, nullable: bool, out: &mut String) {
    if key {
        out.push_str(" PRIMARY KEY");
    } else if !nullable {
        out.push_str(" NOT NULL");
    }
}

fn columns_of_table(dialect: Dialect, columns: &[Column], out: &mut String) {
    let mut comma = false;
    for column in columns {
        separate(comma, out);
        name(dialect, column.name, out);
        out.push_str(" ");
        out.push_str(sql_type(dialect, column.ty));
        rule(column.key, column.nullable, out);
        comma = true;
    }
}

// ---- Each kind of statement, into a text and values that are empty

fn create_table(dialect: Dialect, table: &str, columns: &[Column], out: &mut String) {
    out.push_str("CREATE TABLE IF NOT EXISTS ");
    name(dialect, table, out);
    out.push_str(" (");
    columns_of_table(dialect, columns, out);
    out.push_str(")");
}

fn insert<'a>(dialect: Dialect, table: &str, cells: &'a [Cell], out: &mut String, values: &mut Vec<&'a Value>) {
    out.push_str("INSERT INTO ");
    name(dialect, table, out);
    out.push_str(" (");
    cell_names(dialect, cells, out);
    out.push_str(") VALUES (");
    cell_values(dialect, cells, out, values);
    out.push_str(")");
}

/// The part of a SELECT before its LIMIT.
fn select_rows<'a>(dialect: Dialect, table: &str, columns: &[&'static str], filter: &'a Option<Filter>, order: &[Order], out: &mut String, values: &mut Vec<&'a Value>) {
    out.push_str("SELECT ");
    names(dialect, columns, out);
    out.push_str(" FROM ");
    name(dialect, table, out);
    where_filter(dialect, filter, out, values);
    order_by(dialect, order, out);
}

fn count<'a>(dialect: Dialect, table: &str, filter: &'a Option<Filter>, out: &mut String, values: &mut Vec<&'a Value>) {
    out.push_str("SELECT COUNT(*) FROM ");
    name(dialect, table, out);
    where_filter(dialect, filter, out, values);
}

fn update<'a>(dialect: Dialect, table: &str, cells: &'a [Cell], filter: &'a Option<Filter>, out: &mut String, values: &mut Vec<&'a Value>) {
    out.push_str("UPDATE ");
    name(dialect, table, out);
    out.push_str(" SET ");
    changes(dialect, cells, out, values);
    where_changed(dialect, filter, out, values);
}

fn delete<'a>(dialect: Dialect, table: &str, filter: &'a Option<Filter>, out: &mut String, values: &mut Vec<&'a Value>) {
    out.push_str("DELETE FROM ");
    name(dialect, table, out);
    where_changed(dialect, filter, out, values);
}

fn request<'a>(dialect: Dialect, statement: &'a Statement, out: &mut String, values: &mut Vec<&'a Value>) {
    match statement {
        Statement::CreateTable { table, columns } => create_table(dialect, table, columns, out),
        Statement::Insert { table, cells } => insert(dialect, table, cells, out, values),
        Statement::Select { table, columns, filter, order, limit, offset } => {
            select_rows(dialect, table, columns, filter, order, out, values);
            optional(dialect, " LIMIT ", limit, out, values);
            optional(dialect, " OFFSET ", offset, out, values);
        }
        Statement::Count { table, filter } => count(dialect, table, filter, out, values),
        Statement::Update { table, cells, filter } => update(dialect, table, cells, filter, out, values),
        Statement::Delete { table, filter } => delete(dialect, table, filter, out, values),
    }
}

/// The SQL of `statement`, or `None` for one that `can_ask` refuses.
pub fn write<'a>(dialect: Dialect, statement: &'a Statement) -> Option<Sql<'a>> {
    if !can_ask(dialect, statement) {
        return None;
    }
    let mut text = String::new();
    let mut values = Vec::new();
    request(dialect, statement, &mut text, &mut values);
    Some(Sql { text, values })
}

// ---- Rows: a tuple of fields to its values, and back

/// A type of values that are never NULL.
pub trait Scalar: Sized {
    /// What a column of these holds.
    fn ty() -> Type;

    fn to_value(&self) -> Value;

    /// `None` for a value of another type.
    fn from_value(value: &Value) -> Option<Self>;
}

impl Scalar for bool {
    fn ty() -> Type {
        Type::Bool
    }

    fn to_value(&self) -> Value {
        Value::Bool(*self)
    }

    fn from_value(value: &Value) -> Option<bool> {
        match value {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

impl Scalar for i64 {
    fn ty() -> Type {
        Type::Int
    }

    fn to_value(&self) -> Value {
        Value::Int(*self)
    }

    fn from_value(value: &Value) -> Option<i64> {
        match value {
            Value::Int(n) => Some(*n),
            _ => None,
        }
    }
}

impl Scalar for String {
    fn ty() -> Type {
        Type::Text
    }

    fn to_value(&self) -> Value {
        Value::Text(self.clone())
    }

    fn from_value(value: &Value) -> Option<String> {
        match value {
            Value::Text(text) => Some(text.clone()),
            _ => None,
        }
    }
}

fn same_type(a: Type, b: Type) -> bool {
    match (a, b) {
        (Type::Bool, Type::Bool) => true,
        (Type::Int, Type::Int) => true,
        (Type::Text, Type::Text) => true,
        _ => false,
    }
}

/// The type of a struct's field: a scalar, or an `Option` of one, whose `None` is NULL.
pub trait Field: Sized {
    fn column_type() -> Type;

    fn nullable() -> bool;

    fn write(&self) -> Value;

    /// `None` for a value that such a column does not hold.
    fn read(value: &Value) -> Option<Self>;
}

impl Field for bool {
    fn column_type() -> Type {
        <bool as Scalar>::ty()
    }

    fn nullable() -> bool {
        false
    }

    fn write(&self) -> Value {
        self.to_value()
    }

    fn read(value: &Value) -> Option<bool> {
        <bool as Scalar>::from_value(value)
    }
}

impl Field for i64 {
    fn column_type() -> Type {
        <i64 as Scalar>::ty()
    }

    fn nullable() -> bool {
        false
    }

    fn write(&self) -> Value {
        self.to_value()
    }

    fn read(value: &Value) -> Option<i64> {
        <i64 as Scalar>::from_value(value)
    }
}

impl Field for String {
    fn column_type() -> Type {
        <String as Scalar>::ty()
    }

    fn nullable() -> bool {
        false
    }

    fn write(&self) -> Value {
        self.to_value()
    }

    fn read(value: &Value) -> Option<String> {
        <String as Scalar>::from_value(value)
    }
}

impl<T: Scalar> Field for Option<T> {
    fn column_type() -> Type {
        T::ty()
    }

    fn nullable() -> bool {
        true
    }

    fn write(&self) -> Value {
        match self {
            None => Value::Null(T::ty()),
            Some(inner) => inner.to_value(),
        }
    }

    fn read(value: &Value) -> Option<Option<T>> {
        if let Value::Null(ty) = value {
            return if same_type(*ty, T::ty()) { Some(None) } else { None };
        }
        match T::from_value(value) {
            Some(inner) => Some(Some(inner)),
            None => None,
        }
    }
}

/// The fields of a row, as pairs in pairs: `(a, (b, (c, ())))`.
pub trait Fields: Sized {
    /// Adds the values of the fields to `out`.
    fn put(&self, out: &mut Vec<Value>);

    /// The fields from the values that start at `at`, which is at most the number of values. `None` if there are more or
    /// fewer values than fields, or one does not fit.
    fn take(values: &[Value], at: usize) -> Option<Self>;
}

impl Fields for () {
    fn put(&self, _out: &mut Vec<Value>) {}

    fn take(values: &[Value], at: usize) -> Option<()> {
        if at == values.len() { Some(()) } else { None }
    }
}

impl<A: Field, B: Fields> Fields for (A, B) {
    fn put(&self, out: &mut Vec<Value>) {
        out.push(self.0.write());
        self.1.put(out);
    }

    fn take(values: &[Value], at: usize) -> Option<(A, B)> {
        if at == values.len() {
            return None;
        }
        let Some(first) = A::read(&values[at]) else { return None };
        let Some(rest) = B::take(values, at + 1) else { return None };
        Some((first, rest))
    }
}
// END src/sql.rt

impl Dialect {
    /// Standard SQL, which most databases read. An adapter changes what differs, as in
    /// `Dialect { names: Names::Backticks, ..Dialect::STANDARD }`.
    pub const STANDARD: Dialect = Dialect {
        names: Names::Quotes,
        places: Places::Question,
        orders_nulls: false,
        needs_where: false,
        bool_type: "BOOLEAN",
        int_type: "BIGINT",
        text_type: "TEXT",
    };
}

#[cfg(test)]
mod proved {
    /// The lines of `sql.rt` without what only Rattle reads: clauses, marks, ghost members and imports, and the header.
    fn without_clauses(rt: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut depth = 0;
        let mut after_ghost = false;
        for line in rt.lines() {
            let text = line.trim_start();
            let braces = line.matches('{').count() as i64 - line.matches('}').count() as i64;
            if depth > 0 {
                depth += braces;
                continue;
            }
            if text.starts_with("requires ") || text.starts_with("ensures ") {
                depth = braces;
                // The last clause of a trait's method ends with its `;`.
                if line.ends_with("};") {
                    out.last_mut().unwrap().push(';');
                }
                continue;
            }
            if text.starts_with("#![dialect(") || text.starts_with("ghost ") {
                // The blank line that follows one of these goes with it.
                after_ghost = true;
                continue;
            }
            if text == "#[never_panics]" {
                continue;
            }
            if after_ghost && line.is_empty() {
                after_ghost = false;
                continue;
            }
            after_ghost = false;
            if text == "{" && !out.is_empty() {
                out.last_mut().unwrap().push_str(" {");
                continue;
            }
            out.push(line.to_string());
        }
        let header = out.iter().take_while(|l| l.is_empty() || (l.starts_with("//") && !l.starts_with("///"))).count();
        out.drain(..header);
        while out.last().is_some_and(|l| l.is_empty()) {
            out.pop();
        }
        out
    }

    #[test]
    fn text_is_that_of_sql_rt() {
        let here = include_str!("statement.rs");
        let begin = here.lines().position(|l| l.starts_with("// BEGIN src/sql.rt")).expect("the mark BEGIN");
        let end = here.lines().position(|l| l == "// END src/sql.rt").expect("the mark END");
        let between: Vec<&str> = here.lines().skip(begin + 1).take(end - begin - 1).collect();
        let proved = without_clauses(include_str!("sql.rt"));
        for (i, (a, b)) in between.iter().zip(&proved).enumerate() {
            assert_eq!(a, b, "line {} after the mark BEGIN differs from src/sql.rt", i + 1);
        }
        assert_eq!(between.len(), proved.len(), "statement.rs and src/sql.rt have different lengths");
    }
}
