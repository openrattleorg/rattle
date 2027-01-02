// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! The references in a style sheet to other files: `url(...)`, `@import`
//! and the strings of `image-set(...)`, found by the tokenizer of CSS Syntax
//! Level 3 (section 4), so that a `url(` inside a comment, a string or a
//! longer name is never taken for one.
//!
//! Pure: bytes in, spans out. The tokenizer works on bytes, since every
//! delimiter is ASCII and every byte from 0x80 up is part of a name, so a
//! sheet need not be UTF-8 to be read the way a browser reads it.

/// One place in a sheet that names another file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    /// The bytes it covers: the whole `url(...)` of an unquoted URL, or the
    /// whole string with its quotes.
    pub start: usize,
    pub end: usize,
    /// The URL it names, with its escapes decoded.
    pub value: Vec<u8>,
    /// Whether it is an unquoted `url(...)`, which is written back as
    /// `url("...")`, rather than a string, which is written back as `"..."`.
    pub unquoted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Kind {
    Whitespace,
    Comment,
    Str(Vec<u8>),
    BadStr,
    Url(Vec<u8>),
    BadUrl,
    /// A name followed by `(`, its name decoded and in lower case.
    Function(Vec<u8>),
    /// `@` and a name, its name decoded and in lower case.
    AtKeyword(Vec<u8>),
    Ident,
    Hash,
    Numeric,
    Open,
    Close,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Token {
    kind: Kind,
    start: usize,
    end: usize,
}

fn newline(b: u8) -> bool {
    matches!(b, b'\n' | b'\r' | 0x0c)
}

fn whitespace(b: u8) -> bool {
    newline(b) || matches!(b, b'\t' | b' ')
}

fn name_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b >= 0x80
}

fn name_char(b: u8) -> bool {
    name_start(b) || b.is_ascii_digit() || b == b'-'
}

/// Section 4.3.4: a CSS file may not change a newline into an escape, and a
/// backslash at the very end escapes nothing but still counts.
fn valid_escape(s: &[u8], i: usize) -> bool {
    s.get(i) == Some(&b'\\') && s.get(i + 1).is_none_or(|&b| !newline(b))
}

/// Section 4.3.9.
fn starts_ident(s: &[u8], i: usize) -> bool {
    match s.get(i) {
        Some(b'-') => s.get(i + 1).is_some_and(|&b| name_start(b) || b == b'-') || valid_escape(s, i + 1),
        Some(&b) if name_start(b) => true,
        Some(b'\\') => valid_escape(s, i),
        _ => false,
    }
}

/// Section 4.3.10.
fn starts_number(s: &[u8], i: usize) -> bool {
    let digit = |j: usize| s.get(j).is_some_and(u8::is_ascii_digit);
    match s.get(i) {
        Some(b'+' | b'-') => digit(i + 1) || (s.get(i + 1) == Some(&b'.') && digit(i + 2)),
        Some(b'.') => digit(i + 1),
        Some(b) => b.is_ascii_digit(),
        None => false,
    }
}

/// The length of a newline at `i`: a CR LF is one.
fn newline_len(s: &[u8], i: usize) -> usize {
    if s[i] == b'\r' && s.get(i + 1) == Some(&b'\n') { 2 } else { 1 }
}

const REPLACEMENT: &str = "\u{fffd}";

/// Section 4.3.7: the escape whose backslash is at `i`, decoded, and the
/// index after it.
fn escape(s: &[u8], i: usize, out: &mut Vec<u8>) -> usize {
    let mut j = i + 1;
    let Some(&first) = s.get(j) else {
        out.extend_from_slice(REPLACEMENT.as_bytes());
        return j;
    };
    if first.is_ascii_hexdigit() {
        let mut value: u32 = 0;
        let mut digits = 0;
        while digits < 6 && s.get(j).is_some_and(u8::is_ascii_hexdigit) {
            value = value * 16 + (s[j] as char).to_digit(16).unwrap_or(0);
            j += 1;
            digits += 1;
        }
        if j < s.len() && whitespace(s[j]) {
            j += newline_len(s, j);
        }
        let c = if value == 0 { None } else { char::from_u32(value) };
        let mut buf = [0u8; 4];
        out.extend_from_slice(c.map_or(REPLACEMENT, |c| &*c.encode_utf8(&mut buf)).as_bytes());
        j
    } else {
        // Any other byte stands for itself. A byte from 0x80 up is the first
        // of a character; the rest follow as ordinary bytes of the name.
        out.push(first);
        j + 1
    }
}

