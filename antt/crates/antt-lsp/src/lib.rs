// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `antt lsp`: the Language Server Protocol over stdio (`docs/tooling.md`). This crate is the
//! protocol side only — message framing, the request loop, the open-document store, position
//! and token encoding — and knows nothing about antt's languages: every answer comes from an
//! [`antt_ide::FrontEnd`] the binary hands in (the surface language's and the core text
//! format's). What it serves: incremental and full-text sync, diagnostics published after each open
//! and change (and again, with a note, when a file the analysis read has changed on disk),
//! semantic tokens (full), hover, completion, goal hints, go-to-definition, references and symbols
//! in open documents, formatting, shutdown/exit.
//! Requests it does not know get `MethodNotFound`; notifications it does not know are ignored, as
//! the protocol asks.
//!
//! Messages are built and read as `serde_json::Value`s against the specification's JSON shapes
//! (3.17). Scripted sessions exercise the messages an editor sends
//! (`docs/tooling.md`, "Dependencies"). Single-threaded: one message at a time, analysis
//! inline — adequate for the file sizes antt has and the simplest thing that is correct.

#![forbid(unsafe_code)]
// (these macros panic when a write fails: a line for standard error goes through `server::log`)
#![cfg_attr(
    not(test),
    deny(clippy::print_stderr, clippy::print_stdout, clippy::dbg_macro)
)]

mod framing;
pub mod info;
mod position;
pub mod server;

pub use framing::{read_message, write_message};
pub use position::LineIndex;
pub use server::{Server, run};

#[cfg(test)]
mod tests;

mod symbols {
    //! The declarations of one analysis, populated on the first outline or workspace query.

    use crate::LineIndex;
    use antt_ide::{Analysis, DefSite, Span, TokenKind};
    use serde_json::{Value, json};
    use std::cell::OnceCell;

    struct Declaration {
        name: Span,
        kind: u32,
    }

    #[derive(Default)]
    pub(crate) struct Symbols(OnceCell<Vec<Declaration>>);

    impl Symbols {
        pub(crate) fn append(
            &self,
            uri: &str,
            index: &LineIndex<'_>,
            analysis: &dyn Analysis,
            query: &str,
            out: &mut Vec<Value>,
        ) {
            let declarations = self.0.get_or_init(|| {
                analysis
                    .tokens()
                    .into_iter()
                    .filter_map(|token| {
                        // LSP SymbolKind. References get the same token color as the
                        // declaration. Only the binding site resolves to its own span.
                        let kind = match token.kind {
                            TokenKind::Module => 2,
                            TokenKind::Field => 8,
                            TokenKind::Constructor => 9,
                            TokenKind::DataType => 10,
                            TokenKind::Definition => 12,
                            TokenKind::Ruleset => 14,
                            TokenKind::Record => 23,
                            _ => return None,
                        };
                        let name = token.span;
                        let text = index.text().get(name.start as usize..name.end as usize)?;
                        if text.trim().is_empty()
                            || !analysis
                                .definition(name.start)
                                .contains(&DefSite::ThisFile(name))
                        {
                            return None;
                        }
                        Some(Declaration { name, kind })
                    })
                    .collect()
            });
            for declaration in declarations {
                let span = declaration.name;
                let name = &index.text()[span.start as usize..span.end as usize];
                if query.is_empty() || name.to_lowercase().contains(query) {
                    let range = index.range_json(span.start as usize, span.end as usize);
                    out.push(json!({"name":name, "kind":declaration.kind, "location":{"uri":uri,"range":range}}));
                }
            }
        }
    }
}
