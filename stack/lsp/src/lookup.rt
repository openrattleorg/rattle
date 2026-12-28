// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! What a name in a file means, and which names can be written at a place.
//!
//! By names alone: `x.len` finds every field and method `len` of the crate,
//! as the type of `x` is not known here. A path to something that the
//! workspace does not declare finds nothing, rather than its namesakes.

use std::collections::HashSet;
use std::ops::Range;
use std::path::{Path, PathBuf};

use crate::lexer::{Kind, Token};
use crate::source::{Decl, Source, What, KEYWORDS};
use crate::workspace::Workspace;

/// The most names that one completion offers.
pub const MAX_OFFERED: usize = 500;

/// The most places that one name is found in.
pub const MAX_FOUND: usize = 20;

/// Something to show or to go to.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub path: PathBuf,
    pub at: Range<usize>,
    pub code: String,
    pub docs: String,
}

#[derive(Debug, PartialEq)]
pub struct Offer {
    pub name: String,
    /// `None` for a variable; a keyword is not offered as either.
    pub what: Option<What>,
    pub keyword: bool,
    pub code: String,
}

/// How a name is reached.
#[derive(Debug, PartialEq)]
pub enum Reach {
    /// `.name`; the type if the value is `self`.
    Dot(Option<String>),
    /// `Owner::name`. The owner is empty if it is no plain name.
    Path(String),
    /// `crate::name` and the like.
    Item,
    Plain,
}

/// How the name whose first token is `token`, or would be, is reached.
fn reach(source: &Source, token: usize) -> Reach {
    let is = |back: usize, marks: &str| token >= back && source.is(token - back, marks);
    let word = |back: usize| token.checked_sub(back).and_then(|at| source.word(at));
    let owner = |back: usize| source.owner_at(source.tokens[token - back].start).unwrap_or("").to_owned();
    if is(1, ".") && !is(2, "..") {
        let on_self = word(2) == Some("self") && !is(3, ".");
        return Reach::Dot(on_self.then(|| owner(2)).filter(|o| !o.is_empty()));
    }
    if is(2, "::") {
        if matches!(first_of_path(source, token), Some("std" | "core" | "alloc")) {
            return Reach::Path(String::new());
        }
        return match word(3) {
            Some("Self") => Reach::Path(owner(3)),
            Some("crate" | "self" | "super") => Reach::Item,
            // Of `::name`, a crate, nothing is known; nor of `Vec::<T>::name`.
            of => Reach::Path(of.unwrap_or("").to_owned()),
        };
    }
    Reach::Plain
}

/// The preceding name in a path, also across the braces of a use item.
fn prefix(source: &Source, token: usize) -> Option<usize> {
    if token >= 3 && source.is(token - 2, "::") && source.word(token - 3).is_some() {
        return Some(token - 3);
    }
    let open = source.opening(token).filter(|&o| starts_group(source, o))?;
    Some(open - 3)
}

/// `a` of `a::b::name`, unless the file declares that itself.
pub fn first_of_path(source: &Source, mut token: usize) -> Option<&str> {
    while let Some(before) = prefix(source, token) {
        token = before;
    }
    source.word(token).filter(|first| !source.decls.iter().any(|d| d.what == What::Mod && d.name == *first))
}

/// What a word of a file is.
#[derive(Debug, PartialEq)]
pub enum Named {
    /// A variable or type parameter, by its index in the file's bindings.
    Variable(usize),
    /// Which of the file's `decls` it declares.
    Declared(usize),
    /// The local name of a use item, by the token after `as`.
    Alias(usize),
    /// The second name of `alias::name`, with the same token as above.
    ThroughAlias(usize),
    Other(Key),
}

#[derive(Debug, PartialEq)]
pub struct Key {
    pub reach: Reach,
    pub is_macro: bool,
}

/// The word that touches a place. Of two tokens, as in `a.b`, the one that is one.
pub fn token_at(source: &Source, offset: usize) -> Option<(usize, &str)> {
    let touches = |t: &Token| t.start <= offset && offset <= t.end;
    let first = source.tokens.partition_point(|t| t.end < offset);
    let mut near = first..source.tokens.len().min(first + 2);
    near.find_map(|i| Some((i, source.word(i).filter(|_| touches(&source.tokens[i]))?)))
}

