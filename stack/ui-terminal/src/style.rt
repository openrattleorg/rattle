//! The look of a cell, and the small part of CSS a terminal can show.
//!
//! Owns: `Style`, `Color`, and reading an element's own `style` attribute.
//! Never absorbs: style sheets and classes, which are not read, or layout.
//! A declaration with a value this module doesn't know is skipped, as in a
//! browser.

use ui::element::Node;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    /// One of the terminal's own 16 colors, which the user's theme sets.
    Named(u8),
    Rgb(u8, u8, u8),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub reverse: bool,
    pub strike: bool,
    pub color: Option<Color>,
    pub background: Option<Color>,
}

/// The most rows or columns one length may ask for.
const LONGEST: f64 = 200.0;

/// What an element's `style` says about its box. Lengths are in cells.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Box {
    pub display: Option<Display>,
    pub column: bool,
    pub gap: (usize, usize),
    /// Top, right, bottom, left.
    pub padding: [usize; 4],
    /// Top and bottom.
    pub margin: [Option<usize>; 2],
    pub border: bool,
    pub width: Option<usize>,
    pub grow: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Display {
    None,
    Inline,
    Block,
    Flex,
}

/// The declarations of `node`'s `style` attribute, in order.
fn declarations(node: &Node) -> impl Iterator<Item = (String, String)> {
    let style = node.attrs().iter().find(|(name, _)| name == "style").map_or("", |(_, value)| value);
    style.split(';').filter_map(|declaration| {
        let (name, value) = declaration.split_once(':')?;
        let value = value.trim().trim_end_matches("!important").trim_end();
        Some((name.trim().to_ascii_lowercase(), value.to_ascii_lowercase()))
    })
}

impl Style {
    /// `self`, inherited, with what `node` adds: first its tag, then its
    /// `style`.
    pub fn of(mut self, node: &Node) -> Style {
        match node.tag() {
            "b" | "strong" | "th" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "legend" | "dt" => self.bold = true,
            "i" | "em" | "cite" | "dfn" | "var" => self.italic = true,
            "u" | "ins" => self.underline = true,
            "a" if node.attrs().iter().any(|(name, _)| name == "href") => self.underline = true,
            "s" | "del" => self.strike = true,
            "small" => self.dim = true,
            "mark" => self.reverse = true,
            _ => {}
        }
        for (name, value) in declarations(node) {
            match (name.as_str(), value.as_str()) {
                ("color", value) => self.color = color(value).or(self.color),
                ("background" | "background-color", value) => self.background = color(value).or(self.background),
                ("font-weight", "bold" | "bolder" | "600" | "700" | "800" | "900") => self.bold = true,
                ("font-weight", "normal" | "lighter" | "400") => self.bold = false,
                ("font-style", "italic" | "oblique") => self.italic = true,
                ("font-style", "normal") => self.italic = false,
                ("text-decoration" | "text-decoration-line", "underline") => self.underline = true,
                ("text-decoration" | "text-decoration-line", "line-through") => self.strike = true,
                ("text-decoration" | "text-decoration-line", "none") => {
                    self.underline = false;
                    self.strike = false;
                }
                _ => {}
            }
        }
        self
    }
}

impl Box {
    pub fn of(node: &Node) -> Box {
        let mut found = Box::default();
        for (name, value) in declarations(node) {
            match name.as_str() {
                "display" => {
                    found.display = match value.as_str() {
                        "none" => Some(Display::None),
                        "inline" | "inline-block" => Some(Display::Inline),
                        "block" => Some(Display::Block),
                        "flex" => Some(Display::Flex),
                        _ => found.display,
                    };
                }
                "flex-direction" => found.column = value.starts_with("column"),
                "flex" | "flex-grow" => {
                    let first = value.split_whitespace().next().unwrap_or("");
                    found.grow = value == "auto" || first.parse::<f64>().is_ok_and(|grow| grow > 0.0);
                }
                "gap" => {
                    if let Some([rows, columns, ..]) = sides(&value) {
                        found.gap = (rows, columns);
                    }
                }
                "padding" => found.padding = sides(&value).unwrap_or(found.padding),
                "margin" => {
                    if let Some([top, _, bottom, _]) = sides(&value) {
                        found.margin = [Some(top), Some(bottom)];
                    }
                }
                "border" => found.border = !value.is_empty() && !value.split_whitespace().any(|word| matches!(word, "none" | "0" | "0px")),
                "width" => found.width = length(&value, true).filter(|&width| width > 0).or(found.width),
                _ => {}
            }
        }
        found
    }
}

/// One to four lengths, as `padding` takes them: top, right, bottom, left.
fn sides(value: &str) -> Option<[usize; 4]> {
    let words: Vec<&str> = value.split_whitespace().collect();
    let at = match words.len() {
        1 => [0, 0, 0, 0],
        2 => [0, 1, 0, 1],
        3 => [0, 1, 2, 1],
        4 => [0, 1, 2, 3],
        _ => return None,
    };
    let mut cells = [0; 4];
    for (side, &word) in at.iter().enumerate() {
        // A margin of `auto` takes no room here.
        cells[side] = if words[word] == "auto" { 0 } else { length(words[word], side % 2 == 1)? };
    }
    Some(cells)
}

/// A length in cells. A cell is taken as 8 by 16 pixels, so `1rem` is two
/// columns or one row; `ch` is a column.
fn length(value: &str, across: bool) -> Option<usize> {
    let split = value.find(|c: char| c.is_ascii_alphabetic() || c == '%').unwrap_or(value.len());
    let (number, unit) = value.split_at(split);
    let number: f64 = number.parse().ok()?;
    let pixels = match unit {
        "" if number == 0.0 => 0.0,
        "px" => number,
        "rem" | "em" => number * 16.0,
        "ch" => number * 8.0,
        _ => return None,
    };
    let cells = (pixels / if across { 8.0 } else { 16.0 }).round();
    (cells >= 0.0).then(|| cells.min(LONGEST) as usize)
}

fn color(value: &str) -> Option<Color> {
    let named = match value {
        "black" => 0,
        "maroon" | "darkred" => 1,
        "green" => 2,
        "olive" => 3,
        "navy" => 4,
        "purple" => 5,
        "teal" => 6,
        "silver" => 7,
        "gray" | "grey" => 8,
        "red" => 9,
        "lime" => 10,
        "yellow" => 11,
        "blue" => 12,
        "magenta" | "fuchsia" => 13,
        "cyan" | "aqua" => 14,
        "white" => 15,
        _ => return hex(value.strip_prefix('#')?),
    };
    Some(Color::Named(named))
}

fn hex(digits: &str) -> Option<Color> {
    let nibbles: Vec<u8> = digits.chars().map(|c| c.to_digit(16).map(|digit| digit as u8)).collect::<Option<_>>()?;
    match nibbles[..] {
        [r, g, b] => Some(Color::Rgb(r * 17, g * 17, b * 17)),
        [r1, r0, g1, g0, b1, b0] => Some(Color::Rgb(r1 * 16 + r0, g1 * 16 + g0, b1 * 16 + b0)),
        _ => None,
    }
}
