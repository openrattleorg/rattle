#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Checks library/unproved/serde_json. It builds the standard library, the crate and a program from their sources.
# Python writes texts, the program reads each and writes it again, and Python compares the two values. What the
# program says of a wrong text is what the crate of that name says. The program also checks the macro and conversions.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
library=$(realpath -s "$(dirname "$0")/../../library")
mkdir -p "$1"
cd "$1"

cat > app.rt <<'END'
#![dialect(Rust)]

use serde_json::Value::{Array, Object};
use serde_json::{Map, Number, Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};

fn read(all: Value) {
    type Members = BTreeMap<String, (bool, Option<String>)>;
    let members: Members = serde_json::from_value(all["members"].clone()).unwrap();
    assert!(members["a"] == (true, None) && members["b"] == (false, Some("x".to_string())));
    let set: BTreeSet<String> = serde_json::from_value(all["set"].clone()).unwrap();
    assert!(set.len() == 2 && set.contains("one"));
    let rows: Vec<(String, u8, bool)> = serde_json::from_value(all["rows"].clone()).unwrap();
    assert!(rows == [("r".to_string(), 255, true)]);
    let nested: (u64, (i64, Value), [f64; 2]) = serde_json::from_value(json!([1, [-2, null], [1, 0.5]])).unwrap();
    assert!(nested == (1, (-2, Value::Null), [1.0, 0.5]));

    let refused = [
        serde_json::from_value::<u8>(json!(256)).map(drop),
        serde_json::from_value::<u64>(json!(-1)).map(drop),
        serde_json::from_value::<u64>(json!(1.0)).map(drop),
        serde_json::from_value::<String>(json!(null)).map(drop),
        serde_json::from_value::<(u8, u8)>(json!([1])).map(drop),
        serde_json::from_value::<(u8, u8)>(json!([1, 2, 3])).map(drop),
        serde_json::from_value::<Vec<bool>>(json!([true, "x"])).map(drop),
        serde_json::from_str::<bool>("1").map(drop),
    ];
    for (at, it) in refused.into_iter().enumerate() {
        let why = it.expect_err("it was read");
        assert!(why.is_data() && !why.is_syntax(), "{at}: {why}");
    }
}

