// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Refuses a pattern that seems to compare with a constant or a literal, but binds a variable.

use antt_elab::plugin::Refusal;
use antt_elab::session::entry::BoundBy;
use antt_elab::session::entry::Built;
use antt_elab::session::entry::PatternVariable;
use antt_elab::span::Span;

use super::Replay;

const SUFFIXES: [&str; 14] = [
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32",
    "f64",
];

impl<'t> Replay<'_, '_, '_, 't> {
    /// `texts` is where the authors' text with cases lies. antt gives no warning, since it doesn't know the code's
    /// constants and literals.
    pub(super) fn check_matches(&self, built: &Built<'t>, texts: &[Span]) -> Result<(), Refusal> {
        if texts.is_empty() {
            return Ok(());
        }

        // The compiler's own patterns lie in none.
        let is_written = |at: Span| texts.iter().any(|it| it.covers(at));
        let mut variables = built.pattern_variables(&self.names).into_iter();
        let value = variables.find(|it| {
            it.by == BoundBy::Match && reads_as_a_value(&it.name) && is_written(it.at)
        });
        value.map_or(Ok(()), |PatternVariable { at, name, .. }| {
            let message = format!(
                "`{name}` would match anything in a pattern; compare with it by `≡`, write a variant's path, \
                 or rename a variable"
            );
            Err(Refusal::new(at, message))
        })
    }
}

/// Like `LIMIT`, `-1`, `1u8`, `'a'` and `u8::MAX`. antt takes each for one name.
fn reads_as_a_value(name: &str) -> bool {
    let positive = name.strip_prefix('-').unwrap_or(name);
    let is_quoted = name.len() > 2 && name.starts_with('\'') && name.ends_with('\'');
    is_in_capitals(positive)
        || is_a_number(positive)
        || is_a_signed_literal(name)
        || is_quoted
        || name.contains("::")
}

/// `-0x80`, `-0b101`, `-0o17` and `-b'a'` are literals with a sign, which antt takes for one name. So is every name
/// that starts with `-` and then a digit or `b'`.
fn is_a_signed_literal(name: &str) -> bool {
    match name.strip_prefix('-') {
        Some(rest) => rest.starts_with(|it: char| it.is_ascii_digit()) || rest.starts_with("b'"),
        None => false,
    }
}

/// A single capital is as likely a variable.
fn is_in_capitals(name: &str) -> bool {
    let is_in_one = |it: char| it.is_ascii_uppercase() || it.is_ascii_digit() || it == '_';
    let begins_one = name.starts_with(|it: char| it.is_ascii_uppercase());
    name.len() > 1 && begins_one && name.chars().all(is_in_one)
}

/// `0<n` and `2n` are good names for variables.
fn is_a_number(name: &str) -> bool {
    let digits = SUFFIXES.iter().find_map(|it| name.strip_suffix(it)).unwrap_or(name);
    let begins_one = digits.starts_with(|it: char| it.is_ascii_digit());
    begins_one && digits.replace('_', "").parse::<f64>().is_ok()
}
