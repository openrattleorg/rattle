// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! The files of the workspace: the editor's text of each open one, and the
//! disk's of any other.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

use json::Value;

use crate::lookup::Found;
use crate::source::{Decl, Source};

/// The most source files that are looked for, and the longest that is read.
const MAX_FILES: usize = 20_000;
const MAX_FILE: u64 = 8 << 20;

/// The files that a crate starts from.
const ROOTS: [&str; 4] = ["lib.rt", "lib.rs", "main.rt", "main.rs"];

/// An open file.
pub struct Open {
    /// As the editor wrote it, which can differ from ours.
    pub uri: String,
    /// The editor's number for this text, or null if it gave none.
    pub version: Value,
    pub source: Rc<Source>,
}

/// A file or folder that could not be looked at, and why.
pub type Missed = (PathBuf, String);

/// What is below a folder.
#[derive(Default)]
struct Below {
    files: Vec<PathBuf>,
    /// Links to such files, and to folders.
    links: Vec<PathBuf>,
    missed: Option<Missed>,
}

/// When a file was last changed, and its length then.
type Stamp = (Option<SystemTime>, u64);

#[derive(Default)]
pub struct Workspace {
    pub root: PathBuf,
    pub open: HashMap<PathBuf, Open>,
    read: HashMap<PathBuf, (Stamp, Rc<Source>)>,
}

impl Workspace {
    pub fn source(&mut self, path: &Path) -> Option<Rc<Source>> {
        if let Some(open) = self.open.get(path) {
            return Some(Rc::clone(&open.source));
        }
        let about = fs::metadata(path).ok().filter(|m| m.is_file() && m.len() <= MAX_FILE)?;
        let stamp = (about.modified().ok(), about.len());
        if let Some((read, source)) = self.read.get(path)
            && *read == stamp
        {
            return Some(Rc::clone(source));
        }
        let source = Rc::new(Source::new(fs::read_to_string(path).ok()?));
        self.read.insert(path.to_owned(), (stamp, Rc::clone(&source)));
        Some(source)
    }

    /// Whether a file is below the workspace's folder, wherever links lead.
    pub fn holds(&self, path: &Path) -> bool {
        real(path).zip(real(&self.root)).is_some_and(|(path, root)| path.starts_with(root))
    }

