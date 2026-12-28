// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Running the C compiler: once for the header's text, and once so that it
//! checks what was understood of it.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{lex, write};

pub struct Options {
    pub header: String,
    /// More files whose declarations are wanted, by the end of their paths.
    pub allowlist: Vec<String>,
    /// Arguments for the C compiler, such as `-Iinclude`.
    pub compiler: Vec<String>,
}

/// The command line after the program's name: the options, and the output's path if there is one.
pub fn arguments(words: &[String]) -> Result<(Options, Option<String>), String> {
    let mut options = Options { header: String::new(), allowlist: Vec::new(), compiler: Vec::new() };
    let mut output = None;
    let mut at = 0;
    while at < words.len() {
        let word = words[at].as_str();
        at += 1;
        match word {
            "--" => {
                options.compiler = words[at..].to_vec();
                break;
            }
            "-o" | "--output" | "--allowlist-file" => {
                let Some(value) = words.get(at) else { return Err(format!("{word} needs a file")) };
                at += 1;
                if word == "--allowlist-file" {
                    options.allowlist.push(value.clone());
                } else {
                    output = Some(value.clone());
                }
            }
            _ if word.starts_with('-') => return Err(format!("unknown option {word}")),
            _ if !options.header.is_empty() => return Err("more than one header".to_string()),
            _ => options.header = word.to_string(),
        }
    }
    if options.header.is_empty() { Err("no header".to_string()) } else { Ok((options, output)) }
}

/// Whether `path` is `wanted`, or ends with it at a folder's edge.
pub fn ends_with(path: &str, wanted: &str) -> bool {
    match path.strip_suffix(wanted) {
        Some(before) => before.is_empty() || before.ends_with('/') || before.ends_with('\\'),
        None => false,
    }
}

fn compiler() -> String {
    std::env::var("CC").unwrap_or_else(|_| "cc".to_string())
}

/// The first lines of what the compiler said.
fn said(errors: &[u8]) -> String {
    let text = String::from_utf8_lossy(errors).to_string();
    text.lines().take(20).collect::<Vec<&str>>().join("\n")
}

/// Whether a wanted file has any declaration, and isn't only a list of `#include`s.
fn written_anything(source: &lex::Source, wanted: &dyn Fn(&str) -> bool) -> bool {
    let has = |file: usize| wanted(&source.files[file]);
    source.tokens.iter().any(|token| has(token.file)) || source.macros.iter().any(|one| has(one.file) && !one.body.is_empty())
}

pub fn generate(options: &Options) -> Result<write::Written, String> {
    let compiler = compiler();
    if !Path::new(&options.header).is_file() {
        return Err(format!("{}: no such file", options.header));
    }
    let read = Command::new(&compiler)
        .args(&options.compiler)
        .args(["-E", "-dD", "-x", "c", options.header.as_str()])
        .output()
        .map_err(|error| format!("{compiler}: {error}"))?;
    if !read.status.success() {
        return Err(format!("{compiler} can't read the header:\n{}", said(&read.stderr)));
    }
    let text = String::from_utf8_lossy(&read.stdout).to_string();
    let source = lex::read(&text);
    let wanted = |file: &str| file == options.header || options.allowlist.iter().any(|end| ends_with(file, end));
    for end in &options.allowlist {
        if !source.files.iter().any(|file| ends_with(file, end)) {
            return Err(format!("the header doesn't include {end}"));
        }
    }
    if !written_anything(&source, &wanted) {
        return Err(format!(
            "{} declares nothing itself, so name the files that do with --allowlist-file. It includes:\n{}",
            options.header,
            source.files.iter().filter(|file| file.contains('/')).cloned().collect::<Vec<String>>().join("\n")
        ));
    }
    let title = Path::new(&options.header).file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default();
    let written = write::module(&source, &wanted, &title);
    check(&compiler, options, &written.check)?;
    Ok(written)
}

/// A new folder of our own, so that no one else's file is read or written in its place.
fn scratch() -> Result<PathBuf, String> {
    let mut last = String::new();
    for attempt in 0..100 {
        let folder = std::env::temp_dir().join(format!("bindgen-{}-{attempt}", std::process::id()));
        match std::fs::create_dir(&folder) {
            Ok(()) => return Ok(folder),
            Err(error) => last = format!("{}: {error}", folder.display()),
        }
    }
    Err(last)
}

/// Asks the C compiler whether each size, offset and constant is the one written.
fn check(compiler: &str, options: &Options, assertions: &str) -> Result<(), String> {
    let folder = scratch()?;
    let file = folder.join("check.c");
    let assertions = format!("_Static_assert(sizeof(long) == 8 && sizeof(void *) == 8, \"a system with 64-bit longs\");\n{assertions}");
    let done = std::fs::write(&file, assertions).map_err(|error| format!("{}: {error}", file.display())).and_then(|()| {
        Command::new(compiler)
            .args(&options.compiler)
            .args(["-w", "-fsyntax-only", "-include", options.header.as_str(), "-x", "c"])
            .arg(&file)
            .output()
            .map_err(|error| format!("{compiler}: {error}"))
    });
    let _ = std::fs::remove_dir_all(&folder);
    let done = done?;
    if done.status.success() {
        return Ok(());
    }
    Err(format!("{compiler} doesn't agree with what was read, so nothing is written:\n{}", said(&done.stderr)))
}
