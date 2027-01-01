// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Files that no check wrote.

use super::*;
use antt_text::binary::encode;

const TRUE: &str = "\"M.t\" : Type 1\n\"M.t\" = Type 0\n";
const FALSE: &str = "data \"N.E\" : Type 0 where\n\n\"N.f\" : \"N.E\"\n\"N.f\" = record {}\n";

/// Under each choice of kernel.
#[track_caller]
fn ends(args: &[&str], status: i32, words: &[&str]) {
    for kernel in kernels().iter().copied().chain(["both"]) {
        super::ends(&[&["--kernel", kernel], args].concat(), status, words);
    }
}

fn forged(module: &str, text: &str, lines: &str) -> Vec<u8> {
    written(&[[module, text, lines]], Written::Alone).remove(0)
}

#[test]
fn a_false_item_is_refused_in_every_form() {
    let dir = Scratch::new("false");
    let (good, bad) = (forged("M", TRUE, ""), forged("N", FALSE, ""));
    dir.put("good/M.oantt", &good);
    ends(
        &[&dir.at("good")],
        0,
        &["1 module checked", "checked: 1 item\n"],
    );
    ends(&[&dir.put("f.core.antt", FALSE)], 1, &["\"N.f\": "]);
    for place in ["N.oantt", "long/N.oantt", "x.oantt"] {
        let folder = place.replace('/', "-");
        dir.put(&format!("{folder}/M.oantt"), &good);
        dir.put(&format!("{folder}/{place}"), &bad);
        ends(&[&dir.at(&folder)], 1, &["\"N.f\": "]);
    }
    let stated = written(&[["N", FALSE, ""]], Written::WithNoBodies);
    dir.put("stated/N.oantt", &stated[0]);
    let args = ["--allow-axioms", "N.f", &dir.at("stated")];
    ends(&args, 1, &["was left out"]);
    // (names that an archive gives to what is not read)
    for name in ["N.oantt/", "// N.oantt", "//", "rests/N", "sum/all.oantt/"] {
        let last = archive(&[("M.oantt/", &good), (name, &bad)]);
        let first = archive(&[(name, &bad), ("M.oantt/", &good)]);
        ends(&[&dir.put("last.a", last)], 1, &["\"N.f\": "]);
        ends(&[&dir.put("first.a", first)], 1, &["\"N.f\": "]);
    }
    for text in [
        "u : Type 0\nu = Type 0\n",
        "data D : Type 0 where\n  c : (D → D) → D\n",
        "data E : Type 0 where\n\nf : E\nf = f\n",
        "data E : Type 0 where\n\nf : E\n",
    ] {
        ends(&[&dir.put("t.core.antt", text)], 1, &[]);
    }
}

/// On several threads such a body is checked last.
#[test]
fn a_false_body_under_a_seal_is_refused() {
    let dir = Scratch::new("sealed");
    let text = "data \"N.E\" : Type 0 where\n\nsymbol \"N.@{f}\" ≤ ⊤\n\n\"N.f.@unfolding\" : \"N.E\"\n\"N.f.@unfolding\" = record {}\n\n\
        sealed \"N.f\" : Sub \"N.E\" [Υ \"N.@{f}\" ↦ \"N.f.@unfolding\"]\n";
    dir.put("c/N.oantt", forged("N", text, ""));
    ends(&[&dir.at("c")], 1, &["N.f.@unfolding"]);
}

#[test]
fn a_body_that_meets_a_limit_is_named_and_the_rest_is_checked() {
    let dir = Scratch::new("left");
    let sealed = |f: &str, ty: &str, body: &str| {
        format!(
            "symbol \"N.@{{{f}}}\" ≤ ⊤\n\n\"N.{f}.@unfolding\" : {ty}\n\"N.{f}.@unfolding\" = {body}\n\n\
             sealed \"N.{f}\" : Sub ({ty}) [Υ \"N.@{{{f}}}\" ↦ \"N.{f}.@unfolding\"]\n\n"
        )
    };
    let long = |x: &str| format!("let y : {{}} = {x} in ").repeat(50_000) + x;
    let text = sealed("f", "{} → {}", &format!("λ x. {}", long("x")))
        + &sealed("g", "{} → {}", "λ x. \"N.f\" x")
        + &sealed("h", "{} → {} → {}", &format!("λ x z. {}", long("z")));
    dir.put("c/N.oantt", forged("N", &text, ""));
    ends(&[&dir.at("c")], 0, &["passed"]);
    for jobs in ["1", "4"] {
        let args = [
            "-j",
            jobs,
            "--kernel",
            "new",
            "--step-limit",
            "5000",
            &dir.at("c"),
        ];
        super::ends(
            &args,
            3,
            &[
                "`N.f.@unfolding`",
                "`N.h.@unfolding`",
                "2 checks met a limit",
            ],
        );
    }
}

