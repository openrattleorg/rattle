// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! The integers of constants, array lengths and enums.

use crate::lex::Token;
use crate::names::{Crate, Found};
use crate::parse::{Item, Kind, Type};

/// The most constants that one goes through, and the most brackets around a number.
const MAX_DEPTH: usize = 32;

/// The least and the most of an integer type of Rattle's.
pub fn range(name: &str) -> Option<(i128, i128)> {
    Some(match name {
        "u8" => (0, u8::MAX as i128),
        "u16" => (0, u16::MAX as i128),
        "u32" => (0, u32::MAX as i128),
        "u64" | "usize" => (0, u64::MAX as i128),
        "i8" => (i8::MIN as i128, i8::MAX as i128),
        "i16" => (i16::MIN as i128, i16::MAX as i128),
        "i32" => (i32::MIN as i128, i32::MAX as i128),
        "i64" | "isize" => (i64::MIN as i128, i64::MAX as i128),
        _ => return None,
    })
}

/// A number's literal, with or without its type.
fn literal(text: &str) -> Option<Value> {
    let text = text.replace('_', "");
    let (digits, radix) = match text.get(..2) {
        Some("0x") => (&text[2..], 16),
        Some("0o") => (&text[2..], 8),
        Some("0b") => (&text[2..], 2),
        _ => (text.as_str(), 10),
    };
    // No digit is an i or a u.
    let end = digits.find(['i', 'u']).unwrap_or(digits.len());
    let ty = if end < digits.len() { Some(range(&digits[end..])?) } else { None };
    Some(Value { number: i128::from_str_radix(&digits[..end], radix).ok()?, ty })
}

/// The range of a type that is an integer, which it may be under another name.
pub fn range_of(all: &Crate, module: usize, ty: &Type, depth: usize) -> Option<(i128, i128)> {
    let Type::Path(path, _) = ty else { return None };
    match all.find(module, path, false) {
        Found::Item(index) if depth < MAX_DEPTH => match &all.items[index] {
            (Item { kind: Kind::Alias(ty), condition: None, .. }, home) => range_of(all, *home, ty, depth + 1),
            _ => None,
        },
        Found::Outside(path) => range(match path.last()?.as_str() {
            "c_schar" => "i8",
            "c_uchar" => "u8",
            "c_short" => "i16",
            "c_ushort" => "u16",
            "c_int" => "i32",
            "c_uint" => "u32",
            "c_long" | "c_longlong" => "i64",
            "c_ulong" | "c_ulonglong" => "u64",
            _ if path.len() == 1 => &path[0],
            _ => return None,
        }),
        _ => None,
    }
}

/// A number, and the range of its type if the expression says it.
#[derive(Clone, Copy)]
struct Value {
    number: i128,
    ty: Option<(i128, i128)>,
}

struct Reader<'a> {
    all: &'a Crate,
    module: usize,
    tokens: &'a [Token],
    at: usize,
    depth: usize,
    /// The range of the type that the whole has.
    wanted: (i128, i128),
    /// Whether a number that doesn't say its type was shifted left. It lost the bits that its type
    /// has no room for, so that has to be the type of the whole.
    shifted: bool,
}

/// Each operator and how tightly it binds. The longer ones come first.
const OPERATORS: [(&str, u32); 10] =
    [("<<", 4), (">>", 4), ("*", 6), ("/", 6), ("%", 6), ("+", 5), ("-", 5), ("&", 3), ("^", 2), ("|", 1)];

fn apply(operator: &str, a: i128, b: i128) -> Option<i128> {
    match operator {
        "*" => a.checked_mul(b),
        "/" => a.checked_div(b),
        "%" => a.checked_rem(b),
        "+" => a.checked_add(b),
        "-" => a.checked_sub(b),
        "<<" if (0..64).contains(&b) => a.checked_mul(1 << b),
        ">>" if (0..64).contains(&b) => Some(a >> b),
        "&" => Some(a & b),
        "^" => Some(a ^ b),
        "|" => Some(a | b),
        _ => None,
    }
}

