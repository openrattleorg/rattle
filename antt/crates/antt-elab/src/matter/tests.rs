// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Of the macro and of the rules that the files under `matter/` keep. (Here, below `matter`, since `shaped!` is in scope only there. What a caller gets of a real message:
//! `crate::tests::matter`.)

use super::{Data, Matter, NamedItem, Shaped, ShownLevel, Wording};

shaped! {
/// an entry of a state, made up for the test
pub struct Entry {
    /// the pattern variable that holds it, if one does
    pub held_by: Option<NamedItem>,
    pub at: crate::span::Span,
    pub level: ShownLevel,
    pub met: crate::elab::error::Limit,
    pub nth: usize,
    pub inner: Option<Box<Entry>>,
}
}

/// The macro's form for a struct of data, and the fields that the new match compiler's specification asks for: a place, a level, a limit, something optional, a count, a box.
#[test]
fn a_struct_of_data_and_the_smaller_fields_are_walked() {
    let entry = Entry {
        held_by: None,
        at: crate::span::Span::new(3, 5),
        level: ShownLevel::as_printed("ℓ ⊔ κ".into()),
        met: crate::elab::error::Limit::Stack,
        nth: 2,
        inner: None,
    };
    let mut seen = Vec::new();
    entry.fields(&mut |name, datum| {
        seen.push((
            name,
            match datum.data() {
                Data::Absent => "absent",
                Data::Span(_) => "span",
                Data::Level(_) => "level",
                Data::Limit(_) => "limit",
                Data::Number(_) => "number",
                _ => "other",
            },
        ));
    });
    assert_eq!(entry.variant(), "Entry");
    assert_eq!(
        seen,
        [
            ("held_by", "absent"),
            ("at", "span"),
            ("level", "level"),
            ("met", "limit"),
            ("nth", "number"),
            ("inner", "absent")
        ]
    );
}

/// A code is unique over all homes and over what antt's own tactics find, lower case with hyphens. (That no field is called by a key that the JSON has for itself, the compiler holds, in every form: `may_name_a_field`; asked
/// here once more of the findings' tables.)
#[test]
fn each_variant_has_a_code_of_its_own() {
    let mut codes = Vec::new();
    let tables = Matter::HOMES.iter().chain(Matter::OF_ANTTS_OWN_TACTICS);
    for (code, variant, fields) in tables.flat_map(|home| home.iter()) {
        assert!(
            !code.is_empty()
                && code
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
            "{variant}: {code}"
        );
        assert!(!codes.contains(code), "two variants have the code {code}");
        codes.push(*code);
        for (field, _) in fields.iter() {
            assert!(super::may_name_a_field(field), "{variant}.{field}");
        }
    }
    assert!(codes.len() >= 4);
    for reserved in ["code", "form", "since", "added", "cut"] {
        assert!(!super::may_name_a_field(reserved), "{reserved}");
    }
    assert!(super::may_name_a_field("codes") && super::may_name_a_field("for"));
}

/// The catalog of codes, the pages under `docs/elaborator/codes/`, has a row for each variant of the tables that [`shaped!`] makes, and no other: with the variant's name and its fields, exactly.
/// The pages are made from the sources as text (`tools/codes-page/codes.py`); the tables are what the compiler made of them.
#[test]
fn the_catalog_of_codes_has_what_the_tables_have() {
    let docs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let mut page = String::new();
    for entry in std::fs::read_dir(docs.join("elaborator/codes")).expect("the catalog's folder") {
        // (as the tool, which looks at no other file; a page `types-…` is of the fields' types, of which the tables say nothing)
        let path = entry.expect("an entry").path();
        let of_types =
            (path.file_name()).is_some_and(|n| n.to_string_lossy().starts_with("types-"));
        if path.extension().is_some_and(|e| e == "md") && !of_types {
            page += &std::fs::read_to_string(path).expect("a page");
        }
    }
    let anew = "make the pages anew: python3 tools/codes-page/codes.py --write (if that changes nothing, the tool does not read that enum's file, or the enum is not in Matter::HOMES or OF_ANTTS_OWN_TACTICS)";
    let rows: Vec<&str> = page
        .lines()
        .filter(|line| line.starts_with("| `"))
        .collect();
    let spaceless = |text: &str| text.split_whitespace().collect::<String>();
    let tables = Matter::HOMES.iter().chain(Matter::OF_ANTTS_OWN_TACTICS);
    let mut variants = 0;
    for (code, variant, fields) in tables.flat_map(|home| home.iter()) {
        variants += 1;
        let begins = format!("| `{code}` | `{variant}` |");
        let row = (rows.iter().find(|row| row.starts_with(&begins)))
            .unwrap_or_else(|| panic!("no row begins {begins}: {anew}"));
        // (the whole cell: a field too many on the page is caught as one too few is)
        let held: Vec<String> = (fields.iter())
            .map(|(field, ty)| format!("`{field}:{ty}`"))
            .collect();
        let cell = match held.is_empty() {
            true => "|none|".to_string(),
            false => spaceless(&format!("|{}|", held.join(";"))),
        };
        let row = spaceless(&row.replace("\\|", "|"));
        assert!(
            row.ends_with(&cell),
            "{code}: its row does not end {cell}: {anew}"
        );
    }
    assert_eq!(
        rows.len(),
        variants,
        "the pages have a row that no table has: {anew}"
    );
}

/// The texts of the files under `matter/`, each with its name, string literals and comments taken out: what is left is code.
fn the_homes_as_code() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/matter");
    let mut homes = Vec::new();
    for entry in std::fs::read_dir(dir).expect("src/matter") {
        let path = entry.expect("an entry").path();
        let name = path
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        if name == "tests.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a text");
        let mut code = String::new();
        for line in text.lines() {
            let line = line.split("//").next().unwrap_or("");
            // (every other piece between quotation marks is a literal, once the escaped backslashes and then the escaped marks inside the literals are gone)
            let line = line.replace("\\\\", "").replace("\\\"", "");
            code.extend(line.split('"').step_by(2));
            code.push('\n');
        }
        homes.push((name, code));
    }
    assert!(homes.len() >= 3);
    homes
}

/// `Datum` is what keeps a plain string and a handle into a session out of a variant, so only `matter.rs` and the macro may say what is one.
#[test]
fn only_matter_rs_says_what_a_datum_is() {
    let forbidden = [
        "Datum for",
        "Datum as",
        "String",
        "to_string",
        "&'static str",
        "Cow<",
        "Box<str>",
        "TmId",
        "Val<",
        "MetaId",
        "Lvl",
        "GlobalId",
        "TmRef",
        "leak(",
        "format!",
    ];
    for (name, code) in the_homes_as_code() {
        for word in forbidden {
            assert!(!code.contains(word), "matter/{name} has `{word}`");
        }
    }
    // and the look sees what it is for
    assert!("impl Datum for X {}".contains(forbidden[0]));
}

/// The clauses that are not converted yet, counted where they are made, over the crate's sources. THE NUMBERS ARE PINNED, one for each file that makes any: whoever converts one
/// lowers its file's; whoever needs a new one raises it in the same change, where a reviewer sees it, with a row in `Outstanding`. The work is done when the list is empty and the type is
/// deleted. (A line for each file, and no sum: while it was one number, changes that each raised it from 31 to 32 would have merged without a conflict into a wrong 32. Two changes that
/// raise one file's line alike still can.)
#[test]
fn the_clauses_not_yet_converted_are_counted() {
    fn walk(src: &std::path::Path, dir: &std::path::Path, found: &mut Vec<(String, usize)>) {
        for entry in std::fs::read_dir(dir).expect("a folder") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n != "tests") {
                    walk(src, &path, found);
                }
            } else if path.extension().is_some_and(|e| e == "rs")
                && !path.ends_with("matter.rs")
                && !path.ends_with("matter/tests.rs")
            {
                let text = std::fs::read_to_string(&path).expect("a text");
                // (`Legend`'s two makers of a clause from text each make one)
                let makers = [
                    "NotYet::of(",
                    "NotYet::of_our_tactics(",
                    "Legend::new(",
                    "Legend::may_do(",
                ];
                let count: usize = makers.iter().map(|maker| text.matches(maker).count()).sum();
                if count > 0 {
                    let file = path.strip_prefix(src).expect("it lies under src");
                    found.push((file.to_string_lossy().replace('\\', "/"), count));
                }
            }
        }
    }
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    walk(&src, &src, &mut found);
    found.sort();
    let found: Vec<(&str, usize)> = found
        .iter()
        .map(|(file, count)| (&**file, *count))
        .collect();
    // (one of `elab/shows/mod.rs`'s stands in `waits_on_in_words`, which goes with `Legend::of_checked`)
    let pinned = [
        ("elab/error.rs", 4),
        ("elab/mod.rs", 1),
        ("elab/shows/mod.rs", 11),
        ("elab/shows/told/said.rs", 2),
        ("elab/shows/told/tactics.rs", 4),
        ("elab/shows/told/tactics/rewriting.rs", 1),
        ("session/words/found.rs", 11),
        ("tactic.rs", 1),
        ("token/found.rs", 2),
    ];
    assert_eq!(
        found, pinned,
        "the makers of a clause that is not yet converted, file by file: left, what the sources hold; right, what this test pins. If the change means it, set the file's line in `pinned`"
    );
}

/// The frame of the sentence on an elaboration that met a limit: where the place and the question stand, and the order of the clauses that are still words. Each expected
/// sentence is typed from the pieces of `session::limit_built` as they stood before the sentence was made of data. (The shares: `session/words/stops.rs`'s tests.)
#[test]
fn the_frame_of_an_elaboration_that_met_a_limit_says_what_it_said() {
    use super::at_a_limit::{Question, Stretch, WhereATaskStopped};
    use super::{NotYet, Outstanding};
    use crate::message::{Place, antt_syntax};
    use crate::span::Span;
    let figures = antt_terms::store::ResourceLimitExceeded {
        resource: antt_terms::store::Resource::Steps,
        bytes: 0,
        limit: 1000,
        steps: 1000,
    };
    let limit = antt_text::words::in_words(&figures).to_string();
    let src = "abcdefgh\nijkl\n";
    let lines = crate::span::LineMap::new(src);
    let stretch = |at: Span| Stretch {
        from: Place::new(src, &lines, at),
        to: Some(Place::new(
            src,
            &lines,
            Span {
                start: at.end,
                end: at.end,
            },
        )),
    };
    let printed = |at: Span| antt_syntax::parts(Place::range(src, &lines, at).as_slice());
    let (here, there) = (Span::new(2, 5), Span::new(9, 11));
    let (at_here, at_there) = (printed(here), printed(there));
    assert_eq!((&*at_here, &*at_there), ("1:3–1:6", "2:1–2:3"));
    let words = |what, said: &str| NotYet::of(what, said.into());
    let question = || Question {
        doing: words(Outstanding::WhatATaskWasDeciding, "DOING"),
        about: words(Outstanding::WhatATaskWasDeciding, "ABOUT"),
    };
    let bare = || WhereATaskStopped {
        steps: 1000,
        at: None,
        deciding: None,
        phases: Vec::new(),
        compared: None,
    };
    let kernels = "in the kernel's check of it (a second elaboration, cut short, found no fault";
    let rows = [
        (bare(), format!("in its elaboration: {limit}")),
        // (the question beside the place, and explained at the end)
        (
            WhereATaskStopped {
                at: Some(stretch(here)),
                deciding: Some(question()),
                ..bare()
            },
            format!(
                "in its elaboration (it was elaborating the text at {at_here}; it stopped while DOING): {limit} — about that question: ABOUT"
            ),
        ),
        // (with no place kept, the question stands at the end, whole)
        (
            WhereATaskStopped {
                deciding: Some(question()),
                ..bare()
            },
            format!(
                "in its elaboration: {limit} — it stopped while DOING; about that question: ABOUT"
            ),
        ),
        // (the order of the clauses)
        (
            WhereATaskStopped {
                at: Some(stretch(here)),
                deciding: Some(question()),
                compared: Some(words(
                    Outstanding::TheComparisonThatALimitStopped,
                    " COMPARED",
                )),
                ..bare()
            },
            format!(
                "in its elaboration (it was elaborating the text at {at_here}; it stopped while DOING): {limit} — about that question: ABOUT COMPARED"
            ),
        ),
        // (a host's ticket is one place)
        (
            WhereATaskStopped {
                at: Some(Stretch {
                    to: None,
                    ..stretch(here)
                }),
                ..bare()
            },
            format!("in its elaboration (it was elaborating the text at 1:3): {limit}"),
        ),
        // (fewer steps than the limit's: the kernel's check met it)
        (
            WhereATaskStopped {
                steps: 999,
                ..bare()
            },
            format!("{kernels}): {limit}"),
        ),
        (
            WhereATaskStopped {
                steps: 999,
                at: Some(stretch(here)),
                ..bare()
            },
            format!("{kernels}: it was elaborating the text at {at_here}): {limit}"),
        ),
    ];
    for (stopped, says) in rows {
        let finding = super::kernel_rejected::Finding::ElaborationMetALimit {
            met: figures.into(),
            stopped: Box::new(stopped),
        };
        assert_eq!(crate::message::Message::of(finding).to_string(), says);
    }
}

