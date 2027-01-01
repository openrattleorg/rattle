//! The program's windows: which are open, which opened which, and what an app asks of them.
//!
//! Owns `Window`, `WindowEvent`, the list of open windows, each with its own app (`host`), and whose the menus
//! and shortcuts are. Pure apart from the apps: what is to be done to a real window is an `Act`, which `crate::run`
//! hands to the system. Never absorbs what a window loads, which is `host`, what a menu holds, which is `menu`, or
//! what keys a shortcut has, which is `shortcuts`.
//!
//! What happens to a window reaches its app as an event on the app's root element, like the answer of a script:
//! `data-on-window-resize` names the handler, and `WindowEvent::read` reads what it gets.

use crate::host::{Answer, Host, PAGE};
use crate::menu::{Menu, Tray};
use crate::shortcuts::{Keys, Refusal};
use crate::{Config, Error, points};
use json::Value;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use ui_state::events::Event;
use ui_state::runtime::App;
use ui_state::window::ColorScheme;

/// What an app asked for, in order. It is done once the event being handled is answered.
pub(crate) enum Want {
    Open { window: u64, opener: u64, config: Box<Config>, host: Host },
    Do(u64, Act),
    Tell { window: u64, from: u64, text: String },
    Bar { window: u64, menus: Vec<Menu> },
    Tray { window: u64, tray: Option<Tray> },
    Popup { window: u64, menu: Menu },
    Choose(String),
    Hold { window: u64, name: String, keys: Keys },
    LetGo { window: u64, name: String },
    Press { window: u64, name: String },
}

thread_local! {
    static WANTED: RefCell<Vec<Want>> = const { RefCell::new(Vec::new()) };
    /// The window whose app runs now.
    static CURRENT: Cell<Option<u64>> = const { Cell::new(None) };
    static LAST: Cell<u64> = const { Cell::new(0) };
}

pub(crate) fn want(what: Want) {
    WANTED.with_borrow_mut(|wanted| wanted.push(what));
}

/// A number no window of this thread had before.
fn number() -> u64 {
    LAST.set(LAST.get() + 1);
    LAST.get()
}

/// A window of this program. What it is told to do happens once the event being handled is answered, in the
/// order it was asked. A window that is closed by then is left alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Window(pub(crate) u64);

/// Opens a second window with an app of its own, from a handler of an app that runs in one. Each window has its
/// own state; `Window::send` takes text from one to another. The other settings of `config` are as for `run`,
/// except that the program's menu keeps the title it has.
pub fn open<A: App + 'static>(config: &Config, state: impl Fn() -> A::State + 'static) -> Result<Window, Error> {
    let opener = CURRENT.get().ok_or(Error::NotRunning)?;
    let window = number();
    want(Want::Open { window, opener, config: Box::new(config.clone()), host: Host::new::<A>(config, state) });
    Ok(Window(window))
}

/// The window whose app is running, `None` outside of one.
pub fn this() -> Option<Window> {
    CURRENT.get().map(Window)
}

struct Current {
    previous: Option<u64>,
    pending: Option<usize>,
}

impl Drop for Current {
    fn drop(&mut self) {
        CURRENT.set(self.previous);
        if let Some(pending) = self.pending {
            // A handler that did not return has no answer to commit its requests.
            let discarded = WANTED.with_borrow_mut(|wanted| {
                let keep = pending.min(wanted.len());
                wanted.split_off(keep)
            });
            drop(discarded);
        }
    }
}

impl Window {
    /// The number the system's calls know it by.
    pub(crate) fn id(self) -> u64 {
        self.0
    }

    /// Runs `script` in its page, once the event being handled is answered.
    pub(crate) fn run_script(self, script: String) {
        self.act(Act::Script(script));
    }

    fn act(self, act: Act) {
        want(Want::Do(self.0, act));
    }

    pub fn set_title(self, title: &str) {
        self.act(Act::Title(title.to_owned()));
    }

    /// The size of the page in points, with the same limits as `Config::size`.
    pub fn set_size(self, width: f64, height: f64) {
        let (width, height) = points(width, height);
        self.act(Act::Size(width, height));
    }

    /// Puts the top left corner this far from the top left of the main screen, in points. A place that is not
    /// a finite number changes nothing, and one further than 16,384 is brought back to that.
    pub fn set_position(self, x: f64, y: f64) {
        if x.is_finite() && y.is_finite() {
            self.act(Act::Position(x, y));
        }
    }

