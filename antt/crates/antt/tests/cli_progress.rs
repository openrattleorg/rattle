// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The line that a terminal shows while antt checks.

#![cfg(unix)] // Both tests use a pseudo-terminal.

mod common;

use std::process::Command;

/// Runs its arguments with a terminal for standard error, and passes on what the terminal got.
const ON_A_TERMINAL: &str = r"
import os, pty, subprocess, sys
ours, its = pty.openpty()
run = subprocess.Popen(sys.argv[1:], stderr=its)
os.close(its)
try:
    while got := os.read(ours, 4096):
        sys.stderr.buffer.write(got)
except OSError:
    pass
sys.exit(run.wait())
";
/// The end of the last drawing, and the erasing.
const ERASED: &str = "\x1b8\x1b[K";
const BASE: &str = "pub data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n";
/// Four million calls, to outlast the wait before the first drawing. Then a refusal.
const SLOW: &str = "from l.Base use ℕ, zero, suc

data Way : Type 0 where
  here : Way
  left : Way → Way
  right : Way → Way

abbrev both : ℕ → ℕ → ℕ
both zero b = b
both (suc a) b = b

abbrev calls : ℕ → Way → ℕ
calls zero w = zero
calls (suc n) w = both (calls n (left w)) (calls n (right w))

abbrev At : ℕ → Type 0
At zero = ℕ
At (suc n) = ℕ

slow : At (calls 22 here)
slow = zero

wrong : ℕ
wrong = ℕ
";

struct Project(std::path::PathBuf);

impl Project {
    fn new() -> Project {
        let dir = option_env!("CARGO_TARGET_TMPDIR")
            .map_or_else(std::env::temp_dir, std::path::PathBuf::from)
            .join(format!("antt-progress-{}", common::unique()));
        std::fs::create_dir_all(dir.join("src")).expect("a folder");
        common::lay_project(&dir, r#"{"name": "l"}"#);
        common::write(dir.join("src/Base.antt"), BASE).expect("a file");
        common::write(dir.join("src/Slow.antt"), SLOW).expect("a file");
        Project(dir)
    }

    /// `antt check what` over an empty cache, run by `runner`: the exit status with standard output, and standard error up to the summary's seconds.
    fn check(&self, runner: &[&str], env: &[(&str, &str)], what: &str) -> (String, String) {
        let out = Command::new(runner[0])
            .args(&runner[1..])
            .args([common::antt_program(), "check", what])
            .current_dir(&self.0)
            .env("ANTT_CACHE_DIR", self.0.join(common::unique()))
            .env("TERM", "xterm")
            .env_remove("CI")
            .env_remove("ANTT_CACHE_DEBUG")
            .envs(env.iter().copied())
            .output()
            .expect("it runs");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n");
        let timeless = stderr.split(" not, in ").next().expect("a first piece");
        (format!("{:?} {stdout}", out.status.code()), timeless.into())
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
#[cfg(unix)] // (a pseudo-terminal)
fn a_terminal_is_shown_the_line_and_then_what_a_pipe_gets() {
    let (project, python) = (Project::new(), common::python3());
    for (what, count, doing) in [
        (".", "/3] ", " s, checking l.Slow ("),
        ("src/Slow.antt", "[1/2] ", " s, checking src/Slow.antt"),
    ] {
        let piped = project.check(&["env"], &[], what);
        assert!(piped.0.starts_with("Some(1) "), "PREMISE: {piped:?}");
        let (stdout, stderr) = project.check(&[&python, "-c", ON_A_TERMINAL], &[], what);
        let (drawn, after) = stderr.rsplit_once(ERASED).expect("drawn and erased");
        assert!(drawn.contains(count) && drawn.contains(doing), "{drawn:?}");
        assert!(!drawn.contains('\n'), "{drawn:?}");
        assert_eq!((stdout, after.to_string()), piped);
    }
}

#[test]
#[cfg(unix)] // (a pseudo-terminal)
fn a_terminal_that_cannot_use_the_line_does_not_get_it() {
    let (project, python) = (Project::new(), common::python3());
    for set in [("CI", "true"), ("TERM", "dumb"), ("ANTT_CACHE_DEBUG", "1")] {
        let began = std::time::Instant::now();
        let (stdout, stderr) = project.check(&[&python, "-c", ON_A_TERMINAL], &[set], ".");
        let was_long = began.elapsed().as_millis() > 700;
        assert!(stdout.starts_with("Some(1) ./src") && was_long, "PREMISE");
        assert!(!stderr.contains('\x1b'), "{set:?}: {stderr:?}");
    }
}
