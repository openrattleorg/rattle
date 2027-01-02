//! The indentation-sensitive part of the reader, over borrowed physical lines.

use crate::inline::{reject_byte_order_mark, Inline};
use crate::{Refused, Value, MAX_DEPTH, MAX_SIZE};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
/// The unconsumed portion of a physical line, at its original byte indentation.
struct Line<'a> {
    text: &'a str,
    number: usize,
    indent: usize,
}

impl<'a> Line<'a> {
    /// Names the reason at the first byte of this line or inline node.
    fn error(self, why: &'static str) -> Refused {
        Refused { line: self.number, column: self.indent + 1, why }
    }

    /// Starts a scalar or flow parser at the same source position.
    fn inline(self) -> Inline<'a> {
        Inline::new(self.text, self.number, self.indent + 1)
    }

    /// Skips an indicator and its separating whitespace, preserving the byte column.
    fn after(self, marker: usize) -> Line<'a> {
        let tail = &self.text[marker..];
        let text = tail.trim_start_matches([' ', '\t']);
        Line { text, number: self.number, indent: self.indent + marker + tail.len() - text.len() }
    }

    /// Reports whether the rest of the line is blank or a valid comment.
    fn empty(self) -> Result<bool, Refused> {
        if self.text.starts_with('#') {
            reject_byte_order_mark(self.text, self.number, self.indent + 1)?;
            return Ok(true);
        }
        Ok(self.text.is_empty())
    }

    /// Recognizes a block sequence indicator, not a dash in a scalar.
    fn dash(self) -> bool {
        self.text == "-" || self.text.starts_with("- ") || self.text.starts_with("-\t")
    }

    /// Recognizes a separated document marker at column one.
    fn marker(self, word: &str) -> bool {
        if self.indent != 0 {
            return false;
        }
        if let Some(tail) = self.text.strip_prefix(word) {
            return tail.is_empty() || starts_space(tail);
        }
        false
    }

    /// Reports whether the next line is a marker, not a collection entry.
    fn boundary(self) -> bool {
        self.marker("---") || self.marker("...")
    }
}

/// Reports whether the first byte is YAML flow separation whitespace.
fn starts_space(text: &str) -> bool {
    matches!(text.as_bytes().first(), Some(b' ' | b'\t'))
}

/// Checks the source limit and scans significant lines before forming a document.
pub(crate) fn read(text: &str) -> Result<Value, Refused> {
    if text.len() > MAX_SIZE {
        return Err(Refused { line: 1, column: 1, why: "document byte limit exceeded" });
    }
    let mut lines = Vec::new();
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    for (index, raw) in text.split('\n').enumerate() {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if let Some((at, _)) = line.char_indices().find(|(_, ch)| {
            matches!(ch, '\0'..='\u{8}' | '\u{a}'..='\u{1f}' | '\u{7f}'..='\u{84}' | '\u{86}'..='\u{9f}' | '\u{fffe}' | '\u{ffff}')
        }) {
            return Err(Refused { line: index + 1, column: at + 1, why: "raw control character" });
        }
        let body = line.trim_start_matches([' ', '\t']);
        let indent = line.len() - body.len();
        let at = Line { text: body.trim_end_matches([' ', '\t']), number: index + 1, indent };
        // Whitespace before a blank or comment-only line is separation, not indentation.
        if at.empty()? {
            continue;
        }
        if let Some(tab) = line[..indent].find('\t') {
            return Err(Refused { line: index + 1, column: tab + 1, why: "tab in indentation" });
        }
        if at.boundary() {
            let tail = at.after(3);
            if !tail.empty()? {
                return Err(tail.error("content after document marker"));
            }
        }
        lines.push(at);
    }
    Reader { lines, at: 0 }.document()
}

