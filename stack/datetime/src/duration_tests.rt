//! ISO 8601 durations: the standard's examples, malformed text, the
//! overflow limit, round trips, and adding to a date with the month's end
//! clamped.

use crate::calendar::Date;
use crate::duration::Duration;

fn d(text: &str) -> Duration {
    Duration::parse(text).unwrap()
}

fn date(year: i64, month: u32, day: u32) -> Date {
    Date::new(year, month, day).unwrap()
}

#[test]
fn the_standard_examples_parse_and_format() {
    let full = d("P3Y6M4DT12H30M5S");
    assert_eq!((full.years(), full.months(), full.days(), full.hours(), full.minutes(), full.seconds(), full.nanos()), (3, 6, 4, 12, 30, 5, 0));
    assert!(!full.is_negative());
    assert_eq!(full.format(), "P3Y6M4DT12H30M5S");
    assert_eq!(d("P23D").days(), 23);
    assert_eq!(d("P4Y").years(), 4);
    assert_eq!(d("PT1H30M").format(), "PT1H30M");
    // The weeks form stands alone.
    let weeks = d("P2W");
    assert_eq!(weeks.weeks(), 2);
    assert_eq!(weeks.format(), "P2W");
    // A fraction on the seconds, dot or comma, cut past nine digits.
    let half = d("PT0.5S");
    assert_eq!((half.seconds(), half.nanos()), (0, 500_000_000));
    assert_eq!(half.format(), "PT0.5S");
    assert_eq!(d("PT0,5S"), half);
    assert_eq!(d("PT1.1234567899S").nanos(), 123_456_789);
    assert_eq!(d("PT1.000000000S").nanos(), 0);
    assert_eq!(d("PT1.500S").format(), "PT1.5S");
    // A leading minus.
    let back = d("-P1Y2M3DT4H5M6.7S");
    assert!(back.is_negative());
    assert_eq!(back.format(), "-P1Y2M3DT4H5M6.7S");
    assert_eq!(d("-P2W").format(), "-P2W");
    assert_eq!(d("-PT0.5S").nanos(), 500_000_000);
}

#[test]
fn malformed_durations_are_refused() {
    for text in [
        // Empty: no fields at all, or a `T` with no time field.
        "", "P", "PT", "-P", "-PT", "P1DT",
        // The designators are upper case, and the text starts at `P`.
        "p1d", "1D", "+P1D", "P-1D", "P 1D", "P1 D",
        // Out of order or repeated fields.
        "P1Y2Y", "P1M2Y", "P1D1Y", "P1D2D", "PT1H2H", "PT1M2H", "PT1M2M", "PT1S2S", "PT1S2H", "P1D2H",
        // A dangling number, an unknown designator.
        "P1Y2", "P1X", "PT1H2",
        // The weeks form stands alone, and `W` is not a time designator.
        "P1W2D", "P1Y1W", "P1WT", "PT1W", "PW",
        // A fraction only on the seconds, with digits after the separator.
        "P1.5Y", "P1,5D", "PT1.5H", "PT1.5M", "PT.S", "PT1.S", "PT.5S", "PT1.5", "PT1.5X", "PT1..5S",
    ] {
        assert_eq!(Duration::parse(text), None, "{text:?}");
    }
    // A number that does not fit in a `u64` overflows; the largest one fits.
    for text in ["P99999999999999999999Y", "PT99999999999999999999S", "P99999999999999999999W", "P18446744073709551616D"] {
        assert_eq!(Duration::parse(text), None, "{text:?}");
    }
    assert!(Duration::parse("P18446744073709551615D").is_some());
    assert!(Duration::parse("P18446744073709551615W").is_some());
    assert!(Duration::parse("PT18446744073709551615H").is_some());
}

#[test]
fn a_zero_duration_is_never_negative_and_formats_as_pt0s() {
    for text in ["PT0S", "P0D", "P0Y", "P0W", "PT0.0S", "-PT0S", "-P0D", "-P0W"] {
        let zero = d(text);
        assert!(!zero.is_negative(), "{text}");
        assert_eq!(zero, d("PT0S"), "{text}");
        assert_eq!(zero.format(), "PT0S", "{text}");
    }
}

#[test]
fn only_a_duration_without_years_and_months_converts_to_seconds() {
    assert_eq!(d("P1Y").to_seconds(), None);
    assert_eq!(d("P1M").to_seconds(), None);
    assert_eq!(d("P1Y1D").to_seconds(), None);
    assert_eq!(d("-P1M").to_seconds(), None);
    assert_eq!(d("P2W").to_seconds(), Some((1_209_600, 0)));
    assert_eq!(d("P1D").to_seconds(), Some((86_400, 0)));
    assert_eq!(d("PT1H30M").to_seconds(), Some((5_400, 0)));
    assert_eq!(d("PT1.5S").to_seconds(), Some((1, 500_000_000)));
    assert_eq!(d("-PT1.5S").to_seconds(), Some((-2, 500_000_000)));
    assert_eq!(d("PT0.000000001S").to_seconds(), Some((0, 1)));
    assert_eq!(d("-PT0.000000001S").to_seconds(), Some((-1, 999_999_999)));
    // The fields fit in a `u64`, but the total does not fit in an `i64` of seconds.
    assert_eq!(d("P18446744073709551615D").to_seconds(), None);
}

