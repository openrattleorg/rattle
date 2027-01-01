// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A child and an item of one spelling, on the way and at the first name; what hides the file's own child.

use super::*;

/// A step is the child's also where the file may not name the child: the path is refused for that, and the module's table is not asked. `lib.D` has a private child
/// and a `pub` record of one spelling, whose declaration is refused for that and keeps its name in the table. From beside, a name that goes on behind that spelling was refused alone, and was the record's field beside a declaration that names
/// `lib.D`, and through a row. From below it is the child's.
#[test]
fn a_step_is_the_childs_also_where_the_file_may_not_name_the_child() {
    let d = format!(
        "pub mod K\nmod a_b\n\npub record a_b : Type 1 where\n  pub fst : Type 0\n\n\
         abbrev pub v : a_b\nv = record {{ fst = Prim.Unit {{0}} }}\n\n{Y}"
    );
    let files = [
        LIB,
        ("src/D.antt", &*d),
        ("src/D/a_b.antt", "abbrev pub fst : Type 1\nfst = Type 0\n"),
        ("src/X.antt", "pub use lib.D as DD\n"),
    ];
    let said = |from, text: &str| {
        said_alone_and_beside_a_mention_of_d("a-private-child-and-a-record", &files, from, text)
    };
    for (header, d_written) in D_AS_WRITTEN {
        let text = format!("{header}abbrev pub t : Type 0\nt = {d_written}.a_b.fst lib.X.DD.v\n");
        let refused = said(BESIDE_D, &text);
        let [(name, why)] = &refused[..] else {
            panic!("{text}{refused:?}")
        };
        assert_eq!(name, "lib.Z.t", "{text}");
        assert!(
            why.contains("is private to `lib.D` and the modules below it: to be named from `lib.Z` it wants `pub mod a_b` in `lib.D`"),
            "{text}{why}"
        );
        let text = format!("{header}abbrev pub t : Type 1\nt = {d_written}.a_b.fst\n");
        assert_eq!(said(BELOW_D, &text), [], "{text}");
    }
}

/// A row for the module's own child changes nothing: the step is the child's. `lib.D` has a child, a row that brings that child under its own name, and declares a record of the same spelling. The
/// declaration is refused, and its name stands in the table all the same. An item's member covers a module's name behind a row: that rule is for a
/// row that denotes some other module.
#[test]
fn a_row_for_the_modules_own_child_does_not_stop_the_step_at_an_item() {
    for (n, (child, file)) in [("a_b", "src/D/a_b.antt"), ("K2", "src/D/K2.antt")]
        .into_iter()
        .enumerate()
    {
        let d = format!(
            "pub mod K\npub mod {child}\npub use lib.D.{child}\n\npub record {child} : Type 1 where\n  pub fst : Type 0\n\n{Y}"
        );
        let files = [
            LIB,
            ("src/D.antt", &*d),
            (file, "abbrev pub fst : Type 1\nfst = Type 0\n"),
            ("src/X.antt", "pub use lib.D as DD\n"),
        ];
        for from in [BELOW_D, BESIDE_D] {
            for (header, d_written) in D_AS_WRITTEN {
                let text = format!("{header}abbrev pub t : Type 1\nt = {d_written}.{child}.fst\n");
                let tag = format!("a-child-its-row-and-an-item-{n}");
                let said = said_alone_and_beside_a_mention_of_d(&tag, &files, from, &text);
                assert_eq!(said, [], "{d}{text}");
            }
        }
    }
}

