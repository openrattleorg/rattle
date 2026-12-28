// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Rattle's declarations for a header, and what the C compiler has to agree
//! with before they are used.

use std::collections::{BTreeMap, BTreeSet};

use crate::lex::{Source, Token};
use crate::parse::{self, Body, Function, Header, Item, Kind, Signature, Type};
use crate::value::Value;

pub struct Written {
    /// The module.
    pub rattle: String,
    /// Assertions in C that each size, alignment, offset and constant is the one written.
    pub check: String,
    /// What was asked for and isn't there: its name and the reason.
    pub left_out: Vec<(String, String)>,
}

/// Words that Rust keeps, which get a `_` after them.
const KEYWORDS: [&str; 52] = [
    "Self", "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate", "do", "dyn", "else", "enum",
    "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let", "loop", "macro", "match", "mod", "move", "mut",
    "override", "priv", "pub", "ref", "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof",
    "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// Names that this module uses itself, so that a typedef can't take them.
const TAKEN: [&str; 29] = [
    "Option", "Some", "None", "Clone", "Copy", "bool", "char", "str", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64",
    "u128", "usize", "f32", "f64", "c_char", "c_int", "c_uint", "c_long", "c_ulong", "c_void", "c_uchar",
];

fn rattle_name(name: &str) -> String {
    let name = name.replace('$', "_");
    if KEYWORDS.contains(&name.as_str()) || TAKEN.contains(&name.as_str()) || name == "_" { format!("{name}_") } else { name }
}

/// A typedef that already has its meaning in Rattle: `typedef uint8_t u8;`, and the ones that `parse` knows.
fn is_builtin(name: &str) -> bool {
    matches!(name, "bool" | "i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize" | "f32" | "f64")
}

struct Writer<'a> {
    header: &'a Header,
    /// The name of each struct, union and enum in Rattle.
    names: Vec<String>,
    used: BTreeSet<&'static str>,
    done: BTreeSet<Item>,
    types: String,
    check: String,
}

/// The names of all tags. One without a name in C is named after what holds it, as bindgen does.
fn tag_names(header: &Header) -> Vec<String> {
    let mut names: Vec<Option<String>> = Vec::new();
    for (index, tag) in header.tags.iter().enumerate() {
        names.push(tag.name.as_ref().map(|name| {
            // `struct a` and a typedef `a` of another type are two types in C.
            let other = match header.typedefs.get(name) {
                Some(Type::Tag(target)) => *target != index,
                Some(_) => true,
                None => false,
            };
            if other { format!("{}_{name}", keyword(tag.kind)) } else { rattle_name(name) }
        }));
    }
    let mut loose = 0;
    for index in 0..header.tags.len() {
        let outer = match &names[index] {
            Some(name) => name.clone(),
            None => {
                loose += 1;
                format!("_bindgen_ty_{loose}")
            }
        };
        names[index] = Some(outer.clone());
        let Body::Fields(fields) = &header.tags[index].body else { continue };
        let mut inner = 0;
        for (_, field) in fields {
            let mut kind = field;
            while let Type::Pointer { to, .. } | Type::Array(to, _) = kind {
                kind = to;
            }
            if let Type::Tag(held) = kind {
                if names[*held].is_none() {
                    inner += 1;
                    names[*held] = Some(format!("{outer}__bindgen_ty_{inner}"));
                }
            }
        }
    }
    names.into_iter().map(|name| name.unwrap_or_default()).collect()
}

fn keyword(kind: Kind) -> &'static str {
    match kind {
        Kind::Struct => "struct",
        Kind::Union => "union",
        Kind::Enum => "enum",
    }
}

