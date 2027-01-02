// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Taking out of a script what a JavaScript engine does not need: comments,
//! and whitespace that neither keeps two tokens apart nor ends a line where
//! the end of a line matters (automatic semicolon insertion, ECMA-262
//! section 12.10).
//!
//! The tokens are those of ECMA-262 section 12. Where a `/` starts a regular
//! expression or divides depends on the grammar around it; this reads it from
//! the token before, and where that does not settle it (after `}`, after a
//! word that is a keyword only in some places, after `++` or `--`, on the line
//! after a name or a string), it gives up and the script is left as it is.
//! So does a script with an HTML-like comment (`<!--`, `-->`) or a string or
//! template that never ends. A script is never changed unless every token is
//! known.
//!
//! Pure: bytes in, bytes out.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A name or a keyword, with `\u` escapes, or a private name (`#x`).
    Word,
    Number,
    Str,
    /// A whole template with no `${`, or a piece of one: up to and with
    /// `${`, from `}` to the next `${`, or from `}` to the closing quote.
    Template,
    Regex,
    Punct,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Token {
    kind: Kind,
    start: usize,
    end: usize,
}

/// What lies between two tokens.
#[derive(Clone, Debug, Default)]
struct Gap {
    /// A line ends in it: a newline, or a comment with one.
    newline: bool,
    /// `/*! ... */` comments, which by custom hold a license.
    licenses: Vec<(usize, usize)>,
}

/// Why a script is left as it is.
#[derive(Debug, PartialEq, Eq)]
struct Unsure;

fn line_end(s: &[u8], i: usize) -> bool {
    // LF, CR, and U+2028 and U+2029 (E2 80 A8, E2 80 A9).
    matches!(s[i], b'\n' | b'\r') || (s[i..].starts_with(b"\xe2\x80") && matches!(s.get(i + 2), Some(0xa8 | 0xa9)))
}

fn word_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || matches!(b, b'$' | b'_' | b'\\') || b >= 0x80
}

fn word_part(b: u8) -> bool {
    word_start(b) || b.is_ascii_digit()
}

/// How many bytes of whitespace other than a line end are at `i`: tab, VT,
/// FF, space, NBSP, BOM, or another space of Unicode (category Zs, ECMA-262
/// section 12.2). Any other non-ASCII byte is taken for part of a name.
fn blank(s: &[u8], i: usize) -> usize {
    match &s[i..] {
        [b'\t' | 0x0b | 0x0c | b' ', ..] => 1,
        [0xc2, 0xa0, ..] => 2,
        // U+FEFF, U+1680, U+2000 to U+200A, U+202F, U+205F and U+3000.
        [0xef, 0xbb, 0xbf, ..]
        | [0xe1, 0x9a, 0x80, ..]
        | [0xe2, 0x80, 0x80..=0x8a | 0xaf, ..]
        | [0xe2, 0x81, 0x9f, ..]
        | [0xe3, 0x80, 0x80, ..] => 3,
        _ => 0,
    }
}

/// Whether the byte at `i` goes on with a name.
fn in_word(s: &[u8], i: usize) -> bool {
    i < s.len() && word_part(s[i]) && blank(s, i) == 0 && !line_end(s, i)
}

/// The punctuators of ECMA-262 section 12.8 but `/` and `/=`, which depend on
/// the grammar, longest first, so the first that matches is the one read.
const PUNCTUATORS: [&str; 56] = [
    ">>>=", "...", "===", "!==", "**=", "<<=", ">>=", ">>>", "&&=", "||=", "??=", "=>", "==", "!=", "<=", ">=", "&&",
    "||", "??", "?.", "++", "--", "+=", "-=", "*=", "%=", "&=", "|=", "^=", "<<", ">>", "**", "{", "}", "(", ")", "[",
    "]", ";", ",", "<", ">", "+", "-", "*", "%", "&", "|", "^", "!", "~", "?", "=", ".", ":", "@",
];

/// Keywords after which an expression starts, so a `/` begins a regular
/// expression. Every reserved word of ECMA-262 that a `/` can follow in a
/// valid script is here or among the values (`this`, `null`, `true`, ...,
/// after which it divides): `export default /re/`, `class A extends
/// /re/.constructor {}`, and a regular expression on the line after
/// `break`, `continue` or `debugger`, which end their statement there.
const BEFORE_EXPRESSION: [&[u8]; 16] = [
    b"return", b"typeof", b"instanceof", b"in", b"new", b"delete", b"void", b"throw", b"case", b"do", b"else",
    b"default", b"extends", b"break", b"continue", b"debugger",
];

/// Words that are keywords only in some places: after one, a `/` could be
/// either.
const UNSURE_WORDS: [&[u8]; 8] = [b"of", b"yield", b"await", b"let", b"async", b"get", b"set", b"static"];

