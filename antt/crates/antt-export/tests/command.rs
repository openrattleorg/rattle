// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The command itself, started as a program (`docs/export-format.md`, section 7): what it writes, what
//! it leaves alone, and its exit statuses.

mod common;
#[path = "../../antt/tests/common/tree.rs"]
mod tree;

use antt_elab::session::BUILT_IN_AXIOMS;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The program under test. Its path is made whole, since Bazel gives it from the folder in which it starts the test.
fn export_program() -> std::path::PathBuf {
    std::path::absolute(env!("CARGO_BIN_EXE_antt-export")).expect("the program's path")
}

const GOOD: &str = "a : Type 1\na = Type 0\n";
const REFUSED: &str = "a : Type 0\na = Type 0\n";

/// A fresh directory for one test, with a file `good`, a file `refused` and a file `third`.
fn directory(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("antt-export-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a temporary directory");
    for (name, text) in [
        ("good", GOOD),
        ("refused", REFUSED),
        ("third", "not to be touched"),
    ] {
        std::fs::write(dir.join(name), text).expect("writable");
    }
    dir
}

/// Run the command in `dir`; its exit status and what it said on the error stream.
fn run(dir: &Path, args: &[&str]) -> (i32, String) {
    let out = (Command::new(export_program()).current_dir(dir).args(args))
        .output()
        .expect("the command starts");
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    (out.status.code().expect("it was not killed"), said)
}

/// The files that were there before are as they were.
fn untouched(dir: &Path, what: &str) {
    for (name, text) in [
        ("good", GOOD),
        ("refused", REFUSED),
        ("third", "not to be touched"),
    ] {
        let now = std::fs::read_to_string(dir.join(name)).expect("still there");
        assert_eq!(now, text, "{what}: {name} was written over");
    }
}

/// `out` is a plain file of its own that a reader takes, and nothing is left beside it.
fn written(dir: &Path, what: &str) {
    let out = dir.join("out");
    let meta = std::fs::symlink_metadata(&out).unwrap_or_else(|e| panic!("{what}: out: {e}"));
    assert!(meta.file_type().is_file(), "{what}: out is no plain file");
    let bytes = std::fs::read(&out).expect("readable");
    let (build, made_by) = common::reader::header(&bytes);
    let read = common::reader::read(&bytes, &build, &made_by);
    assert!(
        read.clean && read.names.last().is_some_and(|n| n == "a"),
        "{what}"
    );
    assert!(
        build.starts_with("src-") && !build.contains(".bid-"),
        "{what}: {build}"
    );
    assert!(
        made_by.contains("files: good; no cache;"),
        "{what}: {made_by}"
    );
    assert!(
        std::fs::symlink_metadata(dir.join("out.partial")).is_err(),
        "{what}: out.partial is left"
    );
}

