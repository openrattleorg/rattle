//! A select: a box showing the chosen option that opens a list of them.
//! Closed, Down, Up, Enter or Space open the list on the chosen option (or
//! the first) and a letter opens it on the next match. Open, Up and Down
//! move without going round, Home and End jump, a letter moves to the next
//! match, Enter or Space choose and close, Tab chooses and lets focus go
//! on, and Escape closes without changing the choice. Focus stays on the
//! box; the active option is announced through `aria-activedescendant`.

use crate::part::{bool_text, open_text, Part};
use crate::roving::{first, step, typeahead, Orientation};
use crate::{Key, Reply, Target};
use ui::element::{BuildError, Element};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Select {
    id: String,
    labels: Vec<String>,
    disabled: Vec<bool>,
    chosen: Option<usize>,
    active: usize,
    open: bool,
}

impl Select {
    /// A closed select of `options` (label, disabled) with nothing chosen.
    pub fn new(id: &str, options: &[(&str, bool)]) -> Select {
        Select {
            id: id.to_string(),
            labels: options.iter().map(|(label, _)| label.to_string()).collect(),
            disabled: options.iter().map(|(_, disabled)| *disabled).collect(),
            chosen: None,
            active: 0,
            open: false,
        }
    }

    pub fn chosen(&self) -> Option<usize> {
        self.chosen
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    fn open_at(&mut self, at: Option<usize>) -> Reply {
        match at.or(self.chosen).or(first(&self.disabled)) {
            Some(at) => {
                self.open = true;
                self.active = at;
                Reply::focus(Target::Trigger)
            }
            None => Reply::default(),
        }
    }

    /// An option was clicked: chosen unless disabled.
    pub fn click(&mut self, option: usize) -> Reply {
        if self.disabled.get(option) != Some(&false) {
            return Reply::default();
        }
        self.chosen = Some(option);
        self.open = false;
        Reply { focus: Some(Target::Trigger), chose: Some(option) }
    }

    pub fn key(&mut self, key: Key) -> Reply {
        let labels: Vec<&str> = self.labels.iter().map(String::as_str).collect();
        if !self.open {
            return match key {
                Key::Down | Key::Up | Key::Enter | Key::Space => self.open_at(None),
                Key::Home => self.open_at(first(&self.disabled)),
                Key::End => self.open_at(crate::roving::last(&self.disabled)),
                Key::Char(c) => {
                    let from = self.chosen.unwrap_or(labels.len().saturating_sub(1));
                    match typeahead(&labels, &self.disabled, from, c) {
                        Some(at) => self.open_at(Some(at)),
                        None => Reply::default(),
                    }
                }
                _ => Reply::default(),
            };
        }
        match key {
            Key::Enter | Key::Space | Key::Tab | Key::BackTab => {
                let reply = self.click(self.active);
                if matches!(key, Key::Tab | Key::BackTab) { Reply { focus: None, ..reply } } else { reply }
            }
            Key::Escape => {
                self.open = false;
                Reply::focus(Target::Trigger)
            }
            Key::Char(c) => {
                if let Some(at) = typeahead(&labels, &self.disabled, self.active, c) {
                    self.active = at;
                }
                Reply::focus(Target::Trigger)
            }
            other => {
                if let Some(at) = step(&self.disabled, self.active, other, Orientation::Vertical, false) {
                    self.active = at;
                }
                Reply::focus(Target::Trigger)
            }
        }
    }

    /// A label, the box (showing the chosen option or `placeholder`) and
    /// the list. Closed, the list is `hidden`.
    pub fn view(&self, label: &str, placeholder: &str) -> Result<Element, BuildError> {
        let label_id = format!("{}-label", self.id);
        let list_id = format!("{}-list", self.id);
        let option_id = |at: usize| format!("{}-option-{at}", self.id);
        let shown = self.chosen.and_then(|at| self.labels.get(at)).map_or(placeholder, String::as_str);
        let options = self.labels.iter().enumerate().map(|(at, text)| {
            Part::new("li", "option")
                .attr("role", "option")
                .attr("id", option_id(at))
                .attr("aria-selected", bool_text(self.chosen == Some(at)))
                .attr_if(self.disabled[at], "aria-disabled", "true")
                .attr_if(self.open && at == self.active, "data-state", "active")
                .text(text)
                .build()
        });
        Part::new("div", "root")
            .child(Part::new("span", "label").attr("id", &label_id).text(label).build())
            .child(
                Part::new("div", "trigger")
                    .attr("role", "combobox")
                    .attr("tabindex", "0")
                    .attr("aria-haspopup", "listbox")
                    .attr("aria-expanded", bool_text(self.open))
                    .attr("aria-controls", &list_id)
                    .attr("aria-labelledby", &label_id)
                    .attr_if(self.open, "aria-activedescendant", option_id(self.active))
                    .attr("data-state", open_text(self.open))
                    .text(shown)
                    .build(),
            )
            .child(
                Part::new("ul", "list")
                    .attr("role", "listbox")
                    .attr("id", &list_id)
                    .attr("aria-labelledby", &label_id)
                    .attr_if(!self.open, "hidden", "")
                    .children(options)
                    .build(),
            )
            .build()
    }
}
