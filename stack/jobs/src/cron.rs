//! Cron times: `minute hour day-of-month month day-of-week`, read as the
//! cron of most Unix systems reads them, and the next instant that matches
//! one in a time zone.
//!
//! Each field is `*`, a number, a range `a-b`, a step `*/n`, `a-b/n` or
//! `a/n` (from `a` to the end), or a list of these joined by commas. Months
//! and weekdays may be written as their first three letters in English
//! (`jan`, `mon`), and Sunday as 0 or 7. As in other crons, when both the
//! day of the month and the day of the week are given (neither starts with
//! `*`), a day matching either one matches. `@yearly`, `@monthly`,
//! `@weekly`, `@daily` and `@hourly` stand for the usual five fields.

use datetime::calendar::Date;
use datetime::zone::Zone;
use datetime::DateTime;
use std::fmt;

/// A cron time, read by `Cron::parse`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cron {
    minutes: u64,
    hours: u64,
    days: u64,
    months: u64,
    weekdays: u64,
    any_day: bool,
    any_weekday: bool,
}

/// Why a cron time was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CronError {
    /// Not five fields (nor one of the `@` names); the count found.
    Fields(usize),
    /// The named field ("minute", "hour", "day", "month", "weekday") is
    /// not a valid list, or a value is out of its range.
    Field(&'static str),
    /// The fields are valid but no date has them, as in `0 0 30 2 *`.
    Never,
}

impl fmt::Display for CronError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CronError::Fields(n) => write!(f, "a cron time has 5 fields, not {n}"),
            CronError::Field(name) => write!(f, "the {name} field is not valid"),
            CronError::Never => write!(f, "no date matches this cron time"),
        }
    }
}

const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
const WEEKDAYS: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];

/// The search for the next time stops after this many seconds (nine
/// years: a 29 February can be eight years from the last one).
const HORIZON: i64 = 9 * 366 * 86_400;

impl Cron {
    pub fn parse(text: &str) -> Result<Cron, CronError> {
        let text = match text.trim() {
            "@yearly" | "@annually" => "0 0 1 1 *",
            "@monthly" => "0 0 1 * *",
            "@weekly" => "0 0 * * 0",
            "@daily" | "@midnight" => "0 0 * * *",
            "@hourly" => "0 * * * *",
            other => other,
        };
        let fields: Vec<&str> = text.split_whitespace().collect();
        let [minute, hour, day, month, weekday] = fields[..] else {
            return Err(CronError::Fields(fields.len()));
        };
        let mut weekdays = list(weekday, 0, 7, &WEEKDAYS, 0).ok_or(CronError::Field("weekday"))?;
        if weekdays & 1 << 7 != 0 {
            weekdays = (weekdays | 1) & !(1 << 7);
        }
        let cron = Cron {
            minutes: list(minute, 0, 59, &[], 0).ok_or(CronError::Field("minute"))?,
            hours: list(hour, 0, 23, &[], 0).ok_or(CronError::Field("hour"))?,
            days: list(day, 1, 31, &[], 0).ok_or(CronError::Field("day"))?,
            months: list(month, 1, 12, &MONTHS, 1).ok_or(CronError::Field("month"))?,
            weekdays,
            any_day: day.starts_with('*'),
            any_weekday: weekday.starts_with('*'),
        };
        // Only the day of the month can rule out every date: a weekday
        // comes every week. 29 February counts, as leap years come.
        if cron.any_weekday && !(1..=12).any(|m| cron.months & 1 << m != 0 && (1..=max_days(m)).any(|d| cron.days & 1 << d != 0)) {
            return Err(CronError::Never);
        }
        Ok(cron)
    }

    /// Whether a wall-clock date and time match.
    pub fn matches(&self, date: Date, hour: u32, minute: u32) -> bool {
        hour < 24 && minute < 60 && self.matches_day(date) && self.hours & 1 << hour != 0 && self.minutes & 1 << minute != 0
    }

    /// The first matching wall-clock minute in `zone` strictly after
    /// `t` (seconds since the epoch), or `None` if there is none in the
    /// next nine years or before year 10000.
    ///
    /// A wall-clock time that never happens, because the clocks go forward
    /// past it, does not run that day. One that happens twice, because the
    /// clocks go back, runs the first time only.
    pub fn next_after(&self, t: i64, zone: &Zone) -> Option<i64> {
        let end = t.checked_add(HORIZON)?;
        // A whole local minute need not start on a whole UTC minute.
        let mut at = t.checked_add(1)?;
        while at <= end {
            let local = DateTime::in_zone(at, 0, zone)?;
            let (hour, minute, second) = local.time();
            let wait = if second != 0 {
                // An offset with seconds (old local mean time).
                i64::from(60 - second)
            } else if !self.matches_day(local.date()) {
                i64::from(86_400 - (hour * 3600 + minute * 60))
            } else if self.hours & 1 << hour == 0 {
                i64::from(3600 - minute * 60)
            } else if self.minutes & 1 << minute != 0 && !repeated(at, zone) {
                return Some(at);
            } else {
                60
            };
            at = jump(at, at + wait, zone);
        }
        None
    }

    fn matches_day(&self, date: Date) -> bool {
        let dom = self.days & 1 << date.day() != 0;
        let dow = self.weekdays & 1 << date.weekday().from_sunday() != 0;
        let day = if self.any_day || self.any_weekday { dom && dow } else { dom || dow };
        day && self.months & 1 << date.month() != 0
    }
}

/// `to`, or the first instant after `from` where the offset changes, if
/// that is sooner: a jump to the next wall-clock hour or day must not pass
/// over minutes that the change brings in.
fn jump(from: i64, to: i64, zone: &Zone) -> i64 {
    let offset = zone.offset(from);
    if zone.offset(to) == offset {
        return to;
    }
    let (mut same, mut changed) = (from, to);
    while changed - same > 1 {
        let middle = same + (changed - same) / 2;
        if zone.offset(middle) == offset {
            same = middle;
        } else {
            changed = middle;
        }
    }
    changed
}

/// Whether the wall-clock time at `at` already happened earlier, before
/// the clocks went back (within the last day).
fn repeated(at: i64, zone: &Zone) -> bool {
    let now = zone.offset(at).seconds();
    let before = zone.offset(at - 86_400).seconds();
    before > now && zone.offset(at - i64::from(before - now)).seconds() == before
}

fn max_days(month: u32) -> u32 {
    datetime::calendar::days_in_month(2000, month)
}

/// One field as a set of bits, `lo` to `hi`. `names[i]` stands for
/// `first + i`.
fn list(text: &str, lo: u32, hi: u32, names: &[&str], first: u32) -> Option<u64> {
    let value = |text: &str| -> Option<u32> {
        if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) {
            return text.parse().ok();
        }
        let position = names.iter().position(|name| name.eq_ignore_ascii_case(text))?;
        Some(first + position as u32)
    };
    let mut bits = 0u64;
    for item in text.split(',') {
        let (range, step) = match item.split_once('/') {
            Some((range, step)) => (range, value(step).filter(|&s| s > 0 && step.bytes().all(|b| b.is_ascii_digit()))?),
            None => (item, 1),
        };
        let (from, to) = match range.split_once('-') {
            _ if range == "*" => (lo, hi),
            Some((a, b)) => (value(a)?, value(b)?),
            None if item.contains('/') => (value(range)?, hi),
            None => (value(range)?, value(range)?),
        };
        if from > to || from < lo || to > hi {
            return None;
        }
        bits |= (from..=to).step_by(step as usize).fold(0, |bits, v| bits | 1 << v);
    }
    Some(bits)
}
