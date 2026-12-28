//! Reading TOML text into a `Document`.
//!
//! Owns: the grammar of TOML 1.0 and the limits (`MAX_SIZE`, `MAX_DEPTH`).
//! Never absorbs: writing, which no crate here does.

use std::collections::HashMap;
use crate::datetime;
use crate::{Document, Refused, Value, MAX_DEPTH, MAX_SIZE};

/// Read `text` as a TOML document.
pub(crate) fn read(text: &str) -> Result<Document, Refused> {
    if text.len() > MAX_SIZE {
        return Err(refused_at(text.as_bytes(), MAX_SIZE, "input too large"));
    }
    let mut reader = Reader {
        bytes: text.as_bytes(),
        at: 0,
        root: Node::new(Form::Standard),
        context: Vec::new(),
        context_depth: 0,
    };
    reader.document()?;
    Ok(Document::new(reader.root.into_entries()))
}

/// A refusal at byte `at` of `bytes`: the 1-based line and column.
fn refused_at(bytes: &[u8], at: usize, why: &'static str) -> Refused {
    let mut line = 1usize;
    let mut line_start = 0usize;
    for (i, b) in bytes.iter().enumerate().take(at) {
        if *b == b'\n' {
            line += 1;
            line_start = i + 1;
        }
    }
    // Count characters, not bytes, so a column after non-ASCII text is the
    // one a reader sees. A continuation byte does not start a character.
    let column = bytes
        .get(line_start..at)
        .map(|slice| slice.iter().filter(|b| **b & 0xc0 != 0x80).count() + 1)
        .unwrap_or(1);
    Refused { line, column, why }
}

/// How a table came to exist, which decides what may extend it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    /// A super-table made for a `[a.b]` header.
    Implicit,
    /// A `[a]` header or one `[[a]]` element.
    Standard,
    /// Made as the middle of a dotted key `a.b = 1`.
    Dotted,
    /// Written as `{ ... }`: it cannot be extended from outside.
    Inline,
}

/// Whether an array was written with `=` (static) or as `[[a]]` (of tables).
#[derive(Clone, Copy, PartialEq, Eq)]
enum ArrayKind {
    Static,
    OfTables,
}

enum V {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Date(String),
    Array(Vec<V>, ArrayKind),
    Table(Node),
}

impl V {
    fn into_value(self) -> Value {
        match self {
            V::Str(s) => Value::String(s),
            V::Int(n) => Value::Integer(n),
            V::Float(n) => Value::Float(n),
            V::Bool(b) => Value::Boolean(b),
            V::Date(s) => Value::Datetime(s),
            V::Array(items, _) => Value::Array(items.into_iter().map(V::into_value).collect()),
            V::Table(node) => Value::Table(node.into_entries()),
        }
    }
}

struct Node {
    form: Form,
    /// The keys in the order they were written.
    entries: Vec<(String, V)>,
    /// Where each key is in `entries`, so that a table of many keys is read
    /// in linear time.
    index: HashMap<String, usize>,
}

impl Node {
    fn new(form: Form) -> Node {
        Node { form, entries: Vec::new(), index: HashMap::new() }
    }

    fn find(&self, key: &str) -> Option<usize> {
        self.index.get(key).copied()
    }

    fn push(&mut self, key: String, value: V) {
        self.index.insert(key.clone(), self.entries.len());
        self.entries.push((key, value));
    }

    fn into_entries(self) -> Vec<(String, Value)> {
        self.entries.into_iter().map(|(k, v)| (k, v.into_value())).collect()
    }
}

/// The table `key` holds in `node`, or the last element of an array of
/// tables it holds.
fn table_at<'a>(node: &'a mut Node, key: &str) -> Option<&'a mut Node> {
    let pos = node.find(key)?;
    match &mut node.entries[pos].1 {
        V::Table(t) => Some(t),
        V::Array(items, ArrayKind::OfTables) => match items.last_mut() {
            Some(V::Table(t)) => Some(t),
            _ => None,
        },
        _ => None,
    }
}