/// THE COMMAND REPLACES NOTHING BUT ITS OWN OUTPUT. Whatever stands at OUT or at OUT.partial and is no
/// regular file that begins as an export does is refused, before anything is read, and stays as it
/// was: a file that is read, however it is spelled; any other file, an empty one too, and one that
/// begins as an export does for a while; a symbolic link, wherever it leads, be it to an export; a
/// hard link to an input; a directory; a socket.
///
/// This fails if the command writes to, removes or replaces something of the user's.
#[test]
#[cfg(unix)] // (links and a socket)
fn nothing_is_replaced_that_the_command_did_not_write() {
    use std::os::unix::fs::symlink;
    let dir = directory("in-the-way");
    type Make = fn(&Path, &Path) -> std::io::Result<()>;
    let (soft, hard): (Make, Make) = (
        |to, at| symlink(to, at),
        |to, at| std::fs::hard_link(to, at),
    );
    let folder: Make = |_, at| std::fs::create_dir(at);
    let empty: Make = |_, at| std::fs::write(at, "");
    // (an export's first 8 bytes and other words; its first 25 bytes, one short of what is looked at)
    let alike: Make =
        |_, at| std::fs::write(at, b"\x13\0\0\0\0\0\0\0other words, and more of them");
    let short: Make = |_, at| std::fs::write(at, b"\x13\0\0\0\0\0\0\0antt stored items");
    let socket: Make = |_, at| std::os::unix::net::UnixListener::bind(at).map(|_| ());
    let (status, said) = run(&dir, &["-o", "older", "good"]);
    assert_eq!(status, 0, "{said}");
    let older = std::fs::read(dir.join("older")).expect("written");
    for (what, make, to, at) in [
        ("a symbolic link to the input", soft, "good", "out.partial"),
        ("a hard link to the input", hard, "good", "out.partial"),
        (
            "a symbolic link to a third file",
            soft,
            "third",
            "out.partial",
        ),
        ("a link to nothing", soft, "nothing", "out.partial"),
        ("a directory", folder, "", "out.partial"),
        ("a symbolic link to the input", soft, "good", "out"),
        ("a hard link to the input", hard, "good", "out"),
        ("a symbolic link to a third file", soft, "third", "out"),
        ("a link to nothing", soft, "nothing", "out"),
        ("a directory", folder, "", "out"),
        ("a symbolic link to an export", soft, "older", "out.partial"),
        ("a symbolic link to an export", soft, "older", "out"),
        ("an empty file", empty, "", "out.partial"),
        ("an empty file", empty, "", "out"),
        (
            "a file that begins as an export for 8 bytes",
            alike,
            "",
            "out.partial",
        ),
        (
            "a file that begins as an export for 8 bytes",
            alike,
            "",
            "out",
        ),
        ("an export cut short at 25 bytes", short, "", "out.partial"),
        ("an export cut short at 25 bytes", short, "", "out"),
        ("a socket", socket, "", "out.partial"),
        ("a socket", socket, "", "out"),
    ] {
        let what = format!("{at}, {what}");
        make(&dir.join(to), &dir.join(at)).expect("made");
        let before = std::fs::symlink_metadata(dir.join(at))
            .expect("there")
            .file_type();
        let (status, said) = run(&dir, &["-o", "out", "good"]);
        assert_eq!(status, 2, "{what}: {said}");
        assert!(
            said.contains(&format!("{at} is there already")),
            "{what}: {said}"
        );
        let explained = said.contains("(the export is written there, then moved onto out)");
        assert_eq!(explained, at == "out.partial", "{what}: {said}");
        untouched(&dir, &what);
        assert!(
            std::fs::read(dir.join("older")).expect("there") == older,
            "{what}: the export"
        );
        let after = std::fs::symlink_metadata(dir.join(at))
            .expect("still there")
            .file_type();
        assert_eq!(before, after, "{what}: it was replaced");
        assert!(
            !dir.join("nothing").exists(),
            "{what}: the link's target was made"
        );
        match after.is_dir() {
            true => std::fs::remove_dir(dir.join(at)).expect("removable"),
            false => std::fs::remove_file(dir.join(at)).expect("removable"),
        }
        let other = if at == "out" { "out.partial" } else { "out" };
        assert!(
            std::fs::symlink_metadata(dir.join(other)).is_err(),
            "{what}: {other} was made"
        );
    }
    // a file that is read, as OUT and as OUT.partial, by several spellings; and any other file
    std::fs::write(dir.join("in.partial"), GOOD).expect("writable");
    std::fs::create_dir(dir.join("sub")).expect("a directory");
    symlink(&dir, dir.join("here")).expect("a link to the directory");
    let absolute = dir.join("good");
    for args in [
        ["-o", "good", "good"],
        ["-o", "./good", "good"],
        ["-o", "good", "./good"],
        ["-o", absolute.to_str().expect("UTF-8"), "good"],
        ["-o", "sub/../good", "good"],
        ["-o", "here/good", "good"],
        ["-o", "in", "in.partial"],
        ["-o", "third", "good"],
        // (the look comes before anything is read: the input would be refused, or is not there)
        ["-o", "third", "refused"],
        ["-o", "third", "missing"],
    ] {
        let (status, said) = run(&dir, &args);
        assert_eq!(status, 2, "{args:?}: {said}");
        assert!(said.contains("is there already"), "{args:?}: {said}");
        untouched(&dir, &format!("{args:?}"));
        assert_eq!(
            std::fs::read_to_string(dir.join("in.partial")).expect("there"),
            GOOD
        );
        assert!(!dir.join("in").exists(), "{args:?}");
    }
    std::fs::remove_dir_all(dir).expect("removable");
}