impl<'a> Writer<'a> {
    /// Why no value of this type can lie in memory as Rattle would write it.
    fn refusal_inner(&self, kind: &Type, seen_names: &mut Vec<String>, seen_tags: &mut Vec<usize>) -> Option<String> {
        match kind {
            Type::Refused(reason) => Some(format!("it has {reason}")),
            Type::Void | Type::Function(_) => Some("it has a value of a type without a size".to_string()),
            Type::Scalar(_) | Type::Pointer { .. } => None,
            Type::Named(name) => {
                if seen_names.contains(name) {
                    return Some(format!("the typedef `{name}` refers to itself"));
                }
                seen_names.push(name.clone());
                let out = match self.header.typedefs.get(name) {
                    Some(kind) => self.refusal_inner(kind, seen_names, seen_tags),
                    None => Some(format!("the type `{name}` is unknown")),
                };
                seen_names.pop();
                out
            }
            Type::Array(of, _) => self.refusal_inner(of, seen_names, seen_tags),
            Type::Tag(index) => {
                if seen_tags.contains(index) {
                    return Some(format!("`{}` contains itself", self.names[*index]));
                }
                seen_tags.push(*index);
                let out = match &self.header.tags[*index].body {
                    Body::Unknown => Some(format!("`{}` isn't defined", self.names[*index])),
                    Body::Refused(reason) => Some(format!("`{}` has {reason}", self.names[*index])),
                    Body::Constants { .. } => None,
                    Body::Fields(fields) => fields.iter().find_map(|(_, field)| self.refusal_inner(field, seen_names, seen_tags)),
                };
                seen_tags.pop();
                out
            }
        }
    }

    fn refusal(&self, kind: &Type) -> Option<String> {
        self.refusal_inner(kind, &mut Vec::new(), &mut Vec::new())
    }

    /// Whether a value holds a union, or an array without a length. In memory that's settled, but not in a call's registers.
    fn has_union(&self, kind: &Type) -> bool {
        self.has_union_inner(kind, &mut Vec::new())
    }

    fn has_union_inner(&self, kind: &Type, seen_tags: &mut Vec<usize>) -> bool {
        match self.header.resolve(kind) {
            Type::Array(of, length) => length.unwrap_or(0) == 0 || self.has_union_inner(of, seen_tags),
            Type::Tag(index) => {
                if seen_tags.contains(index) {
                    return true;
                }
                seen_tags.push(*index);
                let tag = &self.header.tags[*index];
                let out = match &tag.body {
                    Body::Fields(fields) => tag.kind == Kind::Union || fields.is_empty() || fields.iter().any(|(_, field)| self.has_union_inner(field, seen_tags)),
                    _ => false,
                };
                seen_tags.pop();
                out
            }
            _ => false,
        }
    }

    fn passing(&self, kind: &Type) -> Option<String> {
        if let Some(reason) = self.refusal(kind) {
            return Some(reason);
        }
        if self.has_union(kind) { Some("it passes a union, an empty struct or an array without a length by value".to_string()) } else { None }
    }

    fn signature_refusal(&self, signature: &Signature) -> Option<String> {
        if signature.variadic {
            return Some("it is variadic: declare it by hand for each list of arguments".to_string());
        }
        if *self.header.resolve(&signature.result) != Type::Void {
            if let Some(reason) = self.passing(&signature.result) {
                return Some(reason);
            }
        }
        signature.parameters.iter().find_map(|(_, kind)| self.passing(kind))
    }

    fn scalar(&mut self, name: &'static str) -> String {
        if name.starts_with("c_") {
            self.used.insert(name);
        }
        name.to_string()
    }

    /// A type in Rattle. What it names is written too.
    fn kind(&mut self, kind: &Type) -> String {
        let header = self.header;
        match kind {
            Type::Void => self.scalar("c_void"),
            Type::Scalar(name) => self.scalar(name),
            Type::Named(name) => {
                let Some(target) = header.typedefs.get(name) else { return self.scalar("c_void") };
                if let Type::Function(_) = header.resolve(target) {
                    return self.kind(target);
                }
                if is_builtin(name) || self.is_own_tag(name, target) {
                    return self.kind(target);
                }
                self.typedef(name);
                rattle_name(name)
            }
            Type::Tag(index) => {
                let tag = &header.tags[*index];
                if let (None, Body::Constants { of, .. }) = (&tag.name, &tag.body) {
                    return self.scalar(of);
                }
                self.tag(*index);
                self.names[*index].clone()
            }
            Type::Array(of, length) => format!("[{}; {}]", self.kind(of), length.unwrap_or(0)),
            Type::Function(signature) => self.function_pointer(signature),
            Type::Pointer { to, constant } => {
                if let Type::Function(signature) = header.resolve(to) {
                    return self.function_pointer(signature);
                }
                let word = if *constant { "const" } else { "mut" };
                let to = match header.resolve(to) {
                    // A pointer to an unknown thing can still be held and passed on.
                    Type::Refused(_) => self.scalar("c_void"),
                    // The first element's address is the array's.
                    Type::Array(of, None) => self.kind(of),
                    _ if self.array_refused(to) => self.scalar("c_void"),
                    _ => self.kind(to),
                };
                format!("*{word} {to}")
            }
            Type::Refused(_) => self.scalar("c_void"),
        }
    }