    /// A file that keeps these from being changed. Either it is one of them, and
    /// its path does not lead straight to a file below the workspace's folder. Or
    /// it is open by such a path, so its unsaved text was not looked at, and it is
    /// one of them by its other path or has the name.
    pub fn stray<'a>(&self, changed: impl Iterator<Item = &'a Path>, name: &str) -> Option<PathBuf> {
        let Some(root) = real(&self.root) else {
            return Some(self.root.clone());
        };
        let is_straight = |path: &Path, real: &Path| path.strip_prefix(&self.root).is_ok_and(|inside| root.join(inside) == real);
        let mut all = HashSet::new();
        for path in changed {
            match real(path).filter(|real| is_straight(path, real)) {
                Some(real) => all.insert(real),
                None => return Some(path.to_owned()),
            };
        }
        let mut open = self.open.iter().filter(|(path, open)| {
            real(path).is_some_and(|real| {
                let matters = all.contains(&real) || (real.starts_with(&root) && open.source.text.contains(name));
                matters && !is_straight(path, &real)
            })
        });
        open.next().map(|(path, _)| path.clone())
    }

    /// Every source file of the workspace.
    pub fn files(&self) -> Vec<PathBuf> {
        self.under(&self.root, is_source)
    }

    /// The source files of the crate that a file is in: those below the closest
    /// folder with a `lib` or `main`, or else beside the file. Of a file outside
    /// the workspace, only itself.
    pub fn crate_of(&self, path: &Path) -> Vec<PathBuf> {
        self.under(&self.crate_folder(path), is_source)
    }

    /// The closed sources a check can read from disk. Changes to open ones
    /// already reach the server through the editor.
    pub fn snapshot(&self, folder: &Path) -> Option<Snapshot> {
        let below = self.below(folder, is_source);
        if below.missed.is_some() || !below.links.is_empty() {
            return None;
        }
        let mut files = Vec::new();
        for path in below.files {
            if !self.open.contains_key(&path) {
                let about = path.symlink_metadata().ok()?;
                if !about.is_file() {
                    return None;
                }
                // A replacement or a write can preserve both size and mtime.
                #[cfg(unix)]
                let change = {
                    use std::os::unix::fs::MetadataExt;
                    Some((about.ino(), about.ctime(), about.ctime_nsec()))
                };
                #[cfg(not(unix))]
                let change = None;
                files.push((path, (about.modified().ok(), about.len()), change));
            }
        }
        Some(files)
    }

    /// Drop any cached texts that may also have gone stale.
    pub fn unchanged(&mut self, folder: &Path, checked: &Snapshot) -> bool {
        if self.snapshot(folder).as_ref() == Some(checked) {
            return true;
        }
        self.read.retain(|path, _| !path.starts_with(folder));
        false
    }

    pub fn crate_folder(&self, path: &Path) -> PathBuf {
        if !path.starts_with(&self.root) {
            return path.to_owned();
        }
        let mut above = path.ancestors().skip(1).take_while(|dir| dir.starts_with(&self.root));
        let root = above.find(|dir| ROOTS.iter().any(|name| self.has(&dir.join(name))));
        root.or(path.parent()).unwrap_or(path).to_owned()
    }

    /// Whether a file's text has this in it, without reading what it declares.
    pub fn has_text(&self, path: &Path, text: &str) -> bool {
        if let Some(open) = self.open.get(path) {
            return open.source.text.contains(text);
        }
        let is_read = fs::metadata(path).is_ok_and(|m| m.len() <= MAX_FILE);
        is_read && fs::read_to_string(path).is_ok_and(|all| all.contains(text))
    }

    /// The folder with the AnTT files of the crate that a file is in, its `specs`
    /// and `proofs` too.
    pub fn proof_folder(&self, path: &Path) -> PathBuf {
        let mut folder = self.crate_folder(path);
        if folder.file_name().is_some_and(|name| name == "src") && folder != self.root {
            folder.pop();
        }
        folder
    }

    /// The files of a kind below a folder whose text `has` something. It fails if
    /// one can't be looked at, or has it but is behind a link: that one may be
    /// part of another crate too, or lie outside.
    pub fn all_with(&self, folder: &Path, is_wanted: fn(&Path) -> bool, has: &dyn Fn(&str) -> bool) -> Result<Vec<PathBuf>, Missed> {
        let below = self.below(folder, is_wanted);
        let (mut missed, mut links, mut seen) = (below.missed, below.links, HashSet::new());
        while let (None, Some(link)) = (&missed, links.pop()) {
            if !seen.insert(link.canonicalize().ok()) {
                continue;
            }
            let linked = if link.is_dir() { self.below(&link, is_wanted) } else { Below { files: vec![link], ..Below::default() } };
            for file in linked.files {
                if self.text_has(&file, has)? {
                    return Err((file, "it is behind a link".to_owned()));
                }
            }
            links.extend(linked.links);
            missed = linked.missed;
        }
        if let Some(missed) = missed {
            return Err(missed);
        }
        let mut with = Vec::new();
        for file in below.files {
            if self.text_has(&file, has)? {
                with.push(file);
            }
        }
        Ok(with)
    }

    fn text_has(&self, path: &Path, has: &dyn Fn(&str) -> bool) -> Result<bool, Missed> {
        if let Some(open) = self.open.get(path) {
            return Ok(has(&open.source.text));
        }
        let failed = |e: io::Error| (path.to_owned(), e.to_string());
        if fs::metadata(path).map_err(failed)?.len() > MAX_FILE {
            return Err((path.to_owned(), "it is too long".to_owned()));
        }
        match String::from_utf8(fs::read(path).map_err(failed)?) {
            Ok(text) => Ok(has(&text)),
            Err(e) if has(&String::from_utf8_lossy(e.as_bytes())) => Err((path.to_owned(), "it is not UTF-8".to_owned())),
            Err(_) => Ok(false),
        }
    }

    fn has(&self, path: &Path) -> bool {
        self.open.contains_key(path) || path.is_file()
    }

    /// The files of a kind below a folder, in order. Hidden folders, build output
    /// and links are left out.
    fn under(&self, folder: &Path, is_wanted: fn(&Path) -> bool) -> Vec<PathBuf> {
        self.below(folder, is_wanted).files
    }

    /// The same, with what was left out.
    fn below(&self, folder: &Path, is_wanted: fn(&Path) -> bool) -> Below {
        let mut below = Below::default();
        below.files.extend(self.open.keys().filter(|p| p.starts_with(folder) && is_wanted(p)).cloned());
        let mut folders = vec![folder.to_owned()];
        'all: while let Some(folder) = folders.pop() {
            let entries = match fs::read_dir(&folder) {
                Ok(entries) => entries,
                // Only the editor may have it yet.
                Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => continue,
                Err(e) => {
                    below.missed = Some((folder, e.to_string()));
                    continue;
                }
            };
            for entry in entries {
                if below.files.len() >= MAX_FILES {
                    below.missed = Some((folder, format!("there are more than {MAX_FILES} files")));
                    break 'all;
                }
                let (entry, kind) = match entry.and_then(|entry| entry.file_type().map(|kind| (entry, kind))) {
                    Ok(both) => both,
                    Err(e) => {
                        below.missed = Some((folder.clone(), e.to_string()));
                        continue;
                    }
                };
                let (name, path) = (entry.file_name(), entry.path());
                let is_skipped = name.to_string_lossy().starts_with('.') || name == "target" || name == "node_modules";
                if kind.is_dir() && !is_skipped {
                    folders.push(path);
                } else if kind.is_file() && is_wanted(&path) {
                    below.files.push(path);
                } else if kind.is_symlink() && ((is_wanted(&path) && path.is_file()) || (!is_skipped && path.is_dir())) {
                    below.links.push(path);
                }
            }
        }
        below.files.sort();
        below.files.dedup();
        below
    }

    /// The file of a `mod NAME;` in the file `path`.
    pub fn module_file(&self, path: &Path, decl: &Decl) -> Option<Found> {
        if !decl.elsewhere {
            return None;
        }
        let (folder, stem) = (path.parent()?, path.file_stem()?.to_str()?);
        let inside = if matches!(stem, "lib" | "main" | "mod") { folder.to_owned() } else { folder.join(stem) };
        let name = &decl.name;
        let names = [format!("{name}.rt"), format!("{name}.rs"), format!("{name}/mod.rt"), format!("{name}/mod.rs")];
        let file = names.iter().map(|n| inside.join(n)).find(|p| self.has(p))?;
        Some(Found { path: file, at: 0..0, code: format!("mod {name}"), docs: decl.docs.clone() })
    }
}

/// Closed source paths in order, with their stamps and Unix inode and change time.
pub type Snapshot = Vec<(PathBuf, Stamp, Option<(u64, i64, i64)>)>;

/// The path without links, also of a file that is not on the disk yet. There is
/// none for a link that leads nowhere.
fn real(path: &Path) -> Option<PathBuf> {
    match path.canonicalize() {
        Ok(real) => Some(real),
        Err(_) if path.symlink_metadata().is_ok() => None,
        Err(_) => Some(real(path.parent()?)?.join(path.file_name()?)),
    }
}

pub fn is_source(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "rt" || e == "rs")
}
