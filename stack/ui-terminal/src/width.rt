//! How many cells text takes in a terminal.
//!
//! Owns: the width of a character (`table`), the clusters drawn as one, and
//! which characters could drive a terminal. Never absorbs: layout.
//! Terminals disagree on joined emoji, so `paint` never trusts the cursor
//! after a character that is not plain ASCII.

mod table;

use std::cmp::Ordering;
use table::{WIDE, ZERO};

const JOINER: char = '\u{200d}';

fn within(ranges: &[(u32, u32)], c: char) -> bool {
    let c = c as u32;
    ranges
        .binary_search_by(|&(first, last)| {
            if last < c {
                Ordering::Less
            } else if first > c {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        })
        .is_ok()
}

/// The cells `c` takes: 0 for a mark, 2 for a wide character, else 1.
pub fn char_width(c: char) -> usize {
    if c.is_ascii() {
        1
    } else if within(ZERO, c) {
        0
    } else if within(WIDE, c) {
        2
    } else {
        1
    }
}

/// A character that must never reach the terminal as it is: a control, a
/// line or paragraph separator, or a mark that reorders the line.
pub fn drives_terminal(c: char) -> bool {
    c.is_control()
        || matches!(c as u32, 0x061c | 0x200e | 0x200f | 0x2028..=0x202e | 0x2066..=0x2069)
}

/// Splits `text` into what is drawn as one: a character with its marks, a
/// flag, or emoji held together by joiners.
pub fn clusters(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let end = first_cluster(rest)?;
        let (cluster, after) = rest.split_at(end);
        rest = after;
        Some(cluster)
    })
}

fn first_cluster(text: &str) -> Option<usize> {
    let flag = |c: char| ('\u{1f1e6}'..='\u{1f1ff}').contains(&c);
    let tone = |c: char| ('\u{1f3fb}'..='\u{1f3ff}').contains(&c);
    let mut chars = text.char_indices().peekable();
    let (_, first) = chars.next()?;
    let mut last = first;
    let mut end = first.len_utf8();
    if drives_terminal(first) {
        return Some(end);
    }
    if flag(first) && chars.peek().is_some_and(|&(_, c)| flag(c)) {
        chars.next();
        end += first.len_utf8();
    }
    for (at, c) in chars {
        let joined = last == JOINER && char_width(c) == 2;
        let toned = tone(c) && char_width(first) == 2;
        if drives_terminal(c) || !(char_width(c) == 0 || joined || toned) {
            break;
        }
        last = c;
        end = at + c.len_utf8();
    }
    Some(end)
}

/// The cells a cluster takes, which its first character decides, but for a
/// flag, made of two characters that are narrow alone.
pub fn cluster_width(cluster: &str) -> usize {
    let mut chars = cluster.chars();
    let Some(first) = chars.next() else { return 0 };
    if chars.next().is_some_and(|c| ('\u{1f1e6}'..='\u{1f1ff}').contains(&c)) {
        return 2;
    }
    char_width(first)
}
