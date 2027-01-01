// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The per-declaration RECORD STORE: for each module, one PACK file in the cache directory
//! holding a record per declaration group — what elaborating that group produced (its kernel
//! items, its rows in the elaborator's tables, its report), keyed by a hash of the scoped group
//! and the context its elaboration depends on, together with the list of what its elaboration
//! READ — so that a later check of the same file can install a group whose key matches and
//! whose reads still hold instead of elaborating it (docs/parallelism.md "Incrementality";
//! docs/packaging.md §4.3a for the module's checked artifact). This module is the persisted
//! form and its vocabulary; what computes keys and reads, and what installs a record, lives with
//! the elaborator.
//!
//! FORMAT (one file per module, `records/<library>.<module>.decls.oantt`
//! ([`crate::session::Cache::records_path_of`]); a text header, then a binary body; `antt print` lists one):
//!
//! ```text
//! --@ antt-records 10
//! --@ kernel <build id>                   as the artifact's: format, crate version, build stamp
//! --@ module <library>.<module>
//! --@ library <name>
//! --@ generation <g>                      counts the pack's rewrites; a record's MARK is the
//!                                         generation the pack was at when the record was written,
//!                                         or when a reuse of it was last written down
//! --@ records <n>
//! --@ digest xxh64:<hex>                  a checksum of all the file's bytes except this line (XXH64 since
//!                                         format 9: `crate::checksum`)
//! --@ body <n>                            the header's last line: n bytes of body follow
//! "ATR4"; the NAME table — a count, then that many strings (every distinct name a read
//! of this pack mentions); the READ table — a count, then per distinct read its
//! kind (0 scope, 1 interface, 2 body, 5 constructor-name sharing, 6 name taken, 7 module named;
//! 3 and 4 are reserved), its name's index in the name table, and its hash (32 bytes); the
//! record count n
//! again, then n records in the order of their keys, each: key (32 bytes); last hit (uint, the record's mark);
//! reads — a count, then
//! that many indices into the read table; items — one length-prefixed antt_text::binary body
//! holding the group's kernel items; rows — length-prefixed UTF-8 JSON, the group's slice of an
//! artifact's interface object; report — length-prefixed UTF-8 JSON (of a function or a record cut off at an
//! `open` line: the fields that the line opens, each with its name, labels and fixity, or `null`). Integers are unsigned
//! LEB128, a string is its byte length then UTF-8.
//! ```
//!
//! (Format 1 wrote each read inline in its record; a module's groups mostly read the same
//! names, and on the proof-heavy library that prompted the tables they cut the reads' bytes by
//! about four fifths, the packs by about a third. Format 2 had no read
//! kinds 5 and 6. Format 3 had no read kind 7. Until format 8 a term shown in a report carried a fourth part, whether a path's
//! two ends were one term, which only `antt suggest` read. Until format 13 a note in a report was its place and its words, without its kind.
//! Until format 15 a pack held the order in which its module's definitions were admitted.)
//!
//! There is no source hash: records are keyed by content and outlive edits of the file; the
//! kernel build id must match, as for an artifact. A pack that is damaged (digest), of another
//! build or module, or unreadable is treated as EMPTY and said so — a cold cache, never an error
//! that stops a check. A rewrite drops the records whose mark has grown too old
//! ([`KEEP_GENERATIONS`]). A reuse renews the mark only if its own run rewrites the pack; it asks
//! for that itself once the mark is old enough ([`REFRESH_AFTER`]). A run that used some of a
//! pack's records also rewrites it if it holds more than twice as many ([`Pack::overgrown`]).
//!
//! TRUST, as for the artifact (`crate::artifact`, TRUST): a record is a cache entry, and is
//! believed. Its rows and report have the standing
//! the artifact's interface line has, the
//! positions in them held against the file's text before an install uses them
//! (`crate::incr::reuse::decode_reports`, [`Rows::sites_fit`]).
//! Its items are admitted on trust when
//! installed, by the same grant a loaded module's are: the pack is part of what the kernel's
//! admissions rest on, exactly as an artifact is.
//! The digest detects damage, not authorship: signing, which would make a record attributable,
//! is not built for packs any more than for artifacts (what signing would and would not change:
//! docs/parallelism.md, "Signed object files" and the paragraph after it).

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_fields,
    reason = "the cache's own code: the saved form of records, and the entering of a record's rows into the tables"
)]

use crate::hash::{Map, Set, TextMap};
pub(crate) use antt_bytes::bytes::{Reader, put_bytes, put_str, put_uint};
pub use antt_bytes::reads::{NAME_FREE, NAME_NOT_CARRIED, NAME_TAKEN, Read, ReadKind};
pub use antt_formats::head::ReportJson;
use antt_text::hash::Digest;
use std::sync::Arc;

/// The format's version; part of the header's first line and checked on load.
pub const FORMAT: u32 = 28;

/// The body's first four bytes.
pub const MAGIC: &[u8; 4] = b"ATR4";

/// A record whose mark ([`Record::last_hit`]) says generation `h` is kept by every rewrite up to
/// generation `h + KEEP_GENERATIONS` and dropped by the next.
pub const KEEP_GENERATIONS: u32 = 20;

/// A reuse does not by its mark have the pack rewritten while the mark is at most this many
/// generations behind the generation the pack was loaded at ([`Pack::marks_due`]). A generation is
/// a rewrite, so a run that rewrites nothing ages no record. A reuse that is not written down is
/// forgotten; even so, a record reused while its pack was at generation `g` is kept by every
/// rewrite up to `g + KEEP_GENERATIONS - REFRESH_AFTER` at least, if the rewrite that a due mark
/// asks for succeeds.
pub const REFRESH_AFTER: u32 = KEEP_GENERATIONS / 2;

/// A group's key: the SHA-256 the elaborator computes over the scoped group and the context
/// its elaboration depends on.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct RecordKey(pub [u8; 32]);

impl RecordKey {
    pub fn to_hex(&self) -> String {
        Digest(self.0).to_hex()
    }
}

/// A group's kernel items in antt-text's binary form (one body: `antt_text::binary`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ItemBlob(pub Vec<u8>);

/// A group's rows: its slice of a checked artifact's interface object (the JSON the artifact
/// writer produces and its reader enters into the tables).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Rows(pub serde_json::Value);

impl Rows {
    /// The rows a group added: its globals `members` (the elaborator's and the scope checker's
    /// entries — what the group itself entered, in the order given), the derived-definition tables of its data
    /// declarations `datas`, and the `exports` it contributed. Owner
    /// indices are relative to `members`, sites relative to `origin`, where the group begins.
    /// `prefix`: what the module's kernel names begin with. `Err` names a member that was not
    /// admitted (unless the group is a `refused` one that has a record), a site before `origin` (a caller's mistake), or a row
    /// that a reader would refuse.
    pub fn of_group(
        g: &antt_terms::Globals,
        table: &crate::elab::Table,
        scope_globals: &crate::scope::GlobalTable,
        members: &[crate::ast::GlobalId],
        datas: &[antt_terms::syntax::DataId],
        origin: crate::span::Origin,
        prefix: &str,
        refused: bool,
    ) -> Result<Rows, crate::artifact::NotWritten> {
        // (no table: the scope checker works the file's table out again from the names that an install binds, as
        // it does for an elaborated group)
        crate::artifact::interface_of(
            g,
            table,
            scope_globals,
            members,
            datas,
            None,
            origin,
            prefix,
            refused,
        )
        .map(Rows)
    }

    /// Whether every declaration site of the rows, with the group now beginning at `origin`, is
    /// one `holds` accepts: a range of the file's text on character boundaries, or a ticket of its table
    /// ([`crate::artifact::sites_fit`]). An install asks before anything of the record enters the
    /// kernel or a table, so that a record with a misplaced site is declined with nothing half done.
    pub fn sites_fit(
        &self,
        origin: crate::span::Origin,
        holds: &dyn Fn(crate::span::Span) -> bool,
    ) -> Result<(), String> {
        crate::artifact::sites_fit(&self.0, origin, holds)
    }

    /// Whether the first rows are those of the names the group declared ahead, `ahead`, in that order,
    /// each with the name, kind and site of its scope checker's entry
    /// ([`crate::artifact::fits_declared`]; `first`: the tables' length). An install asks before
    /// anything of the record enters the kernel or a table.
    pub fn fit_declared(
        &self,
        scope_globals: &crate::scope::GlobalTable,
        file: crate::scope::FileId,
        origin: crate::span::Origin,
        ahead: &[crate::ast::GlobalId],
        first: usize,
    ) -> Result<(), String> {
        crate::artifact::fits_declared(&self.0, scope_globals, file, origin, ahead, first)
    }

