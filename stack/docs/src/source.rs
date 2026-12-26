// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Reading one source file: its `//!` text, its `pub mod` names, and each
//! public item with its `///` text and its signature. Pure: text in, a
//! `Module` out.
//!
//! The file is read line by line with the state a line can leave open
//! carried to the next: a block comment (nested, as in Rust), a string, or
//! a raw string. Braces inside those, and in a char literal, are not code,
//! so they never change the depth that decides what is an item.

/// What one file says about itself and its public items.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Module {
    /// Its `//!` lines, without the marker.
    pub doc: String,
    /// The names of its `pub mod NAME;` lines: modules in their own files.
    pub mods: Vec<String>,
    /// Its public items, in the order they are written.
    pub items: Vec<Item>,
}

/// One public item: at the top of the file, or a `pub fn` of an inherent
/// `impl` there (named `Type::name`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// fn, struct, enum, trait, const, static, type or mod.
    pub kind: String,
    pub name: String,
    /// Its declaration up to the body or the value, as written (the lines
    /// of a long one kept, their common indent removed).
    pub signature: String,
    /// Its `///` lines, without the marker.
    pub doc: String,
    /// Its enum variants or public named struct fields, in source order.
    pub members: Vec<Member>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub kind: &'static str,
    pub name: String,
}

const KINDS: [&str; 8] = ["fn", "struct", "enum", "trait", "const", "static", "type", "mod"];

/// The most lines one signature may take; a longer one is cut there.
pub const MAX_SIGNATURE_LINES: usize = 40;

/// What a line leaves open for the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Open {
    #[default]
    Code,
    /// Block comments, this many deep.
    Comment(usize),
    String,
    /// A raw string closed by `"` and this many `#`.
    Raw(usize),
}

/// `line` with every char that is not code (in a comment, a string or a
/// char literal) replaced by a space, so a position in it is a position in
/// `line`; and what it leaves open.
fn blank(line: &[char], mut open: Open) -> (Vec<char>, Open) {
    let mut out = vec![' '; line.len()];
    let mut i = 0;
    while i < line.len() {
        let c = line[i];
        let next = line.get(i + 1).copied();
        match open {
            Open::Comment(depth) => {
                if c == '*' && next == Some('/') {
                    open = if depth == 1 { Open::Code } else { Open::Comment(depth - 1) };
                    i += 2;
                } else if c == '/' && next == Some('*') {
                    open = Open::Comment(depth + 1);
                    i += 2;
                } else {
                    i += 1;
                }
            }
            Open::String => {
                if c == '\\' {
                    i += 2;
                } else {
                    if c == '"' {
                        open = Open::Code;
                    }
                    i += 1;
                }
            }
            Open::Raw(hashes) => {
                if c == '"' && line[i + 1..].iter().take(hashes).filter(|&&h| h == '#').count() == hashes {
                    open = Open::Code;
                    i += 1 + hashes;
                } else {
                    i += 1;
                }
            }
            Open::Code => {
                let word = |k: usize| line[k].is_alphanumeric() || line[k] == '_';
                // `r"`, `r#"` and `br"` open a raw string; `bar"` does not.
                let ident_before = i > 0 && word(i - 1) && !(line[i - 1] == 'b' && (i < 2 || !word(i - 2)));
                if c == '/' && next == Some('/') {
                    break;
                } else if c == '/' && next == Some('*') {
                    open = Open::Comment(1);
                    i += 2;
                } else if c == '"' {
                    open = Open::String;
                    i += 1;
                } else if c == 'r' && !ident_before && matches!(next, Some('"' | '#')) {
                    let hashes = line[i + 1..].iter().take_while(|&&h| h == '#').count();
                    if line.get(i + 1 + hashes) == Some(&'"') {
                        open = Open::Raw(hashes);
                        i += 2 + hashes;
                    } else {
                        out[i] = c;
                        i += 1;
                    }
                } else if c == '\'' {
                    // A char literal is 'x' or '\..'; anything else is a lifetime.
                    if next == Some('\\') {
                        let end = line[i + 2..].iter().position(|&q| q == '\'').map_or(line.len(), |p| i + 3 + p);
                        i = end;
                    } else if line.get(i + 2) == Some(&'\'') {
                        i += 3;
                    } else {
                        out[i] = c;
                        i += 1;
                    }
                } else {
                    out[i] = c;
                    i += 1;
                }
            }
        }
    }
    (out, open)
}

/// The text of a doc comment line after `marker` (`///` or `//!`), with one
/// leading space removed; `None` when the line is not one (`////` is a
/// plain comment).
fn doc_text<'a>(trimmed: &'a str, marker: &str) -> Option<&'a str> {
    let rest = trimmed.strip_prefix(marker)?;
    if marker == "///" && rest.starts_with('/') {
        return None;
    }
    Some(rest.strip_prefix(' ').unwrap_or(rest))
}