/// [`Wording::held`] makes what `prepend`, `append` and `advise` make of a finished message: words before it, words after it, and advice after its own.
#[test]
fn a_held_message_goes_in_as_prepend_append_and_advise_put_it() {
    use crate::message::{Message, RunLimit};
    let held_of = |message: Message| {
        super::HeldMessage::of(crate::elab::error::ElabErrorKind::TypeMismatch, message)
    };
    let mut old: Message = crate::m!["found ", crate::message::words("this")].into();
    old.advise("write that");
    old.reads_plainly("found ".into(), "plainly found ".into());
    old.speaks_of_raising(RunLimit::Memory);
    let held = held_of(old.clone());
    let mut to = Wording::default();
    to.words("before: ")
        .held(&held)
        .words(", after")
        .advice()
        .words("and then this");
    let brought = (std::mem::take(&mut to.plainly), to.raising);
    let (found, advice, perhaps) = to.done();
    let mut by_hand = old;
    by_hand.prepend("before: ");
    by_hand.append(", after");
    by_hand.advise("and then this");
    assert_eq!(found, by_hand.found());
    assert_eq!(advice.as_deref(), by_hand.advice());
    assert_eq!(perhaps, by_hand.advice_may_not_bear());
    assert_eq!(brought.0, by_hand.plain_readings());
    assert_eq!(brought.1, [false, true]);
    // ADVICE THAT MAY NOT BEAR after a held message's firm advice: that leads as before, and stays firm (`Message::advise_perhaps`)
    let firm = || -> Message {
        let mut message: Message = "found this".into();
        message.advise("write that");
        message
    };
    let mut to = Wording::default();
    (to.held(&held_of(firm())))
        .advice_that_may_not_bear()
        .words("or this");
    let (_, advice, perhaps) = to.done();
    let mut by_hand = firm();
    by_hand.advise_perhaps("or this");
    assert_eq!((advice.as_deref(), perhaps), (by_hand.advice(), false));
    // (and after one with no advice it is the first, and may not bear)
    let mut to = Wording::default();
    (to.held(&held_of("found this".into())))
        .advice_that_may_not_bear()
        .words("or this");
    assert!(to.done().2);
    // TWO HELD in one sentence: the second's advice is joined to the first's, and whether it may not bear is said of the first
    let mut doubtful: Message = "found that".into();
    doubtful.advise_perhaps("write this");
    let mut to = Wording::default();
    (to.held(&held_of(firm())))
        .words(", and ")
        .held(&held_of(doubtful));
    let (found, advice, perhaps) = to.done();
    let mut by_hand = firm();
    by_hand.append(", and ");
    by_hand.append("found that");
    by_hand.advise_perhaps("write this");
    assert_eq!(found, by_hand.found());
    assert_eq!((advice.as_deref(), perhaps), (by_hand.advice(), false));
}

/// A name is held in one text where that can be, and gives back what it was made of.
#[test]
fn a_name_gives_back_what_it_was_made_of() {
    let read = |item: &NamedItem| {
        (
            item.whole().map(str::to_string),
            item.module().map(str::to_string),
            item.spelled().to_string(),
        )
    };
    let some = |text: &str| Some(text.to_string());
    for (whole, module, spelled) in [
        (Some("lib.M.R.field"), Some("lib.M"), "field"),
        (Some("lib.M.R.field"), Some("lib.M"), "R.field"),
        (Some("lib.M.R.field"), Some("lib.M"), "lib.M.R.field"),
        (Some("lib.M.R.field"), Some("lib.M"), "Q.field"),
        (Some("lib.M.«--x»"), Some("lib.M"), "«--x»"),
        (Some("lib.M.x"), None, "x"),
        (Some("x"), None, "x"),
        (None, None, "x"),
        (None, None, ""),
        (Some("lib.M.x"), Some("lib.M"), ""),
    ] {
        let item = NamedItem::made(whole, module, spelled.to_string(), false);
        assert_eq!(
            read(&item),
            (
                whole.map(str::to_string),
                module.map(str::to_string),
                spelled.to_string()
            )
        );
        assert_eq!(item, item.clone());
    }
    // (what is no beginning of the whole name up to a dot is not kept)
    for module in ["lib.N", "lib.M.R.field", "lib.M.R.fi", "li", ""] {
        let item = NamedItem::made(
            Some("lib.M.R.field"),
            Some(module),
            "field".to_string(),
            false,
        );
        assert_eq!(
            read(&item),
            (some("lib.M.R.field"), None, "field".to_string()),
            "{module}"
        );
    }
    assert!(std::mem::size_of::<NamedItem>() <= 48);
    // (a whole name that is held already is shared, not copied)
    let held: std::sync::Arc<str> = "lib.M.R.field".into();
    let item = NamedItem::sharing(
        Some(held.clone()),
        Some("lib.M"),
        "field".to_string(),
        false,
    );
    assert_eq!(std::sync::Arc::strong_count(&held), 2);
    assert_eq!(
        read(&item),
        (some("lib.M.R.field"), some("lib.M"), "field".to_string())
    );
}

/// A name and a quoted text are made of the THING, by the makers of the display, the parser's, the scope checker's and the session's: no other file of the crate's product code calls the raw makers.
/// A file's path is made by the session's alone.
/// (One maker is of no thing: `NamedItem::as_code_spells_it`, in `matter.rs` itself, takes a literal of the code's.)
#[test]
fn the_makers_of_a_datum_are_called_in_six_files() {
    fn walk(dir: &std::path::Path, calls: &[&str], found: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("a folder") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                walk(&path, calls, found);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).expect("a text");
                if calls.iter().any(|call| text.contains(call)) {
                    found.push(crate::tests::slashed(&path.to_string_lossy()));
                }
            }
        }
    }
    let files_that_call = |calls: &[&str]| {
        let mut found = Vec::new();
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        walk(&src, calls, &mut found);
        found.retain(|path| !path.ends_with("/tests.rs") && !path.contains("/src/tests/"));
        found.sort();
        found
    };
    let found = files_that_call(&[
        "NamedItem::made(",
        "NamedItem::sharing(",
        "NamePart::of(",
        "Quoted::of_the_source(",
        "MetaName::shown_as(",
    ]);
    let makers = [
        "elab/mod.rs",
        "elab/shows/mod.rs",
        "elab/shows/told/said.rs",
        "parse/found.rs",
        "scope/found.rs",
        "session/words/found.rs",
    ];
    assert_eq!(found.len(), makers.len(), "{found:?}");
    assert!(
        found
            .iter()
            .zip(makers)
            .all(|(it, file)| it.ends_with(file)),
        "{found:?}"
    );
    let found = files_that_call(&["FilePath::of("]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].ends_with("session/words/found.rs"), "{found:?}");
    // (A `use` line that a sentence says to write is a field of what is worded, and so is a refusal of a path: [`Wording::import`]. One that is made on the spot shows as a `&`.)
    let found = files_that_call(&[".import(&", ".refused_import(&"]);
    assert!(found.is_empty(), "{found:?}");
}

/// What `simp` and `cc` say where the kernel refuses what they built, in the forms that no text is known to draw: typed from the places as they stood before they were converted.
#[test]
fn what_the_kernel_refuses_of_simp_and_cc_says_what_it_said() {
    use super::clauses::KernelsRefusal;
    use super::{NotWritten, NotYet, Outstanding, Quoted, ShownTerm};
    use crate::elab::forms::{cc, simp};
    let words = |tag, said: &str| NotYet::of(tag, said.into());
    let refusal = || {
        Box::new(KernelsRefusal {
            sentence: words(Outstanding::SentenceOfTheKernel, "NO"),
            whose: super::reason::Reason(Vec::new()),
        })
    };
    let said = |matter: Matter| crate::message::Message::of(matter).to_string();
    let round = |gives, binder: Option<(&'static str, bool)>| {
        let entry = |written: &str| simp::Entry {
            written: Quoted::of_the_source(Some(written.into())),
            item: None,
            brought_by: None,
        };
        said(Matter::of_a_tactic(simp::Finding::KernelRefusesARound {
            by: vec![entry("e"), entry("← f")],
            gives,
            refusal: refusal(),
            line: Box::new(simp::RefusedLine {
                beneath: binder.map(|(name, a_dimension)| simp::BinderOfALine {
                    name: NamedItem::as_code_spells_it(name),
                    a_dimension,
                }),
                shown: ShownTerm::NotWritten(NotWritten::APretype),
            }),
        }))
    };
    assert_eq!(
        round(simp::Gives::ALineOfTypes, Some(("i", true))),
        "`simp`: the kernel refuses the line of types that rewriting by `e`, `← f` gives: NO. The line, beneath `(i : 𝕀)`: `(a pretype)`"
    );
    assert_eq!(
        round(simp::Gives::ALineOfTypes, None),
        "`simp`: the kernel refuses the line of types that rewriting by `e`, `← f` gives: NO. The line: `(a pretype)`"
    );
    assert_eq!(
        round(simp::Gives::AFunction, Some(("r", false))),
        "`simp`: the kernel refuses the function, from a proof of what is left to a proof of what stood (or back, for `simp L at h`), that rewriting by `e`, `← f` gives: NO. The function, of `r`: `(a pretype)`"
    );
    for (tried_again, tried) in [
        (cc::TriedAgain::NothingToLeaveOut, ""),
        (
            cc::TriedAgain::NotSinceTheStepsWereSpent,
            ". `cc` did not try again without one of the proof's equations, since this proof alone took the 1,000,000 steps that it has for that",
        ),
    ] {
        assert_eq!(
            said(Matter::of_a_tactic(cc::Finding::ProofIsIllTyped {
                refusal: refusal(),
                tried_again,
                went_by: Box::new(words(Outstanding::HowAProofOfCcWent, "SO")),
            })),
            format!(
                "`cc`: the equations join the two sides, but the proof that is read off is not well typed: NO. The closure goes by how terms are built and by the types that the way down to them tells, and a step may still rewrite what a type beside it depends on{tried}. Leave out what is not needed, or prove the goal by `rw` or by hand. The proof went SO"
            )
        );
    }
}

/// The refusal by which a call of `search`, `cc` or `omega` waits for what it goes by (`elab/forms/mod.rs`), where that is a listed term: no text is known to draw this form, so its words are pinned
/// here, as the place said them before it was converted. (A hypothesis: `tests::search::the_refusal_by_which_a_call_waits_is_data`.)
#[test]
fn a_call_that_waits_for_a_listed_term_says_what_it_said() {
    use crate::elab::error::{ElabError, ElabErrorKind as Kind};
    use crate::elab::forms::{Failure, Finding, GoesBy, TypeOrValue, failure};
    let open = "the type of the listed term `f x` is not yet determined — it mentions ?0";
    let refused = ElabError::new(Kind::CannotInfer, crate::span::Span::new(3, 9), open);
    let told = crate::tactic::At::told_anew(refused, |refusal| Finding::WaitsForWhatItGoesBy {
        tactic: NamedItem::as_code_spells_it("search"),
        goes_by: GoesBy::ListedTerm {
            entry: super::Quoted::of_the_source(Some("f x".into())),
        },
        open_in: TypeOrValue::Type,
        refusal,
    });
    assert_eq!(
        (told.kind.clone(), told.span),
        (Kind::RewriteUndetermined, crate::span::Span::new(3, 9))
    );
    assert_eq!(
        told.message.to_string(),
        format!("`search`: {open}. `search` goes by that, and waits until it is known")
    );
    let by = (told.message.matter().and_then(Matter::by_a_tactic)).expect("a tactic's finding");
    assert_eq!(by.class(), super::Class::NotDeterminedYet);
    let Some(Failure::OfSeveral(Finding::WaitsForWhatItGoesBy { refusal, .. })) = failure(by)
    else {
        panic!("{by:?}")
    };
    assert_eq!(
        (refusal.kind(), &*refusal.message().to_string()),
        (&Kind::CannotInfer, open)
    );
}

