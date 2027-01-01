use super::{attrs, months, texts, words};
use crate::Chart;

#[test]
fn an_area_fills_from_the_line_to_zero_and_leaves_a_gap_where_a_value_is_missing() {
    let chart = months(&[[Some(1.0), Some(3.0), None, Some(4.0)]]).area(&words()).unwrap();
    assert_eq!(attrs(&chart, "area", "d"), ["M134 253L274 95L274 332L134 332ZM554 16L554 332L554 332Z"]);
    let marks = ["translate(134 253)", "translate(274 95)", "translate(554 16)"];
    assert_eq!(attrs(&chart, "mark", "transform"), marks, "a value on its own still shows");
    assert_eq!(texts(&chart, "number"), ["0", "1", "2", "3", "4"]);
    assert_eq!(texts(&chart, "label"), ["Jan", "Feb", "Mar", "Apr"]);
    assert!(texts(&chart, "missing").is_empty() && texts(&chart, "legend").is_empty());
}

#[test]
fn an_empty_chart_says_so_and_one_point_is_drawn() {
    let empty = Chart::new("none", "None", &[]).area(&words()).unwrap();
    assert_eq!(texts(&empty, "missing"), ["No data"]);
    assert_eq!(texts(&empty, "number").len(), 6);
    let unknown = months(&[[None, Some(f64::NAN), Some(f64::INFINITY), Some(1e301)]]).area(&words()).unwrap();
    assert_eq!(texts(&unknown, "missing"), ["No data"]);
    assert_eq!(attrs(&unknown, "area", "d"), [""]);
    let point = Chart::new("one", "One", &["Jan"]).series("Tea", &[Some(50.0)]).area(&words()).unwrap();
    assert_eq!(attrs(&point, "mark", "transform"), ["translate(344 16)"], "in the middle");
}

#[test]
fn an_area_goes_down_below_zero() {
    let chart = months(&[[Some(4.0), Some(-2.0), None, Some(0.0)]]).area(&words()).unwrap();
    assert_eq!(texts(&chart, "number"), ["-2", "0", "2", "4"]);
    // The area closes to the zero line, both above and below it.
    assert_eq!(
        attrs(&chart, "area", "d"),
        ["M134 16L274 332L274 226.67L134 226.67ZM554 226.67L554 226.67L554 226.67Z"]
    );
}

#[test]
fn areas_differ_without_their_colours() {
    let chart = months(&[[Some(1.0); 4]; 6]).area(&words()).unwrap();
    assert_eq!(texts(&chart, "legend"), ["TeaMilkRiceSaltCornEggs"]);
    assert_eq!(attrs(&chart, "series", "data-series"), ["0", "1", "2", "3", "4", "5"]);
}
#[test]
fn a_lower_area_stays_visible_over_a_higher_one() {
    let chart = months(&[[Some(4.0); 4], [Some(1.0); 4]]).area(&words()).unwrap();
    assert_eq!(attrs(&chart, "area", "fill-opacity"), ["0.35", "0.35"]);
    assert_eq!(attrs(&chart, "area", "stroke-width"), ["1", "1"], "the outline stays at full strength");
}
