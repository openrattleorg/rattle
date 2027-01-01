// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Interfaces ([`crate::interface`]): a text fares over them as over the sources, their bytes go by what is shown alone, and what they give up.

use crate::interface::Taken;
use crate::project::{PROJECT_FILE, Project};
use crate::session::{
    Cache, CheckOptions, ModuleReport, Own, Status, check_library, check_project,
    check_project_below,
};
use std::path::PathBuf;

/// The library `r`.
const TREE: [(&str, &str); 7] = [
    ("Lib", "pub mod a\npub mod b\n"),
    ("a", "pub mod T\npub mod d\npub mod Face\npub mod In\n"),
    (
        "a/T",
        "pub wide : Type 0\nwide = Unit {0}\n\nown : Type 0\nown = Unit {0}\n\npub shut : Type 0\nshut = Unit {0}\n\nabbrev pub short : Type 0\nshort = Unit {0}\n\npub record R : Type 0 where\n  pub x : Unit {0}\n  k : shut\n\npub lemma : Path (Unit {0}) tt tt\nlemma = λ i. tt\n",
    ),
    ("a/d", ""),
    (
        "a/Face",
        "pub use r.a.T as Shown\npub from r.a.T use shut\n",
    ),
    ("a/In", ""),
    ("b", ""),
];

/// The libraries `r` and `out`, which mounts it. They go when this is dropped.
struct Laid(PathBuf);