/// What the command did write it replaces: an older OUT; an OUT.partial that an interrupted run left,
/// cut short after its first 26 bytes or later.
///
/// This fails if a second run into the same OUT is refused.
#[test]
fn its_own_output_is_replaced() {
    let dir = directory("its-own");
    let (status, said) = run(&dir, &["-o", "out", "good"]);
    assert_eq!(status, 0, "{said}");
    written(&dir, "the first run");
    let whole = std::fs::read(dir.join("out")).expect("written");
    for left in [&whole[..26], &whole[..40], &whole[..]] {
        std::fs::write(dir.join("out.partial"), left).expect("writable");
        let (status, said) = run(&dir, &["-o", "out", "good"]);
        assert_eq!(status, 0, "{} bytes were left: {said}", left.len());
        written(&dir, "a later run");
        assert!(std::fs::read(dir.join("out")).expect("written") == whole);
    }
    untouched(&dir, "its own");
    std::fs::remove_dir_all(dir).expect("removable");
}

/// A refused file: status 1, nothing written, and an OUT that was there before stays as it was. A command
/// that is called incorrectly: status 2, and the message says what. (Status 3: the next test, and the last.)
#[test]
fn the_exit_statuses_are_as_the_page_says() {
    let dir = directory("statuses");
    let (status, said) = run(&dir, &["-o", "out", "good"]);
    assert_eq!(status, 0, "{said}");
    let older = std::fs::read(dir.join("out")).expect("written");
    let (status, said) = run(&dir, &["-o", "out", "good", "refused"]);
    assert_eq!(status, 1, "{said}");
    assert!(
        said.contains("out is not written: refused: refused:"),
        "{said}"
    );
    for (args, word) in [
        (&["good"][..], "no -o OUT"),
        (&["-o", "out"][..], "nothing to check"),
        (&["-o", "out", "missing"][..], "missing"),
        (&["-o", "-x", "good"][..], "looks like a flag"),
        (
            &["-o", "antt-project.json", "good"][..],
            "a project file's name",
        ),
        (
            &["-o", "out", "--step-limit", "x", "good"][..],
            "whole number",
        ),
    ] {
        let (status, said) = run(&dir, args);
        assert_eq!(status, 2, "{args:?}: {said}");
        assert!(said.contains(word), "{args:?}: {said}");
    }
    assert!(
        std::fs::read(dir.join("out")).expect("there") == older,
        "the older OUT"
    );
    assert!(!dir.join("out.partial").exists());
    untouched(&dir, "statuses");
    std::fs::remove_dir_all(dir).expect("removable");
}

/// Files that fill the session's arena of terms: nothing is written, an OUT that was there stays, the
/// status is 3, and the kernel's words are said, with no panic line. (Under a small limit on the
/// address space the arena is small, so that a small text fills it.)
///
/// This fails if the command stops sizing its arena as the `antt` command does, or stops catching what
/// the kernel raises when the arena is full.
#[test]
#[cfg(all(unix, not(target_os = "macos")))] // (`ulimit -v`, which macOS does not honor)
fn a_full_arena_is_said_in_words() {
    let dir = directory("arena");
    let text: String = (0..100_000)
        .map(|k| format!("d{k} : (x{k} : Type 0) → Type 1\nd{k} = λ x{k}. Type 0\n"))
        .collect();
    std::fs::write(dir.join("many"), text).expect("writable");
    let (status, said) = run(&dir, &["-o", "out", "good"]);
    assert_eq!(status, 0, "{said}");
    let older = std::fs::read(dir.join("out")).expect("written");
    let out = (Command::new("sh").current_dir(&dir))
        .args(["-c", "ulimit -v 3000000; exec \"$0\" -o out many"])
        .arg(export_program())
        .output()
        .expect("a shell");
    let said = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(3), "{said}");
    assert!(
        said.contains("nothing is written") && said.contains("arena is full"),
        "{said}"
    );
    assert!(!said.contains("panicked"), "{said}");
    assert!(
        std::fs::read(dir.join("out")).expect("there") == older,
        "the older OUT"
    );
    assert!(!dir.join("out.partial").exists());
    std::fs::remove_dir_all(dir).expect("removable");
}