/// Section 4.3.12: a name from `i`, decoded.
fn name(s: &[u8], mut i: usize) -> (Vec<u8>, usize) {
    let mut out = Vec::new();
    loop {
        match s.get(i) {
            Some(&b) if name_char(b) => {
                out.push(b);
                i += 1;
            }
            Some(b'\\') if valid_escape(s, i) => i = escape(s, i, &mut out),
            _ => return (out, i),
        }
    }
}

/// Section 4.3.3: a number, then a unit or `%` if one follows.
fn numeric(s: &[u8], mut i: usize) -> usize {
    let digits = |mut j: usize| {
        while s.get(j).is_some_and(u8::is_ascii_digit) {
            j += 1;
        }
        j
    };
    if matches!(s.get(i), Some(b'+' | b'-')) {
        i += 1;
    }
    i = digits(i);
    if s.get(i) == Some(&b'.') && s.get(i + 1).is_some_and(u8::is_ascii_digit) {
        i = digits(i + 1);
    }
    if matches!(s.get(i), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(s.get(i + 1), Some(b'+' | b'-')));
        if s.get(i + 1 + sign).is_some_and(u8::is_ascii_digit) {
            i = digits(i + 1 + sign);
        }
    }
    if starts_ident(s, i) {
        name(s, i).1
    } else if s.get(i) == Some(&b'%') {
        i + 1
    } else {
        i
    }
}

/// Section 4.3.5: a string whose opening quote is at `i`.
fn string(s: &[u8], i: usize) -> (Kind, usize) {
    let quote = s[i];
    let mut out = Vec::new();
    let mut j = i + 1;
    loop {
        match s.get(j) {
            None => return (Kind::Str(out), j),
            Some(&b) if b == quote => return (Kind::Str(out), j + 1),
            // The newline is not part of the bad string.
            Some(&b) if newline(b) => return (Kind::BadStr, j),
            Some(b'\\') => match s.get(j + 1) {
                None => j += 1,
                Some(&b) if newline(b) => j += 1 + newline_len(s, j + 1),
                Some(_) => j = escape(s, j, &mut out),
            },
            Some(&b) => {
                out.push(b);
                j += 1;
            }
        }
    }
}

/// Section 4.3.6: an unquoted URL, from just after `url(`.
fn url(s: &[u8], mut i: usize) -> (Kind, usize) {
    let mut out = Vec::new();
    while s.get(i).is_some_and(|&b| whitespace(b)) {
        i += 1;
    }
    loop {
        match s.get(i) {
            None => return (Kind::Url(out), i),
            Some(b')') => return (Kind::Url(out), i + 1),
            Some(&b) if whitespace(b) => {
                while s.get(i).is_some_and(|&b| whitespace(b)) {
                    i += 1;
                }
                match s.get(i) {
                    None => return (Kind::Url(out), i),
                    Some(b')') => return (Kind::Url(out), i + 1),
                    Some(_) => return (Kind::BadUrl, bad_url(s, i)),
                }
            }
            Some(b'"' | b'\'' | b'(') => return (Kind::BadUrl, bad_url(s, i)),
            Some(&b) if b <= 0x08 || b == 0x0b || (0x0e..=0x1f).contains(&b) || b == 0x7f => {
                return (Kind::BadUrl, bad_url(s, i));
            }
            Some(b'\\') if valid_escape(s, i) => i = escape(s, i, &mut out),
            Some(b'\\') => return (Kind::BadUrl, bad_url(s, i)),
            Some(&b) => {
                out.push(b);
                i += 1;
            }
        }
    }
}

/// Section 4.3.14: the rest of a bad URL, up to and with its `)`.
fn bad_url(s: &[u8], mut i: usize) -> usize {
    loop {
        match s.get(i) {
            None => return i,
            Some(b')') => return i + 1,
            Some(b'\\') if valid_escape(s, i) => i = escape(s, i, &mut Vec::new()),
            Some(_) => i += 1,
        }
    }
}

/// Section 4.3.4: a name, and what follows it.
fn ident_like(s: &[u8], i: usize) -> (Kind, usize) {
    let (mut name, j) = name(s, i);
    name.make_ascii_lowercase();
    if s.get(j) != Some(&b'(') {
        return (Kind::Ident, j);
    }
    if name != b"url" {
        return (Kind::Function(name), j + 1);
    }
    // `url(` with a string after it is a function whose argument is the
    // string; anything else is one URL token.
    let mut k = j + 1;
    while s.get(k).is_some_and(|&b| whitespace(b)) && s.get(k + 1).is_some_and(|&b| whitespace(b)) {
        k += 1;
    }
    let quoted = |k: usize| matches!(s.get(k), Some(b'"' | b'\''));
    if quoted(k) || (s.get(k).is_some_and(|&b| whitespace(b)) && quoted(k + 1)) {
        (Kind::Function(name), j + 1)
    } else {
        url(s, j + 1)
    }
}

