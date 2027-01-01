// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What the command-line tests of `antt check DIR` share: reading the numbers out of a library's
//! summary line, so that a test compares those and not the sentence.
#![allow(dead_code)] // (each test crate uses some of these)

use std::sync::LazyLock;

pub mod edited;
mod tree;
#[allow(unused_imports)] // (each test crate uses some of these)
pub use tree::{lay_tree, lay_trees_above, remove_file, write};

/// `path` made whole. Cargo gives tests whole paths, and Bazel gives them paths from the folder in which it starts the test.
fn whole(path: &str) -> String {
    let whole = std::path::absolute(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    whole
        .into_os_string()
        .into_string()
        .expect("a path that is text")
}

/// The `antt` program under test. Its path is whole, so it can be started in another folder.
pub fn antt_program() -> &'static str {
    static PROGRAM: LazyLock<String> = LazyLock::new(|| whole(env!("CARGO_BIN_EXE_antt")));
    &PROGRAM
}

/// What antt printed, as text, with each relative path in it written with `/` as on Unix: antt writes the system's own separator,
/// so on Windows `.\src\A.antt:1:2: …` is `./src/A.antt:1:2: …` here. Only a word that is a path is changed (a `\` of the text stays), and nothing is
/// changed elsewhere.
#[allow(dead_code)] // (each test crate uses some of these)
pub fn said(bytes: &[u8]) -> String {
    slashed(&String::from_utf8_lossy(bytes))
}

/// [`said`] of text that is one already.
#[allow(dead_code)]
pub fn slashed(text: &str) -> String {
    if !cfg!(windows) {
        return text.to_owned();
    }
    let text = whole_paths(text);
    let ends = |c: char| c.is_whitespace() || "`\"'(),;<>[]{}".contains(c);
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while !rest.is_empty() {
        let (word, after) = match rest.find(ends) {
            Some(0) => rest.split_at(rest[..].chars().next().map_or(1, char::len_utf8)),
            Some(at) => rest.split_at(at),
            None => (rest, ""),
        };
        out.push_str(&if a_relative_path(word) {
            word.replace('\\', "/")
        } else {
            word.to_owned()
        });
        rest = after;
    }
    out
}

/// `text` with the separators of each path that starts with a drive letter, as in `C:\dir with spaces\f.antt:1:2`, written `/`: the path
/// ends at the first `.antt` or `.json` after it, and never goes past a line.
fn whole_paths(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(":\\") {
        // (not a JSON string's `C:\\`)
        let drive = at > 0
            && rest.as_bytes()[at - 1].is_ascii_alphabetic()
            && rest.as_bytes().get(at + 2) != Some(&b'\\');
        let alone = at < 2 || !rest.as_bytes()[at - 2].is_ascii_alphanumeric();
        let line = rest[at..].find('\n').unwrap_or(rest.len() - at);
        let end = [".antt", ".json"]
            .iter()
            .filter_map(|ext| rest[at..at + line].find(ext).map(|k| k + ext.len()))
            .min();
        match end.filter(|_| drive && alone) {
            Some(end) => {
                out.push_str(&rest[..at - 1]);
                out.push_str(&rest[at - 1..at + end].replace('\\', "/"));
                rest = &rest[at + end..];
            }
            None => {
                out.push_str(&rest[..at + 2]);
                rest = &rest[at + 2..];
            }
        }
    }
    out + rest
}

/// A word like `.\src\A.antt`, `src\A.antt:3:4:` or `cache\l.oantt`: names between single backslashes, and a place after them if any.
fn a_relative_path(word: &str) -> bool {
    let mut path = word.trim_end_matches(':');
    while let Some((before, number)) = path.rsplit_once(':') {
        if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        path = before;
    }
    let name =
        |s: &str| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || "_.-".contains(c));
    path.contains('\\') && path.split('\\').all(name)
}

/// The URI of `file`, as an editor writes it: on Windows a drive letter follows three slashes, and the separators are `/`.
#[allow(dead_code)]
pub fn file_uri(file: &std::path::Path) -> String {
    let path = unix_path(&file.display().to_string());
    format!(
        "file://{}{path}",
        if path.starts_with('/') { "" } else { "/" }
    )
}

/// `path` with `/` for each separator, on Windows.
#[allow(dead_code)]
pub fn unix_path(path: &str) -> String {
    match cfg!(windows) {
        true => path.replace('\\', "/"),
        false => path.to_owned(),
    }
}

