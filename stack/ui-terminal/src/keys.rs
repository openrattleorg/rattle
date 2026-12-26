//! What a terminal sends: bytes in, keys, mouse events and pastes out.
//!
//! Owns: `Decoder` and `Input`. Never absorbs: reading the terminal
//! (`screen`) or what a key does (`session`).
//! The properties it keeps, tested in `tests/keys.rs`: bytes give the same
//! inputs however they are split; pasted text is one `Paste`, never keys, so
//! a paste cannot press Enter; a sequence it doesn't know gives nothing.

use ui_state::events::data::{Modifiers, MouseKind};

#[derive(Clone, Debug, PartialEq)]
pub enum Input {
    /// `key` has the name a browser gives it: "a", "Enter", "ArrowLeft".
    Key { key: String, modifiers: Modifiers },
    /// `x` and `y` count cells from 0. `button`: 0 main, 1 middle, 2 secondary.
    Mouse { kind: MouseKind, button: i16, x: usize, y: usize, modifiers: Modifiers },
    /// One step of the wheel, down or up.
    Wheel { down: bool, x: usize, y: usize, modifiers: Modifiers },
    Paste(String),
}

/// A sequence that is still open after this many bytes is not one.
const LONGEST_SEQUENCE: usize = 64;
/// A paste longer than this arrives in parts.
const LONGEST_PASTE: usize = 1 << 20;
const PASTE_END: &[u8] = b"\x1b[201~";

#[derive(Default)]
pub struct Decoder {
    held: Vec<u8>,
    pasting: bool,
}

/// What the start of the held bytes is.
enum Step {
    /// These many bytes are done, and gave this.
    Took(usize, Option<Input>),
    /// The bytes may go on: wait for more.
    Open,
}

fn key(name: impl Into<String>, modifiers: Modifiers) -> Option<Input> {
    Some(Input::Key { key: name.into(), modifiers })
}

impl Decoder {
    pub fn new() -> Decoder {
        Decoder::default()
    }

    /// Adds what the terminal sent, and gives every input that is complete.
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Input> {
        self.held.extend_from_slice(bytes);
        let mut inputs = Vec::new();
        let mut at = 0;
        while at < self.held.len() {
            let step = if self.pasting { paste(&self.held[at..]) } else { step(&self.held[at..]) };
            let Step::Took(count, input) = step else { break };
            if self.held[at..].starts_with(b"\x1b[200~") && !self.pasting {
                self.pasting = true;
            } else if self.pasting && self.held[at..at + count].ends_with(PASTE_END) {
                self.pasting = false;
            }
            at += count;
            inputs.extend(input);
        }
        self.held.drain(..at);
        inputs
    }

    /// The terminal has been quiet for a moment: an escape that nothing
    /// followed was the Escape key.
    pub fn quiet(&mut self) -> Vec<Input> {
        if self.pasting || self.held.first() != Some(&0x1b) {
            return Vec::new();
        }
        self.held.remove(0);
        let mut inputs: Vec<Input> = key("Escape", Modifiers::default()).into_iter().collect();
        inputs.extend(self.feed(&[]));
        inputs
    }
}

fn paste(bytes: &[u8]) -> Step {
    let text = |bytes: &[u8]| {
        let text = String::from_utf8_lossy(bytes).replace("\r\n", "\n").replace('\r', "\n");
        (!text.is_empty()).then_some(Input::Paste(text))
    };
    if let Some(end) = bytes.windows(PASTE_END.len()).position(|window| window == PASTE_END) {
        return Step::Took(end + PASTE_END.len(), text(&bytes[..end]));
    }
    if bytes.len() <= LONGEST_PASTE + PASTE_END.len() {
        return Step::Open;
    }
    // Cut before a character's first byte, and before a CR that may have its
    // LF in the bytes to come. Only back up past a real 2..=4 byte UTF-8 char.
    let mut cut = LONGEST_PASTE;
    if bytes[cut - 1] == b'\r' {
        cut -= 1;
    } else if bytes[cut] & 0xc0 == 0x80 {
        for back in 1..=3.min(cut) {
            let lead = bytes[cut - back];
            if lead & 0xc0 == 0x80 {
                continue;
            }
            let len = match lead {
                0xc2..=0xdf => 2,
                0xe0..=0xef => 3,
                0xf0..=0xf4 => 4,
                _ => 0,
            };
            if len > back {
                cut -= back;
            }
            break;
        }
    }
    Step::Took(cut, text(&bytes[..cut]))
}

fn step(bytes: &[u8]) -> Step {
    let none = Modifiers::default();
    let ctrl = Modifiers { ctrl: true, ..none };
    let shift = Modifiers { shift: true, ..none };
    match bytes[0] {
        0x1b => escape(bytes),
        b'\r' | b'\n' => Step::Took(1, key("Enter", none)),
        b'\t' => Step::Took(1, key("Tab", none)),
        0x7f | 0x08 => Step::Took(1, key("Backspace", none)),
        0 => Step::Took(1, key(" ", ctrl)),
        byte @ 1..=26 => Step::Took(1, key((b'a' + byte - 1) as char, ctrl)),
        byte @ 28..=31 => Step::Took(1, key((byte + 64) as char, ctrl)),
        byte if byte < 0x80 => {
            Step::Took(1, key(byte as char, if byte.is_ascii_uppercase() { shift } else { none }))
        }
        first => {
            let length = match first {
                0xc2..=0xdf => 2,
                0xe0..=0xef => 3,
                0xf0..=0xf4 => 4,
                _ => return Step::Took(1, None),
            };
            let held = &bytes[..length.min(bytes.len())];
            match std::str::from_utf8(held) {
                Ok(text) => {
                    let upper = text.chars().any(char::is_uppercase);
                    Step::Took(length, key(text, if upper { shift } else { none }))
                }
                // The character may only be cut short.
                Err(error) if error.error_len().is_none() => Step::Open,
                Err(error) => Step::Took(error.valid_up_to() + error.error_len().unwrap_or(1), None),
            }
        }
    }
}