/// Section 4.3.1, the tokens a sheet consists of.
fn tokens(s: &[u8]) -> Vec<Token> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let b = s[i];
        let (kind, end) = if whitespace(b) {
            let mut j = i;
            while s.get(j).is_some_and(|&b| whitespace(b)) {
                j += 1;
            }
            (Kind::Whitespace, j)
        } else if s[i..].starts_with(b"/*") {
            let end = s[i + 2..].windows(2).position(|w| w == b"*/").map_or(s.len(), |p| i + 2 + p + 2);
            (Kind::Comment, end)
        } else if b == b'"' || b == b'\'' {
            string(s, i)
        } else if b == b'#' && (s.get(i + 1).is_some_and(|&b| name_char(b)) || valid_escape(s, i + 1)) {
            (Kind::Hash, name(s, i + 1).1)
        } else if matches!(b, b'(' | b'[' | b'{') {
            (Kind::Open, i + 1)
        } else if matches!(b, b')' | b']' | b'}') {
            (Kind::Close, i + 1)
        } else if starts_number(s, i) {
            (Kind::Numeric, numeric(s, i))
        } else if s[i..].starts_with(b"-->") {
            (Kind::Other, i + 3)
        } else if s[i..].starts_with(b"<!--") {
            (Kind::Other, i + 4)
        } else if b == b'@' && starts_ident(s, i + 1) {
            let (mut name, end) = name(s, i + 1);
            name.make_ascii_lowercase();
            (Kind::AtKeyword(name), end)
        } else if starts_ident(s, i) {
            ident_like(s, i)
        } else {
            (Kind::Other, i + 1)
        };
        out.push(Token { kind, start: i, end });
        i = end;
    }
    out
}

/// What a `(`, `[` or `{` that is still open was opened by.
enum Frame {
    /// `url(` with a string argument, and whether that string was seen.
    Url(bool),
    /// `image-set(` or `-webkit-image-set(`, whose strings are URLs.
    ImageSet,
    Other,
}

/// Every reference in `sheet` to another file, in order: each URL, the
/// string of `url("...")` and of `@import "..."`, and each string directly
/// inside `image-set(...)`.
pub fn references(sheet: &[u8]) -> Vec<Reference> {
    let mut found = Vec::new();
    let mut open: Vec<Frame> = Vec::new();
    let mut import = false;
    for token in tokens(sheet) {
        let (start, end) = (token.start, token.end);
        // `@import` names a file only with the first thing after it.
        let after_import = std::mem::replace(&mut import, false);
        match token.kind {
            Kind::Whitespace | Kind::Comment => import = after_import,
            // Only at the top level: inside a block it is not an import.
            Kind::AtKeyword(name) => import = name == b"import" && open.is_empty(),
            Kind::Url(value) => found.push(Reference { start, end, value, unquoted: true }),
            Kind::Str(value) => {
                let named = match open.last_mut() {
                    Some(Frame::Url(seen)) => !std::mem::replace(seen, true),
                    Some(Frame::ImageSet) => true,
                    _ => after_import,
                };
                if named {
                    found.push(Reference { start, end, value, unquoted: false });
                }
            }
            Kind::Function(name) => open.push(match name.as_slice() {
                b"url" => Frame::Url(false),
                b"image-set" | b"-webkit-image-set" => Frame::ImageSet,
                _ => Frame::Other,
            }),
            Kind::Open => open.push(Frame::Other),
            Kind::Close => {
                open.pop();
            }
            _ => {}
        }
    }
    found
}

