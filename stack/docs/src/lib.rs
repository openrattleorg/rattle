// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! `docs`: API pages made from a crate's doc comments. Issue #246.
//!
//! `docs CRATE [OUT]` reads the crate in the folder CRATE, starting at
//! `src/lib.rs` (or `src/main.rs`) and following each `pub mod NAME;` to
//! its file, and writes one HTML page per module to OUT: `index.html` for
//! the crate, `CRATE.a.b.html` for module `a::b`, with a search box.
//!
//! Owns: reading one source file (`source`), one page per module (`page`),
//! where a path in a comment leads (`links`), the search box (`search`), and
//! finding the files and writing the pages (`run`). Never absorbs:
//! building or checking the code; it reads the text only, so it runs on a
//! crate that does not compile.
//!
//! The properties it keeps, tested in `tests.rs`:
//! - a file's `//!` text is its module's doc, and each public item (fn,
//!   struct, enum, trait, const, static, type, mod) at its top, or `pub fn`
//!   of an inherent `impl` there, is listed with its `///` text (through
//!   attributes, blank lines and plain comments) and its declaration up to the body or the
//!   value, a long one with all its lines; `pub(crate)` and private items,
//!   and anything inside a function, are not;
//! - braces in comments (nested block comments too), strings, raw strings
//!   and char literals never change what counts as the top of the file;
//! - every word from the source is escaped on the page, so a doc comment
//!   can't add markup or a script; doc text keeps paragraphs, `- ` lists,
//!   fenced code, `code` spans and links;
//! - a link goes to an item of the crate that its path names from where the
//!   comment is, or to an `http` or `https` address, and any other bracket
//!   stays text; enum variants and public named struct fields have their
//!   own anchors under their type;
//! - the search list has every module and item that has a place on a page,
//!   with its address, and the search script adds text only;
//! - each public module gets its own page, linked from its parent's, and a
//!   private one none;
//! - a `pub mod` whose file is missing (or that has both `NAME.rs` and
//!   `NAME/mod.rs`) stops the run before any page is written, and the
//!   pages never go inside the crate's `src`.
//!
//! Not read: `#[path]` on a module, `/** */` doc comments, or `pub use`.

pub mod links;
pub mod page;
pub mod run;
pub mod search;
pub mod source;
#[cfg(test)]
mod tests;