impl Laid {
    fn new(test: &str) -> Laid {
        let dir = std::env::temp_dir().join(format!("antt-iface-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let laid = Laid(dir);
        laid.write("r/antt-project.json", r#"{"name": "r"}"#);
        let out = r#"{"name": "out", "mounts": {"r": "../r"}}"#;
        laid.write("out/antt-project.json", out);
        laid.text("out/Lib", "");
        for (module, text) in TREE {
            laid.text(&format!("r/{module}"), text);
        }
        laid
    }

    fn write(&self, file: &str, text: &str) {
        let at = self.0.join(file);
        std::fs::create_dir_all(at.parent().expect("a folder")).expect("made");
        std::fs::write(at, text).expect("written");
    }

    /// `module`: the library, a slash, and the file's path below its `src`.
    fn text(&self, module: &str, text: &str) {
        let (library, file) = module.split_once('/').expect("a library and a file");
        self.write(&format!("{library}/src/{file}.antt"), text);
    }

    /// Of a check of `library`: the first refusal with its advice, or nothing; and the modules that were not taken from their files.
    fn checked(&self, library: &str, cached: bool) -> (String, Vec<String>) {
        let file = self.0.join(library).join(PROJECT_FILE);
        let (project, dir) = (Project::read(&file).expect("read"), self.0.join("cache"));
        antt_terms::with_large_stack(move |stack| {
            let opts = CheckOptions {
                cache: cached.then_some(Cache { dir, threads: 0 }),
                interfaces: Taken::Unlinked,
                session_wanted: false,
                ..CheckOptions::on(stack)
            };
            let modules = check_library(&project, 0, opts).expect("listed").modules;
            let refused = |m: &ModuleReport| {
                let of_a_declaration = (m.decls.iter().filter(|d| d.status != Status::Admitted))
                    .find_map(|d| d.errors.first());
                let first = m.stopped.as_ref().or(of_a_declaration)?;
                Some(first.words().into_owned())
            };
            let anew = |m: &&ModuleReport| m.origin.taken_from_its_file().is_none();
            let mut anew: Vec<_> = (modules.iter().filter(anew).map(|m| m.name.clone())).collect();
            anew.sort();
            (modules.iter().find_map(refused).unwrap_or_default(), anew)
        })
    }
}

impl Drop for Laid {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What `r.a.T` has besides: an instance, an operator that unfolds, a pattern, a body that another opens. `r.a` passes on a definition of a private module with no right to unfold it.
const MORE: &str = "\npub record C (A : Type 0) : Type 1 where\n  pub c : Type 0\n\npub f : (A : Type 0) ⦃x : C A⦄ → Type 0\nf A = A\n\ninstance pub i : C (Unit {0})\ni = record { c = Unit {0} }\n\ninfixr 5 ◌⊗◌\nabbrev pub ◌⊗◌ : Type 0 → Type 0 → Type 0\nA ⊗ B = A × B\n\npub data N : Type 0 where\n  z : N\n  s : N → N\n\npattern abbrev pub one : N\none = s z\n\ntwo : N\ntwo = s one\n\nunfoldable pub opens : N\nunfolding two\nopens = two\n\npub stays : N\nstays = two\n";

/// Each with whether it is accepted.
const OVER_MORE: [(&str, bool); 9] = [
    (
        "from r.a.T use f, i\n\ny : Type 0\ny = f (Unit {0})\n",
        true,
    ),
    (
        "from r.a.T use ◌⊗◌\n\ny : Unit {0} ⊗ Unit {0} ⊗ Unit {0}\ny = (tt, (tt, tt))\n",
        true,
    ),
    (
        "from r.a.T use N, z, one\n\ny : N → N\ny one = z\ny n = n\n",
        true,
    ),
    (
        "from r.a.T use N, z, s, opens\n\ny : Path N opens (s (s z))\nunfolding opens\ny = λ i. s (s z)\n",
        true,
    ),
    (
        "from r.a.T use N, z, s, stays\n\ny : Path N stays (s (s z))\nunfolding stays\ny = λ i. s (s z)\n",
        false,
    ),
    ("y : r.a.T.R → Unit {0}\ny v = v.x\n", true),
    ("y : r.a.T.R → r.a.T.shut\ny v = v.k\n", false),
    ("y : r.a.here\nunfolding r.a.here\ny = tt\n", false),
    ("y : Type 0\ny = r.a.P.here\n", false),
];

impl Laid {
    fn with_more(test: &str) -> Laid {
        let laid = Laid::new(test);
        laid.text("r/a/T", &format!("{}{MORE}", TREE[2].1));
        laid.text("r/a", &format!("{}mod P\npub from P use here\n", TREE[1].1));
        laid.text("r/a/P", "pub here : Type 0\nhere = Unit {0}\n");
        laid
    }

    /// What `antt interface` writes of the module `root` of `r`, under `opts` as `how` changes them.
    fn interface_by(&self, root: &str, how: fn(&mut CheckOptions)) -> Vec<u8> {
        let project = Project::read(&self.0.join("r").join(PROJECT_FILE)).expect("read");
        let folder = self.0.join("r/src").canonicalize().expect("there");
        let folder = root.split('.').skip(1).fold(folder, |at, it| at.join(it));
        let (root, dir) = (root.to_string(), self.0.join("cache"));
        let carry = Some(Own {
            shows: [root.clone()].into(),
            interface: true,
            hands_back: true,
            ..Default::default()
        });
        antt_terms::with_large_stack(move |stack| {
            let mut opts = CheckOptions {
                cache: Some(Cache { dir, threads: 0 }),
                interfaces: Taken::Unlinked,
                session_wanted: false,
                carry,
                ..CheckOptions::on(stack)
            };
            how(&mut opts);
            let checked = check_project_below(&project, &[0], Some(&folder), opts);
            let session = checked.expect("opened").session;
            assert!(session.modules.iter().all(|m| m.all_admitted()));
            assert!(matches!(session.carried, Some(Ok(_))));
            crate::interface::written(&root, &session.handed_back.parts)
        })
    }

    fn interface(&self, root: &str) -> Vec<u8> {
        self.interface_by(root, |_| {})
    }

    /// The modules `r.<path>` with all below them give way to their interfaces.
    fn gives_way(&self, paths: &[&str]) {
        let of = |path: &&str| self.interface(&format!("r.{}", path.replace('/', ".")));
        for (path, bytes) in paths.iter().zip(Vec::from_iter(paths.iter().map(of))) {
            let at = self.0.join("r/src").join(path);
            _ = std::fs::remove_dir_all(&at);
            std::fs::remove_file(at.with_extension("antt")).expect("a file");
            std::fs::write(at.with_extension("iantt"), bytes).expect("written");
        }
    }

    /// `out` mounts these bytes as `r`.
    fn mounts(&self, bytes: &[u8]) {
        std::fs::write(self.0.join("r.iantt"), bytes).expect("written");
        let out = r#"{"name": "out", "mounts": {"r": "../r.iantt"}}"#;
        self.write("out/antt-project.json", out);
    }

    /// As [`Laid::is`], but over a cache alone: twice.
    #[track_caller]
    fn fares(&self, module: &str, text: &str, accepted: bool, with: &str) {
        self.text(module, text);
        for _ in 0..2 {
            let (why, _) = self.checked(module.split('/').next().expect("a library"), true);
            assert!(
                why.is_empty() == accepted && why.contains(with),
                "{module}: {text}\n{why}"
            );
        }
        self.text(module, "");
    }
}

/// From `r.b` over one file for `r.a`, and from `out` over one that it mounts.
#[test]
fn a_text_fares_over_a_view_from_outside_as_over_the_sources() {
    let laid = Laid::with_more("outside");
    for (text, it) in OVER_MORE {
        laid.fares("r/b", text, it, "");
        laid.fares("out/Lib", text, it, "");
    }
    let all = laid.interface("r");
    laid.gives_way(&["a"]);
    assert!(laid.interface("r") == all, "over an interface");
    laid.mounts(&all);
    for (text, it) in OVER_MORE {
        laid.fares("r/b", text, it, "");
        laid.fares("out/Lib", text, it, "");
    }
    // (a module that has a file goes by it)
    laid.write("r/src/a.iantt", "not read");
    laid.text("r/a", "pub n : Type 0\nn = Unit {0}\n");
    laid.fares("r/b", "y : Type 0\ny = r.a.n\n", true, "");
}

/// So do named blocks: nested, hidden, passed on, and over two interfaces.
#[test]
fn a_text_fares_over_blocks_as_over_the_sources() {
    let laid = Laid::new("blocks");
    let blocks = "pub mod X where\n  abbrev pub f : Type 0\n  f = Unit {0}\n\n  kept : Type 0\n  kept = f\n\n  \
        pub mod Y where\n    unfoldable pub g : Type 0\n    g = f\n\nmod Shut where\n  abbrev pub q : Type 0\n  q = X.f\n\n\
        pub from Shut use q as qq\n";
    laid.text("r/a/In", blocks);
    laid.text("r/a/d", "pub use r.a.In.X as Z\n");
    let over = [
        ("y : r.a.In.X.f\ny = tt\n", true),
        ("from r.a.d.Z.Y use g\n\ny : g\nunfolding g\ny = tt\n", true),
        ("use r.a.d.Z.Y\n\ny : Y.g\ny = tt\n", false),
        ("y : r.a.In.qq\ny = tt\n", true),
        ("y : Type 0\ny = r.a.In.X.kept\n", false),
        ("y : Type 0\ny = r.a.In.Shut.q\n", false),
        ("y : Type 0\ny = r.a.In.f\n", false),
    ];
    let all = laid.interface("r");
    for round in 0..3 {
        (over.iter()).for_each(|(text, it)| laid.fares("out/Lib", text, *it, ""));
        match round {
            0 => laid.gives_way(&["a/In"]),
            _ => laid.mounts(&all),
        }
        assert!(laid.interface("r") == all, "over an interface");
    }
}

/// Not by the cache, the threads, the folder or the order of the lines.
#[test]
fn the_bytes_go_by_the_sources() {
    let laid = Laid::with_more("same");
    let lines = [
        "pub use r.a.T as X",
        "pub use r.a.d as Y",
        "pub from r.a.T use N, z",
    ];
    // (enough for threads to share)
    let many = (0..300).map(|k| format!("pub x{k} : Type 0\nx{k} = Unit {{0}}\n\n"));
    let more = String::from_iter(many);
    laid.text("r/a/In", &more);
    laid.text("r/b", &(lines.join("\n") + "\n"));
    let cold = laid.interface("r");
    assert!(laid.interface("r") == cold, "warm");
    laid.interface_by("r", |opts| {
        opts.limits = opts.limits.with_max_steps(1 << 40);
    });
    assert!(laid.interface("r") == cold, "after other limits");
    let moved = Laid::with_more("same-elsewhere");
    moved.text("r/a/In", &more);
    let lines = Vec::from_iter(lines.into_iter().rev());
    moved.text("r/b", &format!("-- turned\n{}\n", lines.join("\n")));
    let on_threads = moved.interface_by("r", |opts| {
        let places = crate::session::Threads::new(4, || None);
        opts.places = Some(std::sync::Arc::new(places));
    });
    assert!(on_threads == cold, "elsewhere");
}

/// All of the part has entered before the first walk on a thread, which then asks for a name that the part lacks.
#[test]
fn a_part_that_was_opened_before_the_walks_counts_as_open() {
    let laid = Laid::new("opened-first");
    let low = "pub data N : Type 0 where\n  z : N\n  s : N → N\n\nabbrev pub E : N → N → Type 0\nE a b = Path N a b\n\npub data V : Type 0 where\n";
    laid.text("out/Lib", "pub mod A\npub mod C\n");
    laid.text(
        "out/C",
        "use out.A.B as Q\nfrom out.A use f\n\ng : r.b.none\ng = r.b.z\n",
    );
    let a = "pub mod B\nfrom r.b use N, s, z\n\nrecord Bad : Type 0 where\n  x : Nope\n\nunfoldable pub f : N → N\nf z = z\nf (s n) = s (f n)\n";
    laid.text("out/A", a);
    let b = "from out.A use f\nfrom r.b use N, V, E, s, z\n\nabbrev W : Type 0\nW = V\n\nh : (n : N) → E (f n) z → E (f (s n)) (s z)\nunfolding f\nh n e = rw e\n";
    laid.text("out/A/B", b);
    for (more, allow_holes) in [("  v : V\n", true), ("", false)] {
        laid.text("r/b", &format!("{low}{more}"));
        laid.mounts(&laid.interface("r"));
        let project = Project::read(&laid.0.join("out").join(PROJECT_FILE)).expect("read");
        let dir = laid.0.join("cache");
        let again = antt_terms::with_large_stack(move |stack| {
            let places = crate::session::Threads::new(4, || None);
            let opts = CheckOptions {
                cache: Some(Cache { dir, threads: 0 }),
                interfaces: Taken::Unlinked,
                session_wanted: false,
                allow_holes,
                places: Some(std::sync::Arc::new(places)),
                ..CheckOptions::on(stack)
            };
            let checked = check_library(&project, 0, opts).expect("listed");
            checked.first_attempt.map(|it| it.why)
        });
        assert_eq!(again, None);
    }
}

/// What opens with a name of another library is handed on, for a reader that has that library; also through a file that passes it on.
#[test]
fn what_opens_with_a_name_of_another_library_is_handed_on() {
    let laid = Laid::new("opens-with");
    laid.write("q/antt-project.json", r#"{"name": "q"}"#);
    let r = r#"{"name": "r", "mounts": {"q": "../q"}}"#;
    laid.write("r/antt-project.json", r);
    let low = "pub data N : Type 0 where\n  z : N\n\nunfoldable pub f : N\nf = z\n";
    let head = "unfoldable from q use f\nfrom q use N, z\n\n";
    let mid = "abbrev pub g : N\nunfolding f\ng = f\n\npub record R : Type 0 where\n  pub e : unfold f in Path N f z\n";
    let top = "a : Path N r.a.d.g z\nunfolding f\na = λ _. z\n\nb : r.a.d.R\nunfolding f\nb = record { e = λ _. z }\n";
    laid.text("q/Lib", low);
    laid.text("r/a/d", &format!("{head}{mid}"));
    laid.gives_way(&["a/d"]);
    laid.fares("r/b", &format!("{head}{top}"), true, "");
    laid.text("r/a/Face", "pub from r.a.d use g, R\n");
    laid.gives_way(&["a/Face"]);
    std::fs::remove_file(laid.0.join("r/src/a/d.iantt")).expect("a file");
    let top = top.replace("r.a.d", "r.a.Face");
    laid.fares("r/b", &format!("{head}{top}"), true, "");
}

/// So too with a name of a module beside it.
#[test]
fn what_opens_with_a_name_of_its_own_library_is_handed_on() {
    let laid = Laid::new("opens-beside");
    laid.text("r/a/In", "unfoldable pub M : Type 0\nM = Unit {0}\n");
    let n = "from r.a.In use M\n\nabbrev pub N : Type 0\nunfolding M\nN = Unit {0} → M\n";
    laid.text("r/a/d", n);
    laid.gives_way(&["a/d"]);
    let top = "from r.a.In use M\n\nt : r.a.d.N → Unit {0} → M\nunfolding M\nt f = f\n";
    laid.fares("r/b", top, true, "");
}

/// What rests on a module that met the byte budget says so, and no longer once that module does not meet it.
#[test]
fn the_mark_of_a_budget_goes_with_its_cause() {
    let laid = Laid::new("budget");
    let low = "pub v : Unit {0}\nv = tt\n";
    let says = |file: &[u8]| file.windows(6).any(|it| it == b" alone");
    let felt = format!("{low}\nfeels_the_bytes : Unit {{0}}\nfeels_the_bytes = tt\n");
    laid.text("r/b", "pub w : Unit {0}\nw = r.a.In.v\n");
    for (text, marked) in [(&*felt, true), (&felt, true), (low, false)] {
        laid.text("r/a/In", text);
        let file = laid.interface_by("r.b", |it| it.limits = it.limits.with_max_bytes(2 << 30));
        assert_eq!(says(&file), marked);
    }
}

/// An edit moves a view only if the view shows it.
#[test]
fn an_edit_moves_the_views_that_show_it() {
    let laid = Laid::with_more("edits");
    let view = || laid.interface("r.a.T");
    let (t, before) = (format!("{}{MORE}", TREE[2].1), view());
    for (old, new, moves) in [
        ("stays = two", "stays = z", false),
        ("lemma = λ i. tt", "lemma = λ j. tt", false),
        ("own = Unit {0}", "own = ⊥", false),
        ("\nown : Type 0\nown = Unit {0}\n", "", false),
        ("shut = Unit {0}", "shut = ⊥", false),
        ("short = Unit {0}", "short = ⊥", true),
        ("two = s one", "two = one", true),
        ("A ⊗ B = A × B", "A ⊗ B = B × A", true),
        // (these need not, and do)
        ("A ⊗ B = A × B", "X ⊗ B = X × B", true),
        ("stays = two", "unfolding two\nstays = two", true),
    ] {
        laid.text("r/a/T", &t.replace(old, new));
        assert_eq!(view() != before, moves, "{new}");
    }
}

/// An error that names the file, for a mount and for a file in the tree.
#[test]
fn a_file_that_is_damaged_is_refused() {
    let laid = Laid::new("damaged");
    let (all, a) = (laid.interface("r"), laid.interface("r.a"));
    laid.gives_way(&["a"]);
    let refused = |library: &str, interfaces: Taken| {
        let project = Project::read(&laid.0.join(library).join(PROJECT_FILE))?;
        let cache = Some(Cache {
            dir: laid.0.join("cache"),
            threads: 0,
        });
        antt_terms::with_large_stack(move |stack| {
            let opts = CheckOptions {
                cache,
                interfaces,
                ..CheckOptions::on(stack)
            };
            let checked = check_project(&project, &[0], opts);
            checked.map(|_| ()).map_err(|why| why.to_string())
        })
    };
    let taken_as = |how: Taken, all: &[u8], a: &[u8], words: &[&str]| {
        laid.mounts(all);
        std::fs::write(laid.0.join("r/src/a.iantt"), a).expect("written");
        for library in ["out", "r"] {
            let why = refused(library, how.clone()).err().unwrap_or_default();
            let named = why.contains(".iantt") || words == [""];
            let said = words.iter().any(|it| why.contains(it));
            assert!(named && said, "{words:?}: {why}");
        }
    };
    let both = |all: &[u8], a: &[u8], words| taken_as(Taken::Unlinked, all, a, &[words]);
    both(&all, &a, "");
    both(&a, &all, "it is the interface of r");
    for cut in [0, 5, 17, 40] {
        both(
            &all[..cut],
            &a[..cut],
            "no interface that this antt can read",
        );
    }
    both(&all[..all.len() - 1], &a[..a.len() / 2], "is damaged");
    let turned = |bytes: &[u8], at: usize| {
        let mut bytes = bytes.to_vec();
        bytes[at] ^= 1;
        bytes
    };
    both(&turned(&all, 15), &turned(&a, 15), "no interface that this");
    let listed = |it: &[u8]| {
        it.windows(6)
            .position(|it| it == b"\x05r.a.T")
            .expect("listed")
            + 5
    };
    both(
        &turned(&all, listed(&all)),
        &turned(&a, listed(&a)),
        "is damaged",
    );
    // (a link goes by the sum; else a part is held to its own checksums when it is read)
    for at in (17..a.len()).step_by(a.len() / 20) {
        let linked = Taken::Linked(laid.0.join("none"));
        let words = ["is damaged", "another build of antt"];
        taken_as(linked, &turned(&all, at), &turned(&a, at), &words);
    }
    // (with the sum made anew: another build's, and one that ends early)
    let summed = |bytes: &[u8]| {
        let mut sum = antt_text::hash::Sha256::new();
        sum.bytes(bytes);
        [bytes, &sum.finish().0].concat()
    };
    let other = |it: &[u8]| summed(&turned(&it[..it.len() - 32], 30));
    both(&other(&all), &other(&a), "another build of antt");
    both(&summed(&all[..400]), &summed(&a[..400]), "is damaged");
}

#[test]
fn what_a_host_has_put_beside_the_parts_is_listed() {
    let own = (" its own".to_string(), b"bytes".to_vec());
    let file = crate::interface::written("", std::slice::from_ref(&own));
    assert_eq!(
        crate::interface::listed(&file),
        Ok(("".into(), [own].into()))
    );
}

/// Nothing is read of a file that was written over since it was opened, but for the same bytes.
#[test]
fn an_interface_that_is_written_over_gives_nothing_more() {
    use crate::session::Archive as _;
    let laid = Laid::new("over");
    let (mut bytes, at) = (laid.interface("r.a"), laid.0.join("a.iantt"));
    std::fs::write(&at, &bytes).expect("written");
    let open = crate::interface::Interface::read(&at, false).expect("it opens");
    assert!(open.lend("r.a.T").is_some());
    let again = std::fs::File::options().write(true).open(&at);
    (again.and_then(|it| it.set_modified(std::time::UNIX_EPOCH))).expect("another time");
    assert!(open.lend("r.a.T").is_some());
    *bytes.last_mut().expect("a sum") ^= 1;
    std::fs::write(&at, &bytes).expect("written");
    assert!(open.lend("r.a.T").is_none());
}

/// The editor rests on an interface as on a source.
#[test]
fn an_analysis_sees_that_an_interface_has_changed() {
    use antt_ide::FrontEnd as _;
    let laid = Laid::new("editor");
    let (at, text) = (laid.0.join("r.iantt"), "from r.a.T use wide\n");
    std::fs::write(&at, laid.interface("r")).expect("written");
    let mounts = r#"{"name": "out", "mounts": {"r": "../r.iantt"}}"#;
    laid.write("out/antt-project.json", mounts);
    laid.text("out/Lib", text);
    antt_terms::with_large_stack(move |stack| {
        let (dir, threads) = (laid.0.join("editor"), 0);
        let opts = CheckOptions {
            cache: Some(Cache { dir, threads }),
            ..CheckOptions::on(stack)
        };
        let file = laid.0.join("out/src/Lib.antt").display().to_string();
        let held = crate::session::Held::new(true);
        let surface = crate::ide::Surface::under(opts).holding(held.into());
        let mut analysis = surface.analyze(&file, text);
        assert!(analysis.diagnostics().len() < 2 && analysis.changed_files().is_empty());
        laid.text("r/a/d", "pub d : Type 1\nd = Type 0\n");
        std::fs::write(&at, laid.interface("r")).expect("written");
        assert_eq!(analysis.changed_files().len(), 1);
        assert!(surface.analyze(&file, text).changed_files().is_empty());
    });
}

/// A large part is not lent, and is read from any place.
#[test]
fn a_large_part_of_an_interface_is_read_by_need() {
    use crate::session::{Archive as _, FileBelow};
    use std::io::Read as _;
    let laid = Laid::new("large");
    let rest = (0..1 << 16).map(|k| (k % 251) as u8);
    let bytes = "\n--@ module r.large\n".bytes().chain(rest);
    let large = ("r.large".to_string(), Vec::from_iter(bytes));
    let at = laid.0.join("a.iantt");
    let file = crate::interface::written("r", std::slice::from_ref(&large));
    std::fs::write(&at, file).expect("written");
    let open = crate::interface::Interface::read(&at, false).expect("it opens");
    assert!(open.begins_anywhere() && open.lend(&large.0).is_none());
    let (mut tail, from) = (
        Vec::new(),
        open.open_from(FileBelow::Part(&large.0), 60_000),
    );
    (from.expect("it is there").read_to_end(&mut tail)).expect("it reads");
    assert_eq!(tail, large.1[60_000..]);
}

/// A step hashes whole what it has as a text beside its root, so two states of such a text are told apart with no link.
#[test]
fn two_states_of_a_text_beside_the_root_are_told_apart() {
    let laid = Laid::new("mixed");
    laid.text("r/Lib", "pub mod a\npub mod b\npub mod c\npub mod top\n");
    let n = "pub data N : Type 0 where\n  z : N\n  s : N → N\n\n";
    let state = |mark: &str, value: &str, user: &str| {
        let law = format!("pub law : Path N k ({value})\nunfolding k\nlaw = λ i. {value}\n");
        laid.text("r/a", &format!("{n}{mark}pub k : N\nk = {value}\n\n{law}"));
        let text = format!("from r.a use N, z, s, k, law\n\npub p : Path N k ({value})\np = law\n");
        laid.text(&format!("r/{user}"), &text);
        laid.interface(&format!("r.{user}"))
    };
    let top = "from r.a use N, z, s\n\nabbrev F : N → Type 0\nF z = Unit {0}\nF (s n) = ⊥\n\nboom : ⊥\nboom = coe 0 1 (i. F (r.c.p i)) (coe 1 0 (i. F (r.b.p i)) tt)\n";
    for mark in ["", "unfoldable ", "abbrev "] {
        let files = [("b", state(mark, "z", "b")), ("c", state(mark, "s z", "c"))];
        let a = ("a", laid.interface("r.a"));
        for (name, bytes) in files.into_iter().chain([a]) {
            let at = laid.0.join("r/src").join(name);
            std::fs::remove_file(at.with_extension("antt")).expect("a file");
            std::fs::write(at.with_extension("iantt"), bytes).expect("written");
        }
        laid.fares("r/top", top, false, crate::carried::DISAGREE);
    }
}

/// An interface states a set's hash as it was made, so a file goes by the members' rows too.
#[test]
fn a_set_of_instances_is_held_to_what_lies_beneath() {
    let laid = Laid::new("set");
    laid.write("q/antt-project.json", r#"{"name": "q"}"#);
    let r = r#"{"name": "r", "mounts": {"q": "../q"}}"#;
    laid.write("r/antt-project.json", r);
    let q = |class: &str, some: &str| {
        let of = |name: &str, class: &str, a: &str| {
            format!("instance abbrev pub {name} : {class}\n{name} = record {{ a = {a} }}\n\n")
        };
        let classes = "pub record C : Type 1 where\n  pub a : Type 0\n\npub record D : Type 1 where\n  pub a : Type 0\n\n\
                       abbrev pub of : ⦃d : D⦄ → Type 0\nof ⦃d⦄ = d.a\n\n";
        let pair = "Unit {0} × Unit {0}";
        let all = [
            of("i", class, pair),
            of("j", "D", "Unit {0}"),
            of("k", "D", pair),
        ];
        let text = format!("{classes}{}pub instances some = ({some})\n", all.concat());
        laid.text("q/Lib", &text);
    };
    q("C", "i");
    laid.text(
        "r/b",
        "from q use i, some\n\npub instances all = (i, some)\n",
    );
    laid.mounts(&laid.interface("r"));
    let both = r#"{"name": "out", "mounts": {"r": "../r.iantt", "q": "../q"}}"#;
    laid.write("out/antt-project.json", both);
    let text = "from q use of, j\nfrom r.b use all\n\ny : of\ny = tt\n";
    laid.text("out/Lib", text);
    for (class, some, accepted) in [
        ("C", "i", true),
        ("D", "i", false),
        ("C", "i", true),
        ("C", "i, k", false),
    ] {
        q(class, some);
        let (why, _) = laid.checked("out", true);
        assert_eq!(why.is_empty(), accepted, "{class} {some}\n{why}");
    }
}

/// What an interface carries of a library that nothing mounts comes with it. Of one that is at hand it is held to the sources.
#[test]
fn what_lies_beneath_comes_along_or_is_held() {
    let laid = Laid::new("beneath");
    laid.write("q/antt-project.json", r#"{"name": "q"}"#);
    let r = r#"{"name": "r", "mounts": {"q": "../q"}}"#;
    laid.write("r/antt-project.json", r);
    laid.text("q/Lib", "abbrev pub U : Type 0\nU = Unit {0}\n");
    laid.text("r/b", "unfoldable pub u : Type 0\nu = q.U\n");
    laid.mounts(&laid.interface("r"));
    let text = "y : r.b.u\nunfolding r.b.u\ny = tt\n";
    laid.fares("out/Lib", text, true, "");
    let both = r#"{"name": "out", "mounts": {"r": "../r.iantt", "q": "../q"}}"#;
    laid.write("out/antt-project.json", both);
    laid.fares("out/Lib", text, true, "");
    laid.text("q/Lib", "abbrev pub U : Type 0\nU = Unit {0} → Unit {0}\n");
    laid.fares("out/Lib", text, false, "one state of the sources");
}

/// An item of a block that comes along in a part is written by a row for the item, and not behind an item that is spelled like the block.
#[test]
fn an_item_of_a_block_beneath_is_written_by_its_own_row() {
    let laid = Laid::new("block-beneath");
    laid.write("q/antt-project.json", r#"{"name": "q"}"#);
    let r = r#"{"name": "r", "mounts": {"q": "../q"}}"#;
    laid.write("r/antt-project.json", r);
    let q = "pub data N : Type 0 where\n  z : N\n\npub record R : Type 0 where\n  pub f : N\n\nabbrev pub X : R\nX = record { f = z }\n\n\
        pub P : {A : Type 0} → A → Type 0\nP a = N\n\npub mod N where\n  pub one : N\n  one = z\n\n\
        pub mod X where\n  pub f : N\n  f = z\n\n  pub g : N\n  g = z\n\n  pub record S : Type 0 where\n    pub h : N\n\n";
    let stated = |(name, it): (&str, &str)| {
        format!("  pub {name} : P {it}\n  unfolding P\n  {name} = z\n\n")
    };
    let all = [
        ("a", "f"),
        ("b", "g"),
        ("c", "N.one"),
        ("d", "S.h"),
        ("e", "R.f"),
    ];
    laid.text(
        "q/Lib",
        &format!("{q}{}", String::from_iter(all.map(stated))),
    );
    let lines =
        "pub from q use N, R, X, P\npub from q.X use f, S, a, b, c, d, e\npub from q.N use one\n";
    laid.text("r/b", lines);
    laid.mounts(&laid.interface("r"));
    for (name, shown) in [
        ("a", "r.b.P r.b.f`"),
        ("b", "r.b.P ‹out of reach q.X.g›"),
        ("c", "r.b.P r.b.one`"),
        ("d", "r.b.P r.b.S.h`"),
        ("e", "r.b.P r.b.R.f`"),
    ] {
        // (no line is supposed for a word of the text)
        let text = format!("y : (P R S f g one : r.b.N) → r.b.N\ny _ _ _ _ _ _ = r.b.{name}\n");
        laid.fares("out/Lib", &text, false, shown);
    }
}

/// So too where the part is of a private child.
#[test]
fn an_item_of_a_block_in_a_private_child_is_written_by_its_own_row() {
    let laid = Laid::new("block-private");
    laid.text("r/b", "mod D\npub from D use P, K.f, K.l\n");
    let d = "pub P : Type 1 → Type 0\nP a = Unit {0}\n\npub mod K where\n  pub f : Type 1\n  f = Type 0\n\n  pub l : P f\n  unfolding P\n  l = tt\n";
    laid.text("r/b/D", d);
    laid.mounts(&laid.interface("r"));
    let text = "y : (P f : Type 0) → Type 0\ny _ _ = r.b.l\n";
    laid.fares("out/Lib", text, false, "r.b.P r.b.f`");
}

/// What an interface passes on of a library at hand is read as that library has it now.
#[test]
fn a_row_that_is_passed_on_is_read_where_it_lies() {
    let laid = Laid::new("passed-on");
    laid.write("q/antt-project.json", r#"{"name": "q"}"#);
    let r = r#"{"name": "r", "mounts": {"q": "../q"}}"#;
    laid.write("r/antt-project.json", r);
    let class = "pub record D : Type 1 where\n  pub v : Type 0\n\nabbrev pub get : ⦃d : D⦄ → Type 0\nget ⦃d⦄ = d.v\n\ninstance abbrev pub j : D\nj = record { v = Unit {0} }\n";
    laid.text("q/Lib", "pub mod K\npub mod M\n");
    laid.text("q/K", class);
    let marks = |mark: &str| {
        let i = format!("from q.K use D\n\n{mark}abbrev pub i : D\ni = record {{ v = ⊥ }}\n");
        laid.text("q/M", &i);
    };
    marks("");
    laid.text("r/b", "pub from q.M use i\n");
    laid.mounts(&laid.interface("r"));
    let both = r#"{"name": "out", "mounts": {"r": "../r.iantt", "q": "../q"}}"#;
    laid.write("out/antt-project.json", both);
    let text = "from q.K use get, j\nfrom r.b use i\n\ny : get\ny = tt\n";
    laid.text("out/Lib", "mod T\n");
    // (at once, or after a check that leaves this text out)
    for between in [false, true] {
        marks("");
        laid.text("out/T", text);
        assert_eq!(laid.checked("out", true).0, "");
        marks("instance ");
        if between {
            std::fs::remove_file(laid.0.join("out/src/T.antt")).expect("a file");
            laid.text("out/Lib", "from r.b use i\n");
            assert_eq!(laid.checked("out", true).0, "");
            laid.text("out/Lib", "mod T\n");
            laid.text("out/T", text);
        }
        assert!(laid.checked("out", true).0.contains("two instances fit"));
    }
}

/// For each module of the library `library` that a check of its `src` reports: its name, the axioms that it lists, and its verdict.
fn listed_in(laid: &Laid, library: &str) -> Vec<(String, Vec<String>, crate::session::Verdict)> {
    let file = laid.0.join(library).join(PROJECT_FILE);
    let project = Project::read(&file).expect("read");
    let at = laid
        .0
        .join(library)
        .join("src")
        .canonicalize()
        .expect("there");
    let dir = laid.0.join("cache");
    antt_terms::with_large_stack(move |stack| {
        let opts = CheckOptions {
            cache: Some(Cache { dir, threads: 0 }),
            session_wanted: false,
            ..CheckOptions::on(stack)
        };
        let c = check_project_below(&project, &[0], Some(&at), opts).expect("opened");
        let own = c.libraries.iter().flat_map(|l| l.modules.iter().copied());
        let all = own.map(|k| &c.session.modules[k]).map(|m| {
            let rests = m.rests_on.iter().map(|a| a.whole_name()).collect();
            (m.name.clone(), rests, m.verdict())
        });
        all.collect()
    })
}

/// A module that passes another on whole lists that module's axioms, and is refused where they are not accepted.
#[test]
fn a_module_that_passes_another_on_lists_its_axioms() {
    let laid = Laid::new("passes-on");
    laid.write("q/antt-project.json", r#"{"name": "q"}"#);
    laid.write(
        "r/antt-project.json",
        r#"{"name": "r", "mounts": {"q": "../q"}}"#,
    );
    laid.text("q/Lib", "pub mod Bad\n");
    laid.text("q/Bad", "axiom pub a : ⊥\n");
    laid.text("r/Lib", "pub mod Face\npub mod Back\n");
    laid.text("r/Face", "pub use q.Bad as Bad\n");
    laid.text("r/Back", "pub use r.Face as Front\n");
    let listed = listed_in(&laid, "r");
    let of = |name: &str| listed.iter().find(|it| it.0 == name).expect("reported");
    for module in ["r.Face", "r.Back"] {
        let (_, rests, verdict) = of(module);
        assert_eq!(rests, &["q.Bad.a".to_string()], "{module}: {listed:?}");
        assert_eq!(*verdict, crate::session::Verdict::RejectedUser, "{module}");
    }
    // (the root passes on its own children, which are checked in their own right: nothing is added to it)
    assert!(of("r").1.is_empty(), "{listed:?}");
}

/// The same over two libraries: `s` passes on what `r` passes on of `q`.
#[test]
fn a_facade_over_two_libraries_lists_the_axioms_of_the_third() {
    let laid = Laid::new("passes-on-two");
    laid.write("q/antt-project.json", r#"{"name": "q"}"#);
    laid.write(
        "r/antt-project.json",
        r#"{"name": "r", "mounts": {"q": "../q"}}"#,
    );
    laid.write(
        "s/antt-project.json",
        r#"{"name": "s", "mounts": {"r": "../r"}}"#,
    );
    laid.text("q/Lib", "pub mod Bad\n");
    laid.text("q/Bad", "axiom pub a : ⊥\n");
    laid.text("r/Lib", "pub mod Face\n");
    laid.text("r/Face", "pub use q.Bad as Bad\n");
    laid.text("s/Lib", "pub mod Top\n");
    laid.text("s/Top", "pub use r.Face as F\n");
    let listed = listed_in(&laid, "s");
    let top = listed.iter().find(|it| it.0 == "s.Top").expect("reported");
    assert_eq!(top.1, ["q.Bad.a".to_string()], "{listed:?}");
    assert_eq!(top.2, crate::session::Verdict::RejectedUser, "{listed:?}");
}
