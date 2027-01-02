//! Resolution of unquoted scalars from YAML 1.2.2, section 10.3.2.

use crate::Value;

/// A core-schema number must fit its representation; it never becomes a string on overflow.
pub(crate) fn resolve(text: &str) -> Result<Value, &'static str> {
    match text {
        "" | "null" | "Null" | "NULL" | "~" => return Ok(Value::Null),
        "true" | "True" | "TRUE" => return Ok(Value::Bool(true)),
        "false" | "False" | "FALSE" => return Ok(Value::Bool(false)),
        ".nan" | ".NaN" | ".NAN" => return Ok(Value::Float(f64::NAN)),
        _ => {}
    }
    let unsigned = text.strip_prefix('+').or_else(|| text.strip_prefix('-')).unwrap_or(text);
    if matches!(unsigned, ".inf" | ".Inf" | ".INF") {
        return Ok(Value::Float(if text.starts_with('-') { f64::NEG_INFINITY } else { f64::INFINITY }));
    }
    if !unsigned.is_empty() && unsigned.bytes().all(|b| b.is_ascii_digit()) {
        return text.parse::<i64>().map(Value::Integer).map_err(|_| "integer out of range");
    }
    if let Some(digits) = text.strip_prefix("0x") {
        if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return based_integer(digits, 16);
        }
    }
    if let Some(digits) = text.strip_prefix("0o") {
        if !digits.is_empty() && digits.bytes().all(|b| matches!(b, b'0'..=b'7')) {
            return based_integer(digits, 8);
        }
    }
    if decimal_float(unsigned.as_bytes()) {
        let n = text.parse::<f64>().map_err(|_| "float out of range")?;
        if !n.is_finite() {
            return Err("float out of range");
        }
        return Ok(Value::Float(n));
    }
    Ok(Value::String(text.to_owned()))
}

/// Converts an already recognized octal or hex integer without wrapping.
fn based_integer(digits: &str, radix: u32) -> Result<Value, &'static str> {
    i64::from_str_radix(digits, radix).map(Value::Integer).map_err(|_| "integer out of range")
}

/// Recognizes the unsuffixed, unsigned magnitude part of a decimal core float.
fn decimal_float(bytes: &[u8]) -> bool {
    let mut at = after_digits(bytes, 0);
    let whole = at;
    if bytes.get(at) == Some(&b'.') {
        at += 1;
        let start = at;
        at = after_digits(bytes, at);
        if at == start && whole == 0 {
            return false;
        }
    } else if whole == 0 {
        return false;
    }
    if matches!(bytes.get(at), Some(b'e' | b'E')) {
        at += 1;
        if matches!(bytes.get(at), Some(b'+' | b'-')) {
            at += 1;
        }
        let start = at;
        at = after_digits(bytes, at);
        if at == start {
            return false;
        }
    }
    at == bytes.len()
}

/// Returns the first byte after the run of decimal digits, or the end.
fn after_digits(bytes: &[u8], mut at: usize) -> usize {
    while bytes.get(at).is_some_and(|b| b.is_ascii_digit()) {
        at += 1;
    }
    at
}
