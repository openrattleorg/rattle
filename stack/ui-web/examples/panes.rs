//! An app that is laid out by its window's size and the user's preferences.
//!
//! A fresh app starts with the browser's window. A hydrated app restores
//! the server's size first, then takes the browser's values on `window-change`.

use json::Value;
use ui::element::{Element, Node};
use ui_state::events::{Control, Event};
use ui_state::observe::Size;
use ui_state::runtime::{App, Outbox};
use ui_state::signals::{Reader, Signal};
use ui_state::window::{ColorScheme, Condition, Query, Window};
use ui_web::hydration::{self, Hydrate};
use ui_web::{environment, report};

/// Whoever reads the query below.
const LAYOUT: Reader = 1;

struct Panes;

struct State {
    window: Window,
    narrow: Signal,
    /// How often the layout changed.
    turns: u32,
}

fn first(mut window: Window) -> State {
    let narrow = window.watch(Query::all([Condition::MaxWidth(500.0)]));
    window.read_query(narrow, LAYOUT);
    State { window, narrow, turns: 0 }
}

fn shown(state: &State) -> String {
    let now = state.window.environment();
    let layout = if state.window.peek_query(state.narrow) == Some(true) { "narrow" } else { "wide" };
    let scheme = if now.color_scheme == ColorScheme::Dark { "dark" } else { "light" };
    let motion = if now.reduced_motion { "still" } else { "moving" };
    format!("{} by {}, {layout}, turned {}, {scheme}, {motion}", now.size.width, now.size.height, state.turns)
}

impl App for Panes {
    type State = State;
    type Msg = ();

    fn update(_: &mut State, _: (), _: &mut Outbox<()>) {}

    fn on_event(state: &mut State, name: &str, _: Event<'_>, _: &mut Control, _: &mut Outbox<()>) {
        if name == "changed" {
            report(&mut state.window);
            if state.window.take_woken().contains(&LAYOUT) {
                state.turns += 1;
                state.window.read_query(state.narrow, LAYOUT);
            }
        }
    }

    fn view(state: &State) -> Element {
        let text = Node::new("output").unwrap().child(Element::text(&shown(state))).unwrap();
        let root = Node::new("main").unwrap().attr("data-on-window-change", "changed").unwrap();
        Element::node(root.child(Element::node(text)).unwrap())
    }

    fn message(_: &str) -> Option<()> {
        None
    }
}

impl Hydrate for Panes {
    fn save(state: &State) -> Value {
        let size = state.window.peek_size();
        Value::Array(vec![Value::Number(size.width), Value::Number(size.height)])
    }

    fn restore(data: &Value) -> Option<State> {
        let Value::Array(size) = data else { return None };
        let [Value::Number(width), Value::Number(height)] = size.as_slice() else { return None };
        (*width >= 0.0 && *height >= 0.0).then(|| first(Window::new(Size { width: *width, height: *height })))
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let state = first(Window::new(Size { width: 400.0, height: 600.0 }));
    print!("{}", hydration::render::<Panes>(&state));
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn ui_hydrate() -> usize {
    hydration::resume::<Panes>()
}

#[unsafe(no_mangle)]
pub extern "C" fn ui_start() -> usize {
    let mut window = Window::new(Size { width: 0.0, height: 0.0 });
    report(&mut window);
    ui_web::start::<Panes>(first(window))
}

/// Whether the host has told the app anything yet, for a page that starts
/// the app without a browser's values.
#[unsafe(no_mangle)]
pub extern "C" fn ui_has_environment() -> u32 {
    environment().is_some() as u32
}
