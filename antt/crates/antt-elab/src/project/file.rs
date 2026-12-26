// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Reading a project file. It declares one project: its name, and which other projects it mounts, each by its folder.
//!
//! ```json
//! { "name": "seplogic", "mounts": { "collections": "../collections" } }
//! ```
//!
//! The mounted projects' files are read in turn, and each project becomes a [`Library`] of the one [`Project`].

use super::{
    AXIOMS, Library, Mount, NATIVE_EXTENSIONS, PROJECT_FILE, Project, check_module_name,
    check_module_segment, has_a_real_path, project_file_above, resolved, text_of, unreadable_name,
    written_out,
};
use crate::hash::{Map, TextMap, TextSet};
use serde_json::Value;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

const NAME: &str = "name";
/// the key that names the source root, and the root where the key is absent
// TODO: the key goes once all sources lie under `src/`.
const SRC: &str = "src";
const MOUNTS: &str = "mounts";
const EDITION: &str = "edition";
/// the one edition that this antt reads, and the one that a file without the key has
const THIS_EDITION: &str = "1";
pub(super) const KEYS: [&str; 6] = [NAME, SRC, MOUNTS, NATIVE_EXTENSIONS, AXIOMS, EDITION];

/// What one file says.
struct Declared {
    file: PathBuf,
    name: String,
    src: PathBuf,
    /// each path with the folder of the project that is mounted there, in the order written
    mounts: Vec<(String, PathBuf)>,
    native_extensions: Vec<String>,
    axioms: Vec<String>,
    unread: Vec<String>,
}

/// The keys of the objects of `json`, which is valid JSON, in the order written, each with how deep its object lies. `Err`: a key that stands twice in
/// one object, of which a [`Value`] keeps the last alone.
fn keys_in_order(json: &str) -> Result<Vec<(usize, String)>, String> {
    let (mut keys, mut open, mut at) = (Vec::new(), Vec::<TextSet<String>>::new(), 0);
    while let Some(c) = json.as_bytes().get(at) {
        match c {
            b'{' => open.push(TextSet::default()),
            b'}' => drop(open.pop()),
            b'"' => {
                let mut strings = serde_json::Deserializer::from_str(&json[at..]).into_iter();
                let string: String = strings.next().and_then(Result::ok).expect("valid JSON");
                at += strings.byte_offset();
                if json[at..].trim_start().starts_with(':') {
                    let depth = open.len();
                    if !open[depth - 1].insert(string.clone()) {
                        return Err(string);
                    }
                    keys.push((depth, string));
                }
                continue;
            }
            _ => {}
        }
        at += 1;
    }
    Ok(keys)
}

pub(super) fn folder_of(file: &Path) -> &Path {
    let parent = file.parent().filter(|it| !it.as_os_str().is_empty());
    parent.unwrap_or(Path::new("."))
}

impl Declared {
    fn parse(file: &Path, text: &str) -> Result<Declared, String> {
        let bad = |what: String| format!("{}: {what}", file.display());
        antt_text::lexer::check_characters(text).map_err(|e| {
            let (line, col) = e.pos.unwrap_or((1, 1));
            format!("{}:{line}:{col}: {}", file.display(), e.message)
        })?;
        let v: Value =
            serde_json::from_str(text).map_err(|e| bad(format!("not valid JSON: {e}")))?;
        // (before the other keys: a later edition may give them another form)
        match v.get(EDITION).map(Value::as_str) {
            None | Some(Some(THIS_EDITION)) => {}
            Some(Some(other)) => {
                let other = written_out(other);
                return Err(bad(format!(
                    "this library is written in edition \"{other}\", and this antt reads only edition \"{THIS_EDITION}\". Use a version of antt that reads that edition, or correct the value if it is mistyped"
                )));
            }
            Some(None) => {
                return Err(bad(format!(
                    "expected \"{EDITION}\": a string, as in \"{THIS_EDITION}\""
                )));
            }
        }
        let name = v.get(NAME).and_then(Value::as_str).ok_or_else(|| {
            bad(format!(
                r#"expected one library, as in {{"{NAME}": "app", "{MOUNTS}": {{"base": "../base"}}}}, with such a file in the folder of each library that it mounts (antt's docs/packaging.md §2.2)"#
            ))
        })?;
        (check_module_segment(name).and_then(|()| check_module_name(name)))
            .map_err(|why| bad(format!("\"{NAME}\" is no name for a library: {why}")))?;
        let keys = keys_in_order(text).map_err(|key| {
            let key = written_out(&key);
            bad(format!("the key \"{key}\" stands twice in one object"))
        })?;
        // the folder that the file names under `key`
        let folder = |key: &str, written: &Value| {
            let key = written_out(key);
            let written = (written.as_str())
                .ok_or_else(|| bad(format!("expected \"{key}\": a folder's path, a string")))?;
            let mut names = Path::new(written).components();
            // (a path that reads `src` and is another folder would hide what is checked)
            match names.find_map(|c| unreadable_name(c.as_os_str())) {
                Some(why) => Err(bad(format!("in \"{key}\", {why}"))),
                // (near the system's limit, what lies below the folder could not be looked at)
                None if file.as_os_str().len() + written.len() > 2048 => Err(bad(format!(
                    "in \"{key}\", the path, with that of this file, has more than 2,048 bytes: shorten it"
                ))),
                // (with no `.` left inside the path)
                None => Ok(file.with_file_name(written).components().collect()),
            }
        };
        let names_under = |key: &str, what: &str, as_in: &str| match v.get(key) {
            None => Ok(Vec::new()),
            Some(list) => (list.as_array())
                .and_then(|l| l.iter().map(|n| n.as_str().map(String::from)).collect())
                .ok_or_else(|| {
                    bad(format!(
                        "expected \"{key}\": [ {what} … ], as in [\"{as_in}\"]"
                    ))
                }),
        };
        if v.get(MOUNTS).is_some_and(|it| !it.is_object()) {
            return Err(bad(format!(
                "expected \"{MOUNTS}\": an object such as {{\"std\": \"../lib\"}}"
            )));
        }
        let after = keys.iter().skip_while(|it| **it != (1, MOUNTS.to_string()));
        let mounts = (after.skip(1).take_while(|(depth, _)| *depth > 1))
            .filter(|(depth, _)| *depth == 2)
            .map(|(_, at)| Ok((at.clone(), folder(at, &v[MOUNTS][at])?)))
            .collect::<Result<_, String>>()?;
        let mut unread: Vec<String> = (keys.into_iter())
            .filter(|(depth, key)| *depth == 1 && !KEYS.contains(&key.as_str()))
            .map(|(_, key)| key)
            .collect();
        unread.sort();
        Ok(Declared {
            file: file.to_path_buf(),
            name: name.to_string(),
            src: folder(SRC, v.get(SRC).unwrap_or(&Value::from(SRC)))?,
            mounts,
            native_extensions: names_under(NATIVE_EXTENSIONS, "extension names", "nat")?,
            axioms: names_under(AXIOMS, "whole names of axioms", "lib.M.f")?,
            unread,
        })
    }
}

