//! Sparklines: a small line without axes, for a number in a table that
//! shows how it got there. The scale goes from about the lowest number to
//! the highest, not from zero, as in a line chart.

use crate::draw::{el, line, num, series, spark_mark, Plot};
use crate::scale::Scale;
use crate::{number, Chart, SparklineWords, Words};
use ui::element::{BuildError, Element};

impl Chart {
    /// The chart as a sparkline: a line with a mark at each number, and no
    /// axes or legend. A missing value leaves a gap. Only the first series is
    /// drawn, like a pie.
    pub fn sparkline(&self, words: &Words, spark: &SparklineWords) -> Result<Element, BuildError> {
        let data = self.series.first();
        let values = data.map_or(&[][..], |series| series.values.as_slice());
        let known: Vec<f64> = values.iter().flatten().copied().collect();
        let (width, height) = (self.width.max(16), self.height.max(8));
        let plot = Plot::tight(self, Scale::of(known.iter().copied(), false));
        let mut drawing = Vec::new();
        let mut summary = None;
        let mut empty = None;
        if known.is_empty() {
            empty = Some(words.missing.to_string());
        } else {
            // The label says the first, last, lowest and highest number.
            let (first, last) = (known[0], *known.last().unwrap());
            let (lowest, highest) = known.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
                (low.min(*value), high.max(*value))
            });
            summary = Some(format!(
                "{} {}, {} {}, {} {}, {} {}",
                spark.first,
                (words.number)(first),
                spark.last,
                (words.number)(last),
                spark.lowest,
                (words.number)(lowest),
                spark.highest,
                (words.number)(highest),
            ));
        }
        if let Some(data) = data {
            let mut path = String::new();
            let mut marks = Vec::new();
            let mut joined = false;
            for (place, value) in data.values.iter().enumerate() {
                if let Some(value) = value {
                    let (x, y) = (plot.x(place), plot.y(*value));
                    path += &format!("{}{} {}", if joined { "L" } else { "M" }, num(x), num(y));
                    marks.push(spark_mark(0, x, y)?);
                }
                joined = value.is_some();
            }
            marks.insert(0, line(&path, 0)?);
            drawing.push(series(0, marks)?);
        }

        let view_box = format!("0 0 {width} {height}");
        let svg = el("svg", &[("data-part", "drawing"), ("viewBox", &view_box), ("aria-hidden", "true")], drawing)?;
        let title = el("figcaption", &[("data-part", "title")], vec![Element::text(&self.title)])?;
        let mut parts = vec![title, svg];
        if let Some(text) = empty {
            parts.push(el("p", &[("data-part", "missing")], vec![Element::text(&text)])?);
        }
        if let Some(text) = summary {
            parts.push(el("p", &[("data-part", "label"), ("style", crate::UNSEEN)], vec![Element::text(&text)])?);
        }
        // The table contains only the first series, the one the drawing shows.
        let name = data.map_or(self.title.as_str(), |series| series.name.as_str());
        let none = vec![None; self.labels.len()];
        let values: &[Option<f64>] = data.map_or(none.as_slice(), |series| series.values.as_slice());
        let rows = self
            .labels
            .iter()
            .enumerate()
            .map(|(at, label)| (label.clone(), vec![number(values[at], words)]))
            .collect();
        let table = self.table_of(&[words.label, name], rows)?;
        parts.push(el("div", &[("data-part", "numbers"), ("style", crate::UNSEEN)], vec![table])?);
        el("figure", &[("data-part", "root"), ("data-chart", "sparkline")], parts)
    }
}
