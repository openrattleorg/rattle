use super::{emit, parse, Refused, Unwritable, Value, MAX_DEPTH, MAX_SIZE};

fn text(s: &str) -> Value {
    Value::String(s.to_owned())
}

fn object(pairs: Vec<(&str, Value)>) -> Value {
    Value::Mapping(pairs.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

#[test]
fn a_config_has_block_mappings_lists_and_compact_entries() {
    let input = "---\nserver:\n  bind: localhost\n  port: 8080 # HTTP\n  flags: [true, false, ~]\nworkers:\n  - name: alpha\n    enabled: TRUE\n  - name: beta\n    enabled: false\nmissing:\n...\n";
    assert_eq!(parse(input).unwrap(), object(vec![
        ("server", object(vec![
            ("bind", text("localhost")), ("port", Value::Integer(8080)),
            ("flags", Value::Sequence(vec![Value::Bool(true), Value::Bool(false), Value::Null])),
        ])),
        ("workers", Value::Sequence(vec![
            object(vec![("name", text("alpha")), ("enabled", Value::Bool(true))]),
            object(vec![("name", text("beta")), ("enabled", Value::Bool(false))]),
        ])),
        ("missing", Value::Null),
    ]));
}

#[test]
fn flow_collections_accept_nested_and_empty_values() {
    assert_eq!(parse(r#"{one: [a, {"two":4, empty:}, [], {},], "3": three,}"#).unwrap(), object(vec![
        ("one", Value::Sequence(vec![text("a"), object(vec![("two", Value::Integer(4)), ("empty", Value::Null)]),
                Value::Sequence(vec![]), Value::Mapping(vec![])])),
        ("3", text("three")),
    ]));
}

#[test]
fn empty_document_and_empty_block_item_are_null() {
    for input in ["", "# comment\n", "--- # start\n...\n", "\u{feff}---\r\n...\r\n"] {
        assert_eq!(parse(input), Ok(Value::Null));
    }
    assert_eq!(parse("- # empty\n- - inner\n  - next\n"), Ok(Value::Sequence(vec![
        Value::Null, Value::Sequence(vec![text("inner"), text("next")]),
    ])));
}

#[test]
fn document_markers_need_a_line_of_their_own() {
    assert_eq!(parse("--- true"), Err(Refused { line: 1, column: 5, why: "content after document marker" }));
    assert_eq!(parse("a: 1\n--- b: 2"), Err(Refused { line: 2, column: 5, why: "content after document marker" }));
    for input in ["... true", "a: 1\n... b: 2", "--- |", "--- &x", "--- !!str"] {
        assert_eq!(parse(input).unwrap_err().why, "content after document marker", "{input:?}");
    }
    assert_eq!(parse("--- # start\ntrue\n...\t# end\n"), Ok(Value::Bool(true)));
    assert_eq!(parse("---x"), Ok(text("---x")));
    assert_eq!(parse("...x"), Ok(text("...x")));
    assert_eq!(parse("a: --- true"), Ok(object(vec![("a", text("--- true"))])));
}

#[test]
fn flow_indicators_need_a_plain_scalar_character_after_them() {
    for source in ["[-]", "[?, x]", "{k: ?}", "[-[]]", "[?{}]"] {
        assert_eq!(parse(source).unwrap_err().why, "unexpected block indicator", "{source:?}");
    }
    assert_eq!(parse(r#"[-1, "-", ?name]"#), Ok(Value::Sequence(vec![
        Value::Integer(-1), text("-"), text("?name"),
    ])));
}

#[test]
fn tabs_may_separate_scalars_but_not_indent_compact_collections() {
    assert_eq!(parse("-\ta: 1\n  b: 2"), Err(Refused { line: 1, column: 2, why: "tab in indentation" }));
    assert_eq!(parse("- \t- x"), Err(Refused { line: 1, column: 3, why: "tab in indentation" }));
    assert_eq!(parse("-\ta\n-\t[x]\n- a:\t1"), Ok(Value::Sequence(vec![
        text("a"), Value::Sequence(vec![text("x")]), object(vec![("a", Value::Integer(1))]),
    ])));
}

