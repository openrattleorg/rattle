// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(all(unix, panic = "unwind"))]
use std::process::Command;

use crate::names::{self, Crate};
use crate::run;
use crate::write::{self, Written};

/// The crate whose files are these, the root first.
fn read(files: &[(&str, &str)]) -> Result<Crate, String> {
    let files: BTreeMap<PathBuf, String> = files.iter().map(|(name, text)| (PathBuf::from(name), text.to_string())).collect();
    names::read_crate(Path::new("src/lib.rs"), &|file: &Path| Ok(files.get(file).cloned()))
}

fn header_of(files: &[(&str, &str)]) -> Written {
    write::header(&read(files).unwrap(), "sample")
}

fn header(source: &str) -> String {
    let written = header_of(&[("src/lib.rs", source)]);
    assert!(written.left_out.is_empty(), "{:?}", written.left_out);
    written.header
}

#[track_caller]
fn has(header: &str, line: &str) {
    assert!(header.lines().any(|found| found.trim_start() == line), "no line {line} in:\n{header}");
}

/// The declaration of `f`, an exported function with these parameters and this result.
fn declared(signature: &str) -> String {
    let source = format!("{TYPES}\n#[unsafe(no_mangle)]\npub extern \"C\" fn f{signature} {{ loop {{}} }}\n");
    let text = header(&source);
    text.lines().find(|line| line.ends_with(");") && line.contains("f(")).unwrap_or(&text).to_string()
}

/// `f` with this signature is left out for `reason`.
#[track_caller]
fn left_out(signature: &str, reason: &str) {
    let written = header_of(&[("src/lib.rs", &format!("{TYPES}\n#[unsafe(no_mangle)]\npub extern \"C\" fn f{signature} {{ loop {{}} }}\n"))]);
    assert!(written.left_out.len() == 1 && written.left_out[0].1.contains(reason), "{:?}", written.left_out);
    assert!(!written.header.contains("f(") && written.header.contains("\n * - `f`: "), "{}", written.header);
}

const TYPES: &str = "
use std::ffi::{c_char, c_int, c_long, c_void};
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::ptr::NonNull;
#[repr(C)] #[derive(Clone, Copy)] pub struct Pair { a: u8, b: f64 }
pub struct Hidden { list: Vec<u8> }
#[repr(C)] pub struct Of<T> { it: T }
#[repr(C)] pub struct Holds { it: Hidden }
#[repr(C)] pub struct Text { length: usize, bytes: [u8] }
#[repr(C)] pub struct Empty {}
#[repr(C, align(64))] pub struct Aligned { a: u8 }
#[repr(C)] pub union Either { a: u8, b: u32 }
#[repr(u8)] pub enum Shape { Dot, Circle(f32) }
#[repr(transparent)] pub struct Handle<'a>(NonNull<Hidden>, PhantomData<&'a Hidden>);
type Call = extern \"C\" fn(c_int) -> *const c_char;
";

#[test]
fn numbers_and_pointers_have_their_types_in_c() {
    for (signature, wanted) in [
        ("(a: u8, b: i16, c: u32, d: i64)", "void f(uint8_t a, int16_t b, uint32_t c, int64_t d);"),
        ("(a: usize, b: isize, c: bool, d: char)", "void f(size_t a, ptrdiff_t b, bool c, uint32_t d);"),
        ("(a: f32, b: f64) -> c_long", "long f(float a, double b);"),
        ("(a: std::ffi::c_uint) -> core::ffi::c_uchar", "unsigned char f(unsigned int a);"),
        ("() -> i128", "__int128 f(void);"),
        ("() -> !", "void f(void);"),
        ("(a: *const c_char, b: *mut c_void)", "void f(const char *a, void *b);"),
        ("(a: *const *mut u8, b: *mut *const u8)", "void f(uint8_t *const *a, const uint8_t **b);"),
        ("<'a>(a: &'a Pair, b: &'a mut Pair) -> &'a u8", "const uint8_t *f(const Pair *a, Pair *b);"),
        ("(a: NonNull<Pair>, b: Option<NonNull<Pair>>, c: Option<&Pair>)", "void f(Pair *a, Pair *b, const Pair *c);"),
        ("(a: *const [[u8; 3]; 2], b: &mut MaybeUninit<Pair>)", "void f(const uint8_t (*a)[2][3], Pair *b);"),
        ("(a: Pair, b: Handle<'_>, c: Option<Handle<'_>>) -> Pair", "Pair f(Pair a, Hidden *b, Hidden *c);"),
        ("(a: &[c_char], b: &mut [Pair])", "void f(const char *a, size_t a_len, Pair *b, size_t b_len);"),
        ("(a: &[u8], a_len: u8)", "void f(const uint8_t *a, size_t a_len, uint8_t a_len_);"),
        ("(_: u8, mut b: u8, (c, d): &(u8, u8))", "void f(uint8_t arg1, uint8_t b, const void *arg3);"),
        ("(a: *const Vec<u8>, b: *mut (u8, u8), c: &())", "void f(const void *a, void *b, const void *c);"),
    ] {
        assert_eq!(declared(signature), wanted, "{signature}");
    }
}