/// What is said of a name that is not in scope, where no other test holds the sentence: whole, as `scope.rs` said it before the sentences were made of data. (The old expressions are gone, so
/// nothing else compares these words with anything.)
#[test]
fn what_is_said_of_a_name_that_is_not_in_scope_and_stands_in_no_other_test() {
    use super::scope::{Finding, NotInScope, NotMeantEither, OwnPart, Unbound, WhoseWhere};
    use crate::message::Import;
    let named = NamedItem::as_code_spells_it;
    let said = |name: &'static str, why: Unbound, also: Option<NotMeantEither>| {
        let what = Box::new(NotInScope {
            name: named(name),
            why,
            also,
            option_of: None,
            guess: None,
        });
        crate::message::Message::of(Finding::NotInScope { what }).to_string()
    };
    let in_a_where_block = |whose: WhoseWhere, in_a_pattern: bool| Unbound::InAWhereBlock {
        function: named("f"),
        whose,
        name_part: None,
        in_a_pattern,
    };
    let a_module_has_it = |also: &[&'static str]| Unbound::AModuleHasIt {
        add: Import::of("L.B", "u"),
        group: named("L.B"),
        module: named("L.B"),
        also: also.iter().map(|module| named(module)).collect(),
    };
    let in_its_own = |part: OwnPart| Unbound::InItsOwn {
        owner: named("T"),
        part,
        name_part: None,
    };
    const LIFTED: &str = ": a `where`-bound function is lifted out of the clause as a definition of its own over the clause's variables, so it cannot use `f`. Make the call of `f` in the clause's own right-hand side and pass it to the `where`-bound function as an argument. Pass a function (`λ k. …` round the call) if the `where`-bound function varies an argument of the call, or needs the call in some of its clauses only";
    for (said, wanted) in [
        (
            said(
                "Lem",
                Unbound::TheAxiomModuleHasIt {
                    add: Import::of("Prim.Axiom", "Lem"),
                },
                None,
            ),
            "`Lem` is not in scope: the built-in module `Prim.Axiom` has it but is not open — add `from Prim.Axiom use Lem` at the top of the file".to_string(),
        ),
        (
            said(
                "add",
                Unbound::ANativeModuleHasIt {
                    module: named("Native.Nat"),
                    add: Import::of("Native.Nat", "add"),
                },
                None,
            ),
            "`add` is not in scope: the native extension's module `Native.Nat` has it but is not open — add `from Native.Nat use add` at the top of the file".to_string(),
        ),
        (
            said("f", in_a_where_block(WhoseWhere::ItsOwn, false), None),
            format!("`f` is not in scope inside its own `where` block{LIFTED}"),
        ),
        (
            said(
                "f",
                in_a_where_block(WhoseWhere::OfAFunctionOfItsMutualBlock, false),
                None,
            ),
            format!("`f` is not in scope inside a `where` block of a function of its `mutual` block{LIFTED}"),
        ),
        // (in a pattern nothing is called)
        (
            said("f", in_a_where_block(WhoseWhere::ItsOwn, true), None),
            "`f` is not in scope inside its own `where` block".to_string(),
        ),
        // (the modules that have it beside the first: none, one, two)
        (
            said("u", a_module_has_it(&[]), None),
            "`u` is not in scope: add `from L.B use u`, or add `u` to a list of names from `L.B` that is there (module `L.B`, which a `use` line of this file names, has it, but no line brings it in)".to_string(),
        ),
        (
            said("u", a_module_has_it(&["L.C"]), None),
            "`u` is not in scope: add `from L.B use u`, or add `u` to a list of names from `L.B` that is there (module `L.B` (also `L.C`), which a `use` line of this file names, has it, but no line brings it in)".to_string(),
        ),
        (
            said("u", a_module_has_it(&["L.C", "L.D"]), None),
            "`u` is not in scope: add `from L.B use u`, or add `u` to a list of names from `L.B` that is there (module `L.B` (also `L.C`, `L.D`), which a `use` line of this file names, has it, but no line brings it in)".to_string(),
        ),
        // (each part of its own declaration)
        (
            said("T", in_its_own(OwnPart::Signature), None),
            "`T` is not in scope in its own signature".to_string(),
        ),
        (
            said("T", in_its_own(OwnPart::Header), None),
            "`T` is not in scope in its own header".to_string(),
        ),
        (
            said("T", in_its_own(OwnPart::Type), None),
            "`T` is not in scope in its own type".to_string(),
        ),
        (
            said("T", in_its_own(OwnPart::List), None),
            "`T` is not in scope in its own list".to_string(),
        ),
        (
            said(
                "A",
                Unbound::NothingMoreIsKnown,
                Some(NotMeantEither::AModule { name: named("A") }),
            ),
            "`A` is not in scope. `A` also names a module here, which is not meant either: bring the module in `as` another name".to_string(),
        ),
        (
            said(
                "x",
                Unbound::NothingMoreIsKnown,
                Some(NotMeantEither::Brought {
                    name: named("x"),
                    write: vec![named("M.x"), named("N.x")],
                }),
            ),
            "`x` is not in scope. A `use` line or the prelude also brings a `x`, which is not meant here either: to mean it, write `M.x` or `N.x`".to_string(),
        ),
    ] {
        assert_eq!(said, wanted);
    }
}

/// Clauses of `search`'s refusal whose words no other test holds: their words, as the place said them before it was converted (`elab/forms/simp.rs`, `search_for`). Each stands last in its sentence here, so it
/// ends in no full stop.
#[test]
fn clauses_of_a_search_that_no_other_test_holds_say_what_they_said() {
    use crate::elab::forms::simp::{
        ByOmega, ByTheClosure, Ended, Entry, Finding, Fitting, ForEver, Met, Pass,
        RewritingStopped, Searched, WalkStoppedAt, Wanted,
    };
    let a_type = || super::ShownTerm::NotWritten(super::NotWritten::APretype);
    let entry = |written: &str| Entry {
        written: super::Quoted::of_the_source(Some(written.into())),
        item: None,
        brought_by: None,
    };
    let said_with = |met: Option<Met>, fitting: Vec<Fitting>, pass: Pass| {
        let searched = Box::new(Searched {
            goal: a_type(),
            depth: 5,
            fits: 1000,
            has_a_list: true,
            fitting,
            sought_what_fits: true,
            end_alike: Vec::new(),
            fields_left_unproved: Vec::new(),
            shows_a_call_that_was_read: false,
            lists_a_bare_name: true,
            entered_the_goal: false,
            at_listed_terms: Vec::new(),
            shut: None,
            passes: vec![pass],
        });
        let finding = match met {
            Some(met) => Finding::NoProofWithinItsBounds { met, searched },
            None => Finding::NoProof { searched },
        };
        crate::message::Message::of(Matter::of_a_tactic(finding)).finding()
    };
    let said = |pass: Pass| said_with(Some(Met::OfALaterSearch), Vec::new(), pass);
    let broke_off = || Ended::BrokeOff { after: 1_000_000 };
    let stopped_by = |stopped: RewritingStopped| Pass::Rewriting {
        ended: Ended::FoundNothing,
        equations: vec![entry("p"), entry("← q")],
        more_equations: 0,
        stopped: vec![stopped],
        wanted: Vec::new(),
        more_wanted: 0,
        rewritten_to: None,
    };
    let rewriting = |ended: Ended,
                     more_equations: usize,
                     wanted: Vec<Wanted>,
                     more_wanted: usize| Pass::Rewriting {
        ended,
        equations: vec![entry("p"), entry("← q")],
        more_equations,
        stopped: Vec::new(),
        wanted,
        more_wanted,
        rewritten_to: None,
    };
    let forward = |yielded: usize, ended: Option<Ended>, walk_stopped_at: Option<WalkStoppedAt>| {
        Pass::Forward {
            yielded,
            ended,
            walk_stopped_at,
        }
    };
    let rows = [
        (
            forward(3, Some(broke_off()), None),
            "A search with what the listed lemmas of one premise yield broke off: it may take 1000000 steps. Apply the lemma that is meant by hand",
        ),
        (
            forward(64, Some(Ended::FoundNothing), Some(WalkStoppedAt::Count)),
            "The listed lemmas of one premise yield more than was tried: list fewer such lemmas, or apply the one that is meant by hand",
        ),
        (
            forward(0, None, Some(WalkStoppedAt::Steps)),
            "Running the listed lemmas of one premise forward broke off, so what they yield was not all tried: list fewer such lemmas, or apply the one that is meant by hand",
        ),
        (
            Pass::AFactLeftOut { lemma: entry("p") },
            "A fact that `p` yields, and maybe others, was left out: looking at it took over 50000 steps. If it is wanted, write the lemma, applied to its arguments, in the call's list",
        ),
        (
            Pass::EveryPremise { ended: broke_off() },
            "The search in which each premise that shows an argument which the goal does not show is looked to in its turn broke off: it may take 1000000 steps. Give that argument by hand",
        ),
        (
            Pass::Congruence { ended: broke_off() },
            "The last search, in which a path between two applications of one constructor is proved by its arguments' paths, broke off: it may take 1000000 steps. Prove the arguments' paths by hand",
        ),
        (
            rewriting(broke_off(), 0, Vec::new(), 0),
            "The last search, in which a goal that nothing else proves is rewritten by the list's equations, broke off: it may take 1000000 steps. Rewrite by hand, with `rw` or `simp`",
        ),
        (
            rewriting(
                Ended::FoundNothing,
                3,
                vec![Wanted {
                    equation: entry("p"),
                    fits_a_part_of: Some(a_type()),
                    premise: a_type(),
                }],
                2,
            ),
            "`p` fits a part of `(a pretype)`, which the search came to, and was not applied there: no proof was found of its premise `(a pretype)`. So it is with 2 more premises",
        ),
        // (The words of the rows from here on, and of those below, are copied from the expressions that said them before, as those stood in the commit before they were deleted. Texts draw most of these clauses; no test
        // held their words.)
        (
            Pass::UnderBinders { ended: broke_off() },
            "A last search, which reads what stands under binders too, broke off: it may take 1000000 steps. List the lemma that is meant with its arguments, or apply it by hand",
        ),
        (
            Pass::BuildingRecords { ended: broke_off() },
            "So much for the searches that build no record. The last search, which proves a record or a pair by its fields, broke off: it may take 1000000 steps. Write the record or the pair yourself, with `search` at its fields",
        ),
        (
            stopped_by(RewritingStopped::AfterItsRounds { rounds: 64 }),
            "In the search that rewrites, the rewriting of a goal was given up after 64 rounds, and that goal was left as it stood. Rewrite it by hand, with `rw` or `simp`",
        ),
        (
            stopped_by(RewritingStopped::WouldNeverEnd {
                why: ForEver::ComputesBack { entry: entry("p") },
            }),
            "In the search that rewrites, a goal was left as it stood, because to rewrite it, as `simp` does, would never end. `simp` came back to a goal that it had already rewritten: what `p` rewrites a term to computes back to that term, so `simp` would apply it for ever. Take it out of the list; if the proof needs it, apply it by hand",
        ),
    ];
    for (pass, told) in rows {
        assert_eq!(
            said(pass),
            format!(
                "`search`: no proof of `(a pretype)` was found. Not every way was tried. No hypothesis and no lemma of the list was found to fit the goal as it stands. {told}"
            )
        );
    }
    // Where no search has broken off, and every way was tried.
    let not_looked_into = crate::elab::forms::fields::NotLookedInto {
        bound: None,
        above_type_0: None,
        sealed: Vec::new(),
        and_more_sealed: false,
    };
    let rows = [
        (
            Vec::new(),
            Pass::WithFields {
                tried: 3,
                broke_off_after: Some(1_000_000),
                a_function: None,
                not_looked_into,
            },
            "No hypothesis and no lemma of the list was found to fit the goal as it stands. So much for the search without the fields of the hypotheses and of the listed terms that are records. The search with them broke off: it may take 1000000 steps, and to see what a field says, or to hold it against a goal, may take much computing. List the field that is meant, or apply it by hand",
        ),
        // (the search with the constructors' congruences says nothing where it finds nothing)
        (
            vec![Fitting::TheConstructorsCongruence],
            Pass::Congruence {
                ended: Ended::FoundNothing,
            },
            "These fit the goal, but a premise of each was left unproved: `the constructor's congruence`",
        ),
        (
            Vec::new(),
            Pass::Closure {
                came_to: ByTheClosure::NoProofIsWellTyped,
            },
            "No hypothesis and no lemma of the list was found to fit the goal as it stands. Congruence closure joins the goal's two sides, but no proof that it gives is well typed: `cc` in place of `search` may prove the goal, and otherwise tells more",
        ),
        (
            Vec::new(),
            Pass::Omega {
                came_to: ByOmega::GivenUp { after: 3_000_000 },
            },
            "No hypothesis and no lemma of the list was found to fit the goal as it stands. `omega` was tried too, since the list holds its set, and was given up after 3000000 steps, which is what `search` gives it. Written in place of `search`, `omega` may take all the steps that a call may take",
        ),
    ];
    for (fitting, pass, told) in rows {
        assert_eq!(
            said_with(None, fitting, pass),
            format!(
                "`search`: no proof of `(a pretype)` was found. A deeper search would find nothing either. {told}"
            )
        );
    }
}