/// What a word is, or `None` for a name of AnTT or of a macro's rule.
pub fn named(source: &Source, token: usize) -> Option<Named> {
    let name = source.word(token)?;
    let at = source.tokens[token].start;
    if let Some(own) = source.decls.iter().position(|d| d.at.start == at) {
        return Some(Named::Declared(own));
    }
    let before = token.checked_sub(1);
    let is_fragment = token >= 3 && source.is(token - 1, ":") && source.is(token - 3, "$");
    if is_fragment || before.is_some_and(|b| source.is(b, "$")) {
        return None;
    }
    if before.is_some_and(|b| source.word(b) == Some("as")) && source.in_import(at) {
        return source.alias(token).map(Named::Alias);
    }
    let in_clause = source.in_clause(at);
    if in_clause && is_part(source, token) {
        return None;
    }

    // The first name of `Point { x: across }` is a field's, unless it is a parameter.
    let is_label = token > 0
        && source.is(token + 1, ":")
        && !source.is(token + 1, "::")
        && (source.is(token - 1, "{") || source.is(token - 1, ","))
        && !source.binds.iter().any(|b| b.at.start == at);
    let reach = if is_label { Reach::Dot(None) } else { in_group(source, token).unwrap_or_else(|| reach(source, token)) };
    let is_macro = source.is(token + 1, "!") && !source.is(token + 1, "!=");
    let is_path = source.is(token + 1, "::");
    if (reach == Reach::Plain || in_clause || is_label) && !is_macro {
        let alias = if reach == Reach::Plain && !in_clause && !source.in_import(at) && !source.in_attribute(at) {
            source.alias(token)
        } else {
            None
        };
        let live = source.binds.iter().enumerate();
        let live = live.filter(|(_, b)| b.name == name && (b.at.start == at || b.live.contains(&at)));
        let live = live.filter(|(_, b)| if b.is_type {
            !in_clause && !source.in_import(at) && !source.in_attribute(at) && (!is_label || in_where(source, token))
        } else {
            !is_path && !is_label && (b.at.start == at || alias.is_none() || source.is_value(token) || is_shorthand(source, token))
        });
        // The variable itself, if this is where it starts, or else the last one before.
        if let Some((bind, _)) = live.max_by_key(|(_, b)| (b.at.start == at, b.at.start)) {
            return Some(Named::Variable(bind));
        }
        if let Some(local) = alias {
            return Some(Named::Alias(local));
        }
    }
    // Ask only about the first word of a path. A type parameter can hide an import.
    if !in_clause && !is_macro && token >= 3 && source.is(token - 2, "::")
        && !(token >= 5 && source.is(token - 5, "::"))
        && let Some(Named::Alias(local)) = named(source, token - 3)
    {
        return Some(Named::ThroughAlias(local));
    }
    (!in_clause).then_some(Named::Other(Key { reach, is_macro }))
}

/// Whether it is the `x` of `Point { x, y }`.
pub fn is_shorthand(source: &Source, token: usize) -> bool {
    let starts = token > 0 && (source.is(token - 1, "{") || source.is(token - 1, ",") || matches!(source.word(token - 1), Some("ref" | "mut")));
    if !starts || !(source.is(token + 1, ",") || source.is(token + 1, "}")) {
        return false;
    }
    source.in_fields(token)
}

/// A later predicate in a where clause looks like a field label: `, T: Bound`.
fn in_where(source: &Source, token: usize) -> bool {
    (0..token).rev().take_while(|&i| !source.is(i, "{") && !source.is(i, ";") && !source.is(i, "}"))
        .any(|i| source.word(i) == Some("where"))
}