/// The kind and name of a public item on `code` (a blanked line, trimmed),
/// or `None`. `pub(crate)` and the like are not public.
fn item_head(code: &str) -> Option<(String, String)> {
    let rest = code.strip_prefix("pub ")?;
    let mut words = rest.split_whitespace().peekable();
    let mut kind = words.next()?;
    while matches!(kind, "async" | "unsafe" | "extern") || (kind == "const" && words.peek() == Some(&"fn")) {
        kind = words.next()?;
    }
    if !KINDS.contains(&kind) {
        return None;
    }
    let word = words.next()?;
    let name: String = word.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
    if name.is_empty() {
        return None;
    }
    Some((kind.to_string(), name))
}

/// Where the declaration on `code` ends: the `{` of a body, the `;` of an
/// item without one, or the `=` of a const, static or type value, outside
/// any brackets. `None` when it goes on past this line.
fn declaration_end(code: &[char], kind: &str, depth: &mut i32) -> Option<usize> {
    for (i, &c) in code.iter().enumerate() {
        match c {
            '(' | '[' => *depth += 1,
            ')' | ']' => *depth -= 1,
            '{' | ';' if *depth <= 0 => return Some(i),
            '=' if *depth <= 0 && matches!(kind, "const" | "static") && code.get(i + 1) != Some(&'=') => return Some(i),
            _ => {}
        }
    }
    None
}

/// The common leading spaces of `lines` removed, each line's end trimmed.
fn dedent(lines: &[String]) -> String {
    let indent = lines.iter().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
    let cut: Vec<String> = lines.iter().map(|l| l.get(indent..).unwrap_or("").trim_end().to_string()).collect();
    cut.join("\n").trim().to_string()
}

