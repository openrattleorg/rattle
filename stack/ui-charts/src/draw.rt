//! The pieces charts are drawn with: nodes, coordinates, marks, hatching,
//! and the plot with its axis that lines and bars share.

use crate::scale::Scale;
use crate::{Chart, Words};
use ui::element::{BuildError, Element, Node};

pub(crate) fn el(tag: &str, attrs: &[(&str, &str)], children: Vec<Element>) -> Result<Element, BuildError> {
    let node = attrs.iter().try_fold(Node::new(tag)?, |node, (name, value)| node.attr(name, value))?;
    Ok(Element::node(children.into_iter().try_fold(node, Node::child)?))
}

/// A coordinate, to a hundredth.
pub(crate) fn num(value: f64) -> String {
    let rounded = (value * 100.0).round() / 100.0;
    // Adding zero turns -0 into 0.
    format!("{}", rounded + 0.0)
}

/// What a legend shows beside a name.
#[derive(Clone, Copy)]
pub(crate) enum Swatch {
    Line,
    Fill,
    Mark,
}

pub(crate) fn swatch(kind: Swatch, id: &str, series: usize) -> Result<Element, BuildError> {
    let drawn = match kind {
        Swatch::Line => vec![line("M0 8H32", series)?, mark(series, 16.0, 8.0)?],
        Swatch::Fill => {
            vec![el("rect", &[("width", "32"), ("height", "16"), ("fill", &fill(id, series))], Vec::new())?]
        }
        Swatch::Mark => vec![mark(series, 16.0, 8.0)?],
    };
    el("svg", &[("data-part", "swatch"), ("viewBox", "0 0 32 16"), ("width", "32"), ("height", "16")], drawn)
}

/// The line of a series. With the marks, 16 series all look different.
pub(crate) fn line(path: &str, series: usize) -> Result<Element, BuildError> {
    let dashes = ["none", "8 4", "2 3", "12 4 2 4"][(series + series / 4) % 4];
    let attrs = [
        ("data-part", "line"),
        ("d", path),
        ("fill", "none"),
        ("stroke", "currentColor"),
        ("stroke-width", "2"),
        ("stroke-dasharray", dashes),
    ];
    el("path", &attrs, Vec::new())
}

/// The mark of a series around a point: a disc, a square, a triangle or a
/// diamond.
pub(crate) fn mark(series: usize, x: f64, y: f64) -> Result<Element, BuildError> {
    let shape = ["M-4 0a4 4 0 1 0 8 0a4 4 0 1 0 -8 0z", "M-4 -4H4V4H-4z", "M0 -5L5 4H-5z", "M0 -6L6 0L0 6L-6 0z"];
    let place = format!("translate({} {})", num(x), num(y));
    let attrs = [("data-part", "mark"), ("d", shape[series % 4]), ("transform", &place), ("fill", "currentColor")];
    el("path", &attrs, Vec::new())
}

/// A small mark for a sparkline.
pub(crate) fn spark_mark(series: usize, x: f64, y: f64) -> Result<Element, BuildError> {
    let shape = ["M-2 0a2 2 0 1 0 4 0a2 2 0 1 0 -4 0z", "M-2 -2H2V2H-2z", "M0 -3L3 2H-3z", "M0 -3L3 0L0 3L-3 0z"];
    let place = format!("translate({} {})", num(x), num(y));
    let attrs = [("data-part", "mark"), ("d", shape[series % 4]), ("transform", &place), ("fill", "currentColor")];
    el("path", &attrs, Vec::new())
}

fn hatch_id(id: &str, series: usize) -> String {
    let mut safe = String::with_capacity(id.len());
    for &b in id.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.') {
            safe.push(b as char);
        } else if b == b'_' {
            safe.push_str("__");
        } else {
            use std::fmt::Write;
            let _ = write!(&mut safe, "_{b:02x}");
        }
    }
    format!("{safe}-hatch-{series}")
}

/// The first series is filled, the others are hatched.
pub(crate) fn fill(id: &str, series: usize) -> String {
    if series == 0 { "currentColor".to_string() } else { format!("url(#{})", hatch_id(id, series)) }
}

