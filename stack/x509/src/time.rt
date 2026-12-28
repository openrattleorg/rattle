//! UTCTime and GeneralizedTime as RFC 5280 section 4.1.2.5 allows them, and
//! the conversion to seconds since 1970-01-01T00:00:00Z.
//!
//! RFC 5280 narrows both types: the time is in Zulu (`Z`), seconds are always
//! written, and there is no fraction and no offset. Dates up to the end of 2049
//! are UTCTime (`YYMMDDHHMMSSZ`, 13 bytes, a year below 50 means 20YY and 50 or
//! above means 19YY, 4.1.2.5.1), and dates from 2050 on are GeneralizedTime
//! (`YYYYMMDDHHMMSSZ`, 15 bytes, 4.1.2.5.2). A UTCTime that is not 13 bytes, or a
//! GeneralizedTime that is not 15, is refused. The month, day
//! (with leap years), hour, minute and second must exist; second 60 (a leap
//! second) is refused, as RFC 5280 gives seconds as `00` to `59`.
//!
//! One rule is relaxed: RFC 5280 wants a GeneralizedTime only from 2050, but a
//! root in the Mozilla store (Certum Trusted Network CA 2) writes both of its
//! dates, 2011 and 2046, as GeneralizedTime, so a GeneralizedTime is read for
//! any year from 1950 (the first year a UTCTime can name). The two forms of one
//! date are not a danger here: names and algorithms are compared as bytes, and
//! the signature covers the bytes as sent.

use crate::der::{tag, Tlv};
use crate::error::{Error, Result};

/// Seconds since 1970-01-01T00:00:00Z. Negative before.
pub type UnixTime = i64;

/// The time in a UTCTime or GeneralizedTime element.
pub fn parse(tlv: Tlv<'_>) -> Result<UnixTime> {
    match tlv.tag {
        tag::UTC_TIME => parse_utc(tlv.content),
        tag::GENERALIZED_TIME => parse_generalized(tlv.content),
        _ => Err(Error::UnexpectedTag),
    }
}

fn digits(bytes: &[u8]) -> Result<u32> {
    let mut value = 0u32;
    for &b in bytes {
        if !b.is_ascii_digit() {
            return Err(Error::BadTime);
        }
        value = value * 10 + u32::from(b - b'0');
    }
    Ok(value)
}

/// The content of a UTCTime, `YYMMDDHHMMSSZ`.
pub fn parse_utc(content: &[u8]) -> Result<UnixTime> {
    if content.len() != 13 || content[12] != b'Z' {
        return Err(Error::BadTime);
    }
    let yy = digits(&content[0..2])?;
    let year = if yy < 50 { 2000 + yy } else { 1900 + yy };
    finish(year, &content[2..12])
}

/// The content of a GeneralizedTime, `YYYYMMDDHHMMSSZ`, for the year 1950 or later.
pub fn parse_generalized(content: &[u8]) -> Result<UnixTime> {
    if content.len() != 15 || content[14] != b'Z' {
        return Err(Error::BadTime);
    }
    let year = digits(&content[0..4])?;
    if year < 1950 {
        return Err(Error::BadTime);
    }
    finish(year, &content[4..14])
}

/// `MMDDHHMMSS` of a year.
fn finish(year: u32, rest: &[u8]) -> Result<UnixTime> {
    let month = digits(&rest[0..2])?;
    let day = digits(&rest[2..4])?;
    let hour = digits(&rest[4..6])?;
    let minute = digits(&rest[6..8])?;
    let second = digits(&rest[8..10])?;
    if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
        return Err(Error::BadTime);
    }
    if hour > 23 || minute > 59 || second > 59 {
        return Err(Error::BadTime);
    }
    let days = days_from_civil(i64::from(year), i64::from(month), i64::from(day));
    Ok(days * 86_400 + i64::from(hour) * 3600 + i64::from(minute) * 60 + i64::from(second))
}

fn is_leap(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if is_leap(year) => 29,
        _ => 28,
    }
}

/// Days from 1970-01-01 to the given civil date (proleptic Gregorian).
/// After Howard Hinnant's `days_from_civil`.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}
