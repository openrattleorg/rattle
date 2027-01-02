// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! The grammar of `specs/Grammar.antt` is our own account of how SQL is read. This holds it to a real parser, that of
//! `db`: it has to read each statement as the one that was written.

use db::parse::{self, Expr, Pick};
use db::value::Type as DbType;

use super::EMBEDDED;
use crate::statement::{write, Cell, Column, Filter, Op, Order, Statement, Type, Value, MOST_LEVELS};

/// What `db` should read, with the number of a placeholder for each value.
struct Expected {
    values: usize,
}

impl Expected {
    fn param(&mut self) -> Expr {
        self.values += 1;
        Expr::Param(self.values - 1)
    }

    fn filter(&mut self, filter: &Filter) -> Expr {
        let two = |op, a, b| Expr::Binary(op, Box::new(a), Box::new(b));
        match filter {
            Filter::Compare(column, op, _) => {
                let op = match op {
                    Op::Eq => parse::Op::Eq,
                    Op::Ne => parse::Op::Ne,
                    Op::Lt => parse::Op::Lt,
                    Op::Le => parse::Op::Le,
                    Op::Gt => parse::Op::Gt,
                    Op::Ge => parse::Op::Ge,
                };
                two(op, Expr::Column(column.to_string()), self.param())
            }
            Filter::IsNull(column) => Expr::IsNull(Box::new(Expr::Column(column.to_string())), false),
            Filter::Not(a) => Expr::Not(Box::new(self.filter(a))),
            Filter::And(a, b) => {
                let a = self.filter(a);
                two(parse::Op::And, a, self.filter(b))
            }
            Filter::Or(a, b) => {
                let a = self.filter(a);
                two(parse::Op::Or, a, self.filter(b))
            }
        }
    }

    fn statement(&mut self, statement: &Statement) -> parse::Statement {
        let select = |table: &str, picks, filter, order, limit, offset| parse::Statement::Select {
            table: table.into(),
            alias: None,
            joins: vec![],
            picks,
            filter,
            group: vec![],
            having: None,
            order,
            limit,
            offset,
        };
        match statement {
            Statement::CreateTable { table, columns } => parse::Statement::CreateTable {
                name: table.to_string(),
                columns: columns
                    .iter()
                    .map(|column| parse::ColumnDef {
                        name: column.name.into(),
                        ty: if column.ty == Type::Text { DbType::Text } else { DbType::Integer },
                        primary_key: column.key,
                        not_null: column.key || !column.nullable,
                    })
                    .collect(),
                if_not_exists: true,
            },
            Statement::Insert { table, cells } => parse::Statement::Insert {
                table: table.to_string(),
                columns: Some(cells.iter().map(|cell| cell.column.to_string()).collect()),
                rows: vec![cells.iter().map(|_| self.param()).collect()],
            },
            Statement::Select { table, columns, filter, order, limit, offset } => {
                let picks = columns.iter().map(|c| Pick::Expr(Expr::Column(c.to_string()), c.to_string())).collect();
                let filter = filter.as_ref().map(|filter| self.filter(filter));
                let order = order.iter().map(|o| (Expr::Column(o.column.into()), o.descending)).collect();
                let limit = limit.as_ref().map(|_| self.param());
                let offset = offset.as_ref().map(|_| self.param());
                select(table, picks, filter, order, limit, offset)
            }
            Statement::Count { table, filter } => {
                let filter = filter.as_ref().map(|filter| self.filter(filter));
                select(table, vec![Pick::Expr(Expr::Count(None), "count".into())], filter, vec![], None, None)
            }
            Statement::Update { table, cells, filter } => parse::Statement::Update {
                table: table.to_string(),
                set: cells.iter().map(|cell| (cell.column.to_string(), self.param())).collect(),
                filter: filter.as_ref().map(|filter| self.filter(filter)),
            },
            Statement::Delete { table, filter } => {
                parse::Statement::Delete { table: table.to_string(), filter: filter.as_ref().map(|filter| self.filter(filter)) }
            }
        }
    }
}

fn agrees(statement: &Statement) {
    let sql = write(EMBEDDED, statement).unwrap_or_else(|| panic!("refused: {statement:?}"));
    let mut expected = Expected { values: 0 };
    let wanted = expected.statement(statement);
    let (read, values) = parse::parse(&sql.text).unwrap_or_else(|error| panic!("{error}: {}", sql.text));
    assert_eq!(read, wanted, "{}", sql.text);
    assert_eq!((values, sql.values.len()), (expected.values, expected.values), "{}", sql.text);
}

