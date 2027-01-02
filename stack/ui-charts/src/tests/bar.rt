use super::{attrs, months, parts, texts, words};
use crate::Chart;

#[test]
fn bars_start_at_zero_and_go_down_below_it() {
    let chart = months(&[[Some(4.0), Some(-2.0), None, Some(0.0)]]).bar(&words()).unwrap();
    assert_eq!(texts(&chart, "number"), ["-2", "0", "2", "4"]);
    assert_eq!(attrs(&chart, "bar", "y"), ["16", "226.67", "226.67"], "the missing one has no bar");
    assert_eq!(attrs(&chart, "bar", "height"), ["210.67", "105.33", "0"]);
    assert_eq!(attrs(&chart, "bar", "x"), ["78", "218", "498"]);
    assert_eq!(attrs(&chart, "zero", "d"), ["M64 226.67H624"]);
    let high = months(&[[Some(1_001.0), Some(1_009.0), None, None]]).bar(&words()).unwrap();
    assert_eq!(texts(&high, "number")[0], "0", "zero is on the scale, or the lengths would mislead");
}

#[test]
fn bars_stand_side_by_side_and_differ_without_their_colours() {
    let chart = months(&[[Some(1.0); 4]; 6]).bar(&words()).unwrap();
    let x: Vec<f64> = attrs(&chart, "bar", "x").iter().map(|x| x.parse().unwrap()).collect();
    let wide: f64 = attrs(&chart, "bar", "width")[0].parse().unwrap();
    assert!((x[4] - x[0] - wide).abs() < 0.02, "the second series beside the first: {x:?}");
    assert!(x[20] + wide < x[1], "and all six before the next label");
    let fills = attrs(&chart, "bar", "fill");
    let expected = ["currentColor", "url(#sales-hatch-1)", "url(#sales-hatch-2)"];
    assert_eq!([fills[0], fills[4], fills[8]], expected);
    let html = ui::render::render_to_string(&chart);
    let hatches = html.split("<pattern ").skip(1).map(|hatch| hatch.split_once("</pattern>").unwrap().0);
    let looks: Vec<&str> = hatches.map(|hatch| hatch.split_once("width=").unwrap().1).collect();
    assert_eq!(looks.len(), 5);
    for (at, look) in looks.iter().enumerate() {
        assert!(!looks[..at].contains(look), "hatch {at} looks like another");
    }
    assert_eq!(texts(&chart, "legend"), ["TeaMilkRiceSaltCornEggs"]);
}

#[test]
fn chart_id_is_sanitized_in_svg_hatch_references() {
    let make = |id: &str| {
        crate::Chart::new(id, "Sales", &["Jan"])
            .series("Tea", &[Some(1.0)])
            .series("Milk", &[Some(2.0)])
            .bar(&words())
            .unwrap()
    };
    let chart = make("a)b\"#c d");
    let fills = attrs(&chart, "bar", "fill");
    assert_eq!(fills[1], "url(#a_29b_22_23c_20d-hatch-1)");
    let html = ui::render::render_to_string(&chart);
    assert!(html.contains(r#"id="a_29b_22_23c_20d-hatch-1""#), "{html}");
    assert!(!html.contains("url(#a)b"), "{html}");
    // Distinct IDs that would collapse under `-` replacement remain distinct.
    let ids: Vec<String> = ["a/b", "a?b", "a-b", "a_b"].iter().map(|id| attrs(&make(id), "bar", "fill")[1].to_owned()).collect();
    for i in 0..ids.len() {
        for j in (i + 1)..ids.len() {
            assert_ne!(ids[i], ids[j], "{ids:?}");
        }
    }
}


#[test]
fn stacked_bars_stack_positive_up_and_negative_down() {
    let chart = months(&[[Some(2.0), Some(-1.0), None, Some(1.0)], [Some(3.0), Some(-2.0), Some(4.0), None]])
        .stacked_bar(&words())
        .unwrap();
    // The scale covers the sums: -3..5.
    assert_eq!(texts(&chart, "number"), ["-4", "-2", "0", "2", "4", "6"]);
    // One bar per label, each series stacked on the one below it.
    assert_eq!(attrs(&chart, "bar", "x"), ["78", "218", "498", "78", "218", "358"], "missing values have no part");
    assert_eq!(attrs(&chart, "bar", "y"), ["142.4", "205.6", "174", "47.6", "237.2", "79.2"]);
    assert_eq!(attrs(&chart, "bar", "height"), ["63.2", "31.6", "31.6", "94.8", "63.2", "126.4"]);
    // Parts differ without their colours, and the legend names them.
    let fills = attrs(&chart, "bar", "fill");
    assert_eq!([fills[0], fills[3]], ["currentColor", "url(#sales-hatch-1)"]);
    assert_eq!(texts(&chart, "legend"), ["TeaMilk"]);
    assert_eq!(texts(&chart, "label"), ["Jan", "Feb", "Mar", "Apr"]);
}

#[test]
fn a_stacked_bar_with_no_data_says_so_and_one_number_is_drawn() {
    let empty = Chart::new("none", "None", &[]).stacked_bar(&words()).unwrap();
    assert_eq!(texts(&empty, "missing"), ["No data"]);
    assert_eq!(texts(&empty, "number").len(), 6);
    assert!(parts(&empty, "bar").is_empty());

    let one = Chart::new("one", "One", &["Jan"]).series("Tea", &[Some(5.0)]).stacked_bar(&words()).unwrap();
    assert!(texts(&one, "missing").is_empty());
    assert_eq!(attrs(&one, "bar", "x"), ["120"]);
    assert_eq!(attrs(&one, "bar", "width"), ["448"]);
    assert_eq!(attrs(&one, "bar", "height"), ["316"]);
}