/// The middle segment of a dotted key inside `node`: the table to descend
/// into, creating a dotted-key table when the segment is missing, or the
/// reason TOML forbids it.
fn descend<'a>(node: &'a mut Node, segment: &str) -> Result<&'a mut Node, &'static str> {
    match node.find(segment) {
        None => {
            node.push(segment.to_string(), V::Table(Node::new(Form::Dotted)));
            match node.entries.last_mut() {
                Some((_, V::Table(t))) => Ok(t),
                _ => Err("bad table"),
            }
        }
        Some(pos) => match &mut node.entries[pos].1 {
            V::Table(t) => match t.form {
                Form::Inline => Err("extending an inline table"),
                Form::Standard => Err("redefining a table"),
                // A dotted key defines the table it walks through, even one a
                // header made only as a parent: no header may define it again.
                Form::Implicit | Form::Dotted => {
                    t.form = Form::Dotted;
                    Ok(t)
                }
            },
            V::Array(_, ArrayKind::Static) => Err("extending a static array"),
            V::Array(_, ArrayKind::OfTables) => Err("extending an array of tables"),
            _ => Err("redefining a value as a table"),
        },
    }
}

/// Insert `value` at `path` in `node`, or the reason TOML forbids it: a
/// key twice, a dotted key crossing an inline table, a `[table]`-form
/// table or an array.
fn insert_key(node: &mut Node, path: &[String], value: V) -> Result<(), &'static str> {
    let Some((last, middles)) = path.split_last() else { return Err("bad path") };
    let mut current = node;
    for segment in middles {
        current = descend(current, segment)?;
    }
    if current.find(last).is_some() {
        return Err("redefining a key");
    }
    current.push(last.clone(), value);
    Ok(())
}

/// An intermediate segment of a `[a.b]` header: the table to descend into,
/// creating an implicit super-table when the segment is missing, or the
/// reason TOML forbids it. The second return value is the extra depth when
/// the segment is an array of tables and the walk enters its last element.
fn header_step<'a>(
    node: &'a mut Node,
    segment: &str,
    bytes: &[u8],
    start: usize,
) -> Result<(&'a mut Node, usize), Refused> {
    match node.find(segment) {
        None => {
            node.push(segment.to_string(), V::Table(Node::new(Form::Implicit)));
            match node.entries.last_mut() {
                Some((_, V::Table(t))) => Ok((t, 0)),
                _ => Err(refused_at(bytes, start, "bad table")),
            }
        }
        Some(pos) => match &mut node.entries[pos].1 {
            V::Table(t) => match t.form {
                Form::Inline => Err(refused_at(bytes, start, "extending an inline table")),
                _ => Ok((t, 0)),
            },
            V::Array(_, ArrayKind::Static) => Err(refused_at(bytes, start, "extending a static array")),
            V::Array(items, ArrayKind::OfTables) => match items.last_mut() {
                Some(V::Table(t)) => Ok((t, 1)),
                _ => Err(refused_at(bytes, start, "bad table")),
            },
            _ => Err(refused_at(bytes, start, "redefining a value as a table")),
        },
    }
}

/// The last segment of a `[a.b]` (`array` false) or `[[a.b]]` (`array`
/// true) header: create the table or append an element of an array of
/// tables, or refuse what TOML forbids.
fn apply_final(node: &mut Node, segment: &str, array: bool, bytes: &[u8], start: usize) -> Result<(), Refused> {
    match node.find(segment) {
        None if !array => {
            node.push(segment.to_string(), V::Table(Node::new(Form::Standard)));
            Ok(())
        }
        None => {
            let element = Node::new(Form::Standard);
            node.push(segment.to_string(), V::Array(vec![V::Table(element)], ArrayKind::OfTables));
            Ok(())
        }
        Some(pos) if !array => match &mut node.entries[pos].1 {
            V::Table(t) => match t.form {
                Form::Implicit => {
                    t.form = Form::Standard;
                    Ok(())
                }
                Form::Standard | Form::Dotted => Err(refused_at(bytes, start, "redefining a table")),
                Form::Inline => Err(refused_at(bytes, start, "extending an inline table")),
            },
            V::Array(_, ArrayKind::Static) => Err(refused_at(bytes, start, "extending a static array")),
            V::Array(_, ArrayKind::OfTables) => {
                Err(refused_at(bytes, start, "redefining an array of tables as a table"))
            }
            _ => Err(refused_at(bytes, start, "redefining a value as a table")),
        },
        Some(pos) => match &mut node.entries[pos].1 {
            V::Array(items, ArrayKind::OfTables) => {
                items.push(V::Table(Node::new(Form::Standard)));
                Ok(())
            }
            V::Array(_, ArrayKind::Static) => Err(refused_at(bytes, start, "extending a static array")),
            V::Table(_) => Err(refused_at(bytes, start, "redefining a table as an array of tables")),
            _ => Err(refused_at(bytes, start, "redefining a value as an array of tables")),
        },
    }
}

