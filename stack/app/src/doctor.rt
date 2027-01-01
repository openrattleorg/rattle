// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! What `app doctor` asks of a machine, and what it makes of the answers.
//!
//! An app of plain pages needs no tools: `new`, `serve` and `bundle` do
//! all of it. An app written with `ui` is compiled, and that needs the Rattle
//! compiler and Python (for the scripts beside the crates). Chrome is only for
//! the tests that open a browser.
//!
//! Pure: `examine` gets the answers from the function it is given.
//! `run::doctor` is the one that starts programs.

/// The oldest Python that the repository's scripts are kept working on.
pub const PYTHON: (u32, u32) = (3, 9);

/// The system, as far as the questions and the advice depend on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    Mac,
    Windows,
    Other,
}

/// One program to start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask<'a> {
    pub program: &'a str,
    pub args: &'a [&'a str],
}

/// What came of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// It ended well, and printed this.
    Said(String),
    /// It ended badly, and printed this.
    Failed(String),
    /// There is no such program.
    Absent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Ready,
    /// Not there, too old, or not working; `fix` says how to get it.
    Missing { fix: String },
}

/// One line of the report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub name: &'static str,
    pub detail: String,
    pub state: State,
    /// Whether an app can be built without it.
    pub optional: bool,
}

/// Looks for each tool in turn. `chrome` is the value of `CHROME`, which
/// the browser tests take before any other.
pub fn examine(system: System, chrome: Option<&str>, ask: &mut dyn FnMut(&Ask) -> Answer) -> Vec<Finding> {
    let mut findings = vec![rattle(ask), python(system, ask)];
    // The browser tests don't run on Windows, and Chrome there answers
    // `--version` by opening a window.
    if system != System::Windows {
        findings.push(browser(system, chrome, ask));
    }
    findings
}

/// Whether an app can be built: nothing that is needed is missing.
pub fn healthy(findings: &[Finding]) -> bool {
    findings.iter().all(|f| f.optional || f.state == State::Ready)
}

/// The findings as text, one per line, each missing tool followed by its fix.
pub fn report(findings: &[Finding]) -> String {
    let width = findings.iter().map(|f| f.name.len()).max().unwrap_or(0);
    let mut text = String::new();
    for finding in findings {
        let word = match (&finding.state, finding.optional) {
            (State::Ready, _) => "ok",
            (State::Missing { .. }, false) => "missing",
            (State::Missing { .. }, true) => "optional",
        };
        text.push_str(&format!("{word:<8}  {:<width$}  {}\n", finding.name, finding.detail));
        if let State::Missing { fix } = &finding.state {
            text.push_str(&format!("{:<8}  {:<width$}  {fix}\n", "", ""));
        }
    }
    text.push_str(if healthy(findings) {
        "This machine can build an app.\n"
    } else {
        "An app of plain pages needs none of these. One written with ui needs all that are not optional.\n"
    });
    text
}

/// The compiler has no `--version` yet: that it starts is what there is to know.
fn rattle(ask: &mut dyn FnMut(&Ask) -> Answer) -> Finding {
    match ask(&Ask { program: "rattle", args: &["--help"] }) {
        Answer::Absent => missing("Rattle", "not found".into(), "put the Rattle compiler on the path: https://github.com/openrattleorg/rattle says how to get it"),
        _ => ready("Rattle", "the compiler is on the path".into()),
    }
}

fn python(system: System, ask: &mut dyn FnMut(&Ask) -> Answer) -> Finding {
    let names: &[&str] = if system == System::Windows { &["python3", "python", "py"] } else { &["python3"] };
    versioned("Python", names, PYTHON, "install it from https://www.python.org/downloads/ or your system's packages", ask)
}

/// The first of `programs` whose `--version` is `least` or later. When none
/// is, what is wrong with the first one that is there at all.
fn versioned(name: &'static str, programs: &[&str], least: (u32, u32), fix: &str, ask: &mut dyn FnMut(&Ask) -> Answer) -> Finding {
    let mut wrong = None;
    for program in programs {
        let detail = match ask(&Ask { program, args: &["--version"] }) {
            Answer::Said(said) => match version(&said) {
                Some(found) if found >= least => return ready(name, first_line(&said)),
                Some(_) => format!("{} is too old: {}.{} or later is needed", first_line(&said), least.0, least.1),
                None => format!("{program} --version said {:?}, which names no version", first_line(&said)),
            },
            Answer::Failed(said) => format!("{program} does not run: {}", error_line(&said)),
            Answer::Absent => continue,
        };
        wrong.get_or_insert(detail);
    }
    missing(name, wrong.unwrap_or_else(|| "not found".into()), fix)
}

/// Looks where `stack/chrome.py` looks: `CHROME` alone when it is set.
fn browser(system: System, chrome: Option<&str>, ask: &mut dyn FnMut(&Ask) -> Answer) -> Finding {
    let mut programs = Vec::new();
    match chrome {
        Some(path) if !path.is_empty() => programs.push(path),
        _ => {
            if system == System::Mac {
                programs.push("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome");
            }
            programs.extend(["google-chrome", "chromium", "chromium-browser", "chrome"]);
        }
    }
    let found = programs.iter().find_map(|program| match ask(&Ask { program, args: &["--version"] }) {
        Answer::Said(said) => Some(first_line(&said)),
        _ => None,
    });
    let finding = match found {
        Some(said) => ready("Chrome", said),
        None => missing("Chrome", "not found; only the browser tests use it".into(), "install Chrome or Chromium, or set CHROME to its path"),
    };
    Finding { optional: true, ..finding }
}

fn ready(name: &'static str, detail: String) -> Finding {
    Finding { name, detail, state: State::Ready, optional: false }
}

fn missing(name: &'static str, detail: String, fix: &str) -> Finding {
    Finding { name, detail, state: State::Missing { fix: fix.into() }, optional: false }
}

/// The first two numbers of the first word that starts with a digit:
/// `Python 3.14.2` is (3, 14).
fn version(said: &str) -> Option<(u32, u32)> {
    let word = said.split_whitespace().find(|word| word.starts_with(|c: char| c.is_ascii_digit()))?;
    let mut numbers = word.split(|c: char| !c.is_ascii_digit());
    Some((numbers.next()?.parse().ok()?, numbers.next()?.parse().ok()?))
}

fn first_line(said: &str) -> String {
    shown(said.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or(""))
}

/// The line of a failed program that says why: one that starts with `error`,
/// else the first.
fn error_line(said: &str) -> String {
    match said.lines().map(str::trim).find(|line| line.starts_with("error")) {
        Some(line) => shown(line),
        None => first_line(said),
    }
}

/// At most 200 characters, and none that a terminal would obey.
fn shown(line: &str) -> String {
    line.chars().filter(|c| !c.is_control()).take(200).collect()
}
