// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! C's declarations of what the crate exports, and of the types that this
//! needs.

use std::collections::{BTreeMap, BTreeSet};

use crate::lex::{self, Token};
use crate::names::{Crate, Found};
use crate::parse::{Export, Kind, Type};
use crate::value;

const MAX_DEPTH: usize = 64;

/// What C or C++ keeps, or what the three headers define.
const KEPT: [&str; 101] = [
    "alignas", "alignof", "and", "and_eq", "asm", "auto", "bitand", "bitor", "bool", "break", "case", "catch", "char", "char16_t",
    "char32_t", "char8_t", "class", "co_await", "co_return", "co_yield", "compl", "concept", "const", "const_cast", "consteval",
    "constexpr", "constinit", "continue", "decltype", "default", "delete", "do", "double", "dynamic_cast", "else", "enum",
    "explicit", "export", "extern", "false", "float", "for", "friend", "goto", "if", "inline", "int", "long", "mutable",
    "namespace", "new", "noexcept", "not", "not_eq", "nullptr", "operator", "or", "or_eq", "private", "protected", "public",
    "register", "reinterpret_cast", "requires", "restrict", "return", "short", "signed", "sizeof", "static", "static_assert",
    "static_cast", "struct", "switch", "template", "this", "thread_local", "throw", "true", "try", "typedef", "typeid", "typename",
    "typeof", "typeof_unqual", "union", "unsigned", "using", "virtual", "void", "volatile", "wchar_t", "while", "xor", "xor_eq",
    "NULL", "offsetof", "max_align_t", "nullptr_t", "unix", "linux",
];

/// A type as C has it. Each name is resolved.
#[derive(Clone, Debug, PartialEq)]
enum CType {
    /// A type of C's own.
    Base(String),
    /// A struct or an enum of the crate's.
    Item(usize),
    /// To what, and whether C may write to it.
    Pointer(bool, Box<CType>),
    Array(Box<CType>, i128),
    Function(Vec<(String, CType)>, Box<CType>),
    /// What takes no place.
    Nothing,
}

/// Why a type has no form in C.
#[derive(Clone, Debug)]
enum No {
    /// It isn't known how long it is, so a pointer to it has two words.
    Wide(String),
    Unsaid(String),
}

impl No {
    fn reason(self) -> String {
        match self {
            No::Wide(reason) | No::Unsaid(reason) => reason,
        }
    }
}

struct Settled {
    ty: CType,
    never_null: bool,
}

/// One word of a function's parameter or a struct's field.
#[derive(Clone, Debug)]
struct Place {
    name: String,
    ty: CType,
    docs: Vec<String>,
}

/// What the header says of a struct or an enum.
#[derive(Clone, Debug)]
enum Body {
    Fields(Vec<Place>),
    /// The integer that an enum is, or `None` for one of C's own, and its names.
    Names(Option<String>, Vec<(String, i128, Vec<String>)>),
    /// It is known by its name alone. The reason is `None` if it wasn't meant to be more.
    Opaque(Option<String>),
}

struct Function {
    symbol: String,
    docs: Vec<String>,
    parameters: Vec<Place>,
    result: CType,
    never_null: Vec<String>,
}

pub struct Written {
    pub header: String,
    /// Each function that is exported and isn't declared, and why.
    pub left_out: Vec<(String, String)>,
    pub functions: usize,
}

struct Writer<'a> {
    all: &'a Crate,
    bodies: BTreeMap<usize, Body>,
    /// The items whose fields are being settled.
    open: Vec<usize>,
}

fn unsaid<T>(reason: &str) -> Result<T, No> {
    Err(No::Unsaid(reason.to_string()))
}