    /// The first kernel item already in `g` that a row, or a table of derived definitions, is for
    /// ([`crate::artifact::stands_for_a_held_item`]). An install asks before anything of the record
    /// enters the kernel or a table.
    pub(crate) fn of_a_held_item(&self, g: &antt_terms::Globals) -> Option<&str> {
        crate::artifact::stands_for_a_held_item(&self.0, g)
    }

    /// The scope checker's name of every global the rows hold, in their order.
    pub fn names(&self) -> Vec<&str> {
        (self.0.get("globals").and_then(serde_json::Value::as_array))
            .map(|globals| {
                // (a record's field is `f` to the scope checker and `R.f` in the elaborator's table)
                (globals.iter())
                    .filter_map(|g| g.get("scope_name").or_else(|| g.get("name"))?.as_str())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Enter the rows into the tables of a session in which the group's kernel items are
    /// already installed under `module`'s prefix, the group now beginning at `origin`: the
    /// elaborator's and scope checker's globals (the first of them fill `declared`, the cells of the
    /// names the group declared ahead, in that order; the rest are appended — `Entered` says which),
    /// `Table::fields`, `Table::derived`, and the group's
    /// export set. On `Err` the tables are as they were before the call, and the cells come back
    /// empty. What it does NOT do, and an install must: bind the entered names in the scoper for
    /// the file's later groups (private ones included), and restore `Table::data_sigs` for the
    /// group's data declarations (antt-text's decoder returns the signatures), so that the
    /// module's own artifact can still be written. The entered SITES are re-based by `origin` and exact as
    /// long as the group's own text is unchanged — which a key that covers that text, as the
    /// reuse rule's does, guarantees.
    pub fn enter(
        &self,
        g: &antt_terms::Globals,
        table: &mut crate::elab::Table,
        scope_globals: &mut crate::scope::GlobalTable,
        file: crate::scope::FileId,
        module: &str,
        origin: crate::span::Origin,
        declared: Vec<crate::elab::Unfilled>,
        index: &mut crate::incr::NameIndex,
        refused: bool,
    ) -> Result<Entered, (String, Vec<crate::elab::Unfilled>)> {
        let (mark, scope_first) = (table.mark(), scope_globals.len());
        let mut declared: std::collections::VecDeque<_> = declared.into();
        // what the reader inserts into the three maps is logged, not copied: a refusal is taken
        // back insert by insert, and a success costs only the log, an entry per map insert
        let mut undo = crate::artifact::Undo::default();
        // (the rows of a `refused` group stand for nothing in the kernel, and no other record has such a row)
        let amiss = |row: &serde_json::Value| crate::artifact::stands_for_nothing(row) != refused;
        if (self.0["globals"].as_array()).is_some_and(|rows| rows.iter().any(amiss)) {
            let why = "a row of the record stands for nothing in the kernel, or one of a refusal's for something";
            return Err((why.to_string(), declared.into()));
        }
        match crate::artifact::enter_tables(
            g,
            &self.0,
            table,
            scope_globals,
            file,
            module,
            origin,
            &mut declared,
            Some(&mut undo),
            index,
            &|_| None,
            (None, None, false, None),
        ) {
            Ok(exports) => Ok(Entered {
                rows: table.entered_since(mark).to_vec(),
                exports,
            }),
            Err(e) => {
                // (those filled, oldest first, then those it had not come to)
                let mut cells = table.roll_back(mark);
                cells.extend(declared);
                scope_globals.cut_back(scope_first);
                undo.rollback(table, scope_globals);
                Err((e, cells))
            }
        }
    }
}

/// What [`Rows::enter`] entered: the rows of both tables, in the order it entered them, and the
/// export set the group declared.
#[derive(Debug)]
pub struct Entered {
    pub rows: Vec<crate::ast::GlobalId>,
    pub exports: crate::scope::ModuleExports,
}

impl Entered {
    /// The ids entered, in the order they were entered.
    pub fn ids(&self) -> impl Iterator<Item = crate::ast::GlobalId> + '_ {
        self.rows.iter().copied()
    }

    /// (scope checker's name, id) for every global entered, in the order they were entered: what an
    /// install matches against the scoped group's declared tokens to bind them in the scoper.
    pub fn names<'t>(
        &self,
        scope_globals: &'t crate::scope::GlobalTable,
    ) -> Vec<(&'t str, crate::ast::GlobalId)> {
        self.ids()
            .map(|g| (scope_globals.get(g).name.as_str(), g))
            .collect()
    }
}

/// One group's record.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Record {
    pub key: RecordKey,
    pub reads: Arc<[Read]>,
    pub items: ItemBlob,
    pub rows: Rows,
    pub report: ReportJson,
    /// The record's MARK: the generation the pack was at (as loaded) when the record was written,
    /// or when a reuse of it was last written down. A reuse moves it in memory ([`Pack::get`]);
    /// that is written down only if the run rewrites the pack ([`REFRESH_AFTER`]).
    pub last_hit: u32,
}

/// One module's records.
#[derive(Debug)]
pub struct Pack {
    module: String,
    library: String,
    /// the generation the pack was loaded at; [`Pack::save`] writes `generation + 1`
    generation: u32,
    records: Vec<Record>,
    index: Map<RecordKey, usize>,
    /// the records this run installed or made ([`Pack::overgrown`])
    used: Set<RecordKey>,
    /// the records this run made
    made: Set<RecordKey>,
    /// a record was taken to be reused this run ([`Pack::get`]) whose mark was more than
    /// [`REFRESH_AFTER`] generations old
    marks_due: bool,
    /// how many records of earlier runs the pack was given: those that it was read with, and those that were lent to it. What the run
    /// makes, replaces or drops does not move it
    given: usize,
    /// the records that a pack in a directory below the cache has lent ([`Pack::borrow_from`]) and that this run has not used: they are never saved
    lent: Set<RecordKey>,
}

impl Pack {
    /// A pack with no records.
    pub fn empty(module: &str, library: &str) -> Pack {
        Pack {
            module: module.to_string(),
            library: library.to_string(),
            generation: 0,
            records: Vec::new(),
            index: Map::new(),
            used: Set::default(),
            made: Set::default(),
            marks_due: false,
            given: 0,
            lent: Set::default(),
        }
    }

    /// A pack of the same module and library with no records.
    pub(crate) fn emptied(&self) -> Pack {
        Pack::empty(&self.module, &self.library)
    }

    /// Whether this run has made the record under `key`.
    pub(crate) fn made_now(&self, key: &RecordKey) -> bool {
        self.made.contains(key)
    }

    /// Its module and library, and the keys of the records that this run has made.
    pub(crate) fn made(&self) -> ([String; 2], Vec<RecordKey>) {
        let of = [self.module.clone(), self.library.clone()];
        (of, self.made.sorted().copied().collect())
    }

    pub fn module(&self) -> &str {
        &self.module
    }
    pub fn generation(&self) -> u32 {
        self.generation
    }
    pub fn len(&self) -> usize {
        self.records.len()
    }
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
    pub fn records(&self) -> &[Record] {
        &self.records
    }
    /// How many records of earlier runs the pack was given.
    pub(crate) fn given(&self) -> usize {
        self.given
    }

    /// The pack at `path` for `module`, or an empty one together with WHY when there is no
    /// usable pack there (no file; damaged; another build's or module's; unreadable).
    pub fn read(path: &std::path::Path, module: &str, library: &str) -> (Pack, Option<String>) {
        Pack::of_a_read(std::fs::read(path), module, library)
    }

