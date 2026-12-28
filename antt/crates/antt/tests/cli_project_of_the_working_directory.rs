// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A library's `src` may lie outside its project's folder, `"src": "../gen/l"`. Then no project file stands above its files, and antt finds their project from the working directory: the
//! nearest project file there or above it, if one of its libraries holds the file. Through every command that takes a FILE.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

/// `logic/antt-project.json` lists the library `l` at `../gen/l`, beside the project's folder and not below it. `gen/l` has the root module, a child, and a child of that in a folder.
struct Tree(PathBuf);

const PROJECT: &str = r#"{"name": "l", "src": "../gen/l"}"#;
const ROOT: &str =
    "pub mod proofs\n\npub data U : Type 0 where\n  u : U\n\nabbrev pub one : U\none = u\n";
const PROOFS: &str = "pub mod f\n";
const PROOF: &str = "from l use U\n\nabbrev pub p : U → U\np x = x\n";

impl Tree {
    fn new(tag: &str) -> Tree {
        let dir = option_env!("CARGO_TARGET_TMPDIR")
            .map_or_else(std::env::temp_dir, PathBuf::from)
            .join(format!("antt-project-of-cwd-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let tree = Tree(dir);
        tree.write("logic/antt-project.json", PROJECT);
        tree.write("logic/notes/keep.txt", "");
        tree.write("elsewhere/keep.txt", "");
        tree.write("gen/l/Lib.antt", ROOT);
        tree.write("gen/l/proofs.antt", PROOFS);
        tree.write("gen/l/proofs/f.antt", PROOF);
        tree
    }

    fn write(&self, file: &str, text: &str) {
        let path = self.0.join(file);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
        std::fs::write(path, text).expect("a file");
    }

    /// `antt <args>` in the folder `from` of the tree: its exit status, what it printed, what it said.
    fn antt(&self, from: &str, args: &[&str]) -> (Option<i32>, String, String) {
        let out = Command::new(common::antt_program())
            .current_dir(self.0.join(from))
            .args(args)
            .output()
            .expect("antt runs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Every command that takes a FILE, on `file`, which declares `name`.
fn commands<'a>(file: &'a str, at: &'a str, name: &'a str) -> Vec<Vec<&'a str>> {
    vec![
        vec!["check", "--no-cache", file],
        vec!["check", "--no-cache", "-j", "2", file],
        vec!["report", "--no-cache", file],
        vec!["print", "--no-cache", file],
        vec!["nf", "--no-cache", file, name],
        vec!["type", "--no-cache", file, name],
        vec!["info", "--no-cache", file],
        vec!["info", "--json", "--no-cache", at],
        vec!["tokens", "--no-cache", file],
    ]
}

/// What antt says where it finds no project for a file, after the recipe for a scratch file: what to do about such a library's file, and both places that it searched.
const BOTH_PLACES: &str = "For a file of a library whose `src` lies outside its project's folder: run antt from inside that folder. (No `antt-project.json` stands in the file's folder or in any folder above it, and the nearest one in or above the working directory, if there is one, has no library whose `src` holds the file.)";

/// From the project's own folder, a relative FILE that begins with `../`.
#[test]
fn from_the_projects_folder_a_file_beside_it_is_a_module_of_its_library() {
    let tree = Tree::new("beside");
    for (file, name, place, module) in [
        ("../gen/l/proofs/f.antt", "p", "3:12", "l.proofs.f"),
        ("../gen/l/Lib.antt", "one", "3:10", "l"),
    ] {
        let at = format!("{file}:{place}");
        for args in commands(file, &at, name) {
            let (code, out, err) = tree.antt("logic", &args);
            assert_eq!(code, Some(0), "{args:?}:\n{out}{err}");
            assert!(
                !out.contains("NoModule") && !err.contains("no project file"),
                "{args:?}:\n{out}{err}"
            );
        }
        let (_, out, _) = tree.antt("logic", &["report", "--no-cache", file]);
        let report: serde_json::Value = serde_json::from_str(&out).expect("one JSON document");
        assert_eq!(
            (&report["verdict"], &report["module"]),
            (&"accepted".into(), &module.into()),
            "{file}"
        );
    }
}

/// From a folder below the project's; and by an absolute path.
#[test]
fn from_below_the_projects_folder_and_by_an_absolute_path() {
    let tree = Tree::new("below");
    let absolute = tree.0.join("gen/l/proofs/f.antt").display().to_string();
    for (from, file) in [
        ("logic/notes", "../../gen/l/proofs/f.antt"),
        ("logic", absolute.as_str()),
        ("logic/notes", absolute.as_str()),
    ] {
        let at = format!("{file}:3:12");
        for args in commands(file, &at, "p") {
            let (code, out, err) = tree.antt(from, &args);
            assert_eq!(code, Some(0), "from {from}: {args:?}:\n{out}{err}");
        }
    }
}

/// From anywhere else nothing says which project the file belongs to: exit 2, as before, and the words name both places.
#[test]
fn from_elsewhere_the_file_is_no_module_and_both_places_are_named() {
    let tree = Tree::new("elsewhere");
    for (from, file) in [
        ("elsewhere", "../gen/l/proofs/f.antt"),
        ("gen/l", "proofs/f.antt"),
        (".", "gen/l/proofs/f.antt"),
    ] {
        let at = format!("{file}:1:1");
        for args in commands(file, &at, "p") {
            let (code, out, err) = tree.antt(from, &args);
            assert_eq!(code, Some(2), "from {from}: {args:?}:\n{out}{err}");
            assert!(
                out.contains(BOTH_PLACES) || err.contains(BOTH_PLACES),
                "from {from}: {args:?}:\n{out}{err}"
            );
        }
    }
}

/// The working directory's project counts only for what its own libraries hold.
#[test]
fn a_file_that_no_library_of_the_working_directorys_project_holds_is_no_module() {
    let tree = Tree::new("unheld");
    tree.write("gen/other/Lib.antt", ROOT);
    let (code, out, err) = tree.antt("logic", &["check", "--no-cache", "../gen/other/Lib.antt"]);
    assert_eq!(code, Some(2), "{out}{err}");
    assert!(out.contains(BOTH_PLACES), "{out}{err}");
}

/// Of the project files in and above the working directory the NEAREST alone is asked: from a project's folder that lies inside another's, what the outer one holds is no module. The
/// words say so.
#[test]
fn of_the_project_files_above_the_working_directory_the_nearest_alone_is_asked() {
    let tree = Tree::new("nearest");
    tree.write(
        "logic/inner/antt-project.json",
        r#"{"name": "i", "src": "."}"#,
    );
    tree.write("logic/inner/Lib.antt", "");
    let (code, out, err) = tree.antt(
        "logic/inner",
        &["check", "--no-cache", "../../gen/l/Lib.antt"],
    );
    assert_eq!(code, Some(2), "{out}{err}");
    assert!(out.contains(BOTH_PLACES), "{out}{err}");
    let (code, out, err) = tree.antt("logic/inner", &["check", "--no-cache", "../../gen/l"]);
    assert_eq!(code, Some(2), "{out}{err}");
    assert!(
        err.contains("the nearest one in or above the working directory"),
        "{out}{err}"
    );
}

/// A project file above the FILE goes first, as ever: here it lists no library that holds the file, and the file is told so, though the working directory's project holds it. So too
/// where it stands above the folder that the file really lies in, and the path leads there through a link.
#[test]
fn a_project_file_above_the_file_goes_first() {
    let tree = Tree::new("first");
    tree.write("gen/antt-project.json", r#"{"name": "m", "src": "m"}"#);
    tree.write("gen/m/Lib.antt", "");
    #[cfg(unix)]
    std::os::unix::fs::symlink("../gen/l", tree.0.join("elsewhere/linked")).expect("a link");
    for file in [
        "../gen/l/Lib.antt",
        #[cfg(unix)]
        "../elsewhere/linked/Lib.antt",
    ] {
        let (code, out, err) = tree.antt("logic", &["check", "--no-cache", file]);
        assert_eq!(code, Some(2), "{file}: {out}{err}");
        assert!(
            out.contains("is governed by the project file")
                && out.contains("lies in none of its libraries"),
            "{file}: {out}{err}"
        );
    }
}

/// A project file in the working directory that cannot be read is said, and not passed over: antt cannot tell whether the file is its concern.
#[test]
fn a_project_file_of_the_working_directory_that_cannot_be_read_is_said() {
    let tree = Tree::new("unread");
    tree.write("logic/antt-project.json", "{");
    let (code, out, err) = tree.antt("logic", &["check", "--no-cache", "../gen/l/Lib.antt"]);
    assert_eq!(code, Some(2), "{out}{err}");
    let project = Path::new("logic").join("antt-project.json");
    assert!(
        out.contains("was not checked: ") && out.contains(&project.display().to_string()),
        "{out}{err}"
    );
}

/// `antt check DIR` and `antt report DIR` with the library's source root as DIR: that library, from the project's folder; from elsewhere exit 2, with both places named.
#[test]
fn the_source_root_of_such_a_library_can_be_given_as_the_folder() {
    let tree = Tree::new("root");
    for command in ["check", "report"] {
        let (code, out, err) = tree.antt("logic", &[command, "--no-cache", "../gen/l"]);
        assert_eq!(code, Some(0), "{command}:\n{out}{err}");
        let (code, out, err) = tree.antt("elsewhere", &[command, "--no-cache", "../gen/l"]);
        assert_eq!(code, Some(2), "{command}:\n{out}{err}");
        assert!(
            err.contains("in this folder or in a folder above it, and the nearest one in or above the working directory, if there is one, has no library whose `src` holds this folder"),
            "{command}:\n{out}{err}"
        );
    }
}

/// E288: the nearest project below a source root can give the same import a different meaning.
#[test]
fn a_folder_check_cannot_read_through_a_second_project_file() {
    let tree = Tree::new("second-project");
    tree.write(
        "outer/antt-project.json",
        r#"{"name":"outer","mounts":{"dep":"../one"}}"#,
    );
    tree.write("outer/src/Lib.antt", "pub mod child\n");
    tree.write(
        "outer/src/child/Lib.antt",
        "from dep use U\n\nabbrev pub f : U → U\nf x = x\n",
    );
    for folder in ["one", "two"] {
        tree.write(&format!("{folder}/antt-project.json"), r#"{"name":"dep"}"#);
    }
    tree.write("one/src/Lib.antt", "pub data U : Type 0 where\n  u : U\n");
    tree.write("two/src/Lib.antt", "pub data V : Type 0 where\n  v : V\n");
    let file = "src/child/Lib.antt";
    let check = |path| tree.antt("outer", &["check", "--no-cache", path]);
    for path in ["src", file] {
        let (code, out, err) = check(path);
        assert_eq!(code, Some(0), "{path}: {out}{err}");
    }
    tree.write(
        "outer/src/child/antt-project.json",
        r#"{"name":"inner","src":".","mounts":{"dep":"../../../two"}}"#,
    );
    let (code, out, err) = check(file);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(
        format!("{out}{err}").contains("module `dep` has no `U`"),
        "{out}{err}"
    );
    let (code, out, err) = check("src");
    assert_ne!(
        code,
        Some(0),
        "the outer project accepted the child: {out}{err}"
    );
    assert!(
        format!("{out}{err}").contains("another project file"),
        "{out}{err}"
    );
}

/// E288: a link to the project's own file is a second project file: its relative paths go from the folder of the link.
#[cfg(unix)]
#[test]
fn a_link_to_the_projects_own_file_is_a_second_project_file() {
    let tree = Tree::new("linked-file");
    tree.write(
        "p/outer/antt-project.json",
        r#"{"name":"outer","src":".","mounts":{"dep":"../../x"}}"#,
    );
    for folder in ["x", "p/x"] {
        tree.write(&format!("{folder}/antt-project.json"), r#"{"name":"dep"}"#);
    }
    tree.write("x/src/Lib.antt", "pub data U : Type 0 where\n  u : U\n");
    tree.write("p/x/src/Lib.antt", "pub data V : Type 0 where\n  v : V\n");
    tree.write("p/outer/Lib.antt", "pub mod child\n");
    tree.write(
        "p/outer/child/Lib.antt",
        "from dep use U\n\nabbrev pub f : U → U\nf x = x\n",
    );
    let check = |path| tree.antt("p/outer", &["check", "--no-cache", path]);
    for path in [".", "child/Lib.antt"] {
        let (code, out, err) = check(path);
        assert_eq!(code, Some(0), "{path}: {out}{err}");
    }
    let link = tree.0.join("p/outer/child/antt-project.json");
    std::os::unix::fs::symlink("../antt-project.json", link).expect("a link");
    let (code, out, err) = check("child/Lib.antt");
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(
        format!("{out}{err}").contains("module `dep` has no `U`"),
        "{out}{err}"
    );
    let (code, out, err) = check(".");
    assert_ne!(code, Some(0), "{out}{err}");
    assert!(
        format!("{out}{err}").contains("another project file"),
        "{out}{err}"
    );
}

/// `ln -s ../real/{src,antt-project.json} box`, as `mathlib/GUIDE.md` sets a project up: `box` is a project of its own, whose mounts go from there.
/// But a link to the project's file that stands over the source root as it is written is another project.
#[cfg(unix)]
#[test]
fn a_project_can_be_a_folder_of_links_to_anothers_file_and_sources() {
    use std::os::unix::fs::symlink;
    let tree = Tree::new("box-of-links");
    tree.write(
        "real/antt-project.json",
        r#"{"name":"a","mounts":{"dep":"dep"}}"#,
    );
    tree.write(
        "real/src/Lib.antt",
        "from dep use U\n\nabbrev pub f : U → U\nf x = x\n",
    );
    tree.write("box/dep/antt-project.json", r#"{"name":"dep"}"#);
    tree.write(
        "box/dep/src/Lib.antt",
        "pub data U : Type 0 where\n  u : U\n",
    );
    for it in ["src", "antt-project.json"] {
        symlink(format!("../real/{it}"), tree.0.join("box").join(it)).expect("a link");
    }
    tree.write(
        "app/antt-project.json",
        r#"{"name":"app","mounts":{"a":"../box"}}"#,
    );
    tree.write("app/src/Lib.antt", "from a use f\n");
    for (from, path) in [("box", "."), ("box", "src/Lib.antt"), ("app", ".")] {
        let (code, out, err) = tree.antt(from, &["check", "--no-cache", path]);
        assert_eq!(code, Some(0), "{from} {path}: {out}{err}");
    }
    tree.write("top/antt-project.json", r#"{"name":"t","src":"in/src"}"#);
    tree.write(
        "top/in/src/Lib.antt",
        "pub data U : Type 0 where\n  u : U\n",
    );
    let check = || tree.antt("top", &["check", "--no-cache", "."]);
    let (code, out, err) = check();
    assert_eq!(code, Some(0), "{out}{err}");
    symlink(
        "../antt-project.json",
        tree.0.join("top/in/antt-project.json"),
    )
    .expect("a link");
    let (code, out, err) = check();
    assert_ne!(code, Some(0), "{out}{err}");
    assert!(
        format!("{out}{err}").contains("nearest to the source root"),
        "{out}{err}"
    );
}

/// The file of a mounted library may lie below its source root, however the mount is written; any other project file there is refused.
#[test]
fn a_mounted_librarys_own_file_can_lie_below_its_source_root() {
    let tree = Tree::new("mounted-below");
    tree.write("dep/Lib.antt", "pub mod proofs\npub mod other\n");
    tree.write("dep/proofs.antt", "pub mod f\n");
    tree.write("dep/proofs/f.antt", "pub data U : Type 0 where\n  u : U\n");
    tree.write("dep/other.antt", "pub mod g\n");
    tree.write("dep/other/g.antt", "pub data V : Type 0 where\n  v : V\n");
    tree.write(
        "dep/proofs/antt-project.json",
        r#"{"name":"dep","src":".."}"#,
    );
    tree.write(
        "app/src/Lib.antt",
        "from dep.proofs.f use U\nfrom dep.other.g use V\n\nabbrev pub h : U → V → U\nh x y = x\n",
    );
    let mut mounts = vec!["../dep/proofs", "../dep/other/../proofs"];
    if cfg!(unix) {
        #[cfg(unix)]
        std::os::unix::fs::symlink("dep/other", tree.0.join("far")).expect("a link");
        // (`..` behind the link leads to `dep`)
        mounts.push("../far/../proofs");
    }
    for mount in mounts {
        tree.write(
            "app/antt-project.json",
            &format!(r#"{{"name":"app","mounts":{{"dep":"{mount}"}}}}"#),
        );
        let _ = std::fs::remove_file(tree.0.join("dep/other/antt-project.json"));
        for path in ["src", "src/Lib.antt"] {
            let (code, out, err) = tree.antt("app", &["check", "--no-cache", path]);
            assert_eq!(code, Some(0), "{mount} {path}: {out}{err}");
        }
        // (it claims the same library and the same root)
        tree.write(
            "dep/other/antt-project.json",
            r#"{"name":"dep","src":".."}"#,
        );
        for path in ["src", "src/Lib.antt"] {
            let (code, out, err) = tree.antt("app", &["check", "--no-cache", path]);
            assert_eq!(code, Some(1), "{mount} {path}: {out}{err}");
            let said = format!("{out}{err}");
            assert!(
                said.contains("another project file") && said.contains("dep.other.g"),
                "{mount} {path}: {said}"
            );
        }
    }
}

#[test]
fn the_projects_own_file_can_lie_below_its_source_root() {
    let tree = Tree::new("own-below");
    tree.write(
        "gen/l/proofs/antt-project.json",
        r#"{"name":"l","src":".."}"#,
    );
    tree.write(
        "gen/l/proofs.antt",
        "pub mod f\nfrom l.proofs.f use p\nfrom l use U\n\nabbrev pub q : U → U\nq x = p x\n",
    );
    for args in [
        &["check", "--no-cache", "."][..],
        &["check", "--no-cache", "../proofs.antt"],
        &["type", "--no-cache", "../proofs.antt", "q"],
        &["nf", "--no-cache", "../proofs.antt", "q"],
    ] {
        let (code, out, err) = tree.antt("gen/l/proofs", args);
        assert_eq!(code, Some(0), "{args:?}: {out}{err}");
    }
}