/// The types that are C's under a name of Rattle's.
fn number(name: &str) -> Option<&'static str> {
    Some(match name {
        "u8" => "uint8_t",
        "u16" => "uint16_t",
        "u32" | "char" => "uint32_t",
        "u64" => "uint64_t",
        "u128" => "unsigned __int128",
        "usize" => "size_t",
        "i8" => "int8_t",
        "i16" => "int16_t",
        "i32" => "int32_t",
        "i64" => "int64_t",
        "i128" => "__int128",
        "isize" => "ptrdiff_t",
        "f32" => "float",
        "f64" => "double",
        "bool" => "bool",
        _ => return None,
    })
}

fn c_number(name: &str) -> Option<&'static str> {
    Some(match name {
        "c_char" => "char",
        "c_schar" => "signed char",
        "c_uchar" => "unsigned char",
        "c_short" => "short",
        "c_ushort" => "unsigned short",
        "c_int" => "int",
        "c_uint" => "unsigned int",
        "c_long" => "long",
        "c_ulong" => "unsigned long",
        "c_longlong" => "long long",
        "c_ulonglong" => "unsigned long long",
        "c_float" => "float",
        "c_double" => "double",
        "c_void" => "void",
        _ => return None,
    })
}

/// Whether a path outside the crate is one of Rattle's own libraries, or a name that needs no `use`.
fn is_standard(path: &[String]) -> bool {
    path.len() == 1 || matches!(path[0].as_str(), "std" | "core" | "alloc")
}

impl<'a> Writer<'a> {
    /// The type as C has it where its value is, or, unless `by_value`, where only its address is.
    fn settle(&mut self, module: usize, ty: &Type, by_value: bool, depth: usize) -> Result<Settled, No> {
        if depth > MAX_DEPTH {
            return unsaid("a type with too many layers");
        }
        let plain = |ty: CType| Ok(Settled { ty, never_null: false });
        match ty {
            Type::Unit | Type::Never => plain(CType::Nothing),
            Type::Other(reason) => unsaid(reason),
            Type::Slice(_) => Err(No::Wide("a slice that isn't behind a parameter's or a field's reference".to_string())),
            Type::Dyn => Err(No::Wide("a `dyn` type".to_string())),
            Type::Pointer(mutable, to) => plain(self.pointer(module, *mutable, to, depth)?),
            Type::Reference(mutable, to) => Ok(Settled { ty: self.pointer(module, *mutable, to, depth)?, never_null: true }),
            Type::Array(element, length) => {
                let element = self.settle(module, element, true, depth + 1)?.ty;
                let Some(length) = value::range("usize").and_then(|range| value::read(self.all, module, length, range, 0)) else {
                    return unsaid("an array whose length isn't read");
                };
                if element == CType::Nothing || length == 0 {
                    return unsaid("an array that takes no place");
                }
                plain(CType::Array(Box::new(element), length))
            }
            Type::Function(parameters, result) => {
                let (places, _) = self.parameters(module, parameters, depth + 1)?;
                let result = self.settle(module, result, true, depth + 1)?.ty;
                if matches!(result, CType::Array(..)) {
                    return unsaid("an array as a result");
                }
                let parameters = places.into_iter().map(|place| (place.name, place.ty)).collect();
                Ok(Settled { ty: CType::Function(parameters, Box::new(result)), never_null: true })
            }
            Type::Path(path, arguments) => match self.all.find(module, path, false) {
                Found::Item(index) => self.item(index, by_value, depth),
                Found::Outside(path) => self.outside(module, &path, arguments, depth),
                Found::Module(_) | Found::Nothing => unsaid(&format!("`{}`, which isn't found", path.join("::"))),
            },
        }
    }

    fn pointer(&mut self, module: usize, mutable: bool, to: &Type, depth: usize) -> Result<CType, No> {
        let to = match self.settle(module, to, false, depth + 1) {
            Ok(Settled { ty: CType::Nothing, .. }) | Err(No::Unsaid(_)) => CType::Base("void".to_string()),
            Ok(settled) => settled.ty,
            Err(No::Wide(reason)) => return unsaid(&format!("a pointer to {reason}")),
        };
        Ok(CType::Pointer(mutable, Box::new(to)))
    }