    /// Shows the page larger or smaller: 1 is its own size. Kept between a tenth and ten; what is not a number
    /// changes nothing. On macOS 10.15 it does nothing.
    pub fn set_zoom(self, zoom: f64) {
        if !zoom.is_nan() {
            self.act(Act::Zoom(zoom.clamp(0.1, 10.0)));
        }
    }

    /// Shows the window and its page dark or light whatever the user's system is, or as the system is with `None`. In a
    /// picture and in an `Offscreen`, `None` is light.
    pub fn set_color_scheme(self, scheme: Option<ColorScheme>) {
        self.act(Act::Dark(scheme.map(|scheme| scheme == ColorScheme::Dark)));
    }

    /// Keeps the window in front of every other program's.
    pub fn set_on_top(self, on_top: bool) {
        self.act(Act::OnTop(on_top));
    }

    pub fn set_full_screen(self, full_screen: bool) {
        self.act(Act::FullScreen(full_screen));
    }

    pub fn set_minimized(self, minimized: bool) {
        self.act(Act::Minimized(minimized));
    }

    /// Brings the window to the front and gives it the keyboard.
    pub fn focus(self) {
        self.act(Act::Focus);
    }

    /// Closes the window. Its app is not asked: `WindowEvent::CloseAsked` is for the user's own request.
    pub fn close(self) {
        self.act(Act::Close);
    }

    /// Does what the window's close button does: `WindowEvent::CloseAsked` first, and its app may refuse. For the
    /// button of a page that draws its own.
    pub fn ask_to_close(self) {
        self.act(Act::AskToClose);
    }

    /// Hands `text` to the app in this window, as `WindowEvent::Message` on `data-on-window-message`.
    pub fn send(self, text: &str) {
        want(Want::Tell { window: self.0, from: CURRENT.get().unwrap_or_default(), text: text.to_owned() });
    }
}

/// What happened to the window an app runs in, or to one that it opened.
#[derive(Debug, Clone, PartialEq)]
pub enum WindowEvent {
    /// `data-on-window-resize`: the new size of the page.
    Resized { width: f64, height: f64 },
    /// `data-on-window-change`: the size of the page, dark or light, or the wish for less motion is another one now.
    /// `environment` says how they are.
    Changed,
    /// `data-on-window-move`: the new place, as in `Window::set_position`.
    Moved { x: f64, y: f64 },
    /// `data-on-window-focus`: it has the keyboard now.
    Focused,
    /// `data-on-window-blur`
    Blurred,
    /// `data-on-window-close`: the user wants to close it, and it closes unless the handler calls
    /// `Control::prevent_default`.
    CloseAsked,
    /// `data-on-window-closed`: this window, which the app opened, is gone, and its state is dropped.
    Closed { window: Window },
    /// `data-on-window-message`: another window's app called `Window::send`.
    Message { from: Window, text: String },
    /// `data-on-menu`: the user chose the item with this name, in a menu this app set or showed.
    Menu { item: String },
    /// `data-on-shortcut`: the user pressed the keys this app registered under this name.
    Shortcut { name: String },
    /// `data-on-shortcut-refused`: they do not work, and the app holds nothing under this name.
    ShortcutRefused { name: String, why: Refusal },
}

impl WindowEvent {
    /// The window event in what a handler got, `None` for any other event.
    pub fn read(event: &Event<'_>) -> Option<Self> {
        let Event::Custom { name, detail } = event else { return None };
        let detail = json::decode(detail).ok()?;
        let number = |key| detail.get(key).and_then(Value::as_f64);
        let window = |key| number(key).map(|n| Window(n as u64));
        let text = |key| detail.get(key).and_then(Value::as_str).map(str::to_owned);
        Some(match *name {
            "window-resize" => Self::Resized { width: number("width")?, height: number("height")? },
            "window-move" => Self::Moved { x: number("x")?, y: number("y")? },
            "window-change" => Self::Changed,
            "window-focus" => Self::Focused,
            "window-blur" => Self::Blurred,
            "window-close" => Self::CloseAsked,
            "window-closed" => Self::Closed { window: window("window")? },
            "window-message" => Self::Message { from: window("from")?, text: text("text")? },
            "menu" => Self::Menu { item: text("item")? },
            "shortcut" => Self::Shortcut { name: text("name")? },
            "shortcut-refused" => {
                let why = match text("why")?.as_str() {
                    "taken" => Refusal::Taken,
                    "no-key" => Refusal::NoKey,
                    _ => Refusal::Failed,
                };
                Self::ShortcutRefused { name: text("name")?, why }
            }
            _ => return None,
        })
    }
}