    fn array_refused(&self, kind: &Type) -> bool {
        matches!(self.header.resolve(kind), Type::Array(..)) && self.refusal(kind).is_some()
    }

    fn is_own_tag(&self, name: &str, target: &Type) -> bool {
        matches!(target, Type::Tag(index) if self.header.tags[*index].name.as_deref() == Some(name))
    }

    /// C's pointers to functions can be null, and Rattle's can't.
    fn function_pointer(&mut self, signature: &Signature) -> String {
        if self.signature_refusal(signature).is_some() {
            return format!("*const {}", self.scalar("c_void"));
        }
        let parameters: Vec<String> = signature.parameters.iter().map(|(_, kind)| self.kind(kind)).collect();
        format!("Option<extern \"C\" fn({}){}>", parameters.join(", "), self.result(&signature.result))
    }

    fn result(&mut self, result: &Type) -> String {
        if *self.header.resolve(result) == Type::Void { String::new() } else { format!(" -> {}", self.kind(result)) }
    }

    fn typedef(&mut self, name: &str) {
        if !self.done.insert(Item::Typedef(name.to_string())) {
            return;
        }
        let Some(target) = self.header.typedefs.get(name) else { return };
        let target = self.kind(target);
        self.types.push_str(&format!("pub type {} = {target};\n\n", rattle_name(name)));
    }

    fn tag(&mut self, index: usize) {
        if !self.done.insert(Item::Tag(index)) {
            return;
        }
        let header = self.header;
        let tag = &header.tags[index];
        let name = self.names[index].clone();
        let whole = Type::Tag(index);
        if let Body::Constants { of, .. } = &tag.body {
            let of = self.scalar(of);
            self.types.push_str(&format!("pub type {name} = {of};\n\n"));
            self.assert_layout(index);
            return;
        }
        if let Some(reason) = self.refusal(&whole) {
            let reason = match &tag.body {
                Body::Unknown => "The header doesn't define it".to_string(),
                _ => format!("Rattle can't lay it out, since {reason}"),
            };
            self.types.push_str(&format!("/// {reason}, so only pointers to it are of use.\n#[repr(C)]\npub struct {name} {{\n    _private: [u8; 0],\n}}\n\n"));
            return;
        }
        let Body::Fields(fields) = &tag.body else { return };
        let mut text = "#[repr(C)]\n#[derive(Clone, Copy)]\n".to_string();
        if tag.kind == Kind::Union {
            // Its bytes, in units of its alignment. Rattle has no unions.
            let (size, align) = header.layout(&whole).unwrap_or((0, 1));
            text.insert_str(0, "/// A union, as its bytes: read or write a field through a pointer that is cast to the field's type.\n");
            text.push_str(&format!("pub struct {name} {{\n    pub bytes: [u{}; {}],\n}}\n\n", align * 8, size / align));
        } else {
            text.push_str(&format!("pub struct {name} {{\n"));
            let mut unnamed = 0;
            for (field, kind) in fields {
                let field = match field {
                    Some(field) => rattle_name(field),
                    None => {
                        unnamed += 1;
                        format!("__bindgen_anon_{unnamed}")
                    }
                };
                text.push_str(&format!("    pub {field}: {},\n", self.kind(kind)));
            }
            text.push_str("}\n\n");
        }
        self.types.push_str(&text);
        self.assert_layout(index);
    }

