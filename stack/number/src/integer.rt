// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use crate::Error;
use std::cmp::Ordering;
use std::fmt;

/// A signed integer of arbitrary length. Its base-ten digits are stored
/// least significant first, each in 0..=9. Zero has no digits and no sign;
/// every nonzero value ends in a nonzero digit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigInt {
    negative: bool,
    digits: Vec<u8>,
}

impl BigInt {
    /// The canonical integer zero.
    pub fn zero() -> Self {
        Self { negative: false, digits: Vec::new() }
    }

    /// The positive integer one.
    pub fn one() -> Self {
        Self { negative: false, digits: vec![1] }
    }

    /// Canonicalize a sign and magnitude, removing high zero digits.
    fn from_digits(negative: bool, mut digits: Vec<u8>) -> Self {
        trim(&mut digits);
        Self { negative: negative && !digits.is_empty(), digits }
    }

    /// Read ASCII decimal digits with an optional leading '+' or '-'.
    /// Leading zeroes are accepted, but not whitespace or a bare sign.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let bytes = text.as_bytes();
        let negative = bytes.first() == Some(&b'-');
        let start = usize::from(negative || bytes.first() == Some(&b'+'));
        if start == bytes.len() {
            return Err(Error::InvalidNumber);
        }
        let mut digits = Vec::new();
        for &byte in bytes[start..].iter().rev() {
            if !byte.is_ascii_digit() {
                return Err(Error::InvalidNumber);
            }
            digits.push(byte - b'0');
        }
        Ok(Self::from_digits(negative, digits))
    }

    /// Convert a machine integer without loss, including its minimum value.
    pub fn from_i64(value: i64) -> Self {
        // Formatting a machine integer also handles i64::MIN without
        // negating that value in its narrower signed type.
        Self::parse(&value.to_string()).unwrap()
    }

    /// Whether this value is zero.
    pub fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }

    /// Whether this value is strictly less than zero.
    pub fn is_negative(&self) -> bool {
        self.negative
    }

    /// Return the magnitude as a nonnegative integer.
    pub fn abs(&self) -> Self {
        Self { negative: false, digits: self.digits.clone() }
    }

    /// Return the opposite value, keeping zero nonnegative.
    pub fn negated(&self) -> Self {
        Self { negative: !self.negative && !self.is_zero(), digits: self.digits.clone() }
    }

    /// Whether the integer has odd magnitude.
    pub(crate) fn is_odd(&self) -> bool {
        self.digits.first().copied().unwrap_or(0) % 2 != 0
    }

    /// Multiply by a power of ten, exactly, without changing the sign.
    pub(crate) fn shift10(&self, places: usize) -> Self {
        if self.is_zero() {
            return Self::zero();
        }
        let mut digits = vec![0; places];
        digits.extend_from_slice(&self.digits);
        Self { negative: self.negative, digits }
    }

    /// Render the magnitude as ASCII decimal digits.
    pub(crate) fn magnitude_text(&self) -> String {
        if self.is_zero() {
            return "0".into();
        }
        let mut text = String::new();
        for &digit in self.digits.iter().rev() {
            text.push((b'0' + digit) as char);
        }
        text
    }

    /// Canonical decimal text, with no unnecessary sign or leading zeroes.
    pub fn format(&self) -> String {
        let mut text = String::new();
        if self.negative {
            text.push('-');
        }
        text.push_str(&self.magnitude_text());
        text
    }

    /// The exact sum of two signed integers.
    pub fn add(&self, other: &Self) -> Self {
        if self.negative == other.negative {
            return Self::from_digits(self.negative, add_magnitude(&self.digits, &other.digits));
        }
        match cmp_magnitude(&self.digits, &other.digits) {
            Ordering::Less => Self::from_digits(other.negative, sub_magnitude(&other.digits, &self.digits)),
            Ordering::Equal => Self::zero(),
            Ordering::Greater => Self::from_digits(self.negative, sub_magnitude(&self.digits, &other.digits)),
        }
    }

    /// The exact difference of two signed integers.
    pub fn sub(&self, other: &Self) -> Self {
        self.add(&other.negated())
    }

    /// The exact product of two signed integers.
    pub fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        let mut digits = vec![0u8; self.digits.len() + other.digits.len()];
        for (i, &left) in self.digits.iter().enumerate() {
            let mut carry = 0u16;
            for (j, &right) in other.digits.iter().enumerate() {
                let at = i + j;
                // Two digits multiply to at most 81; including the
                // previous digit and carry keeps the total below 100.
                let sum = u16::from(left) * u16::from(right) + u16::from(digits[at]) + carry;
                digits[at] = (sum % 10) as u8;
                carry = sum / 10;
            }
            // The previous row reached only as far as this slot minus one.
            digits[i + other.digits.len()] = carry as u8;
        }
        Self::from_digits(self.negative != other.negative, digits)
    }

    /// Divide with quotient truncated toward zero. A nonzero remainder
    /// keeps the dividend's sign and has magnitude less than the divisor.
    /// Returns an error for a zero divisor.
    pub fn div_rem(&self, divisor: &Self) -> Result<(Self, Self), Error> {
        if divisor.is_zero() {
            return Err(Error::DivisionByZero);
        }
        let mut quotient = Vec::new();
        let mut remainder = Vec::new();
        for &digit in self.digits.iter().rev() {
            // Long division: bring down the next digit. Since the previous
            // remainder was smaller than the divisor, at most nine
            // subtractions find this digit of the quotient.
            if !remainder.is_empty() || digit != 0 {
                remainder.insert(0, digit);
            }
            let mut next = 0u8;
            while cmp_magnitude(&remainder, &divisor.digits) != Ordering::Less {
                remainder = sub_magnitude(&remainder, &divisor.digits);
                next += 1;
            }
            quotient.push(next);
        }
        quotient.reverse();
        Ok((
            Self::from_digits(self.negative != divisor.negative, quotient),
            Self::from_digits(self.negative, remainder),
        ))
    }
}

