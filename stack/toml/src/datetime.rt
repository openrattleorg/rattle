//! Validation of the date and time texts TOML keeps as values.
//!
//! Owns: `scan`, which measures the date-time text at a byte offset and
//! says how long the valid text is. Never absorbs: turning the text into a
//! calendar value — the reader keeps the text as written.

/// The length in bytes of the date-time text starting at `at`, if it is a
/// valid TOML offset date-time, local date-time, local date or local time.
/// `None` when there is none or a rule is broken: the date must exist,
/// hours below 24, minutes below 60, seconds up to 60 (a leap second) and
/// the offset below 24 hours. As in RFC 3339, `T` and `Z` may be lower case,
/// and one space may stand for `T`.
pub(crate) fn scan(bytes: &[u8], at: usize) -> Option<usize> {
    let rest = bytes.get(at..)?;
    if rest.len() >= 10 && rest[4] == b'-' && rest[7] == b'-' {
        return scan_date(rest);
    }
    if rest.len() >= 3 && rest[2] == b':' {
        return scan_time(rest, false);
    }
    None
}

/// A date `year-month-day`, optionally followed by `T` or one space and a
/// time with an offset. Returns the total length.
fn scan_date(rest: &[u8]) -> Option<usize> {
    if rest.len() < 10 || rest[4] != b'-' || rest[7] != b'-' {
        return None;
    }
    let mut year = 0u32;
    for i in 0..4 {
        let b = *rest.get(i)?;
        if !b.is_ascii_digit() {
            return None;
        }
        year = year * 10 + u32::from(b - b'0');
    }
    let month = two(rest, 5)?;
    let day = two(rest, 8)?;
    if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
        return None;
    }
    let mut len = 10;
    match rest.get(10) {
        Some(b'T' | b't') => {
            len += 1 + scan_time(rest.get(11..)?, true)?;
        }
        Some(b' ') if looks_like_time(rest, 11) => {
            len += 1 + scan_time(rest.get(11..)?, true)?;
        }
        _ => {}
    }
    Some(len)
}

/// A time `hour:minute` with optional `:second` and fraction of a second, and
/// with an offset when `allow_offset` is set. Returns the length.
fn scan_time(rest: &[u8], allow_offset: bool) -> Option<usize> {
    let hour = two(rest, 0)?;
    if rest.get(2) != Some(&b':') {
        return None;
    }
    let minute = two(rest, 3)?;
    if hour >= 24 || minute >= 60 {
        return None;
    }
    if rest.get(5) == Some(&b'.') {
        return None;  // fractional seconds require :ss first
    }
    let mut len = 5;
    if rest.get(5) == Some(&b':') {
        let second = two(rest, 6)?;
        if second > 60 {
            return None;
        }
        len = 8;
        if rest.get(8) == Some(&b'.') {
            let mut i = 9;
            while rest.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
            if i == 9 {
                return None;  // a dot with no digit after it
            }
            len = i;
        }
    }
    if allow_offset {
        match rest.get(len) {
            Some(b'Z' | b'z') => len += 1,
            Some(b'+') | Some(b'-') => {
                let offset_hour = two(rest, len + 1)?;
                if rest.get(len + 3) != Some(&b':') {
                    return None;
                }
                let offset_minute = two(rest, len + 4)?;
                if offset_hour >= 24 || offset_minute >= 60 {
                    return None;
                }
                len += 6;
            }
            _ => {}
        }
    }
    Some(len)
}

/// Whether a time starts at `at`: two digits and a colon.
fn looks_like_time(rest: &[u8], at: usize) -> bool {
    two(rest, at).is_some() && rest.get(at + 2) == Some(&b':')
}

/// Two ASCII digits as a number.
fn two(rest: &[u8], at: usize) -> Option<u32> {
    let [a, b] = rest.get(at..at + 2)? else { return None };
    if !a.is_ascii_digit() || !b.is_ascii_digit() {
        return None;
    }
    Some(u32::from(a - b'0') * 10 + u32::from(b - b'0'))
}

/// Whether `year` has a 29 February: every fourth year, but not a
/// century unless it divides by 400.
fn is_leap(year: u32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// The days in a month (1 to 12) of `year`.
fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