    fn outside(&mut self, module: usize, path: &[String], arguments: &[Type], depth: usize) -> Result<Settled, No> {
        let name = path.last().map(|name| name.as_str()).unwrap_or_default();
        let plain = |name: &str| Ok(Settled { ty: CType::Base(name.to_string()), never_null: false });
        if path.len() == 1 && let Some(found) = number(name) {
            return plain(found);
        }
        // They are what C has whichever crate they come through.
        if let Some(found) = c_number(name) {
            return plain(found);
        }
        if !is_standard(path) {
            return unsaid(&format!("`{}`, which is another crate's", path.join("::")));
        }
        match (name, arguments) {
            ("str" | "CStr" | "OsStr" | "Path", []) => Err(No::Wide(format!("`{name}`"))),
            ("PhantomData", _) => Ok(Settled { ty: CType::Nothing, never_null: false }),
            ("NonNull", [to]) => Ok(Settled { ty: self.pointer(module, true, to, depth)?, never_null: true }),
            ("Option", [inner]) => {
                let inner = self.settle(module, inner, true, depth + 1)?;
                if !inner.never_null {
                    return unsaid("an `Option` of something other than a reference, a `NonNull` or a function");
                }
                Ok(Settled { ty: inner.ty, never_null: false })
            }
            ("MaybeUninit" | "ManuallyDrop" | "UnsafeCell" | "Cell", [inner]) => {
                Ok(Settled { ty: self.settle(module, inner, true, depth + 1)?.ty, never_null: false })
            }
            _ => unsaid(&format!("`{name}`")),
        }
    }

    fn item(&mut self, index: usize, by_value: bool, depth: usize) -> Result<Settled, No> {
        let all = self.all;
        let (item, module) = &all.items[index];
        let name = &item.name;
        if item.generic {
            return unsaid(&format!("`{name}`, which has a generic parameter"));
        }
        if let Some(condition) = &item.condition {
            return unsaid(&format!("`{name}`, which is only there under `{condition}`"));
        }
        match &item.kind {
            Kind::Alias(ty) => return self.settle(*module, ty, by_value, depth + 1),
            Kind::Struct(fields) => {
                // A struct is as wide as its last field.
                if let Some(last) = fields.last() && let Err(No::Wide(reason)) = self.settle(*module, &last.ty, false, depth + 1) {
                    return Err(No::Wide(format!("`{name}`, which ends with {reason}")));
                }
                if item.repr == ["transparent"] {
                    let mut held = Settled { ty: CType::Nothing, never_null: false };
                    for field in fields {
                        let settled = self.settle(*module, &field.ty, by_value, depth + 1)?;
                        if settled.ty != CType::Nothing {
                            held = settled;
                        }
                    }
                    return Ok(held);
                }
            }
            Kind::Enum(_) | Kind::Union | Kind::Const(..) => {}
        }
        if by_value && let Body::Opaque(reason) = self.body(index) {
            return unsaid(&match reason {
                Some(reason) => format!("`{name}`, which holds {reason}"),
                None => format!("`{name}`, which isn't `repr(C)`"),
            });
        }
        Ok(Settled { ty: CType::Item(index), never_null: false })
    }

    /// What C can know of a struct or an enum.
    fn body(&mut self, index: usize) -> Body {
        if let Some(body) = self.bodies.get(&index) {
            return body.clone();
        }
        if self.open.contains(&index) {
            return Body::Opaque(Some("itself".to_string()));
        }
        self.open.push(index);
        let all = self.all;
        let (item, module) = &all.items[index];
        let body = match &item.kind {
            Kind::Struct(fields) if item.repr == ["C"] => match self.fields(*module, fields) {
                Ok(fields) if fields.is_empty() => Body::Opaque(Some("no field".to_string())),
                Ok(fields) => Body::Fields(fields),
                Err(no) => Body::Opaque(Some(no.reason())),
            },
            Kind::Struct(_) if item.repr.iter().any(|word| word == "C") => {
                Body::Opaque(Some(format!("its fields as `repr({})` says", item.repr.join(", "))))
            }
            Kind::Enum(_) if item.repr.len() == 1 => self.variants(index).unwrap_or_else(|reason| Body::Opaque(Some(reason))),
            Kind::Union if item.repr == ["C"] => Body::Opaque(Some("a union's fields".to_string())),
            _ => Body::Opaque(None),
        };
        self.open.pop();
        self.bodies.insert(index, body.clone());
        body
    }

