//! The system's own panels for opening and saving a file (issue 1160), as plugins of `native`.
//!
//! `native::call` shows the panel and returns; when the user is done, the app gets an event with the name it gave,
//! on its root element, and `paths` reads what they chose. Choosing a path opens, reads or writes nothing: that is
//! the app's.
//!
//! Owns what a panel is asked for and the event that answers it. Never absorbs the panel itself, which is
//! `foreign::panel`. There are real panels on macOS.

use crate::native::{Permission, Plugin};
use crate::windows::{Window, this};
use json::Value;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use ui_state::events::Event;

/// Asks the user for a file that is there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenFile {
    event: String,
    message: String,
    extensions: Vec<String>,
    folders: bool,
    many: bool,
}

impl OpenFile {
    /// The answer comes as this event: `data-on-opened` for `opened`, on the app's root element.
    pub fn new(event: &str) -> Self {
        Self { event: event.to_owned(), message: String::new(), extensions: Vec::new(), folders: false, many: false }
    }

    /// A line at the top of the panel.
    pub fn message(mut self, message: &str) -> Self {
        self.message = message.to_owned();
        self
    }

    /// Only files whose name ends in one of these, such as `png`; every file if there are none.
    pub fn extensions(mut self, extensions: &[&str]) -> Self {
        self.extensions = clean(extensions);
        self
    }

    /// A folder instead of a file.
    pub fn folders(mut self) -> Self {
        self.folders = true;
        self
    }

    /// As many as the user likes.
    pub fn many(mut self) -> Self {
        self.many = true;
        self
    }
}

/// Asks the user where to save a file. The system asks before it lets them take the name of one that is there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveFile {
    event: String,
    message: String,
    extensions: Vec<String>,
    name: String,
}

impl SaveFile {
    /// `event` is as for `OpenFile`. `name` is what the panel suggests, such as `Untitled.txt`.
    pub fn new(event: &str, name: &str) -> Self {
        Self { event: event.to_owned(), message: String::new(), extensions: Vec::new(), name: name.to_owned() }
    }

    /// A line at the top of the panel.
    pub fn message(mut self, message: &str) -> Self {
        self.message = message.to_owned();
        self
    }

    /// The endings the name may have. The system adds the first to a name with none of them.
    pub fn extensions(mut self, extensions: &[&str]) -> Self {
        self.extensions = clean(extensions);
        self
    }
}

/// `.png` means `png`, and an empty one means nothing.
fn clean(extensions: &[&str]) -> Vec<String> {
    let bare = extensions.iter().map(|extension| extension.trim_start_matches('.'));
    bare.filter(|extension| !extension.is_empty()).map(str::to_owned).collect()
}

/// Why there is no panel, and will be no event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotShown {
    /// Linux only at present. File panels are unavailable on this system.
    Unsupported,
    /// Not called from an app in a window, or this system has no panels here yet.
    NoWindow,
    /// The user has not answered the panel before it.
    AlreadyOpen,
    /// Not a name that an app can give an event of its own: `click` is the browser's, and `Opened` has a capital.
    BadEvent,
}

impl std::fmt::Display for NotShown {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Unsupported => "this desktop has no file panels yet",
            Self::NoWindow => "no window is open to show a panel over",
            Self::AlreadyOpen => "another panel is open",
            Self::BadEvent => "this is not a name for an event of the app",
        })
    }
}

impl std::error::Error for NotShown {}

impl Plugin for OpenFile {
    type Answer = Result<(), NotShown>;
    const NEEDS: &'static [Permission] = &[];

    fn run(self) -> Self::Answer {
        show(&self.event, |window, answer| {
            #[cfg(target_os = "macos")]
            return system(window, foreign::panel::Kind::Open { folders: self.folders, many: self.many }, &self.message, &self.extensions, answer);
            #[cfg(not(target_os = "macos"))]
            {
                _ = (&self.message, &self.extensions, self.folders, self.many, window, answer);
                Err(no_panel())
            }
        })
    }
}

