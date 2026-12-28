//! The time stamp of a line: RFC 3339 in UTC, from `SystemTime`, with no
//! library.
//!
//! Owns: `rfc3339`.
//! Never absorbs: reading the clock, which the logger does.
//! The text is `2024-02-29T23:59:59.123Z` (RFC 3339 section 5.6, `Z` for UTC,
//! three digits of fraction, cut and not rounded). The calendar is
//! `datetime::calendar`. A time before 1970 is rounded down, as after 1970. The
//! format has four digits for the year, so a time outside 0000-01-01 to
//! 9999-12-31 is held at the nearest end instead of being written wrongly.

use std::time::{SystemTime, UNIX_EPOCH};

const DAY_MS: i128 = 86_400_000;
/// 0000-01-01 and 9999-12-31, as days from 1970-01-01.
const FIRST_DAY: i128 = -719_528;
const LAST_DAY: i128 = 2_932_896;

pub fn rfc3339(time: SystemTime) -> String {
    let ms: i128 = match time.duration_since(UNIX_EPOCH) {
        Ok(after) => after.as_millis() as i128,
        // Before 1970: the distance is rounded up, so the time is rounded down.
        Err(before) => -(before.duration().as_nanos().div_ceil(1_000_000) as i128),
    };
    let ms = ms.clamp(FIRST_DAY * DAY_MS, (LAST_DAY + 1) * DAY_MS - 1);
    let (days, rest) = (ms.div_euclid(DAY_MS) as i64, ms.rem_euclid(DAY_MS) as u32);
    let (year, month, day) = civil(days);
    let (secs, millis) = (rest / 1000, rest % 1000);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{millis:03}Z",
        secs / 3600,
        secs / 60 % 60,
        secs % 60
    )
}

/// Year, month (1 to 12) and day of the month, `days` after 1970-01-01.
pub(crate) use datetime::calendar::civil_from_days as civil;
