// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! The items of one file that a header can need: the exported functions, the
//! types and constants, and the modules and `use`s that names go through.

use crate::lex::{self, Token};

#[derive(Clone, Debug)]
pub enum Type {
    /// A path's words, and the last one's arguments. A first word that is empty stands for a leading `::`.
    Path(Vec<String>, Vec<Type>),
    Pointer(bool, Box<Type>),
    Reference(bool, Box<Type>),
    Array(Box<Type>, Vec<Token>),
    Slice(Box<Type>),
    /// An `extern "C" fn`, with its parameters' names.
    Function(Vec<(Option<String>, Type)>, Box<Type>),
    Unit,
    Never,
    /// `dyn`: a pointer to it has two words.
    Dyn,
    /// What has no form in C, in words.
    Other(String),
}

#[derive(Clone, Debug)]
pub struct Field {
    pub name: Option<String>,
    pub ty: Type,
    pub docs: Vec<String>,
    pub condition: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Variant {
    pub name: String,
    pub value: Option<Vec<Token>>,
    pub has_fields: bool,
    pub docs: Vec<String>,
    pub condition: Option<String>,
}

#[derive(Clone, Debug)]
pub enum Kind {
    Struct(Vec<Field>),
    Enum(Vec<Variant>),
    Union,
    Alias(Type),
    Const(Type, Vec<Token>),
}

#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub kind: Kind,
    pub docs: Vec<String>,
    pub repr: Vec<String>,
    /// Whether it has a parameter that is a type or a constant.
    pub generic: bool,
    pub public: bool,
    pub condition: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Export {
    /// The name that C links with.
    pub symbol: String,
    pub docs: Vec<String>,
    pub parameters: Vec<(Option<String>, Type)>,
    pub result: Type,
    pub refused: Option<String>,
}

/// `use path as name;`, where a glob has no name.
#[derive(Clone, Debug)]
pub struct Use {
    pub name: Option<String>,
    pub path: Vec<String>,
    /// Whether it is only there under some `cfg`, so that the name may be another's.
    pub conditional: bool,
}

pub struct Child {
    pub name: String,
    /// What is between its braces, or `None` if it is in a file.
    pub inside: Option<Module>,
    pub path: Option<String>,
    pub condition: Option<String>,
}

pub struct Module {
    pub items: Vec<Item>,
    pub exports: Vec<Export>,
    pub uses: Vec<Use>,
    pub children: Vec<Child>,
}

/// What the attributes before an item say.
struct Attributes {
    docs: Vec<String>,
    repr: Vec<String>,
    export: Option<Option<String>>,
    path: Option<String>,
    condition: Option<String>,
    test: bool,
}

/// The words that start a clause of a contract, whose braces aren't the body.
const CLAUSES: [&str; 8] = ["always", "canceled", "ensures", "ghost", "panics_only_if", "requires", "spec", "total_if"];

const MAX_DEPTH: usize = 64;

/// A part of a file's tokens.
#[derive(Clone, Copy)]
struct Reader<'a> {
    tokens: &'a [Token],
    ends: &'a [usize],
    at: usize,
    end: usize,
    depth: usize,
    too_deep: &'a std::cell::Cell<bool>,
}

/// The tokens as text, for a reason that names them.
fn text_of(tokens: &[Token]) -> String {
    let mut text = String::new();
    for token in tokens {
        let part = match token {
            Token::Word(word) | Token::Number(word) => word.clone(),
            Token::Text(found) => format!("\"{}\"", found.clone().unwrap_or_default()),
            Token::Sign(sign) => sign.to_string(),
            Token::Lifetime => "'_".to_string(),
            Token::Doc(_) | Token::Other => String::new(),
        };
        let joins = text.chars().next_back().is_some_and(lex::in_word) && part.chars().next().is_some_and(lex::in_word);
        if joins || text.ends_with(',') {
            text.push(' ');
        }
        text.push_str(&part);
    }
    text
}

