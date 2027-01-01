// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! The preprocessor's output (`cc -E -dD`) as tokens, each with the file it
//! came from, and the `#define`s that are still in force at the end.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Token {
    Word(String),
    Number(String),
    /// A string literal's bytes, without the final zero.
    Text(Vec<u8>),
    /// A character constant's value.
    Character(i64),
    Sign(&'static str),
    /// A character or a literal that no declaration read here uses.
    Other,
}

#[derive(Clone, Debug)]
pub struct Placed {
    pub token: Token,
    /// An index in `Source.files`.
    pub file: usize,
    pub line: usize,
    /// Whether a `#pragma pack` below 8 is in force.
    pub packed: bool,
}

pub struct Macro {
    pub name: String,
    pub body: Vec<Token>,
    pub file: usize,
}

pub struct Source {
    pub tokens: Vec<Placed>,
    pub files: Vec<String>,
    /// The macros without parameters, in the order of their last definitions.
    pub macros: Vec<Macro>,
}

/// The longest first, so that `<<=` isn't read as `<<` and `=`.
const SIGNS: [&str; 46] = [
    "...", "<<=", ">>=", "->", "++", "--", "<<", ">>", "<=", ">=", "==", "!=", "&&", "||", "+=", "-=", "*=", "/=", "%=", "&=",
    "|=", "^=", "{", "}", "(", ")", "[", "]", ";", ",", ":", "?", "=", "*", "&", "+", "-", "~", "!", "/", "%", "<", ">", "|", "^",
    ".",
];

fn starts_word(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_' || byte == b'$' || byte >= 0x80
}

fn in_word(byte: u8) -> bool {
    starts_word(byte) || byte.is_ascii_digit()
}

/// One escape after a backslash at `at`: its value and the place after it.
fn escape(bytes: &[u8], at: usize) -> Option<(i64, usize)> {
    let byte = *bytes.get(at)?;
    let simple = match byte {
        b'n' => 10,
        b't' => 9,
        b'r' => 13,
        b'a' => 7,
        b'b' => 8,
        b'f' => 12,
        b'v' => 11,
        b'e' => 27,
        b'\\' | b'\'' | b'"' | b'?' => byte as i64,
        b'x' => {
            let mut end = at + 1;
            let mut value = 0;
            while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
                value = value * 16 + (bytes[end] as char).to_digit(16)? as i64;
                end += 1;
                if value > 255 {
                    return None;
                }
            }
            return if end == at + 1 { None } else { Some((value, end)) };
        }
        b'0'..=b'7' => {
            let mut end = at;
            let mut value = 0;
            while end < bytes.len() && end < at + 3 && (b'0'..=b'7').contains(&bytes[end]) {
                value = value * 8 + (bytes[end] - b'0') as i64;
                end += 1;
            }
            return if value > 255 { None } else { Some((value, end)) };
        }
        _ => return None,
    };
    Some((simple, at + 1))
}

/// The literal whose opening quote is at `at`, and the place after it.
fn quoted(bytes: &[u8], at: usize) -> (Token, usize) {
    let quote = bytes[at];
    let mut text = Vec::new();
    let mut readable = true;
    let mut next = at + 1;
    while next < bytes.len() && bytes[next] != quote {
        if bytes[next] == b'\\' {
            match escape(bytes, next + 1) {
                Some((value, end)) => {
                    text.push(value as u8);
                    next = end;
                }
                None => {
                    readable = false;
                    next += 2;
                }
            }
        } else {
            text.push(bytes[next]);
            next += 1;
        }
    }
    let end = if next < bytes.len() { next + 1 } else { bytes.len() };
    let token = if !readable {
        Token::Other
    } else if quote == b'"' {
        Token::Text(text)
    } else if text.len() == 1 && text[0] < 0x80 {
        Token::Character(text[0] as i64)
    } else {
        // Its value depends on the compiler, or on whether char has a sign.
        Token::Other
    };
    (token, end)
}