/// Apply a `[a.b]` or `[[a.b]]` header: walk from the root, creating
/// super-tables as needed, and refuse what TOML forbids. Returns the
/// depth of the table the header opened.
fn apply_header(
    root: &mut Node,
    bytes: &[u8],
    path: &[String],
    array: bool,
    start: usize,
) -> Result<usize, Refused> {
    let mut node = root;
    let mut depth = 0usize;
    for (i, segment) in path.iter().enumerate() {
        if i + 1 == path.len() {
            depth += if array { 2 } else { 1 };
            if depth > MAX_DEPTH {
                return Err(refused_at(bytes, start, "nested too deep"));
            }
            apply_final(node, segment, array, bytes, start)?;
            return Ok(depth);
        }
        depth += 1;
        if depth > MAX_DEPTH {
            return Err(refused_at(bytes, start, "nested too deep"));
        }
        let (next, extra) = header_step(node, segment, bytes, start)?;
        depth += extra;
        if depth > MAX_DEPTH {
            return Err(refused_at(bytes, start, "nested too deep"));
        }
        node = next;
    }
    Err(refused_at(bytes, start, "bad table"))
}

/// Whether `run` is one or more digits with single underscores between
/// them: no leading, trailing or doubled underscore.
fn valid_digit_run(run: &[u8]) -> bool {
    let mut seen_digit = false;
    let mut last_underscore = false;
    for &b in run {
        if b == b'_' {
            if !seen_digit || last_underscore {
                return false;
            }
            last_underscore = true;
        } else if b.is_ascii_digit() {
            seen_digit = true;
            last_underscore = false;
        } else {
            return false;
        }
    }
    seen_digit && !last_underscore
}

/// Whether `token` starts like a date or a time, so a failure to scan one
/// is reported as a bad date-time rather than a bad number.
fn looks_like_datetime(token: &[u8]) -> bool {
    let digit = |i: usize| token.get(i).is_some_and(u8::is_ascii_digit);
    (digit(0) && digit(1) && digit(2) && digit(3) && token.get(4) == Some(&b'-'))
        || (digit(0) && digit(1) && token.get(2) == Some(&b':'))
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    root: Node,
    /// The path from the root to the table that key-value pairs go into.
    context: Vec<String>,
    context_depth: usize,
}

