// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! A copy of the workspace for the check command, in which each open file has
//! the editor's text. Only the open files, the folders that hold them, and the
//! sources and the `target` of a package are made anew: all else is a link to
//! the workspace. Also owns the platform operations for identifying and opening
//! workspace files.

use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{env, fs, process};

use json::Value;

use crate::place::plain;

/// The most entries and bytes of packages that are copied, their manifests too, as a
/// copy is made at each pause in the typing.
pub const MAX_ENTRIES: u64 = 5000;
pub const MAX_BYTES: u64 = 64 << 20;
/// The most folders in each other that are copied, as each takes a part of the thread's stack.
pub const MAX_DEPTH: usize = 128;
/// `cargo rattle` refuses a longer manifest. Its values take many times the memory of its text.
pub const MAX_MANIFEST: u64 = 1 << 20;

/// A folder of our own that is deleted when this is dropped.
pub struct Shadow {
    folder: PathBuf,
    /// Why the packages could not be copied, if all but the open files are links.
    pub only_links: Option<String>,
}

impl Shadow {
    /// Copies the workspace at `root`, given the text of its open files, until `stop` is set.
    pub fn new(root: &Path, texts: &HashMap<PathBuf, String>, stop: &AtomicBool) -> io::Result<Shadow> {
        let mut shadow = Shadow::bare()?;
        let texts = &with_real_names(root, texts);
        let deepest = shadow.root().components().count() + MAX_DEPTH;
        let mut copier = Copier { texts, stop, entries: MAX_ENTRIES, bytes: MAX_BYTES, deepest };
        if let Err(why) = copier.fill(root, &shadow.root(), Some(&[])) {
            // Links are enough for a command that only reads, and cost next to nothing.
            let _ = fs::remove_dir_all(shadow.root());
            copier.fill(root, &shadow.root(), None)?;
            shadow.only_links = Some(why.to_string());
        }
        Ok(shadow)
    }

    /// A folder of our own with nothing in it, for what a command writes.
    pub fn bare() -> io::Result<Shadow> {
        let time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        // The clock can give two copies the same time.
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        // `create` refuses a folder that exists, so nobody else can have made it.
        let folder = env::temp_dir().join(format!("rattle-lsp-{}-{}-{count}", process::id(), time.as_nanos()));
        create(&folder)?;
        // From here on, a failure drops it, which deletes the folder.
        Ok(Shadow { folder: folder.canonicalize()?, only_links: None })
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

/// Makes a copy, with what is left of the most that it may copy.
struct Copier<'a> {
    texts: &'a HashMap<PathBuf, &'a str>,
    stop: &'a AtomicBool,
    entries: u64,
    bytes: u64,
    /// The most parts of the path of a folder in the copy.
    deepest: usize,
}

impl Copier<'_> {
    /// Copies a folder. `above` are the sources of the packages that it is in, and `None`
    /// makes links of them and of a `target`, as of everything else that is not open.
    fn fill(&mut self, real: &Path, copy: &Path, above: Option<&[PathBuf]>) -> io::Result<()> {
        self.check_depth(copy)?;
        create(copy)?;
        let mut whole = above.unwrap_or_default().to_vec();
        let manifest = real.join("Rattle.json");
        if above.is_some() && manifest.is_file() {
            // `cargo rattle` writes and deletes in the `target` beside a Rattle.json, and
            // refuses one that is a link. So it gets its own, with the packages that were
            // downloaded, or each check would download them again.
            create(&copy.join("target"))?;
            let packages = real.join("target/packages");
            if is_folder(&real.join("target")) && is_folder(&packages) {
                unless_gone(self.duplicate(&packages, &copy.join("target/packages"), &HashMap::new()))?;
            }
            // It also refuses a source that is a link out of the package.
            let text = match self.texts.get(&manifest) {
                Some(open) => (*open).to_owned(),
                None => self.text_of(&manifest)?,
            };
            if text.len() as u64 <= MAX_MANIFEST {
                // Some editors on Windows begin a file with this mark, and `cargo rattle` takes it.
                whole.extend(sources(real, text.strip_prefix('\u{feff}').unwrap_or(&text)));
            }
        }
        for entry in fs::read_dir(real)? {
            let entry = entry?;
            let (path, to) = (entry.path(), copy.join(entry.file_name()));
            // Links cost next to nothing, so only what is around a package's sources is counted.
            self.take(u64::from(!whole.is_empty()), 0)?;
            if to.exists() {
                // The `target` from above, also if the disk takes `Target` for the same.
                continue;
            }
            if self.texts.contains_key(&path) && path.is_dir() {
                // A change of branches can put a folder in the place of an open file.
                continue;
            }
            let holds = |inner: &PathBuf| inner.starts_with(&path);
            let is_open = self.texts.keys().any(holds);
            unless_gone(if is_folder(&path) && whole.contains(&path) {
                self.duplicate(&path, &to, self.texts)
            } else if is_folder(&path) && (is_open || whole.iter().any(holds)) {
                self.fill(&path, &to, above.map(|_| &whole[..]))
            } else if is_open && path.is_dir() {
                // Behind a link only what is open is real: the link can lead out of the
                // package, which a command has to see, or to a folder that it is in.
                self.fill(&path, &to, None)
            } else {
                link(&path, &to)
            })?;
        }
        put_open(real, copy, self.texts)
    }

