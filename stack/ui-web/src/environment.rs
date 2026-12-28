//! The window's size and the user's preferences, as the browser knows them.
//!
//! Owns the value that `ui.js` hands over before the app starts, and again
//! each time one of them changes. Never absorbs which part of an app a
//! change wakes: that is `ui_state::window::Window`, which [`report`] fills.
//! `ui-desktop` has the same two functions for a native window.

use std::cell::Cell;
use ui_state::observe::Size;
use ui_state::window::{ColorScheme, Environment, Window};

thread_local! {
    static CURRENT: Cell<Option<Environment>> = const { Cell::new(None) };
}

/// The window's size in CSS pixels, the color scheme and the motion
/// preference, as they are now. It is there before `ui_start` runs, so the
/// first frame is already right. When one changes, the app's root element
/// gets the event `window-change`. `None` outside a browser, and in a test
/// that hands over nothing.
pub fn environment() -> Option<Environment> {
    CURRENT.get()
}

/// Reports what [`environment`] says to the app's own
/// `ui_state::window::Window`, which wakes the readers of what changed.
/// Leaves `window` as it is outside a browser.
pub fn report(window: &mut Window) {
    if let Some(now) = environment() {
        window.report(now);
    }
}

/// What `ui.js` sends: the width, the height, dark as 1 or 0, and reduced
/// motion as 1 or 0. A size that is not a finite, nonnegative number, or a
/// flag that is not 0 or 1, is refused, and the last good value stays.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn ui_environment(width: f64, height: f64, dark: u32, reduced_motion: u32) {
    if !width.is_finite() || !height.is_finite() || width < 0.0 || height < 0.0 || dark > 1 || reduced_motion > 1 {
        return;
    }
    CURRENT.set(Some(Environment {
        size: Size { width, height },
        color_scheme: if dark == 0 { ColorScheme::Light } else { ColorScheme::Dark },
        reduced_motion: reduced_motion == 1,
    }));
}

pub(crate) fn clear() {
    CURRENT.set(None);
}

#[cfg(test)]
pub(crate) fn hand_over(width: f64, height: f64, dark: u32, reduced_motion: u32) {
    ui_environment(width, height, dark, reduced_motion);
}