/// The readings of a text settle where a refusal would leave the rest of a probe unread. `lib.D` has a child, a row for that child, and declares a record of the same spelling, which is refused and
/// whose name stands in the table; the child has a `pub` definition `m`. If the probe's first name were the child's with no table of `lib.D` and the record's with it, the second name, which has
/// `lib.D` fetched, would be read in one reading and go unread in the next, and the edge to `lib.D` would come and go.
#[test]
fn the_readings_settle_where_a_refusal_would_leave_the_rest_of_a_probe_unread() {
    let d = format!(
        "pub mod K\npub mod a_b\npub use lib.D.a_b\n\npub record a_b : Type 1 where\n  m : Type 0\n\n{Y}"
    );
    for (header, d_written) in D_AS_WRITTEN {
        let text = format!("{header}pub g : Type 1\ng = {{! {d_written}.a_b.m lib.D.y !}}\n");
        let tree = Tree::new(
            "a-probe-behind-the-pair",
            &[
                LIB,
                ("src/D.antt", &d),
                ("src/D/a_b.antt", "abbrev pub m : Type 1\nm = Type 0\n"),
                ("src/X.antt", "pub use lib.D as DD\n"),
                ("src/D/K.antt", &text),
            ],
        );
        for cache in [false, true, true] {
            let told = told_with_holes(&tree, &["D.K"], cache);
            for (module, stopped, decls) in &told {
                assert_eq!(*stopped, None, "{text}{module}, cache: {cache}");
                let holes = |(_, status): &&(String, Status)| *status != Status::Admitted;
                let with_holes: Vec<_> = decls.iter().filter(holes).cloned().collect();
                // (of a module that is taken from its checked file no declaration is reported)
                let expected = match &**module {
                    "lib.D.K" if !decls.is_empty() => vec![("g".to_string(), Status::HasHoles)],
                    "lib.D" => vec![("a_b".to_string(), Status::Rejected)],
                    _ => Vec::new(),
                };
                assert_eq!(with_holes, expected, "{text}{module}, cache: {cache}");
            }
        }
    }
}

/// So too for the first name, and where the module reached is the file's own. `lib.D` has a child, and its header brings an item of the same spelling. If the first name were the child only
/// where the child is at hand, a probe's first name would be read past while it is not, the second name would have a module below the child fetched, and the first would then be refused.
#[test]
fn the_readings_settle_where_the_files_own_header_has_a_child_and_an_item_of_one_spelling() {
    for probe in [
        "G_.R1.R1.G_.K.y lib.D.G_.K.y",
        "lib.D.G_.R1.R1.G_.K.y lib.D.G_.K.y",
        "G_.R1.y lib.D.G_.K.y",
        "G_.zz.y lib.D.G_.K.y",
    ] {
        let d =
            format!("pub mod G_\nfrom lib.i use G_\n\n{Y}\npub t : Type 1\nt = {{! {probe} !}}\n");
        for up in ["pub use lib.D as R1\n\n", ""] {
            let tree = Tree::new(
                "the-pair-in-the-own-header",
                &[
                    LIB,
                    ("src/i.antt", "abbrev pub G_ : Type 1\nG_ = Type 0\n"),
                    ("src/D.antt", &d),
                    (
                        "src/D/G_.antt",
                        &format!("pub mod K\npub use lib.D.G_.K as R1\n\n{Y}"),
                    ),
                    ("src/D/G_/K.antt", &format!("{up}{Y}")),
                ],
            );
            // (of a module that is taken from its checked file no declaration is reported)
            let told = [false, true, true].map(|cache| {
                let all = told_with_holes(&tree, &["D"], cache).into_iter();
                all.map(|(module, stopped, _)| (module, stopped))
                    .collect::<Vec<_>>()
            });
            assert!(told[0] == told[1] && told[0] == told[2], "{d}{told:?}");
            for (module, stopped) in &told[0] {
                let gave_up = |why: &String| why.contains("could not settle");
                assert!(
                    !stopped.as_ref().is_some_and(gave_up),
                    "{d}{module}: {stopped:?}"
                );
            }
        }
    }
}