    /// [`Pack::read`], of what the read of the file gave.
    pub(crate) fn of_a_read(
        read: std::io::Result<Vec<u8>>,
        module: &str,
        library: &str,
    ) -> (Pack, Option<String>) {
        let bytes = match read {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return (Pack::empty(module, library), Some("no record pack".into()));
            }
            Err(e) => {
                return (
                    Pack::empty(module, library),
                    Some(format!("record pack unreadable: {e}")),
                );
            }
        };
        match Pack::of_bytes(&bytes, module, library) {
            Ok(p) => (p, None),
            Err(why) => (
                Pack::empty(module, library),
                Some(format!("record pack unusable: {why}")),
            ),
        }
    }

    /// The pack `bytes` are, if they are undamaged, this build wrote them, and they are of `module` and `library`; else why not.
    /// (The header first: another build's or module's pack is refused before its body is read.)
    fn of_bytes(bytes: &[u8], module: &str, library: &str) -> Result<Pack, String> {
        let h = PackHeader::parse(bytes)?;
        let build = crate::artifact::kernel_id();
        if h.kernel != build {
            return Err(format!(
                "written by build {}; this build is {build}",
                h.kernel
            ));
        }
        if h.module != module || h.library != library {
            return Err(format!(
                "a pack of module {} (library {}), not {module} (library {library})",
                h.module, h.library
            ));
        }
        Pack::decode_body(bytes, &h)
    }

    /// Take `other`'s records into this pack, for this run alone: `other` is the module's pack in a directory below the cache, which is
    /// read and never written. Where both hold a record under one key, this pack's stands. A record that the run installs becomes this pack's
    /// ([`Pack::keep_as`]); the others are not saved.
    pub(crate) fn borrow_from(&mut self, other: Pack) {
        for mut r in other.records {
            if self.index.contains_key(&r.key) {
                continue;
            }
            r.last_hit = self.generation;
            self.index.insert(r.key, self.records.len());
            self.lent.insert(r.key);
            self.given += 1;
            self.records.push(r);
        }
    }

    /// Whether the record under `key` is one that a pack below has lent, and that the run has not installed yet.
    pub(crate) fn is_lent(&self, key: &RecordKey) -> bool {
        self.lent.contains(key)
    }

    /// The record under `found` has been installed. If a pack below lent it, it is this pack's from now on, under `own`, the key that this run gives its group; and the answer is
    /// `true`: the pack is to be written. (A record of this pack's own stays under its key, whichever kind of run made it.)
    pub(crate) fn keep_as(&mut self, found: &RecordKey, own: RecordKey) -> bool {
        if !self.lent.remove(found) {
            return false;
        }
        if let Some(i) = self.index.remove(found) {
            self.records[i].key = own;
            self.index.insert(own, i);
        }
        if self.used.remove(found) {
            self.used.insert(own);
        }
        true
    }

    /// (tests) The records that this run installed or made, as a pack's bytes, read back before they are returned.
    #[cfg(test)]
    pub(crate) fn of_this_run(&self) -> Result<Vec<u8>, String> {
        let mut left = self.emptied();
        (self.used.sorted()).for_each(|key| left.put(self.records[self.index[key]].clone()));
        let bytes = left.encode();
        let same = Pack::decode(&bytes)?.0.records == left.records;
        same.then_some(bytes).ok_or("other records".to_string())
    }

    /// The record under `key`, if any, to be reused: its mark is moved to this generation, and
    /// [`Pack::marks_due`] remembers if it was old.
    pub fn get(&mut self, key: &RecordKey) -> Option<&Record> {
        let i = *self.index.get(key)?;
        let age = self.generation.saturating_sub(self.records[i].last_hit);
        self.marks_due |= age > REFRESH_AFTER;
        self.records[i].last_hit = self.generation;
        Some(&self.records[i])
    }

    /// [`Pack::get`], with the record moved out, so that the caller can read it while it borrows the
    /// pack's owner mutably. Until [`Pack::take_back`] the pack holds an empty record under the key:
    /// read, encode or save none of the pack's records before then.
    pub(crate) fn lend(&mut self, key: &RecordKey) -> Option<Record> {
        let kept = Record {
            reads: Arc::new([]),
            items: ItemBlob(Vec::new()),
            rows: Rows(serde_json::Value::Null),
            report: ReportJson(serde_json::Value::Null),
            ..*self.get(key)?
        };
        Some(std::mem::replace(&mut self.records[self.index[key]], kept))
    }

    /// Puts a record that [`Pack::lend`] moved out in its place again.
    pub(crate) fn take_back(&mut self, record: Record) {
        let i = self.index[&record.key];
        self.records[i] = record;
    }

    /// Whether the marks that this run moved are worth a rewrite by themselves: one of them was
    /// more than [`REFRESH_AFTER`] generations old.
    pub fn marks_due(&self) -> bool {
        self.marks_due
    }

    /// Whether most of the pack is dead weight to this run: the run installed or made some records,
    /// and the pack holds more than twice as many of its own (what a pack below has lent does not
    /// count). Such a pack is rewritten though nothing else asks for it. The rewrite advances the
    /// generation, so the records that nobody uses grow old
    /// and are dropped; while they are there, every run that opens the pack reads, hashes and
    /// decodes them all. (Under the older rule, by which every run that reused a record rewrote
    /// the pack, they aged of themselves.)
    ///
    /// If the rest is not dead, but belongs to other sets of records that runs use in turn, nothing
    /// is dropped and every run rewrites, as under the older rule: so with three to twenty sets in
    /// all, of one size, that share nothing. (From eleven on a due mark asks for it too.)
    ///
    /// A run for which this holds installed or made a record, so it is one that the older rule had
    /// rewrite the pack, too.
    pub fn overgrown(&self) -> bool {
        !self.used.is_empty() && self.records.len() - self.lent.len() > 2 * self.used.len()
    }

    /// The record under `key` without marking it.
    pub fn peek(&self, key: &RecordKey) -> Option<&Record> {
        self.index.get(key).map(|&i| &self.records[i])
    }

    /// Drop the record under `key`, if any (a record whose install went wrong part-way: a check
    /// that reads what this one saves elaborates the group and records it afresh).
    pub fn remove(&mut self, key: &RecordKey) {
        self.used.remove(key);
        self.made.remove(key);
        self.lent.remove(key);
        if let Some(i) = self.index.remove(key) {
            self.records.swap_remove(i);
            if let Some(moved) = self.records.get(i) {
                self.index.insert(moved.key, i);
            }
        }
    }

    /// Enter `record` (replacing one with the same key), hit in this generation.
    pub fn put(&mut self, mut record: Record) {
        self.lent.remove(&record.key);
        record.last_hit = self.generation;
        self.used.insert(record.key);
        self.made.insert(record.key);
        match self.index.get(&record.key) {
            Some(&i) => self.records[i] = record,
            None => {
                self.index.insert(record.key, self.records.len());
                self.records.push(record);
            }
        }
    }

    /// The record under `key` has been installed in place of elaborating its group.
    pub fn installed(&mut self, key: &RecordKey) {
        self.used.insert(*key);
    }

    /// Write the pack to `path` as generation `generation + 1`, dropping the records whose mark is
    /// too old for it ([`KEEP_GENERATIONS`]), through a temporary file of
    /// this call's own, renamed into place (`crate::atomic_write::write_atomic`; two processes
    /// saving at once: each writes a whole file, the later rename wins). The pack takes the new
    /// generation only if the write succeeded; returns how many bytes it wrote. A write that failed
    /// has still dropped those records from the pack; saved again unchanged, it writes the same
    /// bytes.
    pub fn save(&mut self, path: &std::path::Path) -> std::io::Result<usize> {
        self.save_by(|bytes| {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            crate::atomic_write::write_atomic(path, bytes)
        })
    }

    /// [`Pack::save`] with the file's bytes given to `put`, whose success is the write's.
    pub fn save_by(
        &mut self,
        put: impl FnOnce(&[u8]) -> std::io::Result<()>,
    ) -> std::io::Result<usize> {
        if self.module.contains('\n') || self.library.contains('\n') {
            return Err(std::io::Error::other(
                "a module or library name with a line break",
            ));
        }
        let generation = self
            .generation
            .checked_add(1)
            .ok_or_else(|| std::io::Error::other("generation counter exhausted"))?;
        let oldest = generation.saturating_sub(KEEP_GENERATIONS);
        let lent = std::mem::take(&mut self.lent);
        (self.records).retain(|r| r.last_hit >= oldest && !lent.contains(&r.key));
        self.records.sort_by_key(|r| r.key);
        self.index = (self.records.iter().enumerate())
            .map(|(i, r)| (r.key, i))
            .collect();
        let loaded_at = std::mem::replace(&mut self.generation, generation);
        let bytes = self.encode();
        // An install admits a record's items as the pack hands them
        // back under its key, so no file is written that does not parse back to these records.
        let read_back = Pack::decode(&bytes).and_then(|(back, _)| {
            let same = back.generation == self.generation && back.records == self.records;
            same.then_some(())
                .ok_or_else(|| "other records".to_string())
        });
        let written = match read_back {
            Ok(()) => put(&bytes),
            Err(what) => Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("the pack does not read back as the records it was made from ({what})"),
            )),
        };
        if let Err(why) = written {
            self.generation = loaded_at;
            return Err(why);
        }
        self.marks_due = false;
        Ok(bytes.len())
    }

    // ------------------------------------------------------------------------ encoding

    /// The whole file's bytes at the current generation, under this build's id.
    pub fn encode(&self) -> Vec<u8> {
        let records = &self.records;
        // the tables first: every distinct NAME once, then every distinct READ once as (tag, name
        // index, hash) — most reads of a module recur in most of its groups —, then the records,
        // each listing its reads as indices into the read table
        fn intern<'a>(
            names: &mut Vec<&'a str>,
            ix: &mut TextMap<&'a str, usize>,
            n: &'a str,
        ) -> usize {
            *ix.entry(n).or_insert_with(|| {
                names.push(n);
                names.len() - 1
            })
        }
        let mut names: Vec<&str> = Vec::new();
        let mut name_ix: TextMap<&str, usize> = TextMap::default();
        let mut reads: Vec<(u8, usize, &Digest)> = Vec::new();
        let mut read_ix: TextMap<&Read, usize> = TextMap::default();
        // (nearly always a name recurs behind the same `Arc`, and then its text is not hashed)
        let mut by_address: Map<(usize, ReadKind), usize> = Map::default();
        let mut per_record: Vec<Vec<usize>> = Vec::with_capacity(records.len());
        for r in records {
            let mut ixs = Vec::with_capacity(r.reads.len());
            for rd in &*r.reads {
                let address = (rd.name.as_ptr().addr(), rd.kind);
                let known = by_address.get(&address).copied();
                let ix = known
                    .filter(|&ix| *reads[ix].2 == rd.hash)
                    .unwrap_or_else(|| {
                        let ix = *read_ix.entry(rd).or_insert_with(|| {
                            let n = intern(&mut names, &mut name_ix, &rd.name);
                            reads.push((rd.kind.tag(), n, &rd.hash));
                            reads.len() - 1
                        });
                        by_address.insert(address, ix);
                        ix
                    });
                ixs.push(ix);
            }
            per_record.push(ixs);
        }
        let mut body: Vec<u8> = Vec::new();
        body.extend_from_slice(MAGIC);
        put_uint(&mut body, names.len() as u64);
        for n in &names {
            put_str(&mut body, n);
        }
        put_uint(&mut body, reads.len() as u64);
        for (tag, n, hash) in &reads {
            body.push(*tag);
            put_uint(&mut body, *n as u64);
            body.extend_from_slice(&hash.0);
        }
        put_uint(&mut body, records.len() as u64);
        for (r, ixs) in records.iter().zip(&per_record) {
            body.extend_from_slice(&r.key.0);
            put_uint(&mut body, u64::from(r.last_hit));
            put_uint(&mut body, ixs.len() as u64);
            for ix in ixs {
                put_uint(&mut body, *ix as u64);
            }
            put_bytes(&mut body, &r.items.0);
            put_str(&mut body, &r.rows.0.to_string());
            put_str(&mut body, &r.report.0.to_string());
        }
        let mut head = format!(
            "--@ antt-records {FORMAT}\n--@ kernel {}\n--@ module {}\n--@ library {}\n--@ generation {}\n--@ records {}\n",
            crate::artifact::kernel_id(),
            self.module,
            self.library,
            self.generation,
            records.len()
        );
        // the digest is the checksum streamed over the header so far, the body-length line and the
        // body, and is written as the last header line before the `--@ body` line; artifact.rs's
        // `digest_of` skips that one line when checking
        let tail = format!("--@ body {}\n", body.len());
        let mut h = crate::checksum::Xxh64::new();
        h.update(head.as_bytes());
        h.update(tail.as_bytes());
        h.update(&body);
        let digest = crate::artifact::written(h);
        head.push_str(&format!("--@ digest {digest}\n"));
        let mut out = Vec::with_capacity(head.len() + tail.len() + body.len());
        out.extend_from_slice(head.as_bytes());
        out.extend_from_slice(tail.as_bytes());
        out.extend_from_slice(&body);
        out
    }

    /// Parse a whole file of this FORMAT, whichever build wrote it: the pack and the build id its
    /// header names ([`Pack::read`] is what also requires this build and a given module, and
    /// refuses another build's pack before reading its body).
    pub(crate) fn decode(bytes: &[u8]) -> Result<(Pack, String), String> {
        let h = PackHeader::parse(bytes)?;
        let pack = Pack::decode_body(bytes, &h)?;
        Ok((pack, h.kernel))
    }

    /// The records after a parsed header.
    fn decode_body(bytes: &[u8], h: &PackHeader) -> Result<Pack, String> {
        let damaged = |e: String| format!("damaged: {e}");
        let mut r = Reader {
            bytes,
            pos: h.body_start,
        };
        if r.take(4).map_err(damaged)? != MAGIC {
            return Err(damaged(
                "the body does not start with the record magic".into(),
            ));
        }
        // the name table, then the read table (preallocation capped, as for the records below: a
        // count is only a claim until the bytes bear it out)
        let tables = (|| -> Result<Vec<Read>, String> {
            let nnames = r.uint()? as usize;
            let mut names: Vec<Arc<str>> =
                Vec::with_capacity(nnames.min(bytes.len() - r.pos).min(1 << 16));
            for _ in 0..nnames {
                names.push(r.str()?.into());
            }
            let nreads = r.uint()? as usize;
            let mut reads: Vec<Read> =
                Vec::with_capacity(nreads.min((bytes.len() - r.pos) / 34).min(1 << 16));
            for _ in 0..nreads {
                let tag = r.take(1)?[0];
                let kind =
                    ReadKind::of_tag(tag).ok_or_else(|| format!("an unknown read kind {tag}"))?;
                let n = r.uint()? as usize;
                let name = names
                    .get(n)
                    .ok_or_else(|| {
                        format!("a read refers to name {n} but the name table has {nnames} entries")
                    })?
                    .clone();
                let hash = Digest(r.hash()?);
                reads.push(Read { kind, name, hash });
            }
            Ok(reads)
        })()
        .map_err(damaged)?;
        let n = r.uint().map_err(damaged)? as usize;
        if n != h.count {
            return Err(damaged(format!(
                "the header says {} records, the body's count says {n}",
                h.count
            )));
        }
        // (capacities are bounded by what the bytes can actually hold, not by the counts they claim)
        let mut records = Vec::with_capacity(n.min(bytes.len() / 40));
        for _ in 0..n {
            let rec = (|| -> Result<Record, String> {
                let key = RecordKey(r.hash()?);
                let last_hit = u32::try_from(r.uint()?)
                    .ok()
                    .filter(|hit| *hit <= h.generation)
                    .ok_or("a record last used after the pack's own generation")?;
                let nreads = r.uint()? as usize;
                let mut reads = Vec::with_capacity(nreads.min(bytes.len() - r.pos).min(1 << 16));
                for _ in 0..nreads {
                    let ix = r.uint()? as usize;
                    reads.push(
                        tables
                            .get(ix)
                            .ok_or_else(|| {
                                format!(
                                    "a record refers to read {ix} but the read table has {} entries",
                                    tables.len()
                                )
                            })?
                            .clone(),
                    );
                }
                let items = ItemBlob(r.bytes()?.to_vec());
                let rows = Rows(
                    serde_json::from_str(r.str()?)
                        .map_err(|e| format!("a record's rows are not JSON: {e}"))?,
                );
                let report = ReportJson(
                    serde_json::from_str(r.str()?)
                        .map_err(|e| format!("a record's report is not JSON: {e}"))?,
                );
                Ok(Record {
                    key,
                    reads: reads.into(),
                    items,
                    rows,
                    report,
                    last_hit,
                })
            })()
            .map_err(damaged)?;
            records.push(rec);
        }
        if r.pos != bytes.len() {
            return Err(damaged(format!(
                "{} stray byte(s) after the last record",
                bytes.len() - r.pos
            )));
        }
        let mut index = Map::with_capacity(records.len());
        for (i, rec) in records.iter().enumerate() {
            if index.insert(rec.key, i).is_some() {
                return Err(damaged(format!(
                    "two records under key {}",
                    rec.key.to_hex()
                )));
            }
        }
        Ok(Pack {
            module: h.module.clone(),
            library: h.library.clone(),
            generation: h.generation,
            given: records.len(),
            records,
            index,
            used: Set::default(),
            made: Set::default(),
            marks_due: false,
            lent: Set::default(),
        })
    }
}

