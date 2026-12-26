// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The scope checker's findings as data (`crate::matter::scope`): what a Rust caller gets of a refused leaf of a `use` line, and, in the table at the end, of a refused declaration, pattern,
//! binder or term. EVERY FIELD OF EACH VARIANT IS ASSERTED: nothing else reads those that no word prints. (Those of a plug-in's syntax: `super::plugin`. That of a `use` line that is given as data: `super::attack_priv`.)

use crate::hash::Map;
use crate::matter::scope::{
    Assoc, Came, Finding, Hint, Leaf, ModuleBrought, NoItem, PrimHint, ToBring, ToBringTheModule,
    WhyTheyClash,
};
use crate::matter::{Matter, NamedItem, NamedModule};
use crate::message::{Since, WhyNot};
use crate::session::{CheckOptions, Checked, MemoryModules, check_with};

/// Check `entry` as the module `name` beside the modules `files`.
fn run_as(files: &[(&str, &str)], name: &str, entry: &str) -> Checked {
    let map: Map<String, String> = (files.iter())
        .map(|(n, s)| (n.to_string(), s.to_string()))
        .collect();
    let (entry, name) = (entry.to_string(), name.to_string());
    antt_terms::with_large_stack(move |stack| {
        check_with(
            &entry,
            &name,
            &mut MemoryModules(map),
            CheckOptions::on(stack),
        )
    })
}

/// What stopped `entry`, or else the first error of its first declaration that has one: the text at the error's place, its code, its words, and the finding.
#[track_caller]
fn found(
    files: &[(&str, &str)],
    name: &str,
    entry: &str,
) -> (String, &'static str, String, Finding) {
    let c = run_as(files, name, entry);
    let e = (c.stopped.as_ref())
        .or_else(|| c.decls.iter().find_map(|d| d.errors.first()))
        .unwrap_or_else(|| panic!("not refused: {entry}"));
    let Some(matter @ Matter::Scope(finding)) = e.message.matter() else {
        panic!("no matter of the scope checker's: {}", e.words())
    };
    assert_eq!(matter.kind(), e.kind, "{entry}");
    assert!(!e.reclassed(), "{entry}");
    assert_eq!(
        e.message.since(),
        Since::Whole,
        "{entry}: {:?}: {}",
        e.message.changed_by(),
        e.words()
    );
    (
        e.span.text(entry).to_string(),
        matter.code(),
        e.message.finding(),
        (**finding).clone(),
    )
}

/// (whole, module, spelled)
fn item(item: &NamedItem) -> (Option<&str>, Option<&str>, &str) {
    assert!(!item.is_out_of_reach());
    (item.whole(), item.module(), item.spelled())
}

/// (whole, spelled)
fn module(module: &NamedModule) -> (Option<&str>, &str) {
    assert_eq!(module.0.module(), None);
    assert!(!module.0.is_out_of_reach());
    (module.0.whole(), module.0.spelled())
}