/// The hatching of `count` series: four directions, then the same with
/// wider gaps, and so on, so that no two are alike.
pub(crate) fn hatches(id: &str, count: usize) -> Result<Element, BuildError> {
    let hatch = |series: usize| {
        let turn = format!("rotate({})", [45, 135, 0, 90][(series - 1) % 4]);
        let gap = (6 + (series - 1) / 4 * 5).to_string();
        let stripe = [("width", gap.as_str()), ("height", "3"), ("fill", "currentColor")];
        let attrs = [
            ("id", hatch_id(id, series)),
            ("data-series", series.to_string()),
            ("width", gap.clone()),
            ("height", gap.clone()),
            ("patternUnits", "userSpaceOnUse".to_string()),
            ("patternTransform", turn),
        ];
        let attrs: Vec<(&str, &str)> = attrs.iter().map(|(name, value)| (*name, value.as_str())).collect();
        el("pattern", &attrs, vec![el("rect", &stripe, Vec::new())?])
    };
    el("defs", &[], (1..count).map(hatch).collect::<Result<_, _>>()?)
}

/// What belongs to one series, for its colour.
pub(crate) fn series(at: usize, children: Vec<Element>) -> Result<Element, BuildError> {
    el("g", &[("data-part", "series"), ("data-series", &at.to_string())], children)
}

pub(crate) fn words_at(part: &str, x: f64, y: f64, anchor: &str, text: &str) -> Result<Element, BuildError> {
    let (x, y) = (num(x), num(y));
    let attrs =
        [("data-part", part), ("x", x.as_str()), ("y", y.as_str()), ("text-anchor", anchor), ("fill", "currentColor")];
    el("text", &attrs, vec![Element::text(text)])
}

/// The room for the numbers left of the plot and the labels below it.
const LEFT: f64 = 64.0;
const BELOW: f64 = 28.0;
/// Room above and to the right, for half a number or label.
const EDGE: f64 = 16.0;
/// The least room for a label, so that they do not run into each other.
const LABEL: f64 = 72.0;

/// Where lines and bars are drawn.
pub(crate) struct Plot {
    pub(crate) scale: Scale,
    /// The room of one label.
    pub(crate) band: f64,
    pub(crate) left: f64,
    pub(crate) below: f64,
    pub(crate) edge: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

impl Plot {
    pub(crate) fn new(chart: &Chart, scale: Scale) -> Plot {
        Self::with_margins(chart, scale, LEFT, BELOW, EDGE, 160, 120)
    }

    /// A plot with no axis margins, for a sparkline.
    pub(crate) fn tight(chart: &Chart, scale: Scale) -> Plot {
        Self::with_margins(chart, scale, 2.0, 2.0, 2.0, 16, 8)
    }

    fn with_margins(
        chart: &Chart,
        scale: Scale,
        left: f64,
        below: f64,
        edge: f64,
        min_width: u32,
        min_height: u32,
    ) -> Plot {
        let (width, height) = (f64::from(chart.width.max(min_width)), f64::from(chart.height.max(min_height)));
        let band = (width - left - edge) / chart.labels.len().max(1) as f64;
        Plot { scale, band, left, below, edge, width, height }
    }

    /// The middle of the room of label `at`.
    pub(crate) fn x(&self, at: usize) -> f64 {
        self.left + (at as f64 + 0.5) * self.band
    }

    pub(crate) fn y(&self, number: f64) -> f64 {
        let bottom = self.height - self.below;
        bottom - self.scale.share(number) * (bottom - self.edge)
    }

    /// The axis: a line across at each round number, and the labels, as many
    /// as there is room for. Without any number it says so.
    pub(crate) fn axis(&self, chart: &Chart, words: &Words) -> Result<Vec<Element>, BuildError> {
        let mut parts = Vec::new();
        for tick in self.scale.ticks() {
            let path = format!("M{} {}H{}", num(self.left), num(self.y(tick)), num(self.width - self.edge));
            let part = if tick == 0.0 { "zero" } else { "grid" };
            let faint = if tick == 0.0 { "1" } else { "0.2" };
            let attrs = [("data-part", part), ("d", &path), ("stroke", "currentColor"), ("stroke-opacity", faint)];
            parts.push(el("path", &attrs, Vec::new())?);
            parts.push(words_at("number", self.left - 8.0, self.y(tick) + 4.0, "end", &(words.number)(tick))?);
        }
        let every = (LABEL / self.band).ceil().max(1.0) as usize;
        for (at, label) in chart.labels.iter().enumerate().step_by(every) {
            parts.push(words_at("label", self.x(at), self.height - 8.0, "middle", label)?);
        }
        if chart.numbers().next().is_none() {
            parts.push(words_at("missing", self.width / 2.0, self.height / 2.0, "middle", words.missing)?);
        }
        Ok(parts)
    }
}
