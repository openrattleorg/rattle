//! Line-local scalars and flow collections. All syntax offsets refer to the original line.

use crate::{scalar, Refused, Value, MAX_DEPTH};
use std::collections::BTreeSet;

/// A byte order mark after the start of the source must be in quoted text.
pub(crate) fn reject_byte_order_mark(text: &str, line: usize, column: usize) -> Result<(), Refused> {
    if let Some(at) = text.find('\u{feff}') {
        return Err(Refused { line, column: column + at, why: "unexpected byte order mark" });
    }
    Ok(())
}

/// Reports whether a byte belongs to the punctuation reserved for flow collections.
fn flow_indicator(byte: u8) -> bool {
    matches!(byte, b',' | b'[' | b']' | b'{' | b'}')
}

/// A parser over the remainder of one physical line, without its leading indentation.
pub(crate) struct Inline<'a> {
    text: &'a str,
    line: usize,
    column: usize,
    at: usize,
}

impl<'a> Inline<'a> {
    /// Starts at the first byte of the supplied view of the line.
    pub(crate) fn new(text: &'a str, line: usize, column: usize) -> Inline<'a> {
        Inline { text, line, column, at: 0 }
    }

    /// Reports a failure at the current byte without printing source text.
    fn error(&self, why: &'static str) -> Refused {
        Refused { line: self.line, column: self.column + self.at, why }
    }

    /// Looks at the next byte without consuming it.
    fn byte(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    /// Consumes one matching ASCII byte, or leaves the cursor where it was.
    fn eat(&mut self, byte: u8) -> bool {
        if self.byte() != Some(byte) {
            return false;
        }
        self.at += 1;
        true
    }

    /// Skips spaces and tabs that separate tokens on this line.
    fn spaces(&mut self) {
        while matches!(self.byte(), Some(b' ' | b'\t')) {
            self.at += 1;
        }
    }

    /// Reads one node, leaving only whitespace or a separated comment.
    pub(crate) fn finish(mut self, depth: usize) -> Result<Value, Refused> {
        let value = self.value(depth, false)?;
        let end = self.at;
        self.spaces();
        match self.byte() {
            None => Ok(value),
            Some(b'#') if self.at > end => {
                reject_byte_order_mark(&self.text[self.at..], self.line, self.column + self.at)?;
                Ok(value)
            }
            _ => Err(self.error("unexpected text after value")),
        }
    }

    /// Finds a block-mapping delimiter, without treating colons in quoted strings or URLs as keys.
    pub(crate) fn block_colon(mut self) -> Result<Option<usize>, Refused> {
        match self.byte() {
            Some(b'\'' | b'"') => {
                self.quoted()?;
                self.spaces();
            }
            Some(b'[' | b'{') => return Ok(None),
            _ => { self.plain_end(false); }
        }
        if self.colon(false) {
            Ok(Some(self.at))
        } else {
            Ok(None)
        }
    }

    /// Reads a quoted or plain string key before its already located colon.
    pub(crate) fn block_key(mut self) -> Result<String, Refused> {
        let key = self.key(false)?;
        self.spaces();
        if self.byte().is_some() {
            return Err(self.error("unexpected text after mapping key"));
        }
        Ok(key)
    }

    /// Decides whether a colon separates a mapping key or belongs to plain text.
    fn colon(&self, flow: bool) -> bool {
        if self.byte() != Some(b':') {
            return false;
        }
        match self.text.as_bytes().get(self.at + 1) {
            None | Some(b' ' | b'\t') => true,
            Some(&byte) if flow => flow_indicator(byte),
            _ => false,
        }
    }

    /// A comment starts only where `#` is separated from the preceding plain text.
    fn plain_end(&mut self, flow: bool) {
        let start = self.at;
        while let Some(b) = self.byte() {
            if self.colon(flow) || (flow && flow_indicator(b)) {
                break;
            }
            if b == b'#' && (self.at == start || matches!(self.text.as_bytes().get(self.at - 1), Some(b' ' | b'\t'))) {
                break;
            }
            self.at += 1;
        }
    }

    /// Reads a supported plain scalar, refusing constructs that need a different reader.
    fn plain(&mut self, flow: bool) -> Result<&'a str, Refused> {
        let start = self.at;
        let next = self.text.as_bytes().get(start + 1);
        match self.byte() {
            Some(b'&' | b'*') => return Err(self.error("anchors and aliases are not supported")),
            Some(b'!') => return Err(self.error("explicit tags are not supported")),
            Some(b'|' | b'>') => return Err(self.error("block scalars are not supported")),
            Some(b'%' | b'@' | b'`' | b',' | b']' | b'}' | b'#') => return Err(self.error("unexpected scalar indicator")),
            Some(b'?' | b'-') if matches!(next, None | Some(b' ' | b'\t'))
                || (flow && next.is_some_and(|&byte| flow_indicator(byte))) => {
                return Err(self.error("unexpected block indicator"));
            }
            _ => {}
        }
        self.plain_end(flow);
        let text = self.text[start..self.at].trim_end_matches([' ', '\t']);
        if text.is_empty() {
            return Err(self.error("expected scalar"));
        }
        reject_byte_order_mark(text, self.line, self.column + start)?;
        // Leave the separating spaces for the caller to distinguish a comment from text.
        self.at = start + text.len();
        Ok(text)
    }

    /// Reads a string key; an unquoted typed value is not a string.
    fn key(&mut self, flow: bool) -> Result<String, Refused> {
        match self.byte() {
            Some(b'\'' | b'"') => self.quoted(),
            Some(b'[' | b'{') => Err(self.error("mapping keys must be strings")),
            _ => {
                let start = self.at;
                let text = self.plain(flow)?;
                match scalar::resolve(text) {
                    Ok(Value::String(key)) => Ok(key),
                    _ => Err(Refused { line: self.line, column: self.column + start, why: "non-string mapping key; quote it" }),
                }
            }
        }
    }

    /// Reads a scalar or starts a nested flow collection within the depth bound.
    fn value(&mut self, depth: usize, flow: bool) -> Result<Value, Refused> {
        match self.byte() {
            Some(b'\'' | b'"') => self.quoted().map(Value::String),
            Some(b'[' | b'{') if depth >= MAX_DEPTH => Err(self.error("collection nesting limit exceeded")),
            Some(b'[') => self.sequence(depth + 1),
            Some(b'{') => self.mapping(depth + 1),
            _ => {
                let start = self.at;
                let text = self.plain(flow)?;
                scalar::resolve(text).map_err(|why| Refused { line: self.line, column: self.column + start, why })
            }
        }
    }

    /// Reads a bracketed list, allowing a trailing comma but not an empty item.
    fn sequence(&mut self, depth: usize) -> Result<Value, Refused> {
        self.at += 1;
        let mut items = Vec::new();
        self.spaces();
        while !self.eat(b']') {
            items.push(self.value(depth, true)?);
            self.spaces();
            if self.eat(b']') {
                break;
            }
            if !self.eat(b',') {
                return Err(self.error("expected ',' or ']'"));
            }
            self.spaces();
        }
        Ok(Value::Sequence(items))
    }

    /// Reads a braced map, including empty values, with one entry per string key.
    fn mapping(&mut self, depth: usize) -> Result<Value, Refused> {
        self.at += 1;
        let mut entries = Vec::new();
        let mut keys = BTreeSet::new();
        self.spaces();
        while !self.eat(b'}') {
            let start = self.at;
            let quoted = matches!(self.byte(), Some(b'\'' | b'"'));
            let key = self.key(true)?;
            if !keys.insert(key.clone()) {
                return Err(Refused { line: self.line, column: self.column + start, why: "duplicate mapping key" });
            }
            self.spaces();
            if !(quoted || self.colon(true)) || !self.eat(b':') {
                return Err(self.error("expected ':' after mapping key"));
            }
            self.spaces();
            let value = if matches!(self.byte(), Some(b',' | b'}')) {
                Value::Null
            } else {
                self.value(depth, true)?
            };
            entries.push((key, value));
            self.spaces();
            if self.eat(b'}') {
                break;
            }
            if !self.eat(b',') {
                return Err(self.error("expected ',' or '}'"));
            }
            self.spaces();
        }
        Ok(Value::Mapping(entries))
    }

    /// Reads one line of a quoted scalar, appending untouched UTF-8 between escapes.
    fn quoted(&mut self) -> Result<String, Refused> {
        let quote = self.text.as_bytes()[self.at];
        self.at += 1;
        let mut out = String::new();
        let mut start = self.at;
        while let Some(b) = self.byte() {
            if b == quote {
                out.push_str(&self.text[start..self.at]);
                self.at += 1;
                if quote == b'\'' && self.eat(b'\'') {
                    out.push('\'');
                    start = self.at;
                } else {
                    return Ok(out);
                }
            } else if b == b'\\' && quote == b'"' {
                out.push_str(&self.text[start..self.at]);
                self.at += 1;
                out.push(self.escape()?);
                start = self.at;
            } else {
                self.at += 1;
            }
        }
        Err(self.error("unterminated quoted scalar"))
    }

    /// Decodes a YAML double-quoted escape after its backslash.
    fn escape(&mut self) -> Result<char, Refused> {
        let at = self.at;
        let byte = self.byte().ok_or_else(|| self.error("missing escape"))?;
        self.at += 1;
        Ok(match byte {
            b'0' => '\0',
            b'a' => '\u{7}',
            b'b' => '\u{8}',
            b't' | b'\t' => '\t',
            b'n' => '\n',
            b'v' => '\u{b}',
            b'f' => '\u{c}',
            b'r' => '\r',
            b'e' => '\u{1b}',
            b' ' => ' ',
            b'"' => '"',
            b'/' => '/',
            b'\\' => '\\',
            b'N' => '\u{85}',
            b'_' => '\u{a0}',
            b'L' => '\u{2028}',
            b'P' => '\u{2029}',
            b'x' => self.hex(2)?,
            b'u' => self.hex(4)?,
            b'U' => self.hex(8)?,
            _ => return Err(Refused { line: self.line, column: self.column + at, why: "unknown escape" }),
        })
    }

    /// Reads exactly the required hex digits and checks that they name a Unicode scalar.
    fn hex(&mut self, count: usize) -> Result<char, Refused> {
        let mut number = 0u32;
        for _ in 0..count {
            let digit = self.byte().and_then(|b| char::from(b).to_digit(16)).ok_or_else(|| self.error("invalid hex escape"))?;
            number = number * 16 + digit;
            self.at += 1;
        }
        char::from_u32(number).ok_or_else(|| self.error("invalid Unicode scalar"))
    }
}
