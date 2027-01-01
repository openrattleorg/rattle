//! Features of the system that a component calls by name (issue 350), such as the label on the Dock icon.
//!
//! A feature is a `Plugin`: a value that says which permissions it needs and does one thing. `call` is the one
//! way to run it, and does so only when the user has allowed all of them. An app's own plugins work like the
//! ones here. macOS asks through the system. A Linux app document can ask its window's Rust permission handler.
//!
//! Owns what a permission's state means. Never absorbs a call to the system, which `foreign::platform` makes.

use crate::Window;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::Arc;

/// Keeps a window's callback shareable when its configuration is cloned.
#[derive(Clone)]
pub(crate) struct MediaHandler(pub Arc<dyn Fn(Window, MediaRequest) + Send + Sync>);

impl std::fmt::Debug for MediaHandler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MediaHandler")
    }
}

impl PartialEq for MediaHandler {
    fn eq(&self, other: &Self) -> bool {
        <Arc<dyn Fn(Window, MediaRequest) + Send + Sync>>::ptr_eq(&self.0, &other.0)
    }
}

/// Something the user has to allow first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    Camera,
    Microphone,
}

/// How a permission stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// The app's metadata does not say why it wants this, so macOS would not even ask. The reason is the key
    /// `camera` or `microphone` of `app.json`, which `app package` puts in the app. A program that is not in
    /// an app always gets this.
    Undeclared,
    /// The user has not answered yet. `ask` starts the macOS system prompt.
    NotAsked,
    /// The request was denied. On macOS the user can change it in the system settings.
    Refused,
    /// A rule of this Mac forbids it, whatever the user says.
    Blocked,
    Allowed,
    /// This system has no such permission here yet.
    Unsupported,
}

/// How `permission` stands now. On Linux, reports the current app document's latest answer.
/// Shows nothing to the user.
pub fn access(permission: Permission) -> Access {
    #[cfg(target_os = "macos")]
    {
        let media = media(permission);
        access_of(foreign::platform::declared(media.key()), foreign::platform::media_status(media))
    }
    #[cfg(target_os = "linux")]
    {
        use crate::webview::media::Access as From;
        match crate::this().and_then(|window| {
            crate::webview::media_access(window.0, permission == Permission::Camera)
        }) {
            Some(From::NotAsked) => Access::NotAsked,
            Some(From::Allowed) => Access::Allowed,
            Some(From::Refused) => Access::Refused,
            None => Access::Unsupported,
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _ = permission;
        Access::Unsupported
    }
}

/// On macOS, starts the system prompt if the state is `NotAsked`. Look at `access` in a later event.
/// A Linux document asks with `getUserMedia` and the app's Rust handler answers that request.
pub fn ask(permission: Permission) {
    #[cfg(target_os = "macos")]
    if access(permission) == Access::NotAsked {
        foreign::platform::ask_media(media(permission));
    }
    #[cfg(not(target_os = "macos"))]
    let _ = permission;
}

/// One request from a Linux app document. The camera and microphone are answered together.
/// It stays on the desktop thread, and an unanswered drop refuses it.
pub struct MediaRequest {
    number: Option<usize>,
    camera: bool,
    microphone: bool,
    thread: PhantomData<Rc<()>>,
}

impl MediaRequest {
    /// Wraps the GTK request number and device flags for delivery to the app.
    #[cfg(target_os = "linux")]
    pub(crate) fn new(number: usize, devices: crate::webview::media::Devices) -> Self {
        Self { number: Some(number), camera: devices.camera, microphone: devices.microphone, thread: PhantomData }
    }

    /// Whether the document asked for video from the camera.
    pub fn camera(&self) -> bool { self.camera }

    /// Whether the document asked for audio from the microphone.
    pub fn microphone(&self) -> bool { self.microphone }

    /// Allows the requested devices. Returns `false` if the request has already ended.
    pub fn allow(mut self) -> bool { self.finish(true) }

    /// Refuses the requested devices. Returns `false` if the request has already ended.
    pub fn refuse(mut self) -> bool { self.finish(false) }

    /// Consumes the request number so only the first answer reaches the backend.
    fn finish(&mut self, allow: bool) -> bool {
        let number = self.number.take();
        #[cfg(target_os = "linux")]
        return number.is_some_and(|number| crate::webview::answer_media(number, allow));
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (number, allow);
            false
        }
    }
}

impl Drop for MediaRequest {
    fn drop(&mut self) { self.finish(false); }
}

#[cfg(target_os = "macos")]
fn media(permission: Permission) -> foreign::platform::Media {
    match permission {
        Permission::Camera => foreign::platform::Media::Camera,
        Permission::Microphone => foreign::platform::Media::Microphone,
    }
}

/// From the app's metadata and the system's number for the user's answer.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn access_of(declared: bool, status: Option<isize>) -> Access {
    match status {
        None => Access::Unsupported,
        Some(_) if !declared => Access::Undeclared,
        Some(0) => Access::NotAsked,
        Some(2) => Access::Refused,
        Some(3) => Access::Allowed,
        // 1, and any number a later system may add.
        Some(_) => Access::Blocked,
    }
}

/// A feature of the system. Its fields are what it is given.
pub trait Plugin {
    type Answer;
    /// Each has to be `Allowed` before `run` is called.
    const NEEDS: &'static [Permission];
    /// Called by `call`, on the thread of the component.
    fn run(self) -> Self::Answer;
}

/// The first permission that is missing, and how it stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Denied {
    pub permission: Permission,
    pub access: Access,
}

impl std::fmt::Display for Denied {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self.permission {
            Permission::Camera => "camera",
            Permission::Microphone => "microphone",
        };
        match self.access {
            Access::Undeclared => write!(f, "{name}: app.json does not say why the app wants it"),
            Access::NotAsked => write!(f, "{name}: the user has not been asked"),
            Access::Refused if cfg!(target_os = "linux") => write!(f, "{name}: the request was refused"),
            Access::Refused => write!(f, "{name}: the user said no"),
            Access::Blocked => write!(f, "{name}: not allowed on this computer"),
            Access::Allowed => write!(f, "{name}: allowed"),
            Access::Unsupported => write!(f, "{name}: not on this system yet"),
        }
    }
}

impl std::error::Error for Denied {}

/// Runs `plugin` if everything it needs is allowed. Never asks the user: that is `ask`, at a moment the app picks.
pub fn call<P: Plugin>(plugin: P) -> Result<P::Answer, Denied> {
    call_with(plugin, access)
}

pub(crate) fn call_with<P: Plugin>(plugin: P, access: impl Fn(Permission) -> Access) -> Result<P::Answer, Denied> {
    for &permission in P::NEEDS {
        let access = access(permission);
        if access != Access::Allowed {
            return Err(Denied { permission, access });
        }
    }
    Ok(plugin.run())
}

/// A short label on the app's Dock icon, such as a number of unread messages; an empty one takes it away.
/// The answer is what the icon shows now, or `None` when no window is open or the system has no Dock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Badge(pub String);

impl Plugin for Badge {
    type Answer = Option<String>;
    const NEEDS: &'static [Permission] = &[];

    fn run(self) -> Option<String> {
        #[cfg(target_os = "macos")]
        return foreign::platform::badge(&self.0);
        #[cfg(not(target_os = "macos"))]
        None
    }
}