/// The source root `src` of a mounted library whose project file lies in `home`, written so that
/// [`Project::holds_the_file_of`] can tell that folder: if it lies below the root, it comes first, with no `..` in it, and then
/// `..` up to the root. No other root ends in `..`.
fn root_from(home: &Path, src: &Path) -> PathBuf {
    let (real, real_home) = (resolved(src), resolved(home));
    let below = (real_home.strip_prefix(&real).ok()).map_or(0, |it| it.components().count());
    if below == 0 && !src.ends_with("..") {
        return src.to_path_buf();
    }
    let leads_to = |path: &Path, to: &Path| std::fs::canonicalize(path).is_ok_and(|it| it == to);
    // (as it is written, if no `..` behind a link leads elsewhere)
    let homes = [super::normalize(home), real_home.clone()].into_iter();
    let mut roots = homes.filter(|it| below > 0 && leads_to(it, &real_home));
    let up = |mut root: PathBuf| {
        root.extend(std::iter::repeat_n("..", below));
        leads_to(&root, &real).then_some(root)
    };
    roots.find_map(up).unwrap_or(real)
}

/// The project while its files are read.
struct Reading {
    project: Project,
    /// Each folder that was met, as the file system resolves it, with its library. (The folder, not the file: in a build's sandbox a file may be a link that leads out.)
    met: Map<PathBuf, usize>,
    /// each library's file, by the library's name
    files: TextMap<String, PathBuf>,
    /// the files whose mounts are still to be followed
    waiting: VecDeque<(usize, Declared)>,
    /// the libraries of which a mounted interface holds parts, each with the interface
    carried: Vec<(String, PathBuf)>,
}

impl Reading {
    /// Takes in the project that `it` declares, and answers with its library.
    fn admit(&mut self, it: Declared) -> Result<usize, String> {
        let (file, name) = (it.file.display(), &it.name);
        for place in [&it.file, folder_of(&it.file), &it.src] {
            has_a_real_path(place).map_err(|why| format!("{file}: {why}"))?;
        }
        if let Some(other) = self.files.insert(name.clone(), it.file.clone()) {
            return Err(format!(
                "{file}: {} names its library \"{name}\" too; two libraries that are checked together need different names",
                other.display()
            ));
        }
        // A command on a file searches its written ancestors first. Resolving a
        // source-root link can skip a project file on that route.
        let real = resolved(&it.src);
        let written = super::absolute(&it.src);
        // (The folders are compared: a link to this file in another folder is another project, whose paths go from there.
        // But where links lead to the sources and to this file, as `mathlib/GUIDE.md` sets a project up, the file found over the sources may be the one that this one leads to.)
        let own = resolved(folder_of(&it.file));
        let is_other = |home: &PathBuf, behind_a_link: bool| {
            resolved(folder_of(home)) != own
                && !(behind_a_link && resolved(home) == resolved(&it.file))
        };
        for (root, behind_a_link) in [(&real, written != real), (&written, false)] {
            let home = project_file_above(root);
            if let Some(home) = home.filter(|home| is_other(home, behind_a_link)) {
                return Err(format!(
                    "{file}: the project file nearest to the source root {} is {}, so a file there would be checked under that one; a library's sources lie where its own file is the nearest",
                    it.src.display(),
                    home.display()
                ));
            }
        }
        let library = self.project.libraries.len();
        let src = match library {
            0 => it.src.clone(),
            _ => root_from(folder_of(&it.file), &it.src),
        };
        (self.project.libraries).push(Library::of_files(name, src, Vec::new()));
        let of = (library > 0).then_some(name);
        (self.project.unread).extend(it.unread.iter().map(|key| (of.cloned(), key.clone())));
        self.met.insert(resolved(folder_of(&it.file)), library);
        self.waiting.push_back((library, it));
        Ok(library)
    }