/// Clauses of `omega`'s refusals whose words no other test holds. The sentences are copied from the expressions that said them before (`elab/forms/omega.rs`, `refusal`), as those stood in the commit before they were
/// deleted. (Texts draw most of these clauses. One is drawn by no text that is known, and so was never held to those expressions but here: the share that `search` gives.)
#[test]
fn clauses_of_omega_that_no_other_test_holds_say_what_they_said() {
    use crate::elab::forms::omega::{AtomAt, Bound, Finding, PartOfTheGoal, Reading, WayStep};
    let a_type = || super::ShownTerm::NotWritten(super::NotWritten::APretype);
    let said =
        |finding: Finding| crate::message::Message::of(Matter::of_a_tactic(finding)).to_string();
    // the bounds of the reading, at what they stand at
    for (met, told) in [
        (
            Bound::Atoms { most: 64 },
            "more than 64 atoms (an atom is a term that it does not look into: a variable, a call, a product of two unknowns)",
        ),
        (
            Bound::Facts { most: 128 },
            "more than 128 facts about numbers",
        ),
        (
            Bound::Splits { most: 24 },
            "more than 24 case splits in the goal (each `-`, `pred`, `min` and `max` makes one)",
        ),
        (
            Bound::Cases { most: 128 },
            "more than 128 cases that still had to be split (each `-`, `pred`, `min`, `max` and `≢` splits, and the cases multiply)",
        ),
        (
            Bound::Share { most: 3_000_000 },
            "the end of the 3000000 steps that `search` gives it",
        ),
    ] {
        let finding = Finding::ReadingStopped {
            met,
            part: None,
            turned: None,
        };
        assert_eq!(
            said(finding),
            format!(
                "`omega` stopped at a bound of its own, having met {told}. Prove a part of the goal as a lemma of its own, with fewer hypotheses in reach"
            )
        );
    }
    let in_a_part = Finding::ReadingStopped {
        met: Bound::Facts { most: 128 },
        part: Some(Box::new(PartOfTheGoal {
            way: vec![WayStep::Field {
                name: NamedItem::made(None, None, "fits".into(), false),
            }],
            shown: a_type(),
            statement: 2,
            statements: 2,
            under_a_binder: false,
        })),
        turned: None,
    };
    assert_eq!(
        said(in_a_part),
        "`omega` stopped at a bound of its own in the part `.fits` of the goal, having met more than 128 facts about numbers. Prove a part of the goal as a lemma of its own, with fewer hypotheses in reach. That part is `(a pretype)` (what `p.fits` proves if `p` proves the goal)"
    );
    // what was read
    let plain = || Reading {
        part: None,
        turned: None,
        hypotheses_read: 3,
        from_fields: None,
        splits: 0,
        apart: 0,
        untried: 0,
        unread: 0,
        beyond: 0,
        fields: None,
        multiplying_stopped_at: None,
        a_product_was_left_past: None,
        splitting_stopped_at: None,
        at_atoms: None,
    };
    // (what came from fields, with the singular)
    let of_one = Box::new(Reading {
        hypotheses_read: 1,
        from_fields: Some(1),
        fields: Some(crate::elab::forms::fields::NotLookedInto {
            bound: None,
            above_type_0: None,
            sealed: Vec::new(),
            and_more_sealed: false,
        }),
        ..plain()
    });
    assert_eq!(
        said(Finding::SolvingStopped {
            most: 9,
            read: of_one
        }),
        "`omega` stopped at a bound of its own: to decide whether all that it read can hold while the goal fails took more than 9 steps. It read 1 hypothesis about numbers, 1 of them from the fields of hypotheses that are records. Prove a part of the goal as a lemma of its own, with fewer hypotheses in reach"
    );
    let read = Box::new(Reading {
        apart: 2,
        beyond: 2,
        multiplying_stopped_at: Some(64),
        ..plain()
    });
    assert_eq!(
        said(Finding::SolvingStopped { most: 9, read }),
        "`omega` stopped at a bound of its own: to decide whether all that it read can hold while the goal fails took more than 9 steps. It read 3 hypotheses about numbers. 2 of them have no atom in common with the goal, directly or through others, and are not absurd by themselves. It left out 2 in which it met a bound of its own. In all that, each product of two unknowns counted as an unknown of its own. `omega` also tried with the products multiplied out, and stopped at a bound of its own: each monomial is then an atom, and it takes at most 64 atoms. Prove the equation between the products as a lemma of its own, or hand it over in the list. Prove a part of the goal as a lemma of its own, with fewer hypotheses in reach"
    );
    // (where the walk over the fields met its bound)
    let cut = Box::new(Reading {
        fields: Some(crate::elab::forms::fields::NotLookedInto {
            bound: Some(crate::elab::forms::fields::CutAt::Steps { most: 9 }),
            above_type_0: None,
            sealed: Vec::new(),
            and_more_sealed: false,
        }),
        ..plain()
    });
    assert!(
        said(Finding::SolvingStopped { most: 9, read: cut }).ends_with(
            "; `grind` with the same list opens more records, and may find the fact by itself"
        )
    );
    // (a part of the goal that a listed rule has turned into something else)
    let of_a_part = Box::new(Reading {
        part: Some(PartOfTheGoal {
            way: vec![WayStep::Field {
                name: NamedItem::made(None, None, "fits".into(), false),
            }],
            shown: a_type(),
            statement: 2,
            statements: 2,
            under_a_binder: false,
        }),
        turned: Some(a_type()),
        ..plain()
    });
    assert_eq!(
        said(Finding::SolvingStopped {
            most: 9,
            read: of_a_part
        }),
        "`omega` stopped at a bound of its own in the part `.fits` of the goal: to decide whether all that it read can hold while the goal fails took more than 9 steps. By \"the goal\" is meant `(a pretype)`, from which a listed rule or a hypothesis proves that part (what `p.fits` proves if `p` proves the goal). It read 3 hypotheses about numbers. That part is statement 2 of the 2 that the whole goal comes to; those before it are proved. Prove a part of the goal as a lemma of its own, with fewer hypotheses in reach"
    );
    // the values at which the goal fails, of more atoms than are shown: all at 0; and more than are shown not at 0
    assert_eq!(
        said(Finding::GoalDoesNotFollow {
            fails_at: Vec::new(),
            atoms: 9,
            at_zero: 9,
            closed: None,
            untied: None,
            read: Box::new(plain()),
        }),
        "`omega`: the goal does not follow from what it read. All of that holds, and the goal fails, at 0 for every atom. It read 3 hypotheses about numbers. A fact that it needs may stand in no hypothesis: hand it over in the list, `omega h`; `grind` with the same list may prove it: it also splits on the premise of a hypothesis, opens more records and compares products by their factors"
    );
    assert_eq!(
        said(Finding::GoalDoesNotFollow {
            fails_at: (1..=8)
                .map(|value| AtomAt {
                    atom: a_type(),
                    value,
                })
                .collect(),
            atoms: 12,
            at_zero: 3,
            closed: None,
            untied: None,
            read: Box::new(plain()),
        }),
        "`omega`: the goal does not follow from what it read. All of that holds, and the goal fails, at `(a pretype)` = 1, `(a pretype)` = 2, `(a pretype)` = 3, `(a pretype)` = 4, `(a pretype)` = 5, `(a pretype)` = 6, `(a pretype)` = 7, `(a pretype)` = 8, and others: 4 in all, 3 of them at 0. It read 3 hypotheses about numbers. A fact that it needs may stand in no hypothesis: hand it over in the list, `omega h`; `grind` with the same list may prove it: it also splits on the premise of a hypothesis, opens more records and compares products by their factors"
    );
}

/// The findings that no text is known to reach: their words, as the places said them before they were converted.
#[test]
fn the_findings_that_no_text_is_known_to_reach_say_what_their_places_said() {
    use super::clauses::BinderSort;
    use super::constructor_of_wrong_type::{EndsIn, Owners};
    use super::reason::Reason;
    use super::{
        cannot_infer, constructor_of_wrong_type, expected_function_type, implicit_required,
        not_yet_supported, rewrite_needs_path, type_mismatch,
    };
    let name = |spelled: &str| NamedItem::made(None, None, spelled.into(), false);
    let a_type = || super::ShownTerm::NotWritten(super::NotWritten::APretype);
    let said = |matter: Matter| crate::message::Message::of(matter).to_string();
    use super::type_mismatch::NoDimension;
    let no_dimension = |found| type_mismatch::Finding::DimensionExpected { found }.into();
    let rows: [(Matter, &str); 14] = [
        (
            implicit_required::Finding::ImplicitArgumentOfABinderSort {
                binder: name("i"),
                head: name("f"),
                is: BinderSort::Interval,
            }
            .into(),
            "the implicit argument `{i}` of `f` is a dimension, cofibration or proof, which is never inferred; write it as `{i = …}`",
        ),
        (
            expected_function_type::Finding::DeclaredImplicitAtNoFunctionType {
                head: Box::new(name("f")),
                implicit: Box::new(name("A")),
                actual: a_type(),
                reason: Reason(Vec::new()),
            }
            .into(),
            "`f`'s declared type has an implicit argument `{A}` at this position, but after the arguments before it `f`'s type is `(a pretype)`, not a function type",
        ),
        (
            no_dimension(NoDimension::NoOperand),
            "a dimension is expected here",
        ),
        (
            no_dimension(NoDimension::Number {
                digit: super::Quoted::of_the_source(Some("1".into())),
            }),
            "a dimension (an end of the interval or an interval variable) is expected here, and this `1` is a number",
        ),
        (
            cannot_infer::Finding::TacticAsATerm { tactic: name("rw") }.into(),
            "`rw` is a tactic, not a term: it cannot be named by itself, passed or applied in part",
        ),
        (
            cannot_infer::Finding::DimensionWhereATermIsRead.into(),
            "a dimension stands only where a dimension is expected",
        ),
        (
            constructor_of_wrong_type::Finding::OfAnotherDataType {
                constructor: Box::new(name("yes")),
                of: Owners(vec![name("M.Dec"), name("N.Dec")]),
                of_the_same_spelling: true,
                expected: a_type(),
                ends_in: Some(Box::new(EndsIn {
                    data_type: None,
                    refl_at_a_path: false,
                })),
                reason: Reason(Vec::new()),
            }
            .into(),
            "`yes` is not a constructor of the data type that the expected type `(a pretype)` ends in — the `yes` in scope at this point is the constructor of `M.Dec` / `N.Dec`, a DIFFERENT data type of the same spelling; bring the intended type's constructors into scope (`from M use …, yes`) or qualify them",
        ),
        (
            rewrite_needs_path::Finding::BackOutsideAList.into(),
            "`←` stands only before an equation in the list of `rw`, as in `rw (e₁, ← e₂) t`",
        ),
        (
            rewrite_needs_path::Finding::NameOfASetAsATerm.into(),
            "a set's name stands only in the list of a tactic's call: it is no term",
        ),
        (
            type_mismatch::Finding::PlainConstructorBuildsAnotherType {
                expected: a_type(),
                actual: a_type(),
                reason: Reason(Vec::new()),
            }
            .into(),
            "this constructor builds a `(a pretype)`, but the expected type is `(a pretype)` (the two cannot be made equal: their universes differ)",
        ),
        (
            cannot_infer::Finding::BlankForABinderSort {
                wanted: BinderSort::Proofs,
            }
            .into(),
            "`_` cannot stand for a dimension, a cofibration or a proof, which are never inferred; write it",
        ),
        (
            cannot_infer::Finding::TypeDependsOnTheTermItself.into(),
            "the rest of the application made the type of this term depend on the term itself; write out, by name, the implicit argument that gives this term its type",
        ),
        (
            not_yet_supported::Finding::MentionsAnArgumentNotShared {
                argument: name("n"),
            }
            .into(),
            "antt put off the check of this term, and the term mentions `n`, which antt could not keep within reach meanwhile",
        ),
        (
            type_mismatch::Finding::ConstructorBuildsAnotherType {
                constructor: Box::new(name("c")),
                builds: Box::new(name("D")),
                expected: a_type(),
                reason: Reason(Vec::new()),
            }
            .into(),
            "constructor `c` builds a `D`, but the expected type is `(a pretype)`",
        ),
    ];
    for (matter, words) in rows {
        assert_eq!(said(matter), words);
    }
}