    fn fields(&mut self, module: usize, fields: &[crate::parse::Field]) -> Result<Vec<Place>, No> {
        let mut found: Vec<Place> = Vec::new();
        for (index, field) in fields.iter().enumerate() {
            if let Some(condition) = &field.condition {
                return unsaid(&format!("a field that is only there under `{condition}`"));
            }
            let name = field.name.clone().unwrap_or_else(|| format!("field{index}"));
            self.places(module, &name, &field.ty, field.docs.clone(), &mut found, 0)?;
        }
        Ok(found)
    }

    /// A parameter or a field, which is two if it is a slice. Says whether it is never null.
    fn places(&mut self, module: usize, name: &str, ty: &Type, docs: Vec<String>, found: &mut Vec<Place>, depth: usize) -> Result<bool, No> {
        let mut free = in_c(name);
        while found.iter().any(|place| place.name == free) {
            free.push('_');
        }
        if let Type::Reference(mutable, to) = ty && let Type::Slice(element) = &**to {
            let element = self.settle(module, element, true, depth + 1)?.ty;
            if element == CType::Nothing {
                return unsaid("a slice of what takes no place");
            }
            let mut length = format!("{free}_len");
            while found.iter().any(|place| place.name == length) {
                length.push('_');
            }
            found.push(Place { name: free, ty: CType::Pointer(*mutable, Box::new(element)), docs });
            found.push(Place { name: length, ty: CType::Base("size_t".to_string()), docs: Vec::new() });
            return Ok(false);
        }
        let settled = self.settle(module, ty, true, depth + 1)?;
        match settled.ty {
            CType::Nothing => {}
            CType::Base(base) if base == "void" => return unsaid("`c_void` by value"),
            ty => found.push(Place { name: free, ty, docs }),
        }
        Ok(settled.never_null)
    }

    fn variants(&mut self, index: usize) -> Result<Body, String> {
        let all = self.all;
        let (item, module) = &all.items[index];
        let Kind::Enum(variants) = &item.kind else { return Err("no variant".to_string()) };
        let repr = item.repr[0].as_str();
        // C's own choice for an enum whose values fit an int is the one that `repr(C)` has.
        let range = value::range(if repr == "C" { "i32" } else { repr }).ok_or_else(|| format!("values as `repr({repr})` says"))?;
        let mut names = Vec::new();
        let mut next = 0;
        for variant in variants {
            if variant.has_fields {
                return Err("a variant with fields".to_string());
            }
            if let Some(condition) = &variant.condition {
                return Err(format!("a variant that is only there under `{condition}`"));
            }
            if let Some(tokens) = &variant.value {
                next = value::read(self.all, *module, tokens, range, 0).ok_or_else(|| format!("a value that isn't read, of `{}`", variant.name))?;
            }
            names.push((variant.name.clone(), next, variant.docs.clone()));
            next += 1;
        }
        if names.is_empty() {
            return Err("no variant".to_string());
        }
        let base = if repr == "C" { None } else { number(repr).map(|base| base.to_string()) };
        Ok(Body::Names(base, names))
    }

