// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Where a path in a doc comment leads. Pure: the modules of the crate in,
//! addresses of its own pages out.
//!
//! A path is read from the module that the comment is in, as rustdoc reads
//! it: `crate`, `self`, `super` and `Self` work, and `f()` or `fn@f` names the
//! function where another item has the same name. A path that names nothing,
//! or two things, gives no address, and the page shows the text as written.

use std::collections::BTreeMap;

use crate::page;
use crate::source::{Item, Module};

/// Every module and item of one crate by its path inside the crate, each
/// with its kind and address.
#[derive(Debug, Default)]
pub struct Links {
    targets: BTreeMap<String, Vec<(String, String)>>,
}

/// Where a doc comment is: the module, and the type that `Self` names.
pub struct Place<'a> {
    pub links: &'a Links,
    pub module: &'a [String],
    pub owner: Option<&'a str>,
}

impl Links {
    pub fn new(krate: &str, modules: &[(Vec<String>, Module)]) -> Links {
        let mut links = Links::default();
        for (path, module) in modules {
            let file = page::file_name(krate, path);
            links.add(path.join("::"), "mod", file.clone());
            for item in page::items(module) {
                let mut full = path.clone();
                full.push(item.name.clone());
                let full = full.join("::");
                links.add(full.clone(), &item.kind, format!("{file}#{}", page::anchor(item)));
                for member in &item.members {
                    links.add(format!("{full}::{}", member.name), member.kind, format!("{file}#{}", page::member_anchor(item, member)));
                }
            }
        }
        links
    }

    fn add(&mut self, path: String, kind: &str, href: String) {
        let at = self.targets.entry(path).or_default();
        // One item written twice, for two targets, is one place on the page.
        if !at.iter().any(|(_, old)| *old == href) {
            at.push((kind.to_string(), href));
        }
    }
}

/// The kinds that `WORD@` before a path allows, or `None` if it is no such word.
fn kinds_of(word: &str) -> Option<&'static [&'static str]> {
    Some(match word {
        "fn" | "function" | "method" => &["fn"],
        "struct" => &["struct"],
        "enum" => &["enum"],
        "variant" => &["variant"],
        "field" => &["field"],
        "trait" => &["trait"],
        "const" | "constant" => &["const"],
        "static" => &["static"],
        "mod" | "module" => &["mod"],
        "type" => &["struct", "enum", "trait", "type", "mod"],
        "value" => &["fn", "const", "static"],
        _ => return None,
    })
}

fn is_name(word: &str) -> bool {
    word.starts_with(|c: char| c.is_alphabetic() || c == '_') && word.chars().all(|c| c.is_alphanumeric() || c == '_')
}

impl Place<'_> {
    /// The address of what `text` names from here.
    pub fn href(&self, text: &str) -> Option<&str> {
        let (mut kinds, mut path): (&[&str], &str) = match text.split_once('@') {
            Some((word, path)) => (kinds_of(word)?, path),
            None => (&[], text),
        };
        if let Some(function) = path.strip_suffix("()") {
            path = function;
            if kinds.is_empty() {
                kinds = &["fn"];
            }
        }
        let mut words: Vec<&str> = path.split("::").collect();
        if !words.iter().all(|w| is_name(w)) {
            return None;
        }
        let mut base: Vec<&str> = self.module.iter().map(|m| m.as_str()).collect();
        match words[0] {
            "crate" => {
                base.clear();
                words.remove(0);
            }
            "self" => {
                words.remove(0);
            }
            "Self" => words[0] = self.owner?,
            _ => {
                while words.first() == Some(&"super") {
                    base.pop()?;
                    words.remove(0);
                }
            }
        }
        base.extend(words);
        let found = self.links.targets.get(&base.join("::"))?;
        let mut fitting = found.iter().filter(|(kind, _)| kinds.is_empty() || kinds.contains(&kind.as_str()));
        match (fitting.next(), fitting.next()) {
            (Some((_, href)), None) => Some(href),
            _ => None,
        }
    }
}

/// The type that `Self` names in the doc of `item`.
pub fn owner(item: &Item) -> Option<&str> {
    match item.name.split_once("::") {
        Some((ty, _)) => Some(ty),
        None if matches!(item.kind.as_str(), "struct" | "enum" | "trait" | "type") => Some(&item.name),
        None => None,
    }
}
