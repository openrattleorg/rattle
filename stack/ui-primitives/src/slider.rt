//! A slider: a value between a minimum and a maximum, moved in steps.
//! Right and Up add a step, Left and Down take one away, Page Up and Page
//! Down move a big step, and Home and End jump to the ends. Values are
//! whole numbers at each step from the minimum, plus the maximum.

use crate::part::Part;
use crate::Key;
use ui::element::{BuildError, Element};

/// The meaning of a key on a slider: move by stops, or jump to an end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Move {
    /// Move by this many stops (negative goes down).
    Steps(i128),
    /// Jump to the minimum.
    Min,
    /// Jump to the maximum.
    Max,
}

/// The slider move a key means, or `None` for keys a slider ignores.
pub(crate) fn movement(key: Key) -> Option<Move> {
    Some(match key {
        Key::Right | Key::Up => Move::Steps(1),
        Key::Left | Key::Down => Move::Steps(-1),
        Key::PageUp => Move::Steps(10),
        Key::PageDown => Move::Steps(-10),
        Key::Home => Move::Min,
        Key::End => Move::Max,
        _ => return None,
    })
}

/// Snap `value` into `min..=max` to the nearest stop: each step from the
/// minimum, and the maximum. Halves round up. Worked in `i128` so the full
/// `i64` range cannot overflow.
pub(crate) fn snap(min: i64, max: i64, step: i64, value: i64) -> i64 {
    let max = max.max(min);
    let step = step.max(1);
    let (min128, max128, step128) = (i128::from(min), i128::from(max), i128::from(step));
    let offset = i128::from(value.clamp(min, max)) - min128;
    let below = offset - offset % step128;
    // Above the last step on the grid, the maximum is the next stop.
    let above = (below + step128).min(max128 - min128);
    let nearer = if above - offset <= offset - below { above } else { below };
    i64::try_from(min128 + nearer).unwrap_or(max)
}

/// The value `delta` stops from `value` on the grid, clamped to
/// `min..=max`. The maximum counts as its own stop even when it sits off
/// the step grid.
pub(crate) fn step_by(min: i64, max: i64, step: i64, value: i64, delta: i128) -> i64 {
    let max = max.max(min);
    let step = step.max(1);
    let (min128, max128, step128) = (i128::from(min), i128::from(max), i128::from(step));
    let offset = i128::from(value) - min128;
    // Round up so an off-grid maximum is counted as its own stop.
    let index = (offset + step128 - 1) / step128;
    let next = min128 + (index + delta).max(0) * step128;
    i64::try_from(next.min(max128)).unwrap_or(max)
}

/// Apply a slider `movement` to `value` inside `min..=max`.
pub(crate) fn moved(min: i64, max: i64, step: i64, value: i64, key: Key) -> Option<i64> {
    Some(match movement(key)? {
        Move::Steps(delta) => step_by(min, max, step, value, delta),
        Move::Min => min,
        Move::Max => max,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slider {
    min: i64,
    max: i64,
    step: i64,
    value: i64,
    disabled: bool,
}

impl Slider {
    /// A slider over `min..=max` moving by `step` (at least 1), with Page
    /// Up and Page Down moving ten steps, starting at `value` snapped into
    /// the range. A `max` below `min` is taken as `min`.
    pub fn new(min: i64, max: i64, step: i64, value: i64) -> Slider {
        let step = step.max(1);
        let mut slider =
            Slider { min, max: max.max(min), step, value: min, disabled: false };
        slider.set(value);
        slider
    }

    /// The same slider, disabled: keys do nothing.
    pub fn disabled(mut self, disabled: bool) -> Slider {
        self.disabled = disabled;
        self
    }

    pub fn value(&self) -> i64 {
        self.value
    }

    /// Sets the value, clamped into the range and snapped to the nearest
    /// stop (halves round up): stops are each step from the minimum, and
    /// the maximum. Returns the value kept.
    pub fn set(&mut self, value: i64) -> i64 {
        self.value = snap(self.min, self.max, self.step, value);
        self.value
    }

    /// A key on the slider. Returns whether the value changed.
    pub fn key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        let Some(to) = moved(self.min, self.max, self.step, self.value, key) else {
            return false;
        };
        let changed = to != self.value;
        self.value = to;
        changed
    }

    /// The slider, named `label`. `value_text`, when given, is what a
    /// screen reader says for the value ("40%", "Medium").
    pub fn view(&self, label: &str, value_text: Option<&str>) -> Result<Element, BuildError> {
        Part::new("div", "slider")
            .attr("role", "slider")
            .attr("tabindex", if self.disabled { "-1" } else { "0" })
            .attr("aria-label", label)
            .attr("aria-valuemin", self.min.to_string())
            .attr("aria-valuemax", self.max.to_string())
            .attr("aria-valuenow", self.value.to_string())
            .attr("aria-orientation", "horizontal")
            .attr_if(value_text.is_some(), "aria-valuetext", value_text.unwrap_or(""))
            .attr_if(self.disabled, "aria-disabled", "true")
            .build()
    }
}