impl Plugin for SaveFile {
    type Answer = Result<(), NotShown>;
    const NEEDS: &'static [Permission] = &[];

    fn run(self) -> Self::Answer {
        show(&self.event, |window, answer| {
            #[cfg(target_os = "macos")]
            return system(window, foreign::panel::Kind::Save { name: &self.name }, &self.message, &self.extensions, answer);
            #[cfg(not(target_os = "macos"))]
            {
                _ = (&self.message, &self.extensions, &self.name, window, answer);
                Err(no_panel())
            }
        })
    }
}

#[cfg(not(target_os = "macos"))]
fn no_panel() -> NotShown {
    #[cfg(target_os = "linux")]
    if crate::webview::running() {
        return NotShown::Unsupported;
    }
    NotShown::NoWindow
}

type Answer = Box<dyn FnOnce(Vec<String>)>;
type Double = Rc<dyn Fn(&str) -> Vec<PathBuf>>;

thread_local! {
    static DOUBLE: RefCell<Option<Double>> = const { RefCell::new(None) };
}

/// For a test of an app: from now on no panel is shown on this thread, and `user` gets the event's name and gives
/// the paths, none to cancel. Everything after that is as with a real panel.
pub fn answer_with(user: impl Fn(&str) -> Vec<PathBuf> + 'static) {
    DOUBLE.set(Some(Rc::new(user)));
}

fn show(event: &str, system: impl FnOnce(Window, Answer) -> Result<(), NotShown>) -> Result<(), NotShown> {
    if !ui_web::emit::is_event_name(event) || ui_web::DELIVERED.contains(&event) {
        return Err(NotShown::BadEvent);
    }
    match DOUBLE.with_borrow(Option::clone) {
        Some(user) => {
            let paths: Vec<_> = user(event).iter().map(|path| path.to_string_lossy().into_owned()).collect();
            this().ok_or(NotShown::NoWindow)?.run_script(script(event, paths));
            Ok(())
        }
        None => {
            let (window, event) = (this().ok_or(NotShown::NoWindow)?, event.to_owned());
            system(window, Box::new(move |paths| deliver(window, &script(&event, paths))))
        }
    }
}

#[cfg(target_os = "macos")]
fn system(window: Window, kind: foreign::panel::Kind<'_>, message: &str, extensions: &[String], answer: Answer) -> Result<(), NotShown> {
    foreign::panel::show(window.id(), &foreign::panel::Panel { kind, message, extensions }, answer).map_err(|error| match error {
        foreign::panel::NotShown::NoWindow => NotShown::NoWindow,
        foreign::panel::NotShown::AlreadyOpen => NotShown::AlreadyOpen,
    })
}

/// Runs `script` in the page of the window that asked. Its app is not running now, so nothing would take a `Want`.
/// A window that is gone has nobody to tell.
fn deliver(window: Window, script: &str) {
    #[cfg(target_os = "macos")]
    crate::webview::evaluate(window.id(), script);
    #[cfg(not(target_os = "macos"))]
    let _ = (window, script);
}

/// Closes the panel that `window` has open, without an answer: its page starts again, with a new app that did not ask.
pub(crate) fn dismiss(window: u64) {
    #[cfg(target_os = "macos")]
    foreign::panel::dismiss(window);
    #[cfg(not(target_os = "macos"))]
    let _ = window;
}

/// What tells the page of the answer; `desktop.js` has the function. `event` is a checked name.
pub(crate) fn script(event: &str, paths: Vec<String>) -> String {
    let paths = Value::Array(paths.into_iter().map(Value::String).collect());
    // Not there while the window is between two pages.
    format!("globalThis.__app?.(\"{event}\", {})", json::encode(&paths))
}

/// The paths in the event that answers a panel; empty when the user cancelled. `None` for an event with anything
/// else in it.
pub fn paths(event: &Event<'_>) -> Option<Vec<PathBuf>> {
    let Event::Custom { detail, .. } = event else { return None };
    let Ok(Value::Array(paths)) = json::decode(detail) else { return None };
    paths.iter().map(|path| path.as_str().map(PathBuf::from)).collect()
}