    /// The parameters in C's words, and the names of those that are never null.
    fn parameters(&mut self, module: usize, parameters: &[(Option<String>, Type)], depth: usize) -> Result<(Vec<Place>, Vec<String>), No> {
        let mut found: Vec<Place> = Vec::new();
        let mut never_null = Vec::new();
        for (index, (name, ty)) in parameters.iter().enumerate() {
            let name = name.clone().unwrap_or_else(|| format!("arg{}", index + 1));
            let before = found.len();
            let is_never_null = self.places(module, &name, ty, Vec::new(), &mut found, depth)?;
            let Some(place) = found.get(before) else { return unsaid("a parameter that takes no place") };
            if matches!(place.ty, CType::Array(..)) {
                return unsaid("an array by value");
            }
            if is_never_null {
                never_null.push(place.name.clone());
            }
        }
        Ok((found, never_null))
    }

    fn function(&mut self, export: &Export, module: usize) -> Result<Function, String> {
        if let Some(reason) = &export.refused {
            return Err(reason.clone());
        }
        if !is_c_name(&export.symbol) || KEPT.contains(&export.symbol.as_str()) {
            return Err("C can't have a function of that name".to_string());
        }
        let (parameters, mut never_null) =
            self.parameters(module, &export.parameters, 0).map_err(|no| format!("a parameter has {}", no.reason()))?;
        let result = self.settle(module, &export.result, true, 0).map_err(|no| format!("the result has {}", no.reason()))?;
        if matches!(result.ty, CType::Array(..)) {
            return Err("the result has an array by value".to_string());
        }
        if result.never_null {
            never_null.push(String::new());
        }
        Ok(Function { symbol: export.symbol.clone(), docs: export.docs.clone(), parameters, result: result.ty, never_null })
    }

    /// The items that the types of `found` reach. The ones that a struct holds by value come before it.
    fn reach(&mut self, ty: &CType, by_value: bool, seen: &mut BTreeSet<usize>, order: &mut Vec<usize>, later: &mut Vec<usize>) {
        match ty {
            CType::Base(_) | CType::Nothing => {}
            CType::Pointer(_, to) => self.reach(to, false, seen, order, later),
            CType::Array(element, _) => self.reach(element, by_value, seen, order, later),
            CType::Function(parameters, result) => {
                for (_, parameter) in parameters {
                    self.reach(parameter, false, seen, order, later);
                }
                self.reach(result, false, seen, order, later);
            }
            CType::Item(index) if !by_value => later.push(*index),
            CType::Item(index) => {
                if seen.insert(*index) {
                    if let Body::Fields(fields) = self.body(*index) {
                        for field in &fields {
                            self.reach(&field.ty, true, seen, order, later);
                        }
                    }
                    order.push(*index);
                }
            }
        }
    }
}

/// Whether C can have it as a name.
fn is_c_name(name: &str) -> bool {
    name.chars().next().is_some_and(|first| first.is_ascii_alphabetic() || first == '_') && name.chars().all(|letter| letter.is_ascii_alphanumeric() || letter == '_')
}

/// The name, or the nearest one that C can have.
fn in_c(name: &str) -> String {
    let mut found: String = name.chars().map(|letter| if letter.is_ascii_alphanumeric() { letter } else { '_' }).collect();
    let standard = found.ends_with("_t") && (number_name(&found) || matches!(found.as_str(), "size_t" | "ptrdiff_t"));
    if KEPT.contains(&found.as_str()) || standard {
        found.push('_');
    }
    found
}

/// Whether `<stdint.h>` may have it: `int32_t`, `uint_fast8_t` or `INT64_MAX`.
fn number_name(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let rest = name.strip_prefix('u').unwrap_or(&name);
    let kinds = ["int", "size_", "ptrdiff_", "wchar_", "wint_", "sig_atomic_"];
    kinds.iter().any(|kind| rest.starts_with(kind)) && ["_t", "_max", "_min", "_c", "_width"].iter().any(|end| name.ends_with(end))
}