/// Enters one block collection without letting block and flow nesting budgets diverge.
fn inside(line: Line<'_>, depth: usize) -> Result<usize, Refused> {
    if depth >= MAX_DEPTH {
        return Err(line.error("collection nesting limit exceeded"));
    }
    Ok(depth + 1)
}

/// Reads significant lines in order; an indentation change returns to the caller.
struct Reader<'a> {
    lines: Vec<Line<'a>>,
    at: usize,
}

impl<'a> Reader<'a> {
    /// Looks at the next significant line without consuming it.
    fn next(&self) -> Option<Line<'a>> {
        self.lines.get(self.at).copied()
    }

    /// Reads the single root between optional document markers.
    fn document(mut self) -> Result<Value, Refused> {
        if self.next().is_some_and(|line| line.marker("---")) {
            self.at += 1;
        }
        let value = match self.next() {
            Some(line) if !line.boundary() => {
                self.at += 1;
                self.node(line, 0, None)?
            }
            _ => Value::Null,
        };
        if self.next().is_some_and(|line| line.marker("...")) {
            self.at += 1;
        }
        if let Some(line) = self.next() {
            return Err(line.error("unexpected indentation or another document"));
        }
        Ok(value)
    }

    /// Chooses a block collection or an inline value. A tab after a parent dash
    /// may separate an inline value but may not indent a block collection.
    fn node(&mut self, line: Line<'a>, depth: usize, tab: Option<usize>) -> Result<Value, Refused> {
        let dash = line.dash();
        let colon = if dash { None } else { line.inline().block_colon()? };
        if let Some(column) = tab {
            if dash || colon.is_some() {
                return Err(Refused { line: line.number, column, why: "tab in indentation" });
            }
        }
        if dash {
            return self.sequence(line, inside(line, depth)?);
        }
        if let Some(colon) = colon {
            return self.mapping(line, colon, inside(line, depth)?);
        }
        line.inline().finish(depth)
    }

    /// Reads a child on a following line only if it is farther indented than its parent.
    fn child(&mut self, parent: Line<'a>, depth: usize) -> Result<Value, Refused> {
        if let Some(line) = self.next() {
            if line.indent > parent.indent {
                self.at += 1;
                return self.node(line, depth, None);
            }
        }
        Ok(Value::Null)
    }

    /// Reads consecutive dashes at the first dash's indentation.
    fn sequence(&mut self, mut line: Line<'a>, depth: usize) -> Result<Value, Refused> {
        let mut items = Vec::new();
        loop {
            let item = line.after(1);
            let value = if item.empty()? {
                self.child(line, depth)?
            } else {
                let separator = &line.text[1..item.indent - line.indent];
                let tab = separator.find('\t').map(|at| line.indent + at + 2);
                self.node(item, depth, tab)?
            };
            items.push(value);
            match self.next() {
                Some(next) if next.indent == line.indent && next.dash() => {
                    line = next;
                    self.at += 1;
                }
                _ => break,
            }
        }
        Ok(Value::Sequence(items))
    }

    /// Reads equally indented pairs, keeping the written order and refusing a repeated key.
    fn mapping(&mut self, mut line: Line<'a>, mut colon: usize, depth: usize) -> Result<Value, Refused> {
        let mut pairs = Vec::new();
        let mut keys = BTreeSet::new();
        loop {
            let key = Inline::new(&line.text[..colon], line.number, line.indent + 1).block_key()?;
            if !keys.insert(key.clone()) {
                return Err(line.error("duplicate mapping key"));
            }
            let item = line.after(colon + 1);
            let value = if item.empty()? { self.child(line, depth)? } else { item.inline().finish(depth)? };
            pairs.push((key, value));
            match self.next() {
                Some(next) if next.indent == line.indent && !next.boundary() => {
                    if let Some(at) = next.inline().block_colon()? {
                        colon = at;
                        line = next;
                        self.at += 1;
                    } else {
                        break;
                    }
                }
                _ => break,
            }
        }
        Ok(Value::Mapping(pairs))
    }
}
