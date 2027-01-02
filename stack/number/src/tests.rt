// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use crate::{BigInt, Decimal, Error, Rounding, MAX_SCALE};
use std::cmp::Ordering;

fn int(text: &str) -> BigInt {
    BigInt::parse(text).unwrap()
}

fn dec(text: &str) -> Decimal {
    Decimal::parse(text).unwrap()
}

#[test]
fn integer_parse_and_print_are_canonical() {
    for (input, expected) in [
        ("+000123", "123"), ("-000123", "-123"), ("-0", "0"),
        ("+000", "0"), ("0", "0"), ("7", "7"),
        ("1234567890123456789012345678901234567890", "1234567890123456789012345678901234567890"),
    ] {
        let n = int(input);
        assert_eq!(n.format(), expected);
        assert_eq!(n.to_string(), expected);
        assert_eq!(int(&n.format()), n);
    }
    for bad in ["", "+", "-", "-+1", "1.5", " 2", "2 ", "2_0", "2e1", "１２", "a"] {
        assert_eq!(BigInt::parse(bad), Err(Error::InvalidNumber), "{bad}");
    }
    assert!(int("-0").is_zero());
    assert!(!int("-0").is_negative());
    assert_eq!(BigInt::from_i64(i64::MIN).format(), "-9223372036854775808");
    assert_eq!(BigInt::from_i64(i64::MAX).format(), "9223372036854775807");
    assert_eq!(int("-2").cmp(&int("-10")), Ordering::Greater);
    assert_eq!(int("-2").cmp(&int("0")), Ordering::Less);
}

#[test]
fn integer_arithmetic_has_known_large_answers() {
    let a = int("12345678901234567890123456789012345678901234567890");
    let b = int("987654321098765432109876543210");
    // Exact integer answers computed independently, well beyond 128 bits.
    assert_eq!(a.add(&b).format(), "12345678901234567891111111110111111111011111111100");
    assert_eq!(a.sub(&b).format(), "12345678901234567889135802467913580246791358024680");
    assert_eq!(a.mul(&b).format(), "12193263113702179522618503273374485596337448559633622923332237463801111263526900");
    assert_eq!(a.negated().mul(&b).format(), "-12193263113702179522618503273374485596337448559633622923332237463801111263526900");
    assert_eq!(a.sub(&a), BigInt::zero());
    assert_eq!(int("99999999999999999999").add(&BigInt::one()).format(), "100000000000000000000");
    assert_eq!(int("100000000000000000000").sub(&BigInt::one()).format(), "99999999999999999999");
    assert_eq!(int("-99999999999999999999").sub(&BigInt::one()).format(), "-100000000000000000000");
    assert_eq!(a.mul(&BigInt::zero()), BigInt::zero());
}

#[test]
fn integer_long_division_returns_quotient_and_signed_remainder() {
    let a = int("12345678901234567890123456789012345678901234567890");
    let b = int("987654321098765432109876543210");
    let (q, r) = a.div_rem(&b).unwrap();
    assert_eq!(q.format(), "12499999886093750001");
    assert_eq!(r.format(), "418595679054205246805420524680");
    assert_eq!(q.mul(&b).add(&r), a);
    for (a, b, q, r) in [
        ("-17", "5", "-3", "-2"), ("17", "-5", "-3", "2"),
        ("-17", "-5", "3", "-2"), ("2", "5", "0", "2"),
        ("-2", "5", "0", "-2"), ("10001", "100", "100", "1"),
        ("0", "-5", "0", "0"), ("100", "10", "10", "0"),
    ] {
        assert_eq!(int(a).div_rem(&int(b)).unwrap(), (int(q), int(r)));
    }
    assert_eq!(a.div_rem(&BigInt::zero()), Err(Error::DivisionByZero));
    assert_eq!(BigInt::zero().div_rem(&BigInt::zero()), Err(Error::DivisionByZero));
}

#[test]
fn integer_operations_agree_with_machine_arithmetic() {
    // Includes both signs and the entire i64 range; i128 is independent
    // of our digit algorithms and can hold their pairwise sums/products.
    let values = [i64::MIN, -98765, -100, -9, -2, -1, 0, 1, 2, 7, 9, 10, 99, 100, 123456, i64::MAX];
    for &a in &values {
        for &b in &values {
            let left = BigInt::from_i64(a);
            let right = BigInt::from_i64(b);
            let x = i128::from(a);
            let y = i128::from(b);
            assert_eq!(left.add(&right).format(), (x + y).to_string());
            assert_eq!(left.sub(&right).format(), (x - y).to_string());
            assert_eq!(left.mul(&right).format(), (x * y).to_string());
            assert_eq!(left.cmp(&right), x.cmp(&y));
            if b != 0 {
                let (q, r) = left.div_rem(&right).unwrap();
                assert_eq!(q.format(), (x / y).to_string());
                assert_eq!(r.format(), (x % y).to_string());
            } else {
                assert_eq!(left.div_rem(&right), Err(Error::DivisionByZero));
            }
        }
    }
}

#[test]
fn decimal_parse_and_print_keep_the_scale() {
    for (input, expected, scale) in [
        ("+0001.2300", "1.2300", 4), ("-000.050", "-0.050", 3),
        ("-000.000", "0.000", 3), ("0", "0", 0), ("123", "123", 0),
        ("123456789012345678901234567890.000001", "123456789012345678901234567890.000001", 6),
    ] {
        let n = dec(input);
        assert_eq!(n.scale(), scale);
        assert_eq!(n.format(), expected);
        assert_eq!(n.to_string(), expected);
        let round_trip = dec(&n.format());
        assert_eq!(round_trip.coefficient(), n.coefficient());
        assert_eq!(round_trip.scale(), n.scale());
    }
    for bad in ["", "+", "-", ".", ".1", "1.", "1.2.3", "1e2", "1 2", " 1", "1,23", "１.２"] {
        assert_eq!(Decimal::parse(bad), Err(Error::InvalidNumber), "{bad}");
    }
    assert_eq!(dec("1.20"), dec("+01.2"));
    assert_eq!(dec("-0.00"), dec("0"));
    assert!(dec("-1.21") < dec("-1.2"));
    assert!(dec("10") > dec("9.9999"));
}