#[test]
fn a_damaged_file_is_not_passed_over() {
    let dir = Scratch::new("damaged");
    let good = forged("M", TRUE, "");
    let beside = |tag: &str, bytes: &[u8], words: &str| {
        dir.put(&format!("{tag}/M.oantt"), &good);
        dir.put(&format!("{tag}/N.oantt"), bytes);
        ends(&[&dir.at(tag)], 1, &["N.oantt", words]);
        let both = archive(&[("M.oantt/", &good), ("N.oantt/", bytes)]);
        ends(&[&dir.put("both.a", both)], 1, &["N.oantt", words]);
    };
    let other = forged("N", &TRUE.replace('M', "N"), "");
    for at in [0, 20, other.len() / 2, other.len() - 1] {
        let mut bytes = other.clone();
        bytes[at] ^= 1;
        beside("bit", &bytes, "");
    }
    beside("cut", &other[..other.len() - 1], "is damaged");
    let changed = |from: &str, to: &str| {
        let at = place(from, &other).expect("it is there");
        [&other[..at], to.as_bytes(), &other[at + from.len()..]].concat()
    };
    beside("name", &changed("N.t", "N.u"), "is damaged");
    let count = resealed(&changed("items 1", "items 2"));
    beside("count", &count, "announces 2 items");
    let count = resealed(&changed("items 1", "items 100000000000000"));
    beside("count", &count, "announces 100000000000000 items");
    // (the item's last number, spelled in nineteen bytes as 2^128 more than it is, in a body that is eighteen bytes longer: a reader that drops the bits past the 128th reads the number that it was. The words are those of the session's reader)
    let longer = changed("body 36", "body 54");
    let at = longer.len() - 1 - DIRECTORY.len() - SHOWS.len() - READS.len();
    let nineteen = [&[longer[at] | 0x80][..], &[0x80; 17], &[4]].concat();
    let past = [&longer[..at], &nineteen[..], &longer[at + 1..]].concat();
    beside("past", &resealed(&past), "an integer longer than 64 bits");
    let twin = forged("M", &TRUE.replace(".t", ".u"), "");
    beside("twice", &twin, "a second file of the module M");
    beside("empty", b"", "has no checked file");
    beside("mark", b"--@ antt-source-only 1\n", "has no checked file");
    beside(
        "format",
        b"--@ antt-checked 1\n",
        "is not a checked file of format",
    );
    for (lines, words) in [
        ("--@ nonsense 1\n", "is damaged"),
        ("--@ module O\n", "is damaged"),
        ("--@ holes [1]\n", "has holes"),
        ("--@ refused []\n", "were not admitted"),
        ("--@ skipped []\n", "were not admitted"),
        ("--@ import O - -\n", "the module O has no whole file"),
        ("--@ saw O - -\n", "the module O has no whole file"),
        ("--@ part 0\n", "the module N has no whole file"),
    ] {
        beside("line", &forged("N", &TRUE.replace('M', "N"), lines), words);
    }
    beside("owner", &forged("N", &TRUE.replace('M', "O"), ""), "");
    let whole = archive(&[("M.oantt/", &good)]);
    let cut = dir.put("cut.a", &whole[..whole.len() - 9]);
    ends(&[&cut], 1, &["is cut short"]);
    let thin = dir.put("thin.a", [b"!<thin>\n", &whole[8..]].concat());
    ends(&[&thin], 1, &["is not a GNU archive"]);
    let named_inside = dir.put("bsd.a", archive(&[("#1/20", &good)]));
    ends(&[&named_inside], 1, &["is not a GNU archive"]);
    let packed = dir.put("z.a", [&whole[..66], b"Z", &whole[67..]].concat());
    ends(&[&packed], 1, &["is not a GNU archive"]);
}

