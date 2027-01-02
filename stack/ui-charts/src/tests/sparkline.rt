use super::{attrs, months, texts, words};
use crate::{Chart, SparklineWords};

fn spark_words() -> SparklineWords<'static> {
    SparklineWords { first: "first", last: "last", lowest: "lowest", highest: "highest" }
}

#[test]
fn a_sparkline_is_a_small_line_without_axes() {
    let chart = months(&[[Some(1.0), Some(3.0), None, Some(4.0)]]).sparkline(&words(), &spark_words()).unwrap();
    assert_eq!(attrs(&chart, "line", "d"), ["M81.5 358L240.5 120.67M558.5 2"]);
    let marks = ["translate(81.5 358)", "translate(240.5 120.67)", "translate(558.5 2)"];
    assert_eq!(attrs(&chart, "mark", "transform"), marks);
    assert!(texts(&chart, "number").is_empty());
    // The label says the first, last, lowest and highest number.
    assert_eq!(texts(&chart, "label"), ["first 1, last 4, lowest 1, highest 4"]);
    assert!(texts(&chart, "missing").is_empty());
}

#[test]
fn an_empty_sparkline_says_so_and_one_number_is_drawn() {
    let empty = Chart::new("none", "None", &[]).sparkline(&words(), &spark_words()).unwrap();
    assert_eq!(texts(&empty, "missing"), ["No data"]);
    assert!(attrs(&empty, "mark", "transform").is_empty());
    let unknown = months(&[[None, Some(f64::NAN), Some(f64::INFINITY), Some(1e301)]]).sparkline(&words(), &spark_words()).unwrap();
    assert_eq!(texts(&unknown, "missing"), ["No data"]);
    assert_eq!(attrs(&unknown, "line", "d"), [""]);
    let point = Chart::new("one", "One", &["Jan"]).series("Tea", &[Some(50.0)]).sparkline(&words(), &spark_words()).unwrap();
    assert_eq!(attrs(&point, "mark", "transform"), ["translate(320 180)"]);
}

#[test]
fn a_sparkline_handles_negative_numbers() {
    let chart = months(&[[Some(-4.0), Some(-2.0), Some(0.0), Some(3.0)]]).sparkline(&words(), &spark_words()).unwrap();
    assert!(!attrs(&chart, "line", "d").is_empty());
    assert_eq!(attrs(&chart, "mark", "transform").len(), 4);
}

#[test]
fn a_sparkline_leaves_a_gap_where_a_value_is_missing() {
    let chart = months(&[[Some(1.0), None, Some(3.0), Some(4.0)]]).sparkline(&words(), &spark_words()).unwrap();
    assert_eq!(attrs(&chart, "line", "d"), ["M81.5 358M399.5 120.67L558.5 2"]);
}

#[test]
fn a_sparkline_uses_only_the_first_series() {
    let chart = months(&[[Some(1.0), Some(2.0), Some(3.0), Some(4.0)], [Some(10.0), Some(20.0), Some(30.0), Some(40.0)]])
        .sparkline(&words(), &spark_words())
        .unwrap();
    // The label describes the first series, not a mix of series.
    assert_eq!(texts(&chart, "label"), ["first 1, last 4, lowest 1, highest 4"]);
    // Only the first series is drawn.
    assert_eq!(attrs(&chart, "series", "data-series"), ["0"]);
}

#[test]
fn the_sparkline_label_is_outside_the_drawing() {
    let chart = months(&[[Some(1.0), Some(3.0), None, Some(4.0)]]).sparkline(&words(), &spark_words()).unwrap();
    assert_eq!(texts(&chart, "label"), ["first 1, last 4, lowest 1, highest 4"]);
    let drawing = &super::parts(&chart, "drawing")[0];
    fn has_label(node: &ui::element::Node) -> bool {
        node.attrs().iter().any(|(name, value)| name == "data-part" && value == "label")
            || node.children().iter().any(|child| match child {
                ui::element::Element::Node(node) => has_label(node),
                ui::element::Element::Text(_) => false,
            })
    }
    assert!(!has_label(drawing), "the label must not be inside the aria-hidden drawing");
}

#[test]
fn a_sparkline_can_be_small_without_axis_margins() {
    let chart = Chart::new("small", "Small", &["Jan", "Feb", "Mar", "Apr"])
        .size(80, 20)
        .series("Tea", &[Some(1.0), Some(2.0), Some(3.0), Some(4.0)])
        .sparkline(&words(), &spark_words())
        .unwrap();
    assert_eq!(attrs(&chart, "drawing", "viewBox"), ["0 0 80 20"]);
    // No left axis margin: the first point starts near the left edge.
    let marks = attrs(&chart, "mark", "transform");
    assert_eq!(marks[0], "translate(11.5 18)");
    assert!(texts(&chart, "number").is_empty());
}
#[test]
fn the_table_contains_only_the_first_series() {
    let chart = months(&[[Some(1.0), Some(2.0), Some(3.0), Some(4.0)], [Some(10.0), Some(20.0), Some(30.0), Some(40.0)]])
        .sparkline(&words(), &spark_words())
        .unwrap();
    let rows = super::table::rows(&chart);
    assert_eq!(rows[0], ["Month", "Tea"]);
    assert_eq!(rows[1], ["Jan", "1"]);
    assert_eq!(rows[4], ["Apr", "4"]);
    assert!(rows.iter().flatten().all(|cell| cell != "Milk" && cell != "10" && cell != "40"));
}

#[test]
fn an_empty_first_series_hides_later_series_from_the_table() {
    let chart = months(&[[None, Some(f64::NAN), None, None], [Some(10.0), Some(20.0), Some(30.0), Some(40.0)]])
        .sparkline(&words(), &spark_words())
        .unwrap();
    assert_eq!(texts(&chart, "missing"), ["No data"]);
    let rows = super::table::rows(&chart);
    assert_eq!(rows[0], ["Month", "Tea"]);
    assert_eq!(rows[1], ["Jan", "No data"]);
    assert!(rows.iter().flatten().all(|cell| cell != "Milk" && cell != "10" && cell != "40"));
}