/// What a `(` that is still open came after.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Open {
    /// `if (`, `while (`, `for (`, `with (`: after its `)` a statement starts.
    Condition,
    Paren,
    Bracket,
    Brace,
    /// The `${` of a template: its `}` goes on with the template.
    Substitution,
}

struct Reader<'a> {
    s: &'a [u8],
    i: usize,
    tokens: Vec<Token>,
    gaps: Vec<Gap>,
    open: Vec<Open>,
    /// What the last `)`, `]` or `}` closed.
    closed: Option<Open>,
}

impl Reader<'_> {
    fn text(&self, t: &Token) -> &[u8] {
        &self.s[t.start..t.end]
    }

    fn last(&self) -> Option<&Token> {
        self.tokens.last()
    }

    /// Whether a `/` here starts a regular expression, or `Unsure`.
    /// `newline` is whether a line ends before it.
    fn regex_here(&self, newline: bool) -> Result<bool, Unsure> {
        let Some(last) = self.last() else { return Ok(true) };
        let text = self.text(last);
        // A property's name (`a.return`) is a value, whatever word it is.
        let property = self.tokens.len() >= 2 && {
            let t = &self.tokens[self.tokens.len() - 2];
            t.kind == Kind::Punct && matches!(self.text(t), b"." | b"?.")
        };
        match last.kind {
            Kind::Word if property => Ok(false),
            Kind::Word if BEFORE_EXPRESSION.contains(&text) => Ok(true),
            Kind::Word if UNSURE_WORDS.contains(&text) => Err(Unsure),
            // The end of the line may end a statement here, as after `var x`,
            // `break label` or `import "x"`, or not, as after `y = x`.
            Kind::Word | Kind::Str if newline => Err(Unsure),
            Kind::Word | Kind::Number | Kind::Str | Kind::Regex => Ok(false),
            // A template piece that ends with `${` is followed by an
            // expression; one that ends the template is a value.
            Kind::Template => Ok(text.ends_with(b"${")),
            Kind::Punct => match text {
                // After `if (...)` a statement starts; after any other `)`
                // a value has ended.
                b")" => Ok(self.closed == Some(Open::Condition)),
                b"]" => Ok(false),
                b"}" | b"++" | b"--" => Err(Unsure),
                _ => Ok(true),
            },
        }
    }

    fn push(&mut self, kind: Kind, end: usize, gap: Gap) {
        self.tokens.push(Token { kind, start: self.i, end });
        self.gaps.push(gap);
        self.i = end;
    }

    /// The gap from here to the next token: whitespace and comments.
    fn gap(&mut self) -> Result<Gap, Unsure> {
        let s = self.s;
        let mut gap = Gap::default();
        loop {
            let i = self.i;
            if i >= s.len() {
                return Ok(gap);
            }
            if line_end(s, i) {
                gap.newline = true;
                self.i += if s[i] < 0x80 { 1 } else { 3 };
            } else if blank(s, i) > 0 {
                self.i += blank(s, i);
            } else if s[i..].starts_with(b"//") {
                while self.i < s.len() && !line_end(s, self.i) {
                    self.i += 1;
                }
            } else if s[i..].starts_with(b"/*") {
                let Some(close) = s[i + 2..].windows(2).position(|w| w == b"*/") else { return Err(Unsure) };
                let end = i + 2 + close + 2;
                if (i..end).any(|j| line_end(s, j)) {
                    gap.newline = true;
                }
                if s[i..].starts_with(b"/*!") {
                    gap.licenses.push((i, end));
                }
                self.i = end;
            } else if s[i..].starts_with(b"<!--") || (s[i..].starts_with(b"-->") && (gap.newline || self.tokens.is_empty())) {
                // HTML-like comments (ECMA-262 section B.1.1), in scripts only.
                return Err(Unsure);
            } else {
                return Ok(gap);
            }
        }
    }

    fn word(&self, mut j: usize) -> Result<usize, Unsure> {
        let s = self.s;
        while in_word(s, j) {
            if s[j] == b'\\' {
                // `\uXXXX` or `\u{X...}`.
                if s.get(j + 1) != Some(&b'u') {
                    return Err(Unsure);
                }
                j += 2;
                if s.get(j) == Some(&b'{') {
                    let close = s[j..].iter().position(|&b| b == b'}').ok_or(Unsure)?;
                    j += close + 1;
                } else {
                    j += 4;
                }
                if j > s.len() {
                    return Err(Unsure);
                }
            } else {
                j += 1;
            }
        }
        Ok(j)
    }

    fn number(&self, mut j: usize) -> usize {
        let s = self.s;
        let digits = |mut j: usize, ok: fn(u8) -> bool| {
            while j < s.len() && (ok(s[j]) || s[j] == b'_') {
                j += 1;
            }
            j
        };
        if s[j] == b'0' && matches!(s.get(j + 1), Some(b'x' | b'X' | b'b' | b'B' | b'o' | b'O')) {
            j = digits(j + 2, |b| b.is_ascii_hexdigit());
        } else {
            j = digits(j, |b| b.is_ascii_digit());
            if s.get(j) == Some(&b'.') {
                j = digits(j + 1, |b| b.is_ascii_digit());
            }
            if matches!(s.get(j), Some(b'e' | b'E')) {
                let sign = usize::from(matches!(s.get(j + 1), Some(b'+' | b'-')));
                if s.get(j + 1 + sign).is_some_and(u8::is_ascii_digit) {
                    j = digits(j + 1 + sign, |b| b.is_ascii_digit());
                }
            }
        }
        if s.get(j) == Some(&b'n') {
            j += 1;
        }
        j
    }

    fn string(&self, j: usize) -> Result<usize, Unsure> {
        let s = self.s;
        let quote = s[j];
        let mut k = j + 1;
        loop {
            match s.get(k) {
                None => return Err(Unsure),
                Some(&b) if b == quote => return Ok(k + 1),
                // A line continuation: the backslash and its line end.
                Some(b'\\') if s[k + 1..].starts_with(b"\r\n") => k += 3,
                Some(b'\\') => k += 2,
                Some(b'\n' | b'\r') => return Err(Unsure),
                Some(_) => k += 1,
            }
        }
    }

    /// A template piece from just after its `` ` `` or `}`, to and with
    /// `${` or the closing `` ` ``. Whether it ended with `${`.
    fn template(&self, mut k: usize) -> Result<(usize, bool), Unsure> {
        let s = self.s;
        loop {
            match s.get(k) {
                None => return Err(Unsure),
                Some(b'`') => return Ok((k + 1, false)),
                Some(b'$') if s.get(k + 1) == Some(&b'{') => return Ok((k + 2, true)),
                Some(b'\\') => k += 2,
                Some(_) => k += 1,
            }
        }
    }

    fn regex(&self, j: usize) -> Result<usize, Unsure> {
        let s = self.s;
        let mut k = j + 1;
        let mut class = false;
        loop {
            match s.get(k) {
                None => return Err(Unsure),
                Some(_) if line_end(s, k) => return Err(Unsure),
                Some(b'\\') => k += 2,
                Some(b'[') => {
                    class = true;
                    k += 1;
                }
                Some(b']') => {
                    class = false;
                    k += 1;
                }
                Some(b'/') if !class => break,
                Some(_) => k += 1,
            }
        }
        k += 1;
        while in_word(s, k) {
            k += 1;
        }
        Ok(k)
    }

    fn read(mut self) -> Result<(Vec<Token>, Vec<Gap>), Unsure> {
        let s = self.s;
        // A hashbang line stays as it is, as the first token.
        if s.starts_with(b"#!") {
            let end = (0..s.len()).find(|&j| line_end(s, j)).unwrap_or(s.len());
            self.push(Kind::Punct, end, Gap::default());
        }
        loop {
            let gap = self.gap()?;
            let j = self.i;
            let Some(&b) = s.get(j) else {
                self.gaps.push(gap);
                return Ok((self.tokens, self.gaps));
            };
            if word_start(b) || (b == b'#' && s.get(j + 1).is_some_and(|&c| word_start(c))) {
                let end = self.word(if b == b'#' { j + 1 } else { j })?;
                self.push(Kind::Word, end, gap);
            } else if b.is_ascii_digit() || (b == b'.' && s.get(j + 1).is_some_and(u8::is_ascii_digit)) {
                let end = self.number(j);
                self.push(Kind::Number, end, gap);
            } else if b == b'"' || b == b'\'' {
                let end = self.string(j)?;
                self.push(Kind::Str, end, gap);
            } else if b == b'`' {
                let (end, opens) = self.template(j + 1)?;
                if opens {
                    self.open.push(Open::Substitution);
                }
                self.push(Kind::Template, end, gap);
            } else if b == b'}' && self.open.last() == Some(&Open::Substitution) {
                self.open.pop();
                let (end, opens) = self.template(j + 1)?;
                if opens {
                    self.open.push(Open::Substitution);
                }
                self.push(Kind::Template, end, gap);
            } else if b == b'/' {
                if self.regex_here(gap.newline)? {
                    let end = self.regex(j)?;
                    self.push(Kind::Regex, end, gap);
                } else {
                    let end = if s.get(j + 1) == Some(&b'=') { j + 2 } else { j + 1 };
                    self.push(Kind::Punct, end, gap);
                }
            } else if let Some(p) = PUNCTUATORS.iter().find(|p| s[j..].starts_with(p.as_bytes())) {
                // `?.` before a digit is `?` and a number (`a?.5:1`).
                let len = if *p == "?." && s.get(j + 2).is_some_and(u8::is_ascii_digit) { 1 } else { p.len() };
                match &s[j..j + len] {
                    b"(" => {
                        let before = self.last().filter(|t| t.kind == Kind::Word).map(|t| self.text(t));
                        // Not a property named `if` (`a.if (`).
                        let property = self.tokens.len() >= 2 && {
                            let t = &self.tokens[self.tokens.len() - 2];
                            t.kind == Kind::Punct && matches!(self.text(t), b"." | b"?.")
                        };
                        let condition = !property && matches!(before, Some(b"if" | b"while" | b"for" | b"with"))
                            || (before == Some(b"await") && self.tokens.len() >= 2 && self.text(&self.tokens[self.tokens.len() - 2]) == b"for");
                        self.open.push(if condition { Open::Condition } else { Open::Paren });
                    }
                    b"[" => self.open.push(Open::Bracket),
                    b"{" => self.open.push(Open::Brace),
                    b")" | b"]" | b"}" => {
                        let open = self.open.pop().ok_or(Unsure)?;
                        let fits = match &s[j..j + len] {
                            b")" => matches!(open, Open::Paren | Open::Condition),
                            b"]" => open == Open::Bracket,
                            _ => open == Open::Brace,
                        };
                        if !fits {
                            return Err(Unsure);
                        }
                        self.closed = Some(open);
                    }
                    _ => {}
                }
                self.push(Kind::Punct, j + len, gap);
            } else {
                return Err(Unsure);
            }
        }
    }
}

