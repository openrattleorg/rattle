//! Layout: an element tree to rows of cells.
//!
//! Owns: `Cell`, `Page` and `layout`: blocks under each other, text wrapped
//! between words, lists, tables, a flex row or column, boxes and controls.
//! Never absorbs: which cells to send (`paint`), or what a key does.
//! The properties it keeps, tested in `tests/layout.rs`: no row is wider than
//! the page; no character that could drive a terminal is in a cell; a wide
//! character is never cut in half; each cell knows the element it belongs to.

use std::collections::HashMap;
use crate::fields::{Drafts, Kind, attr, checked, kind, options, value};
use crate::style::{Box as Shape, Display, Style};
use crate::width::{cluster_width, clusters, drives_terminal};
use ui::diff::Path;
use ui::element::{Element, Node};

#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    /// The character, or `TAIL`.
    pub lead: char,
    /// What is drawn over it or joined to it.
    pub marks: String,
    pub style: Style,
    /// An index into `Page::owners`.
    owner: usize,
    /// The caret of the focused field stands on this cell.
    pub caret: bool,
}

/// In the second cell of a wide character.
pub const TAIL: char = '\0';

pub type Row = Vec<Cell>;

/// What a person has done to the page.
pub struct Look<'a> {
    pub drafts: &'a Drafts,
    pub focus: Option<&'a Path>,
    /// Where the caret is in the focused field, in bytes.
    pub caret: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Page {
    pub rows: Vec<Row>,
    owners: Vec<Path>,
}

impl Page {
    /// The innermost element drawn at a cell.
    pub fn at(&self, x: usize, y: usize) -> Option<&Path> {
        self.rows.get(y)?.get(x).map(|cell| &self.owners[cell.owner])
    }

    /// The first and last row that `path` or what is in it takes.
    pub fn span(&self, path: &[usize]) -> Option<(usize, usize)> {
        let inside = |row: &Row| row.iter().any(|cell| self.owners[cell.owner].starts_with(path));
        Some((self.rows.iter().position(inside)?, self.rows.iter().rposition(inside)?))
    }

    /// Every element with a cell of its own, sorted by path.
    pub fn drawn(&self) -> Vec<&Path> {
        let mut seen = vec![false; self.owners.len()];
        for cell in self.rows.iter().flatten() {
            seen[cell.owner] = true;
        }
        let mut drawn: Vec<&Path> = self.owners.iter().zip(seen).filter(|(_, seen)| *seen).map(|(path, _)| path).collect();
        drawn.sort();
        drawn
    }

    /// Column and row of the caret.
    pub fn caret(&self) -> Option<(usize, usize)> {
        self.rows.iter().enumerate().find_map(|(y, row)| row.iter().position(|cell| cell.caret).map(|x| (x, y)))
    }
}

/// Lays `root` out in `width` columns, on as many rows as it needs.
pub fn layout(root: &Element, width: usize, look: &Look<'_>) -> Page {
    let width = width.max(1);
    let mut layout = Layout { look, owners: vec![Path::new()], measuring: false, room: width, natural_cache: HashMap::new() };
    let ink = Ink { style: Style::default(), owner: 0, pre: false, ordered: false };
    let rows = layout.flow(&[Part { element: root, path: Path::new() }], width, ink);
    Page { rows, owners: layout.owners }
}

/// How what is drawn next looks, and whose it is.
#[derive(Clone, Copy)]
struct Ink {
    style: Style,
    owner: usize,
    /// White space and line breaks are kept.
    pre: bool,
    /// List items are numbered.
    ordered: bool,
}

struct Part<'e> {
    element: &'e Element,
    path: Path,
}

fn parts<'e>(node: &'e Node, path: &[usize]) -> Vec<Part<'e>> {
    let part = |(index, element)| {
        let mut path = path.to_vec();
        path.push(index);
        Part { element, path }
    };
    node.children().iter().enumerate().map(part).collect()
}

