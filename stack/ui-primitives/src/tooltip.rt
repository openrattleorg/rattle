//! A tooltip: a short description shown while its trigger has focus or
//! the pointer, and hidden by Escape. While shown, the trigger is
//! described by it (`aria-describedby`), so a screen reader reads it after
//! the trigger's name. It holds text only, never controls.

use crate::part::{open_text, Part};
use crate::key::Key;
use crate::reply::Reply;
use ui::element::{BuildError, Element};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tooltip {
    id: String,
    focused: bool,
    hovered: bool,
    dismissed: bool,
}

impl Tooltip {
    pub fn new(id: &str) -> Tooltip {
        Tooltip { id: id.to_string(), focused: false, hovered: false, dismissed: false }
    }

    pub fn is_shown(&self) -> bool {
        (self.focused || self.hovered) && !self.dismissed
    }

    /// The trigger got (`true`) or lost focus.
    pub fn focus(&mut self, focused: bool) {
        self.focused = focused;
        self.dismissed &= focused || self.hovered;
    }

    /// The pointer entered (`true`) or left the trigger.
    pub fn hover(&mut self, hovered: bool) {
        self.hovered = hovered;
        self.dismissed &= hovered || self.focused;
    }

    /// Escape hides the tooltip until the trigger is left and entered again.
    pub fn key(&mut self, key: Key) -> Reply {
        if key == Key::Escape && self.is_shown() {
            self.dismissed = true;
        }
        Reply::default()
    }

    /// The trigger: a button with `label`, described by the tooltip while it shows.
    pub fn trigger(&self, label: &str) -> Result<Element, BuildError> {
        Part::new("button", "trigger")
            .attr("type", "button")
            .attr_if(self.is_shown(), "aria-describedby", &self.id)
            .text(label)
            .build()
    }

    pub fn tip(&self, text: &str) -> Result<Element, BuildError> {
        Part::new("div", "tooltip")
            .attr("role", "tooltip")
            .attr("id", &self.id)
            .attr("data-state", open_text(self.is_shown()))
            .attr_if(!self.is_shown(), "hidden", "")
            .text(text)
            .build()
    }
}