fn written() {
    let name = String::from("name");
    let some = Some(3u8);
    let mut all = json!({
        "z": [1, -2, 1.5, "t", null, true, [], {}, [[]], {"k": null},],
        name.as_str(): name.len() + 1,
        "sum": 1 + 2,
        "option": some,
        "tuple": ("a", 1, None::<bool>),
        "vec": vec![name.clone(), "b".to_string()],
        "members": {"a": [true, null], "b": [false, "x"]},
        "set": ["one", "two", "one"],
        "rows": [["r", 255, true]],
    });
    let text = concat!(
        r#"{"members":{"a":[true,null],"b":[false,"x"]},"name":5,"option":3,"rows":[["r",255,true]],"#,
        r#""set":["one","two","one"],"sum":3,"tuple":["a",1,null],"vec":["name","b"],"#,
        r#""z":[1,-2,1.5,"t",null,true,[],{},[[]],{"k":null}]}"#,
    );
    assert!(all.to_string() == text, "{all}");
    assert!(serde_json::to_vec(&all).unwrap() == text.as_bytes() && format!("{all:#}").starts_with("{\n  \"members\": {\n"));
    assert!(serde_json::from_reader::<_, Value>(text.as_bytes()).unwrap() == all);
    let mut out = Vec::new();
    serde_json::to_writer(&mut out, &all).unwrap();
    assert!(out == text.as_bytes());
    read(all.clone());

    assert!(all["z"][0] == 1 && all["z"][3] == "t" && all["no"]["such"][7].is_null() && all.get("no").is_none());
    assert!(all["name"].as_u64() == Some(5) && all["z"][1].as_i64() == Some(-2) && all["z"][2].as_f64() == Some(1.5));
    assert!(matches!(&all["z"], Array(it) if it.len() == 10) && matches!(&all["members"], Object(it) if it.len() == 2));
    assert!(all.pointer("/members/b/1") == Some(&json!("x")) && all.pointer("/members/c").is_none());
    all["new"]["deep"] = json!(1);
    all["z"][0] = Value::from("changed");
    assert!(all["new"]["deep"] == 1 && all["z"][0].take() == "changed" && all["z"][0].is_null());
    let members = all.as_object_mut().unwrap();
    assert!(members.remove("z").is_some() && !members.contains_key("z"));
    *members.entry("sum").or_insert(json!(0)) = json!(9);
    members.insert("sum2".to_string(), json!(4));
    assert!(members.values().filter(|it| it.is_u64()).count() == 4);

    let map: Map<String, Value> = [("b", 1), ("a", 2)].into_iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
    assert!(serde_json::to_string(&map).unwrap() == r#"{"a":2,"b":1}"#);
    let map: HashMap<u8, &str> = HashMap::from([(7, "seven")]);
    assert!(serde_json::to_value(&map).unwrap() == json!({"7": "seven"}));
    assert!(Value::from_iter([1, 2]) == json!([1, 2]) && Value::default().is_null());
    assert!(json!(f64::NAN).is_null() && Number::from_f64(f64::INFINITY).is_none());
    assert!(json!(u64::MAX).to_string() == "18446744073709551615" && json!(i64::MIN).to_string() == "-9223372036854775808");
}

fn streams() {
    let text = "{\"a\":1} [2]3 \"x\"\n4 ";
    let mut stream = serde_json::Deserializer::from_str(text).into_iter::<Value>();
    let mut ends = Vec::new();
    while let Some(it) = stream.next() {
        ends.push((it.unwrap().to_string(), stream.byte_offset()));
    }
    let expected = [("{\"a\":1}", 7), ("[2]", 11), ("3", 12), ("\"x\"", 16), ("4", 18)];
    assert!(ends.iter().map(|(it, at)| (it.as_str(), *at)).eq(expected), "{ends:?}");
    let mut stream = serde_json::Deserializer::from_str("1 [2, 3").into_iter::<Value>();
    assert!(stream.next().unwrap().unwrap() == 1);
    assert!(stream.next().unwrap().unwrap_err().is_eof() && stream.byte_offset() == 2);
}

fn main() {
    written();
    streams();
    let texts = std::fs::read("texts").unwrap();
    for text in texts.split(|&it| it == 0) {
        match serde_json::from_slice::<Value>(text) {
            Ok(it) => {
                let pretty = serde_json::to_string_pretty(&it).unwrap();
                println!("ok {} {it}", serde_json::to_string(&pretty).unwrap());
            }
            Err(why) => println!("error {why}"),
        }
    }
    println!("end");
}
END

cat > check.py <<'END'
import json
import math
import random
import sys

WRONG = {
    "": "EOF while parsing a value at line 1 column 0",
    " \n ": "EOF while parsing a value at line 2 column 1",
    "nul": "EOF while parsing a value at line 1 column 3",
    "nulL": "expected ident at line 1 column 4",
    "x": "expected value at line 1 column 1",
    "NaN": "expected value at line 1 column 1",
    "1 2": "trailing characters at line 1 column 3",
    "[1": "EOF while parsing a list at line 1 column 2",
    "[1,": "EOF while parsing a value at line 1 column 3",
    '{"a":1,': "EOF while parsing a value at line 1 column 7",
    "[1,]": "trailing comma at line 1 column 4",
    "[,1]": "expected value at line 1 column 2",
    "[1 2]": "expected `,` or `]` at line 1 column 4",
    "{": "EOF while parsing an object at line 1 column 1",
    '{"a"': "EOF while parsing an object at line 1 column 4",
    '{"a":': "EOF while parsing a value at line 1 column 5",
    '{"a" 1}': "expected `:` at line 1 column 6",
    '{"a":1,}': "trailing comma at line 1 column 8",
    '{"a":1 "b"}': "expected `,` or `}` at line 1 column 8",
    '{"a":\n1': "EOF while parsing an object at line 2 column 1",
    "{1:2}": "key must be a string at line 1 column 2",
    '"a': "EOF while parsing a string at line 1 column 2",
    '"a\nb"': "control character (\\u0000-\\u001F) found while parsing a string at line 2 column 0",
    '"\\x"': "invalid escape at line 1 column 3",
    '"\\u12"': "EOF while parsing a string at line 1 column 6",
    '"\\u12g4"': "invalid escape at line 1 column 7",
    '"\\ud800"': "unexpected end of hex escape at line 1 column 8",
    '"\\ud800\\u0041"': "lone leading surrogate in hex escape at line 1 column 13",
    '"\\udc00"': "lone leading surrogate in hex escape at line 1 column 7",
    "01": "invalid number at line 1 column 2",
    "-": "EOF while parsing a value at line 1 column 1",
    "-x": "invalid number at line 1 column 2",
    "1.": "EOF while parsing a value at line 1 column 2",
    "1.x": "invalid number at line 1 column 3",
    "1e+": "EOF while parsing a value at line 1 column 3",
    "+1": "expected value at line 1 column 1",
    "1e999": "number out of range at line 1 column 5",
    "[" * 128 + "]" * 128: "recursion limit exceeded at line 1 column 128",
}
RIGHT = [
    "0", "-0", "-0.0", "18446744073709551615", "18446744073709551616", "-9223372036854775808",
    "-9223372036854775809", "1e5", "1E-7", "123456789012345680.0", "1e16", "5e-324", "1.7976931348623157e308",
    "0.00001", "0.000001", " [ ] ", "{ }", '{"b":1,"a":2,"b":3}', '"\\ud83d\\ude00 \\u0000\\/\\b\\f\\n\\r\\t\\"\\\\"',
    '"\x7f\u2028\U0010ffff"', "[" * 127 + "]" * 127,
]


def value(noise, depth):
    kind = noise.randrange(5 if depth == 0 else 7)
    if kind == 0:
        return noise.choice([None, True, False])
    if kind == 1:
        return noise.choice([-1, 1]) * noise.getrandbits(noise.randrange(1, 64))
    if kind == 2:
        return noise.choice([noise.random(), noise.uniform(-1e20, 1e20), 10.0 ** noise.randrange(-300, 300)])
    if kind in (3, 4):
        return "".join(chr(noise.choice([noise.randrange(128), noise.randrange(0xD800), noise.randrange(0xE000, 0x110000)]))
                       for _ in range(noise.randrange(6)))
    count = noise.randrange(5)
    if kind == 5:
        return [value(noise, depth - 1) for _ in range(count)]
    return {value(random.Random(noise.random()), 0).__str__(): value(noise, depth - 1) for _ in range(count)}


def texts():
    noise = random.Random(2077)
    all = list(WRONG) + RIGHT
    for _ in range(2000):
        layout = noise.choice([{}, {"indent": 1}, {"separators": (",", ":")}, {"ensure_ascii": False}])
        all.append(json.dumps(value(noise, 4), **layout))
    return all


def read(text):
    """The value as the crate reads it: 64 bits are the most that a whole number has."""
    def whole(it):
        number = int(it)
        return float(it) if it == "-0" or not -(2**63) <= number < 2**64 else number
    return json.loads(text, parse_int=whole)


def same(a, b):
    if type(a) is not type(b):
        return False
    if isinstance(a, float):
        return a == b and math.copysign(1, a) == math.copysign(1, b)
    if isinstance(a, list):
        return len(a) == len(b) and all(map(same, a, b))
    if isinstance(a, dict):
        return sorted(a) == list(b) and all(same(a[key], b[key]) for key in a)
    return a == b


def has_float(it):
    if isinstance(it, (list, dict)):
        return any(map(has_float, it.values() if isinstance(it, dict) else it))
    return isinstance(it, float)


def verify(lines):
    if lines[-1:] != ["end"] or len(lines) != len(texts()) + 1:
        sys.exit(f"the program printed {len(lines)} lines")
    for text, line in zip(texts(), lines):
        if text in WRONG:
            if line != "error " + WRONG[text]:
                sys.exit(f"{text!r} gives {line!r}, and not {WRONG[text]!r}")
            continue
        expected = read(text)
        if not line.startswith("ok "):
            sys.exit(f"{text!r} gives {line!r}")
        pretty, end = json.JSONDecoder().raw_decode(line[3:])
        compact = line[3:][end + 1:]
        if not same(expected, json.loads(compact)) or not same(expected, json.loads(pretty)):
            sys.exit(f"{text!r} came back as {compact!r} and {pretty!r}")
        if not has_float(expected):
            layout = {"ensure_ascii": False, "sort_keys": True}
            if compact != json.dumps(expected, separators=(",", ":"), **layout):
                sys.exit(f"{text!r} is written as {compact!r}")
            if pretty != json.dumps(expected, indent=2, **layout):
                sys.exit(f"{text!r} is laid out as {pretty!r}")


if sys.argv[1:]:
    with open(sys.argv[1], encoding="utf-8", newline="\n") as output:
        verify(output.read().removesuffix("\n").split("\n"))
else:
    with open("texts", "wb") as out:
        out.write(b"\0".join(text.encode() for text in texts()))
END

"$rattle" build --unproved --baseline --library-crates core,os,access,heap,global,alloc,std \
    --crate-name app --output app \
    core="$library/core/src/lib.rt" os="$library/os/src/lib.rt,core" access="$library/access/src/lib.rt,core,os" \
    heap="$library/heap/src/lib.rt,core,access,os" global="$library/global/src/lib.rt,core" \
    alloc="$library/alloc/src/lib.rt,core,global" std="$library/std/src/lib.rt,core,access,alloc,global,heap,os" \
    serde_json="$library/unproved/serde_json/src/lib.rt,core,std" app=app.rt,core,std,serde_json
python3 check.py
./app > output
python3 check.py output