/// A piece of a line, before it is wrapped.
enum Item {
    /// The cells of one character.
    Text(Vec<Cell>),
    Space(Cell),
    Break,
    /// Cells kept on one line where they fit.
    Whole(Vec<Cell>),
}

fn blank(ink: Ink) -> Cell {
    Cell { lead: ' ', marks: String::new(), style: ink.style, owner: ink.owner, caret: false }
}

/// The cells of one character. One that could drive the terminal is shown as
/// U+FFFD, and a mark with nothing to stand on is left out.
fn cells(cluster: &str, ink: Ink) -> Vec<Cell> {
    let mut chars = cluster.chars();
    let Some(lead) = chars.next() else { return Vec::new() };
    if drives_terminal(lead) {
        return vec![Cell { lead: char::REPLACEMENT_CHARACTER, ..blank(ink) }];
    }
    let first = Cell { lead, marks: chars.collect(), ..blank(ink) };
    match cluster_width(cluster) {
        0 => Vec::new(),
        1 => vec![first],
        _ => vec![first, Cell { lead: TAIL, ..blank(ink) }],
    }
}

fn line(text: &str, ink: Ink) -> Vec<Cell> {
    clusters(text).flat_map(|cluster| cells(cluster, ink)).collect()
}

/// Makes `row` exactly `width` cells: cut, or filled with `fill`.
fn fit(row: &mut Row, width: usize, fill: &Cell) {
    if row.get(width).is_some_and(|cell| cell.lead == TAIL) {
        row.truncate(width - 1);
    }
    row.resize(width, fill.clone());
}

/// Makes a row of the page as wide as the terminal.
pub fn fill(row: &mut Row, width: usize) {
    let blank = Cell { lead: ' ', marks: String::new(), style: Style::default(), owner: 0, caret: false };
    fit(row, width, &blank);
}

/// Breaks a run of items into rows of at most `width` cells.
fn wrap(items: Vec<Item>, width: usize) -> Vec<Row> {
    let mut lines = Lines { rows: Vec::new(), row: Vec::new(), word: Vec::new(), space: None, width };
    for item in items {
        match item {
            // A line may break on both sides of a wide character.
            Item::Text(cells) if cells.len() > 1 => {
                lines.end_word();
                lines.word = cells;
                lines.end_word();
            }
            Item::Text(cells) => lines.word.extend(cells),
            Item::Space(cell) => {
                lines.end_word();
                if !lines.row.is_empty() && lines.space.is_none() {
                    lines.space = Some(cell);
                }
            }
            Item::Break => {
                lines.end_word();
                lines.end_row();
            }
            Item::Whole(cells) => {
                lines.end_word();
                lines.word = cells;
                lines.end_word();
            }
        }
    }
    lines.end_word();
    if !lines.row.is_empty() {
        lines.end_row();
    }
    lines.rows
}

struct Lines {
    rows: Vec<Row>,
    row: Row,
    word: Vec<Cell>,
    space: Option<Cell>,
    width: usize,
}

impl Lines {
    fn end_row(&mut self) {
        self.space = None;
        self.rows.push(std::mem::take(&mut self.row));
    }

    fn end_word(&mut self) {
        if self.word.is_empty() {
            return;
        }
        let needed = self.row.len() + usize::from(self.space.is_some()) + self.word.len();
        if needed > self.width && !self.row.is_empty() {
            self.end_row();
        }
        self.row.extend(self.space.take());
        self.row.append(&mut self.word);
        // A word longer than a line is cut, but not inside a character.
        while self.row.len() > self.width {
            let mut cut = self.width;
            if self.row[cut].lead == TAIL {
                cut -= 1;
            }
            if cut == 0 {
                // A wide character on a page of one column.
                self.row[0] = Cell { lead: char::REPLACEMENT_CHARACTER, marks: String::new(), ..self.row[0].clone() };
                self.row.remove(1);
                continue;
            }
            let rest = self.row.split_off(cut);
            self.end_row();
            self.row = rest;
        }
    }
}

/// Blocks under each other. Of two margins that meet, the larger counts, and
/// none is kept at either end.
#[derive(Default)]
struct Stack {
    rows: Vec<Row>,
    below: usize,
}