    /// C has to find the same size, alignment and offsets, or an attribute was missed.
    fn assert_layout(&mut self, index: usize) {
        let header = self.header;
        let tag = &header.tags[index];
        let (Some(in_c), Some((size, align))) = (&tag.in_c, header.layout(&Type::Tag(index))) else { return };
        self.check.push_str(&format!("_Static_assert(sizeof({in_c}) == {size}, \"the size of {in_c}\");\n"));
        self.check.push_str(&format!("_Static_assert(__alignof__({in_c}) == {align}, \"the alignment of {in_c}\");\n"));
        let Body::Fields(fields) = &tag.body else { return };
        let mut at: u64 = 0;
        for (field, kind) in fields {
            let Some((size, align)) = header.layout(kind) else { return };
            if tag.kind == Kind::Struct {
                at = at.next_multiple_of(align);
            }
            if let Some(field) = field {
                self.check.push_str(&format!(
                    "_Static_assert(__builtin_offsetof({in_c}, {field}) == {at}, \"the place of {field} in {in_c}\");\n"
                ));
                // C has no sizeof for an array without a length, but it has one for its element.
                let (size, first) = match header.resolve(kind) {
                    Type::Array(of, None) => (header.layout(of).map_or(0, |(size, _)| size), "[0]"),
                    _ => (size, ""),
                };
                self.check.push_str(&format!("_Static_assert(sizeof((({in_c} *)0)->{field}{first}) == {size}, \"the size of {field}{first} in {in_c}\");\n"));
            }
            if tag.kind == Kind::Struct {
                at += size;
            }
        }
    }

    fn function(&mut self, name: &str, function: &Function, underscore: bool) -> String {
        let mut text = String::new();
        let written = rattle_name(name);
        let symbol = symbol(name, function, underscore);
        if symbol != written {
            text.push_str(&format!("    #[link_name = \"{}\"]\n", symbol));
        }
        let mut parameters = Vec::new();
        for (at, (parameter, kind)) in function.signature.parameters.iter().enumerate() {
            let parameter = match parameter {
                Some(parameter) => rattle_name(parameter),
                None => format!("arg{}", at + 1),
            };
            parameters.push(format!("{parameter}: {}", self.kind(kind)));
        }
        let result = if function.never_returns { " -> !".to_string() } else { self.result(&function.signature.result) };
        let line = format!("    pub fn {written}({}){result};\n", parameters.join(", "));
        if line.len() <= 121 {
            text.push_str(&line);
        } else {
            text.push_str(&format!("    pub fn {written}(\n        {},\n    ){result};\n", parameters.join(",\n        ")));
        }
        text
    }
}

/// The name that a linker knows a function by.
fn symbol(name: &str, function: &Function, underscore: bool) -> String {
    match &function.label {
        // On macOS a label has the underscore that the compiler puts before every name.
        Some(label) => {
            let label = String::from_utf8_lossy(label).to_string();
            if underscore { label.strip_prefix('_').unwrap_or(&label).to_string() } else { label }
        }
        None => name.to_string(),
    }
}

/// Rattle's `link_name` takes an identifier only.
fn symbol_refusal(symbol: &str) -> Option<String> {
    let plain = !symbol.is_empty() && symbol.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
    if plain { None } else { Some(format!("`link_name` can't say its symbol, `{symbol}`")) }
}

fn value_type(value: Value) -> &'static str {
    match (value.unsigned, value.long) {
        (false, false) => "c_int",
        (true, false) => "c_uint",
        (false, true) => "c_long",
        (true, true) => "c_ulong",
    }
}

/// A value as C writes it, so that no literal is too large for its type.
fn in_c(value: Value) -> String {
    let suffix = match (value.unsigned, value.long) {
        (false, false) => "",
        (true, false) => "u",
        (false, true) => "l",
        (true, true) => "ul",
    };
    if value.number < 0 { format!("({}{suffix} - 1)", value.number + 1) } else { format!("{}{suffix}", value.number) }
}