/// The tokens of `script` and the gaps before each, and the gap after the
/// last, or `Unsure`.
fn read(script: &[u8]) -> Result<(Vec<Token>, Vec<Gap>), Unsure> {
    Reader { s: script, i: 0, tokens: Vec::new(), gaps: Vec::new(), open: Vec::new(), closed: None }.read()
}

/// Whether the end of a line between `before` and `after` may go: after
/// `{ ; , ( [` or before `} ) ] ; ,` no semicolon can be inserted, and no
/// rule forbids a line end there.
fn line_end_free(script: &[u8], before: &Token, after: &Token) -> bool {
    let punct = |t: &Token, set: &[&[u8]]| t.kind == Kind::Punct && set.contains(&&script[t.start..t.end]);
    punct(before, &[b"{", b";", b",", b"(", b"["]) || punct(after, &[b"}", b")", b"]", b";", b","])
}

/// Whether `before` and `after` need a space between them to stay two
/// tokens. The check at the end of `minify` catches what this misses.
fn needs_space(script: &[u8], before: &Token, after: &Token) -> bool {
    let (Some(&last), Some(&first)) = (script[before.start..before.end].last(), script.get(after.start)) else {
        return false;
    };
    let pair = [last, first];
    // A name can end with the `}` of an escape, a number with a point.
    (matches!(before.kind, Kind::Word | Kind::Number | Kind::Regex) && word_part(first))
        || (before.kind == Kind::Number && first == b'.')
        || matches!(&pair, b"//" | b"/*" | b"<!" | b"->" | b"?.")
        || (before.kind == Kind::Punct
            && after.kind == Kind::Punct
            && PUNCTUATORS.iter().any(|p| p.as_bytes().windows(2).any(|w| w == pair)))
}

