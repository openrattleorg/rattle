use super::{Random, el, t};
use crate::fields::Drafts;
use crate::layout::{Look, Page, TAIL, layout};
use crate::paint::Frame;
use crate::width::drives_terminal;
use ui::element::Element;

fn page(root: &Element, width: usize) -> Page {
    layout(root, width, &Look { drafts: &Drafts::new(), focus: None, caret: 0 })
}

fn text(root: &Element, width: usize) -> String {
    Frame { rows: page(root, width).rows, cursor: None }.text()
}

fn p(words: &str) -> Element {
    el("p", &[], vec![t(words)])
}

#[test]
fn text_wraps_between_words() {
    let root = p("  one two\n three   four ");
    assert_eq!(text(&root, 9), "one two\nthree\nfour");
    assert_eq!(text(&root, 40), "one two three four");
    assert_eq!(text(&p("abcdefgh ij"), 5), "abcde\nfgh\nij");
    let split = el("p", &[], vec![t("a"), el("b", &[], vec![t("b")]), t(" c"), el("br", &[], vec![]), t("d")]);
    assert_eq!(text(&split, 40), "ab c\nd");
}

#[test]
fn a_wide_character_is_never_cut_in_half() {
    assert_eq!(text(&p("a\u{4e16}\u{4e16}\u{4e16}"), 4), "a\u{4e16}\n\u{4e16}\u{4e16}");
    assert_eq!(text(&p("\u{4e16}a"), 1), "\u{fffd}\na");
    let narrow = el("div", &[("style", "width: 3ch")], vec![el("button", &[], vec![t("\u{4e16}")])]);
    for row in page(&narrow, 3).rows {
        for (at, cell) in row.iter().enumerate() {
            let wide = cell.lead == '\u{4e16}';
            assert_eq!(wide, row.get(at + 1).is_some_and(|next| next.lead == TAIL), "{row:?}");
        }
    }
}

#[test]
fn blocks_stack_and_the_larger_margin_counts() {
    let gap = |rows: &str| el("div", &[("style", &format!("margin: {rows}rem 0"))], vec![t("x")]);
    assert_eq!(text(&el("main", &[], vec![gap("2"), p("a"), p("b"), gap("0"), gap("0")]), 9), "x\n\n\na\n\nb\n\nx\nx");
    let loose = el("div", &[], vec![t("a "), el("div", &[], vec![t("b")]), t(" c")]);
    assert_eq!(text(&loose, 9), "a\nb\nc");
}

#[test]
fn lists_have_markers_and_indent_what_wraps() {
    let li = |words: &str| el("li", &[], vec![t(words)]);
    assert_eq!(text(&el("ul", &[], vec![li("one two"), li("three")]), 6), "\u{2022} one\n  two\n\u{2022} thre\n  e");
    assert_eq!(text(&el("ol", &[], vec![li("a"), li(""), li("c")]), 9), "1. a\n2.\n3. c");
}

#[test]
fn a_flex_row_puts_items_next_to_each_other() {
    let item = |style: &str, words: &str| el("div", &[("style", style)], vec![t(words)]);
    let row = |style: &str, items: Vec<Element>| el("div", &[("style", style)], items);
    let gap = row("display: flex; gap: 2ch", vec![item("", "ab"), t(" \n "), item("", "c")]);
    assert_eq!(text(&gap, 20), "ab  c");
    let grow = row("display: flex", vec![item("flex: 1", "a"), item("", "b")]);
    assert_eq!(text(&grow, 10), "a        b");
    let tight = row("display: flex; gap: 1ch", vec![item("", "one two"), item("", "three four")]);
    assert_eq!(text(&tight, 10), "one  three\ntwo  four");
    let column = row("display: flex; flex-direction: column; gap: 1rem", vec![item("", "a"), item("", "b")]);
    assert_eq!(text(&column, 9), "a\n\nb");
}

