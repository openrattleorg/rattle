// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! One HTML page per module. Pure: a `Module` and its place in the crate
//! in, the page's text out.
//!
//! Every word that comes from the source (doc text, names, signatures) is
//! escaped, so a doc comment can never put markup or a script on the page.
//! Doc text keeps a small part of Markdown: paragraphs, `- ` lists,
//! fenced code blocks, `code` spans and links: to an item of the crate by
//! its path (`links`), or to a web address.

use crate::links::{self, Links, Place};
use crate::search;
use crate::source::{Item, Member, Module};

/// The file a module's page is written to: `index.html` for the crate's
/// root (`path` empty), else the crate's name and the module path joined
/// by dots, which a root page can never be named.
pub fn file_name(krate: &str, path: &[String]) -> String {
    if path.is_empty() { "index.html".to_string() } else { format!("{krate}.{}.html", path.join(".")) }
}

/// `text` safe inside HTML text and quoted attributes.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// `text` in backticks from the start of `here` as a `<code>` span, and how
/// many bytes it took; `None` when the first backtick has no second.
fn code_span(here: &str) -> Option<(String, usize)> {
    let inside = &here[1..];
    let end = inside.find('`')?;
    Some((format!("<code>{}</code>", escape(&inside[..end])), end + 2))
}

/// Where the bracket that opens `here` closes. Brackets in a code span do
/// not count.
fn closing(here: &str, open: char, close: char) -> Option<usize> {
    let mut depth = 0;
    let mut in_code = false;
    for (i, c) in here.char_indices() {
        match c {
            '`' => in_code = !in_code,
            _ if in_code => {}
            c if c == open => depth += 1,
            c if c == close && depth == 1 => return Some(i),
            c if c == close => depth -= 1,
            _ => {}
        }
    }
    None
}

/// `target` if it is a web address. No other scheme makes a link, so a doc
/// comment can't write a `javascript:` one.
fn web(target: &str) -> Option<&str> {
    let known = target.starts_with("https://") || target.starts_with("http://");
    if known && !target.contains(|c: char| c.is_whitespace() || c.is_control()) { Some(target) } else { None }
}

/// The link at the start of `here`, and how many bytes it took: `[path]`,
/// `[text](path)`, `[text][path]` or `[text](https://...)`. `None` when it
/// leads nowhere.
fn link(here: &str, place: &Place) -> Option<(String, usize)> {
    let end = closing(here, '[', ']')?;
    let label = &here[1..end];
    let after = &here[end + 1..];
    let (shown, target, length) = if after.starts_with('(') {
        let close = closing(after, '(', ')')?;
        (label, &after[1..close], end + 1 + close + 1)
    } else if after.starts_with('[') {
        let close = closing(after, '[', ']')?;
        (label, &after[1..close], end + 1 + close + 1)
    } else {
        (label, label, end + 1)
    };
    let path = target.trim().trim_matches('`');
    let href = if after.starts_with('(') { web(path) } else { None }.or_else(|| place.href(path))?;
    // `fn@f` is shown as `f`, when the path is also the text.
    let kind = if length == end + 1 { path.find('@').map(|at| &path[..=at]) } else { None };
    let text = match kind {
        Some(kind) => inline(&shown.replacen(kind, "", 1), None),
        None => inline(shown, None),
    };
    Some((format!("<a href=\"{}\">{text}</a>", escape(href)), length))
}

/// Doc text, escaped, with each pair of backticks made a `<code>` span and,
/// with a `place`, the links made. An unpaired backtick, and brackets that
/// are no link, stay as they are.
fn inline(text: &str, place: Option<&Place>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(['`', '[']) {
        out.push_str(&escape(&rest[..at]));
        let here = &rest[at..];
        let made = match place {
            _ if here.starts_with('`') => code_span(here),
            Some(place) => link(here, place),
            None => None,
        };
        let (html, length) = made.unwrap_or_else(|| (here[..1].to_string(), 1));
        out.push_str(&html);
        rest = &here[length..];
    }
    out.push_str(&escape(rest));
    out
}

