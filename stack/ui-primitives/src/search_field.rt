//! A search field: a text box for searching, with a clear button that
//! appears once there is text. Escape clears the text; when it is empty
//! already, Escape is left to the page, so an enclosing dialog or menu can
//! use it. Clearing, by button or by Escape, puts focus back in the box.

use crate::part::Part;
use crate::Key;
use crate::{Reply, Target};
use ui::element::{BuildError, Element};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchField {
    id: String,
    text: String,
    disabled: bool,
}

impl SearchField {
    /// An empty search field.
    pub fn new(id: &str) -> SearchField {
        SearchField { id: id.to_string(), text: String::new(), disabled: false }
    }

    /// The same field, disabled: keys and the clear button do nothing.
    pub fn disabled(mut self, disabled: bool) -> SearchField {
        self.disabled = disabled;
        self
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether the field is disabled.
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// The box now holds `text`.
    pub fn type_text(&mut self, text: &str) {
        if self.disabled {
            return;
        }
        self.text = text.to_string();
    }

    /// Clears the text. Returns where focus goes, for the renderer to move
    /// it back into the box.
    pub fn clear(&mut self) -> Reply {
        if self.disabled {
            return Reply::default();
        }
        self.text.clear();
        Reply::focus(Target::Trigger)
    }

    /// A key on the box. Returns whether the field took it; if not, the key
    /// edits the text, submits the form or moves focus as in any text box.
    /// Escape clears a non-empty field; an empty field leaves Escape to the
    /// page.
    pub fn key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        match key {
            Key::Escape if !self.text.is_empty() => {
                self.text.clear();
                true
            }
            _ => false,
        }
    }

    /// The box named `label`, with a clear button named `clear` that is
    /// only there while there is text.
    pub fn view(&self, label: &str, clear: &str) -> Result<Element, BuildError> {
        let mut root = Part::new("div", "root")
            .child(Part::new("label", "label").attr("for", &self.id).text(label).build())
            .child(
                Part::new("input", "input")
                    .attr("type", "search")
                    .attr("role", "searchbox")
                    .attr("id", &self.id)
                    .attr("aria-label", label)
                    .attr("autocomplete", "off")
                    .attr("value", &self.text)
                    .attr_if(self.disabled, "disabled", "")
                    .build(),
            );
        if !self.text.is_empty() {
            root = root.child(
                Part::new("button", "clear")
                    .attr("type", "button")
                    .attr("aria-label", clear)
                    .attr("aria-controls", &self.id)
                    .attr_if(self.disabled, "disabled", "")
                    .build(),
            );
        }
        root.build()
    }
}
