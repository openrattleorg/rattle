//! Patterns against the RFC 3339 examples, the field limits and the edges
//! of the calendar.

use crate::calendar::Date;
use crate::pattern::{format, format_with, parse, parse_with, Words};
use crate::zone::Offset;
use crate::DateTime;

fn at(seconds: i64, nanos: u32, offset: i32) -> DateTime {
    DateTime::from_unix(seconds, nanos, Offset::east(offset).unwrap()).unwrap()
}

fn midnight(year: i64, month: u32, day: u32) -> DateTime {
    DateTime::new(Date::new(year, month, day).unwrap(), 0, 0, 0, 0, Offset::UTC).unwrap()
}

#[test]
fn the_rfc3339_examples_round_trip_through_a_pattern() {
    let plain = "%Y-%m-%dT%H:%M:%S%z";
    assert_eq!(format(at(784_111_777, 0, 0), plain).as_deref(), Some("1994-11-06T08:49:37Z"));
    assert_eq!(parse("1994-11-06T08:49:37Z", plain), Some(at(784_111_777, 0, 0)));
    let fraction = "%Y-%m-%dT%H:%M:%S.%f%z";
    assert_eq!(
        format(at(784_111_777, 500_000_000, -18_000), fraction).as_deref(),
        Some("1994-11-06T03:49:37.5-05:00")
    );
    assert_eq!(
        parse("1994-11-06T03:49:37.5-05:00", fraction),
        Some(at(784_111_777, 500_000_000, -18_000))
    );
}

#[test]
fn weekday_and_month_names_are_english_and_must_agree() {
    // 1994-11-06 was a Sunday, as the HTTP date `Sun, 06 Nov 1994` says.
    let sunday = at(784_111_777, 0, 0);
    assert_eq!(
        format(sunday, "%A, %B %d, %Y %H:%M:%S").as_deref(),
        Some("Sunday, November 06, 1994 08:49:37")
    );
    assert_eq!(format(sunday, "%a %b %d %Y").as_deref(), Some("Sun Nov 06 1994"));
    assert_eq!(
        parse("Sunday, November 06, 1994 08:49:37", "%A, %B %d, %Y %H:%M:%S"),
        Some(sunday)
    );
    assert_eq!(parse("Sun Nov 06 1994", "%a %b %d %Y"), Some(midnight(1994, 11, 6)));
    // The name is read but must be the weekday of the date, and matching is
    // case sensitive.
    assert_eq!(parse("Monday, November 06, 1994 08:49:37", "%A, %B %d, %Y %H:%M:%S"), None);
    assert_eq!(parse("sunday, November 06, 1994 08:49:37", "%A, %B %d, %Y %H:%M:%S"), None);
    assert_eq!(parse("Thursday 1970-01-01", "%A %Y-%m-%d"), Some(midnight(1970, 1, 1)));
    assert_eq!(parse("Friday 1970-01-01", "%A %Y-%m-%d"), None);
}

#[test]
fn the_ends_of_the_calendar_and_out_of_range_values() {
    let pattern = "%Y-%m-%dT%H:%M:%S%z";
    assert_eq!(format(at(-62_167_219_200, 0, 0), pattern).as_deref(), Some("0000-01-01T00:00:00Z"));
    assert_eq!(format(at(253_402_300_799, 0, 0), pattern).as_deref(), Some("9999-12-31T23:59:59Z"));
    assert_eq!(parse("0000-01-01T00:00:00Z", pattern), Some(at(-62_167_219_200, 0, 0)));
    assert_eq!(parse("9999-12-31T23:59:59Z", pattern), Some(at(253_402_300_799, 0, 0)));
    // A leap day exists; the same date in a common year does not.
    assert_eq!(parse("2024-02-29T00:00:00Z", pattern), Some(midnight(2024, 2, 29)));
    for text in [
        "2023-02-29T00:00:00Z",
        "2024-13-01T00:00:00Z",
        "2024-00-01T00:00:00Z",
        "2024-01-00T00:00:00Z",
        "2024-01-32T00:00:00Z",
        "2024-04-31T00:00:00Z",
        "2024-01-01T24:00:00Z",
        "2024-01-01T00:60:00Z",
        "2024-01-01T00:00:60Z",
        "2024-01-01T00:00:00+24:00",
        "2024-01-01T00:00:00+05:60",
    ] {
        assert_eq!(parse(text, pattern), None, "{text:?}");
    }
}