/// The same for a JSON document: each `file` is written with `/`.
#[allow(dead_code)]
pub fn slashed_files(doc: &mut serde_json::Value) {
    if !cfg!(windows) {
        return;
    }
    match doc {
        serde_json::Value::Object(map) => {
            for (key, value) in map.iter_mut() {
                match value {
                    serde_json::Value::String(path) if key == "file" => {
                        *path = path.replace('\\', "/")
                    }
                    // (`files`: the paths of a document, by number)
                    serde_json::Value::Array(paths) if key == "files" => {
                        for item in paths.iter_mut() {
                            if let serde_json::Value::String(path) = item {
                                *path = unix_path(path);
                            }
                        }
                    }
                    _ => slashed_files(value),
                }
            }
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(slashed_files),
        _ => {}
    }
}

/// The Python that runs antt's tools: the one that `PYTHON3` names, as under Bazel, or else the one on the path.
pub fn python3() -> String {
    std::env::var("PYTHON3").map_or_else(|_| "python3".to_string(), |path| whole(&path))
}

/// The end of a scratch folder's name, which no other call in this process gets: the process id, the clock, and a count. (The clock is not enough: a program's tests run as threads of
/// one process, and two of them have been seen to get one folder by it.)
pub fn unique() -> String {
    static CALLS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    format!(
        "{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos()),
        CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    )
}

/// Makes every `.antt` file in `dir`, and below it, a module of a library `scratch`: by the one-line project file, and by
/// the `mod` lines that [`write`] lays for each file that is written afterward ([`lay_tree`] for those that stand already).
/// antt checks no file that no project file governs, and none that no `mod` line names (docs/packaging.md §2.2).
pub fn scratch_project(dir: &std::path::Path) {
    let project = r#"{"name": "scratch", "src": "."}"#;
    // (put in place whole: the tests of one process may share a folder, and another's antt may be reading it)
    let whole = dir.join(format!(".project-{:?}", std::thread::current().id()));
    std::fs::write(&whole, project).expect("a project file");
    std::fs::rename(&whole, dir.join("antt-project.json")).expect("a project file");
    lay_tree(dir);
}

/// Writes `project` as the project file of `dir`, and into each folder that it mounts the project file of a library whose sources lie there.
pub fn lay_project(dir: &std::path::Path, project: &str) {
    let said: serde_json::Value = serde_json::from_str(project).unwrap_or_default();
    for (name, folder) in said["mounts"].as_object().into_iter().flatten() {
        let folder = dir.join(folder.as_str().expect("a folder"));
        std::fs::create_dir_all(&folder).expect("a folder");
        let named = serde_json::json!({ "name": name, "src": "." }).to_string();
        write(folder.join("antt-project.json"), named).expect("a project file");
    }
    write(dir.join("antt-project.json"), project).expect("a project file");
}

/// The number standing before `needle` in `hay`; `None` only when `needle` is not there.
pub fn num_before(hay: &str, needle: &str) -> Option<usize> {
    let at = hay.find(needle)?;
    let digits = hay[..at]
        .trim_end()
        .rsplit(|c: char| !c.is_ascii_digit())
        .next()
        .unwrap_or("");
    Some(
        digits
            .parse()
            .unwrap_or_else(|_| panic!("no number before `{needle}` in: {hay}")),
    )
}

/// `library \`…\`: M module(s)…, N declaration(s) admitted…` → (M, loaded, N), where `loaded` is
/// the "k unchanged, loaded from the cache" count (0 when absent).
pub fn summary(stderr: &str) -> (usize, usize, usize) {
    let line = stderr
        .lines()
        .rev()
        .find(|l| l.contains(": library `"))
        .unwrap_or_else(|| panic!("no library summary line in:\n{stderr}"));
    (
        num_before(line, " module(s)").unwrap_or(0),
        num_before(line, " unchanged, loaded from the cache").unwrap_or(0),
        num_before(line, " declaration(s) admitted").unwrap_or(0),
    )
}

/// What a library's summary line says: its modules and how many of them were loaded from the
/// cache, its declarations admitted and not, and the modules of its dependencies its session met
/// and how many of those it loaded. The tests compare these and not the sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibSummary {
    pub modules: usize,
    pub loaded: usize,
    pub admitted: usize,
    pub rejected: usize,
    pub deps: usize,
    pub deps_loaded: usize,
}

/// A summary with nothing rejected and no dependencies.
pub fn own(modules: usize, loaded: usize, admitted: usize) -> LibSummary {
    LibSummary {
        modules,
        loaded,
        admitted,
        rejected: 0,
        deps: 0,
        deps_loaded: 0,
    }
}

pub fn lib_summary(stderr: &str, lib: &str) -> LibSummary {
    let tag = format!(": library `{lib}`: ");
    let line = stderr
        .lines()
        .rev()
        .find(|l| l.contains(&tag))
        .unwrap_or_else(|| panic!("no summary line of library `{lib}` in:\n{stderr}"));
    let rest = &line[line.find(&tag).unwrap() + tag.len()..];
    // (the library's own part, then what is said of its dependencies' modules)
    let (this, deps) = rest.split_once(", with ").unwrap_or((rest, ""));
    // (every summary line says these three; the other phrases are there only when not zero)
    let always = |needle: &str| {
        num_before(this, needle).unwrap_or_else(|| panic!("no `{needle}` in: {line}"))
    };
    LibSummary {
        modules: always(" module(s)"),
        loaded: num_before(this, " unchanged, loaded from the cache").unwrap_or(0),
        admitted: always(" declaration(s) admitted"),
        rejected: always(" not"),
        deps: num_before(deps, " module(s) of its dependencies").unwrap_or(0),
        deps_loaded: num_before(deps, " loaded from the cache").unwrap_or(0),
    }
}

/// The number standing before `needle` in the library summary line (0 when absent).
pub fn summary_num(stderr: &str, needle: &str) -> usize {
    let line = stderr
        .lines()
        .rev()
        .find(|l| l.contains(": library `"))
        .unwrap_or_else(|| panic!("no library summary line in:\n{stderr}"));
    num_before(line, needle).unwrap_or(0)
}