/// `text` as a CSS string in double quotes: a quote and a backslash are
/// escaped, and so is each control character, as a hex escape and a space.
pub fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_control() => out.push_str(&format!("\\{:x} ", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Whether the token at `token` is one byte among `bytes`.
fn one_of(sheet: &[u8], token: Option<&Token>, bytes: &[u8]) -> bool {
    token.is_some_and(|t| t.end == t.start + 1 && bytes.contains(&sheet[t.start]))
}

/// Whether `before` and `after`, written with nothing between them, are
/// still read as those two tokens.
fn stay_apart(sheet: &[u8], before: &Token, after: &Token) -> bool {
    let mut joined = sheet[before.start..before.end].to_vec();
    joined.extend_from_slice(&sheet[after.start..after.end]);
    let again = tokens(&joined);
    again.len() == 2
        && again[0].kind == before.kind
        && again[0].end == before.end - before.start
        && again[1].kind == after.kind
}

/// Whether `kept[i]` starts a custom property's declaration (`--x:`), its
/// name decoded, so that `\2d\2d x` is the custom property `--x` too.
fn custom_property(sheet: &[u8], kept: &[&Token], i: usize) -> bool {
    matches!(kept[i].kind, Kind::Ident) && name(sheet, kept[i].start).0.starts_with(b"--") && one_of(sheet, kept.get(i + 1).copied(), b":")
}

/// Where the parts of a sheet that a browser keeps as written lie, as
/// `[first, after)` ranges of indexes into `kept` (the tokens that are
/// neither whitespace nor comments):
/// - a custom property's declaration (`--x: a   b`), whose value scripts
///   read as written;
/// - a declaration with `var(`, `env(` or `attr(`, kept as written until
///   it is used;
/// - the condition of `@supports`, which `conditionText` gives as written.
fn as_written(sheet: &[u8], kept: &[&Token]) -> Vec<(usize, usize)> {
    let byte = |i: usize, b: u8| one_of(sheet, kept.get(i).copied(), &[b]);
    let raw_function = |t: &Token| matches!(&t.kind, Kind::Function(name) if matches!(name.as_slice(), b"var" | b"env" | b"attr"));
    let custom = |i: usize| custom_property(sheet, kept, i);
    let declaration = |from: usize| matches!(kept[from].kind, Kind::Ident) && byte(from + 1, b':');
    let mut found = Vec::new();
    // The first token of the statement being read, and how deep in
    // brackets the reading is inside it.
    let (mut start, mut depth) = (0, 0usize);
    let mut i = 0;
    while i < kept.len() {
        let t = kept[i];
        let at_end = |found: &mut Vec<(usize, usize)>, end: usize| {
            if start < end && declaration(start) && (custom(start) || kept[start..end].iter().any(|t| raw_function(t))) {
                found.push((start, end));
            }
        };
        if matches!(t.kind, Kind::Function(_)) || (depth > 0 && one_of(sheet, Some(t), b"([{")) || one_of(sheet, Some(t), b"([") {
            depth += 1;
        } else if depth > 0 && one_of(sheet, Some(t), b")]}") {
            depth -= 1;
        } else if byte(i, b'{') {
            if start < i && custom(start) {
                // A block in a custom property's value.
                depth += 1;
            } else {
                if matches!(&kept[start].kind, Kind::AtKeyword(name) if name == b"supports") && start + 1 < i {
                    found.push((start + 1, i));
                }
                start = i + 1;
            }
        } else if byte(i, b';') || byte(i, b'}') {
            at_end(&mut found, i);
            start = i + 1;
        }
        i += 1;
    }
    found
}

/// Which tokens of `kept` are a `:` whose following whitespace must stay:
/// a colon in the prelude of a rule (the selector before its `{`), where
/// `a: first-child` is no selector and `a:first-child` is one. In the
/// parentheses of an at-rule's prelude (`(min-width: 1px)`) and in a
/// declaration the space after a colon means nothing.
fn spaced_colons(sheet: &[u8], kept: &[&Token]) -> Vec<bool> {
    let byte = |i: usize, b: u8| one_of(sheet, kept.get(i).copied(), &[b]);
    let custom = |i: usize| custom_property(sheet, kept, i);
    let mut keep = vec![false; kept.len()];
    // The first token of the statement, how deep in brackets the reading is
    // inside it, and its colons with their depth.
    let (mut start, mut depth) = (0, 0usize);
    let mut colons: Vec<(usize, usize)> = Vec::new();
    for (i, t) in kept.iter().enumerate() {
        if matches!(t.kind, Kind::Function(_)) || (depth > 0 && one_of(sheet, Some(t), b"([{")) || one_of(sheet, Some(t), b"([") {
            depth += 1;
        } else if depth > 0 && one_of(sheet, Some(t), b")]}") {
            depth -= 1;
        } else if byte(i, b':') {
            colons.push((i, depth));
        } else if byte(i, b'{') {
            if start < i && custom(start) {
                depth += 1;
            } else {
                let at_rule = start < i && matches!(kept[start].kind, Kind::AtKeyword(_));
                for &(colon, at) in &colons {
                    keep[colon] = !(at_rule && at > 0);
                }
                colons.clear();
                start = i + 1;
            }
        } else if byte(i, b';') || byte(i, b'}') {
            colons.clear();
            start = i + 1;
        }
    }
    keep
}

/// `sheet` with what a browser does not need taken out: comments (but those
/// that start with `/*!`, which by custom hold a license), the whitespace
/// beside `{ } ; , ( ) [ ]`, after a `:` outside a selector
/// (`spaced_colons`) and after a function's `(`, the rest of each run of
/// whitespace but one space, and a `;` just before `}`. Every other byte,
/// and every token, stays as it was, so the sheet means what it meant: a
/// space that can be a combinator (`a :hover`, `a b`) or that keeps tokens
/// apart (`and (`, `1px -2px`, `calc(1px + 2px)`) is kept, and so is what
/// a browser keeps as written (`as_written`).
///
/// `None` for a sheet with a string cut by a newline, a broken `url(` or a
/// `\` that escapes nothing, whose error recovery this does not try to
/// keep: it is left as it is.
pub fn minify(sheet: &[u8]) -> Option<Vec<u8>> {
    const BOM: &[u8] = b"\xef\xbb\xbf";
    let mut out = Vec::with_capacity(sheet.len());
    let mut sheet = sheet;
    while let Some(rest) = sheet.strip_prefix(BOM) {
        out.extend_from_slice(BOM);
        sheet = rest;
    }
    let all = tokens(sheet);
    // A `\` that escapes nothing (one before a newline) would escape what
    // follows it once the newline is gone: `c\<newline>}` must not become `c\}`.
    if all.iter().any(|t| matches!(t.kind, Kind::BadStr | Kind::BadUrl) || (t.kind == Kind::Other && sheet[t.start] == b'\\')) {
        return None;
    }
    // The tokens that stay, each with the gap of whitespace and comments
    // before it.
    let mut kept: Vec<(&Token, bool, Vec<&Token>)> = Vec::new();
    let (mut spaced, mut comments) = (false, Vec::new());
    for token in &all {
        match token.kind {
            Kind::Whitespace => spaced = true,
            Kind::Comment => comments.push(token),
            _ => kept.push((token, std::mem::take(&mut spaced), std::mem::take(&mut comments))),
        }
    }
    let licenses = |comments: &[&Token]| -> Vec<u8> {
        comments.iter().filter(|c| sheet[c.start..].starts_with(b"/*!")).flat_map(|c| sheet[c.start..c.end].to_vec()).collect()
    };
    let tokens: Vec<&Token> = kept.iter().map(|(token, _, _)| *token).collect();
    let regions = as_written(sheet, &tokens);
    let colons = spaced_colons(sheet, &tokens);
    // The regions are in order, so one cursor finds the next one.
    let mut region = 0;
    let mut i = 0;
    while i < kept.len() {
        let (token, spaced, comments) = &kept[i];
        let before = i.checked_sub(1).map(|j| kept[j].0);
        let freed = before.is_none()
            || one_of(sheet, before, b"{};,([")
            || (one_of(sheet, before, b":") && !colons[i - 1])
            || before.is_some_and(|b| matches!(b.kind, Kind::Function(_)))
            || one_of(sheet, Some(token), b"{};,)]");
        out.extend(licenses(comments));
        if i == 0 && (*spaced || !comments.is_empty()) && licenses(comments).is_empty() && matches!(&token.kind, Kind::AtKeyword(name) if name == b"charset") {
            // Whitespace or a comment before `@charset` makes it no
            // charset rule.
            out.push(b' ');
        } else if !freed && *spaced {
            out.push(b' ');
        } else if !freed && !comments.is_empty() && licenses(comments).is_empty() {
            if let Some(before) = before
                && !stay_apart(sheet, before, token)
            {
                out.extend_from_slice(b"/**/");
            }
        }
        while regions.get(region).is_some_and(|&(first, _)| first < i) {
            region += 1;
        }
        if let Some(&(first, end)) = regions.get(region)
            && first == i
        {
            out.extend_from_slice(&sheet[token.start..kept[end - 1].0.end]);
            region += 1;
            i = end;
            continue;
        }
        let closing = kept.get(i + 1).is_some_and(|(next, _, _)| one_of(sheet, Some(next), b"}"));
        if !(closing && one_of(sheet, Some(token), b";")) {
            out.extend_from_slice(&sheet[token.start..token.end]);
        }
        i += 1;
    }
    out.extend(licenses(&comments));
    Some(out)
}