/// A session hands its own definitions for the Kan rules over on trust. No text can name one, so a file is changed to.
#[test]
fn what_only_a_session_takes_is_refused() {
    let dir = Scratch::new("trust");
    let names = "\"M.t\" : (A : Type 0) → (B : (i : 𝕀) → Type 0) → (e : Equiv {0} A (B 0)) → (r s : 𝕀) → \
        (u : V r A (B r) e) → Sub (V s A (B s) e) [r = s ↦ u]\n\"M.t\" = \"L.stands_in\" {0}\n";
    let below = "axiom \"L.stands_in\" {α} : Type α\n";
    let mut file = written(&[["L", below, ""], ["M", names, ""]], Written::Alone).remove(1);
    let at = place("L.stands_in", &file).expect("it is there");
    file[at..at + 11].copy_from_slice(b"coe:V/along");
    dir.put("M.oantt", resealed(&file));
    ends(&[&dir.at("")], 1, &["as they are written"]);
}

#[test]
fn no_input_declares_a_name_under_prim() {
    let dir = Scratch::new("prim");
    for text in [
        "axiom \"Prim.Axiom.more\" : (A : Type 0) → A\n",
        "axiom Prim : (A : Type 0) → A\n",
        "data D : Type 0 where\n  \"Prim.c\" : D\n",
        "data D | \"Prim.E\" : Type 0 where\n",
        "data \"Prim.Native.Char.Char\" : Type 0 where\n",
        "record \"Prim.R\" : Type 0 where\n",
    ] {
        let args = ["--allow-axioms", "Prim.Axiom.more,Prim"];
        let text = dir.put("t.core.antt", text);
        ends(&[&args[..], &[&text]].concat(), 1, &["under Prim"]);
    }
    let again = "axiom \"Prim.Axiom.lem\" : (A : Type 0) → A\n";
    let again = dir.put("t.core.antt", again);
    let args = ["--allow-axioms", "Prim.Axiom.lem", &again];
    ends(&args, 1, &["Prim is built in"]);
    let plus = "\"Prim.Native.Nat.◌+◌\" : Type 1\n\"Prim.Native.Nat.◌+◌\" = Type 0\n";
    for lines in ["", "--@ part 0\n"] {
        dir.put("m/P.oantt", forged("Prim.Native.Nat", plus, lines));
        let args = ["--allow-native-ext", "nat", &dir.at("m")];
        ends(&args, 1, &["a module under Prim"]);
    }
}

#[test]
fn no_axiom_hides_behind_its_name() {
    let dir = Scratch::new("names");
    for (name, allowed) in [("", ""), ("", ","), ("a,b", "a,b"), (" a", "a")] {
        let text = format!("axiom \"{name}\" : (A : Type 0) → A\n");
        let args = ["--allow-axioms", allowed, &dir.put("t.core.antt", text)];
        ends(&args, 1, &["does not name them"]);
    }
    let twice = forged(
        "M",
        "\"M.t\" {aa bb} : Type (aa + 1)\n\"M.t\" = Type aa\n",
        "",
    );
    let at = place("bb", &twice).expect("there");
    let twice = [&twice[..at], b"aa", &twice[at + 2..]].concat();
    dir.put("twice/M.oantt", resealed(&twice));
    ends(
        &[&dir.at("twice")],
        1,
        &["two level parameters of one name"],
    );
    if cfg!(windows) {
        return; // (it has no such file names)
    }
    // (a line end, an escape and a change of direction, in an item's name and in a file's)
    let odd = "axiom \"a\\u{a}\\u{1b}\\u{202e}\" : Type 0\n";
    let (status, said) = core(&[&dir.put("\u{1b}\u{202e}.core.antt", odd)]);
    assert_eq!(status, 1);
    assert!(said.contains("a\\u{a}\\u{1b}\\u{202e}"), "{said}");
    dir.put("\u{1b}\n/\u{202e}.oantt", forged("N", FALSE, ""));
    let said = said + &core(&[&dir.at("\u{1b}\n")]).1;
    assert!(!said.contains(['\u{1b}', '\u{202e}']), "{said:?}");
}

