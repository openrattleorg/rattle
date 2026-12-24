// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! A crate's modules, and what a path in one of them names.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::parse::{self, Export, Item, Kind, Use};

/// The most modules one crate may have.
const MAX_MODULES: usize = 2000;

/// The most `use`s that one name goes through.
const MAX_STEPS: usize = 32;

/// The most names that one search looks at.
const MAX_LOOKS: usize = 10_000;

pub struct Module {
    /// Its place in the crate, without the crate's own name.
    pub path: Vec<String>,
    parent: usize,
    types: BTreeMap<String, Entry>,
    values: BTreeMap<String, Entry>,
    uses: Vec<Use>,
}

#[derive(Clone, Copy)]
enum Entry {
    Item(usize),
    Module(usize),
}

pub struct Crate {
    pub modules: Vec<Module>,
    /// Each item and the module that it is in.
    pub items: Vec<(Item, usize)>,
    pub exports: Vec<(Export, usize)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    Item(usize),
    Module(usize),
    /// A path that starts with another crate, or one word that every crate knows.
    Outside(Vec<String>),
    Nothing,
}

/// A module that is still to be read.
struct Waiting {
    path: Vec<String>,
    parent: usize,
    text: parse::Module,
    /// The file, and the folder of the modules that it names.
    file: PathBuf,
    folder: PathBuf,
    condition: Option<String>,
}

/// The file of `mod name;`: one of the places that Rattle looks in.
fn module_file(folder: &Path, name: &str, read: &dyn Fn(&Path) -> Result<Option<String>, String>) -> Result<Option<(PathBuf, String)>, String> {
    let mut found: Option<(PathBuf, String)> = None;
    for ending in [".rt", ".rs", "/mod.rt", "/mod.rs"] {
        let file = folder.join(format!("{name}{ending}"));
        if let Some(text) = read(&file)? {
            if let Some((other, _)) = &found {
                return Err(format!("module {name}: both {} and {} are there", other.display(), file.display()));
            }
            found = Some((file, text));
        }
    }
    Ok(found)
}

/// Reads the crate whose root is `root`. `read` gives a file's text, or `None` if there is none.
pub fn read_crate(root: &Path, read: &dyn Fn(&Path) -> Result<Option<String>, String>) -> Result<Crate, String> {
    let mut all = Crate { modules: Vec::new(), items: Vec::new(), exports: Vec::new() };
    let parsed = |file: &Path, text: &str| parse::read(text).map_err(|error| format!("{}: {error}", file.display()));
    let text = read(root)?.ok_or_else(|| format!("{}: no such file", root.display()))?;
    let folder = root.parent().unwrap_or(Path::new("")).to_path_buf();
    let mut waiting = vec![Waiting { path: Vec::new(), parent: 0, text: parsed(root, &text)?, file: root.to_path_buf(), folder, condition: None }];
    while let Some(next) = waiting.pop() {
        if all.modules.len() >= MAX_MODULES {
            return Err(format!("more than {MAX_MODULES} modules"));
        }
        let here = all.modules.len();
        let mut module = Module { path: next.path.clone(), parent: next.parent, types: BTreeMap::new(), values: BTreeMap::new(), uses: next.text.uses };
        for mut item in next.text.items {
            item.condition = item.condition.or(next.condition.clone());
            let entry = Entry::Item(all.items.len());
            let names = if matches!(item.kind, Kind::Const(..)) { &mut module.values } else { &mut module.types };
            names.insert(item.name.clone(), entry);
            all.items.push((item, here));
        }
        for mut export in next.text.exports {
            if let Some(condition) = &next.condition {
                export.refused.get_or_insert(format!("it is only exported under `{condition}`"));
            }
            all.exports.push((export, here));
        }
        if here > 0 && let Some(name) = next.path.last() {
            all.modules[next.parent].types.insert(name.clone(), Entry::Module(here));
        }
        all.modules.push(module);

        for child in next.text.children.into_iter().rev() {
            let mut path = next.path.clone();
            path.push(child.name.clone());
            let condition = child.condition.or(next.condition.clone());
            let (text, file, folder) = match (child.inside, child.path) {
                (Some(inside), None) => (inside, next.file.clone(), next.folder.join(&child.name)),
                (Some(_), Some(_)) => return Err(format!("{}: `#[path]` on `mod {} {{ .. }}` isn't read", next.file.display(), child.name)),
                (None, Some(place)) => {
                    let place_path = Path::new(&place);
                    if place_path.is_absolute() || place_path.components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::Prefix(_))) {
                        return Err(format!("{}: `#[path = \"{}\"]` leaves the crate", next.file.display(), place));
                    }
                    let file = next.file.parent().unwrap_or(Path::new("")).join(place_path);
                    let root_dir = root.parent().unwrap_or(Path::new(""));
                    if let (Ok(canon_root), Ok(canon_file)) = (root_dir.canonicalize(), file.canonicalize()) {
                        if !canon_file.starts_with(&canon_root) {
                            return Err(format!("{}: `#[path = \"{}\"]` leaves the crate", next.file.display(), place));
                        }
                    }
                    match read(&file)? {
                        Some(text) => (parsed(&file, &text)?, file.clone(), file.parent().unwrap_or(Path::new("")).to_path_buf()),
                        None if condition.is_some() => continue,
                        None => return Err(format!("module {}: no {}", child.name, file.display())),
                    }
                }
                (None, None) => match module_file(&next.folder, &child.name, read)? {
                    Some((file, text)) => (parsed(&file, &text)?, file, next.folder.join(&child.name)),
                    None if condition.is_some() => continue,
                    None => return Err(format!("module {}: it has no file in {}", child.name, next.folder.display())),
                },
            };
            waiting.push(Waiting { path, parent: here, text, file, folder, condition });
        }
    }
    Ok(all)
}

