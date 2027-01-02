// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Rattle's source as tokens, with its doc comments.

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    /// A word, without the `r#` of a raw one.
    Word(String),
    Lifetime,
    /// A number as it is written.
    Number(String),
    /// A string's text, or `None` for one with an escape that isn't read.
    Text(Option<String>),
    /// The text of a `///` or `/** */` comment.
    Doc(String),
    /// One character of anything else: a bracket or a part of an operator.
    Sign(char),
    /// A character's or a byte string's literal.
    Other,
}

pub fn starts_word(letter: char) -> bool {
    letter.is_alphabetic() || letter == '_'
}

pub fn in_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

/// The place after the block comment that starts at `at`. They nest.
fn after_block(text: &[char], at: usize) -> Option<usize> {
    let mut depth = 0;
    let mut next = at;
    while next + 1 < text.len() {
        match (text[next], text[next + 1]) {
            ('/', '*') => {
                depth += 1;
                next += 2;
            }
            ('*', '/') => {
                depth -= 1;
                next += 2;
                if depth == 0 {
                    return Some(next);
                }
            }
            _ => next += 1,
        }
    }
    None
}

/// The string whose opening quote is at `at`: its text and the place after it.
fn string(text: &[char], at: usize) -> Option<(Option<String>, usize)> {
    let mut found = String::new();
    let mut readable = true;
    let mut next = at + 1;
    loop {
        match *text.get(next)? {
            '"' => return Some((if readable { Some(found) } else { None }, next + 1)),
            '\\' => {
                match *text.get(next + 1)? {
                    '"' => found.push('"'),
                    '\\' => found.push('\\'),
                    'n' => found.push('\n'),
                    't' => found.push('\t'),
                    _ => readable = false,
                }
                next += 2;
            }
            letter => {
                found.push(letter);
                next += 1;
            }
        }
    }
}

/// `r"..."` or `r##"..."##`, whose first `#` or quote is at `at`, if it is one.
fn raw_string(text: &[char], at: usize) -> Option<(String, usize)> {
    let mut hashes = 0;
    while text.get(at + hashes) == Some(&'#') {
        hashes += 1;
    }
    if text.get(at + hashes) != Some(&'"') {
        return None;
    }
    let start = at + hashes + 1;
    let mut next = start;
    while next < text.len() {
        if text[next] == '"' && (0..hashes).all(|index| text.get(next + 1 + index) == Some(&'#')) {
            return Some((text[start..next].iter().collect(), next + 1 + hashes));
        }
        next += 1;
    }
    None
}

/// The place after a quote's character literal, or `None` for a lifetime.
fn character(text: &[char], at: usize) -> Option<usize> {
    if text.get(at + 1) == Some(&'\\') {
        let mut next = at + 3;
        while *text.get(next)? != '\'' {
            next += 1;
        }
        return Some(next + 1);
    }
    if text.get(at + 2) == Some(&'\'') { Some(at + 3) } else { None }
}

fn doc_lines(inside: &str) -> String {
    let lines: Vec<&str> = inside.lines().map(|line| {
        let line = line.trim();
        line.strip_prefix('*').map(|rest| rest.trim_start()).unwrap_or(line)
    }).collect();
    lines.join("\n").trim().to_string()
}

pub fn read(source: &str) -> Result<Vec<Token>, String> {
    // Some editors write this mark first.
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let text: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut at = 0;
    // A script's first line, which isn't an inner attribute.
    if text.starts_with(&['#', '!']) && !source[2..].trim_start().starts_with('[') {
        while at < text.len() && text[at] != '\n' {
            at += 1;
        }
    }
    while at < text.len() {
        let letter = text[at];
        let following = text.get(at + 1).copied().unwrap_or(' ');
        if letter.is_whitespace() {
            at += 1;
        } else if letter == '/' && following == '/' {
            let start = at;
            while at < text.len() && text[at] != '\n' {
                at += 1;
            }
            let line: String = text[start..at].iter().collect();
            if line.starts_with("///") && !line.starts_with("////") {
                let line = line[3..].trim_end();
                tokens.push(Token::Doc(line.strip_prefix(' ').unwrap_or(line).to_string()));
            }
        } else if letter == '/' && following == '*' {
            let end = after_block(&text, at).ok_or("a comment has no end")?;
            let comment: String = text[at..end].iter().collect();
            if comment.starts_with("/**") && !comment.starts_with("/***") && comment.len() > 4 {
                tokens.push(Token::Doc(doc_lines(&comment[3..comment.len() - 2])));
            }
            at = end;
        } else if starts_word(letter) {
            let start = at;
            while at < text.len() && in_word(text[at]) {
                at += 1;
            }
            let word: String = text[start..at].iter().collect();
            let quote = text.get(at).copied().unwrap_or(' ');
            let is_raw = matches!(word.as_str(), "r" | "br" | "cr") && (quote == '"' || quote == '#');
            if is_raw && let Some((found, end)) = raw_string(&text, at) {
                tokens.push(if word == "r" { Token::Text(Some(found)) } else { Token::Other });
                at = end;
            } else if word == "r" && quote == '#' {
                at += 1;
                let start = at;
                while at < text.len() && in_word(text[at]) {
                    at += 1;
                }
                tokens.push(Token::Word(text[start..at].iter().collect()));
            } else if matches!(word.as_str(), "b" | "c") && quote == '"' {
                at = string(&text, at).ok_or("a string has no end")?.1;
                tokens.push(Token::Other);
            } else if word == "b" && quote == '\'' {
                at = character(&text, at).ok_or("a byte has no end")?;
                tokens.push(Token::Other);
            } else {
                tokens.push(Token::Word(word));
            }
        } else if letter.is_ascii_digit() {
            let start = at;
            while at < text.len() {
                let exponent = matches!(text[at], '+' | '-') && matches!(text[at - 1], 'e' | 'E') && !text[start..at].starts_with(&['0', 'x']);
                // 1..2 is a range, and 1.max(2) a call.
                let point = text[at] == '.' && !text[start..at].contains(&'.') && !text.get(at + 1).is_some_and(|next| *next == '.' || starts_word(*next));
                if in_word(text[at]) || exponent || point {
                    at += 1;
                } else {
                    break;
                }
            }
            tokens.push(Token::Number(text[start..at].iter().collect()));
        } else if letter == '"' {
            let (found, end) = string(&text, at).ok_or("a string has no end")?;
            tokens.push(Token::Text(found));
            at = end;
        } else if letter == '\'' {
            match character(&text, at) {
                Some(end) => {
                    tokens.push(Token::Other);
                    at = end;
                }
                None => {
                    at += 1;
                    while at < text.len() && in_word(text[at]) {
                        at += 1;
                    }
                    tokens.push(Token::Lifetime);
                }
            }
        } else {
            tokens.push(Token::Sign(letter));
            at += 1;
        }
    }
    Ok(tokens)
}

/// For each opening bracket, the place of its closing one. Every other place is its own.
pub fn pairs(tokens: &[Token]) -> Result<Vec<usize>, String> {
    let mut ends: Vec<usize> = (0..tokens.len()).collect();
    let mut open: Vec<(char, usize)> = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        let Token::Sign(sign) = token else { continue };
        match *sign {
            '(' => open.push((')', at)),
            '[' => open.push((']', at)),
            '{' => open.push(('}', at)),
            ')' | ']' | '}' => match open.pop() {
                Some((wanted, start)) if wanted == *sign => ends[start] = at,
                _ => return Err(format!("a `{sign}` closes nothing")),
            },
            _ => {}
        }
    }
    if open.is_empty() { Ok(ends) } else { Err("a bracket isn't closed".to_string()) }
}
