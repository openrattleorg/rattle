// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use crate::{BigInt, Error};
use std::cmp::Ordering;
use std::fmt;

/// Maximum number of fractional decimal places. Bounds the padding
/// work requested by an explicit scale, without bounding integer digits.
pub const MAX_SCALE: usize = 10_000;

/// The rule used when digits must be discarded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounding {
    /// Discard the fractional part of the scaled quotient.
    ToZero,
    /// Round to nearest; a tie increases the magnitude.
    MidpointAwayFromZero,
    /// Round to nearest; a tie leaves an even last digit.
    MidpointNearestEven,
}

/// Exact decimal coefficient times 10^(-scale). Formatting retains the
/// scale, so 1.20 keeps its trailing zero, but comparisons are numerical.
/// A zero coefficient is never negative.
#[derive(Clone, Debug)]
pub struct Decimal {
    coefficient: BigInt,
    scale: usize,
}

impl Decimal {
    /// Construct a decimal exactly at the given fractional scale.
    pub fn new(coefficient: BigInt, scale: usize) -> Result<Self, Error> {
        if scale > MAX_SCALE {
            return Err(Error::ScaleTooLarge);
        }
        Ok(Self { coefficient, scale })
    }

    /// ASCII digits, optional leading sign and optional fractional part.
    /// Both sides of a decimal point must contain at least one digit.
    /// No exponents, whitespace, separators or implicit rounding.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let bytes = text.as_bytes();
        let start = usize::from(bytes.first() == Some(&b'-') || bytes.first() == Some(&b'+'));
        if start == bytes.len() {
            return Err(Error::InvalidNumber);
        }
        let mut coefficient = String::new();
        if start != 0 {
            coefficient.push(bytes[0] as char);
        }
        let mut scale = 0usize;
        let mut point = false;
        for i in start..bytes.len() {
            let byte = bytes[i];
            if byte == b'.' {
                if point || i == start || i == bytes.len() - 1 {
                    return Err(Error::InvalidNumber);
                }
                point = true;
            } else if byte.is_ascii_digit() {
                if point {
                    scale += 1;
                    if scale > MAX_SCALE {
                        return Err(Error::ScaleTooLarge);
                    }
                }
                coefficient.push(byte as char);
            } else {
                return Err(Error::InvalidNumber);
            }
        }
        Self::new(BigInt::parse(&coefficient)?, scale)
    }

    /// Borrow the signed integer coefficient.
    pub fn coefficient(&self) -> &BigInt {
        &self.coefficient
    }

    /// The number of fractional decimal places retained.
    pub fn scale(&self) -> usize {
        self.scale
    }

    /// Render plain decimal text with exactly the retained scale.
    pub fn format(&self) -> String {
        let mut text = String::new();
        if self.coefficient.is_negative() {
            text.push('-');
        }
        let digits = self.coefficient.magnitude_text();
        if self.scale == 0 {
            text.push_str(&digits);
        } else if digits.len() <= self.scale {
            text.push_str("0.");
            for _ in 0..self.scale - digits.len() {
                text.push('0');
            }
            text.push_str(&digits);
        } else {
            // The digit string is made only of ASCII digits.
            let at = digits.len() - self.scale;
            text.push_str(&digits[..at]);
            text.push('.');
            text.push_str(&digits[at..]);
        }
        text
    }

    /// Add exactly, retaining the greater of the input scales.
    pub fn add(&self, other: &Self) -> Self {
        let scale = self.scale.max(other.scale);
        let left = self.coefficient.shift10(scale - self.scale);
        let right = other.coefficient.shift10(scale - other.scale);
        Self { coefficient: left.add(&right), scale }
    }

    /// Subtract exactly, retaining the greater of the input scales.
    pub fn sub(&self, other: &Self) -> Self {
        let scale = self.scale.max(other.scale);
        let left = self.coefficient.shift10(scale - self.scale);
        let right = other.coefficient.shift10(scale - other.scale);
        Self { coefficient: left.sub(&right), scale }
    }

    /// Multiply exactly. Refuse an out-of-range result scale, rather than
    /// throwing digits away.
    pub fn mul(&self, other: &Self) -> Result<Self, Error> {
        // Each input scale is at most MAX_SCALE, so this sum fits.
        let scale = self.scale + other.scale;
        if scale > MAX_SCALE {
            return Err(Error::ScaleTooLarge);
        }
        Self::new(self.coefficient.mul(&other.coefficient), scale)
    }

    /// Change to the requested scale. Increasing it pads with zeroes;
    /// decreasing it rounds according to the given rule.
    pub fn round(&self, scale: usize, rule: Rounding) -> Result<Self, Error> {
        if scale > MAX_SCALE {
            return Err(Error::ScaleTooLarge);
        }
        if scale >= self.scale {
            return Self::new(self.coefficient.shift10(scale - self.scale), scale);
        }
        let denominator = BigInt::one().shift10(self.scale - scale);
        Self::new(rounded_quotient(&self.coefficient, &denominator, rule)?, scale)
    }

    /// Divide, returning a decimal at exactly the requested scale.
    /// The rounding rule is applied only once, to the full remainder.
    pub fn div(&self, other: &Self, scale: usize, rule: Rounding) -> Result<Self, Error> {
        if other.coefficient.is_zero() {
            return Err(Error::DivisionByZero);
        }
        if scale > MAX_SCALE {
            return Err(Error::ScaleTooLarge);
        }
        // A * 10^(-a) / (B * 10^(-b)), at scale s, has coefficient
        // (A / B) * 10^(s + b - a). Scale one operand to make that an
        // integer quotient-and-remainder operation.
        let shift = scale + other.scale;
        let coefficient = if shift >= self.scale {
            rounded_quotient(&self.coefficient.shift10(shift - self.scale), &other.coefficient, rule)?
        } else {
            rounded_quotient(&self.coefficient, &other.coefficient.shift10(self.scale - shift), rule)?
        };
        Self::new(coefficient, scale)
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        let scale = self.scale.max(other.scale);
        self.coefficient.shift10(scale - self.scale).cmp(&other.coefficient.shift10(scale - other.scale))
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format())
    }
}

/// Round a signed rational number to an integer, using the full remainder.
fn rounded_quotient(numerator: &BigInt, denominator: &BigInt, rule: Rounding) -> Result<BigInt, Error> {
    let (quotient, remainder) = numerator.div_rem(denominator)?;
    if remainder.is_zero() || rule == Rounding::ToZero {
        return Ok(quotient);
    }
    let magnitude = remainder.abs();
    let twice = magnitude.add(&magnitude);
    let bump = match twice.cmp(&denominator.abs()) {
        Ordering::Less => false,
        Ordering::Greater => true,
        Ordering::Equal => rule == Rounding::MidpointAwayFromZero ||
            (rule == Rounding::MidpointNearestEven && quotient.is_odd()),
    };
    if !bump {
        return Ok(quotient);
    }
    // Even when the truncated quotient is zero, the signs of the inputs
    // determine which direction increases magnitude.
    if numerator.is_negative() != denominator.is_negative() {
        Ok(quotient.sub(&BigInt::one()))
    } else {
        Ok(quotient.add(&BigInt::one()))
    }
}