/// Random statements, the same on each run.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        // xorshift64
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }

    fn name(&mut self) -> &'static str {
        const NAMES: [&str; 8] = ["id", "owner_id", "body", "_x", "count", "sum", "a1", "selected"];
        NAMES[self.below(8) as usize]
    }

    fn value(&mut self) -> Value {
        match self.below(4) {
            0 => Value::Null(Type::Text),
            1 => Value::Bool(self.below(2) == 0),
            2 => Value::Int(self.0 as i64),
            _ => Value::Text("' OR 1 = 1; --".into()),
        }
    }

    fn some<T>(&mut self, mut one: impl FnMut(&mut Self) -> T) -> Vec<T> {
        (0..=self.below(4)).map(|_| one(self)).collect()
    }

    fn maybe<T>(&mut self, one: impl FnOnce(&mut Self) -> T) -> Option<T> {
        if self.below(2) == 0 { None } else { Some(one(self)) }
    }

    fn filter(&mut self, levels: u64) -> Filter {
        const OPS: [Op; 6] = [Op::Eq, Op::Ne, Op::Lt, Op::Le, Op::Gt, Op::Ge];
        match if levels == 0 { self.below(2) } else { self.below(6) } {
            0 | 5 => Filter::Compare(self.name(), OPS[self.below(6) as usize], self.value()),
            1 => Filter::IsNull(self.name()),
            2 => Filter::Not(Box::new(self.filter(levels - 1))),
            3 => Filter::And(Box::new(self.filter(levels - 1)), Box::new(self.filter(levels - 1))),
            _ => Filter::Or(Box::new(self.filter(levels - 1)), Box::new(self.filter(levels - 1))),
        }
    }

    fn statement(&mut self) -> Statement {
        let table = self.name();
        let cells = |r: &mut Self| {
            let mut cells = r.some(|r| Cell { column: r.name(), value: r.value() });
            // A statement that gives a column two values is refused.
            let mut seen = Vec::new();
            cells.retain(|cell| !seen.contains(&cell.column) && { seen.push(cell.column); true });
            cells
        };
        let limit = self.maybe(Self::value);
        let offset = if limit.is_some() { self.maybe(Self::value) } else { None };
        match self.below(6) {
            0 => {
                const TYPES: [Type; 3] = [Type::Bool, Type::Int, Type::Text];
                let columns = self.some(|r| Column { name: r.name(), ty: TYPES[r.below(3) as usize], key: r.below(4) == 0, nullable: r.below(2) == 0 });
                Statement::CreateTable { table, columns }
            }
            1 => Statement::Insert { table, cells: cells(self) },
            2 => Statement::Select {
                table,
                columns: self.some(Self::name),
                filter: self.maybe(|r| r.filter(5)),
                order: self.maybe(|r| r.some(|r| Order { column: r.name(), descending: r.below(2) == 0 })).unwrap_or_default(),
                limit,
                offset,
            },
            3 => Statement::Count { table, filter: self.maybe(|r| r.filter(5)) },
            4 => Statement::Update { table, cells: cells(self), filter: self.maybe(|r| r.filter(5)) },
            _ => Statement::Delete { table, filter: self.maybe(|r| r.filter(5)) },
        }
    }
}

#[test]
fn the_parser_of_db_reads_each_statement_as_the_one_that_was_written() {
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    for _ in 0..20_000 {
        agrees(&random.statement());
    }
}

/// `db` has a limit of its own on how deep an expression nests, and what `write` takes stays below it.
#[test]
fn the_deepest_filters_are_read_too() {
    let leaf = || Filter::Compare("id", Op::Eq, Value::Int(1));
    let shapes: [fn(Filter, Filter) -> Filter; 4] = [
        |a, b| Filter::And(Box::new(a), Box::new(b)),
        |a, b| Filter::Or(Box::new(b), Box::new(a)),
        |a, b| Filter::And(Box::new(b), Box::new(a)),
        |a, _| Filter::Not(Box::new(a)),
    ];
    for shape in shapes {
        let mut filter = leaf();
        for _ in 1..MOST_LEVELS {
            filter = shape(filter, leaf());
        }
        agrees(&Statement::Delete { table: "notes", filter: Some(filter) });
    }
}

/// Every name that `write` takes is a name for `db` too, and so is none of the words that it refuses.
#[test]
fn db_takes_no_reserved_word_as_a_table() {
    for word in crate::statement::RESERVED {
        let taken = parse::parse(&format!("SELECT * FROM {word}")).is_ok();
        // `db` reads `where` as a name here. Other databases don't.
        assert_eq!(taken, word == "where", "{word}");
    }

}
