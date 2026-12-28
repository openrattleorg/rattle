//! A modal dialog: while open, Tab and Shift+Tab stay inside it, Escape
//! closes it, and closing gives focus back to what opened it.
//!
//! The dialog knows the page only through the tree it is given: focus
//! targets are paths in that tree (`ui::diff::Path`), found with
//! `ui::a11y::focus_order`, so the trap follows whatever the body holds.

use crate::part::{open_text, Part};
use crate::Key;
use ui::a11y::{focus_order, next_focus};
use ui::diff::Path;
use ui::element::{BuildError, Element};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dialog {
    id: String,
    open: bool,
    opener: Option<Path>,
}

impl Dialog {
    /// A closed dialog. `id` names its parts (`ID-title`).
    pub fn new(id: &str) -> Dialog {
        Dialog { id: id.to_string(), open: false, opener: None }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens the dialog, remembering `opener` for when it closes. Returns
    /// where focus goes: the first stop inside the dialog at `at` in
    /// `page` (the page as rendered open), or the dialog itself.
    pub fn open(&mut self, page: &Element, at: &Path, opener: Path) -> Path {
        self.open = true;
        self.opener = Some(opener);
        stops_inside(page, at).into_iter().next().unwrap_or_else(|| at.clone())
    }

    /// Closes the dialog. Returns the opener, where focus goes back.
    pub fn close(&mut self) -> Option<Path> {
        self.open = false;
        self.opener.take()
    }

    /// A key pressed while focus is at `focus`. Returns where focus goes:
    /// Tab and Shift+Tab move among the stops inside the dialog and wrap
    /// there, and Escape closes it and returns to the opener.
    pub fn key(&mut self, page: &Element, at: &Path, focus: Option<&Path>, key: Key) -> Option<Path> {
        if !self.open {
            return None;
        }
        match key {
            Key::Tab | Key::BackTab => {
                let stops = stops_inside(page, at);
                if stops.is_empty() {
                    return Some(at.clone());
                }
                next_focus(&stops, focus, key == Key::BackTab)
            }
            Key::Escape => self.close(),
            _ => None,
        }
    }

    /// The dialog around `body`, named by `title`. Closed, it is `hidden`,
    /// so nothing in it is announced or reached by Tab.
    pub fn view(&self, title: &str, body: Vec<Element>) -> Result<Element, BuildError> {
        Part::new("div", "dialog")
            .attr("role", "dialog")
            .attr("aria-modal", "true")
            .attr("aria-labelledby", format!("{}-title", self.id))
            .attr("id", &self.id)
            .attr("tabindex", "-1")
            .attr("data-state", open_text(self.open))
            .attr_if(!self.open, "hidden", "")
            .child(Part::new("h2", "title").attr("id", format!("{}-title", self.id)).text(title).build())
            .children(body.into_iter().map(Ok))
            .build()
    }
}

/// The focus stops of `page` inside the element at `at`, in Tab order.
pub fn stops_inside(page: &Element, at: &Path) -> Vec<Path> {
    focus_order(page).into_iter().filter(|path| path.starts_with(at) && path != at).collect()
}
