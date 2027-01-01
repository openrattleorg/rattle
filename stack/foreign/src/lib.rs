//! `foreign`: the calls into other languages that the stack needs and plain Rust cannot make, each in
//! its own module, so that the crates that use them stay free of `unsafe` (issue 850).
//!
//! Owns: `prng` (on Windows, `ProcessPrng` of `bcryptprimitives.dll`, the system's random bytes),
//! `webview` (on macOS and Windows, windows with the system's web view), `program` (what a program and such a window say to
//! each other, also for `foreign_gtk`, the window on Linux), `platform` (on macOS, the permission
//! for the camera and the microphone, and the Dock icon's label), `panel` (on macOS, the panels for
//! choosing files), `entitlement` (on macOS, what the program's signature opens to it), `icloud` (on macOS,
//! the files that a program keeps in iCloud) and `gamekit` (on macOS, Game Center: who plays, scores,
//! achievements and the proof of who plays for a server). On both systems, `path` asks the OS for the path of an open file.
//! On Windows, `browser` opens links and `loopback` binds exclusive TCP listeners.
//! Never absorbs: any logic. A module here is one declaration, one `unsafe` block with its `SAFETY`
//! comment, and a safe function that says what it does and does not promise; what to do with the
//! answer belongs to the caller (`crypto::random` decides what a failure means). No crates.
//!
//! The platform web views call back into `webview`, which asks its caller what to answer.
//!
//! On Linux there is only `program`, which calls nothing: a call to another library here would make every program that
//! uses `crypto` need the system's C library. On any other system the crate is empty.

#[cfg(any(windows, target_os = "macos"))]
pub mod path;
#[cfg(windows)]
pub mod browser;
#[cfg(windows)]
pub mod loopback;
#[cfg(target_os = "macos")]
pub mod entitlement;
#[cfg(target_os = "macos")]
pub mod gamekit;
#[cfg(target_os = "macos")]
pub mod icloud;
#[cfg(windows)]
pub mod prng;
#[cfg(target_os = "macos")]
pub mod panel;
#[cfg(target_os = "macos")]
pub mod platform;
#[cfg(target_os = "macos")]
pub mod webview;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod program;
#[cfg(windows)]
pub mod webview2;
#[cfg(windows)]
pub use webview2 as webview;

#[cfg(test)]
mod tests;
