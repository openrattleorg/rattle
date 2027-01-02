// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! E281: a name that a glob offers and the file declares further down is the file's. Above the declaration it is refused, and nothing else is read
//! under it: no field that `open p use *` lends, and no variable of a pattern where the glob offers a constructor.

use antt_elab::hash::Map;
use antt_elab::session::{CheckOptions, Checked, MemoryModules, check_with};

const BASE: &str = "\
pub data T : Type 0 where
  k1 : T
  k2 : T

pub data Same : T → T → Type 0 where
  same : {x : T} → Same x x
";

const SUB: &str = "\
from lib.Base use T, k1

abbrev pub x : T
x = k1

pub data D : Type 0 where
  c : D
  d : D
";

const LINES: &str = "from lib.Base use T, k1, k2, Same, same\n";
const GLOB: &str = "pub mod Sub\nfrom lib.Base use T, k1, k2, Same, same\nfrom Sub use *\n";

const RECORDS: &str = "
record Start : Type 0 where
  x : T

record R : Type 0 where
  p : Start
  open p use *
  known : Same x p.x

r : (s : Start) → R
r s = record { p = s; known = same }
";

const LATE: &str = "\nabbrev x : T\nx = k2\n";

fn check(text: &str) -> Checked {
    let files = [
        ("lib", "pub mod Base\npub mod App\n"),
        ("lib.Base", BASE),
        ("lib.App.Sub", SUB),
        ("lib.App", text),
    ];
    let map: Map<String, String> = (files.iter())
        .map(|(name, text)| (name.to_string(), text.to_string()))
        .collect();
    let text = text.to_string();
    antt_terms::with_large_stack(move |stack| {
        check_with(
            &text,
            "lib.App",
            &mut MemoryModules(map),
            CheckOptions::on(stack),
        )
    })
}

/// What the check says of `text`, all of it.
fn refusals(text: &str) -> Vec<String> {
    let c = check(text);
    let stopped = c.stopped.iter().map(|e| e.message.finding());
    let of_the_text = c.decls.iter().flat_map(|d| &d.errors);
    stopped
        .chain(of_the_text.map(|e| e.message.finding()))
        .collect()
}

#[track_caller]
fn refused(text: &str, name: &str) {
    let all = refusals(text);
    let wanted = format!("`{name}` is not in scope");
    assert!(
        all.iter().any(|it| it.starts_with(&wanted)),
        "{all:?}\n{text}"
    );
}

#[track_caller]
fn accepted(text: &str) {
    let all = refusals(text);
    assert!(all.is_empty(), "{all:?}\n{text}");
}

fn in_a_block(head: &str, text: &str) -> String {
    let lines = text.lines().map(|line| match line {
        "" => "\n".to_string(),
        line => format!("  {line}\n"),
    });
    format!("\n{head}\n{}", lines.collect::<String>())
}

/// Red before the change: the field was lent, and `x` was read as `p.x`.
#[test]
fn a_star_lends_no_field_of_a_name_that_is_offered_and_declared_further_down() {
    refused(&format!("{GLOB}{RECORDS}{LATE}"), "x");
    for head in ["mod _ where", "mod B where"] {
        let block = in_a_block(head, RECORDS);
        refused(&format!("{GLOB}{block}{LATE}"), "x");
    }
    let late = in_a_block("mod _ where", LATE);
    refused(&format!("{GLOB}{RECORDS}{late}"), "x");
}

/// Red before the change: the same where the file itself has the name, and a named block declares it further down.
#[test]
fn a_star_lends_no_field_of_a_name_that_a_block_takes_over_from_the_file() {
    let block = in_a_block("mod B where", &format!("{RECORDS}{LATE}"));
    refused(&format!("{LINES}\nabbrev x : T\nx = k1\n{block}"), "x");
}

/// Where nothing further out offers the name, a declaration further down in the file bars nothing. In a named block the name is the block's from its beginning.
#[test]
fn a_star_lends_a_field_of_a_name_that_nothing_offers() {
    accepted(&format!("{LINES}{RECORDS}{LATE}"));
    let block = in_a_block("mod B where", &format!("{RECORDS}{LATE}"));
    refused(&format!("{LINES}{block}"), "x");
    let listed = RECORDS.replace("use *", "use x");
    accepted(&format!("{GLOB}{listed}{LATE}"));
}

/// Red before the change: the pattern bound a variable of the constructor's name, and the one clause covered everything.
#[test]
fn a_constructor_that_is_offered_and_covered_further_down_is_no_variable() {
    let late = "\nabbrev c : T\nc = k1\n";
    for f in [
        "f : D → T\nf c = k1\n",
        "f : D → T\nf x = elim x [ D.d ↦ k2 | c ↦ k1 ]\n",
        "f : D × T → T\nf (c, y) = y\n",
        "f : D × T → T\nf = λ (c, y). y\n",
    ] {
        refused(&format!("{GLOB}\n{f}{late}"), "c");
    }
    accepted(&format!("{GLOB}\nf : D → T\nf c = k1\nf d = k2\n"));
    accepted(&format!("{LINES}\nf : T → T\nf c = c\n{late}"));
    // (a variable may have the name of a definition)
    accepted(&format!("{GLOB}\nf : T → T\nf x = x\n{LATE}"));
}

/// A name that nothing offers binds a variable as before, with the warning of the elaborator.
#[test]
fn a_constructor_that_no_line_brings_is_still_a_variable() {
    accepted("pub mod Sub\nfrom lib.Base use T, k1\nfrom Sub use D, d\n\nf : D → T\nf c = k1\n");
}
