// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Reads what the compiler prints about errors and warnings:
//!
//! ```text
//! error[E0382]: `x` is used after it was moved
//!  --> src/lib.rt:2:5
//!   |
//! 2 |     x
//!   |     ^
//! note: the move is at src/lib.rt:1:9
//! ```

/// A place in a file, with lines and columns from 1 and columns in characters.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub path: String,
    pub line: usize,
    pub column: usize,
    /// How many characters are underlined.
    pub width: usize,
}

#[derive(Debug, PartialEq)]
pub struct Problem {
    pub is_error: bool,
    pub code: Option<String>,
    pub message: String,
    pub place: Place,
    /// Other places, and what each is.
    pub notes: Vec<(String, Place)>,
}

/// The problems in a report that have a place, in order.
pub fn problems(report: &str) -> Vec<Problem> {
    let lines: Vec<&str> = report.lines().collect();
    let mut problems: Vec<Problem> = Vec::new();
    // A heading whose place has not come yet.
    let mut heading: Option<(bool, Option<String>, String)> = None;
    let mut at = 0;
    while let Some(&line) = lines.get(at) {
        let excerpt = &lines[at + 1..];
        at += 1;
        if let Some(found) = start(line) {
            heading = Some(found);
        } else if let Some(place) = line.trim_start().strip_prefix("--> ") {
            if let (Some(place), Some((is_error, code, message))) = (place_of(place, excerpt), heading.take()) {
                problems.push(Problem { is_error, code, message, place, notes: Vec::new() });
            }
        } else if let Some(note) = line.strip_prefix("note: ") {
            let Some(problem) = problems.last_mut().filter(|_| heading.is_none()) else {
                continue;
            };
            let place = note.rsplit_once(" at ").and_then(|(words, place)| Some((words, place_of(place, excerpt)?)));
            match place {
                Some((words, place)) => problem.notes.push((words.to_owned(), place)),
                None => problem.message.push_str(&format!("\n{note}")),
            }
        } else if let Some((_, _, message)) = &mut heading {
            // A message of several lines.
            message.push_str(&format!("\n{line}"));
        }
    }
    problems
}

/// `error: MESSAGE`, `error[CODE]: MESSAGE`, and the same with `warning`.
fn start(line: &str) -> Option<(bool, Option<String>, String)> {
    let (is_error, rest) = match line.strip_prefix("error") {
        Some(rest) => (true, rest),
        None => (false, line.strip_prefix("warning")?),
    };
    if let Some(message) = rest.strip_prefix(": ") {
        return Some((is_error, None, message.to_owned()));
    }
    let (code, message) = rest.strip_prefix('[')?.split_once("]: ")?;
    Some((is_error, Some(code.to_owned()), message.to_owned()))
}

/// `PATH:LINE:COLUMN`, with the width from the excerpt below it.
fn place_of(text: &str, excerpt: &[&str]) -> Option<Place> {
    let mut parts = text.trim_end().rsplitn(3, ':');
    let column = parts.next()?.parse().ok().filter(|&n| n > 0)?;
    let line = parts.next()?.parse().ok().filter(|&n| n > 0)?;
    let path = parts.next()?.to_owned();
    let underline = excerpt.get(2).and_then(|l| l.trim_start().strip_prefix('|')).unwrap_or("");
    let width = underline.chars().filter(|&c| c == '^').count().max(1);
    Some(Place { path, line, column, width })
}