impl<'a> Reader<'a> {
    fn token(&self, ahead: usize) -> Option<&'a Token> {
        if self.at + ahead < self.end { Some(&self.tokens[self.at + ahead]) } else { None }
    }

    fn is_word(&self, ahead: usize, wanted: &str) -> bool {
        matches!(self.token(ahead), Some(Token::Word(word)) if word == wanted)
    }

    fn is_sign(&self, ahead: usize, wanted: char) -> bool {
        matches!(self.token(ahead), Some(Token::Sign(sign)) if *sign == wanted)
    }

    fn eat_word(&mut self, wanted: &str) -> bool {
        let found = self.is_word(0, wanted);
        if found {
            self.at += 1;
        }
        found
    }

    fn eat_sign(&mut self, wanted: char) -> bool {
        let found = self.is_sign(0, wanted);
        if found {
            self.at += 1;
        }
        found
    }

    fn eat_colons(&mut self) -> bool {
        let found = self.is_sign(0, ':') && self.is_sign(1, ':');
        if found {
            self.at += 2;
        }
        found
    }

    fn eat_arrow(&mut self) -> bool {
        let found = self.is_sign(0, '-') && self.is_sign(1, '>');
        if found {
            self.at += 2;
        }
        found
    }

    fn word(&mut self) -> Option<String> {
        let Some(Token::Word(word)) = self.token(0) else { return None };
        self.at += 1;
        Some(word.clone())
    }

    /// Goes past one token, or a bracket and all that is in it.
    fn step(&mut self) {
        self.at = (self.ends[self.at] + 1).min(self.end);
    }

    /// What is in the bracket here, which it goes past.
    fn group(&mut self, open: char) -> Option<Reader<'a>> {
        if !self.is_sign(0, open) {
            return None;
        }
        let inside = Reader { at: self.at + 1, end: self.ends[self.at], ..*self };
        self.step();
        Some(inside)
    }

    /// Goes up to `stop` outside any bracket, and gives what was before it.
    fn until(&mut self, stop: char) -> Reader<'a> {
        let start = self.at;
        while self.at < self.end && !self.is_sign(0, stop) {
            self.step();
        }
        Reader { at: start, end: self.at, ..*self }
    }

    fn rest(&self) -> &'a [Token] {
        &self.tokens[self.at..self.end]
    }

    /// Goes past `<..>` if it is here, and says whether it has more than lifetimes.
    fn parameters_of_type(&mut self) -> bool {
        if !self.is_sign(0, '<') {
            return false;
        }
        let mut depth = 0;
        let mut generic = false;
        while self.at < self.end {
            if self.eat_arrow() {
                continue;
            }
            match self.token(0) {
                Some(Token::Sign('<')) => depth += 1,
                Some(Token::Sign('>')) => depth -= 1,
                Some(Token::Word(_)) => generic = true,
                _ => {}
            }
            self.step();
            if depth == 0 {
                break;
            }
        }
        generic
    }

    fn attributes(&mut self) -> Attributes {
        let mut found = Attributes { docs: Vec::new(), repr: Vec::new(), export: None, path: None, condition: None, test: false };
        loop {
            if let Some(Token::Doc(text)) = self.token(0) {
                found.docs.extend(text.lines().map(|line| line.to_string()));
                if text.is_empty() {
                    found.docs.push(String::new());
                }
                self.at += 1;
            } else if self.is_sign(0, '#') && (self.is_sign(1, '[') || (self.is_sign(1, '!') && self.is_sign(2, '['))) {
                self.at += 1;
                let inner = self.eat_sign('!');
                if let Some(inside) = self.group('[') && !inner {
                    if found.add(inside).is_err() {
                        self.too_deep.set(true);
                    }
                }
            } else {
                return found;
            }
        }
    }

    fn path_words(&mut self) -> Option<Vec<String>> {
        let mut words = Vec::new();
        if self.eat_colons() {
            words.push(String::new());
        }
        words.push(self.word()?);
        while self.is_sign(0, ':') && self.is_sign(1, ':') && matches!(self.token(2), Some(Token::Word(_))) {
            self.at += 2;
            words.push(self.word()?);
        }
        Some(words)
    }

    fn ty(&mut self) -> Type {
        self.depth += 1;
        let found = if self.depth > MAX_DEPTH {
            self.at = self.end;
            Type::Other("a type with too many layers".to_string())
        } else {
            self.ty_inside()
        };
        self.depth -= 1;
        found
    }

    fn unread(&mut self) -> Type {
        let text = text_of(self.rest());
        self.at = self.end;
        let short: String = text.chars().take(60).collect();
        Type::Other(format!("`{short}`"))
    }

    fn ty_inside(&mut self) -> Type {
        if self.eat_sign('*') {
            let mutable = self.is_word(0, "mut");
            return if self.eat_word("mut") || self.eat_word("const") { Type::Pointer(mutable, Box::new(self.ty())) } else { self.unread() };
        }
        if self.eat_sign('&') {
            if matches!(self.token(0), Some(Token::Lifetime)) {
                self.at += 1;
            }
            let mutable = self.eat_word("mut");
            return Type::Reference(mutable, Box::new(self.ty()));
        }
        if self.eat_sign('!') {
            return Type::Never;
        }
        if let Some(mut inside) = self.group('(') {
            if inside.at == inside.end {
                return Type::Unit;
            }
            let whole = inside;
            let found = inside.ty();
            return if inside.at == inside.end { found } else { Type::Other(format!("the tuple `({})`", text_of(whole.rest()))) };
        }
        if let Some(mut inside) = self.group('[') {
            let element = inside.ty();
            if inside.eat_sign(';') {
                return Type::Array(Box::new(element), inside.rest().to_vec());
            }
            return if inside.at == inside.end { Type::Slice(Box::new(element)) } else { inside.unread() };
        }
        if self.is_word(0, "dyn") || self.is_word(0, "impl") {
            let found = if self.is_word(0, "dyn") { Type::Dyn } else { Type::Other("an `impl` type".to_string()) };
            while self.at < self.end && !self.is_sign(0, ',') && !self.is_sign(0, '>') {
                if !self.eat_arrow() {
                    self.step();
                }
            }
            return found;
        }
        if self.is_word(0, "for") && self.is_sign(1, '<') {
            self.at += 1;
            self.parameters_of_type();
        }
        if self.is_word(0, "unsafe") || self.is_word(0, "extern") || self.is_word(0, "fn") {
            return self.function_pointer();
        }
        let Some(words) = self.path_words() else { return self.unread() };
        let before = self.at;
        self.eat_colons();
        if !self.is_sign(0, '<') {
            self.at = before;
            return Type::Path(words, Vec::new());
        }
        self.at += 1;
        let mut arguments = Vec::new();
        while self.at < self.end && !self.is_sign(0, '>') {
            match self.token(0) {
                Some(Token::Lifetime) => self.at += 1,
                Some(Token::Number(_)) => {
                    self.at += 1;
                    arguments.push(Type::Other("a constant".to_string()));
                }
                _ if self.is_sign(0, '{') => {
                    self.step();
                    arguments.push(Type::Other("a constant".to_string()));
                }
                _ => arguments.push(self.ty()),
            }
            if !self.eat_sign(',') && !self.is_sign(0, '>') {
                return self.unread();
            }
        }
        if !self.eat_sign('>') || self.is_sign(0, ':') {
            return self.unread();
        }
        Type::Path(words, arguments)
    }

    fn function_pointer(&mut self) -> Type {
        self.eat_word("unsafe");
        let abi = self.abi();
        if !self.eat_word("fn") {
            return self.unread();
        }
        let Some(inside) = self.group('(') else { return self.unread() };
        let parameters = inside.parameters();
        let result = if self.eat_arrow() { self.ty() } else { Type::Unit };
        match abi {
            Some(abi) if abi == "C" => Type::Function(parameters, Box::new(result)),
            Some(abi) => Type::Other(format!("a pointer to an `extern \"{abi}\"` function")),
            None => Type::Other("a pointer to a function that isn't `extern \"C\"`".to_string()),
        }
    }

    /// `extern "C"`, where `extern` alone says the same.
    fn abi(&mut self) -> Option<String> {
        if !self.eat_word("extern") {
            return None;
        }
        if let Some(Token::Text(abi)) = self.token(0) {
            self.at += 1;
            return Some(abi.clone().unwrap_or_default());
        }
        Some("C".to_string())
    }

    /// A function's parameters, or those of a pointer to one, which may have no names.
    fn parameters(mut self) -> Vec<(Option<String>, Type)> {
        let mut found = Vec::new();
        while self.at < self.end {
            let attributes = self.attributes();
            if self.at == self.end {
                break;
            }
            self.eat_word("mut");
            let named = matches!(self.token(0), Some(Token::Word(_))) && self.is_sign(1, ':') && !self.is_sign(2, ':');
            let (name, ty) = if named {
                let name = self.word().filter(|name| name != "_");
                self.at += 1;
                (name, self.ty())
            } else {
                // A type alone, or a pattern and its type.
                let mut pattern = self;
                pattern.until(':');
                let mut plain = self;
                let ty = plain.ty();
                if plain.at == plain.end || plain.is_sign(0, ',') {
                    self = plain;
                    (None, ty)
                } else {
                    self = pattern;
                    let ty = if self.eat_sign(':') { self.ty() } else { self.unread() };
                    (None, ty)
                }
            };
            let ty = match attributes.condition {
                Some(condition) => Type::Other(format!("a parameter that is only there under `{condition}`")),
                None => ty,
            };
            found.push((name, ty));
            if !self.eat_sign(',') && self.at < self.end {
                found.push((None, self.unread()));
            }
        }
        found
    }

    /// Goes past a function's header from its parameters on, and its body or `;`.
    fn past_body(&mut self) {
        while self.at < self.end {
            if self.eat_sign(';') {
                return;
            }
            let brace = self.is_sign(0, '{');
            let starred = self.at > 0 && self.tokens[self.at - 1] == Token::Sign('*');
            let before = self.at.checked_sub(if starred { 2 } else { 1 }).map(|at| &self.tokens[at]);
            let clause = matches!(before, Some(Token::Word(word)) if CLAUSES.contains(&word.as_str()));
            self.step();
            if brace && !clause {
                return;
            }
        }
    }

    fn function(&mut self, attributes: Attributes, abi: Option<String>, method: bool) -> Option<Export> {
        let name = self.word();
        let generic = self.parameters_of_type();
        let inside = self.group('(');
        let mut result = *self;
        while result.at < result.end && !result.is_sign(0, '{') && !result.is_sign(0, ';') {
            result.step();
        }
        result = Reader { at: self.at, end: result.at, ..result };
        self.past_body();
        let symbol = attributes.export?;
        let mut refused = attributes.condition.map(|condition| format!("it is only exported under `{condition}`"));
        let symbol = match symbol {
            Some(symbol) => symbol,
            None => name?,
        };
        if method {
            refused.get_or_insert("it is in an `impl`".to_string());
        }
        if generic {
            refused.get_or_insert("it has a generic parameter".to_string());
        }
        match abi {
            Some(abi) if abi == "C" => {}
            Some(abi) => {
                refused.get_or_insert(format!("it is `extern \"{abi}\"`"));
            }
            None => {
                refused.get_or_insert("it isn't `extern \"C\"`".to_string());
            }
        }
        let parameters = inside.map(|inside| inside.parameters()).unwrap_or_default();
        let result = if result.eat_arrow() { result.ty() } else { Type::Unit };
        Some(Export { symbol, docs: attributes.docs, parameters, result, refused })
    }

    fn fields(mut self, named: bool) -> Vec<Field> {
        let mut found = Vec::new();
        while self.at < self.end {
            let attributes = self.attributes();
            if self.at == self.end {
                break;
            }
            self.visibility();
            let mut field = self.until(',');
            self.eat_sign(',');
            let name = if named { field.word() } else { None };
            if named {
                field.eat_sign(':');
            }
            // The type may have commas of its own, in `<..>`.
            let start = field.at;
            field = Reader { at: start, end: self.end, ..field };
            let ty = field.ty();
            // A default value.
            if field.is_sign(0, '=') {
                field.until(',');
            }
            field.eat_sign(',');
            self.at = field.at;
            if !attributes.test {
                found.push(Field { name, ty, docs: attributes.docs, condition: attributes.condition });
            }
        }
        found
    }

    fn variants(mut self) -> Vec<Variant> {
        let mut found = Vec::new();
        while self.at < self.end {
            let attributes = self.attributes();
            let Some(name) = self.word() else {
                self.until(',');
                self.eat_sign(',');
                continue;
            };
            let has_fields = self.is_sign(0, '(') || self.is_sign(0, '{');
            if has_fields {
                self.step();
            }
            let value = if self.eat_sign('=') { Some(self.until(',').rest().to_vec()) } else { None };
            self.eat_sign(',');
            if !attributes.test {
                found.push(Variant { name, value, has_fields, docs: attributes.docs, condition: attributes.condition });
            }
        }
        found
    }

    /// `pub`, but not `pub(crate)`.
    fn visibility(&mut self) -> bool {
        if !self.eat_word("pub") {
            return false;
        }
        // In `struct S(pub (u8, u8))` the bracket is the type.
        let limited = self.is_sign(0, '(') && ["crate", "super", "self", "in"].iter().any(|word| self.is_word(1, word));
        if limited {
            self.step();
        }
        !limited
    }

    fn uses(&mut self, before: &[String], found: &mut Vec<Use>) {
        self.depth += 1;
        let mut path = before.to_vec();
        if self.eat_colons() && path.is_empty() {
            path.push(String::new());
        }
        while self.depth <= MAX_DEPTH {
            if self.eat_sign('*') {
                found.push(Use { name: None, path, conditional: false });
                break;
            }
            if let Some(mut inside) = self.group('{') {
                while inside.at < inside.end {
                    let at = inside.at;
                    inside.uses(&path, found);
                    inside.eat_sign(',');
                    if inside.at == at {
                        break;
                    }
                }
                break;
            }
            let Some(word) = self.word() else { break };
            // `use a::{self}` is a itself.
            if word != "self" || path.is_empty() {
                path.push(word);
            }
            if self.eat_colons() {
                continue;
            }
            let last = path.last().cloned();
            let name = if self.eat_word("as") { self.word() } else { last };
            if let Some(name) = name && name != "_" {
                found.push(Use { name: Some(name), path, conditional: false });
            }
            break;
        }
        self.depth -= 1;
    }

    fn module(mut self, method: bool) -> Module {
        let mut found = Module { items: Vec::new(), exports: Vec::new(), uses: Vec::new(), children: Vec::new() };
        while self.at < self.end {
            let attributes = self.attributes();
            if self.at == self.end {
                break;
            }
            let start = self.at;
            self.item(attributes, method, &mut found);
            if self.at == start {
                self.step();
            }
        }
        found
    }

    fn item(&mut self, attributes: Attributes, method: bool, found: &mut Module) {
        let public = self.visibility();
        let mut ahead = *self;
        while ["default", "const", "async", "unsafe", "safe"].iter().any(|word| ahead.is_word(0, word)) {
            ahead.at += 1;
        }
        let abi = ahead.abi();
        if ahead.eat_word("fn") {
            *self = ahead;
            let test = attributes.test;
            let export = self.function(attributes, abi, method);
            if let Some(export) = export && !test {
                found.exports.push(export);
            }
            return;
        }
        if ["unsafe", "extern", "impl", "trait", "auto", "default"].iter().any(|word| self.is_word(0, word)) {
            let block = self.is_word(0, "impl") || self.is_word(1, "impl");
            while self.at < self.end && !self.is_sign(0, '{') && !self.is_sign(0, ';') {
                self.step();
            }
            if let Some(inside) = self.group('{') {
                if block && !attributes.test {
                    // Only a method that is exported matters, since it is left out by name.
                    found.exports.append(&mut inside.deeper().module(true).exports);
                }
            } else {
                self.eat_sign(';');
            }
            return;
        }
        let named = matches!(self.token(1), Some(Token::Word(_)));
        let keyword = match self.token(0) {
            Some(Token::Word(word)) => word.clone(),
            _ => String::new(),
        };
        if keyword == "use" {
            self.at += 1;
            let mut uses = Vec::new();
            self.until(';').uses(&[], &mut uses);
            self.eat_sign(';');
            if !attributes.test {
                for one in &mut uses {
                    one.conditional = attributes.condition.is_some();
                }
                found.uses.append(&mut uses);
            }
        } else if keyword == "mod" && named {
            self.at += 1;
            let name = self.word().unwrap_or_default();
            let inside = self.group('{').map(|inside| inside.deeper().module(false));
            self.eat_sign(';');
            if !attributes.test {
                found.children.push(Child { name, inside, path: attributes.path, condition: attributes.condition });
            }
        } else if ["struct", "union", "enum", "type", "const"].contains(&keyword.as_str()) && named {
            self.at += 1;
            let name = self.word().unwrap_or_default();
            let generic = self.parameters_of_type();
            let kind = self.definition(&keyword);
            if let Some(kind) = kind && !attributes.test {
                let Attributes { docs, repr, condition, .. } = attributes;
                found.items.push(Item { name, kind, docs, repr, generic, public, condition });
            }
        } else if self.is_sign(1, '!') {
            // A macro's call or definition, whose tokens aren't items yet.
            while self.at < self.end && !self.is_sign(0, '{') && !self.is_sign(0, ';') {
                self.step();
            }
            self.step();
        } else {
            // A static, or what isn't an item.
            self.until(';');
            self.eat_sign(';');
        }
    }

    /// The same part, one module or block further in.
    fn deeper(self) -> Reader<'a> {
        let end = if self.depth < MAX_DEPTH { self.end } else { self.at };
        Reader { depth: self.depth + 1, end, ..self }
    }

    fn definition(&mut self, keyword: &str) -> Option<Kind> {
        match keyword {
            "type" => {
                let mut inside = self.until(';');
                self.eat_sign(';');
                inside.until('=');
                inside.eat_sign('=');
                Some(Kind::Alias(inside.ty()))
            }
            "const" => {
                let mut value = self.until(';');
                self.eat_sign(';');
                let mut ty = value.until('=');
                ty.eat_sign(':');
                value.eat_sign('=');
                Some(Kind::Const(ty.ty(), value.rest().to_vec()))
            }
            "struct" if self.is_sign(0, '(') => {
                let fields = self.group('(')?.fields(false);
                self.until(';');
                self.eat_sign(';');
                Some(Kind::Struct(fields))
            }
            _ => {
                while self.at < self.end && !self.is_sign(0, '{') && !self.is_sign(0, ';') {
                    self.step();
                }
                let Some(inside) = self.group('{') else {
                    self.eat_sign(';');
                    return Some(Kind::Struct(Vec::new()));
                };
                Some(match keyword {
                    "struct" => Kind::Struct(inside.fields(true)),
                    "enum" => Kind::Enum(inside.variants()),
                    _ => Kind::Union,
                })
            }
        }
    }
}

