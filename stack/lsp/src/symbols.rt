// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! What a file declares, as a tree: fields in their type, methods in their `impl`.

use std::cmp::Reverse;
use std::ops::Range;

use crate::source::{Source, What};

#[derive(Debug, PartialEq)]
pub struct Symbol {
    pub name: String,
    /// `None` for an `impl`.
    pub what: Option<What>,
    pub is_method: bool,
    pub whole: Range<usize>,
    /// Line and UTF-16 column, so a search need not keep the text of every file.
    pub at: Range<[usize; 2]>,
    pub inside: Vec<Symbol>,
}

/// Declarations and impl heads each come in source order. Count each character
/// once per list, even on a line with thousands of names.
fn positions(text: &str) -> impl FnMut(usize) -> [usize; 2] + '_ {
    let (mut from, mut line, mut column) = (0, 0, 0);
    move |offset| {
        for c in text[from..offset].chars() {
            if c == '\n' {
                line += 1;
                column = 0;
            } else {
                column += c.len_utf16();
            }
        }
        from = offset;
        [line, column]
    }
}

pub fn symbols(source: &Source) -> Vec<Symbol> {
    let mut place = positions(&source.text);
    let of_decls = source.decls.iter().map(|d| Symbol {
        name: d.name.clone(),
        what: Some(d.what),
        is_method: d.member && d.what == What::Fn,
        whole: d.whole.clone(),
        at: place(d.at.start)..place(d.at.end),
        inside: Vec::new(),
    });
    let mut place = positions(&source.text);
    let of_impls = source.impls.iter().map(|i| Symbol {
        // On one line, however it is written.
        name: source.text[i.head.clone()].split_whitespace().collect::<Vec<_>>().join(" "),
        what: None,
        is_method: false,
        whole: i.whole.clone(),
        at: place(i.head.start)..place(i.head.end),
        inside: Vec::new(),
    });
    let mut all: Vec<Symbol> = of_decls.chain(of_impls).collect();
    // What is around another comes first.
    all.sort_by_key(|s| (s.whole.start, Reverse(s.whole.end)));
    let mut top = Vec::new();
    let mut open: Vec<Symbol> = Vec::new();
    for symbol in all {
        while open.last().is_some_and(|o| symbol.whole.end > o.whole.end || symbol.whole.start >= o.whole.end) {
            close(&mut open, &mut top);
        }
        open.push(symbol);
    }
    while !open.is_empty() {
        close(&mut open, &mut top);
    }
    top
}

/// Puts the last open symbol into the one around it.
fn close(open: &mut Vec<Symbol>, top: &mut Vec<Symbol>) {
    if let Some(symbol) = open.pop() {
        open.last_mut().map_or(top, |around| &mut around.inside).push(symbol);
    }
}
