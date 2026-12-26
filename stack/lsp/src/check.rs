// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Runs the check command beside the server, once the typing pauses.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::shadow::Shadow;
use crate::workspace::{Snapshot, Workspace, is_source};

/// How long nothing has to change before a check starts.
pub const PAUSE: Duration = Duration::from_millis(300);

/// The most of a report that is read.
const MAX_REPORT: u64 = 4 << 20;

/// The byte after ')' distinguishes even nested calls on the same receiver.
/// Two different answers for one site leave it undecided.
type Calls = HashMap<usize, Option<Method>>;

#[derive(PartialEq)]
pub struct Method {
    pub call_start: usize,
    pub file: PathBuf,
    pub name: Range<usize>,
}

pub struct Check {
    command: Vec<String>,
    calls: HashMap<PathBuf, Calls>,
    snapshots: HashMap<PathBuf, Option<Snapshot>>,
    /// When the last change was, if no check has started since.
    changed: Option<Instant>,
    running: Option<Running>,
}

/// The program goes first, and then its folder.
struct Running {
    program: Program,
    shadow: Shadow,
}

/// A program that is stopped when this is dropped.
struct Program(Child);

impl Drop for Program {
    fn drop(&mut self) {
        // Neither does anything to one that has ended and was waited for.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A check that ended, with what it printed.
pub struct Ended {
    pub report: String,
    pub passed: bool,
    pub shadow: Shadow,
}

impl Check {
    pub fn new(command: Vec<String>) -> Check {
        Check { command, calls: HashMap::new(), snapshots: HashMap::new(), changed: None, running: None }
    }

    /// Asks for a check, and stops the one that runs, since its text is old.
    pub fn change(&mut self, now: Instant) {
        self.calls.clear();
        if !self.command.is_empty() {
            self.running = None;
            self.changed = Some(now);
        }
    }

    pub fn is_idle(&self) -> bool {
        self.changed.is_none() && self.running.is_none()
    }

    /// Starts a check when it is time.
    pub fn start(&mut self, now: Instant, workspace: &Workspace, texts: impl FnOnce() -> HashMap<PathBuf, String>) -> io::Result<()> {
        if self.changed.is_some_and(|at| now.duration_since(at) >= PAUSE) {
            self.changed = None;
            // Closed files are linked into the shadow. They can change even
            // while the command runs, so take their stamps before starting it.
            self.snapshots.clear();
            if self.command.iter().any(|word| word == "{analysis}") {
                for path in workspace.open.keys() {
                    if is_source(path) && path.starts_with(&workspace.root) && workspace.holds(path) {
                        let folder = workspace.crate_folder(path);
                        self.snapshots.entry(folder.clone()).or_insert_with(|| workspace.snapshot(&folder));
                    }
                }
            }
            self.running = Some(run(&self.command, &workspace.root, &texts())?);
        }
        Ok(())
    }

    /// An edit on disk alone sends no notification. Check for one only
    /// when there is a method answer we could use.
    pub fn method(&mut self, workspace: &mut Workspace, path: &Path, end: usize) -> Option<&Method> {
        self.calls.get(path)?.get(&end)?.as_ref()?;
        let folder = workspace.crate_folder(path);
        let checked = self.snapshots.get(&folder)?.as_ref()?;
        if !workspace.unchanged(&folder, checked) {
            self.change(Instant::now());
            return None;
        }
        self.calls.get(path)?.get(&end)?.as_ref()
    }

    /// The check that ended, once.
    pub fn end(&mut self, root: &Path) -> io::Result<Option<Ended>> {
        let Some(running) = &mut self.running else {
            return Ok(None);
        };
        let status = running.program.0.try_wait();
        if let Ok(None) = status {
            return Ok(None);
        }
        let Some(Running { shadow, .. }) = self.running.take() else {
            return Ok(None);
        };
        let mut report = Vec::new();
        File::open(shadow.file("report"))?.take(MAX_REPORT).read_to_end(&mut report)?;
        let passed = status?.is_some_and(|s| s.success());
        if passed && self.command.iter().any(|word| word == "{analysis}") {
            self.read_analysis(&shadow, root);
        }
        Ok(Some(Ended { report: String::from_utf8_lossy(&report).into_owned(), passed, shadow }))
    }

    fn read_analysis(&mut self, shadow: &Shadow, root: &Path) {
        let path = shadow.file("analysis");
        let mut text = String::new();
        if !path.symlink_metadata().is_ok_and(|m| m.is_file() && m.len() <= MAX_REPORT)
            || File::open(path).and_then(|f| f.take(MAX_REPORT + 1).read_to_string(&mut text)).is_err()
            || text.len() as u64 > MAX_REPORT
        {
            return;
        }
        let original = |name: &str| shadow.original(root, Path::new(name));
        for line in text.lines() {
            let fields: Vec<_> = line.splitn(8, '\t').collect();
            let ["method", file, start, end, target, from, to] = fields.as_slice() else { continue };
            let (Ok(start), Ok(end)) = (start.parse(), end.parse()) else { continue };
            let (Ok(from), Ok(to)) = (from.parse(), to.parse()) else { continue };
            if start >= end || from >= to {
                continue;
            }
            let calls = self.calls.entry(original(file)).or_default();
            let target = Some(Method { call_start: start, file: original(target), name: from..to });
            calls.entry(end).and_modify(|old| {
                if *old != target {
                    *old = None;
                }
            }).or_insert(target);
        }
    }
}

/// Starts the command in a new copy of the workspace.
fn run(command: &[String], root: &Path, texts: &HashMap<PathBuf, String>) -> io::Result<Running> {
    let shadow = Shadow::new(root, texts)?;
    let out = shadow.file("out");
    let words: Vec<String> = command.iter().map(|word| {
        if word == "{analysis}" {
            shadow.file("analysis").to_string_lossy().into_owned()
        } else {
            word.replace("{out}", &out.to_string_lossy())
        }
    }).collect();
    let Some((program, arguments)) = words.split_first() else {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "the check command is empty"));
    };
    // A name alone is looked for on PATH; a relative path starts at the workspace.
    let program = if program.contains('/') { shadow.root().join(program) } else { PathBuf::from(program) };
    let report = fs::File::create(shadow.file("report"))?;
    let child = Command::new(program)
        .args(arguments)
        .current_dir(shadow.root())
        .stdin(Stdio::null())
        .stdout(report.try_clone()?)
        .stderr(report)
        .spawn()?;
    Ok(Running { program: Program(child), shadow })
}
