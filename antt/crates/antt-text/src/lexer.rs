// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Tokens. The lexer also knows the two whitespace-sensitive rules of the format: a projection
//! `t.f` has no white space around the dot and a binder's dot has some after it, and a
//! declaration starts at a line that begins in column 0 (handled by [`blocks`]).

use crate::ast::Span;
pub use crate::invisible_table::Invisible;
use crate::invisible_table::{INVISIBLE, UNICODE_VERSION};
use crate::{FrontError, FrontErrorKind};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Tok {
    Ident(String),
    /// `x@k`, written with no white space: the name `x` past `k` nearer bindings of its spelling.
    Marked(String, u32),
    /// `.f` written immediately after the preceding token.
    Proj(String),
    Num(u32),
    /// `\nat 5`, without the backslash: a native extension's name, a space, and a literal as that extension writes it.
    Lit(String),
    LParen,
    RParen,
    LBrace,
    RBrace,
    Colon,
    Semi,
    Comma,
    Eq,
    Arrow,
    Lambda,
    Dot,
    Max,
    Plus,
    Bar,
    Hole,
    // ---- the cubical forms ----
    LBrack,
    RBrack,
    At,
    MapsTo,
    And,
    Or,
    Top,
    Bot,
    LAngle,
    RAngle,
    Star,
    KwI,
    KwCof,
    /// `Υ`, before the name of a definition: its proposition symbol.
    KwSym,
    KwExt,
    KwPathP,
    KwPath,
    KwCoe,
    KwFCoe,
    KwTCoe,
    KwHCom,
    KwV,
    KwVIn,
    KwVProj,
    KwBox,
    KwCap,
    KwInS,
    KwOutS,
    KwSub,
    /// `×` — the positional record type former (the surface language's Σ notation).
    Times,
    /// A word reserved for a later stage's syntax.
    Reserved(String),
    KwLet,
    KwIn,
    KwThe,
    KwType,
    KwRecord,
    KwSealed,
    KwSymbol,
    KwAxiom,
}

impl Tok {
    pub fn describe(&self) -> String {
        match self {
            Tok::Ident(x) => format!("identifier `{x}`"),
            Tok::Marked(x, k) => format!("marked name `{x}@{k}`"),
            Tok::Proj(f) => format!("projection `.{f}`"),
            Tok::Num(n) => format!("number {n}"),
            Tok::Lit(_) => "native literal (as an argument it stands in parentheses)".into(),
            Tok::LParen => "`(`".into(),
            Tok::RParen => "`)`".into(),
            Tok::LBrace => "`{`".into(),
            Tok::RBrace => "`}`".into(),
            Tok::Colon => "`:`".into(),
            Tok::Semi => "`;`".into(),
            Tok::Comma => "`,`".into(),
            Tok::Eq => "`=`".into(),
            Tok::Arrow => "`→`".into(),
            Tok::Lambda => "`λ`".into(),
            Tok::Dot => "`.`".into(),
            Tok::Max => "`⊔`".into(),
            Tok::Plus => "`+`".into(),
            Tok::Hole => "`?`".into(),
            Tok::Bar => "`|`".into(),
            Tok::LBrack => "`[`".into(),
            Tok::RBrack => "`]`".into(),
            Tok::At => "`@`".into(),
            Tok::MapsTo => "`↦`".into(),
            Tok::And => "`∧`".into(),
            Tok::Or => "`∨`".into(),
            Tok::Top => "`⊤`".into(),
            Tok::Bot => "`⊥`".into(),
            Tok::LAngle => "`⟨`".into(),
            Tok::RAngle => "`⟩`".into(),
            Tok::Star => "`*`".into(),
            Tok::KwI => "`𝕀`".into(),
            Tok::KwCof => "`𝔽`".into(),
            Tok::KwSym => "`Υ`".into(),
            Tok::KwExt => "`Ext`".into(),
            Tok::KwPathP => "`PathP`".into(),
            Tok::KwPath => "`Path`".into(),
            Tok::KwCoe => "`coe`".into(),
            Tok::KwFCoe => "`fcoe`".into(),
            Tok::KwTCoe => "`tcoe`".into(),
            Tok::KwHCom => "`hcom`".into(),
            Tok::KwV => "`V`".into(),
            Tok::KwVIn => "`vin`".into(),
            Tok::KwVProj => "`vproj`".into(),
            Tok::KwBox => "`box`".into(),
            Tok::KwCap => "`cap`".into(),
            Tok::KwInS => "`in_s`".into(),
            Tok::KwOutS => "`out_s`".into(),
            Tok::KwSub => "`Sub`".into(),
            Tok::Times => "`×`".into(),
            Tok::Reserved(w) => format!("`{w}` (a word reserved for a later stage)"),
            Tok::KwLet => "`let`".into(),
            Tok::KwIn => "`in`".into(),
            Tok::KwThe => "`the`".into(),
            Tok::KwType => "`Type`".into(),
            Tok::KwRecord => "`record`".into(),
            Tok::KwSealed => "`sealed`".into(),
            Tok::KwSymbol => "`symbol`".into(),
            Tok::KwAxiom => "`axiom`".into(),
        }
    }
}