/// A leaf's fields in the order in which they are declared, the flags as letters: `p`ublic, `u`nfoldable, `s`yntax; it is to bring a module (`b`, as a bare path does) or an `i`tem; it came as
/// `d`ata, and else is written.
#[track_caller]
#[expect(clippy::type_complexity, reason = "a row of a table in a test")]
fn leaf<'l>(
    leaf: &'l Leaf,
    entry: &'l str,
) -> (
    (Option<&'l str>, &'l str),
    &'l str,
    Option<&'l str>,
    String,
    &'l str,
    (Option<&'l str>, &'l str),
    (Option<&'l str>, Option<&'l str>, &'l str),
) {
    assert_eq!(item(&leaf.path).0, None);
    let flags = [
        (leaf.public, 'p'),
        (leaf.unfoldable, 'u'),
        (leaf.syntax, 's'),
        (leaf.to_bring == Some(ToBring::AModule), 'b'),
        (leaf.to_bring == Some(ToBring::AnItem), 'i'),
        (leaf.came == Came::AsData, 'd'),
    ];
    (
        module(&leaf.taken_from),
        leaf.path.spelled(),
        leaf.renamed.as_ref().map(|new| item(new).2),
        (flags.iter().filter(|(on, _)| *on).map(|(_, c)| *c)).collect(),
        leaf.module_at.text(entry),
        module(&leaf.stood_in),
        item(&leaf.name),
    )
}

/// Of a line that brings one name: (marks as letters, the module and the path by which the line names it, the name, its new name).
fn line(line: &crate::message::Import) -> (String, (&str, &str), &str, Option<&str>) {
    let marks = [(line.unfoldable, 'u'), (line.public, 'p')];
    let [name] = &line.names[..] else {
        panic!("{line:?}")
    };
    assert_eq!((&line.renamed, &line.module_as), (&None, &None));
    (
        (marks.iter().filter(|(on, _)| *on).map(|(_, c)| *c)).collect(),
        (&line.module, &line.path),
        name,
        line.name_as.as_deref(),
    )
}

const A: &str = "pub data N : Type 0 where\n  z : N\n  s : N → N\n\npub data M : Type 0 where\n  z : M\n\npub data W : Type 0 where\n  below : W\n\npub record R : Type 0 where\n  pub f : N\n\nhelper : N\nhelper = z\n\nunfoldable pub open-two : N\nopen-two = s (s z)\n\npub shut-two : N\nshut-two = s (s z)\n";

fn lib() -> [(&'static str, &'static str); 7] {
    [
        (
            "L",
            "pub mod A\npub mod Mid\npub mod Q\npub mod Top\npub mod two\n",
        ),
        (
            "L.A",
            Box::leak(format!("pub mod Sub\n{A}").into_boxed_str()),
        ),
        ("L.A.Sub", ""),
        // (it passes a type on alone, a module under another name, and a module without `pub`)
        (
            "L.Mid",
            "pub from L.A use N\npub use L.A as AA\nuse L.two\n",
        ),
        // (an item and a module of one spelling)
        (
            "L.Q",
            "unfoldable pub from L.A use open-two as two\npub use L.two\n",
        ),
        ("L.Top", "pub use L.Mid as MM\n"),
        ("L.two", "pub data two : Type 0 where\n"),
    ]
}

#[test]
fn what_is_private_is_not_passed_on() {
    // an item
    let entry = "pub from L.A use helper as h\n";
    let (at, code, words, finding) = found(&lib(), "L.A.Sub", entry);
    let Finding::PrivateIsNotPassedOn {
        leaf: l, module: m, ..
    } = &finding
    else {
        panic!("{finding:?}")
    };
    assert_eq!((&*at, code), ("helper", "pub-use-of-what-is-private"));
    assert_eq!(
        leaf(l, entry),
        (
            (Some("L.A"), "L.A"),
            "helper",
            Some("h"),
            "pi".into(),
            "L.A",
            (Some("L.A"), "L.A"),
            (Some("L.A.helper"), Some("L.A"), "helper"),
        )
    );
    assert_eq!(*m, None);
    assert_eq!(
        words,
        "`helper` is private to `L.A` and the modules below it, so `pub use` cannot pass it on: it wants `pub` where `L.A` declares it or brings it in"
    );
    // a row that denotes a module, which the file sees since it stands below
    let files = [
        ("L", "pub mod Mid\npub mod two\n"),
        ("L.Mid", "pub mod Sub\nuse L.two\n"),
        ("L.Mid.Sub", ""),
        ("L.two", ""),
    ];
    let entry = "pub use L.Mid.two\n";
    let (at, _, words, finding) = found(&files, "L.Mid.Sub", entry);
    let Finding::PrivateIsNotPassedOn {
        leaf: l, module: m, ..
    } = &finding
    else {
        panic!("{finding:?}")
    };
    assert_eq!(at, "L.Mid.two");
    assert_eq!(
        leaf(l, entry),
        (
            (Some("L.Mid"), "L.Mid"),
            "two",
            None,
            "pb".into(),
            "L.Mid",
            (Some("L.Mid"), "L.Mid"),
            (None, None, "two"),
        )
    );
    assert_eq!(m.as_ref().map(module), Some((Some("L.two"), "two")));
    assert!(words.starts_with("`two` is private to `L.Mid`"), "{words}");
    // the same row asked for in a list, where the table has no item of that spelling: told first of what the line with no list would be refused for
    let entry = "pub from L.Mid use two\n";
    let (at, _, says, finding) = found(&files, "L.Mid.Sub", entry);
    let Finding::PrivateIsNotPassedOn {
        leaf: l, module: m, ..
    } = &finding
    else {
        panic!("{finding:?}")
    };
    assert_eq!(at, "two");
    let l = leaf(l, entry);
    assert_eq!(
        (l.0, l.1, &*l.3, l.5, l.6),
        (
            (Some("L.Mid"), "L.Mid"),
            "two",
            "pi",
            (Some("L.Mid"), "L.Mid"),
            (None, None, "two")
        )
    );
    assert_eq!(m.as_ref().map(module), Some((Some("L.two"), "two")));
    assert_eq!(says, words);
}

#[test]
fn unfoldable_wants_a_definition_whose_body_the_line_may_pass_on() {
    // a module, beside a definition of its spelling
    let entry = "unfoldable pub use L.Q.two\n";
    let (at, code, words, finding) = found(&lib(), "M", entry);
    let Finding::UnfoldableModuleBesideAnItem {
        leaf: l,
        module: m,
        write,
    } = &finding
    else {
        panic!("{finding:?}")
    };
    assert_eq!(
        (&*at, code),
        ("L.Q.two", "unfoldable-use-of-a-module-that-shares-its-name")
    );
    assert_eq!(
        leaf(l, entry),
        (
            (Some("L.Q"), "L.Q"),
            "two",
            None,
            "pub".into(),
            "L.Q",
            (Some("L.Q"), "L.Q"),
            (Some("L.A.open-two"), Some("L.A"), "two"),
        )
    );
    assert_eq!(module(m), (Some("L.two"), "two"));
    assert_eq!(line(write), ("up".into(), ("L.Q", "L.Q"), "two", None));
    assert_eq!(
        words,
        "`two` is a module here, since `use a.b` brings a module, and only a definition has a body to unfold. For the item `two` that module `L.Q` has too, write `unfoldable pub from L.Q use two`"
    );
    // a module alone, reached through a row
    let entry = "unfoldable use L.Top.MM.AA\n";
    let (at, code, words, finding) = found(&lib(), "M", entry);
    let Finding::UnfoldableModule { leaf: l, module: m } = &finding else {
        panic!("{finding:?}")
    };
    assert_eq!((&*at, code), ("L.Top.MM.AA", "unfoldable-use-of-a-module"));
    let l = leaf(l, entry);
    assert_eq!(
        (l.0, l.1, &*l.3, l.5, l.6),
        (
            (Some("L.Top"), "L.Top"),
            "MM.AA",
            "ub",
            (Some("L.Mid"), "L.Mid"),
            (None, None, "AA")
        )
    );
    assert_eq!(module(m), (Some("L.A"), "AA"));
    assert_eq!(
        words,
        "`AA` is a module: only a definition has a body to unfold, so `unfoldable` has nothing to pass on here; remove the word"
    );
    // a module alone, asked for in a list
    let entry = "unfoldable from L.Mid use AA\n";
    let (at, code, says, finding) = found(&lib(), "M", entry);
    let Finding::UnfoldableModule { leaf: l, module: m } = &finding else {
        panic!("{finding:?}")
    };
    assert_eq!((&*at, code), ("AA", "unfoldable-use-of-a-module"));
    let l = leaf(l, entry);
    assert_eq!(
        (l.1, &*l.3, l.5, l.6),
        ("AA", "ui", (Some("L.Mid"), "L.Mid"), (None, None, "AA"))
    );
    assert_eq!(module(m), (Some("L.A"), "AA"));
    assert_eq!(says, words);
    // no definition: a type; two constructors of one spelling, which have no one whole name; a field, which is a member
    for (written, name, whole) in [
        ("N", "N", Some("L.A.N")),
        ("z", "z", None),
        ("R.f", "f", Some("L.A.R.f")),
    ] {
        let entry = format!("unfoldable from L.A use {written}\n");
        let (_, code, words, finding) = found(&lib(), "M", &entry);
        let Finding::UnfoldableNoDefinition { leaf: l } = &finding else {
            panic!("{finding:?}")
        };
        assert_eq!(code, "unfoldable-use-of-no-definition");
        let l = leaf(l, &entry);
        assert_eq!(
            (l.1, &*l.3, l.5, l.6),
            (
                written,
                "ui",
                (Some("L.A"), "L.A"),
                (whole, whole.map(|_| "L.A"), name)
            )
        );
        assert_eq!(
            words,
            format!(
                "`{name}` is not a definition: only a definition has a body to unfold, so `unfoldable` has nothing to pass on here; remove the word"
            )
        );
    }
    // a definition that is not marked, from outside and from below
    let entry = "unfoldable from L.A use shut-two\n";
    let (_, code, words, finding) = found(&lib(), "M", entry);
    let Finding::UnfoldableNotFromHere { leaf: l } = &finding else {
        panic!("{finding:?}")
    };
    assert_eq!(code, "unfoldable-use-of-what-does-not-unfold-here");
    assert_eq!(
        leaf(l, entry).6,
        (Some("L.A.shut-two"), Some("L.A"), "shut-two")
    );
    assert_eq!(
        words,
        "`shut-two` cannot be unfolded from here, so `unfoldable` has nothing to pass on: module `L.A` does not mark it `unfoldable`. Give it a line of its own, without the mark"
    );
    let (_, code, words, finding) = found(&lib(), "L.A.Sub", entry);
    let Finding::UnfoldableOnlyBelow { leaf: l } = &finding else {
        panic!("{finding:?}")
    };
    assert_eq!(code, "unfoldable-use-of-what-unfolds-only-below");
    assert_eq!(
        (leaf(l, entry).5, leaf(l, entry).6),
        (
            (Some("L.A"), "L.A"),
            (Some("L.A.shut-two"), Some("L.A"), "shut-two")
        )
    );
    assert_eq!(
        words,
        "`shut-two`: remove `unfoldable` from this line, or mark it `unfoldable` in module `L.A` (`L.A` does not mark it, so only `L.A` and the modules below it may unfold it; this module may do so without the word, and cannot pass that right on)"
    );
}

#[test]
fn a_name_that_a_module_does_not_offer() {
    // nothing is known of it
    let entry = "from L.Mid.AA use nope\n";
    let (at, code, words, finding) = found(&lib(), "M", entry);
    let Finding::NoSuchName {
        leaf: l,
        refused,
        hint,
        glob,
    } = &finding
    else {
        panic!("{finding:?}")
    };
    assert_eq!((&*at, code), ("nope", "module-has-no-such-name"));
    assert_eq!(
        leaf(l, entry),
        (
            (Some("L.Mid"), "L.Mid"),
            "AA.nope",
            None,
            "i".into(),
            "L.Mid",
            (Some("L.A"), "L.A"),
            (None, None, "nope"),
        )
    );
    assert_eq!(
        (&*refused.written, refused.from.as_deref(), &refused.why),
        ("L.Mid.AA", Some("M"), &WhyNot::no_such_name("L.A", "nope"))
    );
    assert_eq!((hint, glob), (&None, &None));
    assert_eq!(
        words,
        "module `L.Mid.AA` has no `nope` that can be named from here"
    );
    // it is private
    let (_, _, words, finding) = found(&lib(), "M", "from L.A use helper\n");
    let Finding::NoSuchName { hint, glob, .. } = &finding else {
        panic!("{finding:?}")
    };
    let Some(Hint::PrivateTo { module: m }) = hint.as_deref() else {
        panic!("{hint:?}")
    };
    assert_eq!((module(m), glob), ((Some("L.A"), "L.A"), &None));
    assert_eq!(
        words,
        "module `L.A` has no `helper` that can be named from here: it is private to `L.A` and the modules below it; to be named from here it wants `pub` where `L.A` declares it or brings it in"
    );
    // a star in marks
    let (_, _, words, finding) = found(&lib(), "M", "from L.A use «*»\n");
    let Finding::NoSuchName { hint, glob, .. } = &finding else {
        panic!("{finding:?}")
    };
    assert_eq!(
        (hint, glob.as_deref().map(module)),
        (&None, Some((Some("L.A"), "L.A")))
    );
    assert_eq!(
        words,
        "module `L.A` has no `*` that can be named from here. Here `*` is a name like any other. A glob is written `from L.A use *`, and is for a module below the file's own"
    );
}

#[test]
fn a_name_that_prim_does_not_offer() {
    // at a leaf
    let of_prim = |entry: &str| {
        let (_, _, words, finding) = found(&[], "M", entry);
        let Finding::NoSuchName { hint, .. } = finding else {
            panic!("{finding:?}")
        };
        match hint.map(|hint| *hint) {
            Some(Hint::OfPrim { hint }) => (hint, words),
            other => panic!("{other:?}"),
        }
    };
    let (hint, words) = of_prim("from Prim use Native\n");
    assert_eq!(hint, PrimHint::NoSuchExtension);
    assert_eq!(
        words,
        "module `Prim` has no `Native` that can be named from here (a `Prim.Native.…` module belongs to a native extension, and antt found none by this path: bring it in by a line, as in `use Prim.Native.Nat`, and write its names as `Nat.…`)"
    );
    let (hint, words) = of_prim("from Prim use Lem\n");
    let PrimHint::BelongsToTheAxiomModule { name, add } = &hint else {
        panic!("{hint:?}")
    };
    assert_eq!(
        item(name),
        (Some("Prim.Axiom.Lem"), Some("Prim.Axiom"), "Lem")
    );
    assert_eq!(*add, crate::message::Import::of("Prim.Axiom", "Lem"));
    assert_eq!(
        words,
        "module `Prim` has no `Lem` that can be named from here (`Lem` is the built-in module `Prim.Axiom`'s, not `Prim`'s: `from Prim.Axiom use Lem`)"
    );
    let (hint, words) = of_prim("from Prim use nope\n");
    assert_eq!(hint, PrimHint::PrimIsThePrelude);
    assert_eq!(
        words,
        "module `Prim` has no `nope` that can be named from here (`Prim` is the built-in prelude, open in every file; a library cannot have a module of that name — a `src/Prim.antt` is refused)"
    );
}

/// A `use` line that a refusal says to write is spelled once the whole text has been read: behind `package.` where the text's own scope covers the line's first name.
/// The line that the finding holds is spelled with the sentence's. Each row: a text that is refused; a declaration more, which covers the first name of the line to
/// write; that line without the declaration, and with it.
#[test]
fn a_line_to_write_is_spelled_in_the_data_as_in_the_words() {
    let files = [
        (
            "L.A",
            "pub data N : Type 0 where\n  z : N\n\npub tight : N\ntight = z\n",
        ),
        (
            "L.Ops",
            "pub data M : Type 0 where\n  y : M\n\npub ◌+◌ : M → M → M\na + b = a\n",
        ),
    ];
    for (header, covers, plain, behind_package) in [
        (
            "from Prim use Lem\n",
            "data Prim : Type 0 where\n  p : Prim\n",
            "from Prim.Axiom use Lem",
            "from package.Prim.Axiom use Lem",
        ),
        (
            "use L.A as Q\nuse L.Ops as Q\n",
            "data L : Type 0 where\n  l : L\n",
            "use L.Ops as …",
            "use package.L.Ops as …",
        ),
        // (a name that nothing binds: a module has it; the axiom module has it; it is a part of an operator that a module has; the nearest name is a module's)
        (
            "use package.L.A\n\nt : A.N\nt = tight\n",
            "L : A.N\nL = A.z\n",
            "from L.A use tight",
            "from package.L.A use tight",
        ),
        (
            "t : Type 1\nt = Lem\n",
            "Prim : Type 1\nPrim = Type 0\n",
            "from Prim.Axiom use Lem",
            "from package.Prim.Axiom use Lem",
        ),
        (
            "from package.L.Ops use M, y\n\nt : M\nt = y + y\n",
            "L : M\nL = y\n",
            "from L.Ops use ◌+◌",
            "from package.L.Ops use ◌+◌",
        ),
        (
            "use package.L.A\n\nt : A.N\nt = tihgt\n",
            "L : A.N\nL = A.z\n",
            "from L.A use tight",
            "from package.L.A use tight",
        ),
    ] {
        for (entry, line) in [
            (header.to_string(), plain),
            (format!("{header}\n{covers}"), behind_package),
        ] {
            let c = run_as(&files, "L.Main", &entry);
            let e = (c.stopped.as_ref())
                .or_else(|| c.decls.iter().find_map(|d| d.errors.first()))
                .expect(&entry);
            assert!(e.words().contains(&format!("`{line}`")), "{}", e.words());
            let matter = super::matter_term::short(e, &entry).to_string();
            assert!(
                matter.contains(&format!(r#""line":"{line}""#)),
                "{entry}: {matter}"
            );
        }
    }
}

/// With and without a declaration more that has the module before the last name fetched: the same finding.
#[test]
fn a_dotted_name_that_is_all_a_modules_path() {
    for more in ["", "\ny : Type 0\ny = L.A.N\n"] {
        let entry = format!("x : Type 0\nx = L.A.Sub\n{more}");
        let (at, code, words, finding) = found(&lib(), "M", &entry);
        let Finding::NameIsAModule { written, module: m } = &finding else {
            panic!("{finding:?}")
        };
        assert_eq!((&*at, code), ("L.A.Sub", "name-is-a-module"));
        assert_eq!(item(written), (None, None, "L.A.Sub"));
        assert_eq!(module(m), (Some("L.A.Sub"), "L.A.Sub"));
        assert_eq!(
            words,
            "`L.A.Sub` is a module, which cannot stand here: name something in it, `L.A.Sub.…`"
        );
    }
}

#[test]
fn a_dotted_name_of_a_term_that_leads_into_a_module_which_has_no_such_name() {
    let entry = "use L.Mid\n\nx : Type 0\nx = Mid.AA.helper\n";
    let (at, code, words, finding) = found(&lib(), "M", entry);
    let Finding::NoSuchNameBehindAModule {
        written,
        name,
        stood_in,
        hint,
    } = &finding
    else {
        panic!("{finding:?}")
    };
    assert_eq!(
        (&*at, code),
        ("Mid.AA.helper", "module-has-no-such-name-for-a-term")
    );
    assert_eq!(item(written), (None, None, "Mid.AA.helper"));
    assert_eq!(item(name), (None, None, "helper"));
    assert_eq!(module(stood_in), (Some("L.A"), "L.Mid.AA"));
    let Some(Hint::PrivateTo { module: m }) = hint.as_deref() else {
        panic!("{hint:?}")
    };
    assert_eq!(module(m), (Some("L.A"), "L.A"));
    assert_eq!(
        words,
        "`Mid.AA.helper`: module `L.Mid.AA` has no `helper` that can be named from here: it is private to `L.A` and the modules below it; to be named from here it wants `pub` where `L.A` declares it or brings it in"
    );
    let of_prim = |entry: &str| {
        let (_, _, words, finding) = found(&[], "M", entry);
        let Finding::NoSuchNameBehindAModule { hint, .. } = finding else {
            panic!("{finding:?}")
        };
        match hint.map(|hint| *hint) {
            Some(Hint::OfPrim { hint }) => (hint, words),
            other => panic!("{other:?}"),
        }
    };
    // (a name that is all a native extension's module's path: the walk passes `Prim.Native`, of which there is no table)
    let (hint, words) = of_prim("x : Type 0\nx = Prim.Native.Nat\n");
    assert_eq!(hint, PrimHint::NoSuchExtension);
    assert_eq!(
        words,
        "`Prim.Native.Nat`: module `Prim` has no `Native` that can be named from here (a `Prim.Native.…` module belongs to a native extension, and antt found none by this path: bring it in by a line, as in `use Prim.Native.Nat`, and write its names as `Nat.…`)"
    );
    // (the axioms' module is named by its path in every file, whatever a line brings it in as)
    for header in ["", "use Prim.Axiom as Ax\n\n"] {
        let entry = format!("{header}x : Type 0\nx = Prim.Axiom\n");
        assert_eq!(
            found(&[], "M", &entry).2,
            "`Prim.Axiom` is a module, which cannot stand here: name something in it, `Prim.Axiom.…`"
        );
    }
}

/// `F` passes on a type and the module of its name from below a private `mod` line. A refusal names that module by the path that led to it, which the file can write.
#[test]
fn a_module_behind_a_private_mod_line_is_named_by_the_path_that_led_to_it() {
    let files = [
        (
            "F",
            "mod Defs\npub use F.Defs.TD as T\npub from F.Defs.TD use T\n",
        ),
        ("F.Defs", "pub mod TD\n"),
        ("F.Defs.TD", "pub data T : Type 0 where\n  mk : T\n"),
    ];
    let has_no = "module `F.T` has no `nope` that can be named from here";
    let term = |header: &str, term: &str| format!("{header}\n\nx : Type 0\nx = {term}\n");
    for (entry, says) in [
        (term("use F.T", "T.nope"), format!("`T.nope`: {has_no}")),
        (
            term("use F.T\nfrom F use T", "T.nope"),
            format!("`T.nope`: {has_no}"),
        ),
        (
            term("use F.T as U", "U.nope"),
            format!("`U.nope`: {has_no}"),
        ),
        (
            term("use F as G", "G.T.nope"),
            format!("`G.T.nope`: {has_no}"),
        ),
        (term("", "F.T.nope"), format!("`F.T.nope`: {has_no}")),
        (
            term("", "package.F.T.nope"),
            format!("`package.F.T.nope`: {has_no}"),
        ),
        (
            term("use F.T", "T.mk.nope"),
            "`T.mk.nope`: `mk` in module `F.T` is a constructor, which has no members".into(),
        ),
        ("from F.T use nope\n".into(), has_no.into()),
        ("from F use T.nope\n".into(), has_no.into()),
    ] {
        assert_eq!(found(&files, "M", &entry).2, says, "{entry}");
    }
}

/// The two forms of the hint on `Prim` that only a host's term meets: there a path leads into `Prim.Axiom` only if a line names that module.
#[test]
fn a_hosts_term_is_told_how_to_name_the_axioms_module() {
    use crate::session::entry::{Entry, GuestScope, ImportLine};
    use crate::span::Span;
    // (`host`: the host's text, a `use` tree or nothing, then a semicolon, then the term)
    let of_prim = |host: String| {
        antt_terms::with_large_stack(move |stack| {
            let lines = [ImportLine::new("Prim.Axiom", Span::default())];
            let mut resolve = MemoryModules(Map::default());
            let opts = CheckOptions::on(stack);
            let mut entry = Entry::open("Host", &lines, &mut resolve, opts).expect("it opens");
            let semicolon = host.find(';').expect("a semicolon");
            let tree = crate::plugin::use_tree_at(&host, Span::new(0, semicolon), stack);
            let scope = GuestScope {
                uses: tree.unwrap_or_default(),
                ..GuestScope::default()
            };
            let mut names = crate::names::NameTable::unbranded(&host);
            let mut g = entry.builder().group(&[], &[]);
            let term = Span::new(semicolon + 1, host.len());
            let refused = (entry.term(&mut names, &mut g, term, &scope)).expect_err(&host);
            let Some(Matter::Scope(finding)) = refused.message.matter() else {
                panic!("no matter: {}", refused.message)
            };
            match &**finding {
                Finding::NoSuchNameBehindAModule {
                    hint: Some(hint), ..
                } => ((**hint).clone(), refused.message.finding()),
                other => panic!("{other:?}"),
            }
        })
    };
    let (hint, words) = of_prim(";Prim.Axiom.Lem".into());
    let add = crate::message::Import::module("Prim.Axiom");
    let hint_of = |hint| Hint::OfPrim { hint };
    assert_eq!(hint, hint_of(PrimHint::AxiomIsNotOpen { add }));
    assert_eq!(
        words,
        "`Prim.Axiom.Lem`: module `Prim` has no `Axiom` that can be named from here (`Prim.Axiom` is the built-in axiom module, which — unlike `Prim` — is not open: add `use Prim.Axiom` to write `Axiom.…`, or `from Prim.Axiom use …`)"
    );
    // (the name under which the module is brought in may be its own)
    for (tree, under) in [
        ("Prim.Axiom as Ax", "Ax"),
        ("Prim.Axiom as «in»", "«in»"),
        ("Prim.Axiom", "Axiom"),
    ] {
        let (hint, words) = of_prim(format!("{tree};Prim.Axiom"));
        let Hint::OfPrim {
            hint: PrimHint::AxiomIsBroughtInAs { alias },
        } = &hint
        else {
            panic!("{hint:?}")
        };
        assert_eq!(item(alias), (None, None, under));
        assert_eq!(
            words,
            format!(
                "`Prim.Axiom`: module `Prim` has no `Axiom` that can be named from here (`Prim.Axiom`, the built-in axiom module, is brought in here as `{under}`: write `{under}.…`)"
            )
        );
    }
}

#[test]
fn a_path_with_no_braces_names_a_module() {
    // an item of a module; a member of an item, which goes into the list with its item, so that a module stands before it; behind `package.`, with marks and a new name
    for (entry, path, flags, stood, name, written, says) in [
        (
            "use L.A.helper\n",
            "helper",
            "b",
            "L.A",
            (Some("L.A.helper"), Some("L.A"), "helper"),
            ("", ("L.A", "L.A"), "helper", None),
            "`L.A.helper` is no module: `use a.b` brings a module, and anything else is brought by `from a use b`. Write `from L.A use helper`",
        ),
        (
            "use L.A.N.s\n",
            "N.s",
            "b",
            "L.A",
            (Some("L.A.s"), Some("L.A"), "s"),
            ("", ("L.A", "L.A"), "N.s", None),
            "`L.A.N.s` is no module: `use a.b` brings a module, and anything else is brought by `from a use b`. Write `from L.A use N.s`",
        ),
        (
            "unfoldable pub use package.L.A.open-two as o\n",
            "open-two",
            "pub",
            "L.A",
            (Some("L.A.open-two"), Some("L.A"), "open-two"),
            ("up", ("L.A", "package.L.A"), "open-two", Some("o")),
            "`L.A.open-two` is no module: `use a.b` brings a module, and anything else is brought by `from a use b`. Write `unfoldable pub from package.L.A use open-two as o`",
        ),
    ] {
        let (_, code, words, finding) = found(&lib(), "L.A.Sub", entry);
        let Finding::EndsAtNoModule { leaf: l, write } = &finding else {
            panic!("{finding:?}")
        };
        assert_eq!(code, "use-line-for-a-module-ends-at-no-module");
        let l = leaf(l, entry);
        assert_eq!(
            (l.0, l.1, &*l.3, l.5, l.6),
            (
                (Some("L.A"), "L.A"),
                path,
                flags,
                (Some(stood), stood),
                name
            ),
            "{entry}"
        );
        let (marks, before, last, renamed) = line(write.as_ref().expect("it is written"));
        assert_eq!((&*marks, before, last, renamed), written, "{entry}");
        assert_eq!(words, says);
    }
}

/// The line that [`a_path_with_no_braces_names_a_module`] says to write for a member is admitted, and brings the member under the spelling that the line with the item before the list
/// brings it under. So too where the table has an item and a module's row of the item's spelling: the item's members come first.
#[test]
fn a_member_in_braces_with_its_item_is_brought_as_behind_its_item() {
    let files = [
        ("L", "pub mod A\npub mod B\npub mod N\n"),
        ("L.A", "pub data N : Type 0 where\n  z : N\n  s : N → N\n"),
        // (an item `N`, with its constructors, and a module's row `N`)
        ("L.B", "pub from L.A use N, z, s\npub use L.N\n"),
        ("L.N", ""),
    ];
    for module in ["L.A", "L.B"] {
        for bring in [
            format!("from {module} use N.s"),
            format!("from {module}.N use s"),
            format!("from {module} use N.s\nfrom {module}.N use s"),
        ] {
            let entry = format!("use L.A as Q\n{bring}\n\nt : Q.N → Q.N\nt = s\n");
            let c = run_as(&files, "M", &entry);
            let wrong = (c.stopped.as_ref())
                .or_else(|| c.decls.iter().find_map(|d| d.errors.first()))
                .map(|e| e.words());
            assert_eq!(wrong, None, "{entry}");
        }
    }
}

/// A line that is refused for its module: the finding holds the refusal, which says all of it.
#[test]
fn a_refused_import_is_a_finding() {
    let files = [
        ("L", "pub mod A\nmod Hid\npub mod X\n"),
        ("L.A", "pub mod Sub\n"),
        ("L.A.Sub", "pub mod Deep\n"),
        ("L.A.Sub.Deep", ""),
        ("L.Hid", ""),
        ("L.X", ""),
    ];
    // a module that the file may not name; a path that leads nowhere; a module that is not passed on; syntax of a module that has no plug-in
    for (name, entry, at, written, why) in [
        ("M", "use L.Hid\n", "L.Hid", "L.Hid", "private"),
        (
            "M",
            "use Nope.K\n",
            "Nope.K",
            "Nope.K",
            "neither-child-nor-name",
        ),
        ("L.X", "pub use L.Hid\n", "L.Hid", "L.Hid", "not-passed-on"),
        ("M", "from L.A use syntax ⟦◌⟧\n", "L.A", "L.A", "no-plugin"),
    ] {
        let (stands_at, code, words, finding) = found(&files, name, entry);
        let Finding::ImportRefused { refused, by_a_glob } = &finding else {
            panic!("{finding:?}")
        };
        assert_eq!((&*stands_at, code), (at, "import-refused"), "{entry}");
        assert_eq!(
            (
                &*refused.written,
                refused.from.as_deref(),
                refused.why.name()
            ),
            (written, Some(name), why),
            "{entry}"
        );
        assert_eq!(by_a_glob, &None, "{entry}");
        assert_eq!(words, refused.words(), "{entry}");
    }
    // (`by_a_glob`, which takes a project's files: `super::modules::no_use_path_begins_with_a_name_that_only_a_glob_brings`)
    // Where the text uses the syntax, the lexer refuses first, and the error and its finding are the parser's: the refusal in it makes no message by itself.
    let entry = "from L.A use syntax ⟦◌⟧\n\nt : Type 0\nt = ⟦ x ⟧\n";
    let c = run_as(&files, "M", entry);
    let e = c.stopped.as_ref().expect(entry);
    let Some(matter @ Matter::Parse(finding)) = e.message.matter() else {
        panic!("no matter of the parser's: {}", e.words())
    };
    let crate::matter::parse::Finding::NoPlugInForAnImportedSyntax { refused, .. } = &**finding
    else {
        panic!("{finding:?}")
    };
    assert_eq!(
        (matter.kind(), matter.code(), e.reclassed()),
        (e.kind.clone(), "no-plug-in-for-an-imported-syntax", false)
    );
    assert_eq!(
        (
            &*refused.written,
            refused.from.as_deref(),
            refused.why.name()
        ),
        ("L.A", None, "no-plugin")
    );
    assert_eq!(e.message.finding(), refused.words());
}

/// A dotted name whose way a module bars, in a term and after `unfolding`: the finding holds the name, the module by its whole name, and the reason.
#[test]
fn a_module_that_bars_a_path() {
    let files = [
        ("L", "pub mod A\nmod Hid\n"),
        ("L.A", "mod Low\n"),
        ("L.A.Low", "pub t : Type 1\nt = Type 0\n"),
        ("L.Hid", "pub mod Deep\n"),
        ("L.Hid.Deep", "pub t : Type 1\nt = Type 0\n"),
    ];
    // behind `package.`; below a module that a line brings; the same on an `unfolding` line
    for (entry, at, name, bars, why) in [
        (
            "x : Type 1\nx = package.L.Hid.Deep.t\n",
            "package.L.Hid.Deep.t",
            "package.L.Hid.Deep.t",
            "L.Hid",
            "private",
        ),
        (
            "use L.A\n\nx : Type 1\nx = A.Low.t\n",
            "A.Low.t",
            "A.Low.t",
            "L.A.Low",
            "private",
        ),
        (
            "use L.A\n\nx : Type 1\nunfolding A.Low.t\nx = Type 0\n",
            "A.Low.t",
            "A.Low.t",
            "L.A.Low",
            "private",
        ),
    ] {
        let (stands_at, code, words, finding) = found(&files, "M", entry);
        let Finding::ModuleBarsAPath { name: n, bars: b } = &finding else {
            panic!("{entry}: {finding:?}")
        };
        assert_eq!((&*stands_at, code), (at, "module-bars-a-path"), "{entry}");
        assert_eq!(item(n), (None, None, name), "{entry}");
        assert_eq!((&*b.module, b.why.name()), (bars, why), "{entry}");
        assert_eq!(words, format!("`{name}`: {}", b.words()), "{entry}");
    }
    // below `Prim`, the module of a native extension that is known and off: the one road through `Scoper::barred_below` that is known
    /// An extension that binds nothing, and ships a module.
    #[derive(Debug)]
    struct Lends;
    impl antt_terms::native::NativeExtension for Lends {
        fn name(&self) -> &'static str {
            "lends"
        }
        fn summary(&self) -> &'static str {
            "binds nothing"
        }
        fn module(&self) -> Option<antt_terms::native::NativeModule> {
            Some(antt_terms::native::NativeModule {
                name: "Prim.Native.Lends",
                source: "pub data Lent : Type 0 where\n  lent : Lent\n",
            })
        }
    }
    static LENDS: Lends = Lends;
    static ALL: [antt_terms::native::ExtensionRef; 1] = [&LENDS];
    let entry = "t : Type 0\nt = Prim.Native.Lends.Lent\n";
    let c = antt_terms::with_large_stack(move |stack| {
        let registry = antt_terms::native::NativeRegistry::new(&ALL);
        check_with(
            entry,
            "L.Main",
            &mut MemoryModules(Map::default()),
            CheckOptions {
                natives: antt_terms::native::NativeSet::none_of(registry),
                ..CheckOptions::on(stack)
            },
        )
    });
    let e = (c.decls.iter().find_map(|d| d.errors.first())).expect("refused");
    let Some(Matter::Scope(finding)) = e.message.matter() else {
        panic!("no matter: {}", e.words())
    };
    let Finding::ModuleBarsAPath { name, bars } = &**finding else {
        panic!("{finding:?}")
    };
    assert_eq!(
        (
            e.span.text(entry),
            item(name),
            &*bars.module,
            bars.why.name()
        ),
        (
            "Prim.Native.Lends.Lent",
            (None, None, "Prim.Native.Lends.Lent"),
            "Prim.Native.Lends",
            "in-words"
        )
    );
}

/// A dotted name before whose last dot nothing that has members is in scope: the three pieces of the author's text, and what else is known. (The forms that only a host's term draws:
/// `super::scope`, `super::entry`, `super::attack_priv` hold their words.)
#[test]
fn nothing_before_the_dot_is_in_scope() {
    use crate::matter::scope::{FurtherOfADottedName as Further, ThroughTheModule, WholePath};
    let files = [
        ("L", "pub mod A\npub mod B\nmod Hid\n"),
        ("L.A", "pub mod Nat\n"),
        ("L.B", "pub mod Nat\n"),
        ("L.A.Nat", "pub data P : Type 0 where\n  a : P\n"),
        (
            "L.B.Nat",
            "pub data Q : Type 0 where\n  b : Q\n\npub b2 : Q\nb2 = b\n",
        ),
        ("L.Hid", "pub mod Deep\n"),
        ("L.Hid.Deep", "pub t : Type 1\nt = Type 0\n"),
    ];
    let drawn = |entry: &str| {
        let (stands_at, code, words, finding) = found(&files, "M", entry);
        let Finding::NothingBeforeTheDotIsInScope { what } = finding else {
            panic!("{entry}: {finding:?}")
        };
        assert_eq!(code, "nothing-before-the-dot-is-in-scope", "{entry}");
        let (name, before, last) = (item(&what.name), item(&what.before), item(&what.last));
        assert_eq!(name, (None, None, &*stands_at), "{entry}");
        assert_eq!(
            format!("{}.{}", before.2, last.2),
            stands_at,
            "{entry}: {before:?} {last:?}"
        );
        assert_eq!(
            (before.0, before.1, last.0, last.1),
            (None, None, None, None)
        );
        let begins = format!(
            "`{stands_at}`: no module, record or data type `{}` is in scope",
            before.2
        );
        let rest = words
            .strip_prefix(&begins)
            .unwrap_or_else(|| panic!("{words}"));
        (stands_at.clone(), rest.to_string(), what.further.clone())
    };

    // a whole path that a module bars; one by which no module is found
    let (at, _, further) = drawn("x : Type 1\nx = L.Hid.Deep.t\n");
    let Further::MayBeAWholePath { path } = &further else {
        panic!("{further:?}")
    };
    let WholePath::AModuleBarsIt { bars } = &**path else {
        panic!("{path:?}")
    };
    assert_eq!(
        (&*at, &*bars.module, bars.why.name()),
        ("L.Hid.Deep.t", "L.Hid", "private")
    );
    let (at, _, further) = drawn("x : Type 1\nx = L.Nope.t\n");
    let Further::MayBeAWholePath { path } = &further else {
        panic!("{further:?}")
    };
    let WholePath::OfNoModule { path } = &**path else {
        panic!("{path:?}")
    };
    assert_eq!((&*at, item(path)), ("L.Nope.t", (None, None, "L.Nope")));

    // the last name of a module that a line names: by its whole path; by the name under which it is brought in; by a line to add
    let ends_so = |entry: &str| {
        let (_, rest, further) = drawn(entry);
        let Further::LastNameOfAModule { module: m, write } = further else {
            panic!("{entry}: {further:?}")
        };
        (rest, module(&m).0.map(str::to_string), write)
    };
    let (rest, whole, write) =
        ends_so("from L.A.Nat use P\nfrom L.B.Nat use Q\nx : Q\nx = Nat.b2\n");
    assert_eq!(
        (&*rest, whole.as_deref()),
        (
            "; a `use` line of this file names the module `L.B.Nat`: write `L.B.Nat.b2`",
            Some("L.B.Nat")
        )
    );
    assert!(
        matches!(write, ThroughTheModule::ByItsWholePath),
        "{write:?}"
    );
    let (rest, whole, write) = ends_so("use L.B.Nat as N\nx : N.Q\nx = Nat.b2\n");
    assert_eq!(
        (&*rest, whole.as_deref()),
        (
            "; a `use` line of this file names the module `L.B.Nat`, which is brought in as `N`: write `N.b2`",
            Some("L.B.Nat")
        )
    );
    let ThroughTheModule::BroughtInAs { name } = &write else {
        panic!("{write:?}")
    };
    assert_eq!(item(name), (None, None, "N"));
    let (rest, whole, write) = ends_so("from Prim.Axiom use Ac\nx : Type 1\nx = Axiom.Lem {0}\n");
    assert_eq!(
        (&*rest, whole.as_deref()),
        (
            "; a `use` line of this file names the module `Prim.Axiom`: add `use Prim.Axiom`, if `Axiom` names nothing else in this file",
            Some("Prim.Axiom")
        )
    );
    let ThroughTheModule::AddALine { add } = &write else {
        panic!("{write:?}")
    };
    assert_eq!(
        (
            &*add.module,
            &*add.path,
            add.names.is_empty(),
            &add.module_as
        ),
        ("Prim.Axiom", "Prim.Axiom", true, &None)
    );

    // an opener of another language; and nothing more
    let (at, rest, further) = drawn("x : Type 0 → Type 0\nx = λy.y\n");
    assert!(
        matches!(further, Further::AnOpenerOfAnotherLanguage),
        "{further:?}"
    );
    assert_eq!(&*at, "λy.y");
    assert_eq!(
        rest,
        format!(
            "; {}",
            crate::habits::way_of_an_opener("λy").expect("an opener")
        )
    );
    let (at, rest, further) = drawn("x : Type 1\nx = nothing.t\n");
    assert!(
        matches!(further, Further::PerhapsABindersDot),
        "{further:?}"
    );
    assert_eq!(
        (&*at, &*rest),
        (
            "nothing.t",
            " (a binder's dot is followed by a space: `nothing. t`)"
        )
    );
    // the last part of an operator
    let ops = "⟨◌⟩ : Type 0 → Type 0\n⟨ a ⟩ = a\n\n◌on◌ton : Type 0 → Type 0 → Type 0\n◌on◌ton a b = a\n\n◌Nat : Type 0 → Type 0\n◌Nat a = a\n\n";
    for (term, ends) in [
        ("⟨ ⊥ ⟩.0", "put that in parentheses: `(… ⟩).0`"),
        ("on.a", "is followed by a space: `on. a`)"),
        ("Nat.b2", "write `L.B.Nat.b2`"),
    ] {
        let (_, rest, _) = drawn(&format!(
            "from L.B.Nat use Q\n\n{ops}x : Type 0\nx = {term}\n"
        ));
        assert!(rest.ends_with(ends), "{term}: {rest}");
    }
}

/// A projection from a name that nothing binds is told what the name alone would be told.
#[test]
fn a_projection_from_what_is_not_in_scope_is_told_of_its_first_name() {
    let record =
        "record R : Type 1 where\n  f : Type 0\n\nthe_record : R → R\nthe_record r = r\n\n";
    for (text, said) in [
        (
            "a : (r : R) → Type 0\na = λ s. r.f\n",
            "`r` is not in scope: `a`",
        ),
        (
            "a : Type 0\na = later.f\n\nlater : R\nlater = ?\n",
            "`later` is not in scope: the file declares it further down",
        ),
        (
            "a : Type 0\na = the_recrd.f\n",
            "`the_recrd` is not in scope",
        ),
        (
            "a : Type 0\na = ?h.f\n",
            "give it a type first: `let x : A = ? in x.f`",
        ),
    ] {
        let (_, _, words, _) = found(&[], "M", &format!("{record}{text}"));
        assert!(words.contains(said), "{words}");
    }
}

/// A dotted name that begins with a module's whole path, behind a data type of the file's own that is spelled like the library.
#[test]
fn a_declaration_that_hides_a_library() {
    use crate::matter::scope::PastWhatHidesIt;
    let files = [
        ("L", "pub mod Nat\n"),
        (
            "L.Nat",
            "pub data P : Type 0 where\n  a : P\n\npub a2 : P\na2 = a\n",
        ),
    ];
    const OWN: &str = "pub data L : Type 0 where\n  mk : L\n\n";
    let drawn = |entry: &str| {
        let (stands_at, code, words, finding) = found(&files, "M", entry);
        let Finding::DeclarationHidesALibrary { what } = finding else {
            panic!("{entry}: {finding:?}")
        };
        assert_eq!(
            (&*stands_at, code),
            ("L.Nat.P", "declaration-hides-a-library"),
            "{entry}"
        );
        assert_eq!(
            (item(&what.name), item(&what.first), item(&what.rest)),
            (
                (None, None, "L.Nat.P"),
                (None, None, "L"),
                (None, None, "P")
            ),
            "{entry}"
        );
        assert_eq!(module(&what.module), (Some("L.Nat"), "L.Nat"), "{entry}");
        let begins = "`L.Nat.P`: `L` is a declaration of this file here, and hides the library of that name, so `L.Nat` is not read as a module's whole path; ";
        let rest = words
            .strip_prefix(begins)
            .unwrap_or_else(|| panic!("{words}"));
        (rest.to_string(), what.write.clone())
    };
    // no line brings the module in under a name; one does
    let (rest, write) = drawn(&format!(
        "from package.L.Nat use a2\n\n{OWN}x : Type 0\nx = L.Nat.P\n"
    ));
    assert_eq!(
        rest,
        "add `use package.L.Nat as X`, with a name `X` that is free here, and write `X.P`"
    );
    let PastWhatHidesIt::AddALine { add } = &write else {
        panic!("{write:?}")
    };
    assert_eq!(
        (&*add.module, add.behind_package, add.renamed.as_deref()),
        ("L.Nat", true, Some("X"))
    );
    let (rest, write) = drawn(&format!(
        "use package.L.Nat as N\n\n{OWN}x : Type 0\nx = L.Nat.P\n"
    ));
    assert_eq!(rest, "write `N.P`");
    let PastWhatHidesIt::ByTheNameOfTheModule { name } = &write else {
        panic!("{write:?}")
    };
    assert_eq!(item(name), (None, None, "N"));
}

/// What another module keeps to itself: a definition that is named after `unfolding` or `unfold … in`, and a record's field, by the three roads on which the scope checker meets one. (The
/// elaborator makes the second finding too, of a projection, and does not know the module: `super::visibility`.)
#[test]
fn a_private_name_after_unfolding_and_a_private_field() {
    let files = [
        ("L", "pub mod A\n"),
        (
            "L.A",
            "hid : Type 1\nhid = Type 0\n\npub record P : Type 1 where\n  pub fst : Type 0\n  snd : Type 0\n\npub mk : Type 0 → P\nmk X = record { fst = X; snd = X }\n",
        ),
    ];
    use crate::matter::scope::UnfoldWord;
    for (entry, word) in [
        (
            "use L.A\n\nx : Type 1\nunfolding A.hid\nx = Type 0\n",
            UnfoldWord::Unfolding,
        ),
        (
            "use L.A\n\nx : Type 1\nx = unfold A.hid in Type 0\n",
            UnfoldWord::Unfold,
        ),
    ] {
        let (stands_at, code, words, finding) = found(&files, "M", entry);
        let Finding::NamedToUnfoldIsPrivate {
            name,
            after,
            private_to,
            a_block: false,
        } = &finding
        else {
            panic!("{entry}: {finding:?}")
        };
        assert_eq!(*after, word, "{entry}");
        assert_eq!(
            (&*stands_at, code),
            ("A.hid", "named-to-unfold-is-private"),
            "{entry}"
        );
        assert_eq!(item(name), (None, None, "A.hid"), "{entry}");
        assert_eq!(module(private_to), (Some("L.A"), "L.A"), "{entry}");
        assert_eq!(
            words,
            "`A.hid` cannot be named here: it is private to `L.A` and the modules below it; to be named from here it wants `pub` where `L.A` declares it or brings it in",
            "{entry}"
        );
    }
    // (A module's name that wants an escape is stated with it: a text reads `package.Own` as the root `package` and then `Own`, another module.)
    let escaped = [
        ("package", "pub mod Own\n"),
        ("package.Own", "ph : Type 1\nph = Type 0\n"),
    ];
    let entry = "use «package».Own\n\nu : Type 1\nunfolding Own.ph\nu = Type 0\n";
    let (_, _, words, finding) = found(&escaped, "M", entry);
    let Finding::NamedToUnfoldIsPrivate { private_to, .. } = &finding else {
        panic!("{finding:?}")
    };
    assert_eq!(module(private_to), (Some("package.Own"), "«package».Own"));
    assert_eq!(
        words,
        "`Own.ph` cannot be named here: it is private to `«package».Own` and the modules below it; to be named from here it wants `pub` where `«package».Own` declares it or brings it in"
    );
    // (So does the one sentence with this ending that is still words alone, a glob's.)
    let deeper = [
        ("package", "pub mod Own\n"),
        ("package.Own", "pub mod K\n"),
        ("package.Own.K", "hk : Type 1\nhk = Type 0\n"),
    ];
    let c = run_as(&deeper, "M", "from «package».Own.K.hk use *\n");
    let said = c.stopped.as_ref().expect("stopped").words().into_owned();
    assert!(
        said.ends_with("module `«package».Own.K` has no `hk` that can be named from here: it is private to `«package».Own.K` and the modules below it; to be named from here it wants `pub` where `«package».Own.K` declares it or brings it in"),
        "{said}"
    );
    // a leaf's member; `R.f` in a term
    for (entry, at, stated) in [
        ("from L.A use P.snd\n", "P.snd", "P"),
        (
            "from L.A use P\n\nx : P → Type 0\nx = P.snd\n",
            "P.snd",
            "P",
        ),
        // (behind a module's name the sentence states the record by its own name)
        ("use L.A\n\nx : A.P → Type 0\nx = A.P.snd\n", "A.P.snd", "P"),
    ] {
        let (stands_at, code, words, finding) = found(&files, "M", entry);
        let Finding::PrivateField {
            field,
            record,
            module: home,
        } = &finding
        else {
            panic!("{entry}: {finding:?}")
        };
        assert_eq!((&*stands_at, code), (at, "private-field"), "{entry}");
        assert_eq!(
            item(field),
            (Some("L.A.P.snd"), Some("L.A"), "snd"),
            "{entry}"
        );
        assert_eq!(
            item(record),
            (Some("L.A.P"), Some("L.A"), stated),
            "{entry}"
        );
        assert_eq!(
            home.as_deref().map(module),
            Some((Some("L.A"), "L.A")),
            "{entry}"
        );
        assert_eq!(
            words,
            format!(
                "the field `snd` of record `{stated}` is private to the record's module and the modules below it; to be named from here it wants `pub` in the record's declaration (`pub snd : …`)"
            ),
            "{entry}"
        );
    }
}

/// What is named after `unfolding` or `unfold` and has no body to open: a name that is written like a member, in its four kinds, and what a module has that is no definition. And a
/// numbered field that a leaf brings under no name. Every field, and the sentence whole.
#[test]
fn what_is_named_to_unfold_and_has_no_body() {
    use crate::matter::scope::{OwnerKind, UnfoldWord, WrittenLikeAMember as Is};
    let files = [
        ("L", "pub mod Low\n"),
        (
            "L.Low",
            "pub data N : Type 0 where\n  z : N\n  s : N → N\n\npub record VR : Type 0 where\n  pub 0 : N\n  pub 1 : N\n",
        ),
    ];
    const HEAD: &str = "use L.Low\nfrom L.Low use N\n\nrecord R : Type 0 where\n  f : N\n\n";
    let remove = |word: &str| format!("remove it, and the `{word}` too if it names nothing else");
    for (rest, name, word, (kind, owner, whole), it_is, said) in [
        (
            "x : N\nunfolding N.z\nx = N.z\n",
            "N.z",
            UnfoldWord::Unfolding,
            (OwnerKind::DataType, "N", Some("L.Low.N")),
            Is::AConstructor,
            format!(
                "`N.z` is a constructor of data type `N`, and a constructor has no body to unfold: {}",
                remove("unfolding")
            ),
        ),
        (
            "x : N\nx = unfold Low.N.z in N.z\n",
            "Low.N.z",
            UnfoldWord::Unfold,
            (OwnerKind::DataType, "Low.N", Some("L.Low.N")),
            Is::AConstructor,
            format!(
                "`Low.N.z` is a constructor of data type `Low.N`, and a constructor has no body to unfold: {}",
                remove("unfold")
            ),
        ),
        (
            "x : N\nunfolding R.f\nx = N.z\n",
            "R.f",
            UnfoldWord::Unfolding,
            (OwnerKind::Record, "R", Some("M.R")),
            Is::Generated,
            format!(
                "`R.f` is generated for record `R` and computes everywhere, so it needs no `unfolding`: {}",
                remove("unfolding")
            ),
        ),
        (
            "x : N\nx = unfold N.below in N.z\n",
            "N.below",
            UnfoldWord::Unfold,
            (OwnerKind::DataType, "N", Some("L.Low.N")),
            Is::ADerivedName,
            format!(
                "`N.below` is a name for a definition that antt derives for a data type, and such a definition computes everywhere, so it needs no `unfold`: {}",
                remove("unfold")
            ),
        ),
        (
            "x : N\nunfolding N.nope\nx = N.z\n",
            "N.nope",
            UnfoldWord::Unfolding,
            (OwnerKind::DataType, "N", Some("L.Low.N")),
            Is::NoMember,
            "`N.nope` names nothing: data type `N` has no such member".to_string(),
        ),
    ] {
        let entry = format!("{HEAD}{rest}");
        let (stands_at, code, words, finding) = found(&files, "M", &entry);
        let Finding::NamedToUnfoldIsWrittenLikeAMember {
            name: n,
            after,
            of,
            it_is: is,
        } = &finding
        else {
            panic!("{entry}: {finding:?}")
        };
        assert_eq!(
            (&*stands_at, code),
            (name, "named-to-unfold-is-written-like-a-member"),
            "{entry}"
        );
        assert_eq!(item(n), (None, None, name), "{entry}");
        assert_eq!((after, is, &of.kind), (&word, &it_is, &kind), "{entry}");
        assert_eq!(
            (of.item.whole(), of.item.spelled()),
            (whole, owner),
            "{entry}"
        );
        assert_eq!(words, said, "{entry}");
    }
    // (Where a module has the type's name, and has such a definition, the way to that one follows as advice, which is still words: the message says more than its matter.)
    let shared = [(
        "c.W",
        "pub data W : Type 0 where\n  w : W\n\nunfoldable pub diag : Type 1\ndiag = Type 0\n",
    )];
    let entry = "from c.W use W\n\nx : Type 1\nunfolding W.diag\nx = Type 0\n";
    let c = run_as(&shared, "c.App", entry);
    let e = (c.decls.iter().find_map(|d| d.errors.first())).expect("refused");
    let Some(Matter::Scope(finding)) = e.message.matter() else {
        panic!("no matter: {}", e.words())
    };
    assert!(
        matches!(
            &**finding,
            Finding::NamedToUnfoldIsWrittenLikeAMember {
                it_is: Is::ADerivedName,
                ..
            }
        ),
        "{finding:?}"
    );
    assert_eq!(e.message.since(), Since::SaysMore, "{}", e.words());
    assert!(e.message.advice().is_some(), "{}", e.words());
    for (rest, word, said) in [
        (
            "x : N\nunfolding Low.N\nx = N.z\n",
            UnfoldWord::Unfolding,
            "`Low.N` is not a definition that can be named here: `unfolding` names definitions",
        ),
        (
            "x : N\nx = unfold Low.N in N.z\n",
            UnfoldWord::Unfold,
            "`Low.N` is not a definition that can be named here: `unfold` names definitions",
        ),
    ] {
        let entry = format!("{HEAD}{rest}");
        let (stands_at, code, words, finding) = found(&files, "M", &entry);
        let Finding::NamedToUnfoldIsNoDefinitionOfItsModule { name, after } = &finding else {
            panic!("{entry}: {finding:?}")
        };
        assert_eq!(
            (&*stands_at, code),
            ("Low.N", "named-to-unfold-is-no-definition-of-its-module"),
            "{entry}"
        );
        assert_eq!(
            (item(name), after),
            ((None, None, "Low.N"), &word),
            "{entry}"
        );
        assert_eq!(words, said, "{entry}");
    }
}

/// A name that is a row of the module's table already, wanted a second time: by a declaration, by a `mod` line, by a `use` line for the module that it brings. Each with every maker
/// of a row that can be set against it: every field, and the sentence whole. (`with_a_child`: the library has a module `M.A`, whether or not a `mod` line declares it.)
#[test]
fn a_name_that_is_a_row_already_is_wanted_again() {
    use crate::matter::scope::{MadeARow as By, WantedFor as For};
    let lower = [
        ("L", "pub mod A\n"),
        ("L.A", "pub x : Type 1\nx = Type 0\n"),
    ];
    let with_a_child = [lower[0], lower[1], ("M.A", "")];
    const CODE: &str = "already-a-name-of-this-module";
    const ONE: &str = "and a module has one thing under one name; rename this declaration";
    const DECLARES: &str = "A : Type 1\nA = Type 0\n";
    for (files, entry, at, by, said) in [
        (
            &lower[..],
            "from L.A use x\n\nx : Type 1\nx = Type 0\n".to_string(),
            "x",
            By::AUseLineBringsIt,
            format!(
                "`x` is already a name of this module (a `use` line brings it), {ONE}, or bring the other in `as` another name"
            ),
        ),
        (
            &lower[..],
            format!("use L.A\n\n{DECLARES}"),
            "A",
            By::AUseLineBringsAModuleUnderIt,
            format!(
                "`A` is already a name of this module (a `use` line brings a module under it), {ONE}, or bring the other in `as` another name"
            ),
        ),
        (
            &with_a_child[..],
            "mod A\n\nrecord A : Type 0 where\n".to_string(),
            "A",
            By::AModLineDeclaresAChild,
            format!(
                "`A` is already a name of this module (a `mod` line declares a child module of that name), {ONE} or the child module (only a definition or an axiom may be spelled like a child)"
            ),
        ),
        (
            &with_a_child[..],
            DECLARES.to_string(),
            "A",
            By::TheLibraryHasAChild,
            format!(
                "`A` is already a name of this module (the library has a child module of that name), {ONE} or the child module"
            ),
        ),
    ] {
        let (stands_at, code, words, finding) = found(files, "M", &entry);
        let Finding::AlreadyANameOfThisModule {
            name,
            made_by,
            wanted_for: For::ADeclaration,
        } = &finding
        else {
            panic!("{entry}: {finding:?}")
        };
        assert_eq!((&*stands_at, code), (at, CODE), "{entry}");
        assert_eq!((item(name), made_by), ((None, None, at), &by), "{entry}");
        assert_eq!(words, said, "{entry}");
    }
    // (the name is looked at before the child's file is: there is none here)
    for (entry, at, by, said) in [
        (
            "from L.A use x\nmod x\n",
            "x",
            By::AUseLineBringsIt,
            "`x` is already a name of this module (a `use` line brings it), so the child module `x` cannot have it too; rename one of the two",
        ),
        (
            "use L.A\nmod A\n",
            "A",
            By::AUseLineBringsAModuleUnderIt,
            "`A` is already a name of this module (a `use` line brings a module under it), so the child module `A` cannot have it too; rename one of the two",
        ),
    ] {
        let (stands_at, code, words, finding) = found(&lower, "M", entry);
        let Finding::AlreadyANameOfThisModule {
            name,
            made_by,
            wanted_for: For::AModLine,
        } = &finding
        else {
            panic!("{entry}: {finding:?}")
        };
        assert_eq!((&*stands_at, code), (at, CODE), "{entry}");
        assert_eq!((item(name), made_by), ((None, None, at), &by), "{entry}");
        assert_eq!(words, said, "{entry}");
    }
    for (entry, by, said) in [
        (
            "mod A\nuse L.A\n",
            By::AModLineDeclaresAChild,
            "`A` is already a name of this module (a `mod` line declares a child module of that name); bring the module in under another name (`use L.A as …`)",
        ),
        (
            "use L.A\n",
            By::TheLibraryHasAChild,
            "`A` is already a name of this module (the library has a child module of that name); bring the module in under another name (`use L.A as …`)",
        ),
    ] {
        let (stands_at, code, words, finding) = found(&with_a_child, "M", entry);
        let Finding::AlreadyANameOfThisModule {
            name,
            made_by,
            wanted_for: For::AModuleBrought { write },
        } = &finding
        else {
            panic!("{entry}: {finding:?}")
        };
        assert_eq!((&*stands_at, code), ("L.A", CODE), "{entry}");
        assert_eq!((item(name), made_by), ((None, None, "A"), &by), "{entry}");
        assert_eq!(
            **write,
            crate::message::Import::module("L.A")
                .by_the_path("L.A")
                .renamed("…"),
            "{entry}"
        );
        assert_eq!(words, said, "{entry}");
    }
}

/// The value of an `open` line is a term, and is refused as a term is.
#[test]
fn the_value_of_an_open_line_is_refused_as_a_term_is() {
    let files = [
        ("L", "pub mod A\n"),
        ("L.A", "pub record R : Type 1 where\n  pub fld : Type 0\n"),
    ];
    for value in ["nope", "A.nope", "lib.Nope.v", "A.R.none"] {
        let told = |text: String| {
            let (stands_at, code, words, _) = found(&files, "M", &format!("use L.A\n\n{text}\n"));
            (stands_at, code, words)
        };
        assert_eq!(
            told(format!("open {value} use fld")),
            told(format!("t : A.R\nt = {value}"))
        );
    }
}

/// A module's name stands in a sentence as a text writes it: a child called `in` is `«in»`, and a library called `package` is `«package»`, or the reader who
/// copies the name gets a parse error. A file's name stays as the folder has it.
#[test]
fn a_modules_name_is_stated_as_a_text_writes_it() {
    let lower = [
        ("L", "pub mod A\n"),
        ("L.A", "pub «in» : Type 1\n«in» = Type 0\n"),
    ];
    let told = |files: &[(&str, &str)], module: &str, entry: &str| {
        let c = run_as(files, module, entry);
        let stopped = c.stopped.iter().map(|e| e.words().into_owned());
        let refused = c
            .decls
            .iter()
            .flat_map(|d| &d.errors)
            .map(|e| e.words().into_owned());
        stopped.chain(refused).collect::<Vec<_>>().join("\n")
    };
    for (module, entry, said) in [
        (
            "M",
            "from L.A use «in»\nmod «in»\n",
            "`«in»` is already a name of this module (a `use` line brings it), so the child module `«in»` cannot have it too; rename one of the two",
        ),
        (
            "M",
            "mod «in»\n",
            "module `M.in`: not found (no module `M.in` in this library). `mod «in»` declares the child whose text stands in this module's folder, as `in.antt` or `in/Lib.antt` (the folder is named after this file; a `Lib.antt` lies in it)",
        ),
        (
            "package",
            "mod K\n",
            "module `«package».K`: not found (no module `«package».K` in this library). `mod K` declares the child whose text stands in this module's folder, as `K.antt` or `K/Lib.antt` (the folder is named after this file; a `Lib.antt` lies in it)",
        ),
    ] {
        assert_eq!(told(&lower, module, entry), said, "{module}: {entry}");
    }
    // (a library called `package`: its modules' names in what is said of a `use` line and of a path)
    let package = [
        ("package", "pub mod B\n"),
        ("package.B", "pub data D : Type 0 where\n  d : D\n"),
    ];
    let mut wrong = Vec::new();
    for (entry, said) in [
        (
            "unfoldable use «package».B\n",
            "`«package».B` is a module: only a definition has a body to unfold, so `unfoldable` has nothing to pass on here; remove the word",
        ),
        (
            "use «package».B as q\n\nx : Type 1\nx = q.d.z\n",
            "`q.d.z`: `d` in module `«package».B` is a constructor, which has no members",
        ),
        (
            "use Prim.Native.«--x»\n",
            "`Prim.Native.«--x»`: a `Prim.Native.…` module belongs to a native extension, and this session was offered none that ships it (`antt --help` lists those that `--allow-native-ext` and the project file's \"native-extensions\" take)",
        ),
    ] {
        wrong.extend(
            (told(&package, "M", entry) != said)
                .then(|| format!("{entry}SAID {}", told(&package, "M", entry))),
        );
    }
    // (from a module of that library: a glob over a module that does not stand below it)
    let within = [
        ("package", "pub mod A\npub mod X\n"),
        ("package.A", "pub y : Type 1\ny = Type 0\n"),
    ];
    assert_eq!(
        told(&within, "package.X", "from «package».A use *\n"),
        "the glob of `«package».A` is refused: `*` brings every name of a module below the file's own, and `«package».A` does not stand below `«package».X`. Name what is wanted, `from «package».A use …`, or bring the module in, `use «package».A`"
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // (a constructor, and an operator, of a module that a `use` line names and no line brings in; a path behind `package.` that finds no module)
    let cons = [
        ("package", "pub mod A\n"),
        (
            "package.A",
            "pub data D : Type 0 where\n  z : D\n  k : D → D\n  ◌∷◌ : D → D → D\n",
        ),
    ];
    for (entry, says) in [
        (
            "use «package».A\n\nf : A.D → Type 1\nf (k x) = Type 0\n",
            "add `from «package».A use k` (module `«package».A`, which a `use` line of this file names, has one, but no line brings it in)",
        ),
        (
            "use «package».A\n\nf : A.D → Type 1\nf (x ∷ xs) = Type 0\n",
            "add `from «package».A use ◌∷◌` (module `«package».A`, which a `use` line of this file names, has it, but no line brings it in)",
        ),
        (
            "t : Type 1\nt = package.«package».A.K.D.y\n",
            "`package.«package».A.K.D.y`: no module is found by the path `«package».A.K.D`. Behind `package.` stands",
        ),
    ] {
        let said = told(&cons, "M", entry);
        assert!(said.contains(says), "{entry}{said}");
    }
    // (a name that two modules bring: `package.X` passes on one `shut` and declares another; it is refused for that, and its table keeps both)
    let twice = [
        (
            "package.A",
            "pub data K : Type 0 where\n  k : K\n\npub shut : K\nshut = k\n",
        ),
        (
            "package.X",
            "use «package».A\npub from «package».A use shut\n\npub shut : A.K\nshut = A.k\n",
        ),
    ];
    assert_eq!(
        told(
            &twice,
            "M",
            "use «package».A as «in»\nuse «package».X as «open»\nfrom «package».X use shut\n\nx : «in».K\nx = shut\n"
        ),
        "`shut` is ambiguous: brought in from `«in»` and `«open»` (2 declarations); write it qualified, or bring one of them in `as` another name"
    );
    // (two globs that bring two modules under one name)
    let two = [
        ("package.Set.Basic", "pub use «package».Other\n"),
        ("package.Set.Image", "pub use «package».Far as Other\n"),
        ("package.Other", "pub data O : Type 0 where\n  a : O\n"),
        ("package.Far", "pub data F : Type 0 where\n  f : F\n"),
    ];
    assert_eq!(
        told(
            &two,
            "package.Set",
            "from «package».Set.Basic use *\nfrom «package».Set.Image use *\n"
        ),
        "`Other` comes by two globs and means two modules: the glob of `«package».Set.Basic` brings one and that of `«package».Set.Image` brings `«package».Far`. Name the one that is meant, which covers both: `use «package».Set.Image.Other`"
    );
    // (with the child's file there: the line twice; a module brought under the child's name)
    let with_a_child = [lower[0], lower[1], ("M.in", "")];
    assert_eq!(
        told(&with_a_child, "M", "mod «in»\nmod «in»\n"),
        "`mod «in»` is written twice"
    );
    assert_eq!(
        told(&with_a_child, "M", "use L.A as «in»\n"),
        "`«in»` is already a name of this module (the library has a child module of that name); bring the module in under another name (`use L.A as …`)"
    );
}

#[test]
fn a_name_in_braces_is_an_item() {
    // a module by its own path; a row that denotes a module, behind `package.`, with `pub` and a new name; a row that passes a module on under another name, which is the name that the line
    // gives it
    for (entry, at, path, table, written, says) in [
        (
            "from L use A\n",
            "A",
            (Some("L.A"), "L.A"),
            None,
            ("", "L.A", "L.A", Some("A")),
            "`L.A` is a module, and a name in a list is an item: a module is brought by a line of its own. Write `use L.A`; or, for an item of that name in the module, `from L.A use A`",
        ),
        (
            "pub from package.L.Top use MM as X\n",
            "MM",
            (Some("L.Mid"), "L.Top.MM"),
            Some((Some("L.Top"), "L.Top")),
            ("p", "L.Mid", "package.L.Top.MM", Some("X")),
            "`L.Top.MM` is a module, and a name in a list is an item: a module is brought by a line of its own. Write `pub use package.L.Top.MM as X`",
        ),
        (
            "from L.Mid use AA\n",
            "AA",
            (Some("L.A"), "L.Mid.AA"),
            Some((Some("L.Mid"), "L.Mid")),
            ("", "L.A", "L.Mid.AA", Some("AA")),
            "`L.Mid.AA` is a module, and a name in a list is an item: a module is brought by a line of its own. Write `use L.Mid.AA`",
        ),
        // (a new name that wants its marks keeps them)
        (
            "from L.Mid use AA as max_len\n",
            "AA",
            (Some("L.A"), "L.Mid.AA"),
            Some((Some("L.Mid"), "L.Mid")),
            ("", "L.A", "L.Mid.AA", Some("max_len")),
            "`L.Mid.AA` is a module, and a name in a list is an item: a module is brought by a line of its own. Write `use L.Mid.AA as max_len`",
        ),
        // (under the module's own last name, which the path does not end in)
        (
            "from L.Mid use AA as A\n",
            "AA",
            (Some("L.A"), "L.Mid.AA"),
            Some((Some("L.Mid"), "L.Mid")),
            ("", "L.A", "L.Mid.AA", Some("A")),
            "`L.Mid.AA` is a module, and a name in a list is an item: a module is brought by a line of its own. Write `use L.Mid.AA as A`",
        ),
    ] {
        let (stands_at, code, words, finding) = found(&lib(), "M", entry);
        let Finding::EndsAtAModule {
            path: p,
            table: t,
            instead: ToBringTheModule::Write { write, .. },
        } = &finding
        else {
            panic!("{finding:?}")
        };
        assert_eq!(
            (&*stands_at, code),
            (at, "use-line-for-an-item-ends-at-a-module"),
            "{entry}"
        );
        assert_eq!((module(p), t.as_deref().map(module)), (path, table));
        let marks = [(write.unfoldable, "u"), (write.public, "p")];
        let marks: String = (marks.iter().filter(|(on, _)| *on).map(|(_, c)| *c)).collect();
        assert_eq!(
            (
                &*marks,
                &*write.module,
                &*write.path,
                write.module_as.as_deref()
            ),
            written,
            "{entry}"
        );
        assert_eq!(
            (&write.names[..], &write.renamed, &write.name_as),
            (&[][..], &None, &None)
        );
        assert_eq!(words, says);
    }
    // A path through a name of the file's own scope, in a file that covers the library's name: the line begins at the library, and is spelled for the file. (The sentence goes on, in
    // words, with what `Q` stands for.)
    let entry = "use package.L.A as Q\nfrom Q use Sub\n\nL : Type 1\nL = Type 0\n";
    let c = run_as(&lib(), "M", entry);
    let e = c.stopped.as_ref().expect(entry);
    let Some(Matter::Scope(finding)) = e.message.matter() else {
        panic!("no matter: {}", e.words())
    };
    let Finding::EndsAtAModule {
        instead: ToBringTheModule::Write { write, .. },
        ..
    } = &**finding
    else {
        panic!("{finding:?}")
    };
    assert_eq!(
        (
            &*write.module,
            &*write.path,
            write.behind_package,
            write.path_is_text
        ),
        ("L.A.Sub", "L.A.Sub", true, false)
    );
    let says = "`L.A.Sub` is a module, and a name in a list is an item: a module is brought by a line of its own. Write `use package.L.A.Sub`; or, for an item of that name in the module, `from package.L.A.Sub use Sub`. Here `Q` stands for";
    assert!(e.message.finding().starts_with(says), "{}", e.words());
    assert_eq!(e.message.since(), Since::SaysMore);
}

#[test]
fn the_name_that_a_leaf_gets_here_is_taken() {
    // by a child that a `mod` line declares
    let files = [("L", "pub mod A\n"), ("L.A", A), ("M.helper", "")];
    let entry = "mod helper\nfrom L.A use shut-two as helper\n";
    let (at, code, words, finding) = found(&files, "M", entry);
    let Finding::UnderAChildsName {
        leaf: l,
        local,
        given,
    } = &finding
    else {
        panic!("{finding:?}")
    };
    assert_eq!((&*at, code), ("helper", "import-under-the-name-of-a-child"));
    let l = leaf(l, entry);
    assert_eq!(
        (l.1, l.2, l.6),
        (
            "shut-two",
            Some("helper"),
            (Some("L.A.shut-two"), Some("L.A"), "shut-two")
        )
    );
    assert_eq!((item(local), *given), ((None, None, "helper"), false));
    assert_eq!(
        words,
        "`helper` is already a name of this module (it has a child module of that name); bring this name in `as` another, or rename the child module"
    );
    // by what an earlier line brought
    let entry = "from L.A use shut-two\nfrom L.A use open-two as shut-two\n";
    let (at, code, words, finding) = found(&lib(), "M", entry);
    let Finding::UnderATakenName {
        leaf: l,
        local,
        taken_by,
    } = &finding
    else {
        panic!("{finding:?}")
    };
    assert_eq!(
        (&*at, code),
        ("shut-two", "import-under-a-name-that-is-taken")
    );
    assert_eq!(
        leaf(l, entry).6,
        (Some("L.A.open-two"), Some("L.A"), "open-two")
    );
    assert_eq!(item(local), (None, None, "shut-two"));
    assert_eq!(
        item(taken_by),
        (Some("L.A.shut-two"), Some("L.A"), "shut-two")
    );
    assert_eq!(
        words,
        "`shut-two` is already brought in and names something else; bring this one in `as` another name"
    );
}

#[test]
fn two_constructors_that_cannot_share_a_name() {
    // of one type
    let entry = "use L.A as Q\nfrom L.A use N.z as t, s as t\n";
    let (_, code, words, finding) = found(&lib(), "M", entry);
    let Finding::ImportsClash { leaf: l, clash } = &finding else {
        panic!("{finding:?}")
    };
    assert_eq!(code, "imports-clash");
    let l = leaf(l, entry);
    assert_eq!(
        (l.1, l.2, l.6),
        ("s", Some("t"), (Some("L.A.s"), Some("L.A"), "s"))
    );
    assert_eq!(
        (item(&clash.was), item(&clash.is), item(&clash.under)),
        (
            (Some("L.A.z"), Some("L.A"), "Q.z"),
            (Some("L.A.s"), Some("L.A"), "Q.s"),
            (None, None, "t")
        )
    );
    let WhyTheyClash::OneType { data_type } = &clash.why else {
        panic!("{clash:?}")
    };
    assert_eq!(item(data_type), (Some("L.A.N"), Some("L.A"), "N"));
    assert_eq!(
        words,
        "`Q.z` is already brought in as `t`, so `Q.s` cannot be brought in as `t` too: both are constructors of `N`, and only the expected data type tells apart constructors that share a name; bring one of them in `as` another name, or leave one out and write it qualified"
    );
    // of two types, with two fixities
    let files = [(
        "Ops",
        "infixl 6 ◌+◌\n\npub data P : Type 0 where\n  p : P\n  ◌+◌ : P → P → P\n\npub data Q : Type 0 where\n  q : Q\n  ◌*◌ : Q → Q → Q\n",
    )];
    let (_, _, words, finding) = found(&files, "M", "from Ops use ◌+◌, ◌*◌ as ◌+◌\n");
    let Finding::ImportsClash { clash, .. } = &finding else {
        panic!("{finding:?}")
    };
    let WhyTheyClash::Fixities { was, is } = &clash.why else {
        panic!("{clash:?}")
    };
    let was = was.as_ref().expect("declared");
    assert_eq!((&was.assoc, was.level, is), (&Assoc::Left, 6, &None));
    assert_eq!(
        words,
        "`Ops.◌+◌` is already brought in as `◌+◌`, so `Ops.◌*◌` cannot be brought in as `◌+◌` too: `Ops.◌+◌` has `infixl 6` and `Ops.◌*◌` has no declared fixity, and one name has only one fixity; bring one of them in `as` another name, or leave one out and write it qualified"
    );
}

#[test]
fn a_path_that_ends_behind_an_item() {
    let entry = "from L.A use z.more\n";
    let (at, code, words, finding) = found(&lib(), "M", entry);
    let Finding::ThroughAConstructor { leaf: l, member } = &finding else {
        panic!("{finding:?}")
    };
    assert_eq!((&*at, code), ("z.more", "use-path-through-a-constructor"));
    let l = leaf(l, entry);
    assert_eq!(
        (l.1, l.5, l.6),
        ("z.more", (Some("L.A"), "L.A"), (None, None, "z"))
    );
    assert_eq!(item(member), (None, None, "more"));
    assert_eq!(
        words,
        "`z` in module `L.A` is a constructor, which has no members"
    );
    let no_item = "is no item that a `use` line can bring in";
    for (line, stood, head, member_is, why_is, says) in [
        (
            "from L.A use W.Below",
            "L.A",
            "W",
            "Below",
            NoItem::Derived,
            "`W.Below` in module `L.A` {}: it is a name for a definition that antt derives wherever it is written, if the type has one, so no module holds it. Bring `W` in and write `W.Below` where it is used",
        ),
        (
            "from L.Mid use N.s",
            "L.Mid",
            "N",
            "s",
            NoItem::ConstructorNotPassedOn,
            "`N.s` in module `L.Mid` {}: `N` has a constructor `s`, but this module does not pass it on under that name. Bring `N` in and write `N.s` where it is used",
        ),
        (
            "from L.A use M.s",
            "L.A",
            "M",
            "s",
            NoItem::NoConstructor,
            "`M.s` in module `L.A` {}: data type `M` has no constructor `s`",
        ),
        (
            "from L.A use R.g",
            "L.A",
            "R",
            "g",
            NoItem::NoField,
            "`R.g` in module `L.A` {}: record `R` has no field `g`",
        ),
        (
            "from L.A use shut-two.x",
            "L.A",
            "shut-two",
            "x",
            NoItem::NoMember,
            "`shut-two.x` in module `L.A` {}: `shut-two` has no member `x`. Such a line ends in a name of a module, a record's field or a data type's constructor",
        ),
    ] {
        let entry = format!("{line}\n");
        let (_, code, words, finding) = found(&lib(), "M", &entry);
        let Finding::EndsInNoItem {
            leaf: l,
            member,
            why,
        } = &finding
        else {
            panic!("{finding:?}")
        };
        assert_eq!(code, "use-path-ends-in-no-item");
        let whole = format!("L.A.{head}");
        let l = leaf(l, &entry);
        assert_eq!(
            (l.5, l.6),
            ((Some(stood), stood), (Some(&*whole), Some("L.A"), head)),
            "{line}"
        );
        let whole = (why_is == NoItem::ConstructorNotPassedOn).then(|| format!("L.A.{member_is}"));
        assert_eq!(
            (item(member), why),
            (
                (whole.as_deref(), whole.as_ref().map(|_| "L.A"), member_is),
                &why_is
            )
        );
        assert_eq!(words, says.replace("{}", no_item));
    }
}

/// The one case in which an item that a row denotes has no whole name: the line came with a host's term, and the module that declares the item is not among the lines that the host's entry was
/// opened with. With that module among them the item has its name.
#[test]
fn an_item_of_a_module_that_a_hosts_entry_does_not_list_has_no_whole_name() {
    use crate::session::entry::{Entry, GuestScope, ImportLine};
    use crate::span::Span;
    for (listed, whole) in [
        (&["B"][..], (None, None, "uno")),
        (&["A", "B"][..], (Some("A.one"), Some("A"), "uno")),
    ] {
        antt_terms::with_large_stack(move |stack| {
            let files = [
                (
                    "A",
                    "pub data Un : Type 0 where\n  u : Un\n\npub one : Un\none = u\n",
                ),
                ("B", "pub from A use one as uno\n"),
            ];
            let files = files.map(|(n, s)| (n.to_string(), s.to_string()));
            let lines: Vec<_> = (listed.iter())
                .map(|module| ImportLine::new(*module, Span::default()))
                .collect();
            let opts = CheckOptions::on(stack);
            let mut resolve = MemoryModules(files.into_iter().collect());
            let mut entry = Entry::open("Host", &lines, &mut resolve, opts).expect("it opens");
            let src = "Type 0";
            let scope = GuestScope {
                uses: super::leaves(&["B.{uno.more}"]),
                ..GuestScope::default()
            };
            let mut names = crate::names::NameTable::unbranded(src);
            let mut g = entry.builder().group(&[], &[]);
            let refused = (entry.term(&mut names, &mut g, Span::new(0, 6), &scope))
                .expect_err("a definition has no such member");
            let Some(Matter::Scope(finding)) = refused.message.matter() else {
                panic!("no matter: {}", refused.message)
            };
            let Finding::EndsInNoItem { leaf, .. } = &**finding else {
                panic!("{finding:?}")
            };
            assert_eq!(item(&leaf.name), whole, "{listed:?}");
            // (the modules have theirs in either case)
            assert_eq!(module(&leaf.taken_from), (Some("B"), "B"));
            assert_eq!(module(&leaf.stood_in), (Some("B"), "B"));
        });
    }
}

/// Where a refusal names "a `use` line" in passing, a host whose text calls such a line otherwise spells those words its own way.
#[test]
fn a_host_spells_the_words_for_a_use_line_its_own_way() {
    use crate::message::{Notion, Part, antt_syntax};
    let c = run_as(&lib(), "M", "from L.A use R.g\n");
    let message = &c.stopped.as_ref().expect("refused").message;
    let spelled = |line: Option<&'static str>| {
        antt_syntax::message_spelling(message, &|part| match part {
            Part::Notion(Notion::ImportLine { plural: false }) => line.map(Into::into),
            _ => None,
        })
    };
    let says = |line: &str| {
        format!(
            "`R.g` in module `L.A` is no item that a {line} can bring in: record `R` has no field `g`"
        )
    };
    assert_eq!(spelled(None), says("`use` line"));
    assert_eq!(spelled(Some("`ghost use` item")), says("`ghost use` item"));
}

/// (module, under)
fn brought(line: &ModuleBrought) -> ((Option<&str>, &str), &str) {
    (module(&line.module), item(&line.under).2)
}

#[test]
fn the_name_that_a_module_gets_here_is_taken() {
    // by another module
    let entry = "use L.A as X\nuse L.two as X\n";
    let (at, code, words, finding) = found(&lib(), "M", entry);
    let Finding::ModulesNameNamesAnother { line, holds, write } = &finding else {
        panic!("{finding:?}")
    };
    assert_eq!(
        (&*at, code),
        ("X", "module-under-the-name-of-another-module")
    );
    assert_eq!(brought(line), ((Some("L.two"), "L.two"), "X"));
    assert_eq!(module(holds), (Some("L.A"), "L.A"));
    assert_eq!(
        **write,
        crate::message::Import::module("L.two").renamed("…")
    );
    assert_eq!(
        words,
        "`X` already names module `L.A` here; choose another name (`use L.two as …`)"
    );
    // and the module has a name already
    let entry = "use L.A as X\nuse L.A as Y\n";
    let (at, code, words, finding) = found(&lib(), "M", entry);
    let Finding::ModuleHasAnotherName { line, already_as } = &finding else {
        panic!("{finding:?}")
    };
    assert_eq!(
        (&*at, code),
        ("Y", "module-is-brought-in-under-another-name")
    );
    assert_eq!(brought(line), ((Some("L.A"), "L.A"), "Y"));
    assert_eq!(item(already_as), (None, None, "X"));
    assert_eq!(
        words,
        "module `L.A` is already brought in as `X`: one name per module in a file"
    );
}

/// The scope checker's makers and the elaborator's give one item one whole name.
#[test]
fn the_two_files_of_makers_name_an_item_alike() {
    use crate::matter::nested_recursion::{Around, Finding as Nested};
    let files = [(
        "L",
        "pub data List (A : Type 0) : Type 0 where\n  nil : List A\n  cons : A → List A → List A\n",
    )];
    let (_, _, _, finding) = found(&files, "M", "unfoldable from L use List\n");
    let Finding::UnfoldableNoDefinition { leaf } = &finding else {
        panic!("{finding:?}")
    };
    let c = run_as(
        &files,
        "M",
        "from L use List\n\ndata T : Type 0 where\n  leaf : T\n  node : List T → T\n",
    );
    let t = (c.decls.iter()).find(|d| d.name == "T").expect("declared");
    let Some(Matter::NestedRecursion(nested)) = t.errors[0].message.matter() else {
        panic!("no matter: {}", t.errors[0].words())
    };
    let Nested::InsideAnotherType {
        around: Around::Data { named, .. },
        ..
    } = &**nested
    else {
        panic!("{nested:?}")
    };
    assert_eq!(
        (leaf.name.whole(), named.whole()),
        (Some("L.List"), Some("L.List"))
    );
}

/// A whole name is the one by which the kernel holds the item: a definition, a field's projection function, a data type.
#[test]
fn a_whole_name_is_the_kernels() {
    let whole_of = |written: &str| {
        let (_, _, _, finding) = found(&lib(), "M", &format!("use L.A.{written}\n"));
        let Finding::EndsAtNoModule { leaf, .. } = finding else {
            panic!("{finding:?}")
        };
        leaf.name.whole().expect("one row answers").to_string()
    };
    let c = run_as(&lib(), "M", "use L.A\n");
    assert!(c.stopped.is_none(), "{:?}", c.stopped);
    for (written, whole) in [("shut-two", "L.A.shut-two"), ("R.f", "L.A.R.f")] {
        assert_eq!(whole_of(written), whole);
        assert!(c.globals.lookup(whole).is_some(), "{whole}");
    }
    assert_eq!(whole_of("N"), "L.A.N");
    assert!(c.globals.lookup_data("L.A.N").is_some());
    // (the control)
    assert!(c.globals.lookup("L.A.f").is_none() && c.globals.lookup_data("L.N").is_none());
}

/// A name that a text must escape is stated with its escape, so that what a message shows can be written.
#[test]
fn a_name_that_needs_an_escape_is_stated_with_it() {
    let files = [
        ("L", "pub mod A\npub mod B\npub mod Mid\n"),
        ("L.A", "pub data N : Type 0 where\n  z : N\n  s : N\n"),
        ("L.B", "pub data M : Type 0 where\n  y : M\n"),
        (
            "L.Mid",
            "pub use L.A as «in»\npub use L.B as «let»\n\nunfoldable pub «in» : Type 1\n«in» = Type 0\n",
        ),
        ("package", "pub mod M\n"),
        ("package.M", "pub shut : Type 1\nshut = Type 0\n"),
    ];
    for (entry, says) in [
        (
            "unfoldable use L.Mid.«let»\n",
            "`«let»` is a module: only a definition has a body to unfold, so `unfoldable` has nothing to pass on here; remove the word",
        ),
        (
            "unfoldable from L.Mid use «let»\n",
            "`«let»` is a module: only a definition has a body to unfold, so `unfoldable` has nothing to pass on here; remove the word",
        ),
        (
            "unfoldable use L.Mid.«in»\n",
            "`«in»` is a module here, since `use a.b` brings a module, and only a definition has a body to unfold. For the item `«in»` that module `L.Mid` has too, write `unfoldable from L.Mid use «in»`",
        ),
        (
            "use L.A as «in»\nuse L.B as «in»\n",
            "`«in»` already names module `L.A` here; choose another name (`use L.B as …`)",
        ),
        (
            "use L.A as «in»\nuse L.A as Y\n",
            "module `L.A` is already brought in as `«in»`: one name per module in a file",
        ),
        (
            "from «package».M use nope\n",
            "module `«package».M` has no `nope` that can be named from here",
        ),
        (
            "use L.A as «in»\nfrom L.A use z as t, s as t\n",
            "`«in».z` is already brought in as `t`, so `«in».s` cannot be brought in as `t` too: both are constructors of `N`, and only the expected data type tells apart constructors that share a name; bring one of them in `as` another name, or leave one out and write it qualified",
        ),
        (
            "unfoldable from «package».M use shut\n",
            "`shut` cannot be unfolded from here, so `unfoldable` has nothing to pass on: module `«package».M` does not mark it `unfoldable`. Give it a line of its own, without the mark",
        ),
    ] {
        let (_, _, words, _) = found(&files, "M", entry);
        assert_eq!(words, says, "{entry}");
    }
    // (the clause that a glob puts before a finding spells the module as the finding does)
    let files = [
        ("c.Set.Basic", "pub use «package».M\n"),
        ("c.Set.Alias", "pub use «package».M as Oth\n"),
        files[4],
        files[5],
    ];
    let c = run_as(
        &files,
        "c.Set",
        "from c.Set.Basic use *\nfrom c.Set.Alias use *\n",
    );
    assert_eq!(
        c.stopped.as_ref().expect("it stopped").message.finding(),
        "the glob of `c.Set.Alias` brings the module `«package».M` as `Oth`: module `«package».M` is already brought in as `M`: one name per module in a file. A line that names the module covers what the globs bring: `use c.Set.Alias.Oth`"
    );
}

/// What the scope checker refuses of a declaration, a pattern, a level, a dimension or a fixity line. Each row: a text, which stands after the natural numbers; the matter of the first
/// error that has the row's code, EVERY FIELD, as the report writes it ([`super::matter_term::short`]).
const DECLARATIONS_AND_PATTERNS: &[(&str, &str)] = &[
    (
        "t : ℕ\nt = search depth 1 depth 2\n",
        r#"{"code":"option-of-a-tactic-twice","option":"depth","tactic":"search"}"#,
    ),
    (
        "t : ℕ → ℕ\nt steps = rw steps at steps steps 2\n",
        r#"{"code":"option-or-argument","option":"steps","tactic":"rw"}"#,
    ),
    (
        "infixl 6 ◌steps◌\n◌steps◌ : ℕ → ℕ → ℕ\n◌steps◌ a b = a\n\nt : ℕ\nt = cc steps 2\n",
        r#"{"code":"option-or-argument","option":"steps","tactic":"cc"}"#,
    ),
    (
        "t : ℕ\nt = search depth 99999999999999999999999\n",
        r#"{"code":"number-of-an-option-too-large","most":18446744073709551615,"option":"depth"}"#,
    ),
    (
        "t : ℕ → ℕ\nt n = n\n  where\n    n : ℕ\n    n = zero\n",
        r#"{"code":"where-function-named-like-a-variable","function":"n","of_a_module":false}"#,
    ),
    (
        "mod _ (m : ℕ) where\n  t : ℕ\n  t = m\n    where\n      m : ℕ\n      m = zero\n",
        r#"{"code":"where-function-named-like-a-variable","function":"m","of_a_module":true}"#,
    ),
    (
        "t : ℕ\nt = go\n  where\n    go {ℓ} : ℕ\n    go = zero\n",
        r#"{"code":"where-function-declares-levels","function":"go"}"#,
    ),
    (
        "t : ℕ\nt = zero\n  where\n    t : ℕ\n    t = zero\n",
        r#"{"code":"where-function-named-like-the-function-above","function":"t"}"#,
    ),
    (
        "mutual\n  a : ℕ\n  a = zero\n    where\n      b : ℕ\n      b = zero\n  b : ℕ\n  b = zero\n",
        r#"{"code":"where-function-named-like-a-member-of-the-group","function":"b"}"#,
    ),
    (
        "t : ℕ\nt = zero\n\nt : ℕ\nt = zero\n",
        r#"{"code":"declared-already-in-this-block","name":"t"}"#,
    ),
    (
        "mutual\n  a : ℕ\n  a = zero\n  a : ℕ\n  a = zero\n",
        r#"{"code":"declared-already-in-this-group","name":"a"}"#,
    ),
    (
        "mod _ (m : ℕ) where\n  m : ℕ\n  m = zero\n",
        r#"{"code":"redeclares-a-parameter-of-the-module","name":"m"}"#,
    ),
    (
        "t : ℕ\nt = zero\n  where\n    go = zero\n",
        r#"{"code":"clause-of-a-where-block-before-its-signature"}"#,
    ),
    (
        "mutual\n  data A : Type 0 where\n    c : A\n  data B : Type 0 where\n    c : B\n",
        r#"{"code":"declared-twice-in-a-mutual-block","constructor":"c"}"#,
    ),
    (
        "record W : Type 0 where\n  f : ℕ\n\nw : W\nw = record { f = zero }\n\nmutual\n  open w use f\n  a : ℕ\n  a = zero\n",
        r#"{"code":"not-for-a-mutual-block","what":{"form":"open"}}"#,
    ),
    (
        "mutual\n  ruleset S = (zero)\n  a : ℕ\n  a = zero\n",
        r#"{"code":"not-for-a-mutual-block","what":{"form":"ruleset"}}"#,
    ),
    (
        "mutual\n  record W : Type 0 where\n    f : ℕ\n  a : ℕ\n  a = zero\n",
        r#"{"code":"not-for-a-mutual-block","what":{"form":"record"}}"#,
    ),
    (
        "mutual\n  mutual\n    a : ℕ\n    a = zero\n",
        r#"{"code":"not-for-a-mutual-block","what":{"form":"mutual"}}"#,
    ),
    (
        "mutual\n  mod _ (n : ℕ) where\n    a : ℕ\n    a = zero\n",
        r#"{"code":"not-for-a-mutual-block","what":{"form":"module"}}"#,
    ),
    (
        "f : ℕ\nf = zero\n\nmutual\n  a : ℕ\n  unfolding f\n  a = zero\n  b : ℕ\n  b = zero\n",
        r#"{"code":"unfolding-line-of-a-member-of-a-mutual-block"}"#,
    ),
    (
        "f : ℕ\nf = zero\n\naxiom a : ℕ\nunfolding f\n",
        r#"{"axiom":"a","code":"unfolding-line-under-an-axiom"}"#,
    ),
    (
        "mutual\n  axiom a : ℕ\n  b : ℕ\n  b = zero\n",
        r#"{"code":"axiom-in-a-mutual-block"}"#,
    ),
    (
        "mutual\n  unfoldable a : ℕ\n  a = zero\n  b : ℕ\n  b = zero\n",
        r#"{"code":"mark-on-a-member-of-a-mutual-block","mark":{"form":"unfoldable"}}"#,
    ),
    (
        "mutual\n  abbrev a : ℕ\n  a = zero\n  b : ℕ\n  b = zero\n",
        r#"{"code":"mark-on-a-member-of-a-mutual-block","mark":{"form":"abbrev"}}"#,
    ),
    (
        "infix 4 foo\nfoo : ℕ\nfoo = zero\n",
        r#"{"code":"fixity-of-no-operator","name":"foo"}"#,
    ),
    (
        "mod _ (◌⊕◌ : ℕ → ℕ → ℕ) where\n  mod _ (k : ℕ) where\n    infixl 6 ◌⊕◌\n    t : ℕ\n    t = zero\n",
        r#"{"code":"fixity-of-a-parameter-of-an-enclosing-block","parameter":"◌⊕◌"}"#,
    ),
    (
        "infixl 6 ◌⊕◌\ninfixl 7 ◌⊕◌\n◌⊕◌ : ℕ → ℕ → ℕ\na ⊕ b = a\n",
        r#"{"code":"fixity-twice-in-a-block","first_at":"◌⊕◌","name":"◌⊕◌"}"#,
    ),
    (
        "infixl 6 ◌⊕◌\nt : ℕ\nt = zero\n",
        r#"{"code":"fixity-of-what-is-not-declared-here","name":"◌⊕◌"}"#,
    ),
    (
        "t : ℕ → ℕ\nt (x → h) = zero\n",
        r#"{"code":"hypothesis-pattern-as-an-argument"}"#,
    ),
    (
        "t : ℕ → ℕ\nt ((a, b) c) = zero\n",
        r#"{"code":"constructor-application-expected"}"#,
    ),
    (
        "infixl 6 ◌⊕◌\n◌⊕◌ : ℕ → ℕ → ℕ\na ⊕ b = a\n\nt : ℕ → ℕ\nt = λ ⊕. zero\n",
        r#"{"code":"name-part-cannot-be-bound","name":"⊕"}"#,
    ),
    (
        "infixl 6 ◌⊕◌\n⊕ : ℕ\n(⊕) = zero\n\n◌⊕◌ : ℕ → ℕ → ℕ\n(◌⊕◌) a b = a\n\nt : ℕ\nt = zero ⊕ zero\n",
        r#"{"code":"name-part-is-a-name-too","name":"⊕","operator":"◌⊕◌","the_name_is_refused_here":false}"#,
    ),
    (
        "infix 9 t◌\nt◌ : ℕ → ℕ\nt◌ a = a\n\nt : Id ℕ (t zero) zero → ℕ\n(t) p = zero\n",
        r#"{"code":"name-part-is-a-name-too","name":"t","operator":"t◌","the_name_is_refused_here":true}"#,
    ),
    (
        "t {ℓ} : ℕ → ℕ\nt ℓ = zero\n",
        r#"{"code":"level-parameter-bound-again","name":"ℓ"}"#,
    ),
    (
        "record W : Type 0 where\n  f : ℕ\n\nt : W → ℕ\nt = λ record { f = a; f = b }. a\n",
        r#"{"code":"field-stands-twice-in-a-pattern","field":"f"}"#,
    ),
    (
        "t : Type 0\nt = record { f : ℕ; f : ℕ }\n",
        r#"{"code":"field-stands-twice-in-a-record-type","field":"f"}"#,
    ),
    (
        "t : ℕ\nt = rw {0} zero\n",
        r#"{"code":"atomic-expression-expected"}"#,
    ),
    (
        "t : (φ : 𝔽) → ℕ [ φ = 0 ↦ zero ]\nt φ = zero\n",
        r#"{"code":"cofibration-where-a-dimension-is-read","name":"φ"}"#,
    ),
    (
        "t : ℕ [ k = 0 ↦ zero ]\nt = zero\n",
        r#"{"code":"no-such-dimension","name":"k"}"#,
    ),
    (
        "t : ℕ [ k ↦ zero ]\nt = zero\n",
        r#"{"code":"no-such-cofibration","name":"k"}"#,
    ),
    (
        "t : (∨ : ℕ) (i : 𝕀) → ℕ [ i = 0 ∨ i = 1 ↦ zero ]\nt n i = zero\n",
        r#"{"code":"no-connective","name":"∨","hidden":true}"#,
    ),
    (
        "t : (n : ℕ) → Type n\nt n = ℕ\n",
        r#"{"code":"not-a-level","name":"n"}"#,
    ),
    (
        "t {h ≥ _} : ℕ\nt = zero\n",
        r#"{"code":"bound-of-a-level-parameter","name":"h"}"#,
    ),
    (
        "t {ℓ ℓ} : ℕ\nt = zero\n",
        r#"{"code":"level-parameter-already-in-scope","name":"ℓ"}"#,
    ),
    (
        "t : ℕ\nt = [ zero ]\n",
        r#"{"added":[{"form":"noted-by-the-scope-checker","note":{"form":"a-list-asks-for-it"}}],"code":"not-in-scope","what":{"also":null,"guess":null,"name":"[]","option_of":null,"why":{"form":"nothing-more-is-known"}}}"#,
    ),
    (
        "t : ℕ\nt = simp [ zero ] zero\n",
        r#"{"code":"list-of-a-tactic-in-square-brackets"}"#,
    ),
    (
        "t : ℕ\nt = do\n  x ← zero\n  x\n",
        r#"{"code":"no-operator-for-a-do-block","operator":"◌>>=◌","wanted_by":{"form":"binding"}}"#,
    ),
    (
        "t : ℕ\nt = do\n  zero\n  zero\n",
        r#"{"code":"no-operator-for-a-do-block","operator":"◌>>◌","wanted_by":{"form":"sequence"}}"#,
    ),
    (
        "t : ℕ\nt = do\n  suc (← zero)\n",
        r#"{"code":"no-operator-for-a-do-block","operator":"◌>>=◌","wanted_by":{"form":"nested-action"}}"#,
    ),
    (
        "infixl 6 ◌⊕◌\ndata B : Type 0 where\n  ◌⊕◌ : B → B → B\n  e : B\n\nt : B → ℕ\nt (e ⊕◌) = zero\n",
        r#"{"code":"section-as-a-pattern"}"#,
    ),
    (
        "unfoldable mutual\n  data A : Type 0 where\n    a : A\n",
        r#"{"code":"mark-on-a-mutual-block-of-data-types","word":{"form":"unfoldable"}}"#,
    ),
    (
        "abbrev mutual\n  data A : Type 0 where\n    a : A\n",
        r#"{"code":"mark-on-a-mutual-block-of-data-types","word":{"form":"abbrev"}}"#,
    ),
    (
        "f : ℕ\nf = zero\n\nmutual\n  unfolding f\n  data A : Type 0 where\n    a : A\n",
        r#"{"code":"mark-on-a-mutual-block-of-data-types","word":{"form":"unfolding"}}"#,
    ),
    (
        "unfoldable abbrev mutual\n  a : ℕ\n  a = zero\n  b : ℕ\n  b = zero\n",
        r#"{"code":"unfoldable-on-an-abbreviated-block"}"#,
    ),
    (
        "infixl 6 ◌⊕◌\nmod _ (n : ℕ) where\n  infixl 7 ◌⊕◌\n  ◌⊕◌ : ℕ → ℕ → ℕ\n  a ⊕ b = a\n",
        r#"{"code":"fixity-of-a-module-block-declared-outside","name":"◌⊕◌"}"#,
    ),
    (
        "t : ℕ\n",
        r#"{"code":"declared-but-not-defined","in_a_where_block":false,"name":"t"}"#,
    ),
    (
        "t : ℕ\nt = zero\n  where\n    go : ℕ\n",
        r#"{"code":"declared-but-not-defined","in_a_where_block":true,"name":"go"}"#,
    ),
    (
        "infix 4 «in»\n«in» : ℕ\n«in» = zero\n",
        r#"{"code":"fixity-of-no-operator","name":"«in»"}"#,
    ),
    (
        "infixl 6 ◌«←»◌\n◌«←»◌ : ℕ → ℕ → ℕ\na «←» b = a\n\nt : ℕ → ℕ\nt = λ «←». zero\n",
        r#"{"code":"name-part-cannot-be-bound","name":"«←»"}"#,
    ),
    (
        "f : ℕ\nf = zero\n\nunfoldable abbrev mutual\n  unfolding f\n  data A : Type 0 where\n    a : A\n",
        r#"{"code":"mark-on-a-mutual-block-of-data-types","word":{"form":"unfoldable"}}"#,
    ),
    (
        "f : ℕ\nf = zero\n\nmutual\n  a : ℕ\n  a = zero\n  unfolding f\n  b : ℕ\n  b = zero\n",
        r#"{"code":"unfolding-line-of-a-member-of-a-mutual-block"}"#,
    ),
    (
        "f : ℕ\nf = zero\n\na : ℕ\na = zero\nunfolding f\n",
        r#"{"code":"unfolding-line-out-of-place"}"#,
    ),
    (
        "t : ℕ → ℕ\nt (Prim.tt zero) = zero\n",
        r#"{"code":"constructor-expected-at-the-head-of-a-pattern"}"#,
    ),
    (
        "t : ℕ → ℕ → ℕ\nt n t = n\n",
        r#"{"code":"name-being-declared-in-a-pattern"}"#,
    ),
    (
        "t : ℕ → ℕ\nt Prim.tt = zero\n",
        r#"{"code":"item-in-a-pattern"}"#,
    ),
    (
        "t : ℕ\nt = package.Prim.search depth 1 depth 2\n",
        r#"{"code":"option-of-a-tactic-twice","option":"depth","tactic":"package.Prim.search"}"#,
    ),
    (
        "mod _ (zero : ℕ) where\n  t : ℕ → ℕ\n  t zero = zero\n",
        r#"{"code":"bound-variable-in-a-pattern"}"#,
    ),
    (
        "record W : Type 0 where\n  f : ℕ\n  g : ℕ\n\nw : W\nw = record { f = zero; g = zero }\n\nmod _ (f : ℕ) where\n  open w use f\n",
        r#"{"code":"opened-name-is-a-variable","name":"f"}"#,
    ),
    (
        "record W : Type 0 where\n  f : ℕ\n  g : ℕ\n\nw : W\nw = record { f = zero; g = zero }\n\nopen w use f, g as f\n",
        r#"{"code":"opened-twice","name":"f"}"#,
    ),
    (
        "t : ℕ\nunfolding ℕ\nt = zero\n",
        r#"{"a_variable":false,"after":{"form":"unfolding"},"code":"named-to-unfold-is-no-definition","name":"ℕ"}"#,
    ),
    (
        "t : ℕ\nt = unfold zero in zero\n",
        r#"{"a_variable":false,"after":{"form":"unfold"},"code":"named-to-unfold-is-no-definition","name":"zero"}"#,
    ),
    (
        "t : ℕ → ℕ\nt n = unfold n in n\n",
        r#"{"a_variable":true,"after":{"form":"unfold"},"code":"named-to-unfold-is-no-definition","name":"n"}"#,
    ),
    (
        "t : ℕ\nunfolding t\nt = zero\n",
        r#"{"code":"unfolding-of-itself","name":"t","one_of_several":false}"#,
    ),
    (
        "mutual\n  unfolding a\n  a : ℕ\n  a = zero\n  b : ℕ\n  b = zero\n",
        r#"{"code":"unfolding-of-itself","name":"a","one_of_several":true}"#,
    ),
    (
        "f : ℕ\nf = zero\n\nt : ℕ\nunfolding f f\nt = zero\n",
        r#"{"after":{"form":"unfolding"},"code":"named-twice-to-unfold","name":"f = scratch.T.f"}"#,
    ),
    // (one function in the block: the line belongs to one definition)
    (
        "mutual\n  unfolding a\n  a : ℕ\n  a = zero\n",
        r#"{"code":"unfolding-of-itself","name":"a","one_of_several":false}"#,
    ),
    (
        "axiom t : ℕ\nt = zero\n",
        r#"{"axiom":"t","code":"axiom-with-clauses"}"#,
    ),
    (
        "unfoldable abbrev t : ℕ\nt = zero\n",
        r#"{"code":"unfoldable-on-an-abbreviation-with-no-line","name":"t"}"#,
    ),
    (
        "data D : Type 0 where\n  c : D\n  c : D\n",
        r#"{"code":"constructor-declared-twice","constructor":"c"}"#,
    ),
    (
        "record R (a : ℕ) : Type 0 where\n  a : ℕ\n",
        r#"{"code":"field-named-like-a-parameter-of-its-record","name":"a"}"#,
    ),
    (
        "record R : Type 0 where\n  infixl 5 ◌⊕◌\n  a : ℕ\n",
        r#"{"code":"fixity-of-no-field-of-the-record","name":"◌⊕◌"}"#,
    ),
    (
        "mod _ (a : ℕ) where\n  mod _ (a : ℕ) where\n    t : ℕ\n    t = zero\n",
        r#"{"code":"named-like-a-parameter-of-an-enclosing-block","it_is":{"form":"parameter-of-an-inner-block"},"name":"a"}"#,
    ),
    (
        "mod _ (a : ℕ) where\n  data D (a : ℕ) : Type 0 where\n    c : D a\n",
        r#"{"code":"named-like-a-parameter-of-an-enclosing-block","it_is":{"form":"parameter-of-a-data-declaration"},"name":"a"}"#,
    ),
    (
        "mod _ (a : ℕ) where\n  record R (a : ℕ) : Type 0 where\n    f : ℕ\n",
        r#"{"code":"named-like-a-parameter-of-an-enclosing-block","it_is":{"form":"parameter-of-a-record"},"name":"a"}"#,
    ),
    (
        "mod _ (a : ℕ) where\n  record R : Type 0 where\n    a : ℕ\n",
        r#"{"code":"named-like-a-parameter-of-an-enclosing-block","it_is":{"form":"field-of-a-record"},"name":"a"}"#,
    ),
    (
        "t : ℕ → ℕ → ℕ\nt = λ a a. a\n",
        r#"{"code":"bound-twice","in_one":{"form":"lambda"},"name":"a"}"#,
    ),
    (
        "t : ℕ → ℕ\nt = elim [ zero ↦ zero | suc a a ↦ zero ]\n",
        r#"{"code":"bound-twice","in_one":{"form":"pattern"},"name":"a"}"#,
    ),
    (
        "t : (a a : ℕ) → ℕ\nt a b = zero\n",
        r#"{"code":"bound-twice","in_one":{"form":"telescope"},"name":"a"}"#,
    ),
    (
        "t : Type 0\nt = (a a : ℕ) × ℕ\n",
        r#"{"code":"bound-twice","in_one":{"form":"sigma-binder"},"name":"a"}"#,
    ),
    (
        "t : ℕ → ℕ → ℕ\nt a a = zero\n",
        r#"{"code":"bound-twice","in_one":{"form":"left-hand-side"},"name":"a"}"#,
    ),
    (
        "record R : Type 0 where\n  a : ℕ\n  a : ℕ\n",
        r#"{"code":"bound-twice","in_one":{"form":"record"},"name":"a"}"#,
    ),
    (
        "t : ℕ × ℕ → ℕ\nt = λ (zero, b). b\n",
        r#"{"code":"constructor-where-names-are-bound","constructor":"zero","pattern_abbrev":false,"place":{"form":"pattern-of-a-lambda-or-a-let"}}"#,
    ),
    (
        "t : ℕ → ℕ\nt = elim [ zero ↦ zero | suc (zero → h) ↦ h ]\n",
        r#"{"code":"constructor-where-names-are-bound","constructor":"zero","pattern_abbrev":false,"place":{"form":"hypothesis-pattern"}}"#,
    ),
    (
        "◌>>=◌ : ℕ → (ℕ → ℕ) → ℕ\na >>= f = f a\n\nt : ℕ\nt = do\n  (a, a) ← zero\n  a\n",
        r#"{"code":"bound-twice","in_one":{"form":"bind"},"name":"a"}"#,
    ),
    (
        "◌>>=◌ : ℕ → (ℕ → ℕ) → ℕ\na >>= f = f a\n\nt : ℕ\nt = do\n  zero ← zero\n  zero\n",
        r#"{"code":"constructor-where-names-are-bound","constructor":"zero","pattern_abbrev":false,"place":{"form":"left-of-a-bind"}}"#,
    ),
    (
        "lem : ℕ\nlem = zero\n\npub ruleset S = (lem)\n",
        r#"{"code":"public-ruleset-with-a-private-member","member":"lem = scratch.T.lem","set":"S","to_mark":{"form":"the-member"}}"#,
    ),
    (
        "pub ruleset S = (zero)\n",
        r#"{"code":"public-ruleset-with-a-private-member","member":"zero = scratch.T.zero","set":"S","to_mark":{"form":"its-data-type"}}"#,
    ),
    // a name that nothing binds: a row for each form of `Unbound` and of `Guess` that a text by itself can reach
    (
        "t : ℕ\nt = qqqqqqqq\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"qqqqqqqq","option_of":null,"why":{"form":"nothing-more-is-known"}}}"#,
    ),
    (
        "record R : Type 0 where\n  f : R\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"R","option_of":null,"why":{"form":"in-its-own-fields","record":"R"}}}"#,
    ),
    (
        "t : t\nt = zero\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"t","option_of":null,"why":{"form":"in-its-own","name_part":null,"owner":"t","part":{"form":"signature"}}}}"#,
    ),
    (
        "data D (a : D) : Type 0 where\n  c : D a\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"D","option_of":null,"why":{"form":"in-its-own","name_part":null,"owner":"D","part":{"form":"header"}}}}"#,
    ),
    (
        "data D : Type 0 where\n  c : c\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"c","option_of":null,"why":{"form":"in-its-own","name_part":null,"owner":"c","part":{"form":"type"}}}}"#,
    ),
    (
        "ruleset S = (S)\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"S","option_of":null,"why":{"form":"in-its-own","name_part":null,"owner":"S","part":{"form":"list"}}}}"#,
    ),
    (
        "◌⊕◌ : ℕ ⊕ ℕ\na ⊕ b = zero\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"⊕","option_of":null,"why":{"form":"in-its-own","name_part":"⊕","owner":"◌⊕◌","part":{"form":"signature"}}}}"#,
    ),
    (
        "t : ℕ → ℕ\nt n = go\n  where\n    go : ℕ\n    go = t n\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"t","option_of":null,"why":{"form":"in-a-where-block","function":"t","in_a_pattern":false,"name_part":null,"whose":{"form":"its-own"}}}}"#,
    ),
    (
        "t : (a : ℕ) → ℕ\nt b = a\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"a","option_of":null,"why":{"form":"bound-by-the-signature","function":"t","remedy":{"form":"use-what-the-left-writes"}}}}"#,
    ),
    (
        "t : {a : ℕ} → ℕ\nt = a\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"a","option_of":null,"why":{"form":"bound-by-the-signature","function":"t","remedy":{"bound":"a","form":"on-the-left","function":"t","written":"a"}}}}"#,
    ),
    (
        "t : ℕ → {a : ℕ} → ℕ\nt b = a\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"a","option_of":null,"why":{"form":"bound-by-the-signature","function":"t","remedy":{"bound":"a","form":"at-its-place-among-the-arguments","function":"t","written":"a"}}}}"#,
    ),
    (
        "record R : Type 1 where\n  A as B : Type 0\n  a : A\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"A","option_of":null,"why":{"binder":"B","form":"a-label-before-as"}}}"#,
    ),
    (
        "record R : Type 1 where\n  A as B : Type 0\n  a : (B : Type 0) → A\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"A","option_of":null,"why":{"form":"nothing-more-is-known"}}}"#,
    ),
    (
        "t : Type 1\nt = record {0 as B : Type 0; a : «0»}\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"«0»","option_of":null,"why":{"binder":"B","form":"a-label-before-as"}}}"#,
    ),
    (
        "t : ℕ\nt = later\n\nlater : ℕ\nlater = zero\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"later","option_of":null,"why":{"form":"declared-further-down","line":8}}}"#,
    ),
    (
        "record R : Type 0 where\n  tt : ℕ\n\nmod _ (r : R) where\n  t : ℕ\n  t = tt\n\n  open r use tt\n",
        r#"{"code":"not-in-scope","what":{"also":{"form":"brought","name":"tt","write":["Prim.tt"]},"guess":null,"name":"tt","option_of":null,"why":{"form":"opened-further-down","line":12}}}"#,
    ),
    (
        "t : ℕ → ℕ\nt = fun\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"fun","option_of":null,"why":{"form":"written-so-elsewhere","written":"fun"}}}"#,
    ),
    (
        "◌+◌ : ℕ → ℕ → ℕ\na + b = a\n\nt : ℕ → ℕ\nt n = n+n\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"n+n","option_of":null,"why":{"form":"read-as-one-name","part":"+","several":false,"write":"n + n"}}}"#,
    ),
    (
        "t : ℕ\nt = ⟨i⟩\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"⟨i⟩","option_of":null,"why":{"dimension":"i","form":"the-core-texts-abstraction","next":"j"}}}"#,
    ),
    (
        "t : ℕ\nt = ‹private\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"‹private","option_of":null,"why":{"form":"mark-of-a-private-item"}}}"#,
    ),
    (
        "t : ℕ\nt = ‹out\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"‹out","option_of":null,"why":{"form":"mark-of-what-is-out-of-reach"}}}"#,
    ),
    (
        "lemma : ℕ\nlemma = zero\n\nt : ℕ\nt = lemna\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":{"add":null,"form":"did-you-mean","marks":null,"name":"lemma"},"name":"lemna","option_of":null,"why":{"form":"nothing-more-is-known"}}}"#,
    ),
    (
        "t : ℕ → ℕ → ℕ\nt = λ n. λ n. n'\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":{"bound":"n","form":"hidden","nearer":"n"},"name":"n'","option_of":null,"why":{"form":"nothing-more-is-known"}}}"#,
    ),
    (
        "t : {two : ℕ} → ℕ\nt = two'\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":{"bound":"two","form":"passed-over","function":"t","written":"two'"},"name":"two'","option_of":null,"why":{"form":"nothing-more-is-known"}}}"#,
    ),
    (
        "t : {two : ℕ} → ℕ → ℕ\nt two = two'\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":{"bound":"two","form":"from-a-goal","function":"t","remedy":{"bound":"two","form":"on-the-left","function":"t","written":"two'"}},"name":"two'","option_of":null,"why":{"form":"nothing-more-is-known"}}}"#,
    ),
    (
        "infixl 6 ◌⊕◌\n◌⊕◌ : ℕ → ℕ → ℕ\nzero ⊕ m = m\nsuc n ⊕ m = h zero\n  where\n    h : ℕ → ℕ\n    h k = suc (n ⊕ k)\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"⊕","option_of":null,"why":{"form":"in-a-where-block","function":"◌⊕◌","in_a_pattern":false,"name_part":"⊕","whose":{"form":"its-own"}}}}"#,
    ),
    (
        "mutual\n  a : ℕ → ℕ\n  a n = h\n    where\n      h : ℕ\n      h = b n\n  b : ℕ → ℕ\n  b n = n\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"b","option_of":null,"why":{"form":"in-a-where-block","function":"b","in_a_pattern":false,"name_part":null,"whose":{"form":"of-a-function-of-its-mutual-block"}}}}"#,
    ),
    (
        "pick◌k : ℕ\npick◌k = zero\n\nt : ℕ\nt = pick_k\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":{"add":null,"form":"did-you-mean","marks":{"form":"that-name"},"name":"pick◌k"},"name":"pick_k","option_of":null,"why":{"form":"nothing-more-is-known"}}}"#,
    ),
    (
        "max_len : ℕ\nmax_len = zero\n\nt : ℕ\nt = max◌len\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":{"add":null,"form":"did-you-mean","marks":{"form":"this-name"},"name":"max_len"},"name":"max◌len","option_of":null,"why":{"form":"nothing-more-is-known"}}}"#,
    ),
    (
        "t : ℕ → ℕ\nt = elim [ zero ↦ zero | suc n ↦ _] ]\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"_]","option_of":null,"why":{"form":"glued-punctuation","part":"]","written":"_]"}}}"#,
    ),
    (
        "record Unit : Type 0 where\n  f : Unit\n",
        r#"{"code":"not-in-scope","what":{"also":{"form":"brought","name":"Unit","write":["Prim.Unit"]},"guess":null,"name":"Unit","option_of":null,"why":{"form":"in-its-own-fields","record":"Unit"}}}"#,
    ),
    // (in a pattern nothing is called; and the file has a constructor of that spelling)
    (
        "f : ℕ → ℕ\nf n = zero n\n  where\n    zero : ℕ → ℕ\n    zero m = h m\n      where\n        h : ℕ → ℕ\n        h zero = m\n        h (suc k) = k\n",
        r#"{"code":"not-in-scope","what":{"also":{"form":"a-constructor","name":"zero","write":["ℕ.zero"]},"guess":null,"name":"zero","option_of":null,"why":{"form":"in-a-where-block","function":"zero","in_a_pattern":true,"name_part":null,"whose":{"form":"its-own"}}}}"#,
    ),
    (
        "T : Type 0\nT = ℕ\n\nf : ℕ\nf = zero\n  where\n    T : T\n    T = zero\n",
        r#"{"code":"not-in-scope","what":{"also":{"form":"another-of-the-file","name":"T"},"guess":null,"name":"T","option_of":null,"why":{"form":"in-its-own","name_part":null,"owner":"T","part":{"form":"signature"}}}}"#,
    ),
    (
        "t : Type 1\nt = Lem\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"Lem","option_of":null,"why":{"add":{"line":"from Prim.Axiom use Lem","module":"Prim.Axiom","names":["Lem"]},"form":"the-axiom-module-has-it"}}}"#,
    ),
    (
        "t : (k n : ℕ) → ℕ\nt k n = search depth n\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"depth","option_of":"search","why":{"form":"nothing-more-is-known"}}}"#,
    ),
    (
        "t : ℕ\nt = grind depth 3\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"depth","option_of":null,"why":{"form":"no-option-of-this-tactic","options":["steps"],"tactic":"grind"}}}"#,
    ),
    // (not where the call still needs its list, nor beside a near name in scope)
    (
        "t : ℕ\nt = simp steps 3\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"steps","option_of":null,"why":{"form":"nothing-more-is-known"}}}"#,
    ),
    (
        "t : ℕ → ℕ\nt step = assumption steps 3\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":{"add":null,"form":"did-you-mean","marks":null,"name":"step"},"name":"steps","option_of":null,"why":{"form":"nothing-more-is-known"}}}"#,
    ),
    // (after `unfolding`: no guess is made there)
    (
        "lemma : ℕ\nlemma = zero\n\nt : ℕ\nunfolding lemna\nt = zero\n",
        r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"lemna","option_of":null,"why":{"form":"nothing-more-is-known"}}}"#,
    ),
];

