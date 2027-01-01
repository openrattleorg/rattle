// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::path::PathBuf;

use crate::lex::{self, Token};
use crate::parse;
use crate::run;
#[cfg(unix)]
use crate::run::Options;
use crate::value::Value;
use crate::write::{self, Written};

/// The module for `header`, whose text needs no preprocessor.
fn module(header: &str) -> Written {
    let text = format!("# 1 \"a.h\"\n{header}\n");
    write::module(&lex::read(&text), &|file: &str| file == "a.h", "a.h")
}

fn rattle(header: &str) -> String {
    module(header).rattle
}

fn has(header: &str, line: &str) {
    let text = rattle(header);
    assert!(text.lines().any(|found| found.trim_start() == line), "no line {line} in:\n{text}");
}

/// `header` declares `name`, and it is left out for `reason`.
fn left_out(header: &str, name: &str, reason: &str) {
    let written = module(header);
    let found = written.left_out.iter().find(|(left, _)| left == name);
    assert!(found.is_some_and(|(_, found)| found.contains(reason)), "{name} in {:?}", written.left_out);
    assert!(!written.rattle.contains(&format!("fn {name}(")), "{}", written.rattle);
    assert!(written.rattle.contains(&format!("//! - `{name}`: ")), "{}", written.rattle);
}

