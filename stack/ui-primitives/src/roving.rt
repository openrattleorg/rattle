//! Moving among a list of items with the arrow keys, Home, End and
//! typeahead, skipping disabled items: the shared keyboard model of menus,
//! tabs, accordions and selects ("roving" focus: one item takes Tab, the
//! arrows move between them).

use crate::Key;

/// Which arrows move: Up and Down, or Left and Right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    Vertical,
    Horizontal,
}

/// The first item that is not disabled.
pub fn first(disabled: &[bool]) -> Option<usize> {
    disabled.iter().position(|d| !d)
}

/// The last item that is not disabled.
pub fn last(disabled: &[bool]) -> Option<usize> {
    disabled.iter().rposition(|d| !d)
}

/// The item `key` moves to from `current`, or `None` when the key does not
/// move or nothing is enabled. With `wrap`, the arrows go round the ends;
/// without, they stop at the last enabled item.
pub fn step(disabled: &[bool], current: usize, key: Key, orientation: Orientation, wrap: bool) -> Option<usize> {
    let forward = match (key, orientation) {
        (Key::Home, _) => return first(disabled),
        (Key::End, _) => return last(disabled),
        (Key::Down, Orientation::Vertical) | (Key::Right, Orientation::Horizontal) => true,
        (Key::Up, Orientation::Vertical) | (Key::Left, Orientation::Horizontal) => false,
        _ => return None,
    };
    let count = disabled.len();
    let mut at = current.min(count.checked_sub(1)?);
    for _ in 0..count {
        at = match (forward, wrap) {
            (true, _) if at + 1 < count => at + 1,
            (false, _) if at > 0 => at - 1,
            (true, true) => 0,
            (false, true) => count - 1,
            (_, false) => return (!disabled[current.min(count - 1)]).then_some(current).or(first(disabled)),
        };
        if !disabled[at] {
            return Some(at);
        }
    }
    None
}

/// The next enabled item after `current` whose label starts with `c`,
/// case ignored, going round; `None` if there is none.
pub fn typeahead(labels: &[&str], disabled: &[bool], current: usize, c: char) -> Option<usize> {
    let count = labels.len();
    let wanted: String = c.to_lowercase().collect();
    (1..=count)
        .map(|offset| (current + offset) % count)
        .find(|&at| !disabled[at] && labels[at].trim_start().to_lowercase().starts_with(&wanted))
}
