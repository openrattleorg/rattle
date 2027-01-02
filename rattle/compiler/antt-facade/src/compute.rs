// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Reads the bytes that a definition computes to.

use antt_elab::items::Datum;
use antt_elab::items::KernelItems;

/// The definition has the type `Option (List ℕ)`. Gives `None` unless it computes to some bytes.
pub(crate) fn bytes_of(items: KernelItems<'_>, name: &str) -> Option<Vec<u8>> {
    bytes_in(items.value(name).ok()?)
}

/// The bytes of a value of that type, which have to be all of it: a list that ends in anything but `nil`, or that
/// is followed by more, is no list of bytes.
fn bytes_in(nodes: impl IntoIterator<Item = Datum>) -> Option<Vec<u8>> {
    let mut nodes = nodes.into_iter();
    let Datum::Constructor { fields: 1, .. } = nodes.next()? else {
        return None;
    };

    let mut bytes = Vec::new();
    loop {
        match nodes.next()? {
            Datum::Constructor { fields: 2, .. } => bytes.push(next_byte(&mut nodes)?),
            Datum::Constructor { fields: 0, .. } => break,
            _ => return None,
        }
    }
    nodes.next().is_none().then_some(bytes)
}

/// A number may be `suc`s around `zero` or a literal.
fn next_byte(nodes: &mut impl Iterator<Item = Datum>) -> Option<u8> {
    let mut added = 0u8;
    loop {
        match nodes.next()? {
            Datum::Constructor { fields: 1, .. } => added = added.checked_add(1)?,
            Datum::Constructor { fields: 0, .. } => return Some(added),
            Datum::Literal { bytes, .. } if bytes.len() <= 1 => {
                return added.checked_add(bytes.first().copied().unwrap_or(0));
            }
            _ => return None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn con(fields: u32) -> Datum {
        Datum::Constructor {
            name: "c".into(),
            fields,
        }
    }

    fn lit(byte: u8) -> Datum {
        Datum::Literal {
            extension: "nat",
            bytes: vec![byte].into(),
        }
    }

    #[test]
    fn a_list_that_ends_in_nil_gives_its_bytes() {
        let value = [con(1), con(2), lit(7), con(2), con(1), con(0), con(0)];
        assert_eq!(bytes_in(value), Some(vec![7, 1]));
        assert_eq!(bytes_in([con(1), con(0)]), Some(vec![]));
    }

    #[test]
    fn a_value_that_is_not_all_a_list_of_bytes_gives_none() {
        // `some (suc zero)`, which is no list
        assert_eq!(bytes_in([con(1), con(1), con(0)]), None);
        // a list that ends in something that is neither `cons` nor `nil`
        assert_eq!(bytes_in([con(1), con(2), lit(7), con(3)]), None);
        // a list with a part left over
        assert_eq!(bytes_in([con(1), con(2), lit(7), con(0), con(0)]), None);
        // not even a `some`
        assert_eq!(bytes_in([con(0)]), None);
    }
}