/// The macros whose text is an integer or a string: each name with its line in Rattle and its assertion in C.
fn macros(source: &Source, header: Header, files: &BTreeSet<usize>) -> (Vec<(String, &'static str, String, String)>, Header) {
    let bodies: BTreeMap<&str, &Vec<Token>> = source.macros.iter().map(|one| (one.name.as_str(), &one.body)).collect();
    let mut found = Vec::new();
    let mut header = header;
    for one in &source.macros {
        if !files.contains(&one.file) || header.constants.contains_key(&one.name) || header.functions.contains_key(&one.name) {
            continue;
        }
        let Some(tokens) = expand(&one.body, &bodies, &mut vec![one.name.as_str()]) else { continue };
        if tokens.is_empty() {
            continue;
        }
        let name = rattle_name(&one.name);
        let texts: Vec<&Vec<u8>> = tokens
            .iter()
            .filter_map(|token| match token {
                Token::Text(text) => Some(text),
                _ => None,
            })
            .collect();
        if texts.len() == tokens.len() {
            let mut bytes: Vec<u8> = Vec::new();
            for text in texts {
                bytes.extend_from_slice(text);
            }
            let text: String = bytes.iter().map(|byte| std::ascii::escape_default(*byte).to_string()).collect();
            let length = bytes.len() + 1;
            let line = format!("pub const {name}: &[u8; {length}] = b\"{text}\\0\";\n");
            found.push((one.name.clone(), "", line, format!("_Static_assert(sizeof({}) == {length}, \"{}\");\n", one.name, one.name)));
            continue;
        }
        if let Some((of, value)) = float(&tokens) {
            found.push((one.name.clone(), of, format!("pub const {name}: {of} = {value};\n"), String::new()));
            continue;
        }
        let (value, back) = parse::evaluate(tokens, header);
        header = back;
        if let Some(value) = value {
            let of = value_type(value);
            let line = format!("pub const {name}: {of} = {};\n", value.number);
            found.push((one.name.clone(), of, line, format!("_Static_assert(({}) == {}, \"{}\");\n", one.name, in_c(value), one.name)));
        }
    }
    (found, header)
}

/// `1.5`, `-1.5` or `(1.5f)`: its type, and how Rattle writes it.
fn float(tokens: &[Token]) -> Option<(&'static str, String)> {
    match tokens {
        [Token::Sign("("), inner @ .., Token::Sign(")")] => float(inner),
        [Token::Sign("-"), Token::Number(number)] => float_literal(number).map(|(of, value)| (of, format!("-{value}"))),
        [Token::Number(number)] => float_literal(number),
        _ => None,
    }
}

fn float_literal(number: &str) -> Option<(&'static str, String)> {
    let lower = number.to_ascii_lowercase();
    if lower.starts_with("0x") || !(lower.contains('.') || lower.contains('e')) {
        return None;
    }
    let (of, digits) = match lower.strip_suffix('f') {
        Some(digits) => ("c_float", digits),
        None => ("c_double", lower.as_str()),
    };
    // Any other suffix, such as the l of a long double, isn't a number here.
    if !digits.bytes().all(|byte| byte.is_ascii_digit() || matches!(byte, b'.' | b'e' | b'+' | b'-')) {
        return None;
    }
    let (whole, exponent) = digits.split_once('e').unwrap_or((digits, ""));
    let (before, after) = whole.split_once('.').unwrap_or((whole, ""));
    let or_zero = |digits: &str| if digits.is_empty() { "0".to_string() } else { digits.to_string() };
    let exponent = if exponent.is_empty() { String::new() } else { format!("e{exponent}") };
    Some((of, format!("{}.{}{exponent}", or_zero(before), or_zero(after))))
}

/// The most tokens that a macro may grow to.
const MAX_MACRO: usize = 1000;

/// A macro's tokens with the macros in them replaced, as the preprocessor does it.
fn expand<'a>(body: &[Token], bodies: &BTreeMap<&'a str, &'a Vec<Token>>, inside: &mut Vec<&'a str>) -> Option<Vec<Token>> {
    if inside.len() > 50 {
        return None;
    }
    let mut out = Vec::new();
    for token in body {
        let known = match token {
            Token::Word(word) => bodies.get_key_value(word.as_str()).filter(|(name, _)| !inside.contains(*name)),
            _ => None,
        };
        match known {
            Some((name, body)) => {
                inside.push(*name);
                let more = expand(body, bodies, inside);
                inside.pop();
                out.extend(more?);
            }
            None => out.push(token.clone()),
        }
        if out.len() > MAX_MACRO {
            return None;
        }
    }
    Some(out)
}