/// What the system is to do to a real window.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// Open it, in front of the window `above` and moving with that one if there is one.
    Open { config: Box<Config>, above: Option<u64> },
    Title(String),
    Size(f64, f64),
    Position(f64, f64),
    Zoom(f64),
    /// Dark or light, or as the system is.
    Dark(Option<bool>),
    OnTop(bool),
    FullScreen(bool),
    Minimized(bool),
    Focus,
    /// Run this in the page.
    Script(String),
    /// What a click on its close button does.
    AskToClose,
    Close,
    Popup(Menu),
    /// This and those below are the program's, whatever the window.
    Bar(Vec<Menu>),
    Tray(Option<Tray>),
    /// Choose the item with this number, as the user would.
    Choose(u64),
    /// Have these keys come back as `Windows::pressed` with this number, whatever program is in front.
    Hold(u64, Keys),
    LetGo(u64),
    /// Do what a press of the keys with this number does.
    Press(u64),
}

/// What the system says about a real window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Happened {
    Resized(f64, f64),
    Moved(f64, f64),
    Focused,
    Blurred,
    /// The user wants to close it. It stays open until `Act::Close`.
    CloseAsked,
    Closed,
}

struct Opened {
    window: u64,
    opener: Option<u64>,
    /// Closes with its opener.
    child: bool,
    host: Host,
    #[cfg(target_os = "linux")]
    media: Option<crate::native::MediaHandler>,
    /// What to run in the page once its app has started, `None` from then on.
    waiting: Option<Vec<String>>,
    /// The page was asked whether the window may close and has not answered.
    asked: bool,
}

/// Where a menu is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Bar,
    Tray,
    Pointer,
}

/// An item that can be chosen now.
struct Shown {
    place: Place,
    number: u64,
    /// Whose app hears of it.
    window: u64,
    name: String,
}

/// A shortcut that an app holds, or asked for.
struct Held {
    number: u64,
    window: u64,
    name: String,
    keys: Keys,
}

/// The windows that are open, and what is still to be done to them.
pub struct Windows {
    open: Vec<Opened>,
    /// Which app's menus are in the bar, and its tray.
    bar: Option<(u64, Vec<Menu>)>,
    tray: Option<(u64, Tray)>,
    shown: Vec<Shown>,
    held: Vec<Held>,
    acts: VecDeque<(u64, Act)>,
}

impl Windows {
    /// The first window.
    pub fn new(config: &Config, host: Host) -> Self {
        let (open, shown, held, acts) = Default::default();
        let mut windows = Self { open, bar: None, tray: None, shown, held, acts };
        let first = number();
        windows.acts.push_back((first, Act::Bar(vec![Menu::edit(), Menu::window()])));
        windows.add(first, None, Box::new(config.clone()), host);
        windows
    }