/// (tests) The packs that an entry is handed as bytes (`Entry::open_recording`): what earlier runs' [`Pack::of_this_run`] gave.
#[cfg(test)]
pub(crate) struct Pool(Vec<Pack>);

#[cfg(test)]
impl Pool {
    /// Panics at bytes that are no pack.
    pub(crate) fn of(earlier: &[&[u8]]) -> Pool {
        let read = |bytes: &&[u8]| Pack::decode(bytes).expect("a pack").0;
        Pool(earlier.iter().map(read).collect())
    }

    /// The records of `module`, taken out of the pool. Of two under one key, the earlier in the list stands.
    pub(crate) fn take(&mut self, module: &str) -> Pack {
        let mut joined = Pack::empty(module, "");
        (self.0.extract_if(.., |p| p.module == module)).for_each(|p| joined.borrow_from(p));
        joined
    }
}

/// A pack's header.
struct PackHeader {
    kernel: String,
    module: String,
    library: String,
    generation: u32,
    count: usize,
    body_start: usize,
}

impl PackHeader {
    /// The header of `bytes`, checked against the body's length and the digest.
    fn parse(bytes: &[u8]) -> Result<PackHeader, String> {
        // the first line names the format, so that a pack of another format (or an artifact) is
        // reported as that, whatever else its header holds
        let first_line = format!("--@ antt-records {FORMAT}\n");
        if !bytes.starts_with(first_line.as_bytes()) {
            let got = String::from_utf8_lossy(&bytes[..bytes.len().min(40)]);
            return Err(match got.strip_prefix("--@ antt-records ") {
                Some(v) => format!(
                    "record format {}, this build reads {FORMAT}",
                    antt_formats::head::plain(v.lines().next().unwrap_or("").trim())
                ),
                None => "not an antt record pack".into(),
            });
        }
        let (
            mut kernel,
            mut module,
            mut library,
            mut generation,
            mut count,
            mut digest,
            mut body_len,
        ) = (None, None, None, None, None, None, None);
        let mut pos = 0;
        while bytes[pos..].starts_with(b"--@ ") {
            let end = bytes[pos..]
                .iter()
                .position(|&b| b == b'\n')
                .map_or(bytes.len(), |i| pos + i + 1);
            let line = std::str::from_utf8(&bytes[pos..end])
                .map_err(|_| "damaged: a header line that is not UTF-8".to_string())?
                .trim_end_matches('\n');
            pos = end;
            let (key, val) = line["--@ ".len()..]
                .split_once(' ')
                .unwrap_or((&line[4..], ""));
            match key {
                "antt-records" => {}
                "kernel" => kernel = Some(val.to_string()),
                "module" => module = Some(val.to_string()),
                "library" => library = Some(val.to_string()),
                "generation" => {
                    generation = Some(
                        val.trim()
                            .parse::<u32>()
                            .map_err(|e| format!("bad generation line: {e}"))?,
                    )
                }
                "records" => {
                    count = Some(
                        val.trim()
                            .parse::<usize>()
                            .map_err(|e| format!("bad records line: {e}"))?,
                    )
                }
                "digest" if digest.is_some() => return Err("two digest lines".into()),
                "digest" => digest = Some(val.to_string()),
                "body" => {
                    body_len = Some(
                        val.trim()
                            .parse::<usize>()
                            .map_err(|e| format!("bad body line: {e}"))?,
                    );
                    break;
                }
                other => {
                    return Err(format!(
                        "unknown header key {}",
                        antt_formats::head::plain(other)
                    ));
                }
            }
        }
        let body_len = body_len.ok_or("damaged: the header ends before its body line")?;
        if bytes.len() - pos != body_len {
            return Err(format!(
                "damaged: the header announces a body of {body_len} bytes, {} follow",
                bytes.len() - pos
            ));
        }
        let header = PackHeader {
            kernel: kernel.ok_or("no kernel line")?,
            module: module.ok_or("no module line")?,
            library: library.ok_or("no library line")?,
            generation: generation.ok_or("no generation line")?,
            count: count.ok_or("no records line")?,
            body_start: pos,
        };
        match digest {
            Some(d) if d == crate::artifact::digest_of(bytes) => Ok(header),
            Some(_) => Err("damaged: the file no longer matches its digest line".into()),
            None => Err("no digest line".into()),
        }
    }
}