/// Where names follow, the first name is the file's own child before a declaration of that spelling: a definition, or a record, which is refused and whose name is bound all the same; and so behind the
/// module's own whole path. It does not hang on whether another declaration names the child. A nearer binding still hides the child: a variable, and a name of a `where` block.
#[test]
fn the_first_name_is_the_files_own_child_before_an_item_of_its_spelling() {
    for (beside_it, clash) in [
        ("\na_b : Type 1\na_b = Type 0\n\n", &[][..]),
        (
            "\npub record a_b : Type 1 where\n  pub x : Type 0\n\n",
            &["lib.D.a_b"],
        ),
    ] {
        for path in ["a_b.x", "lib.D.a_b.x", "package.lib.D.a_b.x"] {
            for more in ["", "\nabbrev pub other : Type 1\nother = lib.D.a_b.w\n"] {
                let d =
                    format!("pub mod a_b\n{beside_it}abbrev pub t : Type 1\nt = {path}\n{more}");
                let tree = Tree::new(
                    "the-first-name-is-the-child",
                    &[
                        LIB,
                        ("src/D.antt", &d),
                        (
                            "src/D/a_b.antt",
                            &format!("{X}\nabbrev pub w : Type 1\nw = Type 0\n"),
                        ),
                    ],
                );
                for cache in [false, true, true] {
                    let refused: Vec<String> = (refused_in(&tree, &["D"], cache).into_iter())
                        .map(|(name, _)| name)
                        .collect();
                    assert_eq!(refused, clash, "{d}cache: {cache}");
                }
            }
        }
    }
    // (under a variable of that spelling, or a `where` function, the name is a projection from that)
    for t in [
        "t a_b = a_b.x\n",
        "t r = a_b.x\n  where\n    a_b : R\n    a_b = r\n",
    ] {
        let d = format!(
            "pub mod a_b\n\npub record R : Type 1 where\n  pub x : Type 0\n\npub t : R → Type 0\n{t}"
        );
        let tree = Tree::new(
            "a-nearer-name-hides-the-child",
            &[LIB, ("src/D.antt", &d), ("src/D/a_b.antt", X)],
        );
        assert_eq!(refused_in(&tree, &["D"], false), [], "{d}");
    }
    // (a name that is all the path of a module below the child is told so, though its first name is also that of a declaration, which is refused for the clash)
    let d = "pub mod C\n\nC : Type 1\nC = Type 0\n\nabbrev pub t : Type 1\nt = C.Sub\n";
    let tree = Tree::new(
        "all-a-modules-path-behind-the-child",
        &[
            LIB,
            ("src/D.antt", d),
            ("src/D/C.antt", "pub mod Sub\n"),
            ("src/D/C/Sub.antt", X),
        ],
    );
    let of_t: Vec<String> = (refused_in(&tree, &["D"], false).into_iter())
        .filter(|(name, _)| name == "lib.D.t")
        .map(|(_, why)| why)
        .collect();
    assert_eq!(
        of_t,
        ["`C.Sub` is a module, which cannot stand here: name something in it, `C.Sub.…`"]
    );
}

/// A declaration is refused beside a child of its characters that is given, and that no `mod` line declares: here the library's tree is given, since `P` has no text among the resolver's modules.
/// Escaped as plain.
#[test]
fn a_declaration_beside_a_given_child_of_its_characters_is_refused() {
    for (s, child) in [("a_b", "P.a_b"), ("K2", "P.K2")] {
        let c = run_as(&[(child, X)], "P", &format!("{s} : Type 1\n{s} = Type 0\n"));
        assert!(c.stopped.is_none(), "{:?}", c.stopped);
        let (status, error) = told_of(&c, s);
        assert_eq!(status, Status::Rejected, "{s}");
        let said = error.map(|e| e.1).unwrap_or_default();
        assert!(
            said.contains(
                "is already a name of this module (the library has a child module of that name"
            ),
            "{s}: {said}"
        );
    }
}

/// A row that a glob would bring yields to what the module has of its own under those characters, escaped or plain. Nothing is refused for it. An item yields to a child: the
/// table has no such item, so the bare path is told that it is a module, and with a name behind it the step is the child's. A module's row yields to a declaration: the path means the
/// declared item, and nothing lies behind it.
#[test]
fn a_globs_row_yields_to_a_child_and_to_a_declaration_of_its_characters() {
    for (s, file) in [("a_b", "src/D/a_b.antt"), ("K2", "src/D/K2.antt")] {
        let item = format!("abbrev pub {s} : Type 1\n{s} = Type 0\n");
        let reader = format!(
            "abbrev pub bare : Type 1\nbare = lib.D.{s}\n\nabbrev pub behind : Type 1\nbehind = lib.D.{s}.x\n"
        );
        for (d, c, child, refused, told) in [
            (
                format!("pub mod C\npub mod {s}\npub from lib.D.C use *\n"),
                item.clone(),
                Some(file),
                "lib.Z.bare",
                "is a module, which cannot stand here",
            ),
            (
                format!("pub mod C\npub from lib.D.C use *\n\n{item}"),
                format!("pub use lib.Other as {s}\n"),
                None,
                "lib.Z.behind",
                "",
            ),
        ] {
            let mut files = vec![
                LIB,
                ("src/D.antt", &*d),
                ("src/D/C.antt", &*c),
                ("src/Other.antt", X),
                ("src/Z.antt", &*reader),
            ];
            files.extend(child.map(|file| (file, X)));
            let tree = Tree::new("a-globs-row-yields", &files);
            let said = refused_in(&tree, &["D", "Z"], false);
            let [(name, why)] = &said[..] else {
                panic!("{d}{said:?}")
            };
            assert_eq!(name, refused, "{d}{why}");
            assert!(why.contains(told), "{d}{why}");
        }
    }
}