impl Ord for BigInt {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.negative, other.negative) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => cmp_magnitude(&self.digits, &other.digits),
            (true, true) => cmp_magnitude(&other.digits, &self.digits),
        }
    }
}

impl PartialOrd for BigInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format())
    }
}

/// Remove leading zeroes from a little-endian magnitude.
fn trim(digits: &mut Vec<u8>) {
    while digits.last() == Some(&0) {
        digits.pop();
    }
}

/// Compare the unsigned values of two canonical digit vectors.
fn cmp_magnitude(left: &[u8], right: &[u8]) -> Ordering {
    if left.len() != right.len() {
        return left.len().cmp(&right.len());
    }
    for i in (0..left.len()).rev() {
        match left[i].cmp(&right[i]) {
            Ordering::Equal => (),
            order => return order,
        }
    }
    Ordering::Equal
}

/// Add two unsigned digit vectors, including the final carry.
fn add_magnitude(left: &[u8], right: &[u8]) -> Vec<u8> {
    let len = left.len().max(right.len());
    let mut digits = Vec::new();
    let mut carry = 0u8;
    for i in 0..len {
        let sum = left.get(i).copied().unwrap_or(0) + right.get(i).copied().unwrap_or(0) + carry;
        digits.push(sum % 10);
        carry = sum / 10;
    }
    if carry != 0 {
        digits.push(carry);
    }
    digits
}

/// Subtract unsigned magnitudes, borrowing digits as needed.
/// The left magnitude must be at least as large as the right.
fn sub_magnitude(left: &[u8], right: &[u8]) -> Vec<u8> {
    let mut digits = Vec::new();
    let mut borrow = 0i16;
    for (i, &digit) in left.iter().enumerate() {
        let difference = i16::from(digit) - i16::from(right.get(i).copied().unwrap_or(0)) - borrow;
        if difference < 0 {
            digits.push((difference + 10) as u8);
            borrow = 1;
        } else {
            digits.push(difference as u8);
            borrow = 0;
        }
    }
    trim(&mut digits);
    digits
}
