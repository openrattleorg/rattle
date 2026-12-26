//! What a window tells its app: its size, dark or light, and whether the user asked for less motion.
//!
//! Owns how a page's report is read, and the report of the window whose app runs now; each window's own is kept in its
//! `host`. Never absorbs which part of an app a change wakes: that is `ui_state::window::Window`, which `report` fills.

use std::cell::Cell;
use ui_state::observe::Size;
use ui_state::window::{ColorScheme, Environment, Window};

thread_local! {
    static CURRENT: Cell<Option<Environment>> = const { Cell::new(None) };
}

/// The size in points, the color scheme and the motion preference of the window whose app is running, as they are now.
/// It is known before the app's first state is made, so the first page is already right. When it changes, the app's root
/// element gets the event `window-change`. `None` outside of a window's app, as in a test.
pub fn environment() -> Option<Environment> {
    CURRENT.get()
}

/// Reports what `environment` says to the app's own `ui_state::window::Window`, which wakes the readers of what
/// changed. Leaves `window` as it is outside of a window's app.
pub fn report(window: &mut Window) {
    if let Some(now) = environment() {
        window.report(now);
    }
}

/// Makes `next` what `environment` says, and returns what it said before.
pub(crate) fn exchange(next: Option<Environment>) -> Option<Environment> {
    CURRENT.replace(next)
}

/// What `desktop.js` sends: width, height, `light` or `dark`, and `no-preference` or `reduce`, one space apart.
pub(crate) fn read(body: &[u8]) -> Option<Environment> {
    let words: Vec<&str> = std::str::from_utf8(body).ok()?.split(' ').collect();
    let [width, height, scheme, motion] = words[..] else { return None };
    let length = |word: &str| word.parse().ok().filter(|length: &f64| length.is_finite() && *length >= 0.0);
    Some(Environment {
        size: Size { width: length(width)?, height: length(height)? },
        color_scheme: match scheme {
            "light" => ColorScheme::Light,
            "dark" => ColorScheme::Dark,
            _ => return None,
        },
        reduced_motion: match motion {
            "no-preference" => false,
            "reduce" => true,
            _ => return None,
        },
    })
}