/// The findings of `session.rs` itself that no text is known to reach: their words, as the places said them before they were converted. Five say that code of antt's has broken a promise
/// to other code of antt's. The two on the mark `unfoldable` are for a group that a host builds: a text is told so by the scope checker, at the word, in words of its own.
/// The one on an elaboration that stopped on an internal check is reached only through a bug of antt's.
#[test]
fn the_findings_of_the_session_that_no_text_is_known_to_reach_say_what_their_places_said() {
    use super::{Outstanding, internal, scope};
    let name = |spelled: &str| NamedItem::made(None, None, spelled.into(), false);
    let said = |matter: Matter| crate::message::Message::of(matter).to_string();
    let quoted = |tag, words: &str| Box::new(super::NotYet::of(tag, words.to_string().into()));
    let rows: [(Matter, &str); 5] = [
        (
            internal::Finding::DerivedDefinitionRejectedByTheKernel {
                definition: Box::new(name("T.rec")),
                sentence: quoted(Outstanding::SentenceOfTheKernel, "k"),
            }
            .into(),
            "internal error: the derived definition `T.rec` was rejected by the kernel: k; the type and its constructors are admitted, but nothing is derived for it; please report this",
        ),
        (
            scope::Finding::MarkedUnfoldableAndUnfoldsAlready {
                definition: name("f"),
            }
            .into(),
            "`f` is marked `unfoldable`, and it unfolds everywhere already: it is not abstract and unfolds nothing itself. Take the mark away, or make it abstract",
        ),
        (
            scope::Finding::MutualBlockMarkedUnfoldableAndUnfoldsAlready.into(),
            "this `mutual` block is marked `unfoldable`, and it unfolds everywhere already: it is not abstract and unfolds nothing itself. Take the mark away, or make it abstract",
        ),
        (
            internal::Finding::ElaborationStoppedOnAnInternalCheck {
                what: quoted(Outstanding::WhatAnInternalCheckSaid, "w"),
                at: None,
            }
            .into(),
            "internal error in antt: an internal check of antt's failed while this was being elaborated (w); antt is at fault, not the file. Nothing of it is admitted (for the first declaration of a `mutual` block: nothing of the block; an `open` admits nothing anyway), and the rest of the file is checked; please report this with the file",
        ),
        (
            internal::Finding::StatedImportNeitherLoadedNorRefused {
                refused: Box::new(crate::message::ImportRefused::new(
                    "l.A",
                    Some("l.B"),
                    crate::message::WhyNot::whole("w"),
                )),
            }
            .into(),
            "module `l.A`: w",
        ),
    ];
    for (matter, words) in rows {
        assert_eq!(said(matter), words);
    }
}

/// What is refused of the definitions that antt generates, for no fault of antt's: each sentence whole, with what was said standing as `k`. (`tests/matter_session.rs` draws them by texts, and holds each up to what the kernel said, which moves with where a limit falls.)
#[test]
fn the_refusals_of_what_antt_generates_say_what_their_places_said() {
    use super::{Outstanding, kernel_rejected};
    use crate::elab::error::Limit;
    let name = |spelled: &str| Box::new(NamedItem::made(None, None, spelled.into(), false));
    let said = |matter: Matter| crate::message::Message::of(matter).to_string();
    let sentence = || {
        Box::new(super::NotYet::of(
            Outstanding::SentenceOfTheKernel,
            "k".to_string().into(),
        ))
    };
    let derived = "the definition `T.rec` generated from this declaration was refused — the type and its constructors are admitted, but nothing is derived for it (no congruences, `NoConfusion` or `Below`), so matches that need injectivity or disjointness of its constructors, and structural calls more than one constructor deep, will not elaborate: k";
    let rows: [(Matter, &str); 2] = [
        (
            kernel_rejected::Finding::DerivedDefinitionMetALimit {
                definition: name("T.rec"),
                limit: Some(Limit::Steps),
                sentence: sentence(),
            }
            .into(),
            derived,
        ),
        (
            kernel_rejected::Finding::DerivedDefinitionAtTooLargeALevel {
                definition: name("T.rec"),
                sentence: sentence(),
            }
            .into(),
            derived,
        ),
    ];
    for (matter, words) in rows {
        assert_eq!(said(matter), words);
    }
}

/// Why a name is refused: every form, by a value made by hand, and its sentence whole, as `names.rs`, `token::bad_part_message` and `plugin::Scope` made it before it was data. (Most are told to a
/// host's Rust code, and no text draws them. `tests/names.rs` draws many by calls.)
#[test]
fn why_a_name_is_refused_says_what_its_places_said() {
    use super::names::{FaultOfAnAnchor, GivenAsAnAnchor, ReadAlone, WhyNoName};
    use crate::span::Span;
    use crate::token::Rw;
    let q = |text: &str| super::Quoted::of_the_source(Some(text.into()));
    let lexers = crate::elab::error::ElabError::from(
        crate::token::lex("\"a").expect_err("a text that is not closed"),
    );
    let lexers_words = lexers.message.finding();
    let rows: Vec<(WhyNoName, String)> = vec![
        (
            WhyNoName::AnchorIsNoPlace { name: q("x"), anchor: GivenAsAnAnchor::Ticket { number: 7 }, fault: FaultOfAnAnchor::NoTicketOfTheTable },
            "the anchor of the name `x`, ticket 7, is none that the table has given out: a bug in the front end".into(),
        ),
        (
            WhyNoName::AnchorIsNoPlace { name: q("x"), anchor: GivenAsAnAnchor::Bytes { start: 1, end: 2 }, fault: FaultOfAnAnchor::NotBetweenCharacters },
            "the anchor of the name `x`, bytes 1..2, does not start and end between characters: a bug in the front end".into(),
        ),
        (
            WhyNoName::AnchorIsNoPlace { name: q("x"), anchor: GivenAsAnAnchor::Bytes { start: 8, end: 9 }, fault: FaultOfAnAnchor::OutsideTheText { bytes: 5 } },
            "the anchor of the name `x`, bytes 8..9, lies outside the source text of 5 bytes: a bug in the front end".into(),
        ),
        (
            WhyNoName::AtomOfAnOperatorIsNoName { atom: q("in"), operator: q("_in_"), read_alone_as: ReadAlone::ReservedWord { word: Rw::In } },
            "`in` cannot be an atom of the operator `_in_`: it is a reserved word; choose another atom".into(),
        ),
        (
            WhyNoName::CanonicalSpellingWouldHoldNoName { spelling: q("◌0"), atom: q("0"), read_alone_as: ReadAlone::Numeral },
            "`◌0` is no name: it would hold `0`, which is a numeral".into(),
        ),
        (
            WhyNoName::CanonicalSpellingWouldHoldNoName { spelling: q("◌×◌"), atom: q("×"), read_alone_as: ReadAlone::ReservedWord { word: Rw::Times } },
            "`◌×◌` is no name: it would hold `×`, which is built in and needs no import".into(),
        ),
        (WhyNoName::Empty, "a name cannot be empty".into()),
        (
            WhyNoName::HandedOverEscaped { text: q("«in»") },
            "`«in»` is a name as antt's text writes it, escaped: hand over the name itself, without the `«` and `»`".into(),
        ),
        (
            WhyNoName::HoldsAMarkOfTheEscape { characters: q("a«b") },
            "`a«b` holds a `«`, a `»` or a `◌`: an atom is handed over as its characters, and no atom holds one of those".into(),
        ),
        (
            WhyNoName::HolesAndPartsDoNotAlternate { name: q("a__b") },
            "`a__b` is not a usable name: in an operator name holes `◌` and name parts alternate".into(),
        ),
        (
            WhyNoName::MadeOtherwiseBefore { before: q("max_len"), now: q("max_len") },
            "the name at this place was made as `max_len` before, and now as `max_len`: one place has one name".into(),
        ),
        (
            WhyNoName::MoreThanOneWord { text: q("a b") },
            "`a b` is not exactly one name in antt: antt reads more than one word there".into(),
        ),
        (
            WhyNoName::NoCanonicalSpelling { spelling: q("_"), why: crate::names::held(Box::new(WhyNoName::Underscore)) },
            "`_` is no name's canonical spelling: `_` is not a name in antt: it marks a binder that has no name".into(),
        ),
        (
            WhyNoName::NotLexed { text: q("\"a"), refused: super::HeldMessage::of(lexers.kind.clone(), lexers_words.clone().into()) },
            format!("`\"a` is not a name in antt: {lexers_words}"),
        ),
        (
            WhyNoName::NothingButSpaceOrAComment { text: q("-- c") },
            "`-- c` is not a name in antt: antt reads nothing there but space or a comment (`--` begins one)".into(),
        ),
        (
            WhyNoName::OutsideTheUseInHand { start: 1, end: 2, use_start: 10, use_end: 20 },
            "bytes 1..2 lie outside the use of syntax that the plug-in was called for, bytes 10..20, and a plug-in reads and names nothing there".into(),
        ),
        (
            WhyNoName::PartIsNoName { name: q("count◌0"), part: q("0"), read_alone_as: ReadAlone::Numeral },
            "the name `count◌0` has the part `0`, which is a numeral; in a name `◌` marks an argument place and each part between those places must itself be a name: rename it".into(),
        ),
        (
            WhyNoName::PiecesDoNotAlternate { spelled: q("__") },
            "the pieces spell `__`: in a name that is made of pieces, holes and atoms alternate, with at least one of each; a name with no hole is one atom (`Name::atom`)".into(),
        ),
        (
            WhyNoName::PlaceHoldsOtherText { name: q("x"), there: q("y") },
            "the source text at the place given for `x` reads `y`: a name's place must hold the name's characters, with or without `«` and `»` around an atom (a bug in the front end)".into(),
        ),
        (
            WhyNoName::PlaceIsNoPieceOfTheText { name: q("x"), start: 3, end: 9 },
            "the place given for `x`, bytes 3..9, is not a piece of the source text that starts and ends between characters (a bug in the front end)".into(),
        ),
        (
            WhyNoName::ReadAs { text: q("12"), token: super::parse::Token::Numeral { text: q("12") } },
            "`12` cannot be a name in antt: antt reads it as numeral `12`".into(),
        ),
        (
            WhyNoName::ReservedWord { text: q("deriving"), word: Rw::Deriving },
            "`deriving` cannot be a name in antt: it is a reserved word".into(),
        ),
        (
            WhyNoName::SpaceOrACommentAround { text: q(" a") },
            "` a` is not exactly one name in antt: there is a space or a comment around the name".into(),
        ),
        (WhyNoName::Underscore, "`_` is not a name in antt: it marks a binder that has no name".into()),
        (
            WhyNoName::WrittenOtherwiseInAText { text: q("in"), written: q("«in»") },
            "`in` is not a name as antt's text writes one: there it is written `«in»`; for the atom of these characters, `Name::atom`".into(),
        ),
    ];
    for (why, words) in rows {
        let refused = crate::names::NotAName { why: Box::new(why) };
        assert_eq!(refused.to_string(), words);
        // (and so says the error that a front end makes of it)
        let passed_on = crate::plugin::Refusal::from(refused.at(Span::new(0, 0)));
        assert_eq!(passed_on.message.to_string(), words);
        assert_eq!(
            passed_on.message.matter().map(|found| found.code()),
            Some("name-refused")
        );
        // (No form hands the report a place to look up in the text: what is refused for being no place is given in numbers, and the lexer's refusal, whose places are places of the
        // string that was handed over, is held in words alone.)
        let mut o = serde_json::json!({});
        crate::report::matter_json(&mut o, &passed_on.message, &|at| {
            panic!("the report is handed {at:?} to look up: {words}")
        });
    }
    // (as the report writes one)
    let read_as = crate::message::Message::of(super::scope::Finding::NameRefused {
        why: Box::new(WhyNoName::ReadAs {
            text: q("12"),
            token: super::parse::Token::Numeral { text: q("12") },
        }),
    });
    let mut o = serde_json::json!({});
    crate::report::matter_json(&mut o, &read_as, &|_| serde_json::Value::Null);
    assert_eq!(
        o["matter"],
        serde_json::json!({"code": "name-refused", "why": {"form": "read-as", "text": "12", "token": {"form": "numeral", "text": "12"}}})
    );
    // what a word is read as by itself: each form
    for (read, words) in [
        (ReadAlone::Hole, "a hole"),
        (ReadAlone::MalformedNumeral, "a malformed numeral"),
        (ReadAlone::Numeral, "a numeral"),
        (ReadAlone::StartOfAComment, "the start of a comment"),
        (ReadAlone::ReservedWord { word: Rw::In }, "a reserved word"),
        (
            ReadAlone::ReservedWord { word: Rw::Do },
            "a reserved word (it opens a `do` block)",
        ),
        (
            ReadAlone::ReservedWord { word: Rw::Unfold },
            "a reserved word (it opens the form `unfold f in e`)",
        ),
        (
            ReadAlone::ReservedWord { word: Rw::Ruleset },
            "a reserved word (it declares a named list of lemmas)",
        ),
        (
            ReadAlone::ReservedWord { word: Rw::Package },
            "a reserved word (it stands only before a module's whole path, `package.lib.M.x`, and there it stands for the libraries themselves)",
        ),
    ] {
        assert_eq!(Wording::of_a_clause_alone(&read), words);
    }
}

