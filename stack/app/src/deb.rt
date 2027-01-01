// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! What goes into a `.deb`, the package of Debian, Ubuntu and the systems
//! made from them. Pure: files in, the package's bytes out, the same bytes
//! each time. Issue #355.
//!
//! A package is an `ar` archive of three members: the format's version, a tar
//! archive that says what the package is, and a tar archive of the files as
//! they lie on the disk:
//!
//! - `/usr/lib/PACKAGE/bin/PROGRAM`, and `/usr/bin/PROGRAM` as a link to it;
//! - `/usr/lib/PACKAGE/Resources/`, which the program finds at
//!   `../Resources` from its own folder, as it does in a macOS app;
//! - the entry in the desktop's menu, the icon, and the copyright.
//!
//! No script runs when a package is installed or removed.

use std::collections::BTreeMap;

use crate::package::{Config, png_size};

/// One of the app's own files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// Where it goes under `Resources`, with `/` between folders.
    pub path: String,
    pub bytes: Vec<u8>,
    /// Whether it may be run as a program.
    pub runs: bool,
}

/// A finished package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deb {
    /// `com.example.shop_1.0_amd64.deb`
    pub name: String,
    pub bytes: Vec<u8>,
}

/// The time every file in a package has: 1 January 2000. Not the time of the
/// build, so that the same input gives the same package.
pub(crate) const TIME: u64 = 946_684_800;

/// What a tar header's size field can hold.
const MAX_FILE: usize = 0o77_777_777_777;

/// The package of the program `bytes`, whose file name is `program`.
pub fn build(config: &Config, program: &str, bytes: &[u8], icon: Option<&[u8]>, resources: &[File]) -> Result<Deb, String> {
    let needed = |key: &str, value: &Option<String>| value.clone().ok_or_else(|| format!("{key}: missing, and a .deb needs it"));
    let maintainer = needed("maintainer", &config.maintainer)?;
    let description = needed("description", &config.description)?;
    let architecture = architecture(bytes)?;
    let (package, tree) = layout(config, &description, program, bytes, icon, resources)?;

    let mut control = format!(
        "Package: {package}\nVersion: {}\nArchitecture: {architecture}\nMaintainer: {maintainer}\nInstalled-Size: {}\n",
        config.version,
        tree.kilobytes(),
    );
    if let Some(depends) = &config.depends {
        control.push_str(&format!("Depends: {depends}\n"));
    }
    control.push_str(&format!("Section: misc\nPriority: optional\nDescription: {description}\n"));
    let mut about = Tree::default();
    about.file("control".into(), control.into_bytes(), false)?;

    let mut out = b"!<arch>\n".to_vec();
    member(&mut out, "debian-binary", b"2.0\n");
    member(&mut out, "control.tar.gz", &compress::gzip::gzip(&about.tar()));
    member(&mut out, "data.tar.gz", &compress::gzip::gzip(&tree.tar()));
    Ok(Deb { name: format!("{package}_{}_{architecture}.deb", config.version), bytes: out })
}

/// The name of a Linux package and its files where they lie on the disk, for `build` and for `rpm`.
pub(crate) fn layout(config: &Config, description: &str, program: &str, bytes: &[u8], icon: Option<&[u8]>, resources: &[File]) -> Result<(String, Tree), String> {
    if !valid_command(program) {
        return Err(format!("{program:?} can't be a command: only letters, digits, \"-\", \"_\", \"+\" and \".\", starting with a letter or digit"));
    }
    // The identifier is the package's name, so it can't meet a package of the system's.
    let package = config.id.to_ascii_lowercase();
    if package.starts_with('-') {
        return Err(format!("id: {:?} starts with a hyphen, which a package can't", config.id));
    }

    let mut tree = Tree::default();
    let home = format!("usr/lib/{package}");
    tree.file(format!("{home}/bin/{program}"), bytes.to_vec(), true)?;
    tree.link(format!("usr/bin/{program}"), format!("../lib/{package}/bin/{program}"))?;
    for file in resources {
        tree.file(format!("{home}/Resources/{}", file.path), file.bytes.clone(), file.runs)?;
    }
    if let Some(png) = icon {
        let path = icon_path(&config.id, png).map_err(|e| format!("icon: {e}"))?;
        tree.file(path, png.to_vec(), false)?;
    }
    let entry = desktop_entry(config, description, program);
    tree.file(format!("usr/share/applications/{}.desktop", config.id), entry.into_bytes(), false)?;
    if let Some(copyright) = &config.copyright {
        tree.file(format!("usr/share/doc/{package}/copyright"), format!("{copyright}\n").into_bytes(), false)?;
    }
    Ok((package, tree))
}

/// The system's name for the processor that `program` is for, from its ELF header.
pub fn architecture(program: &[u8]) -> Result<&'static str, String> {
    let header = program.get(..52).filter(|h| h.starts_with(b"\x7fELF")).ok_or("not a program for Linux: build it for Linux first")?;
    let machine = u16::from_le_bytes([header[18], header[19]]);
    // Class (1: 32 bits, 2: 64 bits), byte order (1: little-endian) and machine.
    match (header[4], header[5], machine) {
        (2, 1, 62) => Ok("amd64"),
        (2, 1, 183) => Ok("arm64"),
        (2, 1, 243) => Ok("riscv64"),
        (1, 1, 3) => Ok("i386"),
        // The flag for floating-point arguments in registers.
        (1, 1, 40) if header[37] & 0x04 != 0 => Ok("armhf"),
        _ => Err(format!("a program for a processor this can't package (ELF machine {machine})")),
    }
}

/// A name that is safe in `/usr/bin` and as a word of the menu entry's command.
pub fn valid_command(name: &str) -> bool {
    name.len() <= 100
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_+.".contains(&b))
}