#[test]
fn a_function_pointer_is_declared_from_the_inside_out() {
    for (signature, wanted) in [
        ("(a: Call, b: Option<Call>)", "void f(const char *(*a)(int arg1), const char *(*b)(int arg1));"),
        ("(a: Option<unsafe extern \"C\" fn(at: *mut c_void, &[u8])>)", "void f(void (*a)(void *at, const uint8_t *arg2, size_t arg2_len));"),
        ("(a: &Call, b: *mut Call)", "void f(const char *(*const *a)(int arg1), const char *(**b)(int arg1));"),
        ("() -> Call", "const char *(*f(void))(int arg1);"),
        ("(a: &[Call; 2])", "void f(const char *(*const (*a)[2])(int arg1));"),
    ] {
        assert_eq!(declared(signature), wanted, "{signature}");
    }
}

#[test]
fn what_has_no_form_in_c_is_left_out_with_its_reason() {
    for (signature, reason) in [
        ("(a: Hidden)", "`Hidden`, which isn't `repr(C)`"),
        ("(a: Of<u8>)", "`Of`, which has a generic parameter"),
        ("(a: Holds)", "`Holds`, which holds `Hidden`"),
        ("(a: Either)", "a union"),
        ("(a: Aligned)", "repr(C, align(64))"),
        ("() -> Shape", "the result has `Shape`, which holds a variant with fields"),
        ("(a: Empty)", "no field"),
        ("(a: Box<u8>)", "`Box`"),
        ("(a: &str)", "a pointer to `str`"),
        ("(a: *const dyn Fn(u8) -> u8, b: u8)", "a pointer to a `dyn`"),
        ("(a: &Text)", "a pointer to `Text`, which ends with a slice"),
        ("(a: *const [u8])", "a pointer to a slice"),
        ("() -> &'static [u8]", "a pointer to a slice"),
        ("(a: fn(u8))", "isn't `extern \"C\"`"),
        ("(a: extern \"win64\" fn(u8))", "`extern \"win64\"`"),
        ("(a: Option<u8>)", "an `Option` of something other"),
        ("(a: Option<Option<&u8>>)", "an `Option` of something other"),
        ("(a: [u8; 4])", "an array by value"),
        ("() -> [u8; 4]", "an array by value"),
        ("(a: (u8, u8))", "the tuple `(u8, u8)`"),
        ("(a: ())", "takes no place"),
        ("(a: c_void)", "`c_void` by value"),
        ("(a: other::Thing)", "`other::Thing`, which is another crate's"),
        ("(a: crate::missing::Thing)", "which isn't found"),
        ("<T>(a: *const T)", "a generic parameter"),
        ("(#[cfg(unix)] a: u8)", "cfg(unix)"),
    ] {
        left_out(signature, reason);
    }
}

