// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Byte offsets ↔ the protocol's positions (zero-based line, UTF-16 code-unit column).

use serde_json::{Value, json};
use std::borrow::Cow;
use std::sync::OnceLock;

const STEP: usize = 1024;

/// Line starts of one text, for converting both ways.
pub struct LineIndex<'a> {
    text: Cow<'a, str>,
    /// Byte offset of the first character of each line (line 0 starts at 0).
    starts: Vec<usize>,
    /// Byte offset and UTF-16 column at character boundaries within long lines.
    /// As in antt_bytes::span::LineMap, avoid recounting the whole prefix for every range.
    marks: OnceLock<Vec<(usize, usize)>>,
}

impl<'a> LineIndex<'a> {
    pub fn new(text: &'a str) -> LineIndex<'a> {
        Self::build(Cow::Borrowed(text))
    }

    pub(crate) fn owned(text: String) -> LineIndex<'static> {
        LineIndex::build(Cow::Owned(text))
    }

    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    fn build(text: Cow<'a, str>) -> Self {
        let mut starts = vec![0];
        let bytes = text.as_bytes();
        for (i, &b) in bytes.iter().enumerate() {
            if b == b'\n' || (b == b'\r' && bytes.get(i + 1) != Some(&b'\n')) {
                starts.push(i + 1);
            }
        }
        Self {
            text,
            starts,
            marks: OnceLock::new(),
        }
    }

    fn marks(&self) -> &[(usize, usize)] {
        self.marks.get_or_init(|| {
            let mut marks = Vec::new();
            let ends = self.starts.iter().copied().skip(1).chain([self.text.len()]);
            for (&start, end) in self.starts.iter().zip(ends) {
                let (mut at, mut units) = (start, 0);
                while end - at > STEP {
                    let next = self.text.floor_char_boundary(at + STEP);
                    units += self.text[at..next]
                        .chars()
                        .map(char::len_utf16)
                        .sum::<usize>();
                    marks.push((next, units));
                    at = next;
                }
            }
            marks
        })
    }

    /// The line a byte offset is on (clamped into the text).
    pub fn line_of(&self, offset: usize) -> usize {
        let offset = offset.min(self.text.len());
        match self.starts.binary_search(&offset) {
            Ok(l) => l,
            Err(l) => l - 1,
        }
    }

    /// (line, UTF-16 column) of a byte offset (clamped into the text; an offset inside a
    /// multi-byte character counts as that character's start).
    pub fn position(&self, offset: usize) -> (u32, u32) {
        let offset = self.text.floor_char_boundary(offset);
        let line = self.line_of(offset);
        let (start, end) = self.line_span(line);
        let offset = offset.min(end);
        let (mut from, mut col) = (start, 0);
        if offset - start > STEP {
            let marks = self.marks();
            let n = marks.partition_point(|&(at, _)| at <= offset);
            if let Some(&(at, units)) = marks[..n].last()
                && at >= start
            {
                (from, col) = (at, units);
            }
        }
        col += self.text[from..offset]
            .chars()
            .map(char::len_utf16)
            .sum::<usize>();
        (line as u32, col as u32)
    }

    pub fn position_json(&self, offset: usize) -> Value {
        let (line, character) = self.position(offset);
        json!({"line": line, "character": character})
    }

    pub fn range_json(&self, start: usize, end: usize) -> Value {
        // A diagnostic on the CR alone would otherwise shrink to an empty range.
        let end = if start < end && self.text.as_bytes().get(end - 1..=end) == Some(b"\r\n") {
            end + 1
        } else {
            end
        };
        json!({"start": self.position_json(start), "end": self.position_json(end.max(start))})
    }

    /// The byte offset of a protocol position (clamped to the line's end).
    pub fn offset(&self, line: u32, character: u32) -> usize {
        let line = line as usize;
        if line >= self.starts.len() {
            return self.text.len();
        }
        let (start, end) = self.line_span(line);
        let (mut from, mut units) = (start, 0);
        if end - start > STEP {
            let marks = self.marks();
            let n = marks.partition_point(|&(at, col)| {
                at < start || (at < end && col <= character as usize)
            });
            if let Some(&(at, col)) = marks[..n].last()
                && at >= start
            {
                (from, units) = (at, col);
            }
        }
        for (i, c) in self.text[from..end].char_indices() {
            if units >= character as usize {
                return from + i;
            }
            units += c.len_utf16();
        }
        end
    }

    /// LSP positions past the line end refer to that end. A split surrogate
    /// rounds forward instead, so reject it for requests and edits alike.
    pub(crate) fn protocol_offset(&self, line: u32, character: u32) -> Option<usize> {
        if line as usize >= self.starts.len() || character > i32::MAX as u32 {
            return None;
        }
        let at = self.offset(line, character);
        (self.position(at).1 <= character).then_some(at)
    }

    pub(crate) fn edit_offset(&self, pos: &Value) -> Option<usize> {
        let line = u32::try_from(pos["line"].as_u64()?).ok()?;
        let character = u32::try_from(pos["character"].as_u64()?).ok()?;
        self.protocol_offset(line, character)
    }

    /// The byte range of line `line`, without its newline.
    pub fn line_span(&self, line: usize) -> (usize, usize) {
        let Some(&start) = self.starts.get(line) else {
            return (self.text.len(), self.text.len());
        };
        let mut end = self.starts.get(line + 1).map_or(self.text.len(), |&e| e);
        let b = self.text.as_bytes();
        if end > start && b[end - 1] == b'\n' {
            end -= 1;
        }
        if end > start && b[end - 1] == b'\r' {
            end -= 1;
        }
        (start, end)
    }
}
