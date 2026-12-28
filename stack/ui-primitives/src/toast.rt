//! Toasts: short notices that announce themselves and go away. Ordinary
//! notices go in a polite live region (read when the user is idle) and
//! errors in an assertive one (read at once). Each closes after its time
//! unless it has none, has a close button, and Escape closes the newest.

use crate::part::Part;
use crate::Key;
use ui::element::{BuildError, Element};

/// How urgent a toast is, which decides how it is announced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Info,
    Success,
    Error,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Info => "info",
            Kind::Success => "success",
            Kind::Error => "error",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toast {
    pub id: u64,
    pub text: String,
    pub kind: Kind,
    /// Milliseconds left before it closes; `None` stays until closed.
    pub left_ms: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Toaster {
    toasts: Vec<Toast>,
    next: u64,
}

impl Toaster {
    pub fn new() -> Toaster {
        Toaster::default()
    }

    /// The toasts showing, oldest first.
    pub fn toasts(&self) -> &[Toast] {
        &self.toasts
    }

    /// Shows a toast for `duration_ms` (`None`: until closed). Returns its id.
    pub fn push(&mut self, text: &str, kind: Kind, duration_ms: Option<u64>) -> u64 {
        let id = self.next;
        self.next += 1;
        self.toasts.push(Toast { id, text: text.to_string(), kind, left_ms: duration_ms });
        id
    }

    /// Closes toast `id`. Returns whether it was showing.
    pub fn dismiss(&mut self, id: u64) -> bool {
        let before = self.toasts.len();
        self.toasts.retain(|toast| toast.id != id);
        self.toasts.len() != before
    }

    /// `ms` milliseconds passed: toasts whose time is up close. Returns
    /// the ids closed.
    pub fn tick(&mut self, ms: u64) -> Vec<u64> {
        let mut closed = Vec::new();
        self.toasts.retain_mut(|toast| match &mut toast.left_ms {
            Some(left) if *left <= ms => {
                closed.push(toast.id);
                false
            }
            Some(left) => {
                *left -= ms;
                true
            }
            None => true,
        });
        closed
    }

    /// Escape closes the newest toast. Returns the id closed.
    pub fn key(&mut self, key: Key) -> Option<u64> {
        if key != Key::Escape {
            return None;
        }
        self.toasts.pop().map(|toast| toast.id)
    }

    /// The notification area: a section named "Notifications" holding a
    /// polite region (info and success) and an assertive one (errors),
    /// both always present so screen readers are listening before the
    /// first toast arrives. Each toast has a close button named `close`.
    pub fn view(&self, close: &str) -> Result<Element, BuildError> {
        let region = |role: &str, live: &str, errors: bool| {
            let toasts = self.toasts.iter().filter(|toast| (toast.kind == Kind::Error) == errors).map(|toast| {
                Part::new("div", "toast")
                    .attr("id", format!("toast-{}", toast.id))
                    .attr("data-state", toast.kind.name())
                    .child(Part::new("p", "text").text(&toast.text).build())
                    .child(
                        Part::new("button", "close")
                            .attr("type", "button")
                            .attr("aria-label", format!("{close}: {}", toast.text))
                            .text("×")
                            .build(),
                    )
                    .build()
            });
            Part::new("div", "region").attr("role", role).attr("aria-live", live).children(toasts).build()
        };
        Part::new("section", "toaster")
            .attr("aria-label", "Notifications")
            .child(region("status", "polite", false))
            .child(region("alert", "assertive", true))
            .build()
    }
}