/// Identifier characters: any character a text may hold that is not white space, one of the
/// reserved punctuation marks or the backslash. So `ℕ`, `is-equiv`, `x'`, `α₁` are all identifiers.
pub(crate) fn is_ident_char(c: char) -> bool {
    c != ' ' && c != '\n' && c != '\\' && !is_forbidden(c) && !PUNCTUATION.contains(c)
}

/// The number that `word` is, if it is made of ASCII digits alone; `None` if it is not. A number has one spelling, wherever it stands: `0`, or digits that do not begin
/// with `0`, and it fits 32 bits (docs/listing.md, "A number has one spelling too"). `Err`: the words of the lexical error for any other such word.
fn number(word: &str) -> Result<Option<u32>, String> {
    if word.is_empty() || !word.bytes().all(|b| b.is_ascii_digit()) {
        return Ok(None);
    }
    let as_a_name = || format!("For a name with these digits, write `\"{word}\"`");
    const LIMIT: &str = "a number is less than 4294967296";
    if word.len() > 1 && word.starts_with('0') {
        let plain = match word.trim_start_matches('0') {
            "" => "0",
            rest => rest,
        };
        // (no number is proposed that is itself too large)
        return Err(match plain.parse::<u32>() {
            Ok(_) => format!(
                "the number {word} begins with a zero: write `{plain}`. {}",
                as_a_name()
            ),
            Err(_) => format!(
                "the number {word} begins with a zero, and is too large: {LIMIT}. {}",
                as_a_name()
            ),
        });
    }
    match word.parse::<u32>() {
        Ok(n) => Ok(Some(n)),
        Err(_) => Err(format!(
            "the number {word} is too large: {LIMIT}. {}",
            as_a_name()
        )),
    }
}

/// The token of a word that is no name and no number.
pub(crate) fn keyword(word: &str) -> Option<Tok> {
    Some(match word {
        "let" => Tok::KwLet,
        "in" => Tok::KwIn,
        "the" => Tok::KwThe,
        "Type" => Tok::KwType,
        "record" => Tok::KwRecord,
        "sealed" => Tok::KwSealed,
        "symbol" => Tok::KwSymbol,
        "axiom" => Tok::KwAxiom,
        // `+` is an identifier character (Agda's `+_comm`); alone it is the level operator
        "+" => Tok::Plus,
        // reserved words: no text may use them as names
        "data" | "where" | "elim" | "com" => Tok::Reserved(word.to_string()),
        // the cubical forms
        "𝕀" => Tok::KwI,
        "𝔽" => Tok::KwCof,
        "Υ" => Tok::KwSym,
        "*" => Tok::Star,
        "Ext" => Tok::KwExt,
        "PathP" => Tok::KwPathP,
        "Path" => Tok::KwPath,
        "coe" => Tok::KwCoe,
        "fcoe" => Tok::KwFCoe,
        "tcoe" => Tok::KwTCoe,
        "hcom" => Tok::KwHCom,
        // the universe
        "V" => Tok::KwV,
        "vin" => Tok::KwVIn,
        "vproj" => Tok::KwVProj,
        "box" => Tok::KwBox,
        "cap" => Tok::KwCap,
        "in_s" => Tok::KwInS,
        "out_s" => Tok::KwOutS,
        "Sub" => Tok::KwSub,
        _ => return None,
    })
}

/// The reserved punctuation marks: each ends a word. What each begins, [`piece`] says.
pub const PUNCTUATION: &str = "(){}:;,.=→λ×⊔?|[]@↦∧∨⊤⊥⟨⟩\"";