impl Stack {
    fn push(&mut self, rows: Vec<Row>, above: usize, below: usize) {
        if rows.is_empty() {
            return;
        }
        if !self.rows.is_empty() {
            let gap = self.rows.len() + self.below.max(above);
            self.rows.resize(gap, Row::new());
        }
        self.rows.extend(rows);
        self.below = below;
    }
}

fn drawn(node: &Node) -> bool {
    let absent = match node.tag() {
        "head" | "title" | "meta" | "link" | "base" | "style" | "script" | "template" | "noscript" | "datalist"
        | "svg" | "canvas" | "video" | "audio" | "iframe" | "object" | "embed" | "map" | "colgroup" | "col" => true,
        "input" => kind(node).is_none(),
        "dialog" => attr(node, "open").is_none(),
        _ => false,
    };
    !absent && attr(node, "hidden").is_none() && Shape::of(node).display != Some(Display::None)
}

fn is_block(node: &Node) -> bool {
    match Shape::of(node).display {
        Some(Display::Block | Display::Flex) => return true,
        _ if node.tag() == "textarea" => return true,
        _ if kind(node).is_some() => return false,
        Some(Display::Inline) => {}
        _ => {
            if matches!(
                node.tag(),
                "html" | "body" | "div" | "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "li" | "dl"
                    | "dt" | "dd" | "menu" | "table" | "caption" | "pre" | "blockquote" | "hr" | "form" | "fieldset"
                    | "legend" | "section" | "article" | "aside" | "header" | "footer" | "main" | "nav" | "figure"
                    | "figcaption" | "address" | "details" | "summary" | "dialog" | "search" | "hgroup"
            ) {
                return true;
            }
        }
    }
    // A block inside an inline element makes a block of it.
    node.children().iter().any(|child| matches!(child, Element::Node(child) if drawn(child) && is_block(child)))
}

/// The box of a node: what its tag gives it, then what its `style` says.
fn shape(node: &Node) -> Shape {
    let mut shape = Shape::of(node);
    let styled = |name: &str| attr(node, "style").is_some_and(|style| style.to_ascii_lowercase().contains(name));
    match node.tag() {
        "blockquote" | "dd" if !styled("padding") => shape.padding[3] = 2,
        "fieldset" | "dialog" if !styled("border") => shape.border = true,
        _ => {}
    }
    shape
}

fn margins(node: &Node, shape: &Shape) -> (usize, usize) {
    let spaced = matches!(
        node.tag(),
        "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "dl" | "menu" | "pre" | "blockquote" | "table" | "figure"
    );
    let own = usize::from(spaced);
    (shape.margin[0].unwrap_or(own), shape.margin[1].unwrap_or(own))
}

fn number(node: &Node, name: &str) -> Option<f64> {
    attr(node, name)?.trim().parse().ok().filter(|number: &f64| number.is_finite())
}

/// How many cells or rows a control's own attribute asks for.
fn count(node: &Node, name: &str, or: usize) -> usize {
    attr(node, name).and_then(|count| count.trim().parse().ok()).filter(|&count| count > 0).unwrap_or(or).min(200)
}

/// A bar for `progress`, `meter` and an element whose role is a slider or a
/// progress bar, which has no text of its own.
fn bar(node: &Node, ink: Ink) -> Option<Vec<Cell>> {
    const LENGTH: f64 = 20.0;
    let native = matches!(node.tag(), "progress" | "meter");
    if !native && (!matches!(attr(node, "role"), Some("slider" | "progressbar" | "meter")) || !node.children().is_empty()) {
        return None;
    }
    let of = |name: &str, aria: &str| number(node, if native { name } else { aria });
    let low = of("min", "aria-valuemin").unwrap_or(0.0);
    let high = of("max", "aria-valuemax").unwrap_or(if native { 1.0 } else { 100.0 });
    let Some(now) = of("value", "aria-valuenow") else { return Some(line("[working]", ink)) };
    let share = if !(high > low) || now <= low {
        0.0
    } else if now >= high {
        1.0
    } else {
        let span = high - low;
        let raw = if span.is_finite() {
            (now - low) / span
        } else {
            (now / 2.0 - low / 2.0) / (high / 2.0 - low / 2.0)
        };
        if raw.is_finite() { raw.clamp(0.0, 1.0) } else { 0.0 }
    };
    let full = (share * LENGTH).round() as usize;
    let text = format!("{}{} {}%", "\u{2588}".repeat(full), "\u{2591}".repeat(LENGTH as usize - full), (share * 100.0).round());
    Some(line(&text, ink))
}

