// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Splits a file into words, literals and marks. It accepts any text, since a
//! file is rarely whole while someone types in it.

use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A name or keyword; of `r#name`, only `name`.
    Word,
    Lifetime,
    /// A number, string or character.
    Literal,
    /// One ASCII mark; `::` is two.
    Mark(u8),
}

#[derive(Clone, Copy, Debug)]
pub struct Token {
    pub kind: Kind,
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Default)]
pub struct Lexed {
    pub tokens: Vec<Token>,
    /// The text of each `///` line, by its start in the file.
    pub docs: Vec<(usize, String)>,
    pub comments: Vec<Range<usize>>,
}

pub fn lex(text: &str) -> Lexed {
    let mut out = Lexed::default();
    let bytes = text.as_bytes();
    let byte = |at: usize| bytes.get(at).copied().unwrap_or(0);
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let start = at;
        let kind = if c.is_whitespace() {
            at += c.len_utf8();
            continue;
        } else if text[at..].starts_with("//") {
            let line = text[at..].split(['\r', '\n']).next().unwrap_or("");
            at += line.len();
            out.comments.push(start..at);
            if let Some(doc) = line.strip_prefix("///").filter(|d| !d.starts_with('/')) {
                out.docs.push((start, doc.strip_prefix(' ').unwrap_or(doc).to_owned()));
            }
            continue;
        } else if text[at..].starts_with("/*") {
            at = comment_end(bytes, at);
            out.comments.push(start..at);
            continue;
        } else if let Some(end) = string_end(bytes, at) {
            at = end;
            Kind::Literal
        } else if c == '\'' || (c == 'b' && byte(at + 1) == b'\'') {
            let (end, kind) = quote(text, if c == 'b' { at + 1 } else { at });
            at = end;
            kind
        } else if c.is_ascii_digit() {
            at = number_end(text, at);
            Kind::Literal
        } else if is_word(c) {
            if c == 'r' && byte(at + 1) == b'#' && text[at + 2..].chars().next().is_some_and(is_word) {
                at += 2;
            }
            let word = at;
            at = word_end(text, at);
            out.tokens.push(Token { kind: Kind::Word, start: word, end: at });
            continue;
        } else {
            at += c.len_utf8();
            if !c.is_ascii() {
                continue;
            }
            Kind::Mark(byte(start))
        };
        out.tokens.push(Token { kind, start, end: at });
    }
    out
}

pub fn is_word(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

fn word_end(text: &str, at: usize) -> usize {
    text[at..].char_indices().find(|&(_, c)| !is_word(c)).map_or(text.len(), |(len, _)| at + len)
}

/// `1.5` is one number, and `1..5` and `1.max(2)` start with `1`.
fn number_end(text: &str, at: usize) -> usize {
    let end = word_end(text, at);
    let mut rest = text[end..].chars();
    if rest.next() == Some('.') && rest.next().is_some_and(|c| c.is_ascii_digit()) {
        word_end(text, end + 1)
    } else {
        end
    }
}

fn comment_end(bytes: &[u8], mut at: usize) -> usize {
    let mut depth = 0usize;
    while at < bytes.len() {
        if bytes[at..].starts_with(b"/*") {
            depth += 1;
            at += 2;
        } else if bytes[at..].starts_with(b"*/") {
            depth -= 1;
            at += 2;
            if depth == 0 {
                return at;
            }
        } else {
            at += 1;
        }
    }
    at
}

/// The end of the string that starts here, with any of the prefixes `b`, `c`
/// and `r`, or `None` if none does.
fn string_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut at = start;
    if matches!(bytes[at], b'b' | b'c') {
        at += 1;
    }
    let raw = bytes.get(at) == Some(&b'r');
    let mut hashes = 0;
    if raw {
        at += 1;
        hashes = bytes[at..].iter().take_while(|&&b| b == b'#').count();
        at += hashes;
    }
    if bytes.get(at) != Some(&b'"') {
        return None;
    }
    at += 1;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' if !raw => at += 2,
            // The first byte that is no `#` ends the look: the whole rest, for each quote, is quadratic.
            b'"' if bytes.get(at + 1..at + 1 + hashes).is_some_and(|after| after.iter().all(|&b| b == b'#')) => {
                return Some(at + 1 + hashes);
            }
            _ => at += 1,
        }
    }
    Some(bytes.len())
}

/// A character, or else a lifetime.
fn quote(text: &str, start: usize) -> (usize, Kind) {
    let rest = &text[start + 1..];
    let mut chars = rest.char_indices();
    match chars.next() {
        Some((_, '\\')) => {
            // The quote in `\'` is escaped, but a line break immediately
            // after the backslash still ends an unfinished literal.
            let len = chars.find(|&(at, c)| matches!(c, '\r' | '\n') || (at != 1 && c == '\''));
            (len.map_or(text.len(), |(len, _)| start + 1 + len + 1), Kind::Literal)
        }
        Some((_, c)) if chars.next().is_some_and(|(_, next)| next == '\'') => {
            (start + 1 + c.len_utf8() + 1, Kind::Literal)
        }
        _ => (word_end(text, start + 1), Kind::Lifetime),
    }
}