/// Why a reader cannot count on seeing `c` where it stands, if they cannot: its class in the
/// generated table (`invisible_table.rs`, which says what each class is).
pub fn invisible(c: char) -> Option<Invisible> {
    if c.is_ascii() {
        return None;
    }
    let c = u32::from(c);
    let at = INVISIBLE.partition_point(|&(_, last, _)| last < c);
    match INVISIBLE.get(at) {
        Some(&(first, _, class)) if first <= c => Some(class),
        _ => None,
    }
}

/// True if `c` may not appear anywhere in antt text, core or surface, code or comment. People review
/// antt text by eye, so a text holds only what a reader sees: the space, the newline, and
/// characters that are neither control characters, nor other white space, nor [`invisible`].
pub fn is_forbidden(c: char) -> bool {
    match c.is_ascii() {
        true => c != '\n' && c.is_ascii_control(),
        false => c.is_control() || c.is_whitespace() || invisible(c).is_some(),
    }
}

/// The error message for `c`, if it [`is_forbidden`]: which character, why it is refused, and what
/// to do.
pub fn forbidden(c: char) -> Option<String> {
    if !is_forbidden(c) {
        return None;
    }
    let code = u32::from(c);
    Some(match (c, invisible(c)) {
        ('\t', _) => "tab character (U+0009): write spaces".into(),
        ('\r', _) => "carriage return (U+000D): use LF line endings".into(),
        ('\u{FEFF}', _) => "byte-order mark (U+FEFF): save the file as UTF-8 without a BOM, or delete it if it is not the file's first character".into(),
        (_, Some(Invisible::Format)) => format!(
            "format control U+{code:04X}: it can change how the text around it is drawn, and may draw nothing itself; delete it"
        ),
        (_, Some(Invisible::Ignorable)) => {
            format!("invisible character U+{code:04X}: displays draw nothing for it; delete it")
        }
        (_, Some(Invisible::Blank)) => format!(
            "blank character U+{code:04X}: it has no glyph of its own but is not white space; write a space, or delete it"
        ),
        (_, Some(Invisible::PrivateUse)) => format!(
            "private-use code point U+{code:04X}: what is drawn for it depends on the font; use an assigned character"
        ),
        (_, Some(Invisible::Unassigned)) => format!(
            "U+{code:04X} is not a character in Unicode {UNICODE_VERSION}, the version antt reads text by; use one that is (for a character of a later version, see tools/invisible-characters/README.md in antt's source)"
        ),
        (_, Some(Invisible::RightToLeft)) => format!(
            "right-to-left character U+{code:04X}: displays lay out such characters, and the numbers and symbols next to them, from right to left, so a line can read in another order than it is written; use a left-to-right character (mathematics' ℵ ℶ ℷ ℸ are U+2135..2138)"
        ),
        (_, None) if c.is_control() => {
            format!("control character U+{code:04X}: it is not drawn; delete it")
        }
        (_, None) => {
            format!("whitespace character U+{code:04X}: only space and newline are allowed")
        }
    })
}

/// Which character `c` is, if it [`is_forbidden`]: the first clause of [`forbidden`]'s message,
/// without the advice, which is about text (for a caller that meets `c` elsewhere: in a file's name).
pub fn forbidden_what(c: char) -> Option<String> {
    let message = forbidden(c)?;
    let clause = message.split([':', ';']).next().unwrap_or(&message);
    Some(clause.to_string())
}

/// Refuses `src` at the first character of it that [`is_forbidden`]. The whole text is read, which
/// the lexer does not do: it passes over what a comment holds.
pub fn check_characters(src: &str) -> Result<(), FrontError> {
    match src.char_indices().find(|&(_, c)| is_forbidden(c)) {
        None => Ok(()),
        Some((at, c)) => Err(FrontError {
            kind: FrontErrorKind::Parse,
            message: forbidden(c).expect("it is forbidden"),
            pos: Some(line_col(src, at)),
            span: Some((at, at + c.len_utf8())),
            definition: None,
            limit: None,
        }),
    }
}

