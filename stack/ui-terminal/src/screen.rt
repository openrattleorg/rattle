//! The terminal itself: the only module that reads or writes it.
//!
//! Owns: `run`, and putting the terminal back as it was, also after a panic.
//! Never absorbs: what an input does (`session`) or the bytes of a frame
//! (`paint`).
//! The terminal's mode is set with the system's `stty`, so there is no
//! `unsafe` here and no binding to a C library. A process that is killed
//! can't clean up: `stty sane` or `reset` repairs the terminal then.

use crate::keys::Decoder;
use crate::paint::{Colors, paint};
use crate::session::Session;
use std::io::{self, IsTerminal, Read, Write};
use std::process::{Command, Stdio};
use std::sync::{Mutex, Once, PoisonError};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};
use ui_state::runtime::{App, Runaway};

/// Its own screen, no wrapping, mouse buttons with SGR numbers, and pastes
/// marked as pastes.
const ENTER: &str = "\x1b[?1049h\x1b[?7l\x1b[?1000h\x1b[?1006h\x1b[?2004h";
const LEAVE: &str = "\x1b[0m\x1b[?2004l\x1b[?1006l\x1b[?1000l\x1b[?7h\x1b[?25h\x1b[?1049l";

/// How often the size is read: there is no signal for it without `unsafe`.
const SIZE_EVERY: Duration = Duration::from_secs(1);

/// The thread that uses the terminal, and the settings to put back.
static HELD: Mutex<Option<(ThreadId, String)>> = Mutex::new(None);
static HOOK: Once = Once::new();

/// Shows `session` in this process's terminal until it is closed.
///
/// `tick` runs before each frame, at least about ten times a second: a place
/// for timers and for messages from other threads. False closes the session.
pub fn run<A: App>(
    session: &mut Session<A>, mut tick: impl FnMut(&mut Session<A>) -> Result<bool, Runaway>,
) -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "standard input and output must be a terminal"));
    }
    let _held = Terminal::take()?;
    let colors = colors(&|name| std::env::var(name).ok());
    let mut decoder = Decoder::new();
    let mut bytes = [0; 4096];
    let mut shown = None;
    let mut measured: Option<Instant> = None;
    let mut empty = 0;
    loop {
        if measured.is_none_or(|at| at.elapsed() >= SIZE_EVERY) {
            let (columns, lines) = size()?;
            session.resize(columns, lines);
            measured = Some(Instant::now());
        }
        if !tick(session).map_err(runaway)? || session.closed() {
            return Ok(());
        }
        let frame = session.frame();
        if shown.as_ref() != Some(&frame) {
            let mut out = io::stdout().lock();
            out.write_all(paint(shown.as_ref(), &frame, colors).as_bytes())?;
            out.flush()?;
            shown = Some(frame);
        }
        let asked = Instant::now();
        let count = match io::stdin().lock().read(&mut bytes) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            read => read?,
        };
        let inputs = if count > 0 {
            empty = 0;
            decoder.feed(&bytes[..count])
        } else {
            // A terminal that is there takes a tenth of a second to say nothing.
            empty = if asked.elapsed() < Duration::from_millis(20) { empty + 1 } else { 0 };
            if empty > 50 {
                return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "the terminal is gone"));
            }
            decoder.quiet()
        };
        for input in inputs {
            session.input(input).map_err(runaway)?;
            if session.closed() {
                return Ok(());
            }
        }
    }
}

fn runaway(_: Runaway) -> io::Error {
    io::Error::other("the app's messages never settled")
}

/// The colors the environment says the terminal has.
pub fn colors(variable: &dyn Fn(&str) -> Option<String>) -> Colors {
    let set = |name| variable(name).filter(|value| !value.is_empty());
    if set("NO_COLOR").is_some() || set("TERM").is_some_and(|term| term == "dumb") {
        Colors::None
    } else if set("COLORTERM").is_some_and(|value| value == "truecolor" || value == "24bit") {
        Colors::Full
    } else {
        Colors::Table
    }
}

fn stty(arguments: &[&str]) -> io::Result<String> {
    let output = Command::new("stty").args(arguments).stdin(Stdio::inherit()).output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!("stty failed: {}", String::from_utf8_lossy(&output.stderr).trim())));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Columns and lines. A terminal that says 0 doesn't know.
fn size() -> io::Result<(usize, usize)> {
    let text = stty(&["size"])?;
    let mut numbers = text.split_whitespace().map(|number| number.parse().unwrap_or(0));
    let (lines, columns) = (numbers.next().unwrap_or(0), numbers.next().unwrap_or(0));
    Ok((if columns == 0 { 80 } else { columns }, if lines == 0 { 24 } else { lines }))
}

struct Terminal;

impl Terminal {
    fn take() -> io::Result<Terminal> {
        let saved = stty(&["-g"])?;
        {
            let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
            if held.is_some() {
                return Err(io::Error::new(io::ErrorKind::ResourceBusy, "a session already uses the terminal"));
            }
            *held = Some((thread::current().id(), saved));
        }
        // From here on, dropping it puts everything back.
        let terminal = Terminal;
        HOOK.call_once(|| {
            let before = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |panic| {
                // First, so that the message can be read.
                release(true);
                before(panic);
            }));
        });
        // A read ends after a tenth of a second with nothing.
        stty(&["raw", "-echo", "min", "0", "time", "1"])?;
        let mut out = io::stdout().lock();
        out.write_all(ENTER.as_bytes())?;
        out.flush()?;
        Ok(terminal)
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        release(false);
    }
}

/// Puts the terminal back, once. A panic on another thread leaves it alone.
fn release(own_only: bool) {
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    if own_only && held.as_ref().is_some_and(|(owner, _)| *owner != thread::current().id()) {
        return;
    }
    if let Some((_, saved)) = held.take() {
        let mut out = io::stdout();
        // Nothing more can be done if the terminal is gone.
        let _ = out.write_all(LEAVE.as_bytes()).and_then(|()| out.flush());
        let _ = stty(&[&saved]);
    }
}