/// Whether a word of AnTT is only a part of a name, such as `x-new` or `specs.x`.
fn is_part(source: &Source, token: usize) -> bool {
    let ends = |c: char| c.is_whitespace() || "(){}[],;".contains(c);
    let about = source.tokens[token];
    let before = source.text[..about.start].chars().next_back();
    let after = source.text[about.end..].chars().next();
    before.is_some_and(|c| !ends(c)) || after.is_some_and(|c| c != '.' && !ends(c))
}

/// How `b` of `use a::{b, c}` is reached: by the path before the braces.
fn in_group(source: &Source, token: usize) -> Option<Reach> {
    if !source.in_import(source.tokens[token].start) || (token >= 2 && source.is(token - 2, "::")) {
        return None;
    }
    let open = source.opening(token).filter(|&o| starts_group(source, o))?;
    Some(reach(source, open))
}

/// Whether these are the braces of `use a::{b, c}`.
fn starts_group(source: &Source, open: usize) -> bool {
    open >= 3 && source.is(open, "{") && source.is(open - 2, "::") && source.in_import(source.tokens[open].start)
}

/// The name before `as`. In `use a::{self as b}` it is the name of the group.
fn original(source: &Source, local: usize) -> usize {
    let word = local - 2;
    if source.word(word) == Some("self")
        && let Some(open) = source.opening(word).filter(|&o| starts_group(source, o))
    {
        return open - 3;
    }
    word
}

/// A declaration that a name could mean, wherever that name is.
pub struct Declared {
    pub found: Found,
    file: PathBuf,
    decl: (Option<String>, What, bool),
}

/// Every declaration of a name in some files.
pub fn declared(workspace: &mut Workspace, files: Vec<PathBuf>, name: &str) -> Vec<Declared> {
    declared_in(workspace, files, name, |_, _, _| true)
}

fn declared_in(
    workspace: &mut Workspace, files: Vec<PathBuf>, name: &str, accepts: impl Fn(&Source, &Path, usize) -> bool,
) -> Vec<Declared> {
    let mut all = Vec::new();
    for file in files {
        let Some(source) = workspace.source(&file) else {
            continue;
        };
        for decl in source.decls.iter().filter(|d| d.name == name) {
            if !accepts(&source, &file, decl.at.start) {
                continue;
            }
            let found = shown(workspace, &file, &source, decl);
            all.push(Declared { found, file: file.clone(), decl: (decl.owner.clone(), decl.what, decl.member) });
        }
    }
    all
}

/// Those of them that a name in the file `path` can mean.
pub fn choose(declared: &[Declared], path: &Path, key: &Key) -> Vec<Found> {
    let is_meant = |d: &&Declared| {
        let (owner, what, member) = &d.decl;
        (*what == What::Macro) == key.is_macro && is_reached((owner.as_deref(), *what, *member), &d.file, &key.reach)
    };
    let all: Vec<&Declared> = declared.iter().filter(is_meant).collect();
    // A plain name in the same file hides the ones in others.
    let hides = key.reach == Reach::Plain && all.iter().any(|d| d.file == path);
    let chosen = all.into_iter().filter(|d| !hides || d.file == path);
    chosen.map(|d| d.found.clone()).collect()
}

/// What to show for a declaration: of a `mod NAME;`, the file.
pub fn shown(workspace: &Workspace, path: &Path, source: &Source, decl: &Decl) -> Found {
    workspace.module_file(path, decl).unwrap_or_else(|| found(path, source, decl))
}

/// The declarations of the name at a place, the likeliest kind only.
pub fn definitions(workspace: &mut Workspace, path: &Path, offset: usize) -> Vec<Found> {
    let Some(source) = workspace.source(path) else {
        return Vec::new();
    };
    let Some((token, name)) = token_at(&source, offset) else {
        return Vec::new();
    };
    let (name, key) = match named(&source, token) {
        None => return Vec::new(),
        Some(Named::Declared(own)) => return vec![shown(workspace, path, &source, &source.decls[own])],
        Some(Named::Variable(bind)) => {
            let bind = &source.binds[bind];
            let line = source.lines.line(&source.text, source.lines.place(&source.text, bind.at.start).0);
            let code = line.trim().to_owned();
            return vec![Found { path: path.to_owned(), at: bind.at.clone(), code, docs: String::new() }];
        }
        Some(Named::Alias(local)) => return imported(workspace, path, &source, original(&source, local)),
        Some(Named::ThroughAlias(local)) => {
            return through_import(workspace, path, &source, original(&source, local), name);
        }
        Some(Named::Other(key)) => (name, key),
    };
    let name = own_name(&source, token, name);
    for is_near in [true, false] {
        let files = if is_near { workspace.crate_of(path) } else { workspace.files() };
        let mut found = choose(&declared(workspace, files, name), path, &key);
        if !found.is_empty() {
            found.truncate(MAX_FOUND);
            return found;
        }
    }
    Vec::new()
}

