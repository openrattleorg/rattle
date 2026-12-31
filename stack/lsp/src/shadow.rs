// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! A copy of the workspace for the check command, in which each open file has
//! the editor's text. Only the open files and the folders that hold them are
//! made anew: all else is a link to the workspace. Also owns the platform
//! operations for identifying and opening workspace files.

use std::collections::HashMap;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{env, fs, process};

use crate::place::plain;

/// A folder of our own that is deleted when this is dropped.
pub struct Shadow {
    folder: PathBuf,
}

impl Shadow {
    /// Copies the workspace at `root`, given the text of its open files.
    pub fn new(root: &Path, texts: &HashMap<PathBuf, String>) -> io::Result<Shadow> {
        let time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        // The clock can give two copies the same time.
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        // `create` refuses a folder that exists, so nobody else can have made it.
        let folder = env::temp_dir().join(format!("rattle-lsp-{}-{}-{count}", process::id(), time.as_nanos()));
        create(&folder)?;
        // From here on, a failure drops it, which deletes the folder.
        let shadow = Shadow { folder: folder.canonicalize()? };
        fill(root, &shadow.root(), texts)?;
        Ok(shadow)
    }

    /// The copy of the workspace's folder.
    pub fn root(&self) -> PathBuf {
        self.folder.join("workspace")
    }

    /// A file beside the copy.
    pub fn file(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    /// The file of the workspace at `root` that a path in the check's report is.
    pub fn original(&self, root: &Path, reported: &Path) -> PathBuf {
        let whole = plain(&self.root().join(reported));
        match whole.strip_prefix(self.root()) {
            Ok(inside) => root.join(inside),
            Err(_) => whole,
        }
    }
}

impl Drop for Shadow {
    fn drop(&mut self) {
        // It deletes links, never what they lead to.
        let _ = fs::remove_dir_all(&self.folder);
    }
}

fn fill(real: &Path, copy: &Path, texts: &HashMap<PathBuf, String>) -> io::Result<()> {
    create(copy)?;
    let below = |path: &Path| texts.keys().any(|open| open != path && open.starts_with(path));
    for entry in fs::read_dir(real)? {
        let entry = entry?;
        let (path, to) = (entry.path(), copy.join(entry.file_name()));
        if below(&path) && path.is_dir() {
            fill(&path, &to, texts)?;
        } else {
            link(&path, &to)?;
        }
    }
    // Those that are open and not on the disk yet are here too, if their folder is.
    for (path, text) in texts.iter().filter(|(path, _)| path.parent() == Some(real)) {
        if let Some(name) = path.file_name() {
            place(&copy.join(name), text)?;
        }
    }
    Ok(())
}

/// Makes a file of the copy in place of its link, as writing through that would
/// change the workspace. The link can have the name in other letters, if the disk
/// takes capitals and small ones for the same.
fn place(file: &Path, text: &str) -> io::Result<()> {
    if file.symlink_metadata().is_ok() {
        fs::remove_file(file)?;
    }
    fs::File::create_new(file)?.write_all(text.as_bytes())
}

/// Detect changes to a file linked into the copy even if size and mtime stay the same.
#[cfg(unix)]
pub fn change(about: &fs::Metadata) -> Option<(u64, i64, i64)> {
    use std::os::unix::fs::MetadataExt;
    Some((about.ino(), about.ctime(), about.ctime_nsec()))
}

#[cfg(not(unix))]
pub fn change(_: &fs::Metadata) -> Option<(u64, i64, i64)> {
    None
}

/// Makes a folder that only this user can read, as unsaved text goes there.
#[cfg(unix)]
fn create(folder: &Path) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new().mode(0o700).create(folder)
}

#[cfg(unix)]
fn link(real: &Path, copy: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(real, copy)
}

#[cfg(not(unix))]
fn create(folder: &Path) -> io::Result<()> {
    fs::create_dir(folder)
}

#[cfg(not(unix))]
fn link(_: &Path, _: &Path) -> io::Result<()> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "the check needs symbolic links as macOS and Linux have them"))
}

/// A pipe can replace a regular file between the metadata check and open.
#[cfg(unix)]
pub fn open_for_search(path: &Path) -> io::Result<fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut options = fs::OpenOptions::new();
    // O_NONBLOCK differs between the Unix ABIs.
    let nonblock = if !cfg!(any(target_os = "linux", target_os = "android")) {
        4 // macOS and the BSDs
    } else if cfg!(any(target_arch = "mips", target_arch = "mips64",
                       target_arch = "mips32r6", target_arch = "mips64r6")) {
        0x80
    } else if cfg!(any(target_arch = "sparc", target_arch = "sparc64")) {
        0x4000
    } else {
        0x800
    };
    options.custom_flags(nonblock);
    options.read(true).open(path)
}

#[cfg(not(unix))]
pub fn open_for_search(path: &Path) -> io::Result<fs::File> {
    fs::File::open(path)
}

/// Ask about the handle. The path used to open it may already point elsewhere.
#[cfg(all(unix, not(target_os = "macos")))]
pub fn opened_path(file: &fs::File) -> Option<PathBuf> {
    use std::os::fd::AsRawFd;
    fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd())).ok()
}

#[cfg(any(windows, target_os = "macos"))]
pub fn opened_path(file: &fs::File) -> Option<PathBuf> {
    foreign::path::of_file(file)
}

#[cfg(not(any(unix, windows)))]
pub fn opened_path(_: &fs::File) -> Option<PathBuf> {
    None
}

#[cfg(unix)]
pub fn replaced(before: &fs::Metadata, after: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    (before.dev(), before.ino()) != (after.dev(), after.ino())
}

#[cfg(not(unix))]
pub fn replaced(_: &fs::Metadata, _: &fs::Metadata) -> bool {
    false
}