impl Reader<'_> {
    fn refuse<T>(&self, why: &'static str) -> Result<T, Refused> {
        Err(refused_at(self.bytes, self.at, why))
    }

    fn refuse_at<T>(&self, at: usize, why: &'static str) -> Result<T, Refused> {
        Err(refused_at(self.bytes, at, why))
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.at + offset).copied()
    }

    fn eat(&mut self, word: &[u8]) -> bool {
        if self.bytes.get(self.at..).is_some_and(|rest| rest.starts_with(word)) {
            self.at += word.len();
            true
        } else {
            false
        }
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t')) {
            self.at += 1;
        }
    }

    /// A newline, LF or CRLF. A bare carriage return is refused. Returns
    /// false when there is no newline here.
    fn newline(&mut self) -> Result<bool, Refused> {
        match self.peek() {
            Some(b'\n') => {
                self.at += 1;
                Ok(true)
            }
            Some(b'\r') => {
                if self.peek_at(1) == Some(b'\n') {
                    self.at += 2;
                    Ok(true)
                } else {
                    self.refuse("bare carriage return")
                }
            }
            _ => Ok(false),
        }
    }

    /// Whitespace, newlines and comments, as between statements.
    fn skip_layout(&mut self) -> Result<(), Refused> {
        loop {
            self.skip_ws();
            if self.newline()? {
                continue;
            }
            if self.peek() == Some(b'#') {
                self.comment()?;
                continue;
            }
            return Ok(());
        }
    }

    /// A comment: from `#` to the end of the line, the newline left to the
    /// caller. Control characters other than tab are refused.
    fn comment(&mut self) -> Result<(), Refused> {
        self.at += 1;  // the `#`
        loop {
            match self.peek() {
                None | Some(b'\n') => return Ok(()),
                Some(b'\r') => {
                    if self.peek_at(1) == Some(b'\n') {
                        return Ok(());
                    }
                    return self.refuse("bare carriage return");
                }
                Some(b) if (b < 0x20 && b != b'\t') || b == 0x7f => {
                    return self.refuse("control character in comment");
                }
                Some(_) => self.at += 1,
            }
        }
    }

    /// The whole document: statements until the end of the input.
    fn document(&mut self) -> Result<(), Refused> {
        loop {
            self.skip_layout()?;
            if self.at == self.bytes.len() {
                return Ok(());
            }
            if self.peek() == Some(b'[') {
                self.header()?;
            } else {
                self.key_value()?;
            }
            // A statement ends at a comment and a newline, or at the end.
            self.skip_ws();
            if self.peek() == Some(b'#') {
                self.comment()?;
            }
            self.skip_ws();
            if self.at == self.bytes.len() {
                return Ok(());
            }
            if !self.newline()? {
                return self.refuse("expected a newline or a comment");
            }
        }
    }

    /// A `[a.b]` or `[[a.b]]` table header.
    fn header(&mut self) -> Result<(), Refused> {
        let start = self.at;
        self.at += 1;  // the first `[`
        let array = self.eat(b"[");
        self.skip_ws();
        let path = self.key_path()?;
        self.skip_ws();
        if !self.eat(b"]") {
            return self.refuse("expected ]");
        }
        if array && !self.eat(b"]") {
            return self.refuse("expected ]]");
        }
        let depth = apply_header(&mut self.root, self.bytes, &path, array, start)?;
        self.context = path;
        self.context_depth = depth;
        Ok(())
    }

    /// A key-value pair in the current table.
    fn key_value(&mut self) -> Result<(), Refused> {
        let start = self.at;
        let path = self.key_path()?;
        if self.context_depth + path.len() > MAX_DEPTH {
            return self.refuse_at(start, "nested too deep");
        }
        self.skip_ws();
        if !self.eat(b"=") {
            return self.refuse("expected =");
        }
        self.skip_ws();
        let value = self.value(0)?;
        let bytes = self.bytes;
        let mut node = &mut self.root;
        for segment in &self.context {
            node = match table_at(node, segment) {
                Some(next) => next,
                None => return Err(refused_at(bytes, start, "bad table")),
            };
        }
        match insert_key(node, &path, value) {
            Ok(()) => Ok(()),
            Err(why) => Err(refused_at(bytes, start, why)),
        }
    }

    /// A dotted key: key segments separated by `.`, with optional
    /// whitespace around the dots.
    fn key_path(&mut self) -> Result<Vec<String>, Refused> {
        let mut path = vec![self.key()?];
        loop {
            self.skip_ws();
            if self.peek() != Some(b'.') {
                return Ok(path);
            }
            self.at += 1;  // the `.`
            self.skip_ws();
            path.push(self.key()?);
        }
    }

    /// One key segment: a bare key or a quoted one.
    fn key(&mut self) -> Result<String, Refused> {
        match self.peek() {
            Some(b'"') => self.basic_string(),
            Some(b'\'') => self.literal_string(),
            Some(b) if b.is_ascii_alphanumeric() || b == b'_' || b == b'-' => {
                let start = self.at;
                while let Some(b) = self.peek() {
                    if b.is_ascii_alphanumeric() || b == b'_' || b == b'-' {
                        self.at += 1;
                    } else {
                        break;
                    }
                }
                match std::str::from_utf8(&self.bytes[start..self.at]) {
                    Ok(key) => Ok(key.to_string()),
                    Err(_) => self.refuse("bad key"),
                }
            }
            _ => self.refuse("expected a key"),
        }
    }

    /// One value. `depth` counts the arrays and inline tables around it.
    fn value(&mut self, depth: usize) -> Result<V, Refused> {
        self.skip_ws();
        match self.peek() {
            Some(b'"') | Some(b'\'') => self.string(),
            Some(b'[') => {
                if depth == MAX_DEPTH {
                    return self.refuse("nested too deep");
                }
                self.array(depth)
            }
            Some(b'{') => {
                if depth == MAX_DEPTH {
                    return self.refuse("nested too deep");
                }
                self.inline_table(depth)
            }
            Some(b't') if self.eat(b"true") => Ok(V::Bool(true)),
            Some(b'f') if self.eat(b"false") => Ok(V::Bool(false)),
            Some(b'i') if self.eat(b"inf") => Ok(V::Float(f64::INFINITY)),
            Some(b'n') if self.eat(b"nan") => Ok(V::Float(f64::NAN)),
            Some(b'0'..=b'9') | Some(b'+') | Some(b'-') => self.number_or_datetime(),
            _ => self.refuse("expected a value"),
        }
    }

    /// A string value: one of the four forms.
    fn string(&mut self) -> Result<V, Refused> {
        match (self.peek(), self.peek_at(1), self.peek_at(2)) {
            (Some(b'"'), Some(b'"'), Some(b'"')) => self.ml_basic_string(),
            (Some(b'"'), _, _) => self.basic_string().map(V::Str),
            (Some(b'\''), Some(b'\''), Some(b'\'')) => self.ml_literal_string(),
            (Some(b'\''), _, _) => self.literal_string().map(V::Str),
            _ => self.refuse("expected a value"),
        }
    }

    /// Copy a run of ordinary bytes into `out`, stopping at `quote`, at a
    /// control character, and at a backslash when `backslash` is set. Only
    /// ASCII bytes stop a run, so both ends are UTF-8 boundaries in the
    /// original &str.
    fn copy_run(&mut self, out: &mut String, quote: u8, backslash: bool) -> Result<(), Refused> {
        let start = self.at;
        self.at += 1;
        while let Some(next) = self.peek() {
            let special =
                next == quote || next < 0x20 || next == 0x7f || (backslash && next == b'\\');
            if special {
                break;
            }
            self.at += 1;
        }
        match std::str::from_utf8(&self.bytes[start..self.at]) {
            Ok(run) => {
                out.push_str(run);
                Ok(())
            }
            Err(_) => self.refuse("bad string"),
        }
    }

    /// A basic string `"..."` with its escapes.
    fn basic_string(&mut self) -> Result<String, Refused> {
        self.at += 1;  // the opening quote
        let mut out = String::new();
        loop {
            let Some(b) = self.peek() else { return self.refuse("unclosed string") };
            match b {
                b'"' => {
                    self.at += 1;
                    return Ok(out);
                }
                b'\\' => {
                    self.at += 1;
                    out.push(self.escape()?);
                }
                b'\n' => return self.refuse("newline in string"),
                0x00..=0x08 | 0x0a..=0x1f | 0x7f => {
                    return self.refuse("control character in string");
                }
                _ => self.copy_run(&mut out, b'"', true)?,
            }
        }
    }

    /// A literal string `'...'`: no escapes.
    fn literal_string(&mut self) -> Result<String, Refused> {
        self.at += 1;  // the opening quote
        let mut out = String::new();
        loop {
            let Some(b) = self.peek() else { return self.refuse("unclosed string") };
            match b {
                b'\'' => {
                    self.at += 1;
                    return Ok(out);
                }
                b'\n' => return self.refuse("newline in string"),
                0x00..=0x08 | 0x0a..=0x1f | 0x7f => {
                    return self.refuse("control character in string");
                }
                _ => self.copy_run(&mut out, b'\'', false)?,
            }
        }
    }

    /// One escape sequence, after the backslash.
    fn escape(&mut self) -> Result<char, Refused> {
        let Some(b) = self.peek() else { return self.refuse("unclosed escape") };
        let at = self.at;
        self.at += 1;
        Ok(match b {
            b'b' => '\u{8}',
            b't' => '\t',
            b'n' => '\n',
            b'f' => '\u{c}',
            b'r' => '\r',
            b'"' => '"',
            b'\\' => '\\',
            b'u' => match char::from_u32(self.hex(4)?) {
                Some(c) => c,
                None => return self.refuse_at(at, "bad \\u escape"),
            },
            b'U' => match char::from_u32(self.hex(8)?) {
                Some(c) => c,
                None => return self.refuse_at(at, "bad \\U escape"),
            },
            _ => return self.refuse_at(at, "bad escape"),
        })
    }

    /// `count` hexadecimal digits as a code point.
    fn hex(&mut self, count: usize) -> Result<u32, Refused> {
        let mut code = 0u32;
        for _ in 0..count {
            let Some(b) = self.peek() else { return self.refuse("short escape") };
            let digit = match b {
                b'0'..=b'9' => u32::from(b - b'0'),
                b'a'..=b'f' => u32::from(b - b'a') + 10,
                b'A'..=b'F' => u32::from(b - b'A') + 10,
                _ => return self.refuse("bad escape"),
            };
            code = code * 16 + digit;
            self.at += 1;
        }
        Ok(code)
    }

    /// A multi-line basic string `"""..."""`.
    fn ml_basic_string(&mut self) -> Result<V, Refused> {
        self.at += 3;  // the opening quotes
        self.newline()?;  // one newline right after the opening is not content
        let mut out = String::new();
        loop {
            let Some(b) = self.peek() else { return self.refuse("unclosed string") };
            match b {
                b'"' => {
                    let mut run = 0usize;
                    while self.peek_at(run) == Some(b'"') {
                        run += 1;
                    }
                    if run >= 3 {
                        if run > 5 {
                            return self.refuse("too many quotation marks");
                        }
                        // The last three quotes close the string; the ones
                        // before them are content.
                        for _ in 0..run - 3 {
                            out.push('"');
                        }
                        self.at += run;
                        return Ok(V::Str(out));
                    }
                    for _ in 0..run {
                        out.push('"');
                    }
                    self.at += run;
                }
                b'\\' => {
                    // A backslash at the end of a line trims the newline and
                    // the whitespace that follows it.
                    let save = self.at;
                    self.at += 1;
                    self.skip_ws();
                    if self.newline()? {
                        loop {
                            self.skip_ws();
                            if !self.newline()? {
                                break;
                            }
                        }
                        continue;
                    }
                    self.at = save;
                    self.at += 1;
                    out.push(self.escape()?);
                }
                b'\n' => {
                    out.push('\n');
                    self.at += 1;
                }
                b'\r' => {
                    if self.peek_at(1) == Some(b'\n') {
                        out.push('\r');
                        out.push('\n');
                        self.at += 2;
                    } else {
                        return self.refuse("bare carriage return");
                    }
                }
                0x00..=0x08 | 0x0b..=0x1f | 0x7f => {
                    return self.refuse("control character in string");
                }
                _ => self.copy_run(&mut out, b'"', true)?,
            }
        }
    }

    /// A multi-line literal string `'''...'''`: no escapes.
    fn ml_literal_string(&mut self) -> Result<V, Refused> {
        self.at += 3;  // the opening quotes
        self.newline()?;
        let mut out = String::new();
        loop {
            let Some(b) = self.peek() else { return self.refuse("unclosed string") };
            match b {
                b'\'' => {
                    let mut run = 0usize;
                    while self.peek_at(run) == Some(b'\'') {
                        run += 1;
                    }
                    if run >= 3 {
                        if run > 5 {
                            return self.refuse("too many quotation marks");
                        }
                        for _ in 0..run - 3 {
                            out.push('\'');
                        }
                        self.at += run;
                        return Ok(V::Str(out));
                    }
                    for _ in 0..run {
                        out.push('\'');
                    }
                    self.at += run;
                }
                b'\n' => {
                    out.push('\n');
                    self.at += 1;
                }
                b'\r' => {
                    if self.peek_at(1) == Some(b'\n') {
                        out.push('\r');
                        out.push('\n');
                        self.at += 2;
                    } else {
                        return self.refuse("bare carriage return");
                    }
                }
                0x00..=0x08 | 0x0b..=0x1f | 0x7f => {
                    return self.refuse("control character in string");
                }
                _ => self.copy_run(&mut out, b'\'', false)?,
            }
        }
    }

    /// An array `[ ... ]`: values, commas, newlines, comments and a
    /// trailing comma.
    fn array(&mut self, depth: usize) -> Result<V, Refused> {
        self.at += 1;  // the `[`
        let mut items = Vec::new();
        self.skip_layout()?;
        if self.eat(b"]") {
            return Ok(V::Array(items, ArrayKind::Static));
        }
        loop {
            items.push(self.value(depth + 1)?);
            self.skip_layout()?;
            if self.eat(b"]") {
                return Ok(V::Array(items, ArrayKind::Static));
            }
            if !self.eat(b",") {
                return self.refuse("expected , or ]");
            }
            self.skip_layout()?;
            if self.eat(b"]") {
                return Ok(V::Array(items, ArrayKind::Static));
            }
        }
    }

    /// An inline table `{ ... }`: one line, no trailing comma, dotted keys
    /// allowed. It cannot be extended from outside.
    fn inline_table(&mut self, depth: usize) -> Result<V, Refused> {
        self.at += 1;  // the `{`
        let mut node = Node::new(Form::Inline);
        self.skip_ws();
        if self.eat(b"}") {
            return Ok(V::Table(node));
        }
        loop {
            let start = self.at;
            let path = self.key_path()?;
            if depth + path.len() > MAX_DEPTH {
                return self.refuse_at(start, "nested too deep");
            }
            self.skip_ws();
            if !self.eat(b"=") {
                return self.refuse("expected =");
            }
            self.skip_ws();
            // The middle segments of the path are tables around the
            // value, so they count toward the depth it is read at.
            let value = self.value(depth + path.len())?;
            match insert_key(&mut node, &path, value) {
                Ok(()) => {}
                Err(why) => return self.refuse_at(start, why),
            }
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.at += 1;
                    self.skip_ws();
                    if self.peek() == Some(b'}') {
                        return self.refuse("trailing comma in inline table");
                    }
                }
                Some(b'}') => {
                    self.at += 1;
                    return Ok(V::Table(node));
                }
                Some(b'\n') | Some(b'\r') => return self.refuse("newline in inline table"),
                _ => return self.refuse("expected , or }"),
            }
        }
    }

    /// A number or a date-time: the token starts with a digit or a sign.
    fn number_or_datetime(&mut self) -> Result<V, Refused> {
        let start = self.at;
        if let Some(len) = datetime::scan(self.bytes, self.at) {
            self.at += len;
            return match std::str::from_utf8(&self.bytes[start..self.at]) {
                Ok(text) => Ok(V::Date(text.to_string())),
                Err(_) => self.refuse_at(start, "bad date-time"),
            };
        }
        // A bare token up to the next delimiter.
        while let Some(b) = self.peek() {
            if matches!(b, b' ' | b'\t' | b'\n' | b'\r' | b',' | b']' | b'}' | b'#') {
                break;
            }
            self.at += 1;
        }
        self.classify_number(&self.bytes[start..self.at], start)
    }

    /// Classify a bare token as `inf`, `nan`, an integer or a float.
    fn classify_number(&self, token: &[u8], at: usize) -> Result<V, Refused> {
        let signed = matches!(token.first(), Some(b'+') | Some(b'-'));
        let negative = token.first() == Some(&b'-');
        let digits = if signed { &token[1..] } else { token };
        if digits == b"inf" {
            return Ok(V::Float(if negative { f64::NEG_INFINITY } else { f64::INFINITY }));
        }
        if digits == b"nan" {
            return Ok(V::Float(f64::NAN));
        }
        if looks_like_datetime(token) {
            return self.refuse_at(at, "bad date-time");
        }
        // Hex, octal and binary integers: a lowercase prefix, no sign.
        for (prefix, radix) in [(b"0x".as_slice(), 16u32), (b"0o".as_slice(), 8), (b"0b".as_slice(), 2)] {
            if let Some(rest) = digits.strip_prefix(prefix) {
                if signed {
                    return self.refuse_at(at, "bad number");
                }
                return self.based_int(rest, radix, at);
            }
        }
        self.dec_number(digits, negative, at)
    }

    /// The digits of a `0x`, `0o` or `0b` integer, after the prefix.
    fn based_int(&self, rest: &[u8], radix: u32, at: usize) -> Result<V, Refused> {
        let mut value = 0u64;
        let mut seen_digit = false;
        let mut last_underscore = false;
        for &b in rest {
            if b == b'_' {
                if !seen_digit || last_underscore {
                    return self.refuse_at(at, "bad number");
                }
                last_underscore = true;
                continue;
            }
            let digit = match b {
                b'0'..=b'9' => u32::from(b - b'0'),
                b'a'..=b'f' => u32::from(b - b'a') + 10,
                b'A'..=b'F' => u32::from(b - b'A') + 10,
                _ => return self.refuse_at(at, "bad number"),
            };
            if digit >= radix {
                return self.refuse_at(at, "bad number");
            }
            value = match value
                .checked_mul(u64::from(radix))
                .and_then(|v| v.checked_add(u64::from(digit)))
            {
                Some(v) => v,
                None => return self.refuse_at(at, "integer out of range"),
            };
            seen_digit = true;
            last_underscore = false;
        }
        if !seen_digit || last_underscore {
            return self.refuse_at(at, "bad number");
        }
        if value > i64::MAX as u64 {
            return self.refuse_at(at, "integer out of range");
        }
        Ok(V::Int(value as i64))
    }

    /// A decimal integer or float, after any sign.
    fn dec_number(&self, digits: &[u8], negative: bool, at: usize) -> Result<V, Refused> {
        let mut i = 0usize;
        while i < digits.len() && (digits[i].is_ascii_digit() || digits[i] == b'_') {
            i += 1;
        }
        let int_part = &digits[..i];
        if !valid_digit_run(int_part) {
            return self.refuse_at(at, "bad number");
        }
        // Leading zeros are not allowed.
        let int_digits = int_part.iter().filter(|b| b.is_ascii_digit()).count();
        if int_digits > 1 && int_part.first() == Some(&b'0') {
            return self.refuse_at(at, "leading zero");
        }
        let mut is_float = false;
        if digits.get(i) == Some(&b'.') {
            is_float = true;
            i += 1;
            let frac_start = i;
            while i < digits.len() && (digits[i].is_ascii_digit() || digits[i] == b'_') {
                i += 1;
            }
            if !valid_digit_run(&digits[frac_start..i]) {
                return self.refuse_at(at, "bad number");
            }
        }
        if matches!(digits.get(i), Some(b'e') | Some(b'E')) {
            is_float = true;
            i += 1;
            if matches!(digits.get(i), Some(b'+') | Some(b'-')) {
                i += 1;
            }
            let exp_start = i;
            while i < digits.len() && (digits[i].is_ascii_digit() || digits[i] == b'_') {
                i += 1;
            }
            if !valid_digit_run(&digits[exp_start..i]) {
                return self.refuse_at(at, "bad number");
            }
        }
        if i != digits.len() {
            return self.refuse_at(at, "bad number");
        }
        if is_float {
            // The grammar above is a subset of what Rust's float parser
            // takes, once the underscores are out.
            let mut text = String::with_capacity(digits.len() + 1);
            if negative {
                text.push('-');
            }
            for &b in digits {
                if b != b'_' {
                    text.push(b as char);
                }
            }
            return match text.parse::<f64>() {
                Ok(n) => Ok(V::Float(n)),
                Err(_) => self.refuse_at(at, "bad number"),
            };
        }
        // An integer: accumulate the magnitude, then apply the sign, so
        // that -9223372036854775808 (i64::MIN) is in range.
        let mut value = 0u64;
        for &b in int_part {
            if b == b'_' {
                continue;
            }
            value = match value
                .checked_mul(10)
                .and_then(|v| v.checked_add(u64::from(b - b'0')))
            {
                Some(v) => v,
                None => return self.refuse_at(at, "integer out of range"),
            };
        }
        let result = if negative {
            let min_magnitude = (i64::MAX as u64) + 1;
            if value > min_magnitude {
                return self.refuse_at(at, "integer out of range");
            }
            if value == min_magnitude {
                i64::MIN
            } else {
                -(value as i64)
            }
        } else {
            if value > i64::MAX as u64 {
                return self.refuse_at(at, "integer out of range");
            }
            value as i64
        };
        Ok(V::Int(result))
    }
}
