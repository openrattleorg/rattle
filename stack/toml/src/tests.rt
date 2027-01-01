//! The properties the crate doc claims, checked here until they are
//! contracts: the specification's examples, valid and invalid, the limits,
//! and the edges.

use crate::{parse, Document, Refused, Value, MAX_DEPTH, MAX_SIZE};

fn ok(text: &str) -> Document {
    match parse(text) {
        Ok(doc) => doc,
        Err(e) => panic!("expected valid TOML, refused {e:?}"),
    }
}

fn bad(text: &str) -> Refused {
    match parse(text) {
        Ok(doc) => panic!("expected a refusal, parsed {doc:?}"),
        Err(e) => e,
    }
}

fn bad_why(text: &str, why: &'static str) {
    let e = bad(text);
    assert_eq!(e.why, why, "for {text:?}");
}

fn s(text: &str) -> Value {
    Value::String(text.to_string())
}

fn table(entries: Vec<(&str, Value)>) -> Value {
    Value::Table(entries.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

#[test]
fn the_specification_example_reads() {
    let doc = ok(r#"
# This is a TOML document.
title = "TOML Example"

[owner]
name = "Tom Preston-Werner"
dob = 1979-05-27T07:32:00-08:00

[database]
enabled = true
ports = [ 8000, 8001, 8002 ]
data = [ ["delta", "phi"], [3.14] ]
temp_targets = { cpu = 79.5, case = 72.0 }

[servers]
  # You can put comments here
  [servers.alpha]
  ip = "10.0.0.1"
  role = "frontend"

  [servers.beta]
  ip = "10.0.0.2"
  role = "backend"

[aliases]
# comment
bash = "echo hello"
"#);
    assert_eq!(doc.get_str("title"), Some("TOML Example"));
    assert_eq!(doc.get_str("owner.name"), Some("Tom Preston-Werner"));
    assert_eq!(doc.get_datetime("owner.dob"), Some("1979-05-27T07:32:00-08:00"));
    assert_eq!(doc.get_bool("database.enabled"), Some(true));
    assert_eq!(
        doc.get("database.ports"),
        Some(&Value::Array(vec![Value::Integer(8000), Value::Integer(8001), Value::Integer(8002)]))
    );
    assert_eq!(doc.get_float("database.temp_targets.cpu"), Some(79.5));
    assert_eq!(doc.get_float("database.temp_targets.case"), Some(72.0));
    assert_eq!(doc.get_str("servers.alpha.ip"), Some("10.0.0.1"));
    assert_eq!(doc.get_str("servers.beta.role"), Some("backend"));
    assert_eq!(doc.get_str("aliases.bash"), Some("echo hello"));
    assert_eq!(doc.get("missing"), None);
    assert_eq!(doc.get("title.nested"), None);  // a string is not a table
}

#[test]
fn all_four_string_forms_read() {
    assert_eq!(ok(r#"a = "hello""#).get_str("a"), Some("hello"));
    assert_eq!(ok(r#"a = 'hello'"#).get_str("a"), Some("hello"));
    assert_eq!(ok("a = \"\"\"\nhello\nworld\"\"\"").get_str("a"), Some("hello\nworld"));
    assert_eq!(ok("a = '''\nhello\nworld'''").get_str("a"), Some("hello\nworld"));
    // Escapes in a basic string.
    assert_eq!(
        ok(r#"a = "tab\tnewline\nquote\"backslash\\Aé😀""#).get_str("a"),
        Some("tab\tnewline\nquote\"backslash\\Aé😀")
    );
    // \u and \U escapes.
    assert_eq!(ok(r#"a = "\u00E9\U0001F600""#).get_str("a"), Some("é😀"));
    // A quotation mark next to the closing delimiter is content.
    assert_eq!(ok(r#"a = """"quoted"""" "#).get_str("a"), Some("\"quoted\""));
    // A backslash at the end of a line trims the newline and the indent.
    assert_eq!(ok("a = \"\"\"one \\\n   two\"\"\"").get_str("a"), Some("one two"));
    // A literal string keeps backslashes.
    assert_eq!(ok(r#"a = 'C:\new'"#).get_str("a"), Some(r"C:\new"));
    // A tab is allowed raw in a basic string.
    assert_eq!(ok("a = \"a\tb\"").get_str("a"), Some("a\tb"));
}

#[test]
fn integers_in_all_four_bases_read() {
    let doc = ok(r#"
dec = 42
plus = +42
minus = -42
zero = 0
neg_zero = -0
underscored = 1_000_000
hex = 0xDEADBEEF
hex_lower = 0xdead_beef
oct = 0o755
bin = 0b1101
min = -9223372036854775808
max = 9223372036854775807
"#);
    assert_eq!(doc.get_integer("dec"), Some(42));
    assert_eq!(doc.get_integer("plus"), Some(42));
    assert_eq!(doc.get_integer("minus"), Some(-42));
    assert_eq!(doc.get_integer("zero"), Some(0));
    assert_eq!(doc.get_integer("neg_zero"), Some(0));
    assert_eq!(doc.get_integer("underscored"), Some(1_000_000));
    assert_eq!(doc.get_integer("hex"), Some(0xDEADBEEF));
    assert_eq!(doc.get_integer("hex_lower"), Some(0xdeadbeef));
    assert_eq!(doc.get_integer("oct"), Some(0o755));
    assert_eq!(doc.get_integer("bin"), Some(0b1101));
    assert_eq!(doc.get_integer("min"), Some(i64::MIN));
    assert_eq!(doc.get_integer("max"), Some(i64::MAX));
}

#[test]
fn floats_with_inf_and_nan_read() {
    let doc = ok(r#"
a = 1.0
b = 3.1415
c = -0.01
d = 5e+22
e = 1e06
f = -2E-2
g = 6.626e-34
h = 224_617.445_991_228
inf = inf
pinf = +inf
ninf = -inf
nan = nan
pnan = +nan
nnan = -nan
"#);
    assert_eq!(doc.get_float("a"), Some(1.0));
    assert_eq!(doc.get_float("b"), Some(3.1415));
    assert_eq!(doc.get_float("c"), Some(-0.01));
    assert_eq!(doc.get_float("d"), Some(5e22));
    assert_eq!(doc.get_float("e"), Some(1e6));
    assert_eq!(doc.get_float("f"), Some(-2e-2));
    assert_eq!(doc.get_float("g"), Some(6.626e-34));
    assert_eq!(doc.get_float("h"), Some(224_617.445_991_228));
    assert_eq!(doc.get_float("inf"), Some(f64::INFINITY));
    assert_eq!(doc.get_float("pinf"), Some(f64::INFINITY));
    assert_eq!(doc.get_float("ninf"), Some(f64::NEG_INFINITY));
    assert!(doc.get_float("nan").unwrap().is_nan());
    assert!(doc.get_float("pnan").unwrap().is_nan());
    assert!(doc.get_float("nnan").unwrap().is_nan());
}

#[test]
fn booleans_read() {
    let doc = ok("yes = true\nno = false\n");
    assert_eq!(doc.get_bool("yes"), Some(true));
    assert_eq!(doc.get_bool("no"), Some(false));
}

#[test]
fn date_times_are_kept_as_their_text() {
    let doc = ok(r#"
offset_z = 1979-05-27T07:32:00Z
offset_num = 1979-05-27T00:32:00-07:00
local = 1979-05-27T07:32:00
local_space = 1979-05-27 07:32:00Z
date = 1979-05-27
time = 07:32:00
fraction = 1979-05-27T07:32:00.999999-07:00
leap_day = 2020-02-29
"#);
    assert_eq!(doc.get_datetime("offset_z"), Some("1979-05-27T07:32:00Z"));
    assert_eq!(doc.get_datetime("offset_num"), Some("1979-05-27T00:32:00-07:00"));
    assert_eq!(doc.get_datetime("local"), Some("1979-05-27T07:32:00"));
    assert_eq!(doc.get_datetime("local_space"), Some("1979-05-27 07:32:00Z"));
    assert_eq!(doc.get_datetime("date"), Some("1979-05-27"));
    assert_eq!(doc.get_datetime("time"), Some("07:32:00"));
    assert_eq!(doc.get_datetime("fraction"), Some("1979-05-27T07:32:00.999999-07:00"));
    assert_eq!(doc.get_datetime("leap_day"), Some("2020-02-29"));
    // A date-time is not a string.
    assert_eq!(doc.get("date").and_then(|v| v.as_str()), None);
}

#[test]
fn arrays_read() {
    let doc = ok(r#"
empty = []
nested = [ [1, 2], [3] ]
mixed = [ 1, "two", true, 1979-05-27 ]
trailing = [ 1, 2, ]
multiline = [
  1, # a comment
  2,
]
"#);
    assert_eq!(doc.get("empty"), Some(&Value::Array(vec![])));
    assert_eq!(
        doc.get("nested"),
        Some(&Value::Array(vec![
            Value::Array(vec![Value::Integer(1), Value::Integer(2)]),
            Value::Array(vec![Value::Integer(3)]),
        ]))
    );
    assert_eq!(
        doc.get("mixed"),
        Some(&Value::Array(vec![
            Value::Integer(1),
            s("two"),
            Value::Boolean(true),
            Value::Datetime("1979-05-27".to_string()),
        ]))
    );
    assert_eq!(
        doc.get("trailing"),
        Some(&Value::Array(vec![Value::Integer(1), Value::Integer(2)]))
    );
    assert_eq!(
        doc.get("multiline"),
        Some(&Value::Array(vec![Value::Integer(1), Value::Integer(2)]))
    );
}

#[test]
fn inline_tables_read() {
    let doc = ok(r#"
point = { x = 1, y = 2 }
dotted = { a.b = 1, a.c = 2 }
nested = { outer = { inner = true } }
empty = {}
"#);
    assert_eq!(doc.get("point"), Some(&table(vec![("x", Value::Integer(1)), ("y", Value::Integer(2))])));
    assert_eq!(
        doc.get("dotted"),
        Some(&table(vec![("a", table(vec![("b", Value::Integer(1)), ("c", Value::Integer(2))]))]))
    );
    assert_eq!(
        doc.get("nested"),
        Some(&table(vec![("outer", table(vec![("inner", Value::Boolean(true))]))]))
    );
    assert_eq!(doc.get("empty"), Some(&table(vec![])));
}

#[test]
fn tables_subtables_and_dotted_keys_read() {
    let doc = ok(r#"
root.a.b = 5
root . c = 6
"key with space" = 7
'literal key' = 8
root."dotted.key" = 9
"" = 10

[a]
b = 1

[a.c]
d = 2

# A super-table defined after its sub-table is fine.
[x.y.z]
w = 3
[x]
v = 4
"#);
    assert_eq!(doc.get_integer("a.b"), Some(1));
    assert_eq!(doc.get_integer("a.c.d"), Some(2));
    assert_eq!(doc.get_integer("x.y.z.w"), Some(3));
    assert_eq!(doc.get_integer("x.v"), Some(4));
    assert_eq!(doc.get_integer("root.a.b"), Some(5));
    assert_eq!(doc.get_integer("root.c"), Some(6));
    assert_eq!(doc.get_integer("key with space"), Some(7));
    assert_eq!(doc.get_integer("literal key"), Some(8));
    // A key that contains a dot is named in quotes.
    assert_eq!(doc.get("root").and_then(|r| r.get("dotted.key")), Some(&Value::Integer(9)));
    assert_eq!(doc.get_integer(r#"root."dotted.key""#), Some(9));
    assert_eq!(doc.get_integer(r#""root"."dotted.key""#), Some(9));
    assert_eq!(doc.get_integer("root.dotted.key"), None);
    assert_eq!(doc.get_integer(""), Some(10));
    assert_eq!(doc.get_integer(r#""""#), Some(10));
}

#[test]
fn a_quoted_segment_of_a_path_names_any_key() {
    let doc = ok(r#"
[servers]
"a.example.com" = { port = 8080, host = "h", load = 0.5, up = true, since = 1979-05-27 }
'q"u\o.te' = 1
'mid"dle' = 2
"#);
    let path = |key: &str| format!("servers.\"a.example.com\".{key}");
    assert_eq!(doc.get(&path("port")), Some(&Value::Integer(8080)));
    assert_eq!(doc.get_integer(&path("port")), Some(8080));
    assert_eq!(doc.get_str(&path("host")), Some("h"));
    assert_eq!(doc.get_float(&path("load")), Some(0.5));
    assert_eq!(doc.get_bool(&path("up")), Some(true));
    assert_eq!(doc.get_datetime(&path("since")), Some("1979-05-27"));
    // The two escapes, and a quote that is not at the start of a segment.
    assert_eq!(doc.get_integer(r#"servers."q\"u\\o.te""#), Some(1));
    assert_eq!(doc.get_integer(r#"servers.mid"dle"#), Some(2));
    for bad in [
        r#"servers."a.example.com"#,
        r#"servers."a.example.com"port"#,
        r#"servers."a.example.com" .port"#,
        r#"servers."a\.example.com".port"#,
        r#"servers."a.example.com\"#,
        r#"servers."a.example.com"."#,
        r#"servers.""#,
        r#"""#,
    ] {
        assert_eq!(doc.get(bad), None, "{bad}");
    }
}

#[test]
fn arrays_of_tables_read() {
    let doc = ok(r#"
[[products]]
name = "Hammer"
sku = 738594937

[[products]]

[[products]]
name = "Nail"
sku = 284758393

[[fruit]]
name = "apple"
[fruit.physical]
color = "red"

[[fruit]]
name = "banana"
[fruit.physical]
color = "yellow"
"#);
    let products = doc.get("products").and_then(|p| p.as_array()).unwrap();
    assert_eq!(products.len(), 3);
    assert_eq!(products[0].get("name").and_then(|v| v.as_str()), Some("Hammer"));
    assert_eq!(products[0].get("sku").and_then(|v| v.as_integer()), Some(738594937));
    assert_eq!(products[1].get("name"), None);  // the empty element
    assert_eq!(products[2].get("name").and_then(|v| v.as_str()), Some("Nail"));
    assert_eq!(products[2].get("sku").and_then(|v| v.as_integer()), Some(284758393));
    let fruit = doc.get("fruit").and_then(|f| f.as_array()).unwrap();
    assert_eq!(fruit.len(), 2);
    assert_eq!(
        fruit[0].get("physical").and_then(|p| p.get("color")).and_then(|c| c.as_str()),
        Some("red")
    );
    assert_eq!(
        fruit[1].get("physical").and_then(|p| p.get("color")).and_then(|c| c.as_str()),
        Some("yellow")
    );
}

#[test]
fn keys_keep_their_written_order() {
    let doc = ok("b = 1\na = 2\nc = 3\n");
    let keys: Vec<&str> = doc.entries().iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, vec!["b", "a", "c"]);
}

#[test]
fn redefining_a_key_is_refused() {
    bad_why("a = 1\na = 2", "redefining a key");
    bad_why("a.b = 1\na.b = 2", "redefining a key");
    bad_why("a.b = 1\na = 2", "redefining a key");
    bad_why("[t]\na = 1\na = 2", "redefining a key");
    bad_why("a = { b = 1, b = 2 }", "redefining a key");
    bad_why("a = { b.c = 1, b.c = 2 }", "redefining a key");
    bad_why("a = { b.c = 1, b = 2 }", "redefining a key");
}

#[test]
fn redefining_a_table_is_refused() {
    bad_why("[a]\n[a]", "redefining a table");
    bad_why("[a.b]\n[a.b]", "redefining a table");
    bad_why("a.b = 1\n[a]", "redefining a table");  // a table made by dotted keys
    bad_why("[a]\nb.c = 1\n[a.b]", "redefining a table");  // a dotted-key table by a header
    // A table a header made as a parent, then a dotted key, then a header.
    bad_why("[a.b.c]\n[a]\nb.k = 1\n[a.b]", "redefining a table");
    assert!(crate::parse("[a.b.c]\n[a]\nb.k = 1\n[a.b.d]").is_ok());
    bad_why("fruit = \"apple\"\n[fruit]", "redefining a value as a table");
    bad_why("[[a]]\n[a]", "redefining an array of tables as a table");
    bad_why("[a]\n[[a]]", "redefining a table as an array of tables");
    bad_why("a = 1\n[[a]]", "redefining a value as an array of tables");
}

#[test]
fn extending_an_inline_table_is_refused() {
    bad_why("a = { b = 1 }\n[a]", "extending an inline table");
    bad_why("a = { b = 1 }\na.c = 2", "extending an inline table");
    bad_why("[t]\na = { b = 1 }\na.c = 2", "extending an inline table");
    bad_why("a = { b = { c = 1 }, b.d = 2 }", "extending an inline table");
    bad_why("a = { b = 1 }\n[a.c]", "extending an inline table");
}

#[test]
fn extending_a_static_array_is_refused() {
    bad_why("a = [1, 2]\n[[a]]", "extending a static array");
    bad_why("a = [1, 2]\n[a]", "extending a static array");
    bad_why("a = [1, 2]\na.b = 1", "extending a static array");
    bad_why("[t]\na = [1]\n[[t.a]]", "extending a static array");
    bad_why("a = [1]\n[a.b]", "extending a static array");
}

#[test]
fn dotted_keys_cannot_cross_table_forms() {
    // A dotted key cannot add to a table defined in [table] form.
    bad_why("[a.b]\nc = 1\n[a]\nb.d = 2", "redefining a table");
    // But a header can define a sub-table within a dotted-key table.
    let doc = ok("[fruit]\napple.color = \"red\"\napple.taste.sweet = true\n[fruit.apple.texture]\nsmooth = true\n");
    assert_eq!(doc.get_str("fruit.apple.color"), Some("red"));
    assert_eq!(doc.get_bool("fruit.apple.taste.sweet"), Some(true));
    assert_eq!(doc.get_bool("fruit.apple.texture.smooth"), Some(true));
    // A dotted key may pass through a super-table made by a header.
    let doc = ok("[a.b.c]\nx = 1\n[a]\nb.y = 2\n");
    assert_eq!(doc.get_integer("a.b.c.x"), Some(1));
    assert_eq!(doc.get_integer("a.b.y"), Some(2));
}

#[test]
fn bad_escapes_are_refused() {
    bad_why(r#"a = "\q""#, "bad escape");
    bad_why(r#"a = "\u12""#, "bad escape");
    bad_why(r#"a = "\uZZZZ""#, "bad escape");
    bad_why(r#"a = "\uD800""#, "bad \\u escape");
    bad_why(r#"a = "\U00110000""#, "bad \\U escape");
    bad_why("a = \"abc\\", "unclosed escape");
}

#[test]
fn string_edges_are_refused() {
    bad_why("a = \"unclosed", "unclosed string");
    bad_why("a = \"line\nbreak\"", "newline in string");
    bad_why("a = '\u{1}'", "control character in string");
    bad_why("a = \"\"\"\nunclosed", "unclosed string");
    bad_why("a = \"\"\"\"\"\"\"\"\"", "too many quotation marks");
    bad_why("a = \"bare\rreturn\"", "control character in string");
}

#[test]
fn number_edges_are_refused() {
    bad_why("a = 01", "leading zero");
    bad_why("a = 00", "leading zero");
    bad_why("a = -01", "leading zero");
    bad_why("a = 01.5", "leading zero");
    bad_why("a = _1", "expected a value");
    bad_why("a = 1_", "bad number");
    bad_why("a = 1__0", "bad number");
    bad_why("a = 0x_1", "bad number");
    bad_why("a = 0x1_", "bad number");
    bad_why("a = 0x", "bad number");
    bad_why("a = 0b2", "bad number");
    bad_why("a = 0X1F", "bad number");
    bad_why("a = -0x1F", "bad number");
    bad_why("a = 9223372036854775808", "integer out of range");
    bad_why("a = -9223372036854775809", "integer out of range");
    bad_why("a = 0xFFFFFFFFFFFFFFFF", "integer out of range");
    bad_why("a = 1.", "bad number");
    bad_why("a = .5", "expected a value");
    bad_why("a = 1e", "bad number");
    bad_why("a = 1e+", "bad number");
    bad_why("a = 1__0.5", "bad number");
    bad_why("a = +", "bad number");
}

#[test]
fn bad_date_times_are_refused() {
    bad_why("a = 1979-13-01", "bad date-time");
    bad_why("a = 2019-02-29", "bad date-time");  // not a leap year
    bad_why("a = 1979-05-27T25:00:00", "bad date-time");
    bad_why("a = 07:32", "bad date-time");
    bad_why("a = 1979-05-27T07:32:00+25:00", "bad date-time");
    bad_why("a = 1979-5-27", "bad date-time");
}

#[test]
fn structure_edges_are_refused() {
    bad_why("[]", "expected a key");
    bad_why("[a..b]", "expected a key");
    bad_why("a. = 1", "expected a key");
    bad_why("a = 1 2", "expected a newline or a comment");
    bad_why("a = { b = 1, }", "trailing comma in inline table");
    bad_why("a = {\n b = 1 }", "expected a key");  // a newline in an inline table
    bad_why("a = [1 2]", "expected , or ]");
    bad_why("a = ", "expected a value");
    bad_why("a = 1\rb = 2", "bare carriage return");
    bad_why("a == 1", "expected a value");
}

#[test]
fn the_specifications_invalid_examples_are_refused() {
    // A key written twice.
    bad_why("name = \"Orange\"\nname = \"Apple\"", "redefining a key");
    // A table defined twice.
    bad_why("[fruit]\n[fruit]", "redefining a table");
    // A dotted-key table redefined by a header.
    bad_why(
        "[fruit]\napple.color = \"red\"\napple.taste.sweet = true\n[fruit.apple]",
        "redefining a table",
    );
    // A [table]-form table extended by dotted keys.
    bad_why("[fruit.apple]\ncolor = \"red\"\n[fruit]\napple.taste = \"sweet\"", "redefining a table");
    // An inline table extended.
    bad_why("a = { b = 1 }\n[a]", "extending an inline table");
    // A static array extended by an array of tables.
    bad_why("a = [ 1, 2 ]\n[[a]]", "extending a static array");
}

#[test]
fn limits_are_enforced() {
    // Input size.
    let big = "#".repeat(MAX_SIZE + 1);
    assert_eq!(bad(&big).why, "input too large");
    // Array nesting.
    let deep = format!("a = {}{}", "[".repeat(MAX_DEPTH + 1), "]".repeat(MAX_DEPTH + 1));
    bad_why(&deep, "nested too deep");
    let shallow = format!("a = {}{}", "[".repeat(MAX_DEPTH), "]".repeat(MAX_DEPTH));
    ok(&shallow);
    // Table path depth.
    let deep_path = format!("[{}]", "a.".repeat(MAX_DEPTH) + "a");
    bad_why(&deep_path, "nested too deep");
    let shallow_path = format!("[{}]", "a.".repeat(MAX_DEPTH - 1) + "a");
    ok(&shallow_path);
}

#[test]
fn dotted_keys_in_an_inline_table_are_depth_limited() {
    // Each middle segment of a dotted key inside an inline table is a
    // table around the value; with no limit on the path, a hostile file
    // would build a chain that the conversion to `Value` and the drop of
    // an error recurse on without bound.
    let deep = format!("a = {{ {}{} = 1 }}", "b.".repeat(MAX_DEPTH), "b");
    let e = bad(&deep);
    assert_eq!((e.line, e.column, e.why), (1, 7, "nested too deep"));
    // One segment less is within the limit and reads.
    let shallow = format!("a = {{ {}{} = 1 }}", "b.".repeat(MAX_DEPTH - 1), "b");
    ok(&shallow);
    // The middle segments count toward the depth the value is read at,
    // so a nested inline table past the limit is refused too.
    let nested = format!(
        "a = {{ {}{} = {{ {}{} = 1 }} }}",
        "b.".repeat(MAX_DEPTH - 1),
        "b",
        "c.".repeat(MAX_DEPTH - 2),
        "c"
    );
    bad_why(&nested, "nested too deep");
    // The same limit holds inside an array of inline tables, and on the
    // error path, where the chain is dropped without being converted.
    let deep_in_array = format!("a = [ {{ {}{} = 1 }} ]", "b.".repeat(MAX_DEPTH), "b");
    bad_why(&deep_in_array, "nested too deep");
    let unclosed = format!("a = {{ {}{} = 1", "b.".repeat(MAX_DEPTH), "b");
    bad_why(&unclosed, "nested too deep");
}

#[test]
fn line_and_column_are_reported() {
    let e = bad("a = 1\nb = 2\nc = \"x\\q\"");
    assert_eq!((e.line, e.column, e.why), (3, 8, "bad escape"));
    let e = bad("a = 1\na = 2");
    assert_eq!((e.line, e.column, e.why), (2, 1, "redefining a key"));
    // A column after non-ASCII text counts characters, not bytes.
    let e = bad("a = \"é\\q\"");
    assert_eq!((e.line, e.column, e.why), (1, 8, "bad escape"));
}

#[test]
fn getters_by_dotted_path_are_typed() {
    let doc = ok(r#"
[server]
host = "localhost"
port = 8080
ratio = 0.5
tls = true
when = 1979-05-27
tags = [ "a", "b" ]
[server.limits]
max = 10
"#);
    assert_eq!(doc.get_str("server.host"), Some("localhost"));
    assert_eq!(doc.get_integer("server.port"), Some(8080));
    assert_eq!(doc.get_float("server.ratio"), Some(0.5));
    assert_eq!(doc.get_bool("server.tls"), Some(true));
    assert_eq!(doc.get_datetime("server.when"), Some("1979-05-27"));
    assert_eq!(doc.get_integer("server.limits.max"), Some(10));
    // Wrong type or missing path: None.
    assert_eq!(doc.get_str("server.port"), None);
    assert_eq!(doc.get_integer("server.host"), None);
    assert_eq!(doc.get("server.missing"), None);
    assert_eq!(doc.get("server.host.deeper"), None);
    assert_eq!(doc.get(""), None);
    // Value-level getters.
    let port = doc.get("server.port").unwrap();
    assert_eq!(port.as_integer(), Some(8080));
    assert_eq!(port.as_str(), None);
    assert_eq!(port.as_table(), None);
    let tags = doc.get("server.tags").unwrap();
    assert_eq!(tags.as_array().map(|a| a.len()), Some(2));
    let server = doc.get("server").unwrap();
    assert!(server.as_table().is_some());
    assert_eq!(server.get("host").and_then(|v| v.as_str()), Some("localhost"));
}

#[test]
fn comments_whitespace_and_crlf_read() {
    let doc = ok("a = 1 # comment\r\n\tb\t=\t2\r\n# only a comment\r\n");
    assert_eq!(doc.get_integer("a"), Some(1));
    assert_eq!(doc.get_integer("b"), Some(2));
    assert_eq!(ok("# nothing but a comment\n").entries().len(), 0);
    assert_eq!(ok("").entries().len(), 0);
}

#[test]
fn hostile_input_is_refused_not_panicked() {
    for text in [
        "", "\"", "'''", "[", "[[", "]", "]]", "{", "}", "a", "a =", "a = [", "a = {", "a = ]",
        "a = }", "=", "==", "a == 1", "[a", "[[a]", "[a]]]", "a = 1]", "a = }", "a = \"", "a = '",
        "a = \"\"\"", "a = '''", "a = \\", "a = 0x", "a = 0b", "a = 0o", "a = 1e", "a = .", "a = +",
        "a = -", "a = #", "#\u{0}", "a = 1979-", "a = 12:", "\u{feff}a = 1", "a = 1\u{7f}",
        "[a.b", "[[a.b]", "a.b = ", "a . = 1", ".a = 1",
    ] {
        let _ = parse(text);  // must not panic
    }
}

#[test]
fn rfc_3339_allows_lower_case_delimiters_and_a_leap_second() {
    let doc = parse("a = 1979-05-27t07:32:00z\nb = 1990-12-31T23:59:60Z").unwrap();
    assert_eq!(doc.get_datetime("a"), Some("1979-05-27t07:32:00z"));
    assert_eq!(doc.get_datetime("b"), Some("1990-12-31T23:59:60Z"));
    assert!(parse("a = 1990-12-31T23:59:61Z").is_err());
}

#[test]
fn many_keys_and_many_tables_are_read_in_linear_time() {
    let keys: String = (0..50_000).map(|i| format!("k{i}=1\n")).collect();
    let tables: String = (0..50_000).map(|i| format!("[t{i}]\n")).collect();
    let start = std::time::Instant::now();
    assert!(crate::parse(&keys).is_ok());
    assert!(crate::parse(&tables).is_ok());
    // Scanning every earlier key for each new one takes far longer.
    assert!(start.elapsed() < std::time::Duration::from_secs(5), "{:?}", start.elapsed());
}
