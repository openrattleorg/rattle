use super::{Random, el, t};
use crate::fields::Drafts;
use crate::layout::{Look, TAIL, fill, layout};
use crate::paint::{Colors, Frame, paint};
use crate::width::char_width;
use ui::element::Element;

fn frame(root: &Element, columns: usize, lines: usize) -> Frame {
    let mut rows = layout(root, columns, &Look { drafts: &Drafts::new(), focus: None, caret: 0 }).rows;
    rows.resize(lines, Vec::new());
    rows.iter_mut().for_each(|row| fill(row, columns));
    Frame { rows, cursor: None }
}

/// Enough of a terminal to show a frame: the text and the style codes of each
/// cell. It fails on any sequence that `paint` has no reason to send.
struct Terminal {
    cells: Vec<Vec<(String, String)>>,
    at: (usize, usize),
    style: String,
    cursor: bool,
}

impl Terminal {
    fn new(columns: usize, lines: usize) -> Terminal {
        Terminal { cells: vec![vec![("?".into(), String::new()); columns]; lines], at: (0, 0), style: String::new(), cursor: true }
    }

    fn show(&mut self, bytes: &str) {
        let mut rest = bytes.chars().peekable();
        while let Some(c) = rest.next() {
            if c != '\x1b' {
                self.put(c);
                continue;
            }
            assert_eq!(rest.next(), Some('['));
            let mut arguments = String::new();
            while rest.peek().is_some_and(|c| !c.is_ascii_alphabetic()) {
                arguments.extend(rest.next());
            }
            let empty = || (" ".to_string(), String::new());
            match (rest.next().expect("a final byte"), arguments.as_str()) {
                ('H', at) => {
                    let (y, x) = at.split_once(';').expect("two numbers");
                    self.at = (x.parse::<usize>().unwrap() - 1, y.parse::<usize>().unwrap() - 1);
                }
                ('J', "2") => self.cells.iter_mut().flatten().for_each(|cell| *cell = empty()),
                ('K', "2") => self.cells[self.at.1].iter_mut().for_each(|cell| *cell = empty()),
                ('m', codes) => {
                    let codes = codes.strip_prefix('0').expect("each style starts from none");
                    self.style = codes.to_string();
                }
                ('l', "?25") => self.cursor = false,
                ('h', "?25") => self.cursor = true,
                other => panic!("{other:?}"),
            }
        }
    }

    fn put(&mut self, c: char) {
        assert!(!c.is_control(), "{c:?}");
        let (x, y) = self.at;
        if char_width(c) == 0 {
            // As on a real terminal, a mark goes on the character before.
            let lead = (0..x).rev().find(|&x| !self.cells[y][x].0.is_empty()).expect("something to stand on");
            self.cells[y][lead].0.push(c);
            return;
        }
        self.cells[y][x] = (c.to_string(), self.style.clone());
        // This terminal moves too far after what is not ASCII, as some do.
        self.at.0 = x + if c.is_ascii() { 1 } else { 3 };
    }

    fn text(&self) -> Vec<String> {
        self.cells.iter().map(|row| row.iter().map(|cell| cell.0.as_str()).collect::<String>().trim_end().to_string()).collect()
    }
}

fn text(frame: &Frame) -> Vec<String> {
    let line = |row: &crate::layout::Row| {
        row.iter().filter(|cell| cell.lead != TAIL).map(|cell| format!("{}{}", cell.lead, cell.marks)).collect::<String>()
    };
    frame.rows.iter().map(|row| line(row).trim_end().to_string()).collect()
}

#[test]
fn the_terminal_shows_the_new_frame_whatever_it_showed() {
    let words = ["plain", "e\u{301}t\u{e9}", "\u{4e16}\u{754c}x", "", "longer than the rest"];
    let mut random = Random(0xf00d);
    let mut terminal = Terminal::new(20, 6);
    let mut old: Option<Frame> = None;
    for _ in 0..500 {
        let line = |random: &mut Random| {
            let style = ["", "color: red", "background: #123"][random.below(3)];
            el("div", &[("style", style)], vec![t(words[random.below(words.len())]), t(" "), t(words[random.below(3)])])
        };
        let root = el("div", &[], (0..random.below(6)).map(|_| line(&mut random)).collect());
        let new = frame(&root, 20, 6);
        terminal.show(&paint(old.as_ref(), &new, Colors::Table));
        // Filled cells of a wide character hold what was there: blank.
        let shown: Vec<String> = terminal.text().iter().map(|line| line.replace("\u{4e16} ", "\u{4e16}").replace("\u{754c} ", "\u{754c}")).collect();
        let wanted: Vec<String> = text(&new).iter().map(|line| line.replace("\u{754c} ", "\u{754c}")).collect();
        assert_eq!(shown, wanted);
        old = Some(new);
    }
}

#[test]
fn a_row_that_looks_the_same_is_not_sent_again() {
    let page = |second: &str| frame(&el("div", &[], vec![el("div", &[], vec![t("first")]), el("div", &[], vec![t(second)])]), 9, 3);
    let bytes = paint(Some(&page("a")), &page("b"), Colors::Full);
    assert_eq!(bytes, "\x1b[?25l\x1b[2;1H\x1b[0m\x1b[2Kb");
    assert_eq!(paint(Some(&page("a")), &page("a"), Colors::Full), "\x1b[?25l");
    // After another size, everything is.
    let small = frame(&t("first"), 8, 3);
    assert!(paint(Some(&small), &page("a"), Colors::Full).contains("\x1b[2J"));
}

#[test]
fn colors_fit_the_terminal() {
    let line = frame(&el("b", &[("style", "color: red; background: #ff0080")], vec![t("x")]), 1, 1);
    let sent = |colors| paint(None, &line, colors);
    assert!(sent(Colors::Full).contains("\x1b[0;1;91;48;2;255;0;128mx"), "{:?}", sent(Colors::Full));
    assert!(sent(Colors::Table).contains("\x1b[0;1;91;48;5;198mx"), "{:?}", sent(Colors::Table));
    assert!(sent(Colors::None).contains("\x1b[0;1mx"));
}

#[test]
fn the_cursor_is_shown_only_at_a_caret() {
    let mut line = frame(&t("x"), 5, 2);
    let mut terminal = Terminal::new(5, 2);
    terminal.show(&paint(None, &line, Colors::None));
    assert!(!terminal.cursor);
    line.cursor = Some((3, 1));
    terminal.show(&paint(None, &line, Colors::None));
    assert_eq!((terminal.cursor, terminal.at), (true, (3, 1)));
}