impl Attributes {
    fn add(&mut self, inside: Reader<'_>) -> Result<(), String> {
        self.add_depth(inside, 0)
    }

    fn add_depth(&mut self, mut inside: Reader<'_>, depth: usize) -> Result<(), String> {
        if depth >= MAX_DEPTH {
            return Err("attributes are nested too deeply".to_string());
        }
        if inside.is_word(0, "unsafe") && inside.is_sign(1, '(') {
            inside.at += 1;
            if let Some(held) = inside.group('(') {
                return self.add_depth(held, depth + 1);
            }
            return Ok(());
        }
        let Some(name) = inside.word() else { return Ok(()) };
        let value = if inside.eat_sign('=') { inside.token(0) } else { None };
        match name.as_str() {
            "no_mangle" => self.export = Some(None),
            "export_name" => {
                if let Some(Token::Text(symbol)) = value {
                    self.export = Some(Some(symbol.clone().unwrap_or_default()));
                }
            }
            "path" => {
                if let Some(Token::Text(Some(path))) = value {
                    self.path = Some(path.clone());
                }
            }
            "doc" => {
                if let Some(Token::Text(Some(text))) = value {
                    self.docs.extend(text.lines().map(|line| line.trim().to_string()));
                }
            }
            "test" => self.test = true,
            "repr" => {
                let Some(mut words) = inside.group('(') else { return Ok(()) };
                while words.at < words.end {
                    let word = text_of(words.until(',').rest());
                    words.eat_sign(',');
                    if !word.is_empty() {
                        self.repr.push(word);
                    }
                }
            }
            "cfg" => {
                let condition = text_of(inside.rest());
                match condition.as_str() {
                    "(test)" => self.test = true,
                    "(not(test))" => {}
                    _ => self.condition = Some(format!("cfg{condition}")),
                }
            }
            "cfg_attr" => {
                let Some(mut words) = inside.group('(') else { return Ok(()) };
                let condition = text_of(words.until(',').rest());
                let mut held = Attributes { docs: Vec::new(), repr: Vec::new(), export: None, path: None, condition: None, test: false };
                while words.eat_sign(',') {
                    held.add_depth(words.until(','), depth + 1)?;
                }
                if held.export.is_some() || !held.repr.is_empty() || held.path.is_some() || held.condition.is_some() {
                    self.condition = Some(format!("cfg({condition})"));
                    self.export = held.export.or(self.export.take());
                }
            }
            _ => {}
        }
        Ok(())
    }
}

pub fn read(source: &str) -> Result<Module, String> {
    let tokens = lex::read(source)?;
    let ends = lex::pairs(&tokens)?;
    let too_deep = std::cell::Cell::new(false);
    let module = Reader { tokens: &tokens, ends: &ends, at: 0, end: tokens.len(), depth: 0, too_deep: &too_deep }.module(false);
    if too_deep.get() {
        return Err("attributes are nested too deeply".to_string());
    }
    Ok(module)
}