/// Where the block comment that opens at `open` ends: the offset just past the `-}` that closes
/// it, or `None` if `src` ends first. `src[open..]` starts with `{-`. Block comments nest, as in the
/// surface language: a `{-` inside one opens another, which needs its own `-}`. The two characters
/// of an opener are used up by it, so `{-}` opens a comment and does not close it.
pub(crate) fn block_comment_end(src: &str, open: usize) -> Option<usize> {
    assert!(
        src[open..].starts_with("{-"),
        "asked where a block comment ends from a place where none opens"
    );
    // (by bytes: all three characters are ASCII, and no byte of a longer character is)
    let bytes = src.as_bytes();
    let (mut depth, mut i) = (0usize, open);
    while i + 1 < bytes.len() {
        match (bytes[i], bytes[i + 1]) {
            (b'{', b'-') => depth += 1,
            (b'-', b'}') if depth == 1 => return Some(i + 2),
            (b'-', b'}') => depth -= 1,
            _ => {
                i += 1;
                continue;
            }
        }
        i += 2;
    }
    None
}

/// What one piece of a core text is. Most are a token, or the white space or a comment between
/// tokens; a dot and the quoted name that touches it are two pieces and one token, and an unclosed
/// quote or comment, a stray dot and a character that can start nothing are the lexer's errors.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Piece {
    /// one space or newline
    Space,
    /// `-- …` to the end of its line, or `{- … -}`
    Comment,
    /// a `{-` that nothing closes: it runs to the end of the text
    UnclosedComment,
    /// `?`, `?0`
    Hole,
    /// `"…"`, closed on the line it starts on
    Quoted,
    /// a `"` with no second one on its line: it runs to the end of the line
    UnclosedQuote,
    /// `\nat 5`, `\string "…"`: a backslash, a word, one space, and a word that begins with a digit or a quoted text with its escapes
    Literal,
    /// `.f`, the dot touching what stands before it
    Projection,
    /// one of the reserved punctuation marks, a binder's dot and the dot before a quoted field's
    /// name among them
    Punctuation,
    /// a dot that neither ends a binder's names nor begins a projection
    StrayDot,
    /// a run of identifier characters: a name, a keyword or a number
    Word,
    /// one character that can start nothing
    Other,
}

/// The piece of `src` that starts at `i`, and where it ends. `i` is where a piece starts: the start
/// of the text, of a line outside any comment, or the end of the piece before.
///
/// This is the ONE place that says where a token or a comment starts and ends. The lexer, the cut
/// of a file into declarations ([`blocks`]) and the editor's scan for comments all walk a text by
/// it, so they cannot disagree on whether a `--` or a `{-` opens a comment: it does where a piece
/// starts, and not inside a word (`a--b`), a quoted name (`"{-"`) or a projection (`x.--`). No piece
/// but a block comment runs over a line's end.
pub(crate) fn piece(src: &str, i: usize) -> (Piece, usize) {
    let rest = &src[i..];
    let c = rest.chars().next().expect("a piece starts inside the text");
    let run = |from: &str, keep: fn(char) -> bool| -> usize {
        (from.chars().take_while(|&c| keep(c)))
            .map(char::len_utf8)
            .sum()
    };
    let line = || rest.find('\n').unwrap_or(rest.len());
    match c {
        ' ' | '\n' => (Piece::Space, i + 1),
        _ if rest.starts_with("--") => (Piece::Comment, i + line()),
        _ if rest.starts_with("{-") => match block_comment_end(src, i) {
            Some(end) => (Piece::Comment, end),
            None => (Piece::UnclosedComment, src.len()),
        },
        '?' => (Piece::Hole, i + 1 + run(&rest[1..], |c| c.is_ascii_digit())),
        // (one scan, which stops at the closing quote: a printed body is one long line of quoted
        // names, and looking for the line's end at each of them would be quadratic in it)
        '"' => match rest[1..].find(['"', '\n']) {
            Some(len) if rest.as_bytes()[1 + len] == b'"' => (Piece::Quoted, i + 2 + len),
            Some(len) => (Piece::UnclosedQuote, i + 1 + len),
            None => (Piece::UnclosedQuote, src.len()),
        },
        '\\' => {
            let ext = run(&rest[1..], is_ident_char);
            let text = rest[1 + ext..].strip_prefix(' ').filter(|_| ext > 0);
            let len = text.and_then(
                |text| match text.starts_with(|c: char| c.is_ascii_digit()) {
                    true => Some(run(text, is_ident_char)),
                    false => crate::quoted::extent(text),
                },
            );
            match len {
                Some(len) => (Piece::Literal, i + 2 + ext + len),
                None => (Piece::Other, i + 1),
            }
        }
        // `t.f`: the dot touches what stands before it and an identifier follows immediately (a
        // quoted one is a piece of its own, which the lexer joins to the dot).
        // (the previous CHARACTER, not byte: a name's last UTF-8 byte can be 0x85, which read as
        // a char of its own is a Unicode space)
        // A dot that ends a binder's names has white space after it: a space, the line's or the
        // text's end, a block comment. A dot that is neither is stray.
        '.' => {
            let touching = (src[..i].chars().next_back()).is_some_and(|p| !p.is_whitespace());
            let after = &rest[1..];
            match run(after, is_ident_char) {
                len if touching && len > 0 => (Piece::Projection, i + 1 + len),
                _ if touching && after.starts_with('"') => (Piece::Punctuation, i + 1),
                _ if after.is_empty() || after.starts_with([' ', '\n']) => {
                    (Piece::Punctuation, i + 1)
                }
                _ if after.starts_with("{-") => (Piece::Punctuation, i + 1),
                _ => (Piece::StrayDot, i + 1),
            }
        }
        _ if is_ident_char(c) => (Piece::Word, i + run(rest, is_ident_char)),
        _ if PUNCTUATION.contains(c) => (Piece::Punctuation, i + c.len_utf8()),
        _ => (Piece::Other, i + c.len_utf8()),
    }
}