/// The tokens of one line.
pub fn line_tokens(line: &str) -> Vec<Token> {
    let bytes = line.as_bytes();
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let byte = bytes[at];
        if byte.is_ascii_whitespace() {
            at += 1;
        } else if starts_word(byte) {
            let start = at;
            while at < bytes.len() && in_word(bytes[at]) {
                at += 1;
            }
            let word = &line[start..at];
            if at < bytes.len() && (bytes[at] == b'"' || bytes[at] == b'\'') && matches!(word, "L" | "u" | "U" | "u8") {
                let (_, end) = quoted(bytes, at);
                tokens.push(Token::Other);
                at = end;
            } else {
                tokens.push(Token::Word(word.to_string()));
            }
        } else if byte.is_ascii_digit() || (byte == b'.' && at + 1 < bytes.len() && bytes[at + 1].is_ascii_digit()) {
            let start = at;
            while at < bytes.len() {
                let exponent = matches!(bytes[at], b'+' | b'-') && matches!(bytes[at - 1], b'e' | b'E' | b'p' | b'P');
                // In 0x1e+2 the sign is an addition, but C reads one token there too, and refuses it.
                if in_word(bytes[at]) || bytes[at] == b'.' || (at > start && exponent) {
                    at += 1;
                } else {
                    break;
                }
            }
            tokens.push(Token::Number(line[start..at].to_string()));
        } else if byte == b'"' || byte == b'\'' {
            let (token, end) = quoted(bytes, at);
            tokens.push(token);
            at = end;
        } else {
            let sign = SIGNS.iter().find(|sign| bytes[at..].starts_with(sign.as_bytes()));
            match sign {
                Some(sign) => {
                    tokens.push(Token::Sign(*sign));
                    at += sign.len();
                }
                None => {
                    tokens.push(Token::Other);
                    at += 1;
                }
            }
        }
    }
    tokens
}

/// `# 12 "file" 1 3`: the line that follows it, and the file.
fn line_marker(rest: &str) -> Option<(usize, String)> {
    let rest = rest.strip_prefix("line").unwrap_or(rest).trim_start();
    let digits = rest.bytes().take_while(|byte| byte.is_ascii_digit()).count();
    let line = rest[..digits].parse::<usize>().ok()?;
    match line_tokens(&rest[digits..]).first() {
        Some(Token::Text(file)) => Some((line, String::from_utf8_lossy(file).to_string())),
        _ => None,
    }
}

/// What `#pragma pack(..)` leaves in force, 0 for the compiler's own.
fn pack(tokens: &[Token], now: &mut u64, saved: &mut Vec<u64>) {
    let mut set = None;
    let mut named = false;
    for token in tokens {
        match token {
            Token::Word(word) if word == "push" => {
                saved.push(*now);
                named = true;
            }
            Token::Word(word) if word == "pop" => {
                *now = saved.pop().unwrap_or(0);
                named = true;
            }
            Token::Number(number) => set = number.parse::<u64>().ok(),
            _ => {}
        }
    }
    match set {
        Some(bytes) => *now = bytes,
        None if !named => *now = 0,
        None => {}
    }
}

pub fn read(text: &str) -> Source {
    let mut files: Vec<String> = vec![String::new()];
    let mut file = 0;
    let mut line = 1;
    let mut tokens = Vec::new();
    let mut macros: BTreeMap<String, (usize, Macro)> = BTreeMap::new();
    let mut order = 0;
    let mut packing = 0;
    let mut saved = Vec::new();
    for text in text.lines() {
        let Some(rest) = text.trim_start().strip_prefix('#') else {
            for token in line_tokens(text) {
                tokens.push(Placed { token, file, line, packed: packing != 0 && packing < 8 });
            }
            line += 1;
            continue;
        };
        let rest = rest.trim_start();
        if let Some((next, name)) = line_marker(rest) {
            line = next;
            file = match files.iter().position(|known| *known == name) {
                Some(known) => known,
                None => {
                    files.push(name);
                    files.len() - 1
                }
            };
            continue;
        }
        if let Some(define) = rest.strip_prefix("define ") {
            let define = define.trim_start();
            let length = define.bytes().take_while(|byte| in_word(*byte)).count();
            let name = define[..length].to_string();
            let body = &define[length..];
            macros.remove(&name);
            if !body.starts_with('(') {
                order += 1;
                macros.insert(name.clone(), (order, Macro { name, body: line_tokens(body), file }));
            }
        } else if let Some(name) = rest.strip_prefix("undef ") {
            macros.remove(name.trim());
        } else if let Some(pragma) = rest.strip_prefix("pragma ") {
            let words = line_tokens(pragma);
            if words.first() == Some(&Token::Word("pack".to_string())) {
                pack(&words, &mut packing, &mut saved);
            }
        }
        line += 1;
    }
    let mut macros: Vec<(usize, Macro)> = macros.into_values().collect();
    macros.sort_by_key(|(order, _)| *order);
    Source { tokens, files, macros: macros.into_iter().map(|(_, one)| one).collect() }
}
