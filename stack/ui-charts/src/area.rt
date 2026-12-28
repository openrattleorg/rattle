//! Area charts: a filled area under a line, down to zero. A missing value
//! leaves a gap; the area does not guess across it. Zero is always on the
//! scale, as the height of the area is what is compared.

use crate::draw::{el, fill, hatches, mark, num, series, Plot, Swatch};
use crate::scale::Scale;
use crate::{Chart, Words};
use ui::element::{BuildError, Element};

impl Chart {
    /// The chart as filled areas, one for each series.
    pub fn area(&self, words: &Words) -> Result<Element, BuildError> {
        let plot = Plot::new(self, Scale::of(self.numbers(), true));
        let mut drawing = vec![hatches(&self.id, self.series.len())?];
        drawing.extend(plot.axis(self, words)?);
        for (at, data) in self.series.iter().enumerate() {
            let filled = fill(&self.id, at);
            let mut path = String::new();
            let mut marks = Vec::new();
            let zero_y = plot.y(0.0);
            let mut start: Option<f64> = None;
            let mut last_x: Option<f64> = None;
            for (place, value) in data.values.iter().enumerate() {
                if let Some(value) = value {
                    let (x, y) = (plot.x(place), plot.y(*value));
                    if start.is_none() {
                        path += &format!("M{} {}", num(x), num(y));
                        start = Some(x);
                    } else {
                        path += &format!("L{} {}", num(x), num(y));
                    }
                    marks.push(mark(at, x, y)?);
                    last_x = Some(x);
                } else if let (Some(first), Some(last)) = (start, last_x) {
                    path += &format!("L{} {}L{} {}Z", num(last), num(zero_y), num(first), num(zero_y));
                    start = None;
                    last_x = None;
                }
            }
            if let (Some(first), Some(last)) = (start, last_x) {
                path += &format!("L{} {}L{} {}Z", num(last), num(zero_y), num(first), num(zero_y));
            }
            let mut children = vec![el(
                "path",
                &[
                    ("data-part", "area"),
                    ("d", &path),
                    ("fill", &filled),
                    ("fill-opacity", "0.35"),
                    ("stroke", "currentColor"),
                    ("stroke-width", "1"),
                ],
                Vec::new(),
            )?];
            children.extend(marks);
            drawing.push(series(at, children)?);
        }
        self.figure("area", drawing, self.legend(Swatch::Fill)?, self.table(words)?)
    }
}