//! An accordion: a stack of headings, each a button that shows or hides
//! its section. Enter or Space toggle the focused one; Up and Down go
//! round the headers, Home and End jump. With `multiple` off, opening one
//! section closes the others.

use crate::part::{bool_text, open_text, Part};
use crate::roving::{step, Orientation};
use crate::key::Key;
use crate::reply::{Reply, Target};
use ui::element::{BuildError, Element};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accordion {
    id: String,
    labels: Vec<String>,
    open: Vec<bool>,
    multiple: bool,
    focused: usize,
}

impl Accordion {
    /// Closed sections with `labels`. `multiple` lets more than one be open.
    pub fn new(id: &str, labels: &[&str], multiple: bool) -> Accordion {
        Accordion {
            id: id.to_string(),
            labels: labels.iter().map(|label| label.to_string()).collect(),
            open: vec![false; labels.len()],
            multiple,
            focused: 0,
        }
    }

    pub fn is_open(&self, section: usize) -> bool {
        self.open.get(section) == Some(&true)
    }

    /// The header of `section` was pressed.
    pub fn toggle(&mut self, section: usize) -> Reply {
        if section >= self.open.len() {
            return Reply::default();
        }
        let now = !self.open[section];
        if now && !self.multiple {
            self.open.iter_mut().for_each(|open| *open = false);
        }
        self.open[section] = now;
        self.focused = section;
        Reply { focus: Some(Target::Item(section)), chose: Some(section) }
    }

    pub fn key(&mut self, key: Key) -> Reply {
        match key {
            Key::Enter | Key::Space => self.toggle(self.focused),
            other => match step(&vec![false; self.labels.len()], self.focused, other, Orientation::Vertical, true) {
                Some(at) => {
                    self.focused = at;
                    Reply::focus(Target::Item(at))
                }
                None => Reply::default(),
            },
        }
    }

    /// Each header as a heading at `level` holding its button, then its
    /// section, named by the header. Closed sections are `hidden`.
    pub fn view(&self, level: u8, sections: Vec<Element>) -> Result<Element, BuildError> {
        let heading = format!("h{}", level.clamp(1, 6));
        let parts = sections.into_iter().enumerate().flat_map(|(at, body)| {
            let open = self.is_open(at);
            let button = format!("{}-header-{at}", self.id);
            let section = format!("{}-section-{at}", self.id);
            let header = Part::new(&heading, "header").child(
                Part::new("button", "trigger")
                    .attr("type", "button")
                    .attr("id", &button)
                    .attr("aria-expanded", bool_text(open))
                    .attr("aria-controls", &section)
                    .attr("data-state", open_text(open))
                    .text(self.labels.get(at).map_or("", String::as_str))
                    .build(),
            );
            let panel = Part::new("div", "section")
                .attr("role", "region")
                .attr("id", &section)
                .attr("aria-labelledby", &button)
                .attr("data-state", open_text(open))
                .attr_if(!open, "hidden", "")
                .child(Ok(body));
            [header.build(), panel.build()]
        });
        Part::new("div", "root").children(parts).build()
    }
}