/// Doc text as HTML. A path in it is read from `place`.
pub fn doc_html(text: &str, place: &Place) -> String {
    let mut out = String::new();
    let mut paragraph: Vec<&str> = Vec::new();
    let mut list: Vec<String> = Vec::new();
    let mut fence: Option<Vec<&str>> = None;
    let flush = |out: &mut String, paragraph: &mut Vec<&str>, list: &mut Vec<String>| {
        if !paragraph.is_empty() {
            let joined: Vec<String> = paragraph.iter().map(|l| l.trim().to_string()).collect();
            out.push_str(&format!("<p>{}</p>\n", inline(&joined.join("\n"), Some(place))));
            paragraph.clear();
        }
        if !list.is_empty() {
            out.push_str("<ul>\n");
            for entry in list.iter() {
                out.push_str(&format!("<li>{}</li>\n", inline(entry.trim(), Some(place))));
            }
            out.push_str("</ul>\n");
            list.clear();
        }
    };
    for line in text.lines() {
        if let Some(code) = fence.as_mut() {
            if line.trim_start().starts_with("```") {
                out.push_str(&format!("<pre><code>{}</code></pre>\n", escape(&code.join("\n"))));
                fence = None;
            } else {
                code.push(line);
            }
        } else if line.trim_start().starts_with("```") {
            flush(&mut out, &mut paragraph, &mut list);
            fence = Some(Vec::new());
        } else if line.trim().is_empty() {
            flush(&mut out, &mut paragraph, &mut list);
        } else if let Some(entry) = line.trim_start().strip_prefix("- ") {
            if !paragraph.is_empty() {
                let mut none = Vec::new();
                flush(&mut out, &mut paragraph, &mut none);
            }
            list.push(entry.to_string());
        } else if !list.is_empty() && line.starts_with(' ') {
            // A list entry's next line.
            if let Some(last) = list.last_mut() {
                last.push(' ');
                last.push_str(line.trim());
            }
        } else {
            if !list.is_empty() {
                let mut none = Vec::new();
                flush(&mut out, &mut none, &mut list);
            }
            paragraph.push(line);
        }
    }
    if let Some(code) = fence {
        out.push_str(&format!("<pre><code>{}</code></pre>\n", escape(&code.join("\n"))));
    }
    flush(&mut out, &mut paragraph, &mut list);
    out
}

const STYLE: &str = "body{font:16px/1.5 system-ui,sans-serif;max-width:52rem;margin:0 auto;padding:1rem;color:#1d1d1f}\
pre{white-space:pre-wrap;overflow-wrap:anywhere;background:#f4f4f6;padding:.6rem;border-radius:6px}\
code{font:14px ui-monospace,monospace}h3 code{font-weight:normal;color:#666}\
section{border-top:1px solid #ddd;margin-top:1rem}nav a{margin-right:.5rem}\
#results{list-style:none;padding:0}";

/// The items that a module's page lists: all but the modules that have a
/// page of their own.
pub fn items(module: &Module) -> impl Iterator<Item = &Item> {
    module.items.iter().filter(|i| !(i.kind == "mod" && module.mods.contains(&i.name)))
}

/// The anchor of an item on its page.
pub fn anchor(item: &Item) -> String {
    format!("{}.{}", item.kind, item.name.replace("::", "."))
}

/// The anchor of a variant or field, scoped to its type.
pub fn member_anchor(item: &Item, member: &Member) -> String {
    format!("{}.{}.{}", member.kind, item.name, member.name)
}

/// The page of the module at `path` in crate `krate`.
pub fn render(krate: &str, path: &[String], module: &Module, links: &Links) -> String {
    let full = std::iter::once(krate.to_string()).chain(path.iter().cloned()).collect::<Vec<_>>().join("::");
    let mut out = format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<style>{STYLE}</style>\n\
<script src=\"{}\" defer></script>\n<script src=\"{}\" defer></script>\n</head>\n<body>\n<nav>",
        escape(&full),
        search::INDEX_FILE,
        search::SCRIPT_FILE
    );
    for depth in 0..=path.len() {
        let name = if depth == 0 { krate } else { path[depth - 1].as_str() };
        out.push_str(&format!("<a href=\"{}\">{}</a>", escape(&file_name(krate, &path[..depth])), escape(name)));
    }
    out.push_str(&format!("</nav>\n<h1>{} <code>{}</code></h1>\n", if path.is_empty() { "Crate" } else { "Module" }, escape(&full)));
    out.push_str(&doc_html(&module.doc, &Place { links, module: path, owner: None }));
    if !module.mods.is_empty() {
        out.push_str("<h2>Modules</h2>\n<ul>\n");
        for name in &module.mods {
            let mut child = path.to_vec();
            child.push(name.clone());
            out.push_str(&format!("<li><a href=\"{}\">{}</a></li>\n", escape(&file_name(krate, &child)), escape(name)));
        }
        out.push_str("</ul>\n");
    }
    let items: Vec<&Item> = items(module).collect();
    if !items.is_empty() {
        out.push_str("<h2>Items</h2>\n");
        for item in items {
            out.push_str(&format!(
                "<section id=\"{}\">\n<h3><code>{}</code> {}</h3>\n<pre><code>{}</code></pre>\n{}",
                escape(&anchor(item)),
                escape(&item.kind),
                escape(&item.name),
                escape(&item.signature),
                doc_html(&item.doc, &Place { links, module: path, owner: links::owner(item) })
            ));
            if !item.members.is_empty() {
                let name = if item.kind == "enum" { "Variants" } else { "Fields" };
                out.push_str(&format!("<h4>{name}</h4>\n<ul>\n"));
                for member in &item.members {
                    out.push_str(&format!("<li id=\"{}\"><code>{}</code></li>\n",
                        escape(&member_anchor(item, member)), escape(&member.name)));
                }
                out.push_str("</ul>\n");
            }
            out.push_str("</section>\n");
        }
    }
    out.push_str("</body>\n</html>\n");
    out
}