/// The module for what `wanted` files declare, and for each type that it needs.
pub fn module(source: &Source, wanted: &dyn Fn(&str) -> bool, title: &str) -> Written {
    let header = parse::read(source);
    let files: BTreeSet<usize> = (0..source.files.len()).filter(|index| wanted(&source.files[*index])).collect();
    let (macros, header) = macros(source, header, &files);
    let underscore = source
        .macros
        .iter()
        .any(|one| one.name == "__USER_LABEL_PREFIX__" && one.body == [Token::Word("_".to_string())]);

    let mut writer = Writer {
        header: &header,
        names: tag_names(&header),
        used: BTreeSet::new(),
        done: BTreeSet::new(),
        types: String::new(),
        check: String::new(),
    };
    let mut left_out: Vec<(String, String)> = Vec::new();
    let mut functions = String::new();
    let mut constants = String::new();
    for (item, file) in &header.items {
        if !files.contains(file) {
            continue;
        }
        match item {
            Item::Tag(index) => {
                let tag = &header.tags[*index];
                if tag.name.is_some() {
                    writer.tag(*index);
                }
                if let Body::Constants { names, of } = &tag.body {
                    let of = if tag.name.is_some() { writer.names[*index].clone() } else { writer.scalar(of) };
                    for (name, value) in names {
                        constants.push_str(&format!("pub const {}: {of} = {};\n", rattle_name(name), value.number));
                        writer.check.push_str(&format!("_Static_assert({name} == {}, \"{name}\");\n", in_c(*value)));
                    }
                }
            }
            Item::Typedef(name) => {
                let target = &header.typedefs[name];
                if let Type::Refused(reason) = header.resolve(target) {
                    left_out.push((name.clone(), format!("it has {reason}")));
                } else {
                    writer.kind(&Type::Named(name.clone()));
                }
            }
            Item::Function(name) => {
                let function = &header.functions[name];
                let refused = function.refused.clone().or_else(|| writer.signature_refusal(&function.signature));
                match refused.or_else(|| symbol_refusal(&symbol(name, function, underscore))) {
                    Some(reason) => left_out.push((name.clone(), reason)),
                    None => functions.push_str(&writer.function(name, function, underscore)),
                }
            }
            Item::Variable(name) => left_out.push((name.clone(), "Rattle can't name a variable of foreign code".to_string())),
        }
    }
    for (file, line, reason) in &header.unread {
        if files.contains(file) {
            left_out.push((format!("line {line}"), reason.clone()));
        }
    }
    for (_, of, line, check) in &macros {
        if !of.is_empty() {
            writer.scalar(of);
        }
        constants.push_str(line);
        writer.check.push_str(check);
    }

    let mut rattle = format!("//! Made by bindgen from `{title}`. Change the header, and not this file.\n");
    if !left_out.is_empty() {
        rattle.push_str("//!\n//! Left out:\n");
        for (name, reason) in &left_out {
            rattle.push_str(&format!("//! - `{name}`: {reason}.\n"));
        }
    }
    rattle.push_str("\n#![allow(dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals)]\n\n");
    if !writer.used.is_empty() {
        let used: Vec<&str> = writer.used.iter().copied().collect();
        rattle.push_str(&format!("use std::ffi::{};\n\n", if used.len() == 1 { used[0].to_string() } else { format!("{{{}}}", used.join(", ")) }));
    }
    if !constants.is_empty() {
        rattle.push_str(&constants);
        rattle.push('\n');
    }
    rattle.push_str(&writer.types);
    if !functions.is_empty() {
        rattle.push_str(&format!("unsafe extern \"C\" {{\n{functions}}}\n"));
    }
    let rattle = format!("{}\n", rattle.trim_end());
    Written { rattle, check: writer.check, left_out }
}