/// The most that the names of a listing of a cached file may take, when the file has `file` bytes. A file states a name once and
/// refers to it by number, so what is written out can be the square of the file's size. A file that antt wrote stays far below this.
pub(crate) fn most_written_out(file: usize) -> usize {
    file.saturating_mul(64).saturating_add(1 << 26)
}

/// `antt print X.decls.oantt`: the header as written, then a line per record and per read — for
/// a pack of this format from any build.
pub fn print(bytes: &[u8]) -> Result<String, String> {
    let h = PackHeader::parse(bytes)?;
    let pack = Pack::decode_body(bytes, &h)?;
    // (a name in a line of a report cannot end the line: antt_text::names)
    fn stated<S: AsRef<str>>(names: &[S]) -> Vec<std::borrow::Cow<'_, str>> {
        (names.iter().map(|n| antt_text::names::stated(n.as_ref()))).collect()
    }
    let mut out = String::from_utf8_lossy(&bytes[..h.body_start]).into_owned();
    for r in pack.records() {
        // the declarations the record holds, by the names its rows enter
        let names: Vec<&str> = r.rows.0["globals"]
            .as_array()
            .map(|gs| {
                gs.iter()
                    .filter_map(|g| g["scope_name"].as_str().or(g["name"].as_str()))
                    .collect()
            })
            .unwrap_or_default();
        out.push_str(&format!(
            "record {}… — {} — mark: generation {} (what the pack was loaded at by the run that wrote this record, or by the last run that reused it and rewrote the pack); items {} bytes, rows {} bytes, report {} bytes; reads: {}\n",
            &r.key.to_hex()[..16],
            if names.is_empty() { "(no names)".to_string() } else { stated(&names).join(", ") },
            r.last_hit,
            r.items.0.len(),
            r.rows.0.to_string().len(),
            r.report.0.to_string().len(),
            r.reads.len(),
        ));
        for rd in &*r.reads {
            let kind = rd.kind.word();
            out.push_str(&format!(
                "  {kind:<12} {} {}…\n",
                antt_text::names::stated(&rd.name),
                &rd.hash.to_hex()[..12]
            ));
            if out.len() > most_written_out(bytes.len()) {
                return Err(format!(
                    "its listing has more than {} bytes, the most for a file of this size",
                    most_written_out(bytes.len())
                ));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(k: u8, reads: usize) -> Record {
        Record {
            key: RecordKey([k; 32]),
            reads: (0..reads)
                .map(|i| Read {
                    kind: [ReadKind::Scope, ReadKind::Iface, ReadKind::Body][i % 3],
                    name: format!("M.x{i}").into(),
                    hash: Digest([i as u8; 32]),
                })
                .collect(),
            items: ItemBlob(vec![b'A', b'T', b'B', b'1', k]),
            rows: Rows(
                serde_json::json!({"globals": [{"name": format!("g{k}")}], "exports": [], "derived": []}),
            ),
            report: ReportJson(serde_json::json!({"name": format!("g{k}"), "status": "admitted"})),
            last_hit: 0,
        }
    }

    fn tmp(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "antt-records-{}-{name}.decls.oantt",
            std::process::id()
        ))
    }

    /// A record refers to a read by number, so the listing of a small pack can be far longer than the pack.
    #[test]
    fn a_listing_far_longer_than_its_pack_is_refused() {
        let listed = |times: usize| {
            let path = tmp(&format!("long-{times}"));
            let one = record(1, 1).reads[0].clone();
            let one = Read {
                name: "n".repeat(100_000).into(),
                ..one
            };
            let mut p = Pack::empty("M", "lib");
            p.put(Record {
                reads: vec![one; times].into(),
                ..record(1, 0)
            });
            p.save(&path).unwrap();
            let bytes = std::fs::read(&path).unwrap();
            std::fs::remove_file(&path).unwrap();
            print(&bytes)
        };
        listed(2).expect("a pack that states a name twice");
        let refused = listed(1000).expect_err("far longer than the pack");
        assert!(
            refused.starts_with("its listing has more than"),
            "{refused}"
        );
    }

    #[test]
    fn a_pack_round_trips_and_replaces_by_key() {
        let path = tmp("roundtrip");
        let mut p = Pack::empty("Core.Path", "std");
        p.put(record(1, 3));
        p.put(record(2, 0));
        p.put(Record {
            items: ItemBlob(b"second".to_vec()),
            ..record(1, 1)
        });
        assert_eq!(p.len(), 2, "a second put under one key replaces");
        p.save(&path).unwrap();
        let (q, note) = Pack::read(&path, "Core.Path", "std");
        assert_eq!(note, None);
        assert_eq!(q.generation(), 1);
        assert_eq!(q.records(), p.records());
        assert_eq!(q.peek(&RecordKey([1; 32])).unwrap().items.0, b"second");
        let listing = print(&std::fs::read(&path).unwrap()).unwrap();
        assert!(
            listing.contains(
                "— g1 — mark: generation 0 (what the pack was loaded at by the run that wrote this record, or by the last run that reused it and rewrote the pack); items 6 bytes"
            ) && listing.contains("reads: 1\n"),
            "{listing}"
        );
        assert!(
            listing.contains("— g2 —") && listing.contains("reads: 0\n"),
            "{listing}"
        );
        let _ = std::fs::remove_file(&path);
    }

    /// Loaded at a late generation: record 3's mark is too old for the next. This run has made records 1 and 2.
    fn aged() -> Pack {
        let mut p = Pack::empty("M", "std");
        p.generation = KEEP_GENERATIONS + 3;
        for (k, last_hit) in [(3, 0), (4, p.generation)] {
            p.index.insert(RecordKey([k; 32]), p.records.len());
            p.records.push(Record {
                last_hit,
                ..record(k, 1)
            });
        }
        p.put(record(1, 2));
        p.put(record(2, 0));
        p
    }

    fn bytes_of(p: &mut Pack) -> Vec<u8> {
        let mut bytes = Vec::new();
        p.save_by(|b| {
            bytes = b.to_vec();
            Ok(())
        })
        .unwrap();
        bytes
    }

    #[test]
    fn after_a_write_that_failed_the_pack_saved_again_writes_the_same_bytes() {
        let (mut straight, mut after_a_failure) = (aged(), aged());
        let late = straight.generation();
        let failed = after_a_failure.save_by(|_| Err(std::io::Error::other("the disk is full")));
        assert_eq!(failed.unwrap_err().to_string(), "the disk is full");
        assert_eq!(after_a_failure.generation(), late);
        assert_eq!(after_a_failure.len(), 3, "record 3 was too old");
        assert!(after_a_failure.peek(&RecordKey([2; 32])).is_some());
        assert!(after_a_failure.peek(&RecordKey([3; 32])).is_none());
        assert_eq!(bytes_of(&mut after_a_failure), bytes_of(&mut straight));
        assert_eq!(after_a_failure.generation(), late + 1);
        assert_eq!(after_a_failure.records(), straight.records());
        assert_eq!(keys_in(&straight.encode()), [1, 2, 4]);
    }

    #[test]
    fn a_pack_that_does_not_read_back_is_not_written_and_keeps_its_generation() {
        let mut p = aged();
        let late = p.generation();
        // (a mark past the next generation, which the reader refuses)
        p.records[1].last_hit = late + 2;
        let refused = p.save_by(|_| panic!("nothing is to be written"));
        assert_eq!(refused.unwrap_err().kind(), std::io::ErrorKind::InvalidData);
        assert_eq!(p.generation(), late);
    }

    #[test]
    fn a_damaged_foreign_or_misnamed_pack_is_empty_with_a_reason() {
        let path = tmp("damaged");
        let mut p = Pack::empty("Core.Path", "std");
        p.put(record(7, 2));
        p.save(&path).unwrap();
        let mut bytes = std::fs::read(&path).unwrap();
        // another module's
        let (q, note) = Pack::read(&path, "Core.Other", "std");
        assert!(q.is_empty() && note.unwrap().contains("not Core.Other"));
        // one flipped body byte
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        std::fs::write(&path, &bytes).unwrap();
        let (q, note) = Pack::read(&path, "Core.Path", "std");
        assert!(q.is_empty(), "{note:?}");
        assert!(note.unwrap().contains("digest"));
        // cut short
        std::fs::write(&path, &bytes[..bytes.len() - 3]).unwrap();
        let (_, note) = Pack::read(&path, "Core.Path", "std");
        assert!(note.unwrap().contains("damaged"));
        // absent
        let _ = std::fs::remove_file(&path);
        let (q, note) = Pack::read(&path, "Core.Path", "std");
        assert!(q.is_empty() && note.as_deref() == Some("no record pack"));
    }

    #[test]
    fn only_an_old_mark_makes_a_reuse_ask_for_a_rewrite() {
        let path = tmp("marks");
        let mut p = Pack::empty("M", "std");
        p.put(record(1, 0));
        p.put(record(2, 0));
        p.save(&path).unwrap();
        // both marks say generation 0. Record 2 is reused before every rewrite, so that the pack
        // ages; record 1 is only looked at
        for g in 1..=REFRESH_AFTER + 1 {
            let (mut q, _) = Pack::read(&path, "M", "std");
            assert_eq!(q.generation(), g);
            assert!(!q.marks_due(), "nothing reused yet");
            // (a copy, so that the reuse is not written down)
            let (mut look, _) = Pack::read(&path, "M", "std");
            assert!(look.get(&RecordKey([1; 32])).is_some());
            assert_eq!(
                look.marks_due(),
                g > REFRESH_AFTER,
                "the mark is {g} generation(s) old"
            );
            assert!(q.get(&RecordKey([2; 32])).is_some());
            assert!(!q.marks_due(), "its mark is one generation old at most");
            q.save(&path).unwrap();
        }
        // a rewrite writes down every mark the run moved, and the pack asks for nothing more
        let (mut q, _) = Pack::read(&path, "M", "std");
        assert!(q.get(&RecordKey([1; 32])).is_some());
        assert!(q.marks_due());
        q.save(&path).unwrap();
        assert!(!q.marks_due());
        let (mut q, _) = Pack::read(&path, "M", "std");
        assert!(q.get(&RecordKey([1; 32])).is_some());
        assert!(!q.marks_due(), "renewed");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_pack_is_overgrown_when_it_holds_more_than_twice_what_the_run_used() {
        let path = tmp("overgrown");
        let mut p = Pack::empty("M", "std");
        (1..=6).for_each(|k| p.put(record(k, 0)));
        assert!(!p.overgrown(), "the run made all six");
        p.save(&path).unwrap();
        let (mut q, _) = Pack::read(&path, "M", "std");
        assert!(!q.overgrown(), "a run that uses nothing is no judge");
        let use_one = |q: &mut Pack, k: u8| {
            assert!(q.get(&RecordKey([k; 32])).is_some());
            q.installed(&RecordKey([k; 32]));
        };
        use_one(&mut q, 1);
        assert!(q.overgrown(), "one of six");
        use_one(&mut q, 2);
        assert!(q.overgrown(), "two of six");
        use_one(&mut q, 3);
        assert!(!q.overgrown(), "three of six: twice, not more than twice");
        // the other edge: one more than twice
        let mut p = Pack::empty("M", "std");
        (1..=5).for_each(|k| p.put(record(k, 0)));
        p.save(&path).unwrap();
        let (mut q, _) = Pack::read(&path, "M", "std");
        use_one(&mut q, 1);
        use_one(&mut q, 2);
        assert!(q.overgrown(), "two of five");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn records_not_hit_for_keep_generations_are_dropped_at_save() {
        let path = tmp("evict");
        let mut p = Pack::empty("M", "std");
        p.put(record(1, 0));
        p.put(record(2, 0));
        p.save(&path).unwrap();
        // both written at generation 0 (the first save makes the pack generation 1); record 1
        // is reused before every rewrite, record 2 never: it is kept through generation 20
        // (0 + KEEP_GENERATIONS) and dropped by the rewrite to 21
        for g in 2..=KEEP_GENERATIONS + 1 {
            let (mut q, _) = Pack::read(&path, "M", "std");
            assert!(
                q.get(&RecordKey([1; 32])).is_some(),
                "hit before every rewrite: kept"
            );
            assert!(
                q.peek(&RecordKey([2; 32])).is_some(),
                "at generation {} it is still kept",
                g - 1
            );
            q.save(&path).unwrap();
            assert_eq!(q.generation(), g);
        }
        let (q, _) = Pack::read(&path, "M", "std");
        assert!(q.peek(&RecordKey([1; 32])).is_some());
        assert!(
            q.peek(&RecordKey([2; 32])).is_none(),
            "dropped by the rewrite to generation {}",
            KEEP_GENERATIONS + 1
        );
        let _ = std::fs::remove_file(&path);
    }

    fn key(k: u8) -> RecordKey {
        RecordKey([k; 32])
    }

    /// The keys of the records in `bytes`, in their order.
    fn keys_in(bytes: &[u8]) -> Vec<u8> {
        let (pack, _) = Pack::decode(bytes).unwrap();
        pack.records().iter().map(|r| r.key.0[0]).collect()
    }

    #[test]
    fn lend_then_take_back_leaves_the_pack_as_get_does() {
        // (generation 3, so that `get` moves the mark from 0 to 3)
        let mut p = Pack::empty("M", "");
        (1..=3).for_each(|k| p.put(record(k, 2)));
        let bytes = rewritten(&p.encode(), "generation", "3");
        let (mut looked_at, _) = Pack::decode(&bytes).unwrap();
        let (mut lent, _) = Pack::decode(&bytes).unwrap();
        let seen = looked_at.get(&key(2)).cloned().unwrap();
        let out = lent.lend(&key(2)).unwrap();
        assert_eq!((out.last_hit, &out), (3, &seen));
        lent.take_back(out);
        assert_eq!(lent.records(), looked_at.records());
        assert!(lent.lend(&key(9)).is_none());
    }

    /// A pack's bytes with one header line replaced and the digest recomputed, as another
    /// writer of this format would have produced them.
    fn rewritten(bytes: &[u8], key: &str, line: &str) -> Vec<u8> {
        let header_end = bytes
            .windows(9)
            .position(|w| w == b"--@ body ")
            .expect("body line");
        let text = String::from_utf8_lossy(&bytes[..header_end]).into_owned();
        let mut head: Vec<String> = text.lines().map(str::to_string).collect();
        for l in &mut head {
            if l.starts_with(&format!("--@ {key} ")) {
                *l = format!("--@ {key} {line}");
            }
        }
        head.retain(|l| !l.starts_with("--@ digest "));
        let rest = &bytes[header_end..];
        let mut without: Vec<u8> = (head.join("\n") + "\n").into_bytes();
        without.extend_from_slice(rest);
        let digest = crate::artifact::digest_of(&without);
        head.push(format!("--@ digest {digest}"));
        let mut out: Vec<u8> = (head.join("\n") + "\n").into_bytes();
        out.extend_from_slice(rest);
        out
    }

    #[test]
    fn an_empty_pack_and_one_of_another_build_or_library() {
        let path = tmp("empty");
        let mut p = Pack::empty("M", "std");
        p.save(&path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let (q, note) = Pack::read(&path, "M", "std");
        assert!(note.is_none() && q.is_empty() && q.generation() == 1);
        assert!(
            print(&bytes).unwrap().ends_with("--@ body 7\n"),
            "an empty pack lists its header only"
        );
        // the same pack as another build wrote it: intact, decodable, not usable here
        let foreign = rewritten(&bytes, "kernel", "antt-checked-0/0.0.0/some-other-build");
        assert!(
            Pack::decode(&foreign).is_ok(),
            "{:?}",
            Pack::decode(&foreign).err()
        );
        std::fs::write(&path, &foreign).unwrap();
        let (q, note) = Pack::read(&path, "M", "std");
        assert!(q.is_empty());
        let note = note.unwrap();
        assert!(note.contains("written by build antt-checked-0/0.0.0/some-other-build"));
        assert!(note.ends_with(&crate::artifact::kernel_id()), "{note}");
        // another library's
        std::fs::write(&path, rewritten(&bytes, "library", "other")).unwrap();
        assert!(Pack::read(&path, "M", "std").1.unwrap().contains("library"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn what_decode_refuses_and_how_it_says_so() {
        let mut p = Pack::empty("M", "std");
        p.generation = 3;
        p.put(record(1, 1));
        let good = p.encode();
        assert!(Pack::decode(&good).is_ok());
        let err = |b: &[u8]| Pack::decode(b).err().unwrap_or_default();
        // not a pack at all; a newer format
        assert_eq!(err(b"--@ antt-checked 9\n"), "not an antt record pack");
        let newer = format!("--@ antt-records {}\n--@ shiny new\n", FORMAT + 1);
        assert_eq!(
            err(newer.as_bytes()),
            format!("record format {}, this build reads {FORMAT}", FORMAT + 1)
        );
        // an unknown read kind (tag 4 is reserved): flip the one read-table entry's tag, re-digest
        // (the body: magic, a one-name table — count, then "M.x0" as length + bytes —, then the
        // read table's count and its first entry's tag)
        let body_start = good
            .windows(9)
            .position(|w| w == b"--@ body ")
            .expect("body line");
        let body_start =
            body_start + good[body_start..].iter().position(|&c| c == b'\n').unwrap() + 1;
        let tag_at = body_start + 4 + 1 + (1 + 4) + 1;
        assert_eq!(good[tag_at], ReadKind::Scope.tag());
        let mut b = good.clone();
        b[tag_at] = 4;
        let b = rewritten(&b, "generation", "3");
        assert!(err(&b).contains("unknown read kind 4"), "{}", err(&b));
        // the read's NAME index past the name table (the byte after its tag), and the record's
        // READ index past the read table (record 1: key, last hit, count 1, then the index — the
        // read table entry is tag + index + 32-byte hash, the record count one byte)
        let mut b = good.clone();
        b[tag_at + 1] = 5;
        let b = rewritten(&b, "generation", "3");
        assert!(
            err(&b).contains("refers to name 5 but the name table has 1"),
            "{}",
            err(&b)
        );
        let first_index_at = tag_at + 1 + 1 + 32 + 1 + 32 + 1 + 1;
        assert_eq!(
            good[first_index_at], 0,
            "the one record's one read is read 0"
        );
        let mut b = good.clone();
        b[first_index_at] = 9;
        let b = rewritten(&b, "generation", "3");
        assert!(
            err(&b).contains("refers to read 9 but the read table has 1"),
            "{}",
            err(&b)
        );
        // a record used after the pack's own generation (record 1 was put at generation 3)
        let b = rewritten(&good, "generation", "2");
        assert!(
            err(&b).contains("after the pack's own generation"),
            "{}",
            err(&b)
        );
        // two records under one key
        let mut q = Pack::empty("M", "std");
        q.put(record(1, 0));
        q.records.push(record(1, 0));
        let b = q.encode();
        assert!(err(&b).contains("two records under key"), "{}", err(&b));
    }

    #[test]
    fn enter_leaves_the_tables_as_they_were_when_it_refuses() {
        use crate::ast::GlobalId;
        use crate::scope::{FileId, GlobalEntry, GlobalTable};
        antt_terms::with_large_stack(|stack| {
            // a module with a record (a Table::fields entry), a data type (Table::derived
            // entries) and a definition
            let src = "record R : Type 1 where\n  f : Type 0\n\ndata D : Type 0 where\n  c : D\n\nabbrev x : Type 1\nx = Type 0\n";
            let mut resolve = crate::session::NoModules;
            let opts = crate::session::CheckOptions::on(stack);
            let ch = crate::session::check_with(src, "M", &mut resolve, opts);
            assert!(
                ch.decls
                    .iter()
                    .all(|d| d.status == crate::session::Status::Admitted)
            );
            let (g, mut table) = (ch.globals, ch.table);
            // a scope table in step with the elaborator's (names, kinds and sites are all the
            // writer reads of it)
            let mut scope = GlobalTable::default();
            for (_, gl) in table.rows() {
                scope.push(GlobalEntry {
                    // (a field is `f` to the scope checker, `R.f` in the elaborator's table)
                    name: match gl.kind {
                        crate::scope::GlobalKind::Field { .. } => {
                            gl.name.rsplit('.').next().expect("a name").to_string()
                        }
                        _ => gl.name.clone(),
                    },
                    kind: gl.kind,
                    site: gl.site,
                });
            }
            let members: Vec<GlobalId> = (0..table.len() as u32)
                .map(GlobalId)
                .filter(|m| table.get(*m).site.file == FileId(0))
                .collect();
            let datas = vec![antt_terms::syntax::DataId(g.datas().len() as u32 - 1)];
            let at_byte = |byte: u32| crate::span::Origin { byte, ticket: 0 };
            let rows = Rows::of_group(
                &g,
                &table,
                &scope,
                &members,
                &datas,
                at_byte(0),
                "M.",
                false,
            )
            .expect("rows");
            assert_eq!(
                rows.0["globals"].as_array().map(Vec::len),
                Some(members.len())
            );
            // the rows' declaration sites are positions of the text they were taken from; moved
            // past its end they are not, nor in a text of the same length where a two-byte
            // character stands across the end of `R`'s site (bytes 7..8): what an install asks
            // before anything of a record enters ([`Rows::sites_fit`])
            let holds = |text: &str, s: crate::span::Span| s.holds_in(text);
            assert!(rows.sites_fit(at_byte(0), &|s| holds(src, s)).is_ok());
            let past = rows.sites_fit(at_byte(src.len() as u32), &|s| holds(src, s));
            assert!(past.unwrap_err().contains("is no range of the source text"));
            let other = src.replacen("R ", "λ", 1);
            assert_eq!((other.len(), &other[7..9]), (src.len(), "λ"));
            let inside = rows
                .sites_fit(at_byte(0), &|s| holds(&other, s))
                .unwrap_err();
            assert!(
                inside.contains("\"R\"") && inside.contains("[7,8]"),
                "{inside}"
            );
            // the same rows with a damaged EXPORT entry — read last, after every global was
            // entered, the field's Table::fields insert among them: the refusal must undo it
            // (Table::derived is restored too, though re-entering the same kernel items gives
            // it equal values, so of that this test cannot tell. What the scope checker's table is told of
            // the data type's derived definitions it can tell: that table was told nothing before.)
            let mut bad = rows.0.clone();
            bad["exports"] = serde_json::json!([{"spelling": "x", "global": 999, "fixity": null}]);
            let bad = bad;
            let mark = table.mark();
            let before = (
                table.len(),
                scope.entries.len(),
                table.fields.clone(),
                table.derived.keys().cloned().collect::<Vec<_>>(),
                scope.derived_for.clone(),
            );
            let (err, cells) = Rows(bad.clone())
                .enter(
                    &g,
                    &mut table,
                    &mut scope,
                    FileId(0),
                    "M",
                    at_byte(0),
                    Vec::new(),
                    &mut Default::default(),
                    false,
                )
                .unwrap_err();
            assert!(err.contains("999") && cells.is_empty(), "{err}");
            let after = (
                table.len(),
                scope.entries.len(),
                table.fields.clone(),
                table.derived.keys().cloned().collect::<Vec<_>>(),
                scope.derived_for.clone(),
            );
            assert_eq!(after, before, "a refused enter left the tables changed");
            assert_eq!(
                table.mark(),
                mark,
                "a refused enter left rows listed as entered"
            );
            // and the undamaged rows enter (a second copy of the group's globals, here)
            let entered = rows
                .enter(
                    &g,
                    &mut table,
                    &mut scope,
                    FileId(0),
                    "M",
                    at_byte(100),
                    Vec::new(),
                    &mut Default::default(),
                    false,
                )
                .expect("enter");
            assert_eq!(
                entered.rows,
                (before.0..before.0 + members.len())
                    .map(|i| GlobalId(i as u32))
                    .collect::<Vec<_>>()
            );
            assert_eq!(table.entered_since(mark), entered.rows);
            assert_eq!(
                table.rows().last().unwrap().1.site.span.start,
                100 + 76,
                "sites are origin-relative"
            );
            assert_eq!(entered.names(&scope).last().map(|(n, _)| *n), Some("x"));
            // NAMES DECLARED AHEAD. The same rows once more, at another origin: all their names but
            // the last declared first, as a group's own are, then another name's row entered. The
            // rows fill the declared cells, and the last, as a generated row is, is appended
            use crate::scope::GlobalKind as K;
            let copy = entered.rows.clone();
            let declare = |table: &mut crate::elab::Table, scope: &mut GlobalTable| -> Vec<_> {
                let start = table.len() as u32;
                // (an owner is the copy's own)
                let moved = |o: GlobalId| {
                    GlobalId(start + copy.iter().position(|g| *g == o).expect("a row") as u32)
                };
                (copy[..copy.len() - 1].iter())
                    .map(|g| {
                        let e = scope.get(*g);
                        let mut site = e.site;
                        site.span.start += 100;
                        site.span.end += 100;
                        let kind = match e.kind {
                            K::Con { sort } => K::Con { sort: moved(sort) },
                            K::Field {
                                record,
                                index,
                                fixity,
                                public,
                                opened,
                            } => K::Field {
                                record: moved(record),
                                index,
                                fixity,
                                public,
                                opened,
                            },
                            k => k,
                        };
                        let name = e.name.clone();
                        table.declare(scope, GlobalEntry { name, kind, site })
                    })
                    .collect()
            };
            let cells = declare(&mut table, &mut scope);
            let ids: Vec<GlobalId> = cells.iter().map(crate::elab::Unfilled::id).collect();
            let other = crate::elab::Global {
                name: "other".into(),
                kernel: crate::elab::KernelRef::Unadmitted,
                ..table.get(*copy.last().unwrap()).clone()
            };
            table.enter_row(&mut scope, other);
            let len = table.len();
            assert!(
                rows.fit_declared(&scope, FileId(0), at_byte(200), &ids, len)
                    .is_ok()
            );
            // refused at the end (the damaged export entry again): the cells come back, all of
            // them, in order, and empty, and the appended row is gone
            let (err, cells) = Rows(bad)
                .enter(
                    &g,
                    &mut table,
                    &mut scope,
                    FileId(0),
                    "M",
                    at_byte(200),
                    cells,
                    &mut Default::default(),
                    false,
                )
                .unwrap_err();
            assert!(err.contains("999"), "{err}");
            let ids_of = |cells: &[crate::elab::Unfilled]| -> Vec<GlobalId> {
                cells.iter().map(crate::elab::Unfilled::id).collect()
            };
            assert_eq!(ids_of(&cells), ids);
            assert!(ids.iter().all(|g| table.filled(*g).is_none()));
            assert_eq!((table.len(), scope.entries.len()), (len, len));
            // and entered
            let entered = rows
                .enter(
                    &g,
                    &mut table,
                    &mut scope,
                    FileId(0),
                    "M",
                    at_byte(200),
                    cells,
                    &mut Default::default(),
                    false,
                )
                .expect("enter into declared cells");
            let appended = GlobalId(len as u32);
            assert_eq!(entered.rows, [&ids[..], &[appended]].concat());
            assert_eq!((table.len(), scope.entries.len()), (len + 1, len + 1));
            assert_eq!(table.get(appended).name, "x");
            // a field's owner is the copy's own record, declared ahead
            let field = (ids.iter().map(|g| table.get(*g)))
                .find_map(|r| match r.kind {
                    K::Field { record, .. } => Some(record),
                    _ => None,
                })
                .expect("a field");
            assert_eq!(field, ids[0]);
            // a declared name that is not the rows' next is a misfit, said before anything is
            // touched, and a refusal, not a wrong row, if it is not asked
            let mut cells = declare(&mut table, &mut scope);
            cells.swap(0, 1);
            let (swapped, len) = (ids_of(&cells), table.len());
            let misfit =
                (rows.fit_declared(&scope, FileId(0), at_byte(200), &swapped, len)).unwrap_err();
            assert!(misfit.contains("the record has the row of `R`"), "{misfit}");
            let (err, cells) = rows
                .enter(
                    &g,
                    &mut table,
                    &mut scope,
                    FileId(0),
                    "M",
                    at_byte(200),
                    cells,
                    &mut Default::default(),
                    false,
                )
                .unwrap_err();
            assert_eq!(err, misfit);
            assert_eq!(ids_of(&cells), swapped);
            // so is another site
            let moved =
                (rows.fit_declared(&scope, FileId(0), at_byte(300), &ids, len)).unwrap_err();
            assert!(moved.contains("at bytes"), "{moved}");
        });
    }

    #[test]
    fn reads_shared_between_records_are_written_once() {
        // three records with the same three reads: one name table of 3, one read table of 3, and
        // per record three one-byte indices — against format 1's 3 × (tag + name + hash) each
        let mut p = Pack::empty("M", "std");
        p.put(record(1, 3));
        p.put(record(2, 3));
        p.put(record(3, 3));
        let one = {
            let mut q = Pack::empty("M", "std");
            q.put(record(1, 3));
            q.encode().len()
        };
        let three = p.encode().len();
        // each further record costs its key, hit, count, 3 indices, items, rows, report — no read text
        let per_extra = (three - one) / 2;
        assert!(
            per_extra < 32 + 1 + 1 + 3 + 8 + 80 + 60,
            "a second record with the same reads costs {per_extra} bytes"
        );
        let (q, _) = Pack::decode(&p.encode()).unwrap();
        assert_eq!(q.records(), p.records());
        assert_eq!(q.records()[2].reads.len(), 3);
    }

    #[test]
    fn an_undo_log_puts_the_three_maps_back() {
        use crate::ast::GlobalId;
        use antt_terms::syntax::RecordId;
        let mut table = crate::elab::Table::default();
        let mut scope = crate::scope::GlobalTable::default();
        // a pre-existing entry in each map that the logged inserts displace, and a fresh key each
        table.fields.insert((RecordId(0), 0), GlobalId(7));
        (scope.derived_for).insert(GlobalId(1), vec![crate::ast::Derived::Diag]);
        let before = (
            table.fields.clone(),
            format!("{:?}", table.derived),
            scope.derived_for.clone(),
        );
        let mut undo = crate::artifact::Undo::default();
        for sort in [GlobalId(1), GlobalId(2)] {
            let was = scope
                .derived_for
                .insert(sort, vec![crate::ast::Derived::Below]);
            undo.derived_for.push((sort, was));
        }
        undo.fields.push((
            (RecordId(0), 0),
            table.fields.insert((RecordId(0), 0), GlobalId(70)),
        ));
        undo.fields.push((
            (RecordId(5), 1),
            table.fields.insert((RecordId(5), 1), GlobalId(71)),
        ));
        let sd = |k: &str| crate::elab::derived::SortDerived {
            sort: antt_terms::syntax::SortRef {
                data: antt_terms::syntax::DataId(3),
                sort: 0,
            },
            ap: Default::default(),
            tails: Default::default(),
            no_confusion: None,
            diag: None,
            no_confusion_fn: None,
            below_ty: None,
            below: None,
            rec: None,
            belows: None,
            is_set: None,
            discrete: None,
            level_names: Vec::new(),
            kappa: k.to_string(),
        };
        undo.derived
            .push(((3, 0), table.derived.insert((3, 0), sd("fresh"))));
        undo.derived.push((
            (3, 0),
            table.derived.insert((3, 0), sd("displacing the fresh one")),
        ));
        assert_ne!(
            (
                table.fields.clone(),
                format!("{:?}", table.derived),
                scope.derived_for.clone()
            ),
            before
        );
        undo.rollback(&mut table, &mut scope);
        assert_eq!(
            (
                table.fields.clone(),
                format!("{:?}", table.derived),
                scope.derived_for.clone()
            ),
            before
        );
    }
}