/// `ty` declared around `inside`, which is a name and what is written next to it.
fn declared(ty: &CType, constant: bool, inside: &str, names: &BTreeMap<usize, String>) -> String {
    let base = |name: &str| {
        let gap = if inside.is_empty() || inside.starts_with('[') { "" } else { " " };
        format!("{}{name}{gap}{inside}", if constant { "const " } else { "" })
    };
    match ty {
        CType::Base(name) => base(name),
        CType::Nothing => base("void"),
        CType::Item(index) => base(names.get(index).map(|name| name.as_str()).unwrap_or("void")),
        CType::Pointer(mutable, to) => {
            let gap = if inside.is_empty() { "" } else { " " };
            let mut found = if constant { format!("*const{gap}{inside}") } else { format!("*{inside}") };
            if matches!(**to, CType::Array(..)) {
                found = format!("({found})");
            }
            declared(to, !mutable, &found, names)
        }
        CType::Array(element, length) => declared(element, constant, &format!("{inside}[{length}]"), names),
        CType::Function(parameters, result) => {
            let words: Vec<String> = parameters.iter().map(|(name, ty)| declared(ty, false, name, names)).collect();
            let words = if words.is_empty() { "void".to_string() } else { words.join(", ") };
            let gap = if inside.is_empty() { "" } else { " " };
            let pointer = if constant { format!("*const{gap}{inside}") } else { format!("*{inside}") };
            declared(result, false, &format!("({pointer})({words})"), names)
        }
    }
}

/// A comment, whose text can't end it or start another.
fn comment(docs: &[String], indent: &str, out: &mut String) {
    let mut lines: Vec<String> = docs.iter().map(|line| line.replace("*/", "* /").replace("/*", "/ *").trim_end().to_string()).collect();
    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    if lines.is_empty() {
        return;
    }
    if lines.len() == 1 {
        out.push_str(&format!("{indent}/** {} */\n", lines[0]));
        return;
    }
    out.push_str(&format!("{indent}/**\n"));
    for line in lines {
        let gap = if line.is_empty() { "" } else { " " };
        out.push_str(&format!("{indent} *{gap}{line}\n"));
    }
    out.push_str(&format!("{indent} */\n"));
}

/// An integer that has the same value and at least the width of its type in C.
fn integer(value: i128, (least, most): (i128, i128)) -> String {
    let suffix = match (least < 0, most > u32::MAX as i128, most > i32::MAX as i128) {
        (false, true, _) => "ull",
        (false, false, true) => "u",
        (true, true, _) => "ll",
        _ => "",
    };
    // C has no negative literal: the number after the minus has to fit by itself.
    if value == i64::MIN as i128 || value == i32::MIN as i128 {
        return format!("({}{suffix} - 1)", value + 1);
    }
    if value < 0 { format!("({value}{suffix})") } else { format!("{value}{suffix}") }
}

/// The macro's text for a constant, if it is a number.
fn constant(all: &Crate, module: usize, ty: &Type, value: &[Token]) -> Option<String> {
    if let Some(range) = value::range_of(all, module, ty, 0) {
        return value::read(all, module, value, range, 0).map(|value| integer(value, range));
    }
    let Type::Path(path, _) = ty else { return None };
    let Found::Outside(path) = all.find(module, path, false) else { return None };
    match (path.last()?.as_str(), value) {
        ("bool", [Token::Word(word)]) if word == "true" || word == "false" => Some(word.clone()),
        (name @ ("f32" | "f64" | "c_float" | "c_double"), [before @ .., Token::Number(text)]) => {
            let minus = match before {
                [] => false,
                [Token::Sign('-')] => true,
                _ => return None,
            };
            let text = text.replace('_', "");
            let text = text.strip_suffix("f32").or(text.strip_suffix("f64")).unwrap_or(&text);
            if !text.chars().all(|letter| letter.is_ascii_digit() || ".eE+-".contains(letter)) {
                return None;
            }
            let point = if text.contains(['.', 'e', 'E']) { "" } else { ".0" };
            let suffix = if name.ends_with("32") || name == "c_float" { "f" } else { "" };
            let number = format!("{text}{point}{suffix}");
            Some(if minus { format!("(-{number})") } else { number })
        }
        _ => None,
    }
}