#[test]
fn each_finding_of_a_declaration_or_a_pattern_has_its_fields() {
    use super::matter_term::{NUMBERS, check, short};
    let mut wrong = Vec::new();
    for (k, (text, matter)) in DECLARATIONS_AND_PATTERNS.iter().enumerate() {
        let src = format!("{NUMBERS}{text}");
        let c = check(src.clone());
        let wanted: serde_json::Value = serde_json::from_str(matter).expect(matter);
        let code = |e: &crate::elab::error::ElabError| e.message.matter().map(|found| found.code());
        let all = || (c.stopped.iter()).chain(c.decls.iter().flat_map(|d| d.errors.iter()));
        let Some(e) = all().find(|e| code(e) == wanted["code"].as_str()) else {
            let told: Vec<_> = all()
                .map(|e| code(e).map_or_else(|| e.words().into_owned(), String::from))
                .collect();
            wrong.push(format!("ROW {k} NOT FOUND AMONG {told:?}"));
            continue;
        };
        assert_eq!(
            e.message.matter().expect("it has a code").kind(),
            e.kind,
            "{text}"
        );
        let found = short(e, &src);
        if found != wanted {
            wrong.push(format!("ROW {k} FOUND {found}\nROW {k} WANTED {wanted}"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// What an `open` line and an `unfolding` line are refused for that takes a module's name, or another module, to reach. Each row: the text of the module `L.Main`, beside `L.A`, `L.Ops` and `L.X`; the
/// matter of the first error, every field ([`super::matter_term::short`]).
#[test]
fn what_is_opened_or_unfolded_from_other_modules_has_its_fields() {
    let files = [
        (
            "L.A",
            "pub record W : Type 0 where\n  pub f : Type 1\n\npub w : W\nw = record { f = Type 0 }\n\npub shut : W\nshut = w\n\npub tight : W\ntight = w\n",
        ),
        (
            "L.Ops",
            "pub data N : Type 0 where\n  z : N\n\npub ◌+◌ : N → N → N\na + b = a\n\npub tight : N\ntight = z\n",
        ),
        // (It passes on one `shut` and declares another. It is refused for that, and its table has two rows under one spelling.)
        (
            "L.X",
            "use L.A\npub from L.A use shut\n\npub shut : A.W\nshut = A.w\n",
        ),
    ];
    for (entry, matter) in [
        // (a name that nothing binds, and a module at hand has it)
        (
            "use L.A\n\nt : A.W\nt = tight\n",
            r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"tight","option_of":null,"why":{"add":{"line":"from L.A use tight","module":"L.A","names":["tight"]},"also":[],"form":"a-module-has-it","group":"L.A","module":"L.A"}}}"#,
        ),
        (
            "from L.A use W, tight as snug\n\nt : W\nt = tight\n",
            r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"tight","option_of":null,"why":{"alias":"snug","form":"brought-under-another-name","from":"L.A"}}}"#,
        ),
        (
            "use L.A\n\nt : A.W\nt = tihgt\n",
            r#"{"code":"not-in-scope","what":{"also":null,"guess":{"add":{"line":"from L.A use tight","module":"L.A","names":["tight"]},"form":"did-you-mean","marks":null,"name":"tight"},"name":"tihgt","option_of":null,"why":{"form":"nothing-more-is-known"}}}"#,
        ),
        (
            "from L.Ops use N, z\n\nt : N\nt = z + z\n",
            r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"+","option_of":null,"why":{"add":{"line":"from L.Ops use ◌+◌","module":"L.Ops","names":["◌+◌"]},"form":"name-part-of-an-operator-not-brought","module":"L.Ops","name_part":"+","operator":"◌+◌"}}}"#,
        ),
        (
            "use L.A\nuse L.Ops\n\nt : A.W\nt = tight\n",
            r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"tight","option_of":null,"why":{"add":{"line":"from L.A use tight","module":"L.A","names":["tight"]},"also":["L.Ops"],"form":"a-module-has-it","group":"L.A","module":"L.A"}}}"#,
        ),
        // (a name that is being declared, and what else has its spelling: a module, first with a remark in words behind the finding, "; what `A` hides is written `package.L.A.W`"; an
        // item whose module is brought in under the spelling too)
        (
            "use L.A\n\nf : A.W\nf = A\n  where\n    A : A.W\n    A = A.w\n",
            r#"{"code":"not-in-scope","since":"says-more","what":{"also":{"form":"a-module","name":"A"},"guess":null,"name":"A.W","option_of":null,"why":{"form":"in-its-own","name_part":null,"owner":"A","part":{"form":"signature"}}}}"#,
        ),
        (
            "use L.A\n\nf : A.W\nf = A\n  where\n    A : A\n    A = A.w\n",
            r#"{"code":"not-in-scope","what":{"also":{"form":"a-module","name":"A"},"guess":null,"name":"A","option_of":null,"why":{"form":"in-its-own","name_part":null,"owner":"A","part":{"form":"signature"}}}}"#,
        ),
        (
            "use L.Ops as z\nfrom L.Ops use N, z\n\nf : N → N\nf n = z n\n  where\n    z : N → N\n    z m = h m\n      where\n        h : N → N\n        h z = m\n",
            r#"{"code":"not-in-scope","what":{"also":{"form":"brought-with-its-module-so-named","name":"z"},"guess":null,"name":"z","option_of":null,"why":{"form":"in-a-where-block","function":"z","in_a_pattern":true,"name_part":null,"whose":{"form":"its-own"}}}}"#,
        ),
        // (a member of another module: a field, whose whole name has its record's)
        (
            "from L.A use W.f\n\npub ruleset S = (f)\n",
            r#"{"code":"public-ruleset-with-a-private-member","member":"f = L.A.W.f","set":"S","to_mark":{"form":"the-member"}}"#,
        ),
        // (in a `where` block)
        (
            "data N : Type 0 where\n  z : N\n  s : N → N\n\nrecord L : Type 0 where\n  infixl 6 ◌∙◌\n  ◌∙◌ : N → N → N\n\nmod _ (m : _) where\n  mutual\n    a : N → N\n    a z = z ∙ z\n      where\n        open m use ◌∙◌\n    a (s n) = a n\n\n    b : N → Id L m m\n    b z = refl\n    b (s n) = b n\n",
            r#"{"code":"record-of-an-open-is-not-told","operator":"◌∙◌"}"#,
        ),
        (
            "from L.A use W\n\ng : W → W\ng w = w\n  where\n    open w use f as g\n",
            r#"{"code":"opened-name-is-being-declared","name":"g"}"#,
        ),
        // (by the file's own whole path)
        (
            "data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\nt : ℕ\nunfolding package.L.Main.ℕ\nt = zero\n",
            r#"{"a_variable":false,"after":{"form":"unfolding"},"code":"named-to-unfold-is-no-definition","name":"package.L.Main.ℕ"}"#,
        ),
        (
            "data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\nt : ℕ\nunfolding package.L.Main.t\nt = zero\n",
            r#"{"code":"unfolding-of-itself","name":"package.L.Main.t","one_of_several":false}"#,
        ),
        (
            "from L.Ops use N, tight\n\ndata All : N → Type 0 where\n  tight : All tight\n",
            r#"{"code":"not-in-scope","what":{"also":{"form":"brought-without-its-module","name":"tight"},"guess":null,"name":"tight","option_of":null,"why":{"form":"in-its-own","name_part":null,"owner":"tight","part":{"form":"type"}}}}"#,
        ),
        // (a name to unfold that is being declared, or that a line further down takes)
        (
            "from L.A use W, shut\n\nt : W\nt = shut\n  where\n    shut : W\n    shut = unfold shut in L.A.w\n",
            r#"{"code":"not-in-scope","what":{"also":{"form":"brought-without-its-module","name":"shut"},"guess":null,"name":"shut","option_of":null,"why":{"form":"unfolded-in-its-own-declaration"}}}"#,
        ),
        (
            "from L.A use W, w, shut\n\nt : W\nunfolding shut\nt = w\n\nopen w use f as shut\n",
            r#"{"code":"not-in-scope","what":{"also":{"form":"brought-without-its-module","name":"shut"},"guess":null,"name":"shut","option_of":null,"why":{"form":"opened-further-down","line":7}}}"#,
        ),
        (
            "from L.A use W, shut\n\nt : W\nunfolding shut\nt = shut\n",
            r#"{"after":{"form":"unfolding"},"code":"cannot-be-unfolded-here","definitions":["shut = L.A.shut"]}"#,
        ),
        (
            "use L.A\nfrom L.A use W, shut\n\nt : W\nt = unfold shut A.tight shut in shut\n",
            r#"{"after":{"form":"unfold"},"code":"cannot-be-unfolded-here","definitions":["shut = L.A.shut","A.tight = L.A.tight"]}"#,
        ),
    ] {
        let c = run_as(&files, "L.Main", entry);
        let e = (c.stopped.as_ref())
            .or_else(|| c.decls.iter().find_map(|d| d.errors.first()))
            .unwrap_or_else(|| panic!("not refused: {entry}"));
        let wanted: serde_json::Value = serde_json::from_str(matter).expect(matter);
        assert_eq!(
            super::matter_term::short(e, entry),
            wanted,
            "{entry}: {}",
            e.words()
        );
    }
}

