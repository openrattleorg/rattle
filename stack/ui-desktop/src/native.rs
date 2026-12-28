//! Features of the system that a component calls by name (issue 350), such as the label on the Dock icon.
//!
//! A feature is a `Plugin`: a value that says which permissions it needs and does one thing. `call` is the one
//! way to run it, and does so only when the user has allowed all of them. An app's own plugins work like the
//! ones here. macOS only for now; elsewhere every permission is `Unsupported`.
//!
//! Owns what a permission's state means. Never absorbs a call to the system, which `foreign::platform` makes.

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
    /// The user has not been asked: `ask` does.
    NotAsked,
    /// The user said no. Only they can change it, in the system's settings.
    Refused,
    /// A rule of this Mac forbids it, whatever the user says.
    Blocked,
    Allowed,
    /// This system has no such permission here yet.
    Unsupported,
}

/// How `permission` stands now. Shows nothing to the user.
pub fn access(permission: Permission) -> Access {
    #[cfg(target_os = "macos")]
    {
        let media = media(permission);
        access_of(foreign::platform::declared(media.key()), foreign::platform::media_status(media))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = permission;
        Access::Unsupported
    }
}

/// Has the system ask the user for `permission` if it is `NotAsked`, and does nothing otherwise. It does not wait
/// for the answer: look at `access` in a later event.
pub fn ask(permission: Permission) {
    if access(permission) == Access::NotAsked {
        #[cfg(target_os = "macos")]
        foreign::platform::ask_media(media(permission));
    }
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
