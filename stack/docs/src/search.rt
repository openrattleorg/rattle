// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! The search box: its script, which is the same for every crate, and the
//! list of names it reads. Pure: the modules of the crate in, a script out.
//!
//! The list is a script and not JSON, so that it loads from a page opened
//! as a file. Everything from the source is inside a string of it, and the
//! search script puts it on the page as text only.

use std::collections::BTreeSet;

use crate::page;
use crate::source::Module;

/// The file of the search script, and of the list. No page can have these
/// names: a module's page ends in `.html`.
pub const SCRIPT_FILE: &str = "search.js";
pub const INDEX_FILE: &str = "search-index.js";

pub const SCRIPT: &str = include_str!("search.js");

/// The most characters of a doc comment that a result shows.
pub const MAX_SUMMARY: usize = 120;

/// `text` as a JavaScript string.
fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            // The last three keep the list safe inside a page and in old engines.
            c if c.is_control() || matches!(c, '<' | '\u{2028}' | '\u{2029}') => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The first paragraph of a doc comment on one line, cut at `MAX_SUMMARY`.
fn summary(doc: &str) -> String {
    let first: Vec<&str> = doc.lines().map(|l| l.trim()).take_while(|l| !l.is_empty()).collect();
    let line = first.join(" ");
    if line.chars().count() <= MAX_SUMMARY {
        return line;
    }
    let mut cut: String = line.chars().take(MAX_SUMMARY - 1).collect();
    cut.push('…');
    cut
}

/// The list: for each module and item its kind, path, address and the
/// first paragraph of its doc.
pub fn index(krate: &str, modules: &[(Vec<String>, Module)]) -> String {
    let mut out = String::from("const docsIndex = [\n");
    // One item written twice, for two targets, is one place on the page.
    let mut seen = BTreeSet::new();
    let mut add = |kind: &str, path: &str, href: &str, doc: &str| {
        if !seen.insert(href.to_string()) {
            return;
        }
        out.push_str(&format!("[{},{},{},{}],\n", quoted(kind), quoted(path), quoted(href), quoted(&summary(doc))));
    };
    for (path, module) in modules {
        let file = page::file_name(krate, path);
        let full = std::iter::once(krate.to_string()).chain(path.iter().cloned()).collect::<Vec<_>>().join("::");
        add(if path.is_empty() { "crate" } else { "mod" }, &full, &file, &module.doc);
        for item in page::items(module) {
            add(&item.kind, &format!("{full}::{}", item.name), &format!("{file}#{}", page::anchor(item)), &item.doc);
        }
    }
    out.push_str("];\n");
    out
}