/// A name that nothing binds, where what antt knows of it takes a child module or a native extension to reach.
#[test]
fn a_name_that_a_child_module_covers_or_a_native_extension_has() {
    let first = |c: &Checked, entry: &str| {
        let e = (c.stopped.as_ref())
            .or_else(|| c.decls.iter().find_map(|d| d.errors.first()))
            .unwrap_or_else(|| panic!("not refused: {entry}"));
        super::matter_term::short(e, entry)
    };
    let wanted =
        |matter: &str| -> serde_json::Value { serde_json::from_str(matter).expect("JSON") };
    let files = [
        (
            "c.Set.Basic",
            "pub data D : Type 0 where\n  d0 : D\n\npub Image : D\nImage = d0\n",
        ),
        ("c.Set.Image", "pub data I : Type 0 where\n  i : I\n"),
    ];
    let entry = "mod Image\nfrom c.Set.Basic use *\n\nno : D\nno = Image\n";
    assert_eq!(
        first(&run_as(&files, "c.Set", entry), entry),
        wanted(
            r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"Image","option_of":null,"why":{"form":"a-child-module-is-so-named","of_module":"c.Set.Basic"}}}"#
        )
    );
    let entry = "mod Image\nopen Image use i\n";
    assert_eq!(
        first(&run_as(&files, "c.Set", entry), entry)["what"]["why"]["form"],
        "a-module"
    );
    /// An extension that binds nothing, and ships a module.
    #[derive(Debug)]
    struct Lends;
    impl antt_terms::native::NativeExtension for Lends {
        fn name(&self) -> &'static str {
            "lends"
        }
        fn summary(&self) -> &'static str {
            "binds nothing"
        }
        fn module(&self) -> Option<antt_terms::native::NativeModule> {
            Some(antt_terms::native::NativeModule {
                name: "Prim.Native.Lends",
                source: "pub data Lent : Type 0 where\n  lent : Lent\n",
            })
        }
    }
    static LENDS: Lends = Lends;
    static ALL: [antt_terms::native::ExtensionRef; 1] = [&LENDS];
    let entry = "t : Type 0\nt = Lent\n";
    let c = antt_terms::with_large_stack(move |stack| {
        let natives = antt_terms::native::NativeRegistry::new(&ALL)
            .select("lends")
            .expect("the one extension");
        check_with(
            entry,
            "L.Main",
            &mut MemoryModules(Map::default()),
            CheckOptions {
                natives,
                ..CheckOptions::on(stack)
            },
        )
    });
    assert_eq!(
        first(&c, entry),
        wanted(
            r#"{"code":"not-in-scope","what":{"also":null,"guess":null,"name":"Lent","option_of":null,"why":{"add":{"line":"from Prim.Native.Lends use Lent","module":"Prim.Native.Lends","names":["Lent"]},"form":"a-native-module-has-it","module":"Prim.Native.Lends"}}}"#
        )
    );
}

