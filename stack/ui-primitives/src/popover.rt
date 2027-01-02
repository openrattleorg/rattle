//! A popover: a button that shows and hides a non-modal panel. Escape and
//! a click outside close it; Escape gives focus back to the button. Focus
//! is not trapped: Tab leaves the panel as it would any content.

use crate::part::{bool_text, open_text, Part};
use crate::key::Key;
use crate::reply::{Reply, Target};
use ui::element::{BuildError, Element};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Popover {
    id: String,
    open: bool,
}

impl Popover {
    pub fn new(id: &str) -> Popover {
        Popover { id: id.to_string(), open: false }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// The button was pressed.
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    /// A click landed outside the button and the panel.
    pub fn click_outside(&mut self) {
        self.open = false;
    }

    /// A key on the button or inside the panel.
    pub fn key(&mut self, key: Key) -> Reply {
        match key {
            Key::Escape if self.open => {
                self.open = false;
                Reply::focus(Target::Trigger)
            }
            _ => Reply::default(),
        }
    }

    pub fn trigger(&self, label: &str) -> Result<Element, BuildError> {
        Part::new("button", "trigger")
            .attr("type", "button")
            .attr("id", format!("{}-trigger", self.id))
            .attr("aria-haspopup", "dialog")
            .attr("aria-expanded", bool_text(self.open))
            .attr("aria-controls", &self.id)
            .attr("data-state", open_text(self.open))
            .text(label)
            .build()
    }

    /// The panel, named by its button. Closed, it is `hidden`.
    pub fn panel(&self, body: Vec<Element>) -> Result<Element, BuildError> {
        Part::new("div", "panel")
            .attr("role", "dialog")
            .attr("id", &self.id)
            .attr("aria-labelledby", format!("{}-trigger", self.id))
            .attr("data-state", open_text(self.open))
            .attr_if(!self.open, "hidden", "")
            .children(body.into_iter().map(Ok))
            .build()
    }
}
