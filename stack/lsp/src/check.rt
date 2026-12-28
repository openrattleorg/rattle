// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Runs the check command beside the server, once the typing pauses.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::shadow::Shadow;

/// How long nothing has to change before a check starts.
pub const PAUSE: Duration = Duration::from_millis(300);

/// The most of a report that is read.
const MAX_REPORT: u64 = 4 << 20;

pub struct Check {
    command: Vec<String>,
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
        Check { command, changed: None, running: None }
    }

    /// Asks for a check, and stops the one that runs, since its text is old.
    pub fn change(&mut self, now: Instant) {
        if !self.command.is_empty() {
            self.running = None;
            self.changed = Some(now);
        }
    }

    pub fn is_idle(&self) -> bool {
        self.changed.is_none() && self.running.is_none()
    }

    /// Starts a check when it is time.
    pub fn start(&mut self, now: Instant, root: &Path, texts: impl FnOnce() -> HashMap<PathBuf, String>) -> io::Result<()> {
        if self.changed.is_some_and(|at| now.duration_since(at) >= PAUSE) {
            self.changed = None;
            self.running = Some(run(&self.command, root, &texts())?);
        }
        Ok(())
    }

    /// The check that ended, once.
    pub fn end(&mut self) -> io::Result<Option<Ended>> {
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
        Ok(Some(Ended { report: String::from_utf8_lossy(&report).into_owned(), passed, shadow }))
    }
}

/// Starts the command in a new copy of the workspace.
fn run(command: &[String], root: &Path, texts: &HashMap<PathBuf, String>) -> io::Result<Running> {
    let shadow = Shadow::new(root, texts)?;
    let out = shadow.file("out");
    let words: Vec<String> = command.iter().map(|word| word.replace("{out}", &out.to_string_lossy())).collect();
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