/// Lex the block `full[base..end]` of the file `full` (spans are absolute offsets into `full`).
/// `base` is 0 or the start of a line outside any comment, as a block's start is.
pub fn lex(full: &str, base: usize, end: usize) -> Result<Vec<(Tok, Span)>, FrontError> {
    lex_with_comments(full, base, end).map(|l| l.tokens)
}

/// Tokens with their spans, and the spans of the comments between them.
pub struct Lexed {
    pub tokens: Vec<(Tok, Span)>,
    pub comments: Vec<Span>,
}

/// [`lex`], also returning the spans of the comments it skipped (for the editor: comments are
/// trivia to the parser but tokens to a highlighter).
pub fn lex_with_comments(full: &str, base: usize, end: usize) -> Result<Lexed, FrontError> {
    let mut tokens = Vec::new();
    let comments = scan(full, base, end, &mut tokens)?;
    Ok(Lexed { tokens, comments })
}

/// Scan one block into an empty buffer. Only the editor keeps the prefix
/// on error. A parser always receives either the whole block or an error.
pub(crate) fn scan(
    full: &str,
    base: usize,
    end: usize,
    out: &mut Vec<(Tok, Span)>,
) -> Result<Vec<Span>, FrontError> {
    let mut comments = Vec::new();
    let mut i = base;
    let err = |at: usize, msg: String| FrontError {
        kind: FrontErrorKind::Parse,
        message: msg,
        pos: Some(line_col(full, at)),
        span: Some(crate::parser::error_span(full, full.len(), at)),
        definition: None,
        limit: None,
    };
    if full.get(base..end).is_none() {
        let bad = if base > end || !full.is_char_boundary(base) {
            base
        } else {
            end
        };
        return Err(err(
            full.floor_char_boundary(bad),
            format!(
                "invalid source byte range {base}..{end} for a text of {} bytes",
                full.len()
            ),
        ));
    }
    let src = &full[..end];
    while i < src.len() {
        let (piece, end) = piece(src, i);
        let (start, text) = (i, &src[i..end]);
        let span = Span { start, end };
        i = end;
        let tok = match piece {
            Piece::Space => continue,
            Piece::Comment => {
                comments.push(span);
                continue;
            }
            Piece::UnclosedComment => {
                return Err(err(
                    start,
                    "unterminated block comment (comments nest: each `{-` inside one needs its own `-}`)"
                        .into(),
                ));
            }
            // a hole, optionally numbered as the printer writes metas: ?, ?0, ?17
            Piece::Hole => Tok::Hole,
            Piece::UnclosedQuote => {
                return Err(err(
                    start,
                    if src[start + 1..].contains('"') {
                        "a quoted name must end on the line it starts on".into()
                    } else {
                        "a quoted name is not closed before the end of the text".into()
                    },
                ));
            }
            // a QUOTED name: what stands up to the next double quote spells one identifier, whatever
            // delimiters or keyword it would otherwise be ([`crate::names`]: how a surface module's
            // qualified and operator names — `"Core.Path.refl"`, `"◌×'◌"` — travel through this
            // format). Touching a preceding dot it is a projection, `x."f"`.
            Piece::Quoted => {
                let name = &text[1..text.len() - 1];
                if let Some((k, message)) = name
                    .char_indices()
                    .find_map(|(k, c)| Some((k, forbidden(c)?)))
                {
                    return Err(err(start + 1 + k, message));
                }
                // (`""` is the empty name; `\u{H}` a character that cannot stand for itself)
                let name = crate::names::of_pieces(name)
                    .map_err(|(k, message)| err(start + 1 + k, message))?;
                if matches!(out.last(), Some((Tok::Dot, dot)) if dot.end == start) {
                    out.pop();
                    out.push((
                        Tok::Proj(name.into_owned()),
                        Span {
                            start: start - 1,
                            end,
                        },
                    ));
                    continue;
                }
                Tok::Ident(name.into_owned())
            }
            Piece::Literal => Tok::Lit(text[1..].into()),
            // (a word after a dot is kept as it is written, `r.in`. A word of digits alone is held to the one spelling that a number has)
            Piece::Projection => {
                number(&text[1..]).map_err(|message| err(start + 1, message))?;
                Tok::Proj(text[1..].to_string())
            }
            Piece::StrayDot => {
                let words = "a dot must be followed by white space (it ends a binder's names: `λ x. t`) or, with no white space on either side, by a field's name (a projection: `t.f`)".to_string();
                return Err(err(start, words));
            }
            Piece::Punctuation => match text.chars().next().expect("a piece is not empty") {
                '(' => Tok::LParen,
                ')' => Tok::RParen,
                '{' => Tok::LBrace,
                '}' => Tok::RBrace,
                ':' => Tok::Colon,
                ';' => Tok::Semi,
                ',' => Tok::Comma,
                '=' => Tok::Eq,
                '→' => Tok::Arrow,
                'λ' => Tok::Lambda,
                '⊔' => Tok::Max,
                '|' => Tok::Bar,
                '[' => Tok::LBrack,
                ']' => Tok::RBrack,
                '@' => Tok::At,
                '↦' => Tok::MapsTo,
                '∧' => Tok::And,
                '∨' => Tok::Or,
                '⊤' => Tok::Top,
                '⊥' => Tok::Bot,
                '⟨' => Tok::LAngle,
                '⟩' => Tok::RAngle,
                '×' => Tok::Times,
                '.' => Tok::Dot,
                c => unreachable!("`{c}` is no punctuation"),
            },
            // a MARK: `@` with a name's last character (or closing quote) right before it and a digit right
            // after it. `x@k` is one token, the name `x` past `k` nearer bindings of its spelling
            // (docs/listing.md, "What a name means in core text"). Everywhere else `@` is the
            // extension application's.
            Piece::Word
                if text.starts_with(|c: char| c.is_ascii_digit())
                    && matches!(&out[..], [.., (Tok::Ident(_), x), (Tok::At, at)]
                        if x.end == at.start && at.end == start) =>
            {
                let written = !text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit());
                let Some(k) = text.parse::<u32>().ok().filter(|_| written) else {
                    return Err(err(
                        start,
                        format!(
                            "after `@` a mark has a number from 1 to 4294967295, as one writes it, not `{text}` (an extension application is written with spaces: `p @ r`)"
                        ),
                    ));
                };
                out.pop();
                let Some((Tok::Ident(x), name)) = out.pop() else {
                    unreachable!("matched above")
                };
                out.push((
                    Tok::Marked(x, k),
                    Span {
                        start: name.start,
                        end,
                    },
                ));
                continue;
            }
            Piece::Word => {
                let word = text;
                match keyword(word) {
                    Some(tok) => tok,
                    None => match number(word).map_err(|message| err(start, message))? {
                        Some(n) => Tok::Num(n),
                        None => Tok::Ident(word.to_string()),
                    },
                }
            }
            Piece::Other => {
                let c = text.chars().next().expect("a piece is not empty");
                let unexpected = || {
                    match c {
                    '\\' => "a backslash begins a native literal, `\\nat 5` or `\\string \"x\"` (with one space, on one line), or, in a quoted name, an escape, `\"a\\u{22}b\"`".into(),
                    _ => format!("unexpected character `{c}`"),
                }
                };
                return Err(err(start, forbidden(c).unwrap_or_else(unexpected)));
            }
        };
        out.push((tok, span));
    }
    Ok(comments)
}

