//! A password field: a text box for a password, with a button that shows
//! or hides what was typed. The text is kept while it is shown or hidden,
//! and submitting the form hides it again. The caller says whether the
//! browser should fill a current or a new password.

use crate::part::{bool_text, Part};
use crate::Key;
use ui::element::{BuildError, Element};

/// Which password the browser may fill into the box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Autocomplete {
    /// A password the person already has.
    Current,
    /// A password the person is choosing.
    New,
}

impl Autocomplete {
    fn as_str(self) -> &'static str {
        match self {
            Autocomplete::Current => "current-password",
            Autocomplete::New => "new-password",
        }
    }
}

/// The state of a password field. Its debug form leaves out the text.
#[derive(Clone, PartialEq, Eq)]
pub struct PasswordField {
    id: String,
    text: String,
    shown: bool,
    autocomplete: Autocomplete,
    disabled: bool,
}

impl std::fmt::Debug for PasswordField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PasswordField")
            .field("id", &self.id)
            .field("text", &"[redacted]")
            .field("shown", &self.shown)
            .field("autocomplete", &self.autocomplete)
            .field("disabled", &self.disabled)
            .finish()
    }
}

impl PasswordField {
    /// An empty field. The caller says whether it holds a current or a
    /// new password, for the browser's autocomplete.
    pub fn new(id: &str, autocomplete: Autocomplete) -> PasswordField {
        PasswordField {
            id: id.to_string(),
            text: String::new(),
            shown: false,
            autocomplete,
            disabled: false,
        }
    }

    /// The same field, disabled: keys and the show button do nothing.
    pub fn disabled(mut self, disabled: bool) -> PasswordField {
        self.disabled = disabled;
        self
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether the password is shown as plain text.
    pub fn is_shown(&self) -> bool {
        self.shown
    }

    pub fn shown(&self) -> bool {
        self.shown
    }

    pub fn is_visible(&self) -> bool {
        self.shown
    }

    pub fn visible(&self) -> bool {
        self.shown
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// The box now holds `text`, kept as it is.
    pub fn type_text(&mut self, text: &str) {
        if self.disabled {
            return;
        }
        self.text = text.to_string();
    }

    /// Shows the password as plain text.
    pub fn show(&mut self) {
        if !self.disabled {
            self.shown = true;
        }
    }

    /// Hides the password.
    pub fn hide(&mut self) {
        self.shown = false;
    }

    /// Shows or hides the password. Returns whether it is now shown.
    pub fn toggle(&mut self) -> bool {
        if self.disabled {
            return self.shown;
        }
        self.shown = !self.shown;
        self.shown
    }

    pub fn toggle_visibility(&mut self) -> bool {
        self.toggle()
    }

    pub fn reveal(&mut self) {
        self.show();
    }

    pub fn conceal(&mut self) {
        self.hide();
    }

    /// Submitting hides the password again.
    pub fn submit(&mut self) {
        self.shown = false;
    }

    /// A key on the box. Enter hides the password again and is left to the
    /// form to submit; other keys are left to the text box.
    pub fn key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        match key {
            Key::Enter => {
                self.shown = false;
                false
            }
            _ => false,
        }
    }

    /// The box named `label`, with a button named `show` that shows or
    /// hides the text. The button carries `aria-pressed` for the current
    /// state.
    pub fn view(&self, label: &str, show: &str) -> Result<Element, BuildError> {
        Part::new("div", "root")
            .child(Part::new("label", "label").attr("for", &self.id).text(label).build())
            .child(
                Part::new("input", "input")
                    .attr("type", if self.shown { "text" } else { "password" })
                    .attr("id", &self.id)
                    .attr("aria-label", label)
                    .attr("autocomplete", self.autocomplete.as_str())
                    .attr("value", &self.text)
                    .attr_if(self.disabled, "disabled", "")
                    .build(),
            )
            .child(
                Part::new("button", "toggle")
                    .attr("type", "button")
                    .attr("aria-label", show)
                    .attr("aria-controls", &self.id)
                    .attr("aria-pressed", bool_text(self.shown))
                    .attr("data-state", if self.shown { "on" } else { "off" })
                    .attr_if(self.disabled, "disabled", "")
                    .build(),
            )
            .build()
    }
}
