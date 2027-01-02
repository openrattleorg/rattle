//! Writes an unambiguous flow document with quoted strings and type-preserving numbers.

use crate::{Value, MAX_DEPTH, MAX_SIZE};
use std::collections::BTreeSet;

/// Why a value could not be written in the supported YAML subset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unwritable {
    Size,
    Depth,
    DuplicateKey,
}

/// Writes one document, including a final LF. Maps keep their insertion order.
/// The result is bounded by the same byte and collection limits as `parse`.
pub fn emit(value: &Value) -> Result<String, Unwritable> {
    let mut writer = Writer { out: String::new() };
    writer.value(value, 0)?;
    writer.part("\n")?;
    Ok(writer.out)
}

/// Collects output, never allowing the buffer past the document byte limit.
struct Writer {
    out: String,
}

impl Writer {
    /// Checks the remaining byte budget before appending text.
    fn part(&mut self, text: &str) -> Result<(), Unwritable> {
        if text.len() > MAX_SIZE - self.out.len() {
            return Err(Unwritable::Size);
        }
        self.out.push_str(text);
        Ok(())
    }

    /// Quotes text without letting its bytes become YAML syntax or raw control characters.
    fn quote(&mut self, text: &str) -> Result<(), Unwritable> {
        self.part("\"")?;
        for ch in text.chars() {
            match ch {
                '\n' => self.part("\\n")?,
                '\r' => self.part("\\r")?,
                '\t' => self.part("\\t")?,
                '"' => self.part("\\\"")?,
                '\\' => self.part("\\\\")?,
                '\0'..='\u{1f}' | '\u{7f}'..='\u{9f}' | '\u{2028}' | '\u{2029}' | '\u{feff}' | '\u{fffe}' | '\u{ffff}' => {
                    self.part(&format!("\\u{:04X}", ch as u32))?;
                }
                _ => {
                    let mut bytes = [0; 4];
                    self.part(ch.encode_utf8(&mut bytes))?;
                }
            }
        }
        self.part("\"")
    }

    /// Writes one typed value, checking collection depth before visiting children.
    fn value(&mut self, value: &Value, depth: usize) -> Result<(), Unwritable> {
        match value {
            Value::Null => self.part("null"),
            Value::Bool(true) => self.part("true"),
            Value::Bool(false) => self.part("false"),
            Value::Integer(n) => self.part(&n.to_string()),
            Value::Float(x) if x.is_nan() => self.part(".nan"),
            Value::Float(x) if *x == f64::INFINITY => self.part(".inf"),
            Value::Float(x) if *x == f64::NEG_INFINITY => self.part("-.inf"),
            Value::Float(x) => self.part(&format!("{x:e}")),
            Value::String(s) => self.quote(s),
            Value::Mapping(_) | Value::Sequence(_) if depth >= MAX_DEPTH => Err(Unwritable::Depth),
            Value::Sequence(items) => {
                self.part("[")?;
                for (i, item) in items.iter().enumerate() {
                    if i != 0 {
                        self.part(", ")?;
                    }
                    self.value(item, depth + 1)?;
                }
                self.part("]")
            }
            Value::Mapping(items) => {
                let mut keys = BTreeSet::new();
                self.part("{")?;
                for (i, (key, item)) in items.iter().enumerate() {
                    // A long key is refused before comparing it or adding it to the set.
                    if key.len() > MAX_SIZE - self.out.len() {
                        return Err(Unwritable::Size);
                    }
                    if !keys.insert(key.as_str()) {
                        return Err(Unwritable::DuplicateKey);
                    }
                    if i != 0 {
                        self.part(", ")?;
                    }
                    self.quote(key)?;
                    self.part(": ")?;
                    self.value(item, depth + 1)?;
                }
                self.part("}")
            }
        }
    }
}
