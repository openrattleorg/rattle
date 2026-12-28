use super::role_attr;
use crate::slider::Slider;
use crate::Key;
use ui::a11y::Role;

#[test]
fn keys_move_by_step_and_stay_inside_the_range() {
    let mut slider = Slider::new(0, 100, 5, 50);
    assert!(slider.key(Key::Right));
    assert_eq!(slider.value(), 55);
    slider.key(Key::Down);
    slider.key(Key::Left);
    assert_eq!(slider.value(), 45);
    slider.key(Key::PageUp);
    assert_eq!(slider.value(), 95, "a big step is ten steps");
    slider.key(Key::PageUp);
    assert_eq!(slider.value(), 100, "clamped at the maximum");
    assert!(!slider.key(Key::Up), "no change at the end");
    slider.key(Key::Home);
    assert_eq!(slider.value(), 0);
    assert!(!slider.key(Key::PageDown));
    assert!(slider.key(Key::End));
    assert_eq!(slider.value(), 100);
    assert!(!slider.key(Key::Char('x')));
    let mut off = Slider::new(0, 10, 1, 3).disabled(true);
    assert!(!off.key(Key::Right));
    assert_eq!(off.value(), 3);
}

#[test]
fn values_snap_to_steps_and_the_maximum_is_a_stop() {
    let mut slider = Slider::new(10, 25, 4, 0);
    assert_eq!(slider.value(), 10, "below the range: the minimum");
    assert_eq!(slider.set(15), 14, "nearest step");
    assert_eq!(slider.set(16), 18, "halves round up");
    assert_eq!(slider.set(24), 25, "off the grid near the top: the maximum");
    assert_eq!(slider.set(99), 25);
    slider.key(Key::Left);
    assert_eq!(slider.value(), 22, "back onto the grid");
    let mut wide = Slider::new(i64::MIN, i64::MAX, 1, 0);
    wide.key(Key::End);
    assert_eq!(wide.value(), i64::MAX, "the full range does not overflow");
    assert!(!wide.key(Key::PageUp));
    assert_eq!(Slider::new(5, 1, 0, 9).value(), 5, "a max below min and a zero step are made sane");
}

#[test]
fn keys_count_stops_when_the_maximum_is_off_the_step_grid() {
    let mut slider = Slider::new(0, 101, 10, 101);
    assert!(slider.key(Key::Left));
    assert_eq!(slider.value(), 100, "Left visits the last regular stop");
    assert!(slider.key(Key::Right));
    assert_eq!(slider.value(), 101);
    assert!(slider.key(Key::PageDown));
    assert_eq!(slider.value(), 10, "the partial step counts as one of ten");
    assert!(slider.key(Key::PageUp));
    assert_eq!(slider.value(), 101);

    let mut wide = Slider::new(i64::MIN, i64::MAX, i64::MAX, i64::MIN);
    assert!(wide.key(Key::PageUp));
    assert_eq!(wide.value(), i64::MAX, "ten stops span the full range");
    assert!(wide.key(Key::PageDown));
    assert_eq!(wide.value(), i64::MIN);
}

#[test]
fn the_tree_has_a_named_slider_with_its_range_and_value() {
    let slider = Slider::new(0, 10, 1, 4);
    let view = slider.view("Volume", Some("40%")).unwrap();
    let found = super::with_role(&view, Role::Slider);
    assert_eq!(found[0].name, "Volume");
    let read = |name| role_attr(&view, Role::Slider, name);
    assert_eq!((read("aria-valuemin"), read("aria-valuemax")), (Some("0".into()), Some("10".into())));
    assert_eq!(read("aria-valuenow").as_deref(), Some("4"));
    assert_eq!(read("aria-valuetext").as_deref(), Some("40%"));
    assert_eq!(ui::a11y::focus_order(&view).len(), 1, "it takes Tab");
    let off = Slider::new(0, 10, 1, 4).disabled(true).view("Volume", None).unwrap();
    assert!(ui::a11y::focus_order(&off).is_empty(), "disabled, Tab skips it");
    assert_eq!(role_attr(&off, Role::Slider, "aria-valuetext"), None);
}
