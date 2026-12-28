//! The typed data each kind of event carries, and the names a renderer
//! and an element's `data-on-<name>` attribute use for them.
//!
//! Owns: the kind enums (`PointerKind`, `MediaKind`, ...) with their
//! names, and the data structs. Never absorbs: dispatch, which is
//! `events`, or reading native events, which is each renderer's.
//! Positions are in the renderer's units, relative to the viewport; times
//! are in seconds.

use crate::files::FileInfo;
use crate::transfer::Transfer;

macro_rules! kinds {
    ($(#[$doc:meta])* $kind:ident { $($variant:ident => $name:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $kind {
            $($variant),+
        }

        impl $kind {
            /// Every kind, in a fixed order.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// The event's name: `data-on-<name>` listens for it.
            pub fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name),+
                }
            }
        }
    };
}

/// Keys held while the event happened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

kinds!(
    /// A pointer of any type: mouse, pen or touch.
    PointerKind {
        Down => "pointerdown",
        Up => "pointerup",
        Move => "pointermove",
        Over => "pointerover",
        Out => "pointerout",
        Enter => "pointerenter",
        Leave => "pointerleave",
        Cancel => "pointercancel",
        GotCapture => "gotpointercapture",
        LostCapture => "lostpointercapture",
    }
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerType {
    Mouse,
    Pen,
    Touch,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pointer {
    /// Stable while the pointer is down, so moves can be told apart.
    pub id: i32,
    pub kind: PointerType,
    pub primary: bool,
    pub x: f64,
    pub y: f64,
    /// Bit 0 the main button, 1 the secondary, 2 the middle.
    pub buttons: u16,
    /// 0 to 1; 0.5 for a button held with no pressure sensor.
    pub pressure: f64,
    pub width: f64,
    pub height: f64,
    pub modifiers: Modifiers,
}

kinds!(
    /// Mouse events besides `click`, which is `Event::Click`.
    MouseKind {
        DoubleClick => "dblclick",
        AuxClick => "auxclick",
        ContextMenu => "contextmenu",
        Down => "mousedown",
        Up => "mouseup",
        Move => "mousemove",
        Over => "mouseover",
        Out => "mouseout",
        Enter => "mouseenter",
        Leave => "mouseleave",
    }
);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mouse {
    pub x: f64,
    pub y: f64,
    /// The button that changed: 0 main, 1 middle, 2 secondary.
    pub button: i16,
    pub buttons: u16,
    pub modifiers: Modifiers,
}

kinds!(
    TouchKind {
        Start => "touchstart",
        Move => "touchmove",
        End => "touchend",
        Cancel => "touchcancel",
    }
);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchPoint {
    pub id: i32,
    pub x: f64,
    pub y: f64,
    pub radius_x: f64,
    pub radius_y: f64,
    pub force: f64,
}

/// The renderer owns the lists for the dispatch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch<'a> {
    /// Every touch on the surface now.
    pub touches: &'a [TouchPoint],
    /// The touches this event is about.
    pub changed: &'a [TouchPoint],
    pub modifiers: Modifiers,
}

/// How a wheel's deltas are counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WheelMode {
    Pixel,
    Line,
    Page,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wheel {
    pub dx: f64,
    pub dy: f64,
    pub dz: f64,
    pub mode: WheelMode,
    pub x: f64,
    pub y: f64,
    pub modifiers: Modifiers,
}

kinds!(
    /// Keys with full data. `Event::KeyDown` is the short form of a key
    /// press; both reach `data-on-keydown`.
    KeyKind {
        Down => "keydown",
        Up => "keyup",
    }
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key<'a> {
    /// What the key means with the layout and modifiers: "a", "A", "Enter".
    pub key: &'a str,
    /// Where it is on the keyboard, whatever the layout: "KeyA".
    pub code: &'a str,
    pub repeat: bool,
    /// Part of an input method's composition.
    pub composing: bool,
    pub modifiers: Modifiers,
}

kinds!(
    /// `Focus` and `Blur` stay on the element; `In` and `Out` bubble.
    FocusKind {
        Focus => "focus",
        Blur => "blur",
        In => "focusin",
        Out => "focusout",
    }
);

kinds!(
    ClipboardKind {
        Copy => "copy",
        Cut => "cut",
        Paste => "paste",
    }
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clipboard<'a> {
    /// The text pasted, or the selection being copied or cut.
    pub text: Option<&'a str>,
}

kinds!(
    DragKind {
        Start => "dragstart",
        Drag => "drag",
        End => "dragend",
        Enter => "dragenter",
        Over => "dragover",
        Leave => "dragleave",
        Drop => "drop",
    }
);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drag<'a> {
    pub x: f64,
    pub y: f64,
    /// The data and files carried (`crate::transfer`); file bytes are
    /// read through the renderer's `crate::files::FileSource`.
    pub transfer: &'a Transfer,
    pub modifiers: Modifiers,
}