/// What antt tells a front end of the front end's own call, and two things of its kin: each sentence whole, as `plugin.rs`, `session/entry.rs` and `names::no_level_name` made it before it was data. (`tests/plugin.rs` draws the first
/// three by plug-ins that misbehave.)
#[test]
fn what_antt_tells_a_plugin_of_its_call_says_what_its_places_said() {
    use super::scope::Finding;
    let toy = || {
        Box::new(NamedItem::made(
            None,
            None,
            "the toy of antt's tests, version 1".into(),
            false,
        ))
    };
    let module = Box::new(super::NamedModule(NamedItem::made(
        Some("Toy.M"),
        None,
        "Toy.M".into(),
        false,
    )));
    for (finding, said) in [
        (
            Finding::OutsideTheUseInHand {
                start: 1,
                end: 2,
                use_start: 10,
                use_end: 20,
            },
            "bytes 1..2 lie outside the use of syntax that the plug-in was called for, bytes 10..20, and a plug-in reads and names nothing there",
        ),
        (
            Finding::NoPlaceToReadATerm {
                start: 57,
                end: 61,
                of_a_module_that_is_built: false,
            },
            "bytes 57..61 are not a range of the text that starts and ends between characters, and antt was asked to read a term there",
        ),
        (
            Finding::NoPlaceToReadATerm {
                start: 57,
                end: 61,
                of_a_module_that_is_built: true,
            },
            "bytes 57..61 are not a range of the text that starts and ends between characters, and antt was asked to read a term there (a bug in the front end)",
        ),
        (
            Finding::AskedToReadFromNoPlaceInTheBody { from: 3 },
            "asked antt to read from byte 3, which is no place in the body",
        ),
        (
            Finding::TermIntoAGroupOfAnotherEntry,
            "antt was asked to read a term into a group that a builder of another entry made, where the ids that it writes would be read as that entry's (a bug in the front end)",
        ),
        (
            Finding::ScopeOpensWhatNoOpenHasShown,
            "the front end's scope opens a value that no `open` submitted to this entry has shown to be of that record: submit the `open` first, as a group (`Group::open_record`), with a bare definition as its value (a bug in the front end)",
        ),
        (
            Finding::CommentThatNoPrintCouldHold {
                why: Box::new(super::NotYet::of(
                    super::Outstanding::WhatAnttTextSays,
                    "tab character (U+0009): write spaces".to_string().into(),
                )),
            },
            "no print could be read with this comment in it: tab character (U+0009): write spaces",
        ),
        (
            Finding::PlugInSwappedTheGroup { plugin: toy() },
            "the plug-in put another group in the place of the one that antt lent it, and then asked antt to read a term: a bug in the plug-in (the toy of antt's tests, version 1), not in this text",
        ),
        (
            Finding::MoreThanNumbersOnAHostsLine,
            "this import line can give a module only numbers, as levels, as in `from a.b {0, 1} use c`",
        ),
        (
            Finding::GlobWithAnAlias,
            "a glob brings each name under its own spelling, so it takes no `as`",
        ),
        (
            Finding::PlugInDoesNotFill {
                module,
                plugin: toy(),
            },
            "the plug-in says that it fills module `Toy.M` with groups, and does not implement `Plugin::fill`: a bug in the plug-in (the toy of antt's tests, version 1)",
        ),
        (
            Finding::SignOfLevelsAsALevelParameter {
                name: super::Quoted::of_the_source(Some("⊔".into())),
            },
            "`⊔` cannot be the name of a level parameter, escaped or not: it is a sign of level expressions (`ℓ + 1`, `ℓ ⊔ ℓ'`, `h ≥ ℓ`); choose another",
        ),
    ] {
        assert_eq!(crate::message::Message::of(finding).to_string(), said);
    }
}

/// Why a file is no module of a library: the words, whole, as `session::resolver_under` made them before they were data, and what a host's own resolver says. (`tests/matter_session.rs` draws
/// the six, and holds their data.)
#[test]
fn why_a_file_is_no_module_says_what_it_said() {
    use super::{FilePath, NamedModule, Outstanding, no_module};
    let name = |spelled: &str| Box::new(NamedItem::made(None, None, spelled.into(), false));
    let module = |spelled: &str| Box::new(NamedModule(*name(spelled)));
    let file = || Box::new(FilePath::of(std::path::Path::new("p/src/A.antt")));
    let quoted = |tag| Box::new(super::NotYet::of(tag, "w".to_string().into()));
    let rows: [(no_module::Finding, &str); 7] = [
        (
            no_module::Finding::HostSaysThatTheFileIsNoModule {
                file: file(),
                why: quoted(Outstanding::WhyAHostSaysThatATextIsNoModule),
            },
            "w",
        ),
        (
            no_module::Finding::FileInNoLibraryOfItsProject {
                file: file(),
                project_file: Box::new(FilePath::of(std::path::Path::new("p/antt-project.json"))),
                libraries: vec![*name("l")],
            },
            "p/src/A.antt is governed by the project file p/antt-project.json but lies in none of its libraries' `src/` directories, so it is no module of theirs: move it under one of them, or name its folder under `src` in its library's project file (antt's docs/packaging.md §2.2)",
        ),
        (
            no_module::Finding::NoModLinesLeadToTheFile {
                file: file(),
                library: name("l"),
                module: module("l.A"),
                why: quoted(Outstanding::WhyOfTheLoader),
            },
            "p/src/A.antt: w",
        ),
        (
            no_module::Finding::NoProjectFile { file: file() },
            "p/src/A.antt has no project file, and antt checks a file only as a module of a library. For a scratch file: call it `Lib.antt`, which makes it the root module of a library, and put a project file beside it that holds {\"name\": \"scratch\", \"src\": \".\"} (antt's docs/packaging.md §2.2). For a file of a library whose `src` lies outside its project's folder: run antt from inside that folder. (No `antt-project.json` stands in the file's folder or in any folder above it, and the nearest one in or above the working directory, if there is one, has no library whose `src` holds the file.)",
        ),
        (
            no_module::Finding::PathIsNoModuleName {
                file: file(),
                library: name("l"),
            },
            "p/src/A.antt lies under library `l`'s `src/`, but its path there is no module name: each folder's name, and the file's before `.antt`, is one segment of the name, and a segment is not empty and holds no `.`; rename it",
        ),
        (
            no_module::Finding::ProjectFileCannotBeUsed {
                file: file(),
                why: quoted(Outstanding::WhyAProjectFileCannotBeUsed),
            },
            "p/src/A.antt was not checked: w",
        ),
        (
            no_module::Finding::UnusableModuleName {
                file: file(),
                library: name("l"),
                module: module("Prim"),
                why: quoted(Outstanding::WhyAModuleNameIsNotUsable),
            },
            "this file lies under library `l`'s `src/` as module `Prim`, which is not a usable module name — w; rename or move the file",
        ),
    ];
    for (finding, words) in rows {
        assert_eq!(crate::message::Message::of(finding).to_string(), words);
    }
}