#[test]
fn decimal_arithmetic_keeps_exact_money_values() {
    assert_eq!(dec("0.10").add(&dec("0.20")).format(), "0.30");
    assert_eq!(dec("15.00").sub(&dec("7.125")).format(), "7.875");
    assert_eq!(dec("1.2").sub(&dec("1.20")).format(), "0.00");
    assert_eq!(dec("19.99").mul(&dec("3")).unwrap().format(), "59.97");
    assert_eq!(dec("2.50").mul(&dec("0.20")).unwrap().format(), "0.5000");
    assert_eq!(dec("-1.25").mul(&dec("0.00")).unwrap().format(), "0.0000");
    let a = dec("12345678901234567890.12");
    let b = dec("-98765.4321");
    assert_eq!(a.add(&b).format(), "12345678901234469124.6879");
    assert_eq!(a.sub(&b).format(), "12345678901234666655.5521");
    assert_eq!(a.mul(&b).unwrap().format(), "-1219326311248285321124487.120852");
}

#[test]
fn decimal_rounding_distinguishes_ties_and_signs() {
    use Rounding::{MidpointAwayFromZero as Away, MidpointNearestEven as Even, ToZero};
    for (input, toward_zero, away, even) in [
        ("1.234", "1.23", "1.23", "1.23"),
        ("1.235", "1.23", "1.24", "1.24"),
        ("1.245", "1.24", "1.25", "1.24"),
        ("1.2451", "1.24", "1.25", "1.25"),
        ("-1.235", "-1.23", "-1.24", "-1.24"),
        ("-1.245", "-1.24", "-1.25", "-1.24"),
        ("-0.005", "0.00", "-0.01", "0.00"),
        ("0.0051", "0.00", "0.01", "0.01"),
        ("9.995", "9.99", "10.00", "10.00"),
        ("1.2300", "1.23", "1.23", "1.23"),
    ] {
        let value = dec(input);
        assert_eq!(value.round(2, ToZero).unwrap().format(), toward_zero);
        assert_eq!(value.round(2, Away).unwrap().format(), away);
        assert_eq!(value.round(2, Even).unwrap().format(), even);
    }
    assert_eq!(dec("1.2").round(4, Even).unwrap().format(), "1.2000");
    assert_eq!(dec("-2.5").round(0, Even).unwrap().format(), "-2");
    assert_eq!(dec("-2.5").round(0, Away).unwrap().format(), "-3");
}

#[test]
fn decimal_division_uses_the_full_remainder_and_requested_scale() {
    use Rounding::{MidpointAwayFromZero as Away, MidpointNearestEven as Even, ToZero};
    for (a, b, scale, rule, expected) in [
        ("1", "3", 4, Even, "0.3333"), ("2", "3", 4, Even, "0.6667"),
        ("10.00", "3", 2, Even, "3.33"),
        ("2", "3", 4, ToZero, "0.6666"), ("1.2", "0.0003", 3, Even, "4000.000"),
        ("0.001", "2", 3, Even, "0.000"), ("0.001", "2", 3, Away, "0.001"),
        ("-0.001", "2", 3, Away, "-0.001"), ("0.001", "-2", 3, Away, "-0.001"),
        ("-0.001", "-2", 3, Away, "0.001"), ("0.01", "2", 0, Even, "0"),
        ("1", "8", 2, Even, "0.12"), ("1", "8", 2, Away, "0.13"),
        ("3", "8", 2, Even, "0.38"), ("0", "7", 3, Away, "0.000"),
        ("123456789012345678901234567890.00", "10", 2, Even, "12345678901234567890123456789.00"),
    ] {
        assert_eq!(dec(a).div(&dec(b), scale, rule).unwrap().format(), expected, "{a} / {b}");
    }
    for divisor in ["0", "-0", "0.000"] {
        assert_eq!(dec("5.20").div(&dec(divisor), 2, Even), Err(Error::DivisionByZero));
    }
}

#[test]
fn decimal_scale_limits_are_errors_not_silent_rounding() {
    use Rounding::ToZero;
    let limit = Decimal::new(BigInt::one(), MAX_SCALE).unwrap();
    assert_eq!(limit.scale(), MAX_SCALE);
    assert_eq!(limit.format().len(), MAX_SCALE + 2);
    assert!(limit.format().ends_with("1"));
    assert_eq!(Decimal::parse(&limit.format()).unwrap().coefficient(), &BigInt::one());
    assert_eq!(limit.mul(&dec("1.0")), Err(Error::ScaleTooLarge));
    assert_eq!(Decimal::new(BigInt::one(), MAX_SCALE + 1), Err(Error::ScaleTooLarge));
    assert_eq!(dec("1").round(usize::MAX, ToZero), Err(Error::ScaleTooLarge));
    assert_eq!(dec("1").div(&dec("2"), usize::MAX, ToZero), Err(Error::ScaleTooLarge));
    let too_many = format!("0.{}", "0".repeat(MAX_SCALE + 1));
    assert_eq!(Decimal::parse(&too_many), Err(Error::ScaleTooLarge));
}