#[cfg(unix)]
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("bindgen-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

#[cfg(unix)]
fn options(folder: &PathBuf, header: &str, compiler: &[&str]) -> Options {
    let path = folder.join("sample.h");
    fs::write(&path, header).unwrap();
    Options {
        header: path.display().to_string(),
        allowlist: Vec::new(),
        compiler: compiler.iter().map(|word| word.to_string()).collect(),
    }
}

#[test]
fn line_tokens_preserves_spelling_and_order() {
    assert_eq!(
        lex::line_tokens(" \tint count = 12;"),
        vec![
            Token::Word("int".to_string()),
            Token::Word("count".to_string()),
            Token::Sign("="),
            Token::Number("12".to_string()),
            Token::Sign(";"),
        ],
    );
    // The hex exponent sign is part of the number even without spaces.
    assert_eq!(
        lex::line_tokens("0x1p-2<=.5"),
        vec![Token::Number("0x1p-2".to_string()), Token::Sign("<="), Token::Number(".5".to_string())],
    );
}

#[test]
fn numbers_in_any_spelling_get_their_type() {
    has("long unsigned int a(short, signed char, char);", "pub fn a(arg1: c_short, arg2: c_schar, arg3: c_char) -> c_ulong;");
    has("unsigned b(long long int x, unsigned long long);", "pub fn b(x: c_longlong, arg2: c_ulonglong) -> c_uint;");
    has("_Bool c(float f, double d);", "pub fn c(f: c_float, d: c_double) -> bool;");
    has("typedef unsigned long size_t; typedef unsigned char uint8_t; size_t d(uint8_t);", "pub fn d(arg1: u8) -> usize;");
}

#[test]
fn a_declarator_is_read_from_the_inside_out() {
    has("char *const *a(const char *const *words);", "pub fn a(words: *const *const c_char) -> *const *mut c_char;");
    has("struct s { int grid[2][3]; int *row[4]; int (*rows)[4]; };", "pub grid: [[c_int; 3]; 2],");
    has("struct s { int grid[2][3]; int *row[4]; int (*rows)[4]; };", "pub row: [*mut c_int; 4],");
    has("struct s { int grid[2][3]; int *row[4]; int (*rows)[4]; };", "pub rows: *mut [c_int; 4],");
    has("int (*find(const char *name))(int, long);", "pub fn find(name: *const c_char) -> Option<extern \"C\" fn(c_int, c_long) -> c_int>;");
    has("void a(int values[4], int by(int));", "pub fn a(values: *mut c_int, by: Option<extern \"C\" fn(c_int) -> c_int>);");
}

#[test]
fn a_pointer_to_a_function_may_be_null() {
    let header = "typedef int (*compare)(const void *, const void *); typedef void handler(int); handler *set(handler *next, compare by);";
    has(header, "pub type compare = Option<extern \"C\" fn(*const c_void, *const c_void) -> c_int>;");
    has(header, "pub fn set(next: Option<extern \"C\" fn(c_int)>, by: compare) -> Option<extern \"C\" fn(c_int)>;");
    // Its arguments can't be said, so it is an address.
    has("void on(int (*print)(const char *, ...));", "pub fn on(print: *const c_void);");
}

#[test]
fn a_block_is_an_address() {
    // As in Apple's glob.h: the block in the struct used to take `find` with it.
    let header = "typedef struct { int (^on_block)(const char *, int); const int *(^last)(void); } found;
int find(const char *, found *);
int find_with(const char *, int (^by)(const char *, ...), found *);
typedef void (^handler)(int token);
const char *watch(handler, void (^const *all)(void));";
    let written = module(header);
    assert!(written.left_out.is_empty(), "{:?}", written.left_out);
    has(header, "pub on_block: *mut c_void,");
    has(header, "pub last: *mut c_void,");
    has(header, "pub fn find(arg1: *const c_char, arg2: *mut found) -> c_int;");
    has(header, "pub fn find_with(arg1: *const c_char, by: *mut c_void, arg3: *mut found) -> c_int;");
    has(header, "pub type handler = *mut c_void;");
    has(header, "pub fn watch(arg1: handler, all: *const *mut c_void) -> *const c_char;");
}

#[test]
fn what_rattle_cannot_say_is_left_out_with_its_reason() {
    left_out("int print(const char *format, ...);", "print", "variadic");
    left_out("int all(const char *format, __builtin_va_list more);", "all", "`va_list`");
    left_out("long double wide(void);", "wide", "`long double`");
    left_out("double _Complex both(void);", "both", "complex");
    left_out("static inline int one(void) { return 1; } int two(void);", "one", "inline or static");
    left_out("extern int errors;", "errors", "a variable");
    left_out("int far(void) __attribute__((ms_abi));", "far", "`ms_abi`");
    left_out("int new_one(void) __asm__(\"\" \"open$NEW\");", "new_one", "`open$NEW`");
    left_out("struct s; struct s make(void);", "make", "`s` isn't defined");
}

#[test]
fn a_struct_that_cannot_be_laid_out_is_opaque() {
    for (header, reason) in [
        ("struct s { unsigned on : 1; };", "a bit-field"),
        ("struct s { char a; int b; } __attribute__((packed));", "`packed`"),
        ("struct __attribute__((__aligned__(64))) s { int b; };", "`aligned`"),
        ("struct s { char a; int b __attribute__((aligned(16))); };", "`aligned`"),
        ("struct s { char a; _Alignas(16) int b; };", "`_Alignas`"),
        ("#pragma pack(push, 1)\nstruct s { char a; int b; };\n#pragma pack(pop)", "`#pragma pack`"),
        ("struct s { int a; long double b; };", "`long double`"),
        ("struct t { int on : 1; }; struct s { struct t held; };", "a bit-field"),
    ] {
        let header = format!("{header}\nstruct s *get(void); void put(struct s by_value);");
        let written = module(&header);
        assert!(written.rattle.contains("pub struct s {\n    _private: [u8; 0],\n}"), "{}", written.rattle);
        assert!(written.rattle.contains("pub fn get() -> *mut s;"), "{}", written.rattle);
        assert!(!written.rattle.contains("fn put"), "{}", written.rattle);
        assert!(written.left_out.iter().any(|(name, found)| name == "put" && found.contains(reason)), "{:?}", written.left_out);
    }
    // After the pop, the compiler's own layout is back.
    has("#pragma pack(push, 1)\n#pragma pack(pop)\nstruct s { char a; int b; };", "pub b: c_int,");
    has("#pragma pack(1)\n#pragma pack()\nstruct s { char a; int b; };", "pub b: c_int,");
}

#[test]
fn a_union_is_its_bytes_and_is_not_passed_by_value() {
    let header = "union u { char c[9]; double d; }; struct s { int a; union u b; }; void by(union u *at); void in_struct(struct s by_value);";
    has(header, "pub bytes: [u64; 2],");
    has(header, "pub b: u,");
    has(header, "pub fn by(at: *mut u);");
    left_out(header, "in_struct", "union");
}

#[test]
fn structs_without_a_name_are_named_after_what_holds_them() {
    let header = "typedef struct { int a; struct { char c; } in, *at; union { float f; }; } outer;";
    has(header, "pub struct outer {");
    has(header, "pub in_: outer__bindgen_ty_1,");
    has(header, "pub at: *mut outer__bindgen_ty_1,");
    has(header, "pub __bindgen_anon_1: outer__bindgen_ty_2,");
    // A tag and a typedef of the same name can be two types.
    let header = "struct node { int a; }; typedef struct node *node; node next(struct node *of);";
    has(header, "pub type node = *mut struct_node;");
    has(header, "pub fn next(of: *mut struct_node) -> node;");
}

#[test]
fn enums_are_integers_with_their_constants() {
    let header = "enum color { RED, GREEN = 5, BLUE }; typedef enum { LOW = -1, HIGH } level; enum { LOOSE = 1 << 4 }; enum color mix(level by);";
    has(header, "pub type color = c_uint;");
    has(header, "pub const BLUE: color = 6;");
    has(header, "pub type level = c_int;");
    has(header, "pub const HIGH: level = 0;");
    has(header, "pub const LOOSE: c_uint = 16;");
    has(header, "pub fn mix(by: level) -> color;");
    has("enum big { SMALL, LARGE = 0x100000000 };", "pub type big = c_ulong;");
    has("typedef unsigned char uint8_t; enum small : uint8_t { ONE = 1 };", "pub type small = u8;");
}

#[test]
fn macros_are_constants_with_cs_type_and_value() {
    let header = "#define SUM 1 + 2\n#define PRODUCT SUM * 2\n#define TEXT \"a\" \"\\n\\x7f\"\n#define MASK (~0u << 4)\n#define LOWEST (-2147483647 - 1)\n#define WIDE 0xffffffffffffffff\n#define HALF -.5f\n#define TENTH 1e-1";
    // The text of a macro is replaced, and not its value: 1 + 2 * 2.
    has(header, "pub const PRODUCT: c_int = 5;");
    has(header, "pub const TEXT: &[u8; 4] = b\"a\\n\\x7f\\0\";");
    has(header, "pub const MASK: c_uint = 4294967280;");
    has(header, "pub const LOWEST: c_int = -2147483648;");
    has(header, "pub const WIDE: c_ulong = 18446744073709551615;");
    has(header, "pub const HALF: c_float = -0.5;");
    has(header, "pub const TENTH: c_double = 1.0e-1;");
    let none = rattle("#define A\n#define B int\n#define C(x) 1\n#define D D\n#define E (1 / 0)\n#define F C(2)\n#define G 1\n#undef G\n#define H 1.0L\nint i(void);");
    assert!(!none.contains("pub const"), "{none}");
}

#[test]
fn literal_chooses_a_signed_type_for_decimal_integers() {
    for (text, number, long) in [
        ("42", 42, false),
        ("2147483647", 2147483647, false),
        ("2147483648", 2147483648, true),
    ] {
        assert_eq!(Value::literal(text), Some(Value { number, unsigned: false, long }), "{text}");
    }
    assert_eq!(Value::literal("9223372036854775808"), None);
}

#[test]
fn negated_keeps_the_type_and_follows_its_bounds() {
    assert_eq!(
        Value::int(7).negated(),
        Some(Value { number: -7, unsigned: false, long: false }),
    );
    assert_eq!(Value::int(i128::from(i32::MIN)).negated(), None);

    let one = Value { number: 1, unsigned: true, long: false };
    assert_eq!(one.negated(), Some(Value { number: i128::from(u32::MAX), ..one }));
}

#[test]
fn integers_follow_cs_conversions() {
    for (text, value) in [
        ("-1 < 0u", 0),
        ("-1 < 0l", 1),
        ("1 ? 2 : 3 + 4", 2),
        ("10 - 4 - 3", 3),
        ("-1l < 0u", 1),
        ("7 / -2", -3),
        ("-7 / 2", -3),
        ("-7 % 3", -1),
        ("017 + 0b11 + 0x1F", 49),
        ("!0 + !5", 1),
        ("1 | 6 & 4 ^ 1", 5),
        ("(1 << 31 >> 31) == 0", 2),
        ("sizeof(char *) * 2", 16),
        ("(unsigned char)300", 44),
        ("(signed char)200", -56),
        ("'a' + '\\n'", 107),
        ("4294967295u + 1", 0),
        ("2147483647 + 1", 2),
        ("1 << 32", 2),
    ] {
        let source = lex::read(&format!("#define IT {text}"));
        let header = parse::read(&source);
        let (found, _) = parse::evaluate(source.macros[0].body.clone(), header);
        // 2 stands for no value, where C has none or the compilers' differ.
        let undefined = value == 2 && !text.contains('?');
        assert_eq!(found.map(|found| found.number), if undefined { None } else { Some(value) }, "{text}");
    }
}

#[test]
fn only_the_headers_own_declarations_are_written_and_the_types_they_need() {
    let text = "# 1 \"a.h\"\n# 1 \"b.h\" 1\n#define THEIRS 1\nstruct used { int a; };\nstruct unused { int a; };\nint theirs(void);\n# 2 \"a.h\" 2\nint ours(struct used *by);\n";
    let written = write::module(&lex::read(text), &|file: &str| file == "a.h", "a.h").rattle;
    assert!(written.contains("pub struct used") && written.contains("pub fn ours"), "{written}");
    assert!(!written.contains("unused") && !written.contains("theirs") && !written.contains("THEIRS"), "{written}");
}

#[test]
fn names_that_rattle_keeps_get_an_underscore_and_their_symbol() {
    let header = "int match(int fn, int self); int renamed(void) __asm__(\"real\"); struct type { int in; };";
    let text = rattle(header);
    assert!(text.contains("    #[link_name = \"match\"]\n    pub fn match_(fn_: c_int, self_: c_int) -> c_int;\n"), "{text}");
    assert!(text.contains("    #[link_name = \"real\"]\n    pub fn renamed() -> c_int;\n"), "{text}");
    assert!(text.contains("pub struct type_ {\n    pub in_: c_int,\n}"), "{text}");
    // macOS puts an underscore before every name, and a label has it.
    has("#define __USER_LABEL_PREFIX__ _\nint renamed(void) __asm(\"_real\");", "#[link_name = \"real\"]");
}

#[test]
fn a_declaration_that_cannot_be_read_does_not_take_its_neighbors() {
    let written = module("int before(void);\nunknown_t broken(int a, (;[)}) { x; }\nint after(void);\n_Noreturn void stop(void);");
    assert!(written.rattle.contains("pub fn before()") && written.rattle.contains("pub fn stop() -> !;"), "{}", written.rattle);
    assert!(written.left_out.iter().any(|(name, reason)| name == "line 2" && reason.contains("`unknown_t`")), "{:?}", written.left_out);
    let deep = format!("int {}b{};\nint after(void);", "(*".repeat(200), ")".repeat(200));
    let written = module(&deep);
    assert!(written.left_out.iter().any(|(_, reason)| reason.contains("nested too deeply")), "{:?}", written.left_out);
    has(&deep, "pub fn after() -> c_int;");
}

#[test]
fn the_command_line_ends_with_the_compilers_arguments() {
    let words = |line: &str| line.split(' ').map(|word| word.to_string()).collect::<Vec<String>>();
    let (options, output) = run::arguments(&words("a.h -o a.rs --allowlist-file b.h -- -I x")).ok().unwrap();
    assert_eq!((options.header.as_str(), output.as_deref()), ("a.h", Some("a.rs")));
    assert_eq!((options.allowlist.len(), options.compiler.len()), (1, 2));
    for wrong in ["-o a.rs", "a.h b.h", "a.h -o", "a.h --what"] {
        assert!(run::arguments(&words(wrong)).is_err(), "{wrong}");
    }
    assert!(run::ends_with("/usr/include/b.h", "b.h") && !run::ends_with("/usr/include/lib.h", "b.h"));
}

/// What the tests with a C compiler read.
#[cfg(unix)]
const SAMPLE: &str = "#include <stddef.h>
#include <stdint.h>
#define SCALE (1 << 3)
#define GREETING \"hello\"
typedef struct { char tag; double x, y; } point;
struct shape { point corners[2]; const char *name; uint8_t kind; union { int32_t i; double d; } extra; struct { short a, b; }; };
typedef int (*compare)(const void *, const void *);
enum order { FIRST, LAST = 9 };
double span(point p, float by);
size_t name_length(const struct shape *of);
int smaller(int a, int b, compare by);
enum order last(void);
";

#[cfg(unix)]
#[test]
fn the_c_compiler_agrees_with_every_layout_and_constant() {
    let folder = folder("agrees");
    let written = run::generate(&options(&folder, SAMPLE, &[])).unwrap();
    assert!(written.left_out.is_empty(), "{:?}", written.left_out);
    for needed in ["sizeof(struct shape) == ", "offsetof(struct shape, extra) == ", "(SCALE) == 8", "LAST == 9,", "sizeof(GREETING) == 6"] {
        assert!(written.check.contains(needed), "{needed} in {}", written.check);
    }
    // The flag packs every struct, and nothing in the header says so.
    let error = run::generate(&options(&folder, SAMPLE, &["-fpack-struct=1"])).err().unwrap();
    assert!(error.contains("doesn't agree") && error.contains("the size of point"), "{error}");
    // The flag makes the enum one byte, and only the element of the array shows it.
    let short_enums = "struct a { long n; enum { A, B } data[]; };\n";
    let error = run::generate(&options(&folder, short_enums, &["-fshort-enums"])).err().unwrap();
    assert!(error.contains("doesn't agree") && error.contains("the size of data[0] in struct a"), "{error}");
    let error = run::generate(&options(&folder, "#include <missing.h>\n", &[])).err().unwrap();
    assert!(error.contains("can't read the header"), "{error}");
    fs::remove_dir_all(&folder).unwrap();
}

#[cfg(unix)]
#[test]
fn an_array_without_a_length_has_its_place_and_its_element_checked() {
    let folder = folder("flexible");
    let header = "struct packet { long id; char kind; char data[]; };\ntypedef char payload[];\nstruct message { long id; payload data; };\nint send_packet(const struct packet *p);\n";
    let written = run::generate(&options(&folder, header, &[])).unwrap();
    assert!(written.rattle.contains("pub data: [c_char; 0],"), "{}", written.rattle);
    assert!(written.rattle.contains("pub fn send_packet(p: *const packet) -> c_int;"), "{}", written.rattle);
    for tag in ["struct packet", "struct message"] {
        assert!(written.check.contains(&format!("offsetof({tag}, data)")), "the place of data in {tag}: {}", written.check);
        assert!(written.check.contains(&format!("sizeof((({tag} *)0)->data[0]) == 1")), "the size of data[0] in {tag}: {}", written.check);
    }
    fs::remove_dir_all(&folder).unwrap();
}

#[cfg(unix)]
#[test]
fn a_header_of_includes_alone_asks_for_the_files_that_declare() {
    let folder = folder("umbrella");
    fs::write(folder.join("inner.h"), "int inside(void);\n").unwrap();
    let mut options = options(&folder, "#include \"inner.h\"\n", &[]);
    let error = run::generate(&options).err().unwrap();
    assert!(error.contains("--allowlist-file") && error.contains("inner.h"), "{error}");
    options.allowlist = vec!["inner.h".to_string()];
    assert!(run::generate(&options).unwrap().rattle.contains("pub fn inside() -> c_int;"));
    options.allowlist = vec!["other.h".to_string()];
    assert!(run::generate(&options).is_err());
    fs::remove_dir_all(&folder).unwrap();
}