#[test]
fn malformed_text_and_trailing_text_are_refused() {
    let pattern = "%Y-%m-%dT%H:%M:%S%z";
    for text in [
        "",
        "1994-11-06",
        "1994-1-06T08:49:37Z",
        "1994-11-06 08:49:37Z",
        "1994-11-06T08:49:37",
        "1994-11-06T08:49:37ZZ",
        " 1994-11-06T08:49:37Z",
        "1994-11-06T08:49:37+0500",
        "1994-11-06T08:49:37+5:00",
        "1994-11-06T08:49:37+05:00extra",
    ] {
        assert_eq!(parse(text, pattern), None, "{text:?}");
    }
}

#[test]
fn unknown_fields_and_repeated_fields_are_refused() {
    let time = at(784_111_777, 0, 0);
    for pattern in ["%Q", "%", "%Y%", "%y", "%Y %Y", "%m %B", "%a %A", "%H %H"] {
        assert_eq!(format(time, pattern), None, "{pattern:?}");
        assert_eq!(parse("1994-11-06T08:49:37Z", pattern), None, "{pattern:?}");
    }
    // `%%` is a literal percent, and a pattern of only text is allowed.
    assert_eq!(format(time, "100%% %Y").as_deref(), Some("100% 1994"));
    assert_eq!(parse("100% 1994", "100%% %Y"), Some(midnight(1994, 1, 1)));
    assert_eq!(format(time, "").as_deref(), Some(""));
    assert_eq!(parse("", ""), Some(midnight(1970, 1, 1)));
    assert_eq!(parse("today!", "today"), None);
}

#[test]
fn the_fraction_is_one_to_nine_digits() {
    let pattern = "%Y-%m-%dT%H:%M:%S.%f%z";
    // No nanoseconds is written as a single zero; trailing zeros are cut.
    assert_eq!(format(at(784_111_777, 0, 0), pattern).as_deref(), Some("1994-11-06T08:49:37.0Z"));
    assert_eq!(
        format(at(784_111_777, 120_000_000, 0), pattern).as_deref(),
        Some("1994-11-06T08:49:37.12Z")
    );
    assert_eq!(parse("1994-11-06T08:49:37.12Z", pattern), Some(at(784_111_777, 120_000_000, 0)));
    assert_eq!(
        parse("1994-11-06T08:49:37.123456789Z", pattern),
        Some(at(784_111_777, 123_456_789, 0))
    );
    // No digit, or more than nine, is refused.
    assert_eq!(parse("1994-11-06T08:49:37.Z", pattern), None);
    assert_eq!(parse("1994-11-06T08:49:37.1234567890Z", pattern), None);
}

#[test]
fn the_offset_is_z_or_plus_minus_hh_mm() {
    assert_eq!(format(at(0, 0, 0), "%z").as_deref(), Some("Z"));
    assert_eq!(format(at(0, 0, 5 * 3600 + 1800), "%z").as_deref(), Some("+05:30"));
    assert_eq!(format(at(0, 0, -(9 * 3600 + 30 * 60)), "%z").as_deref(), Some("-09:30"));
    // An offset with seconds is written in whole minutes, its seconds
    // dropped, so parsing its output gives a slightly different instant.
    assert_eq!(format(at(0, 0, 3661), "%z").as_deref(), Some("+01:01"));
    assert_eq!(parse("+01:01", "%z").map(|t| t.offset().seconds()), Some(3660));
    assert_eq!(parse("z", "%z").map(|t| t.offset().seconds()), Some(0));
    for text in ["", "+", "05:00", "+5:00", "+0500", "+24:00", "+05:60", "UTC"] {
        assert_eq!(parse(text, "%z"), None, "{text:?}");
    }
}

#[test]
fn fields_the_pattern_does_not_name_take_the_defaults() {
    assert_eq!(parse("06/11/1994", "%d/%m/%Y"), Some(midnight(1994, 11, 6)));
    assert_eq!(
        parse("08:49", "%H:%M"),
        Some(DateTime::new(Date::new(1970, 1, 1).unwrap(), 8, 49, 0, 0, Offset::UTC).unwrap())
    );
    assert_eq!(parse("Z", "%z"), Some(midnight(1970, 1, 1)));
}