/// The modules from the inside out. Both `a.rt` and `a/mod.rt` name `a`.
fn modules_of<'a>(source: &'a Source, file: &'a Path, root: &Path, at: usize) -> Vec<&'a str> {
    let inside = source.decls.iter().rev().filter(|d| d.what == What::Mod && d.whole.contains(&at) && d.at.start != at);
    let mut names: Vec<_> = inside.map(|d| d.name.as_str()).collect();
    if let Some(stem) = file.file_stem().and_then(|s| s.to_str())
        && !matches!(stem, "lib" | "main" | "mod")
    {
        names.push(stem);
    }
    if let Some(folder) = file.parent().and_then(|p| p.strip_prefix(root).ok()) {
        names.extend(folder.iter().rev().filter_map(|s| s.to_str()));
    }
    names
}

/// Resolve the path before `as`, also used to identify the type of an impl.
fn imported(workspace: &mut Workspace, path: &Path, source: &Source, at: usize) -> Vec<Found> {
    resolve(workspace, path, source, at, None)
}

fn resolve(workspace: &mut Workspace, path: &Path, source: &Source, at: usize, target: Option<&Path>) -> Vec<Found> {
    let reach = in_group(source, at).unwrap_or_else(|| reach(source, at));
    let key = Key { reach, is_macro: false };
    let root = workspace.crate_folder(path);
    let mut modules = Vec::new();
    let mut part = at;
    let mut anchored = false;
    while let Some(before) = prefix(source, part) {
        part = before;
        match source.word(part) {
            Some("crate" | "self" | "super") => {
                anchored = true;
                break;
            }
            Some(word) => modules.push(word),
            None => break,
        }
    }
    if anchored && source.word(part) != Some("crate") {
        let here = modules_of(source, path, &root, source.tokens[at].start);
        let mut up = 0;
        while source.word(part) == Some("super") {
            up += 1;
            let Some(before) = prefix(source, part) else { break };
            part = before;
        }
        let Some(parent) = here.get(up..) else { return Vec::new() };
        modules.extend_from_slice(parent);
    }
    // A block item can hide one of the crate's items.
    let local = if !anchored { source.local_item(part, at) } else { None };
    // An inline module owns its contents even if a file of that name remains on disk.
    let inline = modules.len() == 1 && source.decls.iter().any(|d| {
        d.what == What::Mod && d.owner.is_none() && !d.elsewhere && d.name == modules[0] && !source.in_function(d.at.start, None)
    });
    for near in [true, false] {
        let files = if inline || local.is_some() {
            vec![path.to_owned()]
        } else if let Some(target) = target {
            // For an impl we already know the file of the type we are
            // testing. Only a plain name in the impl's file can hide it.
            if key.reach == Reach::Plain && path != target {
                vec![path.to_owned(), target.to_owned()]
            } else {
                vec![target.to_owned()]
            }
        } else if near {
            workspace.crate_of(path)
        } else {
            workspace.files()
        };
        let items = declared_in(workspace, files, source.word(at).unwrap_or(""), |source, file, start| {
            if let Some(item) = local {
                if part == at {
                    return item.at.start == start;
                }
                if !item.whole.contains(&start) {
                    return false;
                }
            }
            if source.in_function(start, local) {
                return false;
            }
            if anchored {
                return modules_of(source, file, &root, start) == modules;
            }
            modules.len() <= 1 || modules_of(source, file, &root, start).starts_with(&modules)
        });
        let mut targets = choose(&items, path, &key);
        if anchored || inline || local.is_some() || target.is_some() || !targets.is_empty() {
            targets.truncate(MAX_FOUND);
            return targets;
        }
    }
    Vec::new()
}