    /// Identifies the initial page whose readiness controls offscreen rendering.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn first(&self) -> u64 {
        self.open[0].window
    }

    fn add(&mut self, window: u64, opener: Option<u64>, config: Box<Config>, host: Host) {
        let (child, position) = (config.child && opener.is_some(), config.position);
        let above = opener.filter(|_| child);
        self.open.push(Opened {
            window, opener, child, host, waiting: Some(Vec::new()), asked: false,
            #[cfg(target_os = "linux")]
            media: config.media.clone(),
        });
        self.acts.push_back((window, Act::Open { config, above }));
        if let Some((x, y)) = position {
            self.acts.push_back((window, Act::Position(x, y)));
        }
    }

    fn find(&mut self, window: u64) -> Option<&mut Opened> {
        self.open.iter_mut().find(|open| open.window == window)
    }

    /// Looks up whether this window registered a media request handler.
    #[cfg(target_os = "linux")]
    pub(crate) fn capture_enabled(&self, window: u64) -> bool {
        self.open.iter().any(|open| open.window == window && open.media.is_some())
    }

    /// Calls the owning window's handler and collects any window actions it queues.
    #[cfg(target_os = "linux")]
    pub(crate) fn media_requested(&mut self, window: u64, number: usize, devices: crate::webview::media::Devices) {
        let request = crate::native::MediaRequest::new(number, devices);
        let Some(handler) = self.find(window).and_then(|open| open.media.clone()) else { return };
        let mut before = Current {
            previous: CURRENT.replace(Some(window)),
            pending: Some(WANTED.with_borrow(|wanted| wanted.len())),
        };
        (handler.0)(Window(window), request);
        before.pending = None;
        drop(before);
        self.collect();
    }

    /// Reports that this backend has no desktop media request handler.
    #[cfg(any(target_os = "macos", windows))]
    pub(crate) fn capture_enabled(&self, _: u64) -> bool { false }

    /// Accepts the shared callback signature on backends with no media requests.
    #[cfg(any(target_os = "macos", windows))]
    pub(crate) fn media_requested(&mut self, _: u64, _: usize, _: crate::webview::media::Devices) {}

    /// The answer to one request of the page in `window`.
    pub fn answer(&mut self, window: u64, method: &str, url: &str, body: &[u8]) -> Answer {
        let call = url
            .strip_prefix(PAGE)
            .map(|path| path.split(['?', '#']).next().unwrap_or(path))
            .and_then(|path| path.strip_prefix("__app/"))
            .filter(|_| method == "POST");
        let Some(open) = self.find(window) else { return Answer::empty(404) };
        match call {
            // The page's answer to `CloseAsked`.
            Some("close") => {
                self.acts.push_back((window, Act::Close));
                return Answer::empty(200);
            }
            Some("keep") => {
                open.asked = false;
                return Answer::empty(200);
            }
            _ => {}
        }
        if call == Some("start") {
            crate::dialog::dismiss(window);
        }
        let mut before = Current {
            previous: CURRENT.replace(Some(window)),
            pending: Some(WANTED.with_borrow(|wanted| wanted.len())),
        };
        let answer = open.host.answer(method, url, body);
        before.pending = None;
        drop(before);
        if call == Some("start") && answer.status == 200 {
            open.asked = false;
            let waiting = open.waiting.take().unwrap_or_default();
            self.acts.extend(waiting.into_iter().map(|script| (window, Act::Script(script))));
        }
        self.collect();
        answer
    }

    /// Takes what the apps asked for.
    fn collect(&mut self) {
        for wanted in WANTED.take() {
            match wanted {
                Want::Open { window, opener, config, host } => self.add(window, Some(opener), config, host),
                Want::Do(window, act) => self.acts.push_back((window, act)),
                Want::Bar { window, menus } => self.set_bar(window, menus),
                Want::Tray { window, tray } => self.set_tray(window, tray),
                Want::Popup { window, mut menu } => {
                    self.show(Place::Pointer, window, std::slice::from_mut(&mut menu));
                    self.acts.push_back((window, Act::Popup(menu)));
                }
                Want::Choose(name) => {
                    let places = [Place::Bar, Place::Tray].into_iter();
                    let mut found = places.filter_map(|place| {
                        self.shown.iter().find(|shown| shown.place == place && shown.name == name)
                    });
                    if let Some(shown) = found.next() {
                        self.acts.push_back((shown.window, Act::Choose(shown.number)));
                    }
                }
                Want::Hold { window, name, keys } => {
                    if self.held(window, &name).is_none_or(|held| held.keys != keys) {
                        self.let_go(|held| held.window == window && held.name == name);
                        let number = number();
                        self.held.push(Held { number, window, name, keys });
                        self.acts.push_back((window, Act::Hold(number, keys)));
                    }
                }
                Want::LetGo { window, name } => self.let_go(|held| held.window == window && held.name == name),
                Want::Press { window, name } => {
                    if let Some(held) = self.held(window, &name) {
                        self.acts.push_back((window, Act::Press(held.number)));
                    }
                }
                Want::Tell { window, from, text } => {
                    let from = Value::Number(from as f64);
                    self.tell(window, "window-message", vec![("from", from), ("text", Value::String(text))], false);
                }
            }
        }
    }

    /// Numbers the items of `menus`, which take the place of those that were in `place`. A number is never used again,
    /// so a click on a menu that is gone by then does nothing.
    fn show(&mut self, place: Place, window: u64, menus: &mut [Menu]) {
        self.shown.retain(|shown| shown.place != place);
        for menu in menus {
            menu.items(&mut |item| {
                item.number = number();
                self.shown.push(Shown { place, number: item.number, window, name: item.name.clone() });
            });
        }
    }

    fn set_bar(&mut self, window: u64, mut menus: Vec<Menu>) {
        let new = Some((window, menus.clone()));
        if self.bar != new {
            self.bar = new;
            self.show(Place::Bar, window, &mut menus);
            self.acts.push_back((window, Act::Bar(menus)));
        }
    }

    fn set_tray(&mut self, window: u64, mut tray: Option<Tray>) {
        let new = tray.clone().map(|tray| (window, tray));
        if self.tray != new {
            self.tray = new;
            self.show(Place::Tray, window, tray.as_mut().map(|tray| &mut tray.menu).map_or(&mut [], std::slice::from_mut));
            self.acts.push_back((window, Act::Tray(tray)));
        }
    }

    /// The user chose the item with this number.
    pub fn chosen(&mut self, number: u64) {
        if let Some(shown) = self.shown.iter().find(|shown| shown.number == number) {
            let (window, item) = (shown.window, Value::String(shown.name.clone()));
            self.tell(window, "menu", vec![("item", item)], false);
        }
    }

    fn held(&self, window: u64, name: &str) -> Option<&Held> {
        self.held.iter().find(|held| held.window == window && held.name == name)
    }

    fn let_go(&mut self, which: impl Fn(&Held) -> bool) {
        for held in self.held.extract_if(.., |held| which(held)) {
            self.acts.push_back((held.window, Act::LetGo(held.number)));
        }
    }

    /// The user pressed the keys with this number.
    pub fn pressed(&mut self, number: u64) {
        if let Some(held) = self.held.iter().find(|held| held.number == number) {
            let (window, name) = (held.window, Value::String(held.name.clone()));
            self.tell(window, "shortcut", vec![("name", name)], false);
        }
    }

    /// The system did not do `Act::Hold` for the keys with this number.
    pub fn refused(&mut self, number: u64, why: Refusal) {
        if let Some(at) = self.held.iter().position(|held| held.number == number) {
            let Held { window, name, .. } = self.held.remove(at);
            let why = match why {
                Refusal::Taken => "taken",
                Refusal::NoKey => "no-key",
                Refusal::Failed => "failed",
            };
            let detail = vec![("name", Value::String(name)), ("why", Value::String(why.to_owned()))];
            self.tell(window, "shortcut-refused", detail, false);
        }
    }

    /// Fires `name` in the page of `window`. When `ask` is set, the page then says whether the window may close.
    fn tell(&mut self, window: u64, name: &str, detail: Vec<(&str, Value)>, ask: bool) {
        let detail = detail.into_iter().map(|(key, value)| (key.to_owned(), value)).collect();
        // Not there while the window is between two pages.
        let script = format!("globalThis.__app?.(\"{name}\", {}, {ask})", json::encode(&Value::Object(detail)));
        let Some(open) = self.find(window) else { return };
        match &mut open.waiting {
            Some(waiting) => waiting.push(script),
            None => self.acts.push_back((window, Act::Script(script))),
        }
    }

    pub fn happened(&mut self, window: u64, what: Happened) {
        let number = Value::Number;
        match what {
            Happened::Resized(width, height) => {
                self.tell(window, "window-resize", vec![("width", number(width)), ("height", number(height))], false);
            }
            Happened::Moved(x, y) => self.tell(window, "window-move", vec![("x", number(x)), ("y", number(y))], false),
            Happened::Focused => self.tell(window, "window-focus", vec![], false),
            Happened::Blurred => self.tell(window, "window-blur", vec![], false),
            Happened::CloseAsked => {
                let Some(open) = self.find(window) else { return };
                // A page with no app yet, or one that never answered the last time, cannot keep its window open.
                if open.waiting.is_some() || open.asked {
                    self.acts.push_back((window, Act::Close));
                } else {
                    open.asked = true;
                    self.tell(window, "window-close", vec![], true);
                }
            }
            Happened::Closed => {
                let Some(at) = self.open.iter().position(|open| open.window == window) else { return };
                // The app stops here, so what its state owns is dropped before its opener hears of it.
                let opener = self.open.remove(at).opener;
                self.collect();
                for child in self.open.iter().filter(|open| open.child && open.opener == Some(window)) {
                    self.acts.push_back((child.window, Act::Close));
                }
                if self.bar.as_ref().is_some_and(|(owner, _)| *owner == window) {
                    self.set_bar(window, vec![Menu::edit(), Menu::window()]);
                    self.bar = None;
                }
                if self.tray.as_ref().is_some_and(|(owner, _)| *owner == window) {
                    self.set_tray(window, None);
                }
                self.shown.retain(|shown| shown.window != window);
                self.let_go(|held| held.window == window);
                if let Some(opener) = opener {
                    self.tell(opener, "window-closed", vec![("window", number(window as f64))], false);
                }
            }
        }
    }

    /// The next thing to do to a real window. Work that apps started and that is done is told here.
    pub fn next(&mut self) -> Option<(u64, Act)> {
        for (window, event) in crate::task::done() {
            self.tell(window, &event, vec![], false);
        }
        self.acts.pop_front()
    }
}

/// Every app stops with the program's last window. A `run` that was refused, because another one is open, never
/// started an app and leaves the other's alone.
impl Drop for Windows {
    fn drop(&mut self) {
        let ran = self.open.is_empty() || self.open.iter().any(|open| open.waiting.is_none());
        self.open.clear();
        if ran {
            ui_web::ui_stop();
            drop(WANTED.take());
        }
    }
}
