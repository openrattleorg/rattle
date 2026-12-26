// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! `lsp`: a language server for Rattle source files (`.rt` and `.rs`), issue
//! #1163. An editor starts the `lsp` program and speaks the Language Server
//! Protocol with it over standard input and output.
//!
//! Owns two separate things. Errors come from a check command that the user
//! gives, such as a `rattle mir` step: `check` runs it in `shadow`, a copy of
//! the workspace in which each unsaved file has the editor's text, and `report`
//! reads what it printed. Hover, go to definition and completion come from
//! `source` and `lookup`, which go by names and scopes. For a method call,
//! `rattle analysis` can narrow the first two to one declaration. `uses`
//! finds references and renames, and refuses a rename that it is not sure of;
//! `symbols` lists what a file declares.
//!
//! No text in a workspace chooses what is run: the check command comes from the
//! editor's own settings only.

mod check;
mod frame;
mod lexer;
mod lookup;
mod place;
mod report;
mod server;
mod shadow;
mod source;
mod symbols;
mod uses;
mod workspace;

pub use server::{run, Server};

#[cfg(test)]
mod tests;