/// A module or a named-field struct has no value constructor that a parameter
/// pattern could name. A constant, a unit struct or an unknown import is not safe.
pub fn imports_only_type(workspace: &mut Workspace, path: &Path, source: &Source, local: usize) -> bool {
    let targets = imported(workspace, path, source, original(source, local));
    let [one] = targets.as_slice() else { return false };
    // A module in a file of its own points at the start of that file.
    if one.at.is_empty() {
        return true;
    }
    let Some(file) = workspace.source(&one.path) else { return false };
    let Some(item) = file.decls.iter().find(|d| d.at == one.at) else { return false };
    item.what == What::Mod || (item.what == What::Struct && file.text[item.whole.clone()].ends_with('}'))
}

/// Modules keep their members in one place. An impl can be elsewhere in
/// the crate and can itself spell the type with an import alias.
fn through_import(workspace: &mut Workspace, path: &Path, source: &Source, at: usize, name: &str) -> Vec<Found> {
    let targets = imported(workspace, path, source, at);
    let mut found = Vec::new();
    for target in &targets {
        let Some(file) = workspace.source(&target.path) else { continue };
        let item = file.decls.iter().find(|d| d.at == target.at);
        if target.at.is_empty() || item.is_some_and(|d| d.what == What::Mod) {
            for d in file.decls.iter().filter(|d| d.name == name && !d.member && d.what != What::Macro) {
                if d.owner.as_deref() == item.map(|m| m.name.as_str()) && item.is_none_or(|m| m.whole.contains(&d.at.start)) {
                    found.push(shown(workspace, &target.path, &file, d));
                }
            }
        } else if let Some(ty) = item.filter(|d| matches!(d.what, What::Struct | What::Enum | What::Union | What::Trait | What::Type)) {
            let files = workspace.crate_of(&target.path);
            for d in declared(workspace, files, name) {
                if member_of(workspace, &d, target, ty) && !found.contains(&d.found) {
                    found.push(d.found);
                }
            }
        }
    }
    found.truncate(MAX_FOUND);
    found
}

/// Variants and trait items are in the declaration itself. For an impl,
/// look up its type where the impl is written, not at the call.
fn member_of(workspace: &mut Workspace, d: &Declared, target: &Found, ty: &Decl) -> bool {
    let (owner, what, member) = &d.decl;
    if !member || matches!(what, What::Field | What::Macro) {
        return false;
    }
    let Some(source) = workspace.source(&d.file) else { return false };
    let around = source.impls.iter().filter(|i| i.whole.contains(&d.found.at.start));
    let Some(block) = around.min_by_key(|i| i.whole.len()) else {
        return d.file == target.path && ty.whole.contains(&d.found.at.start);
    };
    let Some(at) = block.ty else { return false };
    let qualified = at >= 2 && source.is(at - 2, "::");
    if !qualified && let Some(local) = source.alias(at) {
        return resolve(workspace, &d.file, &source, original(&source, local), Some(&target.path)).contains(target);
    }
    if owner.as_ref() != Some(&ty.name) {
        return false;
    }
    if !qualified && d.file == target.path {
        return source.owner_at(block.head.start) == ty.owner.as_deref();
    }
    resolve(workspace, &d.file, &source, at, Some(&target.path)).contains(target)
}

/// The name itself, or the type's for `Self`.
pub fn own_name<'a>(source: &'a Source, token: usize, name: &'a str) -> &'a str {
    if name == "Self" { source.owner_at(source.tokens[token].start).unwrap_or(name) } else { name }
}