/// The names that are being looked for, so that a `use` that leads back to itself ends.
struct Search {
    open: Vec<(usize, String, bool)>,
    /// How many more names it may look at.
    left: usize,
}

impl Crate {
    /// What `path` names in `module`: a constant if `value` is set, and else a type or a module.
    pub fn find(&self, module: usize, path: &[String], value: bool) -> Found {
        self.find_from(module, path, value, &mut Search { open: Vec::new(), left: MAX_LOOKS })
    }

    fn find_from(&self, module: usize, path: &[String], value: bool, search: &mut Search) -> Found {
        let Some(first) = path.first() else { return Found::Nothing };
        let mut found = match first.as_str() {
            "crate" => Found::Module(0),
            "self" => Found::Module(module),
            "super" => Found::Module(self.modules[module].parent),
            "" => return Found::Outside(path[1..].to_vec()),
            name => match self.look(module, name, value && path.len() == 1, search) {
                Found::Nothing => Found::Outside(vec![name.to_string()]),
                found => found,
            },
        };
        for (index, name) in path.iter().enumerate().skip(1) {
            found = match found {
                Found::Module(at) if name == "super" => Found::Module(self.modules[at].parent),
                Found::Module(at) => self.look(at, name, value && index + 1 == path.len(), search),
                Found::Outside(mut outside) => {
                    outside.push(name.clone());
                    Found::Outside(outside)
                }
                Found::Item(_) | Found::Nothing => return Found::Nothing,
            };
        }
        found
    }

    /// The name in the module itself, then in its `use`s, and last in its globs.
    fn look(&self, module: usize, name: &str, value: bool, search: &mut Search) -> Found {
        let here = &self.modules[module];
        let names = if value { &here.values } else { &here.types };
        match names.get(name) {
            Some(Entry::Item(item)) => return Found::Item(*item),
            Some(Entry::Module(child)) => return Found::Module(*child),
            None => {}
        }
        // The name in `use log::log;` is a crate's, since it can't be the one that the `use` makes.
        let key = (module, name.to_string(), value);
        if search.left == 0 || search.open.len() >= MAX_STEPS || search.open.contains(&key) {
            return Found::Nothing;
        }
        search.left -= 1;
        search.open.push(key);
        let found = self.look_in_uses(module, name, value, search);
        search.open.pop();
        found
    }

    fn look_in_uses(&self, module: usize, name: &str, value: bool, search: &mut Search) -> Found {
        let uses = &self.modules[module].uses;
        for one in uses {
            if one.name.as_deref() == Some(name) {
                if one.conditional {
                    return Found::Nothing;
                }
                let found = self.find_from(module, &one.path, value, search);
                if found != Found::Nothing {
                    return found;
                }
            }
        }
        let mut outside = Found::Nothing;
        for one in uses {
            if one.name.is_some() || one.conditional {
                continue;
            }
            match self.find_from(module, &one.path, false, search) {
                Found::Module(from) if from != module => {
                    let found = self.look(from, name, value, search);
                    if found != Found::Nothing {
                        return found;
                    }
                }
                // What another crate's glob brings can't be read, except for the types of C.
                Found::Outside(mut path) if name.starts_with("c_") => {
                    path.push(name.to_string());
                    outside = Found::Outside(path);
                }
                _ => {}
            }
        }
        outside
    }
}
