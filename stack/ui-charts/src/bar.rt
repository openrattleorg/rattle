//! Bar charts: for each label a bar for each series, side by side. Bars
//! start at zero, which is always on the scale, as their length is what is
//! compared; below zero they go down. A missing value has no bar.

use crate::draw::{el, fill, hatches, num, series, Plot, Swatch};
use crate::scale::Scale;
use crate::{Chart, Words};
use ui::element::{BuildError, Element};

/// The share of the room of a label its bars take.
const FILLED: f64 = 0.8;

impl Chart {
    /// The chart as bars, one for each series beside each other.
    pub fn bar(&self, words: &Words) -> Result<Element, BuildError> {
        self.bars(words, "bar", FILLED)
    }

    /// Draw groups of bars from zero, sharing the band's width by series.
    pub(crate) fn bars(&self, words: &Words, kind: &str, filled_band: f64) -> Result<Element, BuildError> {
        let plot = Plot::new(self, Scale::of(self.numbers(), true));
        let wide = plot.band * filled_band / self.series.len().max(1) as f64;
        let mut drawing = vec![hatches(&self.id, self.series.len())?];
        drawing.extend(plot.axis(self, words)?);
        for (at, data) in self.series.iter().enumerate() {
            let filled = fill(&self.id, at);
            let mut bars = Vec::new();
            for (place, value) in data.values.iter().enumerate() {
                let Some(value) = value else { continue };
                let x = num(plot.x(place) - plot.band * filled_band / 2.0 + at as f64 * wide);
                let (top, bottom) = (plot.y(value.max(0.0)), plot.y(value.min(0.0)));
                let (y, width, height) = (num(top), num(wide), num(bottom - top));
                let attrs = [
                    ("data-part", "bar"),
                    ("x", x.as_str()),
                    ("y", &y),
                    ("width", &width),
                    ("height", &height),
                    ("fill", &filled),
                    ("stroke", "currentColor"),
                ];
                bars.push(el("rect", &attrs, Vec::new())?);
            }
            drawing.push(series(at, bars)?);
        }
        self.figure(kind, drawing, self.legend(Swatch::Fill)?, self.table(words)?)
    }

    /// The chart as stacked bars, one bar for each label.
    pub fn stacked_bar(&self, words: &Words) -> Result<Element, BuildError> {
        let (mut low, mut high) = (0.0_f64, 0.0_f64);
        for at in 0..self.labels.len() {
            let (mut up, mut down) = (0.0_f64, 0.0_f64);
            for data in &self.series {
                match data.values.get(at).and_then(|value| *value) {
                    Some(value) if value > 0.0 => up += value,
                    Some(value) if value < 0.0 => down += value,
                    _ => {}
                }
            }
            high = high.max(up);
            low = low.min(down);
        }
        let plot = Plot::new(self, Scale::of([low, high].into_iter(), true));
        let wide = plot.band * FILLED;
        let mut drawing = vec![hatches(&self.id, self.series.len())?];
        drawing.extend(plot.axis(self, words)?);
        let mut bottoms = vec![0.0_f64; self.labels.len()];
        let mut tops = vec![0.0_f64; self.labels.len()];
        for (at, data) in self.series.iter().enumerate() {
            let filled = fill(&self.id, at);
            let mut bars = Vec::new();
            for (place, value) in data.values.iter().enumerate() {
                let Some(value) = *value else { continue };
                let (start, end) = if value < 0.0 {
                    let end = bottoms[place] + value;
                    let start = bottoms[place];
                    bottoms[place] = end;
                    (start, end)
                } else {
                    let start = tops[place];
                    let end = tops[place] + value;
                    tops[place] = end;
                    (start, end)
                };
                let x = num(plot.x(place) - wide / 2.0);
                let (top, bottom) = (plot.y(end.max(start)), plot.y(end.min(start)));
                let (y, width, height) = (num(top), num(wide), num(bottom - top));
                let attrs = [
                    ("data-part", "bar"),
                    ("x", x.as_str()),
                    ("y", &y),
                    ("width", &width),
                    ("height", &height),
                    ("fill", &filled),
                    ("stroke", "currentColor"),
                ];
                bars.push(el("rect", &attrs, Vec::new())?);
            }
            drawing.push(series(at, bars)?);
        }
        self.figure("stacked-bar", drawing, self.legend(Swatch::Fill)?, self.table(words)?)
    }
}