/// Under an address-space limit with no room for the working thread's 1 GiB stack, the command says so and ends with
/// status 3, and an older OUT stays. (The input is named otherwise under the limit, so that a new OUT would have other bytes.)
#[test]
#[cfg(all(unix, not(target_os = "macos")))] // (`ulimit -v`, which macOS does not honor)
fn no_room_for_the_working_thread_is_said_in_words() {
    let dir = directory("stack");
    let (status, said) = run(&dir, &["-o", "out", "good"]);
    assert_eq!(status, 0, "{said}");
    let older = std::fs::read(dir.join("out")).expect("written");
    let out = (Command::new("sh").current_dir(&dir))
        .args(["-c", "ulimit -v 1000000; exec \"$0\" -o out ./good"])
        .arg(export_program())
        .output()
        .expect("a shell");
    let said = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(3), "{said}");
    assert!(
        said.contains("nothing is written: raise the address-space limit")
            && said.contains("cannot be started"),
        "{said}"
    );
    assert!(!said.contains("panicked"), "{said}");
    assert!(
        std::fs::read(dir.join("out")).expect("there") == older,
        "the older OUT"
    );
    assert!(!dir.join("out.partial").exists());
    std::fs::remove_dir_all(dir).expect("removable");
}

/// A project in `dir/p`. Its libraries: `holed` (a definition whose body is a hole), `one` (two modules,
/// the second importing the first), `base` (a module with a good declaration and a holed one), `app`
/// (which depends on `base` and uses the good one), `empty` (no module), `odd` (a module, and a file
/// that is none), `onlyodd` (such a file alone), `many` (eleven holed modules), `linked` (its module is
/// a link that leads out of the project), `far` (in another tree, under a project file of its own),
/// `uses-far` (which depends on it) and `given` (an axiom, and a definition over it).
fn project(dir: &Path) {
    for (file, text) in [
        (
            "p/antt-project.json",
            r#"{"name": "all", "src": "all", "mounts": {"holed": "holed", "one": "src", "base": "base", "app": "app", "empty": "empty", "odd": "odd", "onlyodd": "onlyodd", "many": "many", "linked": "linked", "far": "../far", "uses-far": "uses-far", "given": "given"}, "axioms": ["given.G.given"]}"#,
        ),
        ("p/all/Lib.antt", ""),
        (
            "p/holed/antt-project.json",
            r#"{"name": "holed", "src": "."}"#,
        ),
        ("p/src/antt-project.json", r#"{"name": "one", "src": "."}"#),
        (
            "p/base/antt-project.json",
            r#"{"name": "base", "src": "."}"#,
        ),
        (
            "p/app/antt-project.json",
            r#"{"name": "app", "src": ".", "mounts": {"base": "../base"}}"#,
        ),
        (
            "p/empty/antt-project.json",
            r#"{"name": "empty", "src": "."}"#,
        ),
        ("p/odd/antt-project.json", r#"{"name": "odd", "src": "."}"#),
        (
            "p/onlyodd/antt-project.json",
            r#"{"name": "onlyodd", "src": "."}"#,
        ),
        (
            "p/many/antt-project.json",
            r#"{"name": "many", "src": "."}"#,
        ),
        (
            "p/linked/antt-project.json",
            r#"{"name": "linked", "src": "."}"#,
        ),
        (
            "p/uses-far/antt-project.json",
            r#"{"name": "uses-far", "src": ".", "mounts": {"far": "../../far"}}"#,
        ),
        (
            "p/given/antt-project.json",
            r#"{"name": "given", "src": ".", "axioms": ["given.G.given"]}"#,
        ),
        // (an axiom, and a definition over it)
        (
            "p/given/G.antt",
            "axiom pub given : Type 1\n\npub over : Type 1\nover = given\n",
        ),
        // (a good module, and a file whose name no import could write)
        ("p/odd/Good.antt", "good : Type 1\ngood = Type 0\n"),
        ("p/odd/a.b.antt", "good : Type 1\ngood = Type 0\n"),
        ("p/onlyodd/a.b.antt", "good : Type 1\ngood = Type 0\n"),
        // (a library in another tree, which a project file of its own governs)
        ("far/antt-project.json", r#"{ "name": "far" }"#),
        ("far/src/F.antt", "pub good : Type 1\ngood = Type 0\n"),
        (
            "p/uses-far/W.antt",
            "from far.F use good\n\nabbrev pub mine : Type 1\nmine = good\n",
        ),
        // (what the one module of `linked` leads to)
        ("outside/Real.antt", "good : Type 1\ngood = Type 0\n"),
        ("p/holed/Later.antt", "later : Type 1\nlater = ?\n"),
        (
            "p/src/Nat.antt",
            "pub data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n",
        ),
        (
            "p/src/App/Two.antt",
            "from one.Nat use ℕ, zero, suc\n\nabbrev pub two : ℕ\ntwo = suc (suc zero)\n",
        ),
        (
            "p/base/M.antt",
            "pub good : Type 1\ngood = Type 0\n\nlater : Type 1\nlater = ?\n",
        ),
        (
            "p/app/U.antt",
            "from base.M use good\n\nabbrev pub mine : Type 1\nmine = good\n",
        ),
    ] {
        let file = dir.join(file);
        std::fs::create_dir_all(file.parent().expect("in a directory")).expect("directories");
        // (with the `mod` lines that make the files modules)
        tree::write(file, text).expect("writable");
    }
    for k in 0..11 {
        let file = dir.join(format!("p/many/M{k:02}.antt"));
        std::fs::create_dir_all(file.parent().expect("in a directory")).expect("directories");
        tree::write(file, "later : Type 1\nlater = ?\n").expect("writable");
    }
    let (real, module) = (dir.join("outside/Real.antt"), dir.join("p/linked/M.antt"));
    #[cfg(unix)]
    std::os::unix::fs::symlink(real, module).expect("a link");
    // (a link needs rights on Windows: a copy, and the row that reads through a link is left out)
    #[cfg(not(unix))]
    std::fs::copy(real, module).expect("a copy");
    // (the helper passes links over)
    std::fs::write(dir.join("p/linked/Lib.antt"), "pub mod M\n").expect("writable");
}

/// Every file of the project and of what it reads elsewhere, with what it holds.
fn sources(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let roots = ["p", "far", "outside"].map(|d| dir.join(d));
    let (mut dirs, mut files) = (roots.to_vec(), Vec::new());
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(d).expect("a directory") {
            let p = e.expect("an entry").path();
            match p.is_dir() {
                true => dirs.push(p),
                false => files.push((p.clone(), std::fs::read(p).expect("readable"))),
            }
        }
    }
    files.sort();
    files
}

/// The file `name` in `dir`, read by the reader; and the header's words on how it was made.
fn read(dir: &Path, name: &str) -> (common::reader::Read, String) {
    let bytes = std::fs::read(dir.join(name)).expect("written");
    let (build, made_by) = common::reader::header(&bytes);
    (common::reader::read(&bytes, &build, &made_by), made_by)
}

/// With `--natives` a project that enables an extension is exported. The header names the extension, its data
/// type and its operations, and each of these is an item of the file.
#[test]
fn natives_go_by_the_flag() {
    let dir = directory("natives");
    let json = r#"{"name": "n", "native-extensions": ["nat"]}"#;
    let text = "from Prim.Native.Nat use ℕ, ◌+◌\n\nfour : Id ℕ (2 + 2) 4\nfour = refl\n";
    for (file, text) in [("n/antt-project.json", json), ("n/src/Sum.antt", text)] {
        std::fs::create_dir_all(dir.join("n/src")).expect("directories");
        tree::write(dir.join(file), text).expect("writable");
    }
    let (status, said) = run(&dir, &["-o", "out", "n/src"]);
    assert!(status == 2 && said.contains("give --natives"), "{said}");
    assert_eq!(
        run(&dir, &["-o", "out", "--natives", "n/src"]),
        (0, String::new())
    );
    let (read, made_by) = read(&dir, "out");
    assert!(read.names.iter().any(|n| n == "n.Sum.four"));
    let lines = Vec::from_iter(made_by.lines().filter(|line| line.starts_with("native ")));
    let first = ["native nat", "native nat type Prim.Native.Nat.ℕ"];
    assert_eq!(lines[..2], first);
    assert!(lines.contains(&"native nat operation Prim.Native.Nat.◌+◌"));
    let mut bound = lines[1..].iter().filter_map(|line| line.rsplit(' ').next());
    assert!(bound.all(|name| read.names.iter().any(|n| n == name)));
    assert_eq!(run(&dir, &["-o", "core", "--natives", "good"]).0, 2);
    let (_, said) = run(&dir, &["-o", "o", "--natives", "n/antt-project.json"]);
    assert!(said.contains("is no library's source root"), "{said}");
    let (_, said) = run(&dir, &["-o", "o", "n\nunfoldable x"]);
    assert!(said.contains("control character"), "{said}");
    std::fs::remove_dir_all(dir).expect("removable");
}

/// The header ends with a line for each sealed constant that is marked `unfoldable` and each `pub` bundle, a dependency's too.
#[test]
fn the_header_names_what_is_unfoldable() {
    let dir = directory("unfoldable");
    project(&dir);
    let text = "unfoldable pub good : Type 1\ngood = Type 0\n\npub shut : Type 1\nshut = Type 0\n\n\
        pub unfolding all = shut\n\nunfolding own = shut\n";
    tree::write(dir.join("far/src/F.antt"), text).expect("writable");
    assert_eq!(run(&dir, &["-o", "out", "p/uses-far"]), (0, String::new()));
    let (_, made_by) = read(&dir, "out");
    let of_far = (made_by.lines().skip(1)).filter(|line| !line.starts_with("unfoldable Prim."));
    assert_eq!(
        Vec::from_iter(of_far),
        ["unfoldable far.F.all", "unfoldable far.F.good"]
    );
    std::fs::remove_dir_all(dir).expect("removable");
}

/// Under `--part` every item is whole, with the marks of its signatures, and a second run replaces the file.
#[test]
fn a_part_has_the_marks_of_signatures() {
    let dir = directory("part");
    project(&dir);
    let text = "pub data L (A : Type 0) : A → Type 0 where\n  at : {a : A} → A → L A a\n\n\
                pub id : {A : Type 0} → A → A\nid a = a\n\npub good : Type 1\ngood = Type 0\n";
    tree::write(dir.join("far/src/F.antt"), text).expect("writable");
    for _ in 0..2 {
        let flags = ["-o", "out", "--part", "far/src"];
        assert_eq!(run(&dir, &flags), (0, String::new()));
    }
    let bytes = std::fs::read(dir.join("out")).expect("written");
    let (build, made_by) = common::reader::header(&bytes);
    let part = common::reader::read_a_part(&bytes, &build, &made_by);
    assert!(!part.admissions.contains(&4));
    let marks = ["far.F.L", "far.F.id", "far.F.good"].map(|name| &part.said[name].1[..]);
    let data = [2, 0, 0, 0, 0, 0, 2, 0, 0, 0, 1, 0];
    assert_eq!(marks, [&data[..], &[2, 0, 0, 0, 1, 0], &[]]);
    std::fs::remove_dir_all(dir).expect("removable");
}

/// A directory that is a library's source root: the library is elaborated from source, in one
/// session, and what the kernel then holds is written: the kernel's prelude, the elaborator's, and
/// the library's items under their modules' names. A second run writes the same bytes; by another
/// spelling of the root, the same items and other words in the header. Nothing is written beside
/// OUT.
///
/// This fails if the command stops taking a library, takes another than the one named, writes a
/// session that a reader of the page does not take, or leaves something in the project's tree (a
/// cache, say).
#[test]
fn a_library_is_given_by_its_source_root() {
    let dir = directory("library");
    project(&dir);
    let before = sources(&dir);
    for (out, root) in [
        ("out", "p/src"),
        ("again", "p/src"),
        ("spelled", "./p/../p/src/"),
    ] {
        let (status, said) = run(&dir, &["-o", out, root]);
        assert_eq!(status, 0, "{root}: {said}");
    }
    let (first, made_by) = read(&dir, "out");
    assert!(!first.clean && assumed(&first) == BUILT_IN_AXIOMS);
    assert!(
        made_by.contains("the library one,")
            // (the root, `Nat`, `App`, which holds a `mod` line alone, and `App.Two`)
            && made_by.contains("modules of its own: 4; of its dependencies: 0;"),
        "{made_by}"
    );
    for name in ["Prim.Equiv", "one.Nat.ℕ", "one.App.Two.two"] {
        assert!(
            first.names.iter().any(|n| n == name),
            "no {name} among {:?}",
            first.names
        );
    }
    assert!(
        !first.names.iter().any(|n| n.contains("later")),
        "another library's item"
    );
    let bytes = |name: &str| std::fs::read(dir.join(name)).expect("written");
    assert!(bytes("out") == bytes("again"), "two runs differ");
    let (spelled, words) = read(&dir, "spelled");
    assert!(words != made_by);
    let all = |r: &common::reader::Read| {
        format!("{:?}", (&r.names, &r.admissions, &r.digests, &r.mentions))
    };
    assert_eq!(all(&first), all(&spelled));
    assert!(sources(&dir) == before, "the project's tree was touched");
    std::fs::remove_dir_all(dir).expect("removable");
}

/// The items of `read` that were not checked.
fn assumed(read: &common::reader::Read) -> Vec<&str> {
    (read.names.iter().zip(&read.admissions))
        .filter(|(_, admission)| **admission != 1)
        .map(|(name, _)| name.as_str())
        .collect()
}

/// A library with a dependency: the modules that its imports reach are in the session, under the
/// dependency's name, and the header's words count them.
#[test]
fn a_dependencys_modules_are_in_the_file() {
    let dir = directory("dependency");
    project(&dir);
    let (status, said) = run(&dir, &["-o", "out", "p/uses-far"]);
    assert_eq!(status, 0, "{said}");
    let (read, made_by) = read(&dir, "out");
    assert!(!read.clean && assumed(&read) == BUILT_IN_AXIOMS);
    for name in ["far.F.good", "uses-far.W.mine"] {
        assert!(
            read.names.iter().any(|n| n == name),
            "no {name} among {:?}",
            read.names
        );
    }
    assert!(
        // (the root and `W`; of `far`, the one module that `W` uses: a `mod` line loads nothing)
        made_by.contains("modules of its own: 2; of its dependencies: 1;"),
        "{made_by}"
    );
    std::fs::remove_dir_all(dir).expect("removable");
}

/// An axiom is no refusal (docs/export-format.md, "What a session rests on"): the library is written, the header says that the
/// session is not clean, and the axiom has the admission 2, and nothing else but the built-in axioms. So too for a core file that declares one.
#[test]
fn a_session_with_an_axiom_is_written_and_says_so() {
    let dir = directory("axiom");
    project(&dir);
    std::fs::write(
        dir.join("a.core.antt"),
        "axiom given : Type 1\n\nover : Type 1\nover = given\n",
    )
    .expect("writable");
    for (source, built_in, axiom, over) in [
        (
            "p/given",
            &BUILT_IN_AXIOMS[..],
            "given.G.given",
            "given.G.over",
        ),
        ("a.core.antt", &[], "given", "over"),
    ] {
        let (status, said) = run(&dir, &["-o", "out", source]);
        assert_eq!(status, 0, "{source}: {said}");
        let (read, _) = read(&dir, "out");
        assert!(!read.clean, "{source}");
        assert_eq!(assumed(&read), [built_in, &[axiom]].concat(), "{source}");
        let at = read
            .names
            .iter()
            .position(|n| n == axiom)
            .expect("it is there");
        assert_eq!(read.admissions[at], 2, "{source}");
        assert!(
            read.names.iter().any(|n| n == over),
            "{source}: {:?}",
            read.names
        );
    }
    std::fs::remove_dir_all(dir).expect("removable");
}

/// What is no library's source root, a library that is not admitted in full, or an OUT among what the
/// run reads, is said in words; nothing is written, and the project's tree stays as it was.
#[test]
fn a_directory_that_cannot_be_exported_is_said_in_words() {
    let dir = directory("no-library");
    project(&dir);
    let before = sources(&dir);
    std::fs::create_dir(dir.join("bare")).expect("a directory");
    for (args, status, words) in [
        // the directory that holds the project file, and the file: which of its libraries?
        (
            &["-o", "out", "p"][..],
            2,
            &["is no library's source root", "(one)", "(holed)"][..],
        ),
        (
            &["-o", "out", "p/antt-project.json"][..],
            2,
            &["is no library's source root", "(one)"][..],
        ),
        (
            &["-o", "out", "p/src/App"][..],
            2,
            &["is no library's source root"][..],
        ),
        (
            &["-o", "out", "p/src", "good"][..],
            2,
            &["is given alone"][..],
        ),
        // a NEW file among the sources: under SRC, or under another library's root. What is there
        // already: a dependency's module; the project file
        (
            &["-o", "p/src/out", "p/src"][..],
            2,
            &["among the sources"][..],
        ),
        (
            &["-o", "p/src/App/out", "p/src"][..],
            2,
            &["among the sources"][..],
        ),
        (
            &["-o", "p/base/M.antt", "p/app"][..],
            2,
            &["p/base/M.antt is there already"][..],
        ),
        (
            &["-o", "p/base/out", "p/app"][..],
            2,
            &["among the sources", "base"][..],
        ),
        (
            &["-o", "p/antt-project.json", "p/src"][..],
            2,
            &["a project file's name"][..],
        ),
        // whatever else the run reads: the project file that governs a listed library in another
        // tree; what a module that is a link leads to
        (
            &["-o", "far/antt-project.json", "p/uses-far"][..],
            2,
            &["a project file's name"][..],
        ),
        (
            &["-o", "far/antt-project.json", "p/src"][..],
            2,
            &["a project file's name"][..],
        ),
        #[cfg(unix)]
        (
            &["-o", "outside/Real.antt", "p/linked"][..],
            2,
            &["outside/Real.antt is there already"][..],
        ),
        (
            &["-o", "nowhere/out", "p/src"][..],
            2,
            &["nowhere is no directory"][..],
        ),
        (&["-o", "bare/", "p/src"][..], 2, &["names a directory"][..]),
        (
            &["--step-limit", "0", "-o", "out", "p/src"][..],
            2,
            &["from 1 to"][..],
        ),
        // not admitted in full; the advice carries the step limit that was given
        (
            &["-o", "out", "p/holed"][..],
            1,
            &[
                "out is not written",
                "holed",
                "The modules with errors: holed.Later.",
                "antt check --no-cache '",
            ][..],
        ),
        // (nothing is refused there: a limit was met)
        (
            &["--step-limit", "1", "-o", "out", "p/src"][..],
            3,
            &[
                "out is not written",
                "antt check --no-cache --step-limit 1 '",
                "The modules with errors: one.Nat, one.App.Two.",
            ][..],
        ),
        // (the library's own module is good; it uses the good declaration of a dependency's
        // module that also has a hole)
        (
            &["-o", "out", "p/app"][..],
            1,
            &["out is not written", "The modules with errors: base.M."][..],
        ),
        (
            &["-o", "out", "p/empty"][..],
            2,
            &["the library empty has no module under p/empty"][..],
        ),
        (
            &["-o", "out", "p/many"][..],
            1,
            &[
                "many.M00, many.M01, many.M02, many.M03, many.M04, many.M05, many.M06, many.M07, many.M08, many.M09, and 1 more.",
            ][..],
        ),
        (
            &["-o", "out", "p/odd"][..],
            1,
            &["in full.", "Files under p/odd that are no module: 1."][..],
        ),
        (
            &["-o", "out", "p/onlyodd"][..],
            1,
            &["in full.", "Files under p/onlyodd that are no module: 1."][..],
        ),
        // (a project file may stand above the temporary directory itself)
        (&["-o", "out", "bare"][..], 2, &["bare"][..]),
    ] {
        let (got, said) = run(&dir, args);
        assert_eq!(got, status, "{args:?}: {said}");
        for word in words {
            assert!(said.contains(word), "{args:?}: no {word:?} in: {said}");
        }
        // (each part of the message only where it has something to say)
        let odd = args.contains(&"p/odd") || args.contains(&"p/onlyodd");
        assert_eq!(said.contains("that are no module"), odd, "{args:?}: {said}");
        assert!(
            !odd || !said.contains("modules with errors"),
            "{args:?}: {said}"
        );
        assert!(!dir.join("out").exists(), "{args:?}: out is written");
        assert!(
            sources(&dir) == before,
            "{args:?}: the project's tree was touched"
        );
    }
    std::fs::remove_dir_all(dir).expect("removable");
}
