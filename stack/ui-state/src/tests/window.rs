use crate::observe::Size;
use crate::window::{ColorScheme, Condition, Environment, Query, Window};

fn size(width: f64, height: f64) -> Size {
    Size { width, height }
}

fn env(width: f64, height: f64) -> Environment {
    Environment { size: size(width, height), color_scheme: ColorScheme::Light, reduced_motion: false }
}

#[test]
fn a_query_matches_at_the_boundaries_and_only_when_every_condition_holds() {
    let wide = env(800.0, 600.0);
    // Each threshold matches on its own side, included.
    assert!(Query::all([Condition::MinWidth(800.0)]).matches(&wide));
    assert!(Query::all([Condition::MinWidth(799.9)]).matches(&wide));
    assert!(!Query::all([Condition::MinWidth(800.1)]).matches(&wide));
    assert!(Query::all([Condition::MaxWidth(800.0)]).matches(&wide));
    assert!(Query::all([Condition::MaxWidth(800.1)]).matches(&wide));
    assert!(!Query::all([Condition::MaxWidth(799.9)]).matches(&wide));
    assert!(Query::all([Condition::MinHeight(600.0)]).matches(&wide));
    assert!(!Query::all([Condition::MinHeight(600.1)]).matches(&wide));
    assert!(Query::all([Condition::MaxHeight(600.0)]).matches(&wide));
    assert!(!Query::all([Condition::MaxHeight(599.9)]).matches(&wide));
    // The preferences, as the renderer would have to report them.
    assert!(!Query::all([Condition::ColorScheme(ColorScheme::Dark)]).matches(&wide));
    assert!(Query::all([Condition::ColorScheme(ColorScheme::Light)]).matches(&wide));
    assert!(!Query::all([Condition::ReducedMotion(true)]).matches(&wide));
    let dark = Environment { color_scheme: ColorScheme::Dark, reduced_motion: true, ..wide };
    assert!(Query::all([Condition::ColorScheme(ColorScheme::Dark)]).matches(&dark));
    assert!(Query::all([Condition::ReducedMotion(true)]).matches(&dark));
    // Every condition must hold, and an empty query matches whatever the
    // environment is.
    let combined = Query::all([Condition::MinWidth(700.0), Condition::MaxWidth(900.0), Condition::ColorScheme(ColorScheme::Light)]);
    assert!(combined.matches(&wide));
    assert!(!combined.matches(&dark));
    assert!(!Query::all([Condition::MinWidth(700.0), Condition::MaxWidth(750.0)]).matches(&wide));
    assert!(Query::all([]).matches(&wide));
    assert!(Query::all([]).matches(&dark));
}

#[test]
fn a_resize_wakes_only_the_readers_of_the_size_signal_in_order() {
    let mut window = Window::new(size(800.0, 600.0));
    assert_eq!(window.peek_size(), size(800.0, 600.0));
    // Reading subscribes, once per reader; peeking does not subscribe.
    assert_eq!(window.read_size(2), size(800.0, 600.0));
    assert_eq!(window.read_size(1), size(800.0, 600.0));
    assert_eq!(window.read_size(2), size(800.0, 600.0));
    window.peek_size();
    window.resize(size(1024.0, 768.0));
    assert_eq!(window.take_woken(), [2, 1]);
    assert!(window.take_woken().is_empty());
    assert_eq!(window.peek_size(), size(1024.0, 768.0));
    // A woken reader reads again to stay subscribed, as with a signal.
    assert_eq!(window.read_size(2), size(1024.0, 768.0));
    assert_eq!(window.read_size(1), size(1024.0, 768.0));
    assert_eq!(window.read_size(3), size(1024.0, 768.0));
    window.resize(size(640.0, 480.0));
    assert_eq!(window.take_woken(), [2, 1, 3]);
}

#[test]
fn reporting_the_same_values_again_wakes_no_one() {
    let mut window = Window::new(size(800.0, 600.0));
    let dark = window.watch(Query::all([Condition::ColorScheme(ColorScheme::Dark)]));
    let wide = window.watch(Query::all([Condition::MinWidth(700.0)]));
    window.read_size(1);
    window.read_query(dark, 2);
    window.read_query(wide, 3);
    window.resize(size(800.0, 600.0));
    window.color_scheme(ColorScheme::Light);
    window.reduced_motion(false);
    assert!(window.take_woken().is_empty());
    assert_eq!(window.peek_query(dark), Some(false));
    assert_eq!(window.peek_query(wide), Some(true));
}

#[test]
fn a_query_sees_the_whole_report_at_once() {
    let mut window = Window::new(size(400.0, 600.0));
    let wide_light = window.watch(Query::all([Condition::MinWidth(500.0), Condition::ColorScheme(ColorScheme::Light)]));
    let wide_calm = window.watch(Query::all([Condition::MinWidth(500.0), Condition::ReducedMotion(true)]));
    assert_eq!(window.read_query(wide_light, 1), Some(false));
    assert_eq!(window.read_query(wide_calm, 2), Some(false));
    window.read_size(3);

    let now = Environment { size: size(800.0, 600.0), color_scheme: ColorScheme::Dark, reduced_motion: true };
    window.report(now);
    assert_eq!(window.take_woken(), [3, 2]);
    assert_eq!(window.read_size(3), now.size);
    assert_eq!(window.read_query(wide_calm, 2), Some(true));
    assert_eq!(window.peek_query(wide_light), Some(false));
    window.report(now);
    assert!(window.take_woken().is_empty());

    window.report(Environment { color_scheme: ColorScheme::Light, ..now });
    assert_eq!(window.take_woken(), [1], "the unchanged query kept its reader");
}

