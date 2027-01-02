//! A switch: an on/off control. Space or Enter flips it unless it is
//! disabled; it is announced as a switch, on or off.

use crate::part::{bool_text, Part};
use crate::key::Key;
use ui::element::{BuildError, Element};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Switch {
    on: bool,
    disabled: bool,
}

impl Switch {
    pub fn new(on: bool) -> Switch {
        Switch { on, disabled: false }
    }

    /// The same switch, disabled: it cannot be flipped.
    pub fn disabled(mut self, disabled: bool) -> Switch {
        self.disabled = disabled;
        self
    }

    pub fn is_on(&self) -> bool {
        self.on
    }

    /// The switch was clicked. Returns whether it flipped.
    pub fn toggle(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.on = !self.on;
        true
    }

    /// A key on the switch. Returns whether it flipped.
    pub fn key(&mut self, key: Key) -> bool {
        matches!(key, Key::Space | Key::Enter) && self.toggle()
    }

    /// The switch, named `label`.
    pub fn view(&self, label: &str) -> Result<Element, BuildError> {
        Part::new("button", "switch")
            .attr("type", "button")
            .attr("role", "switch")
            .attr("aria-checked", bool_text(self.on))
            .attr("data-state", if self.on { "on" } else { "off" })
            .attr_if(self.disabled, "disabled", "")
            .text(label)
            .build()
    }
}