/// A child of the file's own that is spelled like the file's library covers the library at the first name, whether or not the child can be had: `lib.D.K.y` in `lib.D.K`, beside `mod lib`, is no path
/// from the roots, and is refused. Behind `package` it is one. (Where the child could not be had the first name was the library's.)
#[test]
fn a_child_spelled_like_the_library_covers_it_whether_or_not_it_can_be_had() {
    for child in [X, "((((\n"] {
        let tree = |path: &str| {
            Tree::new(
                "a-child-covers-the-library",
                &[
                    LIB,
                    ("src/D.antt", "pub mod K\n"),
                    (
                        "src/D/K.antt",
                        &format!("mod lib\n\n{Y}\nabbrev pub t : Type 1\nt = {path}\n"),
                    ),
                    ("src/D/K/lib.antt", child),
                ],
            )
        };
        for cache in [false, true, true] {
            let why = why_t_is_refused(&tree("lib.D.K.y"), "D.K", cache);
            assert!(why.starts_with("`lib.D.K.y`: "), "{child}{why}");
        }
        assert_eq!(refused_in(&tree("package.lib.D.K.y"), &["D.K"], false), []);
    }
}

/// A name that an `open` line brings is no name of the module, and hides the file's own child at the first name, as a variable does: `K.x` is a projection from the opened field. (antt lets such a
/// name stand beside `mod K`.) So at the file's top level and in a `mod _` block, and where the child needs the file: nothing is fetched for the name, and it is not listed. Bare, `K` is the field too.
#[test]
fn a_name_that_an_open_line_brings_hides_the_files_own_child() {
    const I: &str = "pub record In : Type 2 where\n  pub x : Type 1\n\npub record Out : Type 2 where\n  pub K : In\n\n\
                     abbrev pub o : Out\no = record { K = record { x = Type 0 } }\n";
    // (the child's `x` has another type than the field: the texts are admitted only if `K.x` is the field's)
    const CHILDS_X: &str = "abbrev pub x : Type 2\nx = Type 1\n";
    const W: &str = "abbrev pub w : Type 1\nw = Type 0\n";
    let at_the_top = format!(
        "pub mod K\nfrom lib.i use In, Out, o\n\nopen o use K\n\n{W}\nabbrev pub t : Type 1\nt = K.x\n\npub b : In\nb = K\n"
    );
    let in_a_block = format!(
        "pub mod K\nfrom lib.i use In, Out\n\n{W}\nmod _ (r : Out) where\n  open r use K\n\n  abbrev pub t : Type 1\n  t = K.x\n\n  pub b : In\n  b = K\n"
    );
    for d in [at_the_top, in_a_block] {
        for child in [
            CHILDS_X.to_string(),
            format!("from lib.D use w\n\n{CHILDS_X}"),
        ] {
            let tree = Tree::new(
                "an-opened-name-hides-the-child",
                &[
                    LIB,
                    ("src/i.antt", I),
                    ("src/D.antt", &d),
                    ("src/D/K.antt", &child),
                ],
            );
            for cache in [false, true, true] {
                let refused = refused_in(&tree, &["D", "D.K"], cache);
                assert_eq!(refused, [], "{d}{child}cache: {cache}");
            }
            assert_eq!(header_lines(&tree, "lib.D", &["paths"]), ["paths "], "{d}");
        }
    }
}