#[test]
fn a_table_has_columns_as_wide_as_their_cells() {
    let tr = |cells: &[&str]| el("tr", &[], cells.iter().map(|cell| el("td", &[], vec![t(cell)])).collect());
    let body = el("tbody", &[], vec![tr(&["long name", "1"]), tr(&["b", "22"])]);
    let table = el("table", &[], vec![el("caption", &[], vec![t("Sizes")]), body]);
    assert_eq!(text(&table, 40), "Sizes\nlong name  1\nb          22");
    // A page with less room wraps the cells.
    assert_eq!(text(&table, 9), "Sizes\nlong   1\nname\nb      22");
}

#[test]
fn a_border_goes_round_the_padding() {
    let boxed = el("div", &[("style", "border: 1px solid; padding: 0 1ch; width: 7ch")], vec![t("a b c d")]);
    assert_eq!(text(&boxed, 20), "\u{250c}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2510}\n\u{2502} a b \u{2502}\n\u{2502} c d \u{2502}\n\u{2514}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2518}");
}

#[test]
fn controls_show_what_they_hold() {
    let input = |attrs: &[(&str, &str)]| el("input", attrs, vec![]);
    let root = el("div", &[], vec![
        input(&[("type", "checkbox"), ("checked", "")]), t(" "),
        input(&[("type", "radio")]), t(" "),
        el("button", &[], vec![t("Save "), el("b", &[], vec![t("all")])]), t(" "),
        input(&[("type", "submit")]), t(" "),
        el("select", &[], vec![el("option", &[], vec![t("a")]), el("option", &[("selected", "")], vec![t("b")])]), t(" "),
        input(&[("type", "password"), ("value", "abc"), ("size", "3")]), t(" "),
        input(&[("type", "hidden"), ("value", "secret")]),
        el("progress", &[("value", "1"), ("max", "4")], vec![]), t(" "),
        el("img", &[("alt", "a cat")], vec![]),
    ]);
    let bar = "\u{2588}".repeat(5) + &"\u{2591}".repeat(15);
    assert_eq!(text(&root, 200), format!("[x] ( ) [ Save all ] [ Submit ] [b \u{25be}] \u{2022}\u{2022}\u{2022} {bar} 25% [a cat]"));
}

#[test]
fn what_a_browser_does_not_draw_is_not_drawn() {
    let root = el("div", &[], vec![
        el("style", &[], vec![t("p {}")]),
        el("p", &[("hidden", "")], vec![t("hidden")]),
        el("p", &[("style", "display: none")], vec![t("none")]),
        el("dialog", &[], vec![t("closed")]),
        el("template", &[], vec![t("later")]),
        p("seen"),
    ]);
    assert_eq!(text(&root, 40), "seen");
}

#[test]
fn preformatted_text_keeps_its_spaces_and_lines() {
    assert_eq!(text(&el("pre", &[], vec![t("a  b\n\n\tc")]), 40), "a  b\n\n        c");
}

#[test]
fn a_text_area_shows_its_lines_and_its_caret() {
    let area = |words: &str| el("textarea", &[("cols", "4"), ("rows", "2")], vec![t(words)]);
    assert_eq!(text(&area("abcd\ne"), 40), "abcd\ne");
    let caret = |words: &str, caret| layout(&area(words), 40, &Look { drafts: &Drafts::new(), focus: Some(&vec![]), caret }).caret();
    assert_eq!(caret("ab\nc", 2), Some((2, 0)));
    assert_eq!(caret("ab\nc", 4), Some((1, 1)));
    assert_eq!(caret("abcd\ne", 4), Some((0, 1)));
}

#[test]
fn a_long_field_is_moved_so_that_the_caret_is_seen() {
    let field = el("input", &[("value", "abcdefgh"), ("size", "4")], vec![]);
    let at = |caret| layout(&field, 40, &Look { drafts: &Drafts::new(), focus: Some(&vec![]), caret });
    assert_eq!(at(8).caret(), Some((3, 0)));
    assert_eq!(Frame { rows: at(8).rows, cursor: None }.text(), "fgh");
    assert_eq!(at(0).caret(), Some((0, 0)));
    assert_eq!(text(&field, 40), "abcd");
}

