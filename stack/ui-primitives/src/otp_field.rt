//! One native text input for a one-time code. Separate, decorative slots
//! give the renderer a way to draw the characters as boxes.

use crate::part::Part;
use std::ops::Range;
use ui::element::{BuildError, Element};

/// The most characters and slots in one field.
pub const MAX_LENGTH: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Characters {
    /// ASCII digits.
    Digits,
    /// ASCII letters and digits, keeping the letter case.
    Alphanumeric,
}

/// The state of a code field. Its text is what the app can submit.
pub struct OtpField {
    id: String,
    length: usize,
    characters: Characters,
    text: String,
}

impl OtpField {
    /// An empty field. The length is kept within `1..=MAX_LENGTH`.
    pub fn new(id: &str, length: usize, characters: Characters) -> OtpField {
        OtpField { id: id.to_string(), length: length.clamp(1, MAX_LENGTH), characters, text: String::new() }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn is_complete(&self) -> bool {
        self.text.len() == self.length
    }

    /// Takes the whole value of the input, for example from autofill.
    /// Returns true only when the code becomes complete.
    pub fn type_text(&mut self, text: &str) -> bool {
        self.replace(0..self.text.len(), text)
    }

    /// Replaces a selection, keeping the unselected suffix. The offsets
    /// refer to the current ASCII text and are clamped to its bounds. Use
    /// empty text for a deletion. Returns true when the code becomes complete.
    pub fn replace(&mut self, selection: Range<usize>, text: &str) -> bool {
        let was_complete = self.is_complete();
        let start = selection.start.min(self.text.len());
        let end = selection.end.clamp(start, self.text.len());
        let room = self.length - (self.text.len() - (end - start));
        let kept: String = text.chars().filter(|c| match self.characters {
            Characters::Digits => c.is_ascii_digit(),
            Characters::Alphanumeric => c.is_ascii_alphanumeric(),
        }).take(room).collect();
        if !text.is_empty() && kept.is_empty() {
            return false;
        }
        self.text.replace_range(start..end, &kept);
        !was_complete && self.is_complete()
    }

    /// The native input, named by the app's label, and the decorative slots.
    pub fn view(&self, label: &str) -> Result<Element, BuildError> {
        let slots = (0..self.length).map(|at| {
            let value = self.text.get(at..at + 1);
            Part::new("span", "slot")
                .attr("data-state", if value.is_some() { "filled" } else { "empty" })
                .text(value.unwrap_or(""))
                .build()
        });
        Part::new("div", "root")
            .child(Part::new("label", "label").attr("for", &self.id).text(label).build())
            .child(
                Part::new("input", "input")
                    .attr("id", &self.id)
                    .attr("type", "text")
                    .attr("autocomplete", "one-time-code")
                    .attr_if(self.characters == Characters::Digits, "inputmode", "numeric")
                    // A formatting character must not use up a slot on paste.
                    .attr("value", &self.text)
                    // A refused character changes nothing here, so the renderer
                    // has to be told to put this value back.
                    .attr("data-ui-field", "")
                    .build(),
            )
            .child(Part::new("span", "slots").attr("aria-hidden", "true").children(slots).build())
            .build()
    }
}