#[test]
fn a_gnu_index_can_precede_the_name_table_or_the_files() {
    let dir = Scratch::new("index");
    let good = forged("M", TRUE, "");
    let long = b"long-module-name.oantt/\nrests/a-long-name.oantt/\n";
    for (name, index) in [("/", &[0; 4][..]), ("/SYM64/", &[0; 8][..])] {
        let plain = archive(&[(name, index), ("M.oantt/", &good)]);
        ends(&[&dir.put("plain.a", plain)], 0, &["1 module checked"]);
        // Only a reader that resolves the second long name can pass over it.
        let named = archive(&[(name, index), ("//", long), ("/0", &good), ("/24", b"x")]);
        ends(
            &[&dir.put("named.a", named)],
            0,
            &["1 module checked", "not read: 1 other member"],
        );
    }
}

#[test]
fn a_gnu_index_cannot_hide_a_checked_file_or_follow_another_member() {
    let dir = Scratch::new("misplaced-index");
    let good = forged("M", TRUE, "");
    for name in ["/", "/SYM64/"] {
        for members in [
            vec![(name, &good[..]), ("M.oantt/", &good)],
            vec![("M.oantt/", &good), (name, &[0; 8])],
            vec![("/", &[0; 4]), (name, &[0; 8]), ("M.oantt/", &good)],
            vec![("//", b"M.oantt/\n"), (name, &[0; 8]), ("/0", &good)],
        ] {
            let file = dir.put("misplaced.a", archive(&members));
            ends(&[&file], 1, &["is not a GNU archive"]);
        }
    }
}

#[test]
fn what_lies_beside_whole_files_is_counted_and_passed_over() {
    let dir = Scratch::new("beside");
    let twice = "--@ limits a\n--@ limits b\n--@ written a\n--@ written b\n--@ passes a\n--@ passes b\n--@ stands a\n--@ stands b\n";
    let (whole, part) = (forged("M", TRUE, twice), forged("M", "", "--@ part 0\n"));
    let long = "rests/a-name-of-more-than-sixteen-bytes/\n".as_bytes();
    let members = [
        ("//", long),
        ("M.oantt/", &whole),
        ("P.oantt/", &part),
        ("C.oantt/", &whole),
        ("/0", b"x"),
        ("sum/all.oantt/", b"x"),
        ("/passes.oantt/", b"x"),
    ];
    let told = "1 module checked; not checked: 1 file with statements alone, 1 second file with the same items; not read: 3 other members";
    ends(&[&dir.put("all.a", archive(&members))], 0, &[told]);
    for stray in ["//", "other/"] {
        let members = [("M.oantt/", &whole[..]), (stray, b"x")];
        let all = dir.put("all.a", archive(&members));
        ends(&[&all], 1, &["is not a checked file"]);
    }
    dir.put("f/M.oantt", forged("M", TRUE, "--@ reads incomplete\n"));
    dir.put("f/judged", "x");
    dir.put("f/records/N.oantt", forged("N", FALSE, ""));
    ends(
        &[&dir.at("f")],
        0,
        &["not read: 1 other file, the folder ", "records"],
    );
}

