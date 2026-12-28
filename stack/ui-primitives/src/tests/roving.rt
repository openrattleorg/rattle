use crate::roving::{step, typeahead, Orientation};
use crate::Key;

#[test]
fn step_wraps_or_stops_and_skips_disabled_items() {
    let disabled = [false, true, false, false];
    let down = |at, wrap| step(&disabled, at, Key::Down, Orientation::Vertical, wrap);
    assert_eq!(down(0, true), Some(2));
    assert_eq!(down(3, true), Some(0));
    assert_eq!(down(3, false), Some(3), "no wrap: stays at the end");
    assert_eq!(step(&disabled, 0, Key::Up, Orientation::Vertical, false), Some(0));
    assert_eq!(step(&disabled, 0, Key::Right, Orientation::Vertical, true), None, "wrong axis");
    assert_eq!(step(&disabled, 0, Key::Left, Orientation::Horizontal, true), Some(3));
    assert_eq!(step(&[true, true], 0, Key::Down, Orientation::Vertical, true), None, "nothing enabled");
    assert_eq!(step(&[], 0, Key::Down, Orientation::Vertical, true), None);
}

#[test]
fn typeahead_finds_the_next_match_going_round() {
    let labels = ["Apple", "banana", "Avocado", "  apricot"];
    let disabled = [false, false, true, false];
    assert_eq!(typeahead(&labels, &disabled, 0, 'a'), Some(3), "case and leading space ignored, disabled skipped");
    assert_eq!(typeahead(&labels, &disabled, 3, 'A'), Some(0), "round");
    assert_eq!(typeahead(&labels, &disabled, 0, 'z'), None);
}
