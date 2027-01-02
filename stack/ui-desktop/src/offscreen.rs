//! An app drawn into memory that a host program owns, with the mouse and the keys coming from the host (issue 346):
//! a menu or a tool panel inside a game, for instance.
//!
//! Owns `Offscreen`, `Key`, which key each character is, and the order of the input. Never absorbs a call to the system, which
//! `foreign::webview::offscreen` makes, nor what the page is answered, which is `crate::host`.

// macOS and Linux deliver input. Its order and keys are tested everywhere.
#![cfg_attr(not(any(target_os = "macos", target_os = "linux")), allow(dead_code))]

use crate::{Config, Error};
use std::collections::VecDeque;
use ui_state::runtime::App;

/// A key that writes no character of its own; `Offscreen::text` writes the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Enter,
    Tab,
    Backspace,
    Escape,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
}

impl Key {
    /// What macOS says that the key writes, and its place on the keyboard.
    pub(crate) fn event(self) -> (char, u16) {
        match self {
            Self::Enter => ('\r', 36),
            Self::Tab => ('\t', 48),
            Self::Backspace => ('\u{7f}', 51),
            Self::Escape => ('\u{1b}', 53),
            Self::Delete => ('\u{f728}', 117),
            Self::Left => ('\u{f702}', 123),
            Self::Right => ('\u{f703}', 124),
            Self::Up => ('\u{f700}', 126),
            Self::Down => ('\u{f701}', 125),
            Self::Home => ('\u{f729}', 115),
            Self::End => ('\u{f72b}', 119),
            Self::PageUp => ('\u{f72c}', 116),
            Self::PageDown => ('\u{f72d}', 121),
        }
    }
}