#[test]
fn each_cell_knows_its_element() {
    let root = el("div", &[], vec![t("a "), el("b", &[], vec![t("bc")]), el("p", &[], vec![t("d")])]);
    let page = page(&root, 9);
    assert_eq!(page.at(0, 0), Some(&vec![]));
    assert_eq!(page.at(3, 0), Some(&vec![1]));
    assert_eq!(page.at(0, 2), Some(&vec![2]));
    assert_eq!(page.at(0, 9), None);
    assert_eq!(page.span(&[2]), Some((2, 2)));
    assert_eq!(page.drawn(), [&vec![], &vec![1], &vec![2]]);
}

fn any(random: &mut Random, depth: usize) -> Element {
    const WORDS: [&str; 7] = ["word ", "\u{4e16}\u{754c}", "e\u{301}", "\x1b[2J", "\u{202e}abc", " a\n\tb", "\u{1f469}\u{200d}\u{1f467} x"];
    const TAGS: [&str; 16] = [
        "div", "p", "span", "b", "ul", "ol", "li", "table", "tr", "td", "pre", "button", "textarea", "select", "option", "blockquote",
    ];
    const STYLES: [&str; 6] = ["", "display: flex; gap: 1ch", "border: 1px solid", "padding: 1rem", "width: 5ch", "display: flex; flex: 1"];
    if depth == 0 || random.below(4) == 0 {
        return t(WORDS[random.below(WORDS.len())]);
    }
    let children = (0..random.below(4)).map(|_| any(random, depth - 1)).collect();
    el(TAGS[random.below(TAGS.len())], &[("style", STYLES[random.below(STYLES.len())])], children)
}

#[test]
fn no_tree_leaves_the_page_or_drives_the_terminal() {
    let mut random = Random(0xce11);
    for round in 0..4000 {
        let root = any(&mut random, 5);
        let width = 1 + random.below(30);
        for row in page(&root, width).rows {
            assert!(row.len() <= width, "round {round}: {} cells of {width}", row.len());
            for (at, cell) in row.iter().enumerate() {
                assert!(cell.lead == TAIL || !drives_terminal(cell.lead), "{cell:?}");
                assert!(!cell.marks.chars().any(drives_terminal), "{cell:?}");
                assert!(cell.lead != TAIL || (at > 0 && row[at - 1].lead != TAIL), "round {round}: half a character");
            }
        }
    }
}

#[test]
fn extreme_progress_range_does_not_render_nan() {
    let row_text = |node: &Element| -> String {
        page(node, 40)
            .rows
            .into_iter()
            .flat_map(|row| row.into_iter().map(|c| c.lead))
            .collect()
    };
    let full = el("progress", &[("min", "-1e308"), ("max", "1e308"), ("value", "1e308")], Vec::new());
    let text_full = row_text(&full);
    assert!(!text_full.contains("NaN"), "{text_full}");
    assert!(text_full.contains("100%"), "{text_full}");

    let half = el("progress", &[("min", "-1e308"), ("max", "1e308"), ("value", "0")], Vec::new());
    let text_half = row_text(&half);
    assert!(!text_half.contains("NaN"), "{text_half}");
    assert!(text_half.contains("50%"), "{text_half}");
}

#[test]
fn deeply_nested_flex_rows_finish_in_linear_time() {
    // A chain of 80 flex rows has only ~81 nodes, avoiding exponential cloning while exercising natural-width memoization.
    let mut node = el("span", &[], vec![t("ok")]);
    for _ in 0..80 {
        node = el("div", &[("style", "display:flex")], vec![node]);
    }
    let rows = page(&node, 80).rows;
    assert!(!rows.is_empty());
}