/// Every word of the header, none of which may be a macro.
fn words(text: &str) -> BTreeSet<String> {
    text.split(|letter: char| !lex::in_word(letter)).filter(|word| !word.is_empty()).map(|word| word.to_string()).collect()
}

/// A name that nothing has yet.
fn claim(name: String, taken: &mut BTreeSet<String>) -> String {
    let mut name = name;
    while !taken.insert(name.clone()) {
        name.push('_');
    }
    name
}

/// The name of a parameter or a field, which can't be a type's.
fn place_name(name: &str, types: &BTreeSet<String>) -> String {
    let mut name = name.to_string();
    while types.contains(&name) {
        name.push('_');
    }
    name
}

pub fn header(all: &Crate, title: &str) -> Written {
    let mut writer = Writer { all, bodies: BTreeMap::new(), open: Vec::new() };
    let mut functions = Vec::new();
    let mut left_out = Vec::new();
    for (export, module) in &all.exports {
        match writer.function(export, *module) {
            Ok(function) => functions.push(function),
            Err(reason) => left_out.push((export.symbol.clone(), reason)),
        }
    }

    let (mut seen, mut order, mut later) = (BTreeSet::new(), Vec::new(), Vec::new());
    for function in &functions {
        for place in &function.parameters {
            writer.reach(&place.ty, true, &mut seen, &mut order, &mut later);
        }
        writer.reach(&function.result, true, &mut seen, &mut order, &mut later);
    }
    while let Some(index) = later.pop() {
        writer.reach(&CType::Item(index), true, &mut seen, &mut order, &mut later);
    }

    let mut taken: BTreeSet<String> = functions.iter().map(|function| function.symbol.clone()).collect();
    let mut names = BTreeMap::new();
    for index in &order {
        let (item, module) = &all.items[*index];
        let mut name = in_c(&item.name);
        let path = &all.modules[*module].path;
        if taken.contains(&name) && !path.is_empty() {
            name = in_c(&format!("{}_{}", path.join("_"), item.name));
        }
        names.insert(*index, claim(name, &mut taken));
    }
    let types: BTreeSet<String> = names.values().cloned().collect();

    let mut opaque = String::new();
    let mut enums = String::new();
    let mut structs = String::new();
    for index in &order {
        let (item, _) = &all.items[*index];
        let name = &names[index];
        match writer.body(*index) {
            Body::Opaque(reason) => {
                let mut docs = item.docs.clone();
                if let Some(reason) = reason {
                    docs.push(format!("Only its address is known here, since it holds {reason}."));
                }
                comment(&docs, "", &mut opaque);
                opaque.push_str(&format!("typedef struct {name} {name};\n"));
            }
            Body::Fields(fields) => {
                opaque.push_str(&format!("typedef struct {name} {name};\n"));
                comment(&item.docs, "", &mut structs);
                structs.push_str(&format!("struct {name} {{\n"));
                for field in &fields {
                    comment(&field.docs, "    ", &mut structs);
                    structs.push_str(&format!("    {};\n", declared(&field.ty, false, &place_name(&field.name, &types), &names)));
                }
                structs.push_str("};\n\n");
            }
            Body::Names(base, variants) => {
                comment(&item.docs, "", &mut enums);
                if let Some(base) = &base {
                    enums.push_str(&format!("typedef {base} {name};\n"));
                }
                let fits = |value: i128| value >= i32::MIN as i128 && value <= i32::MAX as i128;
                enums.push_str(if base.is_some() { "enum {\n" } else { "typedef enum {\n" });
                let mut large = String::new();
                for (variant, value, docs) in variants {
                    let variant = claim(in_c(&format!("{name}_{variant}")), &mut taken);
                    if fits(value) {
                        comment(&docs, "    ", &mut enums);
                        enums.push_str(&format!("    {variant} = {value},\n"));
                    } else {
                        comment(&docs, "", &mut large);
                        let range = if value < 0 { "i64" } else { "u64" };
                        large.push_str(&format!("#define {variant} (({name}){})\n", integer(value, value::range(range).unwrap_or_default())));
                    }
                }
                enums.push_str(&if base.is_some() { "};\n".to_string() } else { format!("}} {name};\n") });
                enums = enums.replace("enum {\n};\n", "");
                enums.push_str(&large);
                enums.push('\n');
            }
        }
    }

    let mut calls = String::new();
    for function in &functions {
        let mut docs = function.docs.clone();
        let (mut is_result, mut words) = (false, Vec::new());
        for name in &function.never_null {
            if name.is_empty() {
                is_result = true;
            } else {
                words.push(format!("`{}`", place_name(name, &types)));
            }
        }
        if !docs.is_empty() && !function.never_null.is_empty() {
            docs.push(String::new());
        }
        if !words.is_empty() {
            docs.push(format!("Never null: {}.", words.join(", ")));
        }
        if is_result {
            docs.push("The result is never null.".to_string());
        }
        comment(&docs, "", &mut calls);
        let mut parameters: Vec<(String, CType)> = Vec::new();
        for place in &function.parameters {
            parameters.push((place_name(&place.name, &types), place.ty.clone()));
        }
        let words: Vec<String> = parameters.iter().map(|(name, ty)| declared(ty, false, name, &names)).collect();
        let words = if words.is_empty() { "void".to_string() } else { words.join(", ") };
        calls.push_str(&format!("{};\n\n", declared(&function.result, false, &format!("{}({words})", function.symbol), &names)));
    }

    let mut macros = String::new();
    let mut used = words(&format!("{opaque}{enums}{structs}{calls}"));
    used.append(&mut taken);
    for (item, module) in &all.items {
        let Kind::Const(ty, value) = &item.kind else { continue };
        if !item.public || item.condition.is_some() || !is_c_name(&item.name) || in_c(&item.name) != item.name || number_name(&item.name) {
            continue;
        }
        if let Some(text) = constant(all, *module, ty, value) && used.insert(item.name.clone()) {
            comment(&item.docs, "", &mut macros);
            macros.push_str(&format!("#define {} {text}\n", item.name));
        }
    }

    let raw_guard: String = title.to_ascii_uppercase().chars().map(|letter| if letter.is_ascii_alphanumeric() { letter } else { '_' }).collect();
    let guard = if raw_guard.as_bytes().first().is_some_and(u8::is_ascii_digit) { format!("_{raw_guard}") } else { raw_guard };
    let safe_title = title.replace("*/", "* /").replace("/*", "/ *").replace(['\r', '\n'], " ");
    let mut out = format!("/* Written by cbindgen from the crate `{safe_title}`. Don't change it by hand. */\n");
    if !left_out.is_empty() {
        out.push_str("\n/*\n * Left out:\n");
        for (name, reason) in &left_out {
            let line = format!("`{name}`: {reason}").replace("*/", "* /").replace("/*", "/ *").replace('\n', " ");
            out.push_str(&format!(" * - {line}\n"));
        }
        out.push_str(" */\n");
    }
    out.push_str(&format!("\n#ifndef {guard}_H\n#define {guard}_H\n\n#include <stdbool.h>\n#include <stddef.h>\n#include <stdint.h>\n\n"));
    for part in [macros, opaque] {
        if !part.is_empty() {
            out.push_str(&part);
            out.push('\n');
        }
    }
    out.push_str(&enums);
    out.push_str(&structs);
    out.push_str(&format!("#ifdef __cplusplus\nextern \"C\" {{\n#endif\n\n{calls}#ifdef __cplusplus\n}}\n#endif\n\n#endif /* {guard}_H */\n"));
    Written { header: out, left_out, functions: functions.len() }
}