#[test]
fn a_pattern_round_trips_across_the_calendar() {
    let pattern = "%Y-%m-%dT%H:%M:%S.%f%z";
    for t in (-62_167_132_800i64..253_402_200_000).step_by(98_765_431) {
        for (nanos, offset) in [(0, 0), (1, -3600), (999_999_999, 45 * 60), (250_000_000, -(9 * 3600 + 30 * 60))] {
            let Some(time) = DateTime::from_unix(t, nanos, Offset::east(offset).unwrap()) else {
                continue;
            };
            let text = format(time, pattern).unwrap();
            assert_eq!(parse(&text, pattern), Some(time), "{t}");
        }
    }
}

#[test]
fn literal_text_may_be_non_ascii() {
    let time = at(784_111_777, 0, 0);
    assert_eq!(format(time, "café %Y-%m-%d").as_deref(), Some("café 1994-11-06"));
    assert_eq!(parse("café 1994-11-06", "café %Y-%m-%d"), Some(midnight(1994, 11, 6)));
}

const CZECH: Words<'static> = Words {
    weekdays: [
        ("ne", "neděle"), ("po", "pondělí"), ("út", "úterý"), ("st", "středa"),
        ("čt", "čtvrtek"), ("pá", "pátek"), ("so", "sobota"),
    ],
    months: [
        ("led", "leden"), ("úno", "únor"), ("bře", "březen"), ("dub", "duben"),
        ("kvě", "květen"), ("čvn", "červen"), ("čvc", "červenec"), ("srp", "srpen"),
        ("zář", "září"), ("říj", "říjen"), ("lis", "listopad"), ("pro", "prosinec"),
    ],
};

#[test]
fn patterns_use_the_callers_short_and_full_names() {
    let leap_day = midnight(2024, 2, 29);
    for (pattern, text) in [("%a %d %b %Y", "čt 29 úno 2024"), ("%A %d %B %Y", "čtvrtek 29 únor 2024")] {
        assert_eq!(format_with(leap_day, pattern, &CZECH).as_deref(), Some(text));
        assert_eq!(parse_with(text, pattern, &CZECH), Some(leap_day));
        assert_eq!(parse(text, pattern), None);
    }
    for text in ["pá 29 úno 2024", "Čt 29 úno 2024", "čt 29 Feb 2024", "čt 29 úno 2024!"] {
        assert_eq!(parse_with(text, "%a %d %b %Y", &CZECH), None, "{text}");
    }
}

#[test]
fn the_rest_of_the_pattern_distinguishes_names_with_a_common_prefix() {
    let june = midnight(2024, 6, 1);
    let july = midnight(2024, 7, 1);
    for (time, pattern, text) in [
        (june, "%B %Y", "červen 2024"),
        (july, "%B %Y", "červenec 2024"),
        (june, "%Bec %Y", "červenec 2024"),
    ] {
        assert_eq!(format_with(time, pattern, &CZECH).as_deref(), Some(text));
        assert_eq!(parse_with(text, pattern, &CZECH), Some(time));
    }
    let mut words = CZECH;
    words.weekdays[2].0 = "T";
    words.weekdays[4].0 = "Th";
    let thursday = midnight(2024, 2, 29);
    assert_eq!(format_with(thursday, "%a", &words).as_deref(), Some("Th"));
    assert_eq!(parse_with("Th 29 úno 2024", "%a %d %b %Y", &words), Some(thursday));
}

#[test]
fn an_empty_name_cannot_stand_for_a_month() {
    let mut words = CZECH;
    words.months[0].0 = "";
    assert_eq!(parse_with("", "%b", &words), None);
    assert_eq!(format_with(midnight(1970, 1, 1), "%b", &words), None);
}

#[test]
fn two_possible_dates_are_refused() {
    // 1 January 1970 was Thursday, 1 February was Sunday.
    let mut words = CZECH;
    words.months[0].1 = "A";
    words.months[1].1 = "AB";
    words.weekdays[4].1 = "BC";
    words.weekdays[0].1 = "C";
    assert_eq!(parse_with("ABC", "%B%A", &words), None);
    assert_eq!(parse_with("A BC", "%B %A", &words), Some(midnight(1970, 1, 1)));
    assert_eq!(parse_with("AB C", "%B %A", &words), Some(midnight(1970, 2, 1)));
}
