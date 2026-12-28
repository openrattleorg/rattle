// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! `Database`: one file on the disk, read whole when it opens and written
//! whole when a change commits. The only I/O of the crate.
//!
//! A commit writes the new file next to the old one, flushes it to the
//! disk, and renames it over the old one, so after a crash the file is the
//! old one or the new one, never a mix. Outside BEGIN each statement that
//! changes something commits on its own; inside, COMMIT writes them all
//! at once and ROLLBACK (or dropping the `Database`) forgets them.
//!
//! One process at a time: two that open the same file each keep their own
//! copy, and the last commit wins.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) static NEXT_STAGE: AtomicU64 = AtomicU64::new(0);

/// Short stable tag scoping staging files to one database file name so
/// crash-leftover cleanup never touches another database in the same folder.
pub(crate) fn stage_tag(path: &Path) -> u32 {
    let mut hash = 2_166_136_261u32;
    let name = path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
    for b in name.as_bytes() {
        hash ^= *b as u32;
        hash = hash.wrapping_mul(16_777_619);
    }
    hash
}

use crate::engine::{self, Output, Tables};
use crate::file;
use crate::parse::{self, Statement};
use crate::value::Value;

/// A database file, open.
#[derive(Debug)]
pub struct Database {
    path: PathBuf,
    /// The tables as committed.
    tables: Tables,
    /// The tables of the open transaction, after BEGIN.
    working: Option<Tables>,
}

impl Database {
    /// Opens the file at `path`, or a new empty database when there is no
    /// file yet (nothing is written until the first commit). A file that
    /// can't be read whole is refused.
    pub fn open(path: &Path) -> Result<Database, String> {
        let tables = match fs::read(path) {
            Ok(bytes) => file::decode(&bytes).map_err(|e| format!("{}: {e}", path.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Tables::new(),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        Ok(Database { path: path.to_path_buf(), tables, working: None })
    }

    /// Whether a transaction is open.
    pub fn in_transaction(&self) -> bool {
        self.working.is_some()
    }

    /// Runs one statement with `params` for its `?`, in order; there must
    /// be exactly as many as it has.
    pub fn execute(&mut self, sql: &str, params: &[Value]) -> Result<Output, String> {
        let (statement, wanted) = parse::parse(sql)?;
        if params.len() != wanted {
            return Err(format!("the statement has {wanted} parameters, {} were given", params.len()));
        }
        match statement {
            Statement::Begin => {
                if self.working.is_some() {
                    return Err("a transaction is open already".into());
                }
                self.working = Some(self.tables.clone());
                Ok(Output::default())
            }
            Statement::Commit => {
                let working = self.working.take().ok_or("no transaction is open")?;
                if working != self.tables {
                    if let Err(e) = self.save(&working) {
                        self.working = Some(working);
                        return Err(e);
                    }
                    self.tables = working;
                }
                Ok(Output::default())
            }
            Statement::Rollback => {
                self.working.take().ok_or("no transaction is open")?;
                Ok(Output::default())
            }
            statement => {
                if let Some(working) = self.working.as_mut() {
                    return engine::run(working, &statement, params);
                }
                if !engine::writes(&statement) {
                    // A SELECT only borrows the tables, even if a panic were caught.
                    return engine::select(&self.tables, &statement, params);
                }
                let mut next = self.tables.clone();
                let output = engine::run(&mut next, &statement, params)?;
                if next != self.tables {
                    self.save(&next)?;
                    self.tables = next;
                }
                Ok(output)
            }
        }
    }

    fn save(&self, tables: &Tables) -> Result<(), String> {
        let shown = |e: std::io::Error| format!("{}: {e}", self.path.display());
        let mut partial = self.path.clone().into_os_string();
        partial.push(".partial");
        let partial = PathBuf::from(partial);
        // Remove a regular leftover `.partial` from an earlier crash, but refuse links/special files.
        if let Ok(meta) = fs::symlink_metadata(&partial) {
            if !meta.file_type().is_file() {
                return Err(shown(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "partial path is not a regular file")));
            }
            match fs::remove_file(&partial) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(shown(e)),
            }
        }
        // Stage into a short unique sibling file scoped by a tag of this database
        // name so long database basenames stay under NAME_MAX and concurrent handles
        // never unlink or rename each other's write. We intentionally do not sweep
        // other processes' `.rattle.*.partial` files here: a 32-bit filename tag
        // cannot prove ownership against hash collisions or a sibling database
        // literally opened under that name.
        const MAX_TRIES: usize = 64;
        let folder = self.path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        let me = std::process::id();
        let tag = stage_tag(&self.path);
        let prefix = format!(".rattle.{tag:08x}.");
        let (stage, mut out) = {
            let mut last = None;
            let mut opened = None;
            for _ in 0..MAX_TRIES {
                let candidate = folder.join(format!("{prefix}{me}.{}.partial", NEXT_STAGE.fetch_add(1, Ordering::Relaxed)));
                if candidate.file_name() == self.path.file_name() {
                    continue;
                }
                // `create_new` refuses to follow or overwrite a pre-existing symlink or file raced into place.
                match OpenOptions::new().write(true).create_new(true).open(&candidate) {
                    Ok(file) => {
                        opened = Some((candidate, file));
                        break;
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => last = Some(e),
                    Err(e) => return Err(shown(e)),
                }
            }
            match opened {
                Some(pair) => pair,
                None => return Err(shown(last.unwrap_or_else(|| std::io::Error::new(std::io::ErrorKind::AlreadyExists, "could not create staging file")))),
            }
        };
        let encoded = file::encode(tables);
        let result = (|| -> std::io::Result<()> {
            out.write_all(&encoded)?;
            out.sync_all()?;
            drop(out);
            fs::rename(&stage, &self.path)
        })();
        if let Err(e) = result {
            let _ = fs::remove_file(&stage);
            return Err(shown(e));
        }
        // Make the rename itself last; a folder can't be opened to flush on
        // every system, and the data is already on the disk.
        if let Some(folder) = self.path.parent().filter(|p| !p.as_os_str().is_empty()) {
            if let Ok(dir) = fs::File::open(folder) {
                let _ = dir.sync_all();
            }
        }
        Ok(())
    }
}