#[test]
fn a_query_wakes_its_readers_only_when_it_starts_or_stops_matching() {
    let mut window = Window::new(size(800.0, 600.0));
    let narrow = window.watch(Query::all([Condition::MaxWidth(700.0)]));
    let dark = window.watch(Query::all([Condition::ColorScheme(ColorScheme::Dark)]));
    let tall = window.watch(Query::all([Condition::MinHeight(600.0)]));
    let calm = window.watch(Query::all([Condition::ReducedMotion(true)]));
    assert_eq!(window.read_query(narrow, 1), Some(false));
    assert_eq!(window.read_query(dark, 2), Some(false));
    assert_eq!(window.read_query(tall, 3), Some(true));
    assert_eq!(window.read_query(calm, 4), Some(false));

    // A width change that keeps every result on the same side of its
    // threshold wakes no query reader.
    window.resize(size(750.0, 600.0));
    assert!(window.take_woken().is_empty());
    // Cross the narrow query's threshold: only its reader is woken.
    window.resize(size(650.0, 600.0));
    assert_eq!(window.take_woken(), [1]);
    assert_eq!(window.read_query(narrow, 1), Some(true));
    // A height change that leaves the width queries alone wakes only the
    // height query's reader.
    window.resize(size(650.0, 500.0));
    assert_eq!(window.take_woken(), [3]);
    // The preferences wake only the queries that read them.
    window.color_scheme(ColorScheme::Dark);
    assert_eq!(window.take_woken(), [2]);
    window.reduced_motion(true);
    assert_eq!(window.take_woken(), [4]);
    assert_eq!(window.peek_query(dark), Some(true));
    assert_eq!(window.peek_query(calm), Some(true));
    assert_eq!(window.peek_query(tall), Some(false));
}

#[test]
fn a_reader_of_several_signals_is_woken_once_size_readers_first() {
    let mut window = Window::new(size(800.0, 600.0));
    let dark = window.watch(Query::all([Condition::ColorScheme(ColorScheme::Dark)]));
    let wide = window.watch(Query::all([Condition::MinWidth(700.0)]));
    // Reader 5 reads a query, then the size, then another query.
    assert_eq!(window.read_query(dark, 5), Some(false));
    assert_eq!(window.read_size(5), size(800.0, 600.0));
    assert_eq!(window.read_query(wide, 5), Some(true));
    assert_eq!(window.read_size(6), size(800.0, 600.0));
    // This resize changes the size and stops `wide` matching, so reader 5 is
    // woken for both and reader 6 once for the size, size readers first.
    window.resize(size(650.0, 600.0));
    assert_eq!(window.take_woken(), [5, 6]);
    // A later change of another query wakes reader 5 alone again.
    window.color_scheme(ColorScheme::Dark);
    assert_eq!(window.take_woken(), [5]);
}

#[test]
fn unsubscribe_forgets_a_reader_in_both_the_size_and_the_query_signals() {
    let mut window = Window::new(size(800.0, 600.0));
    let dark = window.watch(Query::all([Condition::ColorScheme(ColorScheme::Dark)]));
    window.read_size(7);
    window.read_query(dark, 7);
    window.read_size(8);
    window.unsubscribe(7);
    window.resize(size(900.0, 600.0));
    assert_eq!(window.take_woken(), [8]);
    // A woken reader reads again to stay subscribed, as with a signal.
    assert_eq!(window.read_size(8), size(900.0, 600.0));
    window.color_scheme(ColorScheme::Dark);
    assert!(window.take_woken().is_empty());
    window.resize(size(1000.0, 600.0));
    assert_eq!(window.take_woken(), [8]);
}

#[test]
fn a_query_signal_from_another_window_reads_nothing() {
    let mut first = Window::new(size(800.0, 600.0));
    let mut second = Window::new(size(800.0, 600.0));
    let dark = first.watch(Query::all([Condition::ColorScheme(ColorScheme::Dark)]));
    assert_eq!(second.read_query(dark, 1), None);
    assert_eq!(second.peek_query(dark), None);
    // The foreign read subscribed no one, in either window.
    first.color_scheme(ColorScheme::Dark);
    assert!(first.take_woken().is_empty());
    assert!(second.take_woken().is_empty());
    assert_eq!(first.peek_query(dark), Some(true));
}

#[test]
fn the_environment_follows_the_renderers_reports() {
    let mut window = Window::new(size(800.0, 600.0));
    assert_eq!(window.environment(), env(800.0, 600.0));
    window.color_scheme(ColorScheme::Dark);
    window.reduced_motion(true);
    window.resize(size(320.0, 480.0));
    assert_eq!(
        window.environment(),
        Environment { size: size(320.0, 480.0), color_scheme: ColorScheme::Dark, reduced_motion: true }
    );
}