/// The type an `impl` line names. A trait's impl gives a name too, but
/// its methods can't be `pub`, so none of them is listed.
fn inherent_impl(code: &str) -> Option<String> {
    let rest = code.strip_prefix("impl")?;
    if !rest.starts_with([' ', '<']) {
        return None;
    }
    // Skip the impl's own generics, then take the type's name.
    let mut angle = 0;
    let mut start = None;
    for (i, c) in rest.char_indices() {
        match c {
            '<' => angle += 1,
            '>' => angle -= 1,
            c if angle == 0 && (c.is_alphanumeric() || c == '_') => {
                start = Some(i);
                break;
            }
            _ => {}
        }
    }
    let name: String = rest[start?..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
    Some(name)
}

/// One item being read: its head, its lines so far, and its bracket depth.
struct Pending {
    /// The type of the inherent impl it is a method of.
    method_of: Option<String>,
    kind: String,
    name: String,
    lines: Vec<String>,
    doc: String,
    brackets: i32,
}

/// The blanked code inside a public struct or enum's braces.
struct TypeBody {
    item: usize,
    braces: usize,
    code: String,
}

impl TypeBody {
    fn read(mut self, code: &[char], module: &mut Module) -> Option<Self> {
        for &c in code {
            match c {
                '{' => self.braces += 1,
                '}' => {
                    self.braces -= 1;
                    if self.braces == 0 {
                        let item = &mut module.items[self.item];
                        let kind = if item.kind == "struct" { "field" } else { "variant" };
                        item.members = members(&self.code, kind);
                        return None;
                    }
                }
                _ => {}
            }
            self.code.push(c);
        }
        self.code.push('\n');
        Some(self)
    }
}

/// One member name, after any attributes and, for fields, plain `pub`.
fn member(entry: &str, kind: &'static str) -> Option<Member> {
    let mut entry = entry.trim_start();
    while let Some(attr) = entry.strip_prefix("#[") {
        let mut depth = 1;
        let end = attr.char_indices().find_map(|(i, c)| {
            if c == '[' {
                depth += 1;
            } else if c == ']' {
                depth -= 1;
            }
            (depth == 0).then_some(i)
        })?;
        entry = attr[end + 1..].trim_start();
    }
    if kind == "field" {
        entry = entry.strip_prefix("pub")?;
        if !entry.starts_with(char::is_whitespace) {
            return None;
        }
        entry = entry.trim_start();
    }
    let name: String = entry.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
    if name.is_empty() || (kind == "field" && !entry[name.len()..].trim_start().starts_with(':')) {
        return None;
    }
    Some(Member { kind, name })
}

/// Separate members at commas outside their attributes, payloads and types.
fn members(body: &str, kind: &'static str) -> Vec<Member> {
    let mut out = Vec::new();
    let mut closes = Vec::new();
    let mut start = 0;
    for (i, c) in body.char_indices() {
        match c {
            '(' => closes.push(')'),
            '[' => closes.push(']'),
            '{' => closes.push('}'),
            '<' if closes.last() == Some(&'>')
                || (closes.is_empty() && (kind == "field" || body[..i].ends_with("::"))) => closes.push('>'),
            '>' if body[..i].ends_with('-') => {} // A function type's return arrow.
            ',' if closes.is_empty() => {
                out.extend(member(&body[start..i], kind));
                start = i + 1;
            }
            _ if closes.last() == Some(&c) => { closes.pop(); }
            _ => {}
        }
    }
    out.extend(member(&body[start..], kind));
    out
}

/// Reads one source file.
pub fn parse(text: &str) -> Module {
    let mut module = Module::default();
    let mut open = Open::Code;
    let mut depth: i32 = 0;
    let mut doc: Vec<String> = Vec::new();
    let mut module_doc: Vec<String> = Vec::new();
    let mut pending: Option<Pending> = None;
    let mut type_body: Option<TypeBody> = None;
    let mut impl_type: Option<String> = None;
    for raw in text.lines() {
        let chars: Vec<char> = raw.chars().collect();
        let starts_in_code = open == Open::Code;
        let at = depth;
        let (code, after) = blank(&chars, open);
        open = after;
        let code_text: String = code.iter().collect();
        let trimmed = raw.trim();

        if let Some(body) = type_body.take() {
            type_body = body.read(&code, &mut module);
        } else if let Some(item) = pending.take() {
            pending = step(&mut module, item, &chars, &code, &mut type_body);
        } else if starts_in_code && at == 0 && doc_text(trimmed, "//!").is_some() {
            module_doc.push(doc_text(trimmed, "//!").unwrap_or("").to_string());
        } else if starts_in_code && doc_text(trimmed, "///").is_some() {
            doc.push(doc_text(trimmed, "///").unwrap_or("").to_string());
        } else if trimmed.starts_with("#[") || code_text.trim().is_empty() {
            // Attributes, blank lines and plain comments keep the doc above them.
        } else {
            let code_trim = code_text.trim();
            let in_impl = at == 1 && impl_type.is_some();
            if at == 0 {
                impl_type = inherent_impl(code_trim);
            }
            if let Some((kind, name)) = item_head(code_trim).filter(|(kind, _)| at == 0 || (in_impl && kind == "fn")) {
                let method_of = if at == 0 { None } else { impl_type.clone() };
                let item = Pending { method_of, kind, name, lines: Vec::new(), doc: doc.join("\n"), brackets: 0 };
                pending = step(&mut module, item, &chars, &code, &mut type_body);
            }
            doc.clear();
        }
        for c in &code {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
        }
        if depth <= 0 {
            depth = 0;
            impl_type = None;
        }
    }
    if let Some(item) = pending {
        finish(&mut module, item, None);
    }
    module.doc = module_doc.join("\n").trim().to_string();
    module
}

/// Adds one line to `item`: finished when its declaration ends on it (or
/// it reached `MAX_SIGNATURE_LINES`), else handed back to read on.
fn step(module: &mut Module, mut item: Pending, chars: &[char], code: &[char], type_body: &mut Option<TypeBody>) -> Option<Pending> {
    match declaration_end(code, &item.kind, &mut item.brackets) {
        Some(end) => {
            item.lines.push(chars[..end].iter().collect());
            let read_body = code[end] == '{' && matches!(item.kind.as_str(), "struct" | "enum");
            let item_index = module.items.len();
            finish(module, item, Some(code[end]));
            if read_body {
                *type_body = TypeBody { item: item_index, braces: 1, code: String::new() }.read(&code[end + 1..], module);
            }
            None
        }
        None if item.lines.len() + 1 >= MAX_SIGNATURE_LINES => {
            item.lines.push(chars.iter().collect());
            finish(module, item, None);
            None
        }
        None => {
            item.lines.push(chars.iter().collect());
            Some(item)
        }
    }
}

/// Records a finished item, ended by `end` (`{`, `;` or `=`): a `pub mod
/// NAME;` is also a module in its own file; a method is named
/// `Type::name`.
fn finish(module: &mut Module, item: Pending, end: Option<char>) {
    if item.kind == "mod" && end == Some(';') {
        module.mods.push(item.name.clone());
    }
    let name = match &item.method_of {
        Some(ty) => format!("{ty}::{}", item.name),
        None => item.name,
    };
    module.items.push(Item { kind: item.kind, name, signature: dedent(&item.lines), doc: item.doc.trim().to_string(), members: Vec::new() });
}