/// Takes from the widest until `widths` fit in `room`, which has at least one
/// column for each.
fn shrink(widths: &mut [usize], room: usize) {
    for width in widths.iter_mut() {
        *width = (*width).min(room);
    }
    while widths.iter().sum::<usize>() > room
        && let Some(widest) = widths.iter_mut().rev().max()
    {
        *widest -= 1;
    }
}

struct Layout<'a> {
    look: &'a Look<'a>,
    owners: Vec<Path>,
    /// Only sizes are wanted: no owner is written down.
    measuring: bool,
    /// The columns of the block being laid out.
    room: usize,
    /// Memoized natural widths for blocks, preventing exponential recomputation on nested flex rows.
    natural_cache: HashMap<(Path, usize, bool, bool), usize>,
}

impl Layout<'_> {
    /// The ink inside `node`.
    fn enter(&mut self, node: &Node, path: &Path, mut ink: Ink) -> Ink {
        ink.style = ink.style.of(node);
        ink.style.dim |= attr(node, "disabled").is_some();
        // The caret shows the focus of a text field.
        if self.look.focus == Some(path) && !matches!(kind(node), Some(Kind::Text | Kind::Area)) {
            ink.style.reverse = !ink.style.reverse;
        }
        if !self.measuring {
            ink.owner = self.owners.len();
            self.owners.push(path.clone());
        }
        ink.pre |= node.tag() == "pre";
        if matches!(node.tag(), "ol" | "ul" | "menu") {
            ink.ordered = node.tag() == "ol";
        }
        ink
    }

    fn flow(&mut self, parts: &[Part<'_>], width: usize, ink: Ink) -> Vec<Row> {
        let mut stack = Stack::default();
        let mut run = Vec::new();
        let mut items = 0;
        for part in parts {
            match part.element {
                Element::Node(node) if !drawn(node) => {}
                Element::Node(node) if is_block(node) => {
                    stack.push(wrap(std::mem::take(&mut run), width), 0, 0);
                    let (above, below) = margins(node, &shape(node));
                    let marker = marker(node, ink, &mut items);
                    stack.push(self.block(node, &part.path, width, ink, &marker), above, below);
                }
                element => self.inline(element, &part.path, ink, &mut run),
            }
        }
        stack.push(wrap(run, width), 0, 0);
        stack.rows
    }

    fn inline(&mut self, element: &Element, path: &Path, ink: Ink, out: &mut Vec<Item>) {
        let node = match element {
            Element::Text(text) => return push_text(text, ink, out),
            Element::Node(node) if !drawn(node) => return,
            Element::Node(node) => node,
        };
        if node.tag() == "br" {
            return out.push(Item::Break);
        }
        let ink = self.enter(node, path, ink);
        if let Some(cells) = self.whole(node, path, ink) {
            return out.push(Item::Whole(cells));
        }
        for part in parts(node, path) {
            self.inline(part.element, &part.path, ink, out);
        }
    }

    /// The cells of a control, a picture's text or a bar. `None` for others.
    fn whole(&mut self, node: &Node, path: &Path, ink: Ink) -> Option<Vec<Cell>> {
        let draft = self.look.drafts.get(path);
        let text = match kind(node) {
            None if node.tag() == "img" => match attr(node, "alt") {
                Some("") => String::new(),
                alt => format!("[{}]", alt.unwrap_or("image")),
            },
            None => return bar(node, ink),
            Some(Kind::Area) => return None,
            Some(Kind::Text) => return Some(self.field(node, path, ink)),
            Some(Kind::Check) => (if checked(node, draft) { "[x]" } else { "[ ]" }).to_string(),
            Some(Kind::Radio) => (if checked(node, draft) { "(*)" } else { "( )" }).to_string(),
            Some(Kind::File) => "[no file]".to_string(),
            Some(Kind::Select) => {
                let now = value(node, draft);
                let label = options(node).into_iter().find(|option| option.value == now).map(|option| option.label);
                format!("[{} \u{25be}]", label.unwrap_or_default())
            }
            Some(Kind::Button) if node.tag() == "input" => {
                let or = match attr(node, "type") {
                    Some("submit") => "Submit",
                    Some("reset") => "Reset",
                    _ => "",
                };
                format!("[ {} ]", attr(node, "value").or(attr(node, "alt")).unwrap_or(or))
            }
            Some(Kind::Button) => {
                let mut items = Vec::new();
                for part in parts(node, path) {
                    self.inline(part.element, &part.path, ink, &mut items);
                }
                let mut cells = line(
                    match attr(node, "aria-checked") {
                        Some("true") => "[x] ",
                        Some(_) => "[ ] ",
                        None => "[ ",
                    },
                    ink,
                );
                for row in wrap(items, usize::MAX) {
                    cells.extend(row);
                    cells.push(blank(ink));
                }
                if attr(node, "aria-checked").is_none() {
                    cells.push(Cell { lead: ']', ..blank(ink) });
                }
                return Some(cells);
            }
        };
        Some(line(&text, ink))
    }

    /// One line of text, moved so that the caret is seen.
    fn field(&mut self, node: &Node, path: &Path, ink: Ink) -> Vec<Cell> {
        let mut text = value(node, self.look.drafts.get(path));
        let secret = attr(node, "type").is_some_and(|kind| kind.eq_ignore_ascii_case("password"));
        let shown = |text: &str| if secret { "\u{2022}".repeat(clusters(text).count()) } else { text.to_string() };
        let width = count(node, "size", 20).min(self.room);
        let ink = Ink { style: Style { underline: true, ..ink.style }, ..ink };
        let focused = self.look.focus == Some(path);
        let caret = crate::fields::Edit::new(text.clone(), self.look.caret).caret;
        let caret = line(&shown(&text[..caret]), ink).len();
        let mut cells = line(&shown(&text), ink);
        if text.is_empty() {
            text = attr(node, "placeholder").unwrap_or("").to_string();
            cells = line(&text, Ink { style: Style { dim: true, ..ink.style }, ..ink });
        }
        let start = if focused { (caret + 1).saturating_sub(width) } else { 0 };
        cells.drain(..start.min(cells.len()));
        if cells.first().is_some_and(|cell| cell.lead == TAIL) {
            cells[0].lead = ' ';
        }
        fit(&mut cells, width, &blank(ink));
        if focused {
            cells[caret - start].caret = true;
        }
        cells
    }

    fn area(&mut self, node: &Node, path: &Path, ink: Ink) -> Vec<Row> {
        let text = value(node, self.look.drafts.get(path));
        let width = count(node, "cols", 40).min(self.room);
        let ink = Ink { style: Style { underline: true, ..ink.style }, ..ink };
        let caret = (self.look.focus == Some(path)).then(|| crate::fields::Edit::new(text.clone(), self.look.caret).caret);
        let mut rows = vec![Row::new()];
        let mut at = 0;
        // The space at the end is where the caret stands after the text.
        for cluster in clusters(&text).chain([" "]) {
            let mut drawn = if matches!(cluster, "\n" | "\t") { vec![blank(ink)] } else { cells(cluster, ink) };
            if rows[rows.len() - 1].len() + drawn.len() > width {
                // The end of a full line takes a cell only for the caret.
                if cluster == "\n" && caret != Some(at) {
                    drawn.clear();
                } else {
                    rows.push(Row::new());
                }
            }
            if let Some(cell) = drawn.first_mut() {
                cell.caret = caret == Some(at);
            }
            at += cluster.len();
            rows.last_mut().expect("a row was pushed").append(&mut drawn);
            if cluster == "\n" {
                rows.push(Row::new());
            }
        }
        rows.resize(rows.len().max(count(node, "rows", 2)), Row::new());
        for row in &mut rows {
            fit(row, width, &blank(ink));
        }
        rows
    }

    fn block(&mut self, node: &Node, path: &Path, width: usize, ink: Ink, marker: &str) -> Vec<Row> {
        let shape = shape(node);
        let width = shape.width.map_or(width, |own| own.min(width));
        let ink = self.enter(node, path, ink);
        let mark = line(marker, ink);
        let edge = usize::from(shape.border);
        let [top, right, bottom, left] = shape.padding;
        let inner = width.saturating_sub(2 * edge + left + right + mark.len()).max(1);
        let outer = std::mem::replace(&mut self.room, inner);
        let mut inside = self.inside(node, path, inner, &shape, ink);
        self.room = outer;
        if inside.is_empty() && !mark.is_empty() {
            inside.push(Row::new());
        }
        let blank = blank(ink);
        let drawn = |lead: char| Cell { lead, ..blank.clone() };
        let above = std::iter::repeat_n(Row::new(), top);
        let below = std::iter::repeat_n(Row::new(), bottom);
        let first = top;
        let mut rows = Vec::new();
        for (index, mut content) in above.chain(inside).chain(below).enumerate() {
            fit(&mut content, inner, &blank);
            let mut row = Row::new();
            row.extend(shape.border.then(|| drawn('\u{2502}')));
            row.resize(row.len() + left, blank.clone());
            if index == first {
                row.extend(mark.iter().cloned());
            } else {
                row.resize(row.len() + mark.len(), blank.clone());
            }
            row.append(&mut content);
            row.resize(row.len() + right, blank.clone());
            row.extend(shape.border.then(|| drawn('\u{2502}')));
            rows.push(row);
        }
        if shape.border {
            let side = |from: char, to: char| {
                let mut row = vec![drawn('\u{2500}'); inner + left + right + mark.len() + 2];
                row[0] = drawn(from);
                *row.last_mut().expect("it has two ends") = drawn(to);
                row
            };
            rows.insert(0, side('\u{250c}', '\u{2510}'));
            rows.push(side('\u{2514}', '\u{2518}'));
        }
        for row in &mut rows {
            fit(row, width, &blank);
        }
        rows
    }

    /// What is inside a block's padding.
    fn inside(&mut self, node: &Node, path: &Path, width: usize, shape: &Shape, ink: Ink) -> Vec<Row> {
        if node.tag() == "hr" {
            return vec![vec![Cell { lead: '\u{2500}', ..blank(ink) }; width]];
        }
        if node.tag() == "textarea" {
            return self.area(node, path, ink);
        }
        if let Some(cells) = self.whole(node, path, ink) {
            return wrap(vec![Item::Whole(cells)], width);
        }
        if node.tag() == "table" {
            return self.table(node, path, width, ink);
        }
        let parts = parts(node, path);
        if shape.display != Some(Display::Flex) {
            return self.flow(&parts, width, ink);
        }
        let parts: Vec<Part<'_>> = parts.into_iter().filter(|part| takes_room(part.element)).collect();
        if !shape.column {
            return self.side_by_side(&parts, width, shape.gap.1, ink);
        }
        let mut stack = Stack::default();
        for part in parts {
            stack.push(self.flow(&[part], width, ink), shape.gap.0, shape.gap.0);
        }
        stack.rows
    }

    /// A flex row. What does not fit is shrunk, not wrapped.
    fn side_by_side(&mut self, parts: &[Part<'_>], width: usize, gap: usize, ink: Ink) -> Vec<Row> {
        let room = width.saturating_sub(gap * parts.len().saturating_sub(1)).max(parts.len());
        let mut widths: Vec<usize> = parts.iter().map(|part| self.natural(part, ink).max(1)).collect();
        shrink(&mut widths, room);
        let grows: Vec<usize> =
            (0..parts.len()).filter(|&at| matches!(parts[at].element, Element::Node(node) if Shape::of(node).grow)).collect();
        let left = room.saturating_sub(widths.iter().sum());
        for (nth, &at) in grows.iter().enumerate() {
            widths[at] += left / grows.len() + usize::from(nth < left % grows.len());
        }
        let columns = parts.iter().zip(&widths).map(|(part, &width)| self.column(std::slice::from_ref(part), width, ink)).collect();
        join(columns, &widths, gap, ink)
    }

    /// Rows for one column, with the ink that fills what they leave.
    fn column(&mut self, parts: &[Part<'_>], width: usize, ink: Ink) -> (Vec<Row>, Ink) {
        let outer = std::mem::replace(&mut self.room, width);
        let rows = self.flow(parts, width, ink);
        self.room = outer;
        (rows, ink)
    }

    fn table(&mut self, node: &Node, path: &Path, width: usize, ink: Ink) -> Vec<Row> {
        const GAP: usize = 2;
        let mut lines = Vec::new();
        let mut stack = Stack::default();
        self.table_rows(node, path, width, ink, &mut lines, &mut stack);
        let mut widths = self.column_widths(&lines);
        let room = width.saturating_sub(GAP * widths.len().saturating_sub(1)).max(widths.len());
        shrink(&mut widths, room);
        for (row, cells) in lines {
            let columns = cells
                .iter()
                .zip(&widths)
                .map(|(cell, &width)| {
                    let Element::Node(node) = cell.element else { return (Vec::new(), row) };
                    let ink = self.enter(node, &cell.path, row);
                    self.column(&parts(node, &cell.path), width, ink)
                })
                .collect();
            stack.push(join(columns, &widths, GAP, row), 0, 0);
        }
        stack.rows
    }

    /// Finds the rows of a table, in its sections too, and draws the caption.
    fn table_rows<'e>(
        &mut self, node: &'e Node, path: &Path, width: usize, ink: Ink, lines: &mut Vec<(Ink, Vec<Part<'e>>)>, above: &mut Stack,
    ) {
        for part in parts(node, path) {
            let Element::Node(child) = part.element else { continue };
            match child.tag() {
                _ if !drawn(child) => {}
                "thead" | "tbody" | "tfoot" => {
                    let ink = self.enter(child, &part.path, ink);
                    self.table_rows(child, &part.path, width, ink, lines, above);
                }
                "tr" => {
                    let ink = self.enter(child, &part.path, ink);
                    let cells = parts(child, &part.path).into_iter();
                    let cells = cells.filter(|cell| matches!(cell.element, Element::Node(cell) if drawn(cell)));
                    lines.push((ink, cells.collect()));
                }
                _ => above.push(self.flow(&[part], width, ink), 0, 0),
            }
        }
    }

    fn column_widths(&mut self, lines: &[(Ink, Vec<Part<'_>>)]) -> Vec<usize> {
        let mut widths = Vec::new();
        for (ink, cells) in lines {
            widths.resize(widths.len().max(cells.len()), 1);
            for (width, cell) in widths.iter_mut().zip(cells) {
                let Element::Node(node) = cell.element else { continue };
                *width = self.natural_flow(&parts(node, &cell.path), *ink).max(*width);
            }
        }
        widths
    }

    /// The columns `part` takes when nothing makes it wrap.
    fn natural(&mut self, part: &Part<'_>, ink: Ink) -> usize {
        self.natural_flow(std::slice::from_ref(part), ink)
    }

    fn natural_flow(&mut self, parts: &[Part<'_>], ink: Ink) -> usize {
        let outer = std::mem::replace(&mut self.measuring, true);
        let widest = |items| wrap(items, usize::MAX).iter().map(Vec::len).max().unwrap_or(0);
        let mut most = 0;
        let mut run = Vec::new();
        let mut items = 0;
        for part in parts {
            match part.element {
                Element::Node(node) if !drawn(node) => {}
                Element::Node(node) if is_block(node) => {
                    let marker = marker(node, ink, &mut items);
                    let block = self.natural_block(node, &part.path, ink) + line(&marker, ink).len();
                    most = most.max(widest(std::mem::take(&mut run))).max(block);
                }
                element => self.inline(element, &part.path, ink, &mut run),
            }
        }
        self.measuring = outer;
        most.max(widest(run))
    }

    fn natural_block(&mut self, node: &Node, path: &Path, ink: Ink) -> usize {
        let key = (path.clone(), self.room, ink.pre, ink.ordered);
        if let Some(&cached) = self.natural_cache.get(&key) {
            return cached;
        }
        let shape = shape(node);
        let result = if let Some(width) = shape.width {
            width
        } else {
            let ink = self.enter(node, path, ink);
            let around = 2 * usize::from(shape.border) + shape.padding[1] + shape.padding[3];
            let children = parts(node, path);
            around
                + if node.tag() == "textarea" {
                    count(node, "cols", 40)
                } else if let Some(cells) = self.whole(node, path, ink) {
                    cells.len()
                } else if node.tag() == "table" {
                    let (mut lines, mut above) = (Vec::new(), Stack::default());
                    self.table_rows(node, path, self.room, ink, &mut lines, &mut above);
                    let widths = self.column_widths(&lines);
                    widths.iter().sum::<usize>() + 2 * widths.len().saturating_sub(1)
                } else if shape.display == Some(Display::Flex) && !shape.column {
                    let widths: Vec<usize> =
                        children.iter().filter(|part| takes_room(part.element)).map(|part| self.natural(part, ink).max(1)).collect();
                    widths.iter().sum::<usize>() + shape.gap.1 * widths.len().saturating_sub(1)
                } else {
                    self.natural_flow(&children, ink)
                }
        };
        self.natural_cache.insert(key, result);
        result
    }
}

/// White space between two flex items is not an item.
fn takes_room(element: &Element) -> bool {
    match element {
        Element::Text(text) => !text.trim().is_empty(),
        Element::Node(node) => drawn(node),
    }
}

/// What stands before a list item.
fn marker(node: &Node, ink: Ink, items: &mut usize) -> String {
    if node.tag() != "li" {
        return String::new();
    }
    *items += 1;
    if ink.ordered { format!("{items}. ") } else { "\u{2022} ".to_string() }
}

/// Puts columns next to each other, each as high as the highest.
fn join(columns: Vec<(Vec<Row>, Ink)>, widths: &[usize], gap: usize, ink: Ink) -> Vec<Row> {
    let height = columns.iter().map(|(rows, _)| rows.len()).max().unwrap_or(0);
    let mut joined = vec![Row::new(); height];
    for (at, ((mut rows, own), &width)) in columns.into_iter().zip(widths).enumerate() {
        rows.resize(height, Row::new());
        for (row, mut part) in joined.iter_mut().zip(rows) {
            if at > 0 {
                row.resize(row.len() + gap, blank(ink));
            }
            fit(&mut part, width, &blank(own));
            row.append(&mut part);
        }
    }
    joined
}

fn push_text(text: &str, ink: Ink, out: &mut Vec<Item>) {
    for cluster in clusters(text) {
        match cluster {
            "\n" if ink.pre => out.push(Item::Break),
            "\r" if ink.pre => {}
            "\t" if ink.pre => {
                let since = out.iter().rev().take_while(|item| !matches!(item, Item::Break));
                let column: usize = since.map(|item| if let Item::Text(cells) = item { cells.len() } else { 1 }).sum();
                out.extend((column % 8..8).map(|_| Item::Text(vec![blank(ink)])));
            }
            " " | "\n" | "\t" | "\r" | "\x0c" if !ink.pre => out.push(Item::Space(blank(ink))),
            _ => out.push(Item::Text(cells(cluster, ink))),
        }
    }
}
