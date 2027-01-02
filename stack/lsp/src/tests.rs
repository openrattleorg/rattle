// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

#[cfg(unix)]
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};
use std::{env, fs, io, process};

use json::Value;

use crate::check::{launch, PAUSE};
use crate::lexer::{is_word, lex, Kind};
use crate::lookup::{completions, definitions, Found};
use crate::place::{path_of, uri_of, Lines};
use crate::report::{problems, Place};
use crate::shadow::Shadow;
use crate::signature::{signature, Signature};
use crate::source::Source;
use crate::symbols::{symbols, Symbol};
use crate::uses::{references, rename};
use crate::workspace::Workspace;
use crate::{frame, run, Server};

/// Where the cursor is in a test's text.
const CURSOR: &str = "<|>";

/// How long a test waits for a copy or a command to start.
#[cfg(unix)]
const LONGEST_START: Duration = Duration::from_secs(60);

/// A folder that is deleted at the end of its test.
struct Folder(PathBuf);

impl Folder {
    fn new(files: &[(&str, &str)]) -> Folder {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let name = format!("lsp tests {} {}", process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
        fs::create_dir(env::temp_dir().join(&name)).unwrap();
        let folder = Folder(env::temp_dir().join(&name).canonicalize().unwrap());
        for (path, text) in files {
            let path = folder.0.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        folder
    }

    fn uri(&self, path: &str) -> String {
        uri_of(&self.0.join(path)).unwrap()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Looks up the cursor of the first file.
fn at_cursor<T>(files: &[(&str, &str)], ask: impl FnOnce(&mut Workspace, &Path, usize) -> T) -> T {
    let (path, text) = files[0];
    let cursor = text.find(CURSOR).expect("a cursor");
    let mut files = files.to_vec();
    let text = text.replace(CURSOR, "");
    files[0].1 = &text;
    let folder = Folder::new(&files);
    let mut workspace = Workspace::default();
    workspace.root = folder.0.clone();
    ask(&mut workspace, &folder.0.join(path), cursor)
}

fn found(files: &[(&str, &str)]) -> Vec<Found> {
    at_cursor(files, definitions)
}

/// The line, from 1, of the only thing that the cursor's name means.
fn line_of(text: &str) -> usize {
    let found = found(&[("src/lib.rt", text)]);
    let [one] = found.as_slice() else {
        panic!("one place in {text}: {found:?}");
    };
    text.replace(CURSOR, "")[..one.at.start].matches('\n').count() + 1
}

fn offered(files: &[(&str, &str)]) -> Vec<String> {
    let (offers, cut) = at_cursor(files, completions);
    assert!(!cut);
    offers.into_iter().filter(|o| !o.keyword).map(|o| o.name).collect()
}

#[test]
fn a_message_is_read_back_and_a_bad_header_is_refused() {
    let message = json::decode(r#"{"id":1,"text":"\u00e9"}"#).unwrap();
    let mut bytes = Vec::new();
    frame::write(&mut bytes, &message).unwrap();
    // The length is in bytes, not characters.
    assert_eq!(String::from_utf8_lossy(&bytes), "Content-Length: 20\r\n\r\n{\"id\":1,\"text\":\"é\"}");
    let mut input = io::Cursor::new(bytes);
    let body = frame::read(&mut input).unwrap().unwrap();
    assert_eq!(json::decode(std::str::from_utf8(&body).unwrap()).unwrap(), message);
    assert!(frame::read(&mut input).unwrap().is_none());

    let long = format!("Content-Length: {}\r\n\r\n", frame::MAX_BODY + 1);
    let endless = "a".repeat(10_000);
    for bad in ["\r\n", "Content-Length: x\r\n\r\n", "no colon\r\n\r\n", "Content-Length: 5\r\n\r\nabc", &long, &endless] {
        assert!(frame::read(&mut io::Cursor::new(bad.as_bytes())).is_err(), "{bad:.40}");
    }
    assert_eq!(frame::read(&mut io::Cursor::new(long.as_bytes())).unwrap_err().kind(), io::ErrorKind::InvalidData);
    assert_eq!(frame::read(&mut io::Cursor::new(&b"Content-Length: 5\r\n\r\nabc"[..])).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
}

#[test]
fn a_body_read_retries_after_an_interrupted_read() {
    struct Interrupting {
        data: Vec<u8>,
        pos: usize,
        interrupted: bool,
    }
    impl io::Read for Interrupting {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if !self.interrupted && self.pos > 0 && buf.len() > 1 {
                self.interrupted = true;
                return Err(io::Error::new(io::ErrorKind::Interrupted, "EINTR"));
            }
            let left = &self.data[self.pos..];
            let n = left.len().min(buf.len()).min(2);
            buf[..n].copy_from_slice(&left[..n]);
            self.pos += n;
            Ok(n)
        }
    }
    impl io::BufRead for Interrupting {
        fn fill_buf(&mut self) -> io::Result<&[u8]> {
            Ok(&self.data[self.pos..])
        }
        fn consume(&mut self, amt: usize) {
            self.pos += amt;
        }
    }
    let raw = b"Content-Length: 10\r\n\r\n{\"id\":123}".to_vec();
    let mut input = Interrupting { data: raw, pos: 0, interrupted: false };
    let body = frame::read(&mut input).unwrap().unwrap();
    assert!(input.interrupted);
    assert_eq!(body, br#"{"id":123}"#);
    assert!(frame::read(&mut input).unwrap().is_none());

    let short = b"Content-Length: 10\r\n\r\n{\"id\":1".to_vec();
    let mut truncated = Interrupting { data: short, pos: 0, interrupted: false };
    assert_eq!(frame::read(&mut truncated).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
}

#[test]
fn columns_count_utf_16_units() {
    let text = "a\r\né𝄞z\n";
    let lines = Lines::new(text);
    let z = text.find('z').unwrap();
    assert_eq!(lines.place(text, z), (1, 3));
    assert_eq!(lines.offset(text, 1, 3), z);
    assert_eq!(lines.line(text, 0), "a");
    // Both bytes of CRLF are at the end of the same line.
    assert_eq!(lines.place(text, 2), (0, 1));
    // Past the end of a line, and of the file.
    assert_eq!(lines.offset(text, 0, 99), 1);
    assert_eq!(lines.offset(text, 99, 0), text.len());
}

#[test]
fn line_endings_keep_comments_and_positions_on_the_same_line() {
    let text = "// heading\rfn f() {}\r\né𝄞z\n\r";
    let lines = Lines::new(text);
    let z = text.find('z').unwrap();
    assert_eq!(lines.place(text, z), (2, 3));
    assert_eq!(lines.offset(text, 2, 3), z);
    assert_eq!(lines.line(text, 1), "fn f() {}");
    assert_eq!(lines.offset(text, 3, 1), text.len() - 1);
    assert_eq!(lines.place(text, text.len()), (4, 0));
    let source = "// old file\rstruct P {\r    a: u8,\r}\rfn f() { <|>P; }";
    let matches = found(&[("src/lib.rt", source)]);
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].code, "struct P {\n    a: u8,\n}");
}

#[test]
fn an_incomplete_escape_stops_at_the_end_of_its_line() {
    for end in ["\r", "\n", "\r\n"] {
        for start in ["'\\x", "'\\"] {
            let text = format!("{start}{end}struct P;");
            let lexed = lex(&text);
            let words: Vec<&str> = lexed.tokens.iter().filter(|t| t.kind == Kind::Word).map(|t| &text[t.start..t.end]).collect();
            assert_eq!(words, ["struct", "P"], "{text:?}");
        }
    }
}

#[test]
fn a_hover_counts_lines_separated_by_cr() {
    for fields in [38, 39] {
        let mut item = String::from("struct P {\r");
        for i in 0..fields {
            item.push_str(&format!("    field{i}: u8,\r"));
        }
        item.push('}');
        let text = format!("{item}\rfn f() {{ <|>P; }}");
        let matches = found(&[("src/lib.rt", &text)]);
        let wanted = if fields == 38 { item.replace('\r', "\n") } else { String::from("struct P") };
        assert_eq!(matches[0].code, wanted);
    }
}

#[test]
fn a_uri_and_its_path_give_each_other() {
    let round_trip = |path: &str, uri: &str| {
        assert_eq!(uri_of(Path::new(path)).unwrap(), uri);
        assert_eq!(path_of(uri).unwrap(), Path::new(path));
    };
    if cfg!(windows) {
        round_trip(r"C:\a b\ü%.rt", "file:///C:/a%20b/%C3%BC%25.rt");
        assert_eq!(path_of("file://localhost/C:/a/./b/../c").unwrap(), Path::new(r"C:\a\c"));
    } else {
        round_trip("/a b/ü%.rt", "file:///a%20b/%C3%BC%25.rt");
        round_trip(r"/C:/a\b.rt", "file:///C%3A/a%5Cb.rt");
        assert_eq!(path_of("file://localhost/a/./b/../c").unwrap(), Path::new("/a/c"));
    }
    for bad in ["http://a/b", "file://host/a", "file:///%2", "file:///%+1", "file:///%FF", "untitled:1"] {
        assert_eq!(path_of(bad), None, "{bad}");
    }
}

#[cfg(windows)]
#[test]
fn a_drive_uri_always_names_an_absolute_path() {
    for uri in ["file:///D:/foo/bar.rt", "file:///d%3A/foo/bar.rt"] {
        let path = path_of(uri).unwrap();
        assert!(path.is_absolute(), "{path:?}");
        assert_eq!(path, Path::new(r"D:\foo\bar.rt"));
    }
    assert_eq!(path_of("file:///C:/").unwrap(), Path::new(r"C:\"));
    for bad in ["file:///foo", "file:///C:foo", "file:///1:/foo", "file:///C:/D:/foo"] {
        assert_eq!(path_of(bad), None, "{bad}");
    }
}

#[cfg(windows)]
#[test]
fn a_drive_and_its_separators_are_visible_in_a_file_uri() {
    for path in [r"C:\foo\bar.rt", "C:/foo/bar.rt", r"\\?\C:\foo\bar.rt"] {
        assert_eq!(uri_of(Path::new(path)).unwrap(), "file:///C:/foo/bar.rt");
    }
    assert_eq!(uri_of(Path::new(r"C:foo")), None);
}

#[test]
fn word_characters_include_letters_digits_and_underscore() {
    for (c, word) in [
        ('a', true),
        ('7', true),
        ('_', true),
        ('é', true),
        ('٣', true),
        ('.', false),
        (' ', false),
        ('\u{301}', false),
        ('🦀', false),
    ] {
        assert_eq!(is_word(c), word, "character {c:?}");
    }
}

#[test]
fn no_name_is_read_in_a_string_or_a_comment() {
    let text = r##"a /* b /* c */ d */ "e \" f" r#"g " h"# '\'' 'i' 'j r#k 1.5 b"l" // m
        /// n
        1..o"##;
    let lexed = lex(text);
    let words: Vec<&str> = lexed.tokens.iter().filter(|t| t.kind == Kind::Word).map(|t| &text[t.start..t.end]).collect();
    assert_eq!(words, ["a", "k", "o"]);
    assert_eq!(lexed.docs.iter().map(|(_, line)| line.as_str()).collect::<Vec<_>>(), ["n"]);
    // What does not end reaches the end.
    for open in ["\"a", "/* a", "r#\"a\"", "'\\", "b'", "r#", "é\u{301}"] {
        assert!(lex(open).tokens.iter().all(|t| t.end <= open.len()), "{open}");
    }
}

#[test]
fn a_variable_is_the_closest_one_that_is_live() {
    for (text, line) in [
        ("fn f(x: u8) {\nlet x = <|>x;\n}", 1),
        ("fn f(x: u8) {\nlet x = 1;\n<|>x;\n}", 2),
        ("fn f(x: u8) {\n{ let x = 1; }\nx<|>;\n}", 1),
        ("fn f(x: u8) {\nif let Some(x) = x {\n}\n<|>x;\n}", 1),
        ("fn f(x: u8) {\nif let Some(x) = x {\n<|>x;\n}\n}", 2),
        ("fn f(x: u8) {\nif let Some(x) = x\n&& <|>x > 1 {}\n}", 2),
        ("fn f(x: u8) {\nfor x in <|>x {}\n}", 1),
        ("fn f(x: u8) {\nfor x in y {\n<|>x;\n}\n}", 2),
        ("fn f(x: u8) {\nmatch y {\nA { x } => {}\nB => <|>x,\n}\n}", 1),
        ("fn f(x: u8) {\nmatch y {\nA => { x }\nB => <|>x,\n}\n}", 1),
        ("fn f(x: u8) {\nmatch y {\nB => {}\nA { a: x } if x > 1 => <|>x,\n}\n}", 4),
        ("fn f(x: u8) {\nmatch y {\nA(x)\nif <|>x > 1 => 1,\n}\n}", 3),
        ("fn f(x: u8) {\ng(|x| 1,\n<|>x);\n}", 1),
        ("fn f(x: u8) {\ng(\n|x: B<C, D>| <|>x);\n}", 3),
        // The end of one closure's parameters is not the start of another.
        ("fn f(x: u8) {\ng(|y: B<C>| z,\n<|>x);\n}", 1),
        ("fn f(x: u8) {}\nfn g(\nx: u8) { <|>x }", 3),
        ("fn f() {\nlet (a, Point { x: b, .. }): C =\nd;\n<|>b }", 2),
        // The name itself.
        ("fn f(x: u8) {\nlet <|>x = 1;\n}", 2),
        // The braces of a contract are not the body, and it can name parameters.
        ("fn f(x: u8)\nrequires { a }\nensures* same { b }\n{\n<|>x }", 1),
        ("fn f(x: u8)\nrequires { a }\nghost g: { b } = { <|>x.now }\nspec { c }\n{}", 1),
        ("fn f(x: u8) {\nprove! { let x = 1 in x };\n<|>x }", 1),
        ("fn f(spec: u8) {\nmatch spec {\nx => <|>x }}", 3),
    ] {
        assert_eq!(line_of(text), line, "{text}");
    }
}

#[test]
fn a_type_parameter_is_local_to_its_item() {
    for (text, line) in [
        ("fn id<T>(x: <|>T) -> T { x }", 1),
        ("struct Wrap<T> {\nvalue: <|>T }", 1),
        ("enum Either<L, R> {\nRight(<|>R) }", 1),
        ("type List<T> = Vec<<|>T>;", 1),
        ("trait Read<T> {\nfn read(&self) -> <|>T; }", 1),
        ("impl<T> Wrap<<|>T> {}", 1),
        ("impl<T> Wrap<T> {\nfn f<U>(&self, x: U) -> &<|>T { &self.value } }", 1),
        ("impl<T> Wrap<T> {\nfn f<U>(&self, x: U)\nwhere T: Copy, <|>U: Clone {} }", 2),
        ("impl<T> Wrap<T> {\nfn f<T>(&self) -> <|>T {} }", 2),
        ("fn f<T: Trait>() {\n<|>T::run(); }", 1),
        ("fn f<t>() {\nlet t = 0;\n<|>t; }", 2),
        ("fn f<'a, T: Map<A, B>, const N: usize,\nU: Fn(T) -> T, V>(v: <|>V) {}", 2),
        ("struct B;\nfn f<T: Map<A, B>>(x: <|>B) {}", 1),
        ("struct T;\nfn f<T>(x: crate::<|>T) {}", 1),
        ("struct T;\nfn f<T>() {}\nfn g(x: <|>T) {}", 1),
        ("struct T;\nfn f<\nT>(x: <|>T) -> T { x }", 3),
    ] {
        assert_eq!(line_of(text), line, "{text}");
    }
}

#[test]
fn a_type_parameter_and_a_struct_do_not_share_edits() {
    let text = "pub struct T;\npub fn id<T>(arg: <|>T) -> T { arg }";
    let files = [("lib.rt", text)];
    assert_eq!(used(&files), ["lib.rt:2!", "lib.rt:2", "lib.rt:2"]);
    assert!(renamed(&files, "Other").is_err());
    let item = "pub struct <|>T;\npub fn id<T>(arg: T) -> T { arg }";
    assert_eq!(used(&[("lib.rt", item)]), ["lib.rt:1!"]);
    // The last T is a value, even though the type parameter is in scope.
    let value = "pub struct <|>T;\npub fn make<T>() -> crate::T { T }";
    assert!(renamed(&[("lib.rt", value)], "Other").is_err());
    assert!(renamed(&[("lib.rt", "fn f<t>(<|>t: t) -> t { t }")], "other").is_err());
}

#[test]
fn a_name_of_antt_is_not_taken_for_one_of_the_program() {
    for text in [
        "fn f(x: u8) requires { <|>x-new } {}",
        "fn f(x: u8) requires { specs.<|>x } {}",
        "fn x() {} fn f() requires { <|>x } {}",
        "fn x() {} ghost { from A use <|>x };",
        "fn x() {} macro_rules! m { ($<|>x:expr) => {} }",
    ] {
        assert_eq!(found(&[("src/lib.rt", text)]), [], "{text}");
    }
}

/// The lines, from 1, of each place that the cursor's name has, with `!` at a declaration.
fn used(files: &[(&str, &str)]) -> Vec<String> {
    at_cursor(files, |workspace, path, offset| {
        let line = |workspace: &mut Workspace, path: &Path, at| {
            let source = workspace.source(path).unwrap();
            source.lines.place(&source.text, at).0 + 1
        };
        let uses = references(workspace, path, offset, &mut crate::check::Methods::default());
        let shown = uses.iter().map(|u| {
            let name = u.path.strip_prefix(&workspace.root).unwrap().display().to_string();
            format!("{name}:{}{}", line(workspace, &u.path, u.at.start), if u.is_declaration { "!" } else { "" })
        });
        shown.collect()
    })
}

#[test]
fn references_are_the_places_that_mean_the_same() {
    let text = "fn f(<|>x: u8)\nensures { x }\n{\nx;\nlet x = x + 1;\nx; }\nfn g(x: u8) { x; }";
    assert_eq!(used(&[("src/lib.rt", text)]), ["src/lib.rt:1!", "src/lib.rt:2", "src/lib.rt:4", "src/lib.rt:5"]);
    let files = [
        ("a/src/lib.rt", "mod part;\nuse part::{\n<|>go, stay};\nfn f() { go(); \"go\"; }\n// go"),
        ("a/src/part.rt", "pub fn go() {}\nfn stay() { go(); }\nmod other { fn f(go: u8) {\ngo; } }"),
        ("b/src/lib.rt", "fn f() {\ngo(); }"),
        ("c/src/lib.rt", "fn go() {\ngo(); }"),
    ];
    let all = ["a/src/lib.rt:3", "a/src/lib.rt:4", "a/src/part.rt:1!", "a/src/part.rt:2", "b/src/lib.rt:2"];
    assert_eq!(used(&files), all);
    // What is not public is looked for in its crate only.
    let mut private = files;
    private[1].1 = "pub(crate) fn go() {}\nfn stay() { go(); }";
    assert_eq!(used(&private), all[..4]);
    let own = "struct P;\nimpl P {\nfn new() -> <|>Self { P }\n}";
    assert_eq!(used(&[("src/lib.rt", own)]), ["src/lib.rt:1!", "src/lib.rt:2", "src/lib.rt:3"]);
}

/// The files after the cursor's name is changed to `new`, or why it is not.
fn renamed(files: &[(&str, &str)], new: &str) -> Result<Vec<String>, String> {
    at_cursor(files, |workspace, path, offset| {
        let edits = rename(workspace, path, offset, Some(new))?;
        let mut texts = Vec::new();
        for (path, _) in files.iter().filter(|(path, _)| !path.ends_with(".antt")) {
            let path = workspace.root.join(path);
            let mut text = workspace.source(&path).unwrap().text.clone();
            for at in edits.iter().filter(|(of, _)| *of == path).flat_map(|(_, places)| places.iter().rev()) {
                text.replace_range(at.clone(), new);
            }
            texts.push(text);
        }
        Ok(texts)
    })
}

#[test]
fn a_rename_changes_each_place_and_no_other() {
    for (old, new) in [
        ("fn f(<|>x: u8) requires { x.now } { x; let x = x; x }", "fn f(n: u8) requires { n.now } { n; let x = n; x }"),
        ("fn f(x: u8) { P { x: <|>x }; a.x; x::y; }", "fn f(n: u8) { P { x: n }; a.x; x::y; }"),
        ("fn f(<|>b: u8) { b == b'b' && b != b'\\''; b }", "fn f(n: u8) { n == b'b' && n != b'\\''; n }"),
        // None of these strings prints the variable.
        ("fn f(<|>x: u8) { p!(\"x {y:?} x$ {:ax$} {y:x} {xy}\", x); }", "fn f(n: u8) { p!(\"x {y:?} x$ {:ax$} {y:x} {xy}\", n); }"),
        ("struct <|>P; use std::a::{P as Q}; fn f(p: std::a::P) { P; }", "struct n; use std::a::{P as Q}; fn f(p: std::a::P) { n; }"),
        ("struct P; impl P { fn <|>go() { std::a::P::go(); P::go(); } }", "struct P; impl P { fn n() { std::a::P::go(); P::n(); } }"),
        ("mod std { pub fn <|>go() {} } fn f() { std::go(); }", "mod std { pub fn n() {} } fn f() { std::n(); }"),
        ("struct <|>P { x: u8 } impl P { fn f(p: P) -> P { P { x: 1 } } }", "struct n { x: u8 } impl n { fn f(p: n) -> n { n { x: 1 } } }"),
        ("struct P { <|>x: u8 } impl P { fn f(&self, x: u8) { self.x; P { x: x } } }", "struct P { n: u8 } impl P { fn f(&self, x: u8) { self.n; P { n: x } } }"),
        ("enum E { <|>A, B } fn f() { E::A; B; }", "enum E { n, B } fn f() { E::n; B; }"),
        ("struct P; impl P { fn <|>go(&self) { self.go(); P::go(&P); go(); } }", "struct P; impl P { fn n(&self) { self.n(); P::n(&P); go(); } }"),
        ("macro_rules! <|>m { () => {} } fn m() { m!(); m(); }", "macro_rules! n { () => {} } fn m() { n!(); m(); }"),
    ] {
        assert_eq!(renamed(&[("src/lib.rt", old)], "n").as_deref(), Ok([new.to_owned()].as_slice()), "{old}");
    }
    let files = [("src/lib.rt", "mod part; use part::{<|>go}; fn f() { go(); part::go(); }"), ("src/part.rt", "pub fn go() {}")];
    let new = ["mod part; use part::{n}; fn f() { n(); part::n(); }", "pub fn n() {}"];
    assert_eq!(renamed(&files, "n").unwrap(), new);
}

#[test]
fn a_rename_in_a_file_that_is_not_read_whole_is_refused() {
    // The macro's words use up what may be spent on looking ahead, and from there on no variable is known:
    // the parameter of `g` would keep its name, and its use would not.
    let after = "fn target() {}\nfn g(_: u8, target: u8) -> u8 { target }\nfn h(own: u8) -> u8 { own }\n";
    let text = format!("m! {{ {} }}\n{after}", "let ".repeat(2_000));
    // (deeper than the items of a file are read)
    let deep = format!("{}{}\n{after}", "mod a { ".repeat(40), "} ".repeat(40));
    for text in [text, deep] {
        for (asked, name) in [("fn target", "target"), ("fn h(own", "own")] {
            let at = text.find(asked).unwrap() + asked.len() - name.len();
            let asked = format!("{}<|>{}", &text[..at], &text[at..]);
            let error = renamed(&[("src/lib.rt", &asked)], "n").expect_err(name);
            // (a variable that was not read is not known at all)
            let unread = name == "own" && error.contains("is not declared in this workspace");
            assert!(unread || error.contains("too intricate to be read whole"), "{error}");
        }
    }
    // A file without the name takes no part.
    let other = format!("m! {{ {} }}", "let ".repeat(2_000));
    let files = [("src/lib.rt", "mod a;\nfn <|>target() {}"), ("src/a.rt", other.as_str())];
    assert!(renamed(&files, "n").is_ok());
}

#[test]
fn a_rename_that_is_not_sure_is_refused() {
    for (text, why) in [
        ("fn f(<|>x: u8) { let n = 1; x }", "already used"),
        ("fn <|>f() { let n = 1; }", "already used"),
        ("fn f(<|>x: u8) { P { x } }", "a field's name"),
        ("struct P { <|>x: u8 } fn f(p: P) { let P { x } = p; }", "a field's name"),
        ("struct P { <|>x: u8 } fn f(p: P) { p.x; }", "only the types"),
        ("fn f(<|>x: u8) { p!(\"{x:?}\"); }", "a string"),
        ("const <|>X: u8 = 1; fn f() { p!(\"{X}\"); }", "a string"),
        ("fn f(<|>x: u8) { p!(\"{x }\"); }", "a string"),
        ("fn f(<|>x: u8) { p!(\"{:x$}\", 1); }", "a string"),
        ("fn f(<|>x: u8) { p!(\"{0:>2$.x$}\", 1); }", "a string"),
        ("fn f(<|>x: u8) { p!(\"{a:0x$}\"); }", "a string"),
        ("fn f() { match a { A(<|>x) | B(x) => x } }", "a second pattern"),
        ("fn f(<|>x: u8) ensures { (x : Nat) } {}", "of its own"),
        ("fn f(<|>x: u8) ensures { x-new } {}", "a contract"),
        ("fn <|>go() {} fn f() ensures { go } {}", "a contract"),
        ("fn <|>go() {} #[a(go)] fn f() {}", "an attribute"),
        ("trait T { fn <|>go(); }", "a trait"),
        ("impl T for P { fn <|>go() {} }", "a trait"),
        ("impl T for () { fn <|>go() {} }", "a trait"),
        ("struct P; impl P { fn <|>go() {} } m! { a(go) }", "not clear"),
        ("fn <|>tt() {} macro_rules! m { ($a:tt) => {} }", "a macro"),
        ("fn <|>go() {} mod a { fn go() {} } fn f() { go(); }", "may mean something else"),
        ("fn go() {} mod a { fn go() {} } fn f() { <|>go(); }", "2 places"),
        ("struct P; impl P { fn <|>go() {} } type Q = P; fn f() { Q::go(); }", "not clear"),
        ("<|>go();", "not declared"),
        ("<|>fn f() {}", "word of the language"),
        ("use a::go as <|>x;", "not a name of the program"),
    ] {
        let error = renamed(&[("src/lib.rt", text)], "n").expect_err(text);
        assert!(error.contains(why), "{text}: {error}");
    }
    for new in ["", "_", "1a", "a b", "a-b", "fn", "Self", "try", "yield"] {
        assert!(renamed(&[("src/lib.rt", "fn <|>f() {}")], new).unwrap_err().contains("can't be a name"), "{new}");
    }

    let go = ("a/src/part.rt", "pub fn <|>go() {}");
    for (path, text, why) in [
        ("a/src/lib.rt", "fn f() {\ngo(); }", "a/src/lib.rt:2 it may mean something else"),
        ("a/src/lib.rt", "fn f() { b::go(); }", "not clear"),
        ("b/src/lib.rt", "fn f() { go(); }", "another crate"),
        ("a/src/part/go.rt", "fn f() { part::go(); let n = 1; }", "already used"),
        ("a/specs/Lib.antt", "a = go-always", "a/specs/Lib.antt:1 a proof or spec has it"),
        ("a/specs/Lib.antt", "a = Go", "a proof or spec has it"),
    ] {
        let lib = ("a/src/lib.rt", "mod part;");
        let error = renamed(&[go, lib, (path, text)], "n").expect_err(text);
        assert!(error.contains(why), "{text}: {error}");
    }
    let proof = |text| renamed(&[("src/lib.rt", "fn f(<|>x: u8) {}"), ("specs/Lib.antt", text)], "n");
    assert!(proof("a = known.x").unwrap_err().contains("a proof or spec"));
    assert_eq!(proof("a = x + go_x").unwrap(), ["fn f(n: u8) {}"]);
    // A file of another crate can't stop it.
    let files = [("a/src/lib.rt", "fn <|>go() {}"), ("b/specs/Lib.antt", "go"), ("b/src/lib.rt", "")];
    assert_eq!(renamed(&files, "n").unwrap()[0], "fn n() {}");
}

#[test]
fn symbol_positions_count_utf16_across_a_long_line_and_an_impl() {
    let prefix = "fn f() {} /*𝄞*/ ".repeat(512);
    let text = format!("{prefix}impl\r\n    P {{ /*𝄞*/ fn test() {{}} }}");
    let all = symbols(&Source::new(text));
    let last = all.last().unwrap();
    assert_eq!(last.at, [0, prefix.encode_utf16().count()]..[1, 5]);
    assert_eq!(last.inside[0].at, [1, 18]..[1, 22]);
}

#[test]
fn symbols_are_inside_what_declares_them() {
    fn shown(symbols: &[Symbol]) -> String {
        let each = symbols.iter().map(|s| if s.inside.is_empty() { s.name.clone() } else { format!("{}({})", s.name, shown(&s.inside)) });
        each.collect::<Vec<_>>().join(" ")
    }
    let text = "#[a]\npub struct P {\nx: u8,\nghost g: { b },\ny: u8 }\nimpl<T>\n  Go for P {\nfn go() ensures { a } { fn deep() {} } }\n\
                enum E { A { z: u8 }, B }\nmod m { const C: u8 = 1; }\nmod far;\nfn last() {}";
    let source = Source::new(text.to_owned());
    let all = symbols(&source);
    assert_eq!(shown(&all), "P(x y) impl<T> Go for P(go(deep)) E(A(z) B) m(C) far last");
    assert_eq!(&text[all[0].whole.clone()], &text[..text.find("\nimpl").unwrap()]);
    assert!(all[1].inside[0].is_method && !all[1].inside[0].inside[0].is_method);
}

#[test]
fn an_item_is_found_by_how_it_is_named() {
    let text = "struct Point {\nx: Map<u8, u8>,\npub(crate) y: u8,\n}\n\
                impl Point {\nfn new() -> Self { Self::zero() }\nfn zero() {}\n}\n\
                impl<T> Shape<T> for Circle<T> {\nfn new() {}\nfn area(&self) { self.x; }\n}\n\
                enum Side {\n#[a] Left(u8),\nRight { far: u8 },\n}\n\
                macro_rules! point {\n() => {} }\nmod inner {\npub const unsafe fn deep() {}\n}\n";
    for (code, line) in [
        ("Point::<|>new()", 6),
        ("Circle::<|>new()", 10),
        ("<|>Point::new()", 1),
        ("a.<|>y", 3),
        ("a.b().<|>x", 2),
        ("a.<|>area()", 11),
        ("Side::<|>Right", 15),
        ("<|>Left(1)", 14),
        ("Point { <|>x: 1 }", 2),
        ("Side::Right { <|>far: 1 }", 15),
        ("<|>point!()", 17),
        ("inner::<|>deep()", 20),
        ("inner<|>::deep()", 19),
    ] {
        assert_eq!(line_of(&format!("{text}fn main() {{ {code}; }}")), line, "{code}");
    }
    // Nothing here says what these are.
    for code in ["Vec::<|>new()", "Vec::<Point>::<|>new()", "<|>area()", "a.<|>Right", "<|>1", "Point::<|>y", "\"<|>Point\""] {
        let text = format!("{text}fn main() {{ {code}; }}");
        assert_eq!(found(&[("src/lib.rt", &text)]), [], "{code}");
    }
    assert_eq!(line_of(&text.replace("Self::zero", "Self::<|>zero")), 7);
    assert_eq!(line_of(&text.replace("-> Self", "-> <|>Self")), 1);
}

#[test]
fn an_import_alias_leads_to_the_original_declaration() {
    let part = "/// A point.\npub struct Point;\npub fn run(p: Point) {}\npub mod inner { pub fn read() {} }";
    let other = "pub struct P; pub fn call() {} pub mod named { pub fn read() {} }
        pub struct Point; pub mod inner { pub fn read() {} }";
    for imports in [
        "use a::Point as P; use a::run as call; use a::inner as named;",
        "use a::{Point as P, run as call, inner as named};",
    ] {
        for (code, target) in [
            ("fn f(p: <|>P) {}", "pub struct Point"),
            ("fn f(p: P) { <|>call(p); }", "pub fn run(p: Point)"),
            ("fn f() { <|>named::read(); }", "pub mod inner"),
            ("fn f() { named::<|>read(); }", "pub fn read()"),
        ] {
            let text = format!("mod a; mod other; {imports} {code}");
            let files = [("lib.rt", text.as_str()), ("a.rt", part), ("other.rt", other)];
            let places = found(&files);
            let [one] = places.as_slice() else { panic!("{text}: {places:?}") };
            assert!(one.path.ends_with("a.rt"), "{text}: {one:?}");
            assert_eq!(one.code, target, "{text}");
            if code.contains("<|>P") {
                assert_eq!(one.docs, "A point.");
            }
        }
    }
}

#[test]
fn an_import_alias_stays_in_its_scope() {
    for (text, line) in [
        ("mod a { pub struct B; }\nuse a::B as <|>C;", 1),
        ("mod a { pub fn run() {} }\nuse a::{self as b};\nfn f() { <|>b::run(); }", 1),
        ("mod a { pub struct B; }\nfn f() { use a::B as C;\nlet x: <|>C; }", 1),
        ("struct C;\nfn f() { use a::B as C; }\nfn g(x: <|>C) {}", 1),
        ("mod a { pub fn run() {} }\nuse a::run as call;\nfn f(call: u8) { <|>call }", 3),
        ("mod a { pub struct B; }\nuse a::B as C;\nmod b { pub struct C; }\nfn f(x: b::<|>C) {}", 3),
    ] {
        assert_eq!(line_of(text), line, "{text}");
    }
    assert!(found(&[("lib.rt", "mod a { pub fn run() {} } use a::run as <|>_;")]).is_empty());
    assert!(found(&[("lib.rt", "mod a { pub struct B; } use a::B as C; mod b { fn f(x: <|>C) {} }")]).is_empty());
    assert!(found(&[("lib.rt", "mod other { pub struct C; } use missing::B as C; fn f(x: <|>C) {}")]).is_empty());
    assert!(found(&[("lib.rt", "mod a { pub fn run() {} } use a as T; fn f<T>() { T::<|>run(); }")]).is_empty());
    assert!(found(&[("lib.rt", "mod io { pub fn read() {} } use std::io as other; fn f() { other::<|>read(); }")]).is_empty());
    let files = [("lib.rt", "mod a { pub struct B; }\nuse a::B as C;\nfn f(x: <|>C) {}")];
    assert_eq!(used(&files), ["lib.rt:2!", "lib.rt:3"]);
    assert!(renamed(&files, "Other").is_err());
    let call = "mod a { pub fn run() {} }\nuse a as b;\nfn f() { b::<|>run(); }";
    assert!(renamed(&[("lib.rt", call)], "other").is_err());
}

#[test]
fn a_local_rename_cannot_change_an_imported_type() {
    let part = "mod a { pub struct B {} }";
    for (outer, inner) in [("", "use a::B as c;"), ("use a::B as c;", "")] {
        let text = format!("{part} {outer} fn f(<|>c: u8) {{ {inner} let _: Option<c>; let _ = c; }}");
        assert!(renamed(&[("lib.rt", &text)], "n").is_err(), "{text}");
    }
}

#[test]
fn a_function_can_have_the_name_of_an_imported_type() {
    let head = "mod a { pub struct B {} }\nuse a::B as C;\nfn C() {}";
    assert_eq!(line_of(&format!("{head}\nfn f(_: &C) {{ <|>C(); }}")), 3);
    assert_eq!(line_of(&format!("{head}\nfn f() {{ let _ = (1, <|>C()); }}")), 3);
    assert_eq!(line_of(&format!("{head}\nfn f() {{ loop {{ break <|>C(); }} }}")), 3);
    assert_eq!(line_of(&format!("{head}\nstruct P {{ x: () }} fn f() {{ let _ = P {{ x: <|>C() }}; }}")), 3);
    let text = format!("{head}\nfn f(_: &<|>C) {{ C(); }}");
    assert_eq!(line_of(&text), 1);
    assert_eq!(used(&[("lib.rt", &text)]), ["lib.rt:2!", "lib.rt:4"]);
    // Replacing an external module with an inline one can leave its old file on disk.
    let places = found(&[("lib.rt", &text), ("a.rt", "pub struct B;")]);
    let [one] = places.as_slice() else { panic!("{places:?}") };
    assert!(one.path.ends_with("lib.rt"));
}

#[test]
fn a_local_item_hides_an_outer_import_only_in_its_block() {
    let head = "mod a { pub struct B; }\nuse a::B as C;";
    assert_eq!(line_of(&format!("{head}\nfn f() {{ struct C; let _: <|>C; }}")), 3);
    let text = format!("{head}\nfn f() {{ struct C; let _: C; }}\nfn g(_: &<|>C) {{}}");
    assert_eq!(line_of(&text), 1);
    assert_eq!(used(&[("lib.rt", &text)]), ["lib.rt:2!", "lib.rt:4"]);
}

#[test]
fn an_import_keeps_the_path_outside_each_group() {
    let part = "pub mod nested { pub struct Thing; }";
    for import in ["a::{nested::{Thing as T}}", "a::nested::{Thing as T}", "a::{nested::Thing as T}"] {
        let text = format!("mod a; mod other; use {import}; fn f(_: &<|>T) {{}}");
        let places = found(&[("lib.rt", &text), ("a.rt", part), ("other.rt", part)]);
        let [one] = places.as_slice() else { panic!("{text}: {places:?}") };
        assert!(one.path.ends_with("a.rt"));
    }
    let text = "mod a { pub mod nested { pub struct Thing; } }\nmod b { pub mod nested { pub struct Thing; } }
        use a::{nested::{Thing as T}}; fn f(_: &<|>T) {}";
    assert_eq!(line_of(text), 1);
    let text = "mod a; mod b; use a::{nested::{Thing as T}}; fn f(_: &<|>T) {}";
    let parts = [("lib.rt", text), ("a/nested.rt", "pub struct Thing;"), ("b/nested.rt", "pub struct Thing;")];
    let places = found(&parts);
    let [one] = places.as_slice() else { panic!("{places:?}") };
    assert!(one.path.ends_with("a/nested.rt"));
}

#[test]
fn an_imported_type_can_have_an_impl_in_another_file() {
    let text = "mod a; mod b; use a::P as P; impl P { fn extra() {} } fn f() { P::<|>extra(); }";
    let other = "pub struct P; impl P { pub fn extra() {} }";
    let places = found(&[("lib.rt", text), ("a.rt", "pub struct P;"), ("b.rt", other)]);
    let [one] = places.as_slice() else { panic!("{places:?}") };
    assert!(one.path.ends_with("lib.rt"));
}

#[test]
fn an_impl_can_name_the_type_by_its_import_alias() {
    let head = "mod a { pub struct P; impl P { pub fn orig() {} } }\nuse a::P as Q;\nimpl Q { fn make() {} }";
    assert_eq!(line_of(&format!("{head}\nfn f() {{ Q::<|>make(); }}")), 3);
    assert_eq!(line_of(&format!("{head}\nfn f() {{ Q::<|>orig(); }}")), 1);
    let text = "mod a; mod b; mod c; use a::P as Q; fn f() { Q::<|>make(); }";
    let other = "use crate::a::P as R; impl R { pub fn make() {} }";
    let unrelated = "pub struct P; use crate::c::P as R; impl R { pub fn make() {} }";
    let places = found(&[("lib.rt", text), ("a.rt", "pub struct P;"), ("b.rt", other), ("c.rt", unrelated)]);
    let [one] = places.as_slice() else { panic!("{places:?}") };
    assert!(one.path.ends_with("b.rt"));
}

#[test]
fn a_nested_block_has_imports_of_its_own() {
    let head = "mod x { pub struct Foo; }\nmod a { pub struct B; }\nuse x::Foo as C;";
    for block in ["if c", "loop", "let x ="] {
        for (code, line) in [
            ("{ use a::B as <|>C; };", 2),
            ("{ use a::B as C; let _: <|>C; };", 2),
            ("{ use a::B as C; }; let _: <|>C;", 1),
        ] {
            let text = format!("{head}\nfn f(c: bool) {{ {block} {code} }}");
            assert_eq!(line_of(&text), line, "{text}");
        }
    }
}

#[test]
fn an_import_starts_at_the_module_it_names() {
    let head = "struct P;\nmod a { pub struct P;\nmod b { pub struct P;";
    for (from, line) in [("crate", 1), ("super::super", 1), ("super", 2), ("self", 3), ("crate::a", 2)] {
        let text = format!("{head}\nuse {from}::P as Q; fn f(_: &<|>Q) {{}} }} }}");
        assert_eq!(line_of(&text), line, "{from}");
    }
    let text = "mod other { pub struct P; } use super::P as Q; fn f(_: &<|>Q) {}";
    let files = [("a/b.rt", text), ("a/mod.rt", "pub struct P;"), ("lib.rt", "mod a; pub struct P;")];
    let places = found(&files);
    let [one] = places.as_slice() else { panic!("{places:?}") };
    assert!(one.path.ends_with("a/mod.rt"));
}

#[test]
fn a_module_in_a_function_does_not_hide_a_module_file() {
    let text = "mod a; fn f() { mod a { pub struct B; } } use a::B as C; fn g(_: &<|>C) {}";
    let places = found(&[("lib.rt", text), ("a.rt", "pub struct B;")]);
    let [one] = places.as_slice() else { panic!("{places:?}") };
    assert!(one.path.ends_with("a.rt"));
}

#[test]
fn a_member_belongs_to_the_innermost_impl() {
    let text = "mod a { pub struct P; } use a::P as P;\nstruct Outer;
        impl Outer { fn f() { impl P { fn make() {} } } }
        fn g() { P::<|>make(); }";
    assert_eq!(line_of(text), 3);
}

#[test]
fn repeated_references_through_an_alias_stay_with_its_import() {
    let text = "mod a; mod b;
        use a::P as C;
        fn f() { C::<|>read(); C::read(); }
        fn g() { use b::P as C; C::read(); }";
    let part = "pub struct P; impl P { pub fn read() {} }";
    let files = [("lib.rt", text), ("a.rt", part), ("b.rt", part)];
    assert_eq!(used(&files), ["a.rt:1!", "lib.rt:3", "lib.rt:3"]);
}

#[test]
fn a_value_item_can_be_used_without_calling_it() {
    for value in ["fn C() {}", "const C: u8 = 1;", "static C: u8 = 1;"] {
        let head = format!("mod a {{ pub struct B {{}} }}\nuse a::B as C;\n{value}");
        assert_eq!(line_of(&format!("{head}\nfn f() {{ let handler = <|>C; }}")), 3);
        assert_eq!(line_of(&format!("{head}\nfn f() {{ pass(<|>C); }}")), 3);
        assert_eq!(line_of(&format!("{head}\nfn f() {{ let _ = <|>C {{}}; }}")), 1);
        assert_eq!(line_of(&format!("{head}\nfn f() {{ let _ = <|>C::make(); }}")), 1);
        assert_eq!(line_of(&format!("{head}\ntype T = <|>C;")), 1);
        let text = format!("{head}\nfn f(_: &<|>C) {{ let handler = C; }}");
        assert_eq!(used(&[("lib.rt", &text)]), ["lib.rt:2!", "lib.rt:4"]);
    }
}

#[test]
fn a_raw_identifier_does_not_start_an_import() {
    assert_eq!(line_of("fn r#use() {\n let x = 1;\n <|>x; }"), 2);
}

#[test]
fn a_parameter_can_share_the_name_of_an_imported_type() {
    let head = "mod a { pub struct Record {} }\nuse a::Record as C;";
    let text = format!("{head}\nfn f(<|>C: u8) {{\n C; }}");
    let files = [("lib.rt", text.as_str())];
    assert_eq!(used(&files), ["lib.rt:3!", "lib.rt:4"]);
    assert_eq!(renamed(&files, "n").unwrap(), [format!("{head}\nfn f(n: u8) {{\n n; }}")]);
    let later = "mod a; fn f(C: u8) { let n = <|>C; } use a::Record as C;";
    let result = renamed(&[("lib.rt", later), ("a.rt", "pub struct Record {}")], "value").unwrap();
    assert_eq!(result[0], "mod a; fn f(value: u8) { let n = value; } use a::Record as C;");
    let text = format!("{head}\nfn f(C: u8) {{ let _: (C,); <|>C; }}");
    assert_eq!(line_of(&text), 3);
    assert!(renamed(&[("lib.rt", &text)], "n").is_err());
    let text = format!("{head}\nfn f(C: u8) {{ let _: (<|>C,); C; }}");
    assert_eq!(line_of(&text), 1);
    let text = format!("{head}\nfn f(<|>C: u8) {{ let _ = C {{}}; C; }}");
    assert!(renamed(&[("lib.rt", &text)], "n").is_err());
    let text = format!("{head}\nfn f(<|>C: u8) {{ C; #[allow(C)] fn inner() {{}} }}");
    assert!(renamed(&[("lib.rt", &text)], "n").is_err());
    let pattern = "mod a { pub const N: u8 = 1; } use a::N as C; fn f(<|>C: u8) { C; }";
    assert!(renamed(&[("lib.rt", pattern)], "n").is_err());
}

#[test]
fn a_variable_hides_an_import_in_expressions() {
    let head = "mod a { pub mod inner {} }\nuse a::inner as cfg;";
    for expr in [
        "if <|>cfg.x == 1 {}", "if <|>cfg {}", "match <|>cfg.x { _ => () }", "1 + <|>cfg", "2 * <|>cfg", "*<|>cfg",
        "g(1, <|>cfg)", "g(&<|>cfg)", "m!(<|>cfg)", "!<|>cfg.x", "g(1, <|>cfg?)", "a[<|>cfg]", "(<|>cfg, 0)",
        "P { x: 1, <|>cfg, y: 2 }", "P { ..<|>cfg }", "match x { _ => <|>cfg }",
    ] {
        assert_eq!(line_of(&format!("{head}\nfn f(cfg: B) {{\n {expr}; }}")), 3, "{expr}");
    }
    assert_eq!(line_of(&format!("{head}\nfn f() {{ let _ = |cfg: u8|\n <|>cfg + cfg; }}")), 3);
    assert_eq!(line_of(&format!("{head}\nfn f(cfg: B) {{ if <|>cfg::enabled() {{}} }}")), 1);
}

#[test]
fn renaming_a_variable_leaves_the_import_alone() {
    let head = "mod a { pub mod inner {} }\nuse a::inner as cfg;";
    let text = format!("{head}\nfn f(cfg: u8) {{\n g(1, <|>cfg);\n g(&cfg); }}");
    let files = [("lib.rt", text.as_str())];
    assert_eq!(used(&files), ["lib.rt:3!", "lib.rt:4", "lib.rt:5"]);
    assert_eq!(renamed(&files, "n").unwrap(), [format!("{head}\nfn f(n: u8) {{\n g(1, n);\n g(&n); }}")]);
    let text = format!("{head}\nfn f(<|>cfg: u8) {{ let _ = P {{ x: 1, cfg }}; }}");
    assert!(renamed(&[("lib.rt", &text)], "n").is_err());
    let text = "mod inner; use inner as cfg; fn f(<|>cfg: u8) { g(1, cfg); }";
    let result = renamed(&[("lib.rt", text), ("inner.rt", "")], "n").unwrap();
    assert_eq!(result[0], "mod inner; use inner as cfg; fn f(n: u8) { g(1, n); }");

    let head = "mod a { pub struct Record {} }\nuse a::Record as cfg;";
    for ty in ["&<|>cfg", "(u8, <|>cfg)", "Result<u8, <|>cfg>", "[<|>cfg; 2]"] {
        assert_eq!(line_of(&format!("{head}\nfn f(cfg: u8) {{ let _: {ty}; }}")), 1, "{ty}");
    }
    let text = format!("{head}\nfn f(<|>cfg: u8) {{ m!(cfg); }}");
    assert!(renamed(&[("lib.rt", &text)], "n").is_err());
    let text = format!("{head}\nfn f(<|>cfg: u8) {{ g(h::<u8, cfg>()); }}");
    assert!(renamed(&[("lib.rt", &text)], "n").is_err());
}

#[test]
fn an_import_can_name_an_item_in_its_block() {
    let text = "fn f() {\n mod a { pub struct B; }\n use a::B as B; let _: <|>B; }";
    assert_eq!(line_of(text), 2);
    let text = "fn other() { mod a { pub struct B; } }\nfn f() { use a::B as B; let _: <|>B; }";
    assert!(found(&[("lib.rt", text)]).is_empty());
    let text = "mod a { pub struct B; }\nfn f() {\n mod a { pub struct B; }\n use a::B as C; let _: <|>C; }";
    assert_eq!(line_of(text), 3);
    assert_eq!(line_of(&text.replace("use a", "use crate::a")), 1);
    assert_eq!(line_of("fn f() {\n struct B;\n use B as C; let _: <|>C; }"), 2);
    let text = "fn f() { mod a { pub mod b { pub struct B; } } use a::missing::b::B as C; let _: <|>C; }";
    assert!(found(&[("lib.rt", text)]).is_empty());
    let text = "fn f() {\n mod a { pub struct B;\n fn g() { mod a { pub struct B; } } }
        use a::B as C; let _: <|>C; }";
    assert_eq!(line_of(text), 2);
}

#[test]
fn an_outer_alias_does_not_turn_a_constructor_into_a_parameter() {
    let text = "mod a { pub mod inner {} } use a::inner as C;\nmod m { pub struct C; }
        mod child { use super::m::C; fn f(<|>C: super::m::C) {} }";
    assert_eq!(line_of(text), 2);
    assert!(renamed(&[("lib.rt", text)], "new").is_err());
    for parent in ["mod child", "fn outer()"] {
        let text = format!("mod a {{ pub mod inner {{}} }} use a::inner as C;\n{parent} {{ struct C;\n fn f(<|>C: C) {{}} }}");
        let files = [("lib.rt", text.as_str())];
        assert_eq!(line_of(&text), 2);
        assert!(renamed(&files, "new").is_err());
    }
}

#[test]
fn the_value_of_a_field_or_an_argument_can_hide_an_import() {
    let head = "mod a { pub struct Record {} }\nuse a::Record as cfg;";
    for expr in [
        "let out: Vec<u8> = cfg", "g(1 < 2, cfg)", "g(a::N < 2, cfg)", "g(h::<u8>(), cfg)",
        "g(h::<u8>(1) < 2, cfg)", "let _ = &mut cfg", "P { x: cfg }",
    ] {
        let text = format!("{head}\nfn f(mut <|>cfg: B) {{\n {expr}; }}");
        let files = [("lib.rt", text.as_str())];
        assert_eq!(used(&files), ["lib.rt:3!", "lib.rt:4"], "{expr}");
        let after = expr.replace("cfg", "n");
        assert_eq!(renamed(&files, "n").unwrap(), [format!("{head}\nfn f(mut n: B) {{\n {after}; }}")]);
    }
    for item in [
        "let _: &mut <|>cfg", "struct P { x: <|>cfg }", "g(h::<u8, <|>cfg>())", "struct P<T = <|>cfg>(T)",
        "let _ = |x: u8, y: <|>cfg| x", "g(p as *const Result<u8, <|>cfg>)", "g(<Result<u8, <|>cfg>>::new())",
    ] {
        assert_eq!(line_of(&format!("{head}\nfn f(cfg: B) {{ {item}; }}")), 1, "{item}");
        let text = format!("{head}\nfn f(<|>cfg: B) {{ {}; }}", item.replace("<|>", ""));
        assert!(renamed(&[("lib.rt", &text)], "n").is_err(), "{item}");
    }
}

#[test]
fn a_closure_pattern_can_name_a_field_and_a_variable_at_once() {
    for text in [
        "struct P { <|>x: u8 } fn f() { let c = |P { x }: P| x; }",
        "struct P { x: u8 } fn f() { let c = |P { <|>x }: P| x; }",
        "struct P { x: u8 } fn f() { let c = |P { x }: P| <|>x; }",
    ] {
        let error = renamed(&[("lib.rt", text)], "yy").expect_err(text);
        assert!(error.contains("a field's name"), "{text}: {error}");
    }
}

#[test]
fn a_parameter_rename_leaves_types_in_closures_and_calls_alone() {
    let head = "mod a { pub struct Record {} }\nuse a::Record as cfg;\nstruct P {}";
    for expr in ["let _ = |x: u8, y: <|>cfg| x", "P { x: |a, b: <|>cfg| a }", "g(h::<dyn Trait<Item = <|>cfg>>())"] {
        let text = format!("{head}\nfn f(cfg: u8) -> P {{\n {expr}; P {{}} }}");
        assert_eq!(line_of(&text), 1, "{expr}");
        let text = text.replace("<|>", "").replace("f(cfg", "f(<|>cfg");
        let files = [("lib.rt", text.as_str())];
        assert_eq!(used(&files), ["lib.rt:4!"], "{expr}");
        assert!(renamed(&files, "n").is_err(), "{expr}");
    }
}

#[cfg(unix)]
#[test]
fn renaming_a_module_cannot_leave_its_file_behind_a_link() {
    let other = Folder::new(&[("other.rt", "pub fn go() {}")]);
    let text = "mod helpers; fn f() { helpers::go(); }";
    let mut editor = Editor::new(&[], &[("lib.rt", text)]);
    std::os::unix::fs::symlink(other.0.join("other.rt"), editor.folder.0.join("helpers.rt")).unwrap();
    let uri = editor.folder.uri("lib.rt");
    for (column, _) in text.match_indices("helpers") {
        let reply = ask_rename(&mut editor, &uri, column);
        assert!(reply.contains("-32803") && reply.contains("module with a file"), "{reply}");
    }
}

#[cfg(unix)]
#[test]
fn an_aliased_module_only_uses_text_in_the_workspace_or_editor() {
    let other = Folder::new(&[("a.rt", "/// on disk\npub fn go() {}")]);
    let text = "mod a; use a as local; fn f() { local::go(); }";
    let mut editor = Editor::new(&[], &[("lib.rt", text)]);
    std::os::unix::fs::symlink(other.0.join("a.rt"), editor.folder.0.join("a.rt")).unwrap();
    let uri = editor.folder.uri("lib.rt");
    let column = text.find("go").unwrap();
    let at = format!(r#"{{"textDocument":{{"uri":"{uri}"}},"position":{{"line":0,"character":{column}}}}}"#);
    for method in ["textDocument/hover", "textDocument/definition"] {
        assert!(editor.ask(method, &at).contains(r#""result":null"#), "{method}");
    }
    editor.open("a.rt", "/// unsaved\npub fn go() {}");
    assert!(editor.ask("textDocument/hover", &at).contains("unsaved"));
}

#[test]
fn a_crate_comes_before_the_rest_of_the_workspace() {
    let files = [
        ("a/src/lib.rt", "mod part;\nfn f() { part::<|>go(); }"),
        ("a/src/part.rt", "pub fn go() {}"),
        ("a/src/other.rt", "pub fn go() {}"),
        ("b/src/lib.rt", "pub fn go() {}\npub fn far() {}"),
        ("a/target/x.rs", "pub fn far() {}"),
    ];
    let paths = |text: &'static str| -> Vec<String> {
        let mut files = files;
        files[0].1 = text;
        let found = found(&files);
        found.iter().map(|f| f.path.components().rev().take(3).map(|c| c.as_os_str().to_str().unwrap()).collect::<Vec<_>>().join("<")).collect()
    };
    assert_eq!(paths("fn f() { part::<|>go(); }"), ["part.rt<src<a"]);
    assert_eq!(paths("fn f() { <|>go(); }"), ["other.rt<src<a", "part.rt<src<a"]);
    assert_eq!(paths("fn f() { <|>far(); }"), ["lib.rt<src<b"]);
    // A module is its file.
    assert_eq!(paths("mod <|>part;"), ["part.rt<src<a"]);
    assert_eq!(paths("mod part; fn f() { <|>part::go(); }"), ["part.rt<src<a"]);
    assert_eq!(paths("mod part; fn go() {} fn f() { <|>go(); }"), ["lib.rt<src<a"]);
}

#[test]
fn a_module_in_braces_is_a_folder_of_the_files_below_it() {
    for (first, inside) in [("src/lib.rt", "src/a/b/c.rt"), ("src/part.rt", "src/part/a/b/c.rt")] {
        let files = [(first, "mod a { mod b { mod <|>c; } }\nmod other {}"), (inside, ""), ("src/c.rt", ""), ("src/part/c.rt", "")];
        let found = at_cursor(&files, |workspace, path, offset| {
            let found = definitions(workspace, path, offset);
            found.iter().map(|f| f.path.strip_prefix(&workspace.root).unwrap().to_owned()).collect::<Vec<_>>()
        });
        assert_eq!(found, [Path::new(inside)], "{first}");
    }
    for (first, wanted) in [("src/lib.rt", "src/a/c.rs"), ("src/lib.rs", "src/lib.rs")] {
        let files = [(first, "#[path = \".\"]\nmod a { mod <|>c; }"), ("src/a/c.rs", ""), ("src/c.rs", "")];
        let found = at_cursor(&files, |workspace, path, offset| {
            let found = definitions(workspace, path, offset);
            found.iter().map(|f| f.path.strip_prefix(&workspace.root).unwrap().to_owned()).collect::<Vec<_>>()
        });
        assert_eq!(found, [Path::new(wanted)], "{first}");
    }
}

#[test]
fn hover_has_the_declaration_and_its_docs() {
    let text = "/// Not this.\nfn a() {}\n\n/// Adds.\n#[inline]\n/// Twice.\npub fn add(\n    x: u8,\n) -> u8 { <|>add(x) }";
    let found = found(&[("src/lib.rt", text)]);
    assert_eq!(found[0].code, "pub fn add(\n    x: u8,\n) -> u8");
    assert_eq!(found[0].docs, "Adds.\nTwice.");
    // The comma in `<>` does not end the field.
    let field = "struct P {\n    /// Both.\n    x: Map<u8, u8>,\n    y: u8,\n}\nfn f() { p.<|>x; }";
    let found = self::found(&[("src/lib.rt", field)]);
    assert_eq!((found[0].code.as_str(), found[0].docs.as_str()), ("x: Map<u8, u8>", "Both."));
    let nested = "mod m {\n    struct P {\n        x: u8,\n    }\n    fn f() { <|>P; }\n}";
    assert_eq!(self::found(&[("src/lib.rt", nested)])[0].code, "struct P {\n    x: u8,\n}");
}

#[test]
fn completion_offers_what_can_be_named_there() {
    let types = "struct Point { x: u8 }\nimpl Point { fn len(&self) {} }\nstruct Line { y: u8 }\nenum Side { Left }\n";
    let ask = |code: &str| offered(&[("src/lib.rt", &format!("{types}{code}"))]);
    assert_eq!(ask("fn f(p: Point) { let old = 1; <|> }"), ["old", "p", "Point", "Line", "Side", "f"]);
    assert_eq!(ask("fn f(p: Point) { p.<|> }"), ["x", "len", "y"]);
    assert_eq!(ask("fn f(p: Point) { p.l<|> }"), ["x", "len", "y"]);
    assert_eq!(ask("fn f() { Side::<|> }"), ["Left"]);
    assert_eq!(ask("impl Point { fn f(&self) { self.<|> } }"), ["x", "len", "f"]);
    assert_eq!(ask("impl Line { fn f() { Self::<|> } }"), ["f"]);
    assert_eq!(ask("fn f() { Vec::<|> }"), [""; 0]);
    for code in ["// a.<|>", "fn f() { \"a.<|>\" }", "/* <|> */"] {
        assert_eq!(ask(code), [""; 0], "{code}");
    }
}

/// The label at the cursor, with the parameter that it is in between `[ ]`.
fn call_at(files: &[(&str, &str)]) -> Option<String> {
    let Signature { label, parameters, active, .. } = at_cursor(files, signature)?;
    let Some(active) = parameters.get(active) else {
        return Some(label);
    };
    assert_eq!(label.matches(active.as_str()).count(), 1, "{label}");
    Some(label.replace(active.as_str(), &format!("[{active}]")))
}

#[test]
fn a_call_shows_its_parameters() {
    let text = "/// Adds.\nfn add(\n    a: Map<u8, u8>, // one\n    r#b: fn(u8, u8) -> u8,\n) -> u8\nrequires { a }\n{}\nfn none() {}\n";
    for (code, shown) in [
        ("add(<|>)", "fn add([a: Map<u8, u8>], r#b: fn(u8, u8) -> u8) -> u8"),
        ("add(1<|>, 2)", "fn add([a: Map<u8, u8>], r#b: fn(u8, u8) -> u8) -> u8"),
        ("add(1,<|> 2)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add::<u8, u8>(1, <|>", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        // Which commas are the call's own.
        ("add((1, 2), <|>)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add((1, <|>2), 3)", "fn add([a: Map<u8, u8>], r#b: fn(u8, u8) -> u8) -> u8"),
        ("add(|x, y| x, <|>)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add(&mut |x, y| x, <|>)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add(|x, <|>y| x)", "fn add([a: Map<u8, u8>], r#b: fn(u8, u8) -> u8) -> u8"),
        ("add(x | y, <|>)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add(x || y, <|>)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add(M::<A, B>::new(), <|>)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add(x < y, <|>z > 1)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add(x<y, <|>z>(1))", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add(M:: <A, B>::new(), <|>)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add(make::<A, <|>B>(), 2)", "fn add([a: Map<u8, u8>], r#b: fn(u8, u8) -> u8) -> u8"),
        ("add(make::<A, <|>", "fn add([a: Map<u8, u8>], r#b: fn(u8, u8) -> u8) -> u8"),
        ("add(<A as Tr<B, C>>::new(), <|>)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add(<Map<A, B>>::new(), <|>)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add(x as m::Map<A, B>, <|>)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add(|x| -> Map<A, B> { x }, <|>)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add(1 << 2, <|>3 >> 1)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add::<u8, Map<u8, u8>>(<|>)", "fn add([a: Map<u8, u8>], r#b: fn(u8, u8) -> u8) -> u8"),
        ("add(&|x, y| x, <|>)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("add(\", <|>\", 1)", "fn add([a: Map<u8, u8>], r#b: fn(u8, u8) -> u8) -> u8"),
        ("add(none(<|>), 2)", "fn none()"),
        ("add(none(), <|>)", "fn add(a: Map<u8, u8>, [r#b: fn(u8, u8) -> u8]) -> u8"),
        ("println!(\"{}\", add(<|>))", "fn add([a: Map<u8, u8>], r#b: fn(u8, u8) -> u8) -> u8"),
    ] {
        let text = format!("{text}fn main() {{ {code}; }}");
        assert_eq!(call_at(&[("src/lib.rt", &text)]).as_deref(), Some(shown), "{code}");
    }
    let text = format!("{text}fn main() {{ add(<|>) }}");
    assert_eq!(at_cursor(&[("src/lib.rt", &text)], signature).unwrap().docs, "Adds.");
    for code in [
        "add<|>(1)", "add(1)<|>", "add(1, 2, <|>)", "add(1\nlet x = <|>1", "add(make::<A, 1\nlet x = <|>1", "add({ <|> }, 1)", "(<|>1, 2)", "add(1)(<|>)", "other(<|>)",
        "add(other(<|>))", "if (<|>add) {}", "println!(<|>)", "add(println!(<|>), 1)", "mine!(add(<|>))", "macro_rules! m { () => { add(<|>) } }",
        "let add = 1; add(<|>)", "fn inner(<|>) {}", "fn inner<T>() -> (<|>T, T) {}", "match x { _ if add::<u8, u8>(1, 2) => (<|>1, 2) }", "std::add(<|>)", "x.add(<|>)", "#[add(<|>)] let x = 1", "prove! { add(<|>) }",
    ] {
        let text = text.replace("add(<|>) }", &format!("{code}; }}"));
        assert_eq!(call_at(&[("src/lib.rt", &text)]), None, "{code}");
    }
    // A macro of the crate's own can have the name of one that is known.
    for own in ["macro_rules! println { ($($t:tt)*) => {} }", "use other::{a, b as println};"] {
        let text = text.replace("add(<|>) }", "println!(add(<|>)) }");
        assert!(call_at(&[("src/lib.rt", &text)]).is_some());
        assert_eq!(call_at(&[("src/lib.rt", &text), ("src/own.rt", own)]), None, "{own}");
    }
}

#[test]
fn a_call_means_the_function_that_is_in_scope() {
    let other = ("src/geo.rt", "pub fn go(geo: u8) {} fn hidden(geo: u8) {} pub mod deep { pub fn go(deep: u8) {} pub fn up() { super::go(1) } }\n\
                                pub use self::deep::go as down;");
    for (text, shown) in [
        // The closest one, and none that a module hides.
        ("fn go(a: u8) {} fn f() { fn go(b: u8) {} go(<|>) }", Some("fn go([b: u8])")),
        ("fn go(a: u8) {} fn f() { fn go(b: u8) {} } fn g() { go(<|>) }", Some("fn go([a: u8])")),
        ("fn go(a: u8) {} mod m { fn f() { go(<|>) } }", None),
        ("fn go(a: u8) {} mod m { fn go(b: u8) {} } fn f() { m::go(<|>) }", Some("fn go([b: u8])")),
        ("fn go(a: u8) {} mod m { fn f() { super::go(<|>) } }", Some("fn go([a: u8])")),
        ("fn go(a: u8) {} mod m { use super::*; fn f() { go(<|>) } }", Some("fn go([a: u8])")),
        ("fn go(a: u8) {} mod m { mod n { use crate::*; fn f() { go(<|>) } } }", Some("fn go([a: u8])")),
        ("extern \"C\" { pub fn go(c: u8); } fn f() { go(<|>) }", Some("pub fn go([c: u8])")),
        // An import, also in a block, comes before what is around it.
        ("mod geo; use geo::go; fn f() { go(<|>) }", Some("pub fn go([geo: u8])")),
        ("mod geo; use crate::geo::{deep::{self, go as gone}, go}; fn f() { gone(<|>) }", Some("pub fn go([deep: u8])")),
        ("mod geo; use crate::geo::{deep::{self}, go}; fn f() { deep::go(<|>) }", Some("pub fn go([deep: u8])")),
        ("mod geo; fn go(a: u8) {} fn f() { use geo::go; go(<|>) }", Some("pub fn go([geo: u8])")),
        ("mod geo; fn go(a: u8) {} fn f() { use geo::*; go(<|>) }", Some("pub fn go([geo: u8])")),
        ("mod geo; fn f() { geo::deep::go(<|>) }", Some("pub fn go([deep: u8])")),
        ("mod geo; fn f() { geo::down(<|>) }", Some("pub fn go([deep: u8])")),
        ("mod geo; use geo::*; fn f() { hidden(<|>) }", None),
        ("mod geo; fn f() { go(<|>) }", None),
        // What is not read here could be another one.
        ("fn go(a: u8) {} fn f() { use std::fs::go; go(<|>) }", None),
        ("fn go(a: u8) {} fn f() { use std::fs::*; go(<|>) }", None),
        ("fn go(a: u8) {} fn f() { if x { fn go(b: u8) {} go(<|>) } }", None),
        ("mod geo; use geo::*; cfg_if! { if a { fn go(b: u8) {} } } fn f() { go(<|>) }", None),
        ("mod geo; use geo::*; cfg_if! { if a { use b::go; } } fn f() { go(<|>) }", None),
        ("fn go(a: u8) {} macro_rules! m { () => { use geo::*; } } fn f() { m!(); go(<|>) }", None),
        ("#[path = \"other.rt\"] mod geo; fn f() { geo::go(<|>) }", None),
        ("#[a] fn go(a: u8) {} #[b] fn go(b: u8) {} fn f() { go(<|>) }", None),
        ("#[a] fn go(a: u8) {} #[b] fn go(a: u8) {} fn f() { go(<|>) }", Some("fn go([a: u8])")),
        ("use go::go; fn f() { go(<|>) }", None),
        ("const go: fn(u8) = a; fn f() { go(<|>) }", None),
        ("struct go(u8); fn f() { go(<|>) }", None),
    ] {
        assert_eq!(call_at(&[("src/lib.rt", text), other]).as_deref(), shown, "{text}");
    }
    let sides = "enum Side { go(u8) } use Side::*; mod m { pub fn go(a: u8) {} } use m::*; fn f() { go(<|>) }";
    assert_eq!(call_at(&[("src/lib.rt", sides)]).as_deref(), Some("pub fn go([a: u8])"));

    // From a module's own file up, if it has one place in the crate.
    let part = ("src/part.rt", "fn f() { super::go(crate::go(<|>)) }");
    let lib = ("src/lib.rt", "mod part; fn go(lib: u8) {}");
    assert_eq!(call_at(&[part, lib]).as_deref(), Some("fn go([lib: u8])"));
    assert_eq!(call_at(&[part, lib, ("src/main.rt", "mod part; fn go(main: u8) {}")]), None);
    assert_eq!(call_at(&[part, ("src/lib.rt", "fn go(lib: u8) {}")]), None);
    // Beside a file outside the workspace, nothing is read.
    let files = [("a/lib.rt", "mod geo; fn f() { geo::go(<|>) }"), ("a/geo.rt", "pub fn go(a: u8) {}")];
    assert!(at_cursor(&files, signature).is_some());
    let outside = at_cursor(&files, |workspace, path, offset| {
        workspace.root.push("b");
        signature(workspace, path, offset)
    });
    assert_eq!(outside, None);
    assert_eq!(call_at(&[("src/part.rt", "fn go(a: u8) {} fn f() { crate::go(<|>) }"), ("src/lib.rt", "")]), None);
}

#[test]
fn a_method_is_the_one_of_the_type_that_is_written() {
    let types = "struct P; impl P { fn new(p: u8) {} fn len(&self, p: u8) { } fn own(self: Rc<Self>, p: u8) {} }\n\
                 struct Q<T>(T); impl<T> Q<T> { fn new(q: u8) {} fn len(&self, q: u8) {} }\n\
                 trait Tr { fn area(&self, tr: u8); fn twice(&self) { self.area(1) } }\n\
                 impl Tr for P { fn area(&self, p: u8) {} fn new(tr: u8) {} }\nimpl Tr for &P { fn odd(self, p: u8) {} }\n\
                 enum E { new(u8) } impl E { fn new(e: u8) {} }\ntype Alias = P;\n";
    for (code, shown) in [
        ("fn f() { P::new(<|>) }", Some("fn new([p: u8])")),
        ("fn f() { Q::new(<|>) }", Some("fn new([q: u8])")),
        ("fn f(x: P) { x.len(<|>) }", Some("fn len(&self, [p: u8])")),
        ("fn f(x: &'a mut Q<Map<u8, P>>) { x.len(<|>) }", Some("fn len(&self, [q: u8])")),
        ("fn f() { let x: crate::Q<u8> = y; x.len(<|>) }", Some("fn len(&self, [q: u8])")),
        ("fn f() { g(|x: P| x.len(<|>)) }", Some("fn len(&self, [p: u8])")),
        ("fn f() { g(&mut |x: P| x.len(<|>)) }", Some("fn len(&self, [p: u8])")),
        ("fn f() { g(&|x: P| x.len(<|>)) }", Some("fn len(&self, [p: u8])")),
        ("fn f() { P::len(<|>) }", Some("fn len([&self], p: u8)")),
        ("fn f(x: P) { x.area(<|>) }", Some("fn area(&self, [p: u8])")),
        ("fn f() { Tr::area(x, <|>) }", Some("fn area(&self, [tr: u8])")),
        ("impl P { fn f(&self) { self.len(<|>) } }", Some("fn len(&self, [p: u8])")),
        ("impl P { fn f() { Self::new(<|>) } }", Some("fn new([p: u8])")),
        ("mod m { struct P; impl P { fn new(m: u8) {} } fn f() { P::new(<|>) } }", Some("fn new([m: u8])")),
        ("mod m { struct P; impl P { fn new(m: u8) {} } fn f() { super::P::new(<|>) } }", Some("fn new([p: u8])")),
        // Its type is not written, or not one whose methods are all known.
        ("fn f() { let x = P; x.len(<|>) }", None),
        ("fn f(x: P) { x.y.len(<|>) }", None),
        ("fn f(x: P) { y().len(<|>) }", None),
        ("fn f(x: Rc<P>) { x.len(<|>) }", None),
        ("fn f(x: [P]) { x.len(<|>) }", None),
        ("fn f(x: P + Q) { x.len(<|>) }", None),
        ("fn f(x: Alias) { x.len(<|>) }", None),
        ("fn f(x: &P) { x.odd(<|>) }", None),
        ("fn f(x: P) { x.new(<|>) }", None),
        ("fn f() { E::new(<|>) }", None),
        ("fn f() { P::area::new(<|>) }", None),
        ("fn f<P: Tr>(x: P) { x.len(<|>) }", None),
        ("impl<P> Tr for Vec<P> { fn f(x: P) { x.len(<|>) } }", None),
        ("impl P { fn f(self: Rc<Self>) { self.len(<|>) } }", None),
        ("fn f(x: P) { use std::fs::P; let x: P = y; x.len(<|>) }", None),
        ("impl<T> Other for T { fn len(&self, t: u8) {} } fn f(x: P) { x.len(<|>) }", None),
        ("impl<T> Other for T { fn new(t: u8) {} } fn f() { P::new(<|>) }", Some("fn new([p: u8])")),
        ("impl Other for Alias { fn len(&self, o: bool) {} } fn f(mut x: P) { x.len(<|>) }", None),
        ("impl Q<u8> { fn len(&self, b: u8) {} } fn f(x: Q<u8>) { x.len(<|>) }", None),
        // A method that the trait brings can come first, as with `&self` before the type's own `&mut self`.
        ("trait Len { fn len(&self, b: bool) {} } impl Len for P {} fn f(x: P) { x.len(<|>) }", None),
        ("trait Len { fn len(&self, b: bool) {} } impl<T> Len for T {} fn f(x: P) { x.len(<|>) }", None),
        ("trait Len { fn len(&self, b: bool) {} } use Len as L; impl L for P {} fn f(x: P) { x.len(<|>) }", None),
        ("trait Len { fn len(&self, b: bool); } impl Len for P {} fn f(x: P) { x.len(<|>) }", Some("fn len(&self, [p: u8])")),
        ("trait Len { fn len(&self, b: bool) {} } impl Len for Q<u8> {} fn f(x: P) { x.len(<|>) }", Some("fn len(&self, [p: u8])")),
        ("trait Len { fn len(&self, b: bool) {} } impl Len for P {} fn f() { P::len(<|>) }", Some("fn len([&self], p: u8)")),
        // The type's own constant can hold another function than the trait's.
        ("trait Go { fn go(b: bool); } impl Go for P { fn go(b: bool) {} } fn f() { P::go(<|>) }", Some("fn go([b: bool])")),
        ("fn t(a: u8) {} trait Go { fn go(b: bool); } impl Go for P { fn go(b: bool) {} } impl P { const go: fn(u8) = t; } fn f() { P::go(<|>) }", None),
    ] {
        assert_eq!(call_at(&[("src/lib.rt", &format!("{types}{code}"))]).as_deref(), shown, "{code}");
    }
    // The type and its methods can each have a file.
    let files = [
        ("src/lib.rt", "mod a; mod b; use a::P as R; fn f(x: &R) { x.len(<|>) }"),
        ("src/a.rt", "pub struct P;"),
        ("src/b.rt", "struct P; impl P { fn len(&self, b: u8) {} } impl super::a::P { pub fn len(&self, a: u8) {} }"),
    ];
    assert_eq!(call_at(&files).as_deref(), Some("pub fn len(&self, [a: u8])"));
    // So can the trait and its empty impl.
    let files = [
        ("src/lib.rt", "mod a; mod b; struct P; impl P { fn len(&mut self, p: u8) {} } fn f(mut x: P) { x.len(<|>) }"),
        ("src/a.rt", "pub trait Len { fn len(&self, a: bool) {} }"),
        ("src/b.rt", "impl super::a::Len for super::P {}"),
    ];
    assert_eq!(call_at(&files), None);
}

#[test]
fn any_text_can_be_read() {
    let text = include_str!("source.rt");
    let odd = "fn f( { let x = ; match { => } } impl for { struct A { x: , } enum B { , | |a| } ) ] } let é = 'a mod";
    // Every start of a text, as when it is typed, and every end.
    let imports = "use a::{self as b, run as go, nested::{Thing as T}}; fn f() { b::run(); go(); }";
    for text in [&text[..4000], odd, imports, "impl<T: Map<A, B>> Wrap<T> { fn f<'a, U>(&self, x: U) where T: Copy {} }"] {
        for (at, _) in text.char_indices() {
            for part in [&text[..at], &text[at..]] {
                let source = crate::source::Source::new(part.to_owned());
                assert!(source.binds.iter().all(|b| b.live.start <= b.live.end && b.live.end <= part.len()));
                assert!(source.decls.iter().all(|d| part[d.shown.clone()].contains(&d.name)), "{part}");
            }
        }
    }
    let calls = "use a::{b, c::*}; impl<T> P<T> { fn go(&self, x: P) { x.go(Self::go(|a, b| <c>::go::<T>(1, ), !m!(go(";
    let mut workspace = Workspace::default();
    workspace.root = PathBuf::from("/no such folder");
    let path = workspace.root.join("lib.rt");
    for (at, _) in calls.char_indices() {
        for part in [&calls[..at], &calls[at..]] {
            let open = crate::workspace::Open { uri: String::new(), version: Value::Null, source: Source::new(part.to_owned()).into() };
            workspace.open.insert(path.clone(), open);
            for offset in 0..=part.len() {
                signature(&mut workspace, &path, offset);
            }
        }
    }
    let deep = "mod a {".repeat(50_000);
    crate::source::Source::new(deep);
}

const REPORT: &str = "\
error[E0382]: `x` is used after it was moved
  --> src/lib.rt:12:5
   |
12 |     xy
   |     ^^
note: the move is at src/lib.rt:9:1
  |
9 | f(x);
  | ^
note: you may mean `a::x`

warning: unused variable: `y` [unused_variables]
 --> src/a:b.rt:1:2
  |
1 | y
  | ^

error: this needs `--unproved`
found 2 errors";

#[test]
fn a_report_gives_each_problem_with_its_place() {
    let found = problems(REPORT);
    let place = |path: &str, line, column, width| Place { path: path.to_owned(), line, column, width };
    assert_eq!(found.len(), 2);
    assert!(found[0].is_error);
    assert_eq!(found[0].code.as_deref(), Some("E0382"));
    assert_eq!(found[0].message, "`x` is used after it was moved\nyou may mean `a::x`");
    assert_eq!(found[0].place, place("src/lib.rt", 12, 5, 2));
    assert_eq!(found[0].notes, [("the move is".to_owned(), place("src/lib.rt", 9, 1, 1))]);
    assert!(!found[1].is_error);
    assert_eq!(found[1].message, "unused variable: `y` [unused_variables]");
    assert_eq!(found[1].place, place("src/a:b.rt", 1, 2, 1));
    assert_eq!(problems("error: a\n --> src/lib.rt:0:1\n --> x\n"), []);
}

#[cfg(unix)]
#[test]
fn the_copy_has_the_open_text_and_leaves_the_workspace_alone() {
    let folder = Folder::new(&[("src/lib.rt", "old"), ("src/a.rt", "a"), ("specs/Lib.antt", "spec")]);
    let texts = [("src/lib.rt", "new"), ("src/b.rt", "b"), ("gone/c.rt", "c"), ("src/a.rt/was-a-folder.rt", "d")];
    let texts: HashMap<PathBuf, String> = texts.iter().map(|(p, t)| (folder.0.join(p), (*t).to_owned())).collect();
    let shadow = copied(&folder.0, &texts).unwrap();
    let root = shadow.root();
    for (path, text) in [("src/lib.rt", "new"), ("src/a.rt", "a"), ("src/b.rt", "b"), ("specs/Lib.antt", "spec")] {
        assert_eq!(fs::read_to_string(root.join(path)).unwrap(), text, "{path}");
    }
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(fs::metadata(root.parent().unwrap()).unwrap().permissions().mode() & 0o777, 0o700);

    let original = |path: &Path| shadow.original(&folder.0, path);
    assert_eq!(original(Path::new("./src/lib.rt")), folder.0.join("src/lib.rt"));
    assert_eq!(original(&root.join("src/lib.rt")), folder.0.join("src/lib.rt"));
    assert_eq!(original(Path::new("/lib/core.rt")), Path::new("/lib/core.rt"));

    drop(shadow);
    assert!(!root.parent().unwrap().exists());
    assert_eq!(fs::read_to_string(folder.0.join("src/lib.rt")).unwrap(), "old");
    assert_eq!(fs::read_to_string(folder.0.join("specs/Lib.antt")).unwrap(), "spec");
    assert!(!folder.0.join("src/b.rt").exists());
}

#[cfg(unix)]
#[test]
fn an_open_file_whose_place_a_folder_took_keeps_its_text() {
    let folder = Folder::new(&[("src/a.rt/mod.rt", "m"), ("docs/b.rt/mod.rt", "m"), ("docs/inner/mod.rt", "m")]);
    std::os::unix::fs::symlink("inner", folder.0.join("docs/c.rt")).unwrap();
    let open = ["src/a.rt", "docs/b.rt", "docs/c.rt"];
    let texts = open.iter().map(|p| (folder.0.join(p), "new".to_owned())).collect();
    // First a folder of links, and then a package, whose sources are copied.
    for manifest in [None, Some(r#"{"crates":{"a":{}}}"#)] {
        if let Some(text) = manifest {
            fs::write(folder.0.join("Rattle.json"), text).unwrap();
        }
        let shadow = copied(&folder.0, &texts).unwrap();
        for path in open {
            assert_eq!(fs::read_to_string(shadow.root().join(path)).unwrap(), "new", "{path} {manifest:?}");
        }
        assert_eq!(shadow.only_links, None);
        assert_eq!(fs::read_to_string(folder.0.join("src/a.rt/mod.rt")).unwrap(), "m");
    }
}

#[cfg(unix)]
#[test]
fn the_copy_of_a_package_has_an_empty_target_of_its_own() {
    use std::os::unix::fs::symlink;
    let other = Folder::new(&[("keep", "mine"), ("packages/keep", "mine")]);
    let folder = Folder::new(&[
        ("Rattle.json", "{}"), ("src/main.rt", ""), ("target/check/keep", "mine"), ("src/target/mod.rt", "a module"),
        ("member/Rattle.json", "{}"), ("member/src/lib.rt", ""), ("member/target/keep", "mine"),
        ("linked/Rattle.json", "{}"), ("linked/src/lib.rt", ""), ("file/Rattle.json", "{}"), ("file/src/lib.rt", ""), ("file/target", "mine"),
        ("fresh/Rattle.json", "{}"), ("fresh/src/lib.rt", ""), ("plain/src/lib.rt", ""), ("plain/target/keep", "mine"),
    ]);
    // A link in a project that is cloned can lead to a folder of any size, so nothing is copied through one.
    symlink(&other.0, folder.0.join("linked/target")).unwrap();
    symlink(&other.0, folder.0.join("member/target/packages")).unwrap();
    // One of them is a file that a build made.
    let open = ["src/main.rt", "target/check/made.rt", "member/src/lib.rt", "linked/src/lib.rt", "file/src/lib.rt", "fresh/src/lib.rt", "plain/src/lib.rt"];
    let texts: HashMap<PathBuf, String> = open.iter().map(|p| (folder.0.join(p), "new".to_owned())).collect();
    let shadow = copied(&folder.0, &texts).unwrap();
    for package in ["", "member", "linked", "file", "fresh"] {
        let target = shadow.root().join(package).join("target");
        assert!(target.symlink_metadata().unwrap().is_dir(), "{package}: a folder, and not a link");
        assert_eq!(fs::read_dir(&target).unwrap().count(), 0, "{package}");
        fs::write(target.join("keep"), "the check's").unwrap();
    }
    // A folder of that name which is not beside a Rattle.json stays.
    for (path, text) in [("plain/target/keep", "mine"), ("src/target/mod.rt", "a module")] {
        assert_eq!(fs::read_to_string(shadow.root().join(path)).unwrap(), text, "{path}");
    }
    drop(shadow);
    for path in ["target/check/keep", "member/target/keep", "linked/target/keep", "file/target", "plain/target/keep"] {
        assert_eq!(fs::read_to_string(folder.0.join(path)).unwrap(), "mine", "{path}");
    }
    assert!(!folder.0.join("fresh/target").exists());
}

#[cfg(unix)]
#[test]
fn a_target_in_other_letters_is_not_linked_over_the_empty_one() {
    let folder = Folder::new(&[("Rattle.json", "{}"), ("a.rt", ""), ("Target/keep", "mine")]);
    let shadow = copied(&folder.0, &HashMap::new()).unwrap();
    assert!(shadow.root().join("target").symlink_metadata().unwrap().is_dir());
    // Two folders where the disk tells the letters apart, and one where it does not.
    let is_one = folder.0.join("target").exists();
    assert_eq!(shadow.root().join("Target/keep").exists(), !is_one);
}

#[cfg(unix)]
#[test]
fn the_sources_of_a_package_are_files_and_not_links() {
    use std::os::unix::fs::symlink;
    let secret = Folder::new(&[("key", "secret")]);
    let crates = r#"{"crates":{"app":{"deps":["util"]},"util":{"path":"crates/./util"},"back":{"path":"crates/../back"},"far":{"path":"crates/far"},"out":{"path":"../out"}}}"#;
    let folder = Folder::new(&[
        ("Rattle.json", crates), ("src/main.rt", "old"), ("src/a.rt", "a"), ("src/b/c.rt", "c"), ("docs/x", "x"),
        ("crates/util/src/lib.rt", "util"), ("back/src/lib.rt", "back"), ("crates/util/notes", "n"), ("crates/far/notes", "n"), ("target/packages/http-1.0.0/src/lib.rt", "http"),
    ]);
    symlink("a.rt", folder.0.join("src/inner.rt")).unwrap();
    symlink(secret.0.join("key"), folder.0.join("src/outer.rt")).unwrap();
    symlink(&secret.0, folder.0.join("src/outer")).unwrap();
    symlink(&secret.0, folder.0.join("crates/far/src")).unwrap();
    assert!(process::Command::new("mkfifo").arg(folder.0.join("src/pipe")).status().unwrap().success());
    // The pipe never ends, and this file can't be read: neither stops the check.
    use std::os::unix::fs::PermissionsExt;
    fs::write(folder.0.join("src/locked.rt"), "").unwrap();
    fs::set_permissions(folder.0.join("src/locked.rt"), fs::Permissions::from_mode(0)).unwrap();
    // Nothing is open below `crates`, and the open file of the downloaded package is not what was downloaded.
    let open = ["src/main.rt", "src/b/new.rt", "target/packages/http-1.0.0/src/lib.rt"];
    let texts = open.iter().map(|p| (folder.0.join(p), "new".to_owned())).collect();
    let shadow = copied(&folder.0, &texts).unwrap();
    let is_link = |path: &str| shadow.root().join(path).symlink_metadata().unwrap().is_symlink();
    for (path, text) in [
        ("src/main.rt", "new"), ("src/a.rt", "a"), ("src/b/c.rt", "c"), ("src/b/new.rt", "new"),
        ("crates/util/src/lib.rt", "util"), ("back/src/lib.rt", "back"), ("target/packages/http-1.0.0/src/lib.rt", "http"),
    ] {
        let real = shadow.root().join(path).canonicalize().unwrap();
        assert!(real.starts_with(shadow.root()), "{path} leads to {}", real.display());
        assert_eq!(fs::read_to_string(real).unwrap(), text, "{path}");
    }
    // What is no source costs nothing.
    assert!(is_link("docs") && is_link("crates/util/notes"));
    // A link is still one, so a command sees whether it leads out of the package.
    assert!(is_link("src/inner.rt") && is_link("src/outer.rt") && is_link("src/outer") && is_link("crates/far/src"));
    assert_eq!(shadow.root().join("src/inner.rt").canonicalize().unwrap(), shadow.root().join("src/a.rt"));
    fs::write(shadow.root().join("src/a.rt"), "the check's").unwrap();
    assert_eq!(fs::read_to_string(folder.0.join("src/a.rt")).unwrap(), "a");
}

#[cfg(unix)]
#[test]
fn a_folder_behind_a_link_is_not_copied_for_its_sources() {
    use std::os::unix::fs::symlink;
    let manifest = r#"{"crates":{"dep":{}}}"#;
    let inner = [("in/Rattle.json", manifest), ("in/src/lib.rt", "out"), ("in/src/b.rt", "")];
    let out = Folder::new(&[&[("Rattle.json", manifest), ("src/lib.rt", "out"), ("src/b.rt", "")][..], &inner].concat());
    let crates = r#"{"crates":{"app":{},"l":{"path":"l"},"m":{"path":"m"},"dep":{"path":"dep"},"deep":{"path":"l/m/l"}}}"#;
    let folder = Folder::new(&[("Rattle.json", crates), ("src/main.rt", "old")]);
    // Followed, these two would branch without end.
    symlink(".", folder.0.join("l")).unwrap();
    symlink(".", folder.0.join("m")).unwrap();
    symlink(&out.0, folder.0.join("dep")).unwrap();
    for open in ["src/main.rt", "dep/src/lib.rt", "dep/in/src/lib.rt", "l/src/main.rt"] {
        let texts = HashMap::from([(folder.0.join(open), "new".to_owned())]);
        let shadow = copied(&folder.0, &texts).unwrap();
        let is_link = |path: &str| shadow.root().join(path).symlink_metadata().unwrap().is_symlink();
        assert_eq!(shadow.only_links, None);
        assert_eq!(["l", "m", "dep"].map(is_link), ["l", "m", "dep"].map(|name| !open.starts_with(name)), "{open}");
        assert_eq!(fs::read_to_string(shadow.root().join(open)).unwrap(), "new");
        // With a file open behind it, the rest there is still a link out of the package.
        assert!(!open.starts_with("dep") || is_link(&open.replace("lib.rt", "b.rt")));
        assert!(!open.starts_with("l/") || is_link("l/m") && is_link("l/Rattle.json"));
    }
}

#[cfg(unix)]
#[test]
fn what_is_removed_during_the_copy_is_left_out() {
    fn links(folder: &Path) -> Vec<PathBuf> {
        let inside = |entry: fs::DirEntry| if entry.file_type().unwrap().is_symlink() { vec![entry.path()] } else { links(&entry.path()) };
        fs::read_dir(folder).into_iter().flatten().flatten().flat_map(inside).filter(|path| !path.ends_with("link")).collect()
    }
    let crates: String = (0..6).map(|i| format!(r#","c{i}":{{"path":"lib/{i}"}}"#)).collect();
    let folder = Folder::new(&[("Rattle.json", &format!(r#"{{"crates":{{"a":{{}}{crates}}}}}"#)), ("src/main.rt", "old")]);
    let texts = HashMap::from([(folder.0.join("src/main.rt"), "new".to_owned())]);
    let is_done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            for i in (0..6).cycle().take_while(|_| !is_done.load(Ordering::Relaxed)) {
                for (place, inner) in [("src", "in"), ("target/packages", "in"), ("lib", "src")] {
                    let (new, old) = (folder.0.join(place).join(i.to_string()), folder.0.join(place).join(((i + 3) % 6).to_string()));
                    let _ = fs::create_dir_all(new.join(inner)).and_then(|()| std::os::unix::fs::symlink("x", new.join("link")));
                    (0..8).for_each(|file| drop(fs::write(new.join(file.to_string()), "")));
                    let _ = fs::remove_dir_all(old);
                }
            }
        });
        let found = |copy: Shadow| (copy.only_links.clone(), links(&copy.root().join("src")), fs::read_to_string(copy.root().join("src/main.rt")).ok());
        let copies: Vec<_> = (0..100).map(|_| copied(&folder.0, &texts).map(found)).collect();
        is_done.store(true, Ordering::Relaxed);
        for copy in copies {
            // A link to what is gone would be refused as one out of the package.
            assert_eq!(copy.unwrap(), (None, vec![], Some("new".to_owned())));
        }
    });
}

#[test]
fn a_copy_that_never_ends_does_not_stop_the_server() {
    use crate::check::Copying;
    use std::sync::mpsc::channel;
    let (_open, never) = channel::<()>();
    let copying = Copying::start(move |_| Err(io::Error::other(never.recv().unwrap_err())));
    let (say, dropped) = channel();
    std::thread::spawn(move || {
        drop(copying);
        say.send(())
    });
    dropped.recv_timeout(Duration::from_secs(20)).unwrap();
}

#[cfg(unix)]
#[test]
fn a_file_opened_through_a_link_in_the_sources_has_the_editors_text() {
    let folder = Folder::new(&[("Rattle.json", r#"{"crates":{"a":{}}}"#), ("src/real/a.rt", "old"), ("src/real/b.rt", "old")]);
    std::os::unix::fs::symlink("real", folder.0.join("src/link")).unwrap();
    std::os::unix::fs::symlink(".", folder.0.join("here")).unwrap();
    // `new.rt` is not on the disk yet, and `b.rt` is open under both names.
    let open = [("src/link/a.rt", "new"), ("src/link/new.rt", "new"), ("src/link/b.rt", "link"), ("src/real/b.rt", "real")];
    // The folder that the editor opened can be a link too.
    for root in [folder.0.clone(), folder.0.join("here")] {
        let shadow = copied(&root, &open.iter().map(|(name, text)| (root.join(name), (*text).to_owned())).collect()).unwrap();
        let link = shadow.root().join("src/link");
        assert_eq!(fs::read_link(&link).unwrap().to_str(), Some("real"));
        assert_eq!(["a.rt", "new.rt", "b.rt"].map(|name| fs::read_to_string(link.join(name)).unwrap()), ["new", "new", "real"]);
    }
    assert_eq!(fs::read_to_string(folder.0.join("src/real/a.rt")).unwrap(), "old");
}

#[cfg(unix)]
#[test]
fn of_two_links_to_an_open_file_the_same_one_counts_at_each_check() {
    let folder = Folder::new(&[("Rattle.json", r#"{"crates":{"a":{}}}"#), ("src/real/a.rt", "old")]);
    for link in ["a", "b"] {
        std::os::unix::fs::symlink("real", folder.0.join("src").join(link)).unwrap();
    }
    // Each map has an order of its own.
    for _ in 0..16 {
        let open = ["b", "a"].map(|link| (folder.0.join("src").join(link).join("a.rt"), link.to_owned()));
        let shadow = copied(&folder.0, &HashMap::from(open)).unwrap();
        assert_eq!(fs::read_to_string(shadow.root().join("src/real/a.rt")).unwrap(), "a");
    }
}

#[cfg(unix)]
#[test]
fn folders_far_in_each_other_are_not_copied() {
    use crate::shadow::MAX_DEPTH;
    // `src` is the first of them.
    for (folders, linked) in [(MAX_DEPTH - 1, false), (MAX_DEPTH, true)] {
        let folder = Folder::new(&[("Rattle.json", r#"{"crates":{"a":{}}}"#), ("src/main.rt", "")]);
        fs::create_dir_all(folder.0.join("src").join("d/".repeat(folders))).unwrap();
        let shadow = copied(&folder.0, &HashMap::new()).unwrap();
        assert_eq!(shadow.only_links.as_deref(), linked.then_some("there are more than 128 folders in each other to copy"));
    }
    // The folders that a crate or an open file is in count too, also where no `src` is.
    for (folders, linked) in [(MAX_DEPTH, false), (MAX_DEPTH + 1, true)] {
        let deep = "d/".repeat(folders);
        let folder = Folder::new(&[("Rattle.json", &format!(r#"{{"crates":{{"a":{{"path":"{deep}"}}}}}}"#)), (&format!("{deep}a.rt"), "")]);
        assert_eq!(copied(&folder.0, &HashMap::new()).unwrap().only_links.is_some(), linked);
        let open = HashMap::from([(folder.0.join(&deep).join("a.rt"), "new".to_owned())]);
        assert_eq!(copied(&folder.0, &open).is_err(), linked);
    }
}

#[cfg(unix)]
#[test]
fn packages_that_can_not_be_read_are_a_link() {
    use std::os::unix::fs::PermissionsExt;
    let folder = Folder::new(&[("Rattle.json", r#"{"crates":{"a":{}}}"#), ("src/main.rt", ""), ("target/packages/a/b", "")]);
    let packages = folder.0.join("target/packages");
    fs::set_permissions(&packages, fs::Permissions::from_mode(0)).unwrap();
    // Root can read it all the same.
    let refused = fs::read_dir(&packages).is_err();
    let shadow = copied(&folder.0, &HashMap::new());
    fs::set_permissions(&packages, fs::Permissions::from_mode(0o700)).unwrap();
    let shadow = shadow.unwrap();
    assert!(shadow.only_links.is_none() && refused == shadow.root().join("target/packages").symlink_metadata().unwrap().is_symlink());
}

#[cfg(target_os = "macos")]
#[test]
fn a_copy_with_a_locked_file_is_deleted() {
    let folder = Folder::new(&[("Rattle.json", r#"{"crates":{"a":{}}}"#), ("src/main.rt", "old"), ("src/a.rt", "a")]);
    let chflags = |flag| assert!(process::Command::new("chflags").args(["-R", flag]).arg(folder.0.join("src")).status().unwrap().success());
    chflags("uchg");
    let shadow = copied(&folder.0, &HashMap::from([(folder.0.join("src/main.rt"), "new".to_owned())]));
    chflags("nouchg");
    let root = shadow.as_ref().unwrap().root();
    assert_eq!(["main.rt", "a.rt"].map(|name| fs::read_to_string(root.join("src").join(name)).unwrap()), ["new", "a"]);
    drop(shadow);
    assert!(!root.parent().unwrap().exists());
}

#[cfg(unix)]
#[test]
fn the_server_answers_while_it_copies_and_a_change_stops_the_copy() {
    let (many, main) = ("target/packages/many-of-this-test", "src/main.rt");
    let files = [("Rattle.json", r#"{"crates":{"a":{}}}"#), (main, ""), (&format!("{many}/a"), "")];
    let mut editor = Editor::new(&["/no/such/program"], &files);
    (0..4000).for_each(|i| fs::write(editor.folder.0.join(many).join(i.to_string()), "").unwrap());
    let begin = Instant::now();
    drop(copied(&editor.folder.0, &HashMap::new()).unwrap());
    let whole = begin.elapsed();
    // Only those of this process: another run of the tests can be in the same folder.
    let ours = format!("rattle-lsp-{}-", process::id());
    let is_copy = |entry: &fs::DirEntry| {
        entry.file_name().to_string_lossy().starts_with(&ours) && entry.path().join("workspace").join(many).exists()
    };
    let copies = || fs::read_dir(env::temp_dir()).unwrap().flatten().filter(is_copy).count();

    editor.open(main, "old");
    // Were the copy made by the server itself, this would say at once that there is no such program.
    assert_eq!(editor.server.tick(editor.now + PAUSE * 2), []);
    assert!(!editor.server.is_idle());
    let limit = Instant::now() + LONGEST_START;
    while copies() == 0 {
        assert!(Instant::now() < limit, "no copy was seen");
        if !editor.server.tick(editor.now).is_empty() {
            // It had ended before this looked.
            editor.change(main, "old");
            editor.server.tick(editor.now + PAUSE * 2);
        }
    }
    let begin = Instant::now();
    editor.change(main, "new");
    assert!(begin.elapsed() < whole * 3 / 4, "{:?} of {whole:?}", begin.elapsed());
    assert_eq!(copies(), 0);
    // Nothing comes of the old text. By `begin` no new check is due, however long the change took.
    while begin.elapsed() < whole * 2 {
        assert_eq!(editor.server.tick(begin), []);
    }
    assert!(editor.check()[0].contains("could not run"));
}

#[cfg(unix)]
#[test]
fn a_package_that_is_too_large_is_checked_with_links() {
    use crate::shadow::{MAX_BYTES, MAX_ENTRIES};
    let manifest = r#"{"crates":{"a":{},"b":{"path":"lib/b"}}}"#;
    let most = MAX_BYTES - manifest.len() as u64;
    for (bytes, files, is_large) in [(most, 0, false), (most + 1, 0, true), (0, MAX_ENTRIES, true)] {
        let say = "test -L target -o -L src/large -o -L lib && echo error: linked || echo error: real; echo ' --> src/main.rt:1:1'; exit 1";
        for place in ["src", "target/packages", "lib"] {
            // Of what is beside a crate only the links count.
            let is_large = is_large && (place != "lib" || files > 0);
            let (large, main) = (format!("{place}/large"), "src/main.rt");
            let mut editor = Editor::new(&["sh", "-c", say], &[
                ("Rattle.json", manifest), (main, ""), (&large, ""), ("lib/b/src/lib.rt", ""),
            ]);
            // It takes no space on the disk.
            let file = fs::OpenOptions::new().write(true).open(editor.folder.0.join(&large)).unwrap();
            file.set_len(bytes).unwrap();
            (0..files).for_each(|i| fs::write(editor.folder.0.join(place).join(i.to_string()), "").unwrap());
            editor.open(main, "new");
            let said = editor.check().concat();
            assert_eq!(said.contains("more than 5000 files or 64 MiB to copy"), is_large, "{place} {bytes} {files}: {said}");
            assert!(said.contains(if is_large { r#""linked""# } else { r#""real""# }), "{said}");
        }
    }
}

#[cfg(unix)]
#[test]
fn a_manifest_is_read_up_to_the_limit() {
    use crate::shadow::MAX_MANIFEST;
    use std::os::unix::fs::PermissionsExt;
    let folder = Folder::new(&[("Rattle.json", ""), ("src/main.rt", ""), ("src/a.rt", "")]);
    let (manifest, main) = (folder.0.join("Rattle.json"), folder.0.join("src/main.rt"));
    let texts = HashMap::from([(main, "new".to_owned())]);
    let crates = "{\"crates\":{\"a\":{}}}";
    for (start, more, is_link) in [("", 0, false), ("\u{feff}", 0, false), ("", 1, true)] {
        let spaces = MAX_MANIFEST as usize + more - start.len() - crates.len();
        let text = format!("{start}{crates}{}", " ".repeat(spaces));
        fs::write(&manifest, &text).unwrap();
        for texts in [texts.clone(), texts.clone().into_iter().chain([(manifest.clone(), text)]).collect()] {
            let shadow = copied(&folder.0, &texts).unwrap();
            assert_eq!(shadow.only_links, None);
            let source = shadow.root().join("src/a.rt").symlink_metadata().unwrap();
            assert_eq!(source.is_symlink(), is_link, "{more}");
        }
    }
    // One that can't be read is no failure here. It stays in the copy, for the check to say so.
    fs::write(&manifest, b"{\"crates\":{\"a\":{}},\"name\":\"\xff\"}").unwrap();
    for mode in [0o600, 0] {
        fs::set_permissions(&manifest, fs::Permissions::from_mode(mode)).unwrap();
        let shadow = copied(&folder.0, &texts).unwrap();
        assert_eq!(shadow.only_links, None);
        assert_eq!(fs::read_link(shadow.root().join("Rattle.json")).unwrap(), manifest);
        assert_eq!(fs::read_to_string(shadow.root().join("src/main.rt")).unwrap(), "new");
    }
}

#[cfg(unix)]
#[test]
fn files_outside_a_package_do_not_count() {
    let folder = Folder::new(&[("src/main.rt", "old")]);
    (0..=crate::shadow::MAX_ENTRIES).for_each(|i| fs::write(folder.0.join("src").join(i.to_string()), "").unwrap());
    let shadow = copied(&folder.0, &HashMap::from([(folder.0.join("src/main.rt"), "new".to_owned())])).unwrap();
    assert_eq!(shadow.only_links, None);
}

#[cfg(unix)]
#[test]
fn the_crates_are_those_of_the_manifest_in_the_editor() {
    let folder = Folder::new(&[("Rattle.json", "{}"), ("new/src/lib.rt", "")]);
    for (manifest, is_link) in [(r#"{"crates":{"new":{"path":"new"}}}"#, false), (r#"{"crates":{"new":{"path":"ne"#, true), ("[]", true)] {
        let texts = HashMap::from([(folder.0.join("Rattle.json"), manifest.to_owned())]);
        let shadow = copied(&folder.0, &texts).unwrap();
        assert_eq!(shadow.root().join("new").symlink_metadata().unwrap().is_symlink(), is_link, "{manifest}");
    }
}

#[cfg(unix)]
fn copied(root: &Path, texts: &HashMap<PathBuf, String>) -> io::Result<Shadow> {
    Shadow::new(root, texts, &AtomicBool::new(false))
}

/// An editor that speaks to a server.
struct Editor {
    server: Server,
    folder: Folder,
    now: Instant,
}

impl Editor {
    fn new(check: &[&str], files: &[(&str, &str)]) -> Editor {
        let check = check.iter().map(|w| (*w).to_owned()).collect();
        let mut editor = Editor { server: Server::new(check), folder: Folder::new(files), now: Instant::now() };
        let root = uri_of(&editor.folder.0).unwrap();
        let answer = editor.ask("initialize", &format!(r#"{{"rootUri":"{root}"}}"#));
        assert!(answer.contains(r#""change":1"#), "{answer}");
        editor
    }

    /// The answer to a request, as text.
    fn ask(&mut self, method: &str, params: &str) -> String {
        let message = format!(r#"{{"jsonrpc":"2.0","id":"a","method":"{method}","params":{params}}}"#);
        let mut answers = self.server.read(message.as_bytes());
        if method == "workspace/symbol" && answers.is_empty() {
            answers = self.wait();
        }
        assert_eq!(answers.len(), 1);
        assert_eq!(answers[0].get("id"), Some(&Value::String("a".to_owned())));
        json::encode(&answers[0])
    }

    fn tell(&mut self, method: &str, path: &str, rest: &str) {
        let uri = self.folder.uri(path);
        let message = format!(r#"{{"jsonrpc":"2.0","method":"{method}","params":{{"textDocument":{{"uri":"{uri}"{rest}}}}}"#);
        assert_eq!(self.server.read(message.as_bytes()), []);
        self.now = Instant::now();
    }

    fn open(&mut self, path: &str, text: &str) {
        let text = json::encode(&Value::String(text.to_owned()));
        self.tell("textDocument/didOpen", path, &format!(r#","text":{text}}}"#));
    }

    fn change(&mut self, path: &str, text: &str) {
        let text = json::encode(&Value::String(text.to_owned()));
        self.tell("textDocument/didChange", path, &format!(r#"}},"contentChanges":[{{"text":"no"}},{{"text":{text}}}]"#));
    }

    /// Starts the check that is due.
    #[cfg(unix)]
    fn start(&mut self) {
        assert_eq!(self.server.tick(self.now), [], "nothing starts before the pause");
        self.now += PAUSE + Duration::from_secs(1);
        self.server.tick(self.now);
    }

    /// What the check that is due led to, as text.
    #[cfg(unix)]
    fn check(&mut self) -> Vec<String> {
        self.now += PAUSE + Duration::from_secs(1);
        self.wait().iter().map(json::encode).collect()
    }

    fn wait(&mut self) -> Vec<Value> {
        // A busy machine takes its time for thousands of files.
        let end = Instant::now() + Duration::from_secs(120);
        while Instant::now() < end {
            let messages = self.server.tick(self.now);
            if !messages.is_empty() {
                return messages;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the server did not answer");
    }
}

/// A stand-in for the compiler: each line with `bad` is an error, and it fails then.
#[cfg(unix)]
const COMPILER: [&str; 3] = [
    "sh",
    "-c",
    "awk '/bad/ { print \"error[E0382]: \" $0 \"\\n --> src/lib.rt:\" NR \":2\\n\" }' src/lib.rt > '{out}'
     cat '{out}'
     ! grep -q error '{out}'",
];

#[cfg(unix)]
#[test]
fn errors_come_from_the_text_in_the_editor_and_go_with_it() {
    let mut editor = Editor::new(&COMPILER, &[("src/lib.rt", "fine")]);
    let uri = editor.folder.uri("src/lib.rt");
    editor.open("src/lib.rt", "fine\n𝄞bad");
    let messages = editor.check();
    assert_eq!(messages.len(), 1);
    assert!(messages[0].contains(&format!(r#""uri":"{uri}""#)), "{}", messages[0]);
    assert!(messages[0].contains(r#""message":"𝄞bad","code":"E0382""#), "{}", messages[0]);
    // Column 2 of characters is after a character of two units.
    let range = r#""range":{"start":{"line":1,"character":2},"end":{"line":1,"character":3}}"#;
    assert!(messages[0].contains(range), "{}", messages[0]);

    editor.change("src/lib.rt", "fine");
    let messages = editor.check();
    assert!(messages[0].contains(r#""diagnostics":[]"#), "{messages:?}");
    assert_eq!(fs::read_to_string(editor.folder.0.join("src/lib.rt")).unwrap(), "fine");
}

/// Start positions returned by Find References, in the editor's UTF-16 units.
#[cfg(unix)]
fn reference_starts(editor: &mut Editor, uri: &str, line: usize, column: usize, include: bool) -> Vec<(usize, usize)> {
    let position = format!(r#"{{"line":{line},"character":{column}}}"#);
    let params = format!(r#"{{"textDocument":{{"uri":"{uri}"}},"position":{position},"context":{{"includeDeclaration":{include}}}}}"#);
    location_starts(&editor.ask("textDocument/references", &params))
}

#[cfg(unix)]
fn location_starts(answer: &str) -> Vec<(usize, usize)> {
    let answer = json::decode(answer).unwrap();
    let Value::Array(found) = answer.get("result").unwrap() else { panic!("{answer:?}") };
    found.iter().map(|f| {
        let start = f.get("range").unwrap().get("start").unwrap();
        let read = |key| start.get(key).unwrap().as_f64().unwrap() as usize;
        (read("line"), read("character"))
    }).collect()
}

#[cfg(unix)]
#[test]
fn type_hints_follow_the_checked_bindings_in_the_requested_range() {
    let text = "/* 𝄞 */ let x = 1u8 + 1;\nlet mut y = x;\nlet z: u8 = y;\nlet n = 0;";
    let mut report = String::new();
    for (name, ty) in [("x", "u8"), ("y", "u8"), ("z", "u8"), ("n", "u8"), ("n", "i32")] {
        let start = text.find(name).unwrap();
        let end = start + name.len();
        report.push_str(&format!("binding\tsrc/lib.rt\t{start}\t{end}\t{ty}\n"));
    }
    let script = format!("printf '%s' '{report}' > \"$1\"
        printf 'warning: checked\\n --> src/lib.rt:1:1\\n'
        ! grep -q bad src/lib.rt");
    let mut editor = Editor::new(&["sh", "-c", &script, "check", "{analysis}"], &[("src/lib.rt", "")]);
    let uri = editor.folder.uri("src/lib.rt");
    let ask = |editor: &mut Editor, first: usize, line: usize, last: usize| {
        let range = format!(r#"{{"start":{{"line":0,"character":{first}}},"end":{{"line":{line},"character":{last}}}}}"#);
        let params = format!(r#"{{"textDocument":{{"uri":"{uri}"}},"range":{range}}}"#);
        let answer = json::decode(&editor.ask("textDocument/inlayHint", &params)).unwrap();
        let Value::Array(hints) = answer.get("result").unwrap() else { panic!("{answer:?}") };
        hints.iter().map(|hint| {
            assert_eq!(hint.get("kind").unwrap().as_f64(), Some(1.0));
            assert_eq!(hint.get("label").unwrap().as_str(), Some(": u8"));
            let at = hint.get("position").unwrap();
            let read = |key| at.get(key).unwrap().as_f64().unwrap() as usize;
            (read("line"), read("character"))
        }).collect::<Vec<_>>()
    };
    let all = |editor: &mut Editor| ask(editor, 0, 4, 0);
    // The compiler strips the BOM and counts bytes. The editor counts UTF-16 units.
    let text = format!("\u{feff}{text}");
    let x = text[..text.find("x =").unwrap() + 1].encode_utf16().count();
    editor.open("src/lib.rt", &text);
    assert!(all(&mut editor).is_empty());
    assert_eq!(editor.check().len(), 1);
    assert_eq!(ask(&mut editor, x, 1, 9), [(0, x)]);
    assert_eq!(ask(&mut editor, x + 1, 1, 10), [(1, 9)]);
    // Neither the annotated z nor the conflicting records for n give a hint.
    assert_eq!(all(&mut editor), [(0, x), (1, 9)]);
    fs::write(editor.folder.0.join("src/other.rt"), "type T = bool;").unwrap();
    assert!(all(&mut editor).is_empty());
    editor.check();
    assert_eq!(all(&mut editor).len(), 2);
    editor.change("src/lib.rt", &format!("{text} bad"));
    assert!(all(&mut editor).is_empty());
    editor.check();
    assert!(all(&mut editor).is_empty());
}

#[cfg(unix)]
#[test]
fn the_compiler_distinguishes_methods_with_the_same_name() {
    let a = "impl A { fn len(&self) {} }";
    let b = "impl B { fn len(&self) {} }";
    let calls = "fn f(x: &A, y: &B) { /* 𝄞 */ x.len(); y.len(); x.len(); }";
    let text = format!("{a}\n{b}\n{calls}");
    // The check writes byte offsets. The editor asks in UTF-16.
    let x = text.find("x.len()").unwrap();
    let y = text.find("y.len()").unwrap();
    let last = text.rfind("x.len()").unwrap();
    let left = text.find("len").unwrap();
    let right = text.find("impl B").unwrap() + b.find("len").unwrap();
    let mut report = String::new();
    for (kind, call, target) in [
        ("method", x, left), ("future", x, right), ("method", y, right),
        // Conflicting records for a site must not select either definition.
        ("method", last, left), ("method", last, right),
    ] {
        let end = call + "x.len()".len();
        let stop = target + "len".len();
        report.push_str(&format!("{kind}\tsrc/lib.rt\t{call}\t{end}\tsrc/lib.rt\t{target}\t{stop}\n"));
    }
    let script = format!("printf '%s' '{report}' > \"$1\"
        printf 'warning: checked\\n --> src/lib.rt:1:1\\n'
        grep -q 'x: &A' src/lib.rt");
    let mut editor = Editor::new(&["sh", "-c", &script, "check", "{analysis}"], &[("src/lib.rt", "")]);
    let uri = editor.folder.uri("src/lib.rt");
    let ask = |editor: &mut Editor, line: &str, call: &str| {
        let column = line[..line.find(call).unwrap() + 3].encode_utf16().count();
        let place = format!(r#"{{"textDocument":{{"uri":"{uri}"}},"position":{{"line":2,"character":{column}}}}}"#);
        let answer = json::decode(&editor.ask("textDocument/definition", &place)).unwrap();
        let Value::Array(found) = answer.get("result").unwrap() else { panic!("{answer:?}") };
        found.iter().map(|f| {
            let start = f.get("range").unwrap().get("start").unwrap();
            start.get("line").unwrap().as_f64().unwrap() as usize
        }).collect::<Vec<_>>()
    };
    editor.open("src/lib.rt", &text);
    assert_eq!(ask(&mut editor, calls, "x.len"), [0, 1]);
    assert!(editor.check()[0].contains("checked"));
    assert_eq!(ask(&mut editor, calls, "x.len"), [0]);
    assert_eq!(ask(&mut editor, calls, "y.len"), [1]);
    assert_eq!(ask(&mut editor, calls, "x.len(); }"), [0, 1]);
    // Both searches keep the last call, whose records disagree.
    let column = |at| text[text.find(calls).unwrap()..at + 2].encode_utf16().count();
    let (first, second, unknown) = (column(x), column(y), column(last));
    assert_eq!(reference_starts(&mut editor, &uri, 2, first, true), [(0, left), (2, first), (2, unknown)]);
    assert_eq!(reference_starts(&mut editor, &uri, 1, b.find("len").unwrap(), false), [(2, second), (2, unknown)]);
    // The second call now ends exactly where the first one did.
    let shifted = calls.replacen("x.len(); ", "", 1);
    editor.change("src/lib.rt", &text.replace(calls, &shifted));
    assert_eq!(reference_starts(&mut editor, &uri, 2, first, true).len(), 4);
    assert_eq!(ask(&mut editor, &shifted, "y.len"), [0, 1]);
    editor.change("src/lib.rt", &text.replace("x: &A", "x: &B"));
    assert_eq!(ask(&mut editor, calls, "x.len"), [0, 1]);
    // A failed check may have left its output behind.
    assert!(editor.check()[0].contains("checked"));
    assert_eq!(ask(&mut editor, calls, "x.len"), [0, 1]);
}

#[cfg(unix)]
#[test]
fn calls_on_self_stay_with_their_impl() {
    let a = "impl W<A> { fn len(&self) {} fn f(&self) { self.len(); } }";
    let b = a.replace("W<A>", "W<B>");
    let name = a.find("len").unwrap();
    let call = a.find("self.len()").unwrap();
    let column = call + "self.".len();
    let mut report = String::new();
    for offset in [0, a.len() + 1] {
        let start = offset + call;
        let end = start + "self.len()".len();
        let target = offset + name;
        let stop = target + "len".len();
        report.push_str(&format!("method\tsrc/lib.rt\t{start}\t{end}\tsrc/lib.rt\t{target}\t{stop}\n"));
    }
    let script = format!("printf '%s' '{report}' > \"$1\"
        printf 'warning: checked\\n --> src/lib.rt:1:1\\n'");
    let mut editor = Editor::new(&["sh", "-c", &script, "check", "{analysis}"], &[("src/lib.rt", "")]);
    let uri = editor.folder.uri("src/lib.rt");
    editor.open("src/lib.rt", &format!("{a}\n{b}"));
    assert_eq!(reference_starts(&mut editor, &uri, 0, name, false), [(0, column), (1, column)]);
    assert!(editor.check()[0].contains("checked"));
    for line in [0, 1] {
        let place = format!(r#"{{"textDocument":{{"uri":"{uri}"}},"position":{{"line":{line},"character":{column}}}}}"#);
        assert_eq!(location_starts(&editor.ask("textDocument/definition", &place)), [(line, name)]);
        assert_eq!(reference_starts(&mut editor, &uri, line, name, false), [(line, column)]);
        assert_eq!(reference_starts(&mut editor, &uri, line, column, true), [(line, name), (line, column)]);
    }
}

#[cfg(unix)]
#[test]
fn an_unresolved_call_keeps_references_beyond_the_definition_limit() {
    let mut text = String::new();
    for i in 0..=crate::lookup::MAX_FOUND {
        text.push_str(&format!("impl T{i} {{ fn len(&self) {{}} }}\n"));
    }
    let name = text.rfind("len").unwrap();
    let calls = "fn f() { x.len(); y.len(); }";
    let call = text.len() + calls.find("x.len").unwrap();
    text.push_str(calls);
    // Only x.len() is checked. Its declaration is beyond the usual result limit.
    let script = format!("printf 'method\\tsrc/lib.rt\\t{call}\\t{}\\tsrc/lib.rt\\t{name}\\t{}\\n' > \"$1\"
        printf 'warning: checked\\n --> src/lib.rt:1:1\\n'", call + 7, name + 3);
    let mut editor = Editor::new(&["sh", "-c", &script, "check", "{analysis}"], &[("src/lib.rt", "")]);
    let uri = editor.folder.uri("src/lib.rt");
    editor.open("src/lib.rt", &text);
    assert!(editor.check()[0].contains("checked"));
    let line = crate::lookup::MAX_FOUND + 1;
    let x = calls.find("len").unwrap();
    let y = calls.rfind("len").unwrap();
    assert_eq!(reference_starts(&mut editor, &uri, line, y, false), [(line, x), (line, y)]);
}

#[cfg(unix)]
#[test]
fn method_offsets_exclude_a_leading_byte_order_mark_in_either_file() {
    let calls = "fn f(x: &A) { x.len(); }";
    let methods = "impl A { fn len(&self) {} }\nimpl B { fn len(&self) {} }";
    let call = calls.find("x.len()").unwrap();
    let name = methods.find("len").unwrap();
    let script = format!("printf 'method\\tsrc/lib.rt\\t{call}\\t{}\\tsrc/types.rt\\t{name}\\t{}\\n' > \"$1\"
        printf 'warning: checked\\n --> src/lib.rt:1:1\\n'", call + 7, name + 3);
    for (caller, target) in [("\u{feff}", ""), ("", "\u{feff}"), ("\u{feff}", "\u{feff}")] {
        let types = format!("{target}{methods}");
        let mut editor = Editor::new(&["sh", "-c", &script, "check", "{analysis}"], &[("src/lib.rt", ""), ("src/types.rt", &types)]);
        let uri = editor.folder.uri("src/lib.rt");
        editor.open("src/lib.rt", &format!("{caller}{calls}"));
        assert!(editor.check()[0].contains("checked"));
        let column = caller.encode_utf16().count() + call + 3;
        let place = format!(r#"{{"textDocument":{{"uri":"{uri}"}},"position":{{"line":0,"character":{column}}}}}"#);
        let answer = editor.ask("textDocument/definition", &place);
        assert_eq!(answer.matches("start").count(), 1, "{answer}");
        let start = target.encode_utf16().count() + name;
        assert!(answer.contains(&format!(r#""start":{{"line":0,"character":{start}}}"#)), "{answer}");
        assert_eq!(reference_starts(&mut editor, &uri, 0, column, true), [(0, column - 1), (0, start)]);
    }
}

#[test]
fn a_check_can_read_modules_that_name_search_skips() {
    for name in ["target", "node_modules", ".hidden"] {
        let path = format!("{name}/mod.rt");
        let folder = Folder::new(&[("lib.rt", ""), (&path, "pub type Picked = A;")]);
        let mut workspace = Workspace::default();
        workspace.root = folder.0.clone();
        assert_eq!(workspace.files(), [folder.0.join("lib.rt")]);
        let checked = workspace.snapshot(&folder.0).unwrap();
        fs::write(folder.0.join(path), "pub type Picked = Other;").unwrap();
        assert!(!workspace.unchanged(&folder.0, &checked), "{name}");
    }
}

#[cfg(unix)]
#[test]
fn a_change_on_disk_invalidates_method_answers() {
    let source = "mod model;\nimpl A { fn len(&self) {} }\nimpl B { fn len(&self) {} }\nfn f(x: &model::Picked) { x.len(); }";
    let call = source.find("x.len()").unwrap();
    let record = |at: usize| {
        let end = call + "x.len()".len();
        let stop = at + "len".len();
        format!("method\tsrc/lib.rt\t{call}\t{end}\tsrc/lib.rt\t{at}\t{stop}\n")
    };
    let a = record(source.find("len").unwrap());
    let b = record(source.rfind("len(&self)").unwrap());
    let script = format!("if grep -q '= A' src/model.rt; then printf '%s' '{a}'; else printf '%s' '{b}'; fi > \"$1\"
        printf 'warning: checked\\n --> src/lib.rt:1:1\\n'");
    let files = [("src/lib.rt", ""), ("src/model.rt", "pub type Picked = A;")];
    let mut editor = Editor::new(&["sh", "-c", &script, "check", "{analysis}"], &files);
    let uri = editor.folder.uri("src/lib.rt");
    let column = source.lines().last().unwrap().find("len").unwrap();
    let place = format!(r#"{{"textDocument":{{"uri":"{uri}"}},"position":{{"line":3,"character":{column}}}}}"#);
    editor.open("src/lib.rt", source);
    assert!(editor.check()[0].contains("checked"));
    // The editor's copy of lib.rt still takes precedence.
    fs::write(editor.folder.0.join("src/lib.rt"), "on disk").unwrap();
    let definition = |editor: &mut Editor| editor.ask("textDocument/definition", &place);
    let first = definition(&mut editor);
    assert_eq!(first.matches("start").count(), 1);
    assert!(first.contains(r#""line":1"#));

    // Neither the call nor the two declarations move. The editor sends no notification.
    let model = editor.folder.0.join("src/model.rt");
    let replacement = editor.folder.0.join("replacement");
    fs::write(&replacement, "pub type Picked = B;").unwrap();
    fs::rename(replacement, &model).unwrap();
    assert_eq!(editor.ask("textDocument/hover", &place).matches("fn len").count(), 2);
    assert_eq!(definition(&mut editor).matches("start").count(), 2);
    assert!(editor.check()[0].contains("checked"));
    let second = definition(&mut editor);
    assert_eq!(second.matches("start").count(), 1);
    assert!(second.contains(r#""line":2"#));

    // A search from A's declaration must also notice a change on disk.
    let name = source.lines().nth(1).unwrap().find("len").unwrap();
    assert!(reference_starts(&mut editor, &uri, 1, name, false).is_empty());
    fs::write(&model, "pub type Picked = A;\n\n").unwrap();
    assert_eq!(reference_starts(&mut editor, &uri, 1, name, false), [(3, column)]);
    assert!(editor.check()[0].contains("checked"));

    // The change can also arrive between starting the check and using its result.
    editor.tell("textDocument/didSave", "src/lib.rt", "}");
    let early = editor.server.tick(editor.now + PAUSE);
    fs::write(model, "pub type Picked = B;\n").unwrap();
    if early.is_empty() {
        assert!(editor.check()[0].contains("checked"));
    }
    assert_eq!(definition(&mut editor).matches("start").count(), 2);
}

#[cfg(unix)]
#[test]
fn a_command_that_refuses_a_linked_target_checks_a_package_that_was_built() {
    // As `cargo rattle check` does: it refuses a link, and deletes what an earlier run left.
    let check = ["sh", "-c", "if test -L target; then echo 'target is a link'; exit 1; fi
        rm -rf target/check; mkdir -p target/check; echo \"error: $(cat src/main.rt)\"; echo ' --> src/main.rt:1:1'; exit 1"];
    let mut editor = Editor::new(&check, &[("Rattle.json", "{}"), ("src/main.rt", "old"), ("target/check/keep", "mine")]);
    editor.open("src/main.rt", "new");
    let messages = editor.check();
    assert!(messages[0].contains(r#""message":"new""#), "{messages:?}");
    assert_eq!(fs::read_to_string(editor.folder.0.join("target/check/keep")).unwrap(), "mine");
}

#[test]
fn a_change_at_the_end_of_the_copy_starts_no_command() {
    let start = |stop| launch(&["/no/such/program".to_owned()], Shadow::bare().unwrap(), &AtomicBool::new(stop));
    // The second one gets as far as its start, which fails here.
    assert_eq!(start(true).err().unwrap().kind(), io::ErrorKind::Interrupted);
    assert_ne!(start(false).err().unwrap().kind(), io::ErrorKind::Interrupted);
}

#[cfg(unix)]
#[test]
fn a_change_stops_the_check_of_the_old_text() {
    let folder = Folder::new(&[]);
    let began = folder.0.join("began");
    let slow = format!("grep -q slow src/lib.rt && echo $$ > '{}' && sleep 30; echo \"error: $(cat src/lib.rt)\"; echo ' --> src/lib.rt:1:1'; exit 1", began.display());
    let mut editor = Editor::new(&["sh", "-c", &slow], &[("src/lib.rt", "")]);
    editor.open("src/lib.rt", "slow");
    editor.start();
    let program = || fs::read_to_string(&began).unwrap_or_default();
    let limit = Instant::now() + LONGEST_START;
    while !program().ends_with('\n') {
        assert!(Instant::now() < limit, "the command did not start");
        assert_eq!(editor.server.tick(editor.now), []);
    }
    let begin = Instant::now();
    editor.change("src/lib.rt", "quick");
    assert!(!process::Command::new("sh").args(["-c", &format!("kill -0 {}", program())]).output().unwrap().status.success());
    let messages = editor.check();
    assert!(messages[0].contains(r#""message":"quick""#), "{messages:?}");
    assert!(begin.elapsed() < Duration::from_secs(20));
}

#[cfg(unix)]
#[test]
fn a_check_that_can_not_run_says_so() {
    let mut editor = Editor::new(&["/no/such/program"], &[("src/lib.rt", "")]);
    editor.open("src/lib.rt", "");
    let messages = editor.check();
    assert!(messages[0].contains("window/showMessage") && messages[0].contains("could not run"), "{messages:?}");

    // A failure with no place is passed on, and is not taken for a crate without errors.
    let mut editor = Editor::new(&["sh", "-c", "echo 'error: no such crate: core'; exit 1"], &[("src/lib.rt", "")]);
    editor.open("src/lib.rt", "");
    let messages = editor.check();
    assert!(messages[0].contains("window/logMessage") && messages[0].contains("no such crate: core"), "{messages:?}");

    // A warning has a place, but it does not explain why the check failed.
    let check = ["sh", "-c", "if grep -q x src/lib.rt; then echo 'warning: unused variable'; echo ' --> src/lib.rt:1:1'; fi
        echo 'error: could not write output'; exit 1"];
    let mut editor = Editor::new(&check, &[("src/lib.rt", "x")]);
    editor.open("src/lib.rt", "x");
    let messages = editor.check();
    assert!(messages.iter().any(|m| m.contains("window/logMessage") && m.contains("could not write output")), "{messages:?}");
    assert!(messages.iter().any(|m| m.contains("publishDiagnostics") && m.contains("unused variable")), "{messages:?}");

    // With no places at all, the check leaves the previous diagnostics alone.
    editor.change("src/lib.rt", "");
    let messages = editor.check();
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(messages[0].contains("window/logMessage"), "{messages:?}");
}

#[test]
fn hover_uses_the_first_supported_format() {
    let text = "struct A {\n    /// First.\n    x: u8,\n}\nstruct B { x: u16 }\nfn f(p: A) { p.x; }";
    let plain = ("plaintext", "x: u8\n\nFirst.\n\nx: u16");
    let markdown = ("markdown", "```rust\nx: u8\n```\n\nFirst.\n\n---\n\n```rust\nx: u16\n```");
    for (formats, (kind, value)) in [
        (r#"["plaintext"]"#, plain),
        (r#"["plaintext","markdown"]"#, plain),
        (r#"["markdown","plaintext"]"#, markdown),
        (r#"["other","plaintext"]"#, plain),
        (r#"["other"]"#, markdown),
        ("[]", markdown),
    ] {
        let mut editor = Editor { server: Server::new(Vec::new()), folder: Folder::new(&[]), now: Instant::now() };
        let can = format!(r#"{{"textDocument":{{"hover":{{"contentFormat":{formats}}}}}}}"#);
        let root = uri_of(&editor.folder.0).unwrap();
        editor.ask("initialize", &format!(r#"{{"rootUri":"{root}","capabilities":{can}}}"#));
        editor.open("lib.rt", text);
        let uri = editor.folder.uri("lib.rt");
        let place = format!(r#"{{"textDocument":{{"uri":"{uri}"}},"position":{{"line":5,"character":15}}}}"#);
        let answer = json::decode(&editor.ask("textDocument/hover", &place)).unwrap();
        let contents = answer.get("result").unwrap().get("contents").unwrap();
        assert_eq!(contents.get("kind").and_then(Value::as_str), Some(kind), "{formats}");
        assert_eq!(contents.get("value").and_then(Value::as_str), Some(value), "{formats}");
    }
}

#[test]
fn workspace_search_can_be_cancelled_while_the_editor_keeps_working() {
    let mut editor = Editor::new(&[], &[]);
    editor.open("a.rt", "fn first() {}");
    let search = br#"{"id":"find","method":"workspace/symbol","params":{"query":""}}"#;
    assert!(editor.server.read(search).is_empty());
    let keep = br#"{"id":2,"method":"workspace/symbol","params":{"query":""}}"#;
    assert!(editor.server.read(keep).is_empty());
    editor.change("a.rt", "fn second() {}");
    let place = format!(r#"{{"textDocument":{{"uri":"{}"}}}}"#, editor.folder.uri("a.rt"));
    assert!(editor.ask("textDocument/documentSymbol", &place).contains("second"));
    let cancel = br#"{"method":"$/cancelRequest","params":{"id":"find"}}"#;
    let replies = editor.server.read(cancel);
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0].get("id").unwrap().as_str(), Some("find"));
    assert!(json::encode(&replies[0]).contains("-32800"));
    assert!(editor.server.read(cancel).is_empty());
    let kept = editor.wait();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].get("id"), Some(&Value::Number(2.0)));
    assert!(json::encode(&kept[0]).contains("first"));
    let next = editor.ask("workspace/symbol", r#"{"query":""}"#);
    assert!(next.contains("second") && !next.contains("first"), "{next}");
}

#[test]
fn a_search_checks_the_open_file_even_when_its_name_is_reused() {
    let folder = Folder::new(&[("a.rt", "fn old() {}")]);
    let name = folder.0.join("a.rt");
    let moved = folder.0.join("moved.rt");
    let file = crate::workspace::open_for_search(&name).unwrap();
    fs::rename(&name, &moved).unwrap();
    fs::write(&name, "fn new() {}").unwrap();
    assert_eq!(crate::workspace::opened_path(&file), Some(moved));
}

#[test]
fn shutdown_answers_each_pending_search_once() {
    let mut editor = Editor::new(&[], &[]);
    let server = &mut editor.server;
    for id in ["1", "2"] {
        let query = format!(r#"{{"id":{id},"method":"workspace/symbol","params":{{"query":"x"}}}}"#);
        assert!(server.read(query.as_bytes()).is_empty());
    }
    let answers = server.read(br#"{"id":"end","method":"shutdown"}"#);
    assert_eq!(answers.len(), 3);
    for (answer, id) in answers.iter().zip([1.0, 2.0]) {
        assert_eq!(answer.get("id"), Some(&Value::Number(id)));
        assert!(json::encode(answer).contains("-32800"));
    }
    assert_eq!(answers[2].get("id").unwrap().as_str(), Some("end"));
    assert_eq!(answers[2].get("result"), Some(&Value::Null));
    assert!(server.read(br#"{"method":"$/cancelRequest","params":{"id":1}}"#).is_empty());
    assert!(server.tick(Instant::now()).is_empty());
}

#[test]
fn workspace_search_limits_waiting_snapshots_and_reuses_cancelled_slots() {
    let mut editor = Editor::new(&[], &[]);
    editor.open("a.rt", "fn first() {}");
    let search = |id| format!(r#"{{"id":{id},"method":"workspace/symbol","params":{{"query":""}}}}"#);
    // No tick between these messages, even if the worker has finished.
    for id in 0..16 {
        assert!(editor.server.read(search(id).as_bytes()).is_empty());
    }
    let full = editor.server.read(search(16).as_bytes());
    assert_eq!(full.len(), 1);
    assert_eq!(full[0].get("id"), Some(&Value::Number(16.0)));
    assert!(json::encode(&full[0]).contains("-32803"));
    let cancel = br#"{"method":"$/cancelRequest","params":{"id":0}}"#;
    let cancelled = editor.server.read(cancel);
    assert_eq!(cancelled.len(), 1);
    assert_eq!(cancelled[0].get("id"), Some(&Value::Number(0.0)));
    assert!(editor.server.read(search(17).as_bytes()).is_empty());
}

#[cfg(unix)]
#[test]
fn opening_a_search_result_does_not_wait_for_a_pipe_writer() {
    let folder = Folder::new(&[]);
    let path = folder.0.join("pipe.rt");
    assert!(process::Command::new("mkfifo").arg(&path).status().unwrap().success());
    // A pipe can take the place of a regular file after its metadata was checked.
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let file = crate::workspace::open_for_search(&path).unwrap();
        send.send(file.metadata().unwrap().is_file()).unwrap();
    });
    assert_eq!(receive.recv_timeout(Duration::from_secs(10)), Ok(false));
}

#[cfg(unix)]
#[test]
fn a_closed_file_must_still_belong_to_the_folder_when_read() {
    use std::os::unix::fs::symlink;
    let folder = Folder::new(&[("src/a.rt", "fn here() {}")]);
    let other = Folder::new(&[("a.rt", "fn there() {}")]);
    let mut workspace = Workspace::default();
    workspace.root = folder.0.clone();
    let files = workspace.symbol_files();
    assert_eq!(files, [folder.0.join("src/a.rt")]);
    assert_eq!(workspace.outline(&files[0]).unwrap()[0].name, "here");
    fs::rename(folder.0.join("src"), folder.0.join("old")).unwrap();
    symlink(&other.0, folder.0.join("src")).unwrap();
    assert!(workspace.outline(&files[0]).is_none());
}

#[test]
fn workspace_symbols_find_names_in_other_files_and_unsaved_text() {
    let mut editor = Editor::new(&[], &[
        ("a.rt", "fn on_disk() {}"),
        ("src/b.rs", "struct P;\nimpl P { /*𝄞*/ fn find_book(&self) {} }"),
        ("target/c.rt", "fn find_book() {}"),
        (".hidden/d.rt", "fn find_book() {}"),
        ("notes.txt", "fn find_book() {}"),
    ]);
    editor.open("a.rt", "fn find_book() {}");
    let query = r#"{"query":"fB"}"#;
    let answer = editor.ask("workspace/symbol", query);
    assert_eq!(answer.matches(r#""name":"find_book""#).count(), 2, "{answer}");
    for (file, kind) in [("a.rt", 12), ("src/b.rs", 6)] {
        let uri = editor.folder.uri(file);
        assert!(answer.contains(&format!(r#""kind":{kind},"location":{{"uri":"{uri}""#)), "{answer}");
    }
    assert!(answer.contains(r#""containerName":"impl P""#), "{answer}");
    assert!(answer.contains(r#""start":{"line":1,"character":19},"end":{"line":1,"character":28}"#), "{answer}");
    assert!(editor.ask("workspace/symbol", r#"{"query":"bf"}"#).contains(r#""result":[]"#));
    editor.change("a.rt", "fn search() {}");
    assert_eq!(editor.ask("workspace/symbol", query).matches("find_book").count(), 1);
    assert!(editor.ask("workspace/symbol", r#"{"query":"search"}"#).contains(r#""name":"search""#));
    let disk = r#"{"query":"on_disk"}"#;
    assert!(editor.ask("workspace/symbol", disk).contains(r#""result":[]"#));
    editor.change("a.rt", "fn новое() {}");
    assert!(editor.ask("workspace/symbol", r#"{"query":"НВО"}"#).contains(r#""name":"новое""#));
    editor.tell("textDocument/didClose", "a.rt", "}");
    assert!(editor.ask("workspace/symbol", disk).contains(r#""name":"on_disk""#));
    fs::write(editor.folder.0.join("a.rt"), "fn changed_on_disk() {}").unwrap();
    assert!(editor.ask("workspace/symbol", disk).contains(r#""name":"changed_on_disk""#));
    fs::remove_file(editor.folder.0.join("a.rt")).unwrap();
    assert!(editor.ask("workspace/symbol", disk).contains(r#""result":[]"#));
    editor.open("target/ignored.rt", "fn find_book() {}");
    assert_eq!(editor.ask("workspace/symbol", query).matches(r#""location":"#).count(), 1);
}

#[test]
fn workspace_symbols_check_whether_the_folder_ignores_case() {
    let folder = Folder::new(&[("Work/a.rt", "fn saved() {}")]);
    let same = folder.0.join("work").is_dir();
    // On a case-sensitive disk even a link to the same file is outside the workspace.
    #[cfg(unix)]
    if !same {
        fs::create_dir(folder.0.join("work")).unwrap();
        std::os::unix::fs::symlink(folder.0.join("Work/a.rt"), folder.0.join("work/a.rt")).unwrap();
    }
    let root = folder.uri("Work");
    let mut editor = Editor { server: Server::new(Vec::new()), folder, now: Instant::now() };
    editor.ask("initialize", &format!(r#"{{"rootUri":"{root}"}}"#));
    editor.open("work/a.rt", "fn edited() {}");
    let all = r#"{"query":""}"#;
    let answer = editor.ask("workspace/symbol", all);
    assert_eq!(answer.matches(r#""location":"#).count(), 1, "{answer}");
    let (name, path) = if same { ("edited", "work/a.rt") } else { ("saved", "Work/a.rt") };
    assert!(answer.contains(name) && answer.contains(&editor.folder.uri(path)), "{answer}");
    editor.tell("textDocument/didClose", "work/a.rt", "}");
    assert!(editor.ask("workspace/symbol", all).contains("saved"));
}

#[cfg(unix)]
#[test]
fn workspace_symbols_use_the_buffer_opened_through_an_internal_link() {
    let mut editor = Editor::new(&[], &[("a.rt", "fn saved() {}")]);
    let alias = editor.folder.0.join("alias.rt");
    std::os::unix::fs::symlink(editor.folder.0.join("a.rt"), &alias).unwrap();
    editor.open("alias.rt", "fn edited() {}");
    let all = r#"{"query":""}"#;
    let answer = editor.ask("workspace/symbol", all);
    assert_eq!(answer.matches(r#""location":"#).count(), 1);
    assert!(answer.contains("edited") && answer.contains(&editor.folder.uri("alias.rt")), "{answer}");
    editor.tell("textDocument/didClose", "alias.rt", "}");
    assert!(editor.ask("workspace/symbol", all).contains("saved"));
}

#[test]
fn workspace_symbols_notice_a_replacement_with_the_same_length_and_time() {
    let mut editor = Editor::new(&[], &[("a.rt", "fn first() {}")]);
    let all = r#"{"query":""}"#;
    assert!(editor.ask("workspace/symbol", all).contains("first"));
    let old = editor.folder.0.join("a.rt");
    let new = editor.folder.0.join("new");
    fs::write(&new, "fn other() {}").unwrap();
    let time = old.metadata().unwrap().modified().unwrap();
    fs::File::options().write(true).open(&new).unwrap().set_modified(time).unwrap();
    fs::rename(new, old).unwrap();
    assert!(editor.ask("workspace/symbol", all).contains("other"));
}

#[test]
fn workspace_symbols_do_not_repeat_a_long_impl_head() {
    let mut editor = Editor::new(&[], &[]);
    let name = "X".repeat(32_000);
    let methods = "fn hit(&self) {} ".repeat(160);
    editor.open("a.rt", &format!("impl {name} {{ {methods} }}"));
    let answer = editor.ask("workspace/symbol", r#"{"query":"hit"}"#);
    assert_eq!(answer.matches(r#""name":"hit""#).count(), 160);
    assert!(answer.len() < 1 << 20);
}

#[test]
fn workspace_symbols_need_a_folder_and_limit_the_answer() {
    let mut editor = Editor { server: Server::new(Vec::new()), folder: Folder::new(&[]), now: Instant::now() };
    let answer = editor.ask("initialize", r#"{"rootUri":null}"#);
    assert!(answer.contains(r#""workspaceSymbolProvider":true"#), "{answer}");
    let all = r#"{"query":""}"#;
    assert!(editor.ask("workspace/symbol", all).contains(r#""result":[]"#));
    let mut editor = Editor::new(&[], &[("z.rt", "fn last() {}\nfn go() {}")]);
    let mut text = String::new();
    for i in 0..=crate::lookup::MAX_OFFERED {
        text.push_str(&format!("fn get_one_{i}() {{}}\n"));
    }
    editor.open("new.rt", &text);
    let answer = editor.ask("workspace/symbol", all);
    assert_eq!(answer.matches(r#""location":"#).count(), crate::lookup::MAX_OFFERED);
    assert!(editor.ask("workspace/symbol", r#"{"query":"last"}"#).contains(r#""name":"last""#));
    // An exact hit in a later file must survive a page of loose matches.
    let answer = editor.ask("workspace/symbol", r#"{"query":"GO"}"#);
    assert!(answer.contains(r#""result":[{"name":"go""#));
    assert_eq!(answer.matches(r#""location":"#).count(), crate::lookup::MAX_OFFERED);
}

#[test]
fn a_session_answers_each_request() {
    let mut editor = Editor::new(&[], &[("src/lib.rt", "")]);
    let uri = editor.folder.uri("src/lib.rt");
    let text = "/// Doc.\nfn go() {}\nfn f() { go(); }";
    editor.open("src/lib.rt", text);
    // With no check command, nothing is run.
    assert!(editor.server.tick(editor.now + PAUSE * 2).is_empty());
    let place = format!(r#"{{"textDocument":{{"uri":"{uri}"}},"position":{{"line":2,"character":10}}}}"#);
    let range = r#""range":{"start":{"line":1,"character":3},"end":{"line":1,"character":5}}"#;
    let answer = editor.ask("textDocument/definition", &place);
    assert!(answer.contains(&format!(r#""result":[{{"uri":"{uri}",{range}}}]"#)), "{answer}");
    let answer = editor.ask("textDocument/hover", &place);
    assert!(answer.contains("```rust\\nfn go()\\n```\\n\\nDoc."), "{answer}");
    let answer = editor.ask("textDocument/completion", &place);
    assert!(answer.contains(r#"{"label":"go","kind":3,"sortText":"1go","detail":"fn go()"}"#), "{answer}");

    let call = |character: usize| place.replace(r#""character":10"#, &format!(r#""character":{character}"#));
    assert!(editor.ask("textDocument/signatureHelp", &call(12)).contains(
        r##""result":{"signatures":[{"label":"fn go()","parameters":[],"documentation":{"kind":"markdown","value":"Doc."}}],"activeSignature":0,"activeParameter":0}"##
    ));
    assert!(editor.ask("textDocument/signatureHelp", &call(8)).contains(r#""result":null"#));

    assert!(editor.ask("textDocument/hover", "{}").contains(r#""result":null"#));
    let asked = |more: &str| format!("{},{more}}}", place.strip_suffix('}').unwrap());
    let used = r#""range":{"start":{"line":2,"character":9},"end":{"line":2,"character":11}}"#;
    let answer = editor.ask("textDocument/references", &place);
    assert!(answer.contains(range) && answer.contains(used), "{answer}");
    let answer = editor.ask("textDocument/references", &asked(r#""context":{"includeDeclaration":false}"#));
    assert!(!answer.contains(range) && answer.contains(used), "{answer}");
    let answer = editor.ask("textDocument/prepareRename", &place);
    assert!(answer.contains(&used.replace("\"range\"", "\"result\"")), "{answer}");
    let answer = editor.ask("textDocument/rename", &asked(r#""newName":"r#run""#));
    let edits = format!(r#""result":{{"changes":{{"{uri}":[{{{range},"newText":"run"}},{{{used},"newText":"run"}}]}}}}"#);
    assert!(answer.contains(&edits), "{answer}");
    for more in [r#""newName":"f""#, r#""newName":1"#] {
        let answer = editor.ask("textDocument/rename", &asked(more));
        assert!(answer.contains("-32803"), "{answer}");
    }
    // This editor has not said that it knows trees.
    let answer = editor.ask("textDocument/documentSymbol", &place);
    let whole = r#""range":{"start":{"line":1,"character":0},"end":{"line":1,"character":10}}"#;
    assert!(answer.contains(&format!(r#"{{"name":"go","kind":12,"location":{{"uri":"{uri}",{whole}}}}}"#)), "{answer}");
    let tree = r#"{"capabilities":{"textDocument":{"documentSymbol":{"hierarchicalDocumentSymbolSupport":true}}}}"#;
    let mut other = Editor { server: Server::new(Vec::new()), folder: Folder::new(&[]), now: Instant::now() };
    other.ask("initialize", tree);
    other.open("a.rt", text);
    let answer = other.ask("textDocument/documentSymbol", &format!(r#"{{"textDocument":{{"uri":"{}"}}}}"#, other.folder.uri("a.rt")));
    let selection = range.replace("\"range\"", "\"selectionRange\"");
    assert!(answer.contains(&format!(r#"{{"name":"go","kind":12,{whole},{selection},"children":[]}}"#)), "{answer}");

    assert!(editor.ask("textDocument/foldingRange", "{}").contains("-32601"));
    let answer = json::encode(&editor.server.read(b"{")[0]);
    assert!(answer.contains("-32700") && answer.contains(r#""id":null"#), "{answer}");
    assert!(editor.ask("shutdown", "null").contains(r#""result":null"#));
    assert!(editor.ask("textDocument/hover", &place).contains("-32600"));
}

#[cfg(unix)]
#[test]
fn a_copy_never_writes_to_the_workspace() {
    let folder = Folder::new(&[("src/lib.rt", "old")]);
    // The second is the same file where the disk takes capitals and small letters
    // for the same.
    for name in ["src/lib.rt", "src/LIB.rt"] {
        let texts = HashMap::from([(folder.0.join(name), "new".to_owned())]);
        let shadow = copied(&folder.0, &texts).unwrap();
        assert_eq!(fs::read_to_string(shadow.root().join(name)).unwrap(), "new");
        assert_eq!(fs::read_to_string(folder.0.join("src/lib.rt")).unwrap(), "old");
        // Many at once each get a folder of their own.
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| (0..50).for_each(|_| drop(copied(&folder.0, &texts).unwrap())));
            }
        });
    }
}

#[cfg(unix)]
#[test]
fn nothing_outside_the_workspace_is_read_for_a_request() {
    use std::os::unix::fs::symlink;
    let other = Folder::new(&[("a.rt", "fn go() {}"), ("b/c.rt", "fn stay() {}")]);
    let mut editor = Editor::new(&[], &[("src/lib.rt", "fn go() {}")]);
    symlink(&other.0, editor.folder.0.join("linked")).unwrap();
    symlink(other.0.join("a.rt"), editor.folder.0.join("src/a.rt")).unwrap();
    let inside = editor.folder.uri("src/lib.rt");
    let out = [other.uri("a.rt"), editor.folder.uri("linked/a.rt"), editor.folder.uri("src/a.rt"), format!("{inside}/../../../{}", other.0.join("a.rt").display())];
    let ask = |editor: &mut Editor, method: &str, uri: &str| {
        editor.ask(&format!("textDocument/{method}"), &format!(r#"{{"textDocument":{{"uri":"{uri}"}},"position":{{"line":0,"character":3}}}}"#))
    };
    for method in ["hover", "definition", "references", "completion", "documentSymbol"] {
        assert!(!ask(&mut editor, method, &inside).contains(r#""result":null"#), "{method}");
        for uri in &out {
            assert!(ask(&mut editor, method, uri).contains(r#""result":null"#), "{method} {uri}");
        }
    }
    // The editor has given the text of an open one, but not of what is beside it.
    let text = "fn go() { stay(); }";
    let open = format!(r#"{{"method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"{}","text":"{text}"}}}}}}"#, out[0]);
    editor.server.read(open.as_bytes());
    assert!(ask(&mut editor, "hover", &out[0]).contains("fn go()"));
    editor.open("linked/a.rt", "fn hidden() {}");
    let answer = editor.ask("workspace/symbol", r#"{"query":""}"#);
    assert_eq!(answer.matches(r#""location":"#).count(), 1, "{answer}");
    assert!(answer.contains(&inside), "{answer}");
    let of_stay = format!(r#"{{"textDocument":{{"uri":"{}"}},"position":{{"line":0,"character":12}}}}"#, out[0]);
    assert!(editor.ask("textDocument/definition", &of_stay).contains(r#""result":null"#));
}

/// Asks for a rename to `new` of the name at the start of a line's column.
fn ask_rename(editor: &mut Editor, uri: &str, character: usize) -> String {
    let place = format!(r#"{{"textDocument":{{"uri":"{uri}"}},"position":{{"line":0,"character":{character}}},"newName":"new"}}"#);
    let first = editor.ask("textDocument/prepareRename", &place);
    let answer = editor.ask("textDocument/rename", &place);
    // The editor hears of a refusal before the user has typed a name.
    assert_eq!(first.contains("-32803"), answer.contains("-32803"), "{first} {answer}");
    answer
}

#[cfg(unix)]
#[test]
fn a_rename_stays_in_the_workspace_and_off_unsaved_text() {
    use std::os::unix::fs::symlink;
    let refused = |answer: String, why: &str| assert!(answer.contains("-32803") && answer.contains(why), "{answer}");
    // An open file outside, whose folder has another one with the name.
    let other = Folder::new(&[("lib.rt", "fn go() {}"), ("b.rt", "fn f() { crate::go(); }")]);
    let mut editor = Editor::new(&[], &[("src/lib.rt", "")]);
    let open = |editor: &mut Editor, uri: &str, text: &str| {
        let open = format!(r#"{{"method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"{uri}","text":"{text}"}}}}}}"#);
        editor.server.read(open.as_bytes());
    };
    open(&mut editor, &other.uri("lib.rt"), "fn go() {}");
    refused(ask_rename(&mut editor, &other.uri("lib.rt"), 3), "not a file of the workspace");
    // A variable too, which is only ever in one file.
    open(&mut editor, &other.uri("lib.rt"), "fn go(x: u8) {}");
    refused(ask_rename(&mut editor, &other.uri("lib.rt"), 6), "not a file of the workspace");

    // The same through a link in the workspace.
    symlink(&other.0, editor.folder.0.join("linked")).unwrap();
    let linked = editor.folder.uri("linked/lib.rt");
    open(&mut editor, &linked, "fn go() {}");
    refused(ask_rename(&mut editor, &linked, 3), "not a file of the workspace");

    // An open file that the editor reached by a link, here one in a hidden folder,
    // which is not searched: its text is not the disk's.
    let mut editor = Editor::new(&[], &[("src/lib.rt", "pub fn go() {}"), ("src/a.rt", "")]);
    symlink(editor.folder.0.join("src"), editor.folder.0.join(".other")).unwrap();
    editor.open(".other/a.rt", "fn f() { crate::go(); }");
    let lib = editor.folder.uri("src/lib.rt");
    refused(ask_rename(&mut editor, &lib, 7), ".other/a.rt");
    // Also when the unsaved text no longer has the name.
    editor.open(".other/a.rt", "");
    fs::write(editor.folder.0.join("src/a.rt"), "fn f() { crate::go(); }").unwrap();
    refused(ask_rename(&mut editor, &lib, 7), ".other/a.rt");
    editor.tell("textDocument/didClose", ".other/a.rt", "}");
    fs::remove_file(editor.folder.0.join(".other")).unwrap();
    assert!(ask_rename(&mut editor, &lib, 7).contains(&editor.folder.uri("src/a.rt")));
    // Where the disk takes capitals and small letters for the same.
    if editor.folder.0.join("SRC").exists() {
        editor.open("SRC/a.rt", "");
        refused(ask_rename(&mut editor, &lib, 7), "SRC/a.rt");
    }
}

#[cfg(unix)]
#[test]
fn a_rename_is_refused_if_a_file_could_not_be_looked_at() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let other = Folder::new(&[("go.rt", "fn f() { go(); }"), ("no.rt", "fn f() {}"), ("go.antt", "a = go")]);
    let mut editor = Editor::new(&[], &[("src/lib.rt", "pub fn go() {}"), ("specs/Lib.antt", ""), ("src/deep/a.rt", "")]);
    let (root, lib) = (editor.folder.0.clone(), editor.folder.uri("src/lib.rt"));
    let mut check = |why: Option<&str>| {
        let answer = ask_rename(&mut editor, &lib, 7);
        match why {
            Some(why) => assert!(answer.contains("-32803") && answer.contains(why), "{why}: {answer}"),
            None => assert!(answer.contains(r#""newText":"new""#), "{answer}"),
        }
    };
    check(None);
    fs::write(root.join("src/b.rt"), b"// \xff\nfn f() { go(); }").unwrap();
    check(Some("src/b.rt"));
    // Without the name in it, it does not matter.
    fs::write(root.join("src/b.rt"), b"// \xff").unwrap();
    check(None);
    fs::File::create(root.join("src/b.rt")).unwrap().set_len((8 << 20) + 1).unwrap();
    check(Some("src/b.rt"));
    fs::remove_file(root.join("src/b.rt")).unwrap();

    symlink(other.0.join("no.rt"), root.join("src/b.rt")).unwrap();
    check(None);
    symlink(other.0.join("go.rt"), root.join("src/c.rt")).unwrap();
    check(Some("src/c.rt"));
    fs::remove_file(root.join("src/c.rt")).unwrap();
    symlink(other.0.join("go.antt"), root.join("specs/C.antt")).unwrap();
    check(Some("specs/C.antt"));
    fs::remove_file(root.join("specs/C.antt")).unwrap();
    symlink(&other.0, root.join("src/more")).unwrap();
    check(Some("src/more/go"));
    fs::remove_file(root.join("src/more")).unwrap();
    // A link that leads around, and one that leads nowhere.
    symlink(&root, root.join("src/around")).unwrap();
    symlink(root.join("gone.rt"), root.join("src/gone.rt")).unwrap();
    check(Some("src/around"));
    fs::remove_file(root.join("src/around")).unwrap();
    check(None);

    let deep = root.join("src/deep");
    fs::set_permissions(&deep, fs::Permissions::from_mode(0)).unwrap();
    // The superuser can read it all the same.
    let is_closed = fs::read_dir(&deep).is_err();
    if is_closed {
        check(Some("src/deep"));
    }
    fs::set_permissions(&deep, fs::Permissions::from_mode(0o700)).unwrap();
    check(None);
}

#[test]
fn a_rename_goes_by_the_unsaved_text_of_a_proof() {
    let mut editor = Editor::new(&[], &[("src/lib.rt", "fn go() {}"), ("specs/Lib.antt", "a = go")]);
    let lib = editor.folder.uri("src/lib.rt");
    assert!(ask_rename(&mut editor, &lib, 3).contains("a proof or spec has it"));
    editor.open("specs/Lib.antt", "a = b");
    assert!(ask_rename(&mut editor, &lib, 3).contains(r#""newText":"new""#));
    fs::write(editor.folder.0.join("specs/Lib.antt"), "a = b").unwrap();
    editor.open("specs/Lib.antt", "a = b\nb = go");
    assert!(ask_rename(&mut editor, &lib, 3).contains("specs/Lib.antt:2 a proof or spec has it"));
}

#[test]
fn a_rename_says_which_text_it_is_for() {
    let files = [("src/lib.rt", "pub fn go() {}"), ("src/a.rt", "fn f() { crate::go(); }"), ("src/b.rt", "fn f() { crate::go(); }")];
    let mut editor = Editor { server: Server::new(Vec::new()), folder: Folder::new(&files), now: Instant::now() };
    let root = uri_of(&editor.folder.0).unwrap();
    let can = r#"{"workspace":{"workspaceEdit":{"documentChanges":true}}}"#;
    editor.ask("initialize", &format!(r#"{{"rootUri":"{root}","capabilities":{can}}}"#));
    editor.tell("textDocument/didOpen", "src/lib.rt", r#","version":3,"text":"pub fn go() {}"}"#);
    // An editor that gives no version gets none back.
    editor.open("src/a.rt", "fn f() { crate::go(); }");
    let of = |editor: &Editor, path: &str, version: &str| format!(r#"{{"textDocument":{{"uri":"{}","version":{version}}},"edits":[{{"#, editor.folder.uri(path));
    let lib = editor.folder.uri("src/lib.rt");
    let answer = ask_rename(&mut editor, &lib, 7);
    for (path, version) in [("src/lib.rt", "3"), ("src/a.rt", "null"), ("src/b.rt", "null")] {
        assert!(answer.contains(&of(&editor, path, version)), "{path}: {answer}");
    }
    assert!(answer.contains(r#""result":{"documentChanges":[{"#) && !answer.contains(r#""changes""#), "{answer}");
    editor.tell("textDocument/didChange", "src/lib.rt", r#","version":4},"contentChanges":[{"text":"pub fn go() { }"}]"#);
    assert!(ask_rename(&mut editor, &lib, 7).contains(&of(&editor, "src/lib.rt", "4")));
}

/// Runs editor/tests.js in a folder.
#[cfg(unix)]
fn node(folder: &Path, words: &[&str]) {
    // This file is lsp/src/tests.rs; the extension is in lsp/editor.
    let script = Path::new(file!()).ancestors().nth(2).unwrap().join("editor/tests.js").canonicalize().unwrap();
    let mut node = process::Command::new("node");
    let out = node.arg(script).args(words).current_dir(folder).output().expect("node runs (the stack tests need Node.js)");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

#[cfg(unix)]
#[test]
fn the_editor_extension_shows_what_the_server_says() {
    let folder = Folder::new(&[("src/lib.rt", "")]);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    // The extension starts a script that passes its input and output on to here.
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let stream = stream.unwrap();
            let input = io::BufReader::new(stream.try_clone().unwrap());
            let script = format!("if grep -q 'let x =' src/lib.rt; then
                printf 'binding\\tsrc/lib.rt\\t13\\t14\\tu8\\n' > \"$1\"
            fi\n{}", COMPILER[2]);
            let command = ["sh", "-c", &script, "check", "{analysis}"];
            let server = Server::new(command.iter().map(|w| (*w).to_owned()).collect());
            sender.send(run(input, stream, server).unwrap()).unwrap();
        }
    });
    node(&folder.0, &["session", &port]);
    // It started two servers, and each was shut down as the protocol asks.
    for _ in 0..2 {
        assert_eq!(receiver.recv_timeout(Duration::from_secs(10)), Ok(true));
    }
    assert!(receiver.try_recv().is_err());
}

#[cfg(unix)]
#[test]
fn the_editor_grammar_knows_the_words_of_the_language() {
    let words: Vec<&str> = ["grammar"].into_iter().chain(crate::source::KEYWORDS).collect();
    node(Path::new("."), &words);
}

#[test]
fn the_server_ends_as_the_editor_asks() {
    let message = |text: &str| format!("Content-Length: {}\r\n\r\n{text}", text.len());
    let early = message(r#"{"id":1,"method":"textDocument/hover"}"#);
    let start = message(r#"{"id":2,"method":"initialize","params":{}}"#);
    let shutdown = message(r#"{"id":3,"method":"shutdown"}"#);
    let exit = message(r#"{"method":"exit"}"#);
    for (input, was_shut_down, answers) in [
        (format!("{early}{start}{shutdown}{exit}{start}"), true, 3),
        (format!("{start}{exit}"), false, 1),
        (start.clone(), false, 1),
    ] {
        let mut output = Vec::new();
        let ended = run(io::Cursor::new(input.into_bytes()), &mut output, Server::new(Vec::new())).unwrap();
        assert_eq!(ended, was_shut_down);
        let output = String::from_utf8(output).unwrap();
        assert_eq!(output.matches("Content-Length").count(), answers, "{output}");
        assert_eq!(output.contains("-32002"), answers == 3);
    }
}

#[test]
fn hover_over_a_declaration_with_wide_blanks_does_not_cut_one() {
    // The first line is indented by one byte, the second starts with a blank of three: moving the text
    // left by one byte cut that blank in two, and the server stopped.
    let text = "struct P {\n x: Map<u8,\n\u{3000}u8>,\n}\nfn f() { p.<|>x; }";
    let hovered = found(&[("src/lib.rt", text)]);
    assert_eq!(hovered.len(), 1);
    assert_eq!(hovered[0].code, "x: Map<u8,\n\u{3000}u8>");
    let text = "struct P {\n\tx: Map<u8,\n\u{a0}\u{a0}u8>,\n}\nfn f() { p.<|>x; }";
    assert_eq!(found(&[("src/lib.rt", text)])[0].code, "x: Map<u8,\n\u{a0}\u{a0}u8>");
}

#[test]
fn text_that_looks_ahead_from_each_word_is_read_in_one_pass() {
    // Each of these makes every word look for the end of a statement, an arm or a pattern, which is not
    // there: n words cost n * n steps, and a file of a megabyte kept the server busy for minutes.
    let n = 40_000;
    for word in ["fn ", "let ", "for ", "=> ", "a => ", "where ", "if let "] {
        let text = word.repeat(n);
        let (tell, hear) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let source = crate::source::Source::new(text);
            let _ = tell.send(source.tokens.len());
        });
        let tokens = hear.recv_timeout(std::time::Duration::from_secs(20));
        assert!(tokens.is_ok(), "{word:?} repeated {n} times was not read in 20 seconds");
    }
    // Code that someone wrote is nowhere near the limit.
    let code = "fn f(x: u8) {\nlet y = 1;\nfor z in x { match z { A(w) => w, _ => y } }\n}\n".repeat(2_000);
    let source = crate::source::Source::new(code);
    assert_eq!(source.binds.len(), 2_000 * 4, "x, y, z and w of each copy are found");
}
