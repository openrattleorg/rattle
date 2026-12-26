// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! C's declarations, read from the preprocessor's tokens.
//!
//! What can't be read or can't be said in Rattle is kept with its reason
//! (`Type::Refused`, `Body::Refused`, `Header.unread`), so that nothing is
//! translated by a guess.

use std::collections::{BTreeMap, BTreeSet};

use crate::lex::{Placed, Source, Token};
use crate::value::{self, Value};

#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    Void,
    /// A name of `std::ffi`, or one of Rattle's own numbers.
    Scalar(&'static str),
    /// A typedef.
    Named(String),
    /// A struct, a union or an enum: an index in `Header.tags`.
    Tag(usize),
    Pointer { to: Box<Type>, constant: bool },
    /// `None` is an array without a length.
    Array(Box<Type>, Option<u64>),
    Function(Box<Signature>),
    /// A type that Rattle has nothing for, and why.
    Refused(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Signature {
    pub result: Type,
    pub parameters: Vec<(Option<String>, Type)>,
    pub variadic: bool,
    /// Whether the parameters are declared, unlike in `int f();`.
    pub prototype: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Struct,
    Union,
    Enum,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Body {
    /// Declared, and not defined.
    Unknown,
    Fields(Vec<(Option<String>, Type)>),
    Constants { names: Vec<(String, Value)>, of: &'static str },
    Refused(String),
}

#[derive(Clone, Debug)]
pub struct Tag {
    pub kind: Kind,
    /// Its tag, or for one without a tag the typedef that names it.
    pub name: Option<String>,
    /// How C writes it, if C can.
    pub in_c: Option<String>,
    pub body: Body,
}

#[derive(Clone, Debug)]
pub struct Function {
    pub signature: Signature,
    /// The symbol, if an `__asm__` label names another than C's name for it.
    pub label: Option<Vec<u8>>,
    pub never_returns: bool,
    /// Why no foreign code has it, as for a `static inline` one.
    pub refused: Option<String>,
}

/// A declaration, in the order of the header.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Item {
    Tag(usize),
    Typedef(String),
    Function(String),
    Variable(String),
}

pub struct Header {
    pub items: Vec<(Item, usize)>,
    pub tags: Vec<Tag>,
    pub typedefs: BTreeMap<String, Type>,
    pub functions: BTreeMap<String, Function>,
    /// The file, the line and the reason of each declaration that wasn't read.
    pub unread: Vec<(usize, usize, String)>,
    pub constants: BTreeMap<String, Value>,
}

/// Typedefs whose meaning is the same everywhere, whatever a libc makes them of.
fn known_typedef(name: &str) -> Option<&'static str> {
    Some(match name {
        "size_t" | "uintptr_t" => "usize",
        "ssize_t" | "ptrdiff_t" | "intptr_t" => "isize",
        "int8_t" => "i8",
        "int16_t" => "i16",
        "int32_t" => "i32",
        "int64_t" => "i64",
        "uint8_t" => "u8",
        "uint16_t" => "u16",
        "uint32_t" => "u32",
        "uint64_t" => "u64",
        _ => return None,
    })
}

const QUALIFIERS: [&str; 12] = [
    "volatile", "__volatile", "__volatile__", "restrict", "__restrict", "__restrict__", "__extension__", "register", "auto", "_Nonnull",
    "_Nullable", "_Null_unspecified",
];

/// What an attribute list says that matters here.
#[derive(Clone, Default)]
struct Attributes {
    noreturn: bool,
    /// The first attribute that changes a layout or a call.
    changes: Option<String>,
}

#[derive(Default)]
struct Specifiers {
    typedef: bool,
    inline: bool,
    internal: bool,
    constant: bool,
    attributes: Attributes,
}

struct Declared {
    name: Option<String>,
    kind: Type,
    constant: bool,
}

pub struct Parser {
    tokens: Vec<Placed>,
    at: usize,
    depth: usize,
    by_tag: BTreeMap<String, usize>,
    seen: BTreeSet<Item>,
    header: Header,
}

/// Deeper nesting than this is refused, so that no header can overflow the stack.
const MAX_DEPTH: usize = 100;

pub fn read(source: &Source) -> Header {
    let mut parser = Parser {
        tokens: source.tokens.clone(),
        at: 0,
        depth: 0,
        by_tag: BTreeMap::new(),
        seen: BTreeSet::new(),
        header: Header {
            items: Vec::new(),
            tags: Vec::new(),
            typedefs: BTreeMap::new(),
            functions: BTreeMap::new(),
            unread: Vec::new(),
            constants: BTreeMap::new(),
        },
    };
    while parser.at < parser.tokens.len() {
        let start = parser.at;
        let (file, line) = (parser.tokens[start].file, parser.tokens[start].line);
        parser.depth = 0;
        if let Err(reason) = parser.declaration(file) {
            parser.header.unread.push((file, line, reason));
            parser.at = start;
            parser.skip_declaration();
        }
    }
    parser.header
}

/// The value of a macro's tokens, or of an array's length.
pub fn evaluate(tokens: Vec<Token>, header: Header) -> (Option<Value>, Header) {
    let tokens = tokens.into_iter().map(|token| Placed { token, file: 0, line: 0, packed: false }).collect();
    let mut parser = Parser { tokens, at: 0, depth: 0, by_tag: BTreeMap::new(), seen: BTreeSet::new(), header };
    let value = parser.expression(0).ok().filter(|_| parser.at == parser.tokens.len());
    (value, parser.header)
}

impl Header {
    /// A type with the typedefs at its top taken away (bounded against typedef cycles).
    pub fn resolve<'a>(&'a self, mut kind: &'a Type) -> &'a Type {
        let mut seen: Vec<&'a str> = Vec::new();
        while let Type::Named(name) = kind {
            if seen.contains(&name.as_str()) {
                return kind;
            }
            seen.push(name.as_str());
            match self.typedefs.get(name) {
                Some(target) => kind = target,
                None => return kind,
            }
        }
        kind
    }

    /// Its size and alignment in bytes, on a system with 64-bit pointers and `long`s.
    pub fn layout(&self, kind: &Type) -> Option<(u64, u64)> {
        let mut seen_names = Vec::new();
        let mut seen_tags = Vec::new();
        self.layout_inner(kind, &mut seen_names, &mut seen_tags)
    }

    fn layout_inner(&self, kind: &Type, seen_names: &mut Vec<String>, seen_tags: &mut Vec<usize>) -> Option<(u64, u64)> {
        match kind {
            Type::Void | Type::Function(_) | Type::Refused(_) => None,
            Type::Scalar(name) => {
                let size = match *name {
                    "bool" | "c_char" | "c_schar" | "c_uchar" | "i8" | "u8" => 1,
                    "c_short" | "c_ushort" | "i16" | "u16" => 2,
                    "c_int" | "c_uint" | "c_float" | "i32" | "u32" => 4,
                    _ => 8,
                };
                Some((size, size))
            }
            Type::Named(name) => {
                if seen_names.contains(name) {
                    return None;
                }
                seen_names.push(name.clone());
                let out = self.layout_inner(self.typedefs.get(name)?, seen_names, seen_tags);
                seen_names.pop();
                out
            }
            Type::Pointer { .. } => Some((8, 8)),
            Type::Array(of, length) => {
                let (size, align) = self.layout_inner(of, seen_names, seen_tags)?;
                Some((size.checked_mul(length.unwrap_or(0))?, align))
            }
            Type::Tag(index) => {
                if seen_tags.contains(index) {
                    return None;
                }
                seen_tags.push(*index);
                let out = match &self.tags[*index].body {
                    Body::Unknown | Body::Refused(_) => None,
                    Body::Constants { of, .. } => self.layout_inner(&Type::Scalar(*of), seen_names, seen_tags),
                    Body::Fields(fields) => {
                        let mut size: u64 = 0;
                        let mut align = 1;
                        for (_, field) in fields {
                            let (field_size, field_align) = self.layout_inner(field, seen_names, seen_tags)?;
                            align = align.max(field_align);
                            if self.tags[*index].kind == Kind::Union {
                                size = size.max(field_size);
                            } else {
                                size = size.checked_next_multiple_of(field_align)?.checked_add(field_size)?;
                            }
                        }
                        Some((size.checked_next_multiple_of(align)?, align))
                    }
                };
                seen_tags.pop();
                out
            }
        }
    }
}

impl Parser {
    fn token(&self) -> Option<&Token> {
        self.tokens.get(self.at).map(|placed| &placed.token)
    }

    fn after(&self, count: usize) -> Option<&Token> {
        self.tokens.get(self.at + count).map(|placed| &placed.token)
    }

    fn word(&self) -> Option<String> {
        match self.token() {
            Some(Token::Word(word)) => Some(word.clone()),
            _ => None,
        }
    }

    fn is(&self, sign: &str) -> bool {
        matches!(self.token(), Some(Token::Sign(found)) if *found == sign)
    }

    fn take(&mut self, sign: &str) -> bool {
        let found = self.is(sign);
        if found {
            self.at += 1;
        }
        found
    }

    fn expect(&mut self, sign: &str) -> Result<(), String> {
        if self.take(sign) { Ok(()) } else { Err(format!("expected `{sign}`, and found {}", self.found())) }
    }

    fn found(&self) -> String {
        match self.token() {
            Some(Token::Word(word)) => format!("`{word}`"),
            Some(Token::Number(number)) => format!("`{number}`"),
            Some(Token::Sign(sign)) => format!("`{sign}`"),
            Some(_) => "a literal".to_string(),
            None => "the end".to_string(),
        }
    }

    fn deeper(&mut self) -> Result<(), String> {
        self.depth += 1;
        if self.depth > MAX_DEPTH { Err("it is nested too deeply".to_string()) } else { Ok(()) }
    }

    /// Past the bracket that closes the one here.
    fn skip_group(&mut self) -> Result<(), String> {
        let mut open = 0;
        while let Some(token) = self.token() {
            if let Token::Sign(sign) = token {
                match *sign {
                    "(" | "[" | "{" => open += 1,
                    ")" | "]" | "}" => open -= 1,
                    _ => {}
                }
            }
            self.at += 1;
            if open == 0 {
                return Ok(());
            }
        }
        Err("a bracket isn't closed".to_string())
    }

    /// To the end of a declaration that can't be read: its `;`, or the end of a function's body.
    fn skip_declaration(&mut self) {
        let mut parameters = false;
        while self.at < self.tokens.len() {
            if self.take(";") {
                return;
            }
            let body = self.is("{") && parameters;
            parameters = false;
            if self.is("(") || self.is("[") || self.is("{") {
                parameters = self.is("(");
                if self.skip_group().is_err() || body {
                    return;
                }
            } else {
                self.at += 1;
            }
        }
    }

    // ---- attributes and specifiers -----------------------------------------------------------------

    /// Any attributes here, in GNU's, C23's or Microsoft's spelling.
    fn attributes(&mut self, into: &mut Attributes) -> Result<(), String> {
        loop {
            let start = self.at;
            let microsoft = self.word().is_some_and(|word| word == "__declspec");
            if microsoft || self.word().is_some_and(|word| word == "__attribute__" || word == "__attribute") {
                self.at += 1;
            } else if !(self.is("[") && matches!(self.after(1), Some(Token::Sign("[")))) {
                return Ok(());
            }
            self.skip_group()?;
            let mut open = 0;
            for placed in &self.tokens[start..self.at] {
                match &placed.token {
                    Token::Sign("(") | Token::Sign("[") => open += 1,
                    Token::Sign(")") | Token::Sign("]") => open -= 1,
                    // An attribute's own arguments are deeper than its name.
                    Token::Word(word) if open == 2 || (microsoft && open == 1) => {
                        let name = word.trim_matches('_');
                        match name {
                            "noreturn" | "Noreturn" => into.noreturn = true,
                            "packed" | "aligned" | "align" | "vector_size" | "ext_vector_type" | "neon_vector_type" | "mode"
                            | "ms_struct" | "scalar_storage_order" | "transparent_union" | "ms_abi" | "sysv_abi" | "regparm"
                            | "stdcall" | "fastcall" | "vectorcall" | "pcs" | "swiftcall" | "preserve_most" | "preserve_all"
                            | "address_space" | "aarch64_vector_pcs" => {
                                if into.changes.is_none() {
                                    into.changes = Some(format!("the attribute `{name}`"));
                                }
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// Whether a type starts here.
    fn at_type(&self) -> bool {
        match self.token() {
            Some(Token::Word(word)) => is_type_word(word) || self.header.typedefs.contains_key(word),
            _ => false,
        }
    }

    /// The words before a declarator: `extern const unsigned int`.
    fn specifiers(&mut self) -> Result<(Specifiers, Type), String> {
        let mut found = Specifiers::default();
        let mut kind: Option<Type> = None;
        let mut words: Vec<String> = Vec::new();
        loop {
            self.attributes(&mut found.attributes)?;
            let Some(word) = self.word() else { break };
            let plain = kind.is_none() && words.is_empty();
            match word.as_str() {
                "typedef" => found.typedef = true,
                "extern" => {}
                "static" => found.internal = true,
                "inline" | "__inline" | "__inline__" => found.inline = true,
                "_Noreturn" => found.attributes.noreturn = true,
                "const" | "__const" | "__const__" => found.constant = true,
                "_Thread_local" | "__thread" | "thread_local" => {}
                "_Atomic" => {
                    self.at += 1;
                    if self.is("(") {
                        self.skip_group()?;
                    }
                    kind = Some(Type::Refused("an `_Atomic` type".to_string()));
                    continue;
                }
                "_Alignas" | "alignas" => {
                    self.at += 1;
                    self.skip_group()?;
                    found.attributes.changes = Some("`_Alignas`".to_string());
                    continue;
                }
                "struct" | "union" | "enum" if plain => {
                    kind = Some(self.tag()?);
                    continue;
                }
                "typeof" | "__typeof__" | "__typeof" | "typeof_unqual" | "_BitInt" if plain => {
                    self.at += 1;
                    self.skip_group()?;
                    kind = Some(Type::Refused(format!("`{word}`")));
                    continue;
                }
                "__builtin_va_list" if plain => kind = Some(Type::Refused("a `va_list`".to_string())),
                other if QUALIFIERS.contains(&other) => {}
                other if is_number_word(other) && kind.is_none() => words.push(word.trim_matches('_').to_string()),
                other if plain && !self.header.typedefs.contains_key(other) => return Err(format!("the type `{word}` is unknown")),
                other if plain => {
                    kind = Some(match known_typedef(other) {
                        Some(name) => Type::Scalar(name),
                        None => Type::Named(word.clone()),
                    });
                }
                _ => break,
            }
            self.at += 1;
        }
        let kind = match kind {
            Some(kind) => kind,
            None if words.is_empty() => return Err(format!("expected a type, and found {}", self.found())),
            None => number_type(&words)?,
        };
        Ok((found, kind))
    }

    /// `struct NAME { .. }`, with or without its name or its fields.
    fn tag(&mut self) -> Result<Type, String> {
        self.deeper()?;
        let packed = self.tokens[self.at].packed;
        let file = self.tokens[self.at].file;
        let keyword = self.word().unwrap_or_default();
        let kind = match keyword.as_str() {
            "struct" => Kind::Struct,
            "union" => Kind::Union,
            _ => Kind::Enum,
        };
        self.at += 1;
        let mut attributes = Attributes::default();
        self.attributes(&mut attributes)?;
        let name = self.word();
        if name.is_some() {
            self.at += 1;
        }
        // C23's `enum name : type`. In a struct, `enum name : 3` is a bit-field.
        let mut of = None;
        if kind == Kind::Enum && self.is(":") {
            self.at += 1;
            if self.at_type() {
                of = Some(self.specifiers()?.1);
            } else {
                self.at -= 1;
            }
        }
        let known = name.as_ref().and_then(|name| self.by_tag.get(name).copied());
        let index = match known {
            Some(index) => index,
            None => {
                let in_c = name.as_ref().map(|name| format!("{keyword} {name}"));
                self.header.tags.push(Tag { kind, name: name.clone(), in_c, body: Body::Unknown });
                let index = self.header.tags.len() - 1;
                if let Some(name) = name {
                    self.by_tag.insert(name, index);
                }
                index
            }
        };
        if self.is("{") {
            let body = if kind == Kind::Enum { self.constants(of) } else { self.fields() }?;
            self.attributes(&mut attributes)?;
            self.header.tags[index].body = match (body, attributes.changes) {
                (Body::Refused(reason), _) => Body::Refused(reason),
                (_, Some(reason)) => Body::Refused(reason),
                (Body::Fields(_), None) if packed => Body::Refused("a `#pragma pack`".to_string()),
                (body, None) => body,
            };
            self.item(Item::Tag(index), file);
        } else if self.header.tags[index].name.is_none() {
            return Err(format!("expected `{{`, and found {}", self.found()));
        } else if self.is(";") {
            self.item(Item::Tag(index), file);
        }
        self.depth -= 1;
        Ok(Type::Tag(index))
    }

    fn item(&mut self, item: Item, file: usize) {
        if self.seen.insert(item.clone()) {
            self.header.items.push((item, file));
        }
    }

    fn fields(&mut self) -> Result<Body, String> {
        self.expect("{")?;
        let mut fields = Vec::new();
        let mut refused: Option<String> = None;
        while !self.take("}") {
            if self.take(";") {
                continue;
            }
            if self.word().is_some_and(|word| word == "_Static_assert" || word == "static_assert") {
                self.at += 1;
                self.skip_group()?;
                continue;
            }
            let (specifiers, base) = self.specifiers()?;
            let mut attributes = specifiers.attributes;
            if self.is(";") {
                // An anonymous struct or union, whose fields are used as the outer one's.
                fields.push((None, base.clone()));
            }
            while !self.is(";") {
                let field = self.declarator(base.clone(), specifiers.constant)?;
                if self.take(":") {
                    self.expression(0)?;
                    refused.get_or_insert("a bit-field".to_string());
                }
                self.attributes(&mut attributes)?;
                if let Type::Refused(reason) = &field.kind {
                    refused.get_or_insert(reason.clone());
                }
                fields.push((field.name, field.kind));
                if !self.take(",") {
                    break;
                }
            }
            self.expect(";")?;
            if let Some(reason) = attributes.changes {
                refused.get_or_insert(reason);
            }
        }
        Ok(match refused {
            Some(reason) => Body::Refused(reason),
            None => Body::Fields(fields),
        })
    }

    fn constants(&mut self, of: Option<Type>) -> Result<Body, String> {
        self.expect("{")?;
        let mut names = Vec::new();
        let mut next = Some(Value::int(0));
        while !self.take("}") {
            let Some(name) = self.word() else { return Err(format!("expected a constant's name, and found {}", self.found())) };
            self.at += 1;
            self.attributes(&mut Attributes::default())?;
            if self.take("=") {
                next = Some(self.expression(0)?);
            }
            let Some(value) = next else { return Err(format!("the value of `{name}` is too large")) };
            self.header.constants.insert(name.clone(), value);
            names.push((name, value));
            next = value::binary("+", value, Value::int(1)).or_else(|| Value::of(value.number + 1, false, true));
            if !self.take(",") && !self.is("}") {
                return Err(format!("expected `,` or `}}`, and found {}", self.found()));
            }
        }
        let of = match of {
            Some(kind) => match self.header.resolve(&kind) {
                Type::Scalar(name) => *name,
                _ => return Err("an enum's type isn't an integer".to_string()),
            },
            None => {
                // GCC's and Clang's choice.
                let least = names.iter().map(|(_, value)| value.number).min().unwrap_or(0);
                let most = names.iter().map(|(_, value)| value.number).max().unwrap_or(0);
                match (least < 0, least < i32::MIN as i128 || most > if least < 0 { i32::MAX as i128 } else { u32::MAX as i128 }) {
                    (false, false) => "c_uint",
                    (true, false) => "c_int",
                    (false, true) => "c_ulong",
                    (true, true) => "c_long",
                }
            }
        };
        Ok(Body::Constants { names, of })
    }

    // ---- declarators -------------------------------------------------------------------------------

    /// `*name[3]`, `(*name)(int)` or the same without a name.
    fn declarator(&mut self, base: Type, constant: bool) -> Result<Declared, String> {
        self.deeper()?;
        let (mut kind, mut constant) = (base, constant);
        let mut attributes = Attributes::default();
        loop {
            self.attributes(&mut attributes)?;
            if self.take("*") {
                kind = Type::Pointer { to: Box::new(kind), constant };
                constant = false;
            } else if let Some(word) = self.word().filter(|word| QUALIFIERS.contains(&word.as_str()) || is_const(word)) {
                constant = constant || is_const(&word);
                self.at += 1;
            } else {
                break;
            }
        }
        if self.is("^") {
            return Err("a block".to_string());
        }
        // A bracket holds a declarator, unless it opens the parameters of one without a name.
        let mut inner = None;
        let mut name = None;
        if self.is("(") {
            self.at += 1;
            let parameters = self.is(")") || self.at_type();
            self.at -= 1;
            if !parameters {
                inner = Some(self.at);
                self.skip_group()?;
            }
        } else if let Some(word) = self.word() {
            if word != "__asm__" && word != "__asm" && word != "asm" {
                name = Some(word);
                self.at += 1;
            }
        }
        self.attributes(&mut attributes)?;
        let mut suffixes = Vec::new();
        loop {
            if self.take("[") {
                while self.word().is_some_and(|word| QUALIFIERS.contains(&word.as_str()) || is_const(&word) || word == "static") {
                    self.at += 1;
                }
                let length = if self.is("]") {
                    None
                } else if self.is("*") && matches!(self.after(1), Some(Token::Sign("]"))) {
                    self.at += 1;
                    None
                } else {
                    let length = self.expression(0)?.number;
                    Some(u64::try_from(length).map_err(|_| "an array's length is below 0".to_string())?)
                };
                self.expect("]")?;
                suffixes.push(Type::Array(Box::new(Type::Void), length));
            } else if self.is("(") {
                suffixes.push(self.parameters()?);
            } else {
                break;
            }
            self.attributes(&mut attributes)?;
        }
        // `a[2][3]` is an array of 2 arrays of 3, so the last comes first.
        while let Some(suffix) = suffixes.pop() {
            kind = match suffix {
                Type::Array(_, length) => Type::Array(Box::new(kind), length),
                Type::Function(mut signature) => {
                    signature.result = kind;
                    constant = false;
                    Type::Function(signature)
                }
                other => other,
            };
        }
        if let Some(reason) = attributes.changes {
            kind = match kind {
                // Still a function, which can be named as left out.
                Type::Function(mut signature) => {
                    signature.result = Type::Refused(reason);
                    Type::Function(signature)
                }
                _ => Type::Refused(reason),
            };
        }
        if let Some(start) = inner {
            let end = self.at;
            self.at = start + 1;
            let declared = self.declarator(kind, constant)?;
            self.expect(")")?;
            self.at = end;
            self.depth -= 1;
            return Ok(declared);
        }
        self.depth -= 1;
        Ok(Declared { name, kind, constant })
    }

    /// `(int count, ...)`, as a function whose result isn't known yet.
    fn parameters(&mut self) -> Result<Type, String> {
        self.expect("(")?;
        let mut signature = Signature { result: Type::Void, parameters: Vec::new(), variadic: false, prototype: !self.is(")") };
        while !self.is(")") {
            if self.take("...") {
                signature.variadic = true;
                break;
            }
            let (specifiers, base) = self.specifiers()?;
            let declared = self.declarator(base, specifiers.constant)?;
            self.attributes(&mut Attributes::default())?;
            let kind = match self.header.resolve(&declared.kind) {
                Type::Array(of, _) => {
                    // C passes the address of an array's first element.
                    Type::Pointer { to: of.clone(), constant: declared.constant }
                }
                Type::Function(_) => Type::Pointer { to: Box::new(declared.kind), constant: false },
                Type::Void if signature.parameters.is_empty() && self.is(")") => break,
                _ => declared.kind,
            };
            let kind = match specifiers.attributes.changes {
                Some(reason) => Type::Refused(reason),
                None => kind,
            };
            signature.parameters.push((declared.name, kind));
            if !self.take(",") {
                break;
            }
        }
        self.expect(")")?;
        Ok(Type::Function(Box::new(signature)))
    }

    /// One declaration at the top of a file.
    fn declaration(&mut self, file: usize) -> Result<(), String> {
        if self.take(";") {
            return Ok(());
        }
        if self.word().is_some_and(|word| matches!(word.as_str(), "_Static_assert" | "static_assert" | "__asm__" | "__asm" | "asm")) {
            self.at += 1;
            return self.skip_group();
        }
        let (specifiers, base) = self.specifiers()?;
        if self.take(";") {
            return Ok(());
        }
        loop {
            let declared = self.declarator(base.clone(), specifiers.constant)?;
            let mut attributes = specifiers.attributes.clone();
            let mut label = None;
            if self.word().is_some_and(|word| matches!(word.as_str(), "__asm__" | "__asm" | "asm")) {
                self.at += 1;
                self.expect("(")?;
                let mut text = Vec::new();
                while let Some(Token::Text(more)) = self.token() {
                    text.extend_from_slice(more);
                    self.at += 1;
                }
                self.expect(")")?;
                label = Some(text);
            }
            self.attributes(&mut attributes)?;
            let Some(name) = declared.name else { return Err(format!("expected a name, and found {}", self.found())) };
            if specifiers.typedef {
                self.typedef(name, declared.kind, attributes, file);
            } else if let Type::Function(signature) = self.header.resolve(&declared.kind).clone() {
                let refused = if specifiers.internal || specifiers.inline {
                    Some("it is inline or static, so no library has it".to_string())
                } else {
                    attributes.changes
                };
                let older = self.header.functions.get(&name).cloned();
                let label = label.or(older.as_ref().and_then(|older| older.label.clone()));
                let never_returns = attributes.noreturn || older.as_ref().is_some_and(|older| older.never_returns);
                let signature = match older {
                    Some(older) if older.signature.prototype => older.signature,
                    _ => *signature,
                };
                self.header.functions.insert(name.clone(), Function { signature, label, never_returns, refused });
                self.item(Item::Function(name), file);
                if self.is("{") {
                    return self.skip_group();
                }
            } else {
                self.item(Item::Variable(name), file);
                if self.take("=") {
                    while !self.is(",") && !self.is(";") {
                        if self.is("(") || self.is("{") || self.is("[") {
                            self.skip_group()?;
                        } else if self.at < self.tokens.len() {
                            self.at += 1;
                        } else {
                            return Err("the end".to_string());
                        }
                    }
                }
            }
            if !self.take(",") {
                break;
            }
        }
        self.expect(";")
    }

    fn typedef(&mut self, name: String, kind: Type, attributes: Attributes, file: usize) {
        let kind = match attributes.changes {
            Some(reason) => Type::Refused(reason),
            None => kind,
        };
        if let Type::Tag(index) = kind {
            let tag = &mut self.header.tags[index];
            if tag.name.is_none() {
                tag.name = Some(name.clone());
                tag.in_c = Some(name.clone());
            }
        }
        self.header.typedefs.insert(name.clone(), kind);
        self.item(Item::Typedef(name), file);
    }

    // ---- constant expressions ----------------------------------------------------------------------

    fn expression(&mut self, above: u32) -> Result<Value, String> {
        self.deeper()?;
        let mut left = self.operand()?;
        while let Some(Token::Sign(sign)) = self.token() {
            let sign = *sign;
            let Some(tightness) = value::binding(sign) else { break };
            if tightness <= above {
                break;
            }
            self.at += 1;
            let right = self.expression(tightness)?;
            left = value::binary(sign, left, right).ok_or_else(|| format!("`{sign}` has no value here"))?;
        }
        if above == 0 && self.take("?") {
            let yes = self.expression(0)?;
            self.expect(":")?;
            let no = self.expression(0)?;
            let long = yes.long || no.long;
            let unsigned = (yes.unsigned && yes.long == long) || (no.unsigned && no.long == long);
            let chosen = if left.number != 0 { yes } else { no };
            left = Value::of(chosen.number, unsigned, long).ok_or_else(|| "`?` has no value here".to_string())?;
        }
        self.depth -= 1;
        Ok(left)
    }

    fn operand(&mut self) -> Result<Value, String> {
        self.deeper()?;
        let wrong = || "a value is out of its type's range".to_string();
        let token = self.token().cloned();
        let found = self.found();
        self.at += 1;
        let value = match token {
            Some(Token::Number(number)) => Value::literal(&number).ok_or_else(|| format!("`{number}` isn't an integer"))?,
            Some(Token::Character(value)) => Value::int(value as i128),
            Some(Token::Sign("+")) => self.operand()?,
            Some(Token::Sign("-")) => self.operand()?.negated().ok_or_else(wrong)?,
            Some(Token::Sign("~")) => self.operand()?.complement().ok_or_else(wrong)?,
            Some(Token::Sign("!")) => Value::int((self.operand()?.number == 0) as i128),
            Some(Token::Sign("(")) if self.at_type() => {
                let kind = self.type_name()?;
                self.expect(")")?;
                let value = self.operand()?;
                self.cast(value, &kind).ok_or_else(|| "a cast has no value here".to_string())?
            }
            Some(Token::Sign("(")) => {
                let value = self.expression(0)?;
                self.expect(")")?;
                value
            }
            Some(Token::Word(word)) if matches!(word.as_str(), "sizeof" | "_Alignof" | "__alignof__" | "alignof") => {
                self.expect("(")?;
                if !self.at_type() {
                    return Err(format!("`{word}` of something that isn't a type"));
                }
                let kind = self.type_name()?;
                self.expect(")")?;
                let (size, align) = self.header.layout(&kind).ok_or_else(|| format!("`{word}` of a type whose layout isn't known"))?;
                Value { number: if word == "sizeof" { size } else { align } as i128, unsigned: true, long: true }
            }
            Some(Token::Word(word)) => *self.header.constants.get(&word).ok_or_else(|| format!("`{word}` isn't a constant"))?,
            _ => return Err(format!("expected a value, and found {found}")),
        };
        self.depth -= 1;
        Ok(value)
    }

    fn type_name(&mut self) -> Result<Type, String> {
        let (specifiers, base) = self.specifiers()?;
        let declared = self.declarator(base, specifiers.constant)?;
        Ok(declared.kind)
    }

    fn cast(&self, value: Value, to: &Type) -> Option<Value> {
        let Type::Scalar(name) = self.header.resolve(to) else { return None };
        let (size, _) = self.header.layout(&Type::Scalar(*name))?;
        if matches!(*name, "c_float" | "c_double") {
            return None;
        }
        if *name == "bool" {
            return Some(Value::int((value.number != 0) as i128));
        }
        let unsigned = name.starts_with('u') || name.starts_with("c_u");
        let bits = size as u32 * 8;
        let wrapped = value.number.rem_euclid(1i128 << bits);
        let number = if !unsigned && wrapped >= 1i128 << (bits - 1) { wrapped - (1i128 << bits) } else { wrapped };
        // C computes with nothing narrower than an int.
        Value::of(number, unsigned && size >= 4, size == 8)
    }
}

fn is_const(word: &str) -> bool {
    matches!(word, "const" | "__const" | "__const__")
}

fn is_number_word(word: &str) -> bool {
    matches!(
        word,
        "void" | "char" | "short" | "int" | "long" | "float" | "double" | "signed" | "__signed" | "__signed__" | "unsigned" | "_Bool" | "bool"
            | "_Complex" | "__complex__" | "__int128" | "__int128_t" | "__uint128_t" | "_Float16" | "__fp16" | "__bf16" | "_Float32"
            | "_Float64" | "_Float128" | "__float128" | "_Float32x" | "_Float64x"
    )
}

fn is_type_word(word: &str) -> bool {
    is_number_word(word)
        || is_const(word)
        || matches!(word, "struct" | "union" | "enum" | "volatile" | "typeof" | "__typeof__" | "__typeof" | "_Atomic" | "_BitInt" | "__builtin_va_list")
        || matches!(word, "__extension__" | "register" | "__attribute__" | "__const")
}

/// `unsigned long int`, in any order.
fn number_type(words: &[String]) -> Result<Type, String> {
    let count = |wanted: &str| words.iter().filter(|word| *word == wanted).count();
    let unsigned = count("unsigned") > 0;
    if count("Complex") + count("complex") > 0 {
        return Ok(Type::Refused("a complex number".to_string()));
    }
    for word in words {
        match word.as_str() {
            "void" => return Ok(Type::Void),
            "Bool" | "bool" => return Ok(Type::Scalar("bool")),
            "float" => return Ok(Type::Scalar("c_float")),
            "double" if count("long") > 0 => return Ok(Type::Refused("a `long double`".to_string())),
            "double" => return Ok(Type::Scalar("c_double")),
            "char" if unsigned => return Ok(Type::Scalar("c_uchar")),
            "char" if count("signed") > 0 => return Ok(Type::Scalar("c_schar")),
            "char" => return Ok(Type::Scalar("c_char")),
            "short" => return Ok(Type::Scalar(if unsigned { "c_ushort" } else { "c_short" })),
            "int" | "signed" | "unsigned" | "long" => {}
            other => return Ok(Type::Refused(format!("the type `{other}`"))),
        }
    }
    Ok(Type::Scalar(match (count("long"), unsigned) {
        (0, false) => "c_int",
        (0, true) => "c_uint",
        (1, false) => "c_long",
        (1, true) => "c_ulong",
        (_, false) => "c_longlong",
        (_, true) => "c_ulonglong",
    }))
}
