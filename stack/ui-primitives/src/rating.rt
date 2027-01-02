//! A whole-star rating input and a read-only rating in half-star steps.
//! The input is a radio group with one Tab stop, following the
//! [ARIA radio group pattern](https://www.w3.org/WAI/ARIA/apg/patterns/radio/).

use crate::part::{bool_text, Part};
use crate::{Key, Reply, Target};
use ui::element::{BuildError, Element};

/// The words for a rating in the user's language.
pub struct Words<'a> {
    /// The chosen value in half-star units and the maximum in whole stars.
    /// For example, `(7, 5)` can be "3.5 out of 5".
    pub value: &'a dyn Fn(u16, u8) -> String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rating {
    label: String,
    max: u8,
    /// The selected item's zero-based index. It also takes Tab.
    selected: Option<usize>,
}

impl Rating {
    /// A group named `label` with no selection. A maximum of zero is
    /// treated as one star.
    pub fn new(label: &str, max: u8) -> Rating {
        Rating { label: label.to_string(), max: max.max(1), selected: None }
    }

    /// The number of stars chosen, or none before the first choice.
    pub fn value(&self) -> Option<usize> {
        self.selected.map(|at| at + 1)
    }

    /// Selects the radio at a zero-based index. Pressing the selected item
    /// again keeps it checked.
    pub fn press(&mut self, at: usize) -> Reply {
        if at >= usize::from(self.max) || self.selected == Some(at) {
            return Reply::default();
        }
        self.selected = Some(at);
        Reply { focus: Some(Target::Item(at)), chose: Some(at) }
    }

    /// Arrows move focus and select, wrapping at the ends. Space or Enter
    /// selects the radio that takes Tab. Tab itself is left to the renderer.
    pub fn key(&mut self, key: Key) -> Reply {
        let count = usize::from(self.max);
        let at = self.selected.unwrap_or(0);
        let next = match key {
            Key::Right | Key::Down => (at + 1) % count,
            Key::Left | Key::Up => (at + count - 1) % count,
            Key::Space | Key::Enter => at,
            _ => return Reply::default(),
        };
        self.press(next)
    }

    pub fn view(&self, words: &Words) -> Result<Element, BuildError> {
        let radios = (1..=self.max).enumerate().map(|(at, stars)| {
            let checked = self.selected == Some(at);
            let filled = self.selected.is_some_and(|selected| at <= selected);
            Part::new("button", "radio")
                .attr("type", "button")
                .attr("role", "radio")
                .attr("aria-label", (words.value)(2 * u16::from(stars), self.max))
                .attr("aria-checked", bool_text(checked))
                .attr("tabindex", if at == self.selected.unwrap_or(0) { "0" } else { "-1" })
                .attr("data-state", if checked { "checked" } else { "unchecked" })
                .child(star(if filled { 2 } else { 0 }))
                .build()
        });
        Part::new("div", "rating").attr("role", "radiogroup").attr("aria-label", &self.label).children(radios).build()
    }
}

/// A read-only rating announced as a single image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RatingDisplay {
    max: u8,
    half_stars: u16,
}

impl RatingDisplay {
    /// The display out of `max` stars (at least one). Give the value in
    /// half-star units: seven means 3.5 stars. Values above the maximum
    /// are capped.
    pub fn new(max: u8, half_stars: u16) -> RatingDisplay {
        let max = max.max(1);
        RatingDisplay { max, half_stars: half_stars.min(2 * u16::from(max)) }
    }

    pub fn view(&self, words: &Words) -> Result<Element, BuildError> {
        let stars = (0..u16::from(self.max)).map(|at| star(self.half_stars.saturating_sub(2 * at)));
        Part::new("span", "rating-display")
            .attr("role", "img")
            .attr("aria-label", (words.value)(self.half_stars, self.max))
            .children(stars)
            .build()
    }
}

fn star(half_stars: u16) -> Result<Element, BuildError> {
    let (state, glyph) = match half_stars {
        0 => ("empty", "☆"),
        1 => ("half", "⯪"),
        _ => ("full", "★"),
    };
    Part::new("span", "star").attr("data-state", state).attr("aria-hidden", "true").text(glyph).build()
}
