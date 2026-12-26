//! The proleptic Gregorian calendar: dates and weekdays, counted in days
//! from 1970-01-01.
//!
//! Owns: `Date`, `Weekday`, leap years and month lengths, and the day
//! counts both ways (Howard Hinnant's `days_from_civil` and
//! `civil_from_days`). Never absorbs: times of day or zones (`datetime`,
//! `zone`).

/// Whether `year` has a 29 February: every fourth year, but not a
/// century unless it divides by 400.
pub fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// The days in a month (1 to 12) of `year`.
pub fn days_in_month(year: i64, month: u32) -> u32 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days since 1970-01-01 of a calendar date (computed in `i128` to avoid overflow).
pub fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { i128::from(year) - 1 } else { i128::from(year) };
    let era = y.div_euclid(400);
    let year_of_era = y.rem_euclid(400);
    let month_from_march = (i128::from(month) + 9) % 12;
    let day_of_year = (153 * month_from_march + 2) / 5 + i128::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    (era * 146_097 + day_of_era - 719_468).clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64
}

/// Year, month (1 to 12) and day of the month, `days` after 1970-01-01 (computed in `i128` to avoid overflow).
pub fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = i128::from(days) + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // Months counted from March, so that February is the last and the leap day its end.
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_from_march + 2) / 5 + 1) as u32;
    let month = if month_from_march < 10 { month_from_march + 3 } else { month_from_march - 9 } as u32;
    let year = (year_of_era + era * 400 + i128::from(month <= 2)).clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64;
    (year, month, day)
}

/// A day of the week.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Weekday {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

const WEEK: [Weekday; 7] = [
    Weekday::Sunday,
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
];

impl Weekday {
    /// 0 for Sunday to 6 for Saturday.
    pub fn from_sunday(self) -> u32 {
        self as u32
    }
}

/// A calendar date that exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    year: i64,
    month: u32,
    day: u32,
}

impl Date {
    /// The date, if that day is in that month of that year.
    pub fn new(year: i64, month: u32, day: u32) -> Option<Date> {
        let exists = (1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month);
        exists.then_some(Date { year, month, day })
    }

    /// The date `days` after 1970-01-01.
    pub fn from_days(days: i64) -> Date {
        let (year, month, day) = civil_from_days(days);
        Date { year, month, day }
    }

    /// The days since 1970-01-01.
    pub fn days(self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
    }

    pub fn year(self) -> i64 {
        self.year
    }

    pub fn month(self) -> u32 {
        self.month
    }

    pub fn day(self) -> u32 {
        self.day
    }

    pub fn weekday(self) -> Weekday {
        // 1970-01-01 was a Thursday.
        WEEK[(i128::from(self.days()) + 4).rem_euclid(7) as usize]
    }

    /// The date `n` days later (or earlier, for a negative `n`).
    pub fn add_days(self, n: i64) -> Date {
        Date::from_days(self.days().saturating_add(n))
    }

    /// The `week`th (1 to 4; 5 is the last) `weekday` of a month, as POSIX
    /// time zone rules name the days the clocks change.
    pub fn nth_weekday(year: i64, month: u32, week: u32, weekday: Weekday) -> Option<Date> {
        let first = Date::new(year, month, 1)?;
        if !(1..=5).contains(&week) {
            return None;
        }
        let mut day = 1 + (7 + weekday.from_sunday() - first.weekday().from_sunday()) % 7 + 7 * (week - 1);
        if day > days_in_month(year, month) {
            day -= 7;
        }
        Date::new(year, month, day)
    }
}