kinds!(
    MediaKind {
        Play => "play",
        Playing => "playing",
        Pause => "pause",
        Ended => "ended",
        TimeUpdate => "timeupdate",
        DurationChange => "durationchange",
        VolumeChange => "volumechange",
        RateChange => "ratechange",
        Seeking => "seeking",
        Seeked => "seeked",
        Waiting => "waiting",
        CanPlay => "canplay",
        CanPlayThrough => "canplaythrough",
        LoadStart => "loadstart",
        LoadedData => "loadeddata",
        LoadedMetadata => "loadedmetadata",
        Progress => "progress",
        Stalled => "stalled",
        Suspend => "suspend",
        Emptied => "emptied",
        Abort => "abort",
        Error => "error",
    }
);

/// The media element's state when the event fired.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Media {
    pub current_time: f64,
    /// Infinite for a live stream, NaN before it is known.
    pub duration: f64,
    pub volume: f64,
    pub rate: f64,
    pub muted: bool,
    pub paused: bool,
    pub ended: bool,
}

kinds!(
    AnimationKind {
        Start => "animationstart",
        End => "animationend",
        Iteration => "animationiteration",
        Cancel => "animationcancel",
    }
);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Animation<'a> {
    pub name: &'a str,
    pub elapsed: f64,
    /// "" for the element itself, or "::before" and the like.
    pub pseudo: &'a str,
}

kinds!(
    TransitionKind {
        Run => "transitionrun",
        Start => "transitionstart",
        End => "transitionend",
        Cancel => "transitioncancel",
    }
);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transition<'a> {
    pub property: &'a str,
    pub elapsed: f64,
    pub pseudo: &'a str,
}

kinds!(
    ScrollKind {
        Scroll => "scroll",
        End => "scrollend",
    }
);

/// How far the element's content is scrolled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollPosition {
    pub top: f64,
    pub left: f64,
}

kinds!(
    SelectionKind {
        Start => "selectstart",
        Select => "select",
        Change => "selectionchange",
    }
);

/// Offsets in characters of the field's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection<'a> {
    pub start: u32,
    pub end: u32,
    pub text: &'a str,
}

kinds!(
    /// Form events besides `input` and `submit`, which are `Event::Input`
    /// and `Event::Submit`.
    FormKind {
        Change => "change",
        BeforeInput => "beforeinput",
        Invalid => "invalid",
        Reset => "reset",
    }
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Form<'a> {
    /// The field's value; "" for a form.
    pub value: &'a str,
    /// The files a file input holds after a change; empty otherwise.
    pub files: &'a [FileInfo],
}

kinds!(
    /// What `gestures` makes of a run of touches.
    GestureKind {
        Tap => "tap",
        DoubleTap => "doubletap",
        LongPress => "longpress",
        Swipe => "swipe",
        Pinch => "pinch",
    }
);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gesture {
    /// Where the finger is, or the middle of the two of a pinch.
    pub x: f64,
    pub y: f64,
    /// How far that moved since the gesture began.
    pub dx: f64,
    pub dy: f64,
    /// How far apart the fingers of a pinch are, against 1 where it began.
    pub scale: f64,
    /// False while a pinch goes on. The others arrive once, when done.
    pub ended: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Gesture {
    /// The way a swipe went, by the longer of its two sides.
    pub fn direction(&self) -> Direction {
        match self.dx.abs() >= self.dy.abs() {
            true if self.dx < 0.0 => Direction::Left,
            true => Direction::Right,
            false if self.dy < 0.0 => Direction::Up,
            false => Direction::Down,
        }
    }
}