/// Where the desktop looks for an icon of this size. The icon theme that every
/// desktop falls back to has no folder for 1024 pixels.
fn icon_path(id: &str, png: &[u8]) -> Result<String, String> {
    match png_size(png)? {
        (1024, 1024) => Ok(format!("usr/share/pixmaps/{id}.png")),
        (side @ (128 | 256 | 512), height) if side == height => Ok(format!("usr/share/icons/hicolor/{side}x{side}/apps/{id}.png")),
        (width, height) => Err(format!("{width} by {height} pixels; an icon is square, of 128, 256, 512 or 1024")),
    }
}

/// The app in the desktop's menu.
fn desktop_entry(config: &Config, description: &str, program: &str) -> String {
    // A value has no control characters by now, so only the escape character itself is left.
    let text = |value: &str| value.replace('\\', "\\\\");
    let mut out = format!("[Desktop Entry]\nType=Application\nName={}\nComment={}\nExec=/usr/bin/{program}\n", text(&config.name), text(description));
    if config.icon.is_some() {
        out.push_str(&format!("Icon={}\n", config.id));
    }
    out.push_str("Terminal=false\n");
    out
}

/// What is at a path of an archive.
pub(crate) enum Entry {
    Folder,
    File { bytes: Vec<u8>, runs: bool },
    Link(String),
}

/// The files of an archive by path. Sorted, so a folder comes before what is in it.
#[derive(Default)]
pub(crate) struct Tree(pub(crate) BTreeMap<String, Entry>);

impl Tree {
    fn file(&mut self, path: String, bytes: Vec<u8>, runs: bool) -> Result<(), String> {
        if bytes.len() > MAX_FILE {
            return Err(format!("{path}: larger than a package can hold"));
        }
        self.put(path, Entry::File { bytes, runs })
    }

    fn link(&mut self, path: String, to: String) -> Result<(), String> {
        self.put(path, Entry::Link(to))
    }

    fn put(&mut self, path: String, entry: Entry) -> Result<(), String> {
        // dpkg keeps one path a line, and a path must stay inside its folder.
        if path.chars().any(char::is_control) || path.split('/').any(|part| matches!(part, "" | "." | "..")) {
            return Err(format!("{path:?}: not a path a package can hold"));
        }
        for (at, _) in path.match_indices('/') {
            let folder = self.0.entry(path[..at].into()).or_insert(Entry::Folder);
            if !matches!(folder, Entry::Folder) {
                return Err(format!("{}: both a file and a folder", &path[..at]));
            }
        }
        if self.0.contains_key(&path) {
            return Err(format!("{path}: given twice"));
        }
        self.0.insert(path, entry);
        Ok(())
    }

    /// What the files take on a disk, as Debian counts it: a file in whole
    /// kilobytes, and one for each folder and link.
    fn kilobytes(&self) -> usize {
        self.0.values().map(|entry| if let Entry::File { bytes, .. } = entry { bytes.len().div_ceil(1024) } else { 1 }).sum()
    }

    fn tar(&self) -> Vec<u8> {
        let mut out = Vec::new();
        header(&mut out, "./", b'5', 0o755, 0, "");
        for (path, entry) in &self.0 {
            match entry {
                Entry::Folder => header(&mut out, &format!("./{path}/"), b'5', 0o755, 0, ""),
                Entry::Link(to) => header(&mut out, &format!("./{path}"), b'2', 0o777, 0, to),
                Entry::File { bytes, runs } => {
                    header(&mut out, &format!("./{path}"), b'0', if *runs { 0o755 } else { 0o644 }, bytes.len(), "");
                    blocks(&mut out, bytes);
                }
            }
        }
        // Two empty blocks end an archive.
        out.resize(out.len() + 1024, 0);
        out
    }
}

/// One entry's header, in GNU's form, which is the one dpkg asks for. A path
/// or a link's target of more than 100 bytes goes before it as an entry of its own.
fn header(out: &mut Vec<u8>, path: &str, kind: u8, mode: usize, size: usize, link: &str) {
    for (text, long) in [(link, b'K'), (path, b'L')] {
        if text.len() > 100 {
            header(out, "././@LongLink", long, 0o644, text.len() + 1, "");
            blocks(out, &[text.as_bytes(), b"\0"].concat());
        }
    }
    let mut block = [0u8; 512];
    let mut put = |at: usize, bytes: &[u8]| block[at..at + bytes.len()].copy_from_slice(bytes);
    put(0, &path.as_bytes()[..path.len().min(100)]);
    put(100, format!("{mode:07o}").as_bytes());
    put(108, b"0000000");
    put(116, b"0000000");
    put(124, format!("{size:011o}").as_bytes());
    put(136, format!("{TIME:011o}").as_bytes());
    // The checksum counts its own field as spaces.
    put(148, b"        ");
    put(156, &[kind]);
    put(157, &link.as_bytes()[..link.len().min(100)]);
    put(257, b"ustar  \0");
    put(265, b"root");
    put(297, b"root");
    let sum: u32 = block.iter().map(|&b| u32::from(b)).sum();
    block[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    out.extend_from_slice(&block);
}

/// `bytes`, then zeros up to a whole number of 512-byte blocks.
fn blocks(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(bytes);
    out.resize(out.len().next_multiple_of(512), 0);
}

/// One member of an `ar` archive, which starts at an even byte.
fn member(out: &mut Vec<u8>, name: &str, bytes: &[u8]) {
    out.extend_from_slice(format!("{name:<16}{TIME:<12}{:<6}{:<6}{:<8}{:<10}`\n", 0, 0, "100644", bytes.len()).as_bytes());
    out.extend_from_slice(bytes);
    if bytes.len() % 2 == 1 {
        out.push(b'\n');
    }
}