/// What stops a module: the words, whole, as the places said them before they were converted. Tests draw most of these (`tests/carried.rs`, `below.rs`, `modules.rs`, `faults.rs`, `plugin.rs`,
/// `tactics.rs`), but hold a part of the sentence, or one of its forms. Two no test draws: a native extension's module, and an artifact that is removed or stuck.
#[test]
fn what_stops_a_module_says_what_its_place_said() {
    use super::internal::Retired;
    use super::{FilePath, NamedModule, Outstanding, internal, resource_limit, scope};
    use crate::elab::error::Limit;
    use crate::message::RunLimit;
    let name = |spelled: &str| NamedItem::made(None, None, spelled.into(), false);
    let module = || Box::new(NamedModule(name("L.M")));
    let quoted = |tag, words: &str| Box::new(super::NotYet::of(tag, words.to_string().into()));
    let why = || quoted(Outstanding::WhyOfTheLoader, "w");
    let said = |matter: Matter| crate::message::Message::of(matter).to_string();
    let rows: [(Matter, &str); 13] = [
        (
            internal::Finding::HeaderReadBeforeParsingIsNotThatOfTheParsedText { module: module() }
                .into(),
            "module `L.M`: the header that antt read from its text before parsing it is not that of the parsed text, so it was not checked: a bug in antt, not in the module; please report this with the file",
        ),
        (
            internal::Finding::ModuleOfANativeExtensionIsMisnamed {
                extension: Box::new(name("nat")),
                module: Box::new(NamedModule(name("Nat"))),
            }
            .into(),
            "the native extension `nat` cannot be loaded: its module is named `Nat`, but a native extension's module name must be `Prim.Native.<Name>`, with no further dot. This is a mistake in the extension's Rust code, not in the files being checked.",
        ),
        (
            internal::Finding::PreludeFailedToElaborate {
                why: quoted(Outstanding::WhyThePreludeFailed, "w"),
            }
            .into(),
            "internal error: the built-in prelude failed to elaborate (w); please report this",
        ),
        (
            resource_limit::Finding::StackRanOutOnAFirstReadingOfAFile.into(),
            "deep nesting: the checker's stack ran out on a first reading of this file, so antt cannot tell which modules the file names (a limit of this build of the checker, not a judgment about the input)",
        ),
        (
            scope::Finding::RefusedInALowerStep.into(),
            "this was refused in the step of the build that checked its module; that step's output says why",
        ),
        (
            scope::Finding::AskedOfAPartThatLacksNames { module: module() }.into(),
            "this module asked `L.M` for a name or for its levels, and this check has a part of it at most, so antt cannot tell the answer. Hand this check the library, or have a lower step pass on what is named",
        ),
        (
            scope::Finding::WentOnWithoutAModule {
                module: module(),
                why: why(),
            }
            .into(),
            "antt cannot tell what a path or a tactic's call in this module means, since it leads into a module that cannot be used here (module `L.M`: w)",
        ),
        (
            scope::Finding::ModuleOfALowerStepCheckedAgain {
                module: module(),
                library: Box::new(name("A")),
                refusal: super::HeldMessage::of(
                    crate::elab::error::ElabErrorKind::Scope,
                    "w".into(),
                ),
            }
            .into(),
            "module `L.M` came from a lower step of the build with no usable checked file, and cannot be checked here without library `A`: w. See that step's output, or hand this check the library",
        ),
        // (each of the two on what a lower step wrote, with and without the advice to run it again)
        (
            scope::Finding::CheckedFileOfALowerStepCannotBeUsed {
                module: module(),
                why: why(),
                run_them_again: true,
            }
            .into(),
            "module `L.M`: its checked file, which a lower step of the build wrote, cannot be used: w. Run the lower steps again",
        ),
        (
            scope::Finding::CheckedFileOfALowerStepCannotBeUsed {
                module: module(),
                why: why(),
                run_them_again: false,
            }
            .into(),
            "module `L.M`: its checked file, which a lower step of the build wrote, cannot be used: w",
        ),
        (
            scope::Finding::PartFromALowerStepCannotBeUsed {
                module: module(),
                why: why(),
                run_it_again: true,
            }
            .into(),
            "module `L.M`: it is not at hand, and the part of it from a lower step of the build cannot be used: w. Run that step again with this build of antt",
        ),
        (
            scope::Finding::PartFromALowerStepCannotBeUsed {
                module: module(),
                why: why(),
                run_it_again: false,
            }
            .into(),
            "module `L.M`: it is not at hand, and the part of it from a lower step of the build cannot be used: w",
        ),
        (
            scope::Finding::PluginGivesATacticOfATakenName {
                name: Box::new(name("the")),
                plugin: Box::new(name("a plug-in")),
            }
            .into(),
            "the module has a name `the` already, and its plug-in gives it a tactic of that name: one name stands for one thing in a module (a bug in the plug-in: a plug-in)",
        ),
    ];
    for (matter, words) in rows {
        assert_eq!(said(matter), words);
    }
    // (the words are one at every limit; the flags go by the limit)
    for (limit, raising) in [
        (Limit::Steps, &[RunLimit::Steps][..]),
        (Limit::Bytes, &[RunLimit::Memory]),
        (Limit::Arena, &[]),
    ] {
        let higher = crate::message::Message::of(
            resource_limit::Finding::WorkOfALowerStepMadeUnderHigherLimits {
                module: module(),
                limit,
                why: why(),
            },
        );
        assert_eq!(
            higher.to_string(),
            "module `L.M`: what a lower step of the build wrote of it was made under other limits than this run's, and the module cannot be checked again here: w. Give this run those limits, or run the lower steps under this run's"
        );
        assert!(higher.raising().eq(raising.iter().copied()), "{limit:?}");
    }
    for (limit, raising) in [
        (Some(Limit::Steps), &[RunLimit::Steps][..]),
        (Some(Limit::Toil), &[RunLimit::Steps]),
        (Some(Limit::Bytes), &[RunLimit::Memory]),
        (Some(Limit::Stack), &[]),
        (None, &[]),
    ] {
        let taking_in = crate::message::Message::of(
            resource_limit::Finding::TakingInTheWorkOfALowerStepMetALimit {
                module: module(),
                limit,
                why: why(),
            },
        );
        assert_eq!(
            taking_in.to_string(),
            "module `L.M`: taking in what a lower step of the build wrote of it went over one of this run's limits: w"
        );
        assert!(taking_in.raising().eq(raising.iter().copied()), "{limit:?}");
    }
    let on = || quoted(Outstanding::WhatTheSystemSaid, "e");
    for (retired, says) in [
        (
            Retired::Marked,
            "it is now recorded source-only — re-run (or run without the cache)",
        ),
        (
            Retired::Removed,
            "it has been removed from the cache — re-run (or run without the cache)",
        ),
        (
            Retired::Stuck { on: on() },
            "it could NOT be recorded source-only or removed (e), so every run that uses the cache will stop here the same way until the cache directory can be written — run without the cache meanwhile",
        ),
        (
            Retired::StaysBelow { on: on() },
            "it lies in a directory that this check only reads, and it could NOT be recorded source-only in the cache directory (e), so every run over these directories will stop here the same way until the cache directory can be written or that file is made anew — run without the cache meanwhile",
        ),
    ] {
        let finding = internal::Finding::CheckedArtifactFailedToLoadPartWay {
            module: module(),
            artifact: Box::new(FilePath::of(std::path::Path::new("c/M.oantt"))),
            lies_below: false,
            why: why(),
            retired,
        };
        assert_eq!(
            said(finding.into()),
            format!(
                "the module was not checked, because its checked artifact c/M.oantt failed to load part-way (w); {says}. This is a bug in antt, not in the module: please report it, with the module's text"
            )
        );
    }
}

/// A finding whose words speak of raising a limit notes which by its wording. So a later call that notes the same changes nothing, and the message stays whole; one that notes another
/// limit is a change that is no data.
#[test]
fn a_wording_notes_the_limits_that_it_speaks_of_raising() {
    use super::resource_limit::Finding;
    use crate::elab::error::{ElabError, Limit};
    use crate::message::{RunLimit, Since};
    let refusal = |limit: Option<Limit>| {
        let finding = Finding::TakingInTheWorkOfALowerStepMetALimit {
            module: crate::session::module_as_it_is_named("M"),
            limit,
            why: Box::new(super::NotYet::of(
                super::Outstanding::WhyOfTheLoader,
                "w".to_string().into(),
            )),
        };
        ElabError::of(crate::span::Span::new(0, 8), finding).limited_by(limit)
    };
    let rows: [(Option<Limit>, &[RunLimit]); 5] = [
        (Some(Limit::Steps), &[RunLimit::Steps]),
        (Some(Limit::Toil), &[RunLimit::Steps]),
        (Some(Limit::Bytes), &[RunLimit::Memory]),
        (Some(Limit::Stack), &[]),
        (None, &[]),
    ];
    for (limit, raising) in rows {
        let e = refusal(limit);
        assert!(e.message.raising().eq(raising.iter().copied()), "{limit:?}");
        assert_eq!(e.message.since(), Since::Whole, "{limit:?}");
    }
    let mut other = refusal(Some(Limit::Steps)).message;
    other.speaks_of_raising(RunLimit::Memory);
    assert_eq!(other.since(), Since::SaysMore);
}

/// What each call of a wording makes: text that follows text is ONE string; a part that stands by itself joins nothing; an empty clause on antt's print is kept.
#[test]
fn a_wording_makes_the_parts_that_the_old_expressions_made() {
    use crate::message::Part;
    let mut to = Wording::default();
    to.words("a ")
        .number(2)
        .words(" b")
        .as_printed(|_| {})
        .words("c")
        .to_do(|to| {
            to.words("write ").number(3);
        })
        .may_do(&[], true, |to| {
            to.words("perhaps");
        })
        .advice()
        .words("d")
        .words("e");
    let (found, advice, perhaps) = to.done();
    let [
        Part::Unsorted(first),
        Part::AsPrinted(empty),
        Part::Unsorted(second),
        Part::ToDo(hint),
        Part::MayDo(may),
    ] = &found[..]
    else {
        panic!("{found:?}")
    };
    assert_eq!(
        (&**first, &**empty, &**second, &**hint),
        ("a 2 b", "", "c", "write 3")
    );
    assert_eq!(
        (&*may.hint, may.unfolds.len(), may.on_unfolding),
        ("perhaps", 0, true)
    );
    assert_eq!(advice, Some(vec![Part::Unsorted("de".into())]));
    assert!(!perhaps);
}

/// A term has no place inside a hint's one string.
#[test]
#[should_panic(expected = "a part that stands by itself was said inside a string")]
fn a_part_that_stands_by_itself_cannot_be_said_inside_a_string() {
    Wording::default().to_do(|to| {
        to.as_printed(|_| {});
    });
}

/// A clause that is not converted yet is an edge between two strings, even where it is empty.
#[test]
fn an_empty_clause_still_parts_two_strings() {
    use crate::message::{Part, Parts};
    let mut to = Wording::default();
    let nothing = super::NotYet::of(super::Outstanding::SentenceOfTheKernel, Parts::default());
    to.words("a").not_yet(&nothing).words("b");
    let (found, _, _) = to.done();
    assert_eq!(
        found,
        [Part::Unsorted("a".into()), Part::Unsorted("b".into())]
    );
}

/// The findings of `elab/decl.rs` that no text is known to reach, so that old beside new never looks at them: no text writes a parameter without a name, and a definition whose
/// endpoints are implicit is refused where it is declared. (A front end's tree can reach the parameter without a name.) Each says what its place said.
#[test]
fn the_findings_that_no_text_reaches_say_what_their_places_said() {
    use super::type_mismatch::Finding as Mismatch;
    use crate::message::Message;
    let named = |name: &str| NamedItem::made(None, None, name.into(), false);
    let advising = |found: &str, advice: &str| {
        let mut old = Message::from(found);
        old.advise(advice);
        old
    };
    assert_eq!(
        Message::of(Mismatch::ParameterWithoutAName),
        Message::from("a parameter needs a name")
    );
    assert_eq!(
        Message::of(Mismatch::EndpointsOfAPathTypeLeftImplicit {
            path_type: named("Q")
        }),
        advising(
            "`Q`'s endpoints cannot be left implicit in a constructor's type",
            "write them, `{x = …}`"
        )
    );
}

/// The findings of the elaborator's small files that no text is known to reach, so that old beside new never looks at them: no text writes a parameter of a `mod _` block without a
/// name (a front end's tree can), and a `where` block is read no further than its first error, so that nothing names a function of it that was not elaborated. Each says what its
/// place said.
#[test]
fn the_findings_of_the_small_files_that_no_text_reaches_say_what_their_places_said() {
    use crate::message::Message;
    assert_eq!(
        Message::of(super::type_mismatch::Finding::ParameterOfABlockWithoutAName),
        Message::from(
            "a parameter that a block of declarations shares (in antt's text, of `mod _`) needs a name"
        )
    );
    assert_eq!(
        Message::of(
            super::depends_on_unadmitted::Finding::WhereFunctionWasNotElaborated {
                function: NamedItem::made(None, None, "go".into(), false)
            }
        ),
        Message::from(
            "the `where`-bound function `go` was not elaborated (an earlier error in its block), so this cannot be checked"
        )
    );
}

/// No text is known to draw this refusal of `cc`: what a place shows for an open argument is held to the argument's type before the place counts as an instance. It says what its place said.
#[test]
fn what_a_term_shows_for_an_entry_of_cc_does_not_fit() {
    use crate::elab::forms::{cc::Finding, rw::LeftOpen};
    let finding = Finding::WhatATermShowsDoesNotFit {
        entry: super::Quoted::of_the_source(Some("f _ _".into())),
        argument: LeftOpen {
            nth: 1,
            among: 2,
            named: None,
        },
        shown: super::ShownTerm::NotWritten(super::NotWritten::APretype),
    };
    let e = crate::tactic::At(crate::span::Span::default()).found(finding);
    let advice = e.message.advice().map(crate::message::antt_syntax::parts);
    assert_eq!(
        (&e.kind, e.message.finding().as_str(), advice.as_deref()),
        (
            &crate::elab::error::ElabErrorKind::RewriteUndetermined,
            "`cc`: the entry `f _ _` leaves 2 argument(s) open, and `(a pretype)`, which a term of the goal or of another equation shows for number 1 of them in the order written, does not fit it",
            Some("write the entry's implicit arguments")
        )
    );
}

/// The findings of the scope checker that no text is known to reach, so that old beside new never looks at them. The parser reads a clause's left side as a sequence, and
/// refuses in a `where` block whatever is no fixity line, signature or clause. Braces in a pattern are refused where they are read, unless they hold `x` or `x = p`. A name of a
/// `mod _` block is held to the enclosing block where it is declared. No `open` line stands in a `where` block or a `mutual` block, where a function of the one or a name that is being
/// declared could be its value. Each says what its place said.
#[test]
fn the_findings_of_the_scope_checker_that_no_text_reaches_say_what_their_places_said() {
    use super::scope::Finding;
    use crate::message::Message;
    for (finding, said) in [
        (
            Finding::NotForAWhereBlock,
            "a `where` block holds fixity declarations, `open` lines, signatures and clauses",
        ),
        (
            Finding::LevelArgumentsInAPattern,
            "level arguments cannot appear in a pattern",
        ),
        (
            Finding::LeftSideOfAClauseOfAnotherForm,
            "a clause's left side is the function applied to patterns",
        ),
        // (the operator parser's: every candidate either awaits an argument place or is complete)
        (Finding::NoOperatorMatches, "no operator matches here"),
    ] {
        assert_eq!(Message::of(finding), Message::from(said));
    }
}