#[test]
fn only_what_is_exported_to_c_is_declared() {
    let written = header_of(&[(
        "src/lib.rs",
        "
        pub extern \"C\" fn inside(a: u8) {}
        #[unsafe(no_mangle)] pub extern \"C\" fn first() {}
        #[no_mangle] extern fn second() {}
        #[unsafe(export_name = \"third\")] unsafe extern \"C\" fn other() {}
        #[unsafe(no_mangle)] pub fn ours() {}
        #[unsafe(no_mangle)] extern \"win64\" fn theirs() {}
        #[cfg(unix)] #[unsafe(no_mangle)] extern \"C\" fn sometimes() {}
        #[cfg_attr(windows, unsafe(no_mangle))] extern \"C\" fn seldom() {}
        #[cfg(windows)] mod windows { #[unsafe(no_mangle)] extern \"C\" fn there() {} }
        #[cfg(windows)] mod absent;
        #[unsafe(export_name = \"a.b\")] extern \"C\" fn dotted() {}
        #[unsafe(no_mangle)] extern \"C\" fn double() {}
        pub struct S;
        impl S { #[unsafe(no_mangle)] pub extern \"C\" fn method() {} }
        unsafe extern \"C\" { fn imported(); }
        macro_rules! make { () => { #[unsafe(no_mangle)] extern \"C\" fn made() {} } }
        #[cfg(test)] mod tests { #[unsafe(no_mangle)] extern \"C\" fn tested() {} }
        #[cfg(test)] mod more_tests;
        ",
    )]);
    let calls: Vec<&str> = written.header.lines().filter(|line| line.ends_with(");")).collect();
    assert_eq!(calls, ["void first(void);", "void second(void);", "void third(void);"]);
    let names: Vec<&str> = written.left_out.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["ours", "theirs", "sometimes", "seldom", "a.b", "double", "method", "there"]);
    for (name, reason) in [("ours", "isn't `extern"), ("theirs", "win64"), ("sometimes", "cfg(unix)"), ("seldom", "cfg(windows)"), ("there", "cfg(windows)")] {
        assert!(written.left_out.iter().any(|(left, found)| left == name && found.contains(reason)), "{:?}", written.left_out);
    }
}

#[test]
fn a_contract_is_no_part_of_the_signature() {
    let text = header(
        "
        #[unsafe(no_mangle)]
        pub extern \"C\" fn half(n: u32) -> u32
            requires { n ≡ n }
            requires* { n ≡ n }
            ensures { result ≡ n }
        { if n > 1 { n / 2 } else { 0 } }
        #[unsafe(no_mangle)] pub extern \"C\" fn after<'a>(n: &'a u32) -> &'a u32 where 'a: 'a { n }
        ",
    );
    has(&text, "uint32_t half(uint32_t n);");
    has(&text, "const uint32_t *after(const uint32_t *n);");
}

#[test]
fn a_struct_has_its_fields_only_if_c_can_know_them() {
    let text = header(
        "
        #[repr(C)] pub struct Outer { inner: Inner, next: *mut Outer, rows: [[u8; 3]; WIDTH * 2], name: &'static [u8], end: std::marker::PhantomData<u8> }
        const WIDTH: usize = 2;
        #[repr(C)] pub struct Inner(pub u8, f32);
        #[repr(C)] pub struct Odd { a: u8, wide: Vec<u8> }
        pub struct Ours { a: u8 }
        #[unsafe(no_mangle)] extern \"C\" fn get(outer: &Outer, odd: &Odd, ours: &Ours) {}
        ",
    );
    has(&text, "uint8_t rows[4][3];");
    has(&text, "const uint8_t *name;");
    has(&text, "size_t name_len;");
    has(&text, "Outer *next;");
    has(&text, "float field1;");
    assert!(!text.contains("end;") && !text.contains("struct Odd {") && !text.contains("struct Ours {"), "{text}");
    assert!(text.contains("since it holds `Vec`. */\ntypedef struct Odd Odd;\n"), "{text}");
    // What a struct holds comes before it.
    assert!(text.find("struct Inner {").unwrap() < text.find("struct Outer {").unwrap(), "{text}");
}

#[test]
fn an_enum_is_its_integer_and_its_names() {
    let text = header(
        "
        const FIRST: i8 = -3;
        #[repr(i8)] pub enum Level { Low = FIRST, Mid, /** The most. */ High = 1 + 4 }
        #[repr(u64)] pub enum Big { Small, Large = 1 << 40 }
        #[repr(C)] pub enum Plain { Yes, No }
        #[unsafe(no_mangle)] extern \"C\" fn f(level: Level, big: Big, plain: Plain) {}
        ",
    );
    has(&text, "typedef int8_t Level;");
    has(&text, "Level_Low = -3,");
    has(&text, "Level_Mid = -2,");
    has(&text, "/** The most. */");
    has(&text, "Level_High = 5,");
    has(&text, "#define Big_Large ((Big)1099511627776ull)");
    has(&text, "} Plain;");
}

#[test]
fn a_name_means_what_its_module_says() {
    let root = "
        mod a;
        pub mod b { pub struct Point { hidden: u8 } pub use super::a::inner::Unit as Renamed; pub use self::Point as Own; }
        use a::*;
        use b::{self as c, Renamed};
        type Alias = c::Point;
        #[unsafe(no_mangle)] extern \"C\" fn from_glob(p: Point, u: Renamed) {}
        #[unsafe(no_mangle)] extern \"C\" fn from_alias(p: *const Alias, q: &c::Own) {}
    ";
    let a = "
        #[repr(C)] pub struct Point { x: u8 }
        pub mod inner;
        #[unsafe(no_mangle)] extern \"C\" fn upward(p: crate::a::Point, q: &super::b::Point, r: self::inner::Unit) {}
    ";
    let inner = "#[repr(C)] pub struct Unit { u: super::Point }";
    let written = header_of(&[("src/lib.rs", root), ("src/a.rs", a), ("src/a/inner.rs", inner)]);
    assert!(written.left_out.is_empty(), "{:?}", written.left_out);
    let text = written.header;
    has(&text, "void from_glob(Point p, Unit u);");
    // The two types of one name get two.
    has(&text, "void from_alias(const b_Point *p, const b_Point *q);");
    has(&text, "void upward(Point p, const b_Point *q, Unit r);");
    has(&text, "typedef struct b_Point b_Point;");
    // A crate's name isn't taken for the function or the type of that name, and nothing goes round in circles.
    let written = header_of(&[("src/lib.rs", "use log::log; use me::you as me; #[unsafe(no_mangle)] extern \"C\" fn f(a: log, b: me) {}")]);
    assert!(written.left_out[0].1.contains("`log::log`, which is another crate's"), "{:?}", written.left_out);
}

#[test]
fn a_name_that_depends_on_the_system_is_not_guessed() {
    let source = "
        mod a { #[repr(C)] pub struct It { x: u8 } #[repr(C)] pub struct Other { x: u8 } }
        #[cfg(unix)] use a::It;
        #[cfg(windows)] use a::Other as It;
        #[cfg(windows)] use a::*;
        #[unsafe(no_mangle)] extern \"C\" fn f(it: It) {}
        #[unsafe(no_mangle)] extern \"C\" fn g(it: Other) {}
        #[unsafe(no_mangle)] extern \"C\" fn h(it: *const It) {}
    ";
    let written = header_of(&[("src/lib.rs", source)]);
    assert_eq!(written.left_out.iter().map(|(name, _)| name.as_str()).collect::<Vec<&str>>(), ["f", "g"]);
    has(&written.header, "void h(const void *it);");
}

#[test]
fn each_module_has_one_file() {
    let root = "mod a; mod b { mod c; } #[path = \"else/where.rs\"] mod d;";
    let call = |name: &str| format!("#[unsafe(no_mangle)] extern \"C\" fn {name}() {{}}");
    let (a, c, d) = (call("a"), call("c"), call("d"));
    let text = header_of(&[("src/lib.rs", root), ("src/a/mod.rt", &a), ("src/b/c.rs", &c), ("src/else/where.rs", &d)]).header;
    for name in ["a", "c", "d"] {
        has(&text, &format!("void {name}(void);"));
    }
    let bad_mod = format!("{}: a `]` closes nothing", std::path::Path::new("src").join("a.rs").display());
    let missing_mod = format!("module a: no {}", std::path::Path::new("src").join("b.rs").display());
    for (files, reason) in [
        (vec![("src/lib.rs", "mod a;")], "module a: it has no file"),
        (vec![("src/lib.rs", "mod a;"), ("src/a.rs", ""), ("src/a/mod.rs", "")], "module a: both"),
        (vec![("src/lib.rs", "mod a;"), ("src/a.rs", "fn f() { (] }")], bad_mod.as_str()),
        (vec![("src/lib.rs", "/* /* */")], "a comment has no end"),
        (vec![("src/lib.rs", "#[path = \"b.rs\"] mod a;")], missing_mod.as_str()),
    ] {
        let error = read(&files).err().unwrap_or_default();
        assert!(error.contains(reason), "{error}");
    }
}

#[test]
fn constants_are_macros_with_their_value_and_width() {
    let text = header(
        "
        /// The most.
        pub const LIMIT: u64 = 1 << 3;
        pub const LEAST: i32 = i32::MIN;
        pub const LOWEST: i64 = -9_223_372_036_854_775_808;
        pub const MIXED: std::ffi::c_int = -(LIMIT as i32) * 2 + 0x10 - 7 % 4;
        pub const CAST: u8 = -1i32 as u8;
        pub const KEPT: u32 = (0xFFu8 >> 4) as u32;
        pub const LEFT: u8 = 10 - 3 - 2;
        pub const BYTE: u8 = 200;
        pub const WIDE: u32 = 4_000_000_000;
        pub const RATE: f32 = -1.5e3;
        pub const WHOLE: f64 = 2f64;
        pub const ON: bool = true;
        const PRIVATE: u8 = 1;
        pub const LOST: u32 = (1 << 9) as u32;
        pub const BITS: u32 = ((128 << 1) >> 1 | 1u8) as u32;
        pub const OVER: u8 = 0xFFu8 << 4;
        pub const NOT: u8 = !0;
        pub const TEXT: &str = \"a\";
        pub const ROUND: u8 = ROUND;
        pub const a: u8 = 1;
        pub const INT32_MAX: i32 = 1;
        pub const NULL: i32 = 1;
        #[unsafe(no_mangle)] extern \"C\" fn f(a: u8) {}
        ",
    );
    let macros: Vec<&str> = text.lines().filter(|line| line.starts_with("#define") && !line.ends_with("_H")).collect();
    assert_eq!(
        macros,
        [
            "#define LIMIT 8ull",
            "#define LEAST (-2147483647 - 1)",
            "#define LOWEST (-9223372036854775807ll - 1)",
            "#define MIXED (-3)",
            "#define CAST 255",
            "#define KEPT 15u",
            "#define LEFT 5",
            "#define BYTE 200",
            "#define WIDE 4000000000u",
            "#define RATE (-1.5e3f)",
            "#define WHOLE 2.0",
            "#define ON true",
        ]
    );
    has(&text, "/** The most. */");
}

#[test]
fn a_comment_cannot_be_ended_by_the_source() {
    let text = header("/// a */ int evil; /* b\n/// c\n#[unsafe(no_mangle)] extern \"C\" fn f(a: &u8) {}");
    assert!(text.contains("/**\n * a * / int evil; / * b\n * c\n *\n * Never null: `a`.\n */\nvoid f(const uint8_t *a);"), "{text}");
    let written = header_of(&[("src/lib.rs", "#[unsafe(export_name = \"a */ int evil; /*\")] extern \"C\" fn f() {}")]);
    assert_eq!(written.header.matches("*/").count(), 3, "{}", written.header);
}

#[test]
fn names_that_c_keeps_get_an_underscore() {
    let text = header(
        "
        #[repr(C)] pub struct class { r#new: u8, class: u8, int32_t: u8 }
        #[repr(C)] pub struct point { x: u8 }
        #[unsafe(no_mangle)] extern \"C\" fn point(template: class, point: point, r#struct: u8) {}
        ",
    );
    has(&text, "void point(class_ template_, point_ point, uint8_t struct_);");
    has(&text, "uint8_t new_;");
    has(&text, "uint8_t class__;");
    has(&text, "uint8_t int32_t_;");
}

#[test]
fn text_that_only_looks_like_code_is_no_code() {
    let text = header(
        "
        // #[unsafe(no_mangle)] extern \"C\" fn a() {}
        /* /* */ #[unsafe(no_mangle)] extern \"C\" fn b() {} */
        const C: &str = \"}} #[unsafe(no_mangle)] extern \\\"C\\\" fn c() {}\";
        const D: &str = r#\"\" } #[unsafe(no_mangle)] extern \"C\" fn d() {}\"#;
        const E: (char, char, u8, &[u8]) = ('}', '\\'', b'{', b\"{\");
        fn g<'a>(it: &'a str) -> impl Fn() + 'a { move || { let _ = (1..2, 1.0, it); } }
        type Big = dyn Fn(u8) -> u8;
        thread_local! { static X: u8 = const { 0 }; }
        static Y: u8 = { 1 };
        #[unsafe(no_mangle)] extern \"C\" fn last() {}
        ",
    );
    assert_eq!(text.lines().filter(|line| line.ends_with(");")).collect::<Vec<&str>>(), ["void last(void);"]);
}

#[test]
fn deep_nesting_ends() {
    let deep = |open: &str, close: &str| format!("{}{}{}", open.repeat(5000), "u8", close.repeat(5000));
    for source in [
        format!("#[unsafe(no_mangle)] extern \"C\" fn f(a: {}) {{}}", deep("&", "")),
        format!("#[unsafe(no_mangle)] extern \"C\" fn f(a: {}) {{}}", deep("(", ")")),
        format!("#[unsafe(no_mangle)] extern \"C\" fn f(a: *const [u8; {}]) {{}}", deep("(", ")").replace("u8", "1")),
    ] {
        let written = header_of(&[("src/lib.rs", &source)]);
        assert_eq!(written.left_out.len() + written.header.matches("\nvoid f(").count(), 1, "{:.60}", source);
    }
    let _ = header_of(&[("src/lib.rs", &format!("use {};", deep("{", "}")))]);
    let _ = header_of(&[("src/lib.rs", &deep("mod a {", "}").replace("u8", ""))]);
    let deep_attr = format!("#[{}no_mangle{}] extern \"C\" fn f() {{}}", "cfg_attr(all(), ".repeat(70), ")".repeat(70));
    assert!(crate::parse::read(&deep_attr).is_err());
}

#[test]
fn modules_that_bring_in_each_other_are_searched_once() {
    let mut source = String::from("pub struct Last; #[unsafe(no_mangle)] extern \"C\" fn f(a: &m0::Last, b: *const m0::Absent) {}\n");
    for module in 0..40 {
        source.push_str(&format!("pub use m{module}::*;\nmod m{module} {{ pub use super::*; "));
        for other in 0..40 {
            source.push_str(&format!("pub use super::m{other}::*; "));
        }
        source.push_str("}\n");
    }
    has(&header(&source), "void f(const Last *a, const void *b);");
}

fn words(line: &str) -> Vec<String> {
    line.split(' ').filter(|word| !word.is_empty()).map(|word| word.to_string()).collect()
}

#[test]
fn the_command_line_names_one_crate() {
    let read = run::arguments(&words("app -o app.h --verify")).unwrap();
    assert!(read.place == "app" && read.output == Some("app.h".to_string()) && read.verify);
    for (line, reason) in [("", "no crate"), ("a b", "more than one"), ("a -o", "needs a file"), ("a --all", "unknown option"), ("a --verify", "needs the header")] {
        assert!(run::arguments(&words(line)).unwrap_err().contains(reason), "{line}");
    }
}

fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("cbindgen-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("src")).unwrap();
    folder
}

#[test]
fn a_header_that_is_out_of_date_is_found() {
    let folder = folder("verify");
    let root = folder.join("src/lib.rt");
    fs::write(&root, "#[unsafe(no_mangle)] extern \"C\" fn one() {}").unwrap();
    let there = folder.join("a.h").display().to_string();
    let first = run::generate(&folder).unwrap().header;
    assert_eq!(run::generate(&root).unwrap().header, first);
    fs::write(&there, first.replace('\n', "\r\n")).unwrap();
    assert_eq!(run::verify(&there, &first), Ok(()));
    fs::write(&root, "#[unsafe(no_mangle)] extern \"C\" fn two() {}").unwrap();
    assert!(run::verify(&there, &run::generate(&folder).unwrap().header).unwrap_err().contains("write it again"));
    fs::write(&root, "extern \"C\" fn one() {}").unwrap();
    assert!(run::generate(&folder).err().unwrap_or_default().contains("exports no function"));
    fs::remove_dir_all(&folder).unwrap();
}

#[cfg(all(unix, panic = "unwind"))]
fn succeeds(command: &mut Command) -> String {
    let done = command.output().unwrap();
    assert!(done.status.success(), "{command:?}\n{}", String::from_utf8_lossy(&done.stderr));
    String::from_utf8_lossy(&done.stdout).to_string()
}

/// C, which has only the header, calls a crate that rustc builds.
#[cfg(all(unix, panic = "unwind"))]
#[test]
fn a_c_program_calls_the_crate_through_the_header() {
    let folder = folder("calls");
    fs::write(folder.join("src/lib.rs"), CALLED).unwrap();
    fs::write(folder.join("main.c"), CALLER).unwrap();
    let written = run::generate(&folder).unwrap();
    assert!(written.left_out.is_empty(), "{:?}", written.left_out);
    fs::write(folder.join("called.h"), &written.header).unwrap();
    for (language, standard) in [("c", "-std=c99"), ("c", "-std=gnu17"), ("c++", "-std=c++11")] {
        succeeds(Command::new("cc").args(["-x", language, standard, "-fsyntax-only", "-Wall", "-Wextra", "-Werror"]).arg(folder.join("called.h")));
    }
    let library = folder.join("libcalled.a");
    succeeds(Command::new("rustc").args(["--edition", "2024", "--crate-type", "staticlib", "-A", "warnings", "-o"]).arg(&library).arg(folder.join("src/lib.rs")));
    let program = folder.join("main");
    let mut link = Command::new("cc");
    link.args(["-Wall", "-Werror", "-o"]).arg(&program).arg(folder.join("main.c")).arg(&library).args(["-lpthread", "-ldl", "-lm"]);
    succeeds(&mut link);
    assert_eq!(succeeds(&mut Command::new(&program)), "ok\n");
    fs::remove_dir_all(&folder).unwrap();
}

#[cfg(all(unix, panic = "unwind"))]
const CALLED: &str = r#"
use std::ffi::{c_int, c_void, CStr, c_char};
pub const SIZE: usize = 5;
pub const MOST: i64 = i64::MAX;
pub struct Store { items: Vec<i64> }
#[repr(C)] #[derive(Clone, Copy)]
pub struct Mixed { a: u8, b: f64, c: [i16; SIZE], kind: Kind, d: Small }
#[repr(C)] #[derive(Clone, Copy)] pub struct Small { x: f32, y: f32 }
#[repr(u8)] #[derive(Clone, Copy, PartialEq)] pub enum Kind { None, Some = 200, Last }
type Each = extern "C" fn(*mut c_void, i64) -> bool;

#[unsafe(no_mangle)] pub extern "C" fn store_new() -> Box2 { Box2(std::ptr::NonNull::from(Box::leak(Box::new(Store { items: Vec::new() })))) }
#[repr(transparent)] pub struct Box2(std::ptr::NonNull<Store>);
#[unsafe(no_mangle)] pub extern "C" fn store_free(store: Option<Box2>) -> bool { store.is_some_and(|it| { drop(unsafe { Box::from_raw(it.0.as_ptr()) }); true }) }
#[unsafe(no_mangle)] pub extern "C" fn store_add(store: &mut Store, values: &[i64]) -> usize { store.items.extend_from_slice(values); store.items.len() }
#[unsafe(no_mangle)] pub extern "C" fn store_each(store: &Store, each: Option<Each>, data: *mut c_void) -> c_int {
    let Some(each) = each else { return -1 };
    store.items.iter().take_while(|it| each(data, **it)).count() as c_int
}
#[unsafe(export_name = "mixed_next")] pub extern "C" fn next(it: Mixed, by: &Mixed) -> Mixed {
    let mut c = it.c; c[4] += by.c[4];
    Mixed { a: it.a + 1, b: it.b * by.b, c, kind: if it.kind == Kind::Some { Kind::Last } else { Kind::None }, d: it.d }
}
#[unsafe(no_mangle)] pub extern "C" fn swapped(it: Small) -> Small { Small { x: it.y, y: it.x } }
#[unsafe(no_mangle)] pub unsafe extern "C" fn length(text: *const c_char) -> usize { unsafe { CStr::from_ptr(text) }.to_bytes().len() }
#[unsafe(no_mangle)] pub extern "C" fn mixed_size() -> usize { std::mem::size_of::<Mixed>() }
"#;

#[cfg(all(unix, panic = "unwind"))]
const CALLER: &str = r#"
#include "called.h"
#include <stdio.h>
#define CHECK(is) do { if (!(is)) { printf("line %d\n", __LINE__); return 1; } } while (0)
static bool add(void *data, int64_t value) { *(int64_t *)data += value; return value != 3; }
int main(void) {
    Store *store = store_new();
    int64_t values[] = {1, 2, 3, MOST}, sum = 0;
    CHECK(store_add(store, values, 4) == 4 && store_add(store, values, 0) == 4);
    CHECK(store_each(store, add, &sum) == 2 && sum == 6 && store_each(store, NULL, NULL) == -1);
    CHECK(store_free(store) && !store_free(NULL));
    Mixed one = {250, 1.5, {1, 2, 3, 4, 5}, Kind_Some, {1, 2}}, two = one;
    two.b = 4;
    Mixed next = mixed_next(one, &two);
    CHECK(sizeof(next.c) / sizeof(next.c[0]) == SIZE && sizeof(Mixed) == mixed_size());
    CHECK(next.a == 251 && next.b == 6 && next.c[4] == 10 && next.kind == Kind_Last && next.d.y == 2);
    CHECK(swapped(next.d).x == 2 && length("four") == 4);
    puts("ok");
    return 0;
}
"#;