#[test]
fn adding_a_duration_to_a_date_clamps_to_the_months_end() {
    // 31 January plus a month is the last day of February.
    assert_eq!(d("P1M").add_to_date(date(2024, 1, 31)), Some(date(2024, 2, 29))); // a leap year
    assert_eq!(d("P1M").add_to_date(date(2023, 1, 31)), Some(date(2023, 2, 28)));
    // The years and months are applied together, with one clamp at the end.
    assert_eq!(d("P2M").add_to_date(date(2024, 1, 31)), Some(date(2024, 3, 31)));
    assert_eq!(d("P1Y1M").add_to_date(date(2024, 1, 31)), Some(date(2025, 2, 28)));
    assert_eq!(d("P1Y").add_to_date(date(2024, 2, 29)), Some(date(2025, 2, 28)));
    // Then the weeks and days.
    assert_eq!(d("P1M1D").add_to_date(date(2024, 1, 31)), Some(date(2024, 3, 1)));
    assert_eq!(d("P2W").add_to_date(date(2024, 1, 31)), Some(date(2024, 2, 14)));
    assert_eq!(d("P30D").add_to_date(date(2024, 1, 31)), Some(date(2024, 3, 1)));
    // A negative duration clamps going back, too.
    assert_eq!(d("-P1M").add_to_date(date(2024, 3, 31)), Some(date(2024, 2, 29)));
    assert_eq!(d("-P1D").add_to_date(date(2024, 3, 1)), Some(date(2024, 2, 29)));
    assert_eq!(d("-P1Y").add_to_date(date(2024, 2, 29)), Some(date(2023, 2, 28)));
    // The proleptic calendar reaches before year 0000.
    assert_eq!(d("P1M").add_to_date(date(0, 1, 31)), Some(date(0, 2, 29)));
    assert_eq!(d("P1M").add_to_date(date(-1, 12, 31)), Some(date(0, 1, 31)));
    // A time of day cannot be added to a date, and the zero duration changes nothing.
    assert_eq!(d("PT1H").add_to_date(date(2024, 1, 1)), None);
    assert_eq!(d("P1DT1H").add_to_date(date(2024, 1, 1)), None);
    assert_eq!(d("PT0S").add_to_date(date(2024, 1, 31)), Some(date(2024, 1, 31)));
    // A day count that does not fit is refused.
    assert_eq!(d("P18446744073709551615D").add_to_date(date(2024, 1, 1)), None);
}

#[test]
fn huge_years_and_months_are_refused_when_adding_to_a_date() {
    // The clamped date's day count would overflow an `i64` inside
    // `days_from_civil`, so these are refused instead of panicking.
    assert_eq!(d("P30000000000000000Y").add_to_date(date(2024, 1, 1)), None);
    assert_eq!(d("P1000000000000000000M").add_to_date(date(2024, 1, 1)), None);
    assert_eq!(d("-P30000000000000000Y").add_to_date(date(2024, 1, 1)), None);
    assert_eq!(d("-P1000000000000000000M").add_to_date(date(2024, 1, 1)), None);
    // A large duration whose day count still fits works.
    assert_eq!(d("P100000Y").add_to_date(date(2024, 1, 31)), Some(date(102024, 1, 31)));
    // The zero duration changes nothing, even at the ends of the
    // day-count range the calendar can count to.
    let top = Date::from_days(i64::MAX - 719_468);
    assert_eq!(d("PT0S").add_to_date(top), Some(top));
    let bottom = Date::from_days(i64::MIN);
    assert_eq!(d("PT0S").add_to_date(bottom), Some(bottom));
}

#[test]
fn format_then_parse_gives_the_duration_back() {
    for text in [
        "PT0S", "P1D", "P1Y", "P1M", "PT1S", "P1Y2M3DT4H5M6S", "P2W", "-P2W", "-P1D",
        "PT0.5S", "-PT0.5S", "PT1.000000001S", "PT1.500S", "P10Y10M10DT10H10M10.123456789S",
        "-P3Y6M4DT12H30M5S", "P18446744073709551615D", "PT18446744073709551615H", "P0003Y",
    ] {
        let d = d(text);
        let written = d.format();
        assert_eq!(Duration::parse(&written), Some(d), "{text} -> {written}");
    }
    // A sweep over the fields, including the zeros that format leaves out.
    for (y, mo, dy, h, mi, s) in [
        (0u64, 0, 0, 0, 0, 0),
        (1, 0, 0, 0, 0, 0),
        (0, 1, 0, 0, 0, 0),
        (0, 0, 1, 0, 0, 0),
        (0, 0, 0, 1, 0, 0),
        (0, 0, 0, 0, 1, 0),
        (0, 0, 0, 0, 0, 1),
        (1, 2, 3, 4, 5, 6),
        (9, 9, 9, 9, 9, 9),
    ] {
        let text = format!("P{y}Y{mo}M{dy}DT{h}H{mi}M{s}S");
        let d = d(&text);
        assert_eq!(Duration::parse(&d.format()), Some(d), "{text}");
    }
    for sign in ["", "-"] {
        for weeks in [1u64, 2, 52] {
            let text = format!("{sign}P{weeks}W");
            let d = d(&text);
            assert_eq!(Duration::parse(&d.format()), Some(d), "{text}");
        }
    }
}