    /// Copies a folder with the bytes of its files. A link in it stays the link that
    /// it is, and is not followed: what it leads to may be no part of the package.
    fn duplicate(&mut self, real: &Path, copy: &Path, texts: &HashMap<PathBuf, &str>) -> io::Result<()> {
        self.check_depth(copy)?;
        let entries = match fs::read_dir(real) {
            Err(why) if !is_gone(&why) => return link(real, copy),
            entries => entries?,
        };
        create(copy)?;
        for entry in entries {
            let entry = entry?;
            let (path, to, kind) = (entry.path(), copy.join(entry.file_name()), entry.file_type()?);
            self.take(1, entry.metadata().map_or(0, |found| found.len()))?;
            if kind.is_dir() && texts.contains_key(&path) {
                continue;
            }
            unless_gone(if kind.is_dir() {
                self.duplicate(&path, &to, texts)
            } else if kind.is_symlink() {
                fs::read_link(&path).and_then(|leads| link(&leads, &to))
            } else if kind.is_file() {
                match copy_file(&path, &to) {
                    // Not every file can be read. A full disk leaves a part of the copy.
                    Err(why) if why.kind() != io::ErrorKind::NotFound => {
                        let _ = fs::remove_file(&to);
                        link(&path, &to)
                    }
                    done => done.map(drop),
                }
            } else {
                // A pipe has no end to copy to.
                link(&path, &to)
            })?;
        }
        put_open(real, copy, texts)
    }

    /// Refuses a folder that is too far in, before it is entered.
    fn check_depth(&self, copy: &Path) -> io::Result<()> {
        if copy.components().count() > self.deepest {
            return Err(io::Error::other(format!("there are more than {MAX_DEPTH} folders in each other to copy")));
        }
        Ok(())
    }

    /// The text of a manifest, or none if it can't be read: the link to it stays in the
    /// copy, and `cargo rattle` says what is wrong with it. It counts as what is copied.
    fn text_of(&mut self, manifest: &Path) -> io::Result<String> {
        let mut text = Vec::new();
        // One byte more than the most is enough to see that it is too long.
        let _ = fs::File::open(manifest).and_then(|file| file.take(MAX_MANIFEST + 1).read_to_end(&mut text));
        self.take(0, text.len() as u64)?;
        Ok(String::from_utf8(text).unwrap_or_default())
    }

    /// Counts entries and their bytes before they are copied.
    fn take(&mut self, entries: u64, bytes: u64) -> io::Result<()> {
        if self.stop.load(Ordering::Relaxed) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let left = self.entries.checked_sub(entries).zip(self.bytes.checked_sub(bytes));
        let full = || io::Error::other(format!("there are more than {MAX_ENTRIES} files or {} MiB to copy", MAX_BYTES >> 20));
        (self.entries, self.bytes) = left.ok_or_else(full)?;
        Ok(())
    }
}

/// The open files, and those that were opened through a link to a folder also under their real
/// name: that link stays one in the copy of a package's sources, and leads to the real file.
fn with_real_names<'a>(root: &Path, texts: &'a HashMap<PathBuf, String>) -> HashMap<PathBuf, &'a str> {
    let mut all: HashMap<PathBuf, &str> = texts.iter().map(|(path, text)| (path.clone(), text.as_str())).collect();
    let Ok(place) = root.canonicalize() else {
        return all;
    };
    // In one order, so that of two links to a file the same one counts at each check.
    let mut open: Vec<_> = texts.iter().collect();
    open.sort();
    for (path, text) in open {
        // The file itself may not be on the disk yet.
        let (Some(folder), Some(name)) = (path.parent(), path.file_name()) else {
            continue;
        };
        if let Some(inside) = folder.canonicalize().ok().as_deref().and_then(|real| real.strip_prefix(&place).ok()) {
            all.entry(root.join(inside).join(name)).or_insert(text);
        }
    }
    all
}

/// What is removed while the workspace is copied, as a change of branches does, is not in the
/// copy.
fn unless_gone(done: io::Result<()>) -> io::Result<()> {
    done.or_else(|why| if is_gone(&why) { Ok(()) } else { Err(why) })
}

/// A Mac calls a folder that goes while it is read an invalid argument.
fn is_gone(why: &io::Error) -> bool {
    matches!(why.kind(), io::ErrorKind::NotFound | io::ErrorKind::InvalidInput)
}

/// Copies a file. On a Mac `fs::copy` also copies that a file is locked, and a locked
/// copy could not be deleted.
fn copy_file(real: &Path, copy: &Path) -> io::Result<u64> {
    #[cfg(target_os = "macos")]
    if std::os::macos::fs::MetadataExt::st_flags(&fs::metadata(real)?) != 0 {
        return io::copy(&mut fs::File::open(real)?, &mut fs::File::create_new(copy)?);
    }
    fs::copy(real, copy)
}

/// Gives the open files of a folder the editor's text. Those that are not on the
/// disk yet are made too, if their folder is there.
fn put_open(real: &Path, copy: &Path, texts: &HashMap<PathBuf, &str>) -> io::Result<()> {
    for (path, text) in texts.iter().filter(|(path, _)| path.parent() == Some(real)) {
        if let Some(name) = path.file_name() {
            place(&copy.join(name), text)?;
        }
    }
    Ok(())
}

/// The `src` of each crate that the text of a package's Rattle.json names.
fn sources(package: &Path, manifest: &str) -> Vec<PathBuf> {
    let Ok(Value::Object(fields)) = json::decode(manifest) else {
        return Vec::new();
    };
    let Some((_, Value::Object(crates))) = fields.iter().find(|(name, _)| name == "crates") else {
        return Vec::new();
    };
    // A path that leads out of the package is none of a folder that is copied here.
    let path_of = |settings: &Value| settings.get("path").and_then(Value::as_str).unwrap_or(".").to_owned();
    crates.iter().map(|(_, settings)| plain(&package.join(path_of(settings))).join("src")).collect()
}

/// Whether a folder is there, and not a link to one.
fn is_folder(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|found| found.is_dir())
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