#[test]
fn blank_lines_can_contain_tabs() {
    for source in ["\t", " \t \t\n\t\r\n"] {
        assert_eq!(parse(source), Ok(Value::Null), "{source:?}");
    }
    assert_eq!(parse("root:\n \t\n  child: 2\n\t \r\n"), Ok(object(vec![
        ("root", object(vec![("child", Value::Integer(2))])),
    ])));
}

#[test]
fn comment_only_lines_can_start_with_tabs() {
    assert_eq!(parse("\t# comment\r\n \t  # another\n"), Ok(Value::Null));
    assert_eq!(parse("---\nitems:\n \t# before\n  - one\n\t # between\n  - two\n...\n \t # after"),
        Ok(object(vec![("items", Value::Sequence(vec![text("one"), text("two")]))])));
}

#[test]
fn tabs_before_content_still_fail_at_the_first_tab() {
    for (source, line, column) in [
        ("\ta: 1", 1, 1), ("a:\n  \tb: 2", 2, 3), (" \t - x", 1, 2),
        (" \t---", 1, 2), ("\t'x'", 1, 1), (" \t\tplain", 1, 2),
    ] {
        assert_eq!(parse(source), Err(Refused { line, column, why: "tab in indentation" }), "{source:?}");
    }
}

#[test]
fn comment_lines_with_tabs_still_reject_byte_order_marks() {
    assert_eq!(parse("a: 1\n \t#é\u{feff}"), Err(Refused {
        line: 2, column: 6, why: "unexpected byte order mark",
    }));
    assert_eq!(parse("\u{feff}\t# comment\ntrue"), Ok(Value::Bool(true)));
}

#[test]
fn ignored_lines_with_tabs_still_reject_raw_controls() {
    assert_eq!(parse("\t\0\n"), Err(Refused { line: 1, column: 2, why: "raw control character" }));
    assert_eq!(parse("a: 1\n\t#é\u{7}"), Err(Refused { line: 2, column: 5, why: "raw control character" }));
}

#[test]
fn byte_order_marks_are_allowed_only_at_start_or_in_quotes() {
    assert_eq!(parse("a: 1\n\u{feff}a: 2"), Err(Refused {
        line: 2, column: 1, why: "unexpected byte order mark",
    }));
    assert_eq!(parse("a: [é\u{feff}b]"), Err(Refused {
        line: 1, column: 7, why: "unexpected byte order mark",
    }));
    for source in ["# \u{feff}", "--- # \u{feff}", "- # \u{feff}", "a: # \u{feff}", "'x' # \u{feff}"] {
        assert_eq!(parse(source).unwrap_err().why, "unexpected byte order mark", "{source:?}");
    }
    assert_eq!(parse("\u{feff}a: 1"), Ok(object(vec![("a", Value::Integer(1))])));
    assert_eq!(parse("'a\u{feff}': \"b\u{feff}\""), Ok(object(vec![("a\u{feff}", text("b\u{feff}"))])));
}

#[test]
fn core_schema_distinguishes_numbers_bools_and_strings() {
    // YAML 1.2.2 §10.3.2 and example 10.9. YAML 1.1 "yes" remains a string.
    let cases = [
        ("Null", Value::Null), ("~", Value::Null), ("FALSE", Value::Bool(false)),
        ("True", Value::Bool(true)), ("yes", text("yes")), ("on", text("on")),
        ("0o7", Value::Integer(7)), ("0x3A", Value::Integer(58)), ("-19", Value::Integer(-19)),
        ("+020", Value::Integer(20)), ("-9223372036854775808", Value::Integer(i64::MIN)),
        ("0.", Value::Float(0.0)), (".5", Value::Float(0.5)), ("+12e03", Value::Float(12000.0)),
        ("-2E+05", Value::Float(-200000.0)), ("-.Inf", Value::Float(f64::NEG_INFINITY)),
        ("+.INF", Value::Float(f64::INFINITY)), ("1e", text("1e")), ("0o9", text("0o9")),
        ("'false'", text("false")), ("\"1e1\"", text("1e1")), ("'2027-01-01'", text("2027-01-01")),
    ];
    for (yaml, expected) in cases {
        assert_eq!(parse(yaml), Ok(expected), "{yaml}");
    }
    assert!(matches!(parse(".NAN"), Ok(Value::Float(x)) if x.is_nan()));
    for input in ["9223372036854775808", "-9223372036854775809", "0x8000000000000000"] {
        assert_eq!(parse(input).unwrap_err().why, "integer out of range");
    }
    assert_eq!(parse("1e9999").unwrap_err().why, "float out of range");
}

