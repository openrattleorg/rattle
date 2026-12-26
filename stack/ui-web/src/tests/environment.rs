use crate::environment::{environment, hand_over, report};
use ui_state::observe::Size;
use ui_state::window::{ColorScheme, Condition, Environment, Query, Window};

fn env(width: f64, height: f64, color_scheme: ColorScheme, reduced_motion: bool) -> Environment {
    Environment { size: Size { width, height }, color_scheme, reduced_motion }
}

#[test]
fn the_windows_environment_is_read_from_the_page_and_nothing_else() {
    assert_eq!(environment(), None, "nothing outside a browser");
    hand_over(800.0, 600.0, 0, 0);
    assert_eq!(environment(), Some(env(800.0, 600.0, ColorScheme::Light, false)));
    hand_over(320.5, 480.25, 1, 1);
    assert_eq!(environment(), Some(env(320.5, 480.25, ColorScheme::Dark, true)));
    hand_over(0.0, 0.0, 1, 0);
    assert_eq!(environment(), Some(env(0.0, 0.0, ColorScheme::Dark, false)));
    // A later handover replaces the old value.
    hand_over(1024.0, 768.0, 0, 1);
    let last = Some(env(1024.0, 768.0, ColorScheme::Light, true));
    assert_eq!(environment(), last);
    // What is not a window is refused, and the last good value stays.
    for (width, height, dark, motion) in [
        (f64::NAN, 600.0, 0, 0),
        (800.0, f64::NAN, 0, 0),
        (f64::INFINITY, 600.0, 0, 0),
        (800.0, f64::INFINITY, 0, 0),
        (-1.0, 600.0, 0, 0),
        (800.0, -0.5, 0, 0),
        (800.0, 600.0, 2, 0),
        (800.0, 600.0, 0, 2),
    ] {
        hand_over(width, height, dark, motion);
        assert_eq!(environment(), last, "refused: {width} {height} {dark} {motion}");
    }
}

#[test]
fn reporting_the_windows_environment_wakes_only_its_readers() {
    let mut window = Window::new(Size { width: 800.0, height: 600.0 });
    let dark = window.watch(Query::all([Condition::ColorScheme(ColorScheme::Dark)]));
    let narrow = window.watch(Query::all([Condition::MaxWidth(400.0)]));
    let calm = window.watch(Query::all([Condition::ReducedMotion(true)]));
    assert_eq!(window.read_query(dark, 1), Some(false));
    assert_eq!(window.read_query(narrow, 2), Some(false));
    assert_eq!(window.read_query(calm, 3), Some(false));
    assert_eq!(window.read_size(4), Size { width: 800.0, height: 600.0 });
    // Without an environment the window is left alone and no one wakes.
    report(&mut window);
    assert_eq!(window.environment(), env(800.0, 600.0, ColorScheme::Light, false));
    assert!(window.take_woken().is_empty());
    // Every watched query and the size changes, and each reader wakes once.
    hand_over(320.0, 480.0, 1, 1);
    report(&mut window);
    assert_eq!(window.environment(), env(320.0, 480.0, ColorScheme::Dark, true));
    let mut woken = window.take_woken();
    woken.sort();
    assert_eq!(woken, [1, 2, 3, 4]);
    assert_eq!(window.read_size(4), Size { width: 320.0, height: 480.0 });
    assert_eq!(window.read_query(dark, 1), Some(true));
    assert_eq!(window.read_query(narrow, 2), Some(true));
    assert_eq!(window.read_query(calm, 3), Some(true));
    // Reporting the same values again wakes no one.
    report(&mut window);
    assert!(window.take_woken().is_empty());
    // Only the color scheme changes: only its reader wakes.
    hand_over(320.0, 480.0, 0, 1);
    report(&mut window);
    assert_eq!(window.take_woken(), [1]);
    assert_eq!(window.read_query(dark, 1), Some(false));
    // Only the motion preference changes: only its reader wakes.
    hand_over(320.0, 480.0, 0, 0);
    report(&mut window);
    assert_eq!(window.take_woken(), [3]);
    assert_eq!(window.read_query(calm, 3), Some(false));
    // Only the size changes, across the narrow threshold: its readers wake.
    hand_over(500.0, 480.0, 0, 0);
    report(&mut window);
    assert_eq!(window.take_woken(), [4, 2]);
    assert_eq!(window.read_size(4), Size { width: 500.0, height: 480.0 });
    assert_eq!(window.read_query(narrow, 2), Some(false));
    // The color scheme changes back while the size changes too.
    hand_over(700.0, 600.0, 1, 0);
    report(&mut window);
    assert_eq!(window.take_woken(), [4, 1]);
    // After the app has stopped, the window stays as it is.
    crate::environment::clear();
    report(&mut window);
    assert_eq!(window.environment(), env(700.0, 600.0, ColorScheme::Dark, false));
    assert!(window.take_woken().is_empty());
}

#[test]
fn a_query_never_sees_the_new_size_with_the_old_preferences() {
    let mut window = Window::new(Size { width: 0.0, height: 0.0 });
    hand_over(1024.0, 844.0, 0, 0);
    report(&mut window);
    let narrow = window.watch(Query::all([Condition::MaxWidth(500.0)]));
    let narrow_light = window.watch(Query::all([Condition::MaxWidth(500.0), Condition::ColorScheme(ColorScheme::Light)]));
    let wide_calm = window.watch(Query::all([Condition::MinWidth(501.0), Condition::ReducedMotion(true)]));
    assert_eq!(window.read_query(narrow, 1), Some(false));
    assert_eq!(window.read_query(narrow_light, 2), Some(false));
    assert_eq!(window.read_query(wide_calm, 3), Some(false));
    hand_over(390.0, 844.0, 1, 1);
    report(&mut window);
    assert_eq!(window.take_woken(), [1], "the other two match neither before nor after");
    assert_eq!(window.peek_query(narrow_light), Some(false));
    assert_eq!(window.peek_query(wide_calm), Some(false));
}

#[test]
fn the_windows_environment_is_there_before_the_app_starts_and_goes_with_it() {
    assert_eq!(environment(), None);
    hand_over(320.0, 480.0, 1, 1);
    assert_eq!(environment(), Some(env(320.0, 480.0, ColorScheme::Dark, true)));
    assert!(crate::start::<super::Counter>(0) > 0);
    assert_eq!(environment(), Some(env(320.0, 480.0, ColorScheme::Dark, true)));
    hand_over(800.0, 600.0, 0, 0);
    assert_eq!(environment(), Some(env(800.0, 600.0, ColorScheme::Light, false)));
    crate::ui_stop();
    assert_eq!(environment(), None, "the next app starts clean");
}