/// The keys that write `text`. A new line is Enter and a tab is Tab; no other control character is a key, nor is one
/// of those that macOS keeps for the arrows and their like.
pub(crate) fn keys(text: &str) -> impl Iterator<Item = (char, u16)> {
    // On no keyboard, so the page is told that it doesn't know which key it was.
    const NOWHERE: u16 = 0xff;
    let mut after_return = false;
    text.chars().filter_map(move |c| {
        let second = std::mem::replace(&mut after_return, c == '\r') && c == '\n';
        match c {
            '\n' if second => None,
            '\n' | '\r' => Some(Key::Enter.event()),
            '\t' => Some(Key::Tab.event()),
            '\u{f700}'..='\u{f8ff}' => None,
            _ if c.is_control() => None,
            _ => Some((c, NOWHERE)),
        }
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Input {
    Move(f64, f64),
    Press(f64, f64),
    Release(f64, f64),
    Key(char, u16),
}

/// The input on its way to the page, in order. WebKit gives the page one mouse event at a time and the keys beside
/// them, so a key sent right after a click would come before it, when the field does not have the focus yet. So a
/// change from the mouse to the keys, or back, waits until what was sent has been answered. A picture asked for
/// after an event is drawn after it, so each picture that arrives stands for one answer.
#[derive(Default)]
pub(crate) struct Line {
    waiting: VecDeque<Input>,
    /// The last one sent.
    last: Option<Input>,
    /// How many of those sent may be without an answer.
    open: usize,
}

impl Line {
    pub(crate) fn push(&mut self, input: Input) {
        self.waiting.push_back(input);
    }

    /// The next one, if it can go now.
    pub(crate) fn next(&mut self) -> Option<Input> {
        let is_key = |input: &Input| matches!(input, Input::Key(..));
        let next = *self.waiting.front()?;
        if self.open > 0 && self.last.is_some_and(|last| is_key(&last) != is_key(&next)) {
            return None;
        }
        self.open = match (self.last, next) {
            // Moves in a row wait as one, behind the one that the page has.
            (Some(Input::Move(..)), Input::Move(..)) => self.open.max(2),
            (_, Input::Key(..)) => self.open + 2, // down and up
            _ => self.open + 1,
        };
        self.last = Some(next);
        self.waiting.pop_front()
    }

    pub(crate) fn drawn(&mut self) {
        self.open = self.open.saturating_sub(1);
    }
}

/// How far the page is.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Loading,
    Ready,
    Failed,
}

/// A running app with no window. The host calls `render` for each picture it wants to show, and passes on the mouse
/// and the keys that are the app's. Dropping it stops the app. One of the app's own handlers must not
/// drop it: that panics.
///
/// The app runs only while the host waits in `render`, or runs the main thread's run loop itself. The input reaches
/// it in the order it was given, some of it only after a few more calls of `render`. So what a click changes is in
/// one of the next pictures, not always in the first.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub struct Offscreen {
    view: crate::webview::offscreen::Offscreen,
    page: std::rc::Rc<std::cell::Cell<Page>>,
    line: Line,
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
impl Offscreen {
    /// Starts `A` with nothing on the screen, whatever `Config::visible` says, one pixel for each point of
    /// `Config::size`. Only from the main thread, and while no window and no other `Offscreen` is open. The host's own
    /// windows, menu and event loop stay as they are. A window that the app opens stays off the screen.
    pub fn open<A: App + 'static>(config: &Config, state: impl Fn() -> A::State + 'static) -> Result<Self, Error> {
        use crate::webview;
        let config = crate::told_when_ready(config);
        let host = crate::host::Host::new::<A>(&config, state);
        let program = crate::Program(crate::windows::Windows::new(&config, host));
        let page = std::rc::Rc::new(std::cell::Cell::new(Page::Loading));
        let now = page.clone();
        let told = move |_, ready| now.set(if ready { Page::Ready } else { Page::Failed });
        let first = program.0.first();
        let program = Box::new(crate::Told { program, first, told });
        let app = crate::app(&config);
        #[cfg(target_os = "macos")]
        let view = webview::offscreen::Offscreen::open(&app, config.size, config.see_through, program);
        #[cfg(target_os = "linux")]
        let view = webview::offscreen::Offscreen::open(&app, config.size, program);
        Ok(Self { view: view.map_err(crate::error)?, page, line: Line::default() })
    }

    /// The width and height in pixels.
    pub fn size(&self) -> (usize, usize) {
        self.view.size()
    }

    /// `false` once the app called `quit` or closed its window; then there are no more pictures, and the host drops this.
    pub fn is_open(&self) -> bool {
        self.view.is_open()
    }

    /// Writes what the app looks like now over `rgba`, the host's own memory: four bytes for each pixel (red, green,
    /// blue and opacity, in sRGB), from the top left, row by row. The first call waits until the app has drawn itself
    /// and its images and fonts are there. With `Config::see_through` the colours are already multiplied by the opacity,
    /// so the host shows `panel + picture * (1 - opacity)`.
    ///
    /// `Err(NoPicture)` leaves `rgba` as it was: it has another length, the app quit or could not start, the page
    /// gave no answer for 10 seconds, or one of the app's own handlers called this.
    pub fn render(&mut self, rgba: &mut [u8]) -> Result<(), Error> {
        self.drawn(|view| view.draw(rgba))
    }

    /// As `render`, into memory that the graphics card reads too: the `IOSurface` of the host with this number
    /// (`IOSurfaceGetID`). A Metal texture that the host made from it then shows the app, with nothing to copy.
    ///
    /// The surface has the panel's `size`, and `BGRA` or `RGBA` pixels with eight bits for each colour; any other is
    /// `Err(NoSurface)` and stays as it was. The card should not be reading it meanwhile, so a host that is still
    /// showing the last picture gives a second surface, and takes turns. On Linux every surface is `Err(NoSurface)`.
    pub fn render_to(&mut self, surface: u32) -> Result<(), Error> {
        #[cfg(target_os = "macos")]
        return self.drawn(|view| view.draw_to(surface));
        #[cfg(target_os = "linux")]
        {
            let _ = surface;
            Err(Error::NoSurface)
        }
    }

    /// Waits until the app has drawn itself, has its picture taken by `draw`, and passes on what was said meanwhile.
    fn drawn(
        &mut self, draw: impl FnOnce(&mut crate::webview::offscreen::Offscreen) -> Result<(), crate::webview::Error>,
    ) -> Result<(), Error> {
        let settled = self.view.wait(&|| self.page.get() != Page::Loading || !self.view.is_open());
        if !settled || self.page.get() != Page::Ready {
            return Err(Error::NoPicture);
        }
        draw(&mut self.view).map_err(crate::error)?;
        self.line.drawn();
        self.pass_on();
        Ok(())
    }

    /// The mouse is now at `x` from the left and `y` from the top, also outside. A drag while the button is down.
    pub fn move_to(&mut self, x: f64, y: f64) {
        self.send(Input::Move(x, y));
    }

    /// The main mouse button goes down.
    pub fn press(&mut self, x: f64, y: f64) {
        self.send(Input::Press(x, y));
    }

    /// The main mouse button comes up. On GTK, if this position is unusable during a press,
    /// release is delivered at the last accepted position.
    pub fn release(&mut self, x: f64, y: f64) {
        self.send(Input::Release(x, y));
    }

    /// `press` and `release`.
    pub fn click(&mut self, x: f64, y: f64) {
        self.press(x, y);
        self.release(x, y);
    }

    /// Types `text`, one key for each character, to whatever has the focus.
    pub fn text(&mut self, text: &str) {
        keys(text).for_each(|(character, code)| self.send(Input::Key(character, code)));
    }

    pub fn key(&mut self, key: Key) {
        let (character, code) = key.event();
        self.send(Input::Key(character, code));
    }

    fn send(&mut self, input: Input) {
        self.line.push(input);
        self.pass_on();
    }

    fn pass_on(&mut self) {
        while let Some(input) = self.line.next() {
            match input {
                Input::Move(x, y) => self.view.move_to(x, y),
                Input::Press(x, y) => self.view.press(x, y),
                Input::Release(x, y) => self.view.release(x, y),
                Input::Key(character, code) => self.view.key(character.encode_utf8(&mut [0; 4]), code),
            }
        }
    }
}

/// No renderer here yet, so there is never one: `open` always answers `Err(Error::Unsupported)`.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub struct Offscreen(std::convert::Infallible);

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
impl Offscreen {
    pub fn open<A: App + 'static>(_: &Config, _: impl Fn() -> A::State + 'static) -> Result<Self, Error> {
        Err(Error::Unsupported)
    }

    pub fn size(&self) -> (usize, usize) {
        match self.0 {}
    }

    pub fn is_open(&self) -> bool {
        match self.0 {}
    }

    pub fn render(&mut self, _: &mut [u8]) -> Result<(), Error> {
        match self.0 {}
    }

    /// As on macOS, for a panel that this system can't open.
    pub fn render_to(&mut self, _: u32) -> Result<(), Error> {
        match self.0 {}
    }

    pub fn move_to(&mut self, _: f64, _: f64) {
        match self.0 {}
    }

    pub fn press(&mut self, _: f64, _: f64) {
        match self.0 {}
    }

    pub fn release(&mut self, _: f64, _: f64) {
        match self.0 {}
    }

    pub fn click(&mut self, _: f64, _: f64) {
        match self.0 {}
    }

    pub fn text(&mut self, _: &str) {
        match self.0 {}
    }

    pub fn key(&mut self, _: Key) {
        match self.0 {}
    }
}