#[test]
fn comments_and_colons_do_not_steal_quoted_or_plain_text() {
    let input = "\"quoted: key\": 'it''s # not a comment' # a comment\nurl: https://example.test/a#fragment\ntext: don't split:here\n";
    assert_eq!(parse(input), Ok(object(vec![
        ("quoted: key", text("it's # not a comment")),
        ("url", text("https://example.test/a#fragment")),
        ("text", text("don't split:here")),
    ])));
    assert!(parse("\"x\"#not a comment").is_err());
}

#[test]
fn double_quotes_read_named_and_hex_escapes() {
    assert_eq!(parse(r#""\0\a\b\t\n\v\f\r\e\ \"\/\\\N\_\L\P\x41\u20AC\U0001F642""#),
        Ok(text("\0\u{7}\u{8}\t\n\u{b}\u{c}\r\u{1b} \"/\\\u{85}\u{a0}\u{2028}\u{2029}A€🙂")));
    for input in [r#""\uD800""#, r#""\U00110000""#, r#""\u0G00""#, r#""\u010""#, r#""\q""#] {
        assert!(parse(input).is_err(), "{input}");
    }
}

#[test]
fn duplicate_keys_and_ambiguous_types_are_refused() {
    for input in ["one: 1\n'one': 2\n", "{a: 1, \"a\": 2}"] {
        assert_eq!(parse(input).unwrap_err().why, "duplicate mapping key");
    }
    assert_eq!(parse("1: one").unwrap_err().why, "non-string mapping key; quote it");
    assert_eq!(parse("{true: yes}").unwrap_err().why, "non-string mapping key; quote it");
    assert_eq!(emit(&object(vec![("a", Value::Null), ("a", Value::Integer(1))])), Err(Unwritable::DuplicateKey));
}

#[test]
fn aliases_never_expand_and_explicit_tags_are_refused() {
    for input in ["*not_defined", "[x, *a]", "a: &a [x, x]\nb: &b [*a, *a]\nc: [*b, *b]\n", "{&a key: value}"] {
        assert_eq!(parse(input).unwrap_err().why, "anchors and aliases are not supported");
    }
    assert_eq!(parse("!!str 42").unwrap_err().why, "explicit tags are not supported");
    assert_eq!(parse("'&not-an-anchor'"), Ok(text("&not-an-anchor")));
}

#[test]
fn malformed_and_out_of_scope_forms_fail_at_the_input() {
    for source in ["[x", "[x,,y]", "[x] []", "{x: [1}", "{x 1}", "{x: 1,", "a: 1\n  b: 2", "a:\n  b: 2\n c: 3", "\ta: 1",
                   "abc\u{0}", "'unclosed", "a: |\n  line", "%YAML 1.2\n---\nx", "---\na\n---\nb", "---\n...\n..."] {
        assert!(parse(source).is_err(), "{source:?}");
    }
    for source in ["a: |", "a: >"] {
        assert_eq!(parse(source).unwrap_err().why, "block scalars are not supported", "{source:?}");
    }
    assert_eq!(parse("%x").unwrap_err().why, "unexpected scalar indicator");
    assert_eq!(parse("abc: 1\nabc: 2\n"), Err(Refused { line: 2, column: 1, why: "duplicate mapping key" }));
    assert_eq!(parse("a:\n  b: \"\\q\"\n"), Err(Refused { line: 2, column: 8, why: "unknown escape" }));
}

#[test]
fn input_and_output_are_bounded_by_bytes() {
    let max = "a".repeat(MAX_SIZE);
    assert_eq!(parse(&max), Ok(text(&max)));
    assert_eq!(parse(&(max.clone() + "b")).unwrap_err().why, "document byte limit exceeded");
    assert_eq!(emit(&text(&max)), Err(Unwritable::Size));
    assert_eq!(emit(&text(&"a".repeat(MAX_SIZE - 2))), Err(Unwritable::Size));
    let fits = text(&"a".repeat(MAX_SIZE - 3));
    assert_eq!(emit(&fits).unwrap().len(), MAX_SIZE);
    assert_eq!(parse(&emit(&fits).unwrap()).unwrap(), fits);
}

#[test]
fn the_same_depth_limit_holds_for_block_flow_and_mixed_collections() {
    let ok = format!("{}null{}", "[".repeat(MAX_DEPTH), "]".repeat(MAX_DEPTH));
    assert!(parse(&ok).is_ok());
    assert_eq!(parse(&format!("[{ok}]")).unwrap_err().why, "collection nesting limit exceeded");
    assert!(parse(&format!("a: [\n{ok}\n]")).is_err());
    let good = format!("leaf: {}null{}", "[".repeat(MAX_DEPTH - 1), "]".repeat(MAX_DEPTH - 1));
    assert!(parse(&good).is_ok());
    assert_eq!(parse(&format!("leaf: {ok}")).unwrap_err().why, "collection nesting limit exceeded");
    let mut block = String::new();
    for depth in 0..MAX_DEPTH {
        block.push_str(&format!("{}one:\n", " ".repeat(depth)));
    }
    assert!(parse(&block).is_ok());
    block.push_str(&format!("{}two: value\n", " ".repeat(MAX_DEPTH)));
    assert_eq!(parse(&block).unwrap_err().why, "collection nesting limit exceeded");
    let sequence = format!("{}null", "- ".repeat(MAX_DEPTH));
    assert!(parse(&sequence).is_ok());
    assert_eq!(parse(&format!("- {sequence}")).unwrap_err().why, "collection nesting limit exceeded");
    let mut value = Value::Null;
    for _ in 0..MAX_DEPTH {
        value = Value::Sequence(vec![value]);
    }
    assert!(emit(&value).is_ok());
    assert_eq!(emit(&Value::Sequence(vec![value])), Err(Unwritable::Depth));
}

#[test]
fn deterministic_writer_preserves_types_controls_and_unicode() {
    let value = object(vec![
        ("bool", text("false")), ("integer", Value::Integer(-17)), ("float", Value::Float(1.0)),
        ("null", Value::Null), ("a", text("Hi\n\t\"\\\u{80} ☕")),
    ]);
    let emitted = emit(&value).unwrap();
    assert_eq!(emitted, "{\"bool\": \"false\", \"integer\": -17, \"float\": 1e0, \"null\": null, \"a\": \"Hi\\n\\t\\\"\\\\\\u0080 ☕\"}\n");
    assert_eq!(parse(&emitted), Ok(value.clone()));
    assert_eq!(emit(&value).unwrap(), emitted);
    for x in [-0.0f64, 0.1, f64::MIN_POSITIVE, f64::MAX, f64::NEG_INFINITY, f64::INFINITY] {
        let written = emit(&Value::Float(x)).unwrap();
        let Value::Float(read) = parse(&written).unwrap() else { panic!("float changed type: {written}"); };
        assert_eq!(read.to_bits(), x.to_bits());
    }
    assert_eq!(emit(&Value::Float(f64::NAN)), Ok(".nan\n".to_owned()));
}

#[test]
fn unicode_prefixes_and_syntax_mutations_cannot_panic() {
    let input = "α:\n  - {\"ℓ\": 'π''😊', other: [false, null]}\nβ: \"\\u20ac\"\n";
    assert!(parse(input).is_ok());
    for (at, ch) in input.char_indices() {
        let _ = parse(&input[..at]);
        let end = at + ch.len_utf8();
        for replacement in ["", "'", "#", ":", "*", "\\", "😀"] {
            let changed = format!("{}{replacement}{}", &input[..at], &input[end..]);
            if let Ok(value) = parse(&changed) {
                let again = emit(&value).unwrap();
                assert_eq!(parse(&again), Ok(value), "{changed:?}");
            }
        }
    }
}