fn escape(bytes: &[u8]) -> Step {
    match bytes.get(1) {
        None => Step::Open,
        Some(b'[') => control(bytes),
        Some(b'O') => match bytes.get(2) {
            None => Step::Open,
            Some(&last) => Step::Took(3, lettered(last).and_then(|name| key(name, Modifiers::default()))),
        },
        Some(0x1b) => Step::Took(1, key("Escape", Modifiers::default())),
        // Alt sends an escape before the key.
        Some(_) => match step(&bytes[1..]) {
            Step::Open => Step::Open,
            Step::Took(count, input) => Step::Took(
                count + 1,
                input.map(|input| match input {
                    Input::Key { key, modifiers } => Input::Key { key, modifiers: Modifiers { alt: true, ..modifiers } },
                    other => other,
                }),
            ),
        },
    }
}

fn lettered(last: u8) -> Option<&'static str> {
    Some(match last {
        b'A' => "ArrowUp",
        b'B' => "ArrowDown",
        b'C' => "ArrowRight",
        b'D' => "ArrowLeft",
        b'F' => "End",
        b'H' => "Home",
        b'P' => "F1",
        b'Q' => "F2",
        b'R' => "F3",
        b'S' => "F4",
        _ => return None,
    })
}

/// A control sequence: `ESC [`, parameters, and one final byte.
fn control(bytes: &[u8]) -> Step {
    let Some(length) = bytes[2..].iter().position(|byte| !(0x20..=0x3f).contains(byte)) else {
        return if bytes.len() > LONGEST_SEQUENCE { Step::Took(bytes.len(), None) } else { Step::Open };
    };
    let last = bytes[2 + length];
    let taken = length + 3;
    if !(0x40..=0x7e).contains(&last) {
        // Not a final byte: the sequence was cut off, and this starts anew.
        return Step::Took(taken - 1, None);
    }
    let Ok(parameters) = std::str::from_utf8(&bytes[2..2 + length]) else {
        return Step::Took(taken, None);
    };
    if let Some(mouse) = parameters.strip_prefix('<') {
        if !matches!(last, b'M' | b'm') {
            return Step::Took(taken, None);
        }
        return Step::Took(taken, mouse_event(mouse, last == b'M'));
    }
    let mut numbers = parameters.split(';').map(|number| number.parse::<u32>().unwrap_or(0));
    let first = numbers.next().unwrap_or(0);
    let held = modifiers(numbers.next().unwrap_or(1).saturating_sub(1));
    let name = match last {
        b'Z' => return Step::Took(taken, key("Tab", Modifiers { shift: true, ..held })),
        b'~' => match first {
            1 | 7 => "Home",
            2 => "Insert",
            3 => "Delete",
            4 | 8 => "End",
            5 => "PageUp",
            6 => "PageDown",
            11 => "F1",
            12 => "F2",
            13 => "F3",
            14 => "F4",
            15 => "F5",
            17 => "F6",
            18 => "F7",
            19 => "F8",
            20 => "F9",
            21 => "F10",
            23 => "F11",
            24 => "F12",
            _ => return Step::Took(taken, None),
        },
        last => match lettered(last) {
            Some(name) => name,
            None => return Step::Took(taken, None),
        },
    };
    Step::Took(taken, key(name, held))
}

/// The bits xterm sends: 1 shift, 2 alt, 4 ctrl, 8 meta.
fn modifiers(bits: u32) -> Modifiers {
    Modifiers { shift: bits & 1 != 0, alt: bits & 2 != 0, ctrl: bits & 4 != 0, meta: bits & 8 != 0 }
}

/// `button;x;y` of the SGR mouse protocol, whose cells count from 1.
fn mouse_event(parameters: &str, pressed: bool) -> Option<Input> {
    let numbers: Vec<usize> = parameters.split(';').map(|number| number.parse().ok()).collect::<Option<_>>()?;
    let [code, x, y] = numbers[..] else { return None };
    let (x, y) = (x.checked_sub(1)?, y.checked_sub(1)?);
    let modifiers = Modifiers { shift: code & 4 != 0, alt: code & 8 != 0, ctrl: code & 16 != 0, meta: false };
    match code & !28 {
        button @ 0..=2 => {
            let kind = if pressed { MouseKind::Down } else { MouseKind::Up };
            Some(Input::Mouse { kind, button: button as i16, x, y, modifiers })
        }
        64 => Some(Input::Wheel { down: false, x, y, modifiers }),
        65 => Some(Input::Wheel { down: true, x, y, modifiers }),
        _ => None,
    }
}