/// `script` with what an engine does not need taken out: comments (but
/// `/*! ... */`, which by custom holds a license), whitespace that does not
/// keep two tokens apart, and line ends where no semicolon could be inserted
/// and none is needed. Every token stays as it was. `None` when the script
/// cannot be read with certainty (see the module's notes): it is then left
/// as it is.
pub fn minify(script: &[u8]) -> Option<Vec<u8>> {
    let (tokens, gaps) = read(script).ok()?;
    let mut out = Vec::with_capacity(script.len());
    for (i, token) in tokens.iter().enumerate() {
        if let Some(before) = i.checked_sub(1).map(|j| &tokens[j]) {
            let hashbang = i == 1 && script.starts_with(b"#!");
            if hashbang || (gaps[i].newline && !line_end_free(script, before, token)) {
                out.push(b'\n');
            } else if needs_space(script, before, token) {
                out.push(b' ');
            }
        }
        for &(start, end) in &gaps[i].licenses {
            out.extend_from_slice(&script[start..end]);
        }
        out.extend_from_slice(&script[token.start..token.end]);
    }
    for &(start, end) in &gaps[tokens.len()].licenses {
        out.extend_from_slice(&script[start..end]);
    }
    // The same tokens, read again from what was written.
    let (again, _) = read(&out).ok()?;
    let same = again.len() == tokens.len()
        && again.iter().zip(&tokens).all(|(a, b)| a.kind == b.kind && out[a.start..a.end] == script[b.start..b.end]);
    same.then_some(out)
}