    /// Takes in the library whose interface is `file`.
    fn admit_interface(&mut self, file: &Path) -> Result<usize, String> {
        let it = crate::interface::Interface::read(file, false)?;
        if it.root.contains('.') {
            return Err(format!(
                "it is the interface of {}, which is no library: put it in that library's tree",
                it.root
            ));
        }
        if let Some(other) = self.files.insert(it.root.clone(), file.to_path_buf()) {
            return Err(format!(
                "{} names its library \"{}\" too; two libraries that are checked together need different names",
                other.display(),
                it.root
            ));
        }
        let library = self.project.libraries.len();
        self.comes_from(&it.root, file);
        let carried = it.libraries().into_iter();
        (self.carried).extend(carried.map(|name| (name.to_string(), file.to_path_buf())));
        self.met.insert(resolved(file), library);
        Ok(library)
    }

    fn comes_from(&mut self, name: &str, file: &Path) {
        self.project.libraries.push(Library {
            name: name.to_string(),
            source: super::Source::Interface {
                file: file.to_path_buf(),
            },
            deps: Vec::new(),
        });
    }

    /// Follows the mounts of `it`, the file of the library `by`.
    fn follow(&mut self, by: usize, it: &Declared) -> Result<(), String> {
        let (mut its, mut times) = (Vec::new(), Map::<usize, usize>::new());
        for (at, folder) in &it.mounts {
            let bad = |why: String| {
                let (file, at) = (it.file.display(), written_out(at));
                format!(
                    "{file}: cannot mount {} at \"{at}\": {why}",
                    folder.display()
                )
            };
            // (by its real path alone: as it is written, it could be taken for another folder that was met)
            let real = match folder == folder_of(&it.file) {
                true => resolved(folder),
                false => std::fs::canonicalize(folder)
                    .map_err(|e| bad(format!("cannot read its {PROJECT_FILE}: {e}")))?,
            };
            let library = match self.met.get(&real) {
                Some(&library) => library,
                None if folder.is_file() => self.admit_interface(folder).map_err(bad)?,
                None => {
                    let file = folder.join(PROJECT_FILE);
                    let text = text_of(&file)
                        .map_err(|e| bad(format!("cannot read its {PROJECT_FILE}: {e}")))?;
                    self.admit(Declared::parse(&file, &text)?)?
                }
            };
            let times = times.entry(library).or_default();
            *times += 1;
            let deps = &mut self.project.libraries[by].deps;
            deps.extend((library != by && *times == 1).then_some(library));
            let at = at.clone();
            its.push(Mount { by, library, at });
        }
        // (a library that stands at its own name alone is a plain dependency)
        let libraries = &self.project.libraries;
        its.retain(|it| it.at != libraries[it.library].name || times.get(&it.library) != Some(&1));
        self.project.mounts.extend(its);
        Ok(())
    }
}

/// `Err`: why the file's own text is refused.
pub(super) fn read_alone(file: &Path, text: &str) -> Result<(), String> {
    Declared::parse(file, text).map(drop)
}

/// The project of the file `file`, whose text is `text`, with all that it mounts at any remove. Its own library comes first, then the others as they are met,
/// the nearest first. The axioms and native extensions are this file's alone.
pub(super) fn read(file: &Path, text: &str) -> Result<Project, String> {
    let mut top = Declared::parse(file, text)?;
    let project = Project {
        file: file.to_path_buf(),
        libraries: Vec::new(),
        native_extensions: std::mem::take(&mut top.native_extensions),
        axioms: std::mem::take(&mut top.axioms),
        mounts: Vec::new(),
        unread: Vec::new(),
    };
    let mut reading = Reading {
        project,
        met: Map::default(),
        files: TextMap::default(),
        waiting: VecDeque::new(),
        carried: Vec::new(),
    };
    reading.admit(top)?;
    while let Some((by, it)) = reading.waiting.pop_front() {
        reading.follow(by, &it)?;
    }
    // (what an interface carries of a library that nothing mounts: no text can name it)
    for (name, file) in std::mem::take(&mut reading.carried) {
        if reading.project.library(&name).is_none() {
            reading.comes_from(&name, &file);
        }
    }
    let project = reading.project.held_together()?;
    match project.ill_mounted() {
        Some(why) => Err(format!("{}: {why}", file.display())),
        None => Ok(project),
    }
}

#[cfg(test)]
mod tests;