/// The line starts of one source text, for converting byte offsets to 1-based (line, column)
/// pairs — columns counted in characters — and back. Building it is one pass over the text;
/// each query is then a binary search plus a scan of the one line it lands on. Anything that
/// positions many offsets in the same text builds one map and queries it — a session builds one
/// per text it loads and every clause's parser shares it (the parser splits a `data` block's
/// constructors at line starts, token by token); the free functions [`line_col`] and
/// [`offset_of`] below build a map per call, which is right for the one-off position of an
/// error and quadratic in a loop.
pub struct LineMap<'a> {
    src: &'a str,
    /// Byte offset of the first character of each line; line 1 starts at 0.
    starts: Vec<usize>,
}

impl<'a> LineMap<'a> {
    pub fn new(src: &'a str) -> LineMap<'a> {
        let mut starts = vec![0];
        starts.extend(
            src.bytes()
                .enumerate()
                .filter_map(|(i, b)| (b == b'\n').then_some(i + 1)),
        );
        LineMap { src, starts }
    }

    /// 1-based line of a byte offset (an offset past the end is clamped to it).
    pub fn line(&self, off: usize) -> usize {
        let off = off.min(self.src.len());
        match self.starts.binary_search(&off) {
            Ok(i) => i + 1,
            Err(i) => i,
        }
    }

    /// 1-based line and column (in characters) of a byte offset. Never panics: an offset past
    /// the end counts as the end, and one inside a multi-byte character as that character's first
    /// byte. (The text is sliced here, and the offset may not belong to this text: its file can
    /// have changed on disk since the span was taken, or the span can come from a cache file
    /// someone rewrote.)
    pub fn line_col(&self, off: usize) -> (usize, usize) {
        let mut off = off.min(self.src.len());
        while !self.src.is_char_boundary(off) {
            off -= 1;
        }
        let line = self.line(off);
        let col = self.src[self.starts[line - 1]..off].chars().count() + 1;
        (line, col)
    }

    /// The byte offset of 1-based (line, column); a column past the line's end is its end, a
    /// line past the last is `None`.
    pub fn offset_of(&self, line: usize, col: usize) -> Option<usize> {
        if line == 0 || col == 0 || line > self.starts.len() {
            return None;
        }
        let start = self.starts[line - 1];
        let end = match self.starts.get(line) {
            Some(next) => next - 1, // the line's own '\n'
            None => self.src.len(),
        };
        Some(
            self.src[start..end]
                .char_indices()
                .nth(col - 1)
                .map_or(end, |(i, _)| start + i),
        )
    }
}

/// The byte offset of 1-based (line, column), as [`LineMap::offset_of`]; for a one-off query.
pub fn offset_of(src: &str, line: usize, col: usize) -> Option<usize> {
    LineMap::new(src).offset_of(line, col)
}

/// 1-based line and column (in characters) of a byte offset, as [`LineMap::line_col`]; for a
/// one-off query such as an error's position — in a loop, build one [`LineMap`].
pub fn line_col(src: &str, off: usize) -> (usize, usize) {
    LineMap::new(src).line_col(off)
}

/// Split a file into declaration blocks: a block starts at each piece that begins a line and is
/// not white space or a comment, and runs until the next such piece. The pieces are the lexer's
/// own ([`piece`]). Returns `(byte offset, text)` pairs.
pub fn blocks(src: &str) -> Vec<(usize, &str)> {
    let mut starts = Vec::new();
    let mut i = 0;
    while i < src.len() {
        let (piece, end) = piece(src, i);
        let trivia = matches!(
            piece,
            Piece::Space | Piece::Comment | Piece::UnclosedComment
        );
        if !trivia && (i == 0 || src.as_bytes()[i - 1] == b'\n') {
            starts.push(i);
        }
        i = end;
    }
    let mut out = Vec::with_capacity(starts.len());
    for (k, &s) in starts.iter().enumerate() {
        let e = starts.get(k + 1).copied().unwrap_or(src.len());
        out.push((s, &src[s..e]));
    }
    out
}