impl Reader<'_> {
    fn is(&self, text: &str) -> bool {
        text.chars().enumerate().all(|(index, sign)| self.tokens.get(self.at + index) == Some(&Token::Sign(sign)))
    }

    /// `number` in the type `ty`, if it fits and no shift may have been in another type.
    fn checked(&self, number: i128, ty: Option<(i128, i128)>) -> Option<Value> {
        let (least, most) = ty.unwrap_or(self.wanted);
        let misread = self.shifted && ty.is_some_and(|ty| ty != self.wanted);
        if number < least || number > most || misread { None } else { Some(Value { number, ty }) }
    }

    fn expression(&mut self, least: u32) -> Option<Value> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return None;
        }
        let mut value = self.operand()?;
        while let Some((operator, binds)) = OPERATORS.iter().find(|(operator, _)| self.is(operator)) {
            if *binds < least {
                break;
            }
            self.at += operator.len();
            let right = self.expression(*binds + 1)?;
            // A shift's right side has a type of its own.
            let is_shift = *binds == 4;
            let ty = if is_shift { value.ty } else { value.ty.or(right.ty) };
            self.shifted |= *operator == "<<" && ty.is_none();
            value = self.checked(apply(operator, value.number, right.number)?, ty)?;
        }
        self.depth -= 1;
        Some(value)
    }

    /// An operand and its casts, which bind less tightly than a minus.
    fn operand(&mut self) -> Option<Value> {
        let mut value = self.prefixed()?;
        while self.tokens.get(self.at) == Some(&Token::Word("as".to_string())) {
            let Some(Token::Word(word)) = self.tokens.get(self.at + 1) else { return None };
            self.at += 2;
            let ty = range_of(self.all, self.module, &Type::Path(vec![word.clone()], Vec::new()), 0)?;
            if self.shifted && value.ty.is_none() {
                return None;
            }
            let span = ty.1 - ty.0 + 1;
            let num = ((value.number.rem_euclid(span)) - ty.0.rem_euclid(span)).rem_euclid(span);
            value = Value { number: ty.0 + num, ty: Some(ty) };
        }
        Some(value)
    }

    fn prefixed(&mut self) -> Option<Value> {
        match self.tokens.get(self.at)? {
            Token::Sign('-') => {
                self.at += 1;
                self.depth += 1;
                if self.depth > MAX_DEPTH {
                    return None;
                }
                let value = self.prefixed()?;
                self.depth -= 1;
                Some(Value { number: value.number.checked_neg()?, ..value })
            }
            Token::Sign('(') => {
                self.at += 1;
                let value = self.expression(0)?;
                if !self.is(")") {
                    return None;
                }
                self.at += 1;
                Some(value)
            }
            Token::Number(text) => {
                self.at += 1;
                literal(text)
            }
            Token::Word(_) => {
                let mut path = Vec::new();
                while let Some(Token::Word(word)) = self.tokens.get(self.at) {
                    path.push(word.clone());
                    self.at += 1;
                    if !self.is("::") {
                        break;
                    }
                    self.at += 2;
                }
                named(self.all, self.module, &path, self.depth)
            }
            _ => None,
        }
    }
}

/// A constant's value, or that of `u8::MAX` and its like.
fn named(all: &Crate, module: usize, path: &[String], depth: usize) -> Option<Value> {
    if let [ty, end] = path && let Some((least, most)) = range(ty) {
        return match end.as_str() {
            "MIN" => Some(Value { number: least, ty: Some((least, most)) }),
            "MAX" => Some(Value { number: most, ty: Some((least, most)) }),
            "BITS" => Some(Value { number: (most - least + 1).trailing_zeros() as i128, ty: range("u32") }),
            _ => None,
        };
    }
    let Found::Item(index) = all.find(module, path, true) else { return None };
    let (item, home) = &all.items[index];
    let Kind::Const(ty, value) = &item.kind else { return None };
    if item.condition.is_some() {
        return None;
    }
    let ty = range_of(all, *home, ty, 0)?;
    Some(Value { number: read(all, *home, value, ty, depth)?, ty: Some(ty) })
}

/// The value of an integer's expression in `module`, whose type has the range `wanted`, if it is one
/// that is read.
pub fn read(all: &Crate, module: usize, tokens: &[Token], wanted: (i128, i128), depth: usize) -> Option<i128> {
    let mut reader = Reader { all, module, tokens, at: 0, depth, wanted, shifted: false };
    let value = reader.expression(0)?;
    let value = reader.checked(value.number, value.ty)?;
    if reader.at == tokens.len() && value.number >= wanted.0 && value.number <= wanted.1 { Some(value.number) } else { None }
}