/// The resolver for a text with no project file states the module that it cannot find as a text must write it.
#[test]
fn the_resolver_with_no_project_states_a_module_as_a_text_writes_it() {
    use crate::session::{Modules as _, NoModules};
    let Err(why) = NoModules.read("package.K") else {
        panic!("no module can be had without a project");
    };
    assert!(
        why.starts_with(
            "`use` needs a project file: module `«package».K` can only be found through an "
        ),
        "{why}"
    );
}

/// What stands behind the first names of a dotted name and is no member, and three more refusals. Of the last declaration that is refused: the matter, every field, and the whole message as the program said it before these places were
/// converted.
#[test]
fn what_a_dotted_name_does_not_lead_to_has_its_fields_and_its_words() {
    const PRE: &str = "use L.X\nuse L.A as Q\n\ndata ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\nrecord R : Type 0 where\n  a : ℕ\n\nf : ℕ → ℕ\nf n = g n\n  where\n  g : ℕ → ℕ\n  g k = k\n\n";
    let files = [
        ("L.A", "pub shut : Type 1\nshut = Type 0\n"),
        // (It passes on one `shut` and declares another. It is refused for that, and its table has two rows under one spelling.)
        (
            "L.X",
            "pub from L.A use shut\n\npub shut : Type 1\nshut = Type 0\n",
        ),
    ];
    let mut wrong = Vec::new();
    for (k, (text, matter, said)) in [
        (
            "t : R → ℕ\nt r = R.b r\n",
            r#"{"code":"no-such-member","member":"b","of":"R = L.Main.R","of_is":{"form":"record"},"written":"R.b"}"#,
            "record `R` has no field `b`",
        ),
        (
            "t : ℕ\nt = ℕ.one\n",
            r#"{"code":"no-such-member","member":"one","of":"ℕ = L.Main.ℕ","of_is":{"constructors":["zero","suc"],"form":"data-type","like_a_derived_name":false},"written":"ℕ.one"}"#,
            "`ℕ.one`: data type `ℕ` has no constructor `one` and no derived definition `one` — its constructors are `zero`, `suc`",
        ),
        (
            "t : ℕ\nt = ℕ.rec\n",
            r#"{"code":"no-such-member","member":"rec","of":"ℕ = L.Main.ℕ","of_is":{"constructors":["zero","suc"],"form":"data-type","like_a_derived_name":true},"written":"ℕ.rec"}"#,
            "`ℕ.rec`: data type `ℕ` has no constructor `rec` and no derived definition `rec` — its constructors are `zero`, `suc`. The derived names are `ℕ.NoConfusion`, `ℕ.no_confusion`, `ℕ.diag`, `ℕ.set_by_fields`, `ℕ.discrete_by_fields`, `ℕ.ap_c` for each constructor `c`, and `ℕ.tail_c_d` where a later field's type mentions constructor `c`'s field `d` (counted from 0) and two or more fields come after it — all for an unindexed type only — and `ℕ.Below`, `ℕ.below`, `ℕ.rec_below`, indexed or not",
        ),
        (
            "t : ℕ → ℕ\nt package.L.Main.f.x = zero\n",
            r#"{"code":"no-such-member","member":"x","of":"f = L.Main.f","of_is":{"form":"definition"},"written":"package.L.Main.f.x"}"#,
            "`package.L.Main.f.x`: `f` is a definition, not a record or data type, so it has no member `x`",
        ),
        (
            "t : ℕ\nt = Prim.rw.x\n",
            r#"{"code":"no-such-member","member":"x","of":"rw = Prim.rw","of_is":{"form":"something-else"},"written":"Prim.rw.x"}"#,
            "`Prim.rw.x`: `rw` is neither a record nor a data type, so it has no member `x`",
        ),
        (
            "t : ℕ\nt = package.L.Main.zero.x\n",
            r#"{"code":"constructor-has-no-members","constructor":"zero","of_module":null,"written":"package.L.Main.zero.x"}"#,
            "`package.L.Main.zero.x`: `zero` is a constructor, which has no members",
        ),
        (
            "t : ℕ\nt = Prim.refl.x\n",
            r#"{"code":"constructor-has-no-members","constructor":"refl","of_module":"Prim = Prim","written":"Prim.refl.x"}"#,
            "`Prim.refl.x`: `refl` in module `Prim` is a constructor, which has no members",
        ),
        (
            "t : ℕ\nt = package.L.Main.R.a.b\n",
            r#"{"code":"path-goes-on-behind-a-member","item":"R = L.Main.R","written":"package.L.Main.R.a.b"}"#,
            "`package.L.Main.R.a.b`: too many segments after `R`",
        ),
        (
            "t : ℕ\nt = Prim.Id.a.b\n",
            r#"{"code":"path-goes-on-behind-a-member","item":"Id = Prim.Id","written":"Prim.Id.a.b"}"#,
            "`Prim.Id.a.b`: too many segments after `Id`",
        ),
        (
            "t : ℕ\nt = package.L.Main.t\n",
            r#"{"code":"own-path-names-nothing-declared","name":"t","why":{"form":"being-declared"},"written":"package.L.Main.t"}"#,
            "`package.L.Main.t`: `t` is being declared here, and a module's own path names only what it has declared already: write `t`; if a nearer name hides it, give that one another name",
        ),
        (
            "t : ℕ\nt = package.L.Main.Id\n",
            r#"{"code":"own-path-names-nothing-declared","name":"Id","why":{"form":"brought-in"},"written":"package.L.Main.Id"}"#,
            "`package.L.Main.Id`: this module brings `Id` in and does not declare it, and a module's own path names only what it has declared: write `Id`; if a nearer name hides it, write the path of the module that declares it",
        ),
        (
            "t : ℕ\nt = package.L.Main.later\n",
            r#"{"code":"own-path-names-nothing-declared","name":"later","why":{"form":"nothing-above"},"written":"package.L.Main.later"}"#,
            "`package.L.Main.later`: no `later` is declared above this line in this module, and a module's own path names only what it has declared so far: move the declaration up, or check the spelling",
        ),
        (
            "t {ℓ} : ℕ\nt = ℓ\n",
            r#"{"code":"level-parameter-as-a-term","name":"ℓ"}"#,
            "`ℓ` is a level parameter; levels appear only in `Type ℓ` and in level arguments `{ℓ}`",
        ),
        (
            "mod _ (n : ℕ) where\n\nt : ℕ\nt = zero\n",
            r#"{"code":"module-block-declares-nothing"}"#,
            "this `mod _` block has parameters, but it holds no definition, axiom or type to take them; add one, or remove the parameters",
        ),
        (
            "mod _ (n : ℕ) where\n  infixl 6 ◌+◌\n  t : ℕ\n  t = n\n",
            r#"{"code":"fixity-of-what-the-block-does-not-declare","name":"◌+◌"}"#,
            "this fixity names `◌+◌`, which is not declared in this block",
        ),
        (
            "t : ℕ\nt = X.shut\n",
            r#"{"code":"ambiguous-in-a-module","declarations":2,"module":"L.X = L.X","written":"X.shut"}"#,
            "`X.shut` is ambiguous in module `L.X` (2 declarations)",
        ),
        (
            "record Q : Type 0 where\n  q : ℕ\n\nt : ℕ\nt = Q.nosuch.y\n",
            r#"{"code":"own-item-hides-a-module","module":"Q","own":"Q","written":"Q.nosuch.y"}"#,
            "`Q.nosuch.y`: this file's own `Q` hides the module name `Q`; rename it, or bring the module in under another name (`use … as …`)",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let entry = format!("{PRE}{text}");
        let c = run_as(&files, "L.Main", &entry);
        let e = (c.stopped.as_ref())
            .or_else(|| c.decls.iter().rev().find_map(|d| d.errors.first()))
            .expect("refused");
        let found = super::matter_term::short(e, &entry);
        let wanted: serde_json::Value = serde_json::from_str(matter).expect("it is JSON");
        if found != wanted || e.message.to_string() != said {
            wrong.push(format!("ROW {k} {found} {}", e.message));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// What is refused of a pattern's form, and of a nested action's place: the matter, every field, and the whole message.
#[test]
fn what_is_no_pattern_has_its_fields_and_its_words() {
    const PRE: &str = "use L.A\n\ndata ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n\nrecord R : Type 0 where\n  a : ℕ\n\ninfixl 1 ◌>>=◌\n◌>>=◌ : ℕ → (ℕ → ℕ) → ℕ\nm >>= f = f m\n\nf : ℕ → ℕ\nf n = n\n\n";
    let files = [(
        "L.A",
        "pub data L : Type 0 where\n  one : L → L\n  ◌∷◌ : L → L → L\n",
    )];
    let mut wrong = Vec::new();
    for (k, (text, matter, said)) in [
        (
            "t : ℕ → ℕ\nt 0 = zero\n",
            r#"{"code":"numeral-in-a-pattern"}"#,
            "a numeral cannot stand in a pattern: for a number write its constructors, or bind a name and test it in the body; for a dimension bind a name",
        ),
        (
            "t : ℕ → ℕ\nt \"a\" = zero\n",
            r#"{"code":"quoted-text-in-a-pattern"}"#,
            "a quoted text cannot stand in a pattern: bind a name and test it in the body, a character by `compare (code c) b'a'` (`Prim.Native.Nat`; `code` of `Prim.Native.Char`), a text by `compare s \"a\"` (`Prim.Native.String`)",
        ),
        (
            "t : ℕ → ℕ\nt (← x) = x\n",
            r#"{"code":"nested-action-in-a-pattern"}"#,
            "this is not a pattern: `(← t)` is a nested action of a `do` statement (a constructor or a variable called `←` is written `«←»` first in a bracket)",
        ),
        (
            "t : (ℕ → ℕ) → ℕ\nt «←» = do\n  f (← zero)\n",
            r#"{"code":"nested-action-where-the-arrow-is-a-name"}"#,
            "`(← t)` is a nested action of a `do` statement, and `←` is also a name in scope here, which this text could be meant to apply: for the name write `(«←» t)`; for the action write `x ← t` as a statement of its own, or rename what is called `←`",
        ),
        (
            "t : ℕ\nt = do\n  f (λ x. (← x))\n",
            r#"{"code":"nested-action-cannot-be-lifted"}"#,
            "a nested action `(← t)` runs just before the statement of the `do` block that it stands in, so nothing around it may bind or assume anything. Write `x ← t` as a statement, or a `do` block here. Only these may lie between it and the statement: an application, brackets, a tuple, an implicit argument, a record's value, an arrow `A → B`, and an `elim` whose scrutinee the action stands in. Here something else does: a binder, a case, a face, a probe's `{! !}`, another keyword's argument or a tactic's call. (The name `←` is written `«←»`.)",
        ),
        (
            "t : ℕ → ℕ\nt x = (← x)\n",
            r#"{"code":"nested-action-with-no-do-block"}"#,
            "`(← e)` is no term here: to turn an equation round, write `sym e`, from a path library (`←` does that only to an entry of a tactic's list, `rw (← e) t`); to run an action first, write it in a statement of a `do` block. (The name `←` is written `«←»`.)",
        ),
        (
            "t : ℕ\nt = suc do\n      zero\n    zero\n",
            r#"{"code":"goes-on-behind-a-do-block"}"#,
            "a line further left has ended the `do` block above, and only the next part of an operator that began before the block, such as `else`, goes on behind it: for a new statement, start the line at its block's column; to go on with the term, put the block in parentheses",
        ),
        (
            "abbrev ∣◌∣ : ℕ → ℕ\n∣ n ∣ = n\n\nt : (ℕ → ℕ → ℕ) → ℕ\nt f = f do\n      zero\n    ∣ zero ∣\n",
            r#"{"code":"goes-on-behind-a-do-block"}"#,
            "a line further left has ended the `do` block above, and only the next part of an operator that began before the block, such as `else`, goes on behind it: for a new statement, start the line at its block's column; to go on with the term, put the block in parentheses",
        ),
        (
            "t : ℕ → ℕ\nt (Type 0) = zero\n",
            r#"{"code":"not-a-pattern"}"#,
            "this is not a pattern: a pattern is a constructor applied to patterns, a name, `_`, `(x → h)`, a tuple pattern or a record's pattern",
        ),
        (
            "t : ℕ → ℕ\nt (let x = zero in x) = zero\n",
            r#"{"code":"pattern-expected"}"#,
            "expected a pattern",
        ),
        (
            "t : {n : ℕ} → ℕ → ℕ\nt {0} x = x\n",
            r#"{"code":"implicit-pattern-of-another-form"}"#,
            "an implicit pattern is `{x}` or `{x = p}`",
        ),
        (
            "t : ℕ → ℕ\nt n = elim n [ zero ↦ zero | suc (suc k → h) ↦ h ]\n",
            r#"{"code":"hypothesis-pattern-of-another-form"}"#,
            "a hypothesis pattern is `(x → h)` with two names",
        ),
        (
            "t : ℕ × ℕ → ℕ\nt ((x → h), y) = y\n",
            r#"{"code":"hypothesis-pattern-in-a-tuple"}"#,
            "`(x → h)` names the induction hypothesis of a recursive constructor field, and a part of a tuple or a record is not one — write a name there (and match it with `elim` on the right if needed)",
        ),
        (
            "t : ℕ × ℕ → ℕ\nt (λ x. x, y) = y\n",
            r#"{"code":"component-of-a-tuple-pattern-is-no-pattern"}"#,
            "a part of a tuple's or a record's pattern is a pattern: a name, `_`, a constructor applied to patterns, a tuple or a record's pattern",
        ),
        (
            "t : ℕ × ℕ → ℕ\nt = λ (suc x, y). y\n",
            r#"{"code":"pattern-of-a-lambda-or-a-let-of-another-form"}"#,
            "a tuple pattern or a record's pattern holds names, `_` and nested patterns of those two kinds",
        ),
        (
            "t : ℕ → ℕ\nt n = elim n [ one ↦ zero ]\n",
            r#"{"code":"left-side-of-a-case-is-no-constructor","name":"one"}"#,
            "a case's left side must be a constructor applied to patterns, or, after the first case, a name or `_`; `one` is not a constructor in scope here, so it would only bind a variable. Check the constructor's spelling and that its data type is in scope. If the scrutinee's type is a record with no fields, such as Prim's `Unit` (whose `tt` is a definition, not a constructor), there is nothing to match: drop the `elim` and write the body directly",
        ),
        (
            "t : ℕ → ℕ\nt n = elim n [ _ ↦ zero ]\n",
            r#"{"code":"left-side-of-a-case-is-no-constructor","name":null}"#,
            "a case's left side must be a constructor applied to patterns, or, after the first case, a name or `_`; write a case for each constructor, and take a tuple apart first: `let (a, b) = e in elim b [ … ]`",
        ),
        (
            "t : ℕ → ℕ\nt (f x) = x\n",
            r#"{"code":"variable-applied-in-a-pattern","name":"f","why":{"form":"a-definition-has-the-name"}}"#,
            "`f` is applied to arguments in a pattern, but `f` is not a constructor, nor declared `pattern abbrev` (a pattern is made of constructors, variables and `_`); a constructor that it hides is written `T.c`",
        ),
        (
            "t : ℕ → ℕ\nt (succ x) = x\n",
            r#"{"code":"variable-applied-in-a-pattern","name":"succ","why":{"form":"none-in-scope"}}"#,
            "`succ` is applied to arguments in a pattern, but no constructor `succ` is in scope (a pattern is made of constructors, variables and `_`)",
        ),
        (
            "t : A.L → ℕ\nt (one x) = zero\n",
            r#"{"code":"variable-applied-in-a-pattern","name":"one","why":{"form":"a-module-has-one","not_brought":{"add":{"line":"from L.A use one","module":"L.A","names":["one"]},"module":"L.A"}}}"#,
            "`one` is applied to arguments in a pattern, but no constructor `one` is in scope: add `from L.A use one` (module `L.A`, which a `use` line of this file names, has one, but no line brings it in) (a pattern is made of constructors, variables and `_`)",
        ),
        (
            "t : A.L → ℕ\nt (x ∷ xs) = zero\n",
            r#"{"code":"name-part-of-a-constructor-read-as-a-variable","constructor":"◌∷◌","name_part":"∷","not_brought":{"add":{"line":"from L.A use ◌∷◌","module":"L.A","names":["◌∷◌"]},"module":"L.A"}}"#,
            "`∷` was read as a variable in this pattern, because the constructor `◌∷◌` is not in scope: add `from L.A use ◌∷◌` (module `L.A`, which a `use` line of this file names, has it, but no line brings it in)",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let entry = format!("{PRE}{text}");
        let c = run_as(&files, "L.Main", &entry);
        let e = (c.stopped.as_ref())
            .or_else(|| c.decls.iter().find_map(|d| d.errors.first()))
            .expect("refused");
        let found = super::matter_term::short(e, &entry);
        let wanted: serde_json::Value = serde_json::from_str(matter).expect("it is JSON");
        if found != wanted || e.message.to_string() != said {
            wrong.push(format!("ROW {k} {found} {}", e.message));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