/// `decl` is its owner, its kind and whether it is a member.
fn is_reached((owner, what, member): (Option<&str>, What, bool), file: &Path, reach: &Reach) -> bool {
    match reach {
        Reach::Dot(of) => {
            member && matches!(what, What::Fn | What::Field) && (of.is_none() || of.as_deref() == owner)
        }
        Reach::Path(of) => match owner {
            Some(owner) => owner == of && !of.is_empty() && what != What::Field,
            None => what != What::Macro && !of.is_empty() && module_name(file) == Some(of.as_str()),
        },
        // A variant can be in scope through a `use`.
        Reach::Item | Reach::Plain => !member || what == What::Variant,
    }
}

/// The module that a file is: `a` for `a.rt` and `a/mod.rt`.
fn module_name(file: &Path) -> Option<&str> {
    match file.file_stem()?.to_str()? {
        "mod" => file.parent()?.file_name()?.to_str(),
        name => Some(name),
    }
}

fn found(path: &Path, source: &Source, decl: &Decl) -> Found {
    Found { path: path.to_owned(), at: decl.at.clone(), code: code(source, decl), docs: decl.docs.clone() }
}

/// A declaration's text, moved left as far as its first line is.
fn code(source: &Source, decl: &Decl) -> String {
    let text = source.text[decl.shown.clone()].trim_end().trim_end_matches(',');
    let line = source.lines.line(&source.text, source.lines.place(&source.text, decl.shown.start).0);
    let indent = line.len() - line.trim_start().len();
    let mut out = String::new();
    for (i, line) in text.lines().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let blank = line.len() - line.trim_start().len();
        out.push_str(if i == 0 { line } else { &line[blank.min(indent)..] });
    }
    out
}

/// The names that can be written at a place, and whether there were too many.
pub fn completions(workspace: &mut Workspace, path: &Path, offset: usize) -> (Vec<Offer>, bool) {
    let Some(source) = workspace.source(path) else {
        return (Vec::new(), false);
    };
    // The token that is being typed, or that would be.
    let token = source.tokens.partition_point(|t| t.end < offset);
    let token = match source.tokens.get(token) {
        Some(t) if t.end == offset && matches!(t.kind, Kind::Mark(_)) => token + 1,
        _ => token,
    };
    let in_literal = source.tokens.get(token).is_some_and(|t| t.start < offset && source.word(token).is_none());
    if in_literal || source.comments.iter().any(|c| c.start < offset && offset <= c.end) {
        return (Vec::new(), false);
    }
    let reach = reach(&source, token);
    let mut offers = Offers::default();
    if reach == Reach::Plain {
        let mut live: Vec<_> = source.binds.iter().filter(|b| b.live.start <= offset && offset <= b.live.end).collect();
        live.sort_by_key(|b| std::cmp::Reverse(b.at.start));
        for bind in live {
            offers.add(&bind.name, bind.is_type.then_some(What::Type), false, String::new);
        }
    }
    let inside = source.owner_at(offset).map(str::to_owned);
    for file in workspace.crate_of(path) {
        let Some(source) = workspace.source(&file) else {
            continue;
        };
        for decl in &source.decls {
            let is_offered = match &reach {
                Reach::Plain => {
                    decl.what == What::Macro
                        || (!decl.member && (decl.owner.is_none() || (file == path && decl.owner == inside)))
                }
                _ => {
                    let about = (decl.owner.as_deref(), decl.what, decl.member);
                    decl.what != What::Macro && is_reached(about, &file, &reach)
                }
            };
            if is_offered {
                offers.add(&decl.name, Some(decl.what), false, || code(&source, decl));
            }
        }
    }
    if reach == Reach::Plain {
        for word in KEYWORDS {
            offers.add(word, None, true, String::new);
        }
    }
    (offers.list, offers.cut)
}

#[derive(Default)]
struct Offers {
    list: Vec<Offer>,
    names: HashSet<String>,
    cut: bool,
}

impl Offers {
    /// Each name once: the first is the closest.
    fn add(&mut self, name: &str, what: Option<What>, keyword: bool, code: impl FnOnce() -> String) {
        if self.names.contains(name) {
            return;
        }
        if self.list.len() == MAX_OFFERED {
            self.cut = true;
            return;
        }
        self.names.insert(name.to_owned());
        self.list.push(Offer { name: name.to_owned(), what, keyword, code: code() });
    }
}
