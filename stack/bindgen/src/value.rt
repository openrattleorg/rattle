// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! C's integer constants: their types, and the arithmetic of the
//! preprocessor's and an enum's expressions.

/// An integer with its C type: `int`, `unsigned int`, `long` or `unsigned long`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Value {
    pub number: i128,
    pub unsigned: bool,
    pub long: bool,
}

fn fits(number: i128, unsigned: bool, long: bool) -> bool {
    let bits = if long { 64 } else { 32 };
    if unsigned { number >= 0 && number < 1i128 << bits } else { number >= -(1i128 << (bits - 1)) && number < 1i128 << (bits - 1) }
}

impl Value {
    pub fn int(number: i128) -> Value {
        Value { number, unsigned: false, long: false }
    }

    /// `number` in a type: an unsigned one wraps, and a signed one has to hold it.
    pub fn of(number: i128, unsigned: bool, long: bool) -> Option<Value> {
        if unsigned {
            let size = if long { 1i128 << 64 } else { 1i128 << 32 };
            return Some(Value { number: number.rem_euclid(size), unsigned, long });
        }
        if fits(number, false, long) { Some(Value { number, unsigned, long }) } else { None }
    }

    /// The first of C's types for the literal that holds it.
    pub fn literal(text: &str) -> Option<Value> {
        let lower = text.to_ascii_lowercase();
        let digits = lower.trim_end_matches(|c: char| c == 'u' || c == 'l');
        let suffix = &lower[digits.len()..];
        if !matches!(suffix, "" | "u" | "l" | "ul" | "lu" | "ll" | "ull" | "llu") {
            return None;
        }
        let (digits, radix) = if let Some(hex) = digits.strip_prefix("0x") {
            (hex, 16)
        } else if let Some(binary) = digits.strip_prefix("0b") {
            (binary, 2)
        } else if digits.len() > 1 && digits.starts_with('0') {
            (digits, 8)
        } else {
            (digits, 10)
        };
        // A separator has a digit on both sides: not the prefix, the suffix or another separator.
        if digits.split('\'').any(str::is_empty) {
            return None;
        }
        let number = u64::from_str_radix(&digits.replace('\'', ""), radix).ok()? as i128;
        let only_unsigned = suffix.contains('u');
        let only_long = suffix.contains('l');
        for (unsigned, long) in [(false, false), (true, false), (false, true), (true, true)] {
            // A decimal literal without a u never becomes unsigned.
            let allowed = if unsigned { only_unsigned || radix != 10 } else { !only_unsigned };
            if allowed && (long || !only_long) && fits(number, unsigned, long) {
                return Some(Value { number, unsigned, long });
            }
        }
        None
    }

    pub fn negated(self) -> Option<Value> {
        Value::of(-self.number, self.unsigned, self.long)
    }

    pub fn complement(self) -> Option<Value> {
        Value::of(-self.number - 1, self.unsigned, self.long)
    }
}

/// How tightly a binary operator binds, or `None` for another sign.
pub fn binding(sign: &str) -> Option<u32> {
    Some(match sign {
        "||" => 1,
        "&&" => 2,
        "|" => 3,
        "^" => 4,
        "&" => 5,
        "==" | "!=" => 6,
        "<" | ">" | "<=" | ">=" => 7,
        "<<" | ">>" => 8,
        "+" | "-" => 9,
        "*" | "/" | "%" => 10,
        _ => return None,
    })
}

pub fn binary(sign: &str, a: Value, b: Value) -> Option<Value> {
    if sign == "<<" || sign == ">>" {
        // The result has the type of the left side alone.
        let bits = if a.long { 64 } else { 32 };
        if b.number < 0 || b.number >= bits || (a.number < 0 && sign == "<<") {
            return None;
        }
        let number = if sign == "<<" { a.number << b.number as u32 } else { a.number >> b.number as u32 };
        return Value::of(number, a.unsigned, a.long);
    }
    if sign == "&&" || sign == "||" {
        let holds = if sign == "&&" { a.number != 0 && b.number != 0 } else { a.number != 0 || b.number != 0 };
        return Some(Value::int(holds as i128));
    }
    let long = a.long || b.long;
    // The wider type wins, and of two as wide the unsigned one does.
    let unsigned = (a.unsigned && a.long == long) || (b.unsigned && b.long == long);
    let a = Value::of(a.number, unsigned, long)?.number;
    let b = Value::of(b.number, unsigned, long)?.number;
    let truth = match sign {
        "==" => Some(a == b),
        "!=" => Some(a != b),
        "<" => Some(a < b),
        ">" => Some(a > b),
        "<=" => Some(a <= b),
        ">=" => Some(a >= b),
        _ => None,
    };
    if let Some(truth) = truth {
        return Some(Value::int(truth as i128));
    }
    let number = match sign {
        "|" => a | b,
        "^" => a ^ b,
        "&" => a & b,
        "+" => a + b,
        "-" => a - b,
        "*" => a.checked_mul(b)?,
        "/" | "%" if b == 0 => return None,
        "/" => a / b,
        "%" => a % b,
        _ => return None,
    };
    Value::of(number, unsigned, long)
}
