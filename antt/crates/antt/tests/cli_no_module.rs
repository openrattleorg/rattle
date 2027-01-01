// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A file that is no module of a library is not checked (docs/packaging.md §2.2): nothing of it
//! is elaborated, one error of kind `NoModule` stands at its top, and the exit status is 2. The five cases, the fifth
//! being a file that no `mod` line names, through the commands that check a file; and the recipe
//! that makes a scratch file a module.

mod common;

use std::path::PathBuf;
use std::process::Command;

/// Well typed, so that a check that elaborated it would accept it.
const TEXT: &str = "data U : Type 0 where\n  u : U\n";

/// A fresh directory, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new(tag: &str) -> Dir {
        let dir = option_env!("CARGO_TARGET_TMPDIR")
            .map_or_else(std::env::temp_dir, PathBuf::from)
            .join(format!("antt-no-module-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).expect("a directory");
        Dir(dir)
    }

    fn write(&self, file: &str, text: &str) {
        std::fs::write(self.0.join(file), text).expect("a file");
    }

    /// `antt <args>` in the directory: its exit status, what it printed, what it said.
    fn antt(&self, args: &[&str]) -> (Option<i32>, String, String) {
        let out = Command::new(common::antt_program())
            .current_dir(&self.0)
            .args(args)
            .output()
            .expect("antt runs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    /// `file` is refused by every command that checks a file, with the one error, whose message holds `why`.
    fn is_no_module(&self, file: &str, why: &str) {
        let top = format!("{file}:1:1: NoModule: ");
        let (code, out, err) = self.antt(&["check", "--no-cache", file]);
        assert_eq!(code, Some(2), "{out}{err}");
        assert!(out.starts_with(&top) && out.contains(why), "{out}");
        // (a long error goes on in indented lines)
        let errors = out.lines().filter(|line| !line.starts_with("  "));
        assert_eq!(errors.count(), 1, "one error:\n{out}");
        let summary = format!(
            "{file}: 0 declaration(s) admitted, 0 rejected, 0 with holes; nothing of it was checked\n"
        );
        assert_eq!(err, summary);
        for ask in ["nf", "type"] {
            let (code, out, err) = self.antt(&[ask, "--no-cache", file, "u"]);
            assert_eq!((code, out.as_str()), (Some(2), ""), "{ask}: {err}");
            assert!(
                err.starts_with(&top) && err.lines().count() == 1,
                "{ask}: {err}"
            );
        }
        let (code, out, err) = self.antt(&["report", "--no-cache", file]);
        assert_eq!(code, Some(2), "{err}");
        let report: serde_json::Value = serde_json::from_str(&out).expect("one JSON document");
        assert_eq!(report["verdict"], "no-module");
        assert_eq!(report["module"], serde_json::Value::Null);
        assert_eq!(report["declarations"], serde_json::json!([]));
        assert_eq!(report["stopped"]["kind"], "NoModule");
        let said = report["stopped"]["message"].as_str().expect("a message");
        assert!(said.contains(why), "{said}");
        // the editor's questions: the analysis could not begin
        let at = format!("{file}:1:1");
        for ask in [
            &["info", "--json", "--no-cache", file][..],
            &["info", "--json", "--no-cache", &at],
            &["tokens", "--no-cache", file],
        ] {
            let (code, out, err) = self.antt(ask);
            assert_eq!(code, Some(2), "{ask:?}: {out}{err}");
            assert!(
                err.starts_with("antt: ") && err.contains(why),
                "{ask:?}: {err}"
            );
            let answer: serde_json::Value = serde_json::from_str(&out).expect("one JSON document");
            // (asked of a whole file, `info` lists its blanks, and says what stopped it)
            let said = match ask[..2] == ["info", "--json"] && ask[3] == file {
                true => &answer["fillings"]["stopped"],
                false => &answer["refused"],
            };
            let said = said.as_str().unwrap_or_else(|| panic!("{ask:?}: {out}"));
            assert!(said.contains(why), "{ask:?}: {said}");
        }
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const ONE_LIBRARY: &str = r#"{"name": "l"}"#;

/// (The temporary folder must itself stand under no project file: the first assertion would fail if it did.)
#[test]
fn a_file_with_no_project_file_above_it_is_not_checked_and_is_told_the_recipe() {
    let dir = Dir::new("none");
    dir.write("A.antt", TEXT);
    dir.is_no_module("A.antt", "A.antt has no project file");
    // the recipe, as the message gives it
    let (_, out, _) = dir.antt(&["check", "--no-cache", "A.antt"]);
    let recipe = r#"{"name": "scratch", "src": "."}"#;
    assert!(
        out.contains("call it `Lib.antt`") && out.contains(recipe),
        "{out}"
    );
    dir.write("Lib.antt", TEXT);
    dir.write("antt-project.json", recipe);
    let (code, _, err) = dir.antt(&["check", "--no-cache", "Lib.antt"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(err.contains("Lib.antt: 1 declaration(s) admitted"), "{err}");
    let (code, out, err) = dir.antt(&["report", "--no-cache", "Lib.antt"]);
    assert_eq!(code, Some(0), "{err}");
    let report: serde_json::Value = serde_json::from_str(&out).expect("one JSON document");
    assert_eq!(report["module"], "scratch");
}

/// A file of `mod` and `use` lines alone is told how many of its modules the check left unread.
#[test]
fn a_file_of_mod_lines_says_what_was_not_checked() {
    let dir = Dir::new("children");
    dir.write("antt-project.json", ONE_LIBRARY);
    dir.write("src/A.antt", &format!("pub {TEXT}"));
    dir.write("src/B.antt", "b : nothing\n");
    dir.write("src/Lib.antt", "mod A\npub mod B\npub from A use U\n");
    let (code, _, err) = dir.antt(&["check", "--no-cache", "src/Lib.antt"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(err.contains("note: 1 module(s) that its `mod`"), "{err}");
}

/// The fifth case: a file in a library's `src` to which no chain of `mod` lines leads from the root. The refusal gives the
/// line to add, and the module whose header wants it.
#[test]
fn a_file_that_no_mod_line_names_is_not_checked() {
    let dir = Dir::new("unlisted");
    dir.write("src/A.antt", TEXT);
    dir.write("antt-project.json", ONE_LIBRARY);
    // (the library has no root file yet)
    dir.is_no_module("src/A.antt", "no `mod` line names this file");
    dir.is_no_module(
        "src/A.antt",
        "it wants `mod A` (or `pub mod A`) in the header of module `l`",
    );
    dir.write("src/Lib.antt", "mod A;\n");
    dir.is_no_module("src/A.antt", "the header of module `l`");
    dir.is_no_module("src/A.antt", "1:6: Parse: `;` cannot continue");
    dir.write("src/Lib.antt", "");
    let add = "add `mod A` (or `pub mod A`) to the header of module `l`";
    dir.is_no_module("src/A.antt", add);
    dir.write("src/Lib.antt", "mod A\n");
    let (code, out, err) = dir.antt(&["report", "--no-cache", "src/A.antt"]);
    assert_eq!(code, Some(0), "{err}");
    let report: serde_json::Value = serde_json::from_str(&out).expect("one JSON document");
    assert_eq!(report["module"], "l.A");
}

/// The text is not read for faults of its own: one that does not parse, or does not even lex, is told the same.
#[test]
fn what_the_text_holds_makes_no_difference() {
    let dir = Dir::new("text");
    for text in ["", "f : → →\n", "f : \u{202E}U\n", "use Nowhere\n"] {
        dir.write("A.antt", text);
        dir.is_no_module("A.antt", "A.antt has no project file");
    }
}

#[test]
fn a_file_beside_a_project_file_that_cannot_be_read_is_not_checked() {
    let dir = Dir::new("broken");
    dir.write("A.antt", TEXT);
    dir.write("antt-project.json", "{ not json");
    let why = "A.antt was not checked: ";
    dir.is_no_module("A.antt", why);
    dir.is_no_module("A.antt", "antt-project.json: not valid JSON");
}

/// So was this one.
#[test]
fn a_file_in_none_of_its_projects_libraries_is_not_checked() {
    let dir = Dir::new("outside");
    dir.write("A.antt", TEXT);
    dir.write("antt-project.json", ONE_LIBRARY);
    dir.is_no_module(
        "A.antt",
        "lies in none of its libraries' `src/` directories",
    );
    // (in the library, named by the root, it is a module)
    dir.write("src/A.antt", TEXT);
    dir.write("src/Lib.antt", "mod A\n");
    let (code, _, err) = dir.antt(&["check", "--no-cache", "src/A.antt"]);
    assert_eq!(code, Some(0), "{err}");
}

#[test]
fn a_file_whose_place_gives_it_no_usable_name_is_not_checked() {
    let dir = Dir::new("prim");
    dir.write("src/Prim.antt", TEXT);
    dir.write("antt-project.json", ONE_LIBRARY);
    dir.is_no_module("src/Prim.antt", "which is not a usable module name");
    dir.write("src/l.antt", TEXT);
    let (_, out, _) = dir.antt(&["check", "--no-cache", "src/l.antt"]);
    assert_eq!(out.matches("rename or move the file").count(), 1, "{out}");

    dir.write("src/Vec.old.antt", TEXT);
    let why = "lies under library `l`'s `src/`, but its path there is no module name";
    dir.is_no_module("src/Vec.old.antt", why);
}

/// A file reached through a link to a folder is the module that it is in the real folder.
#[cfg(unix)]
#[test]
fn a_file_reached_through_a_link_to_its_folder_is_the_same_module() {
    let dir = Dir::new("link");
    std::fs::create_dir_all(dir.0.join("p/src")).expect("a directory");
    dir.write("p/src/A.antt", TEXT);
    dir.write("p/src/Lib.antt", "mod A\n");
    dir.write("p/antt-project.json", ONE_LIBRARY);
    std::os::unix::fs::symlink(dir.0.join("p/src"), dir.0.join("alias")).expect("a link");
    let (code, out, err) = dir.antt(&["report", "--no-cache", "alias/A.antt"]);
    assert_eq!(code, Some(0), "{err}");
    let report: serde_json::Value = serde_json::from_str(&out).expect("one JSON document");
    assert_eq!(report["module"], "l.A");
}

/// A folder that the rest of a path leaves again by a `..` does not stand above it: the one that the command runs in.
#[test]
fn a_path_that_goes_up_and_down_again_is_not_governed_by_the_folder_it_left() {
    let dir = Dir::new("up");
    for folder in ["p", "lone"] {
        std::fs::create_dir_all(dir.0.join(folder)).expect("a directory");
    }
    dir.write("p/antt-project.json", r#"{"name": "p", "src": "."}"#);
    dir.write("lone/A.antt", TEXT);
    let inside = Dir(dir.0.join("p"));
    inside.is_no_module("../lone/A.antt", "../lone/A.antt has no project file");
    #[expect(clippy::mem_forget, reason = "`dir` removes this folder with the rest")]
    std::mem::forget(inside);
}

/// Whatever bears the project file's name is the project file: it is not passed over for one further up.
#[cfg(unix)]
#[test]
fn a_project_file_that_is_no_regular_file_cannot_be_read() {
    let dir = Dir::new("no-file");
    dir.write("antt-project.json", r#"{"name": "outer", "src": "."}"#);
    for inner in ["folder", "dangling", "pipe"] {
        std::fs::create_dir_all(dir.0.join(inner)).expect("a directory");
        dir.write(&format!("{inner}/A.antt"), TEXT);
    }
    // (to read a pipe would wait for ever)
    let made = Command::new("mkfifo")
        .arg(dir.0.join("pipe/antt-project.json"))
        .status()
        .expect("mkfifo runs");
    assert!(made.success());
    std::fs::create_dir_all(dir.0.join("folder/antt-project.json")).expect("a directory");
    let nowhere = dir.0.join("nowhere");
    std::os::unix::fs::symlink(nowhere, dir.0.join("dangling/antt-project.json")).expect("a link");
    for inner in ["folder", "dangling", "pipe"] {
        let why = "antt-project.json: cannot read the project file: ";
        dir.is_no_module(&format!("{inner}/A.antt"), why);
    }
}

/// `antt fmt` reads the text alone.
#[test]
fn fmt_asks_for_no_project_file() {
    let dir = Dir::new("text-alone");
    dir.write("A.antt", TEXT);
    let (code, _, err) = dir.antt(&["fmt", "--check", "A.antt"]);
    assert_eq!(code, Some(0), "{err}");
}

/// Laying a tree preserves escaped and named module blocks and is idempotent.
#[test]
fn laying_a_tree_is_idempotent_for_escaped_and_named_blocks() {
    let dir = Dir::new("lay-tree");
    dir.write("src/in.antt", TEXT);
    dir.write("src/Y.antt", TEXT);
    dir.write(
        "src/Lib.antt",
        concat!(
            "pub mod «in»\n",
            "pub mod X (A : Type 0) where\n",
            "  pub same : A → A\n",
            "  same x = x\n",
        ),
    );
    let src = dir.0.join("src");
    common::lay_tree(&src);
    let once = std::fs::read_to_string(src.join("Lib.antt")).expect("a laid module");
    let expected = concat!(
        "pub mod Y\n",
        "pub mod «in»\n",
        "pub mod X (A : Type 0) where\n",
        "  pub same : A → A\n",
        "  same x = x\n",
    );
    assert_eq!(once, expected);
    assert_eq!(once.matches("pub mod Y").count(), 1, "{once}");
    assert_eq!(once.matches("pub mod «in»").count(), 1, "{once}");
    assert_eq!(
        once.matches("pub mod X (A : Type 0) where").count(),
        1,
        "{once}"
    );

    common::lay_tree(&src);
    let twice = std::fs::read_to_string(src.join("Lib.antt")).expect("a laid module");
    assert_eq!(twice, once);
}

mod file_case {
    //! A declared module is read only from a file that bears its very name (docs/packaging.md §2.2). Where the file
    //! system ignores case, as macOS's does by default, a file of another spelling is found under the module's name, and
    //! the walk of the source root may not list it: without a refusal it would be declared, never read, and accepted.
    //!
    //! Where the file system tells the spellings apart these cases hold anyway. Elsewhere than on macOS, run them with
    //! `TMPDIR` in a folder that ignores case to try the refusal itself.

    use super::common;
    use std::path::PathBuf;
    use std::process::Command;

    /// Not well typed: a check that read it would refuse it, and one that says yes did not.
    const BAD: &str = "bad : Type 0\nbad = tt\n";

    /// A fresh project, removed on drop.
    struct Room(PathBuf);

    impl Room {
        fn new(tag: &str, files: &[(&str, &str)]) -> Room {
            let root =
                std::env::temp_dir().join(format!("antt-file-case-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            let project = ("antt-project.json", r#"{"name": "lib"}"#);
            for &(file, text) in [project].iter().chain(files) {
                let at = root.join(file);
                std::fs::create_dir_all(at.parent().expect("a folder")).expect("made");
                std::fs::write(at, text).expect("written");
            }
            Room(root)
        }

        /// The exit status of `antt <args>` in the project, and all that it printed and said.
        fn antt(&self, args: &[&str]) -> (Option<i32>, String) {
            let out = Command::new(common::antt_program())
                .args(args)
                .current_dir(&self.0)
                .env("ANTT_CACHE_DIR", self.0.join("cache"))
                .output()
                .expect("antt runs");
            let said = [out.stdout, out.stderr].concat();
            (out.status.code(), String::from_utf8_lossy(&said).into())
        }

        /// `check` and `report` of `at` refuse, for want of `module`'s file, and of a folder `interface` writes nothing.
        #[track_caller]
        fn refuses(&self, at: &str, module: &str) {
            let why = [
                format!("module `{module}`: it has no file"),
                // (a folder of another spelling: the module is looked for beside it)
                format!("module `{module}`: not found"),
            ];
            for command in ["check", "report"] {
                let (code, said) = self.antt(&[command, at]);
                assert!(
                    code == Some(1) && why.iter().any(|why| said.contains(why)),
                    "{command} {at}: {said}"
                );
            }
            // (`interface` takes a folder)
            if !at.ends_with(".antt") {
                let (code, said) = self.antt(&["interface", at, "out.iantt"]);
                assert!(
                    code == Some(1) && said.contains("no interface was written"),
                    "interface {at}: {said}"
                );
                assert!(!self.0.join("out.iantt").exists());
            }
        }
    }

    impl Drop for Room {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Nothing imports the child: only its `mod` line asks for it.
    #[test]
    fn a_declared_module_whose_file_is_spelled_otherwise_is_not_passed_over() {
        for (i, file) in [
            "src/m.Antt",
            "src/m.ANTT",
            "src/M.Antt",
            "src/m/Lib.Antt",
            "src/M/Lib.ANTT",
            "src/m/lib.ANTT",
        ]
        .into_iter()
        .enumerate()
        {
            let room = Room::new(
                &format!("unread-{i}"),
                &[("src/Lib.antt", "mod m\n"), (file, BAD)],
            );
            room.refuses("src", "lib.m");
            room.refuses(".", "lib.m");
        }
    }

    /// An import of a declared module reads no file of another spelling.
    #[test]
    fn an_import_of_a_declared_module_takes_no_file_of_another_spelling() {
        let lib = ("src/Lib.antt", "mod m\nmod u\n");
        let user = ("src/u.antt", "from lib.m use T\n\ny : Type 0\ny = T\n");
        let text = "pub T : Type 0\nT = Unit {0}\n";
        for (i, file) in ["src/M.antt", "src/m.Antt", "src/M/Lib.antt"]
            .into_iter()
            .enumerate()
        {
            let room = Room::new(&format!("import-{i}"), &[lib, user, (file, text)]);
            room.refuses("src/u.antt", "lib.m");
        }
        let room = Room::new("import-control", &[lib, user, ("src/m.antt", text)]);
        for args in [
            &["check", "src/u.antt"][..],
            &["report", "src/u.antt"],
            &["check", "src"],
            &["interface", "src", "out.iantt"],
        ] {
            let (code, said) = room.antt(args);
            assert_eq!(code, Some(0), "{args:?}: {said}");
        }
    }

    /// A file that is asked for by a name that its folder holds in other capitals is not checked as the module of that
    /// name: an import would refuse it, or read the module's other place.
    #[test]
    fn a_file_asked_for_in_other_capitals_is_not_checked() {
        let cases: [(&str, &[(&str, &str)]); 3] = [
            (
                "src/m/Lib.antt",
                &[
                    ("src/Lib.antt", "mod m\n"),
                    ("src/m.antt", ""),
                    ("src/m/lib.antt", ""),
                ],
            ),
            (
                "src/M.antt",
                &[("src/Lib.antt", "mod M\n"), ("src/m.antt", "")],
            ),
            ("src/Lib.antt", &[("src/lib.antt", "")]),
        ];
        for (i, (asked, files)) in cases.into_iter().enumerate() {
            let room = Room::new(&format!("asked-{i}"), files);
            // (where the file system tells the spellings apart there is no such file)
            let why = match room.0.join(asked).exists() {
                true => "is spelled with other capitals on disk",
                false => asked,
            };
            for command in ["check", "report"] {
                let (code, said) = room.antt(&[command, asked]);
                assert!(
                    code != Some(0) && said.contains(why),
                    "{command} {asked}: {said}"
                );
            }
        }
    }

    /// A folder of modules bears the module's very name too, and so does a file in a mounted library.
    #[test]
    fn a_folder_and_a_mounted_librarys_file_are_spelled_as_the_module() {
        let room = Room::new(
            "folder",
            &[
                ("src/Lib.antt", "mod s\n"),
                ("src/s.antt", "mod m\n"),
                ("src/S/m.antt", BAD),
            ],
        );
        room.refuses("src", "lib.s.m");

        let room = Room::new(
            "mounted",
            &[
                (
                    "antt-project.json",
                    r#"{"name": "lib", "mounts": {"dep": "dep"}}"#,
                ),
                ("src/Lib.antt", ""),
                ("dep/antt-project.json", r#"{"name": "dep"}"#),
                ("dep/src/Lib.antt", "mod m\n"),
                ("dep/src/m.Antt", BAD),
            ],
        );
        for command in ["check", "report"] {
            let (code, said) = room.antt(&[command, "."]);
            assert!(
                code == Some(1) && said.contains("module `dep.m`: it has no file"),
                "{command}: {said}"
            );
        }
    }

    /// A file that was checked, and then renamed to another spelling, is not taken from the cache.
    #[test]
    fn a_checked_file_that_is_renamed_to_another_spelling_is_missed() {
        let room = Room::new(
            "renamed",
            &[("src/Lib.antt", "mod m\n"), ("src/m.antt", "")],
        );
        let (code, said) = room.antt(&["check", "src"]);
        assert_eq!(code, Some(0), "{said}");
        // (by way of a third name: where case is ignored a change of case alone may not be one)
        let src = room.0.join("src");
        std::fs::rename(src.join("m.antt"), src.join("t")).expect("renamed");
        std::fs::rename(src.join("t"), src.join("m.Antt")).expect("renamed");
        room.refuses("src", "lib.m");
    }

    /// A declared module with no file at all, at any depth.
    #[test]
    fn a_declared_module_with_no_file_is_refused() {
        let room = Room::new("missing", &[("src/Lib.antt", "mod m\n")]);
        room.refuses("src", "lib.m");
        let room = Room::new(
            "missing-below",
            &[("src/Lib.antt", "mod s\n"), ("src/s.antt", "mod m\n")],
        );
        room.refuses("src", "lib.s.m");
    }
}
