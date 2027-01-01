// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What is said of any call of a tactic.

/// The remark on what the set `set` stands for in a list of a tactic's call ([`crate::matter::Added::WhatTheSetStandsFor`]): `members`, and more if `and_more`.
pub(crate) fn what_the_set_stands_for<'a>(
    set: &str,
    members: impl Iterator<Item = &'a str>,
    and_more: bool,
) -> String {
    let mut remark = format!(". (`{set}` is a set: it stands here for `");
    let mut members = members.chain(and_more.then_some("…"));
    if let Some(first) = members.next() {
        remark.push_str(first);
        for member in members {
            remark.push_str(", ");
            remark.push_str(member);
        }
    }
    remark.push_str("`.)");
    remark
}