/// Two inputs, each with a seal over a large body, and `N.t`, whose statement names both seals. Their symbol's name does not show what it opens.
pub fn two_large_bodies(how: &'static str) -> [Vec<u8>; 2] {
    use antt_terms::level::Level;
    use antt_terms::syntax::{Ix, Tm, TmId};
    antt_terms::with_large_stack(move |stack| {
        let (mut g, cost) = (session(Written::Alone, stack), &mut Default::default());
        let ts = g.terms();
        let universe = |n| ts.add(Tm::Type(ts.level(Level::constant(n))));
        let (x, [zero, one, two]) = (ts.name("x"), [0, 1, 2].map(universe));
        let (pi, near) = (|a, b| ts.add(Tm::Pi(x, a, b)), ts.add(Tm::Var(Ix(0))));
        let step = |t, _| pi(near, pi(zero, pi(t, pi(zero, t))));
        let ladder = |n| pi(zero, (0..n).fold(near, step));
        // (under the bound each, and over it together)
        let (large, ty) = match how {
            "both" => (ladder(19), ts.add(Tm::Let(x, one, ladder(17), two))),
            _ => (ladder(20), two),
        };
        let top = ts.add(Tm::CofTop);
        let def = |g: &Globals, d| g.terms().add(Tm::Def(d, g.terms().level_args(&[])));
        let q = g.add_symbol(cost, "M.q", top).expect("a symbol");
        let face = g.terms().add(Tm::CofSym(q));
        let mut seal = |g: &mut Globals, m: &str, opens: Option<TmId>| {
            let p = (g.add_symbol(cost, &format!("{m}.@{{f}}"), top)).expect("a symbol");
            let add = |t| g.terms().add(t);
            let end = opens.map_or(one, |it| add(Tm::Let(x, it, zero, one)));
            let mut its = [ty, add(Tm::Let(x, one, large, end))];
            if opens.is_some() {
                its = [
                    Tm::Pi(x, add(Tm::PrfType(face)), two),
                    Tm::LamP(face, its[1]),
                ]
                .map(add);
            }
            let held = g.add_definition(&format!("{m}.f.@unfolding"), &[], its[0], its[1]);
            let (held, add) = (held.expect("a type"), |t| g.terms().add(t));
            let term = opens.map_or(def(g, held), |_| add(Tm::App(def(g, held), add(Tm::Prf))));
            let seal = add(Tm::SubTy(two, face, term));
            let f = g.add_sealed_definition(cost, &format!("{m}.f"), &[], seal);
            [p, held, f.expect("sealed")]
        };
        let first = seal(&mut g, "M", None);
        let opens = (how == "opens").then(|| def(&g, first[2]));
        let second = seal(&mut g, "N", opens);
        let (ts, [m, n]) = (g.terms(), [first, second].map(|it| def(&g, it[2])));
        let stated = ts.add(Tm::Pi(x, n, ts.add(Tm::Pi(x, m, m))));
        let same = ts.add(Tm::Lam(x, ts.add(Tm::Lam(x, near))));
        let t = match how {
            "axiom" => g.add_assumed_definition("N.t", &[], stated),
            _ => g.add_definition("N.t", &[], stated, same),
        };
        let second = [&second[..], &[t.expect("of a type")]].concat();
        let first = [&[q], &first[..]].concat();
        [("M", first), ("N", second)].map(|(m, all)| {
            let all = Vec::from_iter(all.iter().map(|it| ItemRef::Def(*it)));
            let body = encode(&g, &all, &|_| None).expect("it is written");
            sealed(m, all.len(), &body, "")
        })
    })
}

#[test]
fn a_large_body_is_left_out_only_if_no_other_check_used_it() {
    for (how, status) in [
        ("", 0),
        ("both", 0),
        ("axiom", 3),
        ("opens", 3),
        ("text", 3),
    ] {
        let dir = Scratch::new("left-out");
        let [m, n] = two_large_bodies(how);
        dir.put("m/M.oantt", m);
        dir.put("n/N.oantt", n);
        let text = match how {
            "text" => "u : \"M.f.@unfolding\"\nu = Type 0\n",
            _ => "u : Type 1\nu = Type 0\n",
        };
        let inputs = [dir.at("m"), dir.at("n"), dir.put("u.core.antt", text)];
        let args = ["--allow-axioms", "N.t", "--show", "N.t"];
        let args = Vec::from_iter(args.into_iter().chain(inputs.iter().map(|it| &**it)));
        ends(&args, status, &["its body is not printed", "it rests on"]);
    }
}

#[test]
fn an_axiom_that_is_too_large_to_print_is_a_limit() {
    use antt_terms::level::Level;
    use antt_terms::syntax::{Ix, Tm};
    let body = antt_terms::with_large_stack(|stack| {
        let mut g = session(Written::Alone, stack);
        let ts = g.terms();
        let (x, leaf) = (ts.name("x"), ts.add(Tm::Type(ts.level(Level::constant(0)))));
        // (each part names the binder above it, so no `let` stands for both of its places)
        let (pi, near) = (|a, b| ts.add(Tm::Pi(x, a, b)), ts.add(Tm::Var(Ix(0))));
        let large = (0..20).fold(near, |t, _| pi(near, pi(leaf, pi(t, pi(leaf, t)))));
        let large = pi(leaf, large);
        let it = g.add_assumed_definition("M.x", &[], large).expect("a type");
        encode(&g, &[ItemRef::Def(it)], &|_| None).expect("it is written")
    });
    let dir = Scratch::new("large");
    dir.put("M.oantt", sealed("M", 1, &body, ""));
    let args = ["--allow-axioms", "M.x", &dir.at("")];
    ends(&args, 3, &["was not printed", "content hash"]);
}