/// The example of an operator applied in prefix form has a letter for each of the operator's places. Past six the letters begin anew. An atom that holds a `_` is no place.
#[test]
fn the_example_of_a_prefix_application_has_a_letter_for_each_place() {
    use super::scope::{Finding, FixityCouldBeDeclared};
    use crate::message::Message;
    for (operator, applied) in [
        ("◌!", "◌! x"),
        ("◌+◌", "◌+◌ x y"),
        ("◌a◌b◌", "◌a◌b◌ x y z"),
        ("◌a◌b◌c◌", "◌a◌b◌c◌ x y z w"),
        ("◌a◌b◌c◌d◌", "◌a◌b◌c◌d◌ x y z w v"),
        ("◌a◌b◌c◌d◌e◌", "◌a◌b◌c◌d◌e◌ x y z w v u"),
        ("◌a◌b◌c◌d◌e◌f◌", "◌a◌b◌c◌d◌e◌f◌ x y z w v u x"),
        ("◌a_b◌", "◌a_b◌ x y"),
    ] {
        let finding = Finding::NoFixityInScope {
            operator: NamedItem::made(None, None, operator.into(), false),
            could_be_declared: FixityCouldBeDeclared::WhereItIsDeclared,
        };
        let said = format!(
            "`{operator}` is used as an operator but no fixity for it is in scope; declare one where it is declared (`infixl 20 {operator}`, say) or apply it prefix (`{applied}`)"
        );
        assert_eq!(Message::of(finding), Message::from(said));
    }
}

/// A piece of a tactic's syntax is made of the shape or of the option itself, where the elaborator has the tactic in hand: no other file of the crate's product code calls its makers.
#[test]
fn the_makers_of_declared_syntax_are_called_in_one_file() {
    fn walk(dir: &std::path::Path, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("a folder") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                walk(&path, found);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).expect("a text");
                let calls = [
                    "DeclaredSyntax::of_a_shape(",
                    "DeclaredSyntax::of_an_option(",
                ];
                if calls.iter().any(|call| text.contains(call)) {
                    found.push(crate::tests::slashed(&path.to_string_lossy()));
                }
            }
        }
    }
    let mut found = Vec::new();
    walk(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut found,
    );
    found.retain(|path| !path.ends_with("/tests.rs") && !path.contains("/src/tests/"));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].ends_with("elab/shows/tactic.rs"), "{found:?}");
}

/// The labels of two parts that disagree are written out by hand ([`SideIs::words`]): each is held to what the former's part is called.
#[test]
fn the_labels_of_two_parts_have_the_parts_own_word() {
    use super::clauses::Former;
    for former in [
        Former::Hcom,
        Former::Com,
        Former::System,
        Former::Subtype,
        Former::ExtensionType,
        Former::PartialElement,
    ] {
        let part = Wording::in_one_string(|to| former.part(to));
        let (this, earlier) = (
            super::SideIs::ThisPartOf {
                former: former.clone(),
            },
            super::SideIs::EarlierPartOf { former },
        );
        assert_eq!(this.words(), format!("this {part}"));
        assert_eq!(earlier.words(), format!("the earlier {part}"));
    }
}

/// The values of the parser's clauses that no text is known to reach, in the words that the parser's callers handed it before they were converted. Three are asked for where a plug-in has
/// a term or the tree of a `use` line read by itself (`parse_term`, `parse_use_tree`); the rest stand where an earlier check takes each case.
#[test]
fn the_values_of_the_parsers_clauses_that_no_text_is_known_to_reach_say_what_its_callers_said() {
    use super::parse::{Finding, Token, Wanted};
    let said = |expected, found| {
        let finding = Finding::ExpectedAndFound {
            expected,
            found,
            as_a_name: None,
        };
        crate::message::Message::of(finding).to_string()
    };
    for (expected, words) in [
        (Wanted::ATerm, "a term"),
        (Wanted::EndOfTheTerm, "the end of the term"),
        (Wanted::EndOfTheUseLine, "the end of the `use` line"),
        (Wanted::FirstWordOfAnImportLine, "`from` or `use`"),
        (Wanted::ABlock, "a block"),
        (Wanted::EndOfFile, "end of file"),
        (Wanted::StartOfTheFile, "the start of the file"),
    ] {
        assert_eq!(
            said(expected, Token::EndOfFile),
            format!("expected {words}, found end of file")
        );
    }
    let text = || super::Quoted::of_the_source(Some("⟦".into()));
    for (found, words) in [
        (Token::BlockStart, "the start of a block"),
        (Token::EndOfTheTerm, "the end of the term"),
        (Token::SyntaxBody, "the body of an imported syntax"),
        (Token::SyntaxDelimiter { text: text() }, "`⟦`"),
    ] {
        assert_eq!(
            said(Wanted::AnExpression, found),
            format!("expected an expression, found {words}")
        );
    }
}

#[test]
fn the_makers_of_the_lexers_data_are_called_in_one_file() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    let mut dirs = vec![src];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("a directory") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).expect("a text");
                if text.contains("ImportedSyntax::of(") || text.contains("EndingToken::of(") {
                    found.push(crate::tests::slashed(&path.display().to_string()));
                }
            }
        }
    }
    found.retain(|path| !path.ends_with("matter/tests.rs"));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].ends_with("token/found.rs"), "{found:?}");
}

/// The lexer's findings that no row of `tests/matter_syntax.rs` draws: a file of 2 GiB; what is found in a stretch of antt text inside a plug-in's syntax, which wants the plug-in's reader
/// (`tests/extent.rs` and `tests/plugin.rs` draw those, and hold parts of their words).
#[test]
fn the_lexers_findings_that_no_plain_file_draws_say_what_their_places_said() {
    use super::parse::{Finding, Token};
    let said = |finding: Finding| crate::message::Message::of(finding).to_string();
    let until = || super::EndingToken::of("⟧");
    let quoted = |text: &str| super::Quoted::of_the_source(Some(text.into()));
    assert_eq!(said(Finding::FileTooLarge), "this file is 2 GiB or larger");
    assert_eq!(
        said(Finding::AnttTextNeverEnds { until: until() }),
        "the antt text that begins here never ends: it should end at a `⟧` that is a token by itself, outside every bracket, and none follows"
    );
    assert_eq!(
        said(Finding::BracketOfAnttTextNeverClosed {
            opener: quoted("("),
            until: until()
        }),
        "this `(` is never closed: the antt text that it stands in should end at a `⟧` that is a token by itself, outside every bracket"
    );
    assert_eq!(
        said(Finding::BracketOfAnttTextClosedByAnother {
            opener: quoted("("),
            closer: Token::RightBrace,
            wanted: Token::RightParenthesis
        }),
        "this `(` is not closed: a `}` stands where its `)` should"
    );
    assert_eq!(
        said(Finding::CloserOfNothingInAnttText {
            closer: Token::RightParenthesis,
            until: until()
        }),
        "this `)` closes nothing: the antt text that it stands in should end at a `⟧` that is a token by itself, outside every bracket"
    );
    // (two branches that want a host: imports that came as data; a stretch of antt text after a character of the host's own)
    let import = |module: &str| crate::token::SyntaxImport {
        word: None,
        open: "⟦".into(),
        close: "⟧".into(),
        module: module.into(),
        module_at: crate::span::Span::at(0),
        path: crate::token::ImportPath::Given,
        export: "⟦◌⟧".into(),
        item: crate::span::Span::at(0),
    };
    assert_eq!(
        said(Finding::OpenerOfTwoSyntaxes {
            second: Box::new(super::ImportedSyntax::of(&import("N"))),
            earlier: Box::new(super::ImportedSyntax::of(&import("M"))),
            earlier_at: None
        }),
        "`⟦` already opens the syntax imported from module `M`; import this one under another pair of delimiters (`syntax ⟦◌⟧ as ⟪◌⟫`)"
    );
    let what = super::Outstanding::WhatAnttTextSays;
    assert_eq!(
        said(Finding::DashesRightAfterACharacter {
            before: quoted("\t"),
            not_drawn: Some(Box::new(super::NotYet::of(
                what,
                "tab character (U+0009)".to_string().into()
            )))
        }),
        "`--` right after a character that no text of antt's may hold (tab character (U+0009)) is not a comment, and no name begins with `--`: put a space before it to make it a comment"
    );
}

/// Of a comparison of two levels that waited. Where the solver's reason names the pair's own two, either way round, the sentence says them once; a reason over other levels (the solver may
/// report them simplified) follows the pair whole, and so does none. No text is known to draw the last two.
#[test]
fn a_pair_of_levels_that_waited_is_said_once_where_the_reason_names_the_same_two() {
    use super::clauses::{PairThatWaited, SidesThatWaited, Waited};
    use super::reason::{Clause, Reason, Solvers};
    use super::{boundary_mismatch, type_mismatch};
    use crate::message::Message;
    let level = |l: &str| ShownLevel::as_printed(l.to_string());
    let pair = || {
        Box::new(PairThatWaited {
            beneath: None,
            sides: SidesThatWaited::Levels {
                left: level("ℓ"),
                right: level("0"),
            },
        })
    };
    let over = |one: &str, other: &str| {
        Reason(vec![Clause::WhyDifferent {
            why: Box::new(Solvers::Levels {
                one: level(one),
                other: level(other),
                stand_for: Vec::new(),
            }),
        }])
    };
    let waited = || {
        Box::new(Waited {
            shown: Reason(Vec::new()),
            holed: Reason(Vec::new()),
        })
    };
    const LATE: &str = " (this comparison, made at this position, had to wait for a metavariable; it failed once that was solved, or when re-run at the end of the declaration)";
    for (reason, said) in [
        (
            over("ℓ", "0"),
            "`ℓ` ≟ `0`: these universe levels cannot be made equal",
        ),
        (
            over("0", "ℓ"),
            "`ℓ` ≟ `0`: these universe levels cannot be made equal",
        ),
        (
            over("ℓ", "1"),
            "`ℓ` ≟ `0`: does not hold — the universe levels `ℓ` and `1` cannot be made equal",
        ),
        (Reason(Vec::new()), "`ℓ` ≟ `0`: does not hold"),
    ] {
        let finding = type_mismatch::Finding::ComparisonFailedAfterWaiting {
            pair: pair(),
            reason,
            waited: waited(),
        };
        assert_eq!(Message::of(finding), Message::from(format!("{said}{LATE}")));
    }
    let finding = boundary_mismatch::Finding::BoundaryConditionFailedAfterWaiting {
        pair: pair(),
        reason: over("ℓ", "1"),
        waited: waited(),
    };
    assert_eq!(
        Message::of(finding),
        Message::from(
            "a boundary condition checked at this position does not hold once a metavariable it depended on was solved: `ℓ` ≟ `0` — the universe levels `ℓ` and `1` cannot be made equal (the two sides as the solver recorded them, either way round)"
        )
    );
}

/// A waited comparison one of whose sides could not be written out says so, instead of
/// leaving the placeholder quoted without a word on it.
#[test]
fn a_waited_pair_with_an_unwritten_side_says_so() {
    use super::clauses::{PairThatWaited, SidesThatWaited, Waited};
    use super::reason::Reason;
    use super::{NotWritten, ShownTerm, type_mismatch};
    let finding = type_mismatch::Finding::ComparisonFailedAfterWaiting {
        pair: Box::new(PairThatWaited {
            beneath: None,
            sides: SidesThatWaited::Values {
                left: ShownTerm::NotWritten(NotWritten::TooManySteps),
                right: ShownTerm::NotWritten(NotWritten::APretype),
            },
        }),
        reason: Reason(Vec::new()),
        waited: Box::new(Waited {
            shown: Reason(Vec::new()),
            holed: Reason(Vec::new()),
        }),
    };
    let said = crate::message::Message::of(finding).to_string();
    assert!(
        said.contains("a side could not be written out within the step limit"),
        "{said}"
    );
    assert!(said.contains("had to wait for a metavariable"), "{said}");
}
