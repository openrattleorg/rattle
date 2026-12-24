// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Reading a crate from the disk and writing its pages. Every decision is
//! made by `source` and `page`; this module only finds the files and
//! writes the output.

use std::fs;
use std::path::{Path, PathBuf};

use crate::links::Links;
use crate::page;
use crate::search;
use crate::source::{self, Module};

/// The most modules one crate may have.
pub const MAX_MODULES: usize = 2000;

/// The largest source file read.
pub const MAX_FILE: u64 = 8 << 20;

/// A crate's name from its folder: the folder's name with `-` as `_`.
pub fn crate_name(dir: &Path) -> Result<String, String> {
    let name = dir
        .canonicalize()
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .file_name()
        .map(|n| n.to_string_lossy().replace('-', "_"))
        .unwrap_or_default();
    if valid_ident(&name) { Ok(name) } else { Err(format!("{}: the folder's name is not a crate name", dir.display())) }
}

fn valid_ident(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn read(path: &Path, src_canon: &Path) -> Result<String, String> {
    let canon = path.canonicalize().map_err(|e| format!("{}: {e}", path.display()))?;
    if !canon.starts_with(src_canon) {
        return Err(format!("{}: escapes the crate's src directory", path.display()));
    }
    let size = fs::metadata(&canon).map_err(|e| format!("{}: {e}", path.display()))?.len();
    if size > MAX_FILE {
        return Err(format!("{}: larger than {MAX_FILE} bytes", path.display()));
    }
    fs::read_to_string(&canon).map_err(|e| format!("{}: {e}", path.display()))
}

/// The file of module `name` declared in `parent` (a file under `src`):
/// `NAME.rs` or `NAME/mod.rs` in the parent's own folder, which for
/// `lib.rs`, `main.rs` and `mod.rs` is the folder they are in, and for
/// `a.rs` is `a/`. Exactly one of the two must be there.
pub fn module_file(parent: &Path, name: &str) -> Result<PathBuf, String> {
    let folder = match parent.file_name().and_then(|n| n.to_str()) {
        Some("lib.rs" | "main.rs" | "mod.rs") => parent.parent().unwrap_or(Path::new(".")).to_path_buf(),
        _ => parent.with_extension(""),
    };
    let flat = folder.join(format!("{name}.rs"));
    let nested = folder.join(name).join("mod.rs");
    match (flat.is_file(), nested.is_file()) {
        (true, false) => Ok(flat),
        (false, true) => Ok(nested),
        (true, true) => Err(format!("module {name}: both {} and {} are there", flat.display(), nested.display())),
        (false, false) => Err(format!("module {name}: neither {} nor {} is there", flat.display(), nested.display())),
    }
}

/// Reads the crate in `dir` (`src/lib.rs`, else `src/main.rs`) and every
/// public module it reaches, each as its path and what it says.
pub fn read_crate(dir: &Path) -> Result<Vec<(Vec<String>, Module)>, String> {
    let src = dir.join("src");
    let src_canon = src.canonicalize().map_err(|e| format!("{}: {e}", src.display()))?;
    let root = [src.join("lib.rs"), src.join("main.rs")]
        .into_iter()
        .find(|p| p.is_file())
        .ok_or_else(|| format!("{}: no src/lib.rs or src/main.rs", dir.display()))?;
    let mut out = Vec::new();
    let mut todo = vec![(Vec::new(), root)];
    while let Some((path, file)) = todo.pop() {
        if out.len() >= MAX_MODULES {
            return Err(format!("{}: more than {MAX_MODULES} modules", dir.display()));
        }
        let module = source::parse(&read(&file, &src_canon)?);
        for name in module.mods.iter().rev() {
            if !valid_ident(name) {
                return Err(format!("{}: module name {name} is not an identifier", file.display()));
            }
            let mut child = path.clone();
            child.push(name.clone());
            todo.push((child, module_file(&file, name)?));
        }
        out.push((path, module));
    }
    Ok(out)
}

/// Writes the pages of the crate in `dir` and its search box to `out`, and
/// returns their file names. Every module is read and every page made before the first is
/// written, so a crate that can't be read leaves `out` as it was. `out`
/// may not be inside the crate's `src`.
pub fn generate(dir: &Path, out: &Path) -> Result<Vec<String>, String> {
    let krate = crate_name(dir)?;
    let src = dir.join("src").canonicalize().map_err(|e| format!("{}: {e}", dir.join("src").display()))?;
    let out_full = std::path::absolute(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let src_absolute = std::path::absolute(dir.join("src")).map_err(|e| format!("{}: {e}", dir.join("src").display()))?;
    // Resolve symlinks on the deepest existing ancestor of `out` so symlinked output paths cannot escape into `src`.
    let mut probe = out_full.as_path();
    let mut tail = Vec::new();
    let out_resolved = loop {
        if let Ok(canon) = probe.canonicalize() {
            let mut joined = canon;
            for part in tail.into_iter().rev() {
                joined.push(part);
            }
            break joined;
        }
        let Some(name) = probe.file_name() else { break out_full.clone() };
        let Some(parent) = probe.parent() else { break out_full.clone() };
        tail.push(name.to_os_string());
        probe = parent;
    };
    if out_full.starts_with(&src) || out_full.starts_with(&src_absolute) || out_resolved.starts_with(&src) {
        return Err(format!("{}: the pages may not go inside the crate's src", out.display()));
    }
    let modules = read_crate(dir)?;
    let links = Links::new(&krate, &modules);
    let mut pages: Vec<(String, String)> =
        modules.iter().map(|(path, module)| (page::file_name(&krate, path), page::render(&krate, path, module, &links))).collect();
    pages.push((search::INDEX_FILE.to_string(), search::index(&krate, &modules)));
    pages.push((search::SCRIPT_FILE.to_string(), search::SCRIPT.to_string()));
    fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    for (name, text) in &pages {
        let partial = out.join(format!("{name}.partial"));
        fs::write(&partial, text).map_err(|e| format!("{}: {e}", partial.display()))?;
        fs::rename(&partial, out.join(name)).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    Ok(pages.into_iter().map(|(name, _)| name).collect())
}